//! Tata letak dan gambar panel serta bar persen (Direct2D). Satuan: piksel pada skala 100%.
//! Dua tampilan: Cakrawala (pemandangan senja) dan Ringkas (bar besar dan kotak tombol).

use crate::bahasa::teks;
use crate::inti::{Setelan, MIN, WARM_MIN};
use windows::core::{w, Result, BOOL, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;
use windows_numerics::{Matrix3x2, Vector2};

pub const LEBAR: f32 = 306.0;
pub const BAR: (f32, f32) = (220.0, 46.0);
const LANGIT: f32 = 190.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum K {
    Nyala,
    Level,
    Mode(usize),
    Fokus,
    Kuning,
    Tingkat,
    Jadwal,
    /// 0 jam mulai, 1 menit mulai, 2 jam selesai, 3 menit selesai.
    Jam(usize),
    LevelMalam,
    Mon(usize),
    Atur,
    Kembali,
    Bahasa(usize),
    Gaya(usize),
    MulaiOtomatis,
}

pub struct Tampak {
    pub cfg: Setelan,
    pub mon: Vec<(String, bool)>,
    pub sorot: Option<K>,
    pub fokus: Option<K>,
    pub keyboard: bool,
    pub gelap: bool,
    pub pengaturan: bool,
    pub mulai_otomatis: bool,
}

type R = D2D_RECT_F;
fn r(x: f32, y: f32, w: f32, h: f32) -> R {
    R { left: x, top: y, right: x + w, bottom: y + h }
}

/// Daftar kontrol beserta kotaknya, dan tinggi panel.
pub fn susun(c: &Setelan, n_mon: usize, pengaturan: bool) -> (Vec<(K, R)>, f32) {
    let mut v = vec![];
    if pengaturan {
        v.push((K::Kembali, r(8.0, 8.0, 36.0, 36.0)));
        for i in 0..2 {
            v.push((K::Bahasa(i), r(121.0 + 83.0 * i as f32, 54.0, 83.0, 32.0)));
            v.push((K::Gaya(i), r(121.0 + 83.0 * i as f32, 96.0, 83.0, 32.0)));
        }
        v.push((K::MulaiOtomatis, r(0.0, 134.0, LEBAR, 40.0)));
        return (v, 306.0);
    }
    let mut y;
    if c.ringkas {
        v.push((K::Nyala, r(250.0, 14.0, 40.0, 22.0)));
        v.push((K::Level, r(16.0, 50.0, 274.0, 50.0)));
        y = 110.0;
        if c.kuning {
            v.push((K::Tingkat, r(16.0, y, 274.0, 50.0)));
            y += 60.0;
        }
        let kotak: Vec<K> = [K::Kuning, K::Jadwal].into_iter().chain((0..n_mon).map(K::Mon)).collect();
        for (i, k) in kotak.iter().enumerate() {
            let sendiri = i == kotak.len() - 1 && i % 2 == 0;
            v.push((*k, r(16.0 + 141.0 * (i % 2) as f32, y, if sendiri { 274.0 } else { 133.0 }, 46.0)));
            if i % 2 == 1 || sendiri {
                y += 54.0;
            }
        }
        y += 4.0;
        y = waktu(c, &mut v, y);
        y = mode(&mut v, y);
        y = fokus(n_mon, &mut v, y);
    } else {
        v.push((K::Nyala, r(250.0, 16.0, 40.0, 22.0)));
        v.push((K::Level, r(0.0, 0.0, LEBAR, LANGIT)));
        y = mode(&mut v, LANGIT + 12.0);
        y = fokus(n_mon, &mut v, y);
        v.push((K::Kuning, r(0.0, y, LEBAR, 40.0)));
        y += 40.0;
        if c.kuning {
            v.push((K::Tingkat, r(16.0, y, 222.0, 30.0)));
            y += 36.0;
        }
        v.push((K::Jadwal, r(0.0, y, LEBAR, 40.0)));
        y = waktu(c, &mut v, y + 40.0) + 8.0;
        for i in 0..n_mon {
            let sendiri = i == n_mon - 1 && i % 2 == 0;
            v.push((K::Mon(i), r(16.0 + 141.0 * (i % 2) as f32, y, if sendiri { 274.0 } else { 133.0 }, 36.0)));
            if i % 2 == 1 || sendiri {
                y += 44.0;
            }
        }
        y += 4.0;
    }
    v.push((K::Atur, r(262.0, y + 4.0, 36.0, 36.0)));
    (v, y + 44.0)
}

fn waktu(c: &Setelan, v: &mut Vec<(K, R)>, mut y: f32) -> f32 {
    if c.jadwal {
        for (i, x) in [33.0, 75.0, 197.0, 239.0].into_iter().enumerate() {
            v.push((K::Jam(i), r(x, y + 2.0, 34.0, 28.0)));
        }
        v.push((K::LevelMalam, r(16.0, y + 62.0, 222.0, 30.0)));
        y += 100.0;
    }
    y
}

fn mode(v: &mut Vec<(K, R)>, y: f32) -> f32 {
    for i in 0..3 {
        v.push((K::Mode(i), r(16.0 + 94.0 * i as f32, y, 86.0, 44.0)));
    }
    y + 52.0
}

fn fokus(n_mon: usize, v: &mut Vec<(K, R)>, y: f32) -> f32 {
    if n_mon < 2 {
        return y;
    }
    v.push((K::Fokus, r(0.0, y, LEBAR, 40.0)));
    y + 40.0
}

pub fn kena(v: &[(K, R)], x: f32, y: f32) -> Option<K> {
    v.iter().find(|(_, q)| x >= q.left && x < q.right && y >= q.top && y < q.bottom).map(|p| p.0)
}

fn bawah(k: K) -> i32 {
    if k == K::Tingkat { WARM_MIN } else { MIN }
}

fn bagian(k: K, v: i32) -> f32 {
    (v - bawah(k)) as f32 / (100 - bawah(k)) as f32
}

/// Nilai penggeser dari posisi mouse.
pub fn nilai(k: K, q: &R, x: f32, y: f32, ringkas: bool) -> i32 {
    let l = q.right - q.left;
    let p = match (k, ringkas) {
        (K::Level, false) => 1.0 - (y - q.top - 40.0) / 92.0, // matahari dari y=40 turun ke y=132
        (K::Level | K::Tingkat, true) => ((x - q.left) / l - 0.08) / 0.92,
        _ => (x - q.left - 9.0) / (l - 18.0),
    };
    bawah(k) + (p.clamp(0.0, 1.0) * (100 - bawah(k)) as f32).round() as i32
}

struct Warna {
    latar: u32,
    teks: u32,
    lembut: u32,
    garis: u32,
    sorot: u32,
    alur: u32,
    aksen: u32,
    hangat: u32,
    /// Tulisan di atas warna aksen.
    atas: u32,
}

fn warna(gelap: bool, ringkas: bool) -> Warna {
    let a = |latar, teks, lembut, garis, sorot, alur, aksen, hangat, atas| Warna { latar, teks, lembut, garis, sorot, alur, aksen, hangat, atas };
    match (ringkas, gelap) {
        (false, true) => a(0x1a2333, 0xeef2f8, 0xa3afc2, 0x303c50, 0x263145, 0x46536a, 0xff8f61, 0xff8f61, 0x1a2333),
        (false, false) => a(0xffffff, 0x1b2638, 0x5b6678, 0xd5dae2, 0xeef1f5, 0xc3cad5, 0xcf4f24, 0xcf4f24, 0xffffff),
        (true, true) => a(0x2b2b2b, 0xf2f2f2, 0xb6b6b6, 0x424242, 0x393939, 0x4a4a4a, 0x6cb2ff, 0xf0a04b, 0x10161d),
        (true, false) => a(0xf3f3f3, 0x1b1b1b, 0x5d5d5d, 0xd8d8d8, 0xe6e6e6, 0xd2d2d2, 0x0f63c9, 0xb85c00, 0xffffff),
    }
}

pub fn warna_garis(gelap: bool, ringkas: bool) -> COLORREF {
    let g = warna(gelap, ringkas).garis;
    COLORREF((g & 0xff) << 16 | (g & 0xff00) | g >> 16)
}

fn campur(a: u32, b: u32, f: f32) -> u32 {
    let s = |g: u32| {
        let (x, y) = ((a >> g & 0xff) as f32, (b >> g & 0xff) as f32);
        ((x + (y - x) * f.clamp(0.0, 1.0)).round() as u32) << g
    };
    s(16) | s(8) | s(0)
}

fn rgba(w: u32, a: f32) -> D2D1_COLOR_F {
    let f = |g: u32| ((w >> g) & 0xff) as f32 / 255.0;
    D2D1_COLOR_F { r: f(16), g: f(8), b: f(0), a }
}

fn v2(x: f32, y: f32) -> Vector2 {
    Vector2 { X: x, Y: y }
}

#[derive(Clone, Copy)]
enum Ikon {
    Matahari,
    Api,
    Jam,
    Monitor,
    Atur,
    Kembali,
}

pub struct Pelukis {
    d2d: ID2D1Factory,
    target: Option<ID2D1HwndRenderTarget>,
    bulat: ID2D1StrokeStyle,
    kecil: IDWriteTextFormat,
    biasa: IDWriteTextFormat,
    tebal: IDWriteTextFormat,
    besar: IDWriteTextFormat,
    bukit: [ID2D1PathGeometry; 2],
    api: ID2D1PathGeometry,
}

struct Kuas<'a> {
    t: &'a ID2D1HwndRenderTarget,
    s: ID2D1SolidColorBrush,
    p: &'a Pelukis,
}

