"""Menggambar ikon Senja (ikon.ico, ikon-mati.ico) dan gambar installer. Butuh Pillow."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageEnhance, ImageFont

SINI = Path(__file__).parent
AKAR = SINI.parent


def lengkung(a, b, c, n=40):
    t = [i / n for i in range(n + 1)]
    return [tuple((1 - k) ** 2 * a[i] + 2 * k * (1 - k) * b[i] + k * k * c[i] for i in (0, 1)) for k in t]


JAUH = [(0, 48), (16, 36), (30, 46), (46, 34), (64, 47), (64, 64), (0, 64)]
DEKAT = lengkung((0, 55), (18, 45), (36, 52)) + lengkung((36, 52), (54, 59), (64, 51)) + [(64, 64), (0, 64)]


def senja(px):
    """Ukuran kecil memakai gambar yang disederhanakan supaya tetap jelas di dekat jam."""
    kecil = px <= 24
    s = px * 16 / 64  # digambar 16x lebih besar lalu dikecilkan
    g = Image.new("RGB", (px * 16, px * 16), "#2f3f73")
    d = ImageDraw.Draw(g)
    k = lambda t: [(x * s, y * s) for x, y in t]
    d.rectangle(k([(0, 22), (64, 64)]), fill="#b9566a")
    d.rectangle(k([(0, 35), (64, 64)]), fill="#f08a5d")
    r, y = (18, 30) if kecil else (14, 32)
    d.ellipse(k([(32 - r, y - r), (32 + r, y + r)]), fill="#ffdc8a")
    if kecil:
        d.polygon(k([(0, 46), (18, 38), (32, 48), (48, 37), (64, 46), (64, 64), (0, 64)]), fill="#1f2547")
    else:
        d.polygon(k(JAUH), fill="#3b3560")
        d.polygon(k(DEKAT), fill="#171d36")
    m = Image.new("L", g.size, 0)
    ImageDraw.Draw(m).rounded_rectangle((0, 0, g.width - 1, g.height - 1), (10 if kecil else 14) * s, fill=255)
    g.putalpha(m)
    return g.resize((px, px), Image.LANCZOS)


def mati(px):
    g = senja(px)
    a = g.getchannel("A").point(lambda v: v * 55 // 100)
    g = ImageEnhance.Color(g.convert("RGB")).enhance(0.15)
    g.putalpha(a)
    return g


def simpan(nama, buat, ukuran):
    g = [buat(n) for n in ukuran]
    g[-1].save(AKAR / nama, sizes=[(n, n) for n in ukuran], append_images=g[:-1], bitmap_format="bmp" if ukuran[-1] < 256 else "png")


def samping(w, h):
    """Gambar sisi kiri installer: langit senja dengan bukit dan logo OKAI."""
    b = 4
    g = Image.new("RGB", (w * b, h * b))
    d = ImageDraw.Draw(g)
    henti = [(0, (30, 40, 82)), (0.45, (122, 70, 110)), (0.8, (240, 138, 93)), (1, (240, 138, 93))]
    for y in range(h * b):
        p = y / (h * b)
        (p0, c0), (p1, c1) = next((u, v) for u, v in zip(henti, henti[1:]) if p <= v[0])
        f = (p - p0) / (p1 - p0)
        d.line([(0, y), (w * b, y)], fill=tuple(round(u + (v - u) * f) for u, v in zip(c0, c1)))
    s = w * b / 64
    dasar = h * b - 80 * s  # 16 satuan terbawah untuk logo
    k = lambda t: [(x * s, dasar + y * s) for x, y in t]
    d.ellipse(k([(19, 10), (45, 36)]), fill="#ffdc8a")
    for x, y in [(10, -40), (24, -28), (50, -46), (40, -18), (56, -8), (8, -10)]:
        d.ellipse(k([(x - 0.5, y - 0.5), (x + 0.5, y + 0.5)]), fill="#ffffff")
    naik = lambda t, n: [(x, y - n if y < 64 else y) for x, y in t]
    d.polygon(k(naik(JAUH, 12)), fill="#3b3560")
    d.polygon(k(naik(DEKAT, 10)), fill="#171d36")
    d.rectangle((0, dasar + 63 * s, w * b, h * b), fill="#171d36")
    logo = Image.open(SINI / "logo-okai.png")
    lw = round(w * b * 0.62)
    logo = logo.resize((lw, round(logo.height * lw / logo.width)), Image.LANCZOS)
    y = h * b - logo.height - round(h * b * 0.05)
    g.paste(logo, ((w * b - lw) // 2, y), logo)
    f = ImageFont.truetype("segoeui.ttf", round(w * b * 0.066))
    d.text((w * b / 2, y - round(h * b * 0.015)), "apps by", font=f, fill="#a3afc2", anchor="ms")
    return g.resize((w, h), Image.LANCZOS)


simpan("ikon.ico", senja, [16, 20, 24, 32, 40, 48, 64, 128, 256])
simpan("ikon-mati.ico", mati, [16, 20, 24, 32, 40, 48])
samping(164, 314).save(SINI / "samping-1x.bmp")
samping(328, 628).save(SINI / "samping-2x.bmp")
senja(256).resize((58, 58), Image.LANCZOS).save(SINI / "kecil-1x.png")
senja(256).resize((116, 116), Image.LANCZOS).save(SINI / "kecil-2x.png")
