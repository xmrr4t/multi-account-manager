use crate::storage::{NajamMailTestResult, DEFAULT_NAJAM_MAIL_BASE_URL};
use serde::Deserialize;
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use url::Url;

#[derive(Debug, Clone, Deserialize)]
pub struct NajamMailboxSummaryItem {
  pub id: String,
  #[serde(default)]
  pub from: String,
  #[serde(default)]
  pub subject: String,
  #[serde(default)]
  pub date: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NajamMailboxResponse {
  #[serde(default)]
  pub address: String,
  #[serde(default)]
  pub count: usize,
  #[serde(default)]
  pub messages: Vec<NajamMailboxSummaryItem>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NajamEmailDetail {
  pub id: String,
  #[serde(default)]
  pub from: String,
  #[serde(default)]
  pub to: String,
  #[serde(default)]
  pub subject: String,
  #[serde(default)]
  pub text: String,
  #[serde(default)]
  pub html: String,
}

#[derive(Debug, Clone)]
pub struct NajamOtpMatch {
  pub code: String,
  pub message_id: String,
  pub subject: String,
  pub from: String,
}

pub fn normalize_base_url(raw: &str) -> Result<String, String> {
  let trimmed = raw.trim().trim_end_matches('/');
  let candidate = if trimmed.is_empty() {
    DEFAULT_NAJAM_MAIL_BASE_URL
  } else {
    trimmed
  };
  let parsed =
    Url::parse(candidate).map_err(|_| "Invalid Najam Mail URL format".to_string())?;
  let host = parsed
    .host_str()
    .map(|h| h.to_ascii_lowercase())
    .unwrap_or_default();
  if host.is_empty() {
    return Err("Najam Mail URL is missing a host".to_string());
  }
  let is_local = host == "localhost" || host == "127.0.0.1";
  if parsed.scheme() != "https" && !(parsed.scheme() == "http" && is_local) {
    return Err("Najam Mail URL must use HTTPS (or http://localhost for local dev)".to_string());
  }
  if parsed.query().is_some() || parsed.fragment().is_some() {
    return Err("Najam Mail URL must not contain query parameters or fragments".to_string());
  }
  Ok(candidate.to_string())
}

fn build_najam_client(timeout_secs: u64) -> Result<reqwest::Client, String> {
  crate::platform::new_reqwest_client_builder_with_alpn(true)
    .connect_timeout(Duration::from_secs(10))
    .timeout(Duration::from_secs(timeout_secs))
    .user_agent("MultiAccountManager/NajamMailClient")
    .build()
    .map_err(|e| format!("Failed to initialize Najam Mail HTTP client: {e}"))
}

fn validate_api_key(raw: &str) -> Result<&str, String> {
  let key = raw.trim();
  if key.is_empty() {
    return Err("Najam Mail API key is required".to_string());
  }
  if key.contains('\r') || key.contains('\n') {
    return Err("Najam Mail API key contains invalid characters".to_string());
  }
  Ok(key)
}

pub async fn test_connection(
  raw_base_url: &str,
  raw_api_key: &str,
) -> Result<NajamMailTestResult, String> {
  let base_url = normalize_base_url(raw_base_url)?;
  let api_key = validate_api_key(raw_api_key)?;
  let client = build_najam_client(12)?;

  let url = format!("{base_url}/api/v1/user/inboxes");
  let resp = client
    .get(&url)
    .header("X-API-Key", api_key)
    .header(reqwest::header::ACCEPT, "application/json")
    .send()
    .await
    .map_err(|e| format!("Failed to reach Najam Mail ({base_url}): {e}"))?;

  let status = resp.status();
  let body = resp.text().await.unwrap_or_default();
  if status.as_u16() == 401 || status.as_u16() == 403 {
    return Ok(NajamMailTestResult {
      ok: false,
      base_url,
      inbox_count: None,
      message: "Invalid or revoked Najam Mail API key (HTTP 401)".to_string(),
    });
  }
  if !status.is_success() {
    return Ok(NajamMailTestResult {
      ok: false,
      base_url,
      inbox_count: None,
      message: format!("Najam Mail returned HTTP {}", status.as_u16()),
    });
  }

  let inbox_count = serde_json::from_str::<serde_json::Value>(&body)
    .ok()
    .and_then(|v| {
      v.as_array()
        .map(|a| a.len())
        .or_else(|| v.get("inboxes").and_then(|a| a.as_array()).map(|a| a.len()))
    });

  let msg = match inbox_count {
    Some(n) => format!("Connected to Najam Mail ({n} dashboard inbox(es))"),
    None => "Connected to Najam Mail API successfully".to_string(),
  };

  Ok(NajamMailTestResult {
    ok: true,
    base_url,
    inbox_count,
    message: msg,
  })
}

pub async fn list_mailbox_messages(
  base_url: &str,
  api_key: &str,
  address: &str,
  limit: usize,
) -> Result<NajamMailboxResponse, String> {
  let clean_base = normalize_base_url(base_url)?;
  let clean_key = validate_api_key(api_key)?;
  let client = build_najam_client(15)?;

  let url = format!("{clean_base}/api/v1/mailbox");
  let limit_str = limit.clamp(1, 200).to_string();
  let resp = client
    .get(&url)
    .header("X-API-Key", clean_key)
    .header(reqwest::header::ACCEPT, "application/json")
    .query(&[("address", address), ("limit", limit_str.as_str())])
    .send()
    .await
    .map_err(|e| format!("Failed to query Najam Mail mailbox: {e}"))?;

  let status = resp.status();
  let body = resp.text().await.unwrap_or_default();
  if status.as_u16() == 401 || status.as_u16() == 403 {
    return Err("Najam Mail API key is invalid or revoked (HTTP 401)".to_string());
  }
  if !status.is_success() {
    return Err(format!(
      "Najam Mail mailbox request failed (HTTP {})",
      status.as_u16()
    ));
  }

  serde_json::from_str::<NajamMailboxResponse>(&body)
    .map_err(|e| format!("Failed to parse Najam Mail mailbox response: {e}"))
}

pub async fn fetch_message_detail(
  base_url: &str,
  api_key: &str,
  message_id: &str,
  mailbox: &str,
) -> Result<NajamEmailDetail, String> {
  let clean_base = normalize_base_url(base_url)?;
  let clean_key = validate_api_key(api_key)?;
  let client = build_najam_client(15)?;

  let mut url = Url::parse(&format!("{clean_base}/api/v1/message/"))
    .map_err(|_| "Invalid Najam Mail message URL".to_string())?;
  {
    let mut segs = url
      .path_segments_mut()
      .map_err(|_| "Invalid Najam Mail message URL".to_string())?;
    segs.pop_if_empty();
    segs.push(message_id);
  }

  let resp = client
    .get(url)
    .header("X-API-Key", clean_key)
    .header(reqwest::header::ACCEPT, "application/json")
    .query(&[("mailbox", mailbox)])
    .send()
    .await
    .map_err(|e| format!("Failed to read Najam Mail message: {e}"))?;

  let status = resp.status();
  let body = resp.text().await.unwrap_or_default();
  if status.as_u16() == 401 || status.as_u16() == 403 {
    return Err("Najam Mail API key is invalid or revoked (HTTP 401)".to_string());
  }
  if !status.is_success() {
    return Err(format!(
      "Najam Mail message request failed (HTTP {})",
      status.as_u16()
    ));
  }

  serde_json::from_str::<NajamEmailDetail>(&body)
    .map_err(|e| format!("Failed to parse Najam Mail message body: {e}"))
}

pub async fn snapshot_mailbox_ids(
  base_url: &str,
  api_key: &str,
  address: &str,
) -> Result<HashSet<String>, String> {
  let resp = list_mailbox_messages(base_url, api_key, address, 30).await?;
  Ok(resp.messages.into_iter().map(|m| m.id).collect())
}

fn looks_like_muse_or_meta_otp_summary(item: &NajamMailboxSummaryItem) -> bool {
  let hay = format!("{} {}", item.from, item.subject).to_ascii_lowercase();
  const HINTS: &[&str] = &[
    "meta",
    "muse",
    "facebook",
    "hatch",
    "code",
    "kode",
    "verif",
    "otp",
    "login",
    "log in",
    "sign in",
    "masuk",
    "security",
    "confirm",
    "konfirmasi",
  ];
  HINTS.iter().any(|h| hay.contains(h))
}

#[allow(clippy::too_many_arguments)]
pub async fn poll_for_muse_otp(
  base_url: &str,
  api_key: &str,
  address: &str,
  seen_ids: &mut HashSet<String>,
  cancel: &AtomicBool,
  timeout: Duration,
) -> Result<NajamOtpMatch, String> {
  let deadline = tokio::time::Instant::now() + timeout;
  let mut consecutive_errors = 0u32;

  loop {
    if cancel.load(Ordering::SeqCst) {
      return Err("Cancelled by user".to_string());
    }
    if tokio::time::Instant::now() >= deadline {
      return Err("Timed out waiting for Muse OTP email in Najam Mail".to_string());
    }

    match list_mailbox_messages(base_url, api_key, address, 20).await {
      Ok(mailbox) => {
        consecutive_errors = 0;
        let mut unseen: Vec<NajamMailboxSummaryItem> = mailbox
          .messages
          .into_iter()
          .filter(|m| !seen_ids.contains(&m.id))
          .collect();

        // Prioritize Meta/Muse/verification messages first while keeping newest-first order.
        unseen.sort_by_key(|m| !looks_like_muse_or_meta_otp_summary(m));

        for summary in unseen {
          if cancel.load(Ordering::SeqCst) {
            return Err("Cancelled by user".to_string());
          }
          match fetch_message_detail(base_url, api_key, &summary.id, address).await {
            Ok(detail) => {
              seen_ids.insert(summary.id.clone());
              if let Some(code) =
                extract_otp_code(&detail.subject, &detail.text, &detail.html)
              {
                return Ok(NajamOtpMatch {
                  code,
                  message_id: detail.id,
                  subject: detail.subject,
                  from: detail.from,
                });
              }
            }
            Err(err) => {
              if err.contains("HTTP 401") {
                return Err(err);
              }
            }
          }
        }
      }
      Err(err) => {
        if err.contains("HTTP 401") {
          return Err(err);
        }
        consecutive_errors += 1;
        if consecutive_errors >= 6 {
          return Err(err);
        }
      }
    }

    for _ in 0..9 {
      if cancel.load(Ordering::SeqCst) {
        return Err("Cancelled by user".to_string());
      }
      if tokio::time::Instant::now() >= deadline {
        break;
      }
      tokio::time::sleep(Duration::from_millis(200)).await;
    }
  }
}

fn strip_html_to_text(html: &str) -> String {
  let mut out = String::with_capacity(html.len().min(32_768));
  let lower = html.to_ascii_lowercase();
  let bytes = html.as_bytes();
  let lbytes = lower.as_bytes();
  let mut i = 0usize;
  let mut in_tag = false;
  while i < bytes.len() {
    if !in_tag && bytes[i] == b'<' {
      if lbytes[i..].starts_with(b"<style") {
        if let Some(end) = lower[i..].find("</style>") {
          i += end + 8;
          out.push(' ');
          continue;
        }
      } else if lbytes[i..].starts_with(b"<script") {
        if let Some(end) = lower[i..].find("</script>") {
          i += end + 9;
          out.push(' ');
          continue;
        }
      }
      in_tag = true;
      out.push(' ');
      i += 1;
      continue;
    }
    if in_tag {
      if bytes[i] == b'>' {
        in_tag = false;
      }
      i += 1;
      continue;
    }
    if let Some(ch) = html[i..].chars().next() {
      out.push(ch);
      i += ch.len_utf8();
    } else {
      break;
    }
  }
  out
    .replace("&nbsp;", " ")
    .replace("&amp;", "&")
    .replace("&#39;", "'")
    .replace("&quot;", "\"")
    .replace("&lt;", "<")
    .replace("&gt;", ">")
}

fn is_token_boundary(bytes: &[u8], idx: Option<usize>) -> bool {
  let Some(pos) = idx else {
    return true;
  };
  if pos >= bytes.len() {
    return true;
  }
  let b = bytes[pos];
  !b.is_ascii_alphanumeric() && b != b'#' && b != b'_'
}

fn clamp_floor_char_boundary(s: &str, mut idx: usize) -> usize {
  idx = idx.min(s.len());
  while idx > 0 && !s.is_char_boundary(idx) {
    idx -= 1;
  }
  idx
}

fn clamp_ceil_char_boundary(s: &str, mut idx: usize) -> usize {
  idx = idx.min(s.len());
  while idx < s.len() && !s.is_char_boundary(idx) {
    idx += 1;
  }
  idx
}

fn score_otp_candidate(source: &str, start: usize, end: usize, digits: &str, base_weight: i32) -> i32 {
  let mut score = base_weight;
  let len = digits.len();
  if len == 6 {
    score += 30;
  } else if len == 8 {
    score += 22;
  } else {
    score += 10;
  }

  // Reject obvious calendar years or repeated-zero placeholders.
  if digits.bytes().all(|b| b == b'0') {
    return -1000;
  }

  // Inspect surrounding context window.
  let win_start = clamp_floor_char_boundary(source, start.saturating_sub(96));
  let win_end = clamp_ceil_char_boundary(source, (end + 96).min(source.len()));
  let ctx = source[win_start..win_end].to_ascii_lowercase();

  const POSITIVE_KWS: &[(&str, i32)] = &[
    ("verification code", 45),
    ("kode verifikasi", 45),
    ("login code", 45),
    ("kode masuk", 45),
    ("security code", 40),
    ("kode keamanan", 40),
    ("one-time code", 40),
    ("confirmation code", 40),
    ("kode konfirmasi", 40),
    ("otp", 35),
    ("code", 25),
    ("kode", 25),
    ("verify", 18),
    ("verifikasi", 18),
    ("meta", 12),
    ("muse", 12),
    ("sign in", 12),
    ("log in", 12),
  ];
  for (kw, bonus) in POSITIVE_KWS {
    if ctx.contains(kw) {
      score += *bonus;
    }
  }

  // Penalize URL / CSS / color / phone / zip contexts.
  let near_start = clamp_floor_char_boundary(source, start.saturating_sub(24));
  let near_end = clamp_ceil_char_boundary(source, (end + 24).min(source.len()));
  let near = source[near_start..near_end].to_ascii_lowercase();
  if near.contains("http://")
    || near.contains("https://")
    || near.contains("rgb(")
    || near.contains("color:")
    || near.contains("font-size")
    || near.contains("padding")
    || near.contains("margin")
    || near.contains("tel:")
    || near.contains("copyright")
  {
    score -= 90;
  }

  score
}

fn collect_otp_candidates(source: &str, base_weight: i32, out: &mut Vec<(i32, String)>) {
  let bytes = source.as_bytes();
  let mut i = 0usize;
  while i < bytes.len() {
    if !bytes[i].is_ascii_digit() {
      i += 1;
      continue;
    }
    if i > 0 && !is_token_boundary(bytes, Some(i - 1)) {
      while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
      }
      continue;
    }

    // 1. Contiguous 6-digit or 8-digit sequence.
    let start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
      i += 1;
    }
    let run_len = i - start;
    if (run_len == 6 || run_len == 8) && is_token_boundary(bytes, Some(i)) {
      let digits = &source[start..i];
      let score = score_otp_candidate(source, start, i, digits, base_weight);
      if score > 0 {
        out.push((score, digits.to_string()));
      }
      continue;
    }

    // 2. Grouped 3+3 (e.g. "123 456" / "123-456") or 4+4 (e.g. "1234 5678" / "1234-5678").
    if (run_len == 3 || run_len == 4)
      && i + 1 + run_len <= bytes.len()
      && (bytes[i] == b' ' || bytes[i] == b'-')
      && bytes[i + 1..i + 1 + run_len]
        .iter()
        .all(|b| b.is_ascii_digit())
      && is_token_boundary(bytes, Some(i + 1 + run_len))
    {
      let end = i + 1 + run_len;
      let digits = format!("{}{}", &source[start..i], &source[i + 1..end]);
      let score = score_otp_candidate(source, start, end, &digits, base_weight - 5);
      if score > 0 {
        out.push((score, digits));
      }
      i = end;
    }
  }
}

