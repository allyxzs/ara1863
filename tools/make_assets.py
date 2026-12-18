#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif with PIL (offline, deterministic)."""
from PIL import Image, ImageDraw, ImageFont
import os

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#d6c48f"; ACCENT2 = "#b45309"; MOTIF = "signpost"
TITLE = "ARA 1863 — Historic Roads Atlas"; SLOGAN = 'Old highways and historic roads — age, heritage density and what to preserve first.'
CARDS = [('6', 'roads'), ('2,840 km', 'of old road'), ('1877', 'oldest'), ('148', 'heritage sites')]; ROWS = [('Old Salt Route', 'priority 34.8'), ('Royal Ridge Road', 'priority 31.9'), ('Coastal Post Road', 'priority 20.4')]

def rgb(h): return tuple(int(h[i:i+2], 16) for i in (1, 3, 5))
def font(sz, bold=False):
    for p in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
        if os.path.exists(p): return ImageFont.truetype(p, sz)
    return ImageFont.load_default()

def motif(d, x, y, w, h, t=1.0):
    ac, a2 = rgb(ACCENT), rgb(ACCENT2)
    if MOTIF == "deck":
        for i in range(4):
            yy = y + i * (h // 4)
            d.rounded_rectangle([x + i*22, yy, x + w - i*10, yy + h//4 - 8], 12, outline=ac, width=3)
            for j in range(9):
                cx = x + 40 + i*22 + j * ((w - 110) // 9)
                d.ellipse([cx, yy + 12, cx + 16, yy + 28], fill=a2 if (j + i) % 3 else ac)
        d.polygon([(x+w-6, y+h-6), (x+w+52, y+h//2), (x+w-6, y+6)], outline=ac, width=3)
    elif MOTIF == "river":
        pts = [(x + int(w * s / 40), y + int(h/2 + (h/2.6) * __import__("math").sin(s/40*6.28*1.4))) for s in range(41)]
        d.line(pts, fill=ac, width=16); d.line(pts, fill=(10, 30, 50), width=6)
        for s in (6, 16, 26, 35):
            px, py = pts[s]; d.rectangle([px-4, py-26, px+4, py+26], fill=a2)
            d.ellipse([px-11, py-11, px+11, py+11], fill=ac, outline=(255,255,255), width=2)
    elif MOTIF == "viaduct":
        d.polygon([(x, y+h), (x+w//3, y+6), (x+2*w//3, y+h)], fill=(30, 38, 58))
        d.polygon([(x+w//3, y+h), (x+2*w//3, y+26), (x+w, y+h)], fill=(24, 32, 50))
        yy = y + h - 58
        d.line([(x, yy), (x+w, yy)], fill=ac, width=5)
        for j in range(7):
            cx = x + 30 + j * ((w-60)//6)
            d.arc([cx-34, yy, cx+34, yy+86], 0, 180, fill=ac, width=4)
            d.line([(cx, yy), (cx, yy+40)], fill=a2, width=3)
        tx = x + int((w-90) * t)
        d.rounded_rectangle([tx, yy-30, tx+84, yy-4], 8, fill=a2)
        for j in range(4): d.rectangle([tx+8+j*19, yy-24, tx+20+j*19, yy-12], fill=(8,17,31))
    else:  # signpost
        cx = x + w//2
        d.rectangle([cx-7, y+8, cx+7, y+h], fill=(120, 92, 58))
        for i, wd in enumerate((250, 210, 270, 190)):
            yy = y + 22 + i * 44
            if i % 2 == 0: d.polygon([(cx-wd, yy), (cx+40, yy), (cx+40, yy+32), (cx-wd, yy+32), (cx-wd-24, yy+16)], fill=ac if i else a2)
            else: d.polygon([(cx-40, yy), (cx+wd, yy), (cx+wd+24, yy+16), (cx+wd, yy+32), (cx-40, yy+32)], fill=a2 if i == 1 else ac)
            d.ellipse([cx-5, yy+11, cx+5, yy+21], fill=(40,30,16))

def frame(t=1.0, W=1200, H=750):
    im = Image.new("RGB", (W, H), (7, 11, 20)); d = ImageDraw.Draw(im, "RGBA")
    for i in range(H): d.line([(0, i), (W, i)], fill=(7 + i//28, 11 + i//22, 20 + i//16))
    ac = rgb(ACCENT)
    d.rounded_rectangle([36, 30, 300, 62], 16, outline=ac, width=2)
    d.text((52, 38), "ARA 1863 · 127.0.0.1:18630", font=font(17, True), fill=ac)
    d.text((36, 78), TITLE, font=font(44, True), fill=(232, 238, 252))
    d.text((38, 134), SLOGAN[:86], font=font(20), fill=(169, 184, 216))
    d.rounded_rectangle([36, 176, W-36, 412], 24, fill=(255,255,255,14), outline=(255,255,255,44), width=2)
    motif(d, 80, 196, W-220, 196, t)
    cw = (W - 72 - 3*16) // 4
    for i, (v, lbl) in enumerate(CARDS):
        x = 36 + i * (cw + 16)
        d.rounded_rectangle([x, 432, x+cw, 540], 20, fill=(255,255,255,12), outline=(255,255,255,40), width=2)
        d.text((x+18, 450), v, font=font(36, True), fill=ac)
        d.text((x+18, 498), lbl.upper(), font=font(15, True), fill=(157, 177, 214))
    for i, (name, val) in enumerate(ROWS):
        y = 566 + i * 42
        d.rounded_rectangle([36, y, W-36, y+34], 12, fill=(255,255,255,9))
        d.text((54, y+7), name, font=font(18, True), fill=(232,238,252))
        d.text((W-54-d.textlength(val, font=font(18, True)), y+7), val, font=font(18, True), fill=ac)
    # animated progress sweep so every demo.gif really moves
    d.rounded_rectangle([36, H-26, W-36, H-14], 6, fill=(255,255,255,18))
    d.rounded_rectangle([36, H-26, 36 + int((W-72) * t), H-14], 6, fill=ac)
    cx = 36 + int((W-72) * t)
    d.ellipse([cx-9, H-29, cx+9, H-11], fill=(255,255,255))
    return im

def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.65).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i/11).resize((720, 450)) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")

if __name__ == "__main__":
    main()
