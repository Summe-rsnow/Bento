//! SemVer comparison, GitHub Releases JSON parsing, and release URL validation.

use serde_json::Value;

use crate::i18n::{self, BentoLocale, CopyKey, bento_locale_untracked};

use super::{ReleaseInfo, UpdateCheckResult};

/// Maximum allowed HTTP response body size from GitHub Releases API (`1 MiB`).
#[cfg(feature = "updater")]
pub(super) const MAX_RELEASE_BODY_BYTES: u64 = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
struct SemVer {
    major: u64,
    minor: u64,
    patch: u64,
    pre: Vec<PrePart>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum PrePart {
    Num(u64),
    Text(String),
}

impl Ord for PrePart {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (self, other) {
            (Self::Num(a), Self::Num(b)) => a.cmp(b),
            (Self::Num(_), Self::Text(_)) => std::cmp::Ordering::Less,
            (Self::Text(_), Self::Num(_)) => std::cmp::Ordering::Greater,
            (Self::Text(a), Self::Text(b)) => a.cmp(b),
        }
    }
}

impl PartialOrd for PrePart {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for SemVer {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (self.major, self.minor, self.patch)
            .cmp(&(other.major, other.minor, other.patch))
            .then_with(|| match (self.pre.is_empty(), other.pre.is_empty()) {
                (true, true) => std::cmp::Ordering::Equal,
                // Normal versions have higher precedence than pre-releases.
                (true, false) => std::cmp::Ordering::Greater,
                (false, true) => std::cmp::Ordering::Less,
                (false, false) => self.pre.cmp(&other.pre),
            })
    }
}

impl PartialOrd for SemVer {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn parse_semver(raw: &str) -> Option<SemVer> {
    let trimmed = raw.trim();
    let no_prefix = trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed);
    let core_and_pre = no_prefix.split('+').next().unwrap_or(no_prefix);
    let (core, pre_raw) = match core_and_pre.split_once('-') {
        Some((c, p)) => (c, Some(p)),
        None => (core_and_pre, None),
    };
    let mut nums = core.split('.');
    let major = nums.next()?.parse::<u64>().ok()?;
    let minor = nums.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = nums.next().unwrap_or("0").parse::<u64>().ok()?;
    if nums.next().is_some() {
        return None;
    }
    let pre = pre_raw
        .filter(|s| !s.is_empty())
        .map(|s| {
            s.split('.')
                .map(|part| match part.parse::<u64>() {
                    Ok(n) => PrePart::Num(n),
                    Err(_) => PrePart::Text(part.to_owned()),
                })
                .collect()
        })
        .unwrap_or_default();
    Some(SemVer {
        major,
        minor,
        patch,
        pre,
    })
}

/// Normalizes a tag like `"v1.1.0"` into `"1.1.0"`.
pub fn normalize_version(raw: &str) -> String {
    let trimmed = raw.trim();
    trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed)
        .to_owned()
}

/// Returns `true` when `candidate` is strictly newer than `current`.
pub fn is_newer_version(current: &str, candidate: &str) -> bool {
    match (parse_semver(current), parse_semver(candidate)) {
        (Some(cur), Some(cand)) => cand > cur,
        _ => false,
    }
}

/// Parses GitHub's `/releases/latest` JSON payload into [`ReleaseInfo`].
pub fn parse_github_release(
    body: &str,
    fallback_releases_url: &str,
) -> Result<ReleaseInfo, String> {
    parse_github_release_localized(body, fallback_releases_url, bento_locale_untracked())
}

