#!/usr/bin/env python3
"""Render Kanekt mobile (phone receiver page) mockup, v3 design, for Anik's
approval. Same design system as the approved desktop lower-UI mockup
(kanekt-lower-ui-mockup.png): soft #f8fafc cards, icon chips, count pills,
type chips, blue/green progress bars. Hand-coded with PIL — no AI image
generation, text stays clean. Phone viewport 390px rendered at 2x = 780px."""
from PIL import Image, ImageDraw, ImageFont
import os

BASE = os.path.dirname(os.path.abspath(__file__))
# Fixed UI font: Inter (OFL), same files the receiver page will serve in
# v1.0.8 — no system font, so the page looks identical on every phone.
# Bold maps to SemiBold: the right UI-heading weight for Inter.
FONTS = os.path.join(BASE, "..", "src-tauri", "assets", "fonts")
F = lambda s, b=False: ImageFont.truetype(
    os.path.join(FONTS, "Inter-SemiBold.ttf" if b else "Inter-Regular.ttf"), s)

BLUE = (29, 78, 216); DBLUE = (30, 64, 175); LBLUE = (219, 234, 254)
DARK = (27, 27, 27); GREY = (107, 114, 128); LGREY = (75, 85, 99)
BORDER = (213, 213, 213); EBORDER = (229, 231, 235); CARD = (248, 250, 252)
WHITE = (255, 255, 255); GREEN = (22, 163, 74); LGREEN = (220, 252, 231)

W = 780
H = 1600  # phone viewport; footer pinned at the bottom
img = Image.new("RGB", (W, H), WHITE)
d = ImageDraw.Draw(img)