const KIRI: DWRITE_TEXT_ALIGNMENT = DWRITE_TEXT_ALIGNMENT_LEADING;
const TENGAH: DWRITE_TEXT_ALIGNMENT = DWRITE_TEXT_ALIGNMENT_CENTER;
const KANAN: DWRITE_TEXT_ALIGNMENT = DWRITE_TEXT_ALIGNMENT_TRAILING;

impl Kuas<'_> {
    fn c(&self, w: u32, a: f32) -> &ID2D1SolidColorBrush {
        unsafe { self.s.SetColor(&rgba(w, a)) };
        &self.s
    }
    fn isi(&self, q: R, rad: f32, w: u32, a: f32) {
        unsafe { self.t.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: q, radiusX: rad, radiusY: rad }, self.c(w, a)) }
    }
    fn bingkai(&self, q: R, rad: f32, w: u32, a: f32, tebal: f32) {
        let s = tebal / 2.0;
        let q = R { left: q.left + s, top: q.top + s, right: q.right - s, bottom: q.bottom - s };
        unsafe { self.t.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: q, radiusX: rad, radiusY: rad }, self.c(w, a), tebal, None) }
    }
    fn bulatan(&self, x: f32, y: f32, rad: f32, w: u32, a: f32) {
        unsafe { self.t.FillEllipse(&D2D1_ELLIPSE { point: v2(x, y), radiusX: rad, radiusY: rad }, self.c(w, a)) }
    }
    fn cincin(&self, x: f32, y: f32, rad: f32, w: u32, a: f32, tebal: f32) {
        unsafe { self.t.DrawEllipse(&D2D1_ELLIPSE { point: v2(x, y), radiusX: rad, radiusY: rad }, self.c(w, a), tebal, None) }
    }
    fn garis(&self, titik: &[(f32, f32)], w: u32, a: f32, tebal: f32) {
        for p in titik.windows(2) {
            unsafe { self.t.DrawLine(v2(p[0].0, p[0].1), v2(p[1].0, p[1].1), self.c(w, a), tebal, &self.p.bulat) }
        }
    }
    fn teks(&self, s: &str, f: &IDWriteTextFormat, q: R, rata: DWRITE_TEXT_ALIGNMENT, w: u32, a: f32) {
        let u: Vec<u16> = s.encode_utf16().collect();
        unsafe {
            let _ = f.SetTextAlignment(rata);
            self.t.DrawText(&u, f, &q, self.c(w, a), D2D1_DRAW_TEXT_OPTIONS_CLIP, DWRITE_MEASURING_MODE_NATURAL);
        }
    }
    fn potong(&self, q: R, isi: impl FnOnce()) {
        unsafe {
            self.t.PushAxisAlignedClip(&q, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
            isi();
            self.t.PopAxisAlignedClip();
        }
    }

    fn sakelar(&self, x: f32, y: f32, on: bool, aksen: u32, w: &Warna) {
        let q = r(x, y, 40.0, 22.0);
        if on {
            self.isi(q, 11.0, aksen, 1.0);
            self.bulatan(x + 29.0, y + 11.0, 7.0, w.atas, 1.0);
        } else {
            self.isi(q, 11.0, w.alur, 1.0);
            self.bingkai(q, 11.0, w.lembut, 1.0, 1.0);
            self.bulatan(x + 11.0, y + 11.0, 7.0, w.lembut, 1.0);
        }
    }

    fn geser(&self, q: &R, p: f32, w: &Warna, a: f32) {
        let y = (q.top + q.bottom) / 2.0;
        let x = q.left + 9.0 + p * (q.right - q.left - 18.0);
        self.isi(R { left: q.left, right: q.right, top: y - 3.0, bottom: y + 3.0 }, 3.0, w.alur, a);
        self.isi(R { left: q.left, right: x, top: y - 3.0, bottom: y + 3.0 }, 3.0, w.hangat, a);
        self.bulatan(x, y, 10.0, w.hangat, 1.0);
        self.bulatan(x, y, 9.0, w.latar, 1.0);
        self.bulatan(x, y, 6.5, w.hangat, 1.0);
    }

    fn ikon(&self, i: Ikon, x: f32, y: f32, w: u32, a: f32) {
        let l = |t: &[(f32, f32)]| self.garis(&t.iter().map(|p| (x + p.0, y + p.1)).collect::<Vec<_>>(), w, a, 1.7);
        let o = |cx: f32, cy: f32, rad: f32| self.cincin(x + cx, y + cy, rad, w, a, 1.7);
        match i {
            Ikon::Matahari => {
                o(10.0, 10.0, 3.6);
                for n in 0..8 {
                    let (s, c) = (n as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                    l(&[(10.0 + c * 6.5, 10.0 + s * 6.5), (10.0 + c * 8.0, 10.0 + s * 8.0)]);
                }
            }
            Ikon::Api => unsafe {
                let mut m = Matrix3x2::identity();
                self.t.GetTransform(&mut m);
                self.t.SetTransform(&Matrix3x2::translation(x, y));
                self.t.DrawGeometry(&self.p.api, self.c(w, a), 1.7, &self.p.bulat);
                self.t.SetTransform(&m);
            },
            Ikon::Jam => {
                o(10.0, 10.0, 7.0);
                l(&[(10.0, 6.0), (10.0, 10.3), (12.8, 12.0)]);
            }
            Ikon::Monitor => {
                self.bingkai(r(x + 1.7, y + 2.7, 16.6, 11.6), 2.0, w, a, 1.7);
                l(&[(10.0, 14.0), (10.0, 17.0)]);
                l(&[(7.0, 17.0), (13.0, 17.0)]);
            }
            Ikon::Atur => {
                l(&[(3.0, 6.0), (10.0, 6.0)]);
                l(&[(14.0, 6.0), (17.0, 6.0)]);
                l(&[(3.0, 14.0), (6.0, 14.0)]);
                l(&[(10.0, 14.0), (17.0, 14.0)]);
                o(12.0, 6.0, 2.0);
                o(8.0, 14.0, 2.0);
            }
            Ikon::Kembali => l(&[(12.0, 4.5), (6.5, 10.0), (12.0, 15.5)]),
        }
    }

    /// Langit senja: matahari turun dan bintang muncul saat layar makin redup.
    fn langit(&self, c: &Setelan, mati: &str) {
        let f = bagian(K::Level, c.level);
        let d = 1.0 - f;
        let k = if c.kuning { c.tingkat_kuning as f32 / 100.0 } else { 0.0 };
        let atas = campur(0x2f86cc, 0x121a33, d);
        let bawah = campur(campur(0xd8ecf6, 0x4a5f86, d), 0xff9a5c, 0.25 + 0.6 * k);
        self.potong(r(0.0, 0.0, LEBAR, LANGIT), || unsafe {
            let henti = [
                D2D1_GRADIENT_STOP { position: 0.0, color: rgba(atas, 1.0) },
                D2D1_GRADIENT_STOP { position: 1.0, color: rgba(bawah, 1.0) },
            ];
            let kuas = self.t.CreateGradientStopCollection(&henti, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP).and_then(|g| {
                let p = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: v2(0.0, 0.0), endPoint: v2(0.0, LANGIT) };
                self.t.CreateLinearGradientBrush(&p, None, &g)
            });
            if let Ok(b) = kuas {
                self.t.FillRectangle(&r(0.0, 0.0, LEBAR, LANGIT), &b);
            }
            let bintang = (d * 1.6 - 0.6).max(0.0);
            if bintang > 0.0 {
                for (x, y, s) in [(150.0, 24.0, 1.3), (196.0, 52.0, 1.0), (118.0, 78.0, 1.0), (222.0, 22.0, 1.0), (60.0, 92.0, 1.2), (270.0, 74.0, 1.3)] {
                    self.bulatan(x, y, s, 0xffffff, bintang);
                }
            }
            let surya = campur(campur(0xffffff, 0xffe9c4, d), 0xffa04d, k * 0.8);
            self.bulatan(206.0, 40.0 + d * 92.0, 25.0, surya, 1.0);
            self.t.FillGeometry(&self.p.bukit[0], self.c(campur(0x5f8fb4, 0x26334f, d), 1.0), None);
            self.t.FillGeometry(&self.p.bukit[1], self.c(campur(0x335f80, 0x151e33, d), 1.0), None);
            if !c.nyala {
                self.t.FillRectangle(&r(0.0, 0.0, LEBAR, LANGIT), self.c(0x000000, 0.45));
            }
        });
        let besar = if c.nyala { format!("{}%", c.level) } else { mati.into() };
        self.teks(&besar, &self.p.besar, r(17.0, 9.0, 220.0, 56.0), KIRI, 0x000000, 0.35);
        self.teks(&besar, &self.p.besar, r(16.0, 8.0, 220.0, 56.0), KIRI, 0xffffff, 1.0);
    }

    /// Bar besar tampilan Ringkas. Tulisannya berganti warna tepat di batas isi.
    fn bar_isi(&self, q: &R, p: f32, i: Ikon, nama: &str, v: i32, aksen: u32, w: &Warna, a: f32) {
        let x = q.left + (0.08 + 0.92 * p) * (q.right - q.left);
        let isi = |kr: u32| {
            self.ikon(i, q.left + 14.0, q.top + 15.0, kr, a);
            self.teks(nama, &self.p.biasa, R { left: q.left + 43.0, right: q.right - 60.0, ..*q }, KIRI, kr, a);
            self.teks(&format!("{v}%"), &self.p.tebal, R { left: q.right - 70.0, right: q.right - 14.0, ..*q }, KANAN, kr, a);
        };
        self.isi(*q, 12.0, w.alur, 1.0);
        isi(w.teks);
        self.potong(R { right: x, ..*q }, || {
            self.isi(*q, 12.0, w.alur, 1.0);
            self.isi(*q, 12.0, aksen, a);
            isi(w.atas);
        });
    }
}

