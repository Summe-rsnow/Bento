//! Application metadata, GitHub Releases SemVer update checker, and shared About dialog.

mod dialog;
mod semver;
#[cfg(test)]
mod tests;

use std::fmt;

use nsh_core::prelude::*;

#[cfg(any(feature = "updater", test))]
use crate::i18n::{self, BentoLocale, bento_locale_untracked};

pub use dialog::{about_dialog, about_dialog_with_tagline, about_panel_with_tagline};
pub use semver::{
    evaluate_release_response, is_newer_version, normalize_version, parse_github_release,
};

#[cfg(feature = "updater")]
use semver::MAX_RELEASE_BODY_BYTES;
#[cfg(any(feature = "updater", test))]
use semver::evaluate_release_response_localized;

/// Static identity metadata for an application built on Bento.
#[derive(Clone, Copy)]
pub struct AppMeta {
    pub name: &'static str,
    pub version: &'static str,
    pub tagline: &'static str,
    /// GitHub repository slug in `"owner/repo"` format (e.g. `"Summe-rsnow/Wonton"`).
    pub github_repo: &'static str,
    pub license: &'static str,
    /// Constructor for the application's vector brand mark at a given square size in points.
    pub brand_mark: fn(f32) -> AnyElement,
}

impl fmt::Debug for AppMeta {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AppMeta")
            .field("name", &self.name)
            .field("version", &self.version)
            .field("tagline", &self.tagline)
            .field("github_repo", &self.github_repo)
            .field("license", &self.license)
            .finish()
    }
}

impl AppMeta {
    /// Returns `https://github.com/{github_repo}`.
    pub fn github_repo_url(&self) -> String {
        format!("https://github.com/{}", self.github_repo)
    }

    /// Returns `https://github.com/{github_repo}/releases`.
    pub fn github_releases_url(&self) -> String {
        format!("https://github.com/{}/releases", self.github_repo)
    }

    /// Returns `https://api.github.com/repos/{github_repo}/releases/latest`.
    pub fn github_latest_release_api(&self) -> String {
        format!(
            "https://api.github.com/repos/{}/releases/latest",
            self.github_repo
        )
    }
}

/// Parsed metadata of a published GitHub release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub version: String,
    pub html_url: String,
    pub published_date: Option<String>,
    pub notes: Option<String>,
}

/// Result of comparing the current app version against GitHub Releases.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateCheckResult {
    UpToDate { latest: String },
    Available(ReleaseInfo),
    NoRelease,
}

/// Reactive UI state of checking GitHub Releases for a newer version.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum UpdateStatus {
    #[default]
    Idle,
    Checking,
    UpToDate {
        latest: String,
    },
    Available(ReleaseInfo),
    NoRelease,
    Error(String),
}

nsh_core::static_reactive!(UpdateStatus: UpdateStatus);

impl From<Result<UpdateCheckResult, String>> for UpdateStatus {
    fn from(result: Result<UpdateCheckResult, String>) -> Self {
        match result {
            Ok(UpdateCheckResult::UpToDate { latest }) => Self::UpToDate { latest },
            Ok(UpdateCheckResult::Available(info)) => Self::Available(info),
            Ok(UpdateCheckResult::NoRelease) => Self::NoRelease,
            Err(err) => Self::Error(err),
        }
    }
}

/// Checks GitHub Releases for a newer version of `meta`, optionally via `proxy_url`
/// (e.g. `Some("http://127.0.0.1:7890".to_owned())`), without blocking the UI thread.
#[cfg(feature = "updater")]
pub async fn check_latest_release(
    meta: AppMeta,
    proxy_url: Option<String>,
) -> Result<UpdateCheckResult, String> {
    let api_url = meta.github_latest_release_api();
    let releases_url = meta.github_releases_url();
    let user_agent = format!("{}/{}", meta.name, meta.version);
    let locale = bento_locale_untracked();
    let (status, body) =
        blocking(move || fetch_release_blocking(&api_url, &user_agent, proxy_url, locale))
            .await
            .map_err(|e| e.to_string())??;
    evaluate_release_response_localized(meta.version, status, &body, &releases_url, locale)
}

/// Deduplicates the [`UpdateStatus::Checking`] guard + async [`check_latest_release`]
/// lifecycle across apps using custom status getters and setters.
///
/// Returns `true` if a check was started, or `false` if one is already in flight.
#[cfg(feature = "updater")]
pub fn run_update_check(
    meta: AppMeta,
    proxy_url: Option<String>,
    is_checking: impl FnOnce() -> bool,
    set_status: impl Fn(UpdateStatus) + 'static,
) -> bool {
    if is_checking() {
        return false;
    }
    set_status(UpdateStatus::Checking);
    spawn(async move {
        let result = check_latest_release(meta, proxy_url).await;
        set_status(UpdateStatus::from(result));
    });
    true
}

/// Convenience wrapper around [`run_update_check`] for apps storing [`UpdateStatus`]
/// directly in a `Signal<UpdateStatus>`.
///
/// Returns `true` if a check was started, or `false` if one is already in flight.
#[cfg(feature = "updater")]
pub fn trigger_update_check(
    status: Signal<UpdateStatus>,
    meta: AppMeta,
    proxy_url: Option<String>,
) -> bool {
    run_update_check(
        meta,
        proxy_url,
        move || matches!(status.get_untracked(), UpdateStatus::Checking),
        move |next| status.set(next),
    )
}

#[cfg(feature = "updater")]
fn fetch_release_blocking(
    url: &str,
    user_agent: &str,
    proxy_url: Option<String>,
    locale: BentoLocale,
) -> Result<(u16, String), String> {
    let proxy = match proxy_url
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(raw) => {
            let normalized = if raw.contains("://") {
                raw.to_owned()
            } else {
                format!("http://{raw}")
            };
            Some(ureq::Proxy::new(&normalized).map_err(|e| i18n::err_invalid_proxy(locale, &e))?)
        }
        None => None,
    };
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(15)))
        .http_status_as_error(false)
        .max_idle_connections(0)
        .max_idle_connections_per_host(0)
        .proxy(proxy)
        .build()
        .into();

    let response = agent
        .get(url)
        .header("Accept", "application/vnd.github+json")
        .header("User-Agent", user_agent)
        .call();

    match response {
        Ok(mut res) => {
            let status = res.status().as_u16();
            res.body_mut()
                .with_config()
                .limit(MAX_RELEASE_BODY_BYTES)
                .read_to_string()
                .map(|text| (status, text))
                .map_err(|e| i18n::err_read_response(locale, &e))
        }
        Err(error) => Err(i18n::err_check_request(locale, &error)),
    }
}
