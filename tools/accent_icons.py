#!/usr/bin/env python3
# Generate accent-tinted PNG and ICO variants of the TiyaTube app icon.
# Mirrors src/ui/app_icon.rs::accent_stops + logo_svg.
from pathlib import Path
from PIL import Image
import colorsys
import io
import math
import struct

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "accent"

ACCENTS = [0xFF0033, 0xF0307E, 0xAB47BC, 0x3EA6FF, 0x00BFA5, 0x2BA640, 0xFFA000]
BRAND = 0xFF0033
SIZES = [16, 20, 24, 32, 40, 48, 64, 256]


def shift(hex_c: int, dh: float, s_mul: float, v_mul: float) -> int:
    r, g, b = ((hex_c >> 16) & 0xFF) / 255, ((hex_c >> 8) & 0xFF) / 255, (hex_c & 0xFF) / 255
    h, s, v = colorsys.rgb_to_hsv(r, g, b)
    r, g, b = colorsys.hsv_to_rgb((h + dh / 360) % 1.0, min(1.0, s * s_mul), min(1.0, v * v_mul))
    return (round(r * 255) << 16) | (round(g * 255) << 8) | round(b * 255)


def stops(accent: int) -> tuple[int, int, int]:
    if accent == BRAND:
        return (0xFF0033, 0xE11D48, 0x7A3CF5)
    return (shift(accent, -12, 1.0, 1.18), accent, shift(accent, 32, 0.95, 0.72))


def rgb(hex_c: int) -> tuple[int, int, int]:
    return (hex_c >> 16) & 0xFF, (hex_c >> 8) & 0xFF, hex_c & 0xFF


def lerp(a: int, b: int, t: float) -> int:
    return round(a + (b - a) * t)


def point_in_tri(x: float, y: float, p0, p1, p2) -> bool:
    def sign(a, b, c):
        return (a[0] - c[0]) * (b[1] - c[1]) - (b[0] - c[0]) * (a[1] - c[1])
    d1 = sign((x, y), p0, p1)
    d2 = sign((x, y), p1, p2)
    d3 = sign((x, y), p2, p0)
    has_neg = (d1 < 0) or (d2 < 0) or (d3 < 0)
    has_pos = (d1 > 0) or (d2 > 0) or (d3 > 0)
    return not (has_neg and has_pos)


def render(accent: int, size: int = 256) -> Image.Image:
    c0, c1, c2 = map(rgb, stops(accent))
    scale = size / 64.0
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    px = img.load()
    r_outer = 16.0
    for py in range(size):
        y = (py + 0.5) / scale
        for pxx in range(size):
            x = (pxx + 0.5) / scale
            # rounded rect 2..62 with radius 16
            dx = max(18.0 - x, 0.0, x - 46.0)
            dy = max(18.0 - y, 0.0, y - 46.0)
            dist = math.hypot(dx, dy) - r_outer
            if dist > 0.6:
                continue
            alpha = max(0, min(255, round((0.6 - dist) / 1.2 * 255)))
            t = max(0.0, min(1.0, ((x - 2.0) + (y - 2.0)) / 120.0))
            if t < 0.52:
                u = t / 0.52
                r, g, b = lerp(c0[0], c1[0], u), lerp(c0[1], c1[1], u), lerp(c0[2], c1[2], u)
            else:
                u = (t - 0.52) / 0.48
                r, g, b = lerp(c1[0], c2[0], u), lerp(c1[1], c2[1], u), lerp(c1[2], c2[2], u)
            # crossbar 16..48, y 15..19.5
            in_bar = 16.0 <= x <= 48.0 and 15.0 <= y <= 19.5
            # play triangle
            in_tri = point_in_tri(x, y, (23.0, 22.5), (46.5, 35.5), (23.0, 48.5))
            if in_bar or in_tri:
                px[pxx, py] = (255, 255, 255, alpha)
            else:
                px[pxx, py] = (r, g, b, alpha)
    return img


def write_ico(img: Image.Image, path: Path) -> None:
    frames = []
    for s in SIZES:
        buf = io.BytesIO()
        img.resize((s, s), Image.Resampling.LANCZOS).save(buf, format="PNG")
        frames.append((s, buf.getvalue()))
    header = struct.pack("<HHH", 0, 1, len(frames))
    offset = 6 + 16 * len(frames)
    entries = bytearray()
    for s, data in frames:
        w = 0 if s >= 256 else s
        entries += struct.pack("<BBBBHHII", w, w, 0, 0, 1, 32, len(data), offset)
        offset += len(data)
    path.write_bytes(header + entries + b"".join(d for _, d in frames))


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    for accent in ACCENTS:
        img = render(accent, 256)
        name = f"{accent:06x}"
        img.save(OUT / f"{name}.png")
        write_ico(img, OUT / f"{name}.ico")
        if accent == BRAND:
            img.save(ROOT / "assets" / "logo.png")
            write_ico(img, ROOT / "assets" / "tiyatube.ico")


if __name__ == "__main__":
    main()
