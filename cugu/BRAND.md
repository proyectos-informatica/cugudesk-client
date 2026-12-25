# Identidad visual de Lomira

Definición oficial para el parche P7, que sustituirá los iconos, imágenes y textos de RustDesk.
Hasta entonces el programa se llama Lomira, pero conserva los iconos de RustDesk: no se distribuye.

## Colores

| Uso | Color | Valor |
|---|---|---|
| Fondo principal | Azul marino oscuro | `#0F172A` |
| Trazos del símbolo y texto | Blanco puro | `#FFFFFF` |
| Acento y nodo central | Cian eléctrico | `#06B6D4` |

Contraste (WCAG): blanco sobre azul marino 17,9:1; cian sobre azul marino 7,4:1; blanco sobre cian 2,4:1.
Por eso el texto sobre un botón cian va en azul marino, nunca en blanco.

## Tipografías

- **Inter:** títulos y cuerpo.
- **JetBrains Mono:** códigos y números, como el ID del equipo o la contraseña temporal.

Las dos tienen licencia SIL OFL 1.1. Los archivos irán dentro del programa junto con su licencia, sin
descargarse de ningún servicio al ejecutarse.

## Símbolo

Icono geométrico plano 2D: arcos blancos entrelazados con un punto cian en el centro, sobre `#0F172A`.
Sin degradados, sombras ni relieve.

## Archivos que sustituye P7

Todos saldrán de un único SVG maestro.

| Plataforma | Archivos |
|---|---|
| Windows | `res/icon.ico`, `res/tray-icon.ico`, `flutter/windows/runner/resources/app_icon.ico`, `flutter/windows/runner/Runner.rc` |
| Interfaz | `flutter/assets/icon.svg`, pantalla de bienvenida y página «Acerca de» |
| Android | `flutter/android/app/src/main/res/mipmap-*`, icono adaptable, icono de notificación y `applicationId` |
| iOS y macOS | `flutter/ios/Runner/Assets.xcassets` y el icono de `flutter/macos` |

«Acerca de» conservará la mención a RustDesk, la licencia AGPL-3.0 y el enlace al código fuente.
