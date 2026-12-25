//! P4 a P6: canje del enlace, autorización de cada conexión y avisos al backend.
//!
//! La contraseña y el token de informe no salen de este proceso ni pasan por
//! Dart: la interfaz solo recibe un identificador aleatorio de un solo uso.

use cugu_core::{
    config::{self, Role},
    events::Events,
    launch::{self, Kind},
};
use hbb_common::{bail, log, rendezvous_proto::ConnType, ResultType};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    io::Read,
    sync::{Arc, Mutex},
    time::Duration,
};

const LOGIN_PREFIX: &str = "cugu:";
/// Tiempo para que se abra la ventana. Después se olvida la contraseña.
const GRANT_TTL: Duration = Duration::from_secs(60);
const HTTP_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_RESPONSE: u64 = 16 * 1024;

lazy_static::lazy_static! {
    static ref GRANTS: Mutex<HashMap<String, Grant>> = Default::default();
}

/// Permiso para abrir una conexión, y solo una, con un equipo concreto.
pub(crate) struct Grant {
    rustdesk_id: String,
    kind: Kind,
    password: Option<String>,
    pub(crate) report: Arc<Report>,
}

impl Grant {
    pub(crate) fn password(&self) -> String {
        self.password.clone().unwrap_or_default()
    }

    pub(crate) fn login_method(&self) -> &'static str {
        match self.password {
            Some(_) => "one-time",
            None => "request-approval",
        }
    }
}

/// Avisos de inicio y fin de una sesión, con el token que solo vale para ella.
pub(crate) struct Report {
    session_id: String,
    token: String,
    events: Mutex<Events>,
    // Un aviso cada vez: el fin no adelanta a un inicio que se está reintentando.
    sending: Mutex<()>,
}

impl Report {
    fn new(session_id: String, token: String) -> Self {
        Self {
            session_id,
            token,
            events: Default::default(),
            sending: Default::default(),
        }
    }

    pub(crate) fn started(self: &Arc<Self>) {
        if self.events.lock().unwrap().on_connected() {
            let report = self.clone();
            std::thread::spawn(move || report.send("started"));
        }
    }

    /// Espera al envío: después de cerrar la última ventana el proceso puede
    /// terminar. Si no llega, el backend caduca la sesión.
    pub(crate) fn ended(self: &Arc<Self>) {
        if self.events.lock().unwrap().on_closed() {
            let report = self.clone();
            std::thread::spawn(move || report.send("ended")).join().ok();
        }
    }

    fn send(&self, event: &str) {
        let _sending = self.sending.lock().unwrap();
        for attempt in 0..3 {
            if event == "started" && self.events.lock().unwrap().is_ended() {
                return;
            }
            let path = format!("/api/v1/sessions/{}/events", self.session_id);
            match post(&path, Some(&self.token), &json!({ "event": event })) {
                Ok((status, _)) if (200..300).contains(&status) => return,
                Ok((status, _)) if status != 429 && status < 500 => {
                    log::warn!("session event '{}' rejected: {}", event, status);
                    return;
                }
                _ => std::thread::sleep(Duration::from_secs(attempt)),
            }
        }
        log::warn!("session event '{}' not delivered", event);
    }
}

/// El origen está fijado al compilar. Ni redirecciones ni TLS sin verificar.
fn post(path: &str, bearer: Option<&str>, body: &Value) -> ResultType<(u16, Vec<u8>)> {
    let client = reqwest::blocking::Client::builder()
        .use_rustls_tls()
        .https_only(true)
        .min_tls_version(reqwest::tls::Version::TLS_1_2)
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(HTTP_TIMEOUT)
        .timeout(HTTP_TIMEOUT)
        .user_agent(config::APP_NAME)
        .build()?;
    let mut request = client
        .post(format!("{}{}", config::API_ORIGIN, path))
        .json(body);
    if let Some(token) = bearer {
        request = request.bearer_auth(token);
    }
    let response = request.send()?;
    let status = response.status().as_u16();
    let mut content = Vec::new();
    response.take(MAX_RESPONSE + 1).read_to_end(&mut content)?;
    if content.len() as u64 > MAX_RESPONSE {
        bail!("response too large");
    }
    Ok((status, content))
}

/// Canjea `cugudesk://launch/<token>`. Devuelve JSON para la interfaz, sin
/// secretos: `{id, kind, login_method}` o `{error}`.
pub(crate) fn redeem(link: &str) -> String {
    match redeem_link(config::role(), link) {
        Ok(launch) => launch,
        Err(code) => json!({ "error": code }),
    }
    .to_string()
}

fn redeem_link(role: Role, link: &str) -> Result<Value, &'static str> {
    if role != Role::Technician {
        return Err("not_supported");
    }
    let token = launch::parse_link(link).ok_or("invalid_link")?;
    // Sin reintentos: el token se gasta al presentarlo.
    let (status, body) = post(
        "/api/v1/sessions/redeem",
        None,
        &json!({ "launch_token": token }),
    )
    .map_err(|_| "network")?;
    if status != 200 {
        log::warn!("launch link rejected: {}", status);
        return Err("rejected");
    }
    let redeemed = launch::parse_response(&body).ok_or("bad_response")?;
    Ok(store(redeemed))
}

