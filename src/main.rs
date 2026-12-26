#![windows_subsystem = "windows"]
//! Temaram: meredupkan layar dari sisi Windows, untuk monitor yang
//! brightness-nya terkunci (misalnya mode sRGB).

mod bahasa;
mod ikon;
mod inti;
mod layar;
mod panel;

use bahasa::teks;
use inti::{bagi, Setelan, NETRAL};
use layar::Layar;
use panel::{kena, nilai, susun, Pelukis, Tampak, BAR, K, LEBAR};
use std::cell::{Cell, RefCell};
use std::time::{Duration, Instant};
use windows::core::{w, Result, HSTRING, PCSTR, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::*;
use windows::Win32::System::Power::RegisterPowerSettingNotification;
use windows::Win32::System::Registry::*;
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::SystemServices::GUID_CONSOLE_DISPLAY_STATE;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Accessibility::{SetWinEventHook, HWINEVENTHOOK};
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const KELAS: PCWSTR = w!("TemaramUtama");
const KELAS_PANEL: PCWSTR = w!("TemaramPanel");
const KELAS_BAR: PCWSTR = w!("TemaramBar");
const JUDUL: PCWSTR = w!("Temaram");
const LANGKAH: i32 = 5;

const NIN_KEYSELECT: u32 = NIN_SELECT + 1;
const P_IKON: u32 = WM_APP + 1;
const P_BUKA: u32 = WM_APP + 2;
const P_RODA: u32 = WM_APP + 3;
const P_LEPAS: u32 = WM_APP + 4;

const T_DETAK: usize = 1; // jadwal, tombol cepat, pantau perubahan
const T_TERAP: usize = 2; // terapkan warna yang tertunda
const T_ULANG: usize = 3; // pasang ulang setelah layar bangun, ganti jendela, dll
const T_SIMPAN: usize = 4;
const T_SUSUN: usize = 5; // monitor dicolok atau dicabut
const T_BAR: usize = 6;
const T_PUDAR: usize = 7; // perubahan perlahan
const T_FOKUS: usize = 8; // ikuti monitor yang dipakai
const T_JAM: usize = 9; // jadwal dicek setelah selesai mengetik jam

/// Lama perubahan saat jadwal mulai atau selesai, dalam detik.
const PUDAR_JADWAL: f64 = 600.0;
const PUDAR_KLIK: f64 = 0.45;
/// Terang monitor yang tidak dipakai saat mode fokus.
const REDUP_FOKUS: f64 = 0.5;

#[derive(Clone, Copy)]
struct Pudar {
    dari: (f64, f64),
    mulai: Instant,
    lama: f64,
}

struct Apl {
    utama: HWND,
    panel: HWND,
    bar: HWND,
    pesan_taskbar: u32,
    cfg: RefCell<Setelan>,
    layar: RefCell<Vec<Layar>>,
    pelukis: RefCell<Pelukis>,
    pelukis_bar: RefCell<Pelukis>,
    ikon: Cell<HICON>,
    gelap: Cell<bool>,
    sorot: Cell<Option<K>>,
    fokus: Cell<Option<K>>,
    keyboard: Cell<bool>,
    seret: Cell<Option<K>>,
    ketik: Cell<Option<i32>>,
    ditutup: Cell<Option<Instant>>,
    terakhir: Cell<Option<Instant>>,
    ulang_sampai: Cell<Option<Instant>>,
    pudar: Cell<Option<Pudar>>,
    /// Terang dan kuning yang terakhir benar-benar dipasang.
    kini: Cell<(f64, f64)>,
    monitor_aktif: Cell<usize>,
    calon_aktif: Cell<Option<(usize, Instant)>>,
    pengaturan: Cell<bool>,
    mulai_otomatis: Cell<bool>,
    tombol: Cell<[bool; 2]>,
    kait: Cell<HHOOK>,
    kotak_ikon: Cell<RECT>,
}

thread_local!(static APL: Cell<Option<&'static Apl>> = const { Cell::new(None) });
fn apl() -> Option<&'static Apl> {
    APL.get()
}

fn sistem_gelap() -> bool {
    #[cfg(debug_assertions)] // untuk memotret kedua tema saat pengujian
    if let Ok(t) = std::env::var("TEMARAM_TEMA") {
        return t == "gelap";
    }
    let (mut v, mut n) = (1u32, 4u32);
    unsafe {
        let _ = RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
            w!("SystemUsesLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut v as *mut _ as _),
            Some(&mut n),
        );
    }
    v == 0
}

const RUN: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");

fn mulai_otomatis() -> bool {
    unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN, JUDUL, RRF_RT_REG_SZ, None, None, None).is_ok() }
}

fn atur_mulai_otomatis(on: bool) {
    unsafe {
        if on {
            let Ok(p) = std::env::current_exe() else { return };
            let t: Vec<u16> = format!("\"{}\" --diam\0", p.display()).encode_utf16().collect();
            let _ = RegSetKeyValueW(HKEY_CURRENT_USER, RUN, JUDUL, REG_SZ.0, Some(t.as_ptr() as _), (t.len() * 2) as u32);
        } else {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, JUDUL);
        }
    }
}

