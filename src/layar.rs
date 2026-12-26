//! Daftar monitor, tabel warna per monitor, dan lapisan hitam tembus klik.

use crate::inti::{tabel, Bagian};
use std::cell::Cell;
use std::collections::HashMap;
use windows::core::{w, BOOL, HSTRING, PCWSTR};
use windows::Win32::Devices::Display::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::ColorSystem::{GetDeviceGammaRamp, SetDeviceGammaRamp};
use windows::Win32::UI::WindowsAndMessaging::*;

pub const KELAS_TIRAI: PCWSTR = w!("TemaramTirai");

pub struct Layar {
    pub id: String,
    pub nama: String,
    pub kotak: RECT,
    /// 1 = terang penuh, lebih kecil saat mode fokus dan layar ini tidak dipakai.
    pub faktor: Cell<f64>,
    hdc: HDC,
    tirai: HWND,
    geser: Cell<u16>,
    /// Nilai tengah tabel terakhir, untuk tahu kalau diubah program lain.
    harap: Cell<Option<[u16; 3]>>,
}

fn teks(u: &[u16]) -> String {
    let n = u.iter().position(|c| *c == 0).unwrap_or(u.len());
    String::from_utf16_lossy(&u[..n])
}

/// Nama GDI (\\.\DISPLAY1) ke (nama model, alamat tetap monitor).
fn nama_monitor() -> HashMap<String, (String, String)> {
    let mut hasil = HashMap::new();
    unsafe {
        let (mut np, mut nm) = (0u32, 0u32);
        if GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut np, &mut nm).is_err() {
            return hasil;
        }
        let mut jalur = vec![DISPLAYCONFIG_PATH_INFO::default(); np as usize];
        let mut mode = vec![DISPLAYCONFIG_MODE_INFO::default(); nm as usize];
        if QueryDisplayConfig(QDC_ONLY_ACTIVE_PATHS, &mut np, jalur.as_mut_ptr(), &mut nm, mode.as_mut_ptr(), None).is_err() {
            return hasil;
        }
        for j in jalur.iter().take(np as usize) {
            let mut s = DISPLAYCONFIG_SOURCE_DEVICE_NAME::default();
            s.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME;
            s.header.size = size_of_val(&s) as u32;
            s.header.adapterId = j.sourceInfo.adapterId;
            s.header.id = j.sourceInfo.id;
            let mut t = DISPLAYCONFIG_TARGET_DEVICE_NAME::default();
            t.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME;
            t.header.size = size_of_val(&t) as u32;
            t.header.adapterId = j.targetInfo.adapterId;
            t.header.id = j.targetInfo.id;
            if DisplayConfigGetDeviceInfo(&mut s as *mut _ as *mut _) == 0
                && DisplayConfigGetDeviceInfo(&mut t as *mut _ as *mut _) == 0
            {
                hasil
                    .entry(teks(&s.viewGdiDeviceName))
                    .or_insert((teks(&t.monitorFriendlyDeviceName), teks(&t.monitorDevicePath)));
            }
        }
    }
    hasil
}

unsafe extern "system" fn kumpul(m: HMONITOR, _: HDC, _: *mut RECT, p: LPARAM) -> BOOL {
    let daftar = &mut *(p.0 as *mut Vec<(String, RECT, bool)>);
    let mut i = MONITORINFOEXW::default();
    i.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    if GetMonitorInfoW(m, &mut i as *mut _ as *mut MONITORINFO).as_bool() {
        daftar.push((teks(&i.szDevice), i.monitorInfo.rcMonitor, i.monitorInfo.dwFlags & 1 != 0));
    }
    true.into()
}

