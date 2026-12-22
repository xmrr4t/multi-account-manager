const PBKDF2_ITERS = 100_000;
const SNAPSHOT_CHUNK_CHARS = 512 * 1024;
const BLOB_CHUNK_BYTES = 512 * 1024;
const MAX_EVENTS_BATCH = 200;
const MAX_EVENT_CIPHERTEXT_BYTES = 2 * 1024 * 1024;
const SHA256_HEX_RE = /^[a-f0-9]{64}$/;
const USERNAME_RE = /^[a-z0-9._@-]{3,64}$/;

const CORS_HEADERS = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Methods": "GET, POST, PUT, DELETE, HEAD, OPTIONS",
  "Access-Control-Allow-Headers": "Content-Type, Authorization, If-None-Match",
};

const ADAPTER_SIGN_PREFIX = "AMADP1";
const MAX_ADAPTER_PAYLOAD_BYTES = 1024 * 1024;

const BASE_HEADERS = {
  ...CORS_HEADERS,
  "Cache-Control": "no-store",
  "X-Content-Type-Options": "nosniff",
  "Content-Type": "application/json; charset=utf-8",
};

function jsonResp(status, body) {
  return new Response(JSON.stringify(body), {
    status,
    headers: BASE_HEADERS,
  });
}

function jsonError(status, code, message) {
  return jsonResp(status, { error: code, message });
}

function parseRegisterMode(raw) {
  const val = String(raw || "").trim().toLowerCase();
  if (val === "true" || val === "1" || val === "yes" || val === "open") return "true";
  if (val === "false" || val === "0" || val === "no" || val === "closed") return "false";
  return "first_only";
}

function parsePositiveBound(raw, fallback) {
  const n = Number(raw);
  return Number.isFinite(n) && n >= 64 * 1024 ? Math.floor(n) : fallback;
}

function toBase64Url(bytes) {
  let bin = "";
  for (let i = 0; i < bytes.length; i += 1) {
    bin += String.fromCharCode(bytes[i]);
  }
  return btoa(bin).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/g, "");
}

function fromBase64Url(str) {
  if (typeof str !== "string" || !str) return null;
  const padded = str.replace(/-/g, "+").replace(/_/g, "/") + "===".slice((str.length + 3) % 4);
  try {
    const bin = atob(padded);
    const out = new Uint8Array(bin.length);
    for (let i = 0; i < bin.length; i += 1) {
      out[i] = bin.charCodeAt(i);
    }
    return out;
  } catch {
    return null;
  }
}

function constantTimeEqualBytes(a, b) {
  if (!(a instanceof Uint8Array) || !(b instanceof Uint8Array) || a.length !== b.length) {
    return false;
  }
  let diff = 0;
  for (let i = 0; i < a.length; i += 1) {
    diff |= a[i] ^ b[i];
  }
  return diff === 0;
}

function constantTimeEqualText(a, b) {
  const enc = new TextEncoder();
  return constantTimeEqualBytes(enc.encode(String(a || "")), enc.encode(String(b || "")));
}

async function sha256HexBytes(bytes) {
  const digest = await crypto.subtle.digest("SHA-256", bytes);
  return Array.from(new Uint8Array(digest), (b) => b.toString(16).padStart(2, "0")).join("");
}

async function sha256HexText(text) {
  return sha256HexBytes(new TextEncoder().encode(text));
}

async function derivePbkdf2(password, salt, iterations) {
  const key = await crypto.subtle.importKey(
    "raw",
    new TextEncoder().encode(password),
    "PBKDF2",
    false,
    ["deriveBits"]
  );
  const bits = await crypto.subtle.deriveBits(
    { name: "PBKDF2", salt, iterations, hash: "SHA-256" },
    key,
    256
  );
  return new Uint8Array(bits);
}

async function hashPassword(password) {
  const salt = new Uint8Array(16);
  crypto.getRandomValues(salt);
  const derived = await derivePbkdf2(password, salt, PBKDF2_ITERS);
  return `v1$${PBKDF2_ITERS}$${toBase64Url(salt)}$${toBase64Url(derived)}`;
}

async function verifyPassword(password, encoded) {
  if (typeof encoded !== "string") return false;
  const parts = encoded.split("$");
  if (parts.length !== 4 || parts[0] !== "v1") return false;
  const iters = Number(parts[1]);
  if (!Number.isInteger(iters) || iters < 10_000 || iters > PBKDF2_ITERS) return false;
  const salt = fromBase64Url(parts[2]);
  const expected = fromBase64Url(parts[3]);
  if (!salt || !expected || expected.length !== 32) return false;
  const actual = await derivePbkdf2(password, salt, iters);
  return constantTimeEqualBytes(actual, expected);
}

function generateAccessToken() {
  const raw = new Uint8Array(32);
  crypto.getRandomValues(raw);
  return toBase64Url(raw);
}

function normalizeUsername(raw) {
  const clean = typeof raw === "string" ? raw.trim().toLowerCase() : "";
  if (clean.length < 3 || clean.length > 64) {
    return { err: jsonError(400, "invalid_username", "Nama pengguna harus terdiri dari 3–64 karakter") };
  }
  if (!USERNAME_RE.test(clean)) {
    return { err: jsonError(400, "invalid_username", "Nama pengguna hanya mendukung huruf, angka, dan . _ - @") };
  }
  return { username: clean };
}

