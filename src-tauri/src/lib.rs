#[cfg(desktop)]
mod browser_bridge;
mod desktop_tools;
mod doc_extract;
mod extensions;
mod group_orchestrator;
mod group_transport;
#[cfg(desktop)]
mod im_channel;
#[cfg(desktop)]
mod mcp_bridge;
mod najam_mail;
mod note_agent;
mod observability;
mod platform;
mod protocol_client;
mod protocol_cue;
mod protocol_dot;
mod protocol_gemini;
mod protocol_hark;
mod protocol_muse;
mod protocol_xiaodou;
mod providers;
mod proxy_bridge;
mod self_hosted_sync;
mod session_manager;
mod singbox_sidecar;
mod site_adapters;
mod storage;
mod sync_bundle;
mod updater;

use platform::ProxyTestResult;
use session_manager::{
  CachedMediaPayload, ImportSyncBundleResponse, ManagerSnapshot, ScanQrResult, SessionManager,
  APP_TITLE,
};
use site_adapters::SiteAdaptersSnapshot;
use storage::{
  AccountKey, BrowserBridgeStatus, ComputerUseSettings, ExternalAgentKind,
  GroupMemberRole, GroupSharedSkill, GroupWorkflowMode, ImChannelConfig, ImChannelRuntimeStatus,
  ImWechatQrPollResult, ImWechatQrStartResult, LocalMcpStatus, McpServerConfig, McpToolTestResult,
  SubscriptionNode,
};
use sync_bundle::{
  CloudSyncConfigQrResult, CloudSyncPushResult, CloudSyncRequestConfig, CloudSyncTestResult,
  ExportSyncBundleResponse, LanSyncShareInfo, WebDavPushResult, WebDavTestResult,
};
#[cfg(desktop)]
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Manager, State};
use updater::{InstallUpdateOutcome, InstallUpdateRequest, UpdateCheckResult};

#[cfg(desktop)]
static QUIT_REQUESTED: AtomicBool = AtomicBool::new(false);

#[cfg(desktop)]
static MANAGER_UI_MOUNTED: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
static MAIN_WINDOW_SHOWN: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
static PENDING_INITIAL_MAXIMIZE: AtomicBool = AtomicBool::new(false);

#[cfg(desktop)]
fn desktop_window_bg_color(dark: bool) -> tauri::webview::Color {
  if dark {
    tauri::webview::Color(15, 20, 31, 255)
  } else {
    tauri::webview::Color(245, 247, 251, 255)
  }
}

#[cfg(windows)]
fn reveal_main_window_once(app: &AppHandle) {
  if MAIN_WINDOW_SHOWN.swap(true, Ordering::SeqCst) {
    return;
  }
  let should_max = PENDING_INITIAL_MAXIMIZE.swap(false, Ordering::SeqCst);
  if let Some(win) = app.get_window("main") {
    if should_max {
      let _ = win.maximize();
    }
    let _ = win.show();
    let _ = win.set_focus();
  }
}

#[cfg(desktop)]
struct TrayItems {
  toggle: tauri::menu::MenuItem<tauri::Wry>,
  quit: tauri::menu::MenuItem<tauri::Wry>,
}

#[cfg(desktop)]
const DESKTOP_WINDOW_STATE_FILE: &str = "window-state.json";
#[cfg(desktop)]
const DEFAULT_MAIN_WIDTH: f64 = 1240.0;
#[cfg(desktop)]
const DEFAULT_MAIN_HEIGHT: f64 = 800.0;
#[cfg(desktop)]
const MIN_MAIN_WIDTH: f64 = 760.0;
#[cfg(desktop)]
const MIN_MAIN_HEIGHT: f64 = 520.0;

#[cfg(desktop)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct DesktopWindowState {
  width: f64,
  height: f64,
  #[serde(default, skip_serializing_if = "Option::is_none")]
  x: Option<i32>,
  #[serde(default, skip_serializing_if = "Option::is_none")]
  y: Option<i32>,
  #[serde(default)]
  maximized: bool,
  #[serde(default, skip_serializing_if = "Option::is_none")]
  dark: Option<bool>,
}

#[cfg(desktop)]
impl Default for DesktopWindowState {
  fn default() -> Self {
    Self {
      width: DEFAULT_MAIN_WIDTH,
      height: DEFAULT_MAIN_HEIGHT,
      x: None,
      y: None,
      maximized: false,
      dark: None,
    }
  }
}

#[cfg(desktop)]
impl DesktopWindowState {
  fn sanitize(mut self) -> Self {
    if !self.width.is_finite() || self.width < MIN_MAIN_WIDTH {
      self.width = DEFAULT_MAIN_WIDTH;
    } else {
      self.width = self.width.clamp(MIN_MAIN_WIDTH, 7680.0);
    }
    if !self.height.is_finite() || self.height < MIN_MAIN_HEIGHT {
      self.height = DEFAULT_MAIN_HEIGHT;
    } else {
      self.height = self.height.clamp(MIN_MAIN_HEIGHT, 4320.0);
    }
    if matches!(self.x, Some(x) if x <= -16_000) || matches!(self.y, Some(y) if y <= -16_000) {
      self.x = None;
      self.y = None;
    }
    self
  }
}

#[cfg(desktop)]
struct DesktopWindowStateManager {
  path: std::path::PathBuf,
  state: std::sync::Mutex<DesktopWindowState>,
}

#[cfg(desktop)]
impl DesktopWindowStateManager {
  fn load(app_data_dir: &std::path::Path) -> (Arc<Self>, bool) {
    let path = app_data_dir.join(DESKTOP_WINDOW_STATE_FILE);
    let parsed = std::fs::read_to_string(&path)
      .ok()
      .and_then(|raw| serde_json::from_str::<DesktopWindowState>(&raw).ok())
      .map(DesktopWindowState::sanitize);
    let has_saved = parsed.is_some();
    let initial = parsed.unwrap_or_default();
    (
      Arc::new(Self {
        path,
        state: std::sync::Mutex::new(initial),
      }),
      has_saved,
    )
  }

  fn snapshot(&self) -> DesktopWindowState {
    self
      .state
      .lock()
      .map(|g| g.clone())
      .unwrap_or_default()
  }

  fn capture_from_window(&self, win: &tauri::Window) {
    if win.is_minimized().unwrap_or(false) || !win.is_visible().unwrap_or(true) {
      return;
    }
    let is_maximized = win.is_maximized().unwrap_or(false);
    let Ok(mut st) = self.state.lock() else {
      return;
    };
    st.maximized = is_maximized;
    if !is_maximized {
      if let (Ok(size), Ok(scale)) = (win.inner_size(), win.scale_factor()) {
        if size.width > 0 && size.height > 0 && scale.is_finite() && scale > 0.0 {
          let logical_w = (size.width as f64) / scale;
          let logical_h = (size.height as f64) / scale;
          if logical_w >= MIN_MAIN_WIDTH && logical_h >= MIN_MAIN_HEIGHT {
            st.width = logical_w.clamp(MIN_MAIN_WIDTH, 7680.0);
            st.height = logical_h.clamp(MIN_MAIN_HEIGHT, 4320.0);
          }
        }
      }
      if let Ok(pos) = win.outer_position() {
        if pos.x > -16_000 && pos.y > -16_000 {
          st.x = Some(pos.x);
          st.y = Some(pos.y);
        }
      }
    }
  }

  fn persist(&self) {
    let snapshot = self.snapshot();
    let Ok(json) = serde_json::to_string_pretty(&snapshot) else {
      return;
    };
    if let Some(parent) = self.path.parent() {
      let _ = std::fs::create_dir_all(parent);
    }
    let tmp = self.path.with_extension("json.tmp");
    if std::fs::write(&tmp, &json).is_ok() {
      if std::fs::rename(&tmp, &self.path).is_err() {
        let _ = std::fs::write(&self.path, &json);
        let _ = std::fs::remove_file(&tmp);
      }
    } else {
      let _ = std::fs::write(&self.path, &json);
    }
  }

  fn capture_and_persist(&self, win: &tauri::Window) {
    self.capture_from_window(win);
    self.persist();
  }

  fn set_effective_dark(&self, dark: bool) {
    let changed = {
      let Ok(mut st) = self.state.lock() else {
        return;
      };
      if st.dark == Some(dark) {
        false
      } else {
        st.dark = Some(dark);
        true
      }
    };
    if changed {
      self.persist();
    }
  }
}

#[cfg(desktop)]
fn find_monitor_for_position(win: &tauri::Window, x: i32, y: i32) -> Option<tauri::window::Monitor> {
  let monitors = win.available_monitors().ok()?;
  monitors.into_iter().find(|m| {
    let work = m.work_area();
    let left = work.position.x;
    let top = work.position.y;
    let right = left.saturating_add(work.size.width as i32);
    let bottom = top.saturating_add(work.size.height as i32);
    x >= left.saturating_sub(32)
      && x < right.saturating_sub(80)
      && y >= top.saturating_sub(16)
      && y < bottom.saturating_sub(80)
  })
}

#[cfg(desktop)]
fn fit_and_center_window_in_work_area(
  win: &tauri::Window,
  desired_w: f64,
  desired_h: f64,
  apply_margin: bool,
) -> (f64, f64) {
  let monitor = win
    .current_monitor()
    .ok()
    .flatten()
    .or_else(|| win.primary_monitor().ok().flatten());
  let Some(monitor) = monitor else {
    let _ = win.center();
    return (desired_w, desired_h);
  };
  let work = monitor.work_area();
  let scale = monitor.scale_factor();
  let scale = if scale.is_finite() && scale > 0.0 {
    scale
  } else {
    1.0
  };
  let work_w = (work.size.width as f64) / scale;
  let work_h = (work.size.height as f64) / scale;
  let (max_w, max_h) = if apply_margin {
    (
      (work_w * 0.90)
        .min(work_w - 48.0)
        .max(work_w.min(MIN_MAIN_WIDTH))
        .min(work_w),
      (work_h * 0.88)
        .min(work_h - 48.0)
        .max(work_h.min(MIN_MAIN_HEIGHT))
        .min(work_h),
    )
  } else {
    (work_w, work_h)
  };
  let final_w = desired_w.min(max_w).max(work_w.min(MIN_MAIN_WIDTH));
  let final_h = desired_h.min(max_h).max(work_h.min(MIN_MAIN_HEIGHT));
  let _ = win.set_size(tauri::LogicalSize::new(final_w, final_h));
  let phys_w = (final_w * scale).round() as i32;
  let phys_h = (final_h * scale).round() as i32;
  let pos_x = work.position.x + ((work.size.width as i32 - phys_w) / 2).max(0);
  let pos_y = work.position.y + ((work.size.height as i32 - phys_h) / 2).max(0);
  let _ = win.set_position(tauri::PhysicalPosition::new(pos_x, pos_y));
  (final_w, final_h)
}

#[cfg(desktop)]
fn restore_window_in_monitor_work_area(
  win: &tauri::Window,
  monitor: &tauri::window::Monitor,
  desired_w: f64,
  desired_h: f64,
  saved_x: i32,
  saved_y: i32,
) -> (f64, f64) {
  let work = monitor.work_area();
  let scale = monitor.scale_factor();
  let scale = if scale.is_finite() && scale > 0.0 {
    scale
  } else {
    1.0
  };
  let work_w = (work.size.width as f64) / scale;
  let work_h = (work.size.height as f64) / scale;
  let final_w = desired_w.min(work_w).max(work_w.min(MIN_MAIN_WIDTH));
  let final_h = desired_h.min(work_h).max(work_h.min(MIN_MAIN_HEIGHT));
  if (final_w - desired_w).abs() > 0.5 || (final_h - desired_h).abs() > 0.5 {
    let _ = win.set_size(tauri::LogicalSize::new(final_w, final_h));
  }
  let phys_w = (final_w * scale).round() as i32;
  let phys_h = (final_h * scale).round() as i32;
  let min_x = work.position.x;
  let max_x = work
    .position
    .x
    .saturating_add((work.size.width as i32 - phys_w).max(0));
  let min_y = work.position.y;
  let max_y = work
    .position
    .y
    .saturating_add((work.size.height as i32 - phys_h).max(0));
  let clamped_x = saved_x.clamp(min_x, max_x);
  let clamped_y = saved_y.clamp(min_y, max_y);
  let _ = win.set_position(tauri::PhysicalPosition::new(clamped_x, clamped_y));
  (final_w, final_h)
}

#[tauri::command]
async fn get_manager_state(mgr: State<'_, Arc<SessionManager>>) -> Result<ManagerSnapshot, String> {
  #[cfg(desktop)]
  MANAGER_UI_MOUNTED.store(true, Ordering::SeqCst);
  if let Some(error) = mgr.storage_error().await {
    return Err(error);
  }
  Ok(mgr.get_snapshot().await)
}

#[tauri::command]
async fn select_provider(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  provider_id: String,
) -> Result<ManagerSnapshot, String> {
  mgr.select_provider(&app, &provider_id).await
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn add_account(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  provider_id: String,
  alias: String,
  proxy_url: Option<String>,
  timezone: Option<String>,
  raw_cookies: Option<String>,
  proxy_pool_id: Option<String>,
  proxy_pool_node_id: Option<String>,
  proxy_via_relay: Option<bool>,
) -> Result<ManagerSnapshot, String> {
  mgr
    .add_account(
      &app,
      &provider_id,
      &alias,
      proxy_url.as_deref(),
      timezone.as_deref(),
      raw_cookies.as_deref(),
      proxy_pool_id.as_deref(),
      proxy_pool_node_id.as_deref(),
      proxy_via_relay,
    )
    .await
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn batch_import_accounts(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  provider_id: String,
  items: Vec<storage::BatchAccountCookieItem>,
  proxy_url: Option<String>,
  timezone: Option<String>,
  proxy_pool_id: Option<String>,
  proxy_pool_node_id: Option<String>,
  proxy_via_relay: Option<bool>,
) -> Result<storage::BatchImportAccountsResult, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengimpor akun secara massal".to_string());
  }
  mgr
    .batch_import_accounts(
      &app,
      &provider_id,
      items,
      proxy_url.as_deref(),
      timezone.as_deref(),
      proxy_pool_id.as_deref(),
      proxy_pool_node_id.as_deref(),
      proxy_via_relay,
    )
    .await
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn rename_account(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  provider_id: String,
  uuid: String,
  alias: String,
  proxy_url: Option<String>,
  timezone: Option<String>,
  proxy_pool_id: Option<String>,
  proxy_pool_node_id: Option<String>,
  proxy_via_relay: Option<bool>,
) -> Result<ManagerSnapshot, String> {
  mgr
    .update_account_settings(
      &app,
      &provider_id,
      &uuid,
      &alias,
      proxy_url.as_deref(),
      timezone.as_deref(),
      proxy_pool_id.as_deref(),
      proxy_pool_node_id.as_deref(),
      proxy_via_relay,
    )
    .await
}

#[tauri::command]
async fn copy_account_cookie(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  provider_id: String,
  uuid: String,
) -> Result<(), String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menyalin Cookie".to_string());
  }
  mgr.copy_account_cookie(&app, &provider_id, &uuid).await
}

