#!/usr/bin/env python3
"""Genera todos los iconos de Lomira a partir de una sola geometría.

Uso: python cugu/brand/generate.py          (necesita Pillow; no hace falta para compilar)

El símbolo son dos arcos blancos que se entrelazan, con un punto cian en el centro. Cada arco se
interrumpe donde pasa por debajo del otro. En tamaños de 24 px o menos el trazo es más grueso.
"""
import math
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
NAVY, WHITE, CYAN = "#0F172A", "#FFFFFF", "#06B6D4"
RADIUS, OFFSET, GAP = 24.0, 10.5, 2.4
REGULAR, SMALL = (8.0, 6.0), (9.5, 6.0)  # (trazo, radio del punto), sobre un lienzo de 100


def arcs(stroke):
    """(centro x, ángulo inicial, ángulo final) en grados, en el sentido de las agujas del reloj."""
    crossing = math.degrees(math.acos(OFFSET / RADIUS))
    # Ángulo que ocupa el arco de encima, más el hueco, visto desde el centro del de debajo.
    half = math.degrees((stroke / 2 + GAP) / RADIUS / math.sin(math.radians(2 * crossing)))
    return [
        (50 - OFFSET, crossing + half, crossing - half + 360),  # pasa por debajo abajo
        (50 + OFFSET, 180 + crossing + half, 180 + crossing - half + 360),  # y este, arriba
    ]


def svg(background, stroke_color, dot_color, radius=22, view="0 0 100 100"):
    stroke, dot = REGULAR
    parts = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{view}">']
    if background:
        parts.append(f'<rect width="100" height="100" rx="{radius}" fill="{background}"/>')
    for cx, start, end in arcs(stroke):
        x1, y1, x2, y2 = (f(math.radians(a)) * RADIUS + c for a in (start, end) for f, c in ((math.cos, cx), (math.sin, 50)))
        parts.append(f'<path d="M{x1:.2f} {y1:.2f}A{RADIUS:g} {RADIUS:g} 0 1 1 {x2:.2f} {y2:.2f}" fill="none" stroke="{stroke_color}" stroke-width="{stroke:g}"/>')
    parts.append(f'<circle cx="50" cy="50" r="{dot:g}" fill="{dot_color}"/></svg>\n')
    return "".join(parts)


def draw(size, background=NAVY, shape="rounded", scale=1.0, stroke_color=WHITE, dot_color=CYAN):
    """Imagen RGBA. shape: rounded, square o circle. scale: tamaño del símbolo."""
    over = max(4, math.ceil(1024 / size))
    big = size * over
    image = Image.new("RGBA", (big, big), (0, 0, 0, 0))
    pen = ImageDraw.Draw(image)
    if background:
        radius = {"rounded": 0.22, "square": 0, "circle": 0.5}[shape] * big
        pen.rounded_rectangle((0, 0, big - 1, big - 1), radius, fill=background)
    stroke, dot = SMALL if size <= 24 else REGULAR
    unit = big / 100 * scale

    def at(value):
        return big / 2 + (value - 50) * unit

    outer = (RADIUS + stroke / 2) * unit
    for cx, start, end in arcs(stroke):
        pen.arc((at(cx) - outer, at(50) - outer, at(cx) + outer, at(50) + outer), start, end, fill=stroke_color, width=round(stroke * unit))
    pen.ellipse((at(50 - dot), at(50 - dot), at(50 + dot), at(50 + dot)), fill=dot_color)
    return image.resize((size, size), Image.LANCZOS)


def save(path, image, mode="RGBA"):
    if mode == "RGB":
        flat = Image.new("RGB", image.size, NAVY)
        flat.paste(image, mask=image.getchannel("A"))
        image = flat
    image.save(ROOT / path, optimize=True)


def save_ico(path, sizes):
    images = [draw(size) for size in sizes]
    images[-1].save(ROOT / path, sizes=[(s, s) for s in sizes], append_images=images[:-1])


def main():
    for path in ("flutter/assets/icon.svg", "res/scalable.svg", "res/logo.svg"):
        (ROOT / path).write_text(svg(NAVY, WHITE, CYAN), encoding="utf-8", newline="\n")
    sizes = (16, 20, 24, 32, 40, 48, 64, 96, 128, 256)
    save_ico("res/icon.ico", sizes)
    save_ico("flutter/windows/runner/resources/app_icon.ico", sizes)
    save_ico("res/tray-icon.ico", (16, 20, 24, 32))
    for name, size in {"32x32": 32, "64x64": 64, "128x128": 128, "128x128@2x": 256, "icon": 1024}.items():
        save(f"res/{name}.png", draw(size))

    # macOS deja un margen alrededor; el icono de la barra es una plantilla de un solo color.
    mac = Image.new("RGBA", (1024, 1024), (0, 0, 0, 0))
    mac.alpha_composite(draw(824), (100, 100))
    save("res/mac-icon.png", mac)
    mac.save(ROOT / "flutter/macos/Runner/AppIcon.icns")
    save("res/mac-tray-dark-x2.png", draw(60, None, scale=1.2, stroke_color="#000000", dot_color="#000000"))
    save("res/mac-tray-light-x2.png", draw(48, None, scale=1.2, stroke_color=WHITE, dot_color=WHITE))

    android = "flutter/android/app/src/main/res/mipmap-"
    for density, unit in {"mdpi": 1, "hdpi": 1.5, "xhdpi": 2, "xxhdpi": 3, "xxxhdpi": 4}.items():
        save(f"{android}{density}/ic_launcher.png", draw(int(48 * unit)))
        save(f"{android}{density}/ic_launcher_round.png", draw(int(48 * unit), shape="circle", scale=0.95))
        # El sistema recorta el icono adaptable: solo se ve seguro el 61 % central.
        save(f"{android}{density}/ic_launcher_foreground.png", draw(int(108 * unit), None, scale=0.66))
        save(f"{android}{density}/ic_stat_logo.png", draw(int(24 * unit), None, scale=1.2, dot_color=WHITE))

    ios = ROOT / "flutter/ios/Runner/Assets.xcassets/AppIcon.appiconset"
    for path in sorted(ios.glob("*.png")):
        with Image.open(path) as old:
            size = old.size[0]
        save(path.relative_to(ROOT), draw(size, shape="square"), "RGB")


if __name__ == "__main__":
    main()