function validatePasswordInput(raw) {
  if (typeof raw !== "string") {
    return { err: jsonError(400, "invalid_password", "Panjang kata sandi harus antara 6–256 karakter") };
  }
  const chars = Array.from(raw).length;
  if (chars < 6 || raw.length > 256) {
    return { err: jsonError(400, "invalid_password", "Panjang kata sandi harus antara 6–256 karakter") };
  }
  return { password: raw };
}

function extractBearerToken(request, url) {
  const auth = request.headers.get("authorization") || "";
  const trimmed = auth.trim();
  if (trimmed.toLowerCase().startsWith("bearer ")) {
    const tok = trimmed.slice(7).trim();
    if (tok) return tok;
  }
  const qTok = (url.searchParams.get("token") || "").trim();
  return qTok || null;
}

async function readJsonBody(request, maxBytes) {
  let raw;
  try {
    raw = await request.text();
  } catch {
    return { err: jsonError(400, "bad_body", "Gagal membaca isi permintaan") };
  }
  if (raw.length > maxBytes) {
    return { err: jsonError(413, "payload_too_large", "Ukuran permintaan melebihi batas server") };
  }
  try {
    const data = JSON.parse(raw);
    if (!data || typeof data !== "object" || Array.isArray(data)) {
      return { err: jsonError(400, "invalid_json", "Format JSON tidak valid") };
    }
    return { data };
  } catch {
    return { err: jsonError(400, "invalid_json", "Gagal mengurai JSON") };
  }
}

async function verifyAdapterSignature(version, rawPayload, sigB64, pubKeyB64) {
  const cleanKey = String(pubKeyB64 || "").trim();
  const cleanSig = String(sigB64 || "").trim();
  if (!cleanKey || !cleanSig) return false;
  const keyBytes = fromBase64Url(cleanKey);
  const sigBytes = fromBase64Url(cleanSig);
  if (!keyBytes || keyBytes.length !== 32 || !sigBytes || sigBytes.length !== 64) {
    return false;
  }
  try {
    const key = await crypto.subtle.importKey("raw", keyBytes, { name: "Ed25519" }, false, [
      "verify",
    ]);
    const msg = new TextEncoder().encode(`${ADAPTER_SIGN_PREFIX}.${version}.${rawPayload}`);
    return await crypto.subtle.verify({ name: "Ed25519" }, key, sigBytes, msg);
  } catch {
    return false;
  }
}

function validateAdaptersRawPayload(rawPayload) {
  if (typeof rawPayload !== "string" || !rawPayload.trim()) {
    return "rawPayload tidak boleh kosong";
  }
  if (new TextEncoder().encode(rawPayload).length > MAX_ADAPTER_PAYLOAD_BYTES) {
    return "rawPayload melebihi batas 1 MiB";
  }
  let parsed;
  try {
    parsed = JSON.parse(rawPayload);
  } catch {
    return "rawPayload bukan JSON yang valid";
  }
  const list = Array.isArray(parsed)
    ? parsed
    : parsed && typeof parsed === "object" && Array.isArray(parsed.adapters)
      ? parsed.adapters
      : null;
  if (!list) {
    return "rawPayload harus berupa array atau objek yang berisi array adapters";
  }
  for (const item of list) {
    if (
      !item ||
      typeof item !== "object" ||
      typeof item.id !== "string" ||
      !item.id.trim() ||
      typeof item.name !== "string" ||
      !item.name.trim() ||
      !Array.isArray(item.hostPatterns) ||
      item.hostPatterns.length === 0
    ) {
      return "Setiap adapter harus memiliki id, name, dan hostPatterns yang tidak kosong";
    }
  }
  return null;
}

export class SyncHubDO {
  constructor(ctx, env) {
    this.ctx = ctx;
    this.env = env || {};
    this.sql = ctx.storage.sql;
    this.schemaReady = false;
  }

  ensureSchema() {
    if (this.schemaReady) return;
    this.sql.exec(`
      CREATE TABLE IF NOT EXISTS users (
        id TEXT PRIMARY KEY,
        username TEXT UNIQUE NOT NULL,
        password_hash TEXT NOT NULL,
        created_at_ms INTEGER NOT NULL
      );

      CREATE TABLE IF NOT EXISTS devices (
        id TEXT PRIMARY KEY,
        user_id TEXT NOT NULL,
        name TEXT NOT NULL,
        platform TEXT NOT NULL,
        token_hash TEXT UNIQUE NOT NULL,
        created_at_ms INTEGER NOT NULL,
        last_seen_ms INTEGER NOT NULL
      );

      CREATE INDEX IF NOT EXISTS idx_devices_user ON devices(user_id);

      CREATE TABLE IF NOT EXISTS snapshots (
        user_id TEXT PRIMARY KEY,
        revision INTEGER NOT NULL,
        size_bytes INTEGER NOT NULL,
        chunk_count INTEGER NOT NULL,
        updated_at_ms INTEGER NOT NULL
      );

      CREATE TABLE IF NOT EXISTS snapshot_chunks (
        user_id TEXT NOT NULL,
        chunk_index INTEGER NOT NULL,
        chunk_text TEXT NOT NULL,
        PRIMARY KEY(user_id, chunk_index)
      );

      CREATE TABLE IF NOT EXISTS events (
        seq INTEGER PRIMARY KEY AUTOINCREMENT,
        user_id TEXT NOT NULL,
        event_id TEXT NOT NULL,
        device_id TEXT NOT NULL,
        kind TEXT NOT NULL,
        entity_id TEXT NOT NULL,
        ciphertext TEXT NOT NULL,
        created_at_ms INTEGER NOT NULL,
        UNIQUE(user_id, event_id)
      );

      CREATE INDEX IF NOT EXISTS idx_events_user_seq ON events(user_id, seq);

      CREATE TABLE IF NOT EXISTS blobs (
        user_id TEXT NOT NULL,
        sha256 TEXT NOT NULL,
        size_bytes INTEGER NOT NULL,
        chunk_count INTEGER NOT NULL,
        created_at_ms INTEGER NOT NULL,
        PRIMARY KEY(user_id, sha256)
      );

      CREATE TABLE IF NOT EXISTS blob_chunks (
        user_id TEXT NOT NULL,
        sha256 TEXT NOT NULL,
        chunk_index INTEGER NOT NULL,
        chunk_data BLOB NOT NULL,
        PRIMARY KEY(user_id, sha256, chunk_index)
      );

      CREATE TABLE IF NOT EXISTS site_adapters_bundle (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        version INTEGER NOT NULL,
        raw_payload TEXT NOT NULL,
        signature TEXT NOT NULL,
        updated_at_ms INTEGER NOT NULL
      );
    `);
    this.schemaReady = true;
  }

