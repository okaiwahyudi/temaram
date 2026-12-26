//! Hitungan murni: setelan, pembagian redup, dan jadwal. Tidak menyentuh Windows.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const MIN: i32 = 20;
pub const WARM_MIN: i32 = 10;
/// Windows menolak tabel warna yang lebih gelap dari setengah.
const GAMMA_MIN: f64 = 0.5;

/// Satu tombol mode. `kuning` 0 berarti netral.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mode {
    pub level: i32,
    pub kuning: i32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Setelan {
    pub nyala: bool,
    pub level: i32,
    pub kuning: bool,
    pub tingkat_kuning: i32,
    pub jadwal: bool,
    /// Menit sejak tengah malam.
    pub mulai: i32,
    pub selesai: i32,
    /// Monitor yang tidak ikut diredupkan.
    pub dikecualikan: Vec<String>,
    pub level_malam: i32,
    /// Terang sebelum jadwal malam mulai, dipasang lagi saat jadwal selesai.
    pub level_siang: i32,
    /// Jadwal malam sedang berlaku.
    pub malam: bool,
    /// Mode yang sedang dipilih. Perubahan penggeser ikut tersimpan ke mode ini.
    pub mode: Option<usize>,
    pub isi_mode: [Mode; 3],
    pub fokus: bool,
    pub inggris: bool,
    pub ringkas: bool,
}

impl Default for Setelan {
    fn default() -> Self {
        Self {
            nyala: true,
            level: 80,
            kuning: false,
            tingkat_kuning: 65,
            jadwal: false,
            mulai: 18 * 60,
            selesai: 6 * 60,
            dikecualikan: vec![],
            level_malam: 45,
            level_siang: 80,
            malam: false,
            mode: None,
            isi_mode: [
                Mode { level: 80, kuning: 0 },
                Mode { level: 50, kuning: 0 },
                Mode { level: 35, kuning: 70 },
            ],
            fokus: false,
            inggris: false,
            ringkas: false,
        }
    }
}

impl Setelan {
    fn berkas() -> Option<PathBuf> {
        Some(PathBuf::from(std::env::var_os("APPDATA")?).join("Temaram").join("setelan.json"))
    }

    pub fn dari_teks(t: &str) -> Self {
        let mut s: Self = serde_json::from_str(t).unwrap_or_default();
        s.level = s.level.clamp(MIN, 100);
        s.tingkat_kuning = s.tingkat_kuning.clamp(WARM_MIN, 100);
        s.mulai = s.mulai.clamp(0, 1439);
        s.selesai = s.selesai.clamp(0, 1439);
        s.level_malam = s.level_malam.clamp(MIN, 100);
        s.level_siang = s.level_siang.clamp(MIN, 100);
        s.mode = s.mode.filter(|m| *m < 3);
        for m in &mut s.isi_mode {
            m.level = m.level.clamp(MIN, 100);
            m.kuning = if m.kuning <= 0 { 0 } else { m.kuning.clamp(WARM_MIN, 100) };
        }
        s
    }

    pub fn muat() -> Self {
        Self::pindahkan_yang_lama();
        Self::berkas()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map(|t| Self::dari_teks(&t))
            .unwrap_or_default()
    }

    /// Sebelum bernama Temaram, setelannya ada di folder "OKAI Redup".
    fn pindahkan_yang_lama() {
        let Some(baru) = Self::berkas().and_then(|p| Some(p.parent()?.to_path_buf())) else { return };
        let lama = baru.with_file_name("OKAI Redup");
        if !baru.exists() && lama.exists() {
            let _ = std::fs::rename(lama, baru);
        }
    }

    /// Tulis ke berkas sementara dulu supaya setelan tidak rusak kalau PC mati mendadak.
    pub fn simpan(&self) {
        let Some(p) = Self::berkas() else { return };
        let Ok(t) = serde_json::to_string_pretty(self) else { return };
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let tmp = p.with_extension("tmp");
        if std::fs::write(&tmp, t).is_ok() {
            let _ = std::fs::rename(&tmp, &p);
        }
    }
}

impl Setelan {
    pub fn ubah_level(&mut self, v: i32) {
        self.level = v.clamp(MIN, 100);
        self.nyala = true;
        if let Some(m) = self.mode {
            self.isi_mode[m].level = self.level;
        }
    }

    pub fn ubah_tingkat(&mut self, v: i32) {
        self.tingkat_kuning = v.clamp(WARM_MIN, 100);
        self.catat_kuning();
    }

    pub fn atur_kuning(&mut self, on: bool) {
        self.kuning = on;
        self.nyala |= on;
        self.catat_kuning();
    }

