# Temaram

Peredup layar kecil di dekat jam, untuk monitor yang brightness-nya terkunci (misalnya mode sRGB). Rust, Win32 + Direct2D. Dibuat oleh Okai Wahyudi.

Fitur: dua tampilan (Cakrawala dan Ringkas), bahasa Indonesia dan Inggris, mode kuning, mode sekali klik, jadwal malam yang meredup perlahan selama 10 menit, fokus satu layar, dan tombol Ctrl + Alt + Page Up / Page Down.

- `src/inti.rs`: setelan, pembagian redup, jadwal (ada tesnya)
- `src/layar.rs`: tabel warna tiap monitor dan lapisan hitam tembus klik
- `src/panel.rs`: tata letak dan gambar panel
- `src/bahasa.rs`: semua tulisan dalam dua bahasa
- `src/ikon.rs`: ikon dekat jam
- `src/main.rs`: jendela, menu, tombol cepat, pewaktu

Windows menolak tabel warna di bawah 50%, jadi sisanya dikerjakan lapisan hitam. Mode kuning 100% setara biru 50%.

Bangun: `cargo build --release`, lalu salin `target/release/temaram.exe` menjadi `Temaram.exe`. File exe tidak ikut di repo.
Setelan: `%APPDATA%\Temaram\setelan.json`. Argumen `--diam` memulai tanpa membuka panel.