pub fn semua() -> Vec<Layar> {
    let nama = nama_monitor();
    let mut mentah: Vec<(String, RECT, bool)> = vec![];
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(kumpul), LPARAM(&mut mentah as *mut _ as isize));
    }
    mentah.sort_by_key(|m| !m.2);
    mentah
        .into_iter()
        .enumerate()
        .map(|(n, (gdi, r, _))| unsafe {
            let (model, alamat) = nama.get(&gdi).cloned().unwrap_or_default();
            Layar {
                id: if alamat.is_empty() { gdi.clone() } else { alamat },
                nama: if model.is_empty() { format!("Monitor {}", n + 1) } else { model },
                kotak: r,
                faktor: Cell::new(1.0),
                hdc: CreateDCW(PCWSTR::null(), &HSTRING::from(&gdi), PCWSTR::null(), None),
                tirai: buat_tirai(r),
                geser: Cell::new(0),
                harap: Cell::new(None),
            }
        })
        .collect()
}

unsafe fn buat_tirai(r: RECT) -> HWND {
    let Ok(h) = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
        KELAS_TIRAI,
        w!("Temaram lapisan"),
        WS_POPUP,
        r.left,
        r.top,
        r.right - r.left,
        r.bottom - r.top,
        None,
        None,
        None,
        None,
    ) else {
        return HWND::default();
    };
    // Tanpa ini taskbar mengira ada aplikasi layar penuh lalu turun ke belakang jendela lain.
    let _ = SetPropW(h, w!("NonRudeHWND"), Some(HANDLE(1 as _)));
    // Tangkapan layar tetap seterang aslinya.
    let _ = SetWindowDisplayAffinity(h, WDA_EXCLUDEFROMCAPTURE);
    h
}

impl Layar {
    pub fn terapkan(&self, b: Bagian) {
        let g = self.geser.get() % 5 + 1;
        self.geser.set(g);
        let t = tabel(b.gamma, g - 1);
        let ok = unsafe { SetDeviceGammaRamp(self.hdc, t.as_ptr() as _).as_bool() };
        self.harap.set(ok.then(|| [t[128], t[384], t[640]]));
        // Kalau tabel warna ditolak (misalnya HDR), lapisan hitam mengerjakan semuanya.
        let tirai = if ok { b.tirai } else { 1.0 - b.gamma[0] * (1.0 - b.tirai) };
        self.set_tirai((tirai * 255.0).round() as u8);
    }

    fn set_tirai(&self, alfa: u8) {
        if self.tirai.is_invalid() {
            return;
        }
        unsafe {
            if alfa == 0 {
                let _ = ShowWindow(self.tirai, SW_HIDE);
            } else {
                let _ = SetLayeredWindowAttributes(self.tirai, COLORREF(0), alfa, LWA_ALPHA);
                let _ = SetWindowPos(
                    self.tirai,
                    Some(HWND_TOPMOST),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            }
        }
    }

    pub fn diubah_pihak_lain(&self) -> bool {
        let Some(h) = self.harap.get() else { return false };
        let mut t = [0u16; 768];
        let terbaca = unsafe { GetDeviceGammaRamp(self.hdc, t.as_mut_ptr() as _).as_bool() };
        terbaca && [t[128], t[384], t[640]].iter().zip(h).any(|(a, b)| a.abs_diff(b) > 600)
    }
}

impl Drop for Layar {
    fn drop(&mut self) {
        unsafe {
            let _ = DeleteDC(self.hdc);
            if !self.tirai.is_invalid() {
                let _ = DestroyWindow(self.tirai);
            }
        }
    }
}

/// Kembalikan semua layar ke warna asli tanpa bergantung pada keadaan aplikasi.
pub fn pulihkan_semua() {
    let t = tabel([1.0; 3], 0);
    for n in 1..=16 {
        unsafe {
            let d = CreateDCW(PCWSTR::null(), &HSTRING::from(format!(r"\\.\DISPLAY{n}")), PCWSTR::null(), None);
            if !d.is_invalid() {
                let _ = SetDeviceGammaRamp(d, t.as_ptr() as _);
                let _ = DeleteDC(d);
            }
        }
    }
}
