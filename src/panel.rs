//! Tata letak dan gambar panel serta bar persen (Direct2D). Satuan: piksel pada skala 100%.

use crate::inti::{Setelan, MIN, WARM_MIN};
use windows::core::{w, Result, BOOL, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;
use windows_numerics::Vector2;

pub const LEBAR: f32 = 324.0;
pub const BAR: (f32, f32) = (220.0, 46.0);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum K {
    Nyala,
    Kurang,
    Level,
    Tambah,
    Mon(usize),
    Kuning,
    Tingkat,
    Jadwal,
    /// 0 jam mulai, 1 menit mulai, 2 jam selesai, 3 menit selesai.
    Jam(usize),
}

pub struct Tampak {
    pub cfg: Setelan,
    pub mon: Vec<(String, bool)>,
    pub sorot: Option<K>,
    pub fokus: Option<K>,
    pub keyboard: bool,
    pub gelap: bool,
}

type R = D2D_RECT_F;
fn r(x: f32, y: f32, w: f32, h: f32) -> R {
    R { left: x, top: y, right: x + w, bottom: y + h }
}

/// Daftar kontrol beserta kotaknya, dan tinggi panel.
pub fn susun(cfg: &Setelan, n_mon: usize) -> (Vec<(K, R)>, f32) {
    let mut v = vec![
        (K::Nyala, r(268.0, 14.0, 40.0, 22.0)),
        (K::Kurang, r(12.0, 98.0, 36.0, 36.0)),
        (K::Level, r(56.0, 98.0, 212.0, 36.0)),
        (K::Tambah, r(276.0, 98.0, 36.0, 36.0)),
    ];
    let mut y = 146.0;
    for i in 0..n_mon {
        let sendiri = i == n_mon - 1 && i % 2 == 0;
        let x = if i % 2 == 0 { 16.0 } else { 166.0 };
        v.push((K::Mon(i), r(x, y, if sendiri { 292.0 } else { 142.0 }, 38.0)));
        if i % 2 == 1 || sendiri {
            y += 46.0;
        }
    }
    y += 6.0; // garis pemisah
    y += 7.0;
    v.push((K::Kuning, r(0.0, y, LEBAR, 38.0)));
    y += 38.0;
    if cfg.kuning {
        v.push((K::Tingkat, r(16.0, y, 236.0, 36.0)));
        y += 42.0;
    }
    v.push((K::Jadwal, r(0.0, y, LEBAR, 38.0)));
    y += 38.0;
    if cfg.jadwal {
        for (i, x) in [28.0, 72.0, 200.0, 244.0].into_iter().enumerate() {
            v.push((K::Jam(i), r(x, y + 4.0, 36.0, 28.0)));
        }
        y += 46.0;
    }
    (v, y + 7.0)
}

pub fn kena(v: &[(K, R)], x: f32, y: f32) -> Option<K> {
    v.iter().find(|(_, q)| x >= q.left && x < q.right && y >= q.top && y < q.bottom).map(|p| p.0)
}

/// Nilai penggeser dari posisi mouse.
pub fn nilai(k: K, q: &R, x: f32) -> i32 {
    let bawah = if k == K::Level { MIN } else { WARM_MIN };
    let p = ((x - q.left - 11.0) / (q.right - q.left - 22.0)).clamp(0.0, 1.0);
    bawah + (p * (100 - bawah) as f32).round() as i32
}

struct Warna {
    latar: u32,
    garis: u32,
    teks: u32,
    lembut: u32,
    sorot: u32,
    alur: u32,
    aksen: u32,
    hangat: u32,
}

fn warna(gelap: bool) -> Warna {
    if gelap {
        Warna { latar: 0x2b2b2b, garis: 0x3f3f3f, teks: 0xf2f2f2, lembut: 0xb4b4b4, sorot: 0x3a3a3a, alur: 0x6e6e6e, aksen: 0x6cb2ff, hangat: 0xf0a04b }
    } else {
        Warna { latar: 0xf3f3f3, garis: 0xdcdcdc, teks: 0x1b1b1b, lembut: 0x5d5d5d, sorot: 0xe4e4e4, alur: 0x8b8b8b, aksen: 0x0f63c9, hangat: 0xb85c00 }
    }
}

pub fn warna_garis(gelap: bool) -> COLORREF {
    let g = warna(gelap).garis;
    COLORREF((g & 0xff) << 16 | (g & 0xff00) | g >> 16)
}

pub struct Pelukis {
    d2d: ID2D1Factory,
    target: Option<ID2D1HwndRenderTarget>,
    bulat: ID2D1StrokeStyle,
    biasa: IDWriteTextFormat,
    tebal: IDWriteTextFormat,
    besar: IDWriteTextFormat,
}

struct Kuas<'a> {
    t: &'a ID2D1HwndRenderTarget,
    s: ID2D1SolidColorBrush,
    p: &'a Pelukis,
}

