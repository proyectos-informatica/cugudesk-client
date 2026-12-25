//! P1: configuración fijada al compilar. Sustituye a `custom.txt`.

use serde_json::{json, Value};
use std::collections::HashMap;

pub const APP_NAME: &str = "CuguDesk";
pub const RENDEZVOUS_SERVER: &str = env!("CUGU_RENDEZVOUS_SERVER");
pub const RELAY_SERVER: &str = env!("CUGU_RELAY_SERVER");
pub const SERVER_PUBLIC_KEY: &str = env!("CUGU_SERVER_PUBLIC_KEY");
/// Vacío en el agente.
pub const API_ORIGIN: &str = env!("CUGU_API_ORIGIN");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Solo conexiones salientes, y solo las autorizadas por el backend.
    Technician,
    /// Solo conexiones entrantes.
    Agent,
}

pub fn role() -> Role {
    match env!("CUGU_ROLE") {
        "technician" => Role::Technician,
        _ => Role::Agent,
    }
}

/// Mismo formato que el `custom.txt` de RustDesk. Lo que va en
/// `override-settings` gana siempre y el usuario no puede guardarlo.
pub fn custom_client(role: Role) -> HashMap<String, Value> {
    let mut settings = json!({
        "custom-rendezvous-server": RENDEZVOUS_SERVER,
        "relay-server": RELAY_SERVER,
        "key": SERVER_PUBLIC_KEY,
        "api-server": "",
        "allow-insecure-tls-fallback": "N",
        "allow-websocket": "N",
        "allow-auto-update": "N",
        "enable-check-update": "N",
        "allow-remote-config-modification": "N",
        "direct-server": "N",
        "enable-lan-discovery": "N",
        "allow-deep-link-password": "N",
        "allow-deep-link-server-settings": "N",
        "hide-server-settings": "Y",
        "hide-websocket-settings": "Y",
        "disable-group-panel": "Y",
        "disable-discovery-panel": "Y",
    });
    let conn_type = match role {
        Role::Technician => "outgoing",
        Role::Agent => {
            // Atendido: se acepta en el equipo. Desatendido: solo la contraseña que fija el RMM.
            settings["verification-method"] = json!("use-permanent-password");
            "incoming"
        }
    };
    let mut client = HashMap::new();
    client.insert("app-name".to_owned(), json!(APP_NAME));
    client.insert("conn-type".to_owned(), json!(conn_type));
    client.insert("disable-account".to_owned(), json!("Y"));
    client.insert("disable-ab".to_owned(), json!("Y"));
    client.insert("override-settings".to_owned(), settings);
    client
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn server_and_key_are_overrides_in_both_roles() {
        for role in [Role::Technician, Role::Agent] {
            let client = custom_client(role);
            let settings = &client["override-settings"];
            assert_eq!(settings["custom-rendezvous-server"], RENDEZVOUS_SERVER);
            assert_eq!(settings["relay-server"], RELAY_SERVER);
            assert_eq!(settings["key"], SERVER_PUBLIC_KEY);
            assert!(!RENDEZVOUS_SERVER.is_empty() && !RELAY_SERVER.is_empty() && !SERVER_PUBLIC_KEY.is_empty());
            // RustDesk ignora los valores que no son texto.
            assert!(settings.as_object().unwrap().values().all(Value::is_string));
            assert!(!client.contains_key("default-settings"));
        }
    }

    #[test]
    fn roles_only_allow_one_direction() {
        assert_eq!(custom_client(Role::Technician)["conn-type"], "outgoing");
        assert_eq!(custom_client(Role::Agent)["conn-type"], "incoming");
    }

    #[test]
    fn only_the_technician_knows_the_api() {
        assert_eq!(API_ORIGIN.is_empty(), role() == Role::Agent);
    }
}
