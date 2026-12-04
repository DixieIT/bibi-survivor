"""Draws the raven companion's sprite sheet, assets/raven.png.

Usage: python tools/make_raven.py [preview.png]
Same layout as assets/bat.png: 16x16 frames, one row per direction (facing us, flying
right, flying away, flying left), four frames of wing beats each. Needs Pillow and NumPy.
"""
import sys
import numpy as np
from PIL import Image, ImageDraw

T = 16
OUTLINE = (12, 10, 18, 255)
BODY = (34, 32, 50, 255)
SHEEN = (62, 60, 98, 255)
GLINT = (110, 112, 160, 255)
BEAK = (236, 190, 70, 255)
BEAK_DARK = (168, 118, 36, 255)
EYE = (236, 64, 52, 255)

# Wing tips through a beat: up, level, down, level.
SIDE_TIPS = [(4, 1), (1, 5), (4, 13), (1, 6)]
FRONT_TIPS = [(1, 2), (1, 7), (2, 13), (1, 8)]


def outlined(img):
    a = np.asarray(img)[..., 3] > 0
    grown = a.copy()
    grown[1:] |= a[:-1]
    grown[:-1] |= a[1:]
    grown[:, 1:] |= a[:, :-1]
    grown[:, :-1] |= a[:, 1:]
    out = np.asarray(img).copy()
    out[grown & ~a] = OUTLINE
    return Image.fromarray(out, 'RGBA')


def side(frame):
    """Flying right: tail at the left, head and beak at the right."""
    img = Image.new('RGBA', (T, T))
    d = ImageDraw.Draw(img)
    tip = SIDE_TIPS[frame]
    # Far wing first, a shade darker, a beat behind.
    far = SIDE_TIPS[(frame + 1) % 4]
    d.polygon([(6, 8), (9, 8), (far[0] + 2, far[1])], fill=BODY)
    d.polygon([(5, 9), (1, 7), (1, 11), (5, 10)], fill=BODY)           # tail
    d.ellipse((4, 7, 11, 11), fill=BODY)                                # body
    d.ellipse((9, 4, 13, 8), fill=BODY)                                 # head
    d.polygon([(13, 5), (15, 6), (13, 7)], fill=BEAK)
    d.point((13, 7), fill=BEAK_DARK)
    d.point((11, 5), fill=EYE)
    d.line((10, 4, 12, 4), fill=GLINT)                                  # sheen on the head
    d.line((5, 8, 9, 8), fill=SHEEN)                                    # and along the back
    d.polygon([(6, 9), (10, 9), tip], fill=SHEEN)                       # near wing
    d.line((10, 9, tip[0], tip[1]), fill=GLINT)                         # its leading edge
    return outlined(img)


def front(frame, facing_us=True):
    """Seen from the front (or, without a face, from behind), wings either side."""
    img = Image.new('RGBA', (T, T))
    d = ImageDraw.Draw(img)
    tip = FRONT_TIPS[frame]
    for flip in (False, True):
        x = (lambda v: T - 1 - v) if flip else (lambda v: v)
        # A broad wing: from the shoulder out to the tip, with the trailing feathers below.
        trail = (x(tip[0] + 2), min(tip[1] + 3, T - 2))
        d.polygon([(x(6), 8), (x(tip[0]), tip[1]), trail, (x(6), 12)], fill=SHEEN)
        d.line((x(6), 8, x(tip[0]), tip[1]), fill=GLINT)
    d.ellipse((5, 7, 10, 13), fill=BODY)
    if facing_us:
        d.ellipse((6, 3, 9, 7), fill=BODY)
        d.point((6, 5), fill=EYE)
        d.point((9, 5), fill=EYE)
        d.line((7, 6, 8, 6), fill=BEAK)
        d.point((7, 7), fill=BEAK_DARK)
        d.line((7, 3, 8, 3), fill=GLINT)
    else:
        d.ellipse((6, 4, 9, 8), fill=BODY)
        d.line((7, 4, 8, 4), fill=GLINT)
        d.polygon([(6, 13), (9, 13), (10, 15), (5, 15)], fill=BODY)    # tail fanned below
    d.line((6, 9, 9, 9), fill=SHEEN)
    return outlined(img)


sheet = Image.new('RGBA', (T * 4, T * 4))
for f in range(4):
    sheet.paste(front(f), (f * T, 0))
    sheet.paste(side(f), (f * T, T))
    sheet.paste(front(f, facing_us=False), (f * T, 2 * T))
    sheet.paste(side(f).transpose(Image.Transpose.FLIP_LEFT_RIGHT), (f * T, 3 * T))
sheet.save('assets/raven.png')

if len(sys.argv) > 1:
    preview = Image.new('RGBA', sheet.size, (60, 70, 60, 255))
    preview.alpha_composite(sheet)
    preview.resize((sheet.width * 8, sheet.height * 8), Image.Resampling.NEAREST).save(sys.argv[1])