impl Kuas<'_> {
    fn c(&self, w: u32, a: f32) -> &ID2D1SolidColorBrush {
        let f = |g: u32| ((w >> g) & 0xff) as f32 / 255.0;
        unsafe { self.s.SetColor(&D2D1_COLOR_F { r: f(16), g: f(8), b: f(0), a }) };
        &self.s
    }
    fn isi(&self, q: R, rad: f32, w: u32, a: f32) {
        unsafe { self.t.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: q, radiusX: rad, radiusY: rad }, self.c(w, a)) }
    }
    fn bingkai(&self, q: R, rad: f32, w: u32, a: f32, tebal: f32) {
        unsafe {
            self.t.DrawRoundedRectangle(&D2D1_ROUNDED_RECT { rect: q, radiusX: rad, radiusY: rad }, self.c(w, a), tebal, None)
        }
    }
    fn bulatan(&self, x: f32, y: f32, rad: f32, w: u32, a: f32) {
        let e = D2D1_ELLIPSE { point: Vector2 { X: x, Y: y }, radiusX: rad, radiusY: rad };
        unsafe { self.t.FillEllipse(&e, self.c(w, a)) }
    }
    fn garis(&self, titik: &[(f32, f32)], w: u32, a: f32, tebal: f32) {
        for p in titik.windows(2) {
            let v = |q: (f32, f32)| Vector2 { X: q.0, Y: q.1 };
            unsafe { self.t.DrawLine(v(p[0]), v(p[1]), self.c(w, a), tebal, &self.p.bulat) }
        }
    }
    fn teks(&self, s: &str, f: &IDWriteTextFormat, q: R, rata: DWRITE_TEXT_ALIGNMENT, w: u32, a: f32) {
        let u: Vec<u16> = s.encode_utf16().collect();
        unsafe {
            let _ = f.SetTextAlignment(rata);
            self.t.DrawText(&u, f, &q, self.c(w, a), D2D1_DRAW_TEXT_OPTIONS_CLIP, DWRITE_MEASURING_MODE_NATURAL);
        }
    }
    fn sakelar(&self, x: f32, y: f32, on: bool, aksen: u32, alur: u32) {
        self.isi(r(x, y, 40.0, 22.0), 11.0, if on { aksen } else { alur }, 1.0);
        self.bulatan(if on { x + 29.0 } else { x + 11.0 }, y + 11.0, 8.0, 0xffffff, 1.0);
    }
    fn geser(&self, q: &R, p: f32, aksen: u32, alur: u32, a: f32) {
        let y = (q.top + q.bottom) / 2.0;
        let x = q.left + 11.0 + p * (q.right - q.left - 22.0);
        self.isi(R { left: q.left, right: q.right, top: y - 4.0, bottom: y + 4.0 }, 4.0, alur, a);
        self.isi(R { left: q.left, right: x, top: y - 4.0, bottom: y + 4.0 }, 4.0, aksen, a);
        self.bulatan(x, y, 11.0, aksen, 1.0);
        self.bulatan(x, y, 6.0, 0xffffff, 1.0);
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
                    miterLimit: 10.0,
                    ..Default::default()
                },
                None,
            )?;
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
                bulat,
                target: None,
                biasa: f(huruf, DWRITE_FONT_WEIGHT_NORMAL, 14.0)?,
                tebal: f(huruf, DWRITE_FONT_WEIGHT_SEMI_BOLD, 15.0)?,
                besar: f(huruf, DWRITE_FONT_WEIGHT_SEMI_BOLD, 46.0)?,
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
            let f = |g: u32| ((latar >> g) & 0xff) as f32 / 255.0;
            let l = D2D1_COLOR_F { r: f(16), g: f(8), b: f(0), a: 1.0 };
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
        let w = warna(t.gelap);
        let (daftar, _) = susun(&t.cfg, t.mon.len());
        let c = &t.cfg;
        self.lukis(h, w.latar, |k| {
            let kiri = DWRITE_TEXT_ALIGNMENT_LEADING;
            let tengah = DWRITE_TEXT_ALIGNMENT_CENTER;
            let kanan = DWRITE_TEXT_ALIGNMENT_TRAILING;
            let a = if c.nyala { 1.0 } else { 0.4 };
            k.teks("Temaram", &k.p.tebal, r(16.0, 12.0, 220.0, 26.0), kiri, w.teks, 1.0);
            let besar = if c.nyala { format!("{}%", c.level) } else { "Mati".into() };
            k.teks(&besar, &k.p.besar, r(14.0, 38.0, 290.0, 58.0), kiri, w.teks, a);
            for (i, q) in &daftar {
                let sorot = t.sorot == Some(*i);
                let (cx, cy) = ((q.left + q.right) / 2.0, (q.top + q.bottom) / 2.0);
                match *i {
                    K::Nyala => k.sakelar(q.left, q.top, c.nyala, w.aksen, w.alur),
                    K::Kurang | K::Tambah => {
                        if sorot {
                            k.isi(*q, 8.0, w.sorot, 1.0);
                        }
                        let kr = if sorot { w.teks } else { w.lembut };
                        k.garis(&[(cx - 6.0, cy), (cx + 6.0, cy)], kr, a, 2.0);
                        if *i == K::Tambah {
                            k.garis(&[(cx, cy - 6.0), (cx, cy + 6.0)], kr, a, 2.0);
                        }
                    }
                    K::Level => k.geser(q, (c.level - MIN) as f32 / (100 - MIN) as f32, if c.nyala { w.aksen } else { w.alur }, w.alur, a),
                    K::Mon(n) => {
                        let (nama, ikut) = &t.mon[n];
                        let d = R { left: q.left + 0.5, top: q.top + 0.5, right: q.right - 0.5, bottom: q.bottom - 0.5 };
                        if sorot {
                            k.isi(d, 8.0, w.sorot, 1.0);
                        }
                        k.bingkai(d, 8.0, if *ikut { w.aksen } else { w.garis }, a, 1.0);
                        let x = q.left + 14.0;
                        if *ikut {
                            k.garis(&[(x, cy), (x + 3.5, cy + 3.5), (x + 10.0, cy - 4.0)], w.aksen, a, 2.0);
                        }
                        let kotak = R { left: q.left + 30.0, right: q.right - 8.0, ..*q };
                        k.teks(nama, &k.p.biasa, kotak, kiri, if *ikut { w.teks } else { w.lembut }, a);
                    }
                    K::Kuning | K::Jadwal => {
                        if *i == K::Kuning {
                            k.garis(&[(0.0, q.top - 7.0), (LEBAR, q.top - 7.0)], w.garis, 1.0, 1.0);
                        }
                        if sorot {
                            k.isi(*q, 0.0, w.sorot, 1.0);
                        }
                        let (nama, on) = if *i == K::Kuning { ("Mode kuning", c.kuning) } else { ("Jadwal otomatis", c.jadwal) };
                        k.teks(nama, &k.p.biasa, r(16.0, q.top, 220.0, 38.0), kiri, w.teks, 1.0);
                        k.sakelar(268.0, q.top + 8.0, on, w.hangat, w.alur);
                    }
                    K::Tingkat => {
                        k.geser(q, (c.tingkat_kuning - WARM_MIN) as f32 / (100 - WARM_MIN) as f32, w.hangat, w.alur, a);
                        k.teks(&format!("{}%", c.tingkat_kuning), &k.p.biasa, r(256.0, q.top, 52.0, 36.0), kanan, w.teks, a);
                    }
                    K::Jam(n) => {
                        let m = if n < 2 { c.mulai } else { c.selesai };
                        if n % 2 == 0 {
                            let x = q.left - 12.0;
                            k.isi(r(x, q.top - 2.0, 104.0, 32.0), 6.0, w.sorot, 1.0);
                            k.bingkai(r(x + 0.5, q.top - 1.5, 103.0, 31.0), 6.0, w.garis, 1.0, 1.0);
                            k.teks(":", &k.p.biasa, r(q.right, q.top, 8.0, 28.0), tengah, w.teks, 1.0);
                        }
                        if n == 0 {
                            k.teks("sampai", &k.p.biasa, r(120.0, q.top, 68.0, 28.0), tengah, w.lembut, 1.0);
                        }
                        let pilih = t.fokus == Some(*i);
                        if pilih {
                            k.isi(*q, 5.0, w.aksen, 1.0);
                        }
                        let kr = if !pilih { w.teks } else if t.gelap { 0x101010 } else { 0xffffff };
                        k.teks(&format!("{:02}", if n % 2 == 0 { m / 60 } else { m % 60 }), &k.p.biasa, *q, tengah, kr, 1.0);
                    }
                }
                if t.keyboard && t.fokus == Some(*i) && !matches!(i, K::Jam(_)) {
                    let d = match i {
                        K::Kuning | K::Jadwal => R { left: 6.0, right: LEBAR - 6.0, top: q.top + 2.0, bottom: q.bottom - 2.0 },
                        K::Nyala => R { left: q.left - 4.0, right: q.right + 4.0, top: q.top - 4.0, bottom: q.bottom + 4.0 },
                        _ => R { left: q.left + 1.0, right: q.right - 1.0, top: q.top + 1.0, bottom: q.bottom - 1.0 },
                    };
                    k.bingkai(d, 8.0, w.teks, 1.0, 2.0);
                }
            }
        })
    }

    pub fn bar(&mut self, h: HWND, level: i32, gelap: bool) -> Result<()> {
        let w = warna(gelap);
        self.lukis(h, w.latar, |k| {
            let y = BAR.1 / 2.0;
            k.isi(r(16.0, y - 2.5, 130.0, 5.0), 2.5, w.alur, 1.0);
            k.isi(r(16.0, y - 2.5, 130.0 * level as f32 / 100.0, 5.0), 2.5, w.aksen, 1.0);
            k.teks(&format!("{level}%"), &k.p.biasa, r(150.0, 0.0, 54.0, BAR.1), DWRITE_TEXT_ALIGNMENT_TRAILING, w.teks, 1.0);
        })
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn kontrol_tidak_saling_tindih() {
        for n in 1..=5 {
            for (kuning, jadwal) in [(false, false), (true, false), (false, true), (true, true)] {
                let c = Setelan { kuning, jadwal, ..Default::default() };
                let (v, t) = susun(&c, n);
                for (i, (a, p)) in v.iter().enumerate() {
                    assert!(p.left >= 0.0 && p.right <= LEBAR && p.bottom <= t, "{a:?}");
                    for (b, q) in &v[i + 1..] {
                        let pisah = p.right <= q.left || q.right <= p.left || p.bottom <= q.top || q.bottom <= p.top;
                        assert!(pisah, "{a:?} menindih {b:?} ({n} monitor)");
                    }
                }
            }
        }
    }

    #[test]
    fn ujung_penggeser() {
        let (v, _) = susun(&Setelan::default(), 2);
        let q = v.iter().find(|p| p.0 == K::Level).unwrap().1;
        assert_eq!(nilai(K::Level, &q, -50.0), MIN);
        assert_eq!(nilai(K::Level, &q, 999.0), 100);
        assert_eq!(nilai(K::Level, &q, (q.left + q.right) / 2.0), 60);
    }
}
