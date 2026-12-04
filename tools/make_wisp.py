"""Draws the will-o'-wisp companion's sprite, assets/wisp.png.

Usage: python tools/make_wisp.py [preview.png]
Four 16x16 frames side by side: a ghostly cyan flame with a white-hot core and two
little eyes, its tip flickering from frame to frame. Needs Pillow and NumPy.
"""
import sys
import numpy as np
from PIL import Image

T = 16
OUTLINE = (6, 34, 48, 255)
EYE = (8, 40, 60, 255)
# From the core outwards.
SHADES = [(250, 255, 255, 255), (170, 240, 255, 255), (80, 200, 240, 255), (30, 130, 180, 255)]
# Per frame: where the tip leans and how high it reaches.
SWAY = [0, 1.2, 0, -1.2]
TIP = [2, 1, 2, 3]
BASE = (8, 10.5)
RADIUS = 4.4


def frame(f):
    img = np.zeros((T, T, 4), np.uint8)
    inside = np.zeros((T, T), bool)
    cx0, cy0 = BASE
    for y in range(T):
        for x in range(T):
            px, py = x + 0.5, y + 0.5
            if py >= cy0:
                inside[y, x] = (px - cx0) ** 2 + (py - cy0) ** 2 <= RADIUS ** 2
            else:
                # Above the round base the flame narrows to a leaning tip.
                k = (py - TIP[f]) / (cy0 - TIP[f])
                if k > 0:
                    cx = cx0 + SWAY[f] * (1 - k) ** 1.5
                    inside[y, x] = abs(px - cx) <= RADIUS * k ** 0.8
    for y in range(T):
        for x in range(T):
            if inside[y, x]:
                d = np.hypot(x + 0.5 - 8, (y + 0.5 - 10) * 1.3)
                img[y, x] = SHADES[min(3, int(d / 1.3))]
    grown = inside.copy()
    grown[1:] |= inside[:-1]
    grown[:-1] |= inside[1:]
    grown[:, 1:] |= inside[:, :-1]
    grown[:, :-1] |= inside[:, 1:]
    img[grown & ~inside] = OUTLINE
    img[10, 6] = EYE
    img[10, 9] = EYE
    return Image.fromarray(img, 'RGBA')


sheet = Image.new('RGBA', (T * 4, T))
for f in range(4):
    sheet.paste(frame(f), (f * T, 0))
sheet.save('assets/wisp.png')

if len(sys.argv) > 1:
    preview = Image.new('RGBA', sheet.size, (40, 44, 40, 255))
    preview.alpha_composite(sheet)
    preview.resize((sheet.width * 10, sheet.height * 10), Image.Resampling.NEAREST).save(sys.argv[1])
