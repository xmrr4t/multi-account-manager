(() => {
  const CLASH_SCRIPT = `function main(config) {
  const count = 5;          // Number of proxies (customizable)
  const startPort = 17891;  // Starting port number (customizable)
  const allNames = (config.proxies || []).map(p => p.name);

  const accGroups = [];
  const accListeners = [];
  for (let i = 1; i <= count; i++) {
    const name = \`Account-\${i}-Exit\`;
    accGroups.push({ name, type: "select", proxies: [...allNames] });
    accListeners.push({
      name: \`acc\${i}\`,
      type: "http",
      port: startPort + i - 1,
      listen: "127.0.0.1",
      proxy: name,
    });
  }

  config["proxy-groups"] = [...accGroups, ...(config["proxy-groups"] || [])];
  config.listeners = [...(config.listeners || []), ...accListeners];
  return config;
}`;

  const RESIN_TEMPLATES = `http://{account}:TOKEN@127.0.0.1:2260
socks5://user-session-{session}:pass@us.example.com:1000
socks5://user-session-{rand}:pass@us.example.com:1000
http://127.0.0.1:17891-17895`;

  const DOCKER_SYNC_CMD = `docker run -d --name multi-account-manager-sync \\
  -p 8787:8787 -v multi_account_manager_sync:/data \\
  ghcr.io/xmrr4t/multi-account-manager-sync:latest`;

  const MCP_EXAMPLE = `Local MCP Server Endpoint:
http://127.0.0.1:<PORT>/mcp
Authorization: Bearer <TOKEN>

External Stdio MCP Preset (Playwright):
npx -y @playwright/mcp@latest`;

  const MAC_XATTR_CMD = `xattr -rd com.apple.quarantine "/Applications/Multi Account Manager.app"`;

  const CHAPTERS = [
    {
      id: "accounts",
      num: "01",
      en: {
        shortTitle: "Accounts & Login",
        title: "Chapter 1 · Account Isolation, Login & Preferences",
        subtitle: "First-run setup, OS-native containers, ChatGPT Dot / Xiaodou protocols, Cookie import & settings",
        overview:
          "Multi Account Manager assigns every account its own OS-native storage container (UUID WKWebsiteDataStore on macOS/iOS, isolated WebView2 folders on Windows, MULTI_PROFILE on Android) so cookies and sessions never collide.",
        tags: ["Muse · Meta", "Hark", "Cue · Manus", "Xiaodou", "ChatGPT · Dot", "Instinct", "Grok Bot", "Custom Sites"],
        sections: [
          {
            id: "accounts-overview",
            num: "1.1",
            title: "Installation, Isolated Accounts & Live Quota Dashboard",
            subtitle: "Three-pane workspace, custom provider ordering, and protocol ↔ WebView switching",
            summary: "Launch Multi Account Manager to access the three-pane workspace: provider sidebar, isolated account/group list with live quotas, and the active conversation or web view.",
            bullets: [
              ["macOS First-Run Note: ", "Drag Multi Account Manager.app into /Applications before opening. If Gatekeeper flags the unnotarized build, run the xattr command below."],
              ["Add Isolated Accounts: ", "Select any provider (Muse, Hark, Cue, Instinct, Grok Bot, etc.) and click + Add to launch a clean login container."],
              ["Lightweight Chat ↔ WebView: ", "Protocol accounts default to fast lightweight messaging; switch to the embedded WebView anytime you need full web UI."],
              ["Quota Failover & Sorting: ", "View live remaining quotas per row with automatic failover on exhaustion, and reorder providers freely."],
            ],
            code: { label: "Clear macOS Gatekeeper quarantine", text: MAC_XATTR_CMD },
            images: [
              { src: "./assets/desktop-v05-overview.png", caption: "Fig 1-1: Desktop three-pane workspace with live quotas" },
            ],
            callout: "Tip: Add any custom AI website via + Custom Site at the bottom of the sidebar.",
          },
          {
            id: "accounts-native",
            num: "1.2",
            title: "ChatGPT · Dot & Xiaodou Native Protocol Onboarding",
            subtitle: "OAuth loopback sign-in, SMS / QR login, and live multi-window quota sync",
            summary: "Connect ChatGPT · Dot and Xiaodou natively without loading heavy web UIs.",
            bullets: [
              ["ChatGPT · Dot OAuth: ", "Click + Add → Official OAuth Login to sign in via your system browser with automatic localhost:1455 callback."],
              ["Dot Quota Breakdown: ", "Hover any Dot account row to inspect 5-hour limits, weekly caps, and Credits balance."],
              ["Xiaodou (Doubao Native): ", "Sign in via phone SMS verification, Douyin/Doubao/Xiaodou QR scan, or Cookie paste."],
            ],
          },
          {
            id: "accounts-cookie",
            num: "1.3",
            title: "Cookie Import Login (Bypass Google OAuth Blocks)",
            subtitle: "Single-domain vs dual-domain cookies and Chrome export workflow",
            summary: "When Google OAuth blocks embedded browsers, export cookies from Chrome and paste them directly.",
            bullets: [
              ["Single vs Dual Domain (Muse · Meta): ", "muse.ai alone works for chat & quotas; adding meta.com automatically syncs your real Meta email and keeps Account Center signed in."],
              ["Recommended Exporter: ", "Install Get cookies.txt LOCALLY in Chrome and export Netscape cookies.txt or JSON."],
              ["Automatic Filtering: ", "Paste inside + Add → Import Cookies or edit an existing account. Only allowed domains for that provider are imported."],
            ],
            images: [
              { src: "./assets/guide/desktop-cookie-import.png", caption: "Fig 1-2: Direct Netscape/JSON cookie import during account creation" },
            ],
          },
          {
            id: "accounts-settings",
            num: "1.4",
            title: "General Settings, Notifications & Download Directory",
            subtitle: "UI zoom, tray mode, auto-approval, keep-alive intervals & custom download path",
            summary: "Open Settings in the bottom-left corner to customize workspace behavior and alerts.",
            bullets: [
              ["General & Downloads: ", "Configure language, scaling, tray minimization, Muse auto-approve, protocol acceleration, and custom download folder."],
              ["Alerts & Keep-Alive: ", "Set completion sounds, desktop notifications, refresh intervals, and global window shortcuts."],
            ],
            images: [
              { src: "./assets/guide/desktop-v05-settings-general.png", caption: "Fig 1-3: General settings" },
              { src: "./assets/guide/desktop-v05-settings-notify.png", caption: "Fig 1-4: Notification & keep-alive settings" },
            ],
          },
        ],
      },
      id: {
        shortTitle: "Akun & Login",
        title: "Bab 1 · Isolasi Multi-Akun, Protokol & Pengaturan Umum",
        subtitle: "Alur lengkap dari instalasi awal, wadah native, protokol ChatGPT Dot / Xiaodou, impor Cookie hingga pengaturan",
        overview:
          "Multi Account Manager menyediakan wadah penyimpanan tingkat sistem operasi terpisah untuk setiap akun (WKWebsiteDataStore dengan UUID unik di macOS/iOS, direktori WebView2 terisolasi di Windows, dan MULTI_PROFILE di Android). Anda dapat masuk ke banyak akun pada platform yang sama tanpa saling bercampur Cookie, LocalStorage, maupun sesi login.",
        tags: ["Muse · Meta", "Hark", "Cue · Manus", "Xiaodou · Doubao", "ChatGPT · Dot", "Instinct", "Grok Bot", "Situs Kustom"],
        sections: [
          {
            id: "accounts-overview",
            num: "1.1",
            title: "Instalasi Awal, Pembuatan Akun Terisolasi & Dasbor Kuota",
            subtitle: "Menguasai tata letak tiga panel, urutan platform kustom, serta peralihan protokol langsung ↔ WebView",
            summary: "Buka Multi Account Manager untuk melihat ruang kerja tiga panel: bilah kiri untuk platform layanan dan navigasi, panel tengah untuk daftar akun terisolasi dan obrolan grup, serta panel kanan untuk percakapan atau WebView.",
            bullets: [
              ["Catatan Instalasi Pertama (macOS): ", "Setelah membuka DMG, pastikan menyeret \"Multi Account Manager.app\" ke folder /Applications terlebih dahulu. Jika muncul peringatan aplikasi rusak atau pengembang tidak terverifikasi, jalankan perintah Terminal di bawah untuk menghapus atribut karantina."],
              ["Membuat Akun Terisolasi: ", "Pilih layanan di bilah kiri (seperti Muse · Meta, Hark, Cue · Manus, Instinct, Grok Bot, dll.), lalu klik \"+ Tambah\" di kanan atas untuk membuka jendela login dalam wadah bersih."],
              ["Obrolan Protokol Ringan ↔ WebView: ", "Akun berbasis protokol secara bawaan memakai antarmuka obrolan ringan yang cepat dan hemat sumber daya; kapan pun perlu membuka pengaturan web penuh atau verifikasi ulang, beralihlah ke WebView tertanam dengan satu klik."],
              ["Failover Kuota & Urutan Kustom: ", "Setiap baris akun menampilkan sisa kuota dan status secara ringkas, otomatis beralih ke akun berkuota tertinggi berikutnya saat habis/dibatasi, dan urutan platform di bilah kiri dapat diatur bebas."],
            ],
            code: {
              label: "Perintah macOS untuk menghapus atribut karantina Gatekeeper",
              text: MAC_XATTR_CMD,
            },
            images: [
              { src: "./assets/desktop-v05-overview.png", caption: "Gbr 1-1: Ruang kerja tiga panel desktop — daftar akun terisolasi, baris kuota real-time, dan area obrolan" },
            ],
            callout: "Tips: Klik \"+ Situs Kustom\" di bagian bawah bilah kiri untuk memasukkan situs AI apa pun ke wadah isolasi native OS, termasuk ekstraksi kuota dan keikutsertaan di grup multi-AI.",
          },
          {
            id: "accounts-native",
            num: "1.2",
            title: "Akses Protokol Native ChatGPT · Dot & Xiaodou (Doubao)",
            subtitle: "Login OAuth loopback, verifikasi SMS / pindai QR, serta sinkronisasi detail kuota lengkap",
            summary: "Selain wadah web standar, Multi Account Manager menyediakan koneksi protokol native berstabilitas tinggi untuk ChatGPT · Dot dan Xiaodou.",
            bullets: [
              ["Login OAuth Resmi ChatGPT · Dot: ", "Klik \"+ Tambah\" pada ChatGPT · Dot lalu pilih \"Login OAuth Resmi\". Aplikasi akan membuka browser bawaan sistem untuk otorisasi OpenAI dan otomatis kembali ke localhost:1455 melalui kanal native."],
              ["Detail Kuota Lengkap Dot: ", "Setelah terhubung, daftar akun otomatis menyinkronkan batas 5 jam, batas mingguan, dan saldo Credits; arahkan kursor ke baris akun untuk melihat rincian lengkapnya."],
              ["Xiaodou (Kanal Native Doubao): ", "Klik \"+ Tambah\" untuk memilih satu dari tiga cara: kode verifikasi SMS nomor telepon, pindai QR aplikasi Douyin/Doubao/Xiaodou, atau tempel Cookie — sepenuhnya protokol langsung tanpa memuat halaman web."],
            ],
          },
          {
            id: "accounts-cookie",
            num: "1.3",
            title: "Login Impor Cookie (Mengatasi Pembatasan Google OAuth)",
            subtitle: "Perbedaan Cookie domain tunggal vs domain ganda dan langkah ekspor dari Chrome",
            summary: "Jika suatu platform (misalnya Muse · Meta) memblokir login Google di dalam browser tertanam, ekspor Cookie dari browser harian Anda lalu tempel langsung ke Multi Account Manager.",
            bullets: [
              ["Domain Tunggal vs Ganda (Contoh Muse · Meta): ", "Mengimpor Cookie muse.ai saja sudah cukup untuk obrolan, Space, dan sinkronisasi kuota, tetapi email tidak terbaca otomatis tanpa kredensial .meta.com (Anda bisa mengganti nama manual). Mengimpor muse.ai + meta.com sekaligus (disarankan) otomatis menyinkronkan email asli dan menjaga Pusat Akun tetap masuk."],
              ["Ekstensi Ekspor yang Disarankan: ", "Pasang ekstensi Chrome \"Get cookies.txt LOCALLY\" lalu ekspor sebagai Netscape cookies.txt atau array JSON."],
              ["Filter Domain Otomatis: ", "Tempel saat klik \"+ Tambah\" pada bagian \"Impor Cookie (Opsional)\", atau perbarui lewat pengaturan akun yang ada. Sistem otomatis menyaring dan hanya menulis domain yang diizinkan oleh layanan terkait."],
            ],
            images: [
              { src: "./assets/guide/desktop-cookie-import.png", caption: "Gbr 1-2: Dialog tambah akun — tempel Netscape cookies.txt atau JSON Cookie untuk langsung masuk" },
            ],
          },
          {
            id: "accounts-settings",
            num: "1.4",
            title: "Pengaturan Umum, Persetujuan Otomatis, Notifikasi & Folder Unduhan",
            subtitle: "Skala font, baki sistem, interval keep-alive, suara notifikasi, dan direktori simpan kustom",
            summary: "Klik ikon roda gigi di pojok kiri bawah untuk membuka Pengaturan dan sesuaikan perilaku ruang kerja serta strategi notifikasi.",
            bullets: [
              ["Pengaturan Umum & Unduhan: ", "Atur bahasa antarmuka, ukuran huruf & skala tampilan, minimalkan ke baki sistem saat ditutup, persetujuan otomatis Muse, percepatan protokol langsung, serta \"Direktori Unduhan Kustom\" untuk menyimpan dokumen dan media buatan AI."],
              ["Notifikasi & Keep-Alive Latar Belakang: ", "Sesuaikan suara penyelesaian tugas dan notifikasi sistem, atur interval keep-alive dan penyegaran kuota otomatis, serta pintasan keyboard global untuk memanggil jendela utama."],
            ],
            images: [
              { src: "./assets/guide/desktop-v05-settings-general.png", caption: "Gbr 1-3: Pengaturan umum — bahasa, skala UI, baki sistem, persetujuan otomatis, dan direktori unduhan" },
              { src: "./assets/guide/desktop-v05-settings-notify.png", caption: "Gbr 1-4: Notifikasi & keep-alive — suara pengingat, notifikasi sistem, interval penyegaran, dan pintasan" },
            ],
          },
        ],
      },
    },

    {
      id: "group",
      num: "02",
      en: {
        shortTitle: "Groups & Roles",
        title: "Chapter 2 · Multi-AI Group Chat & Cue Multi-Roles",
        subtitle: "Combine web accounts, direct protocols, Built-in Brain & external API/CLI agents in one room",
        overview:
          "Orchestrate multiple AI platforms together with 4 collaboration modes, shared context & Skills, inline multi-page PDF previews, and per-member Cue role binding.",
        tags: ["Parallel", "Review Pipeline", "A2A Relay", "Commander 1–3 Rounds", "@channel Failover", "Inline PDF", "Cue Roles"],
        sections: [
          {
            id: "group-modes",
            num: "2.1",
            title: "Create Group Chats & 4 Orchestration Modes",
            subtitle: "Parallel, Review Pipeline, A2A Relay, Commander Delegation & smart @mentions",
            summary: "Create a group via + beside Group Chats in the sidebar (or Contacts → My Groups on mobile) and reorder groups anytime.",
            bullets: [
              ["Parallel: ", "Query multiple models simultaneously to compare perspectives."],
              ["Review Pipeline: ", "Run agents sequentially so each member reviews and improves the previous response."],
              ["A2A Relay: ", "Hand off structured context across agents in multi-stage workflows."],
              ["Commander Delegation (1–3 Rounds): ", "Designate a Commander to break down work, delegate subtasks, and synthesize final results."],
              ["@member / @channel / @all: ", "@channel automatically picks the highest-quota healthy account with automatic cooldown failover."],
            ],
            images: [
              { src: "./assets/desktop-group-chat.png", caption: "Fig 2-1: Multi-AI group chat with A2A relay and rich media" },
            ],
          },
          {
            id: "group-context",
            num: "2.2",
            title: "Shared Context, Skills, Round Summaries & Rich Media",
            subtitle: "Keep group chat sessions focused with reusable Skills and inline PDF rendering",
            summary: "Manage shared rules, Skills, clean topics, and media attachments right from the group toolbar.",
            bullets: [
              ["Shared Context & Skills: ", "Apply shared knowledge and reusable Skills across all members, or start a fresh New Topic."],
              ["Round Summaries: ", "Capture key takeaways in one click and optionally save them to the Global Notebook."],
              ["Attachments & Inline PDF: ", "Drop up to 3 files (≤ 20MB each); preview images, video, audio, and multi-page PDFs inline."],
            ],
            callout: "Tip: Quote any past message in 1-on-1 or group chats for pinpoint follow-ups.",
          },
          {
            id: "group-cue-roles",
            num: "2.3",
            title: "Cue Multi-Roles & Group Role Binding",
            subtitle: "Sync official cloud Agents or create isolated local personas under one Cue account",
            summary: "Use the Role Bar at the top of any Cue thread to maintain isolated specialist personas.",
            bullets: [
              ["Sync Official Agents: ", "Pull cloud Agents configured on your Cue account, each backed by its own cloud thread."],
              ["+ Custom Role: ", "Define local personas with custom system prompts and isolated history & Topics."],
              ["Bind in Group Chats: ", "Assign a specific Cue Agent or custom role to each Cue member in group settings."],
            ],
            images: [
              { src: "./assets/desktop-v05-cue-roles.png", caption: "Fig 2-2: Cue Role Bar with cloud Agents and local personas" },
            ],
          },
        ],
      },
      id: {
        shortTitle: "Grup & Peran",
        title: "Bab 2 · Orkestrasi Obrolan Grup Multi-AI & Multi-Peran Cue",
        subtitle: "Gabungkan akun berbagai platform AI, otak bawaan, dan agen API/CLI eksternal dalam satu ruang obrolan",
        overview:
          "Obrolan grup multi-AI menembus batas antarplatform: satukan Muse, Hark, Cue, ChatGPT · Dot, Xiaodou, serta API Claude/OpenAI eksternal atau CLI lokal dalam satu ruangan, lalu pilih mode paralel, ulasan, estafet, atau delegasi komandan sesuai tugas.",
        tags: ["Paralel", "Alur Ulasan", "Estafet A2A", "Komandan 1–3 Putaran", "Failover @kanal", "Pratinjau PDF", "Peran Cue"],
        sections: [
          {
            id: "group-modes",
            num: "2.1",
            title: "Membuat Grup Multi-AI & 4 Mode Orkestrasi Kolaborasi",
            subtitle: "Skenario terbaik untuk Paralel, Alur Ulasan, Estafet A2A, Delegasi Komandan & aturan @mention",
            summary: "Di desktop, klik \"+ Obrolan Grup Multi-AI\" di bilah kiri (di seluler lewat \"Kontak → Grup Saya +\") untuk membuat grup dan mengatur urutannya kapan saja.",
            bullets: [
              ["Mode 1 · Diskusi Paralel: ", "Mengirim pertanyaan yang sama ke beberapa model secara bersamaan untuk membandingkan sudut pandang, verifikasi silang, dan curah pendapat."],
              ["Mode 2 · Alur Ulasan (Review Pipeline): ", "Menjalankan anggota secara berurutan sehingga anggota berikutnya otomatis melihat jawaban sebelumnya untuk melengkapi, mengoreksi, atau menyempurnakan kode/tulisan."],
              ["Mode 3 · Estafet A2A: ", "Agen saling meneruskan konteks terstruktur secara otomatis guna menyelesaikan alur kerja kompleks bertahap."],
              ["Mode 4 · Delegasi Komandan (1–3 Putaran): ", "Tunjuk satu \"Komandan\" di bagian atas untuk memecah subtugas ke para spesialis, lalu merangkum hasil akhir dalam 1–3 putaran iterasi tertutup."],
              ["@anggota / @kanal / @semua: ", "Menyebut @kanal otomatis memilih akun sehat berkuota tertinggi di platform tersebut; jika gagal atau terkena batas, akun otomatis masuk masa cooldown dan beralih ke cadangan berikutnya."],
            ],
            images: [
              { src: "./assets/desktop-group-chat.png", caption: "Gbr 2-1: Obrolan grup multi-AI — kolaborasi lintas platform dengan estafet A2A, @mention, dan media kaya" },
            ],
          },
          {
            id: "group-context",
            num: "2.2",
            title: "Konteks Bersama, Skills, Ringkasan Putaran & Media Kaya",
            subtitle: "Jaga fokus tugas jangka panjang lengkap dengan unggah lampiran dan pratinjau PDF multi-halaman",
            summary: "Bilah alat di bagian atas grup menyediakan kendali penuh atas konteks bersama, Skills, topik bersih, dan lampiran file.",
            bullets: [
              ["Konteks Bersama & Skills: ", "Kelola latar belakang proyek, aturan format keluaran, dan Skills siap pakai yang otomatis berlaku untuk seluruh anggota; klik \"Topik Baru\" untuk memulai konteks bersih."],
              ["Ringkas Kesimpulan Putaran: ", "Setelah diskusi multi-putaran selesai, klik \"Simpan Ringkasan Putaran\" untuk merangkum poin utama dan menyimpannya ke Buku Catatan Markdown Global dalam satu klik."],
              ["Lampiran & Render PDF Langsung: ", "Seret atau tempel gambar, video, audio, dan PDF (hingga 3 file per kirim, maks 20MB/file). PDF multi-halaman kiriman AI dapat langsung dibalik halamannya, disalin teksnya, atau diunduh."],
            ],
            callout: "Tips: Baik obrolan 1-lawan-1 maupun grup mendukung kutip (quote) pesan lama mana pun untuk tindak lanjut yang presisi.",
          },
          {
            id: "group-cue-roles",
            num: "2.3",
            title: "Isolasi Multi-Peran Cue & Pengikatan Peran di Grup",
            subtitle: "Pecah satu akun Cue menjadi banyak Agen resmi cloud dan persona lokal terisolasi",
            summary: "Di bagian atas setiap percakapan Cue tersedia \"Bilah Peran\" yang mengubah satu akun Cue menjadi tim berisi banyak spesialis.",
            bullets: [
              ["Sinkronisasi Agen Resmi Cloud: ", "Tarik daftar Agen resmi dari akun Cue cloud Anda hanya dengan sekali klik; masing-masing terhubung ke utas cloud sendiri."],
              ["+ Peran Kustom Lokal: ", "Buat persona lokal dengan nama dan System Prompt khusus beserta riwayat obrolan serta Topik yang sepenuhnya terpisah dari percakapan utama."],
              ["Ikat ke Grup Multi-AI: ", "Saat membuat atau menyunting grup, tetapkan Agen resmi atau peran kustom tertentu untuk tiap anggota Cue agar berperan sesuai keahliannya."],
            ],
            images: [
              { src: "./assets/desktop-v05-cue-roles.png", caption: "Gbr 2-2: Bilah Peran Cue — sinkronisasi Agen cloud resmi dan peran kustom lokal terisolasi" },
            ],
          },
        ],
      },
    },

    {
      id: "proxy",
      num: "03",
      en: {
        shortTitle: "Proxy Pool & IPs",
        title: "Chapter 3 · Proxy Pool, Dynamic IP Rotation & Clash Verge",
        subtitle: "Embedded native sing-box on macOS, Windows, iOS & Android with 2-hop chaining and 1-click IP rotation",
        overview:
          "Parse Clash/Base64 subscriptions natively, benchmark real latency, assign dedicated exit IPs per account, rotate residential IPs with Resin templates, or chain through a global pre-proxy.",
        tags: ["Embedded sing-box", "Clash / Base64", "HTTP / HTTPS / SOCKS5", "IPv6", "Resin IP Rotation", "2-Hop Pre-Proxy", "Bypass TUN"],
        sections: [
          {
            id: "proxy-pool",
            num: "3.1",
            title: "Built-In Router Proxy Pool & 2-Hop Pre-Proxy (Recommended)",
            subtitle: "Subscription parsing, region filters, latency tests, bypass-TUN & pre-proxy chaining",
            summary: "Open Proxy Pool in the sidebar and click + New Pool to run isolated per-account local listeners without altering system proxy settings.",
            bullets: [
              ["Subscription Import: ", "Paste Clash YAML / Base64 subscriptions or node links (vmess/vless/ss/trojan/hysteria2/tuic), filter by region, enable IPv6, and benchmark latency."],
              ["Bypass System TUN: ", "Check Bypass System TUN when running Clash/Shadowrocket TUN to avoid routing loops."],
              ["Global Pre-Proxy (2-Hop): ", "Enable Global Pre-Proxy at the top of Proxy Pool, then opt in per account to route residential exit IPs via a fast relay."],
            ],
            images: [
              { src: "./assets/desktop-v05-proxy-pool.png", caption: "Fig 3-1: Router Proxy Pool & 2-hop pre-proxy settings" },
            ],
          },
          {
            id: "proxy-resin",
            num: "3.2",
            title: "Manual Nodes, Port Ranges & Resin Dynamic IP Rotation",
            subtitle: "Sticky per-account exit IPs with one-click Rotate IP on rate limits",
            summary: "Add HTTP / HTTPS / SOCKS5 lines, port ranges, and placeholder templates.",
            bullets: [
              ["{account} / {session} Sticky IP: ", "Locks a dedicated IP per account; click Rotate IP in Account Settings anytime to refresh."],
              ["{rand} Per-Connection Random: ", "Rotates exit IP on every connection when Dynamic Rotation Mode is enabled."],
              ["Mobile Support: ", "iOS and Android embed native sing-box for subscriptions and per-account proxies."],
            ],
            code: { label: "Dynamic Rotation & Port Range Syntax", text: RESIN_TEMPLATES },
          },
          {
            id: "proxy-clash",
            num: "3.3",
            title: "Clash Verge Multi-Port Script & Per-Account Binding",
            subtitle: "Map multiple local HTTP ports and verify each account's exit IP",
            summary: "Expose 17891–17895 in Clash Verge and bind each port to a distinct Multi Account Manager account.",
            bullets: [
              ["Step 1 · Script: ", "In Clash Verge → Profiles → right-click Global Extend Script → Edit File and paste the script below."],
              ["Step 2 · Pick Nodes: ", "Under Proxies, pick a distinct node for each generated account group."],
              ["Step 3 · Bind & Verify: ", "Fill http://127.0.0.1:17891–17895 into each account's Independent Proxy field and click Test & Check IP."],
            ],
            code: { label: "Clash Verge Global Extend Script (JS)", text: CLASH_SCRIPT },
            images: [
              { src: "./assets/guide/clash-verge-script.jpg", caption: "Fig 3-2: Edit Clash Verge global extend script" },
              { src: "./assets/guide/clash-verge-groups.jpg", caption: "Fig 3-3: Select distinct nodes per account group" },
            ],
            extraImages: [
              { src: "./assets/guide/proxy-muse1.jpg", caption: "Fig 3-4: Account 1 on port 17891" },
              { src: "./assets/guide/proxy-muse2.jpg", caption: "Fig 3-5: Account 2 on port 17892" },
              { src: "./assets/guide/proxy-muse3.jpg", caption: "Fig 3-6: Account 3 on port 17893" },
            ],
          },
        ],
      },
      id: {
        shortTitle: "Pool Proxy & IP",
        title: "Bab 3 · Pool Proxy 4 Platform, Rotasi IP Dinamis & Clash Verge",
        subtitle: "sing-box native tertanam di macOS, Windows, iOS & Android dengan rantai 2-hop dan ganti IP 1-klik",
        overview:
          "Di macOS, Windows, iOS, maupun Android, Multi Account Manager menyertakan mesin sing-box native. Impor langganan Clash/Base64 untuk uji latensi nyata, gunakan templat Resin untuk rotasi IP dinamis, aktifkan rantai pre-proxy 2-hop, atau kombinasikan dengan skrip multi-port Clash Verge.",
        tags: ["sing-box 4 Platform", "Langganan Clash / Base64", "HTTP / HTTPS / SOCKS5", "Sakelar IPv6", "Rotasi IP Resin", "Pre-Proxy 2-Hop", "Bypass TUN"],
        sections: [
          {
            id: "proxy-pool",
            num: "3.1",
            title: "Pool Proxy Router Bawaan & Pre-Proxy Global 2-Hop (Disarankan)",
            subtitle: "Parsing langganan, filter wilayah, uji latensi, bypass-TUN & relai \"Pre-Proxy → IP Tujuan\"",
            summary: "Buka \"Pool Proxy\" di bilah kiri lalu klik \"+ Pool Baru\" untuk menjalankan port lokal terisolasi per akun tanpa mengubah pengaturan proxy global sistem.",
            bullets: [
              ["Impor Langganan (Semua Platform): ", "Tempel tautan langganan Clash YAML / Base64 atau tautan node vmess:// / vless:// / ss:// / trojan:// / hysteria2:// / tuic:// lalu klik \"Tarik & Urai\". Mendukung filter kata kunci wilayah, perutean IPv6, serta uji latensi nyata (\"Urutkan Latensi\" / \"Simpan yang Aktif\")."],
              ["Hindari Konflik Proxy Ganda: ", "Jika perangkat sedang menjalankan mode TUN pada Clash atau Shadowrocket, centang \"Bypass System TUN\" agar koneksi tidak berputar (routing loop)."],
              ["Pengikatan Massal & Node Tetap: ", "Pilih banyak akun sekaligus di panel kanan (opsional sinkronkan zona waktu bawaan), atau kunci node spesifik di Pengaturan Akun lengkap dengan failover otomatis."],
              ["Pre-Proxy Global (Rantai 2-Hop): ", "Ingin merutekan IP residensial statis lewat jalur relai cepat tanpa menyalakan proxy global sistem? Aktifkan \"Pre-Proxy Global\" di bagian atas Pool Proxy, lalu centang opsi relai pada akun yang diinginkan."],
            ],
            images: [
              { src: "./assets/desktop-v05-proxy-pool.png", caption: "Gbr 3-1: Pool Proxy Router — impor langganan, uji latensi, pengikatan massal, dan pre-proxy 2-hop" },
            ],
          },
          {
            id: "proxy-resin",
            num: "3.2",
            title: "Node Manual, Rentang Port & Templat Rotasi IP Dinamis Resin",
            subtitle: "IP keluar lengket (sticky) per akun dengan tombol Ganti IP 1-klik saat terkena batas",
            summary: "Di pool node manual, masukkan satu node HTTP / HTTPS / SOCKS5 per baris dengan dukungan ekspansi rentang port otomatis dan placeholder sesi dinamis.",
            bullets: [
              ["Sesi Lengket {account} / {session}: ", "Cocok untuk Resin atau proxy residensial agar tiap akun mendapat IP keluar eksklusif. Bila akun terkena batas atau verifikasi risiko, klik \"Ganti IP\" di halaman edit akun untuk langsung memperoleh IP baru."],
              ["Acak Tiap Koneksi {rand}: ", "Ideal untuk permintaan frekuensi tinggi tanpa status, serta mendukung \"Mode Rotasi Dinamis\" guna menghindari konflik keep-alive."],
              ["Dukungan Native Seluler: ", "iOS dan Android sama-sama memiliki sing-box native untuk pool langganan maupun proxy HTTP / HTTPS / SOCKS5 per akun (WebView Android mengalihkan proxy secara terisolasi lewat ProxyController, termasuk unduhan lampiran)."],
            ],
            code: {
              label: "Sintaks Templat Rotasi Dinamis & Rentang Port (Bisa Disalin)",
              text: RESIN_TEMPLATES,
            },
          },
          {
            id: "proxy-clash",
            num: "3.3",
            title: "Skrip Multi-Port Clash Verge & Pengikatan Per Akun (Desktop)",
            subtitle: "Tiga langkah mudah: pasang skrip, pilih node tiap grup, lalu uji IP di Multi Account Manager",
            summary: "Jika terbiasa mengatur jalur tiap akun secara visual di Clash Verge, gunakan Global Extend Script untuk memetakan beberapa port HTTP lokal sekaligus.",
            bullets: [
              ["Langkah 1 · Pasang Skrip: ", "Buka Clash Verge → menu \"Profiles\" → klik kanan \"Global Extend Script\" → \"Edit File\", tempel skrip JS di bawah lalu simpan dan aktifkan (bawaan membuat 5 port 17891–17895; ubah count dan startPort sesuai kebutuhan)."],
              ["Langkah 2 · Pilih Node Berbeda Tiap Akun: ", "Masuk ke halaman \"Proxies\" di Clash Verge, temukan grup \"Account-1-Exit\", \"Account-2-Exit\", dst., lalu pilih node wilayah berbeda untuk masing-masing grup."],
              ["Langkah 3 · Ikat & Uji IP: ", "Buka Pengaturan Akun di Multi Account Manager, isi http://127.0.0.1:17891 hingga 17895 di kolom Proxy Independen, lalu klik \"Uji & Cek IP\" untuk memastikan setiap akun memakai IP berbeda."],
            ],
            code: {
              label: "Clash Verge Global Extend Script (JS)",
              text: CLASH_SCRIPT,
            },
            images: [
              { src: "./assets/guide/clash-verge-script.jpg", caption: "Gbr 3-2: Sunting Global Extend Script pada halaman Profiles Clash Verge" },
              { src: "./assets/guide/clash-verge-groups.jpg", caption: "Gbr 3-3: Tetapkan node berbeda untuk setiap grup keluar akun" },
            ],
            extraImages: [
              { src: "./assets/guide/proxy-muse1.jpg", caption: "Gbr 3-4: Akun 1 terikat ke port 17891 beserta cek IP" },
              { src: "./assets/guide/proxy-muse2.jpg", caption: "Gbr 3-5: Akun 2 terikat ke port 17892 beserta cek IP" },
              { src: "./assets/guide/proxy-muse3.jpg", caption: "Gbr 3-6: Akun 3 terikat ke port 17893 beserta cek IP" },
            ],
          },
        ],
      },
    },

    {
      id: "sync",
      num: "04",
      en: {
        shortTitle: "Sync & Mobile",
        title: "Chapter 4 · Zero-Knowledge Sync & Mobile Guide",
        subtitle: "LAN QR direct transfer, encrypted relay, self-hosted WebSocket sync, WebDAV & .mam backups",
        overview:
          "Sync accounts, group chats, proxy pools, and notebooks across desktop and mobile with local AES-256-GCM encryption so servers only ever store ciphertext.",
        tags: ["AES-256-GCM", "LAN QR", "Encrypted Relay", "Docker / CF Sync", "WebDAV", ".mam Snapshot", "iOS / Android"],
        sections: [
          {
            id: "sync-lan",
            num: "4.1",
            title: "Desktop Selective Sharing: LAN QR & Encrypted Relay",
            subtitle: "Choose specific accounts and issue a short-lived one-time encrypted QR code",
            summary: "Open Sync on desktop to share selected accounts directly over LAN or via an optional encrypted relay.",
            bullets: [
              ["Selective Scope: ", "Expand Select Accounts to choose members and decide whether to include proxy configs."],
              ["LAN Direct (Default): ", "Auto-filters TUN adapters and creates a QR valid for 3 minutes or 3 pulls (or copy mam-sync:// between desktops)."],
              ["Cross-Network Relay (Optional): ", "Enable the Cloudflare encrypted relay when off the same Wi-Fi; the 256-bit key remains strictly in the QR #fragment."],
            ],
            images: [
              { src: "./assets/guide/sync-panel-1.png", caption: "Fig 4-1: Desktop Sync panel" },
              { src: "./assets/guide/sync-select.jpg", caption: "Fig 4-2: Select accounts & proxy options" },
              { src: "./assets/guide/sync-qr.jpg", caption: "Fig 4-3: Short-lived encrypted QR code" },
            ],
            wideThree: true,
          },
          {
            id: "sync-mobile",
            num: "4.2",
            title: "Scan to Merge on iOS / Android & Mobile Daily Use",
            subtitle: "Add-only incremental merge preserves existing mobile accounts",
            summary: "Scan on iOS or Android to decrypt and merge accounts, sessions, and group configs.",
            bullets: [
              ["Scan on Mobile: ", "Open Me → Encrypted Sync → Scan to Sync on iOS/Android."],
              ["Full Mobile Capabilities: ", "Monitor live quotas, use isolated containers and embedded sing-box proxies, and verify Android updates via SHA-256."],
            ],
            images: [
              { src: "./assets/guide/mobile-sync-first.png", caption: "Fig 4-4: Mobile sync entry" },
              { src: "./assets/guide/android-muse-accounts.png", caption: "Fig 4-5: Mobile accounts & quotas" },
              { src: "./assets/guide/android-muse-chat.png", caption: "Fig 4-6: Isolated mobile chat" },
              { src: "./assets/guide/android-update-modal.png", caption: "Fig 4-7: SHA-256 verified update" },
            ],
          },
          {
            id: "sync-selfhost",
            num: "4.3",
            title: "Self-Hosted Realtime Sync (Docker / CF Workers), WebDAV & .mam",
            subtitle: "Millisecond WebSocket sync, encrypted media transfer & remote Computer Use",
            summary: "Connect a self-hosted sync server or WebDAV under Cloud Auto-Sync with a local passphrase (≥ 4 chars).",
            bullets: [
              ["Docker One-Liner: ", "Run the official GHCR container below for private WebSocket sync & encrypted media storage."],
              ["Cloudflare Workers: ", "Deploy serverlessly with one click from the Download section and optionally set ALLOW_REGISTER / INVITE_CODE."],
              ["One-Scan Pairing & .mam: ", "Generate a mam-cloud-cfg:// QR to pair other devices, or export/import encrypted .mam snapshots."],
            ],
            code: { label: "Self-Hosted Sync Server (Docker)", text: DOCKER_SYNC_CMD },
          },
        ],
      },
      id: {
        shortTitle: "Sinkron & Seluler",
        title: "Bab 4 · Sinkronisasi Zero-Knowledge & Panduan Seluler",
        subtitle: "Transfer langsung QR LAN, relai terenkripsi Cloudflare, sinkronisasi real-time Docker / CF Workers, WebDAV & cadangan .mam",
        overview:
          "Puluhan akun, konfigurasi grup, pool proxy, dan buku catatan yang sudah masuk di desktop tidak perlu login ulang satu per satu di ponsel. Seluruh data dienkripsi lokal dengan AES-256-GCM sehingga server mana pun hanya menyimpan teks sandi.",
        tags: ["AES-256-GCM Zero-Knowledge", "QR LAN", "Relai Terenkripsi CF", "Sinkronisasi Docker / CF", "WebDAV", "Snapshot .mam", "iOS / Android"],
        sections: [
          {
            id: "sync-lan",
            num: "4.1",
            title: "Berbagi Selektif Desktop: QR LAN & Kanal Relai Terenkripsi",
            subtitle: "Pilih cakupan akun secara detail dan buat QR sekali pakai yang hangus dalam 3 menit atau 3 kali tarik",
            summary: "Buka panel \"Sinkronisasi\" di desktop untuk membagikan akun secara aman ke iOS / Android maupun komputer lain.",
            bullets: [
              ["Pilih Akun Sesuai Kebutuhan: ", "Buka \"Pilih Akun\" di bagian atas untuk mencentang anggota tertentu serta menentukan apakah konfigurasi proxy ikut disertakan (nonaktif secara bawaan agar port lokal desktop tidak terkirim ke ponsel)."],
              ["Transfer Langsung LAN (Bawaan): ", "Otomatis menyaring adaptor TUN/virtual dan membuat kode QR lokal yang berlaku 3 menit atau maksimal 3 kali ambil; antar-desktop juga bisa menyalin string mam-sync://..."],
              ["Relai Terenkripsi Lintas Jaringan (Opsional): ", "Jika tidak berada di Wi-Fi yang sama, aktifkan kanal relai terenkripsi Cloudflare (mendukung hosting sendiri relay-worker/). Kunci 256-bit sekali pakai hanya tersimpan di fragmen # kode QR dan tidak pernah dikirim ke server."],
            ],
            images: [
              { src: "./assets/guide/sync-panel-1.png", caption: "Gbr 4-1: Pintu masuk panel Sinkronisasi Terenkripsi di desktop" },
              { src: "./assets/guide/sync-select.jpg", caption: "Gbr 4-2: Pilih akun dan opsi konfigurasi proxy yang akan disinkronkan" },
              { src: "./assets/guide/sync-qr.jpg", caption: "Gbr 4-3: Kode QR terenkripsi ujung-ke-ujung sekali pakai (kedaluwarsa dalam 3 menit)" },
            ],
            wideThree: true,
          },
          {
            id: "sync-mobile",
            num: "4.2",
            title: "Pindai untuk Gabung di iOS / Android & Pemakaian Harian",
            subtitle: "Penggabungan inkremental tambah-saja menjaga akun lama di ponsel tetap utuh",
            summary: "Pindai kode QR desktop dari ponsel untuk menarik, mendekripsi lokal, dan menggabungkan akun, sesi, serta grup secara otomatis.",
            bullets: [
              ["Pindai di Ponsel: ", "Buka \"Saya → Sinkronisasi Terenkripsi → Pindai untuk Sinkron\" di iOS atau Android, lalu arahkan kamera ke QR desktop."],
              ["Kemampuan Native Seluler: ", "Pantau sisa kuota seluruh platform, jalankan sesi terisolasi dan proxy sing-box tertanam, serta nikmati pembaruan dalam aplikasi Android yang terverifikasi hash SHA-256."],
            ],
            images: [
              { src: "./assets/guide/mobile-sync-first.png", caption: "Gbr 4-4: Menu pindai sinkronisasi di aplikasi seluler" },
              { src: "./assets/guide/android-muse-accounts.png", caption: "Gbr 4-5: Daftar multi-akun dan kuota di seluler" },
              { src: "./assets/guide/android-muse-chat.png", caption: "Gbr 4-6: Percakapan terisolasi di perangkat seluler" },
              { src: "./assets/guide/android-update-modal.png", caption: "Gbr 4-7: Pembaruan dalam aplikasi Android terverifikasi SHA-256" },
            ],
          },
          {
            id: "sync-selfhost",
            num: "4.3",
            title: "Sinkronisasi Real-Time Mandiri (Docker / CF Workers), WebDAV & .mam",
            subtitle: "Sinkronisasi WebSocket milidetik, transfer media terenkripsi & membuka kontrol komputer jarak jauh",
            summary: "Pilih \"Server Sinkronisasi Mandiri\" (disarankan) atau \"WebDAV\" pada \"Sinkronisasi → Sinkronisasi Cloud Otomatis\" lalu tetapkan frasa sandi lokal (≥ 4 karakter).",
            bullets: [
              ["Deploy Docker Satu Perintah: ", "Jalankan image resmi GHCR di bawah (atau docker compose up -d dari folder sync-server/) untuk sinkronisasi WebSocket pribadi dan penyimpanan media terenkripsi."],
              ["Cloudflare Workers Tanpa Server: ", "Klik \"Deploy Worker Sinkronisasi CF\" di bagian Unduh halaman utama, lalu atur ALLOW_REGISTER / INVITE_CODE dan domain kustom di dasbor Cloudflare."],
              ["Pairing QR Satu Pindai & Snapshot .mam: ", "Buat kode QR mam-cloud-cfg:// agar perangkat lain langsung terhubung tanpa ketik manual, atau ekspor/impor paket cadangan terenkripsi .mam (mencakup pool proxy & buku catatan global)."],
            ],
            code: {
              label: "Jalankan Server Sinkronisasi Zero-Knowledge Mandiri (Docker)",
              text: DOCKER_SYNC_CMD,
            },
          },
        ],
      },
    },

    {
      id: "brain",
      num: "05",
      en: {
        shortTitle: "Brain · Control · MCP",
        title: "Chapter 5 · Built-in Brain, Computer Use & MCP Bridge",
        subtitle: "6 LLM presets, 10 desktop tools (works with or without brain), E2EE remote control & bidirectional MCP",
        overview:
          "Manage your Built-in Brain, local & remote desktop automation policies, and both outbound/inbound MCP servers from the Built-in Brain workspace.",
        tags: ["6 LLM Presets", "Vision", "10 Desktop Tools", "No-Brain Direct Drive", "E2EE Remote Control", "Local MCP Server", "Stdio / HTTP MCP"],
        sections: [
          {
            id: "brain-setup",
            num: "5.1",
            title: "Configure Built-in Brain (Optional) & Mobile Independence",
            subtitle: "6 presets, auto model discovery, Vision toggle & independent mobile configs",
            summary: "Set up a Built-in Brain for local tool-calling workflows, or drive Computer Use directly from Muse, Hark, and Cue.",
            bullets: [
              ["6 Quick Presets: ", "Magpie Local, OpenAI, OpenRouter, Gemini-compatible, DeepSeek, and Ollama Local, plus any OpenAI-compatible base URL."],
              ["Auto Model Fetch & Vision: ", "Fetch models automatically and enable Vision for screenshot comprehension."],
              ["Mobile Independence: ", "Mobile settings stay local; tap any online 💻 Desktop Agent in mobile chats to control your computer remotely."],
            ],
          },
          {
            id: "brain-computer-use",
            num: "5.2",
            title: "Local & Cross-Device Computer Use",
            subtitle: "10 native desktop tools, 3 approval levels, app blocklists & instant kill switch",
            summary: "Enable desktop control under Built-in Brain → Computer Control so either the Built-in Brain or Muse/Hark/Cue can automate tasks safely.",
            bullets: [
              ["10 Native Tools: ", "desktop_ui_tree, desktop_screenshot, desktop_mouse, desktop_keyboard, desktop_clipboard, desktop_open, desktop_file, desktop_shell, desktop_browser, and desktop_send_file."],
              ["3 Approval Policies: ", "Auto GUI / Ask Shell (Recommended), Always Ask, or Auto All (blocklist-guarded), with foreground app blocklists and max-turn caps."],
              ["Instant Emergency Stop: ", "Press Cmd/Ctrl + Shift + Esc anytime to halt automation immediately. macOS includes Screen Recording & Accessibility checks."],
              ["E2EE Remote Control: ", "Opt in after signing in to self-hosted realtime sync to send commands, approve risky steps, and receive files from mobile over E2EE."],
            ],
            callout: "Security: Remote control is off by default and sensitive operations require explicit approval.",
          },
          {
            id: "brain-mcp",
            num: "5.3",
            title: "Bidirectional MCP Bridge (Server & Client)",
            subtitle: "Expose desktop tools to Claude Code / Codex and attach external Stdio/HTTP MCP servers",
            summary: "Configure both outbound and inbound MCP connections under Built-in Brain → MCP Tools.",
            bullets: [
              ["Local HTTP MCP Server: ", "Listens strictly on 127.0.0.1 (JSON-RPC 2.0, 2024-11-05) with Bearer Token auth and 1-click Claude Code / Codex config copy."],
              ["Policy Enforcement: ", "MCP calls strictly obey your Computer Control toggle and approval mode."],
              ["External MCP Client: ", "Add Stdio processes (e.g. Playwright MCP) or HTTP/SSE servers with 1-click Test Connection & tool discovery."],
            ],
            code: { label: "Local MCP Endpoint & Stdio Preset", text: MCP_EXAMPLE },
          },
        ],
      },
      id: {
        shortTitle: "Otak·Kontrol·MCP",
        title: "Bab 5 · Otak Bawaan, Kontrol Komputer Lokal/Jarak Jauh & MCP Dua Arah",
        subtitle: "6 preset LLM, 10 alat desktop (berjalan dengan atau tanpa otak), kontrol jarak jauh E2EE & jembatan MCP dua arah",
        overview:
          "Multi Account Manager dilengkapi fondasi eksekusi agen menyeluruh: buka \"Otak Bawaan\" di bilah kiri desktop (atau \"Saya → Otak Bawaan Lokal\" di seluler) untuk mengatur model LLM, kebijakan persetujuan kontrol komputer, kontrol lintas perangkat, dan jembatan MCP dua arah.",
        tags: ["6 Preset LLM", "Vision", "10 Alat Desktop", "Kendali Tanpa Otak", "Kontrol Jarak Jauh E2EE", "Local MCP Server", "Stdio / HTTP MCP"],
        sections: [
          {
            id: "brain-setup",
            num: "5.1",
            title: "Mengatur Otak Bawaan (Opsional) & Kebijakan Independen Seluler",
            subtitle: "6 preset cepat, pengambilan daftar model otomatis, sakelar Vision & konfigurasi terpisah di ponsel",
            summary: "Atur Otak Bawaan untuk obrolan agen lokal, pemanggilan alat, dan orkestrasi otomatis; tanpa mengaturnya pun, akun Muse / Hark / Cue tetap dapat mengendalikan desktop.",
            bullets: [
              ["6 Preset Siap Pakai: ", "Mendukung Magpie Lokal, OpenAI, OpenRouter, Gemini-kompatibel, DeepSeek, dan Ollama Lokal, serta Base URL apa pun yang kompatibel dengan OpenAI."],
              ["Ambil Model Otomatis & Vision: ", "Masukkan API Key lalu tarik daftar model yang tersedia secara otomatis, dan aktifkan \"Vision\" agar model mampu memahami tangkapan layar."],
              ["Konfigurasi Mandiri di Seluler: ", "Pengaturan Otak Bawaan di ponsel hanya berlaku lokal dan tidak menimpa pengaturan desktop; di daftar pesan seluler, cukup ketuk 💻 Agen Komputer yang online untuk mengirim perintah jarak jauh."],
            ],
          },
          {
            id: "brain-computer-use",
            num: "5.2",
            title: "Kontrol Komputer Lokal & Lintas Perangkat (Computer Use)",
            subtitle: "10 alat desktop native, 3 tingkat persetujuan, daftar blokir aplikasi & tombol henti darurat",
            summary: "Buka \"Otak Bawaan → Kontrol Komputer\" lalu centang izin kontrol desktop agar Otak Bawaan maupun asisten Muse / Hark / Cue dapat mengotomatiskan tugas secara aman.",
            bullets: [
              ["10 Alat Desktop Native: ", "desktop_ui_tree (baca struktur UI), desktop_screenshot (tangkapan layar), desktop_mouse (klik/seret/gulir), desktop_keyboard (ketik & pintasan), desktop_clipboard, desktop_open (buka aplikasi/URL), desktop_file (baca/tulis file), desktop_shell (perintah terminal), desktop_browser (kendali browser), dan desktop_send_file (kirim file komputer langsung ke obrolan)."],
              ["3 Kebijakan Persetujuan Keamanan: ", "Pilih \"GUI Otomatis · Konfirmasi Shell/Tulis File (Disarankan)\", \"Selalu Tanya Setiap Langkah\", atau \"Otomatis Semua (Tetap Dilindungi Daftar Blokir)\", lengkap dengan daftar blokir aplikasi latar depan (mis. pengelola kata sandi, jendela pembayaran) dan batas putaran maksimal."],
              ["Pemeriksaan Izin macOS & Henti Darurat Global: ", "macOS otomatis memeriksa izin Screen Recording & Accessibility. Selama otomasi berjalan, tekan Cmd/Ctrl + Shift + Esc kapan saja untuk menghentikan seluruh aksi seketika."],
              ["Kontrol Komputer Jarak Jauh E2EE dari Ponsel: ", "Setelah masuk ke sinkronisasi real-time mandiri di desktop, aktifkan \"Izinkan Perangkat Tersinkron Mengontrol Komputer Ini\" (nonaktif secara bawaan) untuk mengirim perintah, menyetujui langkah berisiko, dan menerima file dari komputer lewat iOS/Android dengan enkripsi AES-256-GCM."],
            ],
            callout: "Catatan Keamanan: Kontrol jarak jauh nonaktif secara bawaan, dan operasi berisiko tinggi seperti Shell atau penulisan file wajib dikonfirmasi manual oleh Anda.",
          },
          {
            id: "brain-mcp",
            num: "5.3",
            title: "Jembatan MCP Dua Arah (Local MCP Server & Klien MCP Eksternal)",
            subtitle: "Buka akses alat desktop untuk Claude Code / Codex dan hubungkan server MCP Stdio/HTTP eksternal",
            summary: "Kelola layanan MCP keluar maupun masuk dari satu halaman di \"Otak Bawaan → Alat MCP\".",
            bullets: [
              ["Local HTTP MCP Server (Keluar): ", "Hanya mendengarkan alamat loopback lokal 127.0.0.1 (MCP JSON-RPC 2.0, protokol 2024-11-05) dengan autentikasi Bearer Token yang dapat direset kapan saja serta tombol salin konfigurasi 1-klik untuk Claude Code / Codex."],
              ["Kepatuhan Kebijakan Ketat: ", "Semua pemanggilan alat desktop dari agen eksternal via MCP tetap mematuhi sakelar Kontrol Komputer dan mode persetujuan Anda."],
              ["Klien MCP Eksternal (Masuk): ", "Mendukung proses Stdio lokal (misalnya npx -y @playwright/mcp@latest) dan server HTTP/SSE dengan Bearer Token opsional; klik \"Uji Koneksi\" untuk menemukan daftar alat secara otomatis agar bisa dipakai Otak Bawaan."],
            ],
            code: {
              label: "Referensi Endpoint Local MCP & Preset Stdio Eksternal",
              text: MCP_EXAMPLE,
            },
          },
        ],
      },
    },

    {
      id: "ecosystem",
      num: "06",
      en: {
        shortTitle: "Extension & IM",
        title: "Chapter 6 · Browser Companion, IM Channels & Notebook",
        subtitle: "Chrome/Edge sidebar Q&A & page automation, WeChat iLink / QQ Bot remote chat & Markdown memory",
        overview:
          "Extend Multi Account Manager into your browser sidebar and IM apps while capturing long-term knowledge inside an AI-accessible Markdown notebook.",
        tags: ["Chrome / Edge Extension", "Auto Hot-Update", "Web Automation", "WeChat iLink", "QQ Bot", "AI Global Notebook"],
        sections: [
          {
            id: "eco-extension",
            num: "6.1",
            title: "Chrome / Edge Browser Companion Extension",
            subtitle: "127.0.0.1 pairing, sidebar Q&A, step-by-step web automation & auto hot-updates",
            summary: "Enable the local bridge in Desktop Settings → Extensions & Channels to use any Multi Account Manager account directly in your browser sidebar.",
            bullets: [
              ["Step 1 · Enable Bridge: ", "Click Apply & Enable to generate a local port and pairing key on 127.0.0.1."],
              ["Step 2 · Load Unpacked: ", "Click Prepare Extension Folder, open chrome://extensions with Developer Mode on, and drag browser-extension onto the page."],
              ["Step 3 · Sidebar Q&A & Automation: ", "Enter the port and key to ask any account with page content/screenshots, save replies to Notebook, or run step-by-step page automation (passwords, payments, and deletions require confirmation). Hot-updates automatically when Multi Account Manager upgrades."],
            ],
            code: { label: "Browser Extensions URL", text: "chrome://extensions" },
          },
          {
            id: "eco-channels",
            num: "6.2",
            title: "External IM Channels: WeChat iLink & QQ Bot",
            subtitle: "Trigger single accounts or multi-AI groups remotely from WeChat or QQ",
            summary: "Configure external messaging bridges under Settings → Extensions & Channels.",
            bullets: [
              ["WeChat iLink: ", "Click + Add WeChat iLink, bind an account or group with Smart Summary or All Members reply mode, and scan via WeChat."],
              ["QQ Bot: ", "Click + Add QQ Bot, enter QQ Open Platform AppID & AppSecret (sandbox supported), and configure a sender allowlist."],
            ],
          },
          {
            id: "eco-notebook",
            num: "6.3",
            title: "AI-Accessible Markdown Global Notebook",
            subtitle: "Cross-platform memory with one-click save, context injection & undoable AI edits",
            summary: "Keep structured Markdown notes accessible across all providers and devices.",
            bullets: [
              ["Organize & Reuse: ", "Pin, tag, live-preview, and export .md; save any AI reply in one click or cite notes in 1-on-1 and group chats."],
              ["Safe AI Edits with Undo: ", "AI can read, create, and append by default, while full rewrites or deletions require confirmation and support 1-click Undo."],
            ],
            callout: "Tip: Global Notebook syncs securely via self-hosted sync and .mam encrypted snapshots.",
          },
        ],
      },
      id: {
        shortTitle: "Ekstensi & IM",
        title: "Bab 6 · Ekstensi Browser, Kanal Pesan IM & Buku Catatan Global",
        subtitle: "Tanya-jawab bilah samping Chrome/Edge & otomasi halaman, kendali jarak jauh WeChat iLink / QQ Bot & memori Markdown AI",
        overview:
          "Perluas kemampuan Multi Account Manager ke bilah samping browser dan aplikasi perpesanan harian Anda, sambil menyimpan setiap wawasan berharga ke dalam Buku Catatan Markdown Global yang dapat dicari dan dibagikan.",
        tags: ["Ekstensi Chrome / Edge", "Hot-Update Otomatis", "Otomasi Web", "WeChat iLink", "QQ Bot", "Buku Catatan Global AI"],
        sections: [
          {
            id: "eco-extension",
            num: "6.1",
            title: "Memasang & Menggunakan Ekstensi Pendamping Chrome / Edge (Desktop)",
            subtitle: "Pairing lokal 127.0.0.1, tanya-jawab multi-akun di bilah samping, otomasi bertahap & hot-update otomatis",
            summary: "Aktifkan jembatan lokal di \"Pengaturan → Ekstensi & Kanal\" desktop agar dapat memanggil akun Multi Account Manager dari bilah samping Chrome atau Edge di halaman web mana pun.",
            bullets: [
              ["Langkah 1 · Aktifkan Layanan Jembatan: ", "Buka \"Pengaturan → Ekstensi & Kanal\", klik \"Terapkan & Aktifkan\" untuk membuat port lokal dan kunci pairing di 127.0.0.1."],
              ["Langkah 2 · Siapkan & Muat Folder Ekstensi: ", "Klik \"Siapkan Folder Ekstensi\" untuk membuka folder browser-extension secara otomatis (atau ekstrak ZIP dari GitHub Release). Buka chrome://extensions di Chrome/Edge, aktifkan \"Mode Pengembang\", lalu seret folder tersebut ke halaman ekstensi."],
              ["Langkah 3 · Pairing & Tanya-Jawab Bilah Samping: ", "Klik ikon ekstensi untuk membuka bilah samping, masukkan port lokal dan kunci pairing, lalu pilih akun mana pun untuk bertanya dengan melampirkan teks atau tangkapan layar halaman aktif serta menyimpan hasilnya ke Buku Catatan."],
              ["Otomasi Halaman & Hot-Update Otomatis: ", "Tuliskan tujuan di bilah samping agar akun terpilih mengoperasikan tab aktif langkah demi langkah (tindakan berisiko seperti sandi, pembayaran, dan penghapusan wajib konfirmasi manual). Saat Multi Account Manager diperbarui, ekstensi otomatis melakukan hot-update saat senggang tanpa instal ulang."],
            ],
            code: {
              label: "Alamat Halaman Manajemen Ekstensi Chrome / Edge",
              text: "chrome://extensions",
            },
          },
          {
            id: "eco-channels",
            num: "6.2",
            title: "Kanal Pesan Eksternal: WeChat iLink & QQ Bot",
            subtitle: "Jalankan obrolan tunggal maupun grup multi-AI dari jarak jauh lewat WeChat atau QQ tanpa membuka desktop",
            summary: "Kelola jembatan pesan eksternal pada menu \"Pengaturan → Ekstensi & Kanal\" di desktop untuk memberi instruksi dari mana saja.",
            bullets: [
              ["Koneksi Pindai WeChat iLink: ", "Klik \"+ Tambah WeChat iLink\", pilih target yang diikat (akun tunggal atau grup multi-AI) serta mode balasan (Ringkasan Cerdas / Semua Anggota), lalu pindai kode QR lewat WeChat untuk langsung mengobrol."],
              ["Koneksi QQ Bot: ", "Klik \"+ Tambah QQ Bot\", masukkan AppID dan AppSecret dari QQ Open Platform (mendukung mode sandbox), atur daftar putih pengirim, lalu simpan dan aktifkan."],
            ],
          },
          {
            id: "eco-notebook",
            num: "6.3",
            title: "Buku Catatan Global Markdown yang Dapat Dibaca/Ditulis AI",
            subtitle: "Memori jangka panjang lintas platform dengan simpan 1-klik, injeksi konteks & urungkan aman",
            summary: "Klik \"Buku Catatan\" di bilah kiri untuk mengelola basis pengetahuan Markdown pribadi agar AI dari berbagai platform berbagi memori jangka panjang yang sama.",
            bullets: [
              ["Kelola & Gunakan Kembali: ", "Mendukung buat catatan, sematkan, filter tag, pratinjau Markdown real-time, dan ekspor file .md. Balasan AI mana pun dapat disimpan ke catatan dengan 1 klik atau dikutip langsung ke obrolan tunggal maupun konteks bersama grup."],
              ["Izin Bertingkat & Urungkan 1-Klik: ", "Secara bawaan AI boleh membaca, membuat, dan menambahkan catatan; jika AI ingin menulis ulang seluruh catatan atau menghapusnya, kartu konfirmasi manual akan muncul dan tetap mendukung tombol \"Urungkan\" (Undo) 1-klik."],
            ],
            callout: "Tips: Isi Buku Catatan Global ikut tersinkronisasi aman melalui sinkronisasi real-time cloud dan file cadangan terenkripsi .mam.",
          },
        ],
      },
    },
  ];

  const I18N = {
    en: {
      skip: "Skip to content",
      brand: "Multi Account Manager",
      guide_badge: "Visual Guide",
      nav_home: "Home",
      nav_c1: "Accounts",
      nav_c2: "Groups",
      nav_c3: "Proxies",
      nav_c4: "Sync",
      nav_c5: "Brain & MCP",
      nav_c6: "Ecosystem",
      nav_download_btn: "Download",
      doc_kicker: "Multi Account Manager v0.7.0 Complete Handbook · Illustrated Walkthrough",
      back_home: "← Back to Home",
      doc_title: "Complete Features & Illustrated Guide",
      doc_desc:
        "All 6 core modules across 18 detailed sections: installation, OS-native account isolation, Cookie import, multi-AI group orchestration, Cue multi-roles, embedded sing-box proxy pools, zero-knowledge sync, Computer Use, and bidirectional MCP. Click any screenshot to zoom.",
      toc_title: "Contents",
      toc_meta: "6 Ch · 18 Sec",
      zoom_hint: "Click to zoom",
      copy: "Copy",
      copied: "Copied",
      footer_sub: "Multi Account Manager",
      footer_community: "Community",
    },
    id: {
      skip: "Lompat ke konten utama",
      brand: "Multi Account Manager",
      guide_badge: "Panduan Visual",
      nav_home: "Beranda",
      nav_c1: "Akun",
      nav_c2: "Grup",
      nav_c3: "Proxy",
      nav_c4: "Sinkron",
      nav_c5: "Otak & MCP",
      nav_c6: "Ekosistem",
      nav_download_btn: "Unduh",
      doc_kicker: "Buku Panduan Lengkap Multi Account Manager v0.7.0 · Panduan Bergambar",
      back_home: "← Kembali ke Beranda",
      doc_title: "Pengenalan Fitur & Panduan Lengkap Bergambar",
      doc_desc:
        "Mencakup 6 modul inti dalam 18 bagian praktis: instalasi awal, isolasi akun tingkat OS, impor Cookie, orkestrasi obrolan grup multi-AI, multi-peran Cue, pool proxy sing-box 4 platform, sinkronisasi real-time zero-knowledge, Computer Use, hingga jembatan MCP dua arah. Klik tangkapan layar mana pun untuk memperbesar.",
      toc_title: "Daftar Isi",
      toc_meta: "6 Bab · 18 Bagian",
      zoom_hint: "Klik perbesar",
      copy: "Salin",
      copied: "Tersalin",
      footer_sub: "Multi Account Manager",
      footer_community: "Komunitas",
    },
  };

  let currentLang = "en";
  let tocObserver = null;

  function safeStorageGet(key) {
    try {
      return localStorage.getItem(key);
    } catch {
      return null;
    }
  }

  function safeStorageSet(key, val) {
    try {
      localStorage.setItem(key, val);
    } catch {
      // ignore
    }
  }

  function applyTheme(theme) {
    if (theme === "dark" || theme === "light") {
      document.documentElement.setAttribute("data-theme", theme);
      safeStorageSet("am-theme", theme);
    }
  }

  function getResolvedTheme() {
    const explicit = document.documentElement.getAttribute("data-theme");
    if (explicit === "dark" || explicit === "light") return explicit;
    return window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light";
  }

  function openLightbox(src, caption) {
    const box = document.getElementById("lightbox");
    const img = document.getElementById("lightbox-img");
    const cap = document.getElementById("lightbox-caption");
    if (!box || !img || !cap) return;
    img.src = src;
    img.alt = caption || "";
    cap.textContent = caption || "";
    box.hidden = false;
  }

  function closeLightbox() {
    const box = document.getElementById("lightbox");
    if (box) box.hidden = true;
  }

  async function copyToClipboard(text, btn) {
    if (!text) return;
    try {
      await navigator.clipboard.writeText(text);
      const original = btn.textContent;
      btn.textContent = I18N[currentLang].copied;
      window.setTimeout(() => {
        btn.textContent = original;
      }, 1500);
    } catch {
      // ignore
    }
  }

  function buildGallery(images, wideThree) {
    const cols = Math.min(images.length, 4);
    const gallery = document.createElement("div");
    gallery.className = `guide-gallery cols-${cols}${wideThree ? " is-wide-thumbs" : ""}`;

    images.forEach((item) => {
      const fig = document.createElement("figure");
      fig.className = "guide-figure";
      fig.tabIndex = 0;
      fig.setAttribute("role", "button");
      fig.setAttribute("aria-label", `${item.caption} (${I18N[currentLang].zoom_hint})`);

      const img = document.createElement("img");
      img.src = item.src;
      img.alt = item.caption;
      img.loading = "lazy";

      const cap = document.createElement("figcaption");
      const capText = document.createElement("span");
      capText.textContent = item.caption;
      const hint = document.createElement("span");
      hint.className = "zoom-hint";
      hint.textContent = I18N[currentLang].zoom_hint;
      cap.append(capText, hint);

      fig.append(img, cap);
      const trigger = () => openLightbox(item.src, item.caption);
      fig.addEventListener("click", trigger);
      fig.addEventListener("keydown", (e) => {
        if (e.key === "Enter" || e.key === " ") {
          e.preventDefault();
          trigger();
        }
      });

      gallery.appendChild(fig);
    });

    return gallery;
  }

  function setupTocTracking() {
    if (tocObserver) tocObserver.disconnect();
    if (!("IntersectionObserver" in window)) return;

    const links = new Map();
    document.querySelectorAll(".doc-toc-sublink").forEach((a) => {
      const id = a.getAttribute("href")?.slice(1);
      if (id) links.set(id, a);
    });

    tocObserver = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          if (entry.isIntersecting) {
            links.forEach((el) => el.classList.remove("is-active"));
            const active = links.get(entry.target.id);
            if (active) active.classList.add("is-active");
          }
        });
      },
      { rootMargin: "-15% 0px -70% 0px", threshold: 0 }
    );

    document.querySelectorAll(".doc-sub-card[id]").forEach((sec) => tocObserver.observe(sec));
  }

  function renderPage() {
    const quickEl = document.getElementById("doc-quick-links");
    const tocEl = document.getElementById("doc-toc-nav");
    const articleEl = document.getElementById("doc-article");
    if (!quickEl || !tocEl || !articleEl) return;

    quickEl.innerHTML = "";
    tocEl.innerHTML = "";
    articleEl.innerHTML = "";

    CHAPTERS.forEach((chapter) => {
      const ch = chapter[currentLang];

      const pill = document.createElement("a");
      pill.className = "doc-quick-pill glass-chip";
      pill.href = `#${chapter.id}`;
      const pillNum = document.createElement("span");
      pillNum.className = "mono";
      pillNum.textContent = chapter.num;
      const pillTxt = document.createElement("span");
      pillTxt.textContent = ch.shortTitle;
      pill.append(pillNum, pillTxt);
      quickEl.appendChild(pill);

      const tocGroup = document.createElement("div");
      tocGroup.className = "doc-toc-group";

      const tocChLink = document.createElement("a");
      tocChLink.className = "doc-toc-chlink";
      tocChLink.href = `#${chapter.id}`;
      const chNum = document.createElement("span");
      chNum.className = "doc-toc-num mono";
      chNum.textContent = chapter.num;
      const chTxt = document.createElement("span");
      chTxt.textContent = ch.shortTitle;
      tocChLink.append(chNum, chTxt);
      tocGroup.appendChild(tocChLink);

      const tocSubList = document.createElement("div");
      tocSubList.className = "doc-toc-sublist";
      ch.sections.forEach((sec) => {
        const subLink = document.createElement("a");
        subLink.className = "doc-toc-sublink";
        subLink.href = `#${sec.id}`;
        const sNum = document.createElement("span");
        sNum.className = "mono";
        sNum.textContent = sec.num;
        const sTxt = document.createElement("span");
        sTxt.textContent = sec.title;
        subLink.append(sNum, sTxt);
        tocSubList.appendChild(subLink);
      });
      tocGroup.appendChild(tocSubList);
      tocEl.appendChild(tocGroup);

      const chBlock = document.createElement("section");
      chBlock.className = "doc-chapter glass-panel";
      chBlock.id = chapter.id;

      const chHeader = document.createElement("header");
      chHeader.className = "doc-chapter-head";

      const chBadge = document.createElement("span");
      chBadge.className = "showcase-tag mono";
      chBadge.textContent = `CHAPTER ${chapter.num}`;

      const chH2 = document.createElement("h2");
      chH2.textContent = ch.title;

      const chSub = document.createElement("p");
      chSub.className = "doc-chapter-sub";
      chSub.textContent = ch.subtitle;

      const chOverview = document.createElement("p");
      chOverview.className = "doc-chapter-overview";
      chOverview.textContent = ch.overview;

      const chTags = document.createElement("div");
      chTags.className = "guide-tags";
      ch.tags.forEach((t) => {
        const chip = document.createElement("span");
        chip.className = "mini-glass";
        chip.textContent = t;
        chTags.appendChild(chip);
      });

      chHeader.append(chBadge, chH2, chSub, chOverview, chTags);
      chBlock.appendChild(chHeader);

      const secList = document.createElement("div");
      secList.className = "doc-sub-list";

      ch.sections.forEach((sec) => {
        const card = document.createElement("article");
        card.className = "doc-sub-card glass-subcard";
        card.id = sec.id;

        const head = document.createElement("div");
        head.className = "doc-sub-head";

        const num = document.createElement("span");
        num.className = "step-num mono";
        num.textContent = sec.num;

        const titles = document.createElement("div");
        titles.className = "doc-sub-titles";

        const h3 = document.createElement("h3");
        h3.textContent = sec.title;

        const sub = document.createElement("p");
        sub.className = "doc-sub-subtitle";
        sub.textContent = sec.subtitle;

        titles.append(h3, sub);
        head.append(num, titles);
        card.appendChild(head);

        if (sec.summary) {
          const p = document.createElement("p");
          p.className = "guide-step-summary";
          p.textContent = sec.summary;
          card.appendChild(p);
        }

        if (sec.bullets && sec.bullets.length) {
          const ul = document.createElement("ul");
          ul.className = "guide-step-list";
          sec.bullets.forEach(([lead, body]) => {
            const li = document.createElement("li");
            const strong = document.createElement("strong");
            strong.textContent = lead;
            li.append(strong, document.createTextNode(body));
            ul.appendChild(li);
          });
          card.appendChild(ul);
        }

        if (sec.code) {
          const codeBox = document.createElement("div");
          codeBox.className = "guide-code-block";

          const codeHead = document.createElement("div");
          codeHead.className = "guide-code-head";

          const label = document.createElement("span");
          label.textContent = sec.code.label;

          const copyBtn = document.createElement("button");
          copyBtn.className = "copy-btn";
          copyBtn.type = "button";
          copyBtn.textContent = I18N[currentLang].copy;
          copyBtn.addEventListener("click", () => copyToClipboard(sec.code.text, copyBtn));

          codeHead.append(label, copyBtn);

          const pre = document.createElement("pre");
          const code = document.createElement("code");
          code.className = "mono";
          code.textContent = sec.code.text;
          pre.appendChild(code);

          codeBox.append(codeHead, pre);
          card.appendChild(codeBox);
        }

        if (sec.images && sec.images.length) {
          card.appendChild(buildGallery(sec.images, Boolean(sec.wideThree)));
        }

        if (sec.extraImages && sec.extraImages.length) {
          card.appendChild(buildGallery(sec.extraImages, true));
        }

        if (sec.callout) {
          const callout = document.createElement("div");
          callout.className = "guide-callout";
          callout.textContent = sec.callout;
          card.appendChild(callout);
        }

        secList.appendChild(card);
      });

      chBlock.appendChild(secList);
      articleEl.appendChild(chBlock);
    });

    setupTocTracking();
  }

  function applyLanguage(lang) {
    currentLang = lang === "id" ? "id" : "en";
    safeStorageSet("am-lang", currentLang);
    document.documentElement.lang = currentLang === "id" ? "id" : "en";
    document.title =
      currentLang === "id"
        ? "Pengenalan Fitur & Panduan Lengkap Bergambar · Multi Account Manager"
        : "Complete Features & Illustrated Guide · Multi Account Manager";

    const dict = I18N[currentLang];
    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const key = el.getAttribute("data-i18n");
      if (key && dict[key]) el.textContent = dict[key];
    });

    const langBtn = document.getElementById("lang-toggle");
    if (langBtn) langBtn.textContent = currentLang === "id" ? "EN" : "ID";

    renderPage();
  }

  function init() {
    const savedTheme = safeStorageGet("am-theme");
    if (savedTheme) applyTheme(savedTheme);

    const savedLang = safeStorageGet("am-lang");
    if (savedLang === "id" || savedLang === "en") {
      currentLang = savedLang;
    } else if (navigator.language && navigator.language.toLowerCase().startsWith("id")) {
      currentLang = "id";
    } else {
      currentLang = "en";
    }

    document.getElementById("theme-toggle")?.addEventListener("click", () => {
      applyTheme(getResolvedTheme() === "dark" ? "light" : "dark");
    });

    document.getElementById("lang-toggle")?.addEventListener("click", () => {
      applyLanguage(currentLang === "en" ? "id" : "en");
    });

    document.getElementById("lightbox-backdrop")?.addEventListener("click", closeLightbox);
    document.getElementById("lightbox-close")?.addEventListener("click", closeLightbox);
    document.addEventListener("keydown", (e) => {
      if (e.key === "Escape") closeLightbox();
    });

    applyLanguage(currentLang);

    if (window.location.hash) {
      const target = document.getElementById(window.location.hash.slice(1));
      if (target) {
        requestAnimationFrame(() => target.scrollIntoView());
      }
    }
  }

  document.addEventListener("DOMContentLoaded", init);
})();
