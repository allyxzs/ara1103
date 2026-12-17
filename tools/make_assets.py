#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Reflects the real UI: warm amber lamp on dark plum, wind-down checklist
that gets ticked off while the lamp glow dims.
"""
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
AMBER = (245, 181, 68)
AMBER_LT = (255, 207, 135)
PLUM = (29, 15, 36)
STEPS = [
    ("21:45", "Dim the house lights", "4 min"),
    ("21:49", "Screens off, phone far away", "4 min"),
    ("22:01", "Warm shower, no rush", "12 min"),
    ("22:29", "Slow breathing: in 4, out 6", "10 min"),
    ("22:39", "Light paper reading", "16 min"),
    ("22:58", "In bed, lamp off", "2 min"),
]


def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else \
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    if os.path.exists(p):
        return ImageFont.truetype(p, size)
    return ImageFont.load_default()


def frame(t=0.0):
    """t in 0..1: checklist progress; the lamp dims as steps get checked."""
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), PLUM)
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        r = int(29 + 26 * y / H); g = int(15 + 10 * y / H); b = int(36 + 30 * y / H)
        d.line([(0, y), (W, y)], fill=(r, g, b))
    # header pills
    d.rounded_rectangle([48, 36, 560, 92], 28, fill=(255, 255, 255, 18), outline=(255, 255, 255, 45))
    d.text((72, 50), "ARA 1103 · Healthy Sleep Support", font=font(25, True), fill=(253, 243, 227))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28, fill=AMBER if i == 0 else (255, 255, 255, 20))
        d.text((x + 16, 52), lab, font=font(20, True), fill=(58, 28, 5) if i == 0 else (247, 227, 194))
    d.text((52, 118), "Wind-down checklist · lamp dims as you go", font=font(29, True), fill=(253, 243, 227))
    # lamp panel
    d.rounded_rectangle([48, 180, 430, 690], 32, fill=(255, 255, 255, 14), outline=(255, 255, 255, 45), width=2)
    glow_a = int(150 * (1 - 0.85 * t))
    for rad, a in [(190, glow_a // 3), (140, glow_a // 2), (95, glow_a)]:
        d.ellipse([239 - rad, 330 - rad, 239 + rad, 330 + rad], fill=AMBER + (a,))
    # shade (trapezoid), stem, base
    shade_a = int(255 * (1 - 0.45 * t))
    d.polygon([(175, 240), (303, 240), (345, 360), (133, 360)], fill=AMBER_LT + (shade_a,))
    d.polygon([(175, 240), (303, 240), (345, 360), (133, 360)], outline=(217, 138, 43, 255))
    d.rectangle([233, 360, 245, 452], fill=(217, 138, 43))
    d.rounded_rectangle([164, 452, 314, 472], 10, fill=(160, 100, 30))
    d.text((150, 500), "23:00", font=font(64, True), fill=AMBER_LT)
    d.text((168, 574), "lights out", font=font(22), fill=(227, 201, 232))
    # progress bar
    d.rounded_rectangle([88, 622, 390, 640], 9, fill=(255, 255, 255, 35))
    if t > 0:
        d.rounded_rectangle([88, 622, 88 + 302 * t, 640], 9, fill=AMBER)
    done = round(t * len(STEPS))
    d.text((88, 650), f"{done}/{len(STEPS)} steps done · {round(t * 100)}%", font=font(20, True), fill=(247, 227, 194))
    # checklist panel
    d.rounded_rectangle([462, 180, 1152, 690], 32, fill=(255, 255, 255, 14), outline=(255, 255, 255, 45), width=2)
    for i, (time, name, dur) in enumerate(STEPS):
        y = 212 + i * 78
        checked = i < done
        d.rounded_rectangle([494, y, 1120, y + 62], 18, fill=(255, 255, 255, 16 if not checked else 8))
        d.rounded_rectangle([516, y + 16, 546, y + 46], 7, outline=AMBER + (255,), width=3,
                            fill=AMBER + (255,) if checked else None)
        if checked:
            d.line([(522, y + 31), (529, y + 40), (541, y + 22)], fill=(58, 28, 5), width=4)
        col = (180, 160, 190) if checked else (253, 243, 227)
        d.text((566, y + 17), time, font=font(24, True), fill=AMBER_LT if not checked else col)
        d.text((660, y + 18), name, font=font(23), fill=col)
        if checked:
            d.line([(660, y + 32), (660 + d.textlength(name, font=font(23)), y + 32)], fill=col, width=2)
        d.rounded_rectangle([1028, y + 13, 1102, y + 49], 18, fill=AMBER + (45,))
        d.text((1042, y + 20), dur, font=font(19, True), fill=AMBER_LT)
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.5).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=160, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
