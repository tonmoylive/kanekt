#!/usr/bin/env python3
"""Render Kanekt desktop mockup: Connected devices panel beside the QR code.
Top row = QR (left) + Connected devices panel (right). Below: link, PIN,
tabs, dropzone, then Shared files / Active transfers / Nearby devices cards
(Connected devices is NOT repeated below). Hand-coded with PIL — no AI
image generation, text stays clean."""
from PIL import Image, ImageDraw, ImageFont
import os

BASE = os.path.dirname(os.path.abspath(__file__))
F = lambda s, b=False: ImageFont.truetype(
    "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if b else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", s)

BLUE = (29, 78, 216); DBLUE = (30, 64, 175); LBLUE = (219, 234, 254)
DARK = (27, 27, 27); GREY = (107, 114, 128); LGREY = (75, 85, 99)
BORDER = (213, 213, 213); EBORDER = (229, 231, 235); CARD = (248, 250, 252)
WHITE = (255, 255, 255); GREEN = (22, 163, 74); LGREEN = (220, 252, 231)

W = 880
H = 2600  # cropped at the end
img = Image.new("RGB", (W, H), WHITE)
d = ImageDraw.Draw(img)

BX = 40            # content x
CW = 800           # content width
X1 = BX + CW

def rr(x0, y0, x1, y1, r, fill=None, outline=None, width=1):
    d.rounded_rectangle([x0, y0, x1, y1], radius=r, fill=fill, outline=outline, width=width)

def txt(x, y, s, font, fill=DARK, anchor="la"):
    d.text((x, y), s, font=font, fill=fill, anchor=anchor)

def trunc(s, font, maxw):
    if d.textlength(s, font=font) <= maxw:
        return s
    while s and d.textlength(s + "…", font=font) > maxw:
        s = s[:-1]
    return s + "…"

def dashed_rect(x0, y0, x1, y1, color=(195, 203, 214), dash=14, gap=10, width=3):
    for x in range(x0, x1, dash + gap):
        d.line([(x, y0), (min(x + dash, x1), y0)], fill=color, width=width)
        d.line([(x, y1), (min(x + dash, x1), y1)], fill=color, width=width)
    for y in range(y0, y1, dash + gap):
        d.line([(x0, y), (x0, min(y + dash, y1))], fill=color, width=width)
        d.line([(x1, y), (x1, min(y + dash, y1))], fill=color, width=width)