/// Pindahkan "nyala bersama Windows" dari nama lama, OKAI Redup.
fn pindahkan_mulai_otomatis() {
    let lama = w!("OKAI Redup");
    unsafe {
        if RegGetValueW(HKEY_CURRENT_USER, RUN, lama, RRF_RT_REG_SZ, None, None, None).is_ok() {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, lama);
            atur_mulai_otomatis(true);
        }
    }
}

fn menit_kini() -> i32 {
    let t = unsafe { GetLocalTime() };
    t.wHour as i32 * 60 + t.wMinute as i32
}

impl Apl {
    // ---- warna layar ----

    fn terapkan(&self) {
        self.terakhir.set(Some(Instant::now()));
        let c = self.cfg.borrow().clone();
        let mut v = c.tujuan();
        if let Some(p) = self.pudar.get() {
            let f = p.mulai.elapsed().as_secs_f64() / p.lama;
            if f >= 1.0 {
                self.pudar.set(None);
            } else {
                v = (p.dari.0 + (v.0 - p.dari.0) * f, p.dari.1 + (v.1 - p.dari.1) * f);
            }
        }
        self.kini.set(v);
        for l in self.layar.borrow().iter() {
            let ikut = !c.dikecualikan.contains(&l.id);
            l.terapkan(if ikut { bagi(v.0 * l.faktor.get(), v.1) } else { NETRAL });
        }
    }

    /// Setelah setelan berubah: warnai layar (paling cepat tiap 25 ms), gambar ulang, simpan nanti.
    /// `lama` 0 = langsung, selain itu berubah perlahan selama sekian detik.
    fn berubah(&self, lama: f64) {
        self.pudar.set((lama > 0.0).then(|| Pudar { dari: self.kini.get(), mulai: Instant::now(), lama }));
        unsafe {
            if lama > 0.0 {
                SetTimer(Some(self.utama), T_PUDAR, if lama > 30.0 { 1000 } else { 25 }, None);
            } else if self.terakhir.get().is_some_and(|t| t.elapsed() < Duration::from_millis(25)) {
                SetTimer(Some(self.utama), T_TERAP, 25, None);
            } else {
                self.terapkan();
            }
        }
        self.catat();
        self.perbarui_ikon(false);
    }

    /// Simpan dan gambar ulang tanpa menyentuh warna layar.
    fn catat(&self) {
        unsafe {
            SetTimer(Some(self.utama), T_SIMPAN, 700, None);
            if IsWindowVisible(self.panel).as_bool() {
                self.tata_panel();
            }
        }
    }

    // ---- fokus satu layar ----

    fn atur_fokus(&self) {
        if self.cfg.borrow().fokus {
            unsafe { SetTimer(Some(self.utama), T_FOKUS, 60, None) };
        }
    }

    /// Monitor tempat mouse berada dianggap sedang dipakai, setelah menetap 0,7 detik.
    fn detak_fokus(&self) {
        let (on, luar) = {
            let c = self.cfg.borrow();
            (c.fokus && c.nyala, c.dikecualikan.clone())
        };
        let layar = self.layar.borrow();
        let mut t = POINT::default();
        let di = unsafe { GetCursorPos(&mut t).is_ok() }
            .then(|| layar.iter().position(|l| unsafe { PtInRect(&l.kotak, t).as_bool() }))
            .flatten();
        if let Some(i) = di {
            match self.calon_aktif.get() {
                Some((j, sejak)) if i == j => {
                    if sejak.elapsed() > Duration::from_millis(700) {
                        self.monitor_aktif.set(i);
                    }
                }
                _ => self.calon_aktif.set(Some((i, Instant::now()))),
            }
        }
        let aktif = self.monitor_aktif.get().min(layar.len().saturating_sub(1));
        let (mut berubah, mut semua_penuh) = (false, true);
        for (i, l) in layar.iter().enumerate() {
            let tuju = if on && layar.len() > 1 && i != aktif && !luar.contains(&l.id) { REDUP_FOKUS } else { 1.0 };
            let f = l.faktor.get();
            if f != tuju {
                l.faktor.set(if f < tuju { (f + 0.07).min(tuju) } else { (f - 0.07).max(tuju) });
                berubah = true;
            }
            semua_penuh &= l.faktor.get() == 1.0;
        }
        drop(layar);
        if berubah {
            self.terapkan();
        }
        if semua_penuh && !self.cfg.borrow().fokus {
            unsafe {
                let _ = KillTimer(Some(self.utama), T_FOKUS);
            }
        }
    }

    fn pasang_ulang(&self) {
        self.ulang_sampai.set(Some(Instant::now() + Duration::from_secs(2)));
        unsafe { SetTimer(Some(self.utama), T_ULANG, 250, None) };
    }

