import { indonesian } from "./locales/id";

export type AppLanguage = "en" | "id";

const LANGUAGE_STORAGE_KEY = "multi_account_manager_language";
const translations: Readonly<Record<string, string>> = indonesian;

function loadLanguage(): AppLanguage {
  try {
    const saved = localStorage.getItem(LANGUAGE_STORAGE_KEY);
    if (saved === "en" || saved === "id") return saved;
  } catch {
  }
  return "en";
}

let language = loadLanguage();
document.documentElement.lang = language;
document.title = "Multi Account Manager";

export function getLanguage(): AppLanguage {
  return language;
}

export function setLanguage(next: AppLanguage): void {
  language = next;
  document.documentElement.lang = next;
  document.title = "Multi Account Manager";
  try {
    localStorage.setItem(LANGUAGE_STORAGE_KEY, next);
  } catch {
  }
}

export function escapeHtml(value: string): string {
  return value
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

type MessageValue = string | number | boolean | null | undefined;

function interpolate(message: string, values: MessageValue[]): string {
  if (values.length === 0) return message;
  return message.replace(/\{(\d+)\}/g, (placeholder, index) =>
    Number(index) < values.length ? String(values[Number(index)]) : placeholder
  );
}

export function t(source: string, ...values: MessageValue[]): string {
  const message =
    language === "id" && Object.hasOwn(translations, source) ? translations[source] : source;
  return interpolate(message, values);
}

export function tHtml(source: string, ...values: MessageValue[]): string {
  const message =
    language === "id" && Object.hasOwn(translations, source)
      ? escapeHtml(translations[source])
      : source;
  return interpolate(message, values);
}

const BACKEND_ID_TO_EN: Readonly<Record<string, string>> = {
  "Batas harian": "Daily limit",
  "Batas bulanan": "Monthly limit",
  "Batas mingguan": "Weekly limit",
  "Batas 5 jam": "5h limit",
  "5 jam": "5h",
  "Harian": "Daily",
  "Bulanan": "Monthly",
  "Mingguan": "Weekly",
  "Tambahan": "Extra",
  "Kuota tambahan": "Extra quota",
  "Kuota dasar": "Base quota",
  "Kuota gratis": "Free quota",
  "Berlangganan": "Subscribed",
  "Gratis": "Free",
  "Tak terbatas": "Unlimited",
  "Kuota cukup": "Sufficient quota",
  "Kuota rendah": "Low quota",
  "Kuota habis": "Quota depleted",
  "Habis": "Depleted",
  "Penuh": "Full",
  "Dibatasi": "Rate limited",
  "Tidak pernah kedaluwarsa": "Never expires",
  "Menyinkronkan kuota…": "Syncing quota…",
  "Protokol terhubung": "Connected",
  "Dot terhubung": "Dot connected",
  "Segera direset": "Resetting soon",
  "Kredit tersedia": "Credits available",
  "Kredit tak terbatas": "Unlimited credits",
  "Normal": "Normal",
  "Tersedia": "Available",
  "Paket": "Plan",
  "Hari ini": "Today",
  "Tes koneksi cloud berhasil": "Cloud connection verified",
  "Tes koneksi WebDAV berhasil": "WebDAV connection verified",
  "Diunggah terenkripsi ke cloud": "Encrypted & uploaded to cloud",
  "Ditarik dan digabungkan dari cloud": "Pulled and merged from cloud",
  "Sinkronisasi otomatis selesai": "Auto sync completed",
  "Sinkronisasi otomatis nonaktif": "Auto sync is off",
  "Dihentikan manual": "Stopped manually",
  "Loop diblokir": "Idle loop blocked",
  "Menunggu konfirmasi": "Waiting for approval",
  "Perlu otorisasi": "Authorization required",
  "Selesai": "Done",
  "Gagal": "Failed",
  "Akun masuk": "Signed-in account",
  "Akun menunggu masuk": "Pending sign-in",
  "Impor gagal": "Import failed",
};

const BACKEND_EN_TO_ID: Readonly<Record<string, string>> = Object.fromEntries(
  Object.entries(BACKEND_ID_TO_EN).map(([idText, enText]) => [enText, idText])
);

const BACKEND_PATTERNS_ID_TO_EN: ReadonlyArray<[RegExp, string]> = [
  [/^Terpakai\s+(\d+(?:\.\d+)?%)$/i, "Used $1"],
  [/^Sisa\s+(\d+(?:\.\d+)?%)$/i, "$1 left"],
  [/^Sisa\s+(\d+)\s*hari$/i, "$1d left"],
  [/^Sisa\s+(\d+)\s*jam$/i, "$1h left"],
  [/^Sisa\s+(\d+)\s*menit$/i, "$1m left"],
  [/^Reset dalam\s+(.+)$/i, "Resets in $1"],
  [/^Reset pada\s+(.+)$/i, "Resets at $1"],
  [/^Berlaku\s+(.+)$/i, "Valid for $1"],
];

function translateSegment(segment: string): string {
  const trimmed = segment.trim();
  if (!trimmed) return segment;
  if (language === "id") {
    if (Object.hasOwn(BACKEND_EN_TO_ID, trimmed)) return BACKEND_EN_TO_ID[trimmed];
    if (Object.hasOwn(translations, trimmed)) return translations[trimmed];
    return segment;
  }
  if (Object.hasOwn(BACKEND_ID_TO_EN, trimmed)) return BACKEND_ID_TO_EN[trimmed];
  for (const [pattern, replacement] of BACKEND_PATTERNS_ID_TO_EN) {
    if (pattern.test(trimmed)) {
      return trimmed.replace(pattern, replacement);
    }
  }
  return segment;
}

export function tBackend(raw: string | null | undefined): string {
  if (!raw) return "";
  if (raw.includes(" · ")) {
    return raw.split(" · ").map(translateSegment).join(" · ");
  }
  return translateSegment(raw);
}