  getConfig() {
    const allowRegister = parseRegisterMode(this.env.ALLOW_REGISTER);
    const inviteCodeRaw =
      typeof this.env.INVITE_CODE === "string" ? this.env.INVITE_CODE.trim() : "";
    const adapterAdminTokenRaw =
      typeof this.env.ADAPTER_ADMIN_TOKEN === "string" ? this.env.ADAPTER_ADMIN_TOKEN.trim() : "";
    const adapterPublicKeyRaw =
      typeof this.env.ADAPTER_PUBLIC_KEY_B64 === "string"
        ? this.env.ADAPTER_PUBLIC_KEY_B64.trim()
        : "";
    return {
      allowRegister,
      inviteCode: inviteCodeRaw || null,
      adapterAdminToken: adapterAdminTokenRaw || null,
      adapterPublicKeyB64: adapterPublicKeyRaw || null,
      maxSnapshotBytes: parsePositiveBound(this.env.MAX_SNAPSHOT_BYTES, 16 * 1024 * 1024),
      maxBlobBytes: parsePositiveBound(this.env.MAX_BLOB_BYTES, 20 * 1024 * 1024),
    };
  }

  async authenticate(request, url) {
    const token = extractBearerToken(request, url);
    if (!token) {
      return { err: jsonError(401, "missing_token", "Token akses tidak ditemukan") };
    }
    const tokenHash = await sha256HexText(token);
    const rows = this.sql
      .exec(
        `SELECT d.id AS device_id, d.user_id AS user_id, u.username AS username
         FROM devices d
         JOIN users u ON u.id = d.user_id
         WHERE d.token_hash = ?`,
        tokenHash
      )
      .toArray();
    if (rows.length === 0) {
      return { err: jsonError(401, "invalid_token", "Token masuk telah kedaluwarsa atau perangkat telah dikeluarkan") };
    }
    const row = rows[0];
    this.sql.exec("UPDATE devices SET last_seen_ms = ? WHERE id = ?", Date.now(), row.device_id);
    return {
      userId: String(row.user_id),
      username: String(row.username),
      deviceId: String(row.device_id),
    };
  }

  async createDeviceSession(userId, deviceName, platform, requestedDeviceId) {
    const token = generateAccessToken();
    const tokenHash = await sha256HexText(token);
    const cleanName =
      typeof deviceName === "string" && deviceName.trim()
        ? Array.from(deviceName.trim()).slice(0, 80).join("")
        : "Multi Account Manager Client";
    const cleanPlatform =
      typeof platform === "string" && platform.trim()
        ? Array.from(platform.trim()).slice(0, 32).join("")
        : "unknown";
    const rawReqId = typeof requestedDeviceId === "string" ? requestedDeviceId.trim() : "";
    const validReqId = /^[A-Za-z0-9_-]{8,64}$/.test(rawReqId) ? rawReqId : "";
    const ts = Date.now();

    if (validReqId) {
      const existingById = this.sql
        .exec("SELECT id FROM devices WHERE id = ? AND user_id = ?", validReqId, userId)
        .toArray();
      if (existingById.length > 0) {
        this.sql.exec(
          "UPDATE devices SET name = ?, platform = ?, token_hash = ?, last_seen_ms = ? WHERE id = ? AND user_id = ?",
          cleanName,
          cleanPlatform,
          tokenHash,
          ts,
          validReqId,
          userId
        );
        return { deviceId: validReqId, token };
      }
    }

    const staleCutoff = ts - 7 * 86_400_000;
    const sameKindRows = this.sql
      .exec(
        "SELECT id FROM devices WHERE user_id = ? AND name = ? AND platform = ? AND last_seen_ms < ?",
        userId,
        cleanName,
        cleanPlatform,
        staleCutoff
      )
      .toArray();
    for (const row of sameKindRows) {
      const rowId = String(row.id);
      if (this.ctx.getWebSockets(`device:${rowId}`).length === 0) {
        this.sql.exec("DELETE FROM devices WHERE id = ? AND user_id = ?", rowId, userId);
      }
    }

    let deviceId = crypto.randomUUID();
    if (validReqId) {
      const conflict = this.sql.exec("SELECT id FROM devices WHERE id = ?", validReqId).toArray();
      if (conflict.length === 0) {
        deviceId = validReqId;
      }
    }

    this.sql.exec(
      "INSERT INTO devices (id, user_id, name, platform, token_hash, created_at_ms, last_seen_ms) VALUES (?, ?, ?, ?, ?, ?, ?)",
      deviceId,
      userId,
      cleanName,
      cleanPlatform,
      tokenHash,
      ts,
      ts
    );
    return { deviceId, token };
  }