#[tauri::command]
async fn import_account_cookies(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  provider_id: String,
  uuid: String,
  raw_cookies: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengimpor Cookie".to_string());
  }
  mgr
    .import_account_cookies(&app, &provider_id, &uuid, &raw_cookies)
    .await
}

#[tauri::command]
async fn start_cue_browser_login(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  uuid: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat memulai login Cue".to_string());
  }
  mgr.start_cue_browser_login(&app, &uuid).await
}

#[tauri::command]
async fn import_cue_token_or_cookies(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  uuid: String,
  raw_input: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengimpor kredensial Cue".to_string());
  }
  mgr.import_cue_token_or_cookies(&app, &uuid, &raw_input).await
}

#[tauri::command]
async fn refresh_cue_account_status(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  uuid: String,
) -> Result<ManagerSnapshot, String> {
  mgr.refresh_cue_account_status(&app, &uuid).await
}

#[tauri::command]
async fn sync_cue_agents(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  uuid: String,
) -> Result<ManagerSnapshot, String> {
  mgr.sync_cue_agents(&app, &uuid).await
}

#[tauri::command]
async fn select_cue_agent(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  uuid: String,
  agent_uid: String,
) -> Result<ManagerSnapshot, String> {
  mgr.select_cue_agent(&app, &uuid, &agent_uid).await
}

#[tauri::command]
async fn save_cue_custom_role(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  uuid: String,
  role_id: Option<String>,
  name: String,
  session_uid: Option<String>,
  role_prompt: Option<String>,
) -> Result<ManagerSnapshot, String> {
  mgr
    .save_cue_custom_role(
      &app,
      &uuid,
      role_id.as_deref(),
      &name,
      session_uid.as_deref(),
      role_prompt.as_deref(),
    )
    .await
}

#[tauri::command]
async fn delete_cue_custom_role(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  uuid: String,
  role_id: String,
) -> Result<ManagerSnapshot, String> {
  mgr.delete_cue_custom_role(&app, &uuid, &role_id).await
}

#[tauri::command]
async fn logout_cue_account(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  uuid: String,
) -> Result<ManagerSnapshot, String> {
  mgr.logout_cue_account(&app, &uuid).await
}

#[tauri::command]
async fn start_xiaodou_qr_login(
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  uuid: String,
) -> Result<session_manager::XiaodouQrStartResult, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat memulai login QR Xiaodou".to_string());
  }
  mgr.start_xiaodou_qr_login(&uuid).await
}

#[tauri::command]
async fn poll_xiaodou_qr_login(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  uuid: String,
  token: String,
) -> Result<session_manager::XiaodouQrPollResult, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat memeriksa status pemindaian QR Xiaodou".to_string());
  }
  mgr.poll_xiaodou_qr_login(&app, &uuid, &token).await
}

#[tauri::command]
async fn logout_xiaodou_account(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  uuid: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat keluar dari akun Xiaodou".to_string());
  }
  mgr.logout_xiaodou_account(&app, &uuid).await
}

#[tauri::command]
async fn start_dot_browser_login(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  uuid: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat memulai login otorisasi ChatGPT Dot".to_string());
  }
  mgr.start_dot_browser_login(&app, &uuid).await
}

#[tauri::command]
async fn cancel_dot_browser_login(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  uuid: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat membatalkan proses menunggu login ChatGPT Dot".to_string());
  }
  mgr.cancel_dot_browser_login(&app, &uuid).await
}

#[tauri::command]
async fn complete_dot_oauth_callback(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  uuid: String,
  input: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengimpor kredensial otorisasi ChatGPT Dot".to_string());
  }
  mgr.complete_dot_oauth_callback(&app, &uuid, &input).await
}

#[tauri::command]
async fn logout_dot_account(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  uuid: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat keluar dari akun ChatGPT Dot".to_string());
  }
  mgr.logout_dot_account(&app, &uuid).await
}

#[tauri::command]
async fn start_gemini_browser_login(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  uuid: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat memulai login Gemini via browser eksternal".to_string());
  }
  mgr.start_gemini_browser_login(&app, &uuid).await
}

#[tauri::command]
async fn cancel_gemini_browser_login(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  uuid: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat membatalkan proses menunggu login Gemini".to_string());
  }
  mgr.cancel_gemini_browser_login(&app, &uuid).await
}

#[tauri::command]
async fn send_xiaodou_sms_code(
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  uuid: String,
  mobile: String,
) -> Result<session_manager::XiaodouSmsSendResponse, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengirim kode verifikasi SMS Xiaodou".to_string());
  }
  mgr.send_xiaodou_sms_code(&uuid, &mobile).await
}

#[tauri::command]
async fn login_xiaodou_sms_code(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  uuid: String,
  mobile: String,
  code: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat masuk ke akun Xiaodou".to_string());
  }
  mgr.login_xiaodou_sms_code(&app, &uuid, &mobile, &code).await
}

#[tauri::command]
async fn open_xiaodou_sso_login(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  uuid: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat membuka jendela autentikasi Xiaodou".to_string());
  }
  mgr.open_xiaodou_sso_login(&app, &uuid).await
}

#[tauri::command]
async fn check_xiaodou_login_status(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  uuid: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menyinkronkan status login Xiaodou".to_string());
  }
  mgr.check_xiaodou_login_status(&app, &uuid).await
}

#[tauri::command]
async fn cancel_cue_browser_waiting(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  uuid: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat membatalkan proses menunggu browser".to_string());
  }
  mgr.cancel_cue_browser_waiting(&app, &uuid).await
}

#[tauri::command]
async fn reopen_hark_browser_login(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  uuid: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat memulai login Hark".to_string());
  }
  mgr.reopen_hark_browser_login(&app, &uuid).await
}

#[tauri::command]
async fn cancel_hark_browser_waiting(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  uuid: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat membatalkan proses menunggu browser".to_string());
  }
  mgr.cancel_hark_browser_waiting(&app, &uuid).await
}

#[tauri::command]
async fn send_cue_direct_message(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  uuid: String,
  content: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengirim pesan obrolan pribadi Cue".to_string());
  }
  mgr.send_cue_direct_message(&app, &uuid, &content).await
}

#[tauri::command]
async fn clear_cue_direct_chat(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  uuid: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat memulai percakapan baru Cue".to_string());
  }
  mgr.clear_cue_direct_chat(&app, &uuid).await
}

#[tauri::command]
async fn set_account_lightweight_chat(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  provider_id: String,
  uuid: String,
  enabled: bool,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat beralih mode obrolan ringan".to_string());
  }
  mgr
    .set_account_lightweight_chat(&app, &provider_id, &uuid, enabled)
    .await
}

#[tauri::command]
async fn prewarm_account(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  provider_id: String,
  uuid: String,
) -> Result<(), String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat melakukan pemanasan akun".to_string());
  }
  mgr.prewarm_account(&app, &provider_id, &uuid).await
}

#[tauri::command]
async fn batch_set_lightweight_chat(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  enabled: bool,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat beralih mode ringan secara massal".to_string());
  }
  mgr.batch_set_lightweight_chat(&app, enabled).await
}

#[tauri::command]
async fn send_direct_message(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  provider_id: String,
  uuid: String,
  content: String,
  attachments: Option<Vec<crate::protocol_client::DirectUploadAttachment>>,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengirim pesan obrolan pribadi".to_string());
  }
  mgr
    .send_direct_message(&app, &provider_id, &uuid, &content, attachments)
    .await
}

#[tauri::command]
async fn resolve_direct_approval(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  provider_id: String,
  uuid: String,
  msg_id: String,
  decision: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat memproses otorisasi obrolan pribadi".to_string());
  }
  mgr
    .resolve_direct_approval(&app, &provider_id, &uuid, &msg_id, &decision)
    .await
}

#[tauri::command]
async fn clear_direct_chat(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  provider_id: String,
  uuid: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat memulai percakapan baru".to_string());
  }
  mgr.clear_direct_chat(&app, &provider_id, &uuid).await
}

#[tauri::command]
async fn cancel_direct_message(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  provider_id: String,
  uuid: String,
  msg_id: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menghentikan balasan obrolan pribadi".to_string());
  }
  mgr
    .cancel_direct_message(&app, &provider_id, &uuid, &msg_id)
    .await
}

#[tauri::command]
async fn retry_direct_message(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  provider_id: String,
  uuid: String,
  msg_id: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mencoba ulang balasan obrolan pribadi".to_string());
  }
  mgr
    .retry_direct_message(&app, &provider_id, &uuid, &msg_id)
    .await
}

#[tauri::command]
async fn export_chat_markdown(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  filename: String,
  content: String,
) -> Result<session_manager::ExportChatMarkdownResponse, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengekspor riwayat percakapan".to_string());
  }
  mgr.export_chat_markdown(&app, &filename, &content).await
}

#[tauri::command]
async fn set_protocol_capture_enabled(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  enabled: bool,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengaktifkan atau menonaktifkan diagnostik tangkapan protokol".to_string());
  }
  mgr.set_protocol_capture_enabled(&app, enabled).await
}

#[tauri::command]
async fn export_protocol_capture(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
) -> Result<session_manager::ExportProtocolCaptureResponse, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengekspor log tangkapan protokol".to_string());
  }
  mgr.export_protocol_capture(&app).await
}

#[tauri::command]
async fn remove_account(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  provider_id: String,
  uuid: String,
) -> Result<ManagerSnapshot, String> {
  mgr.remove_account(&app, &provider_id, &uuid).await
}

#[tauri::command]
async fn reorder_accounts(
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  provider_id: String,
  ordered_uuids: Vec<String>,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengatur urutan akun".to_string());
  }
  mgr.reorder_accounts(&provider_id, ordered_uuids).await
}

#[tauri::command]
async fn reorder_providers(
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  ordered_provider_ids: Vec<String>,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengatur urutan layanan".to_string());
  }
  mgr.reorder_providers(ordered_provider_ids).await
}

#[tauri::command]
async fn reorder_group_chats(
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  ordered_group_ids: Vec<String>,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengatur urutan obrolan grup".to_string());
  }
  mgr.reorder_group_chats(ordered_group_ids).await
}

#[tauri::command]
async fn reveal_downloaded_file(
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  download_id: u64,
) -> Result<(), String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat membuka folder unduhan".to_string());
  }
  mgr.reveal_downloaded_file(download_id).await
}

#[tauri::command]
async fn pick_download_directory(
  app: AppHandle,
  webview: tauri::Webview,
  current_directory: Option<std::path::PathBuf>,
) -> Result<Option<String>, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat memilih direktori unduhan".to_string());
  }
  #[cfg(desktop)]
  {
    use tauri_plugin_dialog::DialogExt;

    let mut dialog = app.dialog().file().set_parent(&webview.window());
    if let Some(directory) = current_directory
      .filter(|path| path.is_absolute() && path.is_dir())
      .or_else(|| app.path().download_dir().ok())
    {
      dialog = dialog.set_directory(directory);
    }
    let (sender, receiver) = tokio::sync::oneshot::channel();
    dialog.pick_folder(move |path| {
      let _ = sender.send(path);
    });
    receiver
      .await
      .map_err(|_| "Gagal membuka pemilih direktori".to_string())?
      .map(|path| {
        path.into_path()
          .map_err(|err| err.to_string())?
          .into_os_string()
          .into_string()
          .map_err(|_| "Jalur direktori unduhan mengandung karakter yang tidak didukung".to_string())
      })
      .transpose()
  }
  #[cfg(not(desktop))]
  {
    let _ = (app, current_directory);
    Err("Platform saat ini tidak mendukung pemilihan direktori unduhan".to_string())
  }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct PickedLocalAttachment {
  name: String,
  mime_type: String,
  size: u64,
  is_binary: bool,
  #[serde(skip_serializing_if = "Option::is_none")]
  text_content: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  data_base64: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  preview_data_url: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  local_path: Option<String>,
}

#[cfg(desktop)]
fn infer_picked_mime(path: &std::path::Path) -> &'static str {
  let ext = path
    .extension()
    .and_then(|s| s.to_str())
    .map(|s| s.to_ascii_lowercase())
    .unwrap_or_default();
  match ext.as_str() {
    "png" => "image/png",
    "jpg" | "jpeg" => "image/jpeg",
    "webp" => "image/webp",
    "gif" => "image/gif",
    "bmp" => "image/bmp",
    "svg" => "image/svg+xml",
    "avif" => "image/avif",
    "heic" => "image/heic",
    "heif" => "image/heif",
    "ico" => "image/x-icon",
    "mp4" | "m4v" => "video/mp4",
    "webm" => "video/webm",
    "mov" => "video/quicktime",
    "mkv" => "video/x-matroska",
    "avi" => "video/x-msvideo",
    "mp3" => "audio/mpeg",
    "wav" => "audio/wav",
    "ogg" | "opus" => "audio/ogg",
    "m4a" => "audio/mp4",
    "flac" => "audio/flac",
    "aac" => "audio/aac",
    "pdf" => "application/pdf",
    "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    "doc" => "application/msword",
    "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    "xls" => "application/vnd.ms-excel",
    "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
    "ppt" => "application/vnd.ms-powerpoint",
    "zip" => "application/zip",
    "7z" => "application/x-7z-compressed",
    "tar" => "application/x-tar",
    "gz" | "tgz" => "application/gzip",
    "json" => "application/json",
    "md" | "markdown" => "text/markdown",
    "csv" => "text/csv",
    "xml" => "application/xml",
    "html" | "htm" => "text/html",
    "txt" | "log" | "py" | "rs" | "ts" | "tsx" | "js" | "jsx" | "css" | "sql" | "sh"
    | "yaml" | "yml" | "toml" | "ini" => "text/plain",
    _ => "application/octet-stream",
  }
}

#[cfg(desktop)]
fn is_heic_mime_or_name(mime: &str, name: &str) -> bool {
  let m = mime.trim().to_ascii_lowercase();
  if m == "image/heic" || m == "image/heif" || m == "image/heic-sequence" || m == "image/heif-sequence" {
    return true;
  }
  let lower = name.trim().to_ascii_lowercase();
  lower.ends_with(".heic") || lower.ends_with(".heif")
}