def pill_r(x_right, y, s, fill, fg, font):
    """Pill whose right edge is x_right."""
    w = int(d.textlength(s, font=font)) + 28
    rr(x_right - w, y, x_right, y + 44, 22, fill=fill)
    txt(x_right - w // 2, y + 9, s, font, fg, anchor="ma")
    return w

def pill_small_r(x_right, y, s, fill, fg, font):
    """Smaller pill for the narrow Connected panel (font 19, less padding).
    Height 34 so it sits on the name line only and never overlaps the
    sub-line below it."""
    w = int(d.textlength(s, font=font)) + 24
    rr(x_right - w, y, x_right, y + 34, 17, fill=fill)
    txt(x_right - w // 2, y + 7, s, font, fg, anchor="ma")
    return w

def gear(cx, cy, r=13, col=BLUE):
    d.ellipse([cx - r, cy - r, cx + r, cy + r], outline=col, width=4)
    d.ellipse([cx - 4, cy - 4, cx + 4, cy + 4], fill=col)
    import math
    for k in range(8):
        a = math.pi * k / 4
        x0, y0 = cx + int((r - 2) * math.cos(a)), cy + int((r - 2) * math.sin(a))
        x1, y1 = cx + int((r + 8) * math.cos(a)), cy + int((r + 8) * math.sin(a))
        d.line([(x0, y0), (x1, y1)], fill=col, width=4)

def folder_icon(cx, cy, s=44, col=BLUE):
    w, h = int(s * 0.92), int(s * 0.72)
    x0, y0 = cx - w // 2, cy - h // 2
    d.rounded_rectangle([x0, y0 + 8, x0 + w, y0 + h], radius=5, outline=col, width=4)
    d.polygon([(x0, y0 + 10), (x0, y0), (x0 + w // 2 - 4, y0), (x0 + w // 2 + 6, y0 + 10)], fill=col)

def wifi_icon(cx, cy, col=BLUE, r0=14):
    for i, r in enumerate((r0, r0 + 16, r0 + 32)):
        d.arc([cx - r, cy - r + 10, cx + r, cy + r + 10], start=225, end=315, fill=col, width=5)
    d.ellipse([cx - 4, cy + 16, cx + 4, cy + 24], fill=col)

def phone_glyph(x, y, col):
    """Small phone outline, top-left (x, y), 24x40."""
    d.rounded_rectangle([x, y, x + 24, y + 40], radius=6, outline=col, width=4)
    d.line([(x + 8, y + 34), (x + 16, y + 34)], fill=col, width=4)

# ---------- title bar ----------
logo = Image.open(os.path.join(BASE, "..", "src-tauri", "icons", "icon.png")).convert("RGBA")
logo_small = logo.resize((36, 36))
img.paste(logo_small, (24, 14), logo_small)
txt(70, 16, "Kanekt", F(24))
txt(W - 24, 16, "—   ▢   ✕", F(24), GREY, anchor="ra")
d.line([(0, 64), (W, 64)], fill=EBORDER, width=2)

# ---------- header ----------
y = 64
logo_big = logo.resize((56, 56))
mask = Image.new("L", (56, 56), 0)
ImageDraw.Draw(mask).rounded_rectangle([0, 0, 56, 56], radius=12, fill=255)
img.paste(logo_big, (BX, y + 22), mask)
txt(BX + 72, y + 30, "Kanekt", F(34, True))
gear(X1 - 176, y + 50)
txt(X1, y + 34, "Settings", F(26, True), BLUE, anchor="ra")
y += 108

# ---------- top row: QR (left) + Connected devices panel (right) ----------
QR_BOX = 332  # 150px QR + 16px padding each side, at 2x
GAP = 24
PX = BX + QR_BOX + GAP  # panel left edge (396)
# QR box
qr = Image.open(os.path.join(BASE, "qr.png")).convert("RGB").resize((300, 300))
rr(BX, y, BX + QR_BOX, y + QR_BOX, 16, outline=EBORDER, width=2)
img.paste(qr, (BX + 16, y + 16))
# Connected devices panel (same height as QR box)
rr(PX, y, X1, y + QR_BOX, 24, fill=CARD, outline=EBORDER, width=2)
# panel header: green-dot chip + title + green count badge "2"
rr(PX + 24, y + 24, PX + 80, y + 80, 14, fill=LGREEN)
d.ellipse([PX + 43, y + 43, PX + 61, y + 61], fill=GREEN)
txt(PX + 96, y + 38, "Connected devices", F(24, True))
pill_r(X1 - 24, y + 30, "2", GREEN, WHITE, F(22, True))
# device rows (104px each). Name at 22 bold (measured 160px) leaves room
# for the pill on the same line; pill height 34 keeps it off the sub-line.
ry = y + 116
for i, (name, sub, avfill, avcol) in enumerate([
        ("Anik's Phone", "192.168.31.105  ·  Android", LGREEN, GREEN),
        ("iPhone", "192.168.31.107  ·  iPhone", LBLUE, BLUE)]):
    if i:
        d.line([(PX + 24, ry - 24), (X1 - 24, ry - 24)], fill=EBORDER, width=2)
    d.ellipse([PX + 24, ry, PX + 88, ry + 64], fill=avfill)
    phone_glyph(PX + 44, ry + 12, avcol)
    txt(PX + 104, ry + 4, trunc(name, F(22, True), 166), F(22, True))
    txt(PX + 104, ry + 42, sub, F(21), GREY)
    pill_small_r(X1 - 24, ry + 2, "Connected", LGREEN, GREEN, F(19, True))
    ry += 104
y += QR_BOX + 24

# ---------- link row ----------
rr(BX, y, BX + 640, y + 76, 12, outline=(209, 213, 219), width=2)
txt(BX + 20, y + 22, "http://192.168.31.101:8080/?pin=348638", F(25))
rr(BX + 656, y, X1, y + 76, 12, fill=BLUE)
txt(BX + 728, y + 22, "Copy", F(25, True), WHITE, anchor="ma")
y += 96
# ---------- PIN row ----------
txt(BX, y + 4, "PIN", F(25), GREY)
txt(BX + 64, y, "348638", F(28, True))
txt(X1, y + 4, "Regenerate", F(25, True), BLUE, anchor="ra")
y += 62
# ---------- tabs ----------
rr(BX, y, X1, y + 84, 16, fill=(243, 244, 246), outline=EBORDER, width=2)
rr(BX + 6, y + 6, BX + 394, y + 78, 12, fill=WHITE)
txt(BX + 200, y + 22, "↑  Send", F(26, True), anchor="ma")
txt(BX + 600, y + 22, "↓  Receive", F(26, True), LGREY, anchor="ma")
y += 104
# ---------- dropzone ----------
dashed_rect(BX, y, X1, y + 216)
txt(BX + CW // 2, y + 24, "⇪", F(40, True), BLUE, anchor="ma")
txt(BX + CW // 2, y + 84, "Drop files here", F(28, True), anchor="ma")
rr(BX + 140, y + 140, BX + 380, y + 140 + 60, 12, fill=BLUE)
txt(BX + 260, y + 156, "Browse Files", F(25, True), WHITE, anchor="ma")
rr(BX + 400, y + 140, BX + 660, y + 140 + 60, 12, outline=(209, 213, 219), width=2)
txt(BX + 530, y + 156, "Browse Folder", F(25, True), anchor="ma")
y += 240

# ---------- lower cards (Connected devices NOT repeated here) ----------
def card_open(y, height):
    rr(BX, y, X1, y + height, 24, fill=CARD, outline=EBORDER, width=2)
    return y + 24

def card_head_row(y, icon_kind, title, badge=None, badge_fill=None, badge_fg=WHITE):
    rr(BX + 24, y, BX + 80, y + 56, 14, fill=LBLUE)
    cx, cy = BX + 52, y + 28
    if icon_kind == "folder":
        folder_icon(cx, cy)
    elif icon_kind == "swap":
        txt(cx, cy - 16, "↑↓", F(26, True), BLUE, anchor="ma")
    elif icon_kind == "wifi":
        wifi_icon(cx, cy)
    txt(BX + 96, y + 12, title, F(26, True))
    if badge:
        pill_r(X1 - 24, y + 6, badge, badge_fill, badge_fg, F(22, True))
    return y + 56

def hairline(y, x0=BX + 24, x1=X1 - 24):
    d.line([(x0, y), (x1, y)], fill=EBORDER, width=2)

# --- 1. Shared files ---
y0 = y
h = 24 + 56 + 16 + 2 * 96 + 12 + 24
card_open(y0, h)
hy = card_head_row(y0 + 24, "folder", "Shared files", badge="2", badge_fill=BLUE)
ry = hy + 16
for i, (name, size, tag, chipfill, tagcol) in enumerate([
        ("Annual Report 2025.pdf", "2.4 MB", "PDF", (239, 246, 255), BLUE),
        ("Family Photo.jpg", "1.1 MB", "JPG", (236, 253, 245), GREEN)]):
    if i:
        hairline(ry - 8)
    rr(BX + 24, ry, BX + 88, ry + 64, 12, fill=chipfill)
    txt(BX + 56, ry + 20, tag, F(20, True), tagcol, anchor="ma")
    txt(BX + 104, ry + 8, trunc(name, F(25), 470), F(25))
    txt(BX + 104, ry + 40, "Shared", F(21), GREY)
    txt(X1 - 64, ry + 8, size, F(23), GREY, anchor="ra")
    txt(X1 - 40, ry + 6, "×", F(30), (156, 163, 175), anchor="ma")
    ry += 96
y = y0 + h + 24

# --- 2. Active transfers ---
y0 = y
h = 24 + 56 + 16 + 2 * 132 + 12 + 24
card_open(y0, h)
hy = card_head_row(y0 + 24, "swap", "Active transfers", badge="1 active", badge_fill=BLUE)
ry = hy + 16
txt(BX + 24, ry, trunc("Movie Night.mp4", F(25, True), 480), F(25, True))
pill_r(X1 - 24, ry - 4, "Downloading", (219, 234, 254), DBLUE, F(21, True))
ry += 44
rr(BX + 24, ry, X1 - 24, ry + 16, 8, fill=(229, 231, 235))
rr(BX + 24, ry, BX + 24 + int((X1 - 48) * 0.62), ry + 16, 8, fill=BLUE)
ry += 30
txt(BX + 24, ry, "6.2 MB / 10 MB  ·  62%  ·  12.4 MB/s", F(22), GREY)
ry += 46
hairline(ry - 8)
txt(BX + 24, ry, trunc("Project Files.zip", F(25, True), 480), F(25, True))
pill_r(X1 - 24, ry - 4, "Done", LGREEN, GREEN, F(21, True))
ry += 44
rr(BX + 24, ry, X1 - 24, ry + 16, 8, fill=(229, 231, 235))
rr(BX + 24, ry, X1 - 24, ry + 16, 8, fill=GREEN)
ry += 30
txt(BX + 24, ry, "18.5 MB / 18.5 MB  ·  100%  ·  Done", F(22), GREY)
y = y0 + h + 24

# --- 3. Nearby devices ---
y0 = y
h = 24 + 56 + 16 + 88 + 24
card_open(y0, h)
hy = card_head_row(y0 + 24, "wifi", "Nearby devices")
ry = hy + 16
d.ellipse([BX + 24, ry, BX + 88, ry + 64], fill=LBLUE)
txt(BX + 56, ry + 18, "PC", F(22, True), BLUE, anchor="ma")
txt(BX + 104, ry + 2, "BRYAN", F(25, True))
txt(BX + 104, ry + 36, "192.168.31.101  ·  Windows PC", F(22), GREY)
bw = int(d.textlength("Connect", font=F(22, True))) + 36
rr(X1 - 24 - bw, ry + 10, X1 - 24, ry + 54, 12, outline=BLUE, width=2)
txt(X1 - 24 - bw // 2, ry + 20, "Connect", F(22, True), BLUE, anchor="ma")
y = y0 + h + 24

# ---------- footer ----------
fy = y + 8
d.line([(0, fy), (W, fy)], fill=(238, 238, 238), width=2)
txt(W // 2, fy + 18, "Kanekt 1.0.8 - © MD ANIK BISWAS", F(23), GREY, anchor="ma")
end = fy + 62

img = img.crop((0, 0, W, end))
out = os.path.join(os.path.expanduser("~"), "workspace", "your_files", "kanekt-qr-connected-mockup.png")
img.save(out)
print("saved", out, img.size)
