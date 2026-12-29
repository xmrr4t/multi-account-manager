use super::*;
use crate::storage::{
  normalize_muse_auto_login_concurrency, normalize_najam_mail_config, MuseAutoLoginItemStatus,
  MuseAutoLoginRequest, MuseAutoLoginStage, MuseAutoLoginStatus, NajamMailConfig,
};

#[cfg(desktop)]
use super::webview_scripts::{
  build_muse_auto_login_step_js, BACKGROUND_RAF_INIT_JS, LOGIN_CAPTURE_INIT_JS,
  WEBVIEW_AUTO_APPROVE_WATCHER_JS,
};

const MUSE_AUTO_LOGIN_EVENT: &str = "muse-auto-login-progress";
const MAX_MUSE_AUTO_LOGIN_BATCH: usize = 100;

#[cfg(desktop)]
const MUSE_AUTO_LOGIN_ACCOUNT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(150);
#[cfg(desktop)]
const MUSE_AUTO_LOGIN_OTP_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(90);

#[cfg(desktop)]
struct AutoLoginStepOutput {
  action: String,
  reason: String,
  label: String,
  error: String,
}

impl SessionManager {
  pub async fn save_najam_mail_config(
    &self,
    app: &AppHandle,
    raw_cfg: NajamMailConfig,
  ) -> Result<ManagerSnapshot, String> {
    let normalized = normalize_najam_mail_config(raw_cfg);
    let _ = crate::najam_mail::normalize_base_url(&normalized.base_url)?;
    let snap = {
      let mut locked = self.inner.lock().await;
      let prev = locked.store.settings.najam_mail.clone();
      locked.store.settings.najam_mail = normalized;
      if let Err(err) = locked.persist_metadata() {
        locked.store.settings.najam_mail = prev;
        return Err(err);
      }
      self.mark_store_dirty();
      Self::snapshot_from_locked(&locked)
    };
    self.emit_snapshot(app, &snap);
    Ok(snap)
  }

  pub fn get_muse_auto_login_status(&self) -> MuseAutoLoginStatus {
    self
      .muse_auto_login_status
      .lock()
      .map(|g| g.clone())
      .unwrap_or_default()
  }

  pub fn stop_muse_auto_login(&self, app: &AppHandle) -> MuseAutoLoginStatus {
    self.muse_auto_login_cancel.store(true, Ordering::SeqCst);
    let snap = {
      let mut st = self
        .muse_auto_login_status
        .lock()
        .unwrap_or_else(|e| e.into_inner());
      if st.running {
        st.cancelled = true;
      }
      st.clone()
    };
    let _ = app.emit_to("manager", MUSE_AUTO_LOGIN_EVENT, &snap);
    snap
  }

  #[cfg(desktop)]
  fn update_auto_login_item(
    &self,
    app: &AppHandle,
    index: usize,
    stage: MuseAutoLoginStage,
    message: impl Into<String>,
    uuid: Option<String>,
    alias: Option<String>,
  ) {
    let snap = {
      let mut st = self
        .muse_auto_login_status
        .lock()
        .unwrap_or_else(|e| e.into_inner());
      if let Some(item) = st.items.get_mut(index) {
        item.stage = stage;
        item.message = message.into();
        if let Some(u) = uuid {
          item.uuid = Some(u);
        }
        if let Some(a) = alias {
          item.alias = a;
        }
        item.updated_at_ms = now_ms();
      }
      recount_auto_login_status(&mut st);
      st.clone()
    };
    let _ = app.emit_to("manager", MUSE_AUTO_LOGIN_EVENT, &snap);
  }