#[cfg(desktop)]
fn run_cmd_with_timeout(cmd: &mut std::process::Command, timeout: std::time::Duration) -> bool {
  let Ok(mut child) = cmd
    .stdout(std::process::Stdio::null())
    .stderr(std::process::Stdio::null())
    .spawn()
  else {
    return false;
  };
  let deadline = std::time::Instant::now() + timeout;
  loop {
    match child.try_wait() {
      Ok(Some(status)) => return status.success(),
      Ok(None) => {
        if std::time::Instant::now() >= deadline {
          let _ = child.kill();
          let _ = child.wait();
          return false;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
      }
      Err(_) => {
        let _ = child.kill();
        let _ = child.wait();
        return false;
      }
    }
  }
}

#[cfg(desktop)]
fn convert_heic_bytes_to_jpeg(bytes: &[u8]) -> Option<Vec<u8>> {
  let tmp_dir = std::env::temp_dir();
  let token = uuid::Uuid::new_v4().simple().to_string();
  let in_path = tmp_dir.join(format!("mam-heic-{token}.heic"));
  let out_path = tmp_dir.join(format!("mam-heic-{token}.jpg"));
  if std::fs::write(&in_path, bytes).is_err() {
    return None;
  }

  let cmd_timeout = std::time::Duration::from_secs(15);
  #[allow(unused_assignments)]
  let mut converted = false;
  #[cfg(target_os = "macos")]
  {
    let mut cmd = std::process::Command::new("/usr/bin/sips");
    cmd
      .args(["-s", "format", "jpeg", "-s", "formatOptions", "90"])
      .arg(&in_path)
      .arg("--out")
      .arg(&out_path);
    converted = run_cmd_with_timeout(&mut cmd, cmd_timeout);
  }
  #[cfg(windows)]
  {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let mut cmd = std::process::Command::new("ffmpeg");
    cmd
      .args(["-y", "-i"])
      .arg(&in_path)
      .args(["-frames:v", "1", "-q:v", "2"])
      .arg(&out_path)
      .creation_flags(CREATE_NO_WINDOW);
    converted = run_cmd_with_timeout(&mut cmd, cmd_timeout);
    if !converted {
      let ps = r#"
$ErrorActionPreference='Stop'
$src = $env:HEIC_SRC
$dst = $env:HEIC_DST
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$asTaskGeneric = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object { $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' })[0]
$asTaskAction = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object { $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncAction' })[0]
function Await($op,$t){ $m=$asTaskGeneric.MakeGenericMethod($t); $task=$m.Invoke($null,@($op)); $task.Wait(); $task.Result }
function AwaitAction($op){ $task=$asTaskAction.Invoke($null,@($op)); $task.Wait() }
[Windows.Storage.StorageFile,Windows.Storage,ContentType=WindowsRuntime] | Out-Null
[Windows.Graphics.Imaging.BitmapDecoder,Windows.Graphics.Imaging,ContentType=WindowsRuntime] | Out-Null
[Windows.Graphics.Imaging.BitmapEncoder,Windows.Graphics.Imaging,ContentType=WindowsRuntime] | Out-Null
$inFile = Await ([Windows.Storage.StorageFile]::GetFileFromPathAsync($src)) ([Windows.Storage.StorageFile])
$inStream = Await ($inFile.OpenAsync([Windows.Storage.FileAccessMode]::Read)) ([Windows.Storage.Streams.IRandomAccessStream])
$decoder = Await ([Windows.Graphics.Imaging.BitmapDecoder]::CreateAsync($inStream)) ([Windows.Graphics.Imaging.BitmapDecoder])
$bmp = Await ($decoder.GetSoftwareBitmapAsync()) ([Windows.Graphics.Imaging.SoftwareBitmap])
$outDir = Split-Path -Parent $dst
$outName = Split-Path -Leaf $dst
$folder = Await ([Windows.Storage.StorageFolder]::GetFolderFromPathAsync($outDir)) ([Windows.Storage.StorageFolder])
$outFile = Await ($folder.CreateFileAsync($outName, [Windows.Storage.CreationCollisionOption]::ReplaceExisting)) ([Windows.Storage.StorageFile])
$outStream = Await ($outFile.OpenAsync([Windows.Storage.FileAccessMode]::ReadWrite)) ([Windows.Storage.Streams.IRandomAccessStream])
$encoder = Await ([Windows.Graphics.Imaging.BitmapEncoder]::CreateAsync([Windows.Graphics.Imaging.BitmapEncoder]::JpegEncoderId, $outStream)) ([Windows.Graphics.Imaging.BitmapEncoder])
$encoder.SetSoftwareBitmap($bmp)
AwaitAction ($encoder.FlushAsync())
$inStream.Dispose(); $outStream.Dispose()
"#;
      let mut ps_cmd = std::process::Command::new("powershell");
      ps_cmd
        .args(["-NoProfile", "-NonInteractive", "-Command", ps])
        .env("HEIC_SRC", &in_path)
        .env("HEIC_DST", &out_path)
        .creation_flags(CREATE_NO_WINDOW);
      converted = run_cmd_with_timeout(&mut ps_cmd, cmd_timeout);
    }
  }
  #[cfg(all(not(target_os = "macos"), not(windows)))]
  {
    let mut cmd = std::process::Command::new("heif-convert");
    cmd.arg(&in_path).arg(&out_path);
    converted = run_cmd_with_timeout(&mut cmd, cmd_timeout);
    if !converted {
      let mut ff_cmd = std::process::Command::new("ffmpeg");
      ff_cmd
        .args(["-y", "-i"])
        .arg(&in_path)
        .args(["-frames:v", "1", "-q:v", "2"])
        .arg(&out_path);
      converted = run_cmd_with_timeout(&mut ff_cmd, cmd_timeout);
    }
  }

  let out_bytes = if converted {
    std::fs::read(&out_path).ok().filter(|b| !b.is_empty())
  } else {
    None
  };
  let _ = std::fs::remove_file(&in_path);
  let _ = std::fs::remove_file(&out_path);
  out_bytes
}

#[cfg(desktop)]
fn replace_ext_with_jpg(name: &str) -> String {
  match name.rfind('.') {
    Some(idx) if idx > 0 => format!("{}.jpg", &name[..idx]),
    _ => format!("{name}.jpg"),
  }
}

#[cfg(desktop)]
fn can_preview_image_mime(mime: &str) -> bool {
  let m = mime.to_ascii_lowercase();
  if m == "image/heic"
    || m == "image/heif"
    || m == "image/heic-sequence"
    || m == "image/heif-sequence"
  {
    return cfg!(target_os = "macos");
  }
  m.starts_with("image/")
}

#[tauri::command]
async fn read_clipboard_image(
  webview: tauri::Webview,
) -> Result<Option<PickedLocalAttachment>, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat membaca gambar dari papan klip".to_string());
  }
  #[cfg(desktop)]
  {
    use base64::Engine as _;
    let res = tokio::task::spawn_blocking(|| -> Result<Option<PickedLocalAttachment>, String> {
      let mut cb = match arboard::Clipboard::new() {
        Ok(c) => c,
        Err(_) => return Ok(None),
      };
      let img = match cb.get_image() {
        Ok(i) => i,
        Err(_) => return Ok(None),
      };
      if img.width == 0 || img.height == 0 || img.bytes.is_empty() {
        return Ok(None);
      }
      let rgba = image::RgbaImage::from_raw(
        img.width as u32,
        img.height as u32,
        img.bytes.into_owned(),
      )
      .ok_or_else(|| "Data piksel gambar papan klip tidak valid".to_string())?;
      let mut png_bytes = Vec::new();
      let mut cursor = std::io::Cursor::new(&mut png_bytes);
      image::DynamicImage::ImageRgba8(rgba)
        .write_to(&mut cursor, image::ImageFormat::Png)
        .map_err(|e| format!("Gagal menyandikan gambar papan klip: {e}"))?;
      if png_bytes.is_empty() || png_bytes.len() > 50 * 1024 * 1024 {
        return Ok(None);
      }
      let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
      let name = format!("screenshot-{ts}.png");
      let size = png_bytes.len() as u64;
      let b64 = base64::engine::general_purpose::STANDARD.encode(&png_bytes);
      let preview_data_url = if png_bytes.len() <= 12 * 1024 * 1024 {
        Some(format!("data:image/png;base64,{b64}"))
      } else {
        None
      };
      Ok(Some(PickedLocalAttachment {
        name,
        mime_type: "image/png".to_string(),
        size,
        is_binary: true,
        text_content: None,
        data_base64: Some(b64),
        preview_data_url,
        local_path: None,
      }))
    })
    .await
    .map_err(|e| format!("Gagal membaca gambar papan klip: {e}"))??;
    Ok(res)
  }
  #[cfg(not(desktop))]
  {
    Ok(None)
  }
}

#[tauri::command]
async fn convert_heic_to_jpeg(
  webview: tauri::Webview,
  name: String,
  data_base64: String,
) -> Result<Option<PickedLocalAttachment>, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengonversi gambar".to_string());
  }
  #[cfg(desktop)]
  {
    use base64::Engine as _;
    let raw = base64::engine::general_purpose::STANDARD
      .decode(data_base64.trim())
      .map_err(|e| format!("Gagal mendekode data HEIC: {e}"))?;
    if raw.is_empty() || raw.len() > 50 * 1024 * 1024 {
      return Ok(None);
    }
    let converted = tokio::task::spawn_blocking(move || convert_heic_bytes_to_jpeg(&raw))
      .await
      .map_err(|e| format!("Gagal mengonversi HEIC: {e}"))?;
    let Some(jpg_bytes) = converted else {
      return Ok(None);
    };
    let size = jpg_bytes.len() as u64;
    let b64 = base64::engine::general_purpose::STANDARD.encode(&jpg_bytes);
    let preview_data_url = if jpg_bytes.len() <= 12 * 1024 * 1024 {
      Some(format!("data:image/jpeg;base64,{b64}"))
    } else {
      None
    };
    Ok(Some(PickedLocalAttachment {
      name: replace_ext_with_jpg(&name),
      mime_type: "image/jpeg".to_string(),
      size,
      is_binary: true,
      text_content: None,
      data_base64: Some(b64),
      preview_data_url,
      local_path: None,
    }))
  }
  #[cfg(not(desktop))]
  {
    let _ = (name, data_base64);
    Ok(None)
  }
}

#[tauri::command]
async fn pick_local_attachment_files(
  app: AppHandle,
  webview: tauri::Webview,
  max_count: Option<usize>,
) -> Result<Vec<PickedLocalAttachment>, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat memilih lampiran".to_string());
  }
  #[cfg(desktop)]
  {
    use base64::Engine as _;
    use tauri_plugin_dialog::DialogExt;

    let cap = max_count.unwrap_or(6).clamp(1, 6);
    let (sender, receiver) = tokio::sync::oneshot::channel();
    app
      .dialog()
      .file()
      .set_parent(&webview.window())
      .pick_files(move |paths| {
        let _ = sender.send(paths);
      });
    let picked = receiver
      .await
      .map_err(|_| "Gagal membuka pemilih berkas".to_string())?;
    let Some(file_paths) = picked else {
      return Ok(Vec::new());
    };
    const INLINE_UPLOAD_LIMIT: u64 = 50 * 1024 * 1024;
    let paths: Vec<std::path::PathBuf> = file_paths
      .into_iter()
      .take(cap)
      .filter_map(|fp| fp.into_path().ok())
      .collect();
    let out = tokio::task::spawn_blocking(move || {
      let mut out = Vec::new();
      for path in paths {
        let Ok(meta) = std::fs::metadata(&path) else {
          continue;
        };
        if !meta.is_file() {
          continue;
        }
        let size = meta.len();
        let name = path
          .file_name()
          .map(|s| s.to_string_lossy().to_string())
          .filter(|s| !s.is_empty())
          .unwrap_or_else(|| "file.bin".to_string());
        let abs_str = path.to_string_lossy().to_string();
        let mime = infer_picked_mime(&path).to_string();
        let is_img = mime.starts_with("image/");
        let is_media = is_img || mime.starts_with("video/") || mime.starts_with("audio/");

        if size > INLINE_UPLOAD_LIMIT {
          out.push(PickedLocalAttachment {
            name,
            mime_type: mime,
            size,
            is_binary: true,
            text_content: None,
            data_base64: None,
            preview_data_url: None,
            local_path: Some(abs_str),
          });
          continue;
        }

        let Ok(mut bytes) = std::fs::read(&path) else {
          continue;
        };
        let mut name = name;
        let mut mime = mime;
        let mut size = size;
        let mut local_path = Some(abs_str);
        if is_heic_mime_or_name(&mime, &name) {
          if let Some(jpg) = convert_heic_bytes_to_jpeg(&bytes) {
            name = replace_ext_with_jpg(&name);
            mime = "image/jpeg".to_string();
            size = jpg.len() as u64;
            bytes = jpg;
            local_path = None;
          }
        }
        if !is_media && bytes.len() <= 60 * 1024 && !bytes.contains(&0) {
          if let Ok(text) = std::str::from_utf8(&bytes) {
            out.push(PickedLocalAttachment {
              name,
              mime_type: mime,
              size,
              is_binary: false,
              text_content: Some(text.to_string()),
              data_base64: None,
              preview_data_url: None,
              local_path,
            });
            continue;
          }
        }
        let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
        let preview_data_url = if can_preview_image_mime(&mime) && bytes.len() <= 12 * 1024 * 1024 {
          Some(format!("data:{mime};base64,{b64}"))
        } else {
          None
        };
        out.push(PickedLocalAttachment {
          name,
          mime_type: mime,
          size,
          is_binary: true,
          text_content: None,
          data_base64: Some(b64),
          preview_data_url,
          local_path,
        });
      }
      out
    })
    .await
    .map_err(|e| format!("Gagal membaca lampiran: {e}"))?;
    Ok(out)
  }
  #[cfg(not(desktop))]
  {
    let _ = (app, max_count);
    Err("Di perangkat seluler, silakan gunakan pemilih berkas sistem".to_string())
  }
}

#[tauri::command]
async fn switch_account(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  provider_id: String,
  uuid: String,
) -> Result<ManagerSnapshot, String> {
  mgr.switch_account(&app, &provider_id, &uuid).await
}

#[tauri::command]
async fn set_modal_active(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  active: bool,
) -> Result<ManagerSnapshot, String> {
  mgr.set_modal_active(&app, active).await
}

#[tauri::command]
async fn set_ui_zoom(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  zoom_percent: u16,
  persist: Option<bool>,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengubah skala zoom".to_string());
  }
  mgr
    .set_ui_zoom(&app, zoom_percent, persist.unwrap_or(true))
    .await
}

#[tauri::command]
async fn set_desktop_drawer_open(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  open: bool,
) -> Result<(), String> {
  mgr.set_desktop_drawer_open(&app, open).await
}

#[tauri::command]
async fn set_desktop_left_pane_width(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  width: f64,
  top_offset: Option<f64>,
  right_inset: Option<f64>,
  bottom_inset: Option<f64>,
  viewport_width: Option<f64>,
  viewport_height: Option<f64>,
) -> Result<(), String> {
  mgr
    .set_desktop_left_pane_width(
      &app,
      width,
      top_offset,
      right_inset,
      bottom_inset,
      viewport_width,
      viewport_height,
    )
    .await
}

