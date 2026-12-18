//! Cross-platform system notifications wrapper built on NSH 0.9.0.
//!
//! Shields downstream apps from platform differences, permission prompting,
//! and headless/unsupported environments: every helper safely degrades to a
//! no-op when notifications are denied or unavailable.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use nsh_core::element::{
    close_notification, notification_permission, request_notification_permission, set_badge,
    show_notification, spawn,
};
use nsh_core::notifications::{Notification, NotificationPermission};

static LAST_PROGRESS_SENT: LazyLock<Mutex<HashMap<String, Instant>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static PERMISSION_PROMPTED: AtomicBool = AtomicBool::new(false);

/// Minimum interval between silent progress notification updates for the same ID.
const PROGRESS_MIN_INTERVAL: Duration = Duration::from_millis(1500);

/// Requests notification permission if needed (at most once per session) and displays a notification.
///
/// All functions in this module must be called from the NSH reactive/UI thread.
pub fn notify(
    id: impl Into<String>,
    title: impl Into<String>,
    body: impl Into<String>,
    silent: bool,
) {
    let id = id.into();
    let title = title.into();
    let body = body.into();
    spawn(async move {
        let perm = match notification_permission().await {
            NotificationPermission::Default => {
                if !PERMISSION_PROMPTED.swap(true, Ordering::AcqRel) {
                    request_notification_permission().await
                } else {
                    NotificationPermission::Default
                }
            }
            other => other,
        };
        if perm != NotificationPermission::Granted {
            return;
        }
        let n = Notification::new(id, title, body).silent(silent);
        let _ = show_notification(n).await;
    });
}

fn should_send_progress(id: &str, now: Instant, force: bool) -> bool {
    let Ok(mut guard) = LAST_PROGRESS_SENT.lock() else {
        return true;
    };
    if !force
        && let Some(prev) = guard.get(id)
        && now.duration_since(*prev) < PROGRESS_MIN_INTERVAL
    {
        return false;
    }
    if guard.len() > 64 {
        guard.retain(|_, ts| now.duration_since(*ts) < PROGRESS_MIN_INTERVAL * 4);
    }
    guard.insert(id.to_string(), now);
    true
}

/// Sends a throttled, silent progress notification reusing the same `id` so the
/// OS updates the existing banner/shade entry instead of spamming alerts.
pub fn notify_progress(
    id: impl Into<String>,
    title: impl Into<String>,
    body: impl Into<String>,
    force: bool,
) {
    let id = id.into();
    if !should_send_progress(&id, Instant::now(), force) {
        return;
    }
    notify(id, title, body, true);
}

/// Dismisses an active notification by `id` and clears its throttle timestamp.
pub fn dismiss_notification(id: impl Into<String>) {
    let id = id.into();
    if let Ok(mut guard) = LAST_PROGRESS_SENT.lock() {
        guard.remove(&id);
    }
    close_notification(id);
}

/// Updates the platform app icon badge count (`0` clears it; no-op where unsupported).
pub fn set_app_badge(count: u32) {
    set_badge(count);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_throttling_and_force_bypass() {
        let id = "test-progress-throttle";
        let t0 = Instant::now();
        assert!(should_send_progress(id, t0, false));
        assert!(!should_send_progress(
            id,
            t0 + Duration::from_millis(500),
            false
        ));
        assert!(should_send_progress(
            id,
            t0 + Duration::from_millis(500),
            true
        ));
        assert!(should_send_progress(
            id,
            t0 + Duration::from_millis(500) + PROGRESS_MIN_INTERVAL + Duration::from_millis(10),
            false
        ));
        if let Ok(mut guard) = LAST_PROGRESS_SENT.lock() {
            guard.remove(id);
        }
    }
}