BX = 36
CW = 708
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
    w = int(d.textlength(s, font=font)) + 28
    rr(x_right - w, y, x_right, y + 44, 22, fill=fill)
    txt(x_right - w // 2, y + 9, s, font, fg, anchor="ma")
    return w

def card_open(y, height):
    rr(BX, y, X1, y + height, 24, fill=CARD, outline=EBORDER, width=2)
    return y + 24

def card_head_row(y, icon_kind, title, badge=None, badge_fill=None, badge_fg=WHITE):
    rr(BX + 24, y, BX + 80, y + 56, 14, fill=LBLUE if icon_kind != "dot" else LGREEN)
    cx, cy = BX + 52, y + 28
    if icon_kind == "down":
        txt(cx, cy - 18, "↓", F(30, True), BLUE, anchor="ma")
    elif icon_kind == "up":
        txt(cx, cy - 18, "↑", F(30, True), BLUE, anchor="ma")
    elif icon_kind == "dot":
        d.ellipse([cx - 9, cy - 9, cx + 9, cy + 9], fill=GREEN)
    txt(BX + 96, y + 12, title, F(26, True))
    if badge:
        pill_r(X1 - 24, y + 6, badge, badge_fill, badge_fg, F(22, True))
    return y + 56

def hairline(y, x0=BX + 24, x1=X1 - 24):
    d.line([(x0, y), (x1, y)], fill=EBORDER, width=2)

# ---------- header ----------
logo = Image.open(os.path.join(BASE, "..", "src-tauri", "icons", "icon.png")).convert("RGBA")
logo_big = logo.resize((64, 64))
mask = Image.new("L", (64, 64), 0)
ImageDraw.Draw(mask).rounded_rectangle([0, 0, 64, 64], radius=10, fill=255)
img.paste(logo_big, (BX, 36), mask)
txt(BX + 80, 52, "Kanekt", F(34, True))
# No header "Connected" indicator — the device card below carries the
# single connected indicator (Anik: one is enough on mobile).
y = 140

# ---------- 1. Connected to BRYAN (device card) ----------
y0 = y
h = 24 + 56 + 16 + 72 + 24
card_open(y0, h)
hy = card_head_row(y0 + 24, "dot", "Connected to")
ry = hy + 16
d.ellipse([BX + 24, ry, BX + 88, ry + 64], fill=LBLUE)
txt(BX + 56, ry + 18, "PC", F(22, True), BLUE, anchor="ma")
txt(BX + 104, ry + 2, "BRYAN", F(26, True))
txt(BX + 104, ry + 38, "192.168.31.101  ·  Windows PC", F(22), GREY)
pill_r(X1 - 24, ry + 10, "Connected", LGREEN, GREEN, F(21, True))
y = y0 + h + 20

# ---------- PIN row ----------
txt(BX, y + 4, "PIN", F(24), GREY)
txt(BX + 64, y, "6 7 5 7 9 3", F(28, True))
y += 56

# ---------- 2. Files to download ----------
y0 = y
h = 24 + 56 + 16 + 88 + 12 + 88 + 24
card_open(y0, h)
hy = card_head_row(y0 + 24, "down", "Files to download", badge="2", badge_fill=BLUE)
ry = hy + 16
for i, (name, size, tag, chipfill, chipfg) in enumerate([
        ("Annual Report 2025.pdf", "2.4 MB · PDF", "PDF", (239, 246, 255), BLUE),
        ("Family Photo.jpg", "1.1 MB · JPG", "JPG", (236, 253, 245), GREEN)]):
    if i:
        hairline(ry - 6)
    # Download button (right)
    blabel = "Download"
    bw = int(d.textlength(blabel, font=F(22, True))) + 36
    bx1 = X1 - 24
    rr(bx1 - bw, ry + 6, bx1, ry + 58, 12, fill=BLUE)
    txt(bx1 - bw // 2, ry + 18, blabel, F(22, True), WHITE, anchor="ma")
    rr(BX + 24, ry, BX + 88, ry + 64, 12, fill=chipfill)
    txt(BX + 56, ry + 20, tag, F(20, True), chipfg, anchor="ma")
    name_max = (bx1 - bw - 16) - (BX + 104)
    txt(BX + 104, ry + 6, trunc(name, F(25, True), name_max), F(25, True))
    txt(BX + 104, ry + 40, size, F(21), GREY)
    ry += 100
y = y0 + h + 24

# ---------- 3. Send a file to this PC ----------
y0 = y
h = 24 + 56 + 16 + 150 + 20 + 118 + 20 + 64 + 24
card_open(y0, h)
hy = card_head_row(y0 + 24, "up", "Send a file to this PC")
dz = hy + 16
dashed_rect(BX + 24, dz, X1 - 24, dz + 150)
txt(BX + CW // 2, dz + 22, "⇪", F(36, True), BLUE, anchor="ma")
txt(BX + CW // 2, dz + 76, "Choose files", F(26, True), anchor="ma")
fy = dz + 150 + 20
# selected file: uploading 62%
txt(BX + 24, fy, trunc("Movie Night.mp4", F(25, True), 420), F(25, True))
pill_r(X1 - 24, fy - 4, "Uploading", (219, 234, 254), DBLUE, F(21, True))
fy += 46
rr(BX + 24, fy, X1 - 24, fy + 16, 8, fill=(229, 231, 235))
rr(BX + 24, fy, BX + 24 + int((X1 - 48) * 0.62), fy + 16, 8, fill=BLUE)
fy += 30
txt(BX + 24, fy, "6.2 MB / 10 MB  ·  62%  ·  12.4 MB/s", F(22), GREY)
fy += 42
rr(BX + 24, fy, X1 - 24, fy + 64, 12, fill=BLUE)
txt(BX + CW // 2, fy + 16, "Upload", F(26, True), WHITE, anchor="ma")
y = y0 + h + 24

# ---------- footer (pinned at the bottom of the viewport) ----------
fy = H - 62
d.line([(0, fy - 14), (W, fy - 14)], fill=(238, 238, 238), width=2)
txt(W // 2, fy, "Kanekt 1.0.7 - © MD ANIK BISWAS", F(23), GREY, anchor="ma")

img = img.crop((0, 0, W, H))
out = os.path.join(os.path.expanduser("~"), "workspace", "your_files", "kanekt-mobile-ui-v3.png")
img.save(out)
print("saved", out, img.size)
