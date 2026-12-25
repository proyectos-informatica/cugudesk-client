#!/usr/bin/env python3
"""Comprobaciones del repositorio que no necesitan compilar.

Uso: python cugu/check.py [--tag client-vX.Y.Z-N]
"""
import argparse
import re
import subprocess
import sys
from pathlib import Path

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


def function(source, name):
    """Cuerpo de una función de Rust sin sangría."""
    match = re.search(rf"^pub fn {name}\(.*?^}}", source, re.M | re.S)
    require(match, f"no se encuentra {name}")
    return match.group(0) if match else ""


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
