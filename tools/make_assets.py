#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Reflects the dark fuchsia funnel UI: centered stage bars narrowing down,
the Screening bottleneck glowing, health score card on the side.
"""
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#e879f9"
ACCENT2 = "#a21caf"
STAGES = [
    ("Application", 480, "43.8% pass", False),
    ("Screening", 210, "45.7% pass", True),
    ("Interview", 96, "56.2% pass", False),
    ("Technical test", 54, "70.4% pass", False),
    ("Offer", 38, "76.3% pass", False),
    ("Hired", 29, "82.8% pass", False),
]


def font(size, bold=False):
    p = ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold
         else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf")
    if os.path.exists(p):
        return ImageFont.truetype(p, size)
    return ImageFont.load_default()


def hx(c):
    return tuple(int(c[i:i + 2], 16) for i in (1, 3, 5))


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (22, 4, 26))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(22 + int(14 * y / H), 4 + int(4 * y / H),
                                       26 + int(20 * y / H)))
    d.ellipse([-180, -220, 420, 320], fill=hx(ACCENT2) + (70,))
    d.ellipse([820, 420, 1360, 900], fill=hx(ACCENT) + (42,))
    # top bar pills
    d.rounded_rectangle([48, 36, 620, 92], 28, fill=(255, 255, 255, 18),
                        outline=(255, 255, 255, 45))
    d.text((72, 50), "ARA 1271 · Recruitment Consultant",
           font=font(25, True), fill=(253, 244, 255))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28,
                            fill=hx(ACCENT) if i == 0 else (255, 255, 255, 20))
        d.text((x + 16, 52), lab, font=font(20, True),
               fill=(74, 4, 78) if i == 0 else (250, 232, 255))
    d.text((52, 116), "Hiring funnel · bottleneck diagnosis",
           font=font(30, True), fill=(253, 244, 255))
    # funnel panel
    d.rounded_rectangle([48, 172, 700, 700], 32, fill=(255, 255, 255, 14),
                        outline=(255, 255, 255, 48), width=2)
    cx, maxw = 374, 560
    for i, (name, entered, conv, hot) in enumerate(STAGES):
        y = 196 + i * 82
        w = max(440, int(maxw * (0.35 + 0.65 * entered / 480) * (0.92 + 0.08 * t)))
        x0, x1 = cx - w // 2, cx + w // 2
        if hot:
            glow = int(10 + 8 * t)
            d.rounded_rectangle([x0 - glow, y - glow, x1 + glow, y + 62 + glow], 24,
                                outline=hx(ACCENT) + (160,), width=4)
            fill = hx(ACCENT) + (235,)
        else:
            fill = hx(ACCENT2) + (200,)
        d.rounded_rectangle([x0, y, x1, y + 62], 18, fill=fill,
                            outline=(240, 171, 252, 220), width=2)
        label = f"{name} · {entered} · BOTTLENECK" if hot else f"{name} · {entered} · {conv}"
        tw = d.textlength(label, font=font(19, True))
        d.text((cx - tw / 2, y + 17), label, font=font(19, True),
               fill=(74, 4, 78) if hot else (253, 244, 255))
        if i < len(STAGES) - 1:
            d.polygon([(cx - 10, y + 66), (cx + 10, y + 66), (cx, y + 80)],
                      fill=hx(ACCENT))
    # side cards
    cards = [("FUNNEL HEALTH", "61.75 / 100"), ("BOTTLENECK", "Screening"),
             ("OVERALL CONVERSION", "5.0%"), ("WAITING", "185")]
    for i, (lab, val) in enumerate(cards):
        y = 172 + i * 134
        d.rounded_rectangle([732, y, 1152, y + 116], 28,
                            fill=(255, 255, 255, 16), outline=(255, 255, 255, 45))
        d.text((762, y + 18), lab, font=font(19, True), fill=hx(ACCENT))
        d.text((762, y + 50), val, font=font(40, True), fill=(255, 255, 255))
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.35).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