    fn catat_kuning(&mut self) {
        if let Some(m) = self.mode {
            self.isi_mode[m].kuning = if self.kuning { self.tingkat_kuning } else { 0 };
        }
    }

    pub fn ubah_malam(&mut self, v: i32) {
        self.level_malam = v.clamp(MIN, 100);
        if self.malam {
            self.level = self.level_malam;
            self.mode = None;
        }
    }

    /// Memilih mode yang sama sekali lagi melepaskannya tanpa mengubah layar.
    pub fn pilih_mode(&mut self, i: usize) {
        if self.mode == Some(i) {
            self.mode = None;
            return;
        }
        let m = self.isi_mode[i];
        self.mode = Some(i);
        self.level = m.level;
        self.kuning = m.kuning > 0;
        if self.kuning {
            self.tingkat_kuning = m.kuning;
        }
        self.nyala = true;
    }

    /// Hanya bertindak saat melewati batas jadwal, supaya pilihan manual tetap dihormati.
    /// Mengembalikan true kalau ada yang berubah.
    pub fn cek_malam(&mut self, kini: i32) -> bool {
        let di_dalam = self.jadwal && dalam_jadwal(kini, self.mulai, self.selesai);
        if di_dalam == self.malam {
            return false;
        }
        self.malam = di_dalam;
        self.kuning = di_dalam;
        self.mode = None;
        if di_dalam {
            self.level_siang = self.level;
            self.level = self.level_malam;
        } else {
            self.level = self.level_siang;
        }
        true
    }