impl Pelukis {
    pub fn baru() -> Result<Self> {
        unsafe {
            let d2d: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let dw: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let bulat = d2d.CreateStrokeStyle(
                &D2D1_STROKE_STYLE_PROPERTIES {
                    startCap: D2D1_CAP_STYLE_ROUND,
                    endCap: D2D1_CAP_STYLE_ROUND,
                    lineJoin: D2D1_LINE_JOIN_ROUND,
                    miterLimit: 10.0,
                    ..Default::default()
                },
                None,
            )?;
            let bentuk = |mulai: Vector2, isi: &dyn Fn(&ID2D1GeometrySink)| -> Result<ID2D1PathGeometry> {
                let g = d2d.CreatePathGeometry()?;
                let s = g.Open()?;
                s.BeginFigure(mulai, D2D1_FIGURE_BEGIN_FILLED);
                isi(&s);
                s.EndFigure(D2D1_FIGURE_END_CLOSED);
                s.Close()?;
                Ok(g)
            };
            let jauh = bentuk(v2(0.0, 140.0), &|s| {
                for (x, y) in [(52.0, 104.0), (96.0, 134.0), (150.0, 96.0), (206.0, 142.0), (250.0, 116.0), (306.0, 138.0), (306.0, 190.0), (0.0, 190.0)] {
                    s.AddLine(v2(x, y));
                }
            })?;
            let dekat = bentuk(v2(0.0, 158.0), &|s| {
                s.AddQuadraticBezier(&D2D1_QUADRATIC_BEZIER_SEGMENT { point1: v2(80.0, 132.0), point2: v2(160.0, 154.0) });
                s.AddQuadraticBezier(&D2D1_QUADRATIC_BEZIER_SEGMENT { point1: v2(240.0, 176.0), point2: v2(306.0, 146.0) });
                s.AddLine(v2(306.0, 190.0));
                s.AddLine(v2(0.0, 190.0));
            })?;
            let api = bentuk(v2(10.0, 2.5), &|s| {
                for (a, b, c) in [
                    ((13.6, 6.2), (15.0, 8.5), (15.0, 11.1)),
                    ((15.0, 13.86), (12.76, 16.1), (10.0, 16.1)),
                    ((7.24, 16.1), (5.0, 13.86), (5.0, 11.1)),
                    ((5.0, 9.4), (5.8, 8.1), (7.0, 6.9)),
                    ((7.4, 8.1), (8.0, 8.7), (8.8, 8.9)),
                    ((8.3, 6.7), (8.9, 4.5), (10.0, 2.5)),
                ] {
                    s.AddBezier(&D2D1_BEZIER_SEGMENT { point1: v2(a.0, a.1), point2: v2(b.0, b.1), point3: v2(c.0, c.1) });
                }
            })?;
            let mut huruf = w!("Segoe UI");
            let mut kol = None;
            dw.GetSystemFontCollection(&mut kol, false)?;
            if let Some(k) = kol {
                let (mut i, mut ada) = (0u32, BOOL(0));
                if k.FindFamilyName(w!("Segoe UI Variable Text"), &mut i, &mut ada).is_ok() && ada.as_bool() {
                    huruf = w!("Segoe UI Variable Text");
                }
            }
            let f = |nama: PCWSTR, berat, ukuran: f32| -> Result<IDWriteTextFormat> {
                let f = dw.CreateTextFormat(nama, None, berat, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, ukuran, w!("id-ID"))?;
                f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
                f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
                Ok(f)
            };
            Ok(Self {
                target: None,
                bulat,
                kecil: f(huruf, DWRITE_FONT_WEIGHT_NORMAL, 12.0)?,
                biasa: f(huruf, DWRITE_FONT_WEIGHT_NORMAL, 14.0)?,
                tebal: f(huruf, DWRITE_FONT_WEIGHT_SEMI_BOLD, 15.0)?,
                besar: f(huruf, DWRITE_FONT_WEIGHT_SEMI_BOLD, 44.0)?,
                bukit: [jauh, dekat],
                api,
                d2d,
            })
        }
    }

