<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="res/brand/nusadesk-logo-dark.svg">
    <img src="res/brand/nusadesk-logo-light.svg" alt="NusaDesk" width="320">
  </picture><br>
  <b>Remote desktop yang cepat, aman, dan mudah</b><br>
  <a href="https://nusadesk.pakteguh.com">Situs web</a> •
  <a href="https://github.com/pakteguhcom/nusadesk/releases">Unduh</a> •
  <a href="https://nusadesk.pakteguh.com/privacy">Privasi</a> •
  <a href="NUSADESK.md">Dokumentasi teknis</a>
</p>

NusaDesk adalah aplikasi remote desktop untuk **Windows, Linux, dan Android**. Bantu
pelanggan, rekan kerja, atau akses komputer Anda sendiri dari mana saja. Semua koneksi
berjalan melalui server NusaDesk sendiri dan dienkripsi end-to-end antar perangkat.

> [!CAUTION]
> NusaDesk hanya boleh dipakai untuk mengakses perangkat dengan izin pemiliknya.
> Penyalahgunaan, seperti akses tanpa izin atau pelanggaran privasi, dilarang.

## Tampilan

| Terang | Gelap |
| --- | --- |
| ![Beranda (terang)](docs/nusadesk/home-light.png) | ![Beranda (gelap)](docs/nusadesk/home-dark.png) |
| ![Pengaturan (terang)](docs/nusadesk/settings-light.png) | ![Pengaturan (gelap)](docs/nusadesk/settings-dark.png) |

## Fitur

- **Kendali jarak jauh**: lihat dan kendalikan layar komputer atau HP Android.
- **Transfer file** antar perangkat.
- **Lihat kamera** komputer jarak jauh (Windows & Linux), bila diizinkan pemiliknya.
- **Terenkripsi end-to-end**: server hanya meneruskan data, tidak dapat membacanya.
- **Server sendiri**: alamat dan kunci server sudah tertanam di aplikasi, tanpa pengaturan.
- **Tampilan baru** dengan tema terang dan gelap.

## Unduh

Ambil versi terbaru di halaman [Releases](https://github.com/pakteguhcom/nusadesk/releases):

| Platform | File |
| --- | --- |
| Windows | `nusadesk-<versi>-x86_64.msi` atau `.exe` (64-bit), `aarch64` untuk Windows ARM |
| Android | `nusadesk-<versi>-aarch64.apk` (sebagian besar HP), `armv7`, `x86_64`, `universal` |
| Linux | `.deb` (Ubuntu/Debian), `.rpm` (Fedora/openSUSE), `.AppImage`, `.flatpak` |

**Catatan Android:** Google Play Protect dapat memblokir APK yang dipasang di luar Play
Store, karena aplikasi meminta izin Aksesibilitas dan perekaman layar untuk kendali jarak
jauh. Lihat [NUSADESK.md](NUSADESK.md) untuk caranya.

**Catatan Windows:** installer belum memakai sertifikat code-signing, sehingga Windows
SmartScreen dapat menampilkan peringatan. Klik *More info → Run anyway*.

## Cara pakai

1. Pasang NusaDesk di kedua perangkat.
2. Di perangkat yang akan dikendalikan, lihat **ID** dan **kata sandi** di layar utama.
3. Di perangkat pengendali, masukkan ID tersebut, klik **Sambungkan**, lalu masukkan kata
   sandinya.

## Untuk pengembang

| Topik | Lokasi |
| --- | --- |
| Build lokal (Linux), build Windows & Android via GitHub Actions | [NUSADESK.md](NUSADESK.md) |
| Pasang server NusaDesk di VPS | [`deploy/install-nusadesk-server.sh`](deploy/install-nusadesk-server.sh) |
| Mengganti nama, warna, server bawaan | [NUSADESK.md](NUSADESK.md), `src/common.rs` (`BRAND_*`) |
| Situs web & Pernyataan Privasi | [`website/`](website/) |

Struktur kode:

- `src/`, `libs/`: inti aplikasi (Rust): koneksi, codec video, input, transfer file.
- `flutter/`: antarmuka pengguna (Flutter) untuk desktop dan Android.
- `res/`: ikon, installer, dan berkas paket.

## Kontak

- Email: [admin@pakteguh.com](mailto:admin@pakteguh.com)
- WhatsApp: [0852-2644-7000](https://wa.me/6285226447000)

## Lisensi

NusaDesk adalah turunan dari [RustDesk](https://github.com/rustdesk/rustdesk)
(Copyright © Purslane Tech Pte. Ltd.) dan dirilis di bawah lisensi
[GNU AGPL-3.0](LICENCE). Kode sumber lengkap tersedia di repositori ini.