/// Returns `true` when `candidate` is an HTTPS `github.com` URL under the repository's
/// `/releases` path derived from `fallback_releases_url`.
pub(super) fn is_valid_github_release_url(candidate: &str, fallback_releases_url: &str) -> bool {
    if candidate
        .chars()
        .any(|c| c.is_control() || c.is_whitespace() || c == '\\')
    {
        return false;
    }
    let Some(rest) = candidate.strip_prefix("https://") else {
        return false;
    };
    let Some(slash_idx) = rest.find('/') else {
        return false;
    };
    let host = &rest[..slash_idx];
    if !host.eq_ignore_ascii_case("github.com") {
        return false;
    }
    let path = rest[slash_idx..]
        .split(['?', '#'])
        .next()
        .unwrap_or(&rest[slash_idx..])
        .to_ascii_lowercase();
    if path.contains("%2f") || path.contains("%5c") {
        return false;
    }
    if path.split('/').any(|seg| {
        if seg == "." || seg == ".." {
            return true;
        }
        if seg.contains("%2e") {
            let decoded = seg.replace("%2e", ".");
            return decoded == "." || decoded == "..";
        }
        false
    }) {
        return false;
    }

    let Some(fb_rest) = fallback_releases_url.strip_prefix("https://") else {
        return false;
    };
    let Some(fb_slash) = fb_rest.find('/') else {
        return false;
    };
    if !fb_rest[..fb_slash].eq_ignore_ascii_case("github.com") {
        return false;
    }
    let fb_path = fb_rest[fb_slash..]
        .split(['?', '#'])
        .next()
        .unwrap_or(&fb_rest[fb_slash..])
        .trim_end_matches('/')
        .to_ascii_lowercase();
    if !fb_path.ends_with("/releases") {
        return false;
    }
    path == fb_path
        || path
            .strip_prefix(&fb_path)
            .is_some_and(|tail| tail.starts_with('/'))
}

fn parse_github_release_localized(
    body: &str,
    fallback_releases_url: &str,
    locale: BentoLocale,
) -> Result<ReleaseInfo, String> {
    let root: Value =
        serde_json::from_str(body).map_err(|e| i18n::err_parse_release(locale, &e))?;
    let tag_name = root
        .get("tag_name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| i18n::tr(locale, CopyKey::ErrMissingTagName).to_owned())?
        .to_owned();
    let version = normalize_version(&tag_name);
    let html_url = root
        .get("html_url")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| is_valid_github_release_url(s, fallback_releases_url))
        .unwrap_or(fallback_releases_url)
        .to_owned();
    let published_date = root
        .get("published_at")
        .and_then(Value::as_str)
        .and_then(|s| s.split('T').next())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let notes = root
        .get("body")
        .and_then(Value::as_str)
        .map(summarize_release_notes)
        .filter(|s| !s.is_empty());

    Ok(ReleaseInfo {
        tag_name,
        version,
        html_url,
        published_date,
        notes,
    })
}

fn summarize_release_notes(raw: &str) -> String {
    let lines: Vec<String> = raw
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .take(3)
        .map(|line| {
            line.trim_start_matches('#')
                .trim_start_matches('-')
                .trim_start_matches('*')
                .trim()
                .to_owned()
        })
        .filter(|line| !line.is_empty())
        .collect();
    lines.join(" · ")
}

/// Evaluates an HTTP response from GitHub's latest release endpoint against `current_version`.
pub fn evaluate_release_response(
    current_version: &str,
    status: u16,
    body: &str,
    fallback_releases_url: &str,
) -> Result<UpdateCheckResult, String> {
    evaluate_release_response_localized(
        current_version,
        status,
        body,
        fallback_releases_url,
        bento_locale_untracked(),
    )
}

pub(super) fn evaluate_release_response_localized(
    current_version: &str,
    status: u16,
    body: &str,
    fallback_releases_url: &str,
    locale: BentoLocale,
) -> Result<UpdateCheckResult, String> {
    if status == 404 {
        return Ok(UpdateCheckResult::NoRelease);
    }
    if !(200..300).contains(&status) {
        return Err(i18n::err_github_http(locale, status));
    }
    let release = parse_github_release_localized(body, fallback_releases_url, locale)?;
    if is_newer_version(current_version, &release.version) {
        Ok(UpdateCheckResult::Available(release))
    } else {
        Ok(UpdateCheckResult::UpToDate {
            latest: release.version,
        })
    }
}