    fn lukis(&mut self, h: HWND, latar: u32, isi: impl Fn(&Kuas)) -> Result<()> {
        unsafe {
            let mut c = RECT::default();
            GetClientRect(h, &mut c)?;
            let uk = D2D_SIZE_U { width: c.right.max(1) as u32, height: c.bottom.max(1) as u32 };
            if self.target.is_none() {
                self.target = Some(self.d2d.CreateHwndRenderTarget(
                    &D2D1_RENDER_TARGET_PROPERTIES::default(),
                    &D2D1_HWND_RENDER_TARGET_PROPERTIES { hwnd: h, pixelSize: uk, presentOptions: D2D1_PRESENT_OPTIONS_NONE },
                )?);
            }
            let t = self.target.clone().unwrap();
            let dpi = GetDpiForWindow(h) as f32;
            t.Resize(&uk)?;
            t.SetDpi(dpi, dpi);
            t.BeginDraw();
            let l = rgba(latar, 1.0);
            t.Clear(Some(&l));
            isi(&Kuas { s: t.CreateSolidColorBrush(&l, None)?, t: &t, p: self });
            let hasil = t.EndDraw(None, None);
            if hasil.is_err() {
                self.target = None; // kartu grafis direset, buat ulang di gambar berikutnya
            }
            hasil
        }
    }