    fn susun_layar(&self) {
        let baru = layar::semua();
        let lama = self.layar.replace(baru);
        drop(lama);
        self.terapkan();
        self.pasang_ulang();
        if unsafe { IsWindowVisible(self.panel).as_bool() } {
            self.tata_panel();
        }
    }

    fn cek_jadwal(&self, lama: f64) {
        let ganti = self.cfg.borrow_mut().cek_malam(menit_kini());
        if ganti {
            self.berubah(lama);
        }
    }

    fn set_level(&self, v: i32) {
        self.cfg.borrow_mut().ubah_level(v);
        self.berubah(0.0);
    }

    fn langkah(&self, d: i32) {
        let v = self.cfg.borrow().level + d;
        self.set_level(v);
    }

    fn set_nyala(&self, on: bool) {
        self.cfg.borrow_mut().nyala = on;
        self.berubah(PUDAR_KLIK);
    }

    fn set_kuning(&self, on: bool) {
        self.cfg.borrow_mut().atur_kuning(on);
        self.berubah(PUDAR_KLIK);
    }

    fn detak(&self) {
        self.cek_jadwal(PUDAR_JADWAL);
        // Tombol cepat bisa sedang dipegang program lain, coba lagi sampai dapat.
        let mut t = self.tombol.get();
        for (i, vk) in [VK_PRIOR, VK_NEXT].into_iter().enumerate() {
            if !t[i] {
                t[i] = unsafe { RegisterHotKey(Some(self.utama), i as i32 + 1, MOD_CONTROL | MOD_ALT, vk.0 as u32).is_ok() };
            }
        }
        self.tombol.set(t);
        if self.layar.borrow().iter().any(|l| l.diubah_pihak_lain()) {
            self.terapkan();
        }
    }

    // ---- ikon dekat jam ----