  pub async fn start_muse_auto_login(
    self: &Arc<Self>,
    app: &AppHandle,
    req: MuseAutoLoginRequest,
  ) -> Result<MuseAutoLoginStatus, String> {
    #[cfg(not(desktop))]
    {
      let _ = (app, req);
      return Err("Muse Auto Login is only supported on desktop platforms".to_string());
    }

    #[cfg(desktop)]
    {
      {
        let st = self
          .muse_auto_login_status
          .lock()
          .unwrap_or_else(|e| e.into_inner());
        if st.running {
          return Ok(st.clone());
        }
      }

      if req.items.is_empty() {
        return Err("Enter at least one Muse email or import a .txt file first".to_string());
      }
      if req.items.len() > MAX_MUSE_AUTO_LOGIN_BATCH {
        return Err(format!(
          "Auto Login supports up to {MAX_MUSE_AUTO_LOGIN_BATCH} accounts per batch"
        ));
      }

      // Resolve & persist local Najam Mail configuration.
      let (base_url, api_key, concurrency) = {
        let mut locked = self.inner.lock().await;
        if !locked.conflicts.is_empty() {
          return Err(
            "Please resolve UUID ownership conflicts before adding new accounts".to_string(),
          );
        }
        let mut cfg = locked.store.settings.najam_mail.clone();
        if let Some(ref raw_url) = req.base_url {
          if !raw_url.trim().is_empty() {
            cfg.base_url = raw_url.trim().to_string();
          }
        }
        if let Some(ref raw_key) = req.api_key {
          if !raw_key.trim().is_empty() {
            cfg.api_key = raw_key.trim().to_string();
          }
        }
        if let Some(c) = req.concurrency {
          cfg.default_concurrency = normalize_muse_auto_login_concurrency(c);
        }
        let normalized = normalize_najam_mail_config(cfg);
        let validated_url = crate::najam_mail::normalize_base_url(&normalized.base_url)?;
        if normalized.api_key.trim().is_empty() {
          return Err("Najam Mail API key is required".to_string());
        }
        let prev = locked.store.settings.najam_mail.clone();
        if prev != normalized {
          locked.store.settings.najam_mail = normalized.clone();
          if let Err(err) = locked.persist_metadata() {
            locked.store.settings.najam_mail = prev;
            return Err(err);
          }
          self.mark_store_dirty();
        }
        (
          validated_url,
          normalized.api_key,
          normalized.default_concurrency,
        )
      };

      // Validate proxy & timezone upfront before queuing workers.
      let clean_pool_id = req
        .proxy_pool_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);
      let clean_pool_node_id = if clean_pool_id.is_some() {
        req
          .proxy_pool_node_id
          .as_deref()
          .map(str::trim)
          .filter(|s| !s.is_empty())
          .map(ToString::to_string)
      } else {
        None
      };
      if clean_pool_id.is_none() {
        let _ = platform::parse_account_proxy(req.proxy_url.as_deref().unwrap_or_default())?;
      }
      let _ = platform::parse_account_timezone(req.timezone.as_deref().unwrap_or_default())?;

      // Collect existing Muse account emails (lowercase) for optional skip-existing.
      let existing_muse_emails: HashSet<String> = {
        let locked = self.inner.lock().await;
        let mut set = HashSet::new();
        for acc in &locked.store.accounts {
          if !acc.provider_id.is_muse() {
            continue;
          }
          let low_alias = acc.alias.trim().to_ascii_lowercase();
          if Self::is_email_like_alias(&low_alias) {
            set.insert(low_alias);
          }
          let key = AccountKey {
            provider_id: acc.provider_id.clone(),
            uuid: acc.uuid.clone(),
          };
          if let Some(hint) = locked.cookie_identity_hints.get(&key) {
            let low_hint = hint.trim().to_ascii_lowercase();
            if Self::is_email_like_alias(&low_hint) {
              set.insert(low_hint);
            }
          }
        }
        set
      };

      // Deduplicate & normalize incoming items.
      let started_at_ms = now_ms();
      let mut seen_emails = HashSet::new();
      let mut item_statuses: Vec<MuseAutoLoginItemStatus> = Vec::new();
      let mut work_queue: VecDeque<(usize, String, String)> = VecDeque::new();

      for raw_item in req.items {
        let email = raw_item.email.trim().to_ascii_lowercase();
        if !Self::is_email_like_alias(&email) {
          continue;
        }
        if !seen_emails.insert(email.clone()) {
          continue;
        }
        let custom_alias = raw_item
          .alias
          .as_deref()
          .map(str::trim)
          .filter(|s| !s.is_empty())
          .map(ToString::to_string)
          .unwrap_or_else(|| email.clone());
        let idx = item_statuses.len();
        if req.skip_existing && existing_muse_emails.contains(&email) {
          item_statuses.push(MuseAutoLoginItemStatus {
            index: idx,
            email,
            alias: custom_alias,
            uuid: None,
            stage: MuseAutoLoginStage::Skipped,
            message: "Already exists in Muse accounts".to_string(),
            updated_at_ms: started_at_ms,
          });
        } else {
          item_statuses.push(MuseAutoLoginItemStatus {
            index: idx,
            email: email.clone(),
            alias: custom_alias.clone(),
            uuid: None,
            stage: MuseAutoLoginStage::Queued,
            message: "Queued".to_string(),
            updated_at_ms: started_at_ms,
          });
          work_queue.push_back((idx, email, custom_alias));
        }
      }

      if item_statuses.is_empty() {
        return Err("No valid email addresses found".to_string());
      }

      let has_work = !work_queue.is_empty();
      let mut initial_status = MuseAutoLoginStatus {
        running: has_work,
        cancelled: false,
        concurrency,
        total: item_statuses.len(),
        completed: 0,
        succeeded: 0,
        needs_manual: 0,
        failed: 0,
        skipped: 0,
        started_at_ms,
        finished_at_ms: if has_work { None } else { Some(started_at_ms) },
        items: item_statuses,
      };
      recount_auto_login_status(&mut initial_status);

      {
        let mut st = self
          .muse_auto_login_status
          .lock()
          .unwrap_or_else(|e| e.into_inner());
        *st = initial_status.clone();
      }
      self.muse_auto_login_cancel.store(false, Ordering::SeqCst);
      let _ = app.emit_to("manager", MUSE_AUTO_LOGIN_EVENT, &initial_status);

      // Push updated settings snapshot to frontend.
      let settings_snap = self.get_snapshot().await;
      self.emit_snapshot(app, &settings_snap);

      if !has_work {
        return Ok(initial_status);
      }

      let mgr = Arc::clone(self);
      let app_handle = app.clone();
      let queue = Arc::new(std::sync::Mutex::new(work_queue));
      let worker_count = (concurrency as usize).clamp(1, 5).min(initial_status.total);
      let proxy_url_arg = req.proxy_url.clone();
      let timezone_arg = req.timezone.clone();
      let proxy_via_relay_arg = req.proxy_via_relay;

      tauri::async_runtime::spawn(async move {
        let mut handles = Vec::with_capacity(worker_count);
        for _ in 0..worker_count {
          let mgr_w = Arc::clone(&mgr);
          let app_w = app_handle.clone();
          let queue_w = Arc::clone(&queue);
          let base_url_w = base_url.clone();
          let api_key_w = api_key.clone();
          let proxy_url_w = proxy_url_arg.clone();
          let timezone_w = timezone_arg.clone();
          let pool_id_w = clean_pool_id.clone();
          let pool_node_w = clean_pool_node_id.clone();

          handles.push(tauri::async_runtime::spawn(async move {
            loop {
              let next_job = {
                let mut q = queue_w.lock().unwrap_or_else(|e| e.into_inner());
                q.pop_front()
              };
              let Some((idx, email, alias)) = next_job else {
                break;
              };
              if mgr_w.muse_auto_login_cancel.load(Ordering::SeqCst) {
                mgr_w.update_auto_login_item(
                  &app_w,
                  idx,
                  MuseAutoLoginStage::Cancelled,
                  "Cancelled",
                  None,
                  None,
                );
                continue;
              }
              mgr_w
                .run_single_muse_auto_login(
                  &app_w,
                  idx,
                  &email,
                  &alias,
                  &base_url_w,
                  &api_key_w,
                  proxy_url_w.as_deref(),
                  timezone_w.as_deref(),
                  pool_id_w.as_deref(),
                  pool_node_w.as_deref(),
                  proxy_via_relay_arg,
                )
                .await;
            }
          }));
        }

        for h in handles {
          let _ = h.await;
        }

        let was_cancelled = mgr.muse_auto_login_cancel.load(Ordering::SeqCst);
        let finished_at = now_ms();
        let final_status = {
          let mut st = mgr
            .muse_auto_login_status
            .lock()
            .unwrap_or_else(|e| e.into_inner());
          st.running = false;
          st.cancelled = was_cancelled;
          st.finished_at_ms = Some(finished_at);
          recount_auto_login_status(&mut st);
          st.clone()
        };
        let _ = app_handle.emit_to("manager", MUSE_AUTO_LOGIN_EVENT, &final_status);

        if final_status.succeeded > 0 {
          mgr.schedule_auth_cloud_push(&app_handle);
        }

        let snap = {
          let mut locked = mgr.inner.lock().await;
          locked.notice = Some(format!(
            "Muse Auto Login finished: {} succeeded, {} manual, {} failed",
            final_status.succeeded, final_status.needs_manual, final_status.failed
          ));
          Self::snapshot_from_locked(&locked)
        };
        mgr.emit_snapshot(&app_handle, &snap);
      });

      Ok(initial_status)
    }
  }

  #[cfg(desktop)]
  #[allow(clippy::too_many_arguments)]
  async fn run_single_muse_auto_login(
    self: &Arc<Self>,
    app: &AppHandle,
    idx: usize,
    email: &str,
    alias: &str,
    base_url: &str,
    api_key: &str,
    proxy_url: Option<&str>,
    timezone: Option<&str>,
    proxy_pool_id: Option<&str>,
    proxy_pool_node_id: Option<&str>,
    proxy_via_relay: Option<bool>,
  ) {
    self.update_auto_login_item(
      app,
      idx,
      MuseAutoLoginStage::CreatingAccount,
      "Creating isolated Muse profile...",
      None,
      None,
    );

    let (_, key, resolved_alias, _) = match self
      .add_account_inner(
        app,
        "muse",
        alias,
        proxy_url,
        timezone,
        None,
        proxy_pool_id,
        proxy_pool_node_id,
        proxy_via_relay,
        false,
      )
      .await
    {
      Ok(res) => res,
      Err(err) => {
        self.update_auto_login_item(app, idx, MuseAutoLoginStage::Failed, err, None, None);
        return;
      }
    };

    self.update_auto_login_item(
      app,
      idx,
      MuseAutoLoginStage::OpeningLogin,
      "Checking Najam Mail mailbox...",
      Some(key.uuid.clone()),
      Some(resolved_alias.clone()),
    );

    let mut seen_ids = match crate::najam_mail::snapshot_mailbox_ids(base_url, api_key, email).await
    {
      Ok(ids) => ids,
      Err(err) => {
        self.update_auto_login_item(
          app,
          idx,
          MuseAutoLoginStage::Failed,
          format!("Najam Mail error: {err}"),
          Some(key.uuid.clone()),
          None,
        );
        return;
      }
    };

    if self.muse_auto_login_cancel.load(Ordering::SeqCst) {
      self.update_auto_login_item(
        app,
        idx,
        MuseAutoLoginStage::Cancelled,
        "Cancelled",
        Some(key.uuid.clone()),
        None,
      );
      return;
    }

    let parsed_uuid = match Uuid::parse_str(&key.uuid) {
      Ok(u) => u,
      Err(_) => {
        self.update_auto_login_item(
          app,
          idx,
          MuseAutoLoginStage::Failed,
          "Invalid account UUID",
          Some(key.uuid.clone()),
          None,
        );
        return;
      }
    };

    let (effective_proxy, effective_tz, profile_dir, allowed_hosts) = {
      let locked = self.inner.lock().await;
      let Some(acc) = locked
        .store
        .accounts
        .iter()
        .find(|a| a.provider_id == key.provider_id && a.uuid == key.uuid)
      else {
        self.update_auto_login_item(
          app,
          idx,
          MuseAutoLoginStage::Failed,
          "Created Muse account record not found",
          Some(key.uuid.clone()),
          None,
        );
        return;
      };
      let eff_proxy = match Self::resolve_account_effective_proxy(&locked.store, acc) {
        Ok(p) => p,
        Err(err) => {
          self.update_auto_login_item(
            app,
            idx,
            MuseAutoLoginStage::Failed,
            err,
            Some(key.uuid.clone()),
            None,
          );
          return;
        }
      };
      let hosts = resolve_provider(&ProviderId::muse())
        .map(|s| s.allowed_hosts)
        .unwrap_or_else(|| vec!["muse.ai".to_string(), "meta.com".to_string()]);
      (
        eff_proxy,
        acc.timezone.clone(),
        locked.app_data_dir.join("profiles").join(&key.uuid),
        hosts,
      )
    };

    self.update_auto_login_item(
      app,
      idx,
      MuseAutoLoginStage::OpeningLogin,
      "Opening Muse login page...",
      Some(key.uuid.clone()),
      None,
    );

    let Some(main_win) = app.get_window("main") else {
      self.update_auto_login_item(
        app,
        idx,
        MuseAutoLoginStage::Failed,
        "Main desktop window not found",
        Some(key.uuid.clone()),
        None,
      );
      return;
    };

    let instance_id = self.view_counter.fetch_add(1, Ordering::SeqCst);
    let label = format!("muse-autologin-{instance_id}");
    let hosts_nav = allowed_hosts.clone();
    #[cfg(not(windows))]
    let tz_init_js = effective_tz
      .as_deref()
      .map(platform::build_timezone_override_init_js);
    let login_capture_js = LOGIN_CAPTURE_INIT_JS.replace(
      "__MAM_AUTO_APPROVE_WATCHER__",
      WEBVIEW_AUTO_APPROVE_WATCHER_JS,
    );

    let build = || {
      let mut builder = tauri::webview::WebviewBuilder::new(
        label.clone(),
        tauri::WebviewUrl::External("about:blank".parse().expect("valid blank url")),
      )
      .focused(false)
      .initialization_script(&login_capture_js)
      .initialization_script(BACKGROUND_RAF_INIT_JS)
      .on_navigation({
        let allowed = hosts_nav.clone();
        move |nav_url| {
          if nav_url.as_str() == "about:blank" {
            return true;
          }
          if nav_url.scheme() != "https" {
            return false;
          }
          nav_url.host_str().is_some_and(|host| {
            let low = host.to_ascii_lowercase();
            allowed
              .iter()
              .any(|h| low == *h || low.ends_with(&format!(".{h}")))
          })
        }
      });

      #[cfg(not(windows))]
      if let Some(ref tz_script) = tz_init_js {
        builder = builder.initialization_script(tz_script);
      }

      #[cfg(target_os = "macos")]
      {
        builder = builder
          .data_store_identifier(*parsed_uuid.as_bytes())
          .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15");
      }

      #[cfg(not(target_os = "macos"))]
      {
        builder = builder.data_directory(profile_dir.clone());
      }

      builder
    };

    let (pos, size) = Self::initial_hidden_child_rect(&main_win);
    #[cfg(windows)]
    let wv_res =
      platform::create_windows_account_webview(&main_win, &profile_dir, pos, size, || {
        platform::with_windows_account_proxy(
          build(),
          effective_proxy.as_ref(),
          &app.config().identifier,
        )
      })
      .await;
    #[cfg(not(windows))]
    let wv_res = main_win
      .add_child(build(), pos, size)
      .map_err(|e| format!("Failed to create isolated WebView: {e}"));

    let temp_wv = match wv_res {
      Ok(wv) => wv,
      Err(err) => {
        self.update_auto_login_item(
          app,
          idx,
          MuseAutoLoginStage::Failed,
          err,
          Some(key.uuid.clone()),
          None,
        );
        return;
      }
    };
    let _ = temp_wv.hide();

    let outcome = self
      .drive_muse_auto_login_webview(
        app,
        &temp_wv,
        idx,
        &key,
        parsed_uuid,
        &profile_dir,
        effective_proxy.as_ref(),
        effective_tz.as_deref(),
        email,
        base_url,
        api_key,
        &mut seen_ids,
      )
      .await;

    let _ = temp_wv.close();

    match outcome {
      Ok(()) => {
        self.update_auto_login_item(
          app,
          idx,
          MuseAutoLoginStage::Verifying,
          "Verifying Muse session...",
          Some(key.uuid.clone()),
          None,
        );
        tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
        crate::protocol_muse::invalidate_account_caches(&key.uuid);

        let _ = self
          .apply_detected_metadata(
            app,
            key.clone(),
            0,
            Some(email.to_string()),
            None,
            None,
            None,
            None,
            None,
          )
          .await;
        self.refresh_account_cookie_expiry(app, key.clone(), true).await;

        let final_alias = {
          let locked = self.inner.lock().await;
          locked
            .store
            .accounts
            .iter()
            .find(|a| a.provider_id == key.provider_id && a.uuid == key.uuid)
            .map(|a| a.alias.clone())
            .unwrap_or_else(|| resolved_alias.clone())
        };
        let snap = self.get_snapshot().await;
        self.emit_snapshot(app, &snap);

        self.update_auto_login_item(
          app,
          idx,
          MuseAutoLoginStage::Succeeded,
          "Signed in",
          Some(key.uuid.clone()),
          Some(final_alias),
        );
      }
      Err((stage, msg)) => {
        self.update_auto_login_item(app, idx, stage, msg, Some(key.uuid.clone()), None);
      }
    }
  }

  #[cfg(desktop)]
  #[allow(clippy::too_many_arguments)]
  async fn drive_muse_auto_login_webview(
    self: &Arc<Self>,
    app: &AppHandle,
    webview: &tauri::Webview,
    idx: usize,
    key: &AccountKey,
    parsed_uuid: Uuid,
    profile_dir: &Path,
    proxy_url: Option<&Url>,
    timezone: Option<&str>,
    email: &str,
    base_url: &str,
    api_key: &str,
    seen_ids: &mut HashSet<String>,
  ) -> Result<(), (MuseAutoLoginStage, String)> {
    platform::verify_desktop_profile_binding(webview, parsed_uuid, profile_dir)
      .await
      .map_err(|e| (MuseAutoLoginStage::Failed, e))?;

    #[cfg(windows)]
    platform::configure_windows_timezone(webview, timezone)
      .await
      .map_err(|e| (MuseAutoLoginStage::Failed, e))?;
    #[cfg(not(windows))]
    let _ = timezone;

    #[cfg(target_os = "macos")]
    platform::configure_desktop_proxy(webview, proxy_url.cloned())
      .await
      .map_err(|e| (MuseAutoLoginStage::Failed, e))?;
    #[cfg(not(target_os = "macos"))]
    let _ = proxy_url;

    let entry_url = Url::parse("https://muse.ai/")
      .map_err(|_| (MuseAutoLoginStage::Failed, "Invalid Muse URL".to_string()))?;
    webview
      .navigate(entry_url)
      .map_err(|e| (MuseAutoLoginStage::Failed, format!("Failed to open Muse: {e}")))?;

    let deadline = tokio::time::Instant::now() + MUSE_AUTO_LOGIN_ACCOUNT_TIMEOUT;
    let mut email_submitted = false;
    let mut otp_submitted = false;
    let mut fetched_otp: Option<String> = None;
    let mut otp_retries = 0u8;

    loop {
      if self.muse_auto_login_cancel.load(Ordering::SeqCst) {
        return Err((MuseAutoLoginStage::Cancelled, "Cancelled".to_string()));
      }
      if tokio::time::Instant::now() >= deadline {
        return Err((
          MuseAutoLoginStage::Failed,
          "Timed out waiting for Muse login to complete".to_string(),
        ));
      }

      tokio::time::sleep(std::time::Duration::from_millis(750)).await;

      let step_js = build_muse_auto_login_step_js(
        email,
        fetched_otp.as_deref(),
        email_submitted,
        otp_submitted,
      );
      let Some(out) = Self::eval_muse_auto_login_step(webview, &step_js).await else {
        continue;
      };

      match out.action.as_str() {
        "authenticated" => {
          return Ok(());
        }
        "needs_manual" => {
          let reason = if out.reason.is_empty() {
            "Manual verification required. Open this account to continue.".to_string()
          } else {
            out.reason
          };
          return Err((MuseAutoLoginStage::NeedsManual, reason));
        }
        "error" => {
          let reason = if out.reason.is_empty() {
            "Muse login returned an error".to_string()
          } else {
            out.reason
          };
          return Err((MuseAutoLoginStage::Failed, reason));
        }
        "clicked_trigger" => {
          let msg = if out.label.is_empty() {
            "Navigating to email sign-in...".to_string()
          } else {
            format!("Clicked \"{}\"", out.label)
          };
          self.update_auto_login_item(
            app,
            idx,
            MuseAutoLoginStage::OpeningLogin,
            msg,
            Some(key.uuid.clone()),
            None,
          );
        }
        "submitted_email" => {
          email_submitted = true;
          self.update_auto_login_item(
            app,
            idx,
            MuseAutoLoginStage::EnteringEmail,
            "Email submitted, requesting OTP...",
            Some(key.uuid.clone()),
            None,
          );
        }
        "need_otp" => {
          self.update_auto_login_item(
            app,
            idx,
            MuseAutoLoginStage::WaitingOtp,
            "Waiting for OTP email from Najam Mail...",
            Some(key.uuid.clone()),
            None,
          );
          let remaining = deadline
            .saturating_duration_since(tokio::time::Instant::now())
            .min(MUSE_AUTO_LOGIN_OTP_TIMEOUT);
          let otp_match = crate::najam_mail::poll_for_muse_otp(
            base_url,
            api_key,
            email,
            seen_ids,
            &self.muse_auto_login_cancel,
            remaining,
          )
          .await
          .map_err(|err| {
            let st = if self.muse_auto_login_cancel.load(Ordering::SeqCst) {
              MuseAutoLoginStage::Cancelled
            } else {
              MuseAutoLoginStage::Failed
            };
            (st, err)
          })?;

          fetched_otp = Some(otp_match.code);
          otp_submitted = false;
          self.update_auto_login_item(
            app,
            idx,
            MuseAutoLoginStage::SubmittingOtp,
            "OTP received, submitting code...",
            Some(key.uuid.clone()),
            None,
          );
        }
        "submitted_otp" => {
          otp_submitted = true;
          self.update_auto_login_item(
            app,
            idx,
            MuseAutoLoginStage::SubmittingOtp,
            "OTP submitted, waiting for sign-in...",
            Some(key.uuid.clone()),
            None,
          );
        }
        "otp_error" => {
          if otp_retries == 0 {
            // Allow one retry in case a newer OTP email arrived right after the first.
            otp_retries += 1;
            fetched_otp = None;
            otp_submitted = false;
            self.update_auto_login_item(
              app,
              idx,
              MuseAutoLoginStage::WaitingOtp,
              "Code rejected, checking for a newer OTP email...",
              Some(key.uuid.clone()),
              None,
            );
          } else {
            let reason = if out.reason.is_empty() {
              "OTP verification failed".to_string()
            } else {
              out.reason
            };
            return Err((MuseAutoLoginStage::Failed, reason));
          }
        }
        "js_error" => {
          crate::observability::log_event(
            "WARN",
            "muse_autologin",
            &format!("step js error: {}", out.reason),
          );
        }
        _ => {
          let _ = out.error;
        }
      }
    }
  }

  #[cfg(desktop)]
  async fn eval_muse_auto_login_step(
    webview: &tauri::Webview,
    script: &str,
  ) -> Option<AutoLoginStepOutput> {
    let (tx, rx) = tokio::sync::oneshot::channel::<String>();
    let tx_cell = Arc::new(std::sync::Mutex::new(Some(tx)));
    let tx_inner = Arc::clone(&tx_cell);
    webview
      .eval_with_callback(script, move |raw| {
        if let Some(sender) = tx_inner.lock().unwrap().take() {
          let _ = sender.send(raw);
        }
      })
      .ok()?;

    let raw = tokio::time::timeout(std::time::Duration::from_millis(1800), rx)
      .await
      .ok()?
      .ok()?;

    let inner_json = serde_json::from_str::<String>(&raw).ok()?;
    let val = serde_json::from_str::<serde_json::Value>(&inner_json).ok()?;
    Some(AutoLoginStepOutput {
      action: val
        .get("action")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string(),
      reason: val
        .get("reason")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string(),
      label: val
        .get("label")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string(),
      error: val
        .get("error")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string(),
    })
  }
}

#[cfg(desktop)]
fn recount_auto_login_status(st: &mut MuseAutoLoginStatus) {
  let mut completed = 0usize;
  let mut succeeded = 0usize;
  let mut needs_manual = 0usize;
  let mut failed = 0usize;
  let mut skipped = 0usize;
  for item in &st.items {
    match item.stage {
      MuseAutoLoginStage::Succeeded => {
        completed += 1;
        succeeded += 1;
      }
      MuseAutoLoginStage::NeedsManual => {
        completed += 1;
        needs_manual += 1;
      }
      MuseAutoLoginStage::Failed => {
        completed += 1;
        failed += 1;
      }
      MuseAutoLoginStage::Skipped => {
        completed += 1;
        skipped += 1;
      }
      MuseAutoLoginStage::Cancelled => {
        completed += 1;
      }
      _ => {}
    }
  }
  st.completed = completed;
  st.succeeded = succeeded;
  st.needs_manual = needs_manual;
  st.failed = failed;
  st.skipped = skipped;
}