    pub fn panel(&mut self, h: HWND, t: &Tampak) -> Result<()> {
        let w = warna(t.gelap, t.cfg.ringkas);
        let (daftar, tinggi) = susun(&t.cfg, t.mon.len(), t.pengaturan);
        let (c, s) = (&t.cfg, teks(t.cfg.inggris));
        self.lukis(h, w.latar, |k| {
            let a = if c.nyala { 1.0 } else { 0.42 };
            let p = k.p;
            if t.pengaturan {
                k.teks(s.pengaturan, &p.tebal, r(48.0, 8.0, 220.0, 36.0), KIRI, w.teks, 1.0);
                for (nama, y) in [(s.bahasa, 54.0), (s.tampilan, 96.0)] {
                    k.teks(nama, &p.biasa, r(16.0, y, 100.0, 32.0), KIRI, w.teks, 1.0);
                    k.isi(r(118.0, y - 3.0, 172.0, 38.0), 9.0, w.sorot, 1.0);
                }
                for (nama, tombol, y) in [(s.lebih_terang, "Ctrl + Alt + PgUp", 174.0), (s.lebih_redup, "Ctrl + Alt + PgDn", 208.0)] {
                    k.teks(nama, &p.biasa, r(16.0, y, 130.0, 34.0), KIRI, w.teks, 1.0);
                    k.teks(tombol, &p.biasa, r(130.0, y, 160.0, 34.0), KANAN, w.lembut, 1.0);
                }
                k.garis(&[(0.0, 249.0), (LEBAR, 249.0)], w.garis, 1.0, 1.0);
                k.teks(concat!("Temaram ", env!("CARGO_PKG_VERSION")), &p.tebal, r(16.0, 256.0, 270.0, 22.0), KIRI, w.teks, 1.0);
                k.teks(s.dibuat, &p.kecil, r(16.0, 278.0, 270.0, 18.0), KIRI, w.lembut, 1.0);
            } else {
                k.garis(&[(0.0, tinggi - 44.0), (LEBAR, tinggi - 44.0)], w.garis, 1.0, 1.0);
                k.teks(s.oleh, &p.kecil, r(16.0, tinggi - 44.0, 220.0, 44.0), KIRI, w.lembut, 1.0);
                if c.ringkas {
                    let judul = if c.nyala { "Temaram".into() } else { format!("Temaram: {}", s.mati) };
                    k.teks(&judul, &p.tebal, r(16.0, 12.0, 220.0, 26.0), KIRI, w.teks, 1.0);
                } else {
                    k.langit(c, s.mati);
                }
            }
            for (i, q) in &daftar {
                let sorot = t.sorot == Some(*i);
                let baris = |nama: &str, on: bool, aksen: u32| {
                    if sorot {
                        k.isi(*q, 0.0, w.sorot, 1.0);
                    }
                    k.teks(nama, &p.biasa, r(16.0, q.top, 220.0, 40.0), KIRI, w.teks, 1.0);
                    k.sakelar(250.0, q.top + 9.0, on, aksen, &w);
                };
                let petak = |ik: Ikon, nama: &str, on: bool, aksen: u32| {
                    k.isi(*q, 10.0, w.sorot, 1.0);
                    if on {
                        k.isi(*q, 10.0, aksen, a);
                    }
                    if sorot {
                        k.bingkai(*q, 10.0, w.teks, 0.5, 1.0);
                    }
                    let kr = if on { w.atas } else { w.teks };
                    k.ikon(ik, q.left + 12.0, q.top + 13.0, kr, 1.0);
                    k.teks(nama, &p.biasa, R { left: q.left + 40.0, right: q.right - 6.0, ..*q }, KIRI, kr, 1.0);
                };
                let ruas = |nama: &str, on: bool| {
                    if on {
                        k.isi(*q, 7.0, w.aksen, 1.0);
                    }
                    k.teks(nama, &p.biasa, *q, TENGAH, if on { w.atas } else { w.teks }, 1.0);
                };
                match *i {
                    K::Nyala if c.ringkas => k.sakelar(q.left, q.top, c.nyala, w.aksen, &w),
                    K::Nyala => {
                        k.isi(*q, 11.0, if c.nyala { 0xffffff } else { 0x000000 }, if c.nyala { 1.0 } else { 0.5 });
                        if !c.nyala {
                            k.bingkai(*q, 11.0, 0xffffff, 1.0, 1.0);
                        }
                        let x = q.left + if c.nyala { 29.0 } else { 11.0 };
                        k.bulatan(x, q.top + 11.0, 7.0, if c.nyala { 0x1a2333 } else { 0xffffff }, 1.0);
                    }
                    K::Level if c.ringkas => k.bar_isi(q, bagian(*i, c.level), Ikon::Matahari, s.terang_layar, c.level, w.aksen, &w, a),
                    K::Level => {}
                    K::Tingkat if c.ringkas => k.bar_isi(q, bagian(*i, c.tingkat_kuning), Ikon::Api, s.kuning, c.tingkat_kuning, w.hangat, &w, a),
                    K::Tingkat | K::LevelMalam => {
                        let v = if *i == K::Tingkat { c.tingkat_kuning } else { c.level_malam };
                        if *i == K::LevelMalam {
                            k.teks(s.terang_malam, &p.biasa, r(16.0, q.top - 24.0, 260.0, 24.0), KIRI, w.teks, 1.0);
                        }
                        k.geser(q, bagian(*i, v), &w, a);
                        k.teks(&format!("{v}%"), &p.biasa, r(242.0, q.top, 48.0, 30.0), KANAN, w.teks, a);
                    }
                    K::Mode(n) => {
                        let on = c.mode == Some(n);
                        if sorot {
                            k.isi(*q, 9.0, w.sorot, 1.0);
                        }
                        k.bingkai(*q, 9.0, if on { w.aksen } else { w.garis }, 1.0, if on { 2.0 } else { 1.0 });
                        let kr = if on { w.teks } else { w.lembut };
                        k.teks(s.mode[n], &p.biasa, r(q.left, q.top + 4.0, 86.0, 20.0), TENGAH, kr, 1.0);
                        k.teks(&format!("{}%", c.isi_mode[n].level), &p.kecil, r(q.left, q.top + 23.0, 86.0, 16.0), TENGAH, kr, 1.0);
                    }
                    K::Fokus => baris(s.fokus, c.fokus, w.aksen),
                    K::Kuning if c.ringkas => petak(Ikon::Api, s.kuning, c.kuning, w.hangat),
                    K::Kuning => baris(s.mode_kuning, c.kuning, w.hangat),
                    K::Jadwal if c.ringkas => petak(Ikon::Jam, s.jadwal, c.jadwal, w.hangat),
                    K::Jadwal => baris(s.jadwal_otomatis, c.jadwal, w.hangat),
                    K::Mon(n) if c.ringkas => petak(Ikon::Monitor, &t.mon[n].0, t.mon[n].1, w.aksen),
                    K::Mon(n) => {
                        let (nama, ikut) = &t.mon[n];
                        if sorot {
                            k.isi(*q, 9.0, w.sorot, 1.0);
                        }
                        k.bingkai(*q, 9.0, if *ikut { w.aksen } else { w.garis }, a, if *ikut { 2.0 } else { 1.0 });
                        k.teks(nama, &p.biasa, R { left: q.left + 6.0, right: q.right - 6.0, ..*q }, TENGAH, if *ikut { w.teks } else { w.lembut }, a);
                    }
                    K::Jam(n) => {
                        let m = if n < 2 { c.mulai } else { c.selesai };
                        if n % 2 == 0 {
                            let b = r(q.left - 17.0, q.top - 2.0, 110.0, 32.0);
                            k.isi(b, 7.0, w.sorot, 1.0);
                            k.bingkai(b, 7.0, w.garis, 1.0, 1.0);
                            k.teks(":", &p.biasa, r(q.right, q.top, 8.0, 28.0), TENGAH, w.teks, 1.0);
                        }
                        if n == 0 {
                            k.teks(s.sampai, &p.kecil, r(126.0, q.top, 54.0, 28.0), TENGAH, w.lembut, 1.0);
                        }
                        let pilih = t.fokus == Some(*i);
                        if pilih {
                            k.isi(*q, 5.0, w.aksen, 1.0);
                        }
                        let v = if n % 2 == 0 { m / 60 } else { m % 60 };
                        k.teks(&format!("{v:02}"), &p.biasa, *q, TENGAH, if pilih { w.atas } else { w.teks }, 1.0);
                    }
                    K::Atur | K::Kembali => {
                        if sorot {
                            k.isi(*q, 9.0, w.sorot, 1.0);
                        }
                        let ik = if *i == K::Atur { Ikon::Atur } else { Ikon::Kembali };
                        k.ikon(ik, q.left + 8.0, q.top + 8.0, if sorot { w.teks } else { w.lembut }, 1.0);
                    }
                    K::Bahasa(n) => ruas(["Indonesia", "English"][n], c.inggris == (n == 1)),
                    K::Gaya(n) => ruas(s.gaya[n], c.ringkas == (n == 1)),
                    K::MulaiOtomatis => baris(s.mulai_otomatis, t.mulai_otomatis, w.aksen),
                }
                if t.keyboard && t.fokus == Some(*i) && !matches!(i, K::Jam(_)) {
                    let kr = if *i == K::Level && !c.ringkas { 0xffffff } else { w.teks };
                    let lebar_penuh = q.right - q.left >= LEBAR;
                    let j = if lebar_penuh { 4.0 } else { 0.0 };
                    k.bingkai(R { left: q.left + j, top: q.top + j, right: q.right - j, bottom: q.bottom - j }, 9.0, kr, 1.0, 2.0);
                }
            }
        })
    }