    fn data_ikon(&self) -> NOTIFYICONDATAW {
        NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: self.utama, uID: 1, ..Default::default() }
    }

    fn perbarui_ikon(&self, tambah: bool) {
        let c = self.cfg.borrow().clone();
        unsafe {
            let px = GetSystemMetricsForDpi(SM_CXSMICON, GetDpiForSystem());
            let lama = self.ikon.replace(ikon::buat(px, self.gelap.get(), !c.nyala));
            let mut d = self.data_ikon();
            d.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP;
            d.uCallbackMessage = P_IKON;
            d.hIcon = self.ikon.get();
            let s = teks(c.inggris);
            let t = match (c.nyala, c.kuning) {
                (false, _) => format!("Temaram: {}", s.mati.to_lowercase()),
                (_, true) => format!("Temaram: {}%, {} {}%", c.level, s.kuning.to_lowercase(), c.tingkat_kuning),
                _ => format!("Temaram: {}%", c.level),
            };
            for (a, b) in d.szTip.iter_mut().zip(t.encode_utf16()) {
                *a = b;
            }
            if tambah {
                let _ = Shell_NotifyIconW(NIM_ADD, &d);
                d.Anonymous.uVersion = NOTIFYICON_VERSION_4;
                let _ = Shell_NotifyIconW(NIM_SETVERSION, &d);
            } else {
                let _ = Shell_NotifyIconW(NIM_MODIFY, &d);
            }
            if !lama.is_invalid() {
                let _ = DestroyIcon(lama);
            }
        }
    }

    fn rect_ikon(&self) -> Option<RECT> {
        let id = NOTIFYICONIDENTIFIER { cbSize: size_of::<NOTIFYICONIDENTIFIER>() as u32, hWnd: self.utama, uID: 1, ..Default::default() };
        unsafe { Shell_NotifyIconGetRect(&id).ok() }
    }

    /// Windows tidak mengirim roda mouse ke ikon, jadi mouse dipantau hanya selama ada di atasnya.
    fn pasang_kait(&self) {
        if !self.kait.get().is_invalid() {
            return;
        }
        let Some(r) = self.rect_ikon() else { return };
        self.kotak_ikon.set(r);
        unsafe {
            if let Ok(h) = SetWindowsHookExW(WH_MOUSE_LL, Some(kait_mouse), GetModuleHandleW(None).ok().map(|m| m.into()), 0) {
                self.kait.set(h);
            }
        }
    }

    fn lepas_kait(&self) {
        let h = self.kait.replace(HHOOK::default());
        if !h.is_invalid() {
            unsafe {
                let _ = UnhookWindowsHookEx(h);
            }
        }
    }

    fn menu(&self, x: i32, y: i32) {
        let c = self.cfg.borrow().clone();
        let auto = mulai_otomatis();
        let s = teks(c.inggris);
        let pilih = unsafe {
            let Ok(m) = CreatePopupMenu() else { return };
            let tambah = |id: usize, t: &str, cek: bool| {
                let _ = AppendMenuW(m, if cek { MF_STRING | MF_CHECKED } else { MF_STRING }, id, &HSTRING::from(t));
            };
            tambah(1, s.buka, false);
            tambah(2, if c.nyala { s.matikan } else { s.nyalakan }, false);
            tambah(3, if c.kuning { s.matikan_kuning } else { s.nyalakan_kuning }, false);
            tambah(4, s.mulai_otomatis, auto);
            let _ = AppendMenuW(m, MF_SEPARATOR, 0, None);
            tambah(5, s.keluar, false);
            let _ = SetForegroundWindow(self.utama);
            let p = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN, x, y, None, self.utama, None);
            let _ = PostMessageW(Some(self.utama), WM_NULL, WPARAM(0), LPARAM(0));
            let _ = DestroyMenu(m);
            p.0
        };
        match pilih {
            1 => self.buka(),
            2 => self.set_nyala(!c.nyala),
            3 => self.set_kuning(!c.kuning),
            4 => atur_mulai_otomatis(!auto),
            5 => unsafe {
                let _ = DestroyWindow(self.utama);
            },
            _ => {}
        }
    }

    // ---- panel ----

    fn tampak(&self) -> Tampak {
        let cfg = self.cfg.borrow().clone();
        let mon = self.layar.borrow().iter().map(|l| (l.nama.clone(), !cfg.dikecualikan.contains(&l.id))).collect();
        Tampak {
            cfg,
            mon,
            sorot: self.sorot.get(),
            fokus: self.fokus.get(),
            keyboard: self.keyboard.get(),
            gelap: self.gelap.get(),
            pengaturan: self.pengaturan.get(),
            mulai_otomatis: self.mulai_otomatis.get(),
        }
    }

    fn daftar(&self) -> (Vec<(K, D2dRect)>, f32) {
        susun(&self.cfg.borrow(), self.layar.borrow().len(), self.pengaturan.get())
    }

    fn tata_panel(&self) {
        let r = self.rect_ikon().unwrap_or_else(|| {
            let (mut p, mut q) = (POINT::default(), RECT::default());
            unsafe {
                let _ = GetCursorPos(&mut p);
                let _ = SystemParametersInfoW(SPI_GETWORKAREA, 0, Some(&mut q as *mut _ as _), Default::default());
            }
            RECT { left: q.right, right: q.right, top: q.bottom, bottom: q.bottom }
        });
        unsafe {
            let m = MonitorFromRect(&r, MONITOR_DEFAULTTONEAREST);
            let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            let _ = GetMonitorInfoW(m, &mut i);
            let (mut dx, mut dy) = (96u32, 96u32);
            let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
            let s = dx as f32 / 96.0;
            let (wx, hx) = ((LEBAR * s).round() as i32, (self.daftar().1 * s).round() as i32);
            let (k, jarak) = (i.rcWork, (12.0 * s) as i32);
            let x = ((r.left + r.right) / 2 - wx / 2).min(k.right - wx - jarak).max(k.left + jarak);
            // Taskbar di atas: panel turun dari atas. Selain itu menempel ke bawah.
            let y = if k.top > i.rcMonitor.top { k.top + jarak } else { k.bottom - hx - jarak };
            let _ = SetWindowPos(self.panel, Some(HWND_TOPMOST), x, y, wx, hx, SWP_NOACTIVATE);
            let _ = InvalidateRect(Some(self.panel), None, false);
        }
    }

    fn buka(&self) {
        self.pengaturan.set(false);
        self.sorot.set(None);
        self.fokus.set(None);
        self.keyboard.set(false);
        self.ketik.set(None);
        self.tata_panel();
        unsafe {
            let _ = ShowWindow(self.bar, SW_HIDE);
            let _ = ShowWindow(self.panel, SW_SHOW);
            let _ = SetForegroundWindow(self.panel);
        }
    }

    fn tutup(&self) {
        if unsafe { IsWindowVisible(self.panel).as_bool() } {
            self.ditutup.set(Some(Instant::now()));
            self.seret.set(None);
            unsafe {
                let _ = ShowWindow(self.panel, SW_HIDE);
            }
        }
    }

    fn gambar_ulang(&self) {
        unsafe {
            let _ = InvalidateRect(Some(self.panel), None, false);
        }
    }

    fn tampilkan_bar(&self) {
        if unsafe { IsWindowVisible(self.panel).as_bool() } {
            return;
        }
        unsafe {
            let mut p = POINT::default();
            let _ = GetCursorPos(&mut p);
            let m = MonitorFromPoint(p, MONITOR_DEFAULTTOPRIMARY);
            let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            let _ = GetMonitorInfoW(m, &mut i);
            let (mut dx, mut dy) = (96u32, 96u32);
            let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
            let s = dx as f32 / 96.0;
            let (wx, hx) = ((BAR.0 * s) as i32, (BAR.1 * s) as i32);
            let (k, x) = (i.rcWork, (i.rcWork.left + i.rcWork.right - wx) / 2);
            let _ = SetWindowPos(self.bar, Some(HWND_TOPMOST), x, k.bottom - hx - (24.0 * s) as i32, wx, hx, SWP_NOACTIVATE | SWP_SHOWWINDOW);
            let _ = InvalidateRect(Some(self.bar), None, false);
            SetTimer(Some(self.utama), T_BAR, 1300, None);
        }
    }

    fn ganti_tema(&self) {
        let g = sistem_gelap();
        self.gelap.set(g);
        let ringkas = self.cfg.borrow().ringkas;
        for h in [self.panel, self.bar] {
            unsafe {
                let c = panel::warna_garis(g, ringkas);
                let _ = DwmSetWindowAttribute(h, DWMWA_BORDER_COLOR, &c as *const _ as _, 4);
            }
        }
        self.gambar_ulang();
    }

    /// Klik, spasi, atau Enter pada sebuah kontrol.
    fn tekan(&self, k: K) {
        match k {
            K::Nyala => {
                let on = !self.cfg.borrow().nyala;
                self.set_nyala(on);
            }
            K::Mon(i) => {
                let Some(id) = self.layar.borrow().get(i).map(|l| l.id.clone()) else { return };
                {
                    let mut c = self.cfg.borrow_mut();
                    match c.dikecualikan.iter().position(|x| *x == id) {
                        Some(p) => drop(c.dikecualikan.remove(p)),
                        None => c.dikecualikan.push(id),
                    }
                }
                self.berubah(0.0);
            }
            K::Kuning => {
                let on = !self.cfg.borrow().kuning;
                self.set_kuning(on);
            }
            K::Mode(i) => {
                self.cfg.borrow_mut().pilih_mode(i);
                self.berubah(PUDAR_KLIK);
            }
            K::Fokus => {
                let on = !self.cfg.borrow().fokus;
                self.cfg.borrow_mut().fokus = on;
                self.atur_fokus();
                self.catat();
            }
            K::Jadwal => {
                let on = !self.cfg.borrow().jadwal;
                self.cfg.borrow_mut().jadwal = on;
                self.cek_jadwal(PUDAR_KLIK);
                self.catat();
            }
            K::Atur | K::Kembali => {
                self.pengaturan.set(k == K::Atur);
                self.mulai_otomatis.set(mulai_otomatis());
                self.sorot.set(None);
                self.fokus.set(None);
                self.tata_panel();
            }
            K::Bahasa(i) => {
                self.cfg.borrow_mut().inggris = i == 1;
                self.catat();
                self.perbarui_ikon(false);
            }
            K::Gaya(i) => {
                self.cfg.borrow_mut().ringkas = i == 1;
                self.ganti_tema();
                self.catat();
            }
            K::MulaiOtomatis => {
                atur_mulai_otomatis(!mulai_otomatis());
                self.mulai_otomatis.set(mulai_otomatis());
                self.gambar_ulang();
            }
            _ => {}
        }
    }

    fn geser_ke(&self, k: K, v: i32) {
        {
            let mut c = self.cfg.borrow_mut();
            match k {
                K::Level => c.ubah_level(v),
                K::Tingkat => c.ubah_tingkat(v),
                _ => c.ubah_malam(v),
            }
        }
        self.berubah(0.0);
    }

    fn ubah(&self, k: K, d: i32) {
        match k {
            K::Level | K::Tingkat | K::LevelMalam => {
                let v = {
                    let c = self.cfg.borrow();
                    match k {
                        K::Level => c.level,
                        K::Tingkat => c.tingkat_kuning,
                        _ => c.level_malam,
                    }
                };
                self.geser_ke(k, v + d * LANGKAH);
            }
            K::Jam(i) => {
                self.ketik.set(None);
                let v = self.jam(i) + d;
                self.set_jam(i, v.rem_euclid(if i % 2 == 0 { 24 } else { 60 }));
            }
            _ => {}
        }
    }

    fn jam(&self, i: usize) -> i32 {
        let c = self.cfg.borrow();
        let m = if i < 2 { c.mulai } else { c.selesai };
        if i % 2 == 0 { m / 60 } else { m % 60 }
    }

    fn set_jam(&self, i: usize, v: i32) {
        {
            let mut c = self.cfg.borrow_mut();
            let m = if i < 2 { &mut c.mulai } else { &mut c.selesai };
            *m = if i % 2 == 0 { v * 60 + *m % 60 } else { *m / 60 * 60 + v };
        }
        unsafe { SetTimer(Some(self.utama), T_JAM, 1500, None) };
        self.catat();
    }

    fn angka(&self, d: i32) {
        let Some(K::Jam(i)) = self.fokus.get() else { return };
        let maks = if i % 2 == 0 { 23 } else { 59 };
        let gabung = self.ketik.get().map(|a| a * 10 + d).filter(|v| *v <= maks);
        let lanjut = gabung.is_some() || d * 10 > maks;
        self.set_jam(i, gabung.unwrap_or(d));
        self.ketik.set(if lanjut { None } else { Some(d) });
        if lanjut && i < 3 {
            self.fokus.set(Some(K::Jam(i + 1)));
        }
        self.gambar_ulang();
    }

    fn papan_ketik(&self, vk: VIRTUAL_KEY) {
        let daftar = self.daftar().0;
        let f = self.fokus.get();
        match vk {
            VK_ESCAPE => return self.tutup(),
            VK_TAB => {
                let n = daftar.len();
                let mundur = unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0;
                let i = f.and_then(|f| daftar.iter().position(|p| p.0 == f));
                let j = match (i, mundur) {
                    (None, false) => 0,
                    (None, true) => n - 1,
                    (Some(i), false) => (i + 1) % n,
                    (Some(i), true) => (i + n - 1) % n,
                };
                self.fokus.set(Some(daftar[j].0));
                self.ketik.set(None);
            }
            VK_SPACE | VK_RETURN => {
                if let Some(k) = f {
                    self.tekan(k);
                }
            }
            VK_UP | VK_RIGHT | VK_DOWN | VK_LEFT => {
                let d = if vk == VK_UP || vk == VK_RIGHT { 1 } else { -1 };
                match f {
                    Some(k @ (K::Level | K::Tingkat | K::LevelMalam)) => self.ubah(k, d),
                    Some(k @ K::Jam(i)) => {
                        if vk == VK_UP || vk == VK_DOWN {
                            self.ubah(k, d);
                        } else {
                            self.fokus.set(Some(K::Jam((i as i32 + d).clamp(0, 3) as usize)));
                            self.ketik.set(None);
                        }
                    }
                    _ if !self.pengaturan.get() => self.ubah(K::Level, d),
                    _ => {}
                }
            }
            _ => return,
        }
        self.keyboard.set(true);
        self.gambar_ulang();
    }

    fn titik(&self, l: LPARAM) -> (f32, f32) {
        let s = unsafe { GetDpiForWindow(self.panel) } as f32 / 96.0;
        ((l.0 & 0xffff) as i16 as f32 / s, (l.0 >> 16 & 0xffff) as i16 as f32 / s)
    }

    fn mouse_turun(&self, l: LPARAM) {
        let (x, y) = self.titik(l);
        let daftar = self.daftar().0;
        self.keyboard.set(false);
        self.ketik.set(None);
        let k = kena(&daftar, x, y);
        self.fokus.set(k.filter(|k| matches!(k, K::Jam(_))));
        match k {
            Some(k @ (K::Level | K::Tingkat | K::LevelMalam)) => {
                self.seret.set(Some(k));
                unsafe { SetCapture(self.panel) };
                self.mouse_gerak(l);
            }
            Some(k) => self.tekan(k),
            None => {}
        }
        self.gambar_ulang();
    }

    fn mouse_gerak(&self, l: LPARAM) {
        let (x, y) = self.titik(l);
        let daftar = self.daftar().0;
        if let Some(k) = self.seret.get() {
            if let Some((_, q)) = daftar.iter().find(|p| p.0 == k) {
                let ringkas = self.cfg.borrow().ringkas;
                self.geser_ke(k, nilai(k, q, x, y, ringkas));
            }
            return;
        }
        let k = kena(&daftar, x, y);
        if self.sorot.replace(k) != k {
            self.gambar_ulang();
        }
        let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: self.panel, dwHoverTime: 0 };
        unsafe {
            let _ = TrackMouseEvent(&mut t);
        }
    }

    fn waktu(&self, id: usize) {
        if ![T_DETAK, T_ULANG, T_PUDAR, T_FOKUS].contains(&id) {
            unsafe {
                let _ = KillTimer(Some(self.utama), id);
            }
        }
        match id {
            T_DETAK => self.detak(),
            T_TERAP => self.terapkan(),
            T_JAM => self.cek_jadwal(PUDAR_KLIK),
            T_FOKUS => self.detak_fokus(),
            T_PUDAR => {
                self.terapkan();
                if self.pudar.get().is_none() {
                    unsafe {
                        let _ = KillTimer(Some(self.utama), T_PUDAR);
                    }
                }
            }
            T_SIMPAN => self.cfg.borrow().simpan(),
            T_SUSUN => self.susun_layar(),
            T_BAR => unsafe {
                let _ = ShowWindow(self.bar, SW_HIDE);
            },
            T_ULANG => {
                self.terapkan();
                if self.ulang_sampai.get().is_none_or(|t| Instant::now() >= t) {
                    unsafe {
                        let _ = KillTimer(Some(self.utama), T_ULANG);
                    }
                }
            }
            _ => {}
        }
    }
}

