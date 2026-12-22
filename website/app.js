(() => {
  const REPO = "xmrr4t/multi-account-manager";
  const RELEASE_BASE = `https://github.com/${REPO}/releases/latest/download/`;

  const OS_DOWNLOADS = {
    macos: {
      file: "multi-account-manager-macos-universal.dmg",
      en: "Download for macOS",
      id: "Unduh untuk macOS",
    },
    windows: {
      file: "multi-account-manager-windows-x64-setup.exe",
      en: "Download for Windows",
      id: "Unduh untuk Windows",
    },
    android: {
      file: "multi-account-manager-android-universal-release.apk",
      en: "Download Android APK",
      id: "Unduh APK Android",
    },
    ios: {
      file: "multi-account-manager-ios-unsigned.ipa",
      en: "Download iOS IPA",
      id: "Unduh IPA iOS",
    },
  };

  const SHOWCASE_DATA = {
    group: {
      image: "./assets/desktop-group-chat.png",
      tag: "GROUP ORCHESTRATION",
      en: {
        alt: "Multi-AI group chat orchestration preview",
        title: "Bring AI assistants from different platforms into one group",
        desc: "Supports Parallel, Review Pipeline, A2A Relay, and Commander Delegation (1–3 rounds). Mention @member, @channel, or @all across web, protocol, built-in brain, and external API/CLI agents with inline PDF & media previews.",
        points: [
          "Auto-selects highest-quota account per channel with failure cooldown failover",
          "Shared context, reusable Skills, round summaries, and clean topic isolation",
          "Custom provider & group ordering plus drag-and-drop file uploads",
        ],
      },
      id: {
        alt: "Pratinjau orkestrasi obrolan grup multi-AI",
        title: "Gabungkan asisten AI dari berbagai platform ke dalam satu grup",
        desc: "Mendukung 4 mode kolaborasi: Paralel, Alur Ulasan, Estafet A2A, dan Delegasi Komandan (1–3 putaran). Sebut @anggota, @kanal, atau @semua lintas akun web, protokol langsung, otak bawaan, dan agen API/CLI eksternal lengkap dengan pratinjau PDF multi-halaman & media.",
        points: [
          "Otomatis memilih akun dengan kuota tertinggi per kanal disertai failover cooldown saat gagal",
          "Konteks bersama, Skills siap pakai, ringkasan putaran, dan isolasi topik baru yang bersih",
          "Urutan platform & grup dapat disesuaikan plus unggah lampiran seret-dan-lepas",
        ],
      },
    },
    overview: {
      image: "./assets/desktop-v05-overview.png",
      tag: "ISOLATED ACCOUNTS & QUOTA",
      en: {
        alt: "Accounts overview and quota dashboard preview",
        title: "Native per-account isolation with live quota visibility",
        desc: "Every account runs in its own OS-native storage container with one-click login, session keep-alive, and live quota monitoring. Automatically switches to the next healthy account on exhaustion.",
        points: [
          "Switch seamlessly between lightweight protocol messaging and embedded WebView",
          "Track live remaining quotas and login health with scheduled refresh",
          "Session export/import and custom download directory support",
        ],
      },
      id: {
        alt: "Pratinjau ringkasan akun dan dasbor kuota",
        title: "Isolasi native per akun dengan pantauan kuota real-time",
        desc: "Setiap akun berjalan di wadah penyimpanan tingkat OS terpisah lengkap dengan login sekali klik, keep-alive sesi, dan pemantauan kuota langsung. Otomatis beralih ke akun sehat berikutnya saat kuota habis atau terkena batas.",
        points: [
          "Beralih mulus antara obrolan protokol ringan dan WebView tertanam sesuai kebutuhan",
          "Pantau sisa kuota dan status login secara real-time dengan penyegaran manual/terjadwal",
          "Mendukung ekspor/impor sesi serta direktori unduhan file kustom",
        ],
      },
    },
    proxy: {
      image: "./assets/desktop-v05-proxy-pool.png",
      tag: "CROSS-PLATFORM PROXY POOL",
      en: {
        alt: "Cross-platform proxy pool preview",
        title: "Embedded sing-box proxy pool across desktop and mobile",
        desc: "Native sing-box on macOS, Windows, iOS, and Android. Import Clash/Base64 subscriptions, add HTTP/HTTPS/SOCKS5 nodes, chain global pre-proxies, and toggle IPv6 per account.",
        points: [
          "Resin {account}/{session}/{rand} templates with one-click IP rotation",
          "Desktop bypass-TUN option to avoid conflicts with system VPN tools",
          "Sync proxy pools across devices via end-to-end encrypted sync",
        ],
      },
      id: {
        alt: "Pratinjau pool proxy lintas platform",
        title: "Pool proxy sing-box tertanam di desktop dan seluler",
        desc: "Mesin sing-box native di macOS, Windows, iOS, dan Android. Impor langganan Clash/Base64, tambah node HTTP/HTTPS/SOCKS5, rantai pre-proxy global 2-hop, dan atur IPv6 agar setiap akun punya IP keluar sendiri.",
        points: [
          "Templat Resin {account}/{session}/{rand} dengan rotasi IP sekali klik saat terkena batas",
          "Opsi bypass-TUN di desktop agar tidak bentrok dengan VPN atau proxy global sistem",
          "Sinkronisasi pool proxy lintas perangkat dengan enkripsi ujung-ke-ujung",
        ],
      },
    },
    roles: {
      image: "./assets/desktop-v05-cue-roles.png",
      tag: "MULTI-ROLE ISOLATION",
      en: {
        alt: "Cue multi-role isolation preview",
        title: "Dedicated roles, Skills, and isolated memory per assistant",
        desc: "Assign distinct personas, Skills, and isolated contexts to assistants under the same provider. Chat 1-on-1 or drop them into group chats as reviewers, executors, or commanders.",
        points: [
          "Persistent conversation history and generated media files",
          "Attach external MCP servers and local Computer Use tools",
          "Built-in AI-accessible Markdown notebook for long-term memory",
        ],
      },
      id: {
        alt: "Pratinjau isolasi multi-peran Cue",
        title: "Peran khusus, Skills, dan memori terisolasi per asisten",
        desc: "Tetapkan persona terpisah, Skills khusus, dan konteks terisolasi untuk tiap asisten di bawah layanan yang sama. Gunakan untuk obrolan 1-lawan-1 atau masukkan ke grup multi-AI sebagai peninjau, eksekutor, maupun komandan.",
        points: [
          "Riwayat percakapan dan file media yang dihasilkan tersimpan permanen",
          "Terhubung dengan server MCP eksternal dan alat kontrol komputer lokal",
          "Buku catatan Markdown global yang dapat dibaca/ditulis AI untuk memori jangka panjang",
        ],
      },
    },
  };

  const I18N = {
    en: {
      skip: "Skip to content",
      brand: "Multi Account Manager",
      nav_showcase: "Preview",
      nav_capabilities: "Features",
      nav_guide: "Guide",
      nav_security: "Security",
      nav_download: "Download",
      nav_faq: "Community",
      hero_badge: "Tauri 2 Native · Apache-2.0 Open Source",
      hero_title_1: "Isolated AI Accounts,",
      hero_title_2: "Orchestrated in One Window.",
      hero_desc:
        "OS-native container isolation for every AI account with live quota failover, multi-AI group chats, built-in brain, local & remote Computer Use, bidirectional MCP bridge, and zero-knowledge sync.",
      hero_cta_primary: "Download Multi Account Manager",
      hero_cta_guide: "Visual Guide",
      hero_cta_source: "Source Code →",
      metric_platforms_val: "4 Native OS",
      metric_platforms: "macOS · Win · Mobile",
      metric_tools_val: "10 Tools",
      metric_tools: "Local / Remote Control",
      metric_crypto: "Zero-Knowledge Sync",
      hero_social_group: "QQ / WeChat Groups",
      hero_window_tag: "Multi-AI Group Chat",
      float_1_title: "Direct Protocol Engine",
      float_1_desc: "Lightweight · Switchable WebView",
      float_2_title: "Local & Remote Control",
      services_title: "Built-In Providers",
      service_ext: "Built-in Brain / API / CLI / Custom Sites",
      showcase_kicker: "Live Interface Preview",
      showcase_title: "Sessions, quotas, group chats & proxies in one screen",
      tab_group: "Group Orchestration",
      tab_overview: "Accounts & Quotas",
      tab_proxy: "Proxy Pool",
      tab_roles: "Cue Multi-Roles",
      cap_kicker: "v0.7.0 Capabilities",
      cap_title: "More than an account switcher — an agent workbench",
      b1_badge: "Built-in Brain & Computer Use",
      b1_title: "Local & Cross-Device Computer Control",
      b1_desc:
        "Configure Magpie, OpenAI, OpenRouter, Gemini, DeepSeek, or Ollama as the built-in brain — or let Muse, Hark, and Cue drive desktop tools directly. Control desktops remotely from mobile with E2EE.",
      b2_badge: "Bidirectional MCP Bridge",
      b2_title: "Connect Claude Code & External MCP",
      b2_desc:
        "Expose a loopback HTTP MCP Server with Bearer Token auth for Claude Code and Codex, while connecting external Stdio / HTTP MCP servers like Playwright and Filesystem.",
      b3_badge: "Cross-Platform Proxy Pool",
      b3_title: "Embedded sing-box & IP Rotation",
      b3_desc:
        "Native sing-box built into macOS, Windows, iOS, and Android. Supports Clash/Base64 subscriptions, IPv6, bypass-TUN, Resin dynamic IP rotation, and global pre-proxy chaining.",
      b3_chip: "1-Click Rotate IP",
      b4_badge: "Companion & Zero-Knowledge Sync",
      b4_title: "Browser Extension, IM Channels & Realtime Sync",
      b4_desc:
        "Chrome/Edge sidebar companion with hot-update & page automation, WeChat iLink & QQ Bot remote messaging, LAN QR, Docker / Cloudflare Workers self-hosted sync, WebDAV, and AI Markdown notebook.",
      b4_c1: "Chrome / Edge Extension",
      b4_c2: "WeChat iLink & QQ Bot",
      b4_c3: "Docker / CF Workers Sync",
      b4_c4: "AI Global Notebook",
      guide_kicker: "Features & Illustrated Guide",
      guide_title: "6 Chapters × 18 Illustrated Walkthroughs",
      guide_open_page: "Open Full Illustrated Guide →",
      gt_accounts: "Accounts & Cookies",
      gt_group: "Group Chat & Cue Roles",
      gt_proxy: "Proxy Pool & Exit IPs",
      gt_sync: "Multi-Device & Mobile",
      gt_brain: "Brain · Control · MCP",
      gt_ecosystem: "Extension · IM · Notebook",
      hub_c1_desc: "Native isolation, ChatGPT Dot OAuth / Xiaodou direct protocol, Cookie import & settings.",
      hub_c2_desc: "4 orchestration modes, @channel auto-failover, inline PDF previews & Cue role binding.",
      hub_c3_desc: "Embedded sing-box across 4 OSes, 2-hop pre-proxy, Resin IP rotation & Clash Verge script.",
      hub_c4_desc: "LAN QR transfer, encrypted relay, Docker / CF Workers realtime sync, WebDAV & .mam.",
      hub_c5_desc: "6 LLM presets, 10 desktop tools + kill switch, E2EE remote control & bidirectional MCP.",
      hub_c6_desc: "Chrome/Edge sidebar companion with hot-updates, WeChat/QQ channels & AI Markdown notebook.",
      sec_kicker: "Security & Privacy",
      sec_title: "Your credentials stay strictly under local control",
      sec_1_t: "OS-Native Isolation",
      sec_1_d:
        "Dedicated UUID WKWebsiteDataStore on macOS/iOS, isolated WebView2 profiles on Windows, and MULTI_PROFILE on Android keep every account strictly separated.",
      sec_2_t: "Zero-Knowledge AES-256-GCM",
      sec_2_d:
        "LAN QR, relay, and self-hosted sync encrypt payloads locally before transit. Encryption keys never reach servers.",
      sec_3_t: "Approvals & Emergency Stop",
      sec_3_d:
        "Built-in blocklists and tiered approval policies protect shell, file writes, payments, and deletions. Press Cmd/Ctrl+Shift+Esc to halt immediately.",
      sec_4_t: "Open Source & Verified",
      sec_4_d:
        "Apache-2.0 licensed with transparent GitHub Actions builds across all four platforms and SHA-256 verified in-app updates.",
      dl_kicker: "Get Started",
      dl_title: "Download Multi Account Manager for every platform",
      dl_sub: "In-place upgrades preserve all accounts and sessions. Recommended build is highlighted automatically.",
      dl_releases: "All Releases →",
      dl_rec: "For You",
      dl_macos_req: "macOS 14+ · Apple Silicon & Intel Universal",
      dl_macos_btn: "Download DMG",
      dl_win_req: "Windows 10 / 11 · x64 Installer",
      dl_win_btn: "Download Setup",
      dl_android_req: "Android 7.0+ · Universal APK (sing-box inside)",
      dl_android_btn: "Download APK",
      dl_ios_req: "iOS 17+ · Unsigned IPA (sideload, sing-box inside)",
      dl_ios_btn: "Download IPA",
      dl_ext_title: "Chrome / Edge Browser Companion",
      dl_ext_desc: "Sidebar multi-account chat & page automation with automatic hot-updates from the desktop app.",
      dl_ext_btn: "Download Extension ZIP",
      dl_cf_btn: "Deploy CF Sync Worker",
      tip_mac_q: "macOS says the app is damaged or unverified?",
      tip_mac_a: "Move Multi Account Manager.app into /Applications first, then clear the quarantine attribute since builds are not Apple-notarized:",
      tip_win_q: "Windows SmartScreen or iOS sideloading notes",
      tip_win_a:
        "On Windows SmartScreen click More info → Run anyway (WebView2 runtime required, built into Win11). On iOS sideload via Sideloadly / SideStore / AltStore and trust the profile in Settings.",
      copy: "Copy",
      copied: "Copied",
      faq_kicker: "FAQ & Community",
      faq_title: "Questions & Community",
      faq_1_q: "What accounts does Multi Account Manager use? Is it free?",
      faq_1_a:
        "Multi Account Manager is 100% free and open source (Apache-2.0). Sign in with your own AI service accounts or API keys; quotas come from your providers.",
      faq_2_q: "Can I use Computer Use without configuring Built-in Brain?",
      faq_2_a:
        "Yes. Once enabled, Muse, Hark, and Cue can invoke desktop automation tools directly without requiring an external LLM API key.",
      faq_3_q: "Does mobile support per-account proxies too?",
      faq_3_a:
        "Yes. Both iOS and Android embed native sing-box for Clash/Base64 subscriptions, per-account nodes, and HTTP / HTTPS / SOCKS5 proxies.",
      faq_4_q: "How do I self-host zero-knowledge realtime sync?",
      faq_4_a:
        "Run ghcr.io/xmrr4t/multi-account-manager-sync:latest via Docker or click Deploy CF Sync Worker above. LAN QR and WebDAV are also built in.",
      faq_5_q: "Where can I report bugs or request new platforms?",
      faq_5_a: "Join the community groups on the right or open an issue on GitHub with your version, OS, and repro steps.",
      comm_title: "Community",
      comm_desc: "Feedback · Platform requests · Multi-account workflows",
      comm_x_desc: "Follow updates, release previews & tips",
      comm_qq: "QQ Group 1",
      comm_qq2: "QQ Group 2",
      comm_wechat: "WeChat Group 1",
      comm_wechat2: "WeChat Group 2",
      comm_wechat_tip: "Scan to add & join",
      comm_wechat2_tip: "Scan to join Group 2",
      comm_show_qr: "Show QR",
      comm_hide_qr: "Hide QR",
      footer_sub: "Multi Account Manager",
      footer_releases: "Releases",
      footer_issues: "Issues",
    },
    id: {
      skip: "Lompat ke konten utama",
      brand: "Multi Account Manager",
      nav_showcase: "Pratinjau",
      nav_capabilities: "Fitur",
      nav_guide: "Panduan",
      nav_security: "Keamanan",
      nav_download: "Unduh",
      nav_faq: "Komunitas",
      hero_badge: "Tauri 2 Native · Sumber Terbuka Apache-2.0",
      hero_title_1: "Multi-Akun AI Terisolasi,",
      hero_title_2: "Orkestrasi dalam Satu Jendela.",
      hero_desc:
        "Isolasi wadah tingkat OS untuk setiap akun AI dengan failover kuota real-time, obrolan grup multi-AI, otak bawaan, kontrol komputer lokal & jarak jauh, jembatan MCP dua arah, serta sinkronisasi zero-knowledge.",
      hero_cta_primary: "Unduh Multi Account Manager",
      hero_cta_guide: "Panduan Bergambar",
      hero_cta_source: "Kode Sumber →",
      metric_platforms_val: "4 OS Native",
      metric_platforms: "macOS · Win · Seluler",
      metric_tools_val: "10 Alat",
      metric_tools: "Kontrol Lokal / Jarak Jauh",
      metric_crypto: "Sinkronisasi Zero-Knowledge",
      hero_social_group: "Grup QQ / WeChat",
      hero_window_tag: "Obrolan Grup Multi-AI",
      float_1_title: "Mesin Protokol Langsung",
      float_1_desc: "Ringan · Dapat Beralih ke WebView",
      float_2_title: "Kontrol Lokal & Jarak Jauh",
      services_title: "Layanan & Ekosistem Bawaan",
      service_ext: "Otak Bawaan / API / CLI / Situs Kustom",
      showcase_kicker: "Pratinjau Antarmuka Langsung",
      showcase_title: "Sesi, kuota, obrolan grup & proxy dalam satu layar",
      tab_group: "Orkestrasi Grup",
      tab_overview: "Akun & Kuota",
      tab_proxy: "Pool Proxy",
      tab_roles: "Multi-Peran Cue",
      cap_kicker: "Matriks Kemampuan v0.7.0",
      cap_title: "Lebih dari sekadar pengalih akun — ruang kerja agen AI",
      b1_badge: "Otak Bawaan & Computer Use",
      b1_title: "Kontrol Komputer Lokal & Lintas Perangkat",
      b1_desc:
        "Konfigurasikan Magpie, OpenAI, OpenRouter, Gemini, DeepSeek, atau Ollama sebagai otak bawaan — atau biarkan Muse, Hark, dan Cue langsung mengendalikan desktop. Kendalikan komputer dari ponsel secara terenkripsi E2EE.",
      b2_badge: "Jembatan MCP Dua Arah",
      b2_title: "Hubungkan Claude Code & MCP Eksternal",
      b2_desc:
        "Jalankan Local HTTP MCP Server di 127.0.0.1 dengan autentikasi Bearer Token untuk Claude Code dan Codex, sekaligus hubungkan server MCP Stdio / HTTP eksternal seperti Playwright dan Filesystem.",
      b3_badge: "Pool Proxy Lintas Platform",
      b3_title: "sing-box Tertanam & Rotasi IP Dinamis",
      b3_desc:
        "sing-box native tertanam di macOS, Windows, iOS, dan Android. Mendukung langganan Clash/Base64, IPv6, bypass-TUN, rotasi IP dinamis Resin, serta rantai pre-proxy global 2-hop.",
      b3_chip: "Ganti IP 1-Klik",
      b4_badge: "Ekstensi & Sinkronisasi Zero-Knowledge",
      b4_title: "Ekstensi Browser, Kanal IM & Sinkronisasi Real-Time",
      b4_desc:
        "Ekstensi bilah samping Chrome/Edge dengan hot-update & otomasi halaman, pesan jarak jauh WeChat iLink & QQ Bot, QR LAN, sinkronisasi mandiri Docker / Cloudflare Workers, WebDAV, serta buku catatan Markdown AI.",
      b4_c1: "Ekstensi Chrome / Edge",
      b4_c2: "WeChat iLink & QQ Bot",
      b4_c3: "Sinkronisasi Docker / CF Workers",
      b4_c4: "Buku Catatan Global AI",
      guide_kicker: "Pengenalan Fitur & Panduan Bergambar",
      guide_title: "6 Bab × 18 Panduan Praktis Bergambar",
      guide_open_page: "Buka Panduan Lengkap →",
      gt_accounts: "Akun & Cookie",
      gt_group: "Obrolan Grup & Peran Cue",
      gt_proxy: "Pool Proxy & IP Keluar",
      gt_sync: "Multi-Perangkat & Seluler",
      gt_brain: "Otak · Kontrol · MCP",
      gt_ecosystem: "Ekstensi · IM · Catatan",
      hub_c1_desc: "Isolasi wadah OS, protokol langsung ChatGPT Dot OAuth / Xiaodou, impor Cookie & pengaturan.",
      hub_c2_desc: "4 mode orkestrasi, failover otomatis @kanal, pratinjau PDF multi-halaman & pengikatan peran Cue.",
      hub_c3_desc: "sing-box tertanam di 4 OS, pre-proxy 2-hop, rotasi IP Resin & skrip Clash Verge.",
      hub_c4_desc: "Transfer QR LAN, relai terenkripsi, sinkronisasi real-time Docker / CF Workers, WebDAV & .mam.",
      hub_c5_desc: "6 preset LLM, 10 alat desktop + tombol henti darurat, kontrol jarak jauh E2EE & MCP dua arah.",
      hub_c6_desc: "Ekstensi bilah samping Chrome/Edge dengan hot-update, kanal WeChat/QQ & catatan Markdown AI.",
      sec_kicker: "Arsitektur Keamanan & Privasi",
      sec_title: "Kredensial akun Anda selalu berada sepenuhnya di kendali lokal",
      sec_1_t: "Isolasi Native Tingkat OS",
      sec_1_d:
        "WKWebsiteDataStore UUID terpisah di macOS/iOS, profil WebView2 terisolasi di Windows, dan MULTI_PROFILE di Android menjaga setiap akun benar-benar terpisah.",
      sec_2_t: "AES-256-GCM Zero-Knowledge",
      sec_2_d:
        "QR LAN, relai opsional, dan server sinkronisasi mandiri mengenkripsi data secara lokal sebelum dikirim. Kunci enkripsi tidak pernah menyentuh server.",
      sec_3_t: "Persetujuan Bertingkat & Henti Darurat",
      sec_3_d:
        "Daftar blokir bawaan dan kebijakan persetujuan melindungi shell, penulisan file, pembayaran, dan penghapusan. Tekan Cmd/Ctrl+Shift+Esc untuk berhenti seketika.",
      sec_4_t: "Sumber Terbuka & Terverifikasi",
      sec_4_d:
        "Berlisensi Apache-2.0 dengan build GitHub Actions yang transparan di keempat platform dan pembaruan dalam aplikasi terverifikasi SHA-256.",
      dl_kicker: "Mulai Sekarang",
      dl_title: "Unduh Multi Account Manager untuk semua platform",
      dl_sub: "Pembaruan langsung tetap menjaga semua akun dan sesi login. Paket yang disarankan untuk perangkat Anda ditandai otomatis.",
      dl_releases: "Semua Rilis →",
      dl_rec: "Disarankan",
      dl_macos_req: "macOS 14+ · Universal Apple Silicon & Intel",
      dl_macos_btn: "Unduh DMG",
      dl_win_req: "Windows 10 / 11 · Pemasang x64",
      dl_win_btn: "Unduh Pemasang",
      dl_android_req: "Android 7.0+ · APK Universal (sing-box tertanam)",
      dl_android_btn: "Unduh APK",
      dl_ios_req: "iOS 17+ · IPA Tanpa Tanda Tangan (sideload, sing-box tertanam)",
      dl_ios_btn: "Unduh IPA",
      dl_ext_title: "Ekstensi Pendamping Browser Chrome / Edge",
      dl_ext_desc: "Obrolan multi-akun di bilah samping & otomasi halaman web dengan pembaruan otomatis dari aplikasi desktop.",
      dl_ext_btn: "Unduh ZIP Ekstensi",
      dl_cf_btn: "Deploy Worker Sinkronisasi CF",
      tip_mac_q: "macOS menampilkan pesan aplikasi rusak atau pengembang tidak terverifikasi?",
      tip_mac_a: "Pindahkan Multi Account Manager.app ke folder /Applications terlebih dahulu, lalu hapus atribut karantina karena build belum dinotarisasi Apple:",
      tip_win_q: "Catatan Windows SmartScreen atau sideloading iOS",
      tip_win_a:
        "Saat Windows SmartScreen muncul, klik More info → Run anyway (memerlukan runtime WebView2, sudah bawaan di Win11). Di iOS, lakukan sideload via Sideloadly / SideStore / AltStore lalu percayai profil di Pengaturan.",
      copy: "Salin",
      copied: "Tersalin",
      faq_kicker: "FAQ & Komunitas",
      faq_title: "Pertanyaan Umum & Komunitas",
      faq_1_q: "Akun apa yang digunakan Multi Account Manager? Apakah gratis?",
      faq_1_a:
        "Multi Account Manager 100% gratis dan sumber terbuka (Apache-2.0). Anda masuk menggunakan akun layanan AI atau API Key milik Anda sendiri; kuota berasal dari penyedia masing-masing.",
      faq_2_q: "Bisakah menggunakan Computer Use tanpa mengatur Otak Bawaan?",
      faq_2_a:
        "Bisa. Setelah kontrol komputer diaktifkan, Muse, Hark, dan Cue dapat langsung memanggil alat otomasi desktop tanpa wajib mengatur API LLM pihak ketiga.",
      faq_3_q: "Apakah versi seluler juga mendukung proxy terpisah per akun?",
      faq_3_a:
        "Ya. Baik iOS maupun Android sudah menyertakan mesin sing-box native untuk langganan Clash/Base64, node per akun, serta proxy HTTP / HTTPS / SOCKS5.",
      faq_4_q: "Bagaimana cara menghosting sendiri sinkronisasi real-time zero-knowledge?",
      faq_4_a:
        "Jalankan ghcr.io/xmrr4t/multi-account-manager-sync:latest lewat Docker atau klik tombol Deploy Worker Sinkronisasi CF di atas. QR LAN dan WebDAV juga sudah tersedia.",
      faq_5_q: "Di mana saya bisa melaporkan bug atau meminta dukungan platform baru?",
      faq_5_a: "Bergabunglah dengan grup komunitas di samping atau buka Issue di GitHub dengan menyertakan versi aplikasi, sistem operasi, dan langkah reproduksi.",
      comm_title: "Komunitas",
      comm_desc: "Masukan · Permintaan platform · Alur kerja multi-agen",
      comm_x_desc: "Ikuti pembaruan, pratinjau rilis & tips fitur baru",
      comm_qq: "Grup QQ 1",
      comm_qq2: "Grup QQ 2",
      comm_wechat: "Grup WeChat 1",
      comm_wechat2: "Grup WeChat 2",
      comm_wechat_tip: "Pindai untuk tambah & masuk grup",
      comm_wechat2_tip: "Pindai untuk masuk Grup 2",
      comm_show_qr: "Lihat QR",
      comm_hide_qr: "Tutup QR",
      footer_sub: "Multi Account Manager",
      footer_releases: "Rilis",
      footer_issues: "Laporan Masalah",
    },
  };

  let currentLang = "en";
  let activeTab = "group";
  let activeQr = null;
  let detectedOs = detectOs();

  const QR_INFO = {
    qq2: {
      src: "./assets/community-qr-2.jpg",
      en: "QQ Group 2 (1130656944)",
      id: "Grup QQ 2 (1130656944)",
    },
    wechat2: {
      src: "./assets/community-wechat-qr-2.jpg",
      en: "WeChat Group 2 (Scan to join)",
      id: "Grup WeChat 2 (Pindai untuk bergabung)",
    },
    qq: {
      src: "./assets/community-qr.jpg",
      en: "QQ Group 1 (1134249277)",
      id: "Grup QQ 1 (1134249277)",
    },
    wechat: {
      src: "./assets/community-wechat-qr.jpg",
      en: "WeChat Group 1 (Scan to join)",
      id: "Grup WeChat 1 (Pindai untuk bergabung)",
    },
  };

  function detectOs() {
    const ua = navigator.userAgent || "";
    const platform = navigator.platform || "";
    if (/Android/i.test(ua)) return "android";
    if (/iPhone|iPad|iPod/i.test(ua) || (platform === "MacIntel" && navigator.maxTouchPoints > 1)) {
      return "ios";
    }
    if (/Win/i.test(platform) || /Windows/i.test(ua)) return "windows";
    if (/Mac/i.test(platform) || /Mac OS/i.test(ua)) return "macos";
    return null;
  }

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

  function positionShowcaseSlider() {
    const slider = document.getElementById("showcase-slider");
    const activeBtn = document.querySelector('[data-tab-group="showcase"] .tab-btn.is-active');
    if (!slider || !activeBtn) return;
    slider.style.width = `${activeBtn.offsetWidth}px`;
    slider.style.transform = `translateX(${activeBtn.offsetLeft}px)`;
  }

  function renderShowcase(tabKey, animate = true) {
    const entry = SHOWCASE_DATA[tabKey] || SHOWCASE_DATA.group;
    const copy = entry[currentLang];
    const img = document.getElementById("showcase-image");
    const badge = document.getElementById("showcase-badge");
    const heading = document.getElementById("showcase-heading");
    const desc = document.getElementById("showcase-copy");
    const pointsEl = document.getElementById("showcase-points");

    if (badge) badge.textContent = entry.tag;
    if (heading) heading.textContent = copy.title;
    if (desc) desc.textContent = copy.desc;

    if (pointsEl) {
      pointsEl.innerHTML = "";
      copy.points.forEach((text) => {
        const li = document.createElement("li");
        li.textContent = text;
        pointsEl.appendChild(li);
      });
    }

    if (img) {
      const applyImg = () => {
        img.src = entry.image;
        img.alt = copy.alt;
        img.classList.remove("is-switching");
      };
      if (animate && img.getAttribute("src") !== entry.image) {
        img.classList.add("is-switching");
        window.setTimeout(applyImg, 130);
      } else {
        applyImg();
      }
    }

    document.querySelectorAll('[data-tab-group="showcase"] .tab-btn').forEach((btn) => {
      const isCurrent = btn.dataset.tab === tabKey;
      btn.classList.toggle("is-active", isCurrent);
      btn.setAttribute("aria-selected", String(isCurrent));
    });

    positionShowcaseSlider();
  }

  function updateOsRecommendation() {
    const heroBtn = document.getElementById("hero-download-btn");
    const heroLabel = document.getElementById("hero-download-label");
    document.querySelectorAll(".dl-card").forEach((card) => {
      card.classList.toggle("is-recommended", card.dataset.os === detectedOs);
    });

    if (detectedOs && OS_DOWNLOADS[detectedOs] && heroBtn && heroLabel) {
      const target = OS_DOWNLOADS[detectedOs];
      heroBtn.setAttribute("href", `${RELEASE_BASE}${target.file}`);
      heroLabel.textContent = target[currentLang];
    } else if (heroBtn && heroLabel) {
      heroBtn.setAttribute("href", "#download");
      heroLabel.textContent = I18N[currentLang].hero_cta_primary;
    }
  }

  function syncQrDrawer() {
    const drawer = document.getElementById("qr-drawer");
    const titleEl = document.getElementById("qr-drawer-title");
    const imgEl = document.getElementById("qr-drawer-img");
    const dict = I18N[currentLang];

    document.querySelectorAll("[data-qr-toggle]").forEach((btn) => {
      const isOpen = activeQr === btn.dataset.qrToggle;
      btn.classList.toggle("is-open", isOpen);
      btn.setAttribute("aria-expanded", String(isOpen));
      btn.textContent = isOpen ? dict.comm_hide_qr : dict.comm_show_qr;
    });

    if (!drawer || !titleEl || !imgEl) return;
    if (!activeQr || !QR_INFO[activeQr]) {
      drawer.hidden = true;
      return;
    }

    const info = QR_INFO[activeQr];
    titleEl.textContent = info[currentLang];
    imgEl.src = info.src;
    imgEl.alt = info[currentLang];
    drawer.hidden = false;
  }

  function applyLanguage(lang) {
    currentLang = lang === "id" ? "id" : "en";
    safeStorageSet("am-lang", currentLang);
    document.documentElement.lang = currentLang === "id" ? "id" : "en";
    document.title =
      currentLang === "id"
        ? "Multi Account Manager · Ruang Kerja Multi-Akun & Kolaborasi Agen AI"
        : "Multi Account Manager · AI Workspace";

    const dict = I18N[currentLang];
    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const key = el.getAttribute("data-i18n");
      if (key && dict[key]) el.textContent = dict[key];
    });

    const langBtn = document.getElementById("lang-toggle");
    if (langBtn) langBtn.textContent = currentLang === "id" ? "EN" : "ID";

    updateOsRecommendation();
    renderShowcase(activeTab, false);
    syncQrDrawer();
  }

  async function fetchLatestRelease() {
    try {
      const res = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, {
        headers: { Accept: "application/vnd.github+json" },
      });
      if (!res.ok) return;
      const data = await res.json();
      if (data && typeof data.tag_name === "string" && data.tag_name.trim()) {
        const pill = document.getElementById("release-version");
        if (pill) pill.textContent = data.tag_name.trim();
      }
    } catch {
      // keep fallback version
    }
  }

  function setupSheenCards() {
    if (window.matchMedia("(pointer: coarse)").matches) return;
    document.querySelectorAll(".sheen-card").forEach((card) => {
      card.addEventListener("pointermove", (e) => {
        const rect = card.getBoundingClientRect();
        card.style.setProperty("--mx", `${e.clientX - rect.left}px`);
        card.style.setProperty("--my", `${e.clientY - rect.top}px`);
      });
    });
  }

  function setupReveal() {
    const items = document.querySelectorAll(".reveal");
    if (!("IntersectionObserver" in window) || window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
      items.forEach((el) => el.classList.add("is-visible"));
      return;
    }
    const observer = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          if (entry.isIntersecting) {
            entry.target.classList.add("is-visible");
            observer.unobserve(entry.target);
          }
        });
      },
      { threshold: 0.1, rootMargin: "0px 0px -32px 0px" }
    );
    items.forEach((el) => observer.observe(el));
  }

  function setupCopyButtons() {
    document.querySelectorAll("[data-copy-target], [data-copy-text]").forEach((btn) => {
      btn.addEventListener("click", async () => {
        const targetId = btn.getAttribute("data-copy-target");
        const directText = btn.getAttribute("data-copy-text");
        const text = targetId ? document.getElementById(targetId)?.textContent?.trim() : directText;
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
      });
    });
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

    document.querySelectorAll('[data-tab-group="showcase"] .tab-btn').forEach((btn) => {
      btn.addEventListener("click", () => {
        const tab = btn.dataset.tab;
        if (!tab || tab === activeTab) return;
        activeTab = tab;
        renderShowcase(tab, true);
      });
    });

    document.querySelectorAll("[data-qr-toggle]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const key = btn.dataset.qrToggle;
        activeQr = activeQr === key ? null : key;
        syncQrDrawer();
      });
    });

    document.getElementById("qr-drawer-close")?.addEventListener("click", () => {
      activeQr = null;
      syncQrDrawer();
    });

    window.addEventListener("resize", positionShowcaseSlider);

    applyLanguage(currentLang);
    setupSheenCards();
    setupReveal();
    setupCopyButtons();
    fetchLatestRelease();

    requestAnimationFrame(positionShowcaseSlider);
    if (document.fonts && document.fonts.ready) {
      document.fonts.ready.then(positionShowcaseSlider);
    }
  }

  document.addEventListener("DOMContentLoaded", init);
})();