#[tauri::command]
async fn set_app_theme(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  mode: String,
  effective_dark: bool,
) -> Result<(), String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengubah tema aplikasi".to_string());
  }
  #[cfg(desktop)]
  if let Some(win_state) = app.try_state::<Arc<DesktopWindowStateManager>>() {
    win_state.set_effective_dark(effective_dark);
  }
  mgr.set_app_theme(&app, &mode, effective_dark).await
}

#[tauri::command]
async fn set_app_language(
  app: AppHandle,
  webview: tauri::Webview,
  language: String,
) -> Result<(), String> {
  if webview.label() != "manager" {
    return Err("Only the multi account manager can change the app language".to_string());
  }
  let english = match language.as_str() {
    "en" => true,
    "id" | "id-ID" | "zh-CN" | "zh" => false,
    _ => return Err("Unsupported app language".to_string()),
  };
  app.state::<Arc<SessionManager>>().set_ui_language(english);

  #[cfg(desktop)]
  {
    let (toggle, quit, tooltip) = if english {
      ("Show / Hide Window", "Quit Multi Account Manager", "Multi Account Manager")
    } else {
      ("Tampilkan / Sembunyikan Jendela", "Keluar Multi Account Manager", "Multi Account Manager")
    };
    let items = app.state::<TrayItems>();
    items.toggle.set_text(toggle).map_err(|err| err.to_string())?;
    items.quit.set_text(quit).map_err(|err| err.to_string())?;
    if let Some(tray) = app.tray_by_id("main-tray") {
      tray.set_tooltip(Some(tooltip)).map_err(|err| err.to_string())?;
    }
  }

  #[cfg(mobile)]
  platform::mobile::set_ui_language(&app, english).await?;

  Ok(())
}

#[tauri::command]
async fn open_official_site(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  provider_id: String,
) -> Result<ManagerSnapshot, String> {
  mgr.open_official_site(&app, &provider_id).await
}

#[tauri::command]
async fn resolve_uuid_conflict(
  mgr: State<'_, Arc<SessionManager>>,
  keep_provider_id: String,
  uuid: String,
) -> Result<ManagerSnapshot, String> {
  mgr.resolve_uuid_conflict(&keep_provider_id, &uuid).await
}

#[tauri::command]
async fn dismiss_notice(mgr: State<'_, Arc<SessionManager>>) -> Result<ManagerSnapshot, String> {
  Ok(mgr.dismiss_notice().await)
}

#[tauri::command]
async fn trigger_quota_sync(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
) -> Result<ManagerSnapshot, String> {
  mgr.trigger_silent_sync(&app, true).await;
  Ok(mgr.get_snapshot().await)
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn test_account_proxy(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  provider_id: String,
  proxy_url: String,
  account_uuid: Option<String>,
  proxy_pool_id: Option<String>,
  proxy_pool_node_id: Option<String>,
  proxy_via_relay: Option<bool>,
) -> Result<ProxyTestResult, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menguji koneksi proxy".to_string());
  }
  mgr
    .test_account_proxy(
      &app,
      &provider_id,
      &proxy_url,
      account_uuid.as_deref(),
      proxy_pool_id.as_deref(),
      proxy_pool_node_id.as_deref(),
      proxy_via_relay,
    )
    .await
}

#[tauri::command]
async fn update_relay_proxy_settings(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  enabled: bool,
  pool_id: Option<String>,
  node_id: Option<String>,
  manual_url: Option<String>,
  bypass_tun: Option<bool>,
  enable_ipv6: Option<bool>,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengonfigurasi proxy jalur depan global".to_string());
  }
  mgr
    .update_relay_proxy_settings(
      &app,
      enabled,
      pool_id.as_deref(),
      node_id.as_deref(),
      manual_url.as_deref(),
      bypass_tun,
      enable_ipv6,
    )
    .await
}

#[tauri::command]
async fn fetch_subscription_nodes(
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  source: String,
) -> Result<Vec<SubscriptionNode>, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengambil node langganan".to_string());
  }
  mgr.fetch_subscription_nodes(&source).await
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn save_proxy_pool(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  id: Option<String>,
  name: String,
  raw_proxies: Vec<String>,
  timezone: Option<String>,
  account_keys: Vec<AccountKey>,
  subscription_url: Option<String>,
  node_filter: Option<String>,
  subscription_nodes: Option<Vec<SubscriptionNode>>,
  bypass_tun: Option<bool>,
  dynamic_rotating: Option<bool>,
  enable_ipv6: Option<bool>,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengonfigurasi kumpulan proxy".to_string());
  }
  mgr
    .save_proxy_pool(
      &app,
      id.as_deref(),
      &name,
      &raw_proxies,
      timezone.as_deref(),
      &account_keys,
      subscription_url.as_deref(),
      node_filter.as_deref(),
      subscription_nodes,
      bypass_tun.unwrap_or(true),
      dynamic_rotating.unwrap_or(false),
      enable_ipv6,
    )
    .await
}

#[tauri::command]
async fn rotate_account_proxy_session(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  provider_id: String,
  uuid: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menyegarkan sesi proxy".to_string());
  }
  mgr
    .rotate_account_proxy_session(&app, &provider_id, &uuid)
    .await
}

#[tauri::command]
async fn delete_proxy_pool(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  pool_id: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menghapus kumpulan proxy".to_string());
  }
  mgr.delete_proxy_pool(&app, &pool_id).await
}

#[tauri::command]
async fn test_proxy_pool(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  provider_id: String,
  raw_proxies: Vec<String>,
  subscription_nodes: Option<Vec<SubscriptionNode>>,
  bypass_tun: Option<bool>,
  enable_ipv6: Option<bool>,
) -> Result<Vec<session_manager::ProxyPoolNodeTestResult>, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menguji kecepatan kumpulan proxy".to_string());
  }
  mgr
    .test_proxy_pool(
      &app,
      &provider_id,
      &raw_proxies,
      subscription_nodes,
      bypass_tun.unwrap_or(true),
      enable_ipv6,
    )
    .await
}

#[tauri::command]
async fn check_accounts_proxy_health(
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  provider_id: String,
) -> Result<Vec<session_manager::AccountProxyHealthResult>, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat memeriksa latensi proxy".to_string());
  }
  mgr.check_accounts_proxy_health(&provider_id).await
}

#[tauri::command]
async fn reload_account(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  provider_id: String,
  uuid: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menyegarkan akun".to_string());
  }
  mgr.reload_account(&app, &provider_id, &uuid).await
}

#[tauri::command]
async fn sync_muse_display_name(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  provider_id: String,
  uuid: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menyinkronkan nama akun Muse".to_string());
  }
  mgr
    .sync_muse_display_name(&app, &provider_id, &uuid)
    .await
}

#[tauri::command]
async fn clear_account_data(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  provider_id: String,
  uuid: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat membersihkan cache akun".to_string());
  }
  mgr.clear_account_data(&app, &provider_id, &uuid).await
}

#[tauri::command]
fn record_telemetry_feature(feature: String) {
  observability::record_feature(&feature);
}

#[tauri::command]
fn record_client_diagnostic_log(level: String, category: String, message: String) {
  observability::log_event(&level, &category, &message);
}

#[tauri::command]
async fn build_diagnostic_preview(
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
) -> Result<observability::DiagnosticPreview, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mempratinjau log diagnostik".to_string());
  }
  Ok(mgr.build_diagnostic_preview().await)
}

#[tauri::command]
async fn export_diagnostic_bundle(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  summary: Option<String>,
) -> Result<observability::DiagnosticSubmitResult, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengekspor log diagnostik".to_string());
  }
  mgr.export_diagnostic_bundle(&app, summary).await
}

#[tauri::command]
async fn submit_diagnostic_report(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  summary: Option<String>,
) -> Result<observability::DiagnosticSubmitResult, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat melaporkan log diagnostik".to_string());
  }
  mgr.submit_diagnostic_report(&app, summary).await
}

#[tauri::command]
async fn get_muse_approval_sweep_status(
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
) -> Result<session_manager::MuseApprovalSweepStatus, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat membaca status pemindaian persetujuan Muse".to_string());
  }
  Ok(mgr.get_muse_approval_sweep_status())
}

#[tauri::command]
async fn start_muse_approval_sweep(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  config: Option<storage::MuseAutoApproveConfig>,
) -> Result<session_manager::MuseApprovalSweepStatus, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat memulai pemindaian persetujuan Muse".to_string());
  }
  Ok(mgr.start_muse_approval_sweep(&app, "manual", config).await)
}

#[tauri::command]
async fn stop_muse_approval_sweep(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
) -> Result<session_manager::MuseApprovalSweepStatus, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menghentikan pemindaian persetujuan Muse".to_string());
  }
  Ok(mgr.stop_muse_approval_sweep(&app))
}

#[tauri::command]
async fn test_najam_mail_connection(
  webview: tauri::Webview,
  base_url: String,
  api_key: String,
) -> Result<storage::NajamMailTestResult, String> {
  if webview.label() != "manager" {
    return Err("Only the account manager view can test Najam Mail connectivity".to_string());
  }
  najam_mail::test_connection(&base_url, &api_key).await
}

#[tauri::command]
async fn save_najam_mail_config(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  config: storage::NajamMailConfig,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Only the account manager view can save Najam Mail settings".to_string());
  }
  mgr.save_najam_mail_config(&app, config).await
}

#[tauri::command]
async fn get_muse_auto_login_status(
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
) -> Result<storage::MuseAutoLoginStatus, String> {
  if webview.label() != "manager" {
    return Err("Only the account manager view can read Muse Auto Login status".to_string());
  }
  Ok(mgr.get_muse_auto_login_status())
}

#[tauri::command]
async fn start_muse_auto_login(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  request: storage::MuseAutoLoginRequest,
) -> Result<storage::MuseAutoLoginStatus, String> {
  if webview.label() != "manager" {
    return Err("Only the account manager view can start Muse Auto Login".to_string());
  }
  mgr.start_muse_auto_login(&app, request).await
}

#[tauri::command]
async fn stop_muse_auto_login(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
) -> Result<storage::MuseAutoLoginStatus, String> {
  if webview.label() != "manager" {
    return Err("Only the account manager view can stop Muse Auto Login".to_string());
  }
  Ok(mgr.stop_muse_auto_login(&app))
}

#[tauri::command]
async fn update_app_settings(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  minimize_to_tray: bool,
  prevent_sleep: Option<bool>,
  telemetry_enabled: Option<bool>,
  global_shortcut: String,
  auto_approve: Option<bool>,
  muse_auto_approve: Option<storage::MuseAutoApproveConfig>,
  isolate_same_proxy_keep_alive: Option<bool>,
  max_warm_desktop_views: Option<u8>,
  max_group_members: Option<u16>,
  idle_reclaim_mins: Option<u16>,
  silent_sync_interval_mins: Option<u16>,
  enable_protocol_transport: Option<bool>,
  ui_zoom_percent: Option<u16>,
  reply_notification_enabled: Option<bool>,
  reply_sound_enabled: Option<bool>,
  reply_sound_preset: Option<String>,
  reply_sound_volume: Option<u8>,
  reply_sound_custom_name: Option<String>,
  reply_sound_custom_data_url: Option<String>,
  clear_reply_sound_custom: Option<bool>,
  notify_only_when_background: Option<bool>,
  download_directory: Option<String>,
  translation_engine: Option<String>,
  translation_target_lang: Option<String>,
  translation_secondary_lang: Option<String>,
  translation_muse_uuids: Option<Vec<String>>,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengubah pengaturan aplikasi".to_string());
  }
  mgr
    .update_app_settings(
      &app,
      minimize_to_tray,
      prevent_sleep,
      telemetry_enabled,
      &global_shortcut,
      auto_approve,
      muse_auto_approve,
      isolate_same_proxy_keep_alive,
      max_warm_desktop_views,
      max_group_members,
      idle_reclaim_mins,
      silent_sync_interval_mins,
      enable_protocol_transport,
      ui_zoom_percent,
      reply_notification_enabled,
      reply_sound_enabled,
      reply_sound_preset,
      reply_sound_volume,
      reply_sound_custom_name,
      reply_sound_custom_data_url,
      clear_reply_sound_custom,
      notify_only_when_background,
      download_directory,
      translation_engine,
      translation_target_lang,
      translation_secondary_lang,
      translation_muse_uuids,
    )
    .await
}

#[tauri::command]
async fn translate_text(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  text: String,
  target_lang_override: Option<String>,
) -> Result<storage::TranslateTextResult, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen utama yang dapat memanggil terjemahan".to_string());
  }
  mgr
    .translate_text(&app, &text, target_lang_override.as_deref())
    .await
}

#[tauri::command]
async fn test_reply_notification(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  enable_popup: bool,
  enable_sound: bool,
) -> Result<(), String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menguji notifikasi".to_string());
  }
  mgr.test_reply_notification(&app, enable_popup, enable_sound).await
}

#[tauri::command]
async fn switch_direct_chat_topic(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  provider_id: String,
  uuid: String,
  topic_id: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengganti topik percakapan".to_string());
  }
  mgr
    .switch_direct_chat_topic(&app, &provider_id, &uuid, &topic_id)
    .await
}

#[tauri::command]
async fn delete_direct_chat_topic(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  provider_id: String,
  uuid: String,
  topic_id: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menghapus riwayat topik".to_string());
  }
  mgr
    .delete_direct_chat_topic(&app, &provider_id, &uuid, &topic_id)
    .await
}

#[tauri::command]
async fn save_prompt_template(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  id: Option<String>,
  shortcut: String,
  title: String,
  content: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menyimpan templat prompt".to_string());
  }
  mgr
    .save_prompt_template(&app, id.as_deref(), &shortcut, &title, &content)
    .await
}

#[tauri::command]
async fn delete_prompt_template(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  id: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menghapus templat prompt".to_string());
  }
  mgr.delete_prompt_template(&app, &id).await
}

#[tauri::command]
async fn insert_text_active_webview(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  provider_id: String,
  uuid: String,
  text: String,
) -> Result<bool, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menyisipkan teks ke WebView".to_string());
  }
  mgr
    .insert_text_active_webview(&app, &provider_id, &uuid, &text)
    .await
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn upsert_note(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  id: Option<String>,
  title: String,
  content: String,
  tags: Vec<String>,
  pinned: bool,
  source_label: Option<String>,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menyimpan catatan".to_string());
  }
  mgr
    .upsert_note(
      &app,
      id.as_deref(),
      &title,
      &content,
      tags,
      pinned,
      source_label.as_deref(),
    )
    .await
}

#[tauri::command]
async fn delete_note(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  note_id: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menghapus catatan".to_string());
  }
  mgr.delete_note(&app, &note_id).await
}