fn store(redeemed: launch::Redeemed) -> Value {
    let handle = format!("{}{}", LOGIN_PREFIX, uuid::Uuid::new_v4());
    if redeemed.kind == Kind::Terminal {
        // Lo activa el menú «terminal como administrador», que aquí no se usa.
        std::env::remove_var("IS_TERMINAL_ADMIN");
    }
    let launch = json!({
        "id": redeemed.rustdesk_id,
        "kind": redeemed.kind.as_str(),
        "login_method": handle,
    });
    let grant = Grant {
        rustdesk_id: redeemed.rustdesk_id,
        kind: redeemed.kind,
        password: redeemed.password,
        report: Arc::new(Report::new(redeemed.session_id, redeemed.report_token)),
    };
    GRANTS.lock().unwrap().insert(handle.clone(), grant);
    std::thread::spawn(move || {
        std::thread::sleep(GRANT_TTL);
        // No se llegó a abrir la ventana (p. ej., ya había una con ese equipo).
        let unused = GRANTS.lock().unwrap().remove(&handle);
        if let Some(grant) = unused {
            grant.report.ended();
        }
    });
    launch
}

/// Puerta única de las conexiones salientes. El técnico solo conecta con un
/// permiso del backend, que ya ha comprobado y auditado la petición. El agente
/// no pasa por aquí con permisos: es de solo entrada y RustDesk ya lo impide.
pub(crate) fn authorize(
    role: Role,
    login_method: &str,
    id: &str,
    conn_type: ConnType,
) -> ResultType<Option<Grant>> {
    if role != Role::Technician {
        return Ok(None);
    }
    if !login_method.starts_with(LOGIN_PREFIX) {
        bail!("Connections must be started from the support console");
    }
    let grant = GRANTS.lock().unwrap().remove(login_method);
    let Some(grant) = grant else {
        bail!("The connection permit was already used or has expired");
    };
    let expected = match grant.kind {
        Kind::RemoteDesktop => ConnType::DEFAULT_CONN,
        Kind::FileTransfer => ConnType::FILE_TRANSFER,
        Kind::Terminal => ConnType::TERMINAL,
    };
    if grant.rustdesk_id != id || expected != conn_type {
        bail!("The connection permit is for another device or connection type");
    }
    Ok(Some(grant))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn permit(kind: Kind, password: Option<&str>) -> String {
        let launch = store(launch::Redeemed {
            session_id: "0190a5b2-7c1e-7d4a-9b3f-1c2d3e4f5a6b".to_owned(),
            rustdesk_id: "123456789".to_owned(),
            kind,
            report_token: "r".repeat(43),
            password: password.map(str::to_owned),
        });
        // Lo que ve Dart no contiene secretos.
        let text = launch.to_string();
        assert!(!text.contains("ejemplo") && !text.contains("rrrr"), "{}", text);
        launch["login_method"].as_str().unwrap().to_owned()
    }

    #[test]
    fn a_permit_works_once() {
        let handle = permit(Kind::RemoteDesktop, Some("ejemplo"));
        let grant = authorize(Role::Technician, &handle, "123456789", ConnType::DEFAULT_CONN)
            .unwrap()
            .unwrap();
        assert_eq!(grant.password(), "ejemplo");
        assert_eq!(grant.login_method(), "one-time");
        assert!(authorize(Role::Technician, &handle, "123456789", ConnType::DEFAULT_CONN).is_err());
    }

    #[test]
    fn attended_permits_ask_for_approval() {
        let handle = permit(Kind::Terminal, None);
        let grant = authorize(Role::Technician, &handle, "123456789", ConnType::TERMINAL)
            .unwrap()
            .unwrap();
        assert_eq!(grant.password(), "");
        assert_eq!(grant.login_method(), "request-approval");
    }

    #[test]
    fn a_permit_is_bound_to_device_and_kind() {
        for (id, conn_type) in [
            ("987654321", ConnType::FILE_TRANSFER),
            ("123456789@evil.example?key=x", ConnType::FILE_TRANSFER),
            ("123456789", ConnType::DEFAULT_CONN),
            ("123456789", ConnType::PORT_FORWARD),
        ] {
            let handle = permit(Kind::FileTransfer, Some("ejemplo"));
            assert!(authorize(Role::Technician, &handle, id, conn_type).is_err());
        }
    }

    #[test]
    fn the_technician_cannot_connect_without_a_permit() {
        for method in ["", "one-time", "request-approval", "cugu:", "cugu:inventado"] {
            assert!(authorize(Role::Technician, method, "123456789", ConnType::DEFAULT_CONN).is_err());
        }
    }

    #[test]
    fn only_the_technician_redeems_and_only_launch_links() {
        let link = format!("cugudesk://launch/{}", "t".repeat(43));
        assert_eq!(redeem_link(Role::Agent, &link).unwrap_err(), "not_supported");
        assert_eq!(
            redeem_link(Role::Technician, "cugudesk://123456789?password=x").unwrap_err(),
            "invalid_link"
        );
    }
}
