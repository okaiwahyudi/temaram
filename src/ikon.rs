//! Ikon matahari setengah terisi untuk area dekat jam, digambar sesuai ukuran dan tema.

use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

fn kena(x: f32, y: f32) -> bool {
    let (dx, dy) = (x - 10.0, y - 10.0);
    let r = (dx * dx + dy * dy).sqrt();
    if (r - 4.0).abs() < 0.85 || (r < 4.0 && dx > 0.0) {
        return true;
    }
    (0..8).any(|i| {
        let (s, c) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
        let maju = dx * c + dy * s;
        let samping = (dy * c - dx * s).abs();
        (6.9..9.2).contains(&maju) && samping < 0.85
    })
}

pub fn buat(px: i32, terang: bool, pudar: bool) -> HICON {
    let n = px.max(16) as usize;
    let warna: u32 = if terang { 0xff } else { 0x1b };
    let mut bit = vec![0u32; n * n];
    const S: usize = 4;
    for (i, b) in bit.iter_mut().enumerate() {
        let (x, y) = (i % n, i / n);
        let mut k = 0;
        for sy in 0..S {
            for sx in 0..S {
                let f = |a: usize, s: usize| (a as f32 + (s as f32 + 0.5) / S as f32) * 20.0 / n as f32;
                k += kena(f(x, sx), f(y, sy)) as u32;
            }
        }
        let mut a = k * 255 / (S * S) as u32;
        if pudar {
            a = a * 45 / 100;
        }
        let c = warna * a / 255;
        *b = a << 24 | c << 16 | c << 8 | c;
    }
    unsafe {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: n as i32,
                biHeight: -(n as i32),
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut p = std::ptr::null_mut();
        let Ok(w) = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut p, None, 0) else {
            return HICON::default();
        };
        std::ptr::copy_nonoverlapping(bit.as_ptr(), p as *mut u32, n * n);
        let nol = vec![0u8; n.div_ceil(16) * 2 * n];
        let m = CreateBitmap(n as i32, n as i32, 1, 1, Some(nol.as_ptr() as _));
        let h = CreateIconIndirect(&ICONINFO { fIcon: true.into(), xHotspot: 0, yHotspot: 0, hbmMask: m, hbmColor: w });
        let _ = DeleteObject(w.into());
        let _ = DeleteObject(m.into());
        h.unwrap_or_default()
    }
}
