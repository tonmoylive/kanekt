#!/usr/bin/env python3
"""Render Kanekt UI v2 mockup (portrait, light, standard UI) as a PNG with PIL.
Real text, real QR — no AI image generation, so nothing is garbled."""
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

def window(x, label, y0=58, height=800):
    txt(x + 4, 30, label, F(13), GREY)
    # shadow
    rr(x + 3, y0 + 4, x + 423, y0 + height + 4, 10, fill=(210, 210, 210))
    rr(x, y0, x + 420, y0 + height, 10, fill=WHITE, outline=BORDER, width=1)
    # title bar
    d.line([(x, y0 + 40), (x + 420, y0 + 40)], fill=EBORDER, width=1)
    rr(x + 14, y0 + 10, x + 34, y0 + 30, 5, fill=BLUE)
    txt(x + 24, y0 + 12, "K", F(12, True), WHITE, anchor="ma")
    txt(x + 42, y0 + 12, "Kanekt", F(13, True))
    d.line([(x + 356, y0 + 20), (x + 368, y0 + 20)], fill=(85, 85, 85), width=2)
    txt(x + 398, y0 + 10, "✕", F(13), (85, 85, 85), anchor="ma")
    return y0 + 40

def footer(x, y0, height):
    fy = y0 + height - 38
    d.line([(x, fy), (x + 420, fy)], fill=(238, 238, 238), width=1)
    txt(x + 210, fy + 11, "Kanekt 1.0.3 - Develop by MD ANIK BISWAS", F(12), GREY, anchor="ma")

