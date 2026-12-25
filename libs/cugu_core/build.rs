#[path = "src/validate.rs"]
mod validate;

fn input(name: &str) -> String {
    println!("cargo:rerun-if-env-changed={name}");
    std::env::var(name).unwrap_or_default()
}

// Sin valores por defecto: si falta un dato o no es válido, no hay binario.
fn check(name: &str, value: &str, rule: fn(&str) -> Result<(), &'static str>) {
    if let Err(reason) = rule(value) {
        panic!("{name}: {reason}");
    }
    println!("cargo:rustc-env={name}={value}");
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/validate.rs");
    let role = input("CUGU_ROLE");
    check("CUGU_ROLE", &role, validate::role);
    check("CUGU_RENDEZVOUS_SERVER", &input("CUGU_RENDEZVOUS_SERVER"), validate::host);
    check("CUGU_RELAY_SERVER", &input("CUGU_RELAY_SERVER"), validate::host);
    check("CUGU_SERVER_PUBLIC_KEY", &input("CUGU_SERVER_PUBLIC_KEY"), validate::public_key);
    let api = input("CUGU_API_ORIGIN");
    if role == "technician" {
        check("CUGU_API_ORIGIN", &api, validate::api_origin);
    } else {
        // El agente no canjea nada: no necesita saber dónde está la API.
        println!("cargo:rustc-env=CUGU_API_ORIGIN=");
    }
}