type D2dRect = windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;

unsafe extern "system" fn kait_mouse(n: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if n >= 0 {
        if let Some(a) = apl() {
            let m = &*(l.0 as *const MSLLHOOKSTRUCT);
            let dalam = PtInRect(&a.kotak_ikon.get(), m.pt).as_bool();
            if w.0 as u32 == WM_MOUSEWHEEL && dalam {
                let d = (m.mouseData >> 16) as i16 as isize;
                let _ = PostMessageW(Some(a.utama), P_RODA, WPARAM(0), LPARAM(d));
                return LRESULT(1);
            }
            if w.0 as u32 == WM_MOUSEMOVE && !dalam {
                let _ = PostMessageW(Some(a.utama), P_LEPAS, WPARAM(0), LPARAM(0));
            }
        }
    }
    CallNextHookEx(None, n, w, l)
}

unsafe extern "system" fn jendela_ganti(_: HWINEVENTHOOK, _: u32, _: HWND, _: i32, _: i32, _: u32, _: u32) {
    if let Some(a) = apl() {
        a.pasang_ulang();
    }
}

unsafe extern "system" fn proses_utama(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let Some(a) = apl() else { return DefWindowProcW(h, m, wp, lp) };
    if m == a.pesan_taskbar {
        a.perbarui_ikon(true); // Explorer baru saja dimulai ulang
        return LRESULT(0);
    }
    match m {
        P_IKON => match (lp.0 & 0xffff) as u32 {
            NIN_SELECT | NIN_KEYSELECT => {
                // Klik ikon saat panel terbuka menutupnya lebih dulu, jangan langsung dibuka lagi.
                if !a.ditutup.get().is_some_and(|t| t.elapsed() < Duration::from_millis(300)) {
                    a.buka();
                }
            }
            WM_CONTEXTMENU => a.menu((wp.0 & 0xffff) as i16 as i32, (wp.0 >> 16 & 0xffff) as i16 as i32),
            WM_MOUSEMOVE => a.pasang_kait(),
            _ => {}
        },
        P_BUKA => a.buka(),
        P_RODA => {
            a.langkah(if lp.0 > 0 { LANGKAH } else { -LANGKAH });
            a.tampilkan_bar();
        }
        P_LEPAS => a.lepas_kait(),
        WM_HOTKEY => {
            a.langkah(if wp.0 == 1 { LANGKAH } else { -LANGKAH });
            a.tampilkan_bar();
        }
        WM_TIMER => a.waktu(wp.0),
        WM_DISPLAYCHANGE => {
            SetTimer(Some(h), T_SUSUN, 400, None);
        }
        WM_SETTINGCHANGE => {
            if sistem_gelap() != a.gelap.get() {
                a.ganti_tema();
                a.perbarui_ikon(false);
            }
        }
        WM_POWERBROADCAST => {
            a.pasang_ulang();
            return LRESULT(1);
        }
        WM_TIMECHANGE => a.cek_jadwal(PUDAR_KLIK),
        WM_ENDSESSION if wp.0 != 0 => {
            a.cfg.borrow().simpan();
            layar::pulihkan_semua();
        }
        WM_DESTROY => {
            a.lepas_kait();
            a.cfg.borrow().simpan();
            let _ = Shell_NotifyIconW(NIM_DELETE, &a.data_ikon());
            drop(a.layar.replace(vec![]));
            layar::pulihkan_semua();
            PostQuitMessage(0);
        }
        _ => return DefWindowProcW(h, m, wp, lp),
    }
    LRESULT(0)
}

