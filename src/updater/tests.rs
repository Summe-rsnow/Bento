//! Unit tests for `bento::updater` SemVer comparison, payload parsing, and URL guards.

use nsh_core::prelude::*;

use super::semver::is_valid_github_release_url;
use super::*;

fn dummy_mark(_size: f32) -> AnyElement {
    view().into_element()
}

#[test]
fn builds_github_urls_from_app_meta() {
    let meta = AppMeta {
        name: "Sundae",
        version: "1.0.0",
        tagline: "Scoop desktop package manager",
        github_repo: "Summe-rsnow/Sundae",
        license: "Apache-2.0",
        brand_mark: dummy_mark,
    };
    assert_eq!(
        meta.github_repo_url(),
        "https://github.com/Summe-rsnow/Sundae"
    );
    assert_eq!(
        meta.github_releases_url(),
        "https://github.com/Summe-rsnow/Sundae/releases"
    );
    assert_eq!(
        meta.github_latest_release_api(),
        "https://api.github.com/repos/Summe-rsnow/Sundae/releases/latest"
    );
}

#[test]
fn compares_semver_versions_accurately() {
    assert!(!is_newer_version("1.1.0", "1.1.0"));
    assert!(!is_newer_version("1.1.0", "v1.1.0"));
    assert!(!is_newer_version("1.1.0", "v1.0.9"));
    assert!(is_newer_version("1.1.0", "v1.1.1"));
    assert!(is_newer_version("1.1.0", "1.2.0"));
    assert!(is_newer_version("1.1.0", "2.0.0"));
    assert!(is_newer_version("1.1.0", "v1.2.0-rc.1"));
    assert!(is_newer_version("1.2.0-rc.1", "1.2.0"));
    assert!(!is_newer_version("1.2.0", "1.2.0-rc.1"));
    assert!(!is_newer_version("1.1.0", "invalid"));
}

#[test]
fn parses_github_release_payload_and_evaluates_update() {
    let fallback = "https://github.com/Summe-rsnow/Wonton/releases";
    let json = r###"{
        "tag_name": "v1.2.0",
        "html_url": "https://github.com/Summe-rsnow/Wonton/releases/tag/v1.2.0",
        "published_at": "2026-12-01T10:00:00Z",
        "body": "## 更新内容\n- 新增功能 A\n- 优化性能 B"
    }"###;
    let info = parse_github_release(json, fallback).expect("release info");
    assert_eq!(info.tag_name, "v1.2.0");
    assert_eq!(info.version, "1.2.0");
    assert_eq!(
        info.html_url,
        "https://github.com/Summe-rsnow/Wonton/releases/tag/v1.2.0"
    );
    assert_eq!(info.published_date.as_deref(), Some("2026-12-01"));
    assert_eq!(
        info.notes.as_deref(),
        Some("更新内容 · 新增功能 A · 优化性能 B")
    );

    assert!(matches!(
        evaluate_release_response("1.1.0", 200, json, fallback).unwrap(),
        UpdateCheckResult::Available(ref r) if r.version == "1.2.0"
    ));
    assert_eq!(
        evaluate_release_response("1.2.0", 200, json, fallback).unwrap(),
        UpdateCheckResult::UpToDate {
            latest: "1.2.0".to_owned()
        }
    );
    assert_eq!(
        evaluate_release_response("1.1.0", 404, "{}", fallback).unwrap(),
        UpdateCheckResult::NoRelease
    );
    assert!(evaluate_release_response("1.1.0", 500, "{}", fallback).is_err());

    // Plaintext http:// html_url must be rejected in favor of the HTTPS fallback.
    let http_downgrade = r###"{
        "tag_name": "v1.3.0",
        "html_url": "http://evil.example.com/release"
    }"###;
    let downgraded = parse_github_release(http_downgrade, fallback).expect("fallback release");
    assert_eq!(downgraded.html_url, fallback);

    // Non-github.com hosts, wrong repos, userinfo spoofing, and path lookalikes must fall back.
    for bad_url in [
        "https://evil.example.com/Summe-rsnow/Wonton/releases/tag/v1.3.0",
        "https://github.com/other/Wonton/releases/tag/v1.3.0",
        "https://github.com/Summe-rsnow/Wonton/releases-evil/tag/v1.3.0",
        "https://github.com@evil.example.com/Summe-rsnow/Wonton/releases/tag/v1.3.0",
        "https://github.com/Summe-rsnow/Wonton/issues/1",
    ] {
        let payload = format!(r#"{{"tag_name":"v1.3.0","html_url":"{bad_url}"}}"#);
        let parsed = parse_github_release(&payload, fallback).expect("fallback release");
        assert_eq!(parsed.html_url, fallback, "should reject {bad_url}");
    }

    // Case-insensitive host/repo match under /releases is accepted.
    let valid_case = r#"{"tag_name":"v1.3.0","html_url":"https://GITHUB.COM/summe-rsnow/wonton/releases/tag/v1.3.0"}"#;
    let parsed_case = parse_github_release(valid_case, fallback).expect("case-insensitive");
    assert_eq!(
        parsed_case.html_url,
        "https://GITHUB.COM/summe-rsnow/wonton/releases/tag/v1.3.0"
    );
}

#[test]
fn rejects_path_traversal_and_control_chars_in_release_url() {
    let fallback = "https://github.com/Summe-rsnow/Wonton/releases";

    for bad_url in [
        "https://github.com/Summe-rsnow/Wonton/releases/../../../evil/repo/releases/tag/v1.0",
        "https://github.com/Summe-rsnow/Wonton/releases/./tag/v1.0",
        "https://github.com/Summe-rsnow/Wonton/releases/tag/v1.0/.",
        "https://github.com/Summe-rsnow/Wonton/releases/%2e%2e/issues/1",
        "https://github.com/Summe-rsnow/Wonton/releases/%2E./issues/1",
        "https://github.com/Summe-rsnow/Wonton/releases/..%2fissues",
        "https://github.com/Summe-rsnow/Wonton/releases\\..\\..\\evil",
        "https://github.com/Summe-rsnow/Wonton/releases/%5c..%5cevil",
        "https://github.com/Summe-rsnow/Wonton/releases/tag/v1.0 extra",
        "https://github.com/Summe-rsnow/Wonton/releases/tag/v1.0\r\nHost: evil.com",
        "https://github.com/Summe-rsnow/Wonton/releases/tag/v1.0\x00",
    ] {
        assert!(
            !is_valid_github_release_url(bad_url, fallback),
            "should reject {bad_url:?}"
        );
        let payload = serde_json::json!({
            "tag_name": "v1.3.0",
            "html_url": bad_url,
        })
        .to_string();
        let parsed = parse_github_release(&payload, fallback).expect("fallback release");
        assert_eq!(
            parsed.html_url, fallback,
            "parse_github_release should fall back for {bad_url:?}"
        );
    }

    assert!(is_valid_github_release_url(
        "https://github.com/Summe-rsnow/Wonton/releases/tag/v1.3.0",
        fallback
    ));
}
