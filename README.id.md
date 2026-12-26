# Temaram: redupkan monitor saat mode sRGB mengunci brightness

[English](README.md) · **Bahasa Indonesia**

Di beberapa monitor, setelan brightness tidak bisa diubah saat mode sRGB aktif. Temaram adalah aplikasi kecil di dekat jam Windows yang menambahkan penggeser yang hilang itu. Monitor tetap di sRGB, layarnya tetap bisa diredupkan.

[**Unduh untuk Windows**](https://github.com/okaiwahyudi/temaram/releases/latest)

![Panel Temaram dengan terang layar, mode kuning, dan jadwal](docs/temaram-id.png)

## Yang bisa dilakukan

- **Satu penggeser terang**, dari 100% sampai 20%.
- **Mode kuning** untuk malam hari, kekuatannya bisa diatur.
- **Jadwal malam** yang meredup perlahan selama 10 menit.
- **Tiga mode sekali klik:** Kerja, Film, Malam.
- **Beberapa monitor:** pilih mana yang diredupkan, atau biarkan hanya layar yang sedang dipakai yang terang.
- **Tombol cepat:** Ctrl + Alt + Page Up / Page Down.
- Dua tampilan, terang dan gelap, dalam bahasa Indonesia dan Inggris.

Tanpa akun, tanpa iklan, dan tidak pernah tersambung ke internet.

## Cara pasang

1. Unduh `Setup.Temaram.….exe` dari [Releases](https://github.com/okaiwahyudi/temaram/releases/latest), lalu jalankan.
2. Klik ikon senja di dekat jam.
3. Geser penggesernya.

Setup-nya belum ditandatangani secara digital, jadi Windows bisa menampilkan peringatan SmartScreen. Klik **More info → Run anyway**, atau bangun sendiri dari kodenya.

## Cara kerjanya

Yang dikunci mode sRGB adalah setelan di dalam monitor. Temaram tidak menyentuhnya. Temaram menggelapkan gambarnya di Windows, sebelum dikirim ke monitor.

- **Dari 100% sampai 50%**, Temaram menurunkan tabel warna Windows. Merah, hijau, dan biru turun bersama, jadi warnanya tidak bergeser. Di mode kuning, birunya diturunkan lebih banyak.
- **Di bawah 50%**, Windows menolak tabel yang lebih gelap, jadi sisanya dikerjakan lapisan hitam transparan. Klik mouse tetap tembus.

## Apakah berat?

Tidak. Ini hasil ukur di PC pembuatnya dengan dua monitor, saat Temaram diam di dekat jam:

| | Hasil |
| --- | --- |
| Prosesor | 0% selama 20 detik; total 2,3 detik dalam 3 jam |
| Kartu grafis | 0% |
| Memori | Sekitar 35 MB |
| Ukuran aplikasi | 388 KB |

Pengaruhnya ke FPS game belum diukur.

## Perlu diketahui

- Yang digelapkan adalah gambarnya, bukan lampu monitornya. Warna hitam tidak makin pekat dan listriknya tidak makin hemat.
- Saat redup, gradasi warna berkurang. Kembalikan ke 100% untuk pekerjaan warna yang teliti.
- Jangan dijalankan bersama aplikasi peredup atau layar kuning lain, karena mengubah tabel warna Windows yang sama.
- Diuji di Windows 11 dengan ASUS VG279QR dan satu monitor Full HD. HDR belum diuji.

## Bangun sendiri

Temaram ditulis dengan Rust, Win32, dan Direct2D. Jalankan `cargo build --release --target-dir target/rilis`, lalu `ISCC.exe installer/temaram.iss` dengan Inno Setup 6.

## Lisensi

[MIT](LICENSE). Dibuat oleh Okai Wahyudi. Laporan masalah dan ide boleh ditulis di [Issues](https://github.com/okaiwahyudi/temaram/issues).