unsafe extern "system" fn proses_panel(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let Some(a) = apl() else { return DefWindowProcW(h, m, wp, lp) };
    match m {
        WM_PAINT => {
            let mut p = PAINTSTRUCT::default();
            BeginPaint(h, &mut p);
            if h == a.panel {
                let t = a.tampak();
                let _ = a.pelukis.borrow_mut().panel(h, &t);
            } else {
                let (level, ringkas) = (a.cfg.borrow().level, a.cfg.borrow().ringkas);
                let _ = a.pelukis_bar.borrow_mut().bar(h, level, a.gelap.get(), ringkas);
            }
            let _ = EndPaint(h, &p);
        }
        WM_ERASEBKGND => return LRESULT(1),
        WM_ACTIVATE if h == a.panel && wp.0 & 0xffff == 0 => a.tutup(),
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => a.mouse_turun(lp),
        WM_MOUSEMOVE => a.mouse_gerak(lp),
        WM_LBUTTONUP => {
            a.seret.set(None);
            let _ = ReleaseCapture();
        }
        WM_CAPTURECHANGED => a.seret.set(None),
        WM_MOUSELEAVE => {
            a.sorot.set(None);
            a.gambar_ulang();
        }
        WM_MOUSEWHEEL => {
            if a.pengaturan.get() {
                return LRESULT(0);
            }
            let d = if (wp.0 >> 16) as i16 > 0 { 1 } else { -1 };
            a.ubah(a.sorot.get().filter(|k| matches!(k, K::Tingkat | K::LevelMalam | K::Jam(_))).unwrap_or(K::Level), d);
        }
        WM_KEYDOWN => a.papan_ketik(VIRTUAL_KEY(wp.0 as u16)),
        WM_CHAR => {
            if let Some(d) = char::from_u32(wp.0 as u32).and_then(|c| c.to_digit(10)) {
                a.angka(d as i32);
            }
        }
        _ => return DefWindowProcW(h, m, wp, lp),
    }
    LRESULT(0)
}