#[tauri::command]
async fn set_ai_note_access(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  enabled: bool,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengubah izin buku catatan AI".to_string());
  }
  mgr.set_ai_note_access(&app, enabled).await
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn resolve_ai_note_action(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  scope: String,
  target_id: String,
  msg_id: String,
  action_id: String,
  approve: bool,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat memproses permintaan catatan AI".to_string());
  }
  mgr
    .resolve_ai_note_action(&app, &scope, &target_id, &msg_id, &action_id, approve)
    .await
}

#[tauri::command]
async fn undo_ai_note_action(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  scope: String,
  target_id: String,
  msg_id: String,
  action_id: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat membatalkan tindakan catatan AI".to_string());
  }
  mgr
    .undo_ai_note_action(&app, &scope, &target_id, &msg_id, &action_id)
    .await
}

#[tauri::command]
async fn export_note_markdown(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  note_id: String,
) -> Result<session_manager::ExportChatMarkdownResponse, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengekspor catatan".to_string());
  }
  mgr.export_note_markdown(&app, &note_id).await
}

#[tauri::command]
async fn add_custom_provider(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  name: String,
  short_name: Option<String>,
  entry_url: String,
  allowed_hosts: Option<Vec<String>>,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menambahkan situs kustom".to_string());
  }
  mgr
    .add_custom_provider(
      &app,
      &name,
      short_name.as_deref(),
      &entry_url,
      allowed_hosts.unwrap_or_default(),
    )
    .await
}

#[tauri::command]
async fn delete_custom_provider(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  provider_id: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menghapus situs kustom".to_string());
  }
  mgr.delete_custom_provider(&app, &provider_id).await
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct BrowserBridgeUpdateResponse {
  snapshot: ManagerSnapshot,
  status: BrowserBridgeStatus,
}

#[tauri::command]
async fn get_browser_bridge_status(
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
) -> Result<BrowserBridgeStatus, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat melihat status pendamping browser".to_string());
  }
  #[cfg(desktop)]
  {
    Ok(mgr.get_browser_bridge_status().await)
  }
  #[cfg(not(desktop))]
  {
    let _ = mgr;
    Ok(BrowserBridgeStatus {
      supported: false,
      enabled: false,
      running: false,
      port: storage::DEFAULT_BROWSER_BRIDGE_PORT,
      connected_clients: 0,
      last_error: None,
      extension_dir: None,
    })
  }
}

#[tauri::command]
async fn get_local_mcp_status(
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
) -> Result<LocalMcpStatus, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat melihat status MCP lokal".to_string());
  }
  #[cfg(desktop)]
  {
    Ok(mgr.get_local_mcp_status())
  }
  #[cfg(not(desktop))]
  {
    let _ = mgr;
    Ok(LocalMcpStatus {
      supported: false,
      enabled: false,
      running: false,
      port: storage::default_local_mcp_port(),
      token: String::new(),
      endpoint: String::new(),
      last_error: None,
    })
  }
}

#[tauri::command]
async fn update_local_mcp_server(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  enabled: bool,
  port: u16,
  regenerate_token: Option<bool>,
) -> Result<LocalMcpStatus, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengonfigurasi MCP Server lokal".to_string());
  }
  #[cfg(desktop)]
  {
    let (_snap, status) = mgr
      .update_local_mcp_server(&app, enabled, port, regenerate_token.unwrap_or(false))
      .await?;
    Ok(status)
  }
  #[cfg(not(desktop))]
  {
    let _ = (app, mgr, enabled, port, regenerate_token);
    Err("MCP Server lokal hanya didukung di desktop".to_string())
  }
}

#[tauri::command]
async fn upsert_mcp_server(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  config: McpServerConfig,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengelola ekstensi MCP".to_string());
  }
  #[cfg(desktop)]
  {
    mgr.upsert_mcp_server(&app, config).await
  }
  #[cfg(not(desktop))]
  {
    let _ = (app, mgr, config);
    Err("Ekstensi MCP hanya didukung di desktop".to_string())
  }
}

#[tauri::command]
async fn delete_mcp_server(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  id: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengelola ekstensi MCP".to_string());
  }
  #[cfg(desktop)]
  {
    mgr.delete_mcp_server(&app, &id).await
  }
  #[cfg(not(desktop))]
  {
    let _ = (app, mgr, id);
    Err("Ekstensi MCP hanya didukung di desktop".to_string())
  }
}

#[tauri::command]
async fn test_mcp_server(
  webview: tauri::Webview,
  config: McpServerConfig,
) -> Result<McpToolTestResult, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menguji ekstensi MCP".to_string());
  }
  #[cfg(desktop)]
  {
    match mcp_bridge::list_server_tools(&config).await {
      Ok(tools) => Ok(McpToolTestResult {
        ok: true,
        tools,
        error: None,
      }),
      Err(err) => Ok(McpToolTestResult {
        ok: false,
        tools: Vec::new(),
        error: Some(err),
      }),
    }
  }
  #[cfg(not(desktop))]
  {
    let _ = config;
    Err("Ekstensi MCP hanya didukung di desktop".to_string())
  }
}

#[tauri::command]
async fn update_browser_bridge_config(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  enabled: bool,
  port: u16,
  max_agent_steps: u8,
  require_approval_for_sensitive: bool,
  regenerate_token: Option<bool>,
) -> Result<BrowserBridgeUpdateResponse, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengonfigurasi pendamping browser".to_string());
  }
  #[cfg(desktop)]
  {
    let (snapshot, status) = mgr
      .update_browser_bridge_config(
        &app,
        enabled,
        port,
        max_agent_steps,
        require_approval_for_sensitive,
        regenerate_token.unwrap_or(false),
      )
      .await?;
    Ok(BrowserBridgeUpdateResponse { snapshot, status })
  }
  #[cfg(not(desktop))]
  {
    let _ = (app, mgr, enabled, port, max_agent_steps, require_approval_for_sensitive, regenerate_token);
    Err("Pendamping browser hanya didukung di desktop".to_string())
  }
}

#[tauri::command]
async fn open_browser_extension_dir(
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
) -> Result<String, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat membuka direktori ekstensi browser".to_string());
  }
  #[cfg(desktop)]
  {
    mgr.open_browser_extension_dir().await
  }
  #[cfg(not(desktop))]
  {
    let _ = mgr;
    Err("Pendamping browser hanya didukung di desktop".to_string())
  }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct ImChannelSaveResponse {
  snapshot: ManagerSnapshot,
  statuses: Vec<ImChannelRuntimeStatus>,
}

#[tauri::command]
async fn get_im_channel_statuses(
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
) -> Result<Vec<ImChannelRuntimeStatus>, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat melihat status saluran pesan".to_string());
  }
  #[cfg(desktop)]
  {
    Ok(mgr.get_im_channel_statuses().await)
  }
  #[cfg(not(desktop))]
  {
    let _ = mgr;
    Ok(Vec::new())
  }
}

#[tauri::command]
async fn save_im_channel(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  channel: ImChannelConfig,
) -> Result<ImChannelSaveResponse, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menyimpan konfigurasi saluran pesan".to_string());
  }
  #[cfg(desktop)]
  {
    let (snapshot, statuses) = mgr.save_im_channel(&app, channel).await?;
    Ok(ImChannelSaveResponse { snapshot, statuses })
  }
  #[cfg(not(desktop))]
  {
    let _ = (app, mgr, channel);
    Err("Saluran pesan eksternal hanya didukung di desktop".to_string())
  }
}

#[tauri::command]
async fn delete_im_channel(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  channel_id: String,
) -> Result<ImChannelSaveResponse, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menghapus saluran pesan".to_string());
  }
  #[cfg(desktop)]
  {
    let (snapshot, statuses) = mgr.delete_im_channel(&app, channel_id).await?;
    Ok(ImChannelSaveResponse { snapshot, statuses })
  }
  #[cfg(not(desktop))]
  {
    let _ = (app, mgr, channel_id);
    Err("Saluran pesan eksternal hanya didukung di desktop".to_string())
  }
}

#[tauri::command]
async fn start_wechat_ilink_qr_login(
  webview: tauri::Webview,
  base_url: Option<String>,
) -> Result<ImWechatQrStartResult, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat memulai penautan QR WeChat".to_string());
  }
  #[cfg(desktop)]
  {
    crate::im_channel::start_wechat_qr_login(
      base_url
        .as_deref()
        .unwrap_or(storage::DEFAULT_WECHAT_ILINK_BASE_URL),
    )
    .await
  }
  #[cfg(not(desktop))]
  {
    let _ = base_url;
    Err("Saluran WeChat iLink hanya didukung di desktop".to_string())
  }
}

#[tauri::command]
async fn poll_wechat_ilink_qr_login(
  webview: tauri::Webview,
  base_url: Option<String>,
  qrcode: String,
) -> Result<ImWechatQrPollResult, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat memeriksa status pemindaian QR WeChat".to_string());
  }
  #[cfg(desktop)]
  {
    crate::im_channel::poll_wechat_qr_login(
      base_url
        .as_deref()
        .unwrap_or(storage::DEFAULT_WECHAT_ILINK_BASE_URL),
      &qrcode,
    )
    .await
  }
  #[cfg(not(desktop))]
  {
    let _ = (base_url, qrcode);
    Err("Saluran WeChat iLink hanya didukung di desktop".to_string())
  }
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn update_cloud_sync_config(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  config: CloudSyncRequestConfig,
  sync_passphrase: String,
  auto_sync_enabled: bool,
  auto_pull_on_startup: bool,
  auto_push_on_auth: bool,
  auto_pull_on_resume: bool,
  auto_push_interval_mins: u16,
  auto_include_proxy: bool,
  auto_include_full_config: Option<bool>,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengonfigurasi sinkronisasi otomatis cloud".to_string());
  }
  mgr
    .update_cloud_sync_config(
      &app,
      config,
      &sync_passphrase,
      auto_sync_enabled,
      auto_pull_on_startup,
      auto_push_on_auth,
      auto_pull_on_resume,
      auto_push_interval_mins,
      auto_include_proxy,
      auto_include_full_config,
    )
    .await
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn export_cloud_sync_config_qr(
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  config: CloudSyncRequestConfig,
  sync_passphrase: String,
  auto_sync_enabled: bool,
  auto_pull_on_startup: bool,
  auto_push_on_auth: bool,
  auto_pull_on_resume: bool,
  auto_push_interval_mins: u16,
  auto_include_proxy: bool,
) -> Result<CloudSyncConfigQrResult, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat membuat kode konfigurasi sinkronisasi cloud".to_string());
  }
  mgr
    .export_cloud_sync_config_qr(
      config,
      sync_passphrase,
      auto_sync_enabled,
      auto_pull_on_startup,
      auto_push_on_auth,
      auto_pull_on_resume,
      auto_push_interval_mins,
      auto_include_proxy,
    )
    .await
}

#[tauri::command]
async fn import_cloud_sync_config_uri(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  config_uri: String,
  pull_now: Option<bool>,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengimpor kode konfigurasi sinkronisasi cloud".to_string());
  }
  mgr
    .import_cloud_sync_config_uri(&app, config_uri, pull_now.unwrap_or(true))
    .await
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn update_webdav_auto_sync(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  url: String,
  username: String,
  password: String,
  filename: Option<String>,
  sync_passphrase: String,
  auto_sync_enabled: bool,
  auto_pull_on_startup: bool,
  auto_push_interval_mins: u16,
  auto_include_proxy: bool,
  auto_include_full_config: Option<bool>,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengonfigurasi sinkronisasi otomatis WebDAV".to_string());
  }
  mgr
    .update_webdav_auto_sync(
      &app,
      &url,
      &username,
      &password,
      filename.as_deref(),
      &sync_passphrase,
      auto_sync_enabled,
      auto_pull_on_startup,
      auto_push_interval_mins,
      auto_include_proxy,
      auto_include_full_config,
    )
    .await
}

#[tauri::command]
async fn export_sync_bundle(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  passphrase: String,
  include_proxy: Option<bool>,
  account_keys: Option<Vec<String>>,
  include_full_config: Option<bool>,
) -> Result<ExportSyncBundleResponse, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengekspor cadangan sinkronisasi".to_string());
  }
  mgr
    .export_sync_bundle(
      &app,
      passphrase,
      include_proxy.unwrap_or(false),
      account_keys,
      include_full_config.unwrap_or(false),
    )
    .await
}

#[tauri::command]
async fn import_sync_bundle(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  bundle_json: String,
  passphrase: String,
  include_proxy: Option<bool>,
  include_full_config: Option<bool>,
) -> Result<ImportSyncBundleResponse, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengimpor cadangan sinkronisasi".to_string());
  }
  mgr
    .import_sync_bundle(
      &app,
      bundle_json,
      passphrase,
      include_proxy.unwrap_or(false),
      include_full_config.unwrap_or(false),
    )
    .await
}

#[tauri::command]
async fn start_lan_sync_share(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  passphrase: Option<String>,
  include_proxy: Option<bool>,
  account_keys: Option<Vec<String>>,
  include_full_config: Option<bool>,
) -> Result<LanSyncShareInfo, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengaktifkan sinkronisasi LAN".to_string());
  }
  mgr
    .start_lan_sync_share(
      &app,
      passphrase,
      include_proxy.unwrap_or(false),
      account_keys,
      include_full_config.unwrap_or(false),
    )
    .await
}

#[tauri::command]
async fn start_relay_sync_share(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  relay_url: Option<String>,
  include_proxy: Option<bool>,
  account_keys: Option<Vec<String>>,
  include_full_config: Option<bool>,
) -> Result<LanSyncShareInfo, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengaktifkan sinkronisasi relai terenkripsi".to_string());
  }
  mgr
    .start_relay_sync_share(
      &app,
      relay_url,
      include_proxy.unwrap_or(false),
      account_keys,
      include_full_config.unwrap_or(false),
    )
    .await
}

#[tauri::command]
async fn stop_lan_sync_share(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
) -> Result<(), String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menghentikan berbagi sinkronisasi".to_string());
  }
  mgr.stop_lan_sync_share(&app).await
}

#[tauri::command]
async fn pull_lan_sync_share(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  address: String,
  passphrase: String,
  include_proxy: Option<bool>,
  include_full_config: Option<bool>,
) -> Result<ImportSyncBundleResponse, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menarik sinkronisasi LAN".to_string());
  }
  mgr
    .pull_lan_sync_share(
      &app,
      address,
      passphrase,
      include_proxy.unwrap_or(false),
      include_full_config.unwrap_or(false),
    )
    .await
}

#[tauri::command]
async fn scan_sync_qr_code(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
) -> Result<ScanQrResult, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat memanggil sinkronisasi pemindaian QR".to_string());
  }
  mgr.scan_sync_qr_code(&app).await
}

