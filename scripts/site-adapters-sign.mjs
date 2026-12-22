#!/usr/bin/env node
import crypto from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ADAPTER_SIGN_PREFIX = "AMADP1";
const DEFAULT_PRIVATE_KEY_PATH = ".adapters-private.pem";

function usage(exitCode = 0) {
  console.log(`Usage:
  node scripts/site-adapters-sign.mjs keygen [--out .adapters-private.pem] [--force]
  node scripts/site-adapters-sign.mjs sign --input <adapters.json> --version <N> [--key .adapters-private.pem] [--out signed.json]
  node scripts/site-adapters-sign.mjs publish --input <adapters.json> --version <N> --url <SYNC_SERVER_URL> --token <ADAPTER_ADMIN_TOKEN> [--key .adapters-private.pem] [--force]

Env fallbacks:
  ADAPTER_PRIVATE_KEY_PATH  Path to Ed25519 private key PEM (default: .adapters-private.pem)
  SYNC_SERVER_URL           Sync Server base URL for publish
  ADAPTER_ADMIN_TOKEN       Admin bearer token for PUT /v1/adapters/latest`);
  process.exit(exitCode);
}

function parseArgs(argv) {
  const args = { _: [] };
  for (let i = 0; i < argv.length; i += 1) {
    const a = argv[i];
    if (a === "-h" || a === "--help") {
      args.help = true;
    } else if (a.startsWith("--")) {
      const key = a.slice(2);
      const next = argv[i + 1];
      if (!next || next.startsWith("--")) {
        args[key] = true;
      } else {
        args[key] = next;
        i += 1;
      }
    } else {
      args._.push(a);
    }
  }
  return args;
}

export function extractRawEd25519PublicKeyB64(publicKeyObj) {
  const spki = publicKeyObj.export({ format: "der", type: "spki" });
  const raw32 = spki.subarray(spki.length - 32);
  if (raw32.length !== 32) {
    throw new Error(`Unexpected Ed25519 public key length: ${raw32.length}`);
  }
  return raw32.toString("base64url");
}

export function validateAdaptersJson(rawPayload) {
  let parsed;
  try {
    parsed = JSON.parse(rawPayload);
  } catch (err) {
    throw new Error(`Invalid adapters JSON: ${err.message}`);
  }
  const list = Array.isArray(parsed)
    ? parsed
    : parsed && typeof parsed === "object" && Array.isArray(parsed.adapters)
      ? parsed.adapters
      : null;
  if (!list) {
    throw new Error("Adapters JSON must be an array or an object containing an `adapters` array");
  }
  for (const [idx, item] of list.entries()) {
    if (!item || typeof item !== "object") {
      throw new Error(`Adapter at index ${idx} must be an object`);
    }
    if (typeof item.id !== "string" || !item.id.trim()) {
      throw new Error(`Adapter at index ${idx} is missing non-empty \`id\``);
    }
    if (typeof item.name !== "string" || !item.name.trim()) {
      throw new Error(`Adapter "${item.id}" is missing non-empty \`name\``);
    }
    if (!Array.isArray(item.hostPatterns) || item.hostPatterns.length === 0) {
      throw new Error(`Adapter "${item.id}" must have non-empty \`hostPatterns\``);
    }
  }
  return list.length;
}

export function signAdaptersBundle({ version, rawPayload, privateKeyPem }) {
  const ver = Number(version);
  if (!Number.isInteger(ver) || ver <= 0) {
    throw new Error("`version` must be a positive integer");
  }
  validateAdaptersJson(rawPayload);

  const privateKey = crypto.createPrivateKey(privateKeyPem);
  const publicKey = crypto.createPublicKey(privateKey);
  const message = Buffer.from(`${ADAPTER_SIGN_PREFIX}.${ver}.${rawPayload}`, "utf8");
  const sig = crypto.sign(null, message, privateKey);
  if (sig.length !== 64) {
    throw new Error(`Unexpected Ed25519 signature length: ${sig.length}`);
  }
  const verified = crypto.verify(null, message, publicKey, sig);
  if (!verified) {
    throw new Error("Self-verification of Ed25519 signature failed");
  }
  return {
    version: ver,
    rawPayload,
    signature: sig.toString("base64url"),
    publicKeyB64: extractRawEd25519PublicKeyB64(publicKey),
  };
}

function cmdKeygen(args) {
  const outPath = path.resolve(String(args.out || DEFAULT_PRIVATE_KEY_PATH));
  if (fs.existsSync(outPath) && !args.force) {
    throw new Error(`Private key already exists at ${outPath}. Pass --force to overwrite.`);
  }
  const { publicKey, privateKey } = crypto.generateKeyPairSync("ed25519");
  const privatePem = privateKey.export({ format: "pem", type: "pkcs8" });
  const pubB64Url = extractRawEd25519PublicKeyB64(publicKey);
  const adminToken = crypto.randomBytes(32).toString("hex");

  fs.mkdirSync(path.dirname(outPath), { recursive: true });
  fs.writeFileSync(outPath, privatePem, { encoding: "utf8", mode: 0o600 });

  console.log(`Private key saved to: ${outPath} (keep this file secret; *.pem is gitignored)`);
  console.log("");
  console.log("1) Add to GitHub Actions Secrets (and optional local .env):");
  console.log(`   ADAPTER_PUBLIC_KEY_B64=${pubB64Url}`);
  console.log("");
  console.log("2) Set Cloudflare Worker secrets inside sync-server-cf/:");
  console.log("   npx wrangler secret put ADAPTER_ADMIN_TOKEN");
  console.log(`   -> paste: ${adminToken}`);
  console.log("   npx wrangler secret put ADAPTER_PUBLIC_KEY_B64");
  console.log(`   -> paste: ${pubB64Url}`);
}