pub fn extract_otp_code(subject: &str, text: &str, html: &str) -> Option<String> {
  let mut candidates: Vec<(i32, String)> = Vec::new();
  if !subject.trim().is_empty() {
    collect_otp_candidates(subject, 35, &mut candidates);
  }
  if !text.trim().is_empty() {
    collect_otp_candidates(text, 25, &mut candidates);
  }
  if !html.trim().is_empty() {
    let stripped = strip_html_to_text(html);
    collect_otp_candidates(&stripped, 15, &mut candidates);
  }
  candidates.sort_by(|a, b| b.0.cmp(&a.0));
  candidates.into_iter().next().map(|(_, code)| code)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn normalize_base_url_defaults_and_validates() {
    assert_eq!(
      normalize_base_url("").unwrap(),
      "https://mail.najam.web.id"
    );
    assert_eq!(
      normalize_base_url("https://mail.najam.web.id/").unwrap(),
      "https://mail.najam.web.id"
    );
    assert_eq!(
      normalize_base_url("http://localhost:8080/").unwrap(),
      "http://localhost:8080"
    );
    assert!(normalize_base_url("http://mail.najam.web.id").is_err());
    assert!(normalize_base_url("https://mail.najam.web.id/?foo=1").is_err());
  }

  #[test]
  fn extract_otp_from_meta_subject_and_text() {
    assert_eq!(
      extract_otp_code(
        "482910 is your Meta login code",
        "Enter 482910 to log in to Meta.",
        ""
      ),
      Some("482910".to_string())
    );
    assert_eq!(
      extract_otp_code(
        "Kode verifikasi Meta Anda",
        "Gunakan kode verifikasi 739 204 untuk masuk ke akun Anda.",
        ""
      ),
      Some("739204".to_string())
    );
  }

  #[test]
  fn extract_otp_from_html_ignores_style_hex() {
    let html = r#"<html><head><style>.btn { color: #123456; padding: 12px; }</style></head>
      <body><p>Your verification code for Muse is <strong>84920135</strong>.</p></body></html>"#;
    assert_eq!(
      extract_otp_code("Verify your email", "", html),
      Some("84920135".to_string())
    );
  }
}
