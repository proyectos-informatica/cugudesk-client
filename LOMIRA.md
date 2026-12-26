# Lomira

Versión modificada de [RustDesk](https://github.com/rustdesk/rustdesk) 1.5.5, con la misma licencia
([AGPL-3.0](LICENCE)). No es un producto de RustDesk ni cuenta con su respaldo.

De momento solo se compila para Windows x64 y sin firma: es para pruebas, no para distribuir.

Más información: [identidad visual](cugu/BRAND.md) y [hoja de ruta](cugu/ROADMAP.md) (móvil, varios monitores y servidores).

## Variantes

| Variante | Uso | Conexiones |
|---|---|---|
| `technician` | Técnicos | Solo salientes, y solo desde un enlace `lomira://launch/<token>` |
| `agent` | Equipos | Solo entrantes; no conoce la dirección de la API |

## Configuración

Este repositorio no contiene servidores, claves ni credenciales. La compilación los toma de variables
de entorno y falla si falta alguno o no es válido:

| Variable | Ejemplo |
|---|---|
| `CUGU_ROLE` | `technician` o `agent` |
| `CUGU_RENDEZVOUS_SERVER` | `hbbs.example.com` |
| `CUGU_RELAY_SERVER` | `hbbr.example.com` |
| `CUGU_SERVER_PUBLIC_KEY` | contenido de `id_ed25519.pub`; nunca `id_ed25519` |
| `CUGU_API_ORIGIN` | `https://api.example.com`, sin ruta |

En GitHub se definen como **variables**, no como secretos: van dentro del programa y cualquiera que lo
tenga puede leerlas. Por la misma razón aparecen en los registros de la compilación.

## Cambios sobre RustDesk

| # | Qué cambia | Dónde |
|---|---|---|
| P1 | Configuración dentro del binario; se ignora `custom.txt` y no hay servidor de API de RustDesk | `libs/cugu_core`, `src/common.rs` |
| P2 | Ni el nombre del `.exe` ni `--config` cambian el servidor | `src/platform/windows.rs`, `src/core_main.rs` |
| P3 | Solo se acepta el enlace de lanzamiento; ni contraseñas ni conexiones por línea de comandos | `flutter/lib/common.dart`, `src/core_main.rs` |
| P4 | Canje por HTTPS verificado, sin redirecciones; el técnico necesita un permiso para cada conexión | `src/cugu_launch.rs`, `src/flutter.rs` |
| P5 | La contraseña del canje solo está en memoria, no se guarda y no llega a Dart | `src/client.rs`, `src/client/login_method.rs` |
| P6 | Aviso de inicio y fin al backend | `src/ui_session_interface.rs`, `src/flutter_ffi.rs` |
| P7 | Iconos, colores, tipografías y textos de Lomira | `cugu/brand`, `flutter/lib/common.dart`, `res` |
| P7b | Pantallas principales propias en escritorio | `flutter/lib/common/widgets/lomira_home.dart`, `flutter/lib/desktop/pages/desktop_home_page.dart` |

No se incluyen el controlador de impresora, el de pantalla virtual ni la ventana del modo privacidad.

## Comprobar

```sh
python cugu/check.py            # base, acciones, secretos y parches
CUGU_ROLE=technician CUGU_RENDEZVOUS_SERVER=hbbs.example.invalid CUGU_RELAY_SERVER=hbbr.example.invalid \
CUGU_SERVER_PUBLIC_KEY=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA= CUGU_API_ORIGIN=https://api.example.invalid \
cargo test --locked -p cugu_core
```

El workflow `build-release.yml` compila en cada pull request con valores de prueba. Un tag
`client-v1.5.5-N` sobre `main` compila con las variables del repositorio y deja una release en borrador.