function loadPrivateKeyPem(args) {
  const keyPath = path.resolve(
    String(args.key || process.env.ADAPTER_PRIVATE_KEY_PATH || DEFAULT_PRIVATE_KEY_PATH)
  );
  if (!fs.existsSync(keyPath)) {
    throw new Error(
      `Private key file not found at ${keyPath}. Run \`node scripts/site-adapters-sign.mjs keygen\` first.`
    );
  }
  return fs.readFileSync(keyPath, "utf8");
}

function cmdSign(args) {
  if (!args.input || !args.version) {
    throw new Error("`sign` requires --input <adapters.json> and --version <N>");
  }
  const rawPayload = fs.readFileSync(path.resolve(String(args.input)), "utf8").trim();
  const privateKeyPem = loadPrivateKeyPem(args);
  const bundle = signAdaptersBundle({
    version: args.version,
    rawPayload,
    privateKeyPem,
  });
  const payloadOut = {
    version: bundle.version,
    rawPayload: bundle.rawPayload,
    signature: bundle.signature,
  };
  const jsonText = JSON.stringify(payloadOut, null, 2);
  if (args.out) {
    const outPath = path.resolve(String(args.out));
    fs.writeFileSync(outPath, `${jsonText}\n`, "utf8");
    console.log(`Signed adapters v${bundle.version} written to ${outPath}`);
    console.log(`Public key (ADAPTER_PUBLIC_KEY_B64): ${bundle.publicKeyB64}`);
  } else {
    console.log(jsonText);
  }
}

async function cmdPublish(args) {
  const baseUrl = String(args.url || process.env.SYNC_SERVER_URL || "")
    .trim()
    .replace(/\/+$/, "");
  const token = String(args.token || process.env.ADAPTER_ADMIN_TOKEN || "").trim();
  if (!args.input || !args.version || !baseUrl || !token) {
    throw new Error(
      "`publish` requires --input <adapters.json>, --version <N>, --url <SYNC_SERVER_URL>, and --token <ADAPTER_ADMIN_TOKEN>"
    );
  }
  const rawPayload = fs.readFileSync(path.resolve(String(args.input)), "utf8").trim();
  const privateKeyPem = loadPrivateKeyPem(args);
  const bundle = signAdaptersBundle({
    version: args.version,
    rawPayload,
    privateKeyPem,
  });

  const endpoint = `${baseUrl}/v1/adapters/latest`;
  const resp = await fetch(endpoint, {
    method: "PUT",
    headers: {
      "Content-Type": "application/json",
      Authorization: `Bearer ${token}`,
    },
    body: JSON.stringify({
      version: bundle.version,
      rawPayload: bundle.rawPayload,
      signature: bundle.signature,
      force: Boolean(args.force),
    }),
  });
  const text = await resp.text();
  if (!resp.ok) {
    throw new Error(`Publish failed (HTTP ${resp.status}): ${text}`);
  }
  console.log(`Published adapters v${bundle.version} to ${endpoint}`);
  console.log(`Server response: ${text}`);

  const checkResp = await fetch(endpoint);
  const checkText = await checkResp.text();
  if (!checkResp.ok) {
    throw new Error(`Post-publish GET verification failed (HTTP ${checkResp.status}): ${checkText}`);
  }
  const checkJson = JSON.parse(checkText);
  if (checkJson.version !== bundle.version || checkJson.signature !== bundle.signature) {
    throw new Error("Post-publish GET verification returned mismatched version or signature");
  }
  console.log(`Verified GET ${endpoint} -> v${checkJson.version} (ETag: ${checkResp.headers.get("etag")})`);
}

async function main() {
  const args = parseArgs(process.argv.slice(2));
  const cmd = args._[0];
  if (args.help || !cmd) {
    usage(0);
  }
  if (cmd === "keygen") {
    cmdKeygen(args);
  } else if (cmd === "sign") {
    cmdSign(args);
  } else if (cmd === "publish") {
    await cmdPublish(args);
  } else {
    console.error(`Unknown subcommand: ${cmd}`);
    usage(1);
  }
}

const isCliEntry =
  process.argv[1] && path.resolve(process.argv[1]) === path.resolve(fileURLToPath(import.meta.url));

if (isCliEntry) {
  main().catch((err) => {
    console.error(`Error: ${err.message}`);
    process.exit(1);
  });
}
