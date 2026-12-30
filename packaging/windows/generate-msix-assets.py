#!/usr/bin/env python3
"""Generate crisp Microsoft Store MSIX PNG visual assets from Dexlet's Aurora
Mint rounded-hexagon mascot geometry. Zero external Python packages required."""

from __future__ import annotations

import math
import os
import struct
import zlib
from pathlib import Path

OUT_DIR = Path(__file__).resolve().parent / "assets"

# Locked Aurora Palette (RGBA)
ABYSS = (0x06, 0x18, 0x26, 0xFF)   # #061826
MINT = (0x2A, 0xEA, 0xB9, 0xFF)    # #2AEAB9
MIST = (0xCB, 0xEF, 0xEB, 0xFF)    # #CBEFEB
TRANSPARENT = (0x00, 0x00, 0x00, 0x00)


def write_png(path: Path, width: int, height: int, rgba_rows: list[bytes]) -> None:
    def chunk(tag: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(tag + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)

    raw = b"".join(b"\x00" + row for row in rgba_rows)
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b"")
    path.write_bytes(png)


def in_rounded_hex(x: float, y: float, hw: float, hh: float, r: float) -> bool:
    """Inclusion test for a rounded flat-top / flat-bottom hexagon."""
    ax = abs(x)
    ay = abs(y)
    inner = hw * 0.56
    ex = hw - inner
    ey = hh
    elen = math.hypot(ex, ey)
    nx = ey / elen
    ny = ex / elen
    # Signed distances to the 3 half-planes in the first quadrant:
    # flat top, slanted side, and rounded outer corner bevel.
    d_top = ay - hh
    d_diag = (ax - inner) * nx + (ay - hh) * ny
    d = max(d_top, d_diag)
    if r > 0.0:
        # Smooth top-right corner
        ct = max(d_top + r, 0.0)
        cd = max(d_diag + r, 0.0)
        if ct > 0.0 and cd > 0.0:
            return math.hypot(ct, cd) <= r
        # Smooth far-right point (mirrored lower diagonal has ny negated)
        d_diag_lo = (ax - inner) * nx + (-ay - hh) * ny
        c1 = max(d_diag + r, 0.0)
        c2 = max(d_diag_lo + r, 0.0)
        if c1 > 0.0 and c2 > 0.0:
            return math.hypot(c1, c2) <= r
    return d <= 0.0


def in_rounded_rect(x: float, y: float, cx: float, cy: float, w: float, h: float, r: float) -> bool:
    dx = max(abs(x - cx) - (w * 0.5 - r), 0.0)
    dy = max(abs(y - cy) - (h * 0.5 - r), 0.0)
    return math.hypot(dx, dy) <= r


def in_diamond(x: float, y: float, cx: float, cy: float, rx: float, ry: float) -> bool:
    dx = abs(x - cx) / rx
    dy = abs(y - cy) / ry
    return (dx ** 0.72 + dy ** 0.72) <= 1.0


def sample_dexlet(u: float, v: float) -> tuple[int, int, int, int]:
    """Sample Dexlet mascot in normalized square space u, v in [-1, 1]."""
    # Shift body slightly downward to leave room for the twin star antennae.
    by = v - 0.14
    hw, hh = 0.68, 0.58

    # Check diamond tips BEFORE stems so inner Midnight Abyss cores stay clean.
    for side in (-1.0, 1.0):
        ax = side * 0.29
        tip_y = -0.68
        if in_diamond(u, v, ax, tip_y, 0.145, 0.145):
            if in_diamond(u, v, ax, tip_y, 0.064, 0.064):
                return ABYSS
            return MINT
        if abs(u - ax) <= 0.030 and tip_y <= v <= -0.36:
            return MINT

    # Outer Aurora Mint body
    if in_rounded_hex(u, by, hw, hh, 0.13):
        # Recessed Midnight Abyss visor
        if in_rounded_hex(u, by + 0.02, 0.45, 0.30, 0.08):
            # Left & right pill eyes + crisp highlights (in body-local `by` coords!)
            for side in (-1.0, 1.0):
                ex = side * 0.17
                ey = -0.04
                if in_rounded_rect(u, by, ex, ey, 0.125, 0.20, 0.062):
                    if in_rounded_rect(u, by, ex - 0.024, ey - 0.038, 0.042, 0.042, 0.010):
                        return MIST
                    return MINT
            # Upward smile curve (cupped downward in y-down screen coordinates)
            if abs(u) <= 0.115:
                curve_y = 0.165 - 0.052 * ((u / 0.115) ** 2)
                if abs(by - curve_y) <= 0.024:
                    return MINT
            # Round end-caps for the smile stroke
            for cap_side in (-1.0, 1.0):
                if math.hypot(u - cap_side * 0.115, by - 0.113) <= 0.024:
                    return MINT
            return ABYSS
        return MINT

    return TRANSPARENT


