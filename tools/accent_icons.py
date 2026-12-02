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
    base = Image.open(ROOT / "assets" / "logo.png").convert("RGBA").resize((size, size), Image.Resampling.LANCZOS)
    if accent == BRAND:
        return base
    # Hue-shift saturated/coloured pixels toward the target accent while keeping white/neutral pixels intact.
    tr, tg, tb = rgb(accent)
    th, _, _ = colorsys.rgb_to_hsv(tr / 255, tg / 255, tb / 255)
    bh, _, _ = colorsys.rgb_to_hsv(1.0, 0.0, 0.2)  # #FF0033 base hue
    dh = th - bh
    out = base.copy()
    px = out.load()
    for y in range(size):
        for x in range(size):
            r, g, b, a = px[x, y]
            if a == 0:
                continue
            h, s, v = colorsys.rgb_to_hsv(r / 255, g / 255, b / 255)
            if s > 0.2 and v > 0.15:
                nr, ng, nb = colorsys.hsv_to_rgb((h + dh) % 1.0, s, v)
                px[x, y] = (round(nr * 255), round(ng * 255), round(nb * 255), a)
    return out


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


if __name__ == "__main__":
    main()