    pub fn bar(&mut self, h: HWND, level: i32, gelap: bool, ringkas: bool) -> Result<()> {
        let w = warna(gelap, ringkas);
        self.lukis(h, w.latar, |k| {
            let y = BAR.1 / 2.0;
            k.isi(r(16.0, y - 2.5, 130.0, 5.0), 2.5, w.alur, 1.0);
            k.isi(r(16.0, y - 2.5, 130.0 * level as f32 / 100.0, 5.0), 2.5, w.aksen, 1.0);
            k.teks(&format!("{level}%"), &k.p.biasa, r(150.0, 0.0, 54.0, BAR.1), KANAN, w.teks, 1.0);
        })
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn kontrol_tidak_saling_tindih() {
        for n in 1..=5 {
            for b in 0..16 {
                let c = Setelan { kuning: b & 1 > 0, jadwal: b & 2 > 0, ringkas: b & 4 > 0, ..Default::default() };
                let (v, t) = susun(&c, n, b & 8 > 0);
                for (i, (a, p)) in v.iter().enumerate() {
                    assert!(p.left >= 0.0 && p.right <= LEBAR && p.bottom <= t, "{a:?} {p:?} {t}");
                    for (b, q) in &v[i + 1..] {
                        let pisah = p.right <= q.left || q.right <= p.left || p.bottom <= q.top || q.bottom <= p.top;
                        let di_langit = *a == K::Nyala && *b == K::Level && !c.ringkas; // sakelar di atas langit, dicek lebih dulu
                        assert!(pisah || di_langit, "{a:?} menindih {b:?} ({n} monitor)");
                    }
                }
            }
        }
    }

    #[test]
    fn panel_dua_monitor_muat_di_layar_kecil() {
        for ringkas in [false, true] {
            let c = Setelan { kuning: true, jadwal: true, ringkas, ..Default::default() };
            assert!(susun(&c, 2, false).1 <= 720.0, "{}", susun(&c, 2, false).1);
        }
    }

    #[test]
    fn ujung_penggeser() {
        for ringkas in [false, true] {
            let c = Setelan { kuning: true, jadwal: true, ringkas, ..Default::default() };
            let (v, _) = susun(&c, 2, false);
            for (k, q) in v.iter().filter(|p| matches!(p.0, K::Level | K::Tingkat | K::LevelMalam)) {
                assert_eq!(nilai(*k, q, -50.0, 999.0, ringkas), bawah(*k));
                assert_eq!(nilai(*k, q, 999.0, -50.0, ringkas), 100);
            }
        }
    }
}
