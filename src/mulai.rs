//! "Nyala bersama Windows" lewat Task Scheduler.
//!
//! Isi kunci Run dijalankan Explorer satu per satu, menunggu program sebelumnya selesai
//! dimuat. Di PC dengan banyak program startup, Temaram baru menyala semenit setelah login.
//! Tugas dengan pemicu login tidak ikut antrean itu dan tidak perlu hak admin.

use windows::core::{w, Result, BSTR, HSTRING, PCWSTR};
use windows::Win32::System::Com::*;
use windows::Win32::System::Registry::*;
use windows::Win32::System::TaskScheduler::*;
use windows::Win32::System::Variant::VARIANT;

const RUN: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const NAMA: PCWSTR = w!("Temaram");
const AWALAN: &str = "Temaram (";

fn lingkungan(n: &str) -> String {
    std::env::var(n).unwrap_or_default()
}

/// Nama tugas memuat nama akun, karena semua akun berbagi satu daftar tugas.
fn nama_tugas() -> String {
    format!("{AWALAN}{})", lingkungan("USERNAME"))
}

fn folder() -> Result<ITaskFolder> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let s: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
        let k = VARIANT::default();
        s.Connect(&k, &k, &k, &k)?;
        s.GetFolder(&BSTR::from("\\"))
    }
}

fn xml(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Batas waktu PT0S: tanpa itu Windows menutup tugas setelah 3 hari. Prioritas 4 = normal.
fn isi_tugas(akun: &str, exe: &str) -> String {
    let (akun, exe) = (xml(akun), xml(exe));
    format!(
        r#"<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
<RegistrationInfo><Author>Temaram</Author><Description>Menyalakan Temaram begitu login. Diatur dari Pengaturan di Temaram.</Description></RegistrationInfo>
<Triggers><LogonTrigger><UserId>{akun}</UserId></LogonTrigger></Triggers>
<Principals><Principal id="A"><UserId>{akun}</UserId><LogonType>InteractiveToken</LogonType><RunLevel>LeastPrivilege</RunLevel></Principal></Principals>
<Settings><MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy><DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries><StopIfGoingOnBatteries>false</StopIfGoingOnBatteries><ExecutionTimeLimit>PT0S</ExecutionTimeLimit><Priority>4</Priority></Settings>
<Actions Context="A"><Exec><Command>"{exe}"</Command><Arguments>--diam</Arguments></Exec></Actions>
</Task>"#
    )
}

fn buat_tugas(nama: &str, exe: &str) -> Result<()> {
    let akun = format!("{}\\{}", lingkungan("USERDOMAIN"), lingkungan("USERNAME"));
    let k = VARIANT::default();
    unsafe {
        folder()?.RegisterTask(&BSTR::from(nama), &BSTR::from(isi_tugas(&akun, exe)), TASK_CREATE_OR_UPDATE.0, &k, &k, TASK_LOGON_INTERACTIVE_TOKEN, &k)?;
    }
    Ok(())
}

fn ada_tugas(nama: &str) -> bool {
    unsafe { folder().and_then(|f| f.GetTask(&BSTR::from(nama))).and_then(|t| t.Enabled()).is_ok_and(|e| e.as_bool()) }
}

fn hapus_tugas(nama: &str) -> Result<()> {
    unsafe { folder()?.DeleteTask(&BSTR::from(nama), 0) }
}

fn baca_run(nama: PCWSTR) -> Option<String> {
    let mut b = [0u16; 1024];
    let mut n = size_of_val(&b) as u32;
    unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN, nama, RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as _), Some(&mut n)).ok().ok()? };
    Some(String::from_utf16_lossy(&b[..(n as usize / 2).saturating_sub(1)]))
}

fn hapus_run(nama: PCWSTR) {
    unsafe {
        let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, nama);
    }
}

fn exe() -> Option<String> {
    Some(std::env::current_exe().ok()?.display().to_string())
}

pub fn aktif() -> bool {
    ada_tugas(&nama_tugas()) || baca_run(NAMA).is_some()
}

pub fn atur(on: bool) {
    if !on {
        let _ = hapus_tugas(&nama_tugas());
        return hapus_run(NAMA);
    }
    let Some(p) = exe() else { return };
    if buat_tugas(&nama_tugas(), &p).is_ok() {
        return hapus_run(NAMA);
    }
    // Task Scheduler dimatikan atau dilarang: pakai cara biasa.
    let t = HSTRING::from(format!("\"{p}\" --diam"));
    unsafe {
        let _ = RegSetKeyValueW(HKEY_CURRENT_USER, RUN, NAMA, REG_SZ.0, Some(t.as_ptr() as _), (t.len() as u32 + 1) * 2);
    }
}

/// Pindahkan setelan versi lama (kunci Run, juga nama lama OKAI Redup) ke Task Scheduler.
pub fn pindahkan() {
    let lama = w!("OKAI Redup");
    let punya_kita = |s: String| exe().is_some_and(|p| s.to_lowercase().contains(&p.to_lowercase()));
    if baca_run(lama).is_some() {
        hapus_run(lama);
        atur(true);
    } else if baca_run(NAMA).is_some_and(punya_kita) {
        atur(true);
    }
}

/// Dipakai installer: `--autostart=nyala`, `mati`, atau `hapus-semua` saat aplikasi dicopot.
pub fn perintah(apa: &str) {
    match apa {
        "nyala" => atur(true),
        "mati" => atur(false),
        "hapus-semua" => {
            atur(false);
            let _ = hapus_semua();
        }
        _ => {}
    }
}

/// Tugas milik akun lain hanya terhapus kalau dijalankan sebagai admin.
fn hapus_semua() -> Result<()> {
    unsafe {
        let f = folder()?;
        let d = f.GetTasks(0)?;
        for i in (1..=d.Count()?).rev() {
            let n = d.get_Item(&VARIANT::from(i))?.Name()?;
            if n.to_string().starts_with(AWALAN) {
                let _ = f.DeleteTask(&n, 0);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tes {
    use super::*;

    #[test]
    fn nama_akun_aneh_tetap_xml_sah() {
        let x = isi_tugas(r"PC\A & <B>", r"C:\R&D\Temaram.exe");
        assert!(x.contains(r"PC\A &amp; &lt;B&gt;") && x.contains(r#""C:\R&amp;D\Temaram.exe""#));
    }

    /// Membuat tugas sungguhan dengan nama uji, lalu menghapusnya.
    #[test]
    fn tugas_dibuat_dan_dihapus() {
        let n = "Uji Temaram";
        buat_tugas(n, r"C:\Windows\System32\where.exe").unwrap();
        let isi = unsafe { folder().unwrap().GetTask(&BSTR::from(n)).unwrap().Xml().unwrap().to_string() };
        let ada = ada_tugas(n);
        hapus_tugas(n).unwrap();
        assert!(ada && !ada_tugas(n));
        assert!(isi.contains("<LogonTrigger>") && isi.contains("PT0S") && isi.contains("--diam"), "{isi}");
    }
}