#[tauri::command]
async fn test_cloud_sync(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  config: CloudSyncRequestConfig,
) -> Result<CloudSyncTestResult, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menguji sinkronisasi cloud".to_string());
  }
  mgr.test_cloud_sync(&app, config).await
}

#[tauri::command]
async fn push_cloud_sync(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  config: CloudSyncRequestConfig,
  passphrase: String,
  include_proxy: Option<bool>,
  account_keys: Option<Vec<String>>,
  include_full_config: Option<bool>,
) -> Result<CloudSyncPushResult, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengunggah sinkronisasi cloud".to_string());
  }
  mgr
    .push_cloud_sync(
      &app,
      config,
      passphrase,
      include_proxy.unwrap_or(false),
      account_keys,
      include_full_config.unwrap_or(false),
    )
    .await
}

#[tauri::command]
async fn pull_cloud_sync(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  config: CloudSyncRequestConfig,
  passphrase: String,
  include_proxy: Option<bool>,
  include_full_config: Option<bool>,
) -> Result<ImportSyncBundleResponse, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menarik sinkronisasi cloud".to_string());
  }
  mgr
    .pull_cloud_sync(
      &app,
      config,
      passphrase,
      include_proxy.unwrap_or(false),
      include_full_config.unwrap_or(false),
    )
    .await
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn self_hosted_sync_auth(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  url: String,
  username: String,
  password: String,
  invite_code: Option<String>,
  sync_passphrase: String,
  is_register: bool,
  sync_realtime_enabled: Option<bool>,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat masuk ke layanan sinkronisasi mandiri".to_string());
  }
  mgr
    .self_hosted_sync_auth(
      &app,
      url,
      username,
      password,
      invite_code,
      sync_passphrase,
      is_register,
      sync_realtime_enabled.unwrap_or(true),
    )
    .await
}

#[tauri::command]
async fn self_hosted_sync_list_devices(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
) -> Result<Vec<self_hosted_sync::SelfHostedDeviceInfo>, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat melihat perangkat yang sedang login".to_string());
  }
  mgr.self_hosted_sync_list_devices(&app).await
}

#[tauri::command]
async fn self_hosted_sync_revoke_device(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  device_id: String,
) -> Result<Vec<self_hosted_sync::SelfHostedDeviceInfo>, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengeluarkan perangkat sinkronisasi".to_string());
  }
  mgr.self_hosted_sync_revoke_device(&app, &device_id).await
}

#[tauri::command]
async fn self_hosted_sync_logout(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat keluar dari login sinkronisasi mandiri".to_string());
  }
  mgr.self_hosted_sync_logout(&app).await
}

#[tauri::command]
async fn account_auth(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  server_url: Option<String>,
  username: String,
  password: String,
  invite_code: Option<String>,
  is_register: bool,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat masuk ke akun Multi Account Manager".to_string());
  }
  mgr
    .account_auth(&app, server_url, username, password, invite_code, is_register)
    .await
}

#[tauri::command]
async fn account_refresh_profile(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menyegarkan status akun".to_string());
  }
  mgr.account_refresh_profile(&app).await
}

#[tauri::command]
async fn account_list_devices(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
) -> Result<self_hosted_sync::SelfHostedDevicesResponse, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat melihat perangkat yang sedang login".to_string());
  }
  mgr.account_list_devices(&app).await
}

#[tauri::command]
async fn account_revoke_device(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  device_id: String,
) -> Result<Vec<self_hosted_sync::SelfHostedDeviceInfo>, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengeluarkan perangkat yang login".to_string());
  }
  mgr.account_revoke_device(&app, &device_id).await
}

#[tauri::command]
async fn account_logout(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat keluar dari akun Multi Account Manager".to_string());
  }
  mgr.account_logout(&app).await
}

#[tauri::command]
async fn self_hosted_sync_pull_events_now(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menarik pesan waktu nyata".to_string());
  }
  mgr.self_hosted_sync_pull_events_now(&app).await
}

#[tauri::command]
async fn test_webdav_sync(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  url: String,
  username: String,
  password: String,
  filename: Option<String>,
) -> Result<WebDavTestResult, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menguji sinkronisasi WebDAV".to_string());
  }
  mgr
    .test_webdav_sync(&app, url, username, password, filename)
    .await
}

#[tauri::command]
async fn push_webdav_sync(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  url: String,
  username: String,
  password: String,
  filename: Option<String>,
  passphrase: String,
  include_proxy: Option<bool>,
  account_keys: Option<Vec<String>>,
  include_full_config: Option<bool>,
) -> Result<WebDavPushResult, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengunggah sinkronisasi WebDAV".to_string());
  }
  mgr
    .push_webdav_sync(
      &app,
      url,
      username,
      password,
      filename,
      passphrase,
      include_proxy.unwrap_or(false),
      account_keys,
      include_full_config.unwrap_or(false),
    )
    .await
}

#[tauri::command]
async fn pull_webdav_sync(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  url: String,
  username: String,
  password: String,
  filename: Option<String>,
  passphrase: String,
  include_proxy: Option<bool>,
  include_full_config: Option<bool>,
) -> Result<ImportSyncBundleResponse, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menarik sinkronisasi WebDAV".to_string());
  }
  mgr
    .pull_webdav_sync(
      &app,
      url,
      username,
      password,
      filename,
      passphrase,
      include_proxy.unwrap_or(false),
      include_full_config.unwrap_or(false),
    )
    .await
}

#[tauri::command]
async fn select_group_chat(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  group_id: Option<String>,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengganti obrolan grup".to_string());
  }
  mgr.select_group_chat(&app, group_id).await
}

#[tauri::command]
async fn create_group_chat(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  name: String,
  members: Vec<AccountKey>,
  timezone: Option<String>,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat membuat obrolan grup".to_string());
  }
  mgr.create_group_chat(&app, name, members, timezone).await
}

#[tauri::command]
async fn update_group_chat(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  group_id: String,
  name: String,
  members: Vec<AccountKey>,
  timezone: Option<String>,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengedit obrolan grup".to_string());
  }
  mgr.update_group_chat(&app, group_id, name, members, timezone).await
}

#[tauri::command]
async fn delete_group_chat(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  group_id: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menghapus obrolan grup".to_string());
  }
  mgr.delete_group_chat(&app, group_id).await
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn send_group_message(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  group_id: String,
  content: String,
  target_members: Option<Vec<AccountKey>>,
  auto_channels: Option<Vec<String>>,
  attachments: Option<Vec<crate::protocol_client::DirectUploadAttachment>>,
  reply_to_id: Option<String>,
  template_id: Option<String>,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengirim pesan obrolan grup".to_string());
  }
  mgr
    .send_group_message(&app, group_id, content, target_members, auto_channels, attachments, reply_to_id, template_id)
    .await
}

#[tauri::command]
async fn retry_group_message(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  group_id: String,
  msg_id: String,
  resume_commander: Option<bool>,
  force_retry: Option<bool>,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mencoba ulang pesan obrolan grup".to_string());
  }
  mgr
    .retry_group_message(
      &app,
      group_id,
      msg_id,
      resume_commander.unwrap_or(false),
      force_retry.unwrap_or(false),
    )
    .await
}

#[tauri::command]
async fn resolve_group_approval(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  group_id: String,
  msg_id: String,
  decision: String,
  input_text: Option<String>,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat memproses otorisasi obrolan grup".to_string());
  }
  mgr
    .resolve_group_approval(&app, group_id, msg_id, decision, input_text)
    .await
}

#[tauri::command]
async fn load_chat_history(
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  owner: String,
  before: usize,
) -> Result<Vec<storage::GroupChatMessage>, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat membaca riwayat pesan".to_string());
  }
  mgr.load_chat_history(owner, before).await
}

#[tauri::command]
async fn load_cached_media(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  cache_file: String,
) -> Result<CachedMediaPayload, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat membaca cache media".to_string());
  }
  mgr.load_cached_media(&app, cache_file).await
}

#[tauri::command]
async fn save_cached_media_to_downloads(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  cache_file: String,
  suggested_name: Option<String>,
) -> Result<String, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menyimpan lampiran".to_string());
  }
  mgr
    .save_cached_media_to_downloads(&app, cache_file, suggested_name)
    .await
}

#[tauri::command]
async fn sync_group_message_reply(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  group_id: String,
  msg_id: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menyinkronkan balasan obrolan grup".to_string());
  }
  mgr.sync_group_message_reply(&app, group_id, msg_id).await
}

#[tauri::command]
async fn clear_group_messages(
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  group_id: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengosongkan riwayat obrolan grup".to_string());
  }
  mgr.clear_group_messages(group_id).await
}

#[tauri::command]
async fn start_group_new_topic(
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  group_id: String,
  keep_shared_context: bool,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat memulai topik baru".to_string());
  }
  mgr.start_group_new_topic(group_id, keep_shared_context).await
}

#[tauri::command]
async fn update_group_knowledge(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  group_id: String,
  shared_context: String,
  shared_skills: Vec<GroupSharedSkill>,
  member_roles: Vec<GroupMemberRole>,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menyimpan konfigurasi pengetahuan obrolan grup".to_string());
  }
  let snap = mgr
    .update_group_knowledge(group_id.clone(), shared_context, shared_skills, member_roles)
    .await?;
  mgr.enqueue_group_upsert_by_id(&app, &group_id).await;
  Ok(snap)
}

#[tauri::command]
async fn append_group_shared_context(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  group_id: String,
  snippet: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menyimpan konteks obrolan grup".to_string());
  }
  let snap = mgr
    .append_group_shared_context(group_id.clone(), snippet)
    .await?;
  mgr.enqueue_group_upsert_by_id(&app, &group_id).await;
  Ok(snap)
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn upsert_external_agent(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  id: Option<String>,
  kind: ExternalAgentKind,
  name: String,
  base_url: String,
  api_key: String,
  model: String,
  command: String,
  args: Vec<String>,
  workdir: Option<String>,
  provider_preset: Option<String>,
  supports_vision: Option<bool>,
  enable_computer_use: Option<bool>,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengelola anggota API / CLI".to_string());
  }
  let res = mgr
    .upsert_external_agent(
      id,
      kind,
      name,
      base_url,
      api_key,
      model,
      command,
      args,
      workdir,
      provider_preset,
      supports_vision,
      enable_computer_use,
    )
    .await?;
  mgr.push_local_host_presence(&app).await;
  Ok(res)
}

#[tauri::command]
async fn fetch_openai_models(
  webview: tauri::Webview,
  base_url: String,
  api_key: String,
) -> Result<Vec<String>, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengambil daftar model".to_string());
  }
  group_transport::fetch_openai_models(&base_url, &api_key).await
}

#[tauri::command]
async fn check_desktop_control_permissions(
  webview: tauri::Webview,
) -> Result<desktop_tools::DesktopPermissionStatus, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat memeriksa izin kontrol desktop".to_string());
  }
  Ok(desktop_tools::check_permissions())
}

#[tauri::command]
async fn get_desktop_queue_status(
  webview: tauri::Webview,
) -> Result<desktop_tools::DesktopQueueStatus, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat melihat status antrean kontrol".to_string());
  }
  Ok(desktop_tools::get_desktop_queue_status())
}

#[tauri::command]
async fn open_desktop_permission_settings(
  webview: tauri::Webview,
  kind: String,
) -> Result<(), String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat membuka pengaturan izin".to_string());
  }
  desktop_tools::open_permission_settings(&kind)
}

#[tauri::command]
async fn update_computer_use_settings(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  settings: ComputerUseSettings,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengubah pengaturan kontrol desktop".to_string());
  }
  mgr.update_computer_use_settings(&app, settings).await
}

#[tauri::command]
async fn stop_desktop_control(
  app: AppHandle,
  webview: tauri::Webview,
) -> Result<(), String> {
  use tauri::Emitter;

  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menghentikan kontrol desktop".to_string());
  }
  desktop_tools::trigger_emergency_stop();
  let _ = app.emit(
    "desktop-control-progress",
    desktop_tools::DesktopControlProgress {
      active: false,
      step: 0,
      max_steps: 0,
      action: "Dihentikan secara manual".to_string(),
      target_name: String::new(),
    },
  );
  Ok(())
}

#[tauri::command]
async fn resolve_desktop_approval(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  approval_id: String,
  decision: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat memproses persetujuan kontrol desktop".to_string());
  }
  mgr
    .resolve_desktop_approval_by_id(&app, &approval_id, &decision)
    .await
}

#[tauri::command]
async fn delete_external_agent(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  id: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menghapus anggota API / CLI".to_string());
  }
  let res = mgr.delete_external_agent(id).await?;
  mgr.push_local_host_presence(&app).await;
  Ok(res)
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
async fn update_group_workflow(
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  group_id: String,
  workflow_mode: GroupWorkflowMode,
  max_relay_hops: u8,
  commander: Option<AccountKey>,
  cross_member_context: Option<bool>,
  allow_relay_return: Option<bool>,
  max_revisits_per_member: Option<u8>,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengubah mode kolaborasi".to_string());
  }
  mgr
    .update_group_workflow(
      group_id,
      workflow_mode,
      max_relay_hops,
      commander,
      cross_member_context,
      allow_relay_return,
      max_revisits_per_member,
    )
    .await
}

#[tauri::command]
async fn stop_group_relay(
  app: AppHandle,
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  group_id: String,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menghentikan estafet obrolan grup".to_string());
  }
  mgr.stop_group_relay(&app, group_id).await
}

#[tauri::command]
async fn reset_group_thread_binding(
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  group_id: String,
  member: AccountKey,
) -> Result<ManagerSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mereset sesi terikat anggota".to_string());
  }
  mgr.reset_group_thread_binding(group_id, member).await
}

#[tauri::command]
async fn get_site_adapters(
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
) -> Result<SiteAdaptersSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat melihat aturan adaptasi situs".to_string());
  }
  Ok(mgr.get_site_adapters().await)
}

#[tauri::command]
async fn save_site_adapter_overrides(
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
  raw_json: String,
) -> Result<SiteAdaptersSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat menyimpan aturan adaptasi situs".to_string());
  }
  mgr.save_site_adapter_overrides(raw_json).await
}

#[tauri::command]
async fn reset_site_adapter_overrides(
  mgr: State<'_, Arc<SessionManager>>,
  webview: tauri::Webview,
) -> Result<SiteAdaptersSnapshot, String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mereset aturan adaptasi situs".to_string());
  }
  mgr.reset_site_adapter_overrides().await
}

#[tauri::command]
async fn check_for_updates(app: AppHandle) -> Result<UpdateCheckResult, String> {
  updater::check_for_updates(&app).await
}

#[tauri::command]
async fn download_and_install_update(
  app: AppHandle,
  request: InstallUpdateRequest,
) -> Result<InstallUpdateOutcome, String> {
  updater::download_and_install_update(&app, request).await
}

#[tauri::command]
async fn open_external_url(app: AppHandle, url: String) -> Result<(), String> {
  updater::open_external_url(&app, &url).await
}

