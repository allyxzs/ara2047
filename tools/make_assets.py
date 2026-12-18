#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif with PIL (deterministic).

Mirrors the real dark dashboard: accent #fbbf24, checklist hero,
score cards with the fictional demo values. No randomness, no network.
"""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"
BG = (7, 9, 15); PANEL = (20, 25, 38); LINE = (52, 62, 84)
ACCENT = (251, 191, 36); TEXT = (243, 246, 251); MUTED = (154, 167, 186)
ITEMS = [('Data Review', 81.4), ('Red Team', 80.3), ('Access Control', 89.7), ('Incident Plan', 67.2), ('Model Card', 75.2), ('Rollback Drill', 79.3)]
TITLE = 'AI Safety Checklist Builder'; SLOGAN = 'No gate, no launch.'; UI = 'checklist'; N = 2047

def font(size, bold=False):
    names = ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else
             "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
             "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf" if bold else
             "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf"]
    for name in names:
        try:
            return ImageFont.truetype(name, size)
        except OSError:
            continue
    return ImageFont.load_default()

def hero(d, x, y, w, h, t=1.0):
    cx, cy = x + w // 2, y + h // 2
    if UI == "rings":
        for r, a in [(min(w, h)//2, 70), (min(w, h)//3, 130), (min(w, h)//5, 255)]:
            d.ellipse([cx-r, cy-r, cx+r, cy+r], outline=ACCENT + (a,), width=5)
        d.ellipse([cx-13, cy-13, cx+13, cy+13], fill=ACCENT)
    elif UI in ("ladder", "scorecard"):
        hs = [0.2, 0.36, 0.52, 0.68, 0.84, 1.0] if UI == "ladder" else [0.72, 0.88, 0.56, 0.96, 0.64]
        bw = w // (len(hs) * 2 - 1)
        for i, f in enumerate(hs):
            bh = int(h * f * t)
            d.rounded_rectangle([x + i*2*bw, y + h - bh, x + i*2*bw + bw, y + h], 8, fill=ACCENT)
    elif UI in ("nodes", "web"):
        pts = [(x+30, y+h-40), (x+w//3, y+40), (x+2*w//3, y+h-60), (x+w-30, y+36), (cx, cy)]
        d.line(pts[:4], fill=ACCENT, width=4)
        for px, py in pts:
            d.rounded_rectangle([px-17, py-17, px+17, py+17], 9, fill=PANEL, outline=ACCENT, width=4)
    elif UI == "gates":
        for i, f in enumerate([0.66, 0.95, 0.66]):
            gx = x + 30 + i * (w - 60) // 3; gh = int(h * f * t)
            d.rounded_rectangle([gx, y + h - gh, gx + 74, y + h + 30], 37, outline=ACCENT, width=5)
    elif UI == "scale":
        d.line([cx, y+16, cx, y+h-24], fill=ACCENT, width=6)
        d.line([x+36, y+h-24, x+w-36, y+h-24], fill=ACCENT, width=6)
        d.line([x+24, y+44, x+w-24, y+44], fill=ACCENT, width=5)
        for px in (x+52, x+w-52):
            d.line([px, y+44, px-34, y+118], fill=ACCENT, width=4)
            d.line([px, y+44, px+34, y+118], fill=ACCENT, width=4)
            d.pieslice([px-44, y+92, px+44, y+146], 0, 180, fill=ACCENT)
        d.ellipse([cx-10, y+6, cx+10, y+26], fill=ACCENT)
    elif UI == "checklist":
        for i in range(4):
            yy = y + 14 + i * (h // 4)
            d.rounded_rectangle([x+16, yy, x+w-16, yy+40], 12, outline=ACCENT, width=4)
            if i != 2:
                d.line([x+34, yy+21, x+46, yy+31, x+66, yy+10], fill=ACCENT, width=6)
            d.rounded_rectangle([x+84, yy+16, x+84+int(w*0.45), yy+25], 4, fill=MUTED)
    else:  # cards
        for i, dx in enumerate([-92, 0, 92]):
            d.rounded_rectangle([cx+dx-78, y+26, cx+dx+78, y+h-14], 18, fill=PANEL, outline=ACCENT, width=4)
        d.rounded_rectangle([cx-46, y+66, cx+46, y+80], 6, fill=ACCENT)
        d.rounded_rectangle([cx-46, y+96, cx+18, y+108], 6, fill=MUTED)

def frame(w, h, t=1.0):
    img = Image.new("RGB", (w, h), BG)
    d = ImageDraw.Draw(img, "RGBA")
    d.ellipse([w-430, -260, w+180, 300], fill=ACCENT + (36,))
    d.rounded_rectangle([36, 30, 250, 66], 18, outline=ACCENT, width=2)
    d.text((56, 39), f"ARA {N} · LOCAL", font=font(19, True), fill=ACCENT)
    d.text((36, 84), TITLE, font=font(40 if w > 900 else 29, True), fill=TEXT)
    d.text((38, 138 if w > 900 else 128), SLOGAN, font=font(21 if w > 900 else 16, True), fill=ACCENT)
    hero(d, 36, 190 if w > 900 else 168, 430 if w > 900 else 320, 250 if w > 900 else 170, t)
    cols = 3 if w > 900 else 2
    cw = (w - 72 - (cols-1)*16) // cols
    top = 470 if w > 900 else 356
    for i, (name, score) in enumerate(ITEMS[:cols*2 if w > 900 else 2]):
        cx0 = 36 + (i % cols) * (cw + 16); cy0 = top + (i // cols) * 92
        if cy0 + 80 > h: break
        d.rounded_rectangle([cx0, cy0, cx0+cw, cy0+80], 16, fill=PANEL, outline=LINE, width=2)
        d.text((cx0+16, cy0+12), name, font=font(18, True), fill=TEXT)
        d.text((cx0+16, cy0+38), f"{score*t:.1f}", font=font(28, True), fill=ACCENT)
        d.rounded_rectangle([cx0+110, cy0+52, cx0+cw-16, cy0+62], 5, fill=LINE)
        d.rounded_rectangle([cx0+110, cy0+52, cx0+110+int((cw-126)*score/100*t), cy0+62], 5, fill=ACCENT)
    return img

def main():
    ASSETS.mkdir(exist_ok=True)
    frame(1200, 675).save(ASSETS / "print.png")
    frames = [frame(800, 450, t) for t in (0.15, 0.35, 0.55, 0.75, 0.9, 1.0)]
    frames[0].save(ASSETS / "demo.gif", save_all=True, append_images=frames[1:],
                   duration=420, loop=0)
    print("assets/print.png assets/demo.gif")

if __name__ == "__main__":
    main()
