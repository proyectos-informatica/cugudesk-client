#!/usr/bin/env python3
"""Comprobaciones del repositorio que no necesitan compilar.

Uso: python cugu/check.py [--tag client-vX.Y.Z-N]
"""
import argparse
import hashlib
import re
import subprocess
import sys
from pathlib import Path

# Inter 4.1 y JetBrains Mono 2.304, de sus publicaciones oficiales.
FONTS = {
    "Inter-Regular.ttf": "40d692fce188e4471e2b3cba937be967878f631ad3ebbbdcd587687c7ebe0c82",
    "Inter-Medium.ttf": "97ad806f526e41546d46365bb3a393145f75b7b1568913db74549ad8b8dba872",
    "Inter-Bold.ttf": "288316099b1e0a47a4716d159098005eef7c0066921f34e3200393dbdb01947f",
    "JetBrainsMono-Regular.ttf": "a0bf60ef0f83c5ed4d7a75d45838548b1f6873372dfac88f71804491898d138f",
    "JetBrainsMono-Bold.ttf": "5590990c82e097397517f275f430af4546e1c45cff408bde4255dad142479dcb",
}

ROOT = Path(__file__).resolve().parent.parent
errors = []


def git(*args):
    return subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True, text=True, encoding="utf-8").stdout


def read(path):
    return (ROOT / path).read_text(encoding="utf-8")


def require(condition, message):
    if not condition:
        errors.append(message)


def check_base(tag):
    base = dict(line.split("=", 1) for line in read("cugu/base.env").splitlines() if line and not line.startswith("#"))
    version = re.search(r'^version = "(.+)"$', read("Cargo.toml"), re.M).group(1)
    require(version == base["RUSTDESK_VERSION"], f"Cargo.toml es {version}, no {base['RUSTDESK_VERSION']}")
    submodule = git("ls-files", "-s", "libs/hbb_common").split()[1]
    require(submodule == base["HBB_COMMON_COMMIT"], f"hbb_common está en {submodule}")
    is_ancestor = subprocess.run(["git", "merge-base", "--is-ancestor", base["RUSTDESK_COMMIT"], "HEAD"], cwd=ROOT, capture_output=True)
    require(is_ancestor.returncode == 0, "HEAD no parte del commit de RustDesk fijado")
    if tag:
        pattern = rf"client-v{re.escape(base['RUSTDESK_VERSION'])}-[1-9][0-9]*"
        require(re.fullmatch(pattern, tag), f"el tag debe ser client-v{base['RUSTDESK_VERSION']}-N")


def check_workflows():
    files = sorted((ROOT / ".github/workflows").glob("*.y*ml"))
    require([f.name for f in files] == ["build-release.yml"], "solo debe existir build-release.yml")
    for file in files:
        text = file.read_text(encoding="utf-8")
        for uses in re.findall(r"^\s*(?:-\s*)?uses:\s*(\S+)", text, re.M):
            require(re.fullmatch(r"[\w./-]+@[0-9a-f]{40}", uses), f"{file.name}: {uses} no está fijada por SHA")
        require("secrets." not in text and "secrets:" not in text, f"{file.name}: usa secretos")
        for command in ("cargo test --locked -p cugu_core", 'cargo test --locked --release --lib --features "$features"\n', "flutter test --no-pub"):
            require(command in text, f"{file.name}: ya no se ejecuta «{command.strip()}»")
        require("pull_request_target" not in text, f"{file.name}: pull_request_target da permisos a código ajeno")
        require(re.search(r"^permissions:\n  contents: read\n", text, re.M), f"{file.name}: faltan permisos mínimos")


def check_secrets():
    """Solo lo que añadimos sobre RustDesk: su código trae claves públicas y ejemplos."""
    rules = {
        "clave privada": r"-----BEGIN [A-Z ]*PRIVATE KEY",
        "clave Ed25519 privada": r"(?<![A-Za-z0-9+/])[A-Za-z0-9+/]{86}==",
        "token de GitHub": r"\bgh[pousr]_[A-Za-z0-9]{30,}|\bgithub_pat_",
        "IP privada": r"\b(?:10\.\d{1,3}|192\.168|172\.(?:1[6-9]|2\d|3[01]))\.\d{1,3}\.\d{1,3}\b",
    }
    base = re.search(r"RUSTDESK_COMMIT=(\w+)", read("cugu/base.env")).group(1)
    git("add", "--intent-to-add", ".")
    for line in git("diff", "--unified=0", base).splitlines():
        if line.startswith("+") and not line.startswith("+++"):
            for name, rule in rules.items():
                require(not re.search(rule, line), f"posible {name} en una línea añadida")
    for path in git("ls-files").splitlines():
        name = path.rsplit("/", 1)[-1]
        forbidden = name.startswith("id_ed25519") or (name.startswith(".env") and name != ".env.example") or name == "custom.txt"
        require(not forbidden, f"archivo no permitido: {path}")


def check_patches():
    """Lo que ya no debe estar en el código, aunque compile."""
    dart = read("flutter/lib/common.dart")
    require("urlLinkToCmdArgs" not in dart, "P3: ha vuelto el lector de enlaces de RustDesk")
    require("initialLink: $" not in dart and "uri was received" not in dart, "P3: se escribe el enlace en el registro")
    require("launch args" not in read("flutter/lib/main.dart"), "P3: se escriben los argumentos en el registro")
    windows = read("src/platform/windows.rs")
    require("get_custom_server_from_string" not in windows, "P2: el nombre del .exe vuelve a fijar el servidor")
    common = read("src/common.rs")
    require("custom.txt\")" not in common, "P1: se vuelve a leer custom.txt")
    require("admin.rustdesk.com\".to_owned()" not in common, "P1: ha vuelto el servidor de API de RustDesk")
    launch = read("src/cugu_launch.rs")
    for call in [".https_only(true)", "Policy::none()", ".use_rustls_tls()"]:
        require(call in launch, f"P4: falta {call}")
    require("danger_accept" not in launch, "P4: se aceptan certificados no válidos")
    require('scheme="lomira"' in read("flutter/android/app/src/main/AndroidManifest.xml"), "P3: Android no abre lomira://")
    check_monitors()
    check_brand()
    check_home()