#[tauri::command]
async fn get_community_qr(force: Option<bool>) -> Result<updater::CommunityQrInfo, String> {
  updater::fetch_community_qr(force.unwrap_or(false)).await
}

#[tauri::command]
async fn get_special_thanks(force: Option<bool>) -> Result<updater::SpecialThanksInfo, String> {
  updater::fetch_special_thanks(force.unwrap_or(false)).await
}

#[tauri::command]
async fn window_control(
  app: AppHandle,
  webview: tauri::Webview,
  action: String,
) -> Result<(), String> {
  if webview.label() != "manager" {
    return Err("Hanya halaman manajemen akun yang dapat mengontrol jendela utama".to_string());
  }
  #[cfg(desktop)]
  {
    let Some(win) = app.get_window("main") else {
      return Ok(());
    };
    match action.as_str() {
      "start_dragging" => {
        win.start_dragging().map_err(|e| format!("Gagal menyeret jendela: {e}"))?;
      }
      "minimize" => {
        win.minimize().map_err(|e| format!("Gagal meminimalkan jendela: {e}"))?;
      }
      "toggle_maximize" => {
        let max = win.is_maximized().unwrap_or(false);
        if max {
          win.unmaximize().map_err(|e| format!("Gagal memulihkan jendela: {e}"))?;
        } else {
          win.maximize().map_err(|e| format!("Gagal memaksimalkan jendela: {e}"))?;
        }
        if let Some(win_state) = app.try_state::<Arc<DesktopWindowStateManager>>() {
          win_state.capture_and_persist(&win);
        }
      }
      "close" => {
        win.close().map_err(|e| format!("Gagal menutup jendela: {e}"))?;
      }
      "reveal" => {
        #[cfg(windows)]
        reveal_main_window_once(&app);
      }
      _ => {}
    }
  }
  #[cfg(not(desktop))]
  let _ = (app, action);
  Ok(())
}

#[cfg(desktop)]
fn resolve_default_app_data_dir() -> Option<std::path::PathBuf> {
  #[cfg(target_os = "macos")]
  {
    return std::env::var_os("HOME").map(|home| {
      std::path::PathBuf::from(home)
        .join("Library")
        .join("Application Support")
        .join("com.najam.multiaccountmanager")
    });
  }
  #[cfg(windows)]
  {
    return std::env::var_os("APPDATA")
      .map(|appdata| std::path::PathBuf::from(appdata).join("com.najam.multiaccountmanager"));
  }
  #[cfg(all(not(target_os = "macos"), not(windows)))]
  {
    if let Some(xdg) = std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
      return Some(std::path::PathBuf::from(xdg).join("com.najam.multiaccountmanager"));
    }
    std::env::var_os("HOME").map(|home| {
      std::path::PathBuf::from(home)
        .join(".local")
        .join("share")
        .join("com.najam.multiaccountmanager")
    })
  }
}

#[cfg(desktop)]
fn extract_cue_callback_arg<I, S>(args: I) -> Option<String>
where
  I: IntoIterator<Item = S>,
  S: AsRef<str>,
{
  let mut iter = args.into_iter();
  while let Some(arg) = iter.next() {
    let s = arg.as_ref().trim();
    if s == "--cue-callback" {
      if let Some(next) = iter.next() {
        let val = next.as_ref().trim();
        if !val.is_empty() {
          return Some(val.to_string());
        }
      }
    } else if s.starts_with("cuedev://") || s.starts_with("cue://") {
      return Some(s.to_string());
    }
  }
  None
}

