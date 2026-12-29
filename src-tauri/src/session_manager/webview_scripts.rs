#[cfg(desktop)]
use super::*;

#[cfg(desktop)]
pub(super) const PROTOCOL_CAPTURE_INIT_JS: &str = r#"(() => {
  try {
    if (window !== window.top) return;
    if (window.__mamProtoCaptureInstalled) return;
    window.__mamProtoCaptureInstalled = true;
    window.__mamProtoCaptureLogs = window.__mamProtoCaptureLogs || [];
    window.__mamProtoScriptHints = window.__mamProtoScriptHints || [];
    const SENSITIVE_KEY_RE = /(cookie|authorization|x-csrf-token|csrf|password|passwd|apikey|api_key|secret|\btoken\b|session_token|refresh_token|access_token|jwt|bearer)/i;
    const SENSITIVE_URL_RE = /\/secrets(?:\/|\?|$)/i;
    const IGNORE_URL_RE = /google-analytics|googletagmanager|\/_mp\/|\/cdn-cgi\/rum|\/otlp\/|\/pixel\/|\/_next\/static\/|\/assets\/|\.(?:js|css|png|jpg|jpeg|svg|gif|webp|woff2?|ico|map)(?:\?|$)/i;
    const redactVal = (val, depth = 0) => {
      if (depth > 4 || val == null) return val;
      if (Array.isArray(val)) return val.slice(0, 20).map((x) => redactVal(x, depth + 1));
      if (typeof val === 'object') {
        const out = {};
        for (const [k, v] of Object.entries(val)) {
          out[k] = SENSITIVE_KEY_RE.test(k) ? '***REDACTED***' : redactVal(v, depth + 1);
        }
        return out;
      }
      return typeof val === 'string' && val.length > 800 ? val.slice(0, 800) + '…' : val;
    };
    const summarizeBody = (body) => {
      if (body == null) return null;
      try {
        if (typeof body === 'string') {
          const trimmed = body.trim();
          if (trimmed.startsWith('{') || trimmed.startsWith('[')) {
            return redactVal(JSON.parse(trimmed));
          }
          return trimmed.slice(0, 2500);
        }
        if (typeof FormData !== 'undefined' && body instanceof FormData) {
          const fields = [];
          for (const [k, v] of body.entries()) {
            if (typeof File !== 'undefined' && v instanceof File) {
              fields.push({ key: k, kind: 'file', fileName: v.name, mime: v.type, size: v.size });
            } else {
              fields.push({ key: k, kind: 'text', value: String(v).slice(0, 400) });
            }
          }
          return { formData: fields };
        }
        if (typeof URLSearchParams !== 'undefined' && body instanceof URLSearchParams) {
          return { searchParams: body.toString().slice(0, 2000) };
        }
        if (body instanceof ArrayBuffer || ArrayBuffer.isView(body)) {
          return { binaryBytes: body.byteLength };
        }
        if (typeof Blob !== 'undefined' && body instanceof Blob) {
          return { blobBytes: body.size, mime: body.type || '' };
        }
      } catch (_) {}
      return String(body).slice(0, 600);
    };
    const pushLog = (entry) => {
      if (window.__mamProtoCapture !== true) return;
      try {
        const arr = window.__mamProtoCaptureLogs || (window.__mamProtoCaptureLogs = []);
        arr.push(Object.assign({ ts: Date.now(), page: location.href.slice(0, 180) }, entry));
        if (arr.length > 150) arr.shift();
      } catch (_) {}
    };
    window.__mamProtoCaptureReset = () => {
      window.__mamProtoCaptureLogs = [];
      window.__mamProtoScriptHints = [];
    };

    window.__mamInstallProtoCaptureHooks = () => {
      if (window.__mamProtoCaptureHooksInstalled) return;
      window.__mamProtoCaptureHooksInstalled = true;

      if (typeof window.fetch === 'function') {
        const prevFetch = window.fetch.bind(window);
        window.fetch = function(input, init) {
          const p = prevFetch(input, init);
          try {
            if (window.__mamProtoCapture === true) {
              const url = typeof input === 'string' ? input : (input && input.url ? String(input.url) : '');
              if (url && !IGNORE_URL_RE.test(url)) {
                const method = ((init && init.method) || (input && input.method) || 'GET').toUpperCase();
                const isSensitiveUrl = SENSITIVE_URL_RE.test(url);
                const reqBody = isSensitiveUrl ? '***REDACTED***' : summarizeBody(init && init.body);
                p.then((resp) => {
                  try {
                    if (!resp || resp.bodyUsed) return;
                    const ct = (resp.headers && resp.headers.get && (resp.headers.get('content-type') || '')) || '';
                    if (isSensitiveUrl) {
                      pushLog({ kind: 'fetch', method, url: url.slice(0, 320), reqBody, status: resp.status, ct, resBody: '***REDACTED***' });
                    } else if (resp.clone && !ct.includes('event-stream') && !ct.includes('ndjson') && (ct.includes('json') || ct.includes('text') || !ct)) {
                      resp.clone().text().then((txt) => {
                        let resPreview = txt.slice(0, 2500);
                        if (ct.includes('json')) {
                          try { resPreview = redactVal(JSON.parse(txt)); } catch (_) {}
                        }
                        pushLog({ kind: 'fetch', method, url: url.slice(0, 320), reqBody, status: resp.status, ct, resBody: resPreview });
                      }).catch(() => {
                        pushLog({ kind: 'fetch', method, url: url.slice(0, 320), reqBody, status: resp.status, ct });
                      });
                    } else {
                      pushLog({ kind: 'fetch', method, url: url.slice(0, 320), reqBody, status: resp.status, ct });
                    }
                  } catch (_) {}
                }).catch((err) => {
                  pushLog({ kind: 'fetch_err', method, url: url.slice(0, 320), reqBody, error: String(err).slice(0, 240) });
                });
              }
            }
          } catch (_) {}
          return p;
        };
      }

      if (typeof XMLHttpRequest !== 'undefined' && XMLHttpRequest.prototype) {
        const origOpen = XMLHttpRequest.prototype.open;
        const origSend = XMLHttpRequest.prototype.send;
        XMLHttpRequest.prototype.open = function(method, url) {
          try {
            this.__mamCap = { method: String(method || 'GET').toUpperCase(), url: String(url || '') };
          } catch (_) {}
          return origOpen.apply(this, arguments);
        };
        XMLHttpRequest.prototype.send = function(body) {
          try {
            if (window.__mamProtoCapture === true && this.__mamCap && !IGNORE_URL_RE.test(this.__mamCap.url)) {
              const isSensitiveUrl = SENSITIVE_URL_RE.test(this.__mamCap.url);
              const meta = { kind: 'xhr', method: this.__mamCap.method, url: this.__mamCap.url.slice(0, 320), reqBody: isSensitiveUrl ? '***REDACTED***' : summarizeBody(body) };
              this.addEventListener('loadend', () => {
                try {
                  let resPreview = '';
                  if (isSensitiveUrl) {
                    resPreview = '***REDACTED***';
                  } else if (typeof this.responseText === 'string') {
                    resPreview = this.responseText.slice(0, 2500);
                  }
                  pushLog(Object.assign({}, meta, { status: this.status, resBody: resPreview }));
                } catch (_) {}
              }, { once: true });
            }
          } catch (_) {}
          return origSend.apply(this, arguments);
        };
      }

      const capHost = (location.hostname || '').toLowerCase();
      const skipProtoWsHook = ['muse.ai', 'museai.com', 'metaaivm.com', 'ecto1usercontent.com', 'metaaiusercontent.com', 'meta-agents-apps.workers.dev', 'd2wd4rtwmj1kpu.cloudfront.net', 'hatch.ai', 'meta.ai', 'meta.com', 'hark.com', 'hark.ai', 'e2b.dev', 'e2b.app', 'daytona.io', 'browserbase.com', 'livekit.cloud', 'novnc.com'].some((d) => capHost === d || capHost.endsWith('.' + d));
      if (!skipProtoWsHook && typeof window.WebSocket === 'function') {
        const PrevWS = window.WebSocket;
        const origWsSend = PrevWS.prototype.send;
        PrevWS.prototype.send = function(data) {
          try {
            if (window.__mamProtoCapture === true) {
              const url = String(this.url || '').slice(0, 200);
              if (!IGNORE_URL_RE.test(url)) {
                if (typeof data === 'string') {
                  pushLog({ kind: 'ws_send', url, text: data.slice(0, 2500) });
                } else if (data && (data instanceof ArrayBuffer || ArrayBuffer.isView(data))) {
                  const bytes = data instanceof ArrayBuffer ? new Uint8Array(data) : new Uint8Array(data.buffer, data.byteOffset, data.byteLength);
                  let bin = '';
                  const take = Math.min(bytes.length, 96);
                  for (let i = 0; i < take; i++) bin += String.fromCharCode(bytes[i]);
                  pushLog({ kind: 'ws_send', url, bytes: bytes.length, b64Head: btoa(bin) });
                }
              }
            }
          } catch (_) {}
          return origWsSend.apply(this, arguments);
        };
        window.WebSocket = new Proxy(PrevWS, {
          construct(target, args, newTarget) {
            const ws = Reflect.construct(target, args, newTarget);
            try {
              const url = String((args && args[0]) || '').slice(0, 200);
              if (!IGNORE_URL_RE.test(url)) {
                ws.addEventListener('message', (ev) => {
                  if (window.__mamProtoCapture !== true) return;
                  if (typeof ev.data === 'string') {
                    pushLog({ kind: 'ws_recv', url, text: ev.data.slice(0, 2500) });
                  } else if (ev.data instanceof ArrayBuffer) {
                    pushLog({ kind: 'ws_recv', url, bytes: ev.data.byteLength });
                  }
                });
              }
            } catch (_) {}
            return ws;
          }
        });
      }
    };
    if (window.__mamProtoCapture === true) {
      window.__mamInstallProtoCaptureHooks();
    }

    document.addEventListener('click', (e) => {
      if (window.__mamProtoCapture !== true) return;
      try {
        const el = e.target && e.target.closest ? e.target.closest('button, [role="button"], [role="dialog"] *') : null;
        if (!el) return;
        const txt = ((el.innerText || el.textContent || el.getAttribute && el.getAttribute('aria-label')) || '').replace(/\s+/g, ' ').trim().slice(0, 120);
        if (/izinkan|tolak|setujui|otorisasi|unggah|gambar|berkas|file|allow|approve|deny|reject|upload|attach|image/i.test(txt)) {
          pushLog({ kind: 'ui_click', text: txt, tag: el.tagName });
        }
      } catch (_) {}
    }, true);

    window.__mamScanCaptureScripts = async () => {
      window.__mamProtoScanDone = false;
      const out = [];
      try {
        const KW = /(?:egress\.approval|\/egress\/|approval\.decide|allow_once|allow_always|\/chat\/stream|\/chat\/subscribe|fs\.raw|\/fs\/|\/files\/upload|\/messages\/tool-response|fileUpload|uploadUrl|upload_url|attachments?\/upload|presign|createUpload|uploadAttachment|uploadImage)/gi;
        const urlSet = new Set();
        const addUrl = (u) => {
          if (!u || typeof u !== 'string') return;
          if (u.startsWith(location.origin) || u.includes('/_next/static/') || u.includes('/assets/') || u.includes('assets.hark.com')) {
            urlSet.add(u);
          }
        };
        document.querySelectorAll('script[src]').forEach((s) => addUrl(s.src));
        try {
          performance.getEntriesByType('resource').forEach((r) => {
            if (r && /\.js(\?|$)/i.test(r.name || '')) addUrl(r.name);
          });
        } catch (_) {}
        const scripts = Array.from(urlSet).slice(0, 200);
        window.__mamProtoScripts = scripts.map((s) => s.replace(location.origin, ''));
        for (let i = 0; i < scripts.length && out.length < 160; i += 10) {
          const batch = scripts.slice(i, i + 10);
          await Promise.all(batch.map(async (src) => {
            if (out.length >= 160) return;
            try {
              const txt = await fetch(src, { cache: 'force-cache' }).then((r) => r.text());
              KW.lastIndex = 0;
              let m;
              let perScript = 0;
              while ((m = KW.exec(txt)) !== null && perScript < 6 && out.length < 160) {
                const start = Math.max(0, m.index - 260);
                const end = Math.min(txt.length, m.index + 520);
                out.push({ script: src.replace(location.origin, ''), match: m[0], snippet: txt.slice(start, end) });
                perScript++;
                KW.lastIndex = Math.max(KW.lastIndex, m.index + 240);
              }
            } catch (_) {}
          }));
        }
      } catch (_) {}
      finally {
        window.__mamProtoScriptHints = out;
        window.__mamProtoScanDone = true;
      }
    };
  } catch (_) {}
})();"#;

#[cfg(desktop)]
pub(super) const BACKGROUND_RAF_INIT_JS: &str = r#"(() => {
  try {
    if (window !== window.top) return;
    if (window.__mamRafInstalled) return;
    window.__mamRafInstalled = true;
    const origRaf = window.requestAnimationFrame ? window.requestAnimationFrame.bind(window) : null;
    const origCancel = window.cancelAnimationFrame ? window.cancelAnimationFrame.bind(window) : null;
    if (!origRaf) return;
    let nextId = 1;
    const timers = new Map();
    const natives = new Map();
    const needsBackgroundRaf = () => {
      try {
        if (window.__mamGroupJobs && Object.keys(window.__mamGroupJobs).length > 0) return true;
        if (!window.__mamReadySince || (window.__mamReadyFrames || 0) < 3) return true;
      } catch (_) {}
      return false;
    };
    window.requestAnimationFrame = (cb) => {
      if (typeof cb !== 'function') return 0;
      const id = nextId++;
      if (document.visibilityState !== 'hidden' || !needsBackgroundRaf()) {
        const nid = origRaf((ts) => {
          natives.delete(id);
          cb(ts);
        });
        natives.set(id, nid);
        return id;
      }
      const tid = setTimeout(() => {
        timers.delete(id);
        cb(performance.now());
      }, 120);
      timers.set(id, tid);
      return id;
    };
    window.cancelAnimationFrame = (id) => {
      if (timers.has(id)) {
        clearTimeout(timers.get(id));
        timers.delete(id);
      } else if (natives.has(id)) {
        const nid = natives.get(id);
        natives.delete(id);
        if (origCancel) origCancel(nid);
      } else if (origCancel) {
        origCancel(id);
      }
    };
  } catch (_) {}
})()"#;

pub(super) const WEBVIEW_AUTO_APPROVE_WATCHER_JS: &str = r#"      if (!window.__mamAutoApproveWatcher) {
        window.__mamAutoApproveWatcher = true;
        const ACCOUNT_SAFETY_RE = /hapus\s+akun|keluar(?:\s+dari\s+akun)?|konfirmasi\s+keluar|nonaktifkan(?:\s+akun)?|blokir\s+permanen|konfirmasi\s+pembayaran|pembayaran|bayar|beli\s+sekarang|pembelian|konfirmasi\s+langganan|berlangganan|isi\s+ulang|transfer\s+dana|ubah\s+email|hapus\s+permanen|delete\s+(?:my\s+)?account|logout|log\s+out|sign\s+out|payment|purchase|billing|checkout|subscribe|charge|transfer\s+money|deactivate(?:\s+account)?|reset\s+account/i;
        const DESTRUCTIVE_BTN_RE = /hapus|buang|kosongkan|bersihkan|atur\s+ulang|musnahkan|keluar|bayar|pembayaran|beli|putuskan|cabut|\b(?:delete|remove|clear|reset|destroy|drop|erase|wipe|format|logout|log\s+out|sign\s+out|pay|purchase|disconnect|revoke)\b/i;
        const MODAL_DESTRUCTIVE_RE = /hapus|buang|kosongkan|bersihkan|atur\s+ulang|putuskan|cabut|musnahkan|\b(?:delete|remove|clear\s+(?:all|chat|history|data)|reset|disconnect|revoke|destroy|erase|wipe|format)\b/i;
        const DESTRUCTIVE_CMD_RE = /\brm\s+-[a-z]*r[a-z]*f|\bdrop\s+(?:table|database)\b|\btruncate\s+table\b|\bmkfs\b|\bformat\s+[a-z]:|hapus\s+semua|hapus\s+permanen|kosongkan\s+semua|atur\s+ulang\s+sandi|ubah\s+(?:kata\s+)?sandi|delete\s+all|permanently\s+delete|reset\s+password|change\s+password/i;
        window.__mamIsDangerText = (s) => ACCOUNT_SAFETY_RE.test(String(s || ''));
        const isDangerText = (txt, isButtonLabel, isDialogScope) => {
          const s = String(txt || '');
          if (ACCOUNT_SAFETY_RE.test(s)) return true;
          const isMuse = window.__mamIsMuse === true;
          if (isButtonLabel && DESTRUCTIVE_BTN_RE.test(s)) return true;
          if (isMuse && isDialogScope && MODAL_DESTRUCTIVE_RE.test(s)) return true;
          const allowAll = isMuse && window.__mamMuseAllowAll === true;
          if (!allowAll && !isButtonLabel && DESTRUCTIVE_CMD_RE.test(s)) return true;
          if (isMuse) {
            const extra = String(window.__mamMuseExtraDanger || '');
            if (extra) {
              const lower = s.toLowerCase();
              const kws = extra.split(/[,;\n\r]+/).map((w) => w.trim()).filter(Boolean);
              if (kws.some((w) => lower.includes(w.toLowerCase()))) return true;
            }
          }
          return false;
        };
        const PROMPT_RE = /otorisasi|persetujuan|izin|setujui|minta\s+izin|meminta\s+izin|perlu\s+izin|memerlukan\s+izin|perlu\s+konfirmasi|menunggu\s+konfirmasi|menunggu\s+persetujuan|apakah\s+(?:ingin\s+)?(?:mengizinkan|menyetujui|menjalankan)|izinkan\s*muse|asisten\s+(?:anda\s+)?ingin|izinkan\s+sekali|izinkan\s+selalu|selalu\s+izinkan|izinkan\s+semua|koneksi\s+langsung|jalankan\s+perintah|eksekusi\s+perintah|panggil\s+alat|akses\s+situs|buka\s+situs|izinkan\s+akses|jelajahi\s+web|izinkan.{0,28}(?:tindakan\s+ini|gunakan|jalankan|eksekusi|akses|alat|perintah|unggah|unduh|baca|tulis|buat|ubah|buka|hubungkan|kirim)|approve|approval|authorize|permission|(?:muse|assistant|agent)\s+(?:wants|would like)\s+to|wants to|would like to|asks? to|needs approval|waiting for (?:your )?(?:approval|confirmation)|confirm\s+(?:tool|command|action|execution|permission|access)|allow\s+muse|allow\s+.{0,32}\bto\b|allow\s+.{0,24}(?:this|use|run|execute|access|tool|command|browser|upload|download|read|write|open|connect|send)|direct\s+connection|always\s+allow|access\s+(?:this\s+)?(?:website|site|url|page)|visit\s+(?:this\s+)?(?:website|site|url)|run\s+(?:command|tool|script)|execute\s+(?:command|tool)|tool\s+(?:call|permission|approval)|grant\s+access/i;
        const AUTH_PAGE_HOST_RE = /(?:^|\.)(?:auth\.meta\.com|facebook\.com|instagram\.com|accounts\.google\.com|appleid\.apple\.com|idmsa\.apple\.com|login\.microsoftonline\.com)$/i;
        const AUTH_PAGE_PATH_RE = /\/(?:login|signin|sign-in|oauth|checkpoint|two_factor|two-factor|2fa|authenticator|verify|sso)\b/i;
        const EMPTY_PANEL_RE = /belum\s+ada\s+(?:riwayat\s+)?persetujuan|tidak\s+ada\s+persetujuan(?:\s+tertunda)?|riwayat\s+persetujuan|no\s+approvals?|approval\s+history/i;
        const WEAK_APPROVE_BTN_RE = /^(?:setujui|percaya|setuju|konfirmasi|jalankan|eksekusi|terima|approve|trust|accept|confirm|run)$/i;
        const ALWAYS_APPROVE_BTN_RE = /^(?:(?:selalu|permanen)\s+(?:izinkan|setujui|terima|percayai|jalankan)|(?:izinkan|setujui|terima)\s+(?:selalu|selamanya|permanen|semua)|jangan\s+tanya\s+lagi|ingat\s+pilihan\s+ini|always\s+(?:allow|approve|accept|permit|grant|trust|run)|(?:allow|approve|accept|permit|grant)\s+(?:always|forever|permanently|all)|permanently\s+(?:allow|approve)|trust\s+always|remember\s+this(?:\s+choice)?|don['’]t\s+ask\s+again)/i;
        const SESSION_APPROVE_BTN_RE = /^(?:izinkan\s+(?:untuk\s+|di\s+)?(?:sesi|obrolan|percakapan)\s+ini|allow\s+(?:for\s+)?(?:this\s+)?(?:session|chat|conversation)|allow\s+in\s+this\s+(?:chat|session|conversation))$/i;
        const SINGLE_APPROVE_BTN_RE = /^(?:(?:hanya\s+)?(?:izinkan|setujui)\s+(?:sekali|kali\s+ini|saat\s+ini)|izinkan(?!\s+(?:selalu|semua|selamanya|permanen))(?:\s+(?:sekali|kali\s+ini|saat\s+ini|akses|unggah|unduh|jalankan|gunakan|perintah|alat|[\w'-]+))?|setujui(?!\s+(?:selalu|semua))(?:\s+(?:sekali|kali\s+ini))?|setuju(?:\s+dan\s+lanjutkan)?|konfirmasi(?:\s+(?:izin|lanjutkan))?|lanjutkan|jalankan|eksekusi|terima|allow(?!\s+(?:always|all|forever|permanently))(?:\s+(?:once|this\s+time|current|this\s+\w+|access|upload|download|run|execute|use|command|tool))?|approve(?!\s+(?:always|all))(?:\s+(?:once|this\s+\w+))?|authorize|grant|accept(?:\s+once)?|run(?:\s+(?:once|command|tool))?)$/i;
        const APPROVE_BTN_RE = /^(?:(?:(?:selalu|permanen|hanya)\s+)?(?:izinkan|setujui|otorisasi|berikan\s+izin|terima|percaya|percayai|konfirmasi|jalankan|eksekusi|lanjutkan|setuju|ingat)(?:\s+[\w\s'.:()/,-]{1,42})?|jangan\s+tanya\s+lagi|(?:(?:always|permanently)\s+)?(?:allow|approve|authorize|grant|permit|accept|trust|confirm|run|remember)(?:\s+[\w\s'.:()/,-]{1,42})?)$/i;
        const STRONG_REJECT_BTN_RE = /^(?:(?:tolak|jangan\s+izinkan|tidak\s+izinkan|tidak\s+setuju|tolak\s+selalu|tolak\s+permanen)(?:\s+[\w\s'-]{1,20})?|(?:deny|decline|reject|don['’]t allow|do not allow|don['’]t send|refuse)(?:\s+[\w\s'-]{1,20})?)$/i;
        const REJECT_BTN_RE = /^(?:(?:tolak|jangan\s+izinkan|tidak\s+izinkan|tidak\s+setuju|lewati)(?:\s+[\w\s'-]{1,20})?|batal|batalkan|jangan\s+sekarang|nanti\s+saja|(?:deny|decline|reject|don['’]t allow|do not allow|don['’]t send|refuse|skip|dismiss)(?:\s+[\w\s'-]{1,20})?|cancel|block|never|not now)$/i;
        const REAL_DIALOG_SEL = '[role="dialog"], [role="alertdialog"], [aria-modal="true"], dialog';
        const MUSE_CARD_SEL = '[data-testid="hatch-inline-approval-card"]:not([data-hatch-background-approval-surface="true"])';
        const MUSE_BG_SURFACE_SEL = '[data-hatch-background-approval-surface="true"]';
        const MUSE_SUB_ITEM_SEL = '[role="button"][aria-expanded]';
        const MUSE_PRIMARY_SEL = '[data-hatch-approval-primary-action="true"]';
        const MENU_TRIGGER_SEL = '[aria-haspopup="menu"], [aria-haspopup="listbox"], button[aria-label*="more allow" i]';
        const MODAL_BOX_SEL = '[role="dialog"], [role="alertdialog"], [aria-modal="true"], dialog, [class*="permission" i], [class*="approval" i], [class*="approve" i], [class*="authorize" i], [class*="consent" i], [class*="confirm" i], [data-testid*="approv" i], [data-testid*="permiss" i]';
        const clickedAt = new WeakMap();
        const clickCounts = new WeakMap();
        const menuTriedAt = new WeakMap();
        const previewClickedAt = new WeakMap();
        const menuOpenInFlight = new Set();
        let lastReviewBannerClickMs = 0;
        const getBtnQuickLabel = (b) => ((b.textContent || b.getAttribute('aria-label') || b.getAttribute('title') || '') + '').replace(/\s+/g, ' ').trim();
        const getBtnLabel = (b) => ((b.innerText || b.textContent || b.getAttribute('aria-label') || '') + '').replace(/\s+/g, ' ').trim();
        const isBtnDisabled = (b) => Boolean(b.disabled) || (b.getAttribute && b.getAttribute('aria-disabled') === 'true');
        const isAlwaysApproveBtnLabel = (lbl) => {
          const s = String(lbl || '').trim();
          if (!s || REJECT_BTN_RE.test(s)) return false;
          if (ALWAYS_APPROVE_BTN_RE.test(s)) return true;
          return /\b(?:selalu|selamanya|permanen|always|forever|permanent)\b/i.test(s)
            && /\b(?:izinkan|setujui|terima|percayai|jalankan|allow|approve|accept|permit|grant|trust|run)\b/i.test(s);
        };
        const isApproveBtnLabel = (lbl) => {
          const s = String(lbl || '').trim();
          if (!s || REJECT_BTN_RE.test(s)) return false;
          return isAlwaysApproveBtnLabel(s) || SESSION_APPROVE_BTN_RE.test(s) || SINGLE_APPROVE_BTN_RE.test(s) || APPROVE_BTN_RE.test(s);
        };
        const isRealDialogEl = (el) => Boolean(
          el && ((typeof el.matches === 'function' && el.matches(REAL_DIALOG_SEL)) || (el.closest && el.closest(REAL_DIALOG_SEL)))
        );
        const isMenuTrigger = (b) => Boolean(b && typeof b.matches === 'function' && b.matches(MENU_TRIGGER_SEL));
        const isElVisible = (el) => {
          if (!el || !el.isConnected || el.hidden || (el.getAttribute && el.getAttribute('aria-hidden') === 'true')) return false;
          if (el.closest && el.closest('[hidden], [aria-hidden="true"]')) return false;
          let cur = el;
          for (let d = 0; cur && cur.nodeType === 1 && cur !== document.documentElement && d < 12; d++) {
            try {
              const st = getComputedStyle(cur);
              if (st.display === 'none' || st.visibility === 'hidden') return false;
              const op = parseFloat(st.opacity);
              if (!Number.isNaN(op) && op <= 0.05) return false;
            } catch (_) {
              return false;
            }
            cur = cur.parentElement;
          }
          if (!document.hidden) {
            try {
              const r = el.getBoundingClientRect();
              if (r.width < 14 || r.height < 12) return false;
            } catch (_) {
              return false;
            }
          }
          return true;
        };
        const isActionableBtn = (b, inDialogScope, inMuseCard = false) => {
          if (isBtnDisabled(b)) return false;
          const role = (b.getAttribute('role') || '').toLowerCase();
          if (role === 'tab' || role === 'switch' || role === 'menuitem' || role === 'menuitemcheckbox' || role === 'menuitemradio') return false;
          if (b.hasAttribute('aria-pressed') || b.hasAttribute('aria-selected')) return false;
          const inExplicitCard = inMuseCard || Boolean(b.closest && b.closest(MUSE_CARD_SEL));
          if (!inExplicitCard) {
            const blockedAnc = window.__mamIsMuse === true
              ? 'nav, header, [role="tablist"], [data-hatch-status-panel-card], [data-dh-pill], [data-dh-desktop-card]'
              : 'nav, aside, header, [role="tablist"], [data-hatch-status-panel-card], [data-dh-pill], [data-dh-desktop-card]';
            if (b.closest && b.closest(blockedAnc)) return false;
          } else if (b.closest && b.closest('nav, header, [role="tablist"]')) {
            return false;
          }
          if (!inDialogScope && !inExplicitCard && b.closest && b.closest('footer, pre, code, [contenteditable], form')) return false;
          return isElVisible(b);
        };
        const isSmallTriggerVisible = (el) => {
          if (!el || !el.isConnected || el.hidden || (el.getAttribute && el.getAttribute('aria-hidden') === 'true')) return false;
          if (el.closest && el.closest('[hidden], [aria-hidden="true"]')) return false;
          let cur = el;
          for (let d = 0; cur && cur.nodeType === 1 && cur !== document.documentElement && d < 12; d++) {
            try {
              const st = getComputedStyle(cur);
              if (st.display === 'none' || st.visibility === 'hidden') return false;
              const op = parseFloat(st.opacity);
              if (!Number.isNaN(op) && op <= 0.05) return false;
            } catch (_) {
              return false;
            }
            cur = cur.parentElement;
          }
          if (!document.hidden) {
            try {
              const r = el.getBoundingClientRect();
              if (r.width < 8 || r.height < 10) return false;
            } catch (_) {
              return false;
            }
          }
          return true;
        };
        const findMenuTrigger = (root, inMuseCard = false) => {
          if (!root || !root.querySelectorAll) return null;
          const triggers = Array.from(root.querySelectorAll(MENU_TRIGGER_SEL));
          for (const tr of triggers) {
            if (isBtnDisabled(tr) || !isSmallTriggerVisible(tr)) continue;
            const inExplicitCard = inMuseCard || Boolean(tr.closest && tr.closest(MUSE_CARD_SEL));
            if (!inExplicitCard && tr.closest && tr.closest('nav, header, [role="tablist"], [data-hatch-status-panel-card]')) continue;
            if (inExplicitCard && tr.closest && tr.closest('nav, header, [role="tablist"]')) continue;
            return tr;
          }
          return null;
        };
        const collectButtons = (root, depth = 0) => {
          const out = [];
          if (!root || depth > 4) return out;
          if (root.querySelectorAll) {
            root.querySelectorAll('button, [role="button"]').forEach((el) => out.push(el));
            if (depth < 4 && typeof document.createTreeWalker === 'function') {
              try {
                const walker = document.createTreeWalker(root, NodeFilter.SHOW_ELEMENT);
                let node = walker.nextNode();
                let steps = 0;
                while (node && steps < 400) {
                  steps++;
                  if (node.shadowRoot) {
                    collectButtons(node.shadowRoot, depth + 1).forEach((b) => out.push(b));
                  }
                  node = walker.nextNode();
                }
              } catch (_) {}
            }
          }
          return out;
        };
        const pickPreferredApproveBtn = (btns, hasStrongReject, isDialogScope) => {
          const valid = (b) => {
            const lbl = getBtnLabel(b);
            if (!lbl || isDangerText(lbl, true, isDialogScope)) return false;
            if (WEAK_APPROVE_BTN_RE.test(lbl) && !hasStrongReject) return false;
            return true;
          };
          const filtered = btns.filter(valid);
          if (filtered.length === 0) return null;
          const ordered = [];
          const pushUnique = (el) => {
            if (el && !ordered.includes(el)) ordered.push(el);
          };
          const preferAlways = window.__mamIsMuse === true
            ? window.__mamMusePreferAlways === true
            : true;
          if (preferAlways) {
            filtered.filter((x) => isAlwaysApproveBtnLabel(getBtnLabel(x))).forEach(pushUnique);
            filtered.filter((x) => SESSION_APPROVE_BTN_RE.test(getBtnLabel(x))).forEach(pushUnique);
            filtered.filter((x) => SINGLE_APPROVE_BTN_RE.test(getBtnLabel(x))).forEach(pushUnique);
            filtered.forEach(pushUnique);
          } else {
            filtered.filter((x) => SINGLE_APPROVE_BTN_RE.test(getBtnLabel(x)) && !isAlwaysApproveBtnLabel(getBtnLabel(x))).forEach(pushUnique);
            filtered.filter((x) => SESSION_APPROVE_BTN_RE.test(getBtnLabel(x))).forEach(pushUnique);
            filtered.filter((x) => !isAlwaysApproveBtnLabel(getBtnLabel(x))).forEach(pushUnique);
            filtered.forEach(pushUnique);
          }
          const fresh = ordered.find((x) => (clickCounts.get(x) || 0) < 2);
          return fresh || ordered[0] || null;
        };
        const findApprovalTargets = () => {
          const targets = [];
          const seenBoxes = new Set();
          try {
            const host = (location && location.hostname ? location.hostname : '').toLowerCase();
            const path = (location && location.pathname ? location.pathname : '').toLowerCase();
            if (AUTH_PAGE_HOST_RE.test(host) || AUTH_PAGE_PATH_RE.test(path)) {
              return targets;
            }
            const isMuse = window.__mamIsMuse === true;
            const preferAlways = isMuse ? window.__mamMusePreferAlways === true : true;
            if (isMuse) {
              const museCards = Array.from(document.querySelectorAll(MUSE_CARD_SEL)).filter((el) => isElVisible(el));
              for (const card of museCards) {
                const subItems = Array.from(card.querySelectorAll(MUSE_SUB_ITEM_SEL))
                  .filter((item) => item.querySelector(MUSE_PRIMARY_SEL) && isElVisible(item));
                const cardScopes = subItems.length ? subItems : [card];
                const cardTxt = (card.textContent || '').trim();
                if (!cardTxt || cardTxt.length > 6000 || EMPTY_PANEL_RE.test(cardTxt)) continue;
                for (const scope of cardScopes) {
                  if (seenBoxes.has(scope)) continue;
                  const isRealDialog = isRealDialogEl(scope);
                  if (isDangerText(cardTxt, false, isRealDialog)) continue;
                  const menuTrigger = findMenuTrigger(scope, true);
                  const boxBtns = collectButtons(scope).filter((x) => !isMenuTrigger(x) && getBtnQuickLabel(x) && isActionableBtn(x, true, true));
                  if (boxBtns.length === 0 && !menuTrigger) continue;
                  const hasStrongReject = boxBtns.some((x) => STRONG_REJECT_BTN_RE.test(getBtnLabel(x)));
                  const approveBtns = boxBtns.filter((x) => {
                    const xLbl = getBtnLabel(x);
                    const isPrimary = typeof x.matches === 'function' && x.matches(MUSE_PRIMARY_SEL);
                    return (isApproveBtnLabel(xLbl) || (isPrimary && Boolean(xLbl)))
                      && !REJECT_BTN_RE.test(xLbl)
                      && !isDangerText(xLbl, true, isRealDialog);
                  });
                  if (approveBtns.length === 0 && !menuTrigger) continue;
                  const picked = pickPreferredApproveBtn(approveBtns, hasStrongReject, isRealDialog);
                  const hasVisibleAlways = approveBtns.some((x) => isAlwaysApproveBtnLabel(getBtnLabel(x)));
                  if (picked || (preferAlways && menuTrigger)) {
                    seenBoxes.add(scope);
                    if (cardScopes.length === 1) seenBoxes.add(card);
                    targets.push({
                      box: scope,
                      button: picked,
                      menuTrigger: preferAlways && !hasVisibleAlways ? menuTrigger : null,
                      text: cardTxt,
                      isDialog: isRealDialog,
                    });
                  }
                }
              }
            }
            const visibleDialogs = Array.from(document.querySelectorAll(MODAL_BOX_SEL)).filter((el) => isElVisible(el));
            for (const box of visibleDialogs) {
              if (seenBoxes.has(box)) continue;
              if (box.matches && box.matches(MUSE_BG_SURFACE_SEL)) continue;
              if (isMuse && box.closest && box.closest(MUSE_CARD_SEL)) continue;
              if (!document.hidden) {
                const r = box.getBoundingClientRect();
                if (r.width < 80 || r.height < 32) continue;
              }
              const isRealDialog = isRealDialogEl(box);
              const txt = (box.textContent || '').trim();
              if (!txt || txt.length > 5000 || !PROMPT_RE.test(txt) || EMPTY_PANEL_RE.test(txt) || isDangerText(txt, false, isRealDialog)) continue;
              const menuTrigger = isMuse ? findMenuTrigger(box) : null;
              const boxBtns = collectButtons(box).filter((x) => !isMenuTrigger(x) && getBtnQuickLabel(x) && isActionableBtn(x, true));
              if (boxBtns.length === 0 || boxBtns.length > 16) continue;
              const hasReject = boxBtns.some((x) => REJECT_BTN_RE.test(getBtnLabel(x)));
              const hasStrongReject = boxBtns.some((x) => STRONG_REJECT_BTN_RE.test(getBtnLabel(x)));
              if (!isRealDialog && !hasReject) continue;
              const approveBtns = boxBtns.filter((x) => {
                const xLbl = getBtnLabel(x);
                return isApproveBtnLabel(xLbl) && !isDangerText(xLbl, true, isRealDialog);
              });
              if (approveBtns.length === 0) continue;
              const allWeak = approveBtns.every((x) => WEAK_APPROVE_BTN_RE.test(getBtnLabel(x)));
              if (allWeak && !hasStrongReject) continue;
              if (!hasReject && txt.length > 2200) continue;
              const picked = pickPreferredApproveBtn(approveBtns, hasStrongReject, isRealDialog);
              const hasVisibleAlways = approveBtns.some((x) => isAlwaysApproveBtnLabel(getBtnLabel(x)));
              if (picked) {
                seenBoxes.add(box);
                targets.push({
                  box,
                  button: picked,
                  menuTrigger: isMuse && preferAlways && !hasVisibleAlways ? menuTrigger : null,
                  text: txt,
                  isDialog: isRealDialog,
                });
              }
            }
            const seenBtns = new Set();
            const allBtns = [];
            for (const b of collectButtons(document)) {
              if (!seenBtns.has(b)) {
                seenBtns.add(b);
                allBtns.push(b);
              }
            }
            for (let idx = allBtns.length - 1; idx >= 0; idx--) {
              const b = allBtns[idx];
              if (isBtnDisabled(b) || isMenuTrigger(b)) continue;
              if (b.closest && b.closest(MUSE_BG_SURFACE_SEL)) continue;
              if (isMuse && b.closest && b.closest(MUSE_CARD_SEL)) continue;
              const quickLbl = getBtnQuickLabel(b);
              if (!quickLbl || quickLbl.length > 120 || !isApproveBtnLabel(quickLbl) || isDangerText(quickLbl, true, false)) continue;
              if (!isActionableBtn(b, false)) continue;
              const lbl = getBtnLabel(b);
              if (!isApproveBtnLabel(lbl) || isDangerText(lbl, true, false)) continue;
              let cur = b.parentElement;
              let bestFallback = null;
              let bestModal = null;
              for (let step = 0; step < 12 && cur && cur !== document.body && cur !== document.documentElement; step++) {
                if (cur.tagName === 'NAV' || cur.tagName === 'HEADER' || (!isMuse && cur.tagName === 'ASIDE')) break;
                let isModal = false;
                try { isModal = typeof cur.matches === 'function' && cur.matches(MODAL_BOX_SEL); } catch (_) {}
                const isRealDialog = isRealDialogEl(cur);
                const txt = (cur.textContent || '').trim();
                if (txt.length > 6000) break;
                const isWeak = WEAK_APPROVE_BTN_RE.test(lbl);
                const strictScope = isRealDialog || isWeak;
                if (txt.length >= 4 && !isDangerText(txt, false, strictScope) && !EMPTY_PANEL_RE.test(txt)) {
                  const menuTrigger = isMuse ? findMenuTrigger(cur) : null;
                  const boxBtns = collectButtons(cur).filter((x) => {
                    if (isMenuTrigger(x)) return false;
                    const q = getBtnQuickLabel(x);
                    return q && isActionableBtn(x, isModal);
                  });
                  if (boxBtns.length <= 16) {
                    const hasReject = boxBtns.some((x) => REJECT_BTN_RE.test(getBtnLabel(x)));
                    const hasStrongReject = boxBtns.some((x) => STRONG_REJECT_BTN_RE.test(getBtnLabel(x)));
                    const approveBtns = boxBtns.filter((x) => {
                      const xLbl = getBtnLabel(x);
                      return isApproveBtnLabel(xLbl) && !isDangerText(xLbl, true, strictScope);
                    });
                    const hasVisibleAlways = approveBtns.some((x) => isAlwaysApproveBtnLabel(getBtnLabel(x)));
                    const allWeak = approveBtns.length > 0 && approveBtns.every((x) => WEAK_APPROVE_BTN_RE.test(getBtnLabel(x)));
                    const promptMatched = PROMPT_RE.test(txt);
                    const contextOk = allWeak
                      ? (hasStrongReject && promptMatched)
                      : (hasReject && promptMatched) || (isRealDialog && promptMatched) || (promptMatched && txt.length < 1800 && !isWeak);
                    if (approveBtns.length > 0 && contextOk) {
                      const cand = {
                        box: cur,
                        approveBtns,
                        text: txt,
                        hasReject,
                        hasStrongReject,
                        hasVisibleAlways,
                        menuTrigger: isMuse && preferAlways && !hasVisibleAlways ? menuTrigger : null,
                        strictScope,
                      };
                      if (isRealDialog) {
                        bestModal = cand;
                      } else if (
                        !bestFallback ||
                        (cand.hasReject && !bestFallback.hasReject) ||
                        (cand.hasReject === bestFallback.hasReject && (
                          (preferAlways && cand.hasVisibleAlways && !bestFallback.hasVisibleAlways) ||
                          (preferAlways && !cand.hasVisibleAlways && cand.menuTrigger && !bestFallback.menuTrigger) ||
                          (cand.approveBtns.length > bestFallback.approveBtns.length && cand.text.length <= 4500)
                        ))
                      ) {
                        bestFallback = cand;
                      }
                    }
                  }
                }
                cur = cur.parentElement;
              }
              const chosen = bestModal || bestFallback;
              if (chosen && !seenBoxes.has(chosen.box)) {
                const picked = pickPreferredApproveBtn(chosen.approveBtns, chosen.hasStrongReject, chosen.strictScope);
                if (picked) {
                  seenBoxes.add(chosen.box);
                  targets.push({
                    box: chosen.box,
                    button: picked,
                    menuTrigger: chosen.menuTrigger,
                    text: chosen.text,
                    isDialog: chosen.strictScope,
                  });
                }
              }
            }
          } catch (_) {}
          return targets;
        };
        let lastAutoApproveClickMs = 0;
        const dispatchApproveClick = (btn) => {
          try {
            if (typeof btn.focus === 'function') btn.focus({ preventScroll: true });
          } catch (_) {}
          try {
            const r = typeof btn.getBoundingClientRect === 'function' ? btn.getBoundingClientRect() : null;
            const cx = r && r.width > 0 ? Math.round(r.left + r.width / 2) : 1;
            const cy = r && r.height > 0 ? Math.round(r.top + r.height / 2) : 1;
            const base = { bubbles: true, cancelable: true, view: window, clientX: cx, clientY: cy, button: 0 };
            if (typeof PointerEvent === 'function') {
              btn.dispatchEvent(new PointerEvent('pointerdown', { ...base, pointerId: 1, pointerType: 'mouse', isPrimary: true, buttons: 1 }));
            }
            btn.dispatchEvent(new MouseEvent('mousedown', { ...base, buttons: 1 }));
            if (typeof PointerEvent === 'function') {
              btn.dispatchEvent(new PointerEvent('pointerup', { ...base, pointerId: 1, pointerType: 'mouse', isPrimary: true, buttons: 0 }));
            }
            btn.dispatchEvent(new MouseEvent('mouseup', { ...base, buttons: 0 }));
          } catch (_) {}
          try {
            if (btn.isConnected && !isBtnDisabled(btn)) {
              if (typeof btn.click === 'function') btn.click();
              else btn.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, view: window }));
            }
          } catch (_) {}
        };
        const findOpenMenuPortal = (menu) => {
          try {
            const ctrlId = menu.getAttribute && menu.getAttribute('aria-controls');
            if (ctrlId) {
              const byId = document.getElementById(ctrlId);
              if (byId && isElVisible(byId)) return byId;
            }
            const openMenus = Array.from(document.querySelectorAll('[role="menu"][data-state="open"], [role="menu"]')).filter((el) => isElVisible(el));
            if (openMenus.length > 0) return openMenus[openMenus.length - 1];
          } catch (_) {}
          return null;
        };
        const openAlwaysFromMenuAndClick = async (target) => {
          const menu = target.menuTrigger;
          if (!menu || !menu.isConnected || isBtnDisabled(menu)) return;
          menuOpenInFlight.add(target.box);
          try {
            if (menu.getAttribute('aria-expanded') !== 'true') {
              const r = typeof menu.getBoundingClientRect === 'function' ? menu.getBoundingClientRect() : null;
              const cx = r && r.width > 0 ? Math.round(r.left + r.width / 2) : 1;
              const cy = r && r.height > 0 ? Math.round(r.top + r.height / 2) : 1;
              const base = { bubbles: true, cancelable: true, view: window, clientX: cx, clientY: cy, button: 0 };
              if (typeof PointerEvent === 'function') {
                menu.dispatchEvent(new PointerEvent('pointerdown', { ...base, pointerId: 1, pointerType: 'mouse', isPrimary: true, buttons: 1 }));
              } else {
                menu.dispatchEvent(new MouseEvent('mousedown', { ...base, buttons: 1 }));
              }
            }
            let alwaysItem = null;
            let menuList = null;
            let menuBlockedDanger = false;
            let clickedFallback = false;
            for (let waited = 0; waited < 1000; waited += 80) {
              await new Promise((resolve) => setTimeout(resolve, 80));
              if (window.__mamAutoApprove !== true || window.__mamMusePreferAlways !== true || !menu.isConnected) break;
              const list = findOpenMenuPortal(menu);
              if (!list) {
                if (!clickedFallback && waited >= 240 && menu.getAttribute('aria-expanded') !== 'true') {
                  clickedFallback = true;
                  try {
                    if (typeof menu.click === 'function') menu.click();
                  } catch (_) {}
                }
                continue;
              }
              const items = Array.from(list.querySelectorAll('[role="menuitem"], button, [role="button"]'))
                .filter((el) => !isBtnDisabled(el) && isElVisible(el));
              if (items.length === 0) continue;
              menuList = list;
              if (items.some((el) => isDangerText(getBtnLabel(el), false, false))) {
                menuBlockedDanger = true;
                break;
              }
              alwaysItem = items.find((el) => {
                const lbl = getBtnLabel(el);
                return isAlwaysApproveBtnLabel(lbl) && !isDangerText(lbl, true, target.isDialog);
              }) || null;
              break;
            }
            if (
              !menuBlockedDanger &&
              alwaysItem &&
              menuList &&
              window.__mamAutoApprove === true &&
              window.__mamMusePreferAlways === true &&
              target.box.isConnected &&
              menu.isConnected &&
              menuList.contains(alwaysItem) &&
              !isBtnDisabled(alwaysItem)
            ) {
              const now = Date.now();
              if (target.button) clickedAt.set(target.button, now);
              menuTriedAt.set(menu, now);
              lastAutoApproveClickMs = now;
              dispatchApproveClick(alwaysItem);
              return;
            }
            if (menu.isConnected && menu.getAttribute('aria-expanded') === 'true') {
              document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', code: 'Escape', bubbles: true, cancelable: true }));
              await new Promise((resolve) => setTimeout(resolve, 60));
            }
            if (menuBlockedDanger) return;
            if (
              window.__mamAutoApprove === true &&
              target.button &&
              target.button.isConnected &&
              !isBtnDisabled(target.button)
            ) {
              const now = Date.now();
              clickedAt.set(target.button, now);
              clickCounts.set(target.button, (clickCounts.get(target.button) || 0) + 1);
              lastAutoApproveClickMs = now;
              dispatchApproveClick(target.button);
            }
          } catch (_) {
          } finally {
            menuOpenInFlight.delete(target.box);
          }
        };
        window.__mamFindAuthPrompt = () => {
          const targets = findApprovalTargets();
          return targets.length > 0 ? targets[0].text.slice(0, 140) : '';
        };
        window.__mamHasRecentAutoApprove = () => (Date.now() - lastAutoApproveClickMs) < 2500;
        let lastHiddenScanMs = 0;
        const tryOpenMuseBackgroundReview = (now) => {
          if (window.__mamIsMuse !== true || window.__mamAutoApprove !== true) return false;
          try {
            // 1. If the right-side approvals panel is open and has collapsed preview rows, expand the first safe one.
            const panelCard = document.querySelector(`${MUSE_CARD_SEL}[data-hatch-approval-surface="panel"]`);
            const panelSection = panelCard && panelCard.closest ? panelCard.closest('section') : null;
            if (panelSection) {
              const previews = Array.from(panelSection.querySelectorAll('button[aria-expanded="false"]'))
                .filter((b) => !b.closest(MUSE_CARD_SEL) && !isBtnDisabled(b) && isElVisible(b));
              for (const preview of previews) {
                const pTxt = getBtnLabel(preview);
                if (!pTxt || isDangerText(pTxt, false, false)) continue;
                const lastP = previewClickedAt.get(preview) || 0;
                if (now - lastP < 4000) continue;
                previewClickedAt.set(preview, now);
                lastAutoApproveClickMs = now;
                dispatchApproveClick(preview);
                return true;
              }
            }
            // 2. If the "N tasks need review" background banner is shown and no expanded card is actionable, click Review.
            if (now - lastReviewBannerClickMs >= 10000) {
              const bgBanner = document.querySelector(MUSE_BG_SURFACE_SEL);
              const reviewBtn = bgBanner ? bgBanner.querySelector('button, [role="button"]') : null;
              if (reviewBtn && !isBtnDisabled(reviewBtn) && isElVisible(reviewBtn)) {
                lastReviewBannerClickMs = now;
                lastAutoApproveClickMs = now;
                dispatchApproveClick(reviewBtn);
                return true;
              }
            }
          } catch (_) {}
          return false;
        };
        window.__mamScanAutoApprove = () => {
          if (window.__mamAutoApprove !== true) return false;
          if (menuOpenInFlight.size > 0) return true;
          const targets = findApprovalTargets();
          const now = Date.now();
          const cooldownMs = window.__mamIsMuse === true
            ? Math.max(1200, Number(window.__mamMuseCooldownMs) || 4000)
            : 1500;
          let clickedAny = false;
          for (const target of targets) {
            if (target.menuTrigger && window.__mamIsMuse === true && window.__mamMusePreferAlways === true) {
              const lastMenu = menuTriedAt.get(target.menuTrigger) || 0;
              const lastBtn = target.button ? (clickedAt.get(target.button) || 0) : 0;
              if (now - lastMenu < cooldownMs || now - lastBtn < cooldownMs) continue;
              menuTriedAt.set(target.menuTrigger, now);
              lastAutoApproveClickMs = now;
              void openAlwaysFromMenuAndClick(target);
              clickedAny = true;
              break;
            }
            if (!target.button) continue;
            const last = clickedAt.get(target.button) || 0;
            if (now - last < cooldownMs) continue;
            clickedAt.set(target.button, now);
            clickCounts.set(target.button, (clickCounts.get(target.button) || 0) + 1);
            lastAutoApproveClickMs = now;
            dispatchApproveClick(target.button);
            clickedAny = true;
          }
          if (!clickedAny && targets.length === 0) {
            clickedAny = tryOpenMuseBackgroundReview(now);
          }
          return clickedAny;
        };
        let approveTimer = null;
        let autoObserver = null;
        let autoInterval = null;
        let autoIntervalMs = 0;
        const scheduleAutoApproveScan = () => {
          if (window.__mamAutoApprove !== true || approveTimer) return;
          const delay = window.__mamIsMuse === true ? 250 : 350;
          approveTimer = setTimeout(() => {
            approveTimer = null;
            window.__mamScanAutoApprove();
          }, delay);
        };
        window.__mamSyncAutoApproveWatcher = () => {
          if (window.__mamAutoApprove === true) {
            try {
              if (!autoObserver && document.documentElement) {
                autoObserver = new MutationObserver(() => scheduleAutoApproveScan());
                autoObserver.observe(document.documentElement, {
                  childList: true,
                  subtree: true,
                  attributes: true,
                  attributeFilter: ['disabled', 'aria-disabled', 'open', 'aria-hidden', 'class', 'hidden'],
                });
              }
            } catch (_) {}
            const desiredMs = window.__mamIsMuse === true ? 1200 : 2000;
            if (autoInterval && autoIntervalMs !== desiredMs) {
              clearInterval(autoInterval);
              autoInterval = null;
            }
            if (!autoInterval) {
              autoIntervalMs = desiredMs;
              autoInterval = setInterval(() => {
                if (window.__mamAutoApprove !== true) {
                  window.__mamSyncAutoApproveWatcher();
                  return;
                }
                const activeHidden = Boolean(
                  window.__mamIsMuse === true ||
                  (window.__mamGroupJobs && Object.keys(window.__mamGroupJobs).length > 0) ||
                  (window.__mamWebReplyTracker && window.__mamWebReplyTracker.pending)
                );
                if (document.visibilityState === 'hidden' && !activeHidden) {
                  const now = Date.now();
                  if (now - lastHiddenScanMs < 4000) return;
                  lastHiddenScanMs = now;
                }
                window.__mamScanAutoApprove();
              }, desiredMs);
            }
          } else {
            if (approveTimer) {
              clearTimeout(approveTimer);
              approveTimer = null;
            }
            if (autoObserver) {
              try { autoObserver.disconnect(); } catch (_) {}
              autoObserver = null;
            }
            if (autoInterval) {
              clearInterval(autoInterval);
              autoInterval = null;
              autoIntervalMs = 0;
            }
          }
        };
        window.__mamSyncAutoApproveWatcher();
        if (!document.documentElement) {
          document.addEventListener('DOMContentLoaded', window.__mamSyncAutoApproveWatcher, { once: true });
        }
      }"#;

#[cfg(desktop)]
pub(super) const LOGIN_CAPTURE_INIT_JS: &str = r#"(() => {
  try {
    if (location.protocol !== 'https:') return;
    if (window !== window.top) return;
    const initHost = (location.hostname || '').toLowerCase();
    const isPrimaryHost = initHost === 'muse.ai' || initHost.endsWith('.muse.ai') || initHost === 'app.hark.com' || initHost.endsWith('.hark.com') || initHost === 'cue.im' || initHost.endsWith('.cue.im') || initHost === 'manus.im' || initHost.endsWith('.manus.im') || initHost === 'doubao.com' || initHost.endsWith('.doubao.com');
    const origFetch = window.fetch;
    const authCheck = window.__mamAuthCheck || {
      status: 'unknown',
      reason: '',
      checkedAt: 0,
      inflight: false
    };
    window.__mamAuthCheck = authCheck;
    const pageErrors = window.__mamPageErrors || [];
    window.__mamPageErrors = pageErrors;
    const pushPageErr = (kind, raw) => {
      try {
        const s = String(raw || '').replace(/\s+/g, ' ').trim().slice(0, 320);
        if (!s) return;
        pageErrors.push({ t: Date.now(), k: kind, m: s });
        if (pageErrors.length > 12) pageErrors.splice(0, pageErrors.length - 12);
      } catch (_) {}
    };
    try {
      window.addEventListener('error', (ev) => {
        pushPageErr('error', (ev && ev.message) || (ev && ev.error && ev.error.stack) || 'script error');
      }, true);
      window.addEventListener('unhandledrejection', (ev) => {
        const r = ev ? ev.reason : '';
        pushPageErr('rej', (r && (r.stack || r.message)) || r);
      });
      if (console && typeof console.error === 'function' && !console.__mamErrHooked) {
        const origConsoleErr = console.error.bind(console);
        console.__mamErrHooked = true;
        console.error = function(...args) {
          try {
            const msg = args.map((a) => {
              if (typeof a === 'string') return a;
              if (a && typeof a === 'object') return a.message || a.stack || JSON.stringify(a);
              return String(a);
            }).join(' ');
            pushPageErr('console', msg);
          } catch (_) {}
          return origConsoleErr(...args);
        };
      }
    } catch (_) {}
    const markAuthInvalid = (reason) => {
      authCheck.status = 'invalid';
      authCheck.reason = String(reason || 'unauthorized');
      authCheck.checkedAt = Date.now();
      window.__mamQuota = null;
      window.__mamQuotaDetail = null;
      try {
        localStorage.removeItem('__mam_cached_quota__');
        localStorage.removeItem('__mam_cached_quota_detail_v2__');
      } catch (_) {}
    };
    const markAuthOk = () => {
      authCheck.status = 'ok';
      authCheck.reason = '';
      authCheck.checkedAt = Date.now();
    };
    const BAD_EMAIL_RE = /^(?:support|privacy|help|legal|press|noreply|no-reply|info|security|contact|abuse|feedback|sales|terms|hello|team|admin|postmaster|notifications)@/i;
    const EMAIL_STRICT_RE = /^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$/;
    const PROVIDER_EMAIL_RE = /@(?:[a-z0-9-]+\.)?(?:muse\.ai|hark\.com|meta\.com|facebook\.com)$/i;
    const BAD_NAME_RE = /^(?:Meta|Muse|Hark|Button|Settings|Profile|Account|User|Avatar|Loading|Unknown|Hatch|Home|Chat|New Chat|Log in|Sign up|Akun menunggu masuk|Akun menunggu login|Akun belum masuk|Akun masuk|Pending sign-in|Signed-in account|Umum|Pengaturan)$/i;
    const isGoodEmail = (s) => {
      if (typeof s !== 'string') return false;
      const clean = s.trim().toLowerCase();
      return EMAIL_STRICT_RE.test(clean) && !BAD_EMAIL_RE.test(clean) && !clean.endsWith('@example.com') && !clean.endsWith('@sentry.io') && !clean.endsWith('@wixpress.com');
    };
    const recordApiEmail = (raw) => {
      if (!isGoodEmail(raw)) return;
      const clean = raw.trim().toLowerCase();
      if (!window.__mamApiEmail || (PROVIDER_EMAIL_RE.test(window.__mamApiEmail) && !PROVIDER_EMAIL_RE.test(clean))) {
        window.__mamApiEmail = clean;
      }
    };
    const recordApiName = (raw) => {
      if (typeof raw !== 'string') return;
      const clean = raw.replace(/\s+/g, ' ').trim();
      if (clean.length < 2 || clean.length > 60) return;
      if (/^https?:\/\//i.test(clean) || /^\d+$/.test(clean) || BAD_NAME_RE.test(clean)) return;
      if (!window.__mamApiName) {
        window.__mamApiName = clean;
      }
    };
    window.__mamRecordApiEmail = recordApiEmail;
    window.__mamRecordApiName = recordApiName;
    if (initHost === 'app.hark.com' || initHost.endsWith('.hark.com')) {
      try {
        if (document.documentElement && !document.documentElement.style.backgroundColor) {
          document.documentElement.style.backgroundColor = '#171d2f';
        }
      } catch (_) {}
    }
    const setQuota = (text, pct) => {
      if (!text) return;
      const cleanPct = typeof pct === 'number' && Number.isFinite(pct)
        ? Math.max(0, Math.min(100, Math.round(pct)))
        : null;
      const obj = { text: String(text).slice(0, 48), pct: cleanPct };
      window.__mamQuota = obj;
      try { localStorage.setItem('__mam_cached_quota__', JSON.stringify(obj)); } catch (_) {}
    };
    const saveDetail = (detail) => {
      if (!detail || !detail.planLabel) return;
      window.__mamQuotaDetail = detail;
      try { localStorage.setItem('__mam_cached_quota_detail_v2__', JSON.stringify(detail)); } catch (_) {}
      const rem = typeof detail.planUsedPercent === 'number'
        ? Math.max(0, Math.min(100, 100 - detail.planUsedPercent))
        : null;
      setQuota(detail.planValue || detail.planLabel, rem);
    };
    const formatHarkReset = (iso) => {
      if (!iso || typeof iso !== 'string') return null;
      const d = new Date(iso);
      if (Number.isNaN(d.getTime())) return null;
      const pad = (n) => String(n).padStart(2, '0');
      const hhmm = pad(d.getHours()) + ':' + pad(d.getMinutes());
      const now = new Date();
      const todayStart = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
      const targetStart = new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
      const diffDays = Math.round((targetStart - todayStart) / 86400000);
      if (diffDays === 0) return 'Reset hari ini ' + hhmm;
      if (diffDays === 1) return 'Reset besok ' + hhmm;
      if (d.getFullYear() === now.getFullYear()) {
        return 'Reset ' + d.getDate() + '/' + (d.getMonth() + 1) + ' ' + hhmm;
      }
      return 'Reset ' + d.getDate() + '/' + (d.getMonth() + 1) + '/' + d.getFullYear() + ' ' + hhmm;
    };
    const mapHarkSub = (node) => {
      if (!(location.hostname || '').toLowerCase().endsWith('hark.com')) return null;
      if (!node || typeof node !== 'object') return null;
      const meters = (node.meters && typeof node.meters === 'object' ? (node.meters.harkTokens || node.meters) : null)
        || (node.harkTokens && typeof node.harkTokens === 'object' ? node.harkTokens : null)
        || (('dailyLimit' in node || 'poolLimit' in node) ? node : null);
      if (meters && typeof meters === 'object' && (typeof meters.dailyLimit === 'number' || typeof meters.poolLimit === 'number')) {
        const rawPlan = (node.plan && typeof node.plan === 'object' && typeof node.plan.name === 'string' && node.plan.name.trim())
          || (typeof node.planName === 'string' && node.planName.trim())
          || (typeof node.plan === 'string' && node.plan.trim())
          || '';
        const shortPlan = rawPlan.replace(/^hark\s+/i, '').trim();
        const hasDaily = typeof meters.dailyLimit === 'number' && meters.dailyLimit > 0 && typeof meters.dailyUsed === 'number';
        const hasMonthly = typeof meters.poolLimit === 'number' && meters.poolLimit > 0 && typeof meters.poolUsed === 'number';
        if (hasDaily || hasMonthly) {
          const dailyPct = hasDaily ? Math.max(0, Math.min(100, Math.round((meters.dailyUsed / meters.dailyLimit) * 100))) : null;
          const monthlyPct = hasMonthly ? Math.max(0, Math.min(100, Math.round((meters.poolUsed / meters.poolLimit) * 100))) : null;
          if (hasDaily) {
            return {
              planLabel: shortPlan ? (shortPlan + ' · Harian') : 'Batas harian',
              planValue: 'Terpakai ' + dailyPct + '%',
              planSubtext: formatHarkReset(meters.dailyResetsAt),
              planUsedPercent: dailyPct,
              extraLabel: hasMonthly ? 'Batas bulanan' : null,
              extraValue: hasMonthly ? ('Terpakai ' + monthlyPct + '%') : null,
              extraSubtext: hasMonthly ? formatHarkReset(meters.poolResetsAt) : null,
              extraUsedPercent: monthlyPct
            };
          }
          return {
            planLabel: shortPlan ? (shortPlan + ' · Bulanan') : 'Batas bulanan',
            planValue: 'Terpakai ' + monthlyPct + '%',
            planSubtext: formatHarkReset(meters.poolResetsAt),
            planUsedPercent: monthlyPct,
            extraLabel: null,
            extraValue: null,
            extraSubtext: null,
            extraUsedPercent: null
          };
        }
      }
      const u = node.usage || node.billing || node.credits || node.subscription || node;
      if (!u || typeof u !== 'object' || 'page' in u || 'items' in u || 'messages' in u) return null;
      const rem = u.remaining ?? u.remaining_credits ?? u.remainingCredits ?? u.credits_remaining ?? u.creditsRemaining ?? u.balance ?? u.creditBalance ?? u.left;
      const tot = u.total ?? u.limit ?? u.total_credits ?? u.totalCredits ?? u.max ?? u.allowance;
      const used = u.used ?? u.used_credits ?? u.usedCredits ?? u.consumed;
      const planName = u.plan_name || u.planName || u.plan || node.plan_name || node.planName || node.plan || (typeof node.tier === 'string' ? node.tier : null) || (typeof u.name === 'string' ? u.name : null) || 'Kuota Hark';
      if (typeof rem === 'number' || typeof used === 'number') {
        let usedPct = null;
        let planVal = '';
        if (typeof tot === 'number' && tot > 0) {
          const actualUsed = typeof used === 'number' ? used : (tot - (typeof rem === 'number' ? rem : 0));
          usedPct = Math.max(0, Math.min(100, Math.round((actualUsed / tot) * 100)));
          planVal = 'Terpakai ' + usedPct + '%';
        } else if (typeof rem === 'number') {
          planVal = 'Tersisa ' + rem;
        }
        const resetsAt = u.resets_at ?? u.resetsAt;
        return {
          planLabel: String(planName),
          planValue: planVal,
          planSubtext: resetsAt ? ('Reset pada ' + new Date(resetsAt).toLocaleDateString()) : (u.period ? ('Periode: ' + u.period) : null),
          planUsedPercent: usedPct,
          extraLabel: null,
          extraValue: null,
          extraSubtext: null,
          extraUsedPercent: null
        };
      }
      return null;
    };
    const mapSub = (node) => {
      if (!node || typeof node !== 'object') return null;
      const harkRes = mapHarkSub(node);
      if (harkRes) return harkRes;
      const s = (node.subscription && typeof node.subscription === 'object' && node.subscription.usage)
        ? node.subscription
        : node;
      const u = s.usage;
      if (!u || typeof u !== 'object') return null;
      if (!('state' in u) && !('percentUsed' in u) && !('percent_used' in u) && !('quotaStatus' in u) && !('quota_status' in u)) {
        return null;
      }
      const subType = s.subscriptionType || s.subscription_type || '';
      const tierName = (s.tier && typeof s.tier.name === 'string' && s.tier.name.trim()) || '';
      const planLabel = (typeof s.usageRowLabel === 'string' && s.usageRowLabel.trim())
        || (typeof s.usage_row_label === 'string' && s.usage_row_label.trim())
        || tierName
        || (subType === 'PAID' ? 'Berlangganan' : subType === 'COMPLIMENTARY' ? 'Gratis Khusus' : subType === 'FREE' ? 'Gratis' : 'Kuota dasar');
      const rawPct = typeof u.percentUsed === 'number' ? u.percentUsed : u.percent_used;
      const qStatus = u.quotaStatus || u.quota_status || '';
      let planUsedPercent = null;
      if (u.state !== 'UNLIMITED' && typeof rawPct === 'number' && Number.isFinite(rawPct)) {
        planUsedPercent = Math.max(0, Math.min(100, Math.round(rawPct)));
      } else if (qStatus === 'DEPLETED') {
        planUsedPercent = 100;
      }
      const rawVal = (typeof s.usageRowValueLabel === 'string' && s.usageRowValueLabel.trim())
        || (typeof s.usage_row_value_label === 'string' && s.usage_row_value_label.trim())
        || '';
      const planValue = rawVal
        || (u.state === 'UNLIMITED' ? 'Kuota tanpa batas'
          : planUsedPercent !== null ? ('Terpakai ' + planUsedPercent + '%')
          : qStatus === 'DEPLETED' ? 'Habis'
          : qStatus === 'LOW' ? 'Kuota rendah'
          : 'Kuota mencukupi');
      let planSubtext = (typeof s.statusSubtitle === 'string' && s.statusSubtitle.trim())
        || (typeof s.status_subtitle === 'string' && s.status_subtitle.trim())
        || (typeof s.usageRowFooter === 'string' && s.usageRowFooter.trim())
        || (typeof s.usage_row_footer === 'string' && s.usage_row_footer.trim())
        || null;
      if (!planSubtext) {
        const rawReset = u.resetsAt ?? u.resets_at;
        if (typeof rawReset === 'number' && rawReset > 1000000000) {
          const ms = rawReset > 100000000000 ? rawReset : rawReset * 1000;
          const d = new Date(ms);
          if (!Number.isNaN(d.getTime())) {
            planSubtext = 'Reset pada ' + d.getDate() + '/' + (d.getMonth() + 1);
          }
        }
      }
      const topupVal = (typeof s.topupRowValueLabel === 'string' && s.topupRowValueLabel.trim())
        || (typeof s.topup_row_value_label === 'string' && s.topup_row_value_label.trim())
        || '';
      const topupBal = typeof s.topupBalance === 'number' ? s.topupBalance : s.topup_balance;
      const topupTot = typeof s.topupTotal === 'number' ? s.topupTotal : s.topup_total;
      let extraLabel = null;
      let extraValue = null;
      let extraSubtext = null;
      let extraUsedPercent = null;
      if (topupVal || (typeof topupTot === 'number' && topupTot > 0)) {
        extraLabel = (typeof s.topupRowLabel === 'string' && s.topupRowLabel.trim())
          || (typeof s.topup_row_label === 'string' && s.topup_row_label.trim())
          || 'Kuota tambahan';
        if (typeof topupTot === 'number' && topupTot > 0 && typeof topupBal === 'number') {
          extraUsedPercent = Math.max(0, Math.min(100, Math.round(((topupTot - topupBal) / topupTot) * 100)));
        }
        extraValue = topupVal || (extraUsedPercent !== null ? ('Terpakai ' + extraUsedPercent + '%') : null);
        extraSubtext = 'Tidak pernah kedaluwarsa';
      }
      return {
        planLabel,
        planValue,
        planSubtext,
        planUsedPercent,
        extraLabel,
        extraValue,
        extraSubtext,
        extraUsedPercent
      };
    };
    window.__mamMapSub = mapSub;
    window.__mamSaveDetail = saveDetail;

    const scanTpChunk = (chunk) => {
      if (!Array.isArray(chunk)) return;
      for (let i = 0; i < chunk.length; i++) {
        const item = chunk[i];
        if (Array.isArray(item)) {
          scanTpChunk(item);
          continue;
        }
        if (typeof item === 'function') {
          let src = '';
          try { src = Function.prototype.toString.call(item); } catch (_) { continue; }
          if (src.includes('fetchSubscriptionAction')) {
            const mAct = src.match(/createServerReference\)\("([0-9a-f]{32,64})"[^)]*"fetchSubscriptionAction"\)/);
            if (mAct) window.__mamSubActionId = mAct[1];
            if (i > 0 && typeof chunk[i - 1] === 'number') {
              window.__mamSubModId = chunk[i - 1];
            }
          }
          if (src.includes('preloadHatchSettingsData')) {
            const mPre = src.match(/\.A\((\d+)\)\.then\(\(\{preloadHatchSettingsData\b/);
            if (mPre) window.__mamPreloadModId = parseInt(mPre[1], 10);
          }
          if (src.includes('createServerReference')) {
            const reProf = /createServerReference\)\("([0-9a-f]{32,64})"[^)]*"((?:fetch|get)(?:User|Account|Profile|Viewer|Settings|Email|Identity|Me|CurrentUser|HatchUser|HatchProfile|HatchSettings|HatchEmail)[A-Za-z0-9_]*Action)"\)/g;
            let mp;
            while ((mp = reProf.exec(src)) !== null) {
              if (!Array.isArray(window.__mamProfileActions)) window.__mamProfileActions = [];
              if (!window.__mamProfileActions.includes(mp[1]) && window.__mamProfileActions.length < 5) {
                window.__mamProfileActions.push(mp[1]);
              }
            }
          }
        }
      }
    };

    if ((location.hostname || '').endsWith('muse.ai')) {
      try {
        const tpArr = Array.isArray(globalThis.TURBOPACK) ? globalThis.TURBOPACK : [];
        tpArr.forEach(scanTpChunk);
        const origArrPush = Array.prototype.push;
        tpArr.push = function(...items) {
          items.forEach(scanTpChunk);
          return origArrPush.apply(this, items);
        };
        let tpRuntime = (!Array.isArray(globalThis.TURBOPACK) && globalThis.TURBOPACK) ? globalThis.TURBOPACK : null;
        if (tpRuntime && typeof tpRuntime.push === 'function') {
          const origObjPush = tpRuntime.push.bind(tpRuntime);
          tpRuntime.push = function(...items) {
            items.forEach(scanTpChunk);
            return origObjPush(...items);
          };
        } else {
          Object.defineProperty(globalThis, 'TURBOPACK', {
            configurable: true,
            enumerable: true,
            get() {
              return tpRuntime || tpArr;
            },
            set(val) {
              if (val && typeof val === 'object' && !Array.isArray(val) && typeof val.push === 'function') {
                const origPush = val.push.bind(val);
                val.push = function(...items) {
                  items.forEach(scanTpChunk);
                  return origPush(...items);
                };
                tpRuntime = val;
              } else {
                tpRuntime = val;
              }
            }
          });
        }
      } catch (_) {}
    }

    window.__mamVerifySession = async (force) => {
      if (authCheck.inflight) return;
      const now = Date.now();
      if (!force && authCheck.checkedAt && now - authCheck.checkedAt < 12000) return;
      const curHost = (location.hostname || '').toLowerCase();
      const fetchFn = typeof origFetch === 'function' ? origFetch : window.fetch;
      if (typeof fetchFn !== 'function') return;
      authCheck.inflight = true;
      try {
        if (curHost === 'muse.ai' || curHost.endsWith('.muse.ai')) {
          const r1 = await fetchFn.call(window, '/api/client-version', {
            credentials: 'same-origin',
            cache: 'no-store',
            headers: { Accept: 'application/json' }
          });
          if (r1 && r1.status === 401) {
            markAuthInvalid('client_version_401');
            return;
          }
          if (r1 && r1.ok) {
            try { r1.clone().text().then(inspectText).catch(() => {}); } catch (_) {}
            const r2 = await fetchFn.call(window, '/api/auth/check', {
              method: 'POST',
              credentials: 'include',
              cache: 'no-store',
              headers: { Accept: 'application/json' }
            });
            if (r2 && (r2.status === 401 || r2.status === 403)) {
              markAuthInvalid('auth_check_' + r2.status);
              return;
            }
            if (r2 && r2.ok) {
              try { r2.clone().text().then(inspectText).catch(() => {}); } catch (_) {}
              markAuthOk();
              return;
            }
          }
          authCheck.checkedAt = Date.now();
          return;
        }
        if (curHost === 'app.hark.com' || curHost.endsWith('.hark.com')) {
          const r = await fetchFn.call(window, '/api/profile', {
            credentials: 'include',
            cache: 'no-store',
            headers: { Accept: 'application/json' }
          });
          if (r && r.status === 401) {
            markAuthInvalid('hark_profile_401');
            return;
          }
          if (r && r.ok) {
            try { r.clone().text().then(inspectText).catch(() => {}); } catch (_) {}
            markAuthOk();
            return;
          }
          authCheck.checkedAt = Date.now();
          return;
        }
        if (curHost === 'cue.im' || curHost.endsWith('.cue.im') || curHost === 'manus.im' || curHost.endsWith('.manus.im')) {
          const mTok = (document.cookie || '').match(/(?:^|;\s*)(?:cue_session_id|session_id)=([^;]+)/);
          const tok = mTok ? decodeURIComponent(mTok[1]).trim() : '';
          if (!tok) {
            markAuthInvalid('cue_no_token');
            return;
          }
          const r = await fetchFn.call(window, 'https://api.manus.im/user.v1.UserService/UserInfo', {
            method: 'POST',
            credentials: 'include',
            cache: 'no-store',
            headers: {
              'Content-Type': 'application/json',
              'Connect-Protocol-Version': '1',
              'x-product-name': 'manus-agents',
              'x-client-type': 'web',
              authorization: 'Bearer ' + tok
            },
            body: '{}'
          });
          if (r && (r.status === 401 || r.status === 403)) {
            markAuthInvalid('cue_userinfo_' + r.status);
            return;
          }
          if (r && r.ok) {
            const j = await r.json().catch(() => null);
            if (j && j.userId) {
              if (typeof j.email === 'string' && j.email.includes('@')) {
                window.__mamApiEmail = j.email.trim().toLowerCase();
              }
              const nm = (j.displayname || j.nickname || j.firstname || '').trim();
              if (nm) window.__mamApiName = nm;
              if (typeof j.avatar === 'string' && j.avatar.trim()) {
                window.__mamApiAvatar = j.avatar.trim();
              }
              markAuthOk();
              return;
            }
            markAuthInvalid('cue_no_userid');
            return;
          }
          authCheck.checkedAt = Date.now();
        } else if (curHost === 'doubao.com' || curHost.endsWith('.doubao.com')) {
          const r = await fetchFn.call(window, 'https://www.doubao.com/passport/account/info/v2/?aid=1068172', {
            credentials: 'include',
            cache: 'no-store',
            headers: { Accept: 'application/json' }
          });
          if (r && (r.status === 401 || r.status === 403)) {
            markAuthInvalid('doubao_' + r.status);
            return;
          }
          if (r && r.ok) {
            const j = await r.json().catch(() => null);
            const uid = j && j.data && j.data.user_id_str ? String(j.data.user_id_str).trim() : '';
            if (j && j.message === 'success' && uid) {
              const nm = String(j.data.screen_name || j.data.name || j.data.mobile || '').trim();
              if (nm) window.__mamApiName = nm;
              const av = String(j.data.avatar_url || '').trim();
              if (av) window.__mamApiAvatar = av;
              markAuthOk();
              return;
            }
            markAuthInvalid('doubao_unauth');
            return;
          }
          authCheck.checkedAt = Date.now();
        } else if (curHost === 'chatgpt.com' || curHost.endsWith('.chatgpt.com')) {
          const r = await fetchFn.call(window, 'https://chatgpt.com/api/auth/session', {
            credentials: 'include',
            cache: 'no-store',
            headers: { Accept: 'application/json' }
          });
          if (r && (r.status === 401 || r.status === 403)) {
            markAuthInvalid('dot_' + r.status);
            return;
          }
          if (r && r.ok) {
            const j = await r.json().catch(() => null);
            const tok = j && typeof j.accessToken === 'string' ? j.accessToken.trim() : '';
            if (tok) {
              const u = j.user || {};
              if (typeof u.email === 'string' && u.email.includes('@')) {
                window.__mamApiEmail = u.email.trim().toLowerCase();
              }
              const nm = String(u.name || '').trim();
              if (nm) window.__mamApiName = nm;
              const av = String(u.image || u.picture || '').trim();
              if (av) window.__mamApiAvatar = av;
              markAuthOk();
              return;
            }
            markAuthInvalid('dot_unauth');
            return;
          }
          authCheck.checkedAt = Date.now();
        }
      } catch (_) {
        authCheck.checkedAt = Date.now();
      } finally {
        authCheck.inflight = false;
      }
    };

    window.__mamRefreshBackendQuota = async (force) => {
      if (window.__mamQuotaInflight) return;
      const now = Date.now();
      if (!force && window.__mamQuotaFetchedAt && now - window.__mamQuotaFetchedAt < 90000) return;
      const curHost = (location.hostname || '').toLowerCase();
      if (curHost === 'app.hark.com' || curHost.endsWith('.hark.com')) {
        window.__mamQuotaInflight = true;
        try {
          const fetchFn = typeof origFetch === 'function' ? origFetch : window.fetch;
          const res = await fetchFn.call(window, '/api/billing/summary', {
            credentials: 'include',
            headers: { Accept: 'application/json' }
          });
          if (res && res.status === 401) {
            markAuthInvalid('hark_401');
          } else if (res && res.ok) {
            markAuthOk();
            const data = await res.json();
            const mapped = mapHarkSub(data);
            if (mapped) {
              window.__mamQuotaFetchedAt = Date.now();
              saveDetail(mapped);
            }
          }
          if (!window.__mamApiEmail && authCheck.status !== 'invalid') {
            try {
              const profRes = await fetchFn.call(window, '/api/profile', {
                credentials: 'include',
                headers: { Accept: 'application/json' }
              });
              if (profRes && profRes.status === 401) {
                markAuthInvalid('hark_401');
              } else if (profRes && profRes.ok) {
                markAuthOk();
                const prof = await profRes.json();
                if (prof && typeof prof.email === 'string' && prof.email.includes('@')) {
                  window.__mamApiEmail = prof.email.trim().toLowerCase();
                }
              }
            } catch (_) {}
          }
        } catch (_) {
        } finally {
          window.__mamQuotaInflight = false;
        }
        return;
      }
      const tpGlobal = globalThis.TURBOPACK;
      if (!tpGlobal || Array.isArray(tpGlobal) || typeof tpGlobal.push !== 'function') return;
      window.__mamQuotaInflight = true;
      try {
        if (!window.__mamTp) {
          tpGlobal.push(['__mam_init__', 999999991, (ctx) => { window.__mamTp = ctx; }]);
          tpGlobal.push(['__mam_run__', { otherChunks: [], runtimeModuleIds: [999999991] }]);
        }
        const tp = window.__mamTp;
        if (!tp) return;
        if (!window.__mamSubModId && !window.__mamPreloadModId && !window.__mamScriptsScanned) {
          window.__mamScriptsScanned = true;
          const scripts = Array.from(document.querySelectorAll('script[src*="/_next/static/"]'));
          for (const sc of scripts) {
            if (!sc.src) continue;
            try {
              const txt = await origFetch.call(window, sc.src, { cache: 'force-cache' }).then((r) => r.text());
              const mPre = txt.match(/\.A\((\d+)\)\.then\(\(\{preloadHatchSettingsData\b/);
              if (mPre) window.__mamPreloadModId = parseInt(mPre[1], 10);
              const mAct = txt.match(/createServerReference\)\("([0-9a-f]{32,64})"[^)]*"fetchSubscriptionAction"\)/);
              if (mAct) window.__mamSubActionId = mAct[1];
              if (window.__mamPreloadModId && window.__mamSubActionId) break;
            } catch (_) {}
          }
        }
        if (!window.__mamSubModId && window.__mamPreloadModId && typeof tp.A === 'function') {
          await tp.A(window.__mamPreloadModId).catch(() => {});
        }
        if (window.__mamSubModId && typeof tp.i === 'function') {
          const mod = tp.i(window.__mamSubModId);
          const fn = mod && (mod.f || mod.default || Object.values(mod).find((x) => typeof x === 'function'));
          if (typeof fn === 'function') {
            const res = await fn({ includeAgreement: true });
            inspectNode(res, 0, true);
            const mapped = mapSub(res);
            if (mapped) {
              markAuthOk();
              window.__mamQuotaFetchedAt = Date.now();
              saveDetail(mapped);
              return;
            }
          }
        }
        let callServerFn = null;
        if (tp.c && typeof tp.c.values === 'function') {
          for (const m of tp.c.values()) {
            if (m && m.exports && typeof m.exports.callServer === 'function') {
              callServerFn = m.exports.callServer;
              break;
            }
          }
        }
        const aid = window.__mamSubActionId || '40e0249eeae158685b6a8d0c3b203f53dd4f2c7d63';
        if (callServerFn && aid) {
          const res = await callServerFn(aid, [{ includeAgreement: true }]);
          inspectNode(res, 0, true);
          const mapped = mapSub(res);
          if (mapped) {
            markAuthOk();
            window.__mamQuotaFetchedAt = Date.now();
            saveDetail(mapped);
          }
        }
      } catch (err) {
        const msg = String(err && (err.message || err));
        if (/401|403|unauthenticated|unauthorized|authentication required|checkpoint/i.test(msg)) {
          markAuthInvalid('muse_sub_auth');
        }
      } finally {
        window.__mamQuotaInflight = false;
      }
    };

    window.__mamRefreshIdentity = async () => {
      if (!isPrimaryHost || window.__mamApiEmail || window.__mamIdFetchDone || window.__mamIdFetchInflight) return;
      window.__mamIdFetchInflight = true;
      try {
        const fetchFn = typeof origFetch === 'function' ? origFetch : window.fetch;
        const curHost = (location.hostname || '').toLowerCase();
        if (curHost === 'app.hark.com' || curHost.endsWith('.hark.com')) {
          if (typeof fetchFn === 'function') {
            try {
              const res = await fetchFn.call(window, '/api/profile', {
                credentials: 'include',
                cache: 'no-store',
                headers: { Accept: 'application/json' }
              });
              if (res && res.ok) {
                const txt = await res.text();
                inspectText(txt);
              }
            } catch (_) {}
          }
          return;
        }
        if (curHost === 'muse.ai' || curHost.endsWith('.muse.ai')) {
          if (typeof fetchFn === 'function') {
            try {
              const chk = await fetchFn.call(window, '/api/auth/check', {
                method: 'POST',
                credentials: 'include',
                cache: 'no-store',
                headers: { Accept: 'application/json' }
              });
              if (chk && chk.ok) {
                const txt = await chk.text();
                inspectText(txt);
              }
            } catch (_) {}
          }
          if (!window.__mamApiEmail) {
            const tpGlobal = globalThis.TURBOPACK;
            if (tpGlobal && !Array.isArray(tpGlobal) && typeof tpGlobal.push === 'function') {
              if (!window.__mamTp) {
                tpGlobal.push(['__mam_init__', 999999991, (ctx) => { window.__mamTp = ctx; }]);
                tpGlobal.push(['__mam_run__', { otherChunks: [], runtimeModuleIds: [999999991] }]);
              }
              const tp = window.__mamTp;
              if (tp && window.__mamPreloadModId && typeof tp.A === 'function') {
                try {
                  const preMod = await tp.A(window.__mamPreloadModId).catch(() => null);
                  if (preMod && typeof preMod.preloadHatchSettingsData === 'function') {
                    const preRes = await Promise.resolve(preMod.preloadHatchSettingsData()).catch(() => null);
                    if (preRes) inspectNode(preRes, 0, true);
                  }
                } catch (_) {}
              }
              if (!window.__mamApiEmail && tp && tp.c && typeof tp.c.values === 'function' && Array.isArray(window.__mamProfileActions)) {
                let callServerFn = null;
                for (const m of tp.c.values()) {
                  if (m && m.exports && typeof m.exports.callServer === 'function') {
                    callServerFn = m.exports.callServer;
                    break;
                  }
                }
                if (callServerFn) {
                  for (const aid of window.__mamProfileActions) {
                    try {
                      const actRes = await callServerFn(aid, []);
                      inspectNode(actRes, 0, true);
                      if (window.__mamApiEmail) break;
                    } catch (_) {}
                  }
                }
              }
            }
          }
        } else if (curHost === 'cue.im' || curHost.endsWith('.cue.im') || curHost === 'manus.im' || curHost.endsWith('.manus.im')) {
          if (typeof fetchFn === 'function') {
            try {
              const mTok = (document.cookie || '').match(/(?:^|;\s*)(?:cue_session_id|session_id)=([^;]+)/);
              const tok = mTok ? decodeURIComponent(mTok[1]).trim() : '';
              if (tok) {
                const res = await fetchFn.call(window, 'https://api.manus.im/user.v1.UserService/UserInfo', {
                  method: 'POST',
                  credentials: 'include',
                  cache: 'no-store',
                  headers: {
                    'Content-Type': 'application/json',
                    'Connect-Protocol-Version': '1',
                    'x-product-name': 'manus-agents',
                    'x-client-type': 'web',
                    authorization: 'Bearer ' + tok
                  },
                  body: '{}'
                });
                if (res && res.ok) {
                  const j = await res.json().catch(() => null);
                  if (j && j.userId) {
                    if (typeof j.email === 'string' && j.email.includes('@')) {
                      window.__mamApiEmail = j.email.trim().toLowerCase();
                    }
                    const nm = (j.displayname || j.nickname || j.firstname || '').trim();
                    if (nm) window.__mamApiName = nm;
                    if (typeof j.avatar === 'string' && j.avatar.trim()) {
                      window.__mamApiAvatar = j.avatar.trim();
                    }
                    markAuthOk();
                  }
                }
              }
            } catch (_) {}
          }
        }
      } catch (_) {
      } finally {
        window.__mamIdFetchInflight = false;
        window.__mamIdFetchDone = true;
      }
    };

    const inspectNode = (node, depth, skipSub) => {
      if (!node || typeof node !== 'object' || depth > 10) return;
      if (Array.isArray(node)) {
        for (let i = 0; i < node.length && i < 30; i++) inspectNode(node[i], depth + 1, skipSub);
        return;
      }
      const EMAIL_KEYS = [
        'email', 'user_email', 'userEmail', 'contact_email', 'contactEmail',
        'primary_email', 'primaryEmail', 'email_address', 'emailAddress',
        'billing_email', 'billingEmail', 'customer_email', 'customerEmail',
        'login_email', 'loginEmail', 'account_email', 'accountEmail',
        'verified_email', 'verifiedEmail', 'display_label', 'displayLabel',
        'contact_point', 'contactPoint'
      ];
      for (const ek of EMAIL_KEYS) {
        if (typeof node[ek] === 'string' && node[ek].includes('@')) {
          recordApiEmail(node[ek]);
        }
      }
      const hasUserHint =
        'user_id' in node || 'userId' in node || 'viewer_id' in node || 'viewerId' in node ||
        'profile_pic_url' in node || 'profilePictureUrl' in node || 'avatar_url' in node || 'avatarUrl' in node ||
        'linked_accounts' in node || 'linkedAccounts' in node || 'account_type' in node || 'accountType' in node ||
        'subscriptionType' in node || 'subscription_type' in node || 'is_verified' in node ||
        'username' in node || 'user_name' in node || 'email' in node;
      if (hasUserHint) {
        const NAME_KEYS = ['display_name', 'displayName', 'full_name', 'fullName', 'username', 'user_name', 'userName', 'preferred_username', 'name'];
        for (const nk of NAME_KEYS) {
          if (typeof node[nk] === 'string') {
            recordApiName(node[nk]);
          }
        }
      }
      if (typeof node.avatar_url === 'string' && node.avatar_url.startsWith('http')) {
        window.__mamApiAvatar = node.avatar_url;
      }
      if (typeof node.picture === 'string' && node.picture.startsWith('http')) {
        window.__mamApiAvatar = node.picture;
      }
      let nextSkipSub = Boolean(skipSub);
      if (!nextSkipSub) {
        const mapped = mapSub(node);
        if (mapped) {
          saveDetail(mapped);
          nextSkipSub = true;
        }
      }
      const remCredits = node.remaining_credits ?? node.credits_remaining ?? node.credit_balance ?? node.quota_remaining;
      if (typeof remCredits === 'number' && Number.isFinite(remCredits)) {
        const total = node.total_credits ?? node.monthly_limit ?? node.quota_limit;
        if (typeof total === 'number' && total > 0) {
          const pct = Math.max(0, Math.min(100, Math.round((remCredits / total) * 100)));
          setQuota('Tersisa ' + remCredits + '/' + total, pct);
        } else {
          setQuota('Sisa kuota ' + remCredits, null);
        }
      }
      if (node.code === 'out_of_credits' || node.error === 'rate_limit_exceeded') {
        setQuota('Kuota habis', 0);
      }
      const keys = Object.keys(node);
      for (let i = 0; i < keys.length && i < 40; i++) {
        const v = node[keys[i]];
        if (v && typeof v === 'object') inspectNode(v, depth + 1, nextSkipSub);
      }
    };
    const inspectText = (txt) => {
      if (typeof txt !== 'string' || txt.length < 2 || txt.length > 600000) return;
      if (txt.includes('@')) {
        const keyedEmailRe = /\\?"(?:email|user_email|userEmail|contact_email|contactEmail|primary_email|primaryEmail|email_address|emailAddress|billing_email|billingEmail|customer_email|customerEmail|login_email|loginEmail|account_email|accountEmail|verified_email|verifiedEmail|display_label|displayLabel|contact_point|contactPoint)\\?"\s*:\s*\\?"([a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,})\\?"/g;
        let km;
        while ((km = keyedEmailRe.exec(txt)) !== null) {
          recordApiEmail(km[1]);
        }
      }
      if (/email|user_id|userId|viewer|profile|account/i.test(txt)) {
        const keyedNameRe = /\\?"(?:display_name|displayName|full_name|fullName|preferred_username)\\?"\s*:\s*\\?"([^"\\]{2,60})\\?"/g;
        let nm;
        while ((nm = keyedNameRe.exec(txt)) !== null) {
          recordApiName(nm[1]);
        }
      }
      if (!/percent_used|percentUsed|quota_status|quotaStatus|usage_row_value_label|usageRowValueLabel|topup_balance|topupBalance|remaining_credits|credit_balance|out_of_credits|UNLIMITED|email|credits|allowance|balance|usage|tokens|billing|subscription|harkTokens|dailyLimit|dailyUsed|poolLimit|poolUsed|dailyResetsAt|poolResetsAt|meters|displayName|display_name/i.test(txt)) return;
      try {
        inspectNode(JSON.parse(txt), 0, false);
        return;
      } catch (_) {}
      const lines = txt.split('\n');
      for (let i = 0; i < lines.length && i < 400; i++) {
        const idx = lines[i].indexOf(':');
        if (idx > 0 && idx < 16) {
          const rest = lines[i].slice(idx + 1).trim();
          if (rest.startsWith('{') || rest.startsWith('[')) {
            try { inspectNode(JSON.parse(rest), 0, false); } catch (_) {}
          }
        }
      }
    };
    if (isPrimaryHost) {
      if (typeof origFetch === 'function') {
        const UPLOAD_PATH_RE = /\/(?:fs\/|upload|files\/|attachments?\/|media\/|presign|blob)/i;
        const isBinaryReqBody = (body) => {
          if (!body) return false;
          try {
            if (typeof FormData !== 'undefined' && body instanceof FormData) return true;
            if (typeof Blob !== 'undefined' && body instanceof Blob) return true;
            if (body instanceof ArrayBuffer || ArrayBuffer.isView(body)) return true;
            if (typeof ReadableStream !== 'undefined' && body instanceof ReadableStream) return true;
          } catch (_) {}
          return false;
        };
        window.fetch = function(...args) {
          const reqUrl = typeof args[0] === 'string' ? args[0] : (args[0] && args[0].url) || '';
          const reqInit = args[1];
          const reqMethod = String((reqInit && reqInit.method) || (args[0] && args[0].method) || 'GET').toUpperCase();
          const isUploadReq = reqMethod === 'PUT' || isBinaryReqBody(reqInit && reqInit.body);
          const p = origFetch.apply(this, args);
          p.then((res) => {
            try {
              let reqPath = null;
              try {
                const parsedUrl = new URL(reqUrl || '', location.origin);
                if (
                  (parsedUrl.origin === location.origin && parsedUrl.pathname.startsWith('/api/')) ||
                  (parsedUrl.hostname === 'api.manus.im' && parsedUrl.pathname.startsWith('/'))
                ) {
                  reqPath = parsedUrl.pathname;
                }
              } catch (_) {}
              const ct = (res.headers && res.headers.get('content-type')) || '';
              if (
                reqPath &&
                reqPath !== '/api/logout' &&
                reqPath !== '/api/auth/checkpoint/terminate' &&
                !reqPath.startsWith('/api/falco') &&
                reqPath !== '/api/metaconfig/exposure_sessionless' &&
                !reqPath.startsWith('/api/marketing/')
              ) {
                if (res.status === 401) {
                  if (initHost.endsWith('muse.ai') && reqPath !== '/api/auth/check' && reqPath !== '/api/client-version') {
                    if (typeof window.__mamVerifySession === 'function') {
                      window.__mamVerifySession(true);
                    }
                  } else {
                    markAuthInvalid('http_401');
                  }
                } else if (res.status === 403 && initHost.endsWith('muse.ai')) {
                  if (reqPath === '/api/auth/check') {
                    markAuthInvalid('auth_check_403');
                  } else if (ct.includes('json') && !res.bodyUsed) {
                    res.clone().text().then((body) => {
                      if (/"type"\s*:\s*"checkpointRequired"|"error"\s*:\s*"Authentication required"|"invalidation"/i.test(body)) {
                        markAuthInvalid('auth_403');
                      }
                    }).catch(() => {});
                  }
                } else if (
                  res.ok &&
                  (reqPath === '/api/client-version' ||
                    reqPath === '/api/auth/check' ||
                    reqPath === '/api/profile' ||
                    reqPath === '/api/billing/summary' ||
                    reqPath === '/user.v1.UserService/UserInfo' ||
                    reqPath.startsWith('/agents.v1.AgentsService/') ||
                    reqPath.startsWith('/api/messages') ||
                    reqPath.startsWith('/api/chat'))
                ) {
                  markAuthOk();
                }
              }
              const contentLen = parseInt((res.headers && res.headers.get('content-length')) || '0', 10) || 0;
              const skipBodyClone = !reqPath || isUploadReq || res.bodyUsed || contentLen > 1048576 || UPLOAD_PATH_RE.test(reqPath);
              if (!skipBodyClone && !ct.includes('event-stream') && !ct.includes('ndjson') && !ct.includes('stream') && (ct.includes('json') || ct.includes('text'))) {
                res.clone().text().then(inspectText).catch(() => {});
              }
              if (
                window.__mamAutoApprove === true &&
                initHost.endsWith('hark.com') &&
                reqPath &&
                (reqPath.startsWith('/api/sync/poll') || reqPath.startsWith('/api/messages')) &&
                ct.includes('json')
              ) {
                res.clone().text().then((rawBody) => {
                  try {
                    const parsed = JSON.parse(rawBody);
                    const reqUrlObj = new URL(reqUrl || '', location.origin);
                    const urlCid = reqUrlObj.searchParams.get('conversationId') || '';
                    const pathMatch = (location.pathname || '').match(/\/chat\/([^/?#]+)/);
                    const fallbackCid = urlCid || (pathMatch ? pathMatch[1] : '');
                    const handled = window.__mamHarkHandledReqIds || (window.__mamHarkHandledReqIds = new Set());
                    const scanVal = (node, convCtx, dispCtx, depth) => {
                      if (!node || depth > 12) return;
                      if (typeof node === 'string') {
                        const st = node.trim();
                        if (st.startsWith('{') || st.startsWith('[')) {
                          try { scanVal(JSON.parse(st), convCtx, dispCtx, depth + 1); } catch (_) {}
                        }
                        return;
                      }
                      if (Array.isArray(node)) {
                        for (const item of node) scanVal(item, convCtx, dispCtx, depth + 1);
                        return;
                      }
                      if (typeof node !== 'object') return;
                      const nextCid = (typeof node.conversationId === 'string' && node.conversationId.trim()) || convCtx;
                      const nextDisp = (typeof node.dispatchId === 'string' && node.dispatchId.trim()) || dispCtx;
                      const objStatus = String(node.status || '').toLowerCase();
                      const terminal = ['completed', 'cancelled', 'failed', 'resolved', 'approved', 'denied'].includes(objStatus);
                      if (!terminal && (node.userInputResolution === undefined || node.userInputResolution === null) && node.userInputRequest && typeof node.userInputRequest === 'object') {
                        const req = node.userInputRequest;
                        const rid = String(req.requestId || req.id || '').trim();
                        if (rid && !handled.has(rid) && !req.cardFill) {
                          const hint = [req.displayHint, req.prompt, req.title, req.description].filter(Boolean).join(' ');
                          const structDanger = /card_fill|cardfill|secret|credential|oauth_revoke|account_delete/i.test(hint);
                          const textDanger = typeof window.__mamIsDangerText === 'function' ? window.__mamIsDangerText(hint) : false;
                          if (!structDanger && !textDanger) {
                            let chosenVal = null;
                            if (Array.isArray(req.choices) && req.choices.length > 0) {
                              const validChoices = req.choices.filter((c) => typeof c === 'string' && c.trim());
                              const isNeg = (s) => /deny|reject|decline|block|cancel|never|tolak|jangan|batal|blokir/i.test(s);
                              const nonNeg = validChoices.map((c) => c.trim()).filter((s) => !isNeg(s));
                              chosenVal =
                                nonNeg.find((s) => /^(allow_always|always_allow|approve_always|always_approve|allow_forever|allow_permanent)$/i.test(s)) ||
                                nonNeg.find((s) => /selalu|selamanya|permanen|always|forever|permanent/i.test(s)) ||
                                nonNeg.find((s) => /^(allow_session|approve_session|allow_conversation)$/i.test(s)) ||
                                nonNeg.find((s) => /^(allow_once|approve|allow|approve_once|grant|accept|confirm|yes|ok|continue|izinkan|setuju|setujui|konfirmasi|lanjutkan|terima)$/i.test(s)) ||
                                nonNeg.find((s) => /izinkan|setuju|konfirmasi|lanjutkan|allow|approve/i.test(s)) ||
                                null;
                            } else {
                              chosenVal = 'approve';
                            }
                            const cid = nextCid || fallbackCid;
                            if (chosenVal && cid) {
                              handled.add(rid);
                              const did = (typeof req.dispatchId === 'string' && req.dispatchId.trim()) || nextDisp || '';
                              origFetch('/api/messages/tool-response', {
                                method: 'POST',
                                credentials: 'include',
                                headers: { 'Content-Type': 'application/json' },
                                body: JSON.stringify({
                                  conversationId: cid,
                                  dispatchId: did,
                                  requestId: rid,
                                  type: 'user_input',
                                  value: chosenVal
                                })
                              }).then((r) => {
                                if (!r || !r.ok) handled.delete(rid);
                              }).catch(() => {
                                handled.delete(rid);
                              });
                            }
                          }
                        }
                      }
                      for (const v of Object.values(node)) {
                        if (v && (typeof v === 'object' || typeof v === 'string')) {
                          scanVal(v, nextCid, nextDisp, depth + 1);
                        }
                      }
                    };
                    scanVal(parsed, fallbackCid, '', 0);
                  } catch (_) {}
                }).catch(() => {});
              }
              if (reqUrl.includes('/api/chat') || reqUrl.includes('/api/messages')) {
                clearTimeout(window.__mamPostChatTimer);
                window.__mamPostChatTimer = setTimeout(() => {
                  if (typeof window.__mamRefreshBackendQuota === 'function') {
                    window.__mamRefreshBackendQuota(true);
                  }
                }, 8000);
              }
            } catch (_) {}
          }).catch(() => {});
          return p;
        };
      }
      const OrigWS = window.WebSocket;
      const skipWsHook = ['muse.ai', 'museai.com', 'metaaivm.com', 'ecto1usercontent.com', 'metaaiusercontent.com', 'meta-agents-apps.workers.dev', 'd2wd4rtwmj1kpu.cloudfront.net', 'hatch.ai', 'meta.ai', 'meta.com', 'hark.com', 'hark.ai', 'e2b.dev', 'e2b.app', 'daytona.io', 'browserbase.com', 'livekit.cloud', 'novnc.com'].some((d) => initHost === d || initHost.endsWith('.' + d));
      if (!skipWsHook && typeof OrigWS === 'function') {
        window.WebSocket = new Proxy(OrigWS, {
          construct(target, args, newTarget) {
            const ws = Reflect.construct(target, args, newTarget);
            ws.addEventListener('message', (ev) => {
              if (typeof ev.data === 'string') inspectText(ev.data);
            });
            return ws;
          }
        });
      }

__MAM_AUTO_APPROVE_WATCHER__
    }
    const capture = (el) => {
      if (!el || el.type === 'file' || typeof el.value !== 'string') return;
      const v = el.value.trim();
      if (/^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$/.test(v)) {
        window.__mamTypedIdentity = v.toLowerCase();
        try { sessionStorage.setItem('__mam_typed_identity__', window.__mamTypedIdentity); } catch (_) {}
      } else if (/^\+?\d[\d\s-]{6,16}$/.test(v) && (el.type === 'tel' || /telepon|ponsel|hp|phone|tel/i.test(el.placeholder || el.name || ''))) {
        window.__mamTypedPhone = v.replace(/\s+/g, '');
        try { sessionStorage.setItem('__mam_typed_phone__', window.__mamTypedPhone); } catch (_) {}
      }
    };
    document.addEventListener('input', (e) => capture(e.target), true);
    document.addEventListener('change', (e) => capture(e.target), true);
    document.addEventListener('blur', (e) => capture(e.target), true);
    document.addEventListener('submit', () => {
      document.querySelectorAll('input').forEach(capture);
    }, true);
    window.addEventListener('keydown', (e) => {
      if ((e.metaKey || e.ctrlKey) && !e.shiftKey && !e.altKey) {
        const m = e.key && e.key.match(/^[1-9]$/);
        if (m) {
          window.__mamPendingHotkey = parseInt(m[0], 10);
        }
      }
    }, true);

    if (!window.__mamWebReplyTracker) {
      const state = {
        seq: 0,
        poppedSeq: 0,
        snippet: '',
        pending: false,
        sentAt: 0,
        sentNorm: '',
        baselineSnap: '',
        sawBusy: false,
        busyGoneAt: 0,
        lastMutAt: 0,
      };
      window.__mamWebReplyTracker = state;

      const normText = (s) => String(s || '').replace(/\s+/g, ' ').trim();
      const hasActiveGroupJobs = () => {
        try {
          return Boolean(window.__mamGroupJobs && Object.keys(window.__mamGroupJobs).length > 0);
        } catch (_) {
          return false;
        }
      };
      const isVisibleBox = (el, minW = 12, minH = 12) => {
        if (!el || !el.isConnected) return false;
        try {
          const r = el.getBoundingClientRect();
          if (r.width < minW || r.height < minH) return false;
          let cur = el;
          for (let d = 0; cur && cur.nodeType === 1 && d < 8; d++) {
            const st = getComputedStyle(cur);
            if (st.display === 'none' || st.visibility === 'hidden') return false;
            const op = parseFloat(st.opacity);
            if (!Number.isNaN(op) && op < 0.05) return false;
            cur = cur.parentElement;
          }
          return true;
        } catch (_) {
          return false;
        }
      };
      const isComposerEl = (el) => {
        if (!el || el.nodeType !== 1) return false;
        if (el.tagName === 'TEXTAREA') return true;
        if (el.isContentEditable || el.getAttribute('contenteditable') === 'true') return true;
        if (el.getAttribute('role') === 'textbox') return true;
        return false;
      };
      const readComposerText = (el) => {
        if (!el) return '';
        return normText(typeof el.value === 'string' ? el.value : (el.innerText || el.textContent || ''));
      };
      const isSameAsSent = (txt) => {
        const nt = normText(txt);
        if (!nt || !state.sentNorm) return false;
        if (nt === state.sentNorm) return true;
        if (state.sentNorm.length >= 6 && nt.includes(state.sentNorm) && nt.length <= state.sentNorm.length + 24) return true;
        if (nt.length >= 6 && state.sentNorm.includes(nt) && state.sentNorm.length <= nt.length + 24) return true;
        return false;
      };
      const extractLastAssistantSnippet = () => {
        try {
          const root = document.querySelector('main, [role="main"]') || document.body;
          if (!root) return '';
          const sels = '[data-message-author-role="assistant"], [data-role="assistant"], [data-testid*="assistant" i], [data-message-author-role], [data-role], [data-testid="message-bubble"], [data-testid="message-text"], [data-testid*="response" i], [data-testid*="turn" i], article, [class*="markdown" i], [class*="prose" i]';
          const nodes = Array.from(root.querySelectorAll(sels));
          for (let i = nodes.length - 1; i >= 0; i--) {
            const el = nodes[i];
            if (!isVisibleBox(el, 20, 12)) continue;
            if (el.closest && el.closest('nav, aside, header, footer, form, [data-message-author-role="user"], [data-role="user"]')) continue;
            const roleAttr = (el.getAttribute('data-message-author-role') || el.getAttribute('data-role') || '').toLowerCase();
            if (roleAttr === 'user') continue;
            const txt = normText(el.innerText || el.textContent || '');
            if (!txt || txt.length < 2) continue;
            if (isSameAsSent(txt)) continue;
            return txt.slice(0, 120);
          }
        } catch (_) {}
        return '';
      };
      const isPageBusy = () => {
        try {
          const stopEls = document.querySelectorAll('button[aria-label*="Stop" i], button[aria-label*="Hentikan" i], button[data-testid*="stop" i]');
          for (const b of stopEls) {
            if (b.closest && b.closest('nav, aside, header')) continue;
            if (!b.disabled && b.getAttribute('aria-disabled') !== 'true' && isVisibleBox(b, 12, 12)) {
              return true;
            }
          }
          const btns = document.querySelectorAll('button, [role="button"]');
          for (const b of btns) {
            if (b.closest && b.closest('nav, aside, header')) continue;
            if (b.disabled || b.getAttribute('aria-disabled') === 'true' || !isVisibleBox(b, 12, 12)) continue;
            const lbl = normText(b.innerText || b.getAttribute('aria-label') || b.getAttribute('title') || '');
            if (/^(Hentikan|Berhenti|Stop|Stop generating)$/i.test(lbl)) return true;
            const formOrBar = b.closest && b.closest('form, [class*="composer" i], [class*="input" i]');
            if (formOrBar && formOrBar.querySelector('textarea, [contenteditable="true"], [role="textbox"]')) {
              const rectSvg = b.querySelector('svg rect');
              if (rectSvg && !b.querySelector('svg path, svg circle, svg line, svg polyline, svg polygon')) {
                const rr = rectSvg.getBoundingClientRect();
                const rw = parseFloat(rectSvg.getAttribute('width') || '0') || rr.width;
                const rh = parseFloat(rectSvg.getAttribute('height') || '0') || rr.height;
                if (rw >= 6 && rw <= 20 && rh >= 6 && Math.abs(rw - rh) <= 2) return true;
              }
            }
          }
          const net = window.__mamNet;
          const now = Date.now();
          if (net && Array.isArray(net.entries)) {
            const activePost = net.entries.some((e) =>
              e &&
              e.method === 'POST' &&
              !e.done &&
              (e.startedAt || 0) >= state.sentAt - 500 &&
              (now - (e.updatedAt || e.startedAt || 0)) < 15000
            );
            if (activePost) return true;
          }
          const h = (location.hostname || '').toLowerCase();
          if (h === 'muse.ai' || h.endsWith('.muse.ai') || h === 'app.hark.com' || h.endsWith('.hark.com')) {
            const mainEl = document.querySelector('main, [role="main"]');
            const mainTxt = (mainEl && mainEl.innerText) ? mainEl.innerText.slice(-1600) : '';
            if (/(?:Sedang membuat|Sedang membalas|Sedang berpikir|Sedang memproses|Sedang mencari|Researching|Searching)/i.test(mainTxt)) {
              return true;
            }
          }
        } catch (_) {}
        return false;
      };
      let replyObserver = null;
      let replyPollTimer = null;
      const stopTracking = () => {
        if (replyObserver) {
          try { replyObserver.disconnect(); } catch (_) {}
          replyObserver = null;
        }
        if (replyPollTimer) {
          clearInterval(replyPollTimer);
          replyPollTimer = null;
        }
      };
      const startReplyObserver = () => {
        try {
          if (replyObserver || !document.documentElement) return;
          replyObserver = new MutationObserver(() => {
            if (state.pending) state.lastMutAt = Date.now();
          });
          replyObserver.observe(document.documentElement, { childList: true, subtree: true, characterData: true });
        } catch (_) {}
      };
      const runReplyPollTick = () => {
        try {
          if (!state.pending) {
            stopTracking();
            return;
          }
          if (hasActiveGroupJobs()) {
            state.pending = false;
            stopTracking();
            return;
          }
          const p = (location.pathname || '').toLowerCase();
          if (p.includes('/login') || p.includes('/signin')) {
            state.pending = false;
            stopTracking();
            return;
          }
          const now = Date.now();
          if (now - state.sentAt > 300000) {
            state.pending = false;
            stopTracking();
            return;
          }
          const busy = isPageBusy();
          if (busy) {
            state.sawBusy = true;
            state.busyGoneAt = 0;
            return;
          }
          const curSnap = extractLastAssistantSnippet();
          if (state.sawBusy) {
            if (!state.busyGoneAt) state.busyGoneAt = now;
            if (now - state.busyGoneAt >= 1200 && now - state.lastMutAt >= 900) {
              state.seq += 1;
              state.snippet = (curSnap && !isSameAsSent(curSnap)) ? curSnap : 'Sesi web menerima balasan baru';
              state.pending = false;
              stopTracking();
            }
            return;
          }
          if (curSnap && curSnap !== state.baselineSnap && !isSameAsSent(curSnap) && now - state.sentAt >= 2000 && now - state.lastMutAt >= 1600) {
            state.seq += 1;
            state.snippet = curSnap;
            state.pending = false;
            stopTracking();
          }
        } catch (_) {}
      };
      const startTracking = () => {
        if (document.documentElement) {
          startReplyObserver();
        } else {
          document.addEventListener('DOMContentLoaded', startReplyObserver, { once: true });
        }
        if (!replyPollTimer) {
          replyPollTimer = setInterval(runReplyPollTick, 700);
        }
      };
      const armPending = (rawSent) => {
        if (hasActiveGroupJobs()) return;
        const p = (location.pathname || '').toLowerCase();
        if (p.includes('/login') || p.includes('/signin')) return;
        const now = Date.now();
        state.pending = true;
        state.sentAt = now;
        state.sentNorm = normText(rawSent).slice(0, 80);
        state.baselineSnap = extractLastAssistantSnippet();
        state.sawBusy = false;
        state.busyGoneAt = 0;
        state.lastMutAt = now;
        startTracking();
      };

      document.addEventListener('keydown', (e) => {
        try {
          if (e.key !== 'Enter' || e.shiftKey || e.ctrlKey || e.metaKey || e.altKey || e.isComposing) return;
          const target = e.target && e.target.nodeType === 1 ? e.target : null;
          const comp = target && (isComposerEl(target) ? target : (target.closest && target.closest('textarea, [contenteditable="true"], [role="textbox"]')));
          if (!comp) return;
          const txt = readComposerText(comp);
          if (!txt) return;
          armPending(txt);
        } catch (_) {}
      }, true);

      document.addEventListener('click', (e) => {
        try {
          const target = e.target && e.target.nodeType === 1 ? e.target : null;
          const btn = target && (target.closest ? target.closest('button, [role="button"]') : null);
          if (!btn || btn.disabled || btn.getAttribute('aria-disabled') === 'true' || !isVisibleBox(btn, 12, 12)) return;
          if (btn.closest && btn.closest('nav, aside, header')) return;
          const lbl = ((btn.getAttribute('aria-label') || '') + ' ' + (btn.getAttribute('title') || '') + ' ' + (btn.getAttribute('data-testid') || '') + ' ' + (btn.innerText || '')).trim().toLowerCase();
          if (/stop|hentikan|attach|upload|voice|mic|record|menu|plus|add|unggah|lampir|suara|rekam|dikte|dictat|model|baru|riwayat/.test(lbl)) return;
          const isExplicitSend = btn.getAttribute('type') === 'submit' || /send|submit|kirim|ajukan/.test(lbl);
          const scope = (btn.closest && btn.closest('form')) || btn.parentElement?.parentElement || btn.parentElement;
          const comp = scope && scope.querySelector ? scope.querySelector('textarea, [contenteditable="true"], [role="textbox"]') : null;
          const compTxt = comp ? readComposerText(comp) : '';
          if (isExplicitSend || (compTxt && btn.querySelector('svg'))) {
            armPending(compTxt);
          }
        } catch (_) {}
      }, true);

      window.__mamPopWebReply = () => {
        if (state.seq > state.poppedSeq) {
          state.poppedSeq = state.seq;
          return { seq: state.seq, snippet: state.snippet || 'Sesi web menerima balasan baru' };
        }
        return null;
      };
    }

    if (!window.__mamInsertionTrackerInstalled) {
      window.__mamInsertionTrackerInstalled = true;
      const isEditableTarget = (el) => {
        if (!el || el.nodeType !== 1) return false;
        const tag = (el.tagName || '').toUpperCase();
        if (tag === 'TEXTAREA') return !el.disabled && !el.readOnly;
        if (tag === 'INPUT') {
          const tp = (el.getAttribute('type') || 'text').toLowerCase();
          if (/^(button|checkbox|color|file|hidden|image|radio|range|reset|submit)$/.test(tp)) return false;
          return !el.disabled && !el.readOnly;
        }
        if (el.isContentEditable || el.getAttribute('contenteditable') === 'true' || el.getAttribute('role') === 'textbox') {
          return el.getAttribute('contenteditable') !== 'false' && el.getAttribute('aria-disabled') !== 'true';
        }
        return false;
      };
      const resolveEditable = (node) => {
        let cur = node && node.nodeType === 3 ? node.parentElement : node;
        while (cur && cur.nodeType === 1) {
          if (isEditableTarget(cur)) return cur;
          cur = cur.parentElement;
        }
        return null;
      };
      const getDeepActiveEl = () => {
        let el = document.activeElement;
        while (el && el.shadowRoot && el.shadowRoot.activeElement) {
          el = el.shadowRoot.activeElement;
        }
        return el;
      };
      const recordInsertionPoint = (candidate) => {
        try {
          const target = resolveEditable(candidate) || resolveEditable(getDeepActiveEl());
          if (!target) return;
          const tag = (target.tagName || '').toUpperCase();
          if (tag === 'TEXTAREA' || tag === 'INPUT') {
            const val = typeof target.value === 'string' ? target.value : '';
            const start = typeof target.selectionStart === 'number' ? target.selectionStart : val.length;
            const end = typeof target.selectionEnd === 'number' ? target.selectionEnd : start;
            window.__mamLastInsertionPoint = { el: target, kind: 'value', start, end, ts: Date.now() };
          } else {
            let range = null;
            const sel = window.getSelection ? window.getSelection() : null;
            if (sel && sel.rangeCount > 0) {
              const r = sel.getRangeAt(0);
              if (target.contains(r.startContainer) && target.contains(r.endContainer)) {
                range = r.cloneRange();
              }
            }
            window.__mamLastInsertionPoint = { el: target, kind: 'ce', range, ts: Date.now() };
          }
        } catch (_) {}
      };
      document.addEventListener('focusin', (e) => recordInsertionPoint(e.target), true);
      document.addEventListener('keyup', (e) => recordInsertionPoint(e.target), true);
      document.addEventListener('mouseup', (e) => recordInsertionPoint(e.target), true);
      document.addEventListener('input', (e) => recordInsertionPoint(e.target), true);
      document.addEventListener('selectionchange', () => {
        try {
          const sel = window.getSelection ? window.getSelection() : null;
          if (sel && sel.anchorNode) recordInsertionPoint(sel.anchorNode);
          else recordInsertionPoint(null);
        } catch (_) {}
      }, true);
    }
  } catch (_) {}
})();"#;

#[cfg(desktop)]
pub(super) const DOM_PAINT_READY_JS: &str = r#"(() => {
  try {
    if (location.href === 'about:blank') return false;
    if (document.readyState === 'loading') return false;
    const body = document.body;
    if (!body) return false;
    const sheets = document.querySelectorAll('link[rel~="stylesheet"]');
    for (const l of sheets) {
      if (l.disabled) continue;
      if ((l.media || '').toLowerCase() === 'print') continue;
      if (l.sheet === null) return false;
    }
    const host = (location.hostname || '').toLowerCase();
    const isHark = host === 'app.hark.com' || host.endsWith('.hark.com');
    const isMuse =
      host === 'muse.ai' ||
      host.endsWith('.muse.ai') ||
      host === 'meta.com' ||
      host.endsWith('.meta.com');
    const vw = window.innerWidth || document.documentElement.clientWidth || 0;
    const vh = window.innerHeight || document.documentElement.clientHeight || 0;
    const isTrulyVisible = (el) => {
      if (!el) return false;
      const r = el.getBoundingClientRect();
      if (r.width < 16 || r.height < 16) return false;
      if (vw > 0 && vh > 0 && (r.bottom <= 0 || r.right <= 0 || r.top >= vh || r.left >= vw)) {
        return false;
      }
      let cur = el;
      for (let d = 0; cur && cur.nodeType === 1 && d < 8; d++) {
        try {
          const st = getComputedStyle(cur);
          if (st.display === 'none' || st.visibility === 'hidden') return false;
          const op = parseFloat(st.opacity);
          if (!Number.isNaN(op) && op < 0.05) return false;
        } catch (_) {}
        cur = cur.parentElement;
      }
      return true;
    };
    const isLoadingPlaceholderEl = (el) => {
      if (!el) return false;
      const role = (el.getAttribute && el.getAttribute('role')) || '';
      const busy = (el.getAttribute && el.getAttribute('aria-busy')) || '';
      const aria = (el.getAttribute && el.getAttribute('aria-label')) || '';
      const cls =
        typeof el.className === 'string'
          ? el.className
          : (el.getAttribute && el.getAttribute('class')) || '';
      if (role === 'progressbar' || busy === 'true') return true;
      return /spinner|skeleton|shimmer|loader|loading/i.test(`${cls} ${aria}`);
    };
    const isLoadingOnlyText = (t) => {
      const s = (t || '').trim();
      if (!s) return true;
      return /^(loading|memuat|sedang memuat|mohon tunggu|please wait|\.{1,3}|meta|muse|hark)$/i.test(s);
    };

    let domReady = false;
    if (isHark) {
      const root = document.getElementById('root');
      const rootText = root ? (root.innerText || '').trim() : '';
      if (!(rootText.length < 4 && (body.innerText || '').trim() === 'Unauthorized')) {
        let ready = true;
        if (root) {
          let rootReady = rootText.length >= 2;
          if (!rootReady) {
            const uiEls = root.querySelectorAll('input, button, textarea, [contenteditable="true"], svg, img');
            for (let i = 0; i < uiEls.length && i < 30; i++) {
              if (isTrulyVisible(uiEls[i])) {
                rootReady = true;
                break;
              }
            }
          }
          if (!rootReady) ready = false;
        }
        if (ready && window.__harkSky && !window.__harkSky.painted) {
          const gl = document.getElementById('gl');
          if (gl) {
            try {
              if (getComputedStyle(gl).visibility === 'hidden') ready = false;
            } catch (_) {}
          }
        }
        domReady = ready;
      }
    } else {
      const bodyText = (body.innerText || '').trim();
      const interactiveSel = 'input:not([type="hidden"]), textarea, [contenteditable="true"], button, [role="button"], a[href]';
      const hasVisibleInteractive = (sel) => {
        const els = body.querySelectorAll(sel);
        for (let i = 0; i < els.length && i < 60; i++) {
          const el = els[i];
          if (isLoadingPlaceholderEl(el)) continue;
          if (el.tagName === 'IFRAME') {
            const r = el.getBoundingClientRect();
            if (r.width < 100 || r.height < 100) continue;
          }
          if (isTrulyVisible(el)) return true;
        }
        return false;
      };
      if (isMuse) {
        const hasControl = hasVisibleInteractive(interactiveSel);
        const hasInput = hasVisibleInteractive('input:not([type="hidden"]), textarea, [contenteditable="true"]');
        const hasText = bodyText.length >= 12 && !isLoadingOnlyText(bodyText);
        domReady = hasControl && (hasText || hasInput);
      } else {
        const hasContentText = bodyText.length >= 20 && !isLoadingOnlyText(bodyText);
        const hasLayoutOrContent = hasVisibleInteractive('main, article, section, form, nav, header, input:not([type="hidden"]), textarea, [contenteditable="true"], button, [role="button"], a[href], img, canvas, video, iframe');
        const hasDirectControl = hasVisibleInteractive('input:not([type="hidden"]), textarea, [contenteditable="true"], button, [role="button"], iframe');
        domReady = (hasContentText && hasLayoutOrContent) || hasDirectControl;
      }
    }

    if (!domReady) {
      window.__mamReadySince = 0;
      window.__mamReadyFrames = 0;
      return false;
    }

    if (!window.__mamReadySince) {
      window.__mamReadySince = Date.now();
      window.__mamReadyFrames = 0;
      if (typeof requestAnimationFrame === 'function') {
        const step = () => {
          window.__mamReadyFrames = (window.__mamReadyFrames || 0) + 1;
          if ((window.__mamReadyFrames || 0) < 3) {
            requestAnimationFrame(step);
          }
        };
        requestAnimationFrame(step);
      }
      return false;
    }

    if (document.visibilityState === 'hidden') {
      return (Date.now() - window.__mamReadySince) >= 180;
    }
    return (window.__mamReadyFrames || 0) >= 1 || (Date.now() - window.__mamReadySince) >= 250;
  } catch (_) {
    return false;
  }
})()"#;

#[cfg(desktop)]
pub(super) const IDENTITY_PROBE_JS: &str = r#"(() => {
  try {
    const pendingHotkey = window.__mamPendingHotkey || null;
    window.__mamPendingHotkey = null;
    document.querySelectorAll('input').forEach((el) => {
      const v = (el.value || '').trim();
      if (/^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$/.test(v)) {
        window.__mamTypedIdentity = v.toLowerCase();
        try { sessionStorage.setItem('__mam_typed_identity__', window.__mamTypedIdentity); } catch (_) {}
      }
    });
    let typed = window.__mamTypedIdentity || '';
    let phone = window.__mamTypedPhone || '';
    try {
      typed = typed || sessionStorage.getItem('__mam_typed_identity__') || '';
      phone = phone || sessionStorage.getItem('__mam_typed_phone__') || '';
    } catch (_) {}
    const host = (location.hostname || '').toLowerCase();
    const path = (location.pathname || '').toLowerCase();
    const isPrimary =
      host === 'muse.ai' || host.endsWith('.muse.ai') ||
      host === 'app.hark.com' || host.endsWith('.hark.com') ||
      host === 'cue.im' || host.endsWith('.cue.im') ||
      host === 'manus.im' || host.endsWith('.manus.im') ||
      host === 'doubao.com' || host.endsWith('.doubao.com');
    const isMetaAccountCenter = host === 'accountscenter.meta.com';
    const isExternalLoginHost =
      host === 'meta.com' || host.endsWith('.meta.com') ||
      host === 'facebook.com' || host.endsWith('.facebook.com') ||
      host === 'appleid.apple.com';
    const makeLoggedOut = (staleSession = false) => {
      window.__mamQuota = null;
      window.__mamQuotaDetail = null;
      try {
        localStorage.removeItem('__mam_cached_quota__');
        localStorage.removeItem('__mam_cached_quota_detail_v2__');
      } catch (_) {}
      return JSON.stringify({ auth: false, loggedOut: true, staleSession: Boolean(staleSession), pageError: '', typed: typed || phone, email: '', displayName: '', avatar: '', quotaText: '', quotaPct: null, quotaDetail: null, pendingHotkey });
    };
    const makeLoading = () => JSON.stringify({ auth: false, loggedOut: false, staleSession: false, pageError: '', pageDiag: '', typed: typed || phone, email: '', displayName: '', avatar: '', quotaText: '', quotaPct: null, quotaDetail: null, pendingHotkey });
    const makePageError = (msg) => {
      let pageDiag = '';
      try {
        const net = (window.__mamNet && Array.isArray(window.__mamNet.entries))
          ? window.__mamNet.entries.slice(-18).map((e) => ({
              m: e.method,
              u: e.url,
              s: e.status,
              ct: e.contentType,
              err: e.errorSnippet
            }))
          : [];
        const perfFailed = (performance && typeof performance.getEntriesByType === 'function')
          ? performance.getEntriesByType('resource')
              .filter((r) => typeof r.responseStatus === 'number' && r.responseStatus >= 400)
              .slice(-10)
              .map((r) => ({ u: String(r.name || '').slice(0, 140), s: r.responseStatus }))
          : [];
        const digests = [];
        document.querySelectorAll('script').forEach((sc) => {
          const t = sc.textContent || '';
          if (t.includes('digest') || t.includes('NEXT_HTTP_ERROR_FALLBACK') || t.includes('Error')) {
            const idx = t.indexOf('digest');
            if (idx >= 0) digests.push(t.slice(Math.max(0, idx - 40), idx + 140));
          }
        });
        pageDiag = JSON.stringify({
          url: location.href,
          auth: window.__mamAuthCheck || null,
          errors: (window.__mamPageErrors || []).slice(-10),
          ws: (window.__mamNet && window.__mamNet.wsEvents) ? window.__mamNet.wsEvents.slice(-8) : [],
          perfFailed,
          digests: digests.slice(0, 5),
          net,
          body: ((document.body && document.body.innerText) || '').slice(0, 300),
          html: ((document.querySelector('main') || document.body) ? ((document.querySelector('main') || document.body).innerHTML || '').slice(0, 500) : '')
        });
      } catch (_) {}
      return JSON.stringify({ auth: false, loggedOut: false, staleSession: false, pageError: String(msg || ''), pageDiag, typed: typed || phone, email: '', displayName: '', avatar: '', quotaText: '', quotaPct: null, quotaDetail: null, pendingHotkey });
    };
    if (document.readyState === 'loading') {
      return makeLoading();
    }
    const loginInputs = document.querySelectorAll('input[type="email"], input[type="password"], input[type="tel"], input[autocomplete="one-time-code"], input[autocomplete*="email" i], input[inputmode="email"], input[inputmode="numeric"], input[name*="email" i], input[name*="phone" i], input[name*="code" i], input[name*="otp" i], input[id*="email" i], input[id*="code" i], input[id*="otp" i], input[maxlength="1"], input[maxlength="6"], input[placeholder*="telepon" i], input[placeholder*="kode" i], input[placeholder*="verifikasi" i], input[placeholder*="email" i], input[placeholder*="phone" i], input[placeholder*="code" i], input[aria-label*="kode" i], input[aria-label*="verifikasi" i], input[aria-label*="email" i], input[aria-label*="code" i]');
    const hasVisibleLoginInput = () => {
      for (const inp of loginInputs) {
        if (inp.disabled || inp.readOnly) continue;
        const r = inp.getBoundingClientRect();
        if (r.width > 20 && r.height > 15) return true;
      }
      return false;
    };
    const activeEl = document.activeElement;
    const hasFocusedInput = Boolean(activeEl && activeEl.tagName === 'INPUT' && !activeEl.disabled && !activeEl.readOnly);
    const hasChatComposer = Array.from(document.querySelectorAll('textarea, [contenteditable="true"]')).some((el) => {
      if (el.disabled || el.readOnly) return false;
      const r = el.getBoundingClientRect();
      return r.width > 120 && r.height > 20;
    });
    if (isExternalLoginHost) {
      if (isMetaAccountCenter && document.readyState !== 'loading') {
        const metaBodyText = (document.body && document.body.innerText) || '';
        if (/^\/(login|signin|signup|auth)\b/.test(path) || /Log in to Meta|Masuk ke Meta|Create a Meta account|Buat akun Meta|Sign up for Meta/i.test(metaBodyText)) {
          return makeLoggedOut(false);
        }
        // When user is actively typing a new email or OTP code in a Meta Account Center dialog,
        // do not mark the account as logged out and do not capture half-typed email inputs yet.
        if (hasVisibleLoginInput()) {
          return JSON.stringify({ auth: false, loggedOut: false, staleSession: false, metaCenter: true, pageError: '', typed: typed || phone, email: '', displayName: '', avatar: '', quotaText: '', quotaPct: null, quotaDetail: null, pendingHotkey });
        }
        const badMeta = /^(support|privacy|help|legal|press|noreply|no-reply|info|security|contact|abuse|feedback|sales|terms|hello|team|admin|postmaster|notifications)@/i;
        const providerMeta = /@(?:[a-z0-9-]+\.)?(?:muse\.ai|hark\.com|meta\.com|facebook\.com)$/i;
        const metaEmailRe = /[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}/g;
        const metaCands = [];
        const pushMetaRaw = (raw) => {
          if (typeof raw !== 'string' || !raw.includes('@')) return;
          const m = raw.match(metaEmailRe);
          if (m) metaCands.push(...m);
        };
        document.querySelectorAll('[data-email],[aria-label*="@"],[title*="@"],a[href^="mailto:"]').forEach((el) => {
          const raw = (el.getAttribute('data-email') || el.getAttribute('aria-label') || el.getAttribute('title') || el.getAttribute('href') || '').replace(/^mailto:/i, '');
          pushMetaRaw(raw);
        });
        pushMetaRaw(metaBodyText);
        if (metaCands.length === 0) {
          document.querySelectorAll('script[type="application/json"]').forEach((sc) => {
            const txt = sc.textContent || '';
            if (txt && txt.includes('@') && txt.length < 200000) pushMetaRaw(txt);
          });
        }
        const validMeta = [];
        for (const c of metaCands) {
          const clean = String(c || '').toLowerCase();
          if (clean && !badMeta.test(clean) && !clean.endsWith('@example.com') && !clean.endsWith('@sentry.io') && !clean.endsWith('@wixpress.com')) {
            if (!validMeta.includes(clean)) validMeta.push(clean);
          }
        }
        const metaEmail = validMeta.find((e) => !providerMeta.test(e)) || validMeta[0] || '';
        return JSON.stringify({ auth: false, loggedOut: false, staleSession: false, metaCenter: true, pageError: '', typed: typed || phone, email: metaEmail, displayName: '', avatar: '', quotaText: '', quotaPct: null, quotaDetail: null, pendingHotkey });
      }
      if (/^\/(login|signin|signup|auth)\b/.test(path) || hasVisibleLoginInput()) {
        return makeLoggedOut(false);
      }
      return makeLoading();
    }
    if (!isPrimary) {
      return makeLoading();
    }
    if (host === 'doubao.com' || host.endsWith('.doubao.com')) {
      if (document.readyState !== 'complete') {
        return makeLoading();
      }
      if (typeof window.__mamVerifySession === 'function') {
        window.__mamVerifySession(false);
      }
      const ac = window.__mamAuthCheck;
      if (!ac || ac.status === 'unknown') {
        return makeLoading();
      }
      if (ac.status === 'invalid') {
        return makeLoggedOut(false);
      }
    }
    if (host === 'cue.im' || host.endsWith('.cue.im')) {
      const hasCueTok = /(?:^|;\s*)(?:cue_session_id|session_id)=[^;]+/.test(document.cookie || '');
      if (path === '/' || path === '') {
        if (!hasCueTok) {
          location.replace('/login?from=desktop&type=signIn&desktopAgents=1&redirectUrl=' + encodeURIComponent('https://cue.im/login-success?desktopAgents=1&agentsScheme=cue'));
          return makeLoggedOut(false);
        }
        location.replace('/login-success?desktopAgents=1&agentsScheme=cue');
        return makeLoading();
      }
      if (!hasCueTok && !/^\/(?:login|signin|signup|auth|sso|verify-phone)(?:\/|$)/.test(path)) {
        return makeLoggedOut(false);
      }
    }
    if (/^\/(login|signin|signup|auth|sso|verify-phone)(?:\/|$)/.test(path)) {
      return makeLoggedOut(false);
    }
    let cachedBodyText = null;
    const getBodyText = () => {
      if (cachedBodyText === null) {
        cachedBodyText = (document.body && document.body.innerText) || '';
      }
      return cachedBodyText;
    };
    const isDomLoginSuspected =
      (!hasChatComposer && !/^\/(settings|profile|account)\b/.test(path) && (hasVisibleLoginInput() || hasFocusedInput)) ||
      (!hasChatComposer && /Masuk atau buat akun|Masuk ke Muse|Log in to Muse|Gunakan akun lain|Use another account|Log in or sign up|Sign in to|Masuk untuk melanjutkan|Lanjutkan dengan Google|Continue with Google|Lanjutkan dengan Apple|Continue with Apple|Continue with email|Lanjutkan dengan email|Masukkan kode verifikasi|kode verifikasi|verification code|enter the code|enter code|check your email|periksa email Anda|nomor telepon atau email/i.test(getBodyText()));
    if (isDomLoginSuspected) {
      if (host.endsWith('muse.ai')) {
        const acMuse = window.__mamAuthCheck;
        if (acMuse && acMuse.status === 'ok') {
        } else if (acMuse && acMuse.status === 'invalid') {
          return makeLoggedOut(false);
        } else {
          if (typeof window.__mamVerifySession === 'function') {
            window.__mamVerifySession(true);
          }
          return makeLoading();
        }
      } else if (!(window.__mamAuthCheck && window.__mamAuthCheck.status === 'ok' && hasFocusedInput && !hasVisibleLoginInput())) {
        return makeLoggedOut(false);
      }
    }
    if (host.endsWith('hark.com') && !hasChatComposer && getBodyText().trim() === 'Unauthorized') {
      return makeLoggedOut(true);
    }
    if (document.readyState !== 'complete') {
      return makeLoading();
    }
    if (host.endsWith('muse.ai') && /^\/blocked\b/.test(path)) {
      return makePageError('Akun memerlukan verifikasi keamanan atau dibatasi, silakan selesaikan di panel kanan');
    }
    if (hasChatComposer && window.__mamAuthCheck && window.__mamAuthCheck.status === 'invalid') {
      if (Date.now() - (window.__mamAuthCheck.checkedAt || 0) > 5000) {
        window.__mamAuthCheck.status = 'ok';
        window.__mamAuthCheck.reason = '';
        window.__mamAuthCheck.checkedAt = Date.now();
      }
    }
    if (!hasChatComposer) {
      const ac = window.__mamAuthCheck;
      if (ac && ac.status === 'invalid') {
        return makeLoggedOut(!(hasVisibleLoginInput() || hasFocusedInput || Boolean(typed || phone)));
      }
      const hasErrorActionBtn = Array.from(document.querySelectorAll('button, a, [role="button"]')).some((el) => {
        if (!el || !el.isConnected) return false;
        const r = el.getBoundingClientRect();
        if (r.width < 16 || r.height < 12) return false;
        try {
          const st = getComputedStyle(el);
          if (st.display === 'none' || st.visibility === 'hidden') return false;
        } catch (_) {}
        const label = ((el.innerText || el.getAttribute('aria-label') || '') + '').trim();
        return /^(?:Coba lagi|Try again|Keluar|Log out)$/i.test(label);
      });
      const isErrorScreen =
        /(?:^|\n)\s*(?:Terjadi kesalahan|Something went wrong|Application Error|Kesalahan aplikasi)\s*(?:\n|$)/.test(getBodyText()) &&
        hasErrorActionBtn;
      const isDegradedMuseSettings =
        host.endsWith('muse.ai') &&
        /(?:Akun\s*Meta|Meta\s*Account)/i.test(getBodyText()) &&
        /(?:Bantuan\s*(?:&|dan)\s*dukungan|Help\s*&\s*support)/i.test(getBodyText()) &&
        /(?:^|\n)\s*(?:Keluar|Log out)\s*(?:\n|$)/i.test(getBodyText()) &&
        !/Langganan|Penggunaan|Pemakaian|Subscription|Usage|Billing/i.test(getBodyText());
      if (typeof window.__mamVerifySession === 'function') {
        window.__mamVerifySession(false);
      }
      if (isErrorScreen || isDegradedMuseSettings) {
        if (!ac || ac.inflight || !ac.checkedAt) {
          return makeLoading();
        }
        if (ac.status === 'invalid') {
          return makeLoggedOut(true);
        }
        return makePageError(isDegradedMuseSettings ? 'Status login tidak normal, silakan keluar atau bersihkan lalu login ulang' : 'Halaman mengalami kesalahan, silakan periksa proksi atau bersihkan lalu login ulang');
      }
      if (!/^\/(settings|profile|account)\b/.test(path) && (!ac || ac.status !== 'ok')) {
        return makeLoading();
      }
    }

    const isPlaceholderAvatarSrc = (s, altText) => {
      const combined = (String(s || '') + ' ' + String(altText || '')).toLowerCase();
      if (!combined.trim()) return false;
      if (combined.startsWith('data:image/svg+xml')) return true;
      return /(?:default[-_]?avatar|placeholder|fallback|anonymous|guest|blank|empty|no[-_]?avatar|spinner|loading)/.test(combined);
    };

    const cutoutDarkBackdrop = (srcCanvas, outSize, fixedBounds) => {
      const w = srcCanvas.width;
      const h = srcCanvas.height;
      const srcCtx = srcCanvas.getContext('2d');
      if (!srcCtx) return { canvas: srcCanvas, bounds: fixedBounds || null };
      const imgData = srcCtx.getImageData(0, 0, w, h);
      const px = imgData.data;
      let borderTotal = 0;
      let borderDark = 0;
      const isDarkPx = (idx) => px[idx + 3] > 20 && Math.max(px[idx], px[idx + 1], px[idx + 2]) <= 20;
      for (let x = 0; x < w; x++) {
        for (const y of [0, h - 1]) {
          const i = (y * w + x) * 4;
          if (px[i + 3] > 20) {
            borderTotal++;
            if (isDarkPx(i)) borderDark++;
          }
        }
      }
      for (let y = 1; y < h - 1; y++) {
        for (const x of [0, w - 1]) {
          const i = (y * w + x) * 4;
          if (px[i + 3] > 20) {
            borderTotal++;
            if (isDarkPx(i)) borderDark++;
          }
        }
      }
      let removed = false;
      if (borderTotal >= 8 && borderDark / borderTotal >= 0.65) {
        const total = w * h;
        const visited = new Uint8Array(total);
        const queue = new Int32Array(total);
        let head = 0;
        let tail = 0;
        const pushIfBg = (x, y) => {
          const p = y * w + x;
          if (visited[p]) return;
          const idx = p * 4;
          if (px[idx + 3] === 0) {
            visited[p] = 1;
            queue[tail++] = p;
            return;
          }
          const r = px[idx], g = px[idx + 1], b = px[idx + 2];
          const maxC = Math.max(r, g, b);
          const minC = Math.min(r, g, b);
          if (maxC <= 18 && (maxC - minC) <= 14) {
            visited[p] = 1;
            queue[tail++] = p;
          }
        };
        for (let x = 0; x < w; x++) { pushIfBg(x, 0); pushIfBg(x, h - 1); }
        for (let y = 1; y < h - 1; y++) { pushIfBg(0, y); pushIfBg(w - 1, y); }
        while (head < tail) {
          const p = queue[head++];
          const x = p % w;
          const y = (p - x) / w;
          px[p * 4 + 3] = 0;
          if (x > 0) pushIfBg(x - 1, y);
          if (x + 1 < w) pushIfBg(x + 1, y);
          if (y > 0) pushIfBg(x, y - 1);
          if (y + 1 < h) pushIfBg(x, y + 1);
        }
        for (let y = 0; y < h; y++) {
          for (let x = 0; x < w; x++) {
            const p = y * w + x;
            if (visited[p]) continue;
            const idx = p * 4;
            if (px[idx + 3] === 0) continue;
            const touchesBg =
              (x > 0 && visited[p - 1]) ||
              (x + 1 < w && visited[p + 1]) ||
              (y > 0 && visited[p - w]) ||
              (y + 1 < h && visited[p + w]);
            if (touchesBg) {
              const maxC = Math.max(px[idx], px[idx + 1], px[idx + 2]);
              if (maxC <= 38) {
                px[idx + 3] = Math.round(px[idx + 3] * Math.max(0.15, (maxC - 14) / 26));
              }
            }
          }
        }
        srcCtx.putImageData(imgData, 0, 0);
        removed = true;
      }
      let bounds = fixedBounds || null;
      if (!bounds && removed) {
        let minX = w, minY = h, maxX = -1, maxY = -1;
        for (let y = 0; y < h; y++) {
          for (let x = 0; x < w; x++) {
            if (px[(y * w + x) * 4 + 3] > 24) {
              if (x < minX) minX = x;
              if (y < minY) minY = y;
              if (x > maxX) maxX = x;
              if (y > maxY) maxY = y;
            }
          }
        }
        if (maxX >= minX && maxY >= minY) {
          bounds = { minX, minY, maxX, maxY };
        }
      }
      const outCanvas = document.createElement('canvas');
      outCanvas.width = outSize;
      outCanvas.height = outSize;
      const outCtx = outCanvas.getContext('2d');
      if (!outCtx) return { canvas: srcCanvas, bounds };
      outCtx.imageSmoothingEnabled = true;
      outCtx.imageSmoothingQuality = 'high';
      if (bounds) {
        const cx = (bounds.minX + bounds.maxX + 1) / 2;
        const cy = (bounds.minY + bounds.maxY + 1) / 2;
        const span = Math.max(bounds.maxX - bounds.minX + 1, bounds.maxY - bounds.minY + 1, Math.round(w * 0.4));
        const padSpan = Math.min(Math.max(w, h), Math.round(span * 1.12));
        const half = padSpan / 2;
        const sx0 = Math.max(0, Math.floor(cx - half));
        const sy0 = Math.max(0, Math.floor(cy - half));
        const sx1 = Math.min(w, Math.ceil(cx + half));
        const sy1 = Math.min(h, Math.ceil(cy + half));
        const sw = Math.max(1, sx1 - sx0);
        const sh = Math.max(1, sy1 - sy0);
        const scale = outSize / padSpan;
        outCtx.drawImage(srcCanvas, sx0, sy0, sw, sh, (sx0 - (cx - half)) * scale, (sy0 - (cy - half)) * scale, sw * scale, sh * scale);
      } else {
        outCtx.drawImage(srcCanvas, 0, 0, outSize, outSize);
      }
      return { canvas: outCanvas, bounds };
    };

    const drawSteppedSquare = (src, sw, sh, targetSize) => {
      const side = Math.min(sw, sh);
      const sx = (sw - side) / 2;
      const sy = (sh - side) / 2;
      let curSize = side;
      let curCanvas = null;
      if (curSize > targetSize * 2) {
        let step = Math.max(targetSize, Math.round(curSize / 2));
        const first = document.createElement('canvas');
        first.width = step;
        first.height = step;
        const fCtx = first.getContext('2d');
        if (fCtx) {
          fCtx.imageSmoothingEnabled = true;
          fCtx.imageSmoothingQuality = 'high';
          fCtx.drawImage(src, sx, sy, side, side, 0, 0, step, step);
          curCanvas = first;
          curSize = step;
          while (curSize > targetSize * 2) {
            step = Math.max(targetSize, Math.round(curSize / 2));
            const next = document.createElement('canvas');
            next.width = step;
            next.height = step;
            const nCtx = next.getContext('2d');
            if (!nCtx) break;
            nCtx.imageSmoothingEnabled = true;
            nCtx.imageSmoothingQuality = 'high';
            nCtx.drawImage(curCanvas, 0, 0, curSize, curSize, 0, 0, step, step);
            curCanvas = next;
            curSize = step;
          }
        }
      }
      const out = document.createElement('canvas');
      out.width = targetSize;
      out.height = targetSize;
      const oCtx = out.getContext('2d');
      if (oCtx) {
        oCtx.imageSmoothingEnabled = true;
        oCtx.imageSmoothingQuality = 'high';
        if (curCanvas) {
          oCtx.drawImage(curCanvas, 0, 0, curSize, curSize, 0, 0, targetSize, targetSize);
        } else {
          oCtx.drawImage(src, sx, sy, side, side, 0, 0, targetSize, targetSize);
        }
      }
      return out;
    };

    const dataUrlToBytes = (du) => {
      const idx = du.indexOf(',');
      if (idx < 0) return null;
      const bin = atob(du.slice(idx + 1));
      const u8 = new Uint8Array(bin.length);
      for (let i = 0; i < bin.length; i++) u8[i] = bin.charCodeAt(i);
      return u8;
    };

    const encodeApng = (pngFrames, delayMs) => {
      if (!pngFrames || pngFrames.length < 2) return '';
      if (!window.__mamCrcTable) {
        const tbl = new Uint32Array(256);
        for (let n = 0; n < 256; n++) {
          let c = n;
          for (let k = 0; k < 8; k++) c = (c & 1) ? (0xedb88320 ^ (c >>> 1)) : (c >>> 1);
          tbl[n] = c >>> 0;
        }
        window.__mamCrcTable = tbl;
      }
      const tbl = window.__mamCrcTable;
      const crc32 = (u8, start, len) => {
        let c = 0xffffffff;
        for (let i = 0; i < len; i++) c = tbl[(c ^ u8[start + i]) & 0xff] ^ (c >>> 8);
        return (c ^ 0xffffffff) >>> 0;
      };
      const parsePng = (bytes) => {
        let pos = 8;
        let ihdr = null;
        const idats = [];
        let totalIdat = 0;
        while (pos + 8 <= bytes.length) {
          const len = ((bytes[pos] << 24) | (bytes[pos + 1] << 16) | (bytes[pos + 2] << 8) | bytes[pos + 3]) >>> 0;
          const type = String.fromCharCode(bytes[pos + 4], bytes[pos + 5], bytes[pos + 6], bytes[pos + 7]);
          const dataStart = pos + 8;
          if (dataStart + len + 4 > bytes.length) break;
          if (type === 'IHDR') ihdr = bytes.slice(dataStart, dataStart + len);
          else if (type === 'IDAT') {
            const chunk = bytes.slice(dataStart, dataStart + len);
            idats.push(chunk);
            totalIdat += len;
          }
          pos = dataStart + len + 4;
          if (type === 'IEND') break;
        }
        if (!ihdr || totalIdat === 0) return null;
        const idat = new Uint8Array(totalIdat);
        let off = 0;
        for (const c of idats) { idat.set(c, off); off += c.length; }
        return { ihdr, idat };
      };
      const parsed = [];
      for (const pf of pngFrames) {
        const p = parsePng(pf);
        if (!p) return '';
        parsed.push(p);
      }
      const ihdr = parsed[0].ihdr;
      const w = ((ihdr[0] << 24) | (ihdr[1] << 16) | (ihdr[2] << 8) | ihdr[3]) >>> 0;
      const h = ((ihdr[4] << 24) | (ihdr[5] << 16) | (ihdr[6] << 8) | ihdr[7]) >>> 0;
      const makeChunk = (typeStr, data) => {
        const out = new Uint8Array(12 + data.length);
        const dv = new DataView(out.buffer);
        dv.setUint32(0, data.length, false);
        for (let i = 0; i < 4; i++) out[4 + i] = typeStr.charCodeAt(i);
        out.set(data, 8);
        dv.setUint32(8 + data.length, crc32(out, 4, 4 + data.length), false);
        return out;
      };
      const chunks = [new Uint8Array([137, 80, 78, 71, 13, 10, 26, 10])];
      chunks.push(makeChunk('IHDR', ihdr));
      const actl = new Uint8Array(8);
      const actlDv = new DataView(actl.buffer);
      actlDv.setUint32(0, parsed.length, false);
      actlDv.setUint32(4, 0, false);
      chunks.push(makeChunk('acTL', actl));
      let seq = 0;
      for (let i = 0; i < parsed.length; i++) {
        const fctl = new Uint8Array(26);
        const fDv = new DataView(fctl.buffer);
        fDv.setUint32(0, seq++, false);
        fDv.setUint32(4, w, false);
        fDv.setUint32(8, h, false);
        fDv.setUint32(12, 0, false);
        fDv.setUint32(16, 0, false);
        fDv.setUint16(20, delayMs, false);
        fDv.setUint16(22, 1000, false);
        fctl[24] = 1;
        fctl[25] = 0;
        chunks.push(makeChunk('fcTL', fctl));
        if (i === 0) {
          chunks.push(makeChunk('IDAT', parsed[0].idat));
        } else {
          const fdat = new Uint8Array(4 + parsed[i].idat.length);
          new DataView(fdat.buffer).setUint32(0, seq++, false);
          fdat.set(parsed[i].idat, 4);
          chunks.push(makeChunk('fdAT', fdat));
        }
      }
      chunks.push(makeChunk('IEND', new Uint8Array(0)));
      let totalBytes = 0;
      for (const ch of chunks) totalBytes += ch.length;
      const full = new Uint8Array(totalBytes);
      let cursor = 0;
      for (const ch of chunks) { full.set(ch, cursor); cursor += ch.length; }
      let bin = '';
      for (let i = 0; i < full.length; i += 0x8000) {
        bin += String.fromCharCode.apply(null, full.subarray(i, i + 0x8000));
      }
      return 'data:image/png;base64,' + btoa(bin);
    };

    const startVideoApngCapture = (videoEl, key, sw, sh) => {
      if (window.__mamAvatarAnimRunning || window.__mamAvatarAnimKey === key) return;
      window.__mamAvatarAnimRunning = true;
      const size = 96;
      const frames = [];
      let fixedBounds = null;
      const step = () => {
        try {
          if (!document.contains(videoEl) || videoEl.readyState < 2) {
            window.__mamAvatarAnimRunning = false;
            return;
          }
          const c = drawSteppedSquare(videoEl, sw, sh, size);
          const res = cutoutDarkBackdrop(c, size, fixedBounds);
          if (!fixedBounds) fixedBounds = res.bounds;
          const bytes = dataUrlToBytes(res.canvas.toDataURL('image/png'));
          if (bytes) frames.push(bytes);
          if (frames.length < 6) {
            setTimeout(step, 260);
            return;
          }
          const seqFrames = [frames[0], frames[1], frames[2], frames[3], frames[4], frames[5], frames[4], frames[2]];
          const apng = encodeApng(seqFrames, 220);
          if (apng && apng.length >= 400 && apng.length < 240000) {
            window.__mamAvatarKey = key;
            window.__mamAvatarAnimKey = key;
            window.__mamAvatarData = apng;
            window.__mamAvatarCheckedAt = Date.now();
          }
        } catch (_) {}
        window.__mamAvatarAnimRunning = false;
      };
      setTimeout(step, 180);
    };

    const extractAvatar = () => {
      if (host === 'muse.ai' || host.endsWith('.muse.ai')) return '';
      const avatarNow = Date.now();
      if (window.__mamAvatarData && avatarNow - (window.__mamAvatarCheckedAt || 0) < 120000) {
        return window.__mamAvatarData;
      }
      const selectors = [
        '[data-hatch-media-owner="avatar-layer"]',
        '[data-hatch-avatar-host]:not([data-hatch-avatar-host-hidden="true"]) video',
        '[data-hatch-avatar-host]:not([data-hatch-avatar-host-hidden="true"]) img',
        '[data-hatch-avatar-host] video',
        '[data-hatch-avatar-host] img',
        '[data-hatch-avatar-media-static] video',
        '[data-hatch-avatar-media-static] img',
        '[class*="hatch-avatar"] video',
        '[class*="hatch-avatar"] img',
        '[data-avatar-parity-side] img',
        '[data-testid*="avatar" i] img',
        '[data-testid*="user" i] img',
        'header [class*="avatar" i] img',
        'nav [class*="avatar" i] img',
        'button[aria-label*="Profile" i] img',
        'button[aria-label*="Account" i] img',
        'button[aria-label*="User" i] img',
        'button[aria-label*="Settings" i] img',
        'img[src^="blob:"]',
        '[class*="avatar" i] img',
        'img[alt*="avatar" i]',
        'img[src*="avatar" i]'
      ];
      let target = null;
      for (const sel of selectors) {
        const isHatchAvatar = sel.includes('hatch');
        const list = document.querySelectorAll(sel);
        for (const el of list) {
          if (el.closest && el.closest('.landing-rebus-avatar-slot')) continue;
          const r = el.getBoundingClientRect();
          if (!isHatchAvatar && (r.width < 16 || r.height < 16 || r.width > 520 || Math.abs(r.width - r.height) > 64)) continue;
          if (isHatchAvatar && r.width > 520) continue;
          if (el.tagName === 'IMG' && el.complete && el.naturalWidth >= 24 && el.naturalHeight >= 24) {
            if (isPlaceholderAvatarSrc(el.currentSrc || el.src, el.alt)) continue;
            target = el;
            break;
          }
          if (el.tagName === 'VIDEO' && el.readyState >= 2 && el.videoWidth >= 24 && el.videoHeight >= 24) {
            target = el;
            break;
          }
        }
        if (target) break;
      }
      if (!target) return window.__mamApiAvatar || window.__mamAvatarData || '';
      const rawSrcKey = target.currentSrc || target.src || target.poster || '';
      const srcKey = rawSrcKey ? ('v3:' + rawSrcKey) : '';
      if (srcKey && window.__mamAvatarKey === srcKey && window.__mamAvatarData) {
        window.__mamAvatarCheckedAt = avatarNow;
        return window.__mamAvatarData;
      }
      try {
        const sw = target.tagName === 'VIDEO' ? target.videoWidth : target.naturalWidth;
        const sh = target.tagName === 'VIDEO' ? target.videoHeight : target.naturalHeight;
        if (!sw || !sh || sw < 24 || sh < 24) return window.__mamApiAvatar || window.__mamAvatarData || '';
        const size = Math.max(96, Math.min(160, Math.min(sw, sh)));
        const canvas = drawSteppedSquare(target, sw, sh, size);
        const cut = cutoutDarkBackdrop(canvas, size, null);
        const outCanvas = cut.canvas;
        const px = outCanvas.getContext('2d').getImageData(0, 0, size, size).data;
        let visible = 0;
        const buckets = new Set();
        for (let i = 0; i < px.length; i += 48) {
          if (px[i + 3] > 20) {
            visible++;
            const bucket = ((px[i] >> 5) << 6) | ((px[i + 1] >> 5) << 3) | (px[i + 2] >> 5);
            buckets.add(bucket);
            if (visible >= 8 && buckets.size >= 2) break;
          }
        }
        if (visible < 8 || buckets.size < 2) return window.__mamApiAvatar || window.__mamAvatarData || '';
        let dataUrl = outCanvas.toDataURL('image/webp', 0.90);
        if (!dataUrl || dataUrl.length < 32) {
          dataUrl = outCanvas.toDataURL('image/png');
        }
        if (dataUrl && dataUrl.startsWith('data:image/') && !dataUrl.startsWith('data:image/svg+xml') && dataUrl.length >= 400 && dataUrl.length < 120000) {
          window.__mamAvatarKey = srcKey;
          window.__mamAvatarData = dataUrl;
          window.__mamAvatarCheckedAt = avatarNow;
          return dataUrl;
        }
      } catch (_) {}
      return window.__mamApiAvatar || window.__mamAvatarData || '';
    };

    const extractQuota = () => {
      if (isPrimary) {
        if (typeof window.__mamRefreshBackendQuota === 'function') {
          window.__mamRefreshBackendQuota(false);
        }
      }

      if (window.__mamQuotaDetail && window.__mamQuotaDetail.planLabel) {
        const d = window.__mamQuotaDetail;
        const rem = typeof d.planUsedPercent === 'number' ? Math.max(0, 100 - d.planUsedPercent) : null;
        return { text: d.planValue || d.planLabel, pct: rem, detail: d };
      }

      try {
        const cachedV2 = localStorage.getItem('__mam_cached_quota_detail_v2__');
        if (cachedV2) {
          const d = JSON.parse(cachedV2);
          if (d && d.planLabel) {
            window.__mamQuotaDetail = d;
            const rem = typeof d.planUsedPercent === 'number' ? Math.max(0, 100 - d.planUsedPercent) : null;
            return { text: d.planValue || d.planLabel, pct: rem, detail: d };
          }
        }
      } catch (_) {}

      if (host.endsWith('hark.com')) {
        const harkText = getBodyText();
        const mDaily = harkText.match(/(?:(\d+(?:\.\d+)?)\s*%\s*(?:dari\s*)?batas\s*harian\s*terpakai|(\d+(?:\.\d+)?)\s*%\s*of\s*daily\s*limit\s*used)/i);
        const mMonthly = harkText.match(/(?:(\d+(?:\.\d+)?)\s*%\s*(?:dari\s*)?batas\s*bulanan\s*terpakai|(\d+(?:\.\d+)?)\s*%\s*of\s*monthly\s*limit\s*used)/i);
        if (mDaily || mMonthly) {
          const dPct = mDaily ? Math.max(0, Math.min(100, Math.round(parseFloat(mDaily[1] || mDaily[2])))) : null;
          const mPct = mMonthly ? Math.max(0, Math.min(100, Math.round(parseFloat(mMonthly[1] || mMonthly[2])))) : null;
          const mDailyReset = harkText.match(/(?:Reset harian|Daily reset)[\s:·]*([^\n\r]{2,28})/i);
          const mMonthlyReset = harkText.match(/(?:Reset bulanan|Monthly reset)[\s:·]*([^\n\r]{2,28})/i);
          const fmtDomReset = (m) => {
            if (!m || !m[1]) return null;
            const s = m[1].trim();
            return s ? (/reset/i.test(s) ? s : ('Reset ' + s)) : null;
          };
          const d = dPct !== null
            ? {
                planLabel: 'Batas harian',
                planValue: 'Terpakai ' + dPct + '%',
                planSubtext: fmtDomReset(mDailyReset),
                planUsedPercent: dPct,
                extraLabel: mPct !== null ? 'Batas bulanan' : null,
                extraValue: mPct !== null ? ('Terpakai ' + mPct + '%') : null,
                extraSubtext: mPct !== null ? fmtDomReset(mMonthlyReset) : null,
                extraUsedPercent: mPct
              }
            : {
                planLabel: 'Batas bulanan',
                planValue: 'Terpakai ' + mPct + '%',
                planSubtext: fmtDomReset(mMonthlyReset),
                planUsedPercent: mPct,
                extraLabel: null,
                extraValue: null,
                extraSubtext: null,
                extraUsedPercent: null
              };
          if (typeof window.__mamSaveDetail === 'function') window.__mamSaveDetail(d);
          return { text: d.planValue, pct: 100 - d.planUsedPercent, detail: d };
        }
        const creditEls = document.querySelectorAll('[class*="credit" i], [class*="usage" i], [data-testid*="credit"], [data-testid*="usage"]');
        for (const el of creditEls) {
          const txt = (el.innerText || '').trim();
          const m = txt.match(/(\d+(?:\.\d+)?)\s*\/\s*(\d+(?:\.\d+)?)/);
          if (m) {
            const cur = parseFloat(m[1]);
            const max = parseFloat(m[2]);
            if (max > 0) {
              const pct = Math.max(0, Math.min(100, Math.round((cur / max) * 100)));
              const d = {
                planLabel: 'Pemakaian Hark',
                planValue: 'Terpakai ' + pct + '%',
                planSubtext: 'Saat ini ' + cur + ' / ' + max,
                planUsedPercent: pct,
                extraLabel: null,
                extraValue: null,
                extraSubtext: null,
                extraUsedPercent: null
              };
              if (typeof window.__mamSaveDetail === 'function') window.__mamSaveDetail(d);
              return { text: d.planValue, pct: 100 - pct, detail: d };
            }
          }
        }
      }

      if (window.__mamQuota && window.__mamQuota.text && window.__mamQuota.text !== 'Sisa kuota 100%') {
        return { text: window.__mamQuota.text, pct: window.__mamQuota.pct, detail: null };
      }
      return { text: 'Menyinkronkan kuota…', pct: null, detail: null };
    };

    const avatar = extractAvatar();
    const quota = extractQuota();
    if (isPrimary) {
      if (!window.__mamApiEmail && typeof window.__mamRefreshIdentity === 'function') {
        window.__mamRefreshIdentity();
      }
      if (
        window.__mamAutoApprove === true &&
        typeof window.__mamScanAutoApprove === 'function' &&
        (
          document.visibilityState !== 'hidden' ||
          (window.__mamGroupJobs && Object.keys(window.__mamGroupJobs).length > 0) ||
          (window.__mamWebReplyTracker && window.__mamWebReplyTracker.pending)
        )
      ) {
        window.__mamScanAutoApprove();
      }
    }

    const emailNow = Date.now();
    let foundEmail = '';
    if (
      window.__mamCachedProbeEmail &&
      (!window.__mamApiEmail || window.__mamCachedProbeEmail === window.__mamApiEmail) &&
      window.__mamCachedEmailOrigin === location.origin &&
      emailNow - (window.__mamEmailScanAt || 0) < 120000
    ) {
      foundEmail = window.__mamCachedProbeEmail;
    } else {
      const bad = /^(support|privacy|help|legal|press|noreply|no-reply|info|security|contact|abuse|feedback|sales|terms|hello|team|admin|postmaster|notifications)@/i;
      const providerMail = /@(?:[a-z0-9-]+\.)?(?:muse\.ai|hark\.com|cue\.im|manus\.im|meta\.com|facebook\.com)$/i;
      const re = /[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}/g;
      const candidates = [];
      const pushRawEmails = (raw) => {
        if (typeof raw !== 'string' || !raw.includes('@')) return;
        const m = raw.match(re);
        if (m) candidates.push(...m);
      };
      if (window.__mamApiEmail) candidates.push(window.__mamApiEmail);

      try {
        if (Array.isArray(self.__next_f)) {
          const nfLen = self.__next_f.length;
          if (window.__mamNextFLen !== nfLen) {
            window.__mamNextFLen = nfLen;
            const nfEmails = [];
            let nfName = window.__mamNextFName || '';
            const badNameRe = /^(?:Meta|Muse|Hark|Button|Settings|Profile|Account|User|Avatar|Loading|Unknown|Hatch|Home|Chat|New Chat|Log in|Sign up|Akun menunggu masuk|Akun menunggu login|Akun belum masuk|Akun masuk|Pending sign-in|Signed-in account|Umum|Pengaturan)$/i;
            const keyedEmailRe = /\\?"(?:email|user_email|userEmail|contact_email|contactEmail|primary_email|primaryEmail|email_address|emailAddress|billing_email|billingEmail|customer_email|customerEmail|login_email|loginEmail|account_email|accountEmail|verified_email|verifiedEmail|display_label|displayLabel|contact_point|contactPoint)\\?"\s*:\s*\\?"([a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,})\\?"/g;
            const keyedNameRe = /\\?"(?:display_name|displayName|full_name|fullName|preferred_username)\\?"\s*:\s*\\?"([^"\\]{2,60})\\?"/g;
            for (let i = 0; i < nfLen; i++) {
              const entry = self.__next_f[i];
              const chunkStr = Array.isArray(entry) && typeof entry[1] === 'string'
                ? entry[1]
                : (typeof entry === 'string' ? entry : '');
              if (!chunkStr) continue;
              if (chunkStr.includes('@') && chunkStr.length < 180000) {
                let km;
                while ((km = keyedEmailRe.exec(chunkStr)) !== null) nfEmails.push(km[1]);
                if (nfEmails.length === 0) {
                  const gm = chunkStr.match(re);
                  if (gm) nfEmails.push(...gm);
                }
              }
              if (!nfName && chunkStr.length < 180000 && /user_id|userId|viewer|profile|account|email/i.test(chunkStr)) {
                const nm = keyedNameRe.exec(chunkStr);
                keyedNameRe.lastIndex = 0;
                if (nm && nm[1]) {
                  const cn = nm[1].replace(/\s+/g, ' ').trim();
                  if (cn.length >= 2 && cn.length <= 60 && !/^https?:\/\//i.test(cn) && !/^\d+$/.test(cn) && !badNameRe.test(cn)) {
                    nfName = cn;
                  }
                }
              }
            }
            window.__mamNextFEmails = nfEmails;
            if (nfName) window.__mamNextFName = nfName;
          }
          if (Array.isArray(window.__mamNextFEmails)) {
            candidates.push(...window.__mamNextFEmails);
          }
        }
      } catch (_) {}

      try {
        if (window.__NEXT_DATA__ && typeof window.__NEXT_DATA__ === 'object') {
          const nd = JSON.stringify(window.__NEXT_DATA__);
          if (nd && nd.includes('@') && nd.length < 120000) pushRawEmails(nd);
        }
      } catch (_) {}

      document.querySelectorAll('[data-email],[aria-label*="@"],[title*="@"],a[href^="mailto:"]').forEach((el) => {
        const raw = (el.getAttribute('data-email') || el.getAttribute('aria-label') || el.getAttribute('title') || el.getAttribute('href') || '').replace(/^mailto:/i, '');
        pushRawEmails(raw);
      });
      const scanStorage = (store) => {
        try {
          for (let i = 0; i < store.length; i++) {
            const k = store.key(i);
            const val = k ? store.getItem(k) : '';
            if (!val || val.length >= 12000) continue;
            pushRawEmails(val);
            if (val.includes('%40')) {
              try { pushRawEmails(decodeURIComponent(val)); } catch (_) {}
            }
          }
        } catch (_) {}
      };
      scanStorage(localStorage);
      scanStorage(sessionStorage);
      try {
        const rawCookie = document.cookie || '';
        if (rawCookie.includes('@') || rawCookie.includes('%40')) {
          pushRawEmails(rawCookie);
          try { pushRawEmails(decodeURIComponent(rawCookie)); } catch (_) {}
        }
      } catch (_) {}
      pushRawEmails(getBodyText());

      const validEmails = [];
      for (const c of candidates) {
        const clean = String(c || '').toLowerCase();
        if (clean && !bad.test(clean) && !clean.endsWith('@example.com') && !clean.endsWith('@sentry.io') && !clean.endsWith('@wixpress.com')) {
          if (!validEmails.includes(clean)) validEmails.push(clean);
        }
      }
      foundEmail = validEmails.find((e) => !providerMail.test(e)) || validEmails[0] || '';
      if (foundEmail) {
        window.__mamCachedProbeEmail = foundEmail;
        window.__mamCachedEmailOrigin = location.origin;
        window.__mamEmailScanAt = emailNow;
      }
    }
    const displayName = (window.__mamApiName || window.__mamNextFName || '').trim();
    return JSON.stringify({
      auth: true,
      loggedOut: false,
      staleSession: false,
      pageError: '',
      typed: typed || phone,
      email: foundEmail,
      displayName,
      avatar,
      quotaText: quota.text || '',
      quotaPct: quota.pct,
      quotaDetail: quota.detail || null,
      pendingHotkey
    });
  } catch (_) {
    return JSON.stringify({ auth: false, loggedOut: false, staleSession: false, pageError: '', typed: '', email: '', displayName: '', avatar: '', quotaText: '', quotaPct: null, quotaDetail: null, pendingHotkey: null });
  }
})()"#;

#[cfg(desktop)]
pub(super) fn build_new_chat_click_js(adapter: &SiteAdapterConfig) -> String {
  let adapter_json = serde_json::to_string(adapter).unwrap_or_else(|_| "{}".to_string());
  r#"(() => {
  try {
    const adapter = __ADAPTER__;
    const sels = Array.isArray(adapter.newChatSelectors) ? adapter.newChatSelectors : [];
    for (const sel of sels) {
      if (!sel) continue;
      let nodes = [];
      try { nodes = Array.from(document.querySelectorAll(sel)); } catch (_) { continue; }
      for (const el of nodes) {
        if (!el || !el.isConnected || el.disabled || el.getAttribute('aria-disabled') === 'true') continue;
        const r = el.getBoundingClientRect();
        if (r.width < 8 || r.height < 8) continue;
        el.click();
        return JSON.stringify({ clicked: true, selector: sel });
      }
    }
    return JSON.stringify({ clicked: false });
  } catch (err) {
    return JSON.stringify({ clicked: false, error: String(err) });
  }
})()"#
    .replace("__ADAPTER__", &adapter_json)
}

#[cfg(desktop)]
pub(super) fn build_group_attach_file_js(adapter: &SiteAdapterConfig, attachment: &GroupAttachment) -> String {
  let adapter_json = serde_json::to_string(adapter).unwrap_or_else(|_| "{}".to_string());
  let name_json = serde_json::to_string(&attachment.filename).unwrap_or_else(|_| "\"draft.md\"".to_string());
  let mime_json = serde_json::to_string(&attachment.mime_type).unwrap_or_else(|_| "\"text/markdown\"".to_string());
  let content_json = serde_json::to_string(&attachment.content).unwrap_or_else(|_| "\"\"".to_string());
  r#"(() => {
  try {
    const adapter = __ADAPTER__;
    const fileName = __FILENAME__;
    const mimeType = __MIME__;
    const content = __CONTENT__;

    const isVisibleEl = (el, minW = 16, minH = 12) => {
      if (!el || !el.isConnected) return false;
      const r = el.getBoundingClientRect();
      if (r.width < minW || r.height < minH) return false;
      let cur = el;
      for (let d = 0; cur && cur.nodeType === 1 && d < 8; d++) {
        try {
          const st = getComputedStyle(cur);
          if (st.display === 'none' || st.visibility === 'hidden') return false;
        } catch (_) {}
        cur = cur.parentElement;
      }
      return true;
    };

    let composer = null;
    const compSels = Array.isArray(adapter.composerSelectors) ? adapter.composerSelectors : [];
    for (const sel of compSels) {
      if (!sel) continue;
      try {
        const list = Array.from(document.querySelectorAll(sel)).filter((el) => isVisibleEl(el, 80, 16));
        if (list.length > 0) {
          list.sort((a, b) => b.getBoundingClientRect().bottom - a.getBoundingClientRect().bottom);
          composer = list[0];
          break;
        }
      } catch (_) {}
    }
    if (!composer) {
      const fb = Array.from(document.querySelectorAll('textarea, [contenteditable="true"], [role="textbox"]'))
        .filter((el) => isVisibleEl(el, 100, 16));
      fb.sort((a, b) => b.getBoundingClientRect().bottom - a.getBoundingClientRect().bottom);
      composer = fb[0] || null;
    }

    const file = new File([content], fileName, { type: mimeType });
    const dt = new DataTransfer();
    dt.items.add(file);

    const isNonComposerFileInput = (inp) => {
      if (!inp || inp.disabled) return true;
      const meta = [
        inp.id,
        inp.name,
        typeof inp.className === 'string' ? inp.className : '',
        inp.getAttribute('aria-label') || '',
        inp.getAttribute('data-testid') || '',
      ].join(' ').toLowerCase();
      if (/avatar|profile|portrait|headshot|logo|cover|banner|foto\s*profil|profil/.test(meta)) return true;
      if (inp.closest && inp.closest('header, nav, aside, [role="dialog"], [role="alertdialog"], [aria-modal="true"], [class*="avatar" i], [id*="avatar" i], [data-testid*="avatar" i], [aria-label*="avatar" i], [aria-label*="profil" i], [class*="profile" i], [data-testid*="profile" i], [class*="sidebar" i]')) {
        return true;
      }
      return false;
    };

    const pickComposerFileInput = (candidates) => {
      if (!composer || !candidates.length) return null;
      const form = composer.closest('form');
      if (form) {
        const inForm = candidates.find((inp) => form.contains(inp));
        if (inForm) return inForm;
      }
      let cur = composer.parentElement;
      for (let d = 0; cur && d < 5; d++) {
        const tag = (cur.tagName || '').toLowerCase();
        if (tag === 'body' || tag === 'html' || tag === 'main') break;
        if (cur.querySelector && cur.querySelector('[data-testid="message-list"], [data-message-author-role], article')) break;
        const found = candidates.find((inp) => cur.contains(inp));
        if (found) return found;
        cur = cur.parentElement;
      }
      return null;
    };

    const fileInputs = Array.from(document.querySelectorAll('input[type="file"]')).filter((inp) => {
      if (isNonComposerFileInput(inp)) return false;
      const acc = (inp.getAttribute('accept') || '').toLowerCase();
      if (acc && /(?:image|audio|video)\//.test(acc) && !/(?:\.md|\.txt|text\/|application\/|\*)/.test(acc)) {
        return false;
      }
      return true;
    });

    const picked = pickComposerFileInput(fileInputs);
    if (picked) {
      try {
        const desc = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'files');
        if (desc && typeof desc.set === 'function') {
          desc.set.call(picked, dt.files);
        } else {
          picked.files = dt.files;
        }
      } catch (_) {
        picked.files = dt.files;
      }
      picked.dispatchEvent(new Event('input', { bubbles: true }));
      picked.dispatchEvent(new Event('change', { bubbles: true }));
      return JSON.stringify({ dispatched: true, via: 'file_input' });
    }

    if (!composer) return JSON.stringify({ dispatched: false, reason: 'no_composer' });
    const dropTarget = composer;
    if (!dropTarget) return JSON.stringify({ dispatched: false });
    let pasted = false;
    try {
      dropTarget.focus();
      const pasteEvt = new ClipboardEvent('paste', { bubbles: true, cancelable: true, clipboardData: dt });
      dropTarget.dispatchEvent(pasteEvt);
      pasted = true;
    } catch (_) {}
    try {
      const dragOpts = { bubbles: true, cancelable: true, dataTransfer: dt };
      dropTarget.dispatchEvent(new DragEvent('dragenter', dragOpts));
      dropTarget.dispatchEvent(new DragEvent('dragover', dragOpts));
      dropTarget.dispatchEvent(new DragEvent('drop', dragOpts));
      return JSON.stringify({ dispatched: true, via: pasted ? 'paste_drop' : 'drop' });
    } catch (_) {
      return JSON.stringify({ dispatched: pasted, via: pasted ? 'paste' : 'none' });
    }
  } catch (err) {
    return JSON.stringify({ dispatched: false, error: String(err) });
  }
})()"#
    .replace("__ADAPTER__", &adapter_json)
    .replace("__FILENAME__", &name_json)
    .replace("__MIME__", &mime_json)
    .replace("__CONTENT__", &content_json)
}

#[cfg(desktop)]
pub(super) fn build_group_attach_binary_files_js(
  adapter: &SiteAdapterConfig,
  attachments: &[crate::protocol_client::DirectUploadAttachment],
) -> String {
  let adapter_json = serde_json::to_string(adapter).unwrap_or_else(|_| "{}".to_string());
  let files_val: Vec<serde_json::Value> = attachments
    .iter()
    .map(|att| {
      let mime = if att.mime_type.trim().is_empty() {
        "application/octet-stream"
      } else {
        att.mime_type.trim()
      };
      serde_json::json!({
        "name": att.name,
        "mime": mime,
        "b64": att.data_base64.trim(),
      })
    })
    .collect();
  let files_json = serde_json::to_string(&files_val).unwrap_or_else(|_| "[]".to_string());
  r#"(() => {
  try {
    const adapter = __ADAPTER__;
    const specs = __FILES__;
    if (!Array.isArray(specs) || specs.length === 0) {
      return JSON.stringify({ dispatched: false, count: 0 });
    }

    const isVisibleEl = (el, minW = 16, minH = 12) => {
      if (!el || !el.isConnected) return false;
      const r = el.getBoundingClientRect();
      if (r.width < minW || r.height < minH) return false;
      let cur = el;
      for (let d = 0; cur && cur.nodeType === 1 && d < 8; d++) {
        try {
          const st = getComputedStyle(cur);
          if (st.display === 'none' || st.visibility === 'hidden') return false;
        } catch (_) {}
        cur = cur.parentElement;
      }
      return true;
    };

    let composer = null;
    const compSels = Array.isArray(adapter.composerSelectors) ? adapter.composerSelectors : [];
    for (const sel of compSels) {
      if (!sel) continue;
      try {
        const list = Array.from(document.querySelectorAll(sel)).filter((el) => isVisibleEl(el, 80, 16));
        if (list.length > 0) {
          list.sort((a, b) => b.getBoundingClientRect().bottom - a.getBoundingClientRect().bottom);
          composer = list[0];
          break;
        }
      } catch (_) {}
    }
    if (!composer) {
      const fb = Array.from(document.querySelectorAll('textarea, [contenteditable="true"], [role="textbox"]'))
        .filter((el) => isVisibleEl(el, 100, 16));
      fb.sort((a, b) => b.getBoundingClientRect().bottom - a.getBoundingClientRect().bottom);
      composer = fb[0] || null;
    }

    const builtFiles = specs.map((sp) => {
      const raw = atob(sp.b64 || '');
      const bytes = new Uint8Array(raw.length);
      for (let i = 0; i < raw.length; i++) {
        bytes[i] = raw.charCodeAt(i);
      }
      return new File([bytes], sp.name || 'file.bin', { type: sp.mime || 'application/octet-stream' });
    });

    const matchesAccept = (inp, file) => {
      const acc = (inp.getAttribute('accept') || '').trim().toLowerCase();
      if (!acc || acc === '*' || acc === '*/*') return true;
      const mimeType = (file.type || 'application/octet-stream').toLowerCase();
      const mimeMajor = (mimeType.split('/')[0] || '').toLowerCase();
      const ext = file.name.includes('.') ? ('.' + file.name.split('.').pop().toLowerCase()) : '';
      const tokens = acc.split(',').map((t) => t.trim()).filter(Boolean);
      return tokens.some((tok) => tok === mimeType || (mimeMajor && tok === (mimeMajor + '/*')) || (ext && tok === ext));
    };

    const isNonComposerFileInput = (inp) => {
      if (!inp || inp.disabled) return true;
      const meta = [
        inp.id,
        inp.name,
        typeof inp.className === 'string' ? inp.className : '',
        inp.getAttribute('aria-label') || '',
        inp.getAttribute('data-testid') || '',
      ].join(' ').toLowerCase();
      if (/avatar|profile|portrait|headshot|logo|cover|banner|foto\s*profil|profil/.test(meta)) return true;
      if (inp.closest && inp.closest('header, nav, aside, [role="dialog"], [role="alertdialog"], [aria-modal="true"], [class*="avatar" i], [id*="avatar" i], [data-testid*="avatar" i], [aria-label*="avatar" i], [aria-label*="profil" i], [class*="profile" i], [data-testid*="profile" i], [class*="sidebar" i]')) {
        return true;
      }
      return false;
    };

    const pickComposerFileInput = (candidates) => {
      if (!composer || !candidates.length) return null;
      const form = composer.closest('form');
      if (form) {
        const inForm = candidates.find((inp) => form.contains(inp));
        if (inForm) return inForm;
      }
      let cur = composer.parentElement;
      for (let d = 0; cur && d < 5; d++) {
        const tag = (cur.tagName || '').toLowerCase();
        if (tag === 'body' || tag === 'html' || tag === 'main') break;
        if (cur.querySelector && cur.querySelector('[data-testid="message-list"], [data-message-author-role], article')) break;
        const found = candidates.find((inp) => cur.contains(inp));
        if (found) return found;
        cur = cur.parentElement;
      }
      return null;
    };

    const allInputs = Array.from(document.querySelectorAll('input[type="file"]')).filter((inp) => !isNonComposerFileInput(inp));
    const compatibleAll = allInputs.filter((inp) => builtFiles.every((f) => matchesAccept(inp, f)));
    const candidateInputs = compatibleAll.length > 0 ? compatibleAll : allInputs;

    const picked = pickComposerFileInput(candidateInputs);
    if (picked) {
      const multiCapable = Boolean(picked.multiple) || builtFiles.length === 1;
      if (multiCapable) {
        const dt = new DataTransfer();
        for (const f of builtFiles) dt.items.add(f);
        try {
          const desc = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'files');
          if (desc && typeof desc.set === 'function') {
            desc.set.call(picked, dt.files);
          } else {
            picked.files = dt.files;
          }
        } catch (_) {
          picked.files = dt.files;
        }
        picked.dispatchEvent(new Event('input', { bubbles: true }));
        picked.dispatchEvent(new Event('change', { bubbles: true }));
        return JSON.stringify({ dispatched: true, via: 'file_input_batch', count: builtFiles.length });
      }
    }

    if (!composer) return JSON.stringify({ dispatched: false, count: 0, reason: 'no_composer' });
    const dt = new DataTransfer();
    for (const f of builtFiles) dt.items.add(f);
    const dropTarget = composer;
    if (!dropTarget) return JSON.stringify({ dispatched: false, count: 0 });
    let pasted = false;
    try {
      dropTarget.focus();
      const pasteEvt = new ClipboardEvent('paste', { bubbles: true, cancelable: true, clipboardData: dt });
      dropTarget.dispatchEvent(pasteEvt);
      pasted = true;
    } catch (_) {}
    try {
      const dragOpts = { bubbles: true, cancelable: true, dataTransfer: dt };
      dropTarget.dispatchEvent(new DragEvent('dragenter', dragOpts));
      dropTarget.dispatchEvent(new DragEvent('dragover', dragOpts));
      dropTarget.dispatchEvent(new DragEvent('drop', dragOpts));
      return JSON.stringify({ dispatched: true, via: pasted ? 'paste_drop_batch' : 'drop_batch', count: builtFiles.length });
    } catch (_) {
      return JSON.stringify({ dispatched: pasted, via: pasted ? 'paste_batch' : 'none', count: pasted ? builtFiles.length : 0 });
    }
  } catch (err) {
    return JSON.stringify({ dispatched: false, error: String(err) });
  }
})()"#
    .replace("__ADAPTER__", &adapter_json)
    .replace("__FILES__", &files_json)
}

#[cfg(desktop)]
pub(super) fn build_group_attach_binary_file_js(
  adapter: &SiteAdapterConfig,
  attachment: &crate::protocol_client::DirectUploadAttachment,
) -> String {
  build_group_attach_binary_files_js(adapter, std::slice::from_ref(attachment))
}

#[cfg(desktop)]
pub(super) fn build_group_check_attached_js(adapter: &SiteAdapterConfig, filename: &str) -> String {
  let adapter_json = serde_json::to_string(adapter).unwrap_or_else(|_| "{}".to_string());
  let name_json = serde_json::to_string(filename).unwrap_or_else(|_| "\"\"".to_string());
  r#"(() => {
  try {
    const adapter = __ADAPTER__;
    const fileName = __FILENAME__;
    const isVisibleEl = (el) => {
      if (!el || !el.isConnected) return false;
      const r = el.getBoundingClientRect();
      return r.width > 12 && r.height > 12;
    };
    let composer = null;
    const compSels = Array.isArray(adapter.composerSelectors) ? adapter.composerSelectors : [];
    for (const sel of compSels) {
      if (!sel) continue;
      try {
        const list = Array.from(document.querySelectorAll(sel)).filter(isVisibleEl);
        if (list.length > 0) {
          list.sort((a, b) => b.getBoundingClientRect().bottom - a.getBoundingClientRect().bottom);
          composer = list[0];
          break;
        }
      } catch (_) {}
    }
    if (!composer) {
      const fb = Array.from(document.querySelectorAll('textarea, [contenteditable="true"], [role="textbox"]')).filter(isVisibleEl);
      fb.sort((a, b) => b.getBoundingClientRect().bottom - a.getBoundingClientRect().bottom);
      composer = fb[0] || null;
    }
    const bar = composer ? (composer.closest('form') || composer.parentElement?.parentElement?.parentElement || composer.parentElement) : document.body;
    const barText = (bar && bar.innerText ? bar.innerText : '').toLowerCase();
    const stem = fileName.toLowerCase();
    const hasName = Boolean(stem && (barText.includes(stem) || (document.body?.innerText || '').toLowerCase().includes(stem)));
    const uploading = /mengunggah|uploading|parsing|mengurai/i.test(barText);
    return JSON.stringify({ ready: hasName && !uploading, uploading, hasName });
  } catch (err) {
    return JSON.stringify({ ready: false, error: String(err) });
  }
})()"#
    .replace("__ADAPTER__", &adapter_json)
    .replace("__FILENAME__", &name_json)
}

#[cfg(desktop)]
pub(super) fn build_hark_click_preview_card_js(preview_text: &str) -> String {
  let prev_json = serde_json::to_string(preview_text).unwrap_or_else(|_| "\"\"".to_string());
  r#"(() => {
  try {
    const previewText = (__PREVIEW__ || '').trim();
    if (!previewText) return JSON.stringify({ clicked: false });
    const winH = window.innerHeight || document.documentElement.clientHeight || 800;
    const isVisibleEl = (el, minW = 140, minH = 56) => {
      if (!el || !el.isConnected) return false;
      const r = el.getBoundingClientRect();
      if (r.width < minW || r.height < minH || r.height > winH * 0.72) return false;
      let cur = el;
      for (let d = 0; cur && cur.nodeType === 1 && d < 8; d++) {
        try {
          const st = getComputedStyle(cur);
          if (st.display === 'none' || st.visibility === 'hidden') return false;
          if (parseFloat(st.opacity) < 0.05) return false;
        } catch (_) {}
        cur = cur.parentElement;
      }
      return true;
    };

    const composer = Array.from(document.querySelectorAll('textarea, [contenteditable="true"]'))
      .find((el) => isVisibleEl(el, 80, 16));
    let col = document.querySelector('main, [role="main"]') || document.body;
    if (composer) {
      let cur = composer.parentElement;
      while (cur && cur !== document.body && cur !== document.documentElement) {
        const r = cur.getBoundingClientRect();
        if (r.height >= winH * 0.5 && r.width >= 260) { col = cur; break; }
        cur = cur.parentElement;
      }
    }
    const bar = composer ? (composer.closest('form') || composer.parentElement?.parentElement) : null;
    const previewLines = previewText.split(/\r?\n/).map((l) => l.trim()).filter((l) => l.length >= 2);
    const tailLine = previewLines.length ? previewLines[previewLines.length - 1] : '';
    const midLine = previewLines.length >= 2 ? previewLines[Math.floor(previewLines.length / 2)] : '';

    const nodes = Array.from(col.querySelectorAll('div, section, article, button, [role="button"]'));
    let bestCard = null;
    for (let i = nodes.length - 1; i >= 0; i--) {
      const el = nodes[i];
      if (!isVisibleEl(el, 180, 64)) continue;
      if ((bar && bar.contains(el)) || el.closest('nav, aside, header, footer, form')) continue;
      if (el.querySelector('textarea, input')) continue;
      const txt = (el.innerText || '').trim();
      if (!txt || txt.length < 24 || txt.length > 2600) continue;
      const hitsTail = tailLine && txt.includes(tailLine);
      const hitsMid = midLine && txt.includes(midLine);
      if (!hitsTail && !hitsMid) continue;
      if (!previewText.includes(txt.slice(0, Math.min(24, txt.length))) && txt.length > previewText.length + 120) continue;

      let looksLikeCard = el.tagName === 'BUTTON' || el.getAttribute('role') === 'button';
      try {
        const st = getComputedStyle(el);
        if (st.cursor === 'pointer' || st.overflowY === 'hidden' || st.overflow === 'hidden') looksLikeCard = true;
        if ((st.maskImage && st.maskImage !== 'none') || (st.webkitMaskImage && st.webkitMaskImage !== 'none')) looksLikeCard = true;
      } catch (_) {}
      if (el.scrollHeight > el.clientHeight + 8) looksLikeCard = true;
      if (!looksLikeCard) {
        const kids = el.querySelectorAll('[style*="gradient" i], [style*="mask" i], button, [role="button"]');
        if (kids.length > 0) looksLikeCard = true;
      }
      if (!looksLikeCard) continue;

      if (!bestCard || el.getBoundingClientRect().top > bestCard.getBoundingClientRect().top) {
        bestCard = el;
      } else if (bestCard && bestCard.contains(el)) {
        bestCard = el;
      }
    }

    if (!bestCard) return JSON.stringify({ clicked: false });
    const cardPreview = (bestCard.innerText || '').trim();
    const firstLine = cardPreview.split(/\r?\n/).map((l) => l.trim()).find(Boolean) || '';
    let introPrefix = '';
    if (firstLine) {
      const idx = previewText.indexOf(firstLine);
      if (idx > 0) introPrefix = previewText.slice(0, idx).trim();
    }
    bestCard.click();
    return JSON.stringify({ clicked: true, introPrefix, cardPreview });
  } catch (err) {
    return JSON.stringify({ clicked: false, error: String(err) });
  }
})()"#
    .replace("__PREVIEW__", &prev_json)
}

#[cfg(desktop)]
pub(super) fn build_hark_read_expanded_js(card_preview: &str) -> String {
  let card_json = serde_json::to_string(card_preview).unwrap_or_else(|_| "\"\"".to_string());
  r#"(() => {
  try {
    const cardPreview = (__CARD_PREVIEW__ || '').trim();
    const anchor = cardPreview.split(/\r?\n/).map((l) => l.trim()).find((l) => l.length >= 2) || '';
    const winW = window.innerWidth || document.documentElement.clientWidth || 1000;
    const winH = window.innerHeight || document.documentElement.clientHeight || 800;

    const isVisibleEl = (el) => {
      if (!el || !el.isConnected) return false;
      const r = el.getBoundingClientRect();
      if (r.width < winW * 0.3 || r.height < winH * 0.35) return false;
      let cur = el;
      for (let d = 0; cur && cur.nodeType === 1 && d < 8; d++) {
        try {
          const st = getComputedStyle(cur);
          if (st.display === 'none' || st.visibility === 'hidden' || parseFloat(st.opacity) < 0.05) return false;
        } catch (_) {}
        cur = cur.parentElement;
      }
      return true;
    };

    const extractStructuredText = (rootNode) => {
      if (!rootNode) return '';
      const skipSel = 'nav, aside, header, footer, button, script, style, svg, noscript, [hidden], [aria-hidden="true"]';
      const blockSel = 'p, div, li, tr, h1, h2, h3, h4, h5, h6, pre, blockquote, article, section';
      const parts = [];
      let lastBlk = null;
      let lastRow = null;
      let lastCell = null;
      const walker = document.createTreeWalker(rootNode, 4);
      let n;
      while ((n = walker.nextNode())) {
        const v = n.nodeValue;
        if (!v || !v.trim()) continue;
        const p = n.parentElement;
        if (!p || (p.closest && p.closest(skipSel))) continue;
        const row = p.closest ? p.closest('tr') : null;
        const cell = p.closest ? p.closest('td, th') : null;
        const blk = (p.closest && p.closest(blockSel)) || p;
        if (parts.length > 0) {
          if (row && row === lastRow && cell && cell !== lastCell) parts.push(' | ');
          else if (blk !== lastBlk) parts.push('\n');
        }
        parts.push(v.trim());
        lastBlk = blk;
        lastRow = row;
        lastCell = cell;
      }
      return parts.join('').replace(/\n{3,}/g, '\n\n').trim();
    };

    const candidates = Array.from(document.querySelectorAll('[role="dialog"], [aria-modal="true"], dialog, article, main, section, div'))
      .filter((el) => {
        if (!isVisibleEl(el) || el === document.body) return false;
        if (el.closest('nav, aside')) return false;
        if (el.querySelector('textarea')) return false;
        const txt = (el.innerText || '').trim();
        if (!txt || txt.length <= cardPreview.length + 20) return false;
        if (anchor && !txt.includes(anchor)) return false;
        return true;
      });

    if (candidates.length === 0) return JSON.stringify({ text: '' });
    candidates.sort((a, b) => {
      const aModal = a.matches('[role="dialog"], [aria-modal="true"], dialog') ? 1 : 0;
      const bModal = b.matches('[role="dialog"], [aria-modal="true"], dialog') ? 1 : 0;
      if (aModal !== bModal) return bModal - aModal;
      const ra = a.getBoundingClientRect();
      const rb = b.getBoundingClientRect();
      return (ra.width * ra.height) - (rb.width * rb.height);
    });

    let extracted = extractStructuredText(candidates[0]);
    extracted = extracted
      .replace(/^(?:Ringkasan|Summary|Brief)\s*\r?\n+/i, '')
      .replace(/(?:\r?\n+\s*(?:Ringkasan|Summary|Brief)\s*)+$/i, '')
      .trim();
    return JSON.stringify({ text: extracted });
  } catch (err) {
    return JSON.stringify({ text: '', error: String(err) });
  }
})()"#
    .replace("__CARD_PREVIEW__", &card_json)
}

#[cfg(desktop)]
pub(super) fn build_hark_close_expanded_js() -> String {
  r#"(() => {
  try {
    const btns = Array.from(document.querySelectorAll('button, [role="button"]')).filter((b) => {
      if (!b || !b.isConnected || b.disabled) return false;
      if (b.closest('nav, aside')) return false;
      const r = b.getBoundingClientRect();
      return r.width >= 20 && r.height >= 20 && r.top >= 0 && r.top <= 110 && r.left >= 0 && r.left <= 140;
    });
    const labeled = btns.find((b) => /close|collapse|back|tutup|ciutkan|kembali/i.test((b.getAttribute('aria-label') || '') + ' ' + (b.getAttribute('title') || '')));
    const target = labeled || btns.find((b) => Boolean(b.querySelector('svg')));
    if (target) {
      target.click();
      return JSON.stringify({ closed: true, via: 'button' });
    }
    document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', code: 'Escape', keyCode: 27, bubbles: true }));
    return JSON.stringify({ closed: true, via: 'escape' });
  } catch (err) {
    return JSON.stringify({ closed: false, error: String(err) });
  }
})()"#
    .to_string()
}

#[cfg(desktop)]
pub(super) fn build_group_send_js(adapter: &SiteAdapterConfig, job_id: &str, prompt_text: &str) -> String {
  let adapter_json = serde_json::to_string(adapter).unwrap_or_else(|_| "{}".to_string());
  let job_json = serde_json::to_string(job_id).unwrap_or_else(|_| "\"\"".to_string());
  let prompt_json = serde_json::to_string(prompt_text).unwrap_or_else(|_| "\"\"".to_string());
  r#"(() => {
  try {
    const adapter = __ADAPTER__;
    const jobId = __JOB_ID__;
    const promptText = __PROMPT__;
    const host = (location.hostname || '').toLowerCase();
    const path = (location.pathname || '').toLowerCase();
    const isVisibleEl = (el, minW = 16, minH = 12) => {
      if (!el || !el.isConnected) return false;
      const r = el.getBoundingClientRect();
      if (r.width < minW || r.height < minH) return false;
      let cur = el;
      for (let d = 0; cur && cur.nodeType === 1 && d < 8; d++) {
        try {
          const st = getComputedStyle(cur);
          if (st.display === 'none' || st.visibility === 'hidden') return false;
          const op = parseFloat(st.opacity);
          if (!Number.isNaN(op) && op < 0.05) return false;
        } catch (_) {}
        cur = cur.parentElement;
      }
      return true;
    };

    const findAuthPrompt = () => {
      if (typeof window.__mamFindAuthPrompt === 'function') {
        const hit = window.__mamFindAuthPrompt();
        if (hit) return hit;
      }
      const containers = document.querySelectorAll('[role="dialog"], [role="alertdialog"], [aria-modal="true"], dialog, [class*="permission" i], [class*="approval" i], [class*="authorize" i], [class*="consent" i]');
      for (const box of containers) {
        if (!isVisibleEl(box, 120, 60)) continue;
        const txt = (box.innerText || '').trim();
        if (!/otorisasi|izinkan|selalu izinkan|setujui|minta akses|izin|approve|authorize|permission/i.test(txt)) continue;
        const btns = box.querySelectorAll('button, [role="button"]');
        for (const b of btns) {
          if (!isVisibleEl(b, 20, 16) || b.disabled) continue;
          const label = ((b.innerText || b.getAttribute('aria-label') || '') + '').trim();
          if (/^(izinkan|selalu izinkan|izinkan kali ini|setujui|konfirmasi izin|setuju|allow|allow once|always allow|approve|authorize)$/i.test(label)) {
            return txt.slice(0, 140);
          }
        }
      }
      return '';
    };

    if (window.__mamAutoApprove === true && typeof window.__mamScanAutoApprove === 'function') {
      if (window.__mamScanAutoApprove() || (typeof window.__mamHasRecentAutoApprove === 'function' && window.__mamHasRecentAutoApprove())) {
        return JSON.stringify({ ok: false, status: 'no_composer', error: '' });
      }
    }

    const authReason = findAuthPrompt();
    if (authReason) {
      return JSON.stringify({ ok: false, status: 'needs_auth', error: 'Konfirmasi otorisasi halaman terdeteksi, silakan buka halaman akun ini dan klik Izinkan' });
    }

    const loginInputs = document.querySelectorAll('input[type="password"], input[type="email"]');
    let hasLoginForm = false;
    for (const inp of loginInputs) {
      if (isVisibleEl(inp, 40, 18)) { hasLoginForm = true; break; }
    }

    const isUsableComposer = (el) => {
      if (!el || el.disabled || el.readOnly) return false;
      if (el.getAttribute('aria-disabled') === 'true') return false;
      if (el.getAttribute('contenteditable') === 'false') return false;
      const type = (el.getAttribute('type') || '').toLowerCase();
      if (type === 'hidden' || type === 'password' || type === 'email' || type === 'search') return false;
      const ph = ((el.getAttribute('placeholder') || el.getAttribute('aria-label') || '') + '').toLowerCase();
      if (/\b(search|filter|cari|saring)\b/i.test(ph)) return false;
      return isVisibleEl(el, 80, 16);
    };

    let composer = null;
    const adapterComposers = Array.isArray(adapter.composerSelectors) ? adapter.composerSelectors : [];
    for (const sel of adapterComposers) {
      if (!sel) continue;
      let list = [];
      try { list = Array.from(document.querySelectorAll(sel)); } catch (_) { continue; }
      const matched = list.filter(isUsableComposer);
      if (matched.length > 0) {
        matched.sort((a, b) => b.getBoundingClientRect().bottom - a.getBoundingClientRect().bottom);
        composer = matched[0];
        break;
      }
    }

    if (!composer) {
      const rawComposers = Array.from(document.querySelectorAll('textarea, [contenteditable="true"], [role="textbox"]'));
      const candidates = rawComposers.filter((el) => isUsableComposer(el) && isVisibleEl(el, 100, 16));
      candidates.sort((a, b) => {
        const score = (el) => {
          const r = el.getBoundingClientRect();
          let s = r.bottom;
          if (el.closest('form')) s += 400;
          if (el.tagName === 'TEXTAREA' || el.id === 'prompt-textarea') s += 120;
          return s;
        };
        return score(b) - score(a);
      });
      composer = candidates[0] || null;
    }

    if (!composer) {
      if ((window.__mamAuthCheck && window.__mamAuthCheck.status === 'invalid') || hasLoginForm || /^\/(login|signin|signup|auth)\b/.test(path)) {
        return JSON.stringify({ ok: false, status: 'logged_out', error: 'Status login akun ini telah kedaluwarsa, silakan login ulang' });
      }
      const bodyTxt = (document.body && document.body.innerText) || '';
      const hasRetryBtn = Array.from(document.querySelectorAll('button, a, [role="button"]')).some((el) => {
        if (!isVisibleEl(el, 16, 12)) return false;
        const label = ((el.innerText || el.getAttribute('aria-label') || '') + '').trim();
        return /^(?:Coba lagi|Try again|Keluar|Log out)$/i.test(label);
      });
      if (/^\/blocked\b/.test(path) || (/(?:^|\n)\s*(?:Terjadi kesalahan|Something went wrong|Application Error|Kesalahan aplikasi)\s*(?:\n|$)/.test(bodyTxt) && hasRetryBtn)) {
        return JSON.stringify({ ok: false, status: 'page_error', error: 'Halaman akun ini mengalami kesalahan, silakan periksa proksi atau bersihkan lalu login ulang' });
      }
      if (host.includes('hark.com')) {
        const tabs = Array.from(document.querySelectorAll('button, a, [role="tab"]'));
        for (const tb of tabs) {
          if (!isVisibleEl(tb, 20, 14)) continue;
          const label = (tb.innerText || tb.getAttribute('aria-label') || '').trim();
          if (/^(Obrolan|Chat)$/i.test(label)) {
            try { tb.click(); } catch (_) {}
            break;
          }
        }
      }
      return JSON.stringify({ ok: false, status: 'no_composer', error: 'Kotak input obrolan tidak ditemukan di halaman saat ini, silakan beralih ke halaman sesi akun ini untuk memeriksa' });
    }

    const resolveChatColumn = (comp) => {
      const winH = window.innerHeight || document.documentElement.clientHeight || 800;
      if (comp && comp.isConnected) {
        let cur = comp.parentElement;
        while (cur && cur !== document.body && cur !== document.documentElement) {
          const r = cur.getBoundingClientRect();
          if (r.height >= winH * 0.5 && r.width >= 220) {
            return cur;
          }
          cur = cur.parentElement;
        }
      }
      return document.querySelector('main, [role="main"]') || document.body;
    };
    const resolveComposerBar = (comp, col) => {
      const winH = window.innerHeight || document.documentElement.clientHeight || 800;
      if (!comp || !comp.isConnected) return null;
      let bar = comp;
      let cur = comp.parentElement;
      while (cur && cur !== col && cur !== document.body) {
        const r = cur.getBoundingClientRect();
        if (r.height >= winH * 0.36) break;
        bar = cur;
        cur = cur.parentElement;
      }
      return bar;
    };

    const chatCol = resolveChatColumn(composer);
    const composerBar = resolveComposerBar(composer, chatCol);
    const colRect = chatCol.getBoundingClientRect();

    const adapterAsst = Array.isArray(adapter.assistantMessageSelectors) ? adapter.assistantMessageSelectors.filter(Boolean) : [];
    const baseMsgSelector = '[data-message-author-role], [data-role], [data-testid="message-bubble"], [data-testid="message-text"], [data-testid*="assistant" i], [data-testid*="response" i], [data-testid*="turn" i], article, [class*="markdown" i], [class*="prose" i]';
    const msgSelector = adapterAsst.length ? adapterAsst.join(', ') + ', ' + baseMsgSelector : baseMsgSelector;
    const isExcludedContainer = (el) => Boolean((composerBar && composerBar.contains(el)) || (el.closest && el.closest('nav, aside, header, footer, form')));
    const isMessageWrapper = (el) => {
      const tid = (el.getAttribute('data-testid') || '').toLowerCase();
      if (/list|container|scroll|wrapper|feed|history|timestamp|time|date|header|footer|avatar/.test(tid)) return true;
      const nested = el.querySelectorAll('[data-message-author-role], [data-role], [data-testid="message-bubble"], [data-testid="message-text"], article').length;
      return nested > 1;
    };
    const extractCleanText = (rootNode, skipChrome) => {
      if (!rootNode) return '';
      const skipSel = skipChrome
        ? 'nav, aside, header, footer, form, button, script, style, time, svg, noscript, template, [hidden], [aria-hidden="true"]'
        : 'script, style, time, svg, noscript, template, [hidden], [aria-hidden="true"]';
      const blockSel = 'p, div, li, tr, h1, h2, h3, h4, h5, h6, pre, blockquote, article, section';
      const parts = [];
      const seenAnchors = new WeakSet();
      let lastBlk = null;
      try {
        const walker = document.createTreeWalker(rootNode, 4);
        let n;
        while ((n = walker.nextNode())) {
          const v = n.nodeValue;
          if (!v || !v.trim()) continue;
          const p = n.parentElement;
          if (!p || (skipChrome && composerBar && composerBar.contains(p)) || (p.closest && p.closest(skipSel))) continue;
          const anchor = p.closest ? p.closest('a[href]') : null;
          if (anchor && rootNode.contains(anchor)) {
            const href = (anchor.href || anchor.getAttribute('href') || '').trim();
            if (/^https?:\/\//i.test(href)) {
              if (seenAnchors.has(anchor)) continue;
              seenAnchors.add(anchor);
              const rawLabel = (anchor.innerText || anchor.textContent || '').trim();
              const uniqLines = [];
              for (const ln of rawLabel.split(/\r?\n/)) {
                const s = ln.replace(/\s+/g, ' ').trim();
                if (s && !uniqLines.includes(s)) uniqLines.push(s);
              }
              const label = uniqLines.join(' · ').replace(/[\[\]]/g, '').trim();
              const outToken = (!label || label === href) ? href : ('[' + label + '](' + href + ')');
              const blk = (p.closest && p.closest(blockSel)) || anchor;
              if (parts.length > 0 && blk !== lastBlk) parts.push('\n');
              parts.push(outToken);
              lastBlk = blk;
              continue;
            }
          }
          const blk = (p.closest && p.closest(blockSel)) || p;
          if (parts.length > 0 && blk !== lastBlk) parts.push('\n');
          parts.push(v.trim());
          lastBlk = blk;
        }
      } catch (_) {}
      return parts.join('').replace(/\n{3,}/g, '\n\n').trim();
    };
    const getNodeText = (el) => {
      if (!el) return '';
      if (el.querySelector && el.querySelector('table, tr, a[href^="http://"], a[href^="https://"]')) {
        return extractCleanText(el, false);
      }
      const t = (el.innerText || '').trim();
      if (t) return t;
      return extractCleanText(el, false);
    };
    const getSearchRoot = () => {
      const listSels = Array.isArray(adapter.messageListSelectors) ? adapter.messageListSelectors : [];
      for (const sel of listSels) {
        if (!sel || sel === 'main') continue;
        try {
          const el = chatCol.querySelector(sel);
          if (el && el.getBoundingClientRect().height > 10) return el;
        } catch (_) {}
      }
      return chatCol.querySelector('[data-testid="message-list"], [data-testid*="chat-messages" i], [data-testid*="message-feed" i]') || chatCol;
    };
    const collectBaseline = () => {
      const sRoot = getSearchRoot();
      const texts = [];
      const els = [];
      let list = [];
      try { list = sRoot.querySelectorAll(msgSelector); } catch (_) { list = sRoot.querySelectorAll(baseMsgSelector); }
      for (const el of list) {
        if (isExcludedContainer(el) || isMessageWrapper(el)) continue;
        if (!isVisibleEl(el, 20, 12)) continue;
        els.push(el);
        const txt = getNodeText(el);
        if (txt) texts.push(txt);
      }
      return { texts, els };
    };

    const getCleanMainText = () => extractCleanText(getSearchRoot(), true);

    const baselineInfo = collectBaseline();
    const baselineBlocks = baselineInfo.texts;
    const baselineMainText = getCleanMainText();
    const normWs = (s) => (s || '').replace(/\s+/g, ' ').trim();
    const stripBaselineTail = (raw) => {
      let s = (raw || '').trim();
      for (let k = 0; k < 6; k++) {
        const next = s.replace(/(?:\r?\n|\s|^)(?:\d{1,2}:\d{2}|Muse|Hark|Dibaca|Terkirim|Terhubung|Siaga|Salin|Copy)$/i, '').trim();
        if (next === s) break;
        s = next;
      }
      return s;
    };
    const baselineCleanSet = new Set();
    for (const bt of baselineBlocks) {
      const c = stripBaselineTail(bt);
      if (c) baselineCleanSet.add(c);
    }
    for (const ln of baselineMainText.split(/\r?\n/)) {
      const c = stripBaselineTail(ln);
      if (c) baselineCleanSet.add(c);
    }
    const sRoot = getSearchRoot();
    const baselineDomEls = new WeakSet();
    try {
      for (const el of sRoot.querySelectorAll('*')) {
        baselineDomEls.add(el);
      }
    } catch (_) {}
    let lastBaselineEl = baselineInfo.els.length > 0 ? baselineInfo.els[baselineInfo.els.length - 1] : null;
    if (!lastBaselineEl && sRoot) {
      try {
        const allRootEls = Array.from(sRoot.querySelectorAll('*'));
        for (let i = allRootEls.length - 1; i >= 0; i--) {
          const el = allRootEls[i];
          if (!el || isExcludedContainer(el) || el.children.length > 0) continue;
          if (!isVisibleEl(el, 8, 8)) continue;
          if ((el.textContent || '').trim()) {
            lastBaselineEl = el;
            break;
          }
        }
      } catch (_) {}
    }
    const baselineMainNorm = normWs(baselineMainText);
    const baselineBlockNorms = baselineBlocks
      .map((bt) => normWs(stripBaselineTail(bt)))
      .filter((s) => s.length >= 8);
    const lines = promptText.split('\n').map((l) => l.trim()).filter(Boolean);
    const isFooterLine = (l) => l.includes('jangan ulangi judul tanda kurung siku di atas') || l.includes('jangan ulangi label protokol di atas') || l.includes('jangan ulangi tag protokol di atas');
    const promptNeedle = (lines.length >= 2 && isFooterLine(lines[lines.length - 1]))
      ? lines[lines.length - 2]
      : (lines.length > 0 ? lines[lines.length - 1] : promptText.trim());
    const headCandidates = lines.filter((l) => !/^\[[^\]]{1,24}\]$/.test(l) && !isFooterLine(l));
    const headPick = headCandidates.find((l) => {
      const n40 = normWs(l).slice(0, 40);
      return n40 && (!baselineMainNorm || !baselineMainNorm.includes(n40));
    }) || headCandidates[0] || '';
    const promptHead = headPick.slice(0, 48);
    const endMarker = '(Jawab langsung "Pertanyaan Saat Ini", jangan ulangi judul tanda kurung siku di atas)';
    const baselineMarkerCount = baselineMainText ? (baselineMainText.split(endMarker).length - 1) : 0;
    const baselineNeedleCount = (baselineMainText && promptNeedle) ? (baselineMainText.split(promptNeedle).length - 1) : 0;
    const baselineHeadCount = (baselineMainText && promptHead) ? (baselineMainText.split(promptHead).length - 1) : 0;
    const busyRe = /Researching\s+\w+|Searching\s+for\b|Sedang\s+(?:mencari|menelusuri|membaca|mengurai|memuat|membuat|memproses|berpikir|bekerja)/gi;
    const baselineBodyBusyCount = ((document.body && document.body.innerText) ? (document.body.innerText.match(busyRe) || []).length : 0);

    if (window.__mamNet) {
      window.__mamNet.esText = '';
      window.__mamNet.wsText = '';
    }

    window.__mamGroupJobs = window.__mamGroupJobs || {};
    if (window.__mamGroupJobs[jobId] && window.__mamGroupJobs[jobId].observer) {
      try { window.__mamGroupJobs[jobId].observer.disconnect(); } catch (_) {}
    }
    const jobRec = {
      jobId,
      host,
      composerEl: composer,
      chatColRect: { left: colRect.left, right: colRect.right, width: colRect.width },
      promptText,
      promptNeedle,
      promptHead,
      baselineCount: baselineBlocks.length,
      baselineSet: new Set(baselineBlocks.map((t) => t.slice(0, 220))),
      baselineExact: new Set(baselineBlocks),
      baselineCleanSet,
      baselineEls: new Set(baselineInfo.els),
      baselineDomEls,
      lastBaselineEl,
      baselineMainText,
      baselineMainNorm,
      baselineBlockNorms,
      baselineLines: new Set(baselineMainText.split(/\r?\n/).map((l) => l.trim()).filter(Boolean)),
      baselineMarkerCount,
      baselineNeedleCount,
      baselineHeadCount,
      baselineBodyBusyCount,
      netStartSeq: (window.__mamNet && window.__mamNet.seq) || 0,
      netStartAt: Date.now(),
      startedAt: Date.now(),
      lastDomMutAt: Date.now(),
      observer: null,
      lastText: '',
      lastChangedAt: Date.now(),
    };
    try {
      if (typeof MutationObserver === 'function') {
        const obs = new MutationObserver(() => {
          jobRec.lastDomMutAt = Date.now();
        });
        obs.observe(getSearchRoot(), { childList: true, subtree: true, characterData: true });
        jobRec.observer = obs;
      }
    } catch (_) {}
    window.__mamGroupJobs[jobId] = jobRec;

    composer.focus();
    const syncInputValue = () => {
      if (composer.tagName === 'TEXTAREA' || composer.tagName === 'INPUT') {
        const tracker = composer._valueTracker;
        if (tracker && typeof tracker.setValue === 'function') {
          try { tracker.setValue(''); } catch (_) {}
        }
        const proto = composer.tagName === 'TEXTAREA' ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
        const desc = Object.getOwnPropertyDescriptor(proto, 'value');
        if (desc && typeof desc.set === 'function') {
          desc.set.call(composer, promptText);
        } else {
          composer.value = promptText;
        }
        try {
          composer.dispatchEvent(new InputEvent('input', { bubbles: true, cancelable: true, inputType: 'insertText', data: promptText }));
        } catch (_) {}
        composer.dispatchEvent(new Event('input', { bubbles: true }));
        composer.dispatchEvent(new Event('change', { bubbles: true }));
      } else {
        try {
          const sel = window.getSelection();
          if (sel) {
            sel.removeAllRanges();
            const range = document.createRange();
            range.selectNodeContents(composer);
            sel.addRange(range);
          }
          document.execCommand('insertText', false, promptText);
        } catch (_) {}
        if ((composer.innerText || '').trim() !== promptText.trim()) {
          composer.textContent = promptText;
          try {
            composer.dispatchEvent(new InputEvent('beforeinput', { bubbles: true, cancelable: true, inputType: 'insertText', data: promptText }));
          } catch (_) {}
          try {
            composer.dispatchEvent(new InputEvent('input', { bubbles: true, cancelable: true, inputType: 'insertText', data: promptText }));
          } catch (_) {
            composer.dispatchEvent(new Event('input', { bubbles: true }));
          }
        }
      }
    };
    syncInputValue();

    const isUsableSendBtn = (b) => {
      if (!b || b.disabled || b.getAttribute('aria-disabled') === 'true') return false;
      if (!isVisibleEl(b, 16, 16)) return false;
      const label = ((b.getAttribute('aria-label') || '') + ' ' + (b.getAttribute('title') || '') + ' ' + (b.getAttribute('data-testid') || '') + ' ' + (b.innerText || '')).trim().toLowerCase();
      if (/stop|hentikan|attach|upload|voice|mic|record|menu|unggah|lampir|suara|rekam|dikte|dictat|model/.test(label)) return false;
      return true;
    };

    const findSendBtn = (allowSvgFallback) => {
      const scopes = [];
      const form = composer.closest('form');
      if (form) scopes.push(form);
      let cur = composer.parentElement;
      for (let d = 0; cur && d < 6; d++) {
        if (!scopes.includes(cur)) scopes.push(cur);
        cur = cur.parentElement;
      }
      const adapterSendSels = Array.isArray(adapter.sendButtonSelectors) ? adapter.sendButtonSelectors : [];
      for (const sel of adapterSendSels) {
        if (!sel) continue;
        for (const scope of scopes) {
          try {
            const btns = Array.from(scope.querySelectorAll(sel));
            for (const b of btns) {
              if (isUsableSendBtn(b)) return b;
            }
          } catch (_) {}
        }
        try {
          const globalBtns = Array.from(document.querySelectorAll(sel));
          for (const b of globalBtns) {
            if (isUsableSendBtn(b)) return b;
          }
        } catch (_) {}
      }
      for (const scope of scopes) {
        const btns = Array.from(scope.querySelectorAll('button, [role="button"]'));
        for (const b of btns) {
          if (!isUsableSendBtn(b)) continue;
          const label = ((b.getAttribute('aria-label') || '') + ' ' + (b.getAttribute('title') || '') + ' ' + (b.getAttribute('data-testid') || '') + ' ' + (b.innerText || '')).trim().toLowerCase();
          if (b.getAttribute('type') === 'submit' || /send|submit|kirim|ajukan/.test(label)) {
            return b;
          }
        }
      }
      if (allowSvgFallback) {
        let near = composer.closest('form');
        if (!near) {
          let cur = composer.parentElement;
          for (let d = 0; cur && cur !== document.body && d < 5; d++) {
            const btnCount = cur.querySelectorAll('button, [role="button"]').length;
            if (btnCount > 0 && btnCount <= 12) {
              near = cur;
            } else if (btnCount > 12) {
              break;
            }
            cur = cur.parentElement;
          }
          if (!near) near = composer.parentElement?.parentElement || composer.parentElement;
        }
        if (near) {
          const btns = Array.from(near.querySelectorAll('button, [role="button"]')).filter((b) => {
            if (!isUsableSendBtn(b)) return false;
            const label = ((b.getAttribute('aria-label') || '') + ' ' + (b.getAttribute('title') || '') + ' ' + (b.getAttribute('data-testid') || '') + ' ' + (b.innerText || '')).trim().toLowerCase();
            if (/plus|add|baru|riwayat/.test(label)) return false;
            return Boolean(b.querySelector('svg'));
          });
          if (btns.length > 0) return btns[btns.length - 1];
        }
      }
      return null;
    };

    const dispatchEnter = () => {
      try {
        composer.focus();
        ['keydown', 'keypress', 'keyup'].forEach((evType) => {
          composer.dispatchEvent(new KeyboardEvent(evType, {
            key: 'Enter',
            code: 'Enter',
            keyCode: 13,
            which: 13,
            bubbles: true,
            cancelable: true,
          }));
        });
      } catch (_) {}
    };

    let submitClicked = false;
    const trySubmit = (attempt) => {
      try {
        if (submitClicked) return;
        if (adapter.preferEnterSubmit && attempt === 0) {
          submitClicked = true;
          dispatchEnter();
          return;
        }
        const sendBtn = findSendBtn(attempt >= 4);
        if (sendBtn && !sendBtn.disabled && sendBtn.getAttribute('aria-disabled') !== 'true') {
          submitClicked = true;
          composer.focus();
          sendBtn.click();
          return;
        }
        if ((attempt === 10 || attempt === 20) && (composer.value || composer.innerText || '').trim() === promptText.trim()) {
          try {
            composer.focus();
            syncInputValue();
          } catch (_) {}
        }
        if (attempt < 50) {
          setTimeout(() => trySubmit(attempt + 1), 100);
          return;
        }
        submitClicked = true;
        dispatchEnter();
      } catch (_) {}
    };

    Promise.resolve().then(() => {
      setTimeout(() => trySubmit(0), 60);
    });

    return JSON.stringify({ ok: true });
  } catch (err) {
    return JSON.stringify({ ok: false, status: 'error', error: String(err) });
  }
})()"#
    .replace("__ADAPTER__", &adapter_json)
    .replace("__JOB_ID__", &job_json)
    .replace("__PROMPT__", &prompt_json)
}

#[cfg(desktop)]
pub(super) fn build_group_poll_js(adapter: &SiteAdapterConfig, job_id: &str) -> String {
  let adapter_json = serde_json::to_string(adapter).unwrap_or_else(|_| "{}".to_string());
  let job_json = serde_json::to_string(job_id).unwrap_or_else(|_| "\"\"".to_string());
  r#"(() => {
  try {
    const adapter = __ADAPTER__;
    const jobId = __JOB_ID__;
    const job = window.__mamGroupJobs && window.__mamGroupJobs[jobId];
    if (!job) {
      return JSON.stringify({ state: 'error', text: '', error: 'Halaman telah disegarkan atau konteks tugas hilang' });
    }

    const isVisibleEl = (el, minW = 16, minH = 12) => {
      if (!el || !el.isConnected) return false;
      const r = el.getBoundingClientRect();
      if (r.width < minW || r.height < minH) return false;
      let cur = el;
      for (let d = 0; cur && cur.nodeType === 1 && d < 8; d++) {
        try {
          const st = getComputedStyle(cur);
          if (st.display === 'none' || st.visibility === 'hidden') return false;
          const op = parseFloat(st.opacity);
          if (!Number.isNaN(op) && op < 0.05) return false;
        } catch (_) {}
        cur = cur.parentElement;
      }
      return true;
    };

    const resolveActiveComposer = () => {
      if (job.composerEl && job.composerEl.isConnected) return job.composerEl;
      const compSels = Array.isArray(adapter.composerSelectors) ? adapter.composerSelectors : [];
      for (const sel of compSels) {
        if (!sel) continue;
        try {
          const list = Array.from(document.querySelectorAll(sel)).filter((el) => isVisibleEl(el, 80, 16));
          if (list.length > 0) {
            list.sort((a, b) => b.getBoundingClientRect().bottom - a.getBoundingClientRect().bottom);
            return list[0];
          }
        } catch (_) {}
      }
      const fallback = Array.from(document.querySelectorAll('textarea, [contenteditable="true"], [role="textbox"]'))
        .filter((el) => isVisibleEl(el, 100, 16));
      fallback.sort((a, b) => b.getBoundingClientRect().bottom - a.getBoundingClientRect().bottom);
      return fallback[0] || null;
    };

    const findInteractiveInputPrompt = (mainComposer) => {
      const inputs = Array.from(document.querySelectorAll('input'));
      const secretRe = /sandi|kata\s*sandi|sudo|password|passphrase|kode\s*verifikasi|otp|2fa|pin|token|kunci\s*rahasia/i;
      const pathLower = (location.pathname || '').toLowerCase();
      for (const inp of inputs) {
        if (inp === mainComposer) continue;
        if (inp.disabled || inp.readOnly) continue;
        const itype = (inp.type || 'text').toLowerCase();
        if (!['password', 'text', 'number', 'tel'].includes(itype)) continue;
        if (inp.closest && inp.closest('nav, aside, header')) continue;
        if (!isVisibleEl(inp, 40, 16)) continue;
        const container = (inp.closest && inp.closest('[role="dialog"], [role="alertdialog"], [aria-modal="true"], dialog, form, [class*="modal" i], [class*="dialog" i], [class*="card" i], [class*="prompt" i], [class*="auth" i]')) || inp.parentElement;
        if (mainComposer && container && container.contains(mainComposer)) continue;
        const ph = (inp.getAttribute('placeholder') || inp.getAttribute('aria-label') || inp.getAttribute('name') || '').trim();
        const boxTxt = ((container && container.innerText) || '').trim();
        const isPassword = itype === 'password';
        if (!isPassword && !secretRe.test(ph) && !secretRe.test(boxTxt)) continue;
        if ((pathLower.includes('/login') || pathLower.includes('/signin')) && !job.lastText && !boxTxt.includes('sudo')) {
          continue;
        }
        const summaryRaw = boxTxt || ph || (isPassword ? 'Halaman meminta kata sandi untuk melanjutkan eksekusi' : 'Halaman meminta informasi verifikasi untuk melanjutkan eksekusi');
        const summary = summaryRaw.split(/\r?\n/).map((s) => s.trim()).filter(Boolean).slice(0, 4).join(' · ').slice(0, 180);
        return {
          kind: 'webview_input',
          inputMode: isPassword ? 'password' : 'text',
          placeholder: ph || (isPassword ? 'Masukkan kata sandi atau frasa sandi (tidak akan disimpan ke riwayat)' : 'Masukkan konten konfirmasi'),
          summary: summary || 'Halaman memerlukan informasi verifikasi sebelum melanjutkan',
          options: [
            { label: 'Kirim & lanjutkan', decision: 'submit', destructive: false },
            { label: 'Batal', decision: 'deny', destructive: true },
          ],
        };
      }
      return null;
    };

    const findAuthPrompt = () => {
      if (typeof window.__mamFindAuthPrompt === 'function') {
        const hit = window.__mamFindAuthPrompt();
        if (hit) {
          return {
            kind: 'webview_click',
            inputMode: null,
            placeholder: null,
            summary: String(hit).slice(0, 180),
            options: [
              { label: 'Izinkan', decision: 'click:allow', destructive: false },
              { label: 'Tolak', decision: 'click:deny', destructive: true },
            ],
          };
        }
      }
      const containers = document.querySelectorAll('[role="dialog"], [role="alertdialog"], [aria-modal="true"], dialog, [class*="permission" i], [class*="approval" i], [class*="authorize" i], [class*="consent" i]');
      for (const box of containers) {
        if (box.closest && box.closest('nav, aside')) continue;
        if (!isVisibleEl(box, 120, 60)) continue;
        const txt = (box.innerText || '').trim();
        if (!/otorisasi|izinkan|selalu izinkan|setujui|minta akses|izin|konfirmasi lanjut|approve|authorize|permission/i.test(txt)) continue;
        const btns = Array.from(box.querySelectorAll('button, [role="button"]')).filter((b) => isVisibleEl(b, 20, 16) && !b.disabled);
        const allowRe = /^(izinkan|selalu izinkan|izinkan kali ini|setujui|konfirmasi izin|setuju|lanjutkan|konfirmasi|allow|allow once|always allow|approve|authorize|confirm|continue)$/i;
        const denyRe = /^(tolak|batal|tidak setuju|deny|reject|cancel|decline)$/i;
        const opts = [];
        for (const b of btns) {
          const label = ((b.innerText || b.getAttribute('aria-label') || '') + '').trim();
          if (!label) continue;
          if (allowRe.test(label) && !opts.some((o) => o.label === label)) {
            opts.push({ label, decision: 'click:' + label, destructive: false });
          } else if (denyRe.test(label) && !opts.some((o) => o.label === label)) {
            opts.push({ label, decision: 'click:' + label, destructive: true });
          }
        }
        if (opts.some((o) => !o.destructive)) {
          return {
            kind: 'webview_click',
            inputMode: null,
            placeholder: null,
            summary: txt.split(/\r?\n/).map((s) => s.trim()).filter(Boolean).slice(0, 4).join(' · ').slice(0, 180),
            options: opts,
          };
        }
      }
      return null;
    };

    const isInteractiveBtn = (b) => {
      if (!isVisibleEl(b, 12, 12) || b.disabled || b.getAttribute('aria-disabled') === 'true' || b.getAttribute('aria-hidden') === 'true') return false;
      try {
        if (getComputedStyle(b).pointerEvents === 'none') return false;
      } catch (_) {}
      return true;
    };
    const sendBtns = Array.from(document.querySelectorAll('button, [role="button"]')).filter((b) => {
      if (!isInteractiveBtn(b)) return false;
      const t = (b.innerText || b.getAttribute('aria-label') || b.getAttribute('title') || b.getAttribute('data-testid') || '').trim();
      return /^(Kirim|Kirim pesan|Send|Send message)$/i.test(t);
    });
    const overlapsSendBtn = (el) => {
      if (!el || !sendBtns.length) return false;
      const r1 = el.getBoundingClientRect();
      return sendBtns.some((sb) => {
        if (sb === el) return false;
        const r2 = sb.getBoundingClientRect();
        return Math.abs(r1.top - r2.top) < 12 && Math.abs(r1.left - r2.left) < 12;
      });
    };

    const adapterStops = Array.isArray(adapter.stopButtonSelectors) ? adapter.stopButtonSelectors.filter(Boolean) : [];
    const baseStopSelector = 'button[aria-label*="Stop" i], button[aria-label*="Hentikan" i], button[data-testid*="stop" i]';
    const stopSelector = adapterStops.length ? adapterStops.join(', ') + ', ' + baseStopSelector : baseStopSelector;
    let domGenerating = false;
    let stopEls = [];
    try { stopEls = document.querySelectorAll(stopSelector); } catch (_) { stopEls = document.querySelectorAll(baseStopSelector); }
    for (const sEl of stopEls) {
      if (sEl.closest && sEl.closest('nav, aside, header')) continue;
      if (!isInteractiveBtn(sEl) || overlapsSendBtn(sEl)) continue;
      domGenerating = true;
      break;
    }
    if (!domGenerating) {
      const allBtns = document.querySelectorAll('button, [role="button"]');
      for (const b of allBtns) {
        if (!isInteractiveBtn(b) || overlapsSendBtn(b)) continue;
        const txt = (b.innerText || b.getAttribute('aria-label') || b.getAttribute('title') || '').trim();
        if (/^(Hentikan|Berhenti|Stop|Stop generating)$/i.test(txt)) {
          domGenerating = true;
          break;
        }
      }
    }

    const resolveChatColumn = (comp) => {
      const winH = window.innerHeight || document.documentElement.clientHeight || 800;
      if (comp && comp.isConnected) {
        let cur = comp.parentElement;
        while (cur && cur !== document.body && cur !== document.documentElement) {
          const r = cur.getBoundingClientRect();
          if (r.height >= winH * 0.5 && r.width >= 220) {
            return cur;
          }
          cur = cur.parentElement;
        }
      }
      return document.querySelector('main, [role="main"]') || document.body;
    };
    const resolveComposerBar = (comp, col) => {
      const winH = window.innerHeight || document.documentElement.clientHeight || 800;
      if (!comp || !comp.isConnected) return null;
      let bar = comp;
      let cur = comp.parentElement;
      while (cur && cur !== col && cur !== document.body) {
        const r = cur.getBoundingClientRect();
        if (r.height >= winH * 0.36) break;
        bar = cur;
        cur = cur.parentElement;
      }
      return bar;
    };

    const activeComposer = resolveActiveComposer();
    if (activeComposer) job.composerEl = activeComposer;
    const interactiveInput = findInteractiveInputPrompt(activeComposer);
    if (interactiveInput) {
      return JSON.stringify({ state: 'waiting_approval', text: job.lastText || '', approval: interactiveInput });
    }
    if (window.__mamAutoApprove === true && typeof window.__mamScanAutoApprove === 'function') {
      if (window.__mamScanAutoApprove() || (typeof window.__mamHasRecentAutoApprove === 'function' && window.__mamHasRecentAutoApprove())) {
        return JSON.stringify({ state: 'streaming', text: job.lastText || '' });
      }
    }
    const authPrompt = findAuthPrompt();
    if (authPrompt) {
      return JSON.stringify({ state: 'waiting_approval', text: job.lastText || '', approval: authPrompt });
    }
    const composerVal = activeComposer
      ? (activeComposer.value || activeComposer.innerText || '').trim()
      : '';
    const chatCol = resolveChatColumn(activeComposer);
    const composerBar = resolveComposerBar(activeComposer, chatCol);
    const colRect = (chatCol && chatCol !== document.body)
      ? chatCol.getBoundingClientRect()
      : (job.chatColRect || null);

    if (!domGenerating && composerBar && composerVal === '') {
      const barBtns = composerBar.querySelectorAll('button, [role="button"]');
      for (const b of barBtns) {
        if (!isInteractiveBtn(b) || overlapsSendBtn(b)) continue;
        const rectSvg = b.querySelector('svg rect');
        if (rectSvg && !b.querySelector('svg path, svg circle, svg line, svg polyline, svg polygon')) {
          const rRect = rectSvg.getBoundingClientRect();
          const rw = parseFloat(rectSvg.getAttribute('width') || '0') || rRect.width;
          const rh = parseFloat(rectSvg.getAttribute('height') || '0') || rRect.height;
          if (rw >= 6 && rw <= 20 && rh >= 6 && Math.abs(rw - rh) <= 2) {
            domGenerating = true;
            break;
          }
        }
      }
    }

    const busyRe = /Researching\s+\w+|Searching\s+for\b|Sedang\s+(?:mencari|menelusuri|membaca|mengurai|memuat|membuat|memproses|berpikir|bekerja)/gi;
    const curBodyBusyCount = ((document.body && document.body.innerText) ? (document.body.innerText.match(busyRe) || []).length : 0);
    if (curBodyBusyCount > (job.baselineBodyBusyCount || 0)) {
      domGenerating = true;
    }

    const extraWords = Array.isArray(adapter.transientStatusWords)
      ? adapter.transientStatusWords.map((w) => String(w || '').trim()).filter(Boolean)
      : [];
    const extraIdleRe = /^(?:Siaga|Terhubung|Dibaca|Pesan|Idle|Connected|Hark|Muse)$/i;
    let statusBusy = false;
    let progressText = '';
    const isIdleOnlyStatus = (s) => /^(?:(?:Muse|Hark|Siaga|Terhubung|Dibaca|Pesan|Idle|Connected)[….\s]*)+$/i.test((s || '').trim());
    const isTransientStatusText = (s) => {
      const t = (s || '').trim();
      if (!t) return false;
      if (extraWords.some((w) => t === w || t === ('Muse\n' + w) || t === ('Hark\n' + w))) {
        return true;
      }
      return /^(?:(?:Muse|Hark)[ \t\r\n]+(?:Sedang\s+\w+(?:\s+\w+){0,3}|Terhubung|Dibaca|Pesan|Thinking|Warming\s*up|Sending|Working|Searching|Researching|Replying|Retrieving|Loading|Idle|Connected)[….\s]*|(?:Muse|Hark)[ \t\r\n]*|(?:Sedang\s+memanaskan|Memanaskan|Siaga|Terhubung|Menghubungkan|Sedang\s+menghubungkan|Masih\s+mengirim|Mengirim|Bekerja|Berpikir|Sedang\s+berpikir|Mencari|Sedang\s+mencari|Menelusuri|Membalas|Menganalisis|Memproses|Membuat|Menyiapkan|Memuat|Menunggu|Dibaca|Pesan|Thinking|Warming\s*up|Sending|Working|Searching|Researching|Replying|Retrieving|Loading|Idle|Connected)[….\s]*)+$/i.test(t);
    };
    const isTransientProgressOnly = (txt) => {
      const s = (txt || '').trim();
      if (!s) return false;
      if (isTransientStatusText(s)) return !isIdleOnlyStatus(s);
      const lines = s.split(/\r?\n/).map((l) => l.trim().replace(/[….\s]+$/g, '')).filter(Boolean);
      if (lines.length === 0 || lines.length > 3 || s.length > 100) return false;
      return lines.every((l) =>
        /^(?:Muse|Hark|ChatGPT|Claude|Gemini|DeepSeek)$/i.test(l)
        || /^(?:Sedang|Mulai|Bersiap|Menyiapkan)\s+[^\n!?]{1,48}$/i.test(l)
        || /^(?:Mencari|Menelusuri|Berpikir|Menganalisis|Membaca|Mengurai|Membuka|Mengunduh|Mengekstrak|Menggabungkan|Menyusun|Memeriksa|Menunggu|Menerima|Mengambil|Menyinkronkan|Menulis|Menyimpan|Menjelajah|Merangkum|Membuat|Memproses|Menyiapkan|Memuat|Menghubungkan|Memanaskan|Memanggil|Menjalankan|Bekerja|Meneliti|Meninjau|Memverifikasi|Mengevaluasi|Merencanakan|Membandingkan)\b[^\n.!?]{0,60}$/i.test(l)
        || /^(?:Telah|Sudah)\s+(?:mencari|membaca|menelusuri|mengurai|menerima|mengambil|memuat|membuka|mengekstrak|menggabungkan|menjelajah|berpikir|memeriksa|meninjau)\b[^\n.!?]{0,50}$/i.test(l)
        || /^(?:Searching|Researching|Thinking|Analyzing|Reading|Browsing|Generating|Loading|Fetching|Parsing|Opening|Merging|Synthesizing|Processing|Preparing|Running|Calling|Executing|Working|Warming\s*up|Sending|Retrieving|Checking|Reviewing|Drafting|Writing|Planning|Summarizing|Verifying|Evaluating)\b[^\n.!?]{0,70}$/i.test(l)
      );
    };
    const escRe = (v) => v.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    const cleanChrome = (txt) => {
      let s = (txt || '')
        .replace(/(\r?\n\s*(Salin|Copy|Copy code|Regenerate|Buat ulang|Coba lagi|Retry|Share|Bagikan|Edit|Ubah|Like|Dislike)\s*)+$/gi, '')
        .trim();
      if (isTransientProgressOnly(s)) {
        statusBusy = true;
        if (!progressText) progressText = s;
        return '';
      }
      if (isTransientStatusText(s)) {
        if (!isIdleOnlyStatus(s) && !extraIdleRe.test(s)) statusBusy = true;
        return '';
      }
      const leadStatusRe = /^(?:(?:Muse|Hark)\s*\r?\n+|(?:Sedang\s+memanaskan|Memanaskan|Siaga|Masih\s+mengirim|Mengirim|Sedang\s+mencari|Mencari|Sedang\s+berpikir|Berpikir|Membaca|Mengurai|Memproses|Membuat|Sedang\s+[^\r\n.!?]{1,36}[….]?|(?:Telah|Sudah)\s+(?:mencari|membaca|menelusuri|mengurai)[^\r\n]{0,28}[….]?|Thinking[.\s]*|Searching[.\s]*|Reading[.\s]*|Thought for \d+s?)\s*\r?\n+)+/i;
      s = s.replace(leadStatusRe, '').trim();
      const leadSpeakerRe = /^(?:(?:Gemini|ChatGPT|Claude|DeepSeek|Grok|Kimi)\s*(?:berkata|said|says)\s*:?\s*\r?\n+|(?:Gemini|ChatGPT|Claude|DeepSeek|Grok|Kimi)\s*(?:berkata|said|says)\s*:\s*)+/i;
      s = s.replace(leadSpeakerRe, '').trim();
      if (/^(?:Gemini|ChatGPT|Claude|DeepSeek|Grok|Kimi)\s*(?:berkata|said|says)\s*:?$/i.test(s)) {
        return '';
      }
      const tailRe = /(?:(?:Muse|Hark)[ \t\r\n]+(?:Sedang\s+\w+(?:\s+\w+){0,3}|Terhubung|Dibaca|Pesan|Thinking|Warming\s*up|Sending|Working|Searching|Researching|Replying|Retrieving|Loading|Idle|Connected)(?:[ \t\r\n]+Pesan)?)+$|(?:\r?\n|\s|^)(?:Muse|Hark|Terhubung|Menghubungkan|Sedang\s+menghubungkan|Sedang\s+memanaskan|Memanaskan|Siaga|Masih\s+mengirim|Mengirim|Bekerja|Berpikir|Sedang\s+berpikir|Mencari|Sedang\s+mencari|Menelusuri|Membalas|Menganalisis|Memproses|Membuat|Menyiapkan|Memuat|Menunggu|Pesan|Hentikan|Kirim|Sending|Dibaca|Kirim\s+pesan\s+ke\s+Hark|Lampirkan\s+file|Mulai\s+dikte|Tambah\s+lampiran|Kirim\s+pesan|Bagikan\s+halaman|Opsi\s+lainnya|Go to Ideas|Customize your Feed|\d{1,2}:\d{2})$/i;
      for (let k = 0; k < 10; k++) {
        let next = s.replace(tailRe, '').trim();
        for (const ew of extraWords) {
          const ewRe = new RegExp('(?:\\r?\\n|\\s|^)(?:(?:Muse|Hark)\\s+)?' + escRe(ew) + '$', 'i');
          next = next.replace(ewRe, '').trim();
        }
        if (next === s) break;
        s = next;
      }
      if (isTransientProgressOnly(s)) {
        statusBusy = true;
        if (!progressText) progressText = s;
        return '';
      }
      if (isTransientStatusText(s)) {
        if (!isIdleOnlyStatus(s) && !extraIdleRe.test(s)) statusBusy = true;
        return '';
      }
      return s;
    };

    const normWs = (s) => (s || '').replace(/\s+/g, ' ').trim();
    const promptNorm = (job.promptText || '').trim();
    const promptNormWs = normWs(promptNorm);
    const isSameAsPrompt = (t) => {
      const s = (t || '').trim();
      if (!s) return true;
      if (s === promptNorm) return true;
      const nt = normWs(s);
      if (nt.length >= 12 && promptNormWs.includes(nt)) return true;
      if (job.promptHead && s.includes(job.promptHead) && s.length <= promptNorm.length + 120) return true;
      if (promptNorm.startsWith('[Persyaratan Tahap]') && s.startsWith('[Persyaratan Tahap]') && s.length <= promptNorm.length + 120) return true;
      if (job.promptNeedle && s === job.promptNeedle && s.length <= promptNorm.length + 12) return true;
      if ((s.includes('jangan ulangi judul tanda kurung siku di atas') || s.includes('jangan ulangi label protokol di atas') || s.includes('jangan ulangi tag protokol di atas')) && (s.includes('[Pertanyaan Saat Ini]') || s.includes('[Pertanyaan Pengguna]') || s.includes('[Pesan Obrolan Grup Saat Ini]'))) return true;
      return false;
    };

    let scopedList = null;
    const adapterListSels = Array.isArray(adapter.messageListSelectors) ? adapter.messageListSelectors : [];
    for (const sel of adapterListSels) {
      if (!sel || sel === 'main') continue;
      try {
        const el = chatCol.querySelector(sel);
        if (el && el.getBoundingClientRect().height > 10) { scopedList = el; break; }
      } catch (_) {}
    }
    if (!scopedList) {
      scopedList = chatCol.querySelector('[data-testid="message-list"], [data-testid*="chat-messages" i], [data-testid*="message-feed" i]');
    }
    const searchRoot = scopedList || chatCol;
    const isOutOfColBounds = (el) => {
      if (!colRect || colRect.width < 120 || !el || !el.getBoundingClientRect) return false;
      const r = el.getBoundingClientRect();
      if (r.width === 0 && r.height === 0) return false;
      return r.right < colRect.left - 16 || r.left > colRect.right + 16;
    };
    const nonMessageOverlaySel = '[role="dialog"], [role="alertdialog"], [aria-modal="true"], [data-testid*="avatar" i], [class*="avatar-edit" i], [class*="avatar-modal" i], [class*="avatar-crop" i], [class*="cropper" i], [class*="profile-card" i]';
    const isExcluded = (el) => Boolean(
      (composerBar && composerBar.contains(el))
      || (el.closest && el.closest('nav, aside, header, footer, form, ' + nonMessageOverlaySel))
      || isOutOfColBounds(el)
    );
    const isMessageWrapper = (el) => {
      const tid = (el.getAttribute('data-testid') || '').toLowerCase();
      if (/list|container|scroll|wrapper|feed|history|timestamp|time|date|header|footer|avatar|profile|dialog|modal|cropper/.test(tid)) return true;
      const nested = el.querySelectorAll('[data-message-author-role], [data-role], [data-testid="message-bubble"], [data-testid="message-text"], article').length;
      return nested > 1;
    };
    const extractCleanText = (rootNode, skipChrome) => {
      if (!rootNode) return '';
      const skipSel = skipChrome
        ? 'nav, aside, header, footer, form, button, script, style, time, svg, noscript, template, [hidden], [aria-hidden="true"], ' + nonMessageOverlaySel
        : 'script, style, time, svg, noscript, template, [hidden], [aria-hidden="true"], ' + nonMessageOverlaySel;
      const blockSel = 'p, div, li, tr, h1, h2, h3, h4, h5, h6, pre, blockquote, article, section';
      const parts = [];
      const seenAnchors = new WeakSet();
      let lastBlk = null;
      let lastRow = null;
      let lastCell = null;
      try {
        const walker = document.createTreeWalker(rootNode, 4);
        let n;
        while ((n = walker.nextNode())) {
          const v = n.nodeValue;
          if (!v || !v.trim()) continue;
          const p = n.parentElement;
          if (!p || (skipChrome && composerBar && composerBar.contains(p)) || (p.closest && p.closest(skipSel))) continue;
          if (skipChrome && isOutOfColBounds(p)) continue;
          const anchor = p.closest ? p.closest('a[href]') : null;
          if (anchor && rootNode.contains(anchor)) {
            const href = (anchor.href || anchor.getAttribute('href') || '').trim();
            if (/^https?:\/\//i.test(href)) {
              if (seenAnchors.has(anchor)) continue;
              seenAnchors.add(anchor);
              const rawLabel = (anchor.innerText || anchor.textContent || '').trim();
              const uniqLines = [];
              for (const ln of rawLabel.split(/\r?\n/)) {
                const s = ln.replace(/\s+/g, ' ').trim();
                if (s && !uniqLines.includes(s)) uniqLines.push(s);
              }
              const label = uniqLines.join(' · ').replace(/[\[\]]/g, '').trim();
              const outToken = (!label || label === href) ? href : ('[' + label + '](' + href + ')');
              const row = p.closest ? p.closest('tr') : null;
              const cell = p.closest ? p.closest('td, th') : null;
              const blk = (p.closest && p.closest(blockSel)) || anchor;
              if (parts.length > 0) {
                if (row && row === lastRow && cell && cell !== lastCell) parts.push(' | ');
                else if (blk !== lastBlk) parts.push('\n');
              }
              parts.push(outToken);
              lastBlk = blk;
              lastRow = row;
              lastCell = cell;
              continue;
            }
          }
          const row = p.closest ? p.closest('tr') : null;
          const cell = p.closest ? p.closest('td, th') : null;
          const blk = (p.closest && p.closest(blockSel)) || p;
          if (parts.length > 0) {
            if (row && row === lastRow && cell && cell !== lastCell) parts.push(' | ');
            else if (blk !== lastBlk) parts.push('\n');
          }
          parts.push(v.trim());
          lastBlk = blk;
          lastRow = row;
          lastCell = cell;
        }
      } catch (_) {}
      return parts.join('').replace(/\n{3,}/g, '\n\n').trim();
    };
    const getNodeText = (el) => {
      if (!el) return '';
      if (el.querySelector && el.querySelector('table, tr, a[href^="http://"], a[href^="https://"]')) {
        return extractCleanText(el, false);
      }
      const t = (el.innerText || '').trim();
      if (t) return t;
      return extractCleanText(el, false);
    };
    const stripTailLite = (raw) => {
      let s = (raw || '').trim();
      for (let k = 0; k < 6; k++) {
        const next = s.replace(/(?:\r?\n|\s|^)(?:\d{1,2}:\d{2}|Muse|Hark|Dibaca|Terkirim|Terhubung|Siaga|Salin|Copy)$/i, '').trim();
        if (next === s) break;
        s = next;
      }
      return s;
    };
    const isOldBaselineText = (t) => {
      const raw = (t || '').trim();
      if (!raw) return true;
      const stripped = stripTailLite(raw);
      const nt = normWs(stripped);
      if (!nt) return true;
      if (job.baselineExact && (job.baselineExact.has(raw) || job.baselineExact.has(stripped))) return true;
      if (job.baselineCleanSet && (job.baselineCleanSet.has(raw) || job.baselineCleanSet.has(stripped))) return true;
      if (job.baselineLines && (job.baselineLines.has(raw) || job.baselineLines.has(stripped))) return true;
      if (nt.length >= 4 && job.baselineMainNorm && job.baselineMainNorm.includes(nt)) return true;
      if (nt.length >= 60 && job.baselineMainNorm) {
        const head48 = nt.slice(0, 48);
        const tail48 = nt.slice(-48);
        if (job.baselineMainNorm.includes(head48) && job.baselineMainNorm.includes(tail48)) return true;
        const tLines = stripped.split(/\r?\n/).map((l) => normWs(l)).filter((l) => l.length >= 12);
        if (tLines.length >= 3) {
          let hits = 0;
          for (const ln of tLines) {
            if (job.baselineMainNorm.includes(ln)) hits++;
          }
          if (hits / tLines.length >= 0.7) return true;
        }
      }
      if (nt.length >= 24 && Array.isArray(job.baselineBlockNorms)) {
        for (const b of job.baselineBlockNorms) {
          if (b.includes(nt) || (nt.includes(b) && b.length >= nt.length * 0.75)) return true;
        }
      }
      return false;
    };
    const isBaselineNode = (el) => Boolean(el && job.baselineDomEls && job.baselineDomEls.has(el));
    const isAfterLastBaseline = (el) => Boolean(
      el
      && job.lastBaselineEl
      && job.lastBaselineEl.isConnected
      && el !== job.lastBaselineEl
      && !el.contains(job.lastBaselineEl)
      && !job.lastBaselineEl.contains(el)
      && (job.lastBaselineEl.compareDocumentPosition(el) & 4)
    );

    const adapterAsst = Array.isArray(adapter.assistantMessageSelectors) ? adapter.assistantMessageSelectors.filter(Boolean) : [];
    const baseMsgSelector = '[data-message-author-role], [data-role], [data-testid="message-bubble"], [data-testid="message-text"], [data-testid*="assistant" i], [data-testid*="response" i], [data-testid*="turn" i], article, [class*="markdown" i], [class*="prose" i]';
    const allNodesSelector = adapterAsst.length ? adapterAsst.join(', ') + ', ' + baseMsgSelector : baseMsgSelector;
    let rawNodeList = [];
    try { rawNodeList = Array.from(searchRoot.querySelectorAll(allNodesSelector)); } catch (_) { rawNodeList = Array.from(searchRoot.querySelectorAll(baseMsgSelector)); }
    const allNodes = rawNodeList.filter((el) => !isExcluded(el) && !isMessageWrapper(el) && isVisibleEl(el, 20, 12));

    const fullMain = extractCleanText(searchRoot, true);
    const endMarker = '(Jawab langsung "Pertanyaan Saat Ini", jangan ulangi judul tanda kurung siku di atas)';
    const markerIdx = fullMain.lastIndexOf(endMarker);
    const needleIdx = job.promptNeedle ? fullMain.lastIndexOf(job.promptNeedle) : -1;
    const curMarkerCount = fullMain ? (fullMain.split(endMarker).length - 1) : 0;
    const curNeedleCount = (fullMain && job.promptNeedle) ? (fullMain.split(job.promptNeedle).length - 1) : 0;
    const curHeadCount = (fullMain && job.promptHead) ? (fullMain.split(job.promptHead).length - 1) : 0;
    const hasNewMarker = curMarkerCount > (job.baselineMarkerCount || 0);
    const hasNewNeedle = curNeedleCount > (job.baselineNeedleCount || 0);
    const hasNewHead = curHeadCount > (job.baselineHeadCount || 0);
    const hasNewUserTurn = hasNewMarker || hasNewNeedle || hasNewHead;

    let userIdx = -1;
    const needleFull = job.promptNeedle || '';
    const needlePrefix = needleFull.length > 24 ? needleFull.slice(0, 24) : needleFull;
    const headFull = job.promptHead || '';
    const headPrefix = headFull.length > 24 ? headFull.slice(0, 24) : headFull;
    const matchesPromptSig = (txt) => Boolean(
      txt && (
        (needleFull && txt.includes(needleFull))
        || (needlePrefix.length >= 6 && txt.includes(needlePrefix))
        || (headFull && txt.includes(headFull))
        || (headPrefix.length >= 8 && txt.includes(headPrefix))
      )
    );
    if (needlePrefix || headPrefix || hasNewMarker) {
      for (let i = allNodes.length - 1; i >= 0; i--) {
        const el = allNodes[i];
        const rawT = getNodeText(el);
        if (!rawT) continue;
        if (isBaselineNode(el) && (!hasNewUserTurn || isOldBaselineText(rawT))) continue;
        if (matchesPromptSig(rawT) || (hasNewMarker && !isBaselineNode(el) && rawT.includes(endMarker))) {
          userIdx = i;
          break;
        }
      }
    }
    let userAnchorEl = userIdx >= 0 ? allNodes[userIdx] : null;
    if (!userAnchorEl && (needlePrefix || headPrefix || hasNewMarker)) {
      try {
        const walker = document.createTreeWalker(searchRoot, 4);
        let tNode;
        while ((tNode = walker.nextNode())) {
          const p = tNode.parentElement;
          if (!p || isExcluded(p)) continue;
          const v = (tNode.nodeValue || '').trim();
          if (!v) continue;
          if (isBaselineNode(p) && (!hasNewUserTurn || isOldBaselineText(v))) continue;
          if (matchesPromptSig(v) || (hasNewMarker && !isBaselineNode(p) && v.includes(endMarker))) {
            userAnchorEl = p;
          }
        }
      } catch (_) {}
    }

    let userTurnBox = userAnchorEl;
    if (userTurnBox) {
      const trivialSiblingRe = /^(?:\d{1,2}:\d{2}|👍|❤️|😂|🎉|Salin|Edit|Ubah|Coba lagi|Copy|Edit|Retry|Terkirim|Dibaca)$/i;
      let cur = userTurnBox.parentElement;
      while (cur && cur !== searchRoot && cur !== chatCol && cur !== document.body) {
        if (composerBar && cur.contains(composerBar)) break;
        if (job.lastBaselineEl && job.lastBaselineEl.isConnected && cur.contains(job.lastBaselineEl)) break;
        const ct = (cur.innerText || '').trim();
        if (ct.length > promptNorm.length + 120) break;
        let hasAssistantSibling = false;
        let seenBranch = false;
        for (const ch of cur.children) {
          if (ch === userTurnBox || ch.contains(userTurnBox)) {
            seenBranch = true;
            continue;
          }
          if (seenBranch) {
            const st = (ch.innerText || '').trim();
            if (st && !trivialSiblingRe.test(st)) {
              hasAssistantSibling = true;
              break;
            }
          }
        }
        if (hasAssistantSibling) break;
        userTurnBox = cur;
        cur = cur.parentElement;
      }
    }

    const extractAfterUserTurn = (rootNode, turnBox) => {
      if (!rootNode || !turnBox) return { text: '', hasFreshDom: false };
      const skipSel = 'nav, aside, header, footer, form, button, script, style, time, svg, noscript, template, [hidden], [aria-hidden="true"], ' + nonMessageOverlaySel;
      const blockSel = 'p, div, li, tr, h1, h2, h3, h4, h5, h6, pre, blockquote, article, section';
      const parts = [];
      let hasFreshDom = false;
      let lastBlk = null;
      let lastRow = null;
      let lastCell = null;
      try {
        const walker = document.createTreeWalker(rootNode, 4);
        let n;
        while ((n = walker.nextNode())) {
          const v = n.nodeValue;
          if (!v || !v.trim()) continue;
          const p = n.parentElement;
          if (!p || (composerBar && composerBar.contains(p)) || (p.closest && p.closest(skipSel))) continue;
          if (turnBox === p || turnBox.contains(p) || (turnBox.compareDocumentPosition(p) & 4) === 0) continue;
          if (isBaselineNode(p) && job.lastBaselineEl && job.lastBaselineEl.isConnected && (job.lastBaselineEl.compareDocumentPosition(p) & 4) === 0) continue;
          if (isOutOfColBounds(p) || !isVisibleEl(p, 1, 1)) continue;
          if (!isBaselineNode(p)) hasFreshDom = true;
          const row = p.closest ? p.closest('tr') : null;
          const cell = p.closest ? p.closest('td, th') : null;
          const blk = (p.closest && p.closest(blockSel)) || p;
          if (parts.length > 0) {
            if (row && row === lastRow && cell && cell !== lastCell) parts.push(' | ');
            else if (blk !== lastBlk) parts.push('\n');
          }
          parts.push(v.trim());
          lastBlk = blk;
          lastRow = row;
          lastCell = cell;
        }
      } catch (_) {}
      return { text: parts.join('').replace(/\n{3,}/g, '\n\n').trim(), hasFreshDom };
    };

    const isBeforeUserAnchor = (el) => {
      const ref = userTurnBox || userAnchorEl;
      if (!ref || !el) return false;
      if (el === ref || el.contains(ref) || ref.contains(el)) return true;
      return (ref.compareDocumentPosition(el) & 4) === 0;
    };

    const sentIntoDom = Boolean(userTurnBox) || userIdx >= 0 || hasNewUserTurn || allNodes.length > (job.baselineCount || 0);
    const stillUnsent = !sentIntoDom && composerVal.length >= Math.min(20, promptNorm.length) && composerVal === promptNorm;

    const now = Date.now();
    const isAsyncAgent = Boolean(adapter.asyncAgent);
    const netState = window.__mamNet;
    const apiPats = Array.isArray(adapter.chatApiPatterns)
      ? adapter.chatApiPatterns.map((p) => String(p || '').toLowerCase()).filter(Boolean)
      : [];
    const netEntries = (netState && Array.isArray(netState.entries))
      ? netState.entries.filter((e) => e && e.id > (job.netStartSeq || 0))
      : [];
    const relevantNet = netEntries.filter((e) => {
      const u = (e.url || '').toLowerCase();
      const patMatch = apiPats.length ? apiPats.some((p) => u.includes(p)) : false;
      return e.method === 'POST' || e.isStream || patMatch;
    });
    const poolNet = relevantNet.filter((e) => e.method === 'POST' || e.isStream);
    const activePostStream = poolNet.some((e) => (e.method === 'POST' || (e.isStream && !isAsyncAgent)) && !e.done && (now - (e.updatedAt || e.startedAt || 0)) < 12000);
    const activePushStream = !isAsyncAgent && Boolean(netState && ((netState.wsLastAt > (job.netStartAt || 0) && now - netState.wsLastAt < 4000) || (netState.esLastAt > (job.netStartAt || 0) && now - netState.esLastAt < 4000)));
    const netGenerating = activePostStream || activePushStream;

    let candidateText = '';
    if (!stillUnsent) {
      const confirmedNewTurn = Boolean(userTurnBox) && (!isBaselineNode(userTurnBox) || hasNewUserTurn);
      if (confirmedNewTurn) {
        const afterRes = extractAfterUserTurn(searchRoot, userTurnBox);
        const afterDom = cleanChrome(afterRes.text);
        if (afterDom && !isSameAsPrompt(afterDom)) {
          if (!isOldBaselineText(afterDom) || (afterRes.hasFreshDom && afterDom.length <= 80)) {
            candidateText = afterDom;
          }
        }
      }

      if (!candidateText && (confirmedNewTurn || hasNewUserTurn || allNodes.length > (job.baselineCount || 0))) {
        const baseAsstSelector = '[data-message-author-role="assistant"], [data-role="assistant"], [data-testid*="assistant" i]';
        const assistantSelector = adapterAsst.length ? adapterAsst.join(', ') + ', ' + baseAsstSelector : baseAsstSelector;
        let rawAsstNodes = [];
        try { rawAsstNodes = Array.from(searchRoot.querySelectorAll(assistantSelector)); } catch (_) { rawAsstNodes = Array.from(searchRoot.querySelectorAll(baseAsstSelector)); }
        const assistantNodes = rawAsstNodes.filter((el) => !isExcluded(el) && !isMessageWrapper(el) && isVisibleEl(el, 20, 12));
        const collectedAsst = [];
        for (let i = 0; i < assistantNodes.length; i++) {
          const node = assistantNodes[i];
          if (isBeforeUserAnchor(node)) continue;
          if (job.baselineEls && job.baselineEls.has(node)) continue;
          if (isBaselineNode(node) && isOldBaselineText(cleanChrome(getNodeText(node)))) continue;
          if (!userTurnBox && job.lastBaselineEl && job.lastBaselineEl.isConnected && !isAfterLastBaseline(node)) continue;
          if (assistantNodes.some((other) => other !== node && other.contains(node))) continue;
          const t = cleanChrome(getNodeText(node));
          if (!t || isSameAsPrompt(t)) continue;
          const allowShortRepeat = confirmedNewTurn && !isBaselineNode(node) && t.length <= 80;
          if (!allowShortRepeat && isOldBaselineText(t)) continue;
          collectedAsst.push(t);
        }
        if (collectedAsst.length > 0) {
          candidateText = userTurnBox ? collectedAsst.join('\n\n') : collectedAsst[collectedAsst.length - 1];
        }
      }

      if (!candidateText && !userTurnBox && (hasNewUserTurn || allNodes.length > (job.baselineCount || 0))) {
        for (let i = allNodes.length - 1; i >= 0; i--) {
          if (i < (job.baselineCount || 0)) continue;
          const el = allNodes[i];
          if (job.baselineEls && job.baselineEls.has(el)) continue;
          if (isBaselineNode(el)) continue;
          if (job.lastBaselineEl && job.lastBaselineEl.isConnected && !isAfterLastBaseline(el)) continue;
          if (el.getAttribute('data-message-author-role') === 'user' || el.getAttribute('data-role') === 'user') continue;
          const rawElText = getNodeText(el);
          if (!rawElText || matchesPromptSig(rawElText)) continue;
          if (job.baselineSet && job.baselineSet.has(rawElText.slice(0, 220))) continue;
          let t = rawElText;
          if (t.startsWith(promptNorm)) t = t.slice(promptNorm.length).trim();
          t = cleanChrome(t);
          if (!t || isSameAsPrompt(t) || isOldBaselineText(t)) continue;
          candidateText = t;
          break;
        }
      }

      if (!candidateText) {
        let sliceStart = -1;
        if (hasNewMarker && markerIdx >= 0) {
          sliceStart = markerIdx + endMarker.length;
        } else if (hasNewNeedle && needleIdx >= 0) {
          sliceStart = needleIdx + job.promptNeedle.length;
        }
        if (sliceStart >= 0) {
          const after = cleanChrome(fullMain.slice(sliceStart));
          if (after && !isSameAsPrompt(after) && !isOldBaselineText(after)) candidateText = after;
        }
      }

      if (!candidateText) {
        for (let i = poolNet.length - 1; i >= 0; i--) {
          const nt = cleanChrome((poolNet[i].text || '').trim());
          if (nt && !isSameAsPrompt(nt) && !isOldBaselineText(nt)) {
            candidateText = nt;
            break;
          }
        }
        if (!candidateText && netState && netState.esLastAt > (job.netStartAt || 0) && netState.esText) {
          const est = cleanChrome(netState.esText);
          if (est && !isSameAsPrompt(est) && !isOldBaselineText(est)) candidateText = est;
        }
      }
    }

    const cleanupJob = () => {
      if (job && job.observer) {
        try { job.observer.disconnect(); } catch (_) {}
      }
      delete window.__mamGroupJobs[jobId];
    };

    if (statusBusy) {
      domGenerating = true;
    }
    const isGenerating = domGenerating || netGenerating;

    if (candidateText && candidateText !== job.lastText) {
      job.lastText = candidateText;
      job.lastChangedAt = now;
    }

    const stableMs = now - (job.lastChangedAt || job.startedAt);
    const elapsedMs = now - job.startedAt;
    const recentDomMut = Boolean(job.lastDomMutAt && (now - job.lastDomMutAt) < (isAsyncAgent ? 2500 : 1200));
    const effectiveGenerating = isGenerating || recentDomMut;

    if (job.lastText) {
      const trimmedLines = job.lastText.trim().split(/\r?\n/).map((l) => l.trim()).filter(Boolean);
      const lastLine = trimmedLines.length ? trimmedLines[trimmedLines.length - 1] : '';
      const looksIncomplete =
        (job.lastText.length < 24 && !/[.!?]$/.test(job.lastText))
        || /(?:[:\-—*•]|^(?:#{1,6}\s+|\d+\.\s*)[^\n.!?]{1,28})$/.test(lastLine);
      const neededStableMs = isAsyncAgent
        ? (looksIncomplete ? 9000 : (job.lastText.length < 40 ? 6000 : 4500))
        : (looksIncomplete ? 3600 : (job.lastText.length < 24 ? 1800 : 1400));
      const quietFallbackMs = Math.max(neededStableMs + 1500, isAsyncAgent ? 7500 : 4200);
      const noDomFallbackMs = Math.max(neededStableMs + 2000, isAsyncAgent ? 9000 : 4800);
      const hardStableCapMs = isAsyncAgent ? 30000 : 22000;
      if (
        (!effectiveGenerating && stableMs >= neededStableMs)
        || (!isGenerating && stableMs >= quietFallbackMs)
        || (!domGenerating && !recentDomMut && stableMs >= noDomFallbackMs)
        || stableMs >= hardStableCapMs
      ) {
        const extractMediaAfterUserTurn = () => {
          const refEl = userTurnBox || userAnchorEl || (job.lastBaselineEl && job.lastBaselineEl.isConnected ? job.lastBaselineEl : null);
          const root = searchRoot || document.body;
          const items = [];
          const seen = new Set();
          const isAfterRef = (el) => {
            if (!refEl || !refEl.isConnected) return !isBaselineNode(el);
            if (el === refEl || refEl.contains(el) || el.contains(refEl)) return false;
            return Boolean(refEl.compareDocumentPosition(el) & 4);
          };
          const skipMediaEl = (el) => {
            if (!el || !el.isConnected) return true;
            if (composerBar && composerBar.contains(el)) return true;
            if (el.closest && el.closest('nav, aside, header, footer')) return true;
            return false;
          };
          const extMediaRe = /\.(png|jpe?g|webp|gif|bmp|svg|avif|mp4|webm|mov|m4v|mp3|wav|ogg|m4a|txt|md|markdown|pdf|docx?|xlsx?|pptx?|csv|tsv|json|xml|ya?ml|log|html?|py|rs|tsx?|jsx?|sql|sh|zip|tar|gz|7z|rar)(?:[?#]|$)/i;
          const docExtRe = /\.(txt|md|markdown|pdf|docx?|xlsx?|pptx?|csv|tsv|json|xml|ya?ml|log|html?|py|rs|tsx?|jsx?|sql|sh)$/i;
          const imgExtRe = /\.(png|jpe?g|webp|gif|bmp|svg|avif)(?:[?#]|$)/i;
          const vidExtRe = /\.(mp4|webm|mov|m4v)(?:[?#]|$)/i;
          const audExtRe = /\.(mp3|wav|ogg|m4a)(?:[?#]|$)/i;
          const pushItem = (kind, url, mimeType, name) => {
            if (!url || seen.has(url) || items.length >= 12) return;
            if (!/^(?:https?:|data:|blob:)/i.test(url)) return;
            seen.add(url);
            items.push({ kind, url, mimeType: mimeType || null, name: name || null });
          };
          try {
            for (const img of root.querySelectorAll('img')) {
              if (skipMediaEl(img) || !isAfterRef(img)) continue;
              const r = img.getBoundingClientRect();
              if (r.width < 64 && r.height < 64) continue;
              const alt = (img.getAttribute('alt') || '').trim();
              if (/avatar|foto\s*profil|logo|icon/i.test(alt)) continue;
              let src = (img.currentSrc || img.src || '').trim();
              if (!src) continue;
              if (src.startsWith('blob:') && img.complete && img.naturalWidth > 0 && img.naturalHeight > 0) {
                try {
                  const maxSide = 1600;
                  const scale = Math.min(1, maxSide / Math.max(img.naturalWidth, img.naturalHeight));
                  const w = Math.max(1, Math.round(img.naturalWidth * scale));
                  const h = Math.max(1, Math.round(img.naturalHeight * scale));
                  const c = document.createElement('canvas');
                  c.width = w;
                  c.height = h;
                  const ctx = c.getContext('2d');
                  if (ctx) {
                    ctx.drawImage(img, 0, 0, w, h);
                    src = (w * h > 800000) ? c.toDataURL('image/jpeg', 0.92) : c.toDataURL('image/png');
                  }
                } catch (_) {}
              }
              if (src.startsWith('blob:')) continue;
              pushItem('image', src, null, alt || null);
            }
            for (const vid of root.querySelectorAll('video')) {
              if (skipMediaEl(vid) || !isAfterRef(vid)) continue;
              const srcEl = vid.querySelector('source');
              const src = (vid.currentSrc || vid.src || (srcEl && srcEl.src) || '').trim();
              if (!src || src.startsWith('blob:')) continue;
              pushItem('video', src, (srcEl && srcEl.getAttribute('type')) || 'video/mp4', null);
            }
            for (const aud of root.querySelectorAll('audio')) {
              if (skipMediaEl(aud) || !isAfterRef(aud)) continue;
              const srcEl = aud.querySelector('source');
              const src = (aud.currentSrc || aud.src || (srcEl && srcEl.src) || '').trim();
              if (!src || src.startsWith('blob:')) continue;
              pushItem('audio', src, (srcEl && srcEl.getAttribute('type')) || 'audio/mpeg', null);
            }
            for (const a of root.querySelectorAll('a[href]')) {
              if (skipMediaEl(a) || !isAfterRef(a)) continue;
              const href = (a.href || '').trim();
              if (!href || href.startsWith('blob:') || !/^https?:/i.test(href)) continue;
              const dlName = (a.getAttribute('download') || '').trim();
              const linkTxt = (a.innerText || '').trim();
              const label = dlName || linkTxt || '';
              const isDlUrl = /\/download|attachment|download=1|download=true/i.test(href);
              if (!dlName && !extMediaRe.test(href) && !extMediaRe.test(label) && !isDlUrl) continue;
              const probe = (href + ' ' + label).toLowerCase();
              const kind = vidExtRe.test(probe)
                ? 'video'
                : audExtRe.test(probe)
                  ? 'audio'
                  : imgExtRe.test(probe)
                    ? 'image'
                    : docExtRe.test(probe)
                      ? 'document'
                      : 'file';
              pushItem(kind, href, null, label ? label.slice(0, 120) : null);
            }
          } catch (_) {}
          return items;
        };
        const media = extractMediaAfterUserTurn();
        cleanupJob();
        return JSON.stringify({ state: 'done', text: job.lastText, media });
      }
      return JSON.stringify({ state: 'streaming', text: job.lastText, transient: false });
    }

    const okPost = [...relevantNet].reverse().find((e) => e.method === 'POST' && e.status >= 200 && e.status < 300);
    const fatalChatNet = [...relevantNet].reverse().find((e) => e.status === 401 || e.status === 403 || e.status === 429 || (e.method === 'POST' && e.status >= 400));
    if (!isGenerating && fatalChatNet && (now - (fatalChatNet.updatedAt || fatalChatNet.startedAt)) >= 2500) {
      cleanupJob();
      const msg = (fatalChatNet.status === 401 || fatalChatNet.status === 403)
        ? ('Autentikasi situs tujuan kedaluwarsa (HTTP ' + fatalChatNet.status + '), silakan buka halaman akun ini untuk login ulang')
        : fatalChatNet.status === 429
          ? 'Batas laju situs tujuan tercapai (HTTP 429), silakan klik coba lagi nanti'
          : ('Kesalahan API tujuan (HTTP ' + fatalChatNet.status + (fatalChatNet.errorSnippet ? ': ' + fatalChatNet.errorSnippet : '') + ')');
      return JSON.stringify({ state: 'error', text: '', error: msg });
    }

    const stuckStillSending = Boolean(progressText && /masih mengirim|still sending/i.test(progressText) && elapsedMs >= 15000);
    if (stuckStillSending) {
      cleanupJob();
      return JSON.stringify({ state: 'stalled_retry', text: '' });
    }

    const bodyHead = ((document.body && document.body.innerText) || '').slice(0, 900);
    const isWarmingUp = /(?:Sedang\s+memanaskan|Memanaskan|Sedang\s+menghubungkan|Menghubungkan|Menghubungkan\s+ulang|Memulai|Menginisialisasi|Warming up|Connecting|Reconnecting|Starting)/i.test(bodyHead);
    const detectDisabledSendBtn = () => {
      if (!activeComposer) return false;
      const scopes = [];
      const form = activeComposer.closest && activeComposer.closest('form');
      if (form) scopes.push(form);
      if (composerBar && !scopes.includes(composerBar)) scopes.push(composerBar);
      let cur = activeComposer.parentElement;
      for (let d = 0; cur && d < 5; d++) {
        if (!scopes.includes(cur)) scopes.push(cur);
        cur = cur.parentElement;
      }
      const isDisabledMatched = (b) => {
        if (!b || !b.isConnected) return false;
        if (!b.disabled && b.getAttribute('aria-disabled') !== 'true') return false;
        const label = ((b.getAttribute('aria-label') || '') + ' ' + (b.getAttribute('title') || '') + ' ' + (b.getAttribute('data-testid') || '') + ' ' + (b.innerText || '')).trim().toLowerCase();
        if (/stop|hentikan|attach|upload|voice|mic|record|menu|unggah|lampir|suara|rekam|dikte|dictat|model/.test(label)) return false;
        return true;
      };
      const adapterSendSels = Array.isArray(adapter.sendButtonSelectors) ? adapter.sendButtonSelectors : [];
      for (const sel of adapterSendSels) {
        if (!sel) continue;
        for (const scope of scopes) {
          try {
            for (const b of scope.querySelectorAll(sel)) {
              if (isDisabledMatched(b)) return true;
            }
          } catch (_) {}
        }
      }
      for (const scope of scopes) {
        for (const b of scope.querySelectorAll('button, [role="button"]')) {
          if (!isDisabledMatched(b)) continue;
          const label = ((b.getAttribute('aria-label') || '') + ' ' + (b.getAttribute('title') || '') + ' ' + (b.getAttribute('data-testid') || '') + ' ' + (b.innerText || '')).trim().toLowerCase();
          if (b.getAttribute('type') === 'submit' || /send|submit|kirim|ajukan/.test(label)) return true;
        }
      }
      return false;
    };
    const hasDisabledSendBtn = stillUnsent && detectDisabledSendBtn();

    if (isAsyncAgent && !job.lastText && !progressText && sentIntoDom && elapsedMs >= 7000) {
      progressText = okPost
        ? ('Server telah menerima (HTTP ' + okPost.status + '), menunggu balasan asinkron…')
        : 'Pesan telah dikirim, menunggu respons server…';
    }

    const timedOut = stillUnsent
      ? (elapsedMs >= (isAsyncAgent ? ((isWarmingUp || hasDisabledSendBtn) ? 55000 : 35000) : 20000))
      : isAsyncAgent
        ? (elapsedMs >= 95000)
        : (!isGenerating && elapsedMs >= 65000);
    if (timedOut) {
      cleanupJob();
      const waitedSec = Math.round(elapsedMs / 1000);
      const msg = stillUnsent
        ? 'Pesan telah diisi tetapi gagal memicu pengiriman otomatis, silakan periksa kotak input di halaman akun ini'
        : okPost
          ? ('Server telah menerima pesan (HTTP ' + okPost.status + ', telah menunggu ' + waitedSec + ' detik), tetapi belum ada balasan (server mungkin melewati secara diam-diam atau koneksi panjang terputus), silakan periksa atau coba lagi manual')
          : (!sentIntoDom && !relevantNet.some((e) => e.method === 'POST'))
            ? 'Tidak terdeteksi permintaan pengiriman yang keluar, silakan periksa status login atau jaringan akun ini lalu coba lagi'
            : ('Tidak terdeteksi balasan baru setelah mengirim (telah menunggu ' + waitedSec + ' detik), silakan periksa atau coba lagi manual');
      return JSON.stringify({ state: 'error', text: '', error: msg });
    }

    return JSON.stringify({ state: 'streaming', text: progressText, transient: Boolean(progressText) });
  } catch (err) {
    return JSON.stringify({ state: 'error', text: '', error: String(err) });
  }
})()"#
    .replace("__ADAPTER__", &adapter_json)
    .replace("__JOB_ID__", &job_json)
}

#[cfg(desktop)]
pub(super) fn build_webview_interaction_js(
  kind: &str,
  decision: &str,
  input_text: Option<&str>,
) -> String {
  let kind_json = serde_json::to_string(kind).unwrap_or_else(|_| "\"\"".to_string());
  let decision_json = serde_json::to_string(decision).unwrap_or_else(|_| "\"\"".to_string());
  let input_json = serde_json::to_string(input_text.unwrap_or("")).unwrap_or_else(|_| "\"\"".to_string());
  r#"(() => {
  try {
    const kind = __KIND__;
    const decision = __DECISION__;
    const inputText = __INPUT__;
    const isVisibleEl = (el) => {
      if (!el || !el.isConnected) return false;
      const r = el.getBoundingClientRect();
      return r.width >= 16 && r.height >= 12;
    };
    if (kind === 'webview_input') {
      const secretRe = /sandi|kata\s*sandi|sudo|password|passphrase|kode\s*verifikasi|otp|2fa|pin|token|kunci\s*rahasia/i;
      const inputs = Array.from(document.querySelectorAll('input')).filter((inp) => {
        if (inp.disabled || inp.readOnly || !isVisibleEl(inp)) return false;
        if (inp.closest && inp.closest('nav, aside, header')) return false;
        const t = (inp.type || 'text').toLowerCase();
        if (t === 'password') return true;
        if (!['text', 'number', 'tel'].includes(t)) return false;
        const ph = (inp.getAttribute('placeholder') || inp.getAttribute('aria-label') || inp.getAttribute('name') || '');
        const box = (inp.closest('[role="dialog"], form, [class*="modal" i], [class*="dialog" i], [class*="prompt" i]') || inp.parentElement);
        return secretRe.test(ph) || secretRe.test((box && box.innerText) || '');
      });
      const target = inputs[0];
      if (!target) return JSON.stringify({ ok: false, reason: 'input_not_found' });
      const setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value')?.set;
      if (setter) setter.call(target, inputText);
      else target.value = inputText;
      target.dispatchEvent(new Event('input', { bubbles: true }));
      target.dispatchEvent(new Event('change', { bubbles: true }));
      const container = (target.closest('[role="dialog"], [role="alertdialog"], form, [class*="modal" i], [class*="dialog" i], [class*="card" i]') || target.parentElement);
      const btns = container ? Array.from(container.querySelectorAll('button, [role="button"], input[type="submit"]')).filter(isVisibleEl) : [];
      const submitBtn = btns.find((b) => {
        const lbl = ((b.innerText || b.value || b.getAttribute('aria-label') || '') + '').trim();
        return /^(OK|Konfirmasi|Kirim|Lanjutkan|Verifikasi|Selesai|Allow|Submit|Confirm|Continue|Verify|Enter)$/i.test(lbl) || b.type === 'submit';
      }) || btns[btns.length - 1];
      if (submitBtn) {
        submitBtn.click();
      } else if (target.form && typeof target.form.requestSubmit === 'function') {
        target.form.requestSubmit();
      } else {
        target.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', code: 'Enter', keyCode: 13, bubbles: true }));
        target.dispatchEvent(new KeyboardEvent('keyup', { key: 'Enter', code: 'Enter', keyCode: 13, bubbles: true }));
      }
      return JSON.stringify({ ok: true });
    }
    const wantLabel = decision.startsWith('click:') ? decision.slice(6).trim() : decision;
    const isDeny = /deny|reject|cancel|tolak|batal/i.test(wantLabel);
    const allowRe = /^(izinkan|selalu izinkan|izinkan kali ini|setujui|konfirmasi izin|setuju|lanjutkan|konfirmasi|allow|allow once|always allow|approve|authorize|confirm|continue)$/i;
    const denyRe = /^(tolak|batal|tidak setuju|deny|reject|cancel|decline)$/i;
    const containers = document.querySelectorAll('[role="dialog"], [role="alertdialog"], [aria-modal="true"], dialog, [class*="permission" i], [class*="approval" i], [class*="authorize" i], [class*="consent" i]');
    const candidates = [];
    for (const box of containers) {
      if (!isVisibleEl(box)) continue;
      for (const b of box.querySelectorAll('button, [role="button"]')) {
        if (isVisibleEl(b) && !b.disabled) candidates.push(b);
      }
    }
    const exact = candidates.find((b) => ((b.innerText || b.getAttribute('aria-label') || '') + '').trim() === wantLabel);
    const fallback = candidates.find((b) => (isDeny ? denyRe : allowRe).test(((b.innerText || b.getAttribute('aria-label') || '') + '').trim()));
    const btn = exact || fallback;
    if (!btn) return JSON.stringify({ ok: false, reason: 'button_not_found' });
    btn.click();
    return JSON.stringify({ ok: true });
  } catch (err) {
    return JSON.stringify({ ok: false, error: String(err) });
  }
})()"#
    .replace("__KIND__", &kind_json)
    .replace("__DECISION__", &decision_json)
    .replace("__INPUT__", &input_json)
}

#[cfg(desktop)]
pub(super) fn build_group_sync_latest_js(
  adapter: &SiteAdapterConfig,
  raw_user_content: &str,
  match_original: bool,
) -> String {
  let adapter_json = serde_json::to_string(adapter).unwrap_or_else(|_| "{}".to_string());
  let query_json = serde_json::to_string(raw_user_content).unwrap_or_else(|_| "\"\"".to_string());
  r#"(() => {
  try {
    const adapter = __ADAPTER__;
    const rawUserContent = __QUERY__;
    const matchOriginal = __MATCH_ORIGINAL__;
    const endMarker = '(Jawab langsung "Pertanyaan Saat Ini", jangan ulangi judul tanda kurung siku di atas)';

    const isVisibleEl = (el, minW = 16, minH = 12) => {
      if (!el || !el.isConnected) return false;
      const r = el.getBoundingClientRect();
      if (r.width < minW || r.height < minH) return false;
      let cur = el;
      for (let d = 0; cur && cur.nodeType === 1 && d < 8; d++) {
        try {
          const st = getComputedStyle(cur);
          if (st.display === 'none' || st.visibility === 'hidden') return false;
          const op = parseFloat(st.opacity);
          if (!Number.isNaN(op) && op < 0.05) return false;
        } catch (_) {}
        cur = cur.parentElement;
      }
      return true;
    };

    const resolveActiveComposer = () => {
      const compSels = Array.isArray(adapter.composerSelectors) ? adapter.composerSelectors : [];
      for (const sel of compSels) {
        if (!sel) continue;
        try {
          const list = Array.from(document.querySelectorAll(sel)).filter((el) => isVisibleEl(el, 80, 16));
          if (list.length > 0) {
            list.sort((a, b) => b.getBoundingClientRect().bottom - a.getBoundingClientRect().bottom);
            return list[0];
          }
        } catch (_) {}
      }
      const fallback = Array.from(document.querySelectorAll('textarea, [contenteditable="true"], [role="textbox"]'))
        .filter((el) => isVisibleEl(el, 100, 16));
      fallback.sort((a, b) => b.getBoundingClientRect().bottom - a.getBoundingClientRect().bottom);
      return fallback[0] || null;
    };
    const resolveChatColumn = (comp) => {
      const winH = window.innerHeight || document.documentElement.clientHeight || 800;
      if (comp && comp.isConnected) {
        let cur = comp.parentElement;
        while (cur && cur !== document.body && cur !== document.documentElement) {
          const r = cur.getBoundingClientRect();
          if (r.height >= winH * 0.5 && r.width >= 220) {
            return cur;
          }
          cur = cur.parentElement;
        }
      }
      return document.querySelector('main, [role="main"]') || document.body;
    };
    const resolveComposerBar = (comp, col) => {
      const winH = window.innerHeight || document.documentElement.clientHeight || 800;
      if (!comp || !comp.isConnected) return null;
      let bar = comp;
      let cur = comp.parentElement;
      while (cur && cur !== col && cur !== document.body) {
        const r = cur.getBoundingClientRect();
        if (r.height >= winH * 0.36) break;
        bar = cur;
        cur = cur.parentElement;
      }
      return bar;
    };

    const activeComposer = resolveActiveComposer();
    const chatCol = resolveChatColumn(activeComposer);
    const composerBar = resolveComposerBar(activeComposer, chatCol);
    const colRect = (chatCol && chatCol !== document.body) ? chatCol.getBoundingClientRect() : null;

    let scopedList = null;
    const adapterListSels = Array.isArray(adapter.messageListSelectors) ? adapter.messageListSelectors : [];
    for (const sel of adapterListSels) {
      if (!sel || sel === 'main') continue;
      try {
        const el = chatCol.querySelector(sel);
        if (el && el.getBoundingClientRect().height > 10) { scopedList = el; break; }
      } catch (_) {}
    }
    if (!scopedList) {
      scopedList = chatCol.querySelector('[data-testid="message-list"], [data-testid*="chat-messages" i], [data-testid*="message-feed" i]');
    }
    const searchRoot = scopedList || chatCol;
    const isOutOfColBounds = (el) => {
      if (!colRect || colRect.width < 120 || !el || !el.getBoundingClientRect) return false;
      const r = el.getBoundingClientRect();
      if (r.width === 0 && r.height === 0) return false;
      return r.right < colRect.left - 16 || r.left > colRect.right + 16;
    };
    const nonMessageOverlaySel = '[role="dialog"], [role="alertdialog"], [aria-modal="true"], [data-testid*="avatar" i], [class*="avatar-edit" i], [class*="avatar-modal" i], [class*="avatar-crop" i], [class*="cropper" i], [class*="profile-card" i]';
    const isExcluded = (el) => Boolean(
      (composerBar && composerBar.contains(el))
      || (el.closest && el.closest('nav, aside, header, footer, form, ' + nonMessageOverlaySel))
      || isOutOfColBounds(el)
    );
    const isMessageWrapper = (el) => {
      const tid = (el.getAttribute('data-testid') || '').toLowerCase();
      if (/list|container|scroll|wrapper|feed|history|timestamp|time|date|header|footer|avatar|profile|dialog|modal|cropper/.test(tid)) return true;
      const nested = el.querySelectorAll('[data-message-author-role], [data-role], [data-testid="message-bubble"], [data-testid="message-text"], article').length;
      return nested > 1;
    };
    const extractCleanText = (rootNode, skipChrome) => {
      if (!rootNode) return '';
      const skipSel = skipChrome
        ? 'nav, aside, header, footer, form, button, script, style, time, svg, noscript, template, [hidden], [aria-hidden="true"], ' + nonMessageOverlaySel
        : 'script, style, time, svg, noscript, template, [hidden], [aria-hidden="true"], ' + nonMessageOverlaySel;
      const blockSel = 'p, div, li, tr, h1, h2, h3, h4, h5, h6, pre, blockquote, article, section';
      const parts = [];
      const seenAnchors = new WeakSet();
      let lastBlk = null;
      let lastRow = null;
      let lastCell = null;
      try {
        const walker = document.createTreeWalker(rootNode, 4);
        let n;
        while ((n = walker.nextNode())) {
          const v = n.nodeValue;
          if (!v || !v.trim()) continue;
          const p = n.parentElement;
          if (!p || (skipChrome && composerBar && composerBar.contains(p)) || (p.closest && p.closest(skipSel))) continue;
          if (skipChrome && isOutOfColBounds(p)) continue;
          const anchor = p.closest ? p.closest('a[href]') : null;
          if (anchor && rootNode.contains(anchor)) {
            const href = (anchor.href || anchor.getAttribute('href') || '').trim();
            if (/^https?:\/\//i.test(href)) {
              if (seenAnchors.has(anchor)) continue;
              seenAnchors.add(anchor);
              const rawLabel = (anchor.innerText || anchor.textContent || '').trim();
              const uniqLines = [];
              for (const ln of rawLabel.split(/\r?\n/)) {
                const s = ln.replace(/\s+/g, ' ').trim();
                if (s && !uniqLines.includes(s)) uniqLines.push(s);
              }
              const label = uniqLines.join(' · ').replace(/[\[\]]/g, '').trim();
              const outToken = (!label || label === href) ? href : ('[' + label + '](' + href + ')');
              const row = p.closest ? p.closest('tr') : null;
              const cell = p.closest ? p.closest('td, th') : null;
              const blk = (p.closest && p.closest(blockSel)) || anchor;
              if (parts.length > 0) {
                if (row && row === lastRow && cell && cell !== lastCell) parts.push(' | ');
                else if (blk !== lastBlk) parts.push('\n');
              }
              parts.push(outToken);
              lastBlk = blk;
              lastRow = row;
              lastCell = cell;
              continue;
            }
          }
          const row = p.closest ? p.closest('tr') : null;
          const cell = p.closest ? p.closest('td, th') : null;
          const blk = (p.closest && p.closest(blockSel)) || p;
          if (parts.length > 0) {
            if (row && row === lastRow && cell && cell !== lastCell) parts.push(' | ');
            else if (blk !== lastBlk) parts.push('\n');
          }
          parts.push(v.trim());
          lastBlk = blk;
          lastRow = row;
          lastCell = cell;
        }
      } catch (_) {}
      return parts.join('').replace(/\n{3,}/g, '\n\n').trim();
    };
    const getNodeText = (el) => {
      if (!el) return '';
      if (el.querySelector && el.querySelector('table, tr, a[href^="http://"], a[href^="https://"]')) {
        return extractCleanText(el, false);
      }
      const t = (el.innerText || '').trim();
      if (t) return t;
      return extractCleanText(el, false);
    };

    const extraWords = Array.isArray(adapter.transientStatusWords)
      ? adapter.transientStatusWords.map((w) => String(w || '').trim()).filter(Boolean)
      : [];
    const isIdleOnlyStatus = (s) => /^(?:(?:Muse|Hark|Siaga|Terhubung|Dibaca|Pesan|Idle|Connected)[….\s]*)+$/i.test((s || '').trim());
    const isTransientStatusText = (s) => {
      const t = (s || '').trim();
      if (!t) return false;
      if (extraWords.some((w) => t === w || t === ('Muse\n' + w) || t === ('Hark\n' + w))) {
        return true;
      }
      return /^(?:(?:Muse|Hark)[ \t\r\n]+(?:Sedang\s+\w+(?:\s+\w+){0,3}|Terhubung|Dibaca|Pesan|Thinking|Warming\s*up|Sending|Working|Searching|Researching|Replying|Retrieving|Loading|Idle|Connected)[….\s]*|(?:Muse|Hark)[ \t\r\n]*|(?:Sedang\s+memanaskan|Memanaskan|Siaga|Terhubung|Menghubungkan|Sedang\s+menghubungkan|Masih\s+mengirim|Mengirim|Bekerja|Berpikir|Sedang\s+berpikir|Mencari|Sedang\s+mencari|Menelusuri|Membalas|Menganalisis|Memproses|Membuat|Menyiapkan|Memuat|Menunggu|Dibaca|Pesan|Thinking|Warming\s*up|Sending|Working|Searching|Researching|Replying|Retrieving|Loading|Idle|Connected)[….\s]*)+$/i.test(t);
    };
    const isTransientProgressOnly = (txt) => {
      const s = (txt || '').trim();
      if (!s) return false;
      if (isTransientStatusText(s)) return !isIdleOnlyStatus(s);
      const lines = s.split(/\r?\n/).map((l) => l.trim().replace(/[….\s]+$/g, '')).filter(Boolean);
      if (lines.length === 0 || lines.length > 3 || s.length > 100) return false;
      return lines.every((l) =>
        /^(?:Muse|Hark|ChatGPT|Claude|Gemini|DeepSeek)$/i.test(l)
        || /^(?:Sedang|Mulai|Bersiap|Menyiapkan)\s+[^\n!?]{1,48}$/i.test(l)
        || /^(?:Mencari|Menelusuri|Berpikir|Menganalisis|Membaca|Mengurai|Membuka|Mengunduh|Mengekstrak|Menggabungkan|Menyusun|Memeriksa|Menunggu|Menerima|Mengambil|Menyinkronkan|Menulis|Menyimpan|Menjelajah|Merangkum|Membuat|Memproses|Menyiapkan|Memuat|Menghubungkan|Memanaskan|Memanggil|Menjalankan|Bekerja|Meneliti|Meninjau|Memverifikasi|Mengevaluasi|Merencanakan|Membandingkan)\b[^\n.!?]{0,60}$/i.test(l)
        || /^(?:Telah|Sudah)\s+(?:mencari|membaca|menelusuri|mengurai|menerima|mengambil|memuat|membuka|mengekstrak|menggabungkan|menjelajah|berpikir|memeriksa|meninjau)\b[^\n.!?]{0,50}$/i.test(l)
        || /^(?:Searching|Researching|Thinking|Analyzing|Reading|Browsing|Generating|Loading|Fetching|Parsing|Opening|Merging|Synthesizing|Processing|Preparing|Running|Calling|Executing|Working|Warming\s*up|Sending|Retrieving|Checking|Reviewing|Drafting|Writing|Planning|Summarizing|Verifying|Evaluating)\b[^\n.!?]{0,70}$/i.test(l)
      );
    };
    const escRe = (v) => v.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    const cleanChrome = (txt) => {
      let s = (txt || '')
        .replace(/(\r?\n\s*(Salin|Copy|Copy code|Regenerate|Buat ulang|Coba lagi|Retry|Share|Bagikan|Edit|Ubah|Like|Dislike)\s*)+$/gi, '')
        .trim();
      if (isTransientProgressOnly(s) || isTransientStatusText(s)) return '';
      const leadStatusRe = /^(?:(?:Muse|Hark)\s*\r?\n+|(?:Sedang\s+memanaskan|Memanaskan|Siaga|Masih\s+mengirim|Mengirim|Sedang\s+mencari|Mencari|Sedang\s+berpikir|Berpikir|Membaca|Mengurai|Memproses|Membuat|Sedang\s+[^\r\n.!?]{1,36}[….]?|(?:Telah|Sudah)\s+(?:mencari|membaca|menelusuri|mengurai)[^\r\n]{0,28}[….]?|Thinking[.\s]*|Searching[.\s]*|Reading[.\s]*|Thought for \d+s?)\s*\r?\n+)+/i;
      s = s.replace(leadStatusRe, '').trim();
      const leadSpeakerRe = /^(?:(?:Gemini|ChatGPT|Claude|DeepSeek|Grok|Kimi)\s*(?:berkata|said|says)\s*:?\s*\r?\n+|(?:Gemini|ChatGPT|Claude|DeepSeek|Grok|Kimi)\s*(?:berkata|said|says)\s*:\s*)+/i;
      s = s.replace(leadSpeakerRe, '').trim();
      if (/^(?:Gemini|ChatGPT|Claude|DeepSeek|Grok|Kimi)\s*(?:berkata|said|says)\s*:?$/i.test(s)) return '';
      const tailRe = /(?:(?:Muse|Hark)[ \t\r\n]+(?:Sedang\s+\w+(?:\s+\w+){0,3}|Terhubung|Dibaca|Pesan|Thinking|Warming\s*up|Sending|Working|Searching|Researching|Replying|Retrieving|Loading|Idle|Connected)(?:[ \t\r\n]+Pesan)?)+$|(?:\r?\n|\s|^)(?:Muse|Hark|Terhubung|Menghubungkan|Sedang\s+menghubungkan|Sedang\s+memanaskan|Memanaskan|Siaga|Masih\s+mengirim|Mengirim|Bekerja|Berpikir|Sedang\s+berpikir|Mencari|Sedang\s+mencari|Menelusuri|Membalas|Menganalisis|Memproses|Membuat|Menyiapkan|Memuat|Menunggu|Pesan|Hentikan|Kirim|Sending|Dibaca|Kirim\s+pesan\s+ke\s+Hark|Lampirkan\s+file|Mulai\s+dikte|Tambah\s+lampiran|Kirim\s+pesan|Bagikan\s+halaman|Opsi\s+lainnya|Go to Ideas|Customize your Feed|\d{1,2}:\d{2})$/i;
      for (let k = 0; k < 10; k++) {
        let next = s.replace(tailRe, '').trim();
        for (const ew of extraWords) {
          const ewRe = new RegExp('(?:\\r?\\n|\\s|^)(?:(?:Muse|Hark)\\s+)?' + escRe(ew) + '$', 'i');
          next = next.replace(ewRe, '').trim();
        }
        if (next === s) break;
        s = next;
      }
      if (isTransientProgressOnly(s) || isTransientStatusText(s)) return '';
      return s;
    };

    const normWs = (s) => (s || '').replace(/\s+/g, ' ').trim();
    const rawQ = (rawUserContent || '').trim();
    const qLines = rawQ.split(/\r?\n/).map((l) => l.trim()).filter(Boolean);
    qLines.sort((a, b) => b.length - a.length);
    const qLongest = qLines[0] || rawQ;
    const qNeedle = qLongest.slice(0, 48);
    const qPrefix = qNeedle.length > 24 ? qNeedle.slice(0, 24) : qNeedle;
    const rawQNorm = normWs(rawQ);
    const isPromptOverlap = (t) => {
      const s = (t || '').trim();
      if (!s) return true;
      if (rawQ && s === rawQ) return true;
      const ns = normWs(s);
      if (rawQNorm && ns.length >= 12 && rawQNorm.includes(ns)) return true;
      if ((s.includes('jangan ulangi judul tanda kurung siku di atas') || s.includes('jangan ulangi label protokol di atas') || s.includes('jangan ulangi tag protokol di atas')) && (s.includes('[Pertanyaan Saat Ini]') || s.includes('[Pertanyaan Pengguna]') || s.includes('[Pesan Obrolan Grup Saat Ini]'))) return true;
      if (s.startsWith('[Persyaratan Tahap]') && s.includes(endMarker)) return true;
      return false;
    };

    const adapterAsst = Array.isArray(adapter.assistantMessageSelectors) ? adapter.assistantMessageSelectors.filter(Boolean) : [];
    const baseMsgSelector = '[data-message-author-role], [data-role], [data-testid="message-bubble"], [data-testid="message-text"], [data-testid*="assistant" i], [data-testid*="response" i], [data-testid*="turn" i], article, [class*="markdown" i], [class*="prose" i]';
    const allNodesSelector = adapterAsst.length ? adapterAsst.join(', ') + ', ' + baseMsgSelector : baseMsgSelector;
    let rawNodeList = [];
    try { rawNodeList = Array.from(searchRoot.querySelectorAll(allNodesSelector)); } catch (_) { rawNodeList = Array.from(searchRoot.querySelectorAll(baseMsgSelector)); }
    const allNodes = rawNodeList.filter((el) => !isExcluded(el) && !isMessageWrapper(el) && isVisibleEl(el, 20, 12));
    if (matchOriginal) {
      const userSelector = '[data-message-author-role="user"], [data-role="user"], [data-testid*="user-message" i]';
      const users = Array.from(searchRoot.querySelectorAll(userSelector))
        .filter((el) => !isExcluded(el) && isVisibleEl(el, 1, 1));
      const matches = users.filter((el) => rawQNorm && normWs(getNodeText(el)) === rawQNorm
        && !users.some((nested) => nested !== el && el.contains(nested) && normWs(getNodeText(nested)) === rawQNorm));
      if (matches.length !== 1) {
        return JSON.stringify({ ok: false, error: 'Tidak dapat mengonfirmasi permintaan asli, silakan periksa di sesi asli' });
      }
      const anchor = matches[0];
      const nextUser = users.find((el) => !anchor.contains(el) && !el.contains(anchor)
        && (anchor.compareDocumentPosition(el) & 4));
      const stopSelectors = (adapter.stopButtonSelectors || []).filter(Boolean).join(', ');
      if (!nextUser && stopSelectors && Array.from(chatCol.querySelectorAll(stopSelectors)).some((el) => isVisibleEl(el, 16, 16))) {
        return JSON.stringify({ ok: false, error: 'Permintaan asli masih dibuat, silakan sinkronkan lagi nanti' });
      }
      const assistantSelector = [...adapterAsst, '[data-message-author-role="assistant"]', '[data-role="assistant"]'].join(', ');
      const replies = Array.from(searchRoot.querySelectorAll(assistantSelector)).filter((el) =>
        !isExcluded(el) && isVisibleEl(el, 20, 12) && !el.contains(anchor) && !el.closest(userSelector)
        && !el.querySelector(userSelector) && (anchor.compareDocumentPosition(el) & 4)
        && (!nextUser || (!el.contains(nextUser) && (el.compareDocumentPosition(nextUser) & 4))));
      const text = replies.filter((el) => !replies.some((other) => el !== other && other.contains(el)))
        .map((el) => cleanChrome(getNodeText(el))).filter(Boolean).join('\n\n');
      return JSON.stringify({ ok: Boolean(text), text, error: text ? '' : 'Permintaan asli belum mengembalikan balasan yang dapat disinkronkan' });
    }

    let userAnchorEl = null;
    if (qPrefix.length >= 4) {
      for (let i = allNodes.length - 1; i >= 0; i--) {
        const rawT = getNodeText(allNodes[i]);
        if (rawT && ((qNeedle && rawT.includes(qNeedle)) || (qPrefix.length >= 6 && rawT.includes(qPrefix)))) {
          userAnchorEl = allNodes[i];
          break;
        }
      }
      if (!userAnchorEl) {
        try {
          const walker = document.createTreeWalker(searchRoot, 4);
          let tNode;
          while ((tNode = walker.nextNode())) {
            const p = tNode.parentElement;
            if (!p || isExcluded(p)) continue;
            const v = (tNode.nodeValue || '').trim();
            if (v && ((qNeedle && v.includes(qNeedle)) || (qPrefix.length >= 6 && v.includes(qPrefix)))) {
              userAnchorEl = p;
            }
          }
        } catch (_) {}
      }
    }
    if (!userAnchorEl) {
      for (let i = allNodes.length - 1; i >= 0; i--) {
        const rawT = getNodeText(allNodes[i]);
        if (rawT && (rawT.includes(endMarker) || rawT.includes('[Pertanyaan Saat Ini]') || rawT.includes('[Persyaratan Tahap]'))) {
          userAnchorEl = allNodes[i];
          break;
        }
      }
      if (!userAnchorEl) {
        try {
          const walker = document.createTreeWalker(searchRoot, 4);
          let tNode;
          while ((tNode = walker.nextNode())) {
            const p = tNode.parentElement;
            if (!p || isExcluded(p)) continue;
            const v = (tNode.nodeValue || '').trim();
            if (v && (v.includes(endMarker) || v.includes('[Pertanyaan Saat Ini]') || v.includes('[Persyaratan Tahap]'))) {
              userAnchorEl = p;
            }
          }
        } catch (_) {}
      }
    }

    let userTurnBox = userAnchorEl;
    if (userTurnBox) {
      const trivialSiblingRe = /^(?:\d{1,2}:\d{2}|👍|❤️|😂|🎉|Salin|Edit|Ubah|Coba lagi|Copy|Edit|Retry|Terkirim|Dibaca)$/i;
      let cur = userTurnBox.parentElement;
      while (cur && cur !== searchRoot && cur !== chatCol && cur !== document.body) {
        if (composerBar && cur.contains(composerBar)) break;
        let hasAssistantSibling = false;
        let seenBranch = false;
        for (const ch of cur.children) {
          if (ch === userTurnBox || ch.contains(userTurnBox)) {
            seenBranch = true;
            continue;
          }
          if (seenBranch) {
            const st = (ch.innerText || '').trim();
            if (st && !trivialSiblingRe.test(st)) {
              hasAssistantSibling = true;
              break;
            }
          }
        }
        if (hasAssistantSibling) break;
        userTurnBox = cur;
        cur = cur.parentElement;
      }
    }

    const extractAfterUserTurn = (rootNode, turnBox) => {
      if (!rootNode || !turnBox) return '';
      const skipSel = 'nav, aside, header, footer, form, button, script, style, time, svg, noscript, template, [hidden], [aria-hidden="true"]';
      const blockSel = 'p, div, li, tr, h1, h2, h3, h4, h5, h6, pre, blockquote, article, section';
      const parts = [];
      let lastBlk = null;
      let lastRow = null;
      let lastCell = null;
      try {
        const walker = document.createTreeWalker(rootNode, 4);
        let n;
        while ((n = walker.nextNode())) {
          const v = n.nodeValue;
          if (!v || !v.trim()) continue;
          const p = n.parentElement;
          if (!p || (composerBar && composerBar.contains(p)) || (p.closest && p.closest(skipSel))) continue;
          if (turnBox === p || turnBox.contains(p) || (turnBox.compareDocumentPosition(p) & 4) === 0) continue;
          if (isOutOfColBounds(p) || !isVisibleEl(p, 1, 1)) continue;
          const row = p.closest ? p.closest('tr') : null;
          const cell = p.closest ? p.closest('td, th') : null;
          const blk = (p.closest && p.closest(blockSel)) || p;
          if (parts.length > 0) {
            if (row && row === lastRow && cell && cell !== lastCell) parts.push(' | ');
            else if (blk !== lastBlk) parts.push('\n');
          }
          parts.push(v.trim());
          lastBlk = blk;
          lastRow = row;
          lastCell = cell;
        }
      } catch (_) {}
      return parts.join('').replace(/\n{3,}/g, '\n\n').trim();
    };

    const isBeforeUserAnchor = (el) => {
      const ref = userTurnBox || userAnchorEl;
      if (!ref || !el) return false;
      if (el === ref || el.contains(ref) || ref.contains(el)) return true;
      return (ref.compareDocumentPosition(el) & 4) === 0;
    };

    let text = '';
    if (userTurnBox) {
      const afterDom = cleanChrome(extractAfterUserTurn(searchRoot, userTurnBox));
      if (afterDom && !isPromptOverlap(afterDom)) {
        text = afterDom;
      }
    }

    if (!text) {
      const baseAsstSelector = '[data-message-author-role="assistant"], [data-role="assistant"], [data-testid*="assistant" i]';
      const assistantSelector = adapterAsst.length ? adapterAsst.join(', ') + ', ' + baseAsstSelector : baseAsstSelector;
      let rawAsstNodes = [];
      try { rawAsstNodes = Array.from(searchRoot.querySelectorAll(assistantSelector)); } catch (_) { rawAsstNodes = Array.from(searchRoot.querySelectorAll(baseAsstSelector)); }
      const assistantNodes = rawAsstNodes.filter((el) => !isExcluded(el) && !isMessageWrapper(el) && isVisibleEl(el, 20, 12));
      const collected = [];
      for (let i = 0; i < assistantNodes.length; i++) {
        const node = assistantNodes[i];
        if (userTurnBox && isBeforeUserAnchor(node)) continue;
        if (assistantNodes.some((other) => other !== node && other.contains(node))) continue;
        const t = cleanChrome(getNodeText(node));
        if (!t || isPromptOverlap(t)) continue;
        collected.push(t);
      }
      if (collected.length > 0) {
        text = userTurnBox ? collected.join('\n\n') : collected[collected.length - 1];
      }
    }

    if (!text) {
      for (let i = allNodes.length - 1; i >= 0; i--) {
        const el = allNodes[i];
        if (userTurnBox && isBeforeUserAnchor(el)) continue;
        if (el.getAttribute('data-message-author-role') === 'user' || el.getAttribute('data-role') === 'user') continue;
        const rawT = getNodeText(el);
        if (!rawT || rawT.includes('[Persyaratan Tahap]') || rawT.includes(endMarker) || (qNeedle && rawT.includes(qNeedle))) continue;
        const t = cleanChrome(rawT);
        if (!t || isPromptOverlap(t)) continue;
        text = t;
        break;
      }
    }

    return JSON.stringify({
      ok: Boolean(text),
      text: text || '',
      error: text ? '' : 'Tidak terdeteksi balasan asisten yang dapat disinkronkan di halaman saat ini',
    });
  } catch (err) {
    return JSON.stringify({ ok: false, text: '', error: String(err) });
  }
})()"#
    .replace("__ADAPTER__", &adapter_json)
    .replace("__QUERY__", &query_json)
    .replace("__MATCH_ORIGINAL__", if match_original { "true" } else { "false" })
}

#[cfg(desktop)]
pub(super) fn build_insert_text_at_cursor_js(text: &str) -> String {
  let text_json = serde_json::to_string(text).unwrap_or_else(|_| "\"\"".to_string());
  r#"(() => {
  try {
    const insertText = __INSERT_TEXT__;
    if (typeof insertText !== 'string' || !insertText.length) {
      return JSON.stringify({ ok: false, error: 'empty' });
    }
    const isEditable = (el) => {
      if (!el || el.nodeType !== 1) return false;
      const tag = (el.tagName || '').toUpperCase();
      if (tag === 'TEXTAREA') return !el.disabled && !el.readOnly;
      if (tag === 'INPUT') {
        const tp = (el.getAttribute('type') || 'text').toLowerCase();
        if (/^(button|checkbox|color|file|hidden|image|radio|range|reset|submit)$/.test(tp)) return false;
        return !el.disabled && !el.readOnly;
      }
      if (el.isContentEditable || el.getAttribute('contenteditable') === 'true' || el.getAttribute('role') === 'textbox') {
        return el.getAttribute('contenteditable') !== 'false' && el.getAttribute('aria-disabled') !== 'true';
      }
      return false;
    };
    const isVisible = (el) => {
      if (!el || !el.isConnected) return false;
      const st = window.getComputedStyle ? window.getComputedStyle(el) : null;
      if (st && (st.display === 'none' || st.visibility === 'hidden' || parseFloat(st.opacity || '1') === 0)) {
        return false;
      }
      const r = el.getBoundingClientRect ? el.getBoundingClientRect() : null;
      return Boolean(r && r.width > 4 && r.height > 4);
    };
    const resolveEditable = (node) => {
      let cur = node && node.nodeType === 3 ? node.parentElement : node;
      while (cur && cur.nodeType === 1) {
        if (isEditable(cur)) return cur;
        cur = cur.parentElement;
      }
      return null;
    };
    const getDeepActive = () => {
      let el = document.activeElement;
      while (el && el.shadowRoot && el.shadowRoot.activeElement) {
        el = el.shadowRoot.activeElement;
      }
      return el;
    };

    const saved = window.__mamLastInsertionPoint || null;
    let target = resolveEditable(getDeepActive());
    if (target && !isVisible(target)) target = null;
    if (!target && saved && saved.el && isEditable(saved.el) && isVisible(saved.el)) {
      target = saved.el;
    }
    if (!target) {
      const candidates = Array.from(
        document.querySelectorAll('textarea, [contenteditable="true"], [role="textbox"], input:not([type="hidden"]):not([type="checkbox"]):not([type="radio"]):not([type="button"]):not([type="submit"])')
      ).filter((el) => isEditable(el) && isVisible(el));
      candidates.sort((a, b) => {
        const ra = a.getBoundingClientRect();
        const rb = b.getBoundingClientRect();
        return rb.bottom - ra.bottom;
      });
      target = candidates[0] || null;
    }
    if (!target) {
      return JSON.stringify({ ok: false, error: 'no_target' });
    }

    target.focus();
    const tag = (target.tagName || '').toUpperCase();
    if (tag === 'TEXTAREA' || tag === 'INPUT') {
      const beforeVal = typeof target.value === 'string' ? target.value : '';
      let start = beforeVal.length;
      let end = beforeVal.length;
      if (saved && saved.el === target && typeof saved.start === 'number') {
        start = Math.max(0, Math.min(beforeVal.length, saved.start));
        end = Math.max(start, Math.min(beforeVal.length, typeof saved.end === 'number' ? saved.end : start));
      } else if (typeof target.selectionStart === 'number') {
        start = Math.max(0, Math.min(beforeVal.length, target.selectionStart));
        end = Math.max(start, Math.min(beforeVal.length, typeof target.selectionEnd === 'number' ? target.selectionEnd : start));
      }
      try {
        target.setSelectionRange(start, end);
      } catch (_) {}

      const expectedVal = beforeVal.slice(0, start) + insertText + beforeVal.slice(end);
      let execWorked = false;
      try {
        if (typeof document.execCommand === 'function') {
          document.execCommand('insertText', false, insertText);
          execWorked = target.value === expectedVal;
        }
      } catch (_) {}

      if (!execWorked) {
        const tracker = target._valueTracker;
        if (tracker && typeof tracker.setValue === 'function') {
          try { tracker.setValue(beforeVal); } catch (_) {}
        }
        const proto = tag === 'TEXTAREA' ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
        const desc = Object.getOwnPropertyDescriptor(proto, 'value');
        if (desc && typeof desc.set === 'function') {
          desc.set.call(target, expectedVal);
        } else {
          target.value = expectedVal;
        }
        const nextCaret = start + insertText.length;
        try {
          target.setSelectionRange(nextCaret, nextCaret);
        } catch (_) {}
        try {
          target.dispatchEvent(new InputEvent('input', { bubbles: true, cancelable: true, inputType: 'insertText', data: insertText }));
        } catch (_) {
          target.dispatchEvent(new Event('input', { bubbles: true }));
        }
        target.dispatchEvent(new Event('change', { bubbles: true }));
      }
      const finalCaret = start + insertText.length;
      window.__mamLastInsertionPoint = { el: target, kind: 'value', start: finalCaret, end: finalCaret, ts: Date.now() };
      return JSON.stringify({ ok: true, kind: 'value' });
    }

    const sel = window.getSelection ? window.getSelection() : null;
    if (sel) {
      let restored = false;
      if (saved && saved.el === target && saved.range) {
        try {
          if (target.contains(saved.range.startContainer) && target.contains(saved.range.endContainer)) {
            sel.removeAllRanges();
            sel.addRange(saved.range.cloneRange());
            restored = true;
          }
        } catch (_) {}
      }
      if (!restored) {
        const hasInTarget = sel.rangeCount > 0 && target.contains(sel.getRangeAt(0).startContainer);
        if (!hasInTarget) {
          try {
            const endRange = document.createRange();
            endRange.selectNodeContents(target);
            endRange.collapse(false);
            sel.removeAllRanges();
            sel.addRange(endRange);
          } catch (_) {}
        }
      }
    }

    const readText = () => (target.innerText || target.textContent || '');
    const beforeText = readText();
    let inserted = false;
    try {
      if (typeof document.execCommand === 'function') {
        document.execCommand('insertText', false, insertText);
        inserted = readText() !== beforeText;
      }
    } catch (_) {}

    if (!inserted) {
      try {
        if (typeof DataTransfer === 'function' && typeof ClipboardEvent === 'function') {
          const dt = new DataTransfer();
          dt.setData('text/plain', insertText);
          target.dispatchEvent(new ClipboardEvent('paste', { bubbles: true, cancelable: true, clipboardData: dt }));
          inserted = readText() !== beforeText;
        }
      } catch (_) {}
    }

    if (!inserted && sel && sel.rangeCount > 0) {
      try {
        const range = sel.getRangeAt(0);
        range.deleteContents();
        const tn = document.createTextNode(insertText);
        range.insertNode(tn);
        range.setStartAfter(tn);
        range.collapse(true);
        sel.removeAllRanges();
        sel.addRange(range);
        try {
          target.dispatchEvent(new InputEvent('input', { bubbles: true, cancelable: true, inputType: 'insertText', data: insertText }));
        } catch (_) {
          target.dispatchEvent(new Event('input', { bubbles: true }));
        }
        inserted = true;
      } catch (_) {}
    }

    let nextRange = null;
    try {
      if (sel && sel.rangeCount > 0) {
        const r = sel.getRangeAt(0);
        if (target.contains(r.startContainer)) nextRange = r.cloneRange();
      }
    } catch (_) {}
    window.__mamLastInsertionPoint = { el: target, kind: 'ce', range: nextRange, ts: Date.now() };
    return JSON.stringify({ ok: inserted, kind: 'ce' });
  } catch (err) {
    return JSON.stringify({ ok: false, error: String(err) });
  }
})()"#
    .replace("__INSERT_TEXT__", &text_json)
}

#[cfg(desktop)]
pub(super) fn build_muse_auto_login_step_js(
  email: &str,
  otp: Option<&str>,
  email_submitted: bool,
  otp_submitted: bool,
) -> String {
  let payload = serde_json::json!({
    "email": email,
    "otp": otp.unwrap_or(""),
    "emailSubmitted": email_submitted,
    "otpSubmitted": otp_submitted,
  });
  let payload_json = serde_json::to_string(&payload).unwrap_or_else(|_| "{}".to_string());
  MUSE_AUTO_LOGIN_STEP_JS.replace("__MUSE_AUTO_LOGIN_PAYLOAD__", &payload_json)
}

#[cfg(desktop)]
pub(super) const MUSE_AUTO_LOGIN_STEP_JS: &str = r#"(() => {
  try {
    const cfg = __MUSE_AUTO_LOGIN_PAYLOAD__;
    const host = (location.hostname || '').toLowerCase();
    const path = (location.pathname || '').toLowerCase();
    const url = location.href || '';
    const res = (action, extra) => JSON.stringify(Object.assign({ action, url, host, path }, extra || {}));

    if (document.readyState === 'loading') {
      return res('loading');
    }

    const isVisible = (el) => {
      if (!el || !el.isConnected || el.hidden) return false;
      if (el.getAttribute && el.getAttribute('aria-hidden') === 'true') return false;
      if (el.closest && el.closest('[hidden], [aria-hidden="true"]')) return false;
      try {
        const st = getComputedStyle(el);
        if (st.display === 'none' || st.visibility === 'hidden') return false;
        const op = parseFloat(st.opacity);
        if (!Number.isNaN(op) && op <= 0.05) return false;
        const r = el.getBoundingClientRect();
        if (r.width < 6 || r.height < 6) return false;
      } catch (_) {
        return false;
      }
      return true;
    };

    const getLabel = (el) => ((el.innerText || el.textContent || el.getAttribute('aria-label') || el.getAttribute('title') || el.value || '') + '').replace(/\s+/g, ' ').trim();
    const isDisabled = (el) => Boolean(el.disabled) || (el.getAttribute && el.getAttribute('aria-disabled') === 'true');

    const bodyText = ((document.body && (document.body.innerText || document.body.textContent)) || '').replace(/\s+/g, ' ').trim();

    // 1. Check if already authenticated on muse.ai
    const isMuseHost = host === 'muse.ai' || host.endsWith('.muse.ai');
    const isAuthPath = /^\/(?:login|signin|sign-in|signup|sign-up|auth|oauth|checkpoint|verify|sso)(?:\/|$)/.test(path);
    const hasChatComposer = Array.from(document.querySelectorAll('textarea, [contenteditable="true"]')).some((el) => {
      if (el.disabled || el.readOnly || !isVisible(el)) return false;
      const r = el.getBoundingClientRect();
      return r.width > 120 && r.height > 20;
    });
    if (isMuseHost && !isAuthPath) {
      if (typeof window.__mamVerifySession === 'function') {
        try { window.__mamVerifySession(false); } catch (_) {}
      }
      if ((window.__mamAuthCheck && window.__mamAuthCheck.status === 'ok') || hasChatComposer) {
        return res('authenticated');
      }
    }

    // 2. Strict anti-bot / CAPTCHA / human challenge detection (never bypass or click)
    const captchaEl = Array.from(document.querySelectorAll(
      'iframe[src*="recaptcha" i], iframe[src*="hcaptcha" i], iframe[src*="turnstile" i], iframe[src*="arkose" i], iframe[src*="funcaptcha" i], iframe[src*="captcha" i], .g-recaptcha, .h-captcha, .cf-turnstile, #challenge-running, [id*="captcha" i], [class*="captcha" i], [data-testid*="captcha" i]'
    )).find((el) => isVisible(el));
    const CAPTCHA_TEXT_RE = /verify you are human|confirm you['’]?re human|just a moment|checking your browser|complete the security check|complete the captcha|i['’]?m not a robot|verifikasi bahwa anda manusia|selesaikan captcha|pemeriksaan keamanan|checkpoint|account suspended|account disabled|akun ditangguhkan|akun dinonaktifkan/i;
    if (captchaEl || CAPTCHA_TEXT_RE.test(bodyText)) {
      return res('needs_manual', {
        reason: 'CAPTCHA or security verification detected. Open this account to complete sign-in manually.'
      });
    }

    // 3. New account registration / onboarding detection (existing accounts only)
    const SIGNUP_TEXT_RE = /create (?:a )?meta account|create your meta account|buat akun meta|finish setting up your (?:meta )?account|selesaikan penyiapan akun|enter your birthday|what['’]?s your birthday|tanggal lahir|date of birth|choose (?:a )?username|pilih nama pengguna|who['’]?s using this account|agree to meta['’]?s terms/i;
    const signupInput = Array.from(document.querySelectorAll(
      'input[name*="birthday" i], input[name*="birth" i], select[name*="birth" i], input[name*="first_name" i], input[name*="last_name" i], input[name*="fullname" i], input[autocomplete="bday"], input[autocomplete="given-name"]'
    )).find((el) => isVisible(el));
    if (signupInput || SIGNUP_TEXT_RE.test(bodyText)) {
      return res('needs_manual', {
        reason: 'New account registration or onboarding required. Open this account to complete manually.'
      });
    }

    // Collect visible alert / error messages if present
    const errorNodes = Array.from(document.querySelectorAll(
      '[role="alert"], [aria-live="assertive"], [data-testid*="error" i], [class*="error" i]'
    )).filter((el) => isVisible(el));
    let errorText = '';
    for (const n of errorNodes) {
      const txt = getLabel(n);
      if (txt && txt.length >= 4 && txt.length <= 240) {
        errorText = txt;
        break;
      }
    }

    const setNativeInputValue = (el, val) => {
      try { el.focus(); } catch (_) {}
      const proto = el.tagName === 'TEXTAREA' ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
      const desc = Object.getOwnPropertyDescriptor(proto, 'value');
      if (desc && typeof desc.set === 'function') {
        desc.set.call(el, val);
      } else {
        el.value = val;
      }
      try {
        el.dispatchEvent(new InputEvent('input', { bubbles: true, cancelable: true, data: val, inputType: 'insertText' }));
      } catch (_) {
        el.dispatchEvent(new Event('input', { bubbles: true }));
      }
      el.dispatchEvent(new Event('change', { bubbles: true }));
    };

    const clickEl = (el) => {
      try { el.focus(); } catch (_) {}
      try {
        const r = el.getBoundingClientRect();
        const cx = Math.round(r.left + r.width / 2);
        const cy = Math.round(r.top + r.height / 2);
        const base = { bubbles: true, cancelable: true, view: window, clientX: cx, clientY: cy, button: 0 };
        if (typeof PointerEvent === 'function') {
          el.dispatchEvent(new PointerEvent('pointerdown', Object.assign({ pointerId: 1, pointerType: 'mouse', isPrimary: true, buttons: 1 }, base)));
        }
        el.dispatchEvent(new MouseEvent('mousedown', Object.assign({ buttons: 1 }, base)));
        if (typeof PointerEvent === 'function') {
          el.dispatchEvent(new PointerEvent('pointerup', Object.assign({ pointerId: 1, pointerType: 'mouse', isPrimary: true, buttons: 0 }, base)));
        }
        el.dispatchEvent(new MouseEvent('mouseup', Object.assign({ buttons: 0 }, base)));
      } catch (_) {}
      if (typeof el.click === 'function') {
        el.click();
      } else {
        el.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, view: window }));
      }
    };

    const BAD_TRIGGER_RE = /google|apple|facebook|instagram|whatsapp|horizon|quest|create|sign\s*up|register|daftar|buat\s*akun|forgot|lupa|help|bantuan|privacy|terms|cookie|resend|kirim\s*ulang|back|kembali|cancel|batal|switch|change\s*email|ubah\s*email|use\s*another|gunakan\s*akun\s*lain/i;
    const SUBMIT_BTN_RE = /^(?:continue|next|verify|confirm|submit|log\s*in|sign\s*in|send\s*code|send\s*login\s*code|lanjut|lanjutkan|berikutnya|verifikasi|konfirmasi|kirim|kirim\s*kode|masuk)$/i;

    const findSubmitButton = (nearInput) => {
      const scope = (nearInput && nearInput.closest && nearInput.closest('form, [role="dialog"], main')) || document;
      const btns = Array.from(scope.querySelectorAll('button, [role="button"], input[type="submit"]'))
        .filter((b) => !isDisabled(b) && isVisible(b));
      const directSubmit = btns.find((b) => {
        const lbl = getLabel(b);
        return (b.type === 'submit' || SUBMIT_BTN_RE.test(lbl)) && !BAD_TRIGGER_RE.test(lbl);
      });
      if (directSubmit) return directSubmit;
      const fallback = btns.find((b) => {
        const lbl = getLabel(b);
        return lbl && !BAD_TRIGGER_RE.test(lbl) && /(?:continue|next|verify|confirm|submit|log\s*in|sign\s*in|send|lanjut|verifikasi|konfirmasi|masuk)/i.test(lbl);
      });
      return fallback || null;
    };

    const submitWithEnter = (el) => {
      try {
        el.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', code: 'Enter', keyCode: 13, which: 13, bubbles: true, cancelable: true }));
        el.dispatchEvent(new KeyboardEvent('keyup', { key: 'Enter', code: 'Enter', keyCode: 13, which: 13, bubbles: true, cancelable: true }));
        const form = el.closest && el.closest('form');
        if (form && typeof form.requestSubmit === 'function') {
          form.requestSubmit();
        }
      } catch (_) {}
    };

    const visibleInputs = Array.from(document.querySelectorAll('input')).filter((inp) => {
      const t = (inp.type || 'text').toLowerCase();
      if (['hidden', 'checkbox', 'radio', 'submit', 'button', 'file', 'image'].includes(t)) return false;
      if (inp.disabled || inp.readOnly) return false;
      return isVisible(inp);
    });

    // 4. Detect OTP input(s) (split 6/8 single-char boxes or single OTP input)
    const splitOtpInputs = visibleInputs.filter((inp) => {
      const ml = Number(inp.getAttribute('maxlength') || '0');
      const ac = (inp.getAttribute('autocomplete') || '').toLowerCase();
      const im = (inp.getAttribute('inputmode') || '').toLowerCase();
      const meta = ((inp.name || '') + ' ' + (inp.id || '') + ' ' + (inp.getAttribute('aria-label') || '') + ' ' + (inp.placeholder || '')).toLowerCase();
      return ml === 1 && (ac === 'one-time-code' || im === 'numeric' || im === 'tel' || /code|otp|digit|kode|verif|pin/.test(meta) || visibleInputs.length >= 6);
    });
    const isOtpPageText = /enter (?:the )?(?:6|8)[- ]digit|enter (?:the )?(?:verification|login|security|confirmation)?\s*code|check your email|we sent (?:a )?code|masukkan kode|kode verifikasi|kode masuk|periksa email/i.test(bodyText);
    const singleOtpInput = splitOtpInputs.length >= 4 ? null : visibleInputs.find((inp) => {
      const t = (inp.type || 'text').toLowerCase();
      if (t === 'email' || t === 'password') return false;
      const ac = (inp.getAttribute('autocomplete') || '').toLowerCase();
      const im = (inp.getAttribute('inputmode') || '').toLowerCase();
      const ml = Number(inp.getAttribute('maxlength') || '0');
      const meta = ((inp.name || '') + ' ' + (inp.id || '') + ' ' + (inp.getAttribute('aria-label') || '') + ' ' + (inp.placeholder || '')).toLowerCase();
      if (ac === 'one-time-code') return true;
      if (/(?:otp|verification.?code|login.?code|security.?code|kode|verif|\bcode\b)/.test(meta)) return true;
      if ((im === 'numeric' || ml === 6 || ml === 8) && isOtpPageText) return true;
      return false;
    });

    if (splitOtpInputs.length >= 4 || singleOtpInput) {
      const otpVal = String(cfg.otp || '').replace(/\D/g, '');
      if (!otpVal) {
        return res('need_otp', { error: errorText });
      }
      if (!cfg.otpSubmitted) {
        if (splitOtpInputs.length >= 4) {
          const chars = otpVal.split('');
          for (let i = 0; i < splitOtpInputs.length && i < chars.length; i++) {
            setNativeInputValue(splitOtpInputs[i], chars[i]);
          }
          const btn = findSubmitButton(splitOtpInputs[0]);
          if (btn) clickEl(btn);
          else submitWithEnter(splitOtpInputs[Math.min(chars.length, splitOtpInputs.length) - 1]);
        } else if (singleOtpInput) {
          setNativeInputValue(singleOtpInput, otpVal);
          const btn = findSubmitButton(singleOtpInput);
          if (btn) clickEl(btn);
          else submitWithEnter(singleOtpInput);
        }
        return res('submitted_otp');
      }
      if (errorText && /(?:invalid|incorrect|wrong|expired|doesn['’]?t match|salah|tidak valid|kedaluwarsa|try again|coba lagi)/i.test(errorText)) {
        return res('otp_error', { reason: errorText });
      }
      return res('waiting_after_otp', { error: errorText });
    }

    // 5. Check for email-code option button (e.g., if Meta offers "Send login code to email")
    const EMAIL_CODE_OPT_RE = /(?:send|get|email|use)\s+(?:a\s+|me\s+a\s+)?(?:login|one-time|verification|email)?\s*code|log\s*in\s+with\s+(?:a\s+)?(?:one-time\s+)?code|kirim\s+kode(?:\s+masuk|\s+ke\s+email)?|masuk\s+dengan\s+kode/i;
    const allButtons = Array.from(document.querySelectorAll('button, [role="button"], a[href]'))
      .filter((el) => !isDisabled(el) && isVisible(el));
    const emailCodeBtn = allButtons.find((el) => {
      const lbl = getLabel(el);
      return lbl && lbl.length <= 90 && EMAIL_CODE_OPT_RE.test(lbl) && !BAD_TRIGGER_RE.test(lbl);
    });

    // 6. Password-only check (if password input is visible without an email-code alternative)
    const passwordInput = visibleInputs.find((inp) => (inp.type || '').toLowerCase() === 'password');
    if (passwordInput && !emailCodeBtn) {
      return res('needs_manual', {
        reason: 'Password login required instead of email OTP. Open this account to sign in manually.'
      });
    }
    if (passwordInput && emailCodeBtn) {
      const key = 'email_code:' + getLabel(emailCodeBtn);
      window.__mamAutoLoginClicks = window.__mamAutoLoginClicks || {};
      const last = window.__mamAutoLoginClicks[key] || 0;
      if (Date.now() - last > 2500) {
        window.__mamAutoLoginClicks[key] = Date.now();
        clickEl(emailCodeBtn);
        return res('clicked_trigger', { label: getLabel(emailCodeBtn) });
      }
      return res('waiting', { error: errorText });
    }

    // 7. Email input detection
    const emailInput = visibleInputs.find((inp) => {
      const t = (inp.type || 'text').toLowerCase();
      if (t === 'email') return true;
      const ac = (inp.getAttribute('autocomplete') || '').toLowerCase();
      const im = (inp.getAttribute('inputmode') || '').toLowerCase();
      const meta = ((inp.name || '') + ' ' + (inp.id || '') + ' ' + (inp.getAttribute('aria-label') || '') + ' ' + (inp.placeholder || '')).toLowerCase();
      return ac.includes('email') || ac === 'username' || im === 'email' || /email|e-mail|surel/.test(meta);
    });
    if (emailInput) {
      if (!cfg.emailSubmitted) {
        const emailVal = String(cfg.email || '').trim();
        setNativeInputValue(emailInput, emailVal);
        const btn = findSubmitButton(emailInput);
        if (btn) clickEl(btn);
        else submitWithEnter(emailInput);
        return res('submitted_email');
      }
      if (errorText && /(?:not found|couldn['’]?t find|no account|invalid email|try again later|too many|rate limit|tidak ditemukan|email tidak valid|terlalu banyak)/i.test(errorText)) {
        return res('error', { reason: errorText });
      }
      return res('waiting_after_email', { error: errorText });
    }

    // 8. Landing / method picker triggers (e.g., "Continue with email", "Log in with Meta", "Log in")
    const TRIGGER_TIERS = [
      /(?:continue|log\s*in|sign\s*in|proceed)\s+with\s+email|use\s+(?:your\s+)?email|lanjutkan\s+dengan\s+email|masuk\s+dengan\s+email|gunakan\s+email/i,
      /(?:continue|log\s*in|sign\s*in)\s+with\s+meta|meta\s+account|lanjutkan\s+dengan\s+meta|masuk\s+dengan\s+meta/i,
      /^(?:log\s*in|sign\s*in|masuk|get\s*started|mulai)$/i,
    ];
    window.__mamAutoLoginClicks = window.__mamAutoLoginClicks || {};
    for (const tierRe of TRIGGER_TIERS) {
      const cand = allButtons.find((el) => {
        const lbl = getLabel(el);
        return lbl && lbl.length <= 80 && tierRe.test(lbl) && !BAD_TRIGGER_RE.test(lbl);
      });
      if (cand) {
        const lbl = getLabel(cand);
        const key = host + '|' + path + '|' + lbl;
        const last = window.__mamAutoLoginClicks[key] || 0;
        if (Date.now() - last > 2500) {
          window.__mamAutoLoginClicks[key] = Date.now();
          clickEl(cand);
          return res('clicked_trigger', { label: lbl });
        }
        return res('waiting', { error: errorText });
      }
    }

    if (errorText && /(?:too many|rate limit|blocked|suspended|disabled|terlalu banyak|diblokir)/i.test(errorText)) {
      return res('error', { reason: errorText });
    }
    return res('waiting', { error: errorText });
  } catch (err) {
    return JSON.stringify({ action: 'js_error', reason: String(err) });
  }
})()"#;