def function(source, name):
    """Cuerpo de una función de Rust sin sangría."""
    match = re.search(rf"^pub fn {name}\(.*?^}}", source, re.M | re.S)
    require(match, f"no se encuentra {name}")
    return match.group(0) if match else ""


def luminance(color):
    channels = [int(color[i : i + 2], 16) / 255 for i in (0, 2, 4)]
    channels = [c / 12.92 if c <= 0.03928 else ((c + 0.055) / 1.055) ** 2.4 for c in channels]
    return 0.2126 * channels[0] + 0.7152 * channels[1] + 0.0722 * channels[2]


def contrast(a, b):
    high, low = sorted((luminance(a), luminance(b)), reverse=True)
    return (high + 0.05) / (low + 0.05)


def check_brand():
    """P7: colores oficiales y legibles, tipografías intactas y ningún icono de RustDesk."""
    dart = read("flutter/lib/common.dart")
    colors = dict(re.findall(r"static const Color (\w+) = Color\(0xFF([0-9A-F]{6})\);", dart))
    require(colors.get("navy") == "0F172A" and colors.get("cyan") == "06B6D4", "P7: colores no oficiales")
    for text, background, minimum in [("FFFFFF", "accent", 4.5), ("FFFFFF", "button", 3), ("0F172A", "cyan", 4.5), ("FFFFFF", "navy", 4.5)]:
        require(contrast(text, colors[background]) >= minimum, f"P7: el texto sobre {background} no se lee bien")
    for name, digest in FONTS.items():
        require(hashlib.sha256((ROOT / "flutter/assets" / name).read_bytes()).hexdigest() == digest, f"P7: {name} no es la oficial")
    for name in ("OFL-Inter.txt", "OFL-JetBrainsMono.txt"):
        require((ROOT / "flutter/assets" / name).exists(), f"P7: falta la licencia {name}")
    base = re.search(r"RUSTDESK_COMMIT=(\w+)", read("cugu/base.env")).group(1)
    icons = [":(glob)res/*.ico", ":(glob)res/*icon*.png", ":(glob)res/*x*.png", "flutter/assets/icon.svg", "flutter/windows/runner/resources", ":(glob)flutter/android/app/src/main/res/mipmap-*/*.png", "flutter/ios/Runner/Assets.xcassets/AppIcon.appiconset/*.png", "flutter/macos/Runner/AppIcon.icns"]
    changed = set(git("diff", "--name-only", base, "--", *icons).splitlines())
    same = [path for path in git("ls-files", "--", *icons).splitlines() if path not in changed]
    require(not same, f"P7: siguen siendo de RustDesk: {', '.join(same)}")


def check_home():
    """P7b: ni conexión a mano ni restos visuales de RustDesk, y siempre los enlaces que exige la AGPL."""
    home = read("flutter/lib/desktop/pages/desktop_home_page.dart")
    require("ConnectionPage(" not in home, "P7b: vuelve el campo para escribir un ID")
    require("LinearGradient" not in home, "P7b: vuelve el aviso degradado de RustDesk")
    require("canOpenLinks: !isWindows || bind.mainIsInstalled()" in home, "P7b: «listo» sin comprobar que está instalado")
    require("warning: buildPresetPasswordWarning()" in home, "P7b: falta la alerta de contraseña preestablecida")
    require("bind.mainOnMainWindowClose()" in home, "P7b: nadie atiende el cierre de la ventana")
    widgets = read("flutter/lib/common/widgets/lomira_home.dart")
    require("'https://rustdesk.com'" in widgets and "kSourceCodeUrl" in widgets, "P7b: faltan los enlaces de la AGPL")
    require(len(re.findall(r"\bLomiraLegal\(tr:", widgets)) == 2, "P7b: las dos pantallas deben mostrar los enlaces de la AGPL")
    require("bind." not in re.sub(r"//.*", "", widgets), "P7b: los widgets deben poder probarse sin Rust")


def check_monitors():
    """Abrir otro monitor se suma a la sesión autorizada: ni pide otro permiso ni la da por terminada."""
    flutter = read("src/flutter.rs")
    require("cugu_launch::authorize" in function(flutter, "session_add"), "P4: session_add no pide permiso")
    require("cugu_launch" not in function(flutter, "session_add_existed"), "abrir otro monitor pediría otro permiso")
    close = function(read("src/flutter_ffi.rs"), "session_close")
    guard, report = close.find("remove_session_by_session_id"), close.find("report.ended()")
    require(0 < guard < report, "P6: el fin se enviaría sin comprobar si queda otra ventana")
    toolbar = read("flutter/lib/desktop/widgets/remote_toolbar.dart") + read("flutter/lib/mobile/pages/remote_page.dart")
    require("openMonitorInNewTabOrWindow(" in toolbar and "openMonitorInTheSameTab(" in toolbar, "falta el selector de monitores")


parser = argparse.ArgumentParser()
parser.add_argument("--tag", default="")
args = parser.parse_args()
check_base(args.tag)
check_workflows()
check_secrets()
check_patches()
for error in errors:
    print(f"ERROR {error}")
print("cugu/check.py:", "con errores" if errors else "correcto")
sys.exit(1 if errors else 0)
