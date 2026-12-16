"""Regenerate the source fork's embedded Sidekick texture and swivel sounds."""

from pathlib import Path
from math import exp, pi, sin
from random import Random
from struct import pack


SIZE = 256
pixels = bytearray(SIZE * SIZE * 4)


def rect(x, y, w, h, rgb):
    r, g, b = rgb
    for row in range(y, y + h):
        start = 4 * (row * SIZE + x)
        pixels[start:start + 4 * w] = bytes((b, g, r, 255)) * w


def glyph(x, y, lines, color):
    for row, line in enumerate(lines):
        for column, dot in enumerate(line):
            if dot == "#":
                rect(x + column, y + row, 1, 1, color)


def atlas():
    rect(0, 0, 256, 256, (25, 27, 30))
    swatches = [(29, 31, 35), (43, 47, 52), (169, 176, 180), (116, 123, 130),
                (12, 15, 19), (207, 219, 221), (35, 88, 142), (187, 68, 105)]
    for lane, rgb in enumerate(swatches):
        rect(32 * lane, 0, 32, 32, rgb)

    # Blue glass, a bright status bar and compact stock-era-style contact rows.
    for y in range(40, 120):
        t = (y - 40) / 80
        rect(8, y, 160, 1, (int(34 - t * 16), int(101 - t * 50), int(155 - t * 56)))
    rect(8, 40, 160, 4, (177, 208, 226))
    rect(8, 45, 160, 12, (30, 69, 124))
    rect(13, 48, 23, 3, (214, 228, 233))
    for x in range(142, 154, 4):
        rect(x, 51 - (x - 142) // 3, 2, 4 + (x - 142) // 3, (191, 220, 225))
    rect(74, 66, 82, 12, (64, 133, 178))
    for n, color in enumerate(((255, 204, 74), (130, 215, 155), (226, 137, 169))):
        y = 69 + 14 * n
        rect(78, y, 5, 5, color)
        rect(87, y + 1, 27 - 4 * n, 2, (189, 214, 229))
        rect(87, y + 4, 14, 1, (98, 169, 203))
    glyph(25, 81, [".###.", "##.##", "#####", ".###.", "..#.."], (229, 239, 244))
    rect(8, 112, 160, 8, (22, 60, 110))

    # A separate keyboard tile includes the silver legends and warm shortcut keys.
    rect(8, 136, 160, 80, (34, 36, 41))
    for row in range(4):
        for column in range(11):
            x, y = 11 + 14 * column + (row % 2), 140 + 16 * row
            rect(x, y + 1, 12, 13, (12, 13, 16))
            rect(x + 1, y, 10, 11, (63, 65, 71))
            rect(x + 2, y, 8, 1, (95, 98, 107))
            legend = (228, 191, 112) if column in (0, 10) else (194, 194, 199)
            mask = 0x17d + 31 * (11 * row + column)
            for bit in range(9):
                if mask & (1 << bit):
                    rect(x + 4 + bit % 3, y + 4 + bit // 3, 1, 1, legend)
    rect(65, 205, 48, 7, (65, 68, 73))
    rect(80, 206, 18, 1, (170, 174, 183))
    return pixels


def click(closing):
    """A short swivel spring and latch, recorded as 48 kHz mono PCM."""
    rng = Random(342 if closing else 355)
    out = bytearray()
    old = 0.0
    impacts = [(0.008, 820, 0.21), (0.048, 520, 0.46)] if closing else [
        (0.005, 620, 0.22), (0.061, 1140, 0.34)]
    for i in range(4800):
        t = i / 48000
        noise = rng.uniform(-1, 1)
        value = (noise - old) * 0.035 * sin(pi * min(t / 0.065, 1)) ** 2
        old = noise
        for when, frequency, strength in impacts:
            dt = t - when
            if dt >= 0:
                envelope = min(1, dt * 9000) * exp(-dt * 285)
                value += strength * envelope * (0.56 * sin(2 * pi * frequency * dt)
                                                  + 0.44 * noise)
        out.extend(pack("<h", round(value * 32767)))
    return out


def main():
    assets = Path(__file__).resolve().parents[1] / "apps/skate2-pc/src/sidekick/assets"
    assets.mkdir(parents=True, exist_ok=True)
    (assets / "handset.bgra").write_bytes(atlas())
    (assets / "swivel-open.pcm").write_bytes(click(False))
    (assets / "swivel-close.pcm").write_bytes(click(True))


if __name__ == "__main__":
    main()