#[cfg(desktop)]
fn try_forward_cue_callback_from_cli() -> bool {
  use std::io::{Read, Write};

  let Some(raw_url) = extract_cue_callback_arg(std::env::args().skip(1)) else {
    return false;
  };
  let Some(app_data_dir) = resolve_default_app_data_dir() else {
    return true;
  };
  let Ok(port_raw) = std::fs::read_to_string(app_data_dir.join("cue-callback-port")) else {
    return true;
  };
  let Ok(port) = port_raw.trim().parse::<u16>() else {
    return true;
  };
  let query = url::form_urlencoded::Serializer::new(String::new())
    .append_pair("url", &raw_url)
    .finish();
  let mut stream_opt = std::net::TcpStream::connect(("127.0.0.1", port)).ok();
  if stream_opt.is_none() {
    std::thread::sleep(std::time::Duration::from_millis(150));
    stream_opt = std::net::TcpStream::connect(("127.0.0.1", port)).ok();
  }
  if let Some(mut stream) = stream_opt {
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(3)));
    let _ = stream.set_write_timeout(Some(std::time::Duration::from_secs(3)));
    let req = format!(
      "GET /cue-callback?{query} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"
    );
    let _ = stream.write_all(req.as_bytes());
    let _ = stream.flush();
    let _ = stream.shutdown(std::net::Shutdown::Write);
    let mut resp = [0u8; 256];
    let _ = stream.read(&mut resp);
  }
  true
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  let _ = rustls::crypto::ring::default_provider().install_default();
  #[cfg(desktop)]
  if try_forward_cue_callback_from_cli() {
    return;
  }

  let _tokio_runtime = tokio::runtime::Builder::new_multi_thread()
    .enable_all()
    .thread_stack_size(8 * 1024 * 1024)
    .build()
    .ok()
    .inspect(|rt| {
      tauri::async_runtime::set(rt.handle().clone());
    });

  let builder = tauri::Builder::default();

  #[cfg(desktop)]
  let builder = builder.plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
    if let Some(cb_url) = extract_cue_callback_arg(args.iter().map(|s| s.as_str())) {
      if let Some(mgr) = app.try_state::<Arc<SessionManager>>() {
        let mgr_cb = Arc::clone(&mgr);
        let app_cb = app.clone();
        tauri::async_runtime::spawn(async move {
          mgr_cb.handle_cue_desktop_callback(&app_cb, &cb_url).await;
        });
      }
    }
    if let Some(win) = app.get_window("main") {
      #[cfg(windows)]
      {
        MAIN_WINDOW_SHOWN.store(true, Ordering::SeqCst);
        if PENDING_INITIAL_MAXIMIZE.swap(false, Ordering::SeqCst) {
          let _ = win.maximize();
        }
      }
      let _ = win.unminimize();
      let _ = win.show();
      let _ = win.set_focus();
    }
  }));

  let builder = builder.plugin(tauri_plugin_notification::init());

  #[cfg(desktop)]
  let builder = builder
    .plugin(tauri_plugin_global_shortcut::Builder::new().build())
    .plugin(tauri_plugin_dialog::init());

  #[cfg(mobile)]
  let builder = builder.plugin(platform::mobile::init());

  let builder = extensions::register_plugins(builder);

  builder
    .setup(|app| {
      let app_data_dir = app.path().app_data_dir()?;
      #[cfg(desktop)]
      let window_state_dir = app_data_dir.clone();
      let session_mgr = Arc::new(SessionManager::new(app_data_dir));
      app.manage(Arc::clone(&session_mgr));

      #[cfg(desktop)]
      {
        use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
        use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

        let toggle_item = MenuItem::with_id(app, "tray_toggle", "Show / Hide Window", true, None::<&str>)?;
        let sep_item = PredefinedMenuItem::separator(app)?;
        let quit_item = MenuItem::with_id(app, "tray_quit", "Quit Multi Account Manager", true, None::<&str>)?;
        let tray_menu = Menu::with_items(app, &[&toggle_item, &sep_item, &quit_item])?;
        let tray_icon = match app.default_window_icon().cloned() {
          Some(icon) => icon,
          None => tauri::image::Image::from_bytes(include_bytes!("../icons/32x32.png"))?,
        };
        let _tray = TrayIconBuilder::with_id("main-tray")
          .icon(tray_icon)
          .menu(&tray_menu)
          .tooltip("Multi Account Manager")
          .show_menu_on_left_click(false)
          .on_menu_event(|app_handle, event| match event.id().as_ref() {
            "tray_toggle" => SessionManager::toggle_main_window(app_handle),
            "tray_quit" => {
              if let Some(win_state) = app_handle.try_state::<Arc<DesktopWindowStateManager>>() {
                if let Some(win) = app_handle.get_window("main") {
                  win_state.capture_from_window(&win);
                }
                win_state.persist();
              }
              QUIT_REQUESTED.store(true, Ordering::SeqCst);
              app_handle.exit(0);
            }
            _ => {}
          })
          .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
              button: MouseButton::Left,
              button_state: MouseButtonState::Up,
              ..
            } = event
            {
              SessionManager::toggle_main_window(tray.app_handle());
            }
          })
          .build(app)?;
        app.manage(TrayItems {
          toggle: toggle_item,
          quit: quit_item,
        });
        SessionManager::register_desktop_stop_shortcut(app.handle());

        let (win_state_mgr, has_saved_window_state) =
          DesktopWindowStateManager::load(&window_state_dir);
        app.manage(Arc::clone(&win_state_mgr));
        let saved_win_state = win_state_mgr.snapshot();

        let initial_bg = desktop_window_bg_color(saved_win_state.dark.unwrap_or(true));
        let main_window_builder = tauri::window::WindowBuilder::new(app, "main")
          .title(APP_TITLE)
          .inner_size(saved_win_state.width, saved_win_state.height)
          .min_inner_size(MIN_MAIN_WIDTH, MIN_MAIN_HEIGHT)
          .background_color(initial_bg)
          .center();
        #[cfg(target_os = "macos")]
        let main_window_builder = main_window_builder
          .title_bar_style(tauri::TitleBarStyle::Overlay)
          .hidden_title(true);
        #[cfg(windows)]
        let main_window_builder = main_window_builder
          .decorations(false)
          .visible(false);
        let main_window = main_window_builder.build()?;
        let (effective_w, effective_h) = if has_saved_window_state {
          let (w, h) = if let (Some(x), Some(y)) = (saved_win_state.x, saved_win_state.y) {
            if let Some(mon) = find_monitor_for_position(&main_window, x, y) {
              restore_window_in_monitor_work_area(
                &main_window,
                &mon,
                saved_win_state.width,
                saved_win_state.height,
                x,
                y,
              )
            } else {
              fit_and_center_window_in_work_area(
                &main_window,
                saved_win_state.width,
                saved_win_state.height,
                true,
              )
            }
          } else {
            fit_and_center_window_in_work_area(
              &main_window,
              saved_win_state.width,
              saved_win_state.height,
              true,
            )
          };
          if saved_win_state.maximized {
            #[cfg(windows)]
            PENDING_INITIAL_MAXIMIZE.store(true, Ordering::SeqCst);
            #[cfg(not(windows))]
            {
              let _ = main_window.maximize();
            }
          }
          (w, h)
        } else {
          fit_and_center_window_in_work_area(
            &main_window,
            saved_win_state.width,
            saved_win_state.height,
            true,
          )
        };
        let initial_zoom = session_mgr.ui_zoom_factor();
        #[cfg(target_os = "macos")]
        platform::position_macos_traffic_lights(
          &main_window,
          28.0 * initial_zoom,
          39.0 * initial_zoom,
        );

        #[cfg(windows)]
        let win_wv_base_dir = app
          .path()
          .app_local_data_dir()
          .or_else(|_| app.path().app_data_dir())?;
        #[cfg(windows)]
        let win_use_sw = platform::windows_manager_should_use_sw_render(&win_wv_base_dir);
        #[cfg(windows)]
        let win_sw_flag_path = platform::windows_manager_sw_flag_path(&win_wv_base_dir);

        let build_manager_wv = |#[allow(unused_variables)] sw_mode: bool| {
          let builder =
            tauri::webview::WebviewBuilder::new("manager", tauri::WebviewUrl::App("index.html".into()))
              .background_color(initial_bg)
              .disable_drag_drop_handler()
              .on_navigation(|url| {
                url.as_str() == "about:blank"
                  || url.scheme() == "tauri"
                  || url.domain() == Some("tauri.localhost")
                  || (cfg!(dev) && url.host_str() == Some("localhost"))
              });
          #[cfg(windows)]
          let builder = {
            let args = platform::windows_manager_webview_args(sw_mode);
            if sw_mode {
              let wv_dir = win_wv_base_dir.join("manager-webview2-safe");
              let _ = std::fs::create_dir_all(&wv_dir);
              builder.data_directory(wv_dir).additional_browser_args(&args)
            } else {
              builder.additional_browser_args(&args)
            }
          };
          builder
        };

        let init_child_size: tauri::Size = main_window
          .inner_size()
          .ok()
          .filter(|s| s.width > 0 && s.height > 0)
          .map(Into::into)
          .unwrap_or_else(|| tauri::LogicalSize::new(effective_w, effective_h).into());

        #[cfg(windows)]
        let (win_in_sw, _manager_wv) = match main_window.add_child(
          build_manager_wv(win_use_sw),
          tauri::PhysicalPosition::new(0, 0),
          init_child_size,
        ) {
          Ok(wv) => (win_use_sw, wv),
          Err(_) if !win_use_sw => {
            if let Some(parent) = win_sw_flag_path.parent() {
              let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(&win_sw_flag_path, b"1");
            (
              true,
              main_window.add_child(
                build_manager_wv(true),
                tauri::PhysicalPosition::new(0, 0),
                init_child_size,
              )?,
            )
          }
          Err(err) => return Err(err.into()),
        };
        #[cfg(not(windows))]
        let _manager_wv = main_window.add_child(
          build_manager_wv(false),
          tauri::LogicalPosition::new(0.0, 0.0),
          init_child_size,
        )?;
        #[cfg(windows)]
        {
          platform::lock_windows_manager_webview_zoom(&_manager_wv, initial_zoom);
          platform::attach_windows_manager_recovery(&_manager_wv, win_sw_flag_path.clone());
          let app_reveal = app.handle().clone();
          tauri::async_runtime::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(2200)).await;
            reveal_main_window_once(&app_reveal);
          });
          let app_wd = app.handle().clone();
          let mgr_wd = Arc::clone(&session_mgr);
          let wv_base_wd = win_wv_base_dir.clone();
          let sw_flag_wd = win_sw_flag_path.clone();
          tauri::async_runtime::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
            if MANAGER_UI_MOUNTED.load(Ordering::SeqCst) {
              return;
            }
            mgr_wd.recompute_desktop_bounds(&app_wd).await;
            if let Some(wv) = app_wd.get_webview("manager") {
              platform::force_show_and_reload_windows_webview(&wv);
            }
            tokio::time::sleep(std::time::Duration::from_secs(6)).await;
            if MANAGER_UI_MOUNTED.load(Ordering::SeqCst) || win_in_sw {
              return;
            }
            if let Some(parent) = sw_flag_wd.parent() {
              let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(&sw_flag_wd, b"1");
            if let Some(old_wv) = app_wd.get_webview("manager") {
              let _ = old_wv.close();
            }
            tokio::time::sleep(std::time::Duration::from_millis(250)).await;
            let Some(win) = app_wd.get_window("main") else {
              return;
            };
            let size: tauri::Size = win
              .inner_size()
              .ok()
              .filter(|s| s.width > 0 && s.height > 0)
              .map(Into::into)
              .unwrap_or_else(|| tauri::LogicalSize::new(1240.0, 800.0).into());
            let safe_dir = wv_base_wd.join("manager-webview2-safe");
            let _ = std::fs::create_dir_all(&safe_dir);
            let safe_args = platform::windows_manager_webview_args(true);
            let safe_builder =
              tauri::webview::WebviewBuilder::new("manager", tauri::WebviewUrl::App("index.html".into()))
                .background_color(initial_bg)
                .disable_drag_drop_handler()
                .data_directory(safe_dir)
                .additional_browser_args(&safe_args)
                .on_navigation(|url| {
                  url.as_str() == "about:blank"
                    || url.scheme() == "tauri"
                    || url.domain() == Some("tauri.localhost")
                    || (cfg!(dev) && url.host_str() == Some("localhost"))
                });
            if let Ok(new_wv) = win.add_child(
              safe_builder,
              tauri::PhysicalPosition::new(0, 0),
              size,
            ) {
              platform::lock_windows_manager_webview_zoom(&new_wv, mgr_wd.ui_zoom_factor());
              platform::attach_windows_manager_recovery(&new_wv, sw_flag_wd);
              mgr_wd.recompute_desktop_bounds(&app_wd).await;
            }
          });
        }
        #[cfg(not(windows))]
        let _ = _manager_wv.set_zoom(initial_zoom);

        let app_for_resize = app.handle().clone();
        let mgr_for_resize = Arc::clone(&session_mgr);
        let win_state_for_events = Arc::clone(&win_state_mgr);
        let resize_seq = Arc::new(std::sync::atomic::AtomicU64::new(0));
        let win_save_seq = Arc::new(std::sync::atomic::AtomicU64::new(0));
        main_window.on_window_event(move |event| match event {
          tauri::WindowEvent::Resized(_)
          | tauri::WindowEvent::ScaleFactorChanged { .. } => {
            if let Some(win) = app_for_resize.get_window("main") {
              #[cfg(target_os = "macos")]
              {
                let z = mgr_for_resize.ui_zoom_factor();
                platform::position_macos_traffic_lights(&win, 28.0 * z, 39.0 * z);
              }
              win_state_for_events.capture_from_window(&win);
            }
            let seq = resize_seq.fetch_add(1, Ordering::SeqCst).wrapping_add(1);
            let seq_ref = Arc::clone(&resize_seq);
            let app_inner = app_for_resize.clone();
            let mgr_inner = Arc::clone(&mgr_for_resize);
            tauri::async_runtime::spawn(async move {
              tokio::time::sleep(std::time::Duration::from_millis(16)).await;
              if seq_ref.load(Ordering::SeqCst) == seq {
                mgr_inner.recompute_desktop_bounds(&app_inner).await;
              }
            });
            let save_seq = win_save_seq.fetch_add(1, Ordering::SeqCst).wrapping_add(1);
            let save_seq_ref = Arc::clone(&win_save_seq);
            let ws_inner = Arc::clone(&win_state_for_events);
            tauri::async_runtime::spawn(async move {
              tokio::time::sleep(std::time::Duration::from_millis(250)).await;
              if save_seq_ref.load(Ordering::SeqCst) == save_seq {
                ws_inner.persist();
              }
            });
          }
          tauri::WindowEvent::Moved(_) => {
            if let Some(win) = app_for_resize.get_window("main") {
              win_state_for_events.capture_from_window(&win);
            }
            let save_seq = win_save_seq.fetch_add(1, Ordering::SeqCst).wrapping_add(1);
            let save_seq_ref = Arc::clone(&win_save_seq);
            let ws_inner = Arc::clone(&win_state_for_events);
            tauri::async_runtime::spawn(async move {
              tokio::time::sleep(std::time::Duration::from_millis(250)).await;
              if save_seq_ref.load(Ordering::SeqCst) == save_seq {
                ws_inner.persist();
              }
            });
          }
          tauri::WindowEvent::Focused(focused) => {
            mgr_for_resize.set_main_window_focused(*focused);
            #[cfg(target_os = "macos")]
            if let Some(win) = app_for_resize.get_window("main") {
              let z = mgr_for_resize.ui_zoom_factor();
              platform::position_macos_traffic_lights(&win, 28.0 * z, 39.0 * z);
            }
            if *focused {
              let app_inner = app_for_resize.clone();
              let mgr_inner = Arc::clone(&mgr_for_resize);
              tauri::async_runtime::spawn(async move {
                mgr_inner.trigger_silent_sync(&app_inner, false).await;
                mgr_inner.trigger_cloud_pull_on_resume(&app_inner, 60_000);
              });
            }
          }
          tauri::WindowEvent::CloseRequested { api, .. } => {
            if let Some(win) = app_for_resize.get_window("main") {
              win_state_for_events.capture_and_persist(&win);
            } else {
              win_state_for_events.persist();
            }
            mgr_for_resize.trigger_telemetry_flush();
            if !QUIT_REQUESTED.load(Ordering::SeqCst) && mgr_for_resize.minimize_to_tray_enabled() {
              api.prevent_close();
              mgr_for_resize.set_main_window_focused(false);
              if let Some(win) = app_for_resize.get_window("main") {
                let _ = win.hide();
              }
            }
          }
          _ => {}
        });

        {
          let app_init = app.handle().clone();
          let mgr_init = Arc::clone(&session_mgr);
          tauri::async_runtime::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(80)).await;
            mgr_init.recompute_desktop_bounds(&app_init).await;
          });
        }
      }

      #[cfg(mobile)]
      {
        let _ = APP_TITLE;
        let mobile_wv = tauri::WebviewWindowBuilder::new(
          app,
          "manager",
          tauri::WebviewUrl::App("index.html".into()),
        )
        .build()?;
        #[cfg(target_os = "ios")]
        let _ = mobile_wv.set_zoom(session_mgr.ui_zoom_factor());
        let app_for_mobile = app.handle().clone();
        let mgr_for_mobile = Arc::clone(&session_mgr);
        mobile_wv.on_window_event(move |event| {
          if let tauri::WindowEvent::Focused(true) = event {
            mgr_for_mobile.trigger_cloud_pull_on_resume(&app_for_mobile, 60_000);
          }
        });
      }

      {
        use tauri::Emitter;
        use tauri_plugin_notification::NotificationExt;
        let app_notif = app.handle().clone();
        let mgr_notif = Arc::clone(&session_mgr);
        let _ = app.notification().on_action(move |performed| {
          if performed.action_id() == "dismiss" {
            return;
          }
          #[cfg(desktop)]
          if let Some(win) = app_notif.get_window("main") {
            #[cfg(windows)]
            {
              MAIN_WINDOW_SHOWN.store(true, Ordering::SeqCst);
              if PENDING_INITIAL_MAXIMIZE.swap(false, Ordering::SeqCst) {
                let _ = win.maximize();
              }
            }
            let _ = win.unminimize();
            let _ = win.show();
            let _ = win.set_focus();
          }
          if let Some(notif_id) = performed.notification().map(|n| n.id()) {
            if let Some(target) = mgr_notif.take_notification_target(notif_id) {
              let _ = app_notif.emit("notification-open-target", &target);
            }
          }
        });
      }

      let app_for_boot = app.handle().clone();
      let mgr_for_boot = Arc::clone(&session_mgr);
      #[cfg(desktop)]
      if matches!(
        std::env::var("PROTOCOL_SMOKE_TEST").as_deref(),
        Ok("1") | Ok("cue")
      ) {
        let app_smoke = app.handle().clone();
        let mgr_smoke = Arc::clone(&session_mgr);
        tauri::async_runtime::spawn(async move {
          mgr_smoke.run_protocol_smoke_test(&app_smoke).await;
        });
      }
      if site_adapters::has_server_configured() {
        let adapters_dir = app.path().app_data_dir()?;
        tauri::async_runtime::spawn(async move {
          site_adapters::sync_remote_adapters(adapters_dir).await;
        });
      }
      session_mgr.start_observability_loop();
      tauri::async_runtime::spawn(async move {
        mgr_for_boot.run_startup_tasks(&app_for_boot).await;
      });

      Ok(())
    })
    .invoke_handler(tauri::generate_handler![
      get_manager_state,
      select_provider,
      add_account,
      batch_import_accounts,
      rename_account,
      test_account_proxy,
      update_relay_proxy_settings,
      fetch_subscription_nodes,
      save_proxy_pool,
      rotate_account_proxy_session,
      delete_proxy_pool,
      test_proxy_pool,
      check_accounts_proxy_health,
      copy_account_cookie,
      import_account_cookies,
      start_cue_browser_login,
      import_cue_token_or_cookies,
      refresh_cue_account_status,
      sync_cue_agents,
      select_cue_agent,
      save_cue_custom_role,
      delete_cue_custom_role,
      logout_cue_account,
      start_xiaodou_qr_login,
      poll_xiaodou_qr_login,
      logout_xiaodou_account,
      start_dot_browser_login,
      cancel_dot_browser_login,
      complete_dot_oauth_callback,
      logout_dot_account,
      start_gemini_browser_login,
      cancel_gemini_browser_login,
      send_xiaodou_sms_code,
      login_xiaodou_sms_code,
      open_xiaodou_sso_login,
      check_xiaodou_login_status,
      cancel_cue_browser_waiting,
      reopen_hark_browser_login,
      cancel_hark_browser_waiting,
      send_cue_direct_message,
      clear_cue_direct_chat,
      set_account_lightweight_chat,
      prewarm_account,
      batch_set_lightweight_chat,
      send_direct_message,
      resolve_direct_approval,
      clear_direct_chat,
      cancel_direct_message,
      retry_direct_message,
      export_chat_markdown,
      set_protocol_capture_enabled,
      export_protocol_capture,
      remove_account,
      reorder_accounts,
      reorder_providers,
      reorder_group_chats,
      reload_account,
      sync_muse_display_name,
      clear_account_data,
      reveal_downloaded_file,
      pick_download_directory,
      switch_account,
      set_modal_active,
      set_ui_zoom,
      set_desktop_drawer_open,
      set_desktop_left_pane_width,
      set_app_theme,
      set_app_language,
      open_official_site,
      resolve_uuid_conflict,
      dismiss_notice,
      trigger_quota_sync,
      update_app_settings,
      translate_text,
      test_reply_notification,
      switch_direct_chat_topic,
      delete_direct_chat_topic,
      save_prompt_template,
      delete_prompt_template,
      insert_text_active_webview,
      upsert_note,
      delete_note,
      export_note_markdown,
      set_ai_note_access,
      resolve_ai_note_action,
      undo_ai_note_action,
      add_custom_provider,
      delete_custom_provider,
      update_webdav_auto_sync,
      update_cloud_sync_config,
      export_cloud_sync_config_qr,
      import_cloud_sync_config_uri,
      select_group_chat,
      create_group_chat,
      update_group_chat,
      delete_group_chat,
      send_group_message,
      retry_group_message,
      resolve_group_approval,
      load_cached_media,
      load_chat_history,
      save_cached_media_to_downloads,
      sync_group_message_reply,
      clear_group_messages,
      start_group_new_topic,
      update_group_knowledge,
      append_group_shared_context,
      upsert_external_agent,
      delete_external_agent,
      fetch_openai_models,
      check_desktop_control_permissions,
      get_desktop_queue_status,
      open_desktop_permission_settings,
      update_computer_use_settings,
      stop_desktop_control,
      resolve_desktop_approval,
      get_local_mcp_status,
      update_local_mcp_server,
      upsert_mcp_server,
      delete_mcp_server,
      test_mcp_server,
      pick_local_attachment_files,
      read_clipboard_image,
      convert_heic_to_jpeg,
      update_group_workflow,
      stop_group_relay,
      reset_group_thread_binding,
      get_site_adapters,
      save_site_adapter_overrides,
      reset_site_adapter_overrides,
      check_for_updates,
      download_and_install_update,
      get_community_qr,
      get_special_thanks,
      window_control,
      open_external_url,
      export_sync_bundle,
      import_sync_bundle,
      start_lan_sync_share,
      start_relay_sync_share,
      stop_lan_sync_share,
      pull_lan_sync_share,
      scan_sync_qr_code,
      test_webdav_sync,
      push_webdav_sync,
      pull_webdav_sync,
      test_cloud_sync,
      push_cloud_sync,
      pull_cloud_sync,
      self_hosted_sync_auth,
      self_hosted_sync_list_devices,
      self_hosted_sync_revoke_device,
      self_hosted_sync_logout,
      self_hosted_sync_pull_events_now,
      account_auth,
      account_refresh_profile,
      account_list_devices,
      account_revoke_device,
      account_logout,
      get_browser_bridge_status,
      update_browser_bridge_config,
      open_browser_extension_dir,
      get_im_channel_statuses,
      save_im_channel,
      delete_im_channel,
      start_wechat_ilink_qr_login,
      poll_wechat_ilink_qr_login,
      record_telemetry_feature,
      record_client_diagnostic_log,
      build_diagnostic_preview,
      export_diagnostic_bundle,
      submit_diagnostic_report,
      get_muse_approval_sweep_status,
      start_muse_approval_sweep,
      stop_muse_approval_sweep,
      test_najam_mail_connection,
      save_najam_mail_config,
      get_muse_auto_login_status,
      start_muse_auto_login,
      stop_muse_auto_login,
    ])
    .build(tauri::generate_context!())
    .expect("error while building tauri application")
    .run(|app_handle, event| {
      if matches!(event, tauri::RunEvent::Exit) {
        #[cfg(desktop)]
        if let Some(win_state) = app_handle.try_state::<Arc<DesktopWindowStateManager>>() {
          win_state.persist();
        }
        #[cfg(desktop)]
        if let Some(mgr) = app_handle.try_state::<Arc<SessionManager>>() {
          mgr.shutdown_local_services();
        }
        extensions::on_app_exit();
        singbox_sidecar::shutdown_all();
      }
      #[cfg(target_os = "macos")]
      if let tauri::RunEvent::Reopen {
        has_visible_windows: false,
        ..
      } = event
      {
        if let Some(win) = app_handle.get_window("main") {
          let _ = win.unminimize();
          let _ = win.show();
          let _ = win.set_focus();
        }
      }
      #[cfg(mobile)]
      if let tauri::RunEvent::Resumed = event {
        if let Some(mgr) = app_handle.try_state::<Arc<SessionManager>>() {
          mgr.trigger_cloud_pull_on_resume(app_handle, 60_000);
        }
      }
      #[cfg(all(not(target_os = "macos"), not(mobile)))]
      let _ = app_handle;
    });
}