    /// Terang dan kuning yang dituju layar.
    pub fn tujuan(&self) -> (f64, f64) {
        if !self.nyala {
            return (100.0, 0.0);
        }
        (self.level as f64, if self.kuning { self.tingkat_kuning as f64 } else { 0.0 })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bagian {
    /// Pengali merah, hijau, biru untuk tabel warna Windows.
    pub gamma: [f64; 3],
    /// Kepekatan lapisan hitam, 0 = tidak ada.
    pub tirai: f64,
}

pub const NETRAL: Bagian = Bagian { gamma: [1.0; 3], tirai: 0.0 };

/// Tabel warna mengerjakan sebanyak yang diizinkan Windows, sisanya lapisan hitam.
/// Hasil akhirnya selalu tepat `level`, dan perbandingan warnanya tidak berubah.
pub fn bagi(level: f64, kuning: f64) -> Bagian {
    let l = level.clamp(MIN as f64, 100.0) / 100.0;
    let w = kuning.clamp(0.0, 100.0) / 100.0;
    let rasio = [1.0, 1.0 - 0.27 * w, 1.0 - 0.5 * w];
    let k = l.max(GAMMA_MIN / rasio[2]).min(1.0);
    Bagian {
        gamma: rasio.map(|r| (r * k).clamp(GAMMA_MIN, 1.0)),
        tirai: (1.0 - l / k).clamp(0.0, 1.0),
    }
}

/// `geser` membuat tabel sedikit berbeda tiap kali, karena sebagian driver
/// mengabaikan tabel yang sama persis dengan sebelumnya.
pub fn tabel(g: [f64; 3], geser: u16) -> [u16; 768] {
    let mut t = [0u16; 768];
    for (c, m) in g.iter().enumerate() {
        for i in 0..256 {
            t[c * 256 + i] = (i as f64 * 257.0 * m).round() as u16;
        }
        let u = &mut t[c * 256 + 255];
        *u = if *u > 60000 { *u - geser } else { *u + geser };
    }
    t
}

pub fn dalam_jadwal(kini: i32, mulai: i32, selesai: i32) -> bool {
    if mulai < selesai {
        kini >= mulai && kini < selesai
    } else {
        kini >= mulai || kini < selesai
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn hasil_akhir_tepat_dan_diterima_windows() {
        for level in MIN..=100 {
            for w in 0..=100 {
                let b = bagi(level as f64, w as f64);
                let l = level as f64 / 100.0;
                assert!(b.gamma.iter().all(|g| (0.5..=1.0).contains(g)), "{level} {w} {b:?}");
                assert!((b.gamma[0] * (1.0 - b.tirai) - l).abs() < 1e-9, "{level} {w} {b:?}");
                let rasio = b.gamma[2] / b.gamma[0];
                assert!((rasio - (1.0 - 0.005 * w as f64)).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn tanpa_kuning_warna_tetap_netral() {
        for level in MIN..=100 {
            let g = bagi(level as f64, 0.0).gamma;
            assert!(g[0] == g[1] && g[1] == g[2]);
        }
        assert_eq!(bagi(100.0, 0.0), NETRAL);
        assert_eq!(bagi(50.0, 0.0).tirai, 0.0);
        assert!(bagi(49.0, 0.0).tirai > 0.0);
    }

    #[test]
    fn tabel_selalu_naik_dan_dalam_batas() {
        for g in [0.5, 0.75, 1.0] {
            for geser in 0..5 {
                let t = tabel([g; 3], geser);
                for c in 0..3 {
                    let k = &t[c * 256..c * 256 + 256];
                    assert!(k.windows(2).all(|p| p[0] < p[1]));
                    assert!(k[255] as f64 >= 65535.0 * g - 5.0);
                }
            }
        }
    }

    #[test]
    fn jadwal_lewat_tengah_malam() {
        let (a, b) = (18 * 60, 6 * 60);
        assert!(dalam_jadwal(18 * 60, a, b));
        assert!(dalam_jadwal(0, a, b));
        assert!(dalam_jadwal(5 * 60 + 59, a, b));
        assert!(!dalam_jadwal(6 * 60, a, b));
        assert!(!dalam_jadwal(12 * 60, a, b));
        assert!(dalam_jadwal(9 * 60, 8 * 60, 10 * 60));
        assert!(!dalam_jadwal(10 * 60, 8 * 60, 10 * 60));
    }

    #[test]
    fn malam_meredup_lalu_kembali_seperti_semula() {
        let mut s = Setelan { level: 75, jadwal: true, ..Default::default() };
        assert!(!s.cek_malam(12 * 60));
        assert!(s.cek_malam(18 * 60));
        assert_eq!((s.level, s.kuning, s.malam), (45, true, true));
        // Pilihan manual di malam hari tidak ditimpa sampai batas berikutnya.
        s.ubah_level(60);
        s.atur_kuning(false);
        assert!(!s.cek_malam(23 * 60));
        assert_eq!((s.level, s.kuning), (60, false));
        assert!(s.cek_malam(6 * 60));
        assert_eq!((s.level, s.kuning, s.malam), (75, false, false));
        // Mematikan jadwal di tengah malam mengembalikan terang siang.
        s.cek_malam(20 * 60);
        s.jadwal = false;
        assert!(s.cek_malam(20 * 60));
        assert_eq!((s.level, s.malam), (75, false));
    }

    #[test]
    fn mode_mengingat_perubahannya_sendiri() {
        let mut s = Setelan::default();
        s.pilih_mode(2);
        assert_eq!((s.level, s.kuning, s.tingkat_kuning), (35, true, 70));
        s.ubah_level(40);
        s.pilih_mode(0);
        assert_eq!((s.level, s.kuning), (80, false));
        s.pilih_mode(0);
        assert_eq!((s.mode, s.level), (None, 80));
        s.ubah_level(55);
        assert_eq!(s.isi_mode[0].level, 80);
        s.pilih_mode(2);
        assert_eq!((s.level, s.tingkat_kuning), (40, 70));
        s.atur_kuning(false);
        assert_eq!(s.isi_mode[2].kuning, 0);
    }

    #[test]
    fn setelan_versi_lama_tetap_terbaca() {
        let s = Setelan::dari_teks(r#"{"nyala":true,"level":44,"kuning":true,"tingkat_kuning":65,"jadwal":false,"mulai":1080,"selesai":360,"dikecualikan":[]}"#);
        assert_eq!((s.level, s.kuning, s.tingkat_kuning), (44, true, 65));
        assert_eq!((s.level_malam, s.ringkas, s.inggris, s.mode), (45, false, false, None));
        let r = Setelan::dari_teks(r#"{"mode":9,"isi_mode":[{"level":1,"kuning":3},{"level":50,"kuning":0},{"level":35,"kuning":999}]}"#);
        assert_eq!(r.mode, None);
        assert_eq!((r.isi_mode[0].level, r.isi_mode[0].kuning, r.isi_mode[2].kuning), (MIN, WARM_MIN, 100));
    }

    #[test]
    fn setelan_rusak_tidak_membuat_layar_gelap_total() {
        assert_eq!(Setelan::dari_teks("bukan json"), Setelan::default());
        let s = Setelan::dari_teks(r#"{"level":0,"mulai":9999,"tingkat_kuning":-4}"#);
        assert_eq!((s.level, s.mulai, s.tingkat_kuning), (MIN, 1439, WARM_MIN));
        let t = serde_json::to_string(&s).unwrap();
        assert_eq!(Setelan::dari_teks(&t), s);
    }
}