def render_asset(width: int, height: int, bg: tuple[int, int, int, int], icon_ratio: float) -> list[bytes]:
    """2×2 supersampled anti-aliased rasterizer."""
    side = min(width, height) * icon_ratio
    cx = width * 0.5
    cy = height * 0.5
    inv_half = 2.0 / side
    offsets = ((0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75))

    rows: list[bytes] = []
    for y in range(height):
        row = bytearray(width * 4)
        for x in range(width):
            tr = tg = tb = ta = 0.0
            for ox, oy in offsets:
                u = (x + ox - cx) * inv_half
                v = (y + oy - cy) * inv_half
                fg = sample_dexlet(u, v) if abs(u) <= 1.05 and abs(v) <= 1.05 else TRANSPARENT
                if fg[3] > 0:
                    tr += fg[0]
                    tg += fg[1]
                    tb += fg[2]
                    ta += fg[3]
                elif bg[3] > 0:
                    tr += bg[0]
                    tg += bg[1]
                    tb += bg[2]
                    ta += bg[3]
            idx = x * 4
            row[idx] = int(tr * 0.25 + 0.5)
            row[idx + 1] = int(tg * 0.25 + 0.5)
            row[idx + 2] = int(tb * 0.25 + 0.5)
            row[idx + 3] = int(ta * 0.25 + 0.5)
        rows.append(bytes(row))
    return rows


def main() -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    specs = [
        ("StoreLogo.png", 50, 50, ABYSS, 0.72),
        ("Square44x44Logo.png", 44, 44, TRANSPARENT, 0.86),
        ("Square44x44Logo.scale-200.png", 88, 88, TRANSPARENT, 0.86),
        ("Square44x44Logo.targetsize-16.png", 16, 16, TRANSPARENT, 0.90),
        ("Square44x44Logo.targetsize-24.png", 24, 24, TRANSPARENT, 0.90),
        ("Square44x44Logo.targetsize-32.png", 32, 32, TRANSPARENT, 0.90),
        ("Square44x44Logo.targetsize-48.png", 48, 48, TRANSPARENT, 0.90),
        ("Square44x44Logo.targetsize-256.png", 256, 256, TRANSPARENT, 0.88),
        ("Square44x44Logo.targetsize-16_altform-unplated.png", 16, 16, TRANSPARENT, 0.90),
        ("Square44x44Logo.targetsize-24_altform-unplated.png", 24, 24, TRANSPARENT, 0.90),
        ("Square44x44Logo.targetsize-32_altform-unplated.png", 32, 32, TRANSPARENT, 0.90),
        ("Square44x44Logo.targetsize-48_altform-unplated.png", 48, 48, TRANSPARENT, 0.90),
        ("Square44x44Logo.targetsize-256_altform-unplated.png", 256, 256, TRANSPARENT, 0.88),
        ("Square150x150Logo.png", 150, 150, ABYSS, 0.62),
        ("Square150x150Logo.scale-200.png", 300, 300, ABYSS, 0.62),
        ("Wide310x150Logo.png", 310, 150, ABYSS, 0.62),
        ("Square310x310Logo.png", 310, 310, ABYSS, 0.56),
        ("SplashScreen.png", 620, 300, ABYSS, 0.44),
    ]
    for name, w, h, bg, ratio in specs:
        rows = render_asset(w, h, bg, ratio)
        write_png(OUT_DIR / name, w, h, rows)
        print(f"generated {name} ({w}x{h})")


if __name__ == "__main__":
    main()
