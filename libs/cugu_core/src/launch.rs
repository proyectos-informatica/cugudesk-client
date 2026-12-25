//! P3 y P4: lectura estricta del enlace y de la respuesta del canje.
//! Los tipos con secretos no implementan `Debug` a propósito.

use serde_derive::Deserialize;

const LINK_PREFIX: &str = "lomira://launch/";
const TOKEN_LEN: usize = 43;

fn is_token(value: &str) -> bool {
    value.len() == TOKEN_LEN && value.bytes().all(is_url_safe)
}

fn is_url_safe(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'-' || b == b'_'
}

/// Token de `lomira://launch/<token>`. Cualquier otra forma se rechaza.
pub fn parse_link(link: &str) -> Option<&str> {
    link.strip_prefix(LINK_PREFIX).filter(|token| is_token(token))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    RemoteDesktop,
    FileTransfer,
    Terminal,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::RemoteDesktop => "remote_desktop",
            Kind::FileTransfer => "file_transfer",
            Kind::Terminal => "terminal",
        }
    }
}

#[derive(PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Mode {
    Attended,
    Unattended,
}

#[derive(Deserialize)]
struct Response {
    session_id: String,
    rustdesk_id: String,
    mode: Mode,
    kind: Kind,
    report_token: String,
    password: Option<String>,
}

pub struct Redeemed {
    pub session_id: String,
    pub rustdesk_id: String,
    pub kind: Kind,
    pub report_token: String,
    /// Solo en modo desatendido.
    pub password: Option<String>,
}

/// `None` si algo no cuadra. No se explica qué: el cuerpo lleva secretos.
pub fn parse_response(body: &[u8]) -> Option<Redeemed> {
    let r: Response = serde_json::from_slice(body).ok()?;
    let password_matches_mode = match r.mode {
        Mode::Attended => r.password.is_none(),
        Mode::Unattended => r.password.as_ref().map_or(false, |p| !p.is_empty()),
    };
    // El id acaba en una URL y el rustdesk_id en la conexión: `id@servidor` cambiaría de servidor.
    let valid = password_matches_mode
        && is_uuid(&r.session_id)
        && (1..=64).contains(&r.rustdesk_id.len())
        && r.rustdesk_id.bytes().all(is_url_safe)
        && is_token(&r.report_token);
    if !valid {
        return None;
    }
    Some(Redeemed {
        session_id: r.session_id,
        rustdesk_id: r.rustdesk_id,
        kind: r.kind,
        report_token: r.report_token,
        password: r.password,
    })
}

fn is_uuid(value: &str) -> bool {
    value.len() == 36
        && value.bytes().enumerate().all(|(i, b)| match i {
            8 | 13 | 18 | 23 => b == b'-',
            _ => b.is_ascii_hexdigit(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    #[test]
    fn only_the_launch_link_is_accepted() {
        let token = format!("{}-_", "aZ9".repeat(14))[..43].to_owned();
        assert_eq!(parse_link(&format!("lomira://launch/{}", token)), Some(token.as_str()));
        for bad in [
            String::new(),
            "lomira://".to_owned(),
            "lomira://launch/".to_owned(),
            "lomira://123456789?password=x".to_owned(),
            "lomira://connect/123456789?key=x".to_owned(),
            "lomira://config/abc".to_owned(),
            format!("rustdesk://launch/{}", token),
            format!("lomira://launch/{}/", token),
            format!("rustdesk://launch/{}", token),
            format!("lomira://launch/{}?server=evil.example", token),
            format!("lomira://launch/{}x", token),
            format!("lomira://launch/{}", &token[1..]),
            format!("lomira://launch/{}.", &token[1..]),
            format!(" lomira://launch/{}", token),
            format!("--connect lomira://launch/{}", token),
        ] {
            assert_eq!(parse_link(&bad), None, "{}", bad);
        }
    }

    fn response(changes: Value) -> Vec<u8> {
        let mut body = json!({
            "session_id": "0190a5b2-7c1e-7d4a-9b3f-1c2d3e4f5a6b",
            "rustdesk_id": "123456789",
            "mode": "unattended",
            "kind": "remote_desktop",
            "report_token": "r".repeat(43),
            "password": "ejemplo",
        });
        for (k, v) in changes.as_object().unwrap() {
            body[k.as_str()] = v.clone();
        }
        serde_json::to_vec(&body).unwrap()
    }

    #[test]
    fn valid_responses() {
        let r = parse_response(&response(json!({}))).unwrap();
        assert_eq!(r.password.as_deref(), Some("ejemplo"));
        assert_eq!(r.kind, Kind::RemoteDesktop);
        let r = parse_response(&response(json!({"mode": "attended", "password": null, "kind": "terminal"}))).unwrap();
        assert!(r.password.is_none());
        assert_eq!(r.kind, Kind::Terminal);
        // El backend puede añadir campos sin romper el cliente.
        assert!(parse_response(&response(json!({"nuevo": 1}))).is_some());
    }

    #[test]
    fn invalid_responses() {
        for changes in [
            json!({"rustdesk_id": "123@evil.example"}),
            json!({"rustdesk_id": ""}),
            json!({"rustdesk_id": "1".repeat(65)}),
            json!({"session_id": "../sessions"}),
            json!({"session_id": "0190a5b2/7c1e-7d4a-9b3f-1c2d3e4f5a6b"}),
            json!({"report_token": "corto"}),
            json!({"kind": "rdp"}),
            json!({"mode": "otro"}),
            json!({"mode": "attended"}),
            json!({"password": null}),
            json!({"password": ""}),
        ] {
            assert!(parse_response(&response(changes.clone())).is_none(), "{}", changes);
        }
        assert!(parse_response(b"<html>").is_none());
    }
}
