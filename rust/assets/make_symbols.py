# Draws Symbols.ttf: the few symbols the game uses that Bungee and Barlow do not have, and arrows that stay
# readable on small key caps (Bungee's own turn into blobs).
# Run:  uv run --with fonttools python make_symbols.py
import math, os
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen

def area(p): return sum(p[i][0] * p[(i + 1) % len(p)][1] - p[(i + 1) % len(p)][0] * p[i][1] for i in range(len(p))) / 2
def turn(p, clockwise): return p if (area(p) < 0) == clockwise else p[::-1]
def rot(p, deg, cx=400, cy=350):
    a = math.radians(deg); c, s = math.cos(a), math.sin(a)
    return [(cx + (x - cx) * c - (y - cy) * s, cy + (x - cx) * s + (y - cy) * c) for x, y in p]
def star(r, n=5): return [(400 + (r if i % 2 == 0 else r * .42) * math.sin(math.pi * i / n), 340 + (r if i % 2 == 0 else r * .42) * math.cos(math.pi * i / n)) for i in range(n * 2)]
def rect(x0, y0, x1, y1): return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
def oval(cx, cy, rx, ry, deg=0, n=28): return rot([(cx + rx * math.cos(2 * math.pi * i / n), cy + ry * math.sin(2 * math.pi * i / n)) for i in range(n)], deg, cx, cy)
def heart(n=48):
    out = []
    for i in range(n):
        t = 2 * math.pi * i / n
        out.append((400 + 20 * 16 * math.sin(t) ** 3, 370 + 20 * (13 * math.cos(t) - 5 * math.cos(2 * t) - 2 * math.cos(3 * t) - math.cos(4 * t))))
    return out

ARROW = [(60, 270), (380, 270), (380, 60), (740, 350), (380, 640), (380, 430), (60, 430)]
TRI = [(130, 60), (700, 350), (130, 640)]
CHECK = [(90, 330), (180, 420), (320, 280), (620, 620), (710, 530), (320, 90)]
BOX, HOLE = rect(80, 20, 720, 660), rect(150, 90, 650, 590)
SMALL = [(400 + (x - 400) * .62, 340 + (y - 340) * .62) for x, y in CHECK]
# name: (code point, solid shapes, holes)
G = {
    'right': (0x2192, [ARROW], []), 'left': (0x2190, [rot(ARROW, 180)], []), 'up': (0x2191, [rot(ARROW, 90)], []), 'down': (0x2193, [rot(ARROW, -90)], []),
    'triright': (0x25B6, [TRI], []), 'trileft': (0x25C0, [rot(TRI, 180)], []), 'triup': (0x25B2, [rot(TRI, 90)], []),
    'star': (0x2605, [star(400)], []), 'staropen': (0x2606, [star(400)], [star(270)]),
    'heart': (0x2665, [heart()], []), 'check': (0x2713, [CHECK], []),
    'box': (0x2610, [BOX], [HOLE]), 'boxcheck': (0x2611, [BOX, SMALL], [HOLE]),
    'note': (0x266A, [oval(270, 80, 150, 105, 20), rect(355, 90, 415, 700), [(415, 700), (640, 560), (620, 390), (580, 480), (415, 560)]], []),
    'warning': (0x26A0, [[(400, 700), (760, 20), (40, 20)], rect(365, 250, 435, 460), rect(365, 130, 435, 200)], [[(400, 570), (650, 90), (150, 90)]]),
}
order = ['.notdef', 'space'] + list(G)
glyphs = {'.notdef': TTGlyphPen(None).glyph(), 'space': TTGlyphPen(None).glyph()}
for name, (_, solid, holes) in G.items():
    pen = TTGlyphPen(None)
    for shapes, cw in ((solid, True), (holes, False)):
        for p in shapes:
            p = [(round(x), round(y)) for x, y in turn(p, cw)]
            pen.moveTo(p[0])
            for q in p[1:]: pen.lineTo(q)
            pen.closePath()
    glyphs[name] = pen.glyph()
fb = FontBuilder(1000, isTTF=True)
fb.setupGlyphOrder(order)
fb.setupCharacterMap({32: 'space', **{v[0]: k for k, v in G.items()}})
fb.setupGlyf(glyphs)
fb.setupHorizontalMetrics({n: (300 if n == 'space' else 800, getattr(glyphs[n], 'xMin', 0) or 0) for n in order})
fb.setupHorizontalHeader(ascent=900, descent=-200)
fb.setupNameTable({'familyName': 'High Office Symbols', 'styleName': 'Regular'})
fb.setupOS2(sTypoAscender=900, sTypoDescender=-200, usWinAscent=900, usWinDescent=200)
fb.setupPost()
fb.save(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'Symbols.ttf'))