# ---------- Left window: Main — Send ----------
lx = 10
top = window(lx, "Main — Send")
bx = lx + 20  # content x
cw = 380      # content width
y = top + 16
qr = Image.open(os.path.join(BASE, "qr.png")).convert("RGB").resize((168, 168))
img.paste(qr, (lx + 126, y))
rr(lx + 118, y - 8, lx + 302, y + 176, 8, outline=EBORDER, width=1)
y += 196
# link row
rr(bx, y, bx + 288, y + 38, 6, outline=(209, 213, 219), width=1)
txt(bx + 10, y + 10, "http://192.168.31.101:8080/?pin=618234", F(13))
rr(bx + 296, y, bx + cw, y + 38, 6, fill=BLUE)
txt(bx + 338, y + 10, "Copy", F(13, True), WHITE, anchor="ma")
y += 50
# PIN row
txt(bx, y + 2, "PIN", F(13), GREY)
txt(bx + 36, y, "618234", F(15, True))
txt(bx + cw, y + 2, "Regenerate", F(13, True), BLUE, anchor="ra")
y += 34
# tabs
rr(bx, y, bx + cw, y + 42, 8, fill=(243, 244, 246), outline=EBORDER, width=1)
rr(bx + 3, y + 3, bx + 187, y + 39, 6, fill=WHITE)
txt(bx + 95, y + 11, "↑  Send", F(13, True), anchor="ma")
txt(bx + 285, y + 11, "↓  Receive", F(13, True), LGREY, anchor="ma")
y += 58
# dropzone
dashed_rect(bx, y, bx + cw, y + 108)
txt(bx + cw // 2, y + 16, "⇪", F(22, True), BLUE, anchor="ma")
txt(bx + cw // 2, y + 46, "Drop files here", F(14, True), anchor="ma")
rr(bx + 62, y + 72, bx + 182, y + 72 + 34, 6, fill=BLUE)
txt(bx + 122, y + 80, "Browse Files", F(13, True), WHITE, anchor="ma")
rr(bx + 192, y + 72, bx + 318, y + 72 + 34, 6, outline=(209, 213, 219), width=1)
txt(bx + 255, y + 80, "Browse Folder", F(13, True), anchor="ma")
y += 126
# shared files
txt(bx, y, "Shared files", F(13, True))
txt(bx + 92, y, "— 2 files, 3.5 MB", F(13), GREY)
y += 26
for name, size, tag in [("report.pdf", "2.4 MB", "PDF"), ("photo.jpg", "1.1 MB", "JPG")]:
    rr(bx, y, bx + cw, y + 50, 8, outline=EBORDER, width=1)
    rr(bx + 10, y + 10, bx + 40, y + 40, 6, fill=(239, 246, 255))
    txt(bx + 25, y + 18, tag, F(10, True), BLUE, anchor="ma")
    txt(bx + 50, y + 16, name, F(13))
    txt(bx + cw - 40, y + 16, size, F(12), GREY, anchor="ra")
    txt(bx + cw - 14, y + 14, "×", F(16), (156, 163, 175), anchor="ma")
    y += 58
y += 2
txt(bx, y, "Nearby devices", F(13, True))
y += 26
rr(bx, y, bx + cw, y + 50, 8, outline=EBORDER, width=1)
rr(bx + 10, y + 10, bx + 40, y + 40, 6, fill=(239, 246, 255))
txt(bx + 25, y + 18, "PC", F(10, True), BLUE, anchor="ma")
txt(bx + 50, y + 16, "DESKTOP-ANIK", F(13))
txt(bx + cw - 72, y + 16, "192.168.31.105", F(12), GREY, anchor="ra")
rr(bx + cw - 62, y + 10, bx + cw - 10, y + 40, 6, outline=(209, 213, 219), width=1)
txt(bx + cw - 36, y + 18, "Open", F(12, True), anchor="ma")
footer(lx, 58, 800)
# floating toast (bottom-right of left window)
tx0, ty0 = lx + 420 - 148, 58 + 800 - 96
rr(tx0, ty0, tx0 + 134, ty0 + 38, 8, fill=(17, 24, 39))
d.ellipse([tx0 + 10, ty0 + 10, tx0 + 28, ty0 + 28], fill=(34, 197, 94))
txt(tx0 + 19, ty0 + 12, "✓", F(11, True), WHITE, anchor="ma")
txt(tx0 + 36, ty0 + 10, "File added", F(13), WHITE)

# ---------- Right window: Settings ----------
rx = 510
top2 = window(rx, "Settings — History included")
bx = rx + 20
y = top2 + 18
txt(bx, y, "Settings", F(17, True))
y += 36
for k, v, btn in [("Download folder", "Downloads\\Kanekt", "Change"), ("Port", "Auto (8080)", None), ("Require PIN", None, "TOGGLE")]:
    d.line([(bx, y + 44), (bx + cw, y + 44)], fill=(238, 238, 238), width=1)
    txt(bx, y + 12, k, F(13))
    if v:
        txt(bx + cw - (92 if btn else 0), y + 12, v, F(12), LGREY, anchor="ra")
    if btn == "Change":
        rr(bx + cw - 82, y + 4, bx + cw, y + 34, 6, outline=(209, 213, 219), width=1)
        txt(bx + cw - 41, y + 11, "Change", F(12, True), anchor="ma")
    if btn == "TOGGLE":
        rr(bx + cw - 38, y + 8, bx + cw, y + 30, 20, fill=BLUE)
        d.ellipse([bx + cw - 19, y + 11, bx + cw - 3, y + 27], fill=WHITE)
    y += 46
y += 6
txt(bx, y, "History", F(13, True))
y += 26
for name, meta in [("report.pdf", "Sent · 2.4 MB · Today, 5:12 PM"),
                   ("photo.jpg", "Received · 1.1 MB · Today, 5:04 PM"),
                   ("notes.txt", "Sent · 12 KB · Yesterday")]:
    d.line([(bx, y + 38), (bx + cw, y + 38)], fill=(238, 238, 238), width=1)
    txt(bx, y + 10, name, F(13))
    txt(bx + cw, y + 11, meta, F(12), GREY, anchor="ra")
    y += 40
y += 14
rr(bx, y, bx + 118, y + 38, 6, outline=(209, 213, 219), width=1)
txt(bx + 59, y + 10, "Clear history", F(13, True), anchor="ma")
footer(rx, 58, 800)

out = os.path.join(BASE, "kanekt-ui-v2.png")
img.save(out)
print("saved", out, img.size)