  broadcastUser(userId, excludeDeviceId, payloadText) {
    const sockets = this.ctx.getWebSockets(`user:${userId}`);
    for (const ws of sockets) {
      try {
        const meta = typeof ws.deserializeAttachment === "function" ? ws.deserializeAttachment() : null;
        if (excludeDeviceId && meta && meta.deviceId === excludeDeviceId) {
          continue;
        }
        ws.send(payloadText);
      } catch {
        // Abaikan kesalahan pengiriman pada koneksi yang sudah terputus
      }
    }
  }

  disconnectDevice(deviceId) {
    const sockets = this.ctx.getWebSockets(`device:${deviceId}`);
    for (const ws of sockets) {
      try {
        ws.close(1000, "device_revoked");
      } catch {
        // Abaikan koneksi yang sudah ditutup
      }
    }
  }

  async webSocketMessage(ws, message) {
    if (typeof message !== "string") return;
    try {
      const parsed = JSON.parse(message);
      if (parsed && parsed.type === "ping") {
        ws.send(JSON.stringify({ type: "pong", ts: Date.now() }));
      }
    } catch {
      // Abaikan format heartbeat yang tidak valid
    }
  }

  async webSocketClose(ws) {
    try {
      ws.close();
    } catch {
      // Abaikan kesalahan saat menutup koneksi
    }
  }

