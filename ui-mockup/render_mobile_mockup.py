#!/usr/bin/env python3
"""Mobile receiver mockup — what the phone sees after scanning the QR code.
Same light, standard UI as the desktop v2 mockup. Real text, PIL-rendered."""
from PIL import Image, ImageDraw, ImageFont
import os

BASE = os.path.dirname(os.path.abspath(__file__))
F = lambda s, b=False: ImageFont.truetype(
    "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if b else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", s)

BLUE = (29, 78, 216); DARK = (27, 27, 27); GREY = (107, 114, 128)
LGREY = (75, 85, 99); BORDER = (213, 213, 213); EBORDER = (229, 231, 235)
WHITE = (255, 255, 255); BG = (233, 233, 233)

W, H = 940, 930
img = Image.new("RGB", (W, H), BG)
d = ImageDraw.Draw(img)

def rr(x0, y0, x1, y1, r, fill=None, outline=None, width=1):
    d.rounded_rectangle([x0, y0, x1, y1], radius=r, fill=fill, outline=outline, width=width)

def txt(x, y, s, font, fill=DARK, anchor="la"):
    d.text((x, y), s, font=font, fill=fill, anchor=anchor)

def dashed_rect(x0, y0, x1, y1, color=(195, 203, 214), dash=7, gap=5, width=2):
    for x in range(x0, x1, dash + gap):
        d.line([(x, y0), (min(x + dash, x1), y0)], fill=color, width=width)
        d.line([(x, y1), (min(x + dash, x1), y1)], fill=color, width=width)
    for y in range(y0, y1, dash + gap):
        d.line([(x0, y), (x0, min(y + dash, y1))], fill=color, width=width)
        d.line([(x1, y), (x1, min(y + dash, y1))], fill=color, width=width)

# phone frame centred
px, pw, y0, ph = 270, 400, 58, 810
txt(px + 4, 30, "Mobile — after QR scan", F(13), GREY)
rr(px + 3, y0 + 4, px + pw + 3, y0 + ph + 4, 22, fill=(205, 205, 205))
rr(px, y0, px + pw, y0 + ph, 22, fill=WHITE, outline=(180, 180, 180), width=1)
# notch / speaker
rr(px + 170, y0 + 10, px + 230, y0 + 16, 3, fill=(220, 220, 220))
# browser address bar
d.line([(px, y0 + 34), (px + pw, y0 + 34)], fill=EBORDER, width=1)
rr(px + 14, y0 + 44, px + pw - 14, y0 + 76, 18, fill=(243, 244, 246))
txt(px + 30, y0 + 53, "192.168.31.101:8080/?pin=618234", F(12), LGREY)
txt(px + pw - 30, y0 + 52, "⋮", F(14), LGREY, anchor="ma")
d.line([(px, y0 + 86), (px + pw, y0 + 86)], fill=EBORDER, width=1)

bx = px + 20
cw = pw - 40
y = y0 + 102
# header
rr(bx, y, bx + 30, y + 30, 7, fill=BLUE)
txt(bx + 15, y + 5, "K", F(13, True), WHITE, anchor="ma")
txt(bx + 40, y + 4, "Kanekt", F(17, True))
# connected pill
d.ellipse([bx + cw - 118, y + 10, bx + cw - 108, y + 20], fill=(34, 197, 94))
txt(bx + cw - 102, y + 6, "Connected", F(12, True), (22, 163, 74))
y += 48
# PIN row
txt(bx, y, "PIN", F(13), GREY)
txt(bx + 34, y - 2, "618234", F(15, True))
y += 34
d.line([(bx, y), (bx + cw, y)], fill=(238, 238, 238), width=1)
y += 16
# Files to download
txt(bx, y, "Files to download", F(15, True))
y += 30
for name, size, tag in [("report.pdf", "2.4 MB", "PDF"), ("photo.jpg", "1.1 MB", "JPG")]:
    rr(bx, y, bx + cw, y + 56, 8, outline=EBORDER, width=1)
    rr(bx + 10, y + 12, bx + 42, y + 44, 6, fill=(239, 246, 255))
    txt(bx + 26, y + 20, tag, F(10, True), BLUE, anchor="ma")
    txt(bx + 52, y + 12, name, F(13, True))
    txt(bx + 52, y + 32, size, F(12), GREY)
    rr(bx + cw - 96, y + 12, bx + cw - 10, y + 44, 6, fill=BLUE)
    txt(bx + cw - 53, y + 20, "Download", F(12, True), WHITE, anchor="ma")
    y += 66
y += 10
# Send a file to this PC
txt(bx, y, "Send a file to this PC", F(15, True))
y += 30
dashed_rect(bx, y, bx + cw, y + 92)
txt(bx + cw // 2, y + 12, "⇪", F(20, True), BLUE, anchor="ma")
txt(bx + cw // 2, y + 38, "Choose files", F(14, True), anchor="ma")
rr(bx + 118, y + 62, bx + 242, y + 62 + 0, 0)  # spacer, no-op
y += 106
# selected file + progress
rr(bx, y, bx + cw, y + 64, 8, outline=EBORDER, width=1)
txt(bx + 12, y + 10, "IMG_2041.jpg", F(13, True))
txt(bx + cw - 12, y + 10, "3.2 MB", F(12), GREY, anchor="ra")
rr(bx + 12, y + 34, bx + cw - 12, y + 42, 4, fill=(229, 231, 235))
rr(bx + 12, y + 34, bx + 12 + int((cw - 24) * 1.0), y + 42, 4, fill=BLUE)
txt(bx + 12, y + 48, "Uploaded", F(12), GREY)
y += 80
rr(bx, y, bx + cw, y + 44, 6, fill=BLUE)
txt(bx + cw // 2, y + 12, "Upload", F(14, True), WHITE, anchor="ma")
y += 60
# footer inside phone
fy = y0 + ph - 44
d.line([(px, fy), (px + pw, fy)], fill=(238, 238, 238), width=1)
txt(px + pw // 2, fy + 12, "Kanekt 1.0.3 - Develop by MD ANIK BISWAS", F(11), GREY, anchor="ma")
# floating toast bottom-right
tx0, ty0 = px + pw - 168, fy - 52
rr(tx0, ty0, tx0 + 154, ty0 + 38, 8, fill=(17, 24, 39))
d.ellipse([tx0 + 10, ty0 + 10, tx0 + 28, ty0 + 28], fill=(34, 197, 94))
txt(tx0 + 19, ty0 + 12, "✓", F(11, True), WHITE, anchor="ma")
txt(tx0 + 36, ty0 + 10, "Upload complete", F(12), WHITE)

out = os.path.join(BASE, "kanekt-mobile-ui-v2.png")
img.save(out)
print("saved", out, img.size)
