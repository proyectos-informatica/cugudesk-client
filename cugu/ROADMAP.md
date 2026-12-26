# Hoja de ruta

## Fases

| Fase | Qué incluye | Requisito |
|---|---|---|
| 1 | Windows x64, `technician` y `agent`, sin firma | — |
| 2 | Marca (P7), firma de Windows | Cuenta de firma |
| 3 | `technician` en Android arm64 (APK) | Windows validado; clave de firma propia |
| 4 | `agent` en Linux, con y sin entorno gráfico | — |
| 5 | `technician` en iOS; macOS | Cuenta de Apple Developer |

## Pendiente

- [ ] **Acciones con Node.js 20.** GitHub avisa de que `actions/checkout` (v4) y `KyleMayes/install-llvm-action`
  (v2.0.9) usan una versión retirada y las fuerza a Node.js 24. Hoy funcionan. Hay que pasar a una versión que
  declare Node.js 24, fijada por SHA, tras leer sus cambios. De `checkout` ya existe (v7); de
  `install-llvm-action` v2.0.9 es la última y sigue en Node.js 20, así que habrá que esperar o descargar LLVM
  directamente con su hash. Se cierra cuando la compilación pasa en verde sin el
  aviso y `check.py` sigue exigiendo el SHA.
- [ ] **Política de privacidad propia. Bloquea la distribución a clientes.** Hay que publicarla en una dirección
  `https` estable y enlazarla en la app: en «Acerca de» y en el instalador de escritorio, y en los ajustes del
  móvil, que todavía enlazan a la de RustDesk. Google Play y App Store también la exigen. Se cierra cuando los
  enlaces funcionan y no queda ninguno a `rustdesk.com/privacy.html`.

## Móvil para técnicos

Preparado ya:

- El canje, el permiso de un uso y la contraseña en memoria están en Rust, comunes a todas las plataformas.
- `lomira://launch/<token>` abre en el móvil la página de la sesión, en lugar de una ventana.
- Android registra el esquema `lomira`.
- En `build-release.yml` cada plataforma es un trabajo aparte que parte de `bridge`. Android se añade como
  `android`, con `CUGU_ROLE: technician`, sin secretos; la firma va en otro trabajo y otro entorno.

Falta, y hay que probarlo en un teléfono:

- **Enlaces interceptados:** otra app puede registrar `lomira://`. El token es de un uso, dura 60 segundos y
  exige la misma IP, pero conviene pasar a App Links y Universal Links (`https`) verificados.
- **Cambio de red:** el canje exige la misma IP que la consola. Si se abre la consola en el mismo móvil
  funciona; si se pasa de wifi a datos entre medias, se rechaza. No se relaja: se vuelve a pedir.
- **Fin de sesión:** al quitar la app de recientes, `close_all_sessions` cierra las sesiones sin avisar al
  backend, y constarían abiertas hasta caducar. Hay que enviar ahí el aviso de fin (P6).
- **Permisos de Android:** el técnico no se deja controlar, así que sobran los de accesibilidad, captura de
  pantalla, arranque automático y ventana flotante.
- **Identificador de la app:** `applicationId` sigue siendo el de RustDesk; se cambia antes del primer APK,
  porque después impediría actualizar.

## Varios monitores

P1 a P6 no lo cambian. En escritorio, abrir otro monitor en una pestaña o ventana usa
`session_add_existed`, que se suma a la sesión autorizada sin pedir otro permiso. En el móvil, el selector
usa `session_switch_display`. El aviso de fin solo se envía al cerrar la última ventana de la sesión.
`check.py` vigila que siga siendo así.

## Servidores

**Windows Server:** `agent` conserva el servicio de sistema de RustDesk (`--silent-install`,
`--install-service`), que arranca con el equipo y funciona sin nadie conectado. Falta probarlo en cada
versión de Windows Server que se use. Sin monitor ni pantalla virtual puede no haber imagen: el
controlador de pantalla virtual (`usbmmidd`) no se incluye todavía, y se añadirá firmado y con hash fijado.

**Linux sin entorno gráfico:** el código de RustDesk 1.5.5 no trae ninguna opción para crear un escritorio
donde no lo hay. Hay dos caminos, a decidir en la fase 4:

- **Terminal:** ya es uno de los tipos del canje y no necesita pantalla. Es la opción preferente; hay que
  comprobar que el servicio funciona sin entorno gráfico.
- **Escritorio virtual:** instalar en el servidor Xorg con el controlador `dummy` y un escritorio ligero.
  Añade superficie de ataque, así que solo para los servidores que lo necesiten.
