# NusaDesk

NusaDesk adalah *fork* dari [RustDesk](https://github.com/rustdesk/rustdesk) dengan
tampilan desktop yang didesain ulang. Seluruh mesin remote desktop (protokol, capture
layar, input, transfer file, terminal, port forwarding, chat, buku alamat) tetap milik
RustDesk; NusaDesk mengganti identitas visual dan tata letak UI desktop.

> NusaDesk bukan produk resmi RustDesk. Atribusi "Powered by RustDesk" sengaja
> dipertahankan di aplikasi.

## Tampilan

| Terang | Gelap |
| --- | --- |
| ![Beranda terang](docs/nusadesk/home-light.png) | ![Beranda gelap](docs/nusadesk/home-dark.png) |
| ![Pengaturan terang](docs/nusadesk/settings-light.png) | ![Pengaturan gelap](docs/nusadesk/settings-dark.png) |

## Lisensi

RustDesk berlisensi **AGPL-3.0**, dan fork ini mewarisi lisensi yang sama. Jika Anda
mendistribusikan NusaDesk (termasuk sebagai layanan), kode sumber beserta perubahan
Anda harus tersedia untuk pengguna di bawah AGPL-3.0.

## Yang berubah

| Area | Perubahan |
| --- | --- |
| Design system | Palet teal (`#0F766E` / `#14B8A6`), permukaan netral, radius 10–14 px, input dengan border dan fokus berwarna aksen, tombol tanpa elevasi. Terang & gelap. (`flutter/lib/common.dart`, `MyTheme`) |
| Panel kiri (Perangkat Anda) | Panel lebih lebar (272 px), logo wordmark, kartu **ID** (huruf besar + tombol salin) dan kartu **Kata sandi sekali pakai** (salin / perbarui / ubah). |
| Panel koneksi | Kartu "Kontrol Remote Desktop" dengan bayangan halus, input ID ber-ikon, tombol **Hubungkan** utama, tombol cepat **Transfer file**, menu lainnya. |
| Branding | Nama aplikasi `NusaDesk` (`BRAND_APP_NAME` di `src/common.rs`), ikon & logo baru (`res/brand/`, `flutter/assets/`), judul jendela GTK, file `.desktop`. |

Nama aplikasi diterapkan lewat mekanisme *custom client* bawaan RustDesk, sehingga:

* semua teks UI yang menyebut "RustDesk" otomatis menjadi "NusaDesk";
* konfigurasi tersimpan di `~/.config/NusaDesk/` (terpisah dari RustDesk);
* pembaruan otomatis ke rilis RustDesk resmi dimatikan (fork tidak menimpa dirinya
  dengan biner upstream).

### Mengganti nama / warna

* Nama: ubah `BRAND_APP_NAME` di `src/common.rs`.
* Warna: ubah token di awal `class MyTheme` (`flutter/lib/common.dart`).
* Logo: edit SVG di `res/brand/`, lalu render ulang PNG:

  ```bash
  rsvg-convert -w 480 -h 96 res/brand/nusadesk-logo-light.svg -o flutter/assets/logo_light.png
  rsvg-convert -w 480 -h 96 res/brand/nusadesk-logo-dark.svg  -o flutter/assets/logo_dark.png
  ```

## Build (Linux x86_64)

```bash
./build-nusadesk-linux.sh          # build
./build-nusadesk-linux.sh --run    # build lalu jalankan
```

Skrip ini memakai library sistem lewat `pkg-config` (fitur `linux-pkg-config`), jadi
tidak memerlukan vcpkg. Hasilnya ada di `flutter/build/linux/x64/release/bundle/`.
Akselerasi hardware (`hwcodec`, butuh ffmpeg dari vcpkg) tidak diaktifkan pada build ini;
build untuk Windows/macOS dan paket rilis tetap memakai workflow GitHub Actions bawaan
(`.github/workflows/flutter-build.yml`).

### Server sendiri

Agar NusaDesk tidak bergantung pada server publik RustDesk, jalankan
[rustdesk-server](https://github.com/rustdesk/rustdesk-server) (hbbs/hbbr) sendiri lalu
isi **Pengaturan → Jaringan → Server ID/Relay** beserta kuncinya.