  async fetch(request) {
    this.ensureSchema();

    if (request.method === "OPTIONS") {
      return new Response(null, { status: 204, headers: BASE_HEADERS });
    }

    const url = new URL(request.url);
    const path = url.pathname.replace(/\/+$/, "") || "/";
    const method = request.method.toUpperCase();
    const cfg = this.getConfig();

    if (path === "/health" && method === "GET") {
      const row = this.sql.exec("SELECT EXISTS(SELECT 1 FROM users LIMIT 1) AS has_users").toArray()[0];
      const hasUsers = Boolean(row && Number(row.has_users) !== 0);
      const registrationOpen =
        cfg.allowRegister === "true"
          ? true
          : cfg.allowRegister === "false"
            ? false
            : !hasUsers;
      return jsonResp(200, {
        ok: true,
        version: "0.6.1-cf",
        allowRegister: cfg.allowRegister,
        registrationOpen,
        hasUsers,
        requiresInviteCode: Boolean(cfg.inviteCode),
      });
    }

    if (path === "/v1/adapters/latest" && method === "GET") {
      const rows = this.sql
        .exec(
          "SELECT version, raw_payload, signature, updated_at_ms FROM site_adapters_bundle WHERE id = 1"
        )
        .toArray();
      if (rows.length === 0) {
        return jsonError(404, "adapters_not_found", "Adaptor situs jarak jauh belum diterbitkan");
      }
      const row = rows[0];
      const version = Number(row.version);
      const etag = `"v${version}"`;
      const ifNoneMatch = (request.headers.get("If-None-Match") || "").trim();
      if (ifNoneMatch === etag || ifNoneMatch === `W/${etag}`) {
        return new Response(null, {
          status: 304,
          headers: {
            ...CORS_HEADERS,
            ETag: etag,
            "Cache-Control": "no-store",
            "X-Content-Type-Options": "nosniff",
          },
        });
      }
      return new Response(
        JSON.stringify({
          version,
          updatedAtMs: Number(row.updated_at_ms),
          rawPayload: String(row.raw_payload),
          signature: String(row.signature),
        }),
        {
          status: 200,
          headers: {
            ...BASE_HEADERS,
            ETag: etag,
          },
        }
      );
    }

    if (path === "/v1/adapters/latest" && method === "PUT") {
      if (!cfg.adapterAdminToken) {
        return jsonError(
          503,
          "admin_token_not_configured",
          "ADAPTER_ADMIN_TOKEN belum dikonfigurasi, tidak dapat menerbitkan adaptor situs"
        );
      }
      const providedToken = extractBearerToken(request, url);
      if (!providedToken || !constantTimeEqualText(providedToken, cfg.adapterAdminToken)) {
        return jsonError(401, "unauthorized", "Token administrator tidak valid");
      }
      const parsed = await readJsonBody(request, MAX_ADAPTER_PAYLOAD_BYTES + 64 * 1024);
      if (parsed.err) return parsed.err;
      const body = parsed.data;
      const version = Number(body.version);
      if (!Number.isInteger(version) || version <= 0) {
        return jsonError(400, "invalid_version", "version harus berupa bilangan bulat positif");
      }
      const rawPayload = typeof body.rawPayload === "string" ? body.rawPayload : "";
      const payloadErr = validateAdaptersRawPayload(rawPayload);
      if (payloadErr) {
        return jsonError(400, "invalid_payload", payloadErr);
      }
      const signature = typeof body.signature === "string" ? body.signature.trim() : "";
      const sigBytes = fromBase64Url(signature);
      if (!sigBytes || sigBytes.length !== 64 || /[+/=]/.test(signature)) {
        return jsonError(
          400,
          "invalid_signature",
          "signature harus berupa tanda tangan Ed25519 64 byte (Base64URL tanpa padding)"
        );
      }
      if (cfg.adapterPublicKeyB64) {
        const ok = await verifyAdapterSignature(
          version,
          rawPayload,
          signature,
          cfg.adapterPublicKeyB64
        );
        if (!ok) {
          return jsonError(400, "signature_mismatch", "Tanda tangan Ed25519 tidak cocok dengan ADAPTER_PUBLIC_KEY_B64");
        }
      }
      const existing = this.sql
        .exec("SELECT version FROM site_adapters_bundle WHERE id = 1")
        .toArray();
      const force = Boolean(body.force);
      if (!force && existing.length > 0 && version <= Number(existing[0].version)) {
        return jsonError(
          409,
          "version_conflict",
          `version harus lebih besar dari versi saat ini ${Number(existing[0].version)}`
        );
      }
      const updatedAtMs = Date.now();
      this.sql.exec(
        "INSERT OR REPLACE INTO site_adapters_bundle (id, version, raw_payload, signature, updated_at_ms) VALUES (1, ?, ?, ?, ?)",
        version,
        rawPayload,
        signature,
        updatedAtMs
      );
      return jsonResp(200, { ok: true, version, updatedAtMs });
    }

    if (path === "/v1/auth/register" && method === "POST") {
      const parsed = await readJsonBody(request, 16 * 1024);
      if (parsed.err) return parsed.err;
      const body = parsed.data;
      const normUser = normalizeUsername(body.username);
      if (normUser.err) return normUser.err;
      const validPwd = validatePasswordInput(body.password);
      if (validPwd.err) return validPwd.err;

      if (cfg.inviteCode) {
        const provided = typeof body.inviteCode === "string" ? body.inviteCode.trim() : "";
        if (!constantTimeEqualText(provided, cfg.inviteCode)) {
          return jsonError(403, "invalid_invite_code", "Kode undangan pendaftaran tidak valid");
        }
      }

      const pwdHash = await hashPassword(validPwd.password);
      const countRow = this.sql.exec("SELECT COUNT(*) AS cnt FROM users").toArray()[0];
      const userCount = Number(countRow?.cnt || 0);
      if (cfg.allowRegister === "false") {
        return jsonError(403, "register_disabled", "Server telah menutup pendaftaran");
      }
      if (cfg.allowRegister === "first_only" && userCount > 0) {
        return jsonError(403, "register_locked", "Akun administrator sudah ada, server telah otomatis menutup pendaftaran publik");
      }

      const existsRow = this.sql
        .exec("SELECT COUNT(*) AS cnt FROM users WHERE username = ?", normUser.username)
        .toArray()[0];
      if (Number(existsRow?.cnt || 0) > 0) {
        return jsonError(409, "username_taken", "Nama pengguna sudah digunakan");
      }

      const userId = crypto.randomUUID();
      this.sql.exec(
        "INSERT INTO users (id, username, password_hash, created_at_ms) VALUES (?, ?, ?, ?)",
        userId,
        normUser.username,
        pwdHash,
        Date.now()
      );
      const session = await this.createDeviceSession(
        userId,
        body.deviceName,
        body.platform,
        body.deviceId
      );
      return jsonResp(200, {
        userId,
        username: normUser.username,
        deviceId: session.deviceId,
        accessToken: session.token,
      });
    }

    if (path === "/v1/auth/login" && method === "POST") {
      const parsed = await readJsonBody(request, 16 * 1024);
      if (parsed.err) return parsed.err;
      const body = parsed.data;
      const normUser = normalizeUsername(body.username);
      if (normUser.err) return normUser.err;
      const rows = this.sql
        .exec("SELECT id, password_hash FROM users WHERE username = ?", normUser.username)
        .toArray();
      if (rows.length === 0) {
        return jsonError(401, "invalid_credentials", "Nama pengguna atau kata sandi salah");
      }
      const user = rows[0];
      const pwdOk = await verifyPassword(
        typeof body.password === "string" ? body.password : "",
        String(user.password_hash)
      );
      if (!pwdOk) {
        return jsonError(401, "invalid_credentials", "Nama pengguna atau kata sandi salah");
      }
      const userId = String(user.id);
      const session = await this.createDeviceSession(
        userId,
        body.deviceName,
        body.platform,
        body.deviceId
      );
      return jsonResp(200, {
        userId,
        username: normUser.username,
        deviceId: session.deviceId,
        accessToken: session.token,
      });
    }

    if (path === "/v1/auth/devices" && method === "GET") {
      const auth = await this.authenticate(request, url);
      if (auth.err) return auth.err;
      const rows = this.sql
        .exec(
          "SELECT id, name, platform, created_at_ms, last_seen_ms FROM devices WHERE user_id = ? ORDER BY last_seen_ms DESC",
          auth.userId
        )
        .toArray();
      return jsonResp(200, {
        username: auth.username,
        devices: rows.map((r) => ({
          deviceId: String(r.id),
          deviceName: String(r.name),
          platform: String(r.platform),
          createdAtMs: Number(r.created_at_ms),
          lastSeenMs: Number(r.last_seen_ms),
          current: String(r.id) === auth.deviceId,
        })),
      });
    }

    if (path.startsWith("/v1/auth/devices/") && method === "DELETE") {
      const auth = await this.authenticate(request, url);
      if (auth.err) return auth.err;
      const targetId = decodeURIComponent(path.slice("/v1/auth/devices/".length)).trim();
      if (!targetId) {
        return jsonError(404, "device_not_found", "Perangkat target tidak ditemukan");
      }
      const existing = this.sql
        .exec("SELECT id FROM devices WHERE id = ? AND user_id = ?", targetId, auth.userId)
        .toArray();
      if (existing.length === 0) {
        return jsonError(404, "device_not_found", "Perangkat target tidak ditemukan");
      }
      this.sql.exec("DELETE FROM devices WHERE id = ? AND user_id = ?", targetId, auth.userId);
      this.disconnectDevice(targetId);
      return jsonResp(200, { ok: true, revokedDeviceId: targetId });
    }

    if (path === "/v1/auth/logout" && method === "POST") {
      const auth = await this.authenticate(request, url);
      if (auth.err) return auth.err;
      this.sql.exec("DELETE FROM devices WHERE id = ? AND user_id = ?", auth.deviceId, auth.userId);
      this.disconnectDevice(auth.deviceId);
      return jsonResp(200, { ok: true });
    }

    if (path === "/v1/snapshot" && method === "GET") {
      const auth = await this.authenticate(request, url);
      if (auth.err) return auth.err;
      const metas = this.sql
        .exec(
          "SELECT revision, size_bytes, chunk_count, updated_at_ms FROM snapshots WHERE user_id = ?",
          auth.userId
        )
        .toArray();
      if (metas.length === 0) {
        return jsonResp(200, {
          exists: false,
          revision: 0,
          updatedAtMs: 0,
          sizeBytes: 0,
          payload: "",
        });
      }
      const meta = metas[0];
      const chunks = this.sql
        .exec(
          "SELECT chunk_text FROM snapshot_chunks WHERE user_id = ? ORDER BY chunk_index ASC",
          auth.userId
        )
        .toArray();
      const payload = chunks.map((c) => String(c.chunk_text)).join("");
      return jsonResp(200, {
        exists: true,
        revision: Number(meta.revision),
        updatedAtMs: Number(meta.updated_at_ms),
        sizeBytes: Number(meta.size_bytes),
        payload,
      });
    }

    if (path === "/v1/snapshot" && method === "PUT") {
      const auth = await this.authenticate(request, url);
      if (auth.err) return auth.err;
      const parsed = await readJsonBody(request, cfg.maxSnapshotBytes + 1024 * 1024);
      if (parsed.err) return parsed.err;
      const body = parsed.data;
      const cleanPayload = typeof body.payload === "string" ? body.payload.trim() : "";
      if (!cleanPayload) {
        return jsonError(400, "empty_payload", "Ciphertext snapshot tidak boleh kosong");
      }
      if (cleanPayload.length > cfg.maxSnapshotBytes) {
        return jsonError(413, "payload_too_large", "Ukuran snapshot melebihi batas server");
      }

      const curRows = this.sql
        .exec("SELECT revision FROM snapshots WHERE user_id = ?", auth.userId)
        .toArray();
      const currentRev = curRows.length > 0 ? Number(curRows[0].revision) : 0;
      if (body.expectedRevision !== undefined && body.expectedRevision !== null) {
        const expRev = Number(body.expectedRevision);
        if (expRev !== currentRev) {
          return jsonResp(409, {
            error: "revision_conflict",
            message: "Snapshot cloud telah diperbarui oleh perangkat lain, silakan tarik dan gabungkan lalu coba lagi",
            currentRevision: currentRev,
          });
        }
      }

      const nextRev = currentRev + 1;
      const updatedAtMs = Date.now();
      const chunkCount = Math.ceil(cleanPayload.length / SNAPSHOT_CHUNK_CHARS);

      this.ctx.storage.transactionSync(() => {
        this.sql.exec("DELETE FROM snapshot_chunks WHERE user_id = ?", auth.userId);
        for (let i = 0; i < chunkCount; i += 1) {
          const slice = cleanPayload.slice(i * SNAPSHOT_CHUNK_CHARS, (i + 1) * SNAPSHOT_CHUNK_CHARS);
          this.sql.exec(
            "INSERT INTO snapshot_chunks (user_id, chunk_index, chunk_text) VALUES (?, ?, ?)",
            auth.userId,
            i,
            slice
          );
        }
        this.sql.exec(
          `INSERT INTO snapshots (user_id, revision, size_bytes, chunk_count, updated_at_ms)
           VALUES (?, ?, ?, ?, ?)
           ON CONFLICT(user_id) DO UPDATE SET
             revision = excluded.revision,
             size_bytes = excluded.size_bytes,
             chunk_count = excluded.chunk_count,
             updated_at_ms = excluded.updated_at_ms`,
          auth.userId,
          nextRev,
          cleanPayload.length,
          chunkCount,
          updatedAtMs
        );
      });

      this.broadcastUser(
        auth.userId,
        auth.deviceId,
        JSON.stringify({
          type: "snapshot_updated",
          revision: nextRev,
          updatedAtMs,
          sourceDeviceId: auth.deviceId,
        })
      );

      return jsonResp(200, {
        ok: true,
        revision: nextRev,
        updatedAtMs,
        sizeBytes: cleanPayload.length,
      });
    }

    if (path === "/v1/events" && method === "POST") {
      const auth = await this.authenticate(request, url);
      if (auth.err) return auth.err;
      const parsed = await readJsonBody(request, 16 * 1024 * 1024);
      if (parsed.err) return parsed.err;
      const items = parsed.data.events;
      if (!Array.isArray(items) || items.length === 0) {
        return jsonError(400, "empty_events", "Daftar peristiwa tidak boleh kosong");
      }
      if (items.length > MAX_EVENTS_BATCH) {
        return jsonError(400, "too_many_events", "Maksimal 200 peristiwa inkremental dalam satu pengiriman");
      }
      const cleanItems = [];
      for (const ev of items) {
        const eventId = typeof ev?.eventId === "string" ? ev.eventId.trim() : "";
        const kind = typeof ev?.kind === "string" ? ev.kind.trim() : "";
        const entityId = typeof ev?.entityId === "string" ? ev.entityId.trim() : "";
        const ciphertext = typeof ev?.ciphertext === "string" ? ev.ciphertext.trim() : "";
        if (
          !eventId ||
          eventId.length > 128 ||
          !kind ||
          kind.length > 64 ||
          !entityId ||
          entityId.length > 192 ||
          !ciphertext ||
          ciphertext.length > MAX_EVENT_CIPHERTEXT_BYTES
        ) {
          return jsonError(400, "invalid_event", "Kolom peristiwa tidak valid atau melebihi batas ukuran");
        }
        cleanItems.push({ eventId, kind, entityId, ciphertext });
      }

      const ts = Date.now();
      const insertedEvents = [];
      let latestSeq = 0;

      this.ctx.storage.transactionSync(() => {
        for (const ev of cleanItems) {
          const dup = this.sql
            .exec("SELECT 1 FROM events WHERE user_id = ? AND event_id = ?", auth.userId, ev.eventId)
            .toArray();
          if (dup.length > 0) {
            continue;
          }
          this.sql.exec(
            "INSERT INTO events (user_id, event_id, device_id, kind, entity_id, ciphertext, created_at_ms) VALUES (?, ?, ?, ?, ?, ?, ?)",
            auth.userId,
            ev.eventId,
            auth.deviceId,
            ev.kind,
            ev.entityId,
            ev.ciphertext,
            ts
          );
          const seqRow = this.sql.exec("SELECT last_insert_rowid() AS seq").toArray()[0];
          insertedEvents.push({
            seq: Number(seqRow.seq),
            eventId: ev.eventId,
            deviceId: auth.deviceId,
            kind: ev.kind,
            entityId: ev.entityId,
            ciphertext: ev.ciphertext,
            createdAtMs: ts,
          });
        }
        const seqRow = this.sql
          .exec("SELECT COALESCE(MAX(seq), 0) AS latest_seq FROM events WHERE user_id = ?", auth.userId)
          .toArray()[0];
        latestSeq = Number(seqRow?.latest_seq || 0);
      });

      if (insertedEvents.length > 0) {
        this.broadcastUser(
          auth.userId,
          auth.deviceId,
          JSON.stringify({
            type: "events",
            latestSeq,
            sourceDeviceId: auth.deviceId,
            events: insertedEvents,
          })
        );
      }

      return jsonResp(200, {
        accepted: insertedEvents.length,
        latestSeq,
      });
    }

    if (path === "/v1/events" && method === "GET") {
      const auth = await this.authenticate(request, url);
      if (auth.err) return auth.err;
      const sinceRaw = Number(url.searchParams.get("since") || "0");
      const since = Number.isFinite(sinceRaw) && sinceRaw > 0 ? Math.floor(sinceRaw) : 0;
      const limitRaw = Number(url.searchParams.get("limit") || "100");
      const limit = Number.isFinite(limitRaw)
        ? Math.min(200, Math.max(1, Math.floor(limitRaw)))
        : 100;

      const latestRow = this.sql
        .exec("SELECT COALESCE(MAX(seq), 0) AS latest_seq FROM events WHERE user_id = ?", auth.userId)
        .toArray()[0];
      const latestSeq = Number(latestRow?.latest_seq || 0);

      const rows = this.sql
        .exec(
          "SELECT seq, event_id, device_id, kind, entity_id, ciphertext, created_at_ms FROM events WHERE user_id = ? AND seq > ? ORDER BY seq ASC LIMIT ?",
          auth.userId,
          since,
          limit + 1
        )
        .toArray();
      const hasMore = rows.length > limit;
      const slice = hasMore ? rows.slice(0, limit) : rows;
      return jsonResp(200, {
        latestSeq,
        hasMore,
        events: slice.map((r) => ({
          seq: Number(r.seq),
          eventId: String(r.event_id),
          deviceId: String(r.device_id),
          kind: String(r.kind),
          entityId: String(r.entity_id),
          ciphertext: String(r.ciphertext),
          createdAtMs: Number(r.created_at_ms),
        })),
      });
    }

    if (path === "/v1/ws" && method === "GET") {
      const auth = await this.authenticate(request, url);
      if (auth.err) return auth.err;
      const upgrade = (request.headers.get("upgrade") || "").toLowerCase();
      if (upgrade !== "websocket") {
        return jsonError(426, "upgrade_required", "Expected WebSocket upgrade");
      }

      const seqRow = this.sql
        .exec("SELECT COALESCE(MAX(seq), 0) AS latest_seq FROM events WHERE user_id = ?", auth.userId)
        .toArray()[0];
      const snapRow = this.sql
        .exec("SELECT revision FROM snapshots WHERE user_id = ?", auth.userId)
        .toArray()[0];
      const latestSeq = Number(seqRow?.latest_seq || 0);
      const snapshotRevision = Number(snapRow?.revision || 0);

      const pair = new WebSocketPair();
      const [client, server] = Object.values(pair);
      this.ctx.acceptWebSocket(server, [`user:${auth.userId}`, `device:${auth.deviceId}`]);
      server.serializeAttachment({ userId: auth.userId, deviceId: auth.deviceId });
      server.send(
        JSON.stringify({
          type: "welcome",
          deviceId: auth.deviceId,
          latestSeq,
          snapshotRevision,
        })
      );

      return new Response(null, { status: 101, webSocket: client });
    }

    if (path.startsWith("/v1/blobs/")) {
      const auth = await this.authenticate(request, url);
      if (auth.err) return auth.err;
      const sha256 = decodeURIComponent(path.slice("/v1/blobs/".length)).trim().toLowerCase();
      if (!SHA256_HEX_RE.test(sha256)) {
        return jsonError(400, "invalid_sha256", "Pengenal Blob harus berupa SHA-256 heksadesimal huruf kecil 64 karakter");
      }

      if (method === "HEAD") {
        const rows = this.sql
          .exec("SELECT size_bytes FROM blobs WHERE user_id = ? AND sha256 = ?", auth.userId, sha256)
          .toArray();
        return new Response(null, { status: rows.length > 0 ? 200 : 404, headers: CORS_HEADERS });
      }

      if (method === "PUT") {
        const bytes = new Uint8Array(await request.arrayBuffer());
        if (bytes.length === 0) {
          return jsonError(400, "empty_blob", "Isi Blob tidak boleh kosong");
        }
        if (bytes.length > cfg.maxBlobBytes) {
          return jsonError(413, "blob_too_large", "Ukuran Blob melebihi batas");
        }
        const actual = await sha256HexBytes(bytes);
        if (actual !== sha256) {
          return jsonError(400, "sha256_mismatch", "SHA-256 konten tidak cocok dengan jalur");
        }
        const exists = this.sql
          .exec("SELECT 1 FROM blobs WHERE user_id = ? AND sha256 = ?", auth.userId, sha256)
          .toArray();
        if (exists.length === 0) {
          const chunkCount = Math.ceil(bytes.length / BLOB_CHUNK_BYTES);
          const ts = Date.now();
          this.ctx.storage.transactionSync(() => {
            this.sql.exec(
              "DELETE FROM blob_chunks WHERE user_id = ? AND sha256 = ?",
              auth.userId,
              sha256
            );
            for (let i = 0; i < chunkCount; i += 1) {
              const part = bytes.subarray(i * BLOB_CHUNK_BYTES, (i + 1) * BLOB_CHUNK_BYTES);
              this.sql.exec(
                "INSERT INTO blob_chunks (user_id, sha256, chunk_index, chunk_data) VALUES (?, ?, ?, ?)",
                auth.userId,
                sha256,
                i,
                part
              );
            }
            this.sql.exec(
              "INSERT OR IGNORE INTO blobs (user_id, sha256, size_bytes, chunk_count, created_at_ms) VALUES (?, ?, ?, ?, ?)",
              auth.userId,
              sha256,
              bytes.length,
              chunkCount,
              ts
            );
          });
        }
        return jsonResp(200, { ok: true, sha256, sizeBytes: bytes.length });
      }

      if (method === "GET") {
        const metas = this.sql
          .exec(
            "SELECT size_bytes FROM blobs WHERE user_id = ? AND sha256 = ?",
            auth.userId,
            sha256
          )
          .toArray();
        if (metas.length === 0) {
          return jsonError(404, "blob_not_found", "Blob target tidak ditemukan");
        }
        const totalSize = Number(metas[0].size_bytes);
        const rows = this.sql
          .exec(
            "SELECT chunk_data FROM blob_chunks WHERE user_id = ? AND sha256 = ? ORDER BY chunk_index ASC",
            auth.userId,
            sha256
          )
          .toArray();
        const out = new Uint8Array(totalSize);
        let offset = 0;
        for (const r of rows) {
          const part = new Uint8Array(r.chunk_data);
          out.set(part, offset);
          offset += part.length;
        }
        return new Response(out, {
          status: 200,
          headers: {
            ...CORS_HEADERS,
            "Cache-Control": "no-store",
            "X-Content-Type-Options": "nosniff",
            "Content-Type": "application/octet-stream",
          },
        });
      }
    }

    return jsonError(404, "not_found", "Jalur endpoint tidak dikenal");
  }
}

export default {
  async fetch(request, env) {
    if (request.method === "OPTIONS") {
      return new Response(null, { status: 204, headers: BASE_HEADERS });
    }
    const id = env.SYNC_HUB.idFromName("primary");
    const stub = env.SYNC_HUB.get(id);
    return stub.fetch(request);
  },
};
