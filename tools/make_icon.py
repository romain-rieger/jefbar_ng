"""Génère l'icône de JEFBAR NG (assets/jefbar.ico) : portique sur appuis et déformée."""
from PIL import Image, ImageDraw
import sys

def draw(n):
    s = n / 64.0
    im = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    d.rounded_rectangle([0, 0, n - 1, n - 1], radius=int(10 * s), fill=(20, 100, 200, 255))
    w = (255, 255, 255, 255)
    d.rectangle([14 * s, 14 * s, 50 * s, 18 * s], fill=w)
    d.rectangle([14 * s, 14 * s, 18 * s, 46 * s], fill=w)
    d.rectangle([46 * s, 14 * s, 50 * s, 46 * s], fill=w)
    for cx in (16, 48):
        d.polygon([(cx * s, 46 * s), ((cx - 7) * s, 54 * s), ((cx + 7) * s, 54 * s)], fill=w)
    pts = [((20 + i) * s, (29 - ((20 + i - 32) ** 2) * 9 / 144) * s) for i in range(0, 25)]
    d.line(pts, fill=(255, 196, 0, 255), width=max(1, int(3 * s)))
    return im

out = sys.argv[1]
big = draw(256)
big.save(out, sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
draw(256).save(out.replace(".ico", ".png"))
# icône macOS (.icns)
draw(1024).save(out.replace(".ico", ".icns"))
