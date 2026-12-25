//! Reglas de la configuración de compilación. Las usan `build.rs` y los tests.

type Check = Result<(), &'static str>;

/// Clave de los servidores públicos de RustDesk: con ella el cliente no usaría los nuestros.
const RUSTDESK_PUBLIC_KEY: &str = "OeVuKk5nlHiXp+APNn0Y3pC1Iwpwn44JGqrQCsWqmBw=";

pub fn role(value: &str) -> Check {
    match value {
        "technician" | "agent" => Ok(()),
        _ => Err("debe ser technician o agent"),
    }
}

/// Nombre DNS completo en minúsculas, sin puerto, IP ni comodines.
pub fn host(value: &str) -> Check {
    let labels: Vec<&str> = value.split('.').collect();
    let valid_label = |l: &&str| {
        !l.is_empty()
            && l.len() <= 63
            && !l.starts_with('-')
            && !l.ends_with('-')
            && l.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    };
    if value.len() > 253 || labels.len() < 2 || !labels.iter().all(|l| valid_label(l)) {
        return Err("debe ser un nombre DNS completo en minúsculas, sin puerto");
    }
    if labels[labels.len() - 1].bytes().all(|b| b.is_ascii_digit()) {
        return Err("no puede ser una dirección IP");
    }
    if value == "rustdesk.com" || value.ends_with(".rustdesk.com") {
        return Err("no puede ser un servidor público de RustDesk");
    }
    Ok(())
}

/// Contenido de `id_ed25519.pub`: 32 bytes en base64 canónico.
pub fn public_key(value: &str) -> Check {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let bytes = value.as_bytes();
    // La clave privada (64 bytes) ocupa 88 caracteres: nunca pasa este control.
    if bytes.len() != 44 || bytes[43] != b'=' {
        return Err("debe ser una clave pública Ed25519 de 32 bytes en base64");
    }
    let mut last = 0;
    for b in &bytes[..43] {
        last = ALPHABET
            .iter()
            .position(|a| a == b)
            .ok_or("contiene caracteres que no son base64")?;
    }
    if last % 4 != 0 {
        return Err("no es base64 canónico");
    }
    if value == RUSTDESK_PUBLIC_KEY {
        return Err("es la clave de los servidores públicos de RustDesk");
    }
    Ok(())
}

/// `https://host[:puerto]`, sin ruta, usuario ni consulta.
pub fn api_origin(value: &str) -> Check {
    let rest = value
        .strip_prefix("https://")
        .ok_or("debe empezar por https://")?;
    let mut parts = rest.splitn(2, ':');
    host(parts.next().unwrap_or_default())?;
    match parts.next() {
        None => Ok(()),
        Some(port) if port.starts_with(|c: char| ('1'..='9').contains(&c)) && port.bytes().all(|b| b.is_ascii_digit()) && port.parse::<u16>().is_ok() => Ok(()),
        Some(_) => Err("el puerto no es válido"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_only_accepts_full_dns_names() {
        for ok in ["hbbs.example.com", "a-1.example.invalid"] {
            assert!(host(ok).is_ok(), "{}", ok);
        }
        for bad in [
            "", "localhost", "192.0.2.1", "hbbs.example.com:21116", "HBBS.example.com", "*.example.com",
            "hbbs..com", "-a.example.com", "a@b.example.com", "hbbs.example.com/x", "hbbs.example.com,key=x",
            "rustdesk.com", "rs-ny.rustdesk.com", "a b.example.com", "2001:db8::1",
        ] {
            assert!(host(bad).is_err(), "{}", bad);
        }
    }

    #[test]
    fn public_key_rejects_private_and_foreign_keys() {
        assert!(public_key(&format!("{}=", "A".repeat(43))).is_ok());
        assert!(public_key("").is_err());
        assert!(public_key(&"A".repeat(88)).is_err());
        assert!(public_key(&format!("{}B=", "A".repeat(42))).is_err());
        assert!(public_key(&format!("{}-=", "A".repeat(42))).is_err());
        assert!(public_key(RUSTDESK_PUBLIC_KEY).is_err());
    }

    #[test]
    fn api_origin_requires_https_and_nothing_else() {
        for ok in ["https://api.example.com", "https://api.example.com:8443"] {
            assert!(api_origin(ok).is_ok(), "{}", ok);
        }
        for bad in [
            "", "http://api.example.com", "https://", "https://api.example.com/", "https://api.example.com/v1",
            "https://user@api.example.com", "https://api.example.com:0", "https://api.example.com:99999",
            "https://api.example.com:", "https://api.example.com:+80", "https://api.example.com?x=1",
        ] {
            assert!(api_origin(bad).is_err(), "{}", bad);
        }
    }
}
