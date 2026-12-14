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

## Build lokal (Linux x86_64)

```bash
./build-nusadesk-linux.sh          # build
./build-nusadesk-linux.sh --run    # build lalu jalankan
```

Skrip ini memakai library sistem lewat `pkg-config` (fitur `linux-pkg-config`), jadi
tidak memerlukan vcpkg. Hasilnya ada di `flutter/build/linux/x64/release/bundle/`.
Akselerasi hardware (`hwcodec`, butuh ffmpeg dari vcpkg) tidak diaktifkan pada build ini;
build untuk Windows/macOS dan paket rilis tetap memakai workflow GitHub Actions bawaan
(`.github/workflows/flutter-build.yml`).

## Build Windows & Android (GitHub Actions)

Build Windows dan Android dijalankan di GitHub Actions repo ini (gratis untuk repo publik),
memakai pipeline resmi RustDesk (`.github/workflows/flutter-build.yml`) yang sudah
disesuaikan untuk fork:

* langkah *code signing* milik RustDesk dilewati otomatis (`SIGN_BASE_URL` default `-2`);
* build nightly tidak lagi terjadwal harian, hanya dijalankan manual;
* workflow rilis punya izin `contents: write` untuk mengunggah hasil ke **Releases**.

**Cara menjalankan**

* Build uji: tab **Actions → Flutter Nightly Build → Run workflow**. Hasil diunggah ke
  rilis `nightly`.
* Rilis bertag: `git tag v1.0.0 && git push origin v1.0.0`. Hasil diunggah ke rilis
  `v1.0.0`.

Durasi sekitar 1–2 jam. Unduh dari halaman **Releases**:

| Platform | File |
| --- | --- |
| Windows | `nusadesk-<versi>-x86_64.exe` / `.msi` (64-bit), juga `aarch64` (ARM) |
| Android | `nusadesk-<versi>-aarch64.apk` (HP modern), `armv7`, `x86_64`, `universal` |
| Linux | `.deb`, `.rpm`, AppImage, Flatpak |

Build macOS dan iOS (butuh sertifikat Apple) serta Linux riscv64 dan Linux armv7 (32-bit, UI lama Sciter) sudah dihapus dari pipeline. Job `build-rustdesk-web` memang selalu dilewati (dinonaktifkan oleh RustDesk). Bila build APK kena batas unduhan Maven (429), build otomatis diulang hingga 4 kali. File rilis
diterbitkan sebagai `nusadesk-*` (langkah "Name release files NusaDesk" menyalin hasil
build `rustdesk-*`, karena skrip build upstream masih memakai nama biner internal
`rustdesk`). MSI dibangun dengan `--app-name NusaDesk -m NusaDesk`, sehingga installer,
folder `C:\Program Files\NusaDesk`, dan *Apps & features* memakai nama NusaDesk.
Nama paket Linux (`dpkg`/`rpm`) masih `rustdesk`.

**Penandatanganan APK Android (wajib agar bisa dipasang)**

Tanpa kunci, APK diunggah *unsigned* dan tidak bisa dipasang di HP. Buat keystore sekali,
simpan baik-baik (kunci yang sama dipakai untuk setiap update), lalu isi *secrets* repo di
**Settings → Secrets and variables → Actions**:

```bash
keytool -genkeypair -v -keystore nusadesk.jks -alias nusadesk \
  -keyalg RSA -keysize 4096 -validity 10000
base64 -w0 nusadesk.jks   # salin hasilnya ke ANDROID_SIGNING_KEY
```

| Secret | Isi |
| --- | --- |
| `ANDROID_SIGNING_KEY` | keystore dalam base64 |
| `ANDROID_ALIAS` | `nusadesk` |
| `ANDROID_KEY_STORE_PASSWORD` | kata sandi keystore |
| `ANDROID_KEY_PASSWORD` | kata sandi kunci |

**Nama paket Android**: `com.pakteguh.nusadesk` (kelas Kotlin di
`flutter/android/app/src/main/kotlin/com/pakteguh/nusadesk/`; hanya `ffi.FFI` yang tetap,
sesuai aturan JNI di `AGENTS.md`). Karena nama paket berbeda dari RustDesk, NusaDesk bisa
dipasang berdampingan dengan RustDesk, tetapi APK lama (`com.carriez.flutter_hbb`) tidak
ter-update otomatis: copot dulu versi lama.

**Google Play Protect** bisa memblokir APK yang dipasang di luar Play Store karena aplikasi
meminta izin Aksesibilitas dan perekaman layar. Untuk uji coba: Play Store → profil →
Play Protect → ⚙️ → matikan sementara "Pindai aplikasi". Untuk distribusi: terbitkan di
Play Store, atau daftarkan nama paket dan sertifikat di Android Developer Console
(verifikasi developer).

**Windows SmartScreen**: `.exe` tanpa sertifikat code-signing akan memunculkan peringatan
"Windows protected your PC" (klik *More info → Run anyway*). Untuk distribusi ke
pelanggan, beli sertifikat code-signing dan tambahkan langkah tanda tangan.

### Server sendiri

Server NusaDesk (hbbs/hbbr resmi RustDesk) dipasang di VPS dengan satu perintah:

```bash
curl -fsSL https://raw.githubusercontent.com/pakteguhcom/nusadesk/main/deploy/install-nusadesk-server.sh | sudo bash
```

Buka port **TCP 21115–21119** dan **UDP 21116** di firewall penyedia VPS. Alamat dan
public key server sudah ditanam sebagai bawaan di aplikasi lewat `BRAND_ID_SERVER`,
`BRAND_RELAY_SERVER` dan `BRAND_SERVER_KEY` (`src/common.rs`); pengguna masih bisa
menggantinya di **Pengaturan → Jaringan**. Kosongkan ketiganya untuk kembali ke server
publik RustDesk. Jangan pernah membagikan `/var/lib/nusadesk-server/id_ed25519`.

### Situs web & Pernyataan Privasi (Cloudflare Pages)

Situs `nusadesk.pakteguh.com` ada di folder `website/` (HTML statis, tanpa build):
`index.html` (beranda), `privacy.html` (Pernyataan Privasi, terbuka di `/privacy`).
Menu About di aplikasi menautkan ke `https://nusadesk.pakteguh.com` dan
`https://nusadesk.pakteguh.com/privacy` (konstanta `kBrandWebsite` / `kBrandPrivacyUrl` di
`flutter/lib/common.dart`).

Pasang sekali di Cloudflare:
1. Dashboard → **Workers & Pages** → **Create** → tab **Pages** → **Connect to Git** → pilih
   repo `pakteguhcom/nusadesk`.
2. Production branch `main`; Framework preset **None**; Build command **dikosongkan**;
   Build output directory **`website`**. Klik **Save and Deploy**.
3. Settings → Builds → **Build watch paths**: include `website/*` (agar perubahan kode
   aplikasi tidak memicu deploy).
4. Tab **Custom domains** → **Set up a custom domain** → `nusadesk.pakteguh.com`. Karena DNS
   `pakteguh.com` sudah di Cloudflare, record CNAME dibuat otomatis.
