# Identidad visual de Lomira

Definición oficial. La aplica el parche P7, que sustituye los iconos, colores, tipografías y textos de RustDesk.

## Colores

| Uso | Color | Valor |
|---|---|---|
| Fondo principal | Azul marino oscuro | `#0F172A` |
| Trazos del símbolo y texto | Blanco puro | `#FFFFFF` |
| Acento y nodo central | Cian eléctrico | `#06B6D4` |

Contraste (WCAG): blanco sobre azul marino 17,9:1; cian sobre azul marino 7,4:1; blanco sobre cian 2,4:1.
Por eso el texto sobre un botón cian va en azul marino, nunca en blanco.

RustDesk usa el mismo color de acento en los dos temas y casi siempre con blanco encima. Para esos casos hay
tonos derivados, que no forman parte de la marca:

| Tono derivado | Valor | Uso |
|---|---|---|
| Cian oscuro | `#0E7490` | Botones y fondos con texto blanco (5,4:1); acento del tema claro |
| Cian medio | `#0891B2` | Botones de la barra con iconos blancos (3,7:1) |
| Superficie oscura | `#1E293B` | Tarjetas y campos del tema oscuro |

Neutros de la interfaz (P7b), de la misma familia azulada:

| Uso | Tema claro | Tema oscuro |
|---|---|---|
| Fondo | `#F8FAFC` | `#0F172A` |
| Tarjeta | `#FFFFFF` | `#1E293B` |
| Borde | `#E2E8F0` | `#334155` |
| Texto secundario | `#64748B` | `#94A3B8` |

## Pantallas principales

Están en `flutter/lib/common/widgets/lomira_home.dart`. Bordes de 1 px, esquinas redondeadas y sin sombras ni
degradados; un solo botón cian por pantalla.

- **Técnico:** barra lateral azul marino en los dos temas y una tarjeta central. No hay campo de ID ni libreta,
  porque las sesiones solo se abren desde la consola. En Windows dice «Listo» solo si está instalado: sin
  instalar, Windows no abre los enlaces `lomira://`.
- **Agente:** el ID en JetBrains Mono, con botón para copiarlo, y el estado de la conexión.
- **Las dos** enlazan siempre a RustDesk y al código fuente.

El CI dibuja estas pantallas en cada pull request y las publica como `pantallas`.

## Tipografías

- **Inter:** títulos y cuerpo.
- **JetBrains Mono:** códigos y números, como el ID del equipo o la contraseña temporal.

Las dos tienen licencia SIL OFL 1.1. Van dentro del programa junto con su licencia (`flutter/assets`), sin
descargarse de ningún servicio al ejecutarse. Son las publicaciones oficiales de Inter 4.1 y JetBrains
Mono 2.304; `check.py` comprueba sus hashes.

## Símbolo

Icono geométrico plano 2D: arcos blancos entrelazados con un punto cian en el centro, sobre `#0F172A`.
Sin degradados, sombras ni relieve.

Los arcos representan los dos equipos; el punto, la sesión que los une.

## Archivos que sustituye P7

Los iconos salen de `python cugu/brand/generate.py`. Para cambiar el símbolo se edita ese archivo, no las
imágenes.

| Plataforma | Archivos |
|---|---|
| Windows | `res/icon.ico`, `res/tray-icon.ico`, `flutter/windows/runner/resources/app_icon.ico`, `flutter/windows/runner/Runner.rc` |
| Interfaz | `flutter/assets/icon.svg`, pantalla de bienvenida y página «Acerca de» |
| Android | `flutter/android/app/src/main/res/mipmap-*`, icono adaptable, icono de notificación y nombre |
| iOS y macOS | `flutter/ios/Runner/Assets.xcassets` y el icono de `flutter/macos` |

«Acerca de» conserva la mención a RustDesk y el aviso de copyright, la licencia AGPL-3.0 y el enlace al código
fuente. Se ha quitado el enlace a la política de privacidad de RustDesk, que no cubre este programa: antes de
distribuirlo hay que publicar una propia.

Siguen siendo de RustDesk los textos e identificadores internos de Android, iOS y macOS; se cambian en la fase de
cada plataforma.
