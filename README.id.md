# Multi Account Manager

[English](README.md) | **Bahasa Indonesia**

[![Website](https://img.shields.io/badge/Website-multi--account--manager.najam.web.id-1556e8?style=flat-square)](https://multi-account-manager.najam.web.id)
[![Release](https://img.shields.io/github/v/release/xmrr4t/multi-account-manager?style=flat-square&label=Release)](https://github.com/xmrr4t/multi-account-manager/releases)
[![Platforms](https://img.shields.io/badge/Platforms-macOS%20%7C%20Windows%20%7C%20Android%20%7C%20iOS-2ea44f?style=flat-square)](#unduh--instalasi)
[![License](https://img.shields.io/badge/License-Apache--2.0-blue?style=flat-square)](LICENSE)

> **Situs Web**: [https://multi-account-manager.najam.web.id](https://multi-account-manager.najam.web.id)

[Fitur Utama](#layanan-yang-didukung--fitur-utama) · [Panduan Penggunaan](#panduan-penggunaan-utama) · [Computer Use & MCP](#10-built-in-brain--kontrol-komputer-lokaljarak-jauh) · [Tangkapan Layar](#tangkapan-layar) · [Unduh](#unduh--instalasi) · [Pengembangan](#pengembangan-lokal)

---

Workbench lintas platform (macOS / Windows / Android / iOS) berbasis Tauri 2 untuk isolasi multi-akun, orkestrasi obrolan grup multi-agen, dan kontrol komputer lokal/jarak jauh. Nama aplikasi terpasang: **Multi Account Manager** (mendukung antarmuka **English** & **Bahasa Indonesia**).

## Layanan yang Didukung & Fitur Utama

| Layanan | Status | Keunggulan |
| --- | --- | --- |
| **Muse · Meta** | Aktif | Sesi terisolasi, protokol langsung Noise/Protobuf asli (termasuk pengiriman media), deteksi email otomatis, sinkronisasi kuota & kuota tambahan, kebijakan Auto-Approve khusus Muse, pratinjau Space |
| **Hark** | Aktif | Sesi terisolasi, perpesanan asli & login PKCE lewat browser sistem (tanpa salin cookie), deteksi email, sinkronisasi kuota harian/bulanan |
| **Cue · Manus (`cue.im`)** | Aktif | Streaming RPC asli + Socket.IO, login otomatis Google OAuth, dukungan multi-peran (Cloud Agents resmi + peran lokal kustom terisolasi), sinkronisasi kredit harian/tambahan |
| **Xiaodou · Doubao (Asli)** | Aktif | Protokol streaming asli untuk obrolan langsung & grup; masuk via OTP SMS, pindai QR aplikasi, atau impor Cookie tanpa memuat halaman web |
| **ChatGPT · Dot** | Aktif | Login OAuth PKCE resmi OpenAI (`localhost:1455` callback otomatis), protokol `aeon` asli untuk obrolan langsung/grup, sinkronisasi batas 5 jam/mingguan & kredit secara waktu nyata |
| **Instinct / Grok Bot** | Web Terisolasi | Isolasi kontainer bawaan dan perutean proxy per akun (`app.instinct.com`, `x.com/i/chat`, mendukung impor Cookie) |
| **Built-in Brain / API Eksternal / CLI / Situs Kustom** | Langsung & Grup | Built-in Brain dengan Vision, Computer Use & alat MCP; API kompatibel OpenAI (ambil daftar model otomatis), agen CLI lokal, dan aplikasi web kustom terisolasi (ChatGPT, Claude, Gemini, dll.) |

- **Tata Letak Tiga Kolom Desktop, Pengurutan Kustom & Indikator Kuota Ringkas**:
  - Panel **Navigasi** dan **Daftar Akun** dapat diciutkan secara terpisah, mendukung seret untuk mengubah ukuran, serta urutan daftar penyedia dan grup yang dapat disesuaikan.
  - Bilah progres kuota ringkas beserta hitung mundur reset di setiap baris akun, dilengkapi kartu pratinjau saat kursor diarahkan untuk rincian kuota dan kredit penuh.
  - Aksi cepat di bilah alat: **Pindah Cerdas** (berpindah ke akun dengan sisa kuota terbanyak di platform yang sama), **Urutkan berdasarkan Kuota**, **Segarkan Kuota**, **Dasbor**, **+ Situs Kustom**, dan pengaturan **direktori unduhan bawaan**.
- **Built-in Brain & Kontrol Komputer Lokal / Jarak Jauh**:
  - Konfigurasikan model utama **Built-in Brain** (preset untuk Magpie Local, OpenAI, OpenRouter, Gemini-compatible, DeepSeek, Ollama Local; mendukung Vision dan pengambilan daftar model otomatis). Perangkat seluler menyimpan konfigurasi Brain lokal terpisah tanpa menimpa desktop.
  - Desktop menyediakan **10 alat Computer Use asli** (pohon UI aksesibilitas, tangkapan layar, tetikus, papan ketik, papan klip, peluncur aplikasi, baca/tulis berkas, eksekusi shell, kontrol browser, dan kirim berkas lokal kembali ke obrolan), dapat dipakai oleh **Muse / Hark / Cue maupun Built-in Brain**.
  - Dilengkapi **3 tingkat persetujuan keamanan** (otomatis GUI + konfirmasi Shell/tulis berkas, selalu konfirmasi, atau otomatis dengan daftar blokir aplikasi), batas langkah per eksekusi, dan pintasan berhenti darurat **`Cmd/Ctrl+Shift+Esc`**; mendukung **kontrol komputer jarak jauh terenkripsi ujung-ke-ujung** dari ponsel atau desktop lain melalui Self-Hosted Realtime Sync.
- **Jembatan MCP Dua Arah (Server MCP Lokal + Klien MCP Eksternal)**:
  - **Server MCP Lokal**: Mengekspos alat kontrol desktop Multi Account Manager di `127.0.0.1` via HTTP JSON-RPC 2.0 terautentikasi (`/mcp`), lengkap dengan salin konfigurasi satu klik untuk **Claude Code / Codex**.
  - **Klien MCP Eksternal**: Menghubungkan server MCP eksternal **Stdio** atau **HTTP (JSON / SSE + Bearer Token opsional)** (preset Playwright, Desktop Filesystem, HTTP MCP) dengan penemuan alat satu klik untuk Built-in Brain.
- **Isolasi Kontainer Multi-Akun Tingkat OS**: `WKWebsiteDataStore` UUID terpisah di macOS & iOS (iOS 17+), folder `UserDataFolder` WebView2 terisolasi di Windows, dan `MULTI_PROFILE` WebView terisolasi di Android.
- **Obrolan Ringan Asli & Kanal Protokol Langsung (Semua Platform)**:
  - **Muse**: Kanal GraphQL + WebSocket terenkripsi `Noise_XX_25519_AESGCM_SHA256` + Protobuf dengan cadangan otomatis ke WebView saat dibatasi.
  - **Hark**: Perpesanan asli `/api/conversations/main`, `/api/sync/poll`, dan `/api/messages/send` dengan unduhan lampiran serta PKCE + Loopback OAuth.
  - **Cue (`cue.im`)**: Streaming RPC `UserService` / `SessionService` + Socket.IO dengan **Bilah Peran** (**Sinkronkan Agen** untuk Cloud Agents + **+ Peran** untuk persona lokal terisolasi).
  - **Xiaodou / ChatGPT Dot**: Kanal protokol asli penuh dengan perpesanan ringan dan peralihan ke WebView sesuai kebutuhan.
  - **Mode Obrolan Ringan (Pindah Satu Klik untuk Hark / Muse)**: Aktifkan mode ringan dari ikon ⚡ di baris akun atau di **Pengaturan Akun** untuk menghemat RAM dan berpindah instan di antara puluhan akun; kembali ke **WebView** kapan saja.
- **Ekstensi Pendamping Browser Chrome / Edge (Desktop)**:
  - Ekstensi Chromium bawaan untuk bertanya ke akun Multi Account Manager mana saja langsung dari panel samping Chrome, melampirkan teks/tab/tangkapan layar halaman, atau menjalankan otomasi browser multi-langkah (dengan konfirmasi manual sebelum aksi kata sandi/pembayaran/hapus/kirim serta overlay kendali langsung).
  - **Pengaturan → Integrasi** menyediakan tombol **Siapkan & Buka Folder Ekstensi**, muat ulang otomatis saat aplikasi diperbarui, pemeriksaan `/health` senyap, dan dukungan bahasa **English / Bahasa Indonesia**.
- **Kanal IM Eksternal — WeChat iLink & QQ Bot (Desktop)**:
  - Hubungkan **WeChat (tautan QR)** atau **QQ Bot (`AppID` / `AppSecret`)** untuk mengirim pesan ke akun langsung atau grup Multi Account Manager dari jarak jauh lewat WeChat atau QQ.
  - Mendukung daftar izin pengirim serta mode dorong **Ringkasan Cerdas** atau **Semua Balasan Anggota**.
- **Buku Catatan Global dengan Baca/Tulis AI (Semua Platform)**:
  - **Buku Catatan Markdown Global** yang dapat disinkronkan secara terenkripsi, mendukung buat, sunting, sematkan, tag, pratinjau Markdown, ekspor `.md`, simpan balasan AI satu klik, dan sisipkan catatan ke obrolan.
  - Opsi **Izinkan AI Membaca/Menulis Buku Catatan** memungkinkan agen mencari, membuat, atau menambahkan catatan; penimpaan penuh atau penghapusan memerlukan konfirmasi eksplisit dan mendukung **Urungkan** satu klik.
- **Kolaborasi Grup Multi-Akun & Media Kaya (Semua Platform)**:
  - Gabungkan anggota WebView, protokol asli, dan API/CLI eksternal dalam obrolan grup, lengkap dengan pengikatan peran Cue dan `@anggota(penyedia)`.
  - Empat mode orkestrasi: **Paralel**, **Tinjau**, **Estafet A2A**, dan **Komandan Dispatch** (`1–3` putaran), dengan perutean `@anggota`, `@penyedia`, `@semua`, serta perpindahan sadar kuota.
  - **Pratinjau Media & Berkas**: Seret/tempel/unggah gambar, video, dan berkas (`≤ 20MB`); pratinjau langsung untuk gambar, video, audio, dokumen kode, dan **PDF multi-halaman**, dengan simpan satu klik ke Unduhan.
- **Sinkronisasi Terenkripsi Multi-Perangkat Zero-Knowledge (4 Platform)**:
  - Pilih akun tertentu untuk disinkronkan/diekspor dan atur opsi **Sertakan pengaturan proxy & pool proxy**; menyinkronkan akun, cookie login, grup, **pool proxy**, dan catatan **Buku Catatan Global**.
  - **Sinkronisasi Langsung QR LAN**: Deteksi IP LAN fisik otomatis dengan enkripsi `AES-256-GCM` (kedaluwarsa otomatis setelah 3 menit atau 3 penarikan).
  - **Relay Terenkripsi Cloudflare Opsional**: Deploy sendiri [`relay-worker/`](relay-worker) di Cloudflare Workers; kunci 256-bit sekali pakai tetap berada di `#fragment` QR/URI.
  - **Self-Hosted Realtime Sync & WebDAV**: Deploy backend sinkronisasi zero-knowledge Anda sendiri lewat **Docker** ([`sync-server/`](sync-server)) atau **Cloudflare Workers** ([`sync-server-cf/`](sync-server-cf)) untuk sinkronisasi WebSocket waktu nyata, plus dukungan **WebDAV** dan kode QR ikat cepat `mam-cloud-cfg://`.
  - **Berkas Cadangan Terenkripsi `.mam`**: Ekspor/impor penggabungan inkremental tanpa menghapus data lama.
- **Kontrol Keep-Alive, Polling Kuota & Pool Proxy Dinamis Lintas Platform (dengan sing-box Tertanam)**:
  - Atur **Maks WebView aktif (`2–24`)**, **Batas waktu reklamasi latar belakang**, **Interval polling kuota (`0–120` menit)**, dan **Jaga hanya akun aktif per proxy**.
  - Proxy per akun `HTTP / HTTPS / SOCKS5` dan **Pool Proxy Router di semua 4 platform** (mesin **sing-box** asli tertanam di Desktop, iOS, dan Android: langganan Clash/Base64, `vmess/vless/ss/trojan/hysteria2/tuic/anytls`, filter wilayah, uji latensi nyata, **perutean IPv6**, **Lewati TUN sistem**, **Mode rotasi dinamis** `{account}` / `{session}` + **Putar IP** satu klik, serta `{rand}` per koneksi), plus **Pre-Proxy Global (`Frontline → Exit IP`)**.
- **Antarmuka Dwibahasa, Skala Font, Notifikasi & Pintasan**:
  - Peralihan instan **English / Bahasa Indonesia**, **Zoom UI & Font (`70%–150%`)** tersinkron dengan WebView, notifikasi sistem + 4 suara bawaan atau audio kustom (`≤ 2MB`), pintasan `⌘1~9` / `Ctrl+1~9`, minimalkan ke baki sistem, dan pembaruan dalam aplikasi terverifikasi `SHA-256`.

---

## Panduan Penggunaan Utama

### 1. Pengaturan Aplikasi (Desktop / Seluler)

Buka **Pengaturan** dari pojok kiri bawah di desktop (tab: **Umum / Tampilan / AI & Sinkronisasi / Notifikasi / Integrasi / Jaringan & Diagnostik**) atau **Saya → Pengaturan** di seluler:

| Pengaturan | Bawaan / Opsi | Keterangan |
| --- | --- | --- |
| **Bahasa** | `English` / `Bahasa Indonesia` | Mengubah seluruh antarmuka secara langsung. |
| **Zoom Font & UI** | `70%–150%` (`80/90/100/110/125%`) | Pratinjau langsung pada UI dan WebView tertanam (`Cmd/Ctrl + +/-/0`, atau `Ctrl + Gulir` di dalam WebView). |
| **Direktori unduhan** (Desktop) | Unduhan Sistem | Pilih folder lokal kustom untuk lampiran obrolan dan unduhan WebView, dengan reset satu klik. |
| **Built-in Brain / Computer Use / MCP** | Tombol Brain di bilah samping | Atur model Brain utama (dengan Vision), kebijakan kontrol komputer lokal/jarak jauh, Server MCP Lokal, dan klien MCP eksternal. |
| **Minimalkan ke baki saat ditutup** (Desktop) | Aktif | Menjaga ikon baki serta kanal protokol/IM tetap berjalan di latar belakang saat jendela ditutup. |
| **Persetujuan izin otomatis** | Tab Semua / Khusus Muse | Menyetujui panggilan alat baca/tulis yang aman secara otomatis sambil memblokir aksi berisiko (hapus/keluar/pembayaran/ubah sandi), dilengkapi strategi dan jeda khusus Muse. |
| **Aktifkan akselerasi protokol langsung** | Aktif | Menggunakan kanal asli untuk Hark / Muse / Cue / Xiaodou (Dot selalu menggunakan protokol asli), dengan cadangan otomatis ke WebView. |
| **Izinkan AI membaca/menulis Buku Catatan** | Aktif | Mengizinkan agen membaca, membuat, dan menambah catatan; penimpaan penuh/penghapusan memerlukan konfirmasi dan dapat diurungkan. |
| **Jaga hanya akun aktif per proxy** (Desktop) | Nonaktif | Melepas WebView latar belakang sebelumnya pada penyedia yang sama saat berpindah akun jika berbagi IP. |
| **Maks WebView aktif / Reklamasi diam** (Desktop) | `10` (`2–24`) / `30 mnt` | Membatasi jumlah WebView latar belakang dan melepas tab diam setelah batas waktu (`0` menonaktifkan). |
| **Peralihan massal Muse / Hark** (Desktop) | Aksi cepat | Ubah semua akun Muse / Hark ke mode **Ringan** atau kembali ke **WebView** dalam satu klik. |
| **Notifikasi & Suara** | Aktif + `Crystal` (`85%`) | Pemberitahuan balasan AI dengan 4 suara bawaan atau audio kustom `MP3/WAV/M4A/OGG` (`≤ 2MB`). |
| **Interval keep-alive / kuota** (Desktop) | `15 mnt` (`0–120`) | Mengatur frekuensi penyegaran/polling kuota latar belakang (`0` = manual saja). |
| **Pendamping Chrome & Kanal IM** (Desktop) | Tab Integrasi | Atur port/token jembatan, buka folder ekstensi, dan konfigurasi WeChat iLink / QQ Bot. |
| **Pintasan global** (Desktop) | `CommandOrControl+Shift+M` | Tampilkan/sembunyikan jendela utama dari aplikasi mana saja. |

<p align="center">
  <img src="docs/screenshots/desktop-v05-settings-general.png" alt="Pengaturan Desktop: Bahasa, Zoom, Keep-Alive & Protokol Langsung" width="49%" />
  <img src="docs/screenshots/desktop-v05-settings-notify.png" alt="Pengaturan Desktop: Notifikasi, Suara, Polling & Pintasan" width="49%" />
</p>

### 2. Pengaturan Asli ChatGPT Dot & Xiaodou

1. **ChatGPT · Dot**: Klik `+ Tambah` di sebelah `ChatGPT · Dot` dan pilih **Login OAuth Resmi** untuk otorisasi lewat browser sistem (callback `localhost:1455`). Batas 5 jam/mingguan dan kredit tersinkron otomatis.
2. **Xiaodou**: Klik `+ Tambah` dan masuk lewat **verifikasi SMS**, **pindai QR aplikasi**, atau **impor Cookie**.

### 3. Multi-Peran Cue & Pengikatan Grup

1. Buka obrolan Cue mana pun untuk melihat **Bilah Peran**: **Sinkronkan Agen** mengambil Cloud Agents resmi; **+ Peran** membuat persona lokal kustom dengan riwayat terpisah.
2. Saat mengatur obrolan grup, ikatkan Cloud Agent atau persona kustom tertentu ke anggota Cue.

<p align="center">
  <img src="docs/screenshots/desktop-v05-cue-roles.png" alt="Bilah Multi-Peran Cue" width="84%" />
</p>

### 4. Obrolan Grup Multi-Akun & Media Kaya

1. Klik **Obrolan Grup Multi-AI +** di bilah samping (atau **Kontak → Grup Saya +** di seluler) lalu pilih anggota WebView, protokol asli, atau **API/CLI**.
2. Atur **Konteks Bersama & Skills**, prompt anggota, **Komandan**, **Saring Kesimpulan**, atau **Topik Baru** di bilah atas.
3. Pilih **Paralel**, **Tinjau**, **Estafet A2A**, atau **Komandan Dispatch (1–3 putaran)** di bawah kotak input. Seret/tempel gambar, video, atau berkas (`≤ 3` berkas, `≤ 20MB` masing-masing).

### 5. Pool Proxy, Langganan & Pre-Proxy Berantai

1. **Pool Proxy Router (Desktop / iOS / Android dengan sing-box tertanam)**: Buka **Pool Proxy** di bilah samping → **+ Pool Baru**. Tambahkan URL langganan Clash/Base64 atau tautan node (`vmess/vless/ss/trojan/hysteria2/tuic/anytls`) atau aturan manual `HTTP / HTTPS / SOCKS5`:

   ```text
   http://{account}:TOKEN@127.0.0.1:2260
   socks5://user-session-{session}:pass@us.example.com:1000
   socks5://user-session-{rand}:pass@us.example.com:1000
   http://127.0.0.1:17891-17895
   ```

   - Aktifkan **Mode rotasi dinamis** untuk gateway residensial berputar, gunakan `{session}` untuk IP tetap per akun (dengan tombol **Putar IP**), atau `{rand}` untuk rotasi per koneksi.
   - Centang **Lewati TUN sistem** untuk menghindari konflik dengan Clash/Shadowrocket.
2. **Pre-Proxy Global Berantai (`Frontline → Exit IP`)**: Pilih pool transit atau proxy manual di bagian atas Pool Proxy, lalu aktifkan **Via Pre-Proxy Global** pada akun target.
3. **Dukungan Proxy Seluler**: iOS dan Android sama-sama menanamkan mesin **sing-box** asli untuk pool langganan maupun proxy per akun.

<p align="center">
  <img src="docs/screenshots/desktop-v05-proxy-pool.png" alt="Pool Proxy Router & Pre-Proxy Global" width="84%" />
</p>

### 6. Login Impor Cookie (Tunggal & Massal)

Untuk Muse/Meta atau layanan yang membatasi OAuth tertanam, klik **+ Tambah** dan pilih **Impor Cookie** tunggal atau **Impor Cookie Massal** untuk mengimpor berkas Netscape `cookies.txt` atau JSON (termasuk deteksi email otomatis dari nama berkas).

### 7. Sinkronisasi Terenkripsi Multi-Perangkat (Desktop ↔ iOS / Android)

1. Pilih **Sinkronisasi QR LAN** (bawaan, `AES-256-GCM`), **Relay Zero-Knowledge Cloudflare** (deploy sendiri [`relay-worker/`](relay-worker)), **Sinkronisasi Otomatis Cloud** (**Self-Hosted Realtime Sync** via [`sync-server/`](sync-server) atau Cloudflare Workers [`sync-server-cf/`](sync-server-cf), plus **WebDAV** dan QR `mam-cloud-cfg://`), atau **Berkas Cadangan Terenkripsi `.mam`**.
2. Opsional: aktifkan **Sertakan pengaturan proxy & pool proxy**; menyinkronkan akun, cookie, grup, pool proxy, dan catatan secara inkremental.

### 8. Ekstensi Pendamping Browser Chrome / Edge (Desktop)

1. Buka **Pengaturan → Integrasi**, klik **Terapkan & Aktifkan** untuk menjalankan jembatan `127.0.0.1` dan membuat token pasangan.
2. Klik **Siapkan & Buka Folder Ekstensi** untuk membuka folder `browser-extension` (atau ekstrak `multi-account-manager-browser-extension.zip` dari Releases).
3. Buka `chrome://extensions` di Chrome atau Edge, aktifkan **Mode pengembang**, lalu seret folder `browser-extension` ke halaman tersebut (atau klik **Muat yang belum dibuka kemasannya**).
4. Buka panel samping ekstensi, masukkan **Port** dan **Token Pasangan**, lalu mulai gunakan akun Multi Account Manager Anda langsung dari browser.

### 9. Kanal IM Eksternal & Buku Catatan Global

1. **Kanal IM Eksternal (Pengaturan Desktop → Integrasi)**: Tambahkan **WeChat iLink** atau **QQ Bot** (`AppID` + `AppSecret`), pilih akun atau grup target, atur daftar izin pengirim, dan balas dari jarak jauh.
2. **Buku Catatan Global (Bilah Samping → Catatan)**: Kelola catatan Markdown, sematkan/beri tag, ekspor `.md`, atau klik **Simpan ke buku catatan** pada pesan mana saja.

### 10. Built-in Brain & Kontrol Komputer Lokal/Jarak Jauh

1. **Built-in Brain (Bilah Samping → Brain / Seluler Saya → Brain Lokal)**:
   - Konfigurasikan model utama yang kompatibel dengan OpenAI (preset: **Magpie Local / OpenAI / OpenRouter / Gemini-compatible / DeepSeek / Ollama Local**) dan aktifkan **Vision** untuk memahami layar.
   - Perangkat seluler menjaga konfigurasi Brain lokal sendiri; ketuk **`💻` Agen Desktop** yang sedang online di daftar obrolan seluler untuk mengendalikan komputer dari jarak jauh.
2. **Kontrol Komputer Lokal (Brain → Kontrol Komputer)**:
   - Setelah **Izinkan asisten AI mengendalikan komputer ini** diaktifkan, **Muse / Hark / Cue serta Built-in Brain** dapat memanggil 10 alat desktop (`desktop_ui_tree`, `desktop_screenshot`, `desktop_mouse`, `desktop_keyboard`, `desktop_clipboard`, `desktop_open`, `desktop_file`, `desktop_shell`, `desktop_browser`, `desktop_send_file`).
   - Pilih salah satu dari 3 mode persetujuan, atur daftar blokir aplikasi & batas langkah, dan hentikan kapan saja dengan **`Cmd/Ctrl+Shift+Esc`**.
3. **Kontrol Komputer Jarak Jauh Terenkripsi**:
   - Masuk ke **Self-Hosted Realtime Sync** di desktop dan aktifkan **Izinkan perangkat tersinkron mengendalikan komputer ini dari jarak jauh** (nonaktif secara bawaan) untuk mengirim tugas dan menyetujui langkah berisiko dari ponsel melalui enkripsi ujung-ke-ujung.

### 11. Jembatan MCP Dua Arah (Server MCP Lokal & Alat MCP Eksternal)

Kelola kedua arah di Desktop **Brain → Alat MCP**:

1. **Server MCP Lokal (Untuk Claude Code / Codex)**:
   - Aktifkan endpoint MCP HTTP JSON-RPC 2.0 di `127.0.0.1` (`/mcp`, protokol `2024-11-05`) dengan port kustom dan autentikasi Bearer Token, lalu klik **Salin Konfigurasi Claude / Codex**.
2. **Klien MCP Eksternal (Untuk Built-in Brain)**:
   - Hubungkan server MCP **Stdio** atau **HTTP (JSON / SSE + Bearer Token opsional)** (preset **Playwright Browser**, **Desktop Filesystem**, dan **HTTP MCP**), uji & temukan alat dalam satu klik.

---

## Tangkapan Layar

<p align="center">
  <img src="docs/screenshots/desktop-v05-overview.png" alt="Ruang Kerja Utama Desktop" width="90%" />
</p>

<p align="center">
  <img src="docs/screenshots/desktop-group-chat.png" alt="Obrolan Grup Multi-Agen" width="49%" />
  <img src="docs/screenshots/desktop-cookie-import.png" alt="Impor Cookie" width="49%" />
</p>

<p align="center">
  <img src="docs/screenshots/android-muse-accounts.png" alt="Akun Muse Android" width="210" />
  <img src="docs/screenshots/android-hark-accounts.png" alt="Akun Hark Android" width="210" />
  <img src="docs/screenshots/android-muse-chat.png" alt="Obrolan Terisolasi Android" width="210" />
  <img src="docs/screenshots/android-update-modal.png" alt="Pembaruan Dalam Aplikasi Android" width="210" />
</p>

---

## Unduh & Instalasi

Unduh installer dari [GitHub Releases](https://github.com/xmrr4t/multi-account-manager/releases):

| Platform | Berkas | Persyaratan |
| --- | --- | --- |
| macOS | `multi-account-manager-macos-universal.dmg` | Apple Silicon & Intel (macOS 14.0+) |
| Windows | `multi-account-manager-windows-x64-setup.exe` | x64 (Windows 10 / 11) |
| Android | `multi-account-manager-android-universal-release.apk` | Universal ABI (Android 7.0+) |
| iOS | `multi-account-manager-ios-unsigned.ipa` | IPA arm64 tanpa tanda tangan (iOS 17.0+, tanda tangani mandiri) |
| Ekstensi Pendamping Chrome / Edge | `multi-account-manager-browser-extension.zip` | Muat unpacked di Mode Pengembang |

> `multi-account-manager-macos-universal.app.tar.gz` khusus untuk pembaruan otomatis di dalam aplikasi macOS. Untuk pemasangan pertama kali, gunakan `.dmg`.

- **macOS**: Seret `Multi Account Manager.app` ke `/Applications` sebelum membuka. Jika macOS menolak karena belum dinotariskan Apple, jalankan `xattr -rd com.apple.quarantine "/Applications/Multi Account Manager.app"` (atau izinkan lewat **System Settings → Privacy & Security**).
- **Windows**: Klik **More info → Run anyway** jika muncul peringatan SmartScreen. Memerlukan Microsoft Edge WebView2 Runtime (sudah tersedia di Windows 11).
- **Android**: Izinkan **Pasang aplikasi tidak dikenal** saat diminta; memanfaatkan Android System WebView `MULTI_PROFILE`.
- **iOS**: Tanda tangani mandiri dengan Sideloadly / SideStore / AltStore dan percayai profil pengembang di **Settings → General → VPN & Device Management**.

---

## Pengembangan Lokal

Persyaratan: Node.js 22+, Rust 1.85+, Go 1.25+ (untuk sing-box tertanam seluler), Android SDK + NDK 26+ untuk Android, macOS + Xcode untuk iOS.

```bash
npm ci
npm run tauri -- dev
npm run tauri -- build
bash scripts/build-ios-ipa.sh
cd relay-worker && npx wrangler deploy
cd sync-server && docker compose up -d
cd sync-server-cf && npx wrangler deploy
```

---

## Kredit & Lisensi

- [qybaihe/botark](https://github.com/qybaihe/botark): Referensi pola workbench protokol langsung asli (Muse Noise+Protobuf, Hark, dan media kaya).
- [Resinat/Resin](https://github.com/Resinat/Resin): Referensi desain perutean pool proxy sticky-session `{account}` dan failover.
- Berlisensi sumber terbuka di bawah [Apache-2.0](LICENSE).