unsafe extern "system" fn proses_tirai(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if m == WM_NCHITTEST {
        return LRESULT(HTTRANSPARENT as isize);
    }
    DefWindowProcW(h, m, wp, lp)
}

/// Menu klik kanan ikut gelap kalau Windows gelap (fungsi uxtheme tanpa nama resmi, nomor 135).
unsafe fn izinkan_menu_gelap() {
    if let Ok(u) = LoadLibraryExW(w!("uxtheme.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32) {
        if let Some(f) = GetProcAddress(u, PCSTR(135 as *const u8)) {
            let f: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(f);
            f(1);
        }
    }
}

fn jalankan() -> Result<()> {
    unsafe {
        let _satu = CreateMutexW(None, false, w!("TemaramSatuSaja"))?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if let Ok(h) = FindWindowW(KELAS, None) {
                let mut pid = 0;
                GetWindowThreadProcessId(h, Some(&mut pid));
                let _ = AllowSetForegroundWindow(pid);
                let _ = PostMessageW(Some(h), P_BUKA, WPARAM(0), LPARAM(0));
            }
            return Ok(());
        }
        std::panic::set_hook(Box::new(|_| layar::pulihkan_semua()));
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        izinkan_menu_gelap();
        pindahkan_mulai_otomatis();

        let inst: HINSTANCE = GetModuleHandleW(None)?.into();
        let kelas = |nama, proc: WNDPROC, latar: HBRUSH, gaya| {
            let c = WNDCLASSW {
                lpfnWndProc: proc,
                hInstance: inst,
                lpszClassName: nama,
                hbrBackground: latar,
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                style: gaya,
                ..Default::default()
            };
            RegisterClassW(&c);
        };
        let hitam = HBRUSH(GetStockObject(BLACK_BRUSH).0);
        kelas(KELAS, Some(proses_utama), HBRUSH::default(), Default::default());
        kelas(KELAS_PANEL, Some(proses_panel), HBRUSH::default(), CS_DROPSHADOW);
        kelas(KELAS_BAR, Some(proses_panel), HBRUSH::default(), CS_DROPSHADOW);
        kelas(layar::KELAS_TIRAI, Some(proses_tirai), hitam, Default::default());

        let jendela = |kelas, ex, gaya| CreateWindowExW(ex, kelas, JUDUL, gaya, 0, 0, 10, 10, None, None, Some(inst), None);
        let utama = jendela(KELAS, WS_EX_TOOLWINDOW, WS_POPUP)?;
        let panel = jendela(KELAS_PANEL, WS_EX_TOOLWINDOW | WS_EX_TOPMOST, WS_POPUP)?;
        let bar = jendela(KELAS_BAR, WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT, WS_POPUP)?;
        for h in [panel, bar] {
            let b = DWMWCP_ROUND;
            let _ = DwmSetWindowAttribute(h, DWMWA_WINDOW_CORNER_PREFERENCE, &b as *const _ as _, 4);
        }

        let a: &'static Apl = Box::leak(Box::new(Apl {
            utama,
            panel,
            bar,
            pesan_taskbar: RegisterWindowMessageW(w!("TaskbarCreated")),
            cfg: RefCell::new(Setelan::muat()),
            layar: RefCell::new(vec![]),
            pelukis: RefCell::new(Pelukis::baru()?),
            pelukis_bar: RefCell::new(Pelukis::baru()?),
            ikon: Cell::new(HICON::default()),
            gelap: Cell::new(sistem_gelap()),
            sorot: Cell::new(None),
            fokus: Cell::new(None),
            keyboard: Cell::new(false),
            seret: Cell::new(None),
            ketik: Cell::new(None),
            ditutup: Cell::new(None),
            terakhir: Cell::new(None),
            ulang_sampai: Cell::new(None),
            pudar: Cell::new(None),
            kini: Cell::new((100.0, 0.0)),
            monitor_aktif: Cell::new(0),
            calon_aktif: Cell::new(None),
            pengaturan: Cell::new(false),
            mulai_otomatis: Cell::new(false),
            tombol: Cell::new([false; 2]),
            kait: Cell::new(HHOOK::default()),
            kotak_ikon: Cell::new(RECT::default()),
        }));
        APL.set(Some(a));
        a.ganti_tema();
        a.perbarui_ikon(true);
        a.cfg.borrow_mut().cek_malam(menit_kini()); // jadwal yang terlewat selagi aplikasi mati
        a.susun_layar();
        a.detak();
        a.atur_fokus();
        SetTimer(Some(utama), T_DETAK, 5000, None);
        let _ = SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, None, Some(jendela_ganti), 0, 0, WINEVENT_OUTOFCONTEXT);
        let _ = RegisterPowerSettingNotification(utama.into(), &GUID_CONSOLE_DISPLAY_STATE, DEVICE_NOTIFY_WINDOW_HANDLE);
        if !std::env::args().any(|x| x == "--diam") {
            a.buka();
        }

        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
    Ok(())
}

fn main() {
    if let Err(e) = jalankan() {
        layar::pulihkan_semua();
        unsafe {
            MessageBoxW(None, &HSTRING::from(format!("{}\n\n{}", teks(Setelan::muat().inggris).gagal, e.message())), JUDUL, MB_ICONERROR);
        }
    }
}
