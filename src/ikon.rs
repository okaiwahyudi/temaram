//! Ikon Senja untuk area dekat jam, diambil dari dalam exe sesuai ukuran layar.

use windows::core::PCWSTR;
use windows::Win32::Foundation::HINSTANCE;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

/// `mati`: versi abu-abu saat peredup dimatikan. Nomornya sama dengan di build.rs.
pub fn buat(px: i32, mati: bool) -> HICON {
    let nomor = if mati { 2 } else { 1 };
    unsafe {
        let inst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
        LoadImageW(Some(inst), PCWSTR(nomor as *const u16), IMAGE_ICON, px, px, LR_DEFAULTCOLOR).map(|h| HICON(h.0)).unwrap_or_default()
    }
}
