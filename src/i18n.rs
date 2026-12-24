//! Bilingual (`zh-CN` / `en-US`) UI copy loaded from `assets/locales/*.json`
//! and surface-global reactive locale for Bento.

use std::collections::{BTreeSet, HashMap};
use std::sync::OnceLock;

use nsh_core::prelude::*;
use serde::{Deserialize, Serialize};

use crate::shell::{CloseBehavior, ThemeMode};

/// Compile-time embedded bilingual (`zh-CN` / `en-US`) JSON locale catalog.
///
/// Designed for `static` declarations with zero boilerplate:
/// ```ignore
/// static LOCALES: bento::LocaleCatalog = bento::LocaleCatalog::new(
///     include_str!("../assets/locales/zh-CN.json"),
///     include_str!("../assets/locales/en-US.json"),
/// );
/// ```
pub struct LocaleCatalog {
    zh_cn_json: &'static str,
    en_us_json: &'static str,
    zh_cn: OnceLock<HashMap<String, String>>,
    en_us: OnceLock<HashMap<String, String>>,
}

impl LocaleCatalog {
    /// Creates a lazily-parsed catalog from embedded `zh-CN` and `en-US` JSON strings.
    pub const fn new(zh_cn_json: &'static str, en_us_json: &'static str) -> Self {
        Self {
            zh_cn_json,
            en_us_json,
            zh_cn: OnceLock::new(),
            en_us: OnceLock::new(),
        }
    }

    fn table(&self, locale: BentoLocale) -> &HashMap<String, String> {
        match locale {
            BentoLocale::ZhCn => self.zh_cn.get_or_init(|| {
                serde_json::from_str(self.zh_cn_json).expect("invalid zh-CN locale JSON")
            }),
            BentoLocale::EnUs => self.en_us.get_or_init(|| {
                serde_json::from_str(self.en_us_json).expect("invalid en-US locale JSON")
            }),
        }
    }

    /// Looks up a static translation key for an explicit [`BentoLocale`], falling back to `key`.
    pub fn t(&'static self, locale: BentoLocale, key: &'static str) -> &'static str {
        self.table(locale)
            .get(key)
            .map(String::as_str)
            .unwrap_or(key)
    }

    /// Formats a localized `{placeholder}` template string for an explicit [`BentoLocale`].
    pub fn tf(&self, locale: BentoLocale, key: &'static str, args: &[(&str, &str)]) -> String {
        let mut out = self
            .table(locale)
            .get(key)
            .map(String::as_str)
            .unwrap_or(key)
            .to_owned();
        for (name, val) in args {
            let token = format!("{{{name}}}");
            out = out.replace(&token, val);
        }
        out
    }

    /// Reactively translates `key` using the active [`bento_locale()`].
    pub fn tr(&'static self, key: &'static str) -> SharedString {
        SharedString::from(self.t(bento_locale(), key))
    }

    /// Reactively formats a `{placeholder}` template using the active [`bento_locale()`].
    pub fn trf(&self, key: &'static str, args: &[(&str, &str)]) -> String {
        self.tf(bento_locale(), key, args)
    }

    /// Asserts that `zh-CN` and `en-US` JSON files parse cleanly and share identical non-empty keys.
    /// Call from a `#[test]` in every crate owning a [`LocaleCatalog`].
    pub fn assert_valid(&self, catalog_name: &str) {
        let zh = self.table(BentoLocale::ZhCn);
        let en = self.table(BentoLocale::EnUs);
        let zh_keys: BTreeSet<&str> = zh.keys().map(String::as_str).collect();
        let en_keys: BTreeSet<&str> = en.keys().map(String::as_str).collect();
        assert_eq!(
            zh_keys, en_keys,
            "{catalog_name}: zh-CN.json and en-US.json keys must match"
        );
        assert!(
            !zh_keys.is_empty(),
            "{catalog_name}: locale catalog must not be empty"
        );
        for (k, v) in zh {
            assert!(
                !v.trim().is_empty(),
                "{catalog_name}: empty zh-CN translation for {k}"
            );
        }
        for (k, v) in en {
            assert!(
                !v.trim().is_empty(),
                "{catalog_name}: empty en-US translation for {k}"
            );
        }
    }
}

/// Declares a static [`LocaleCatalog`] from `zh-CN.json` and `en-US.json` paths
/// relative to the calling file (`include_str!`).
#[macro_export]
macro_rules! define_locale_bundle {
    ($name:ident, $zh_path:expr, $en_path:expr $(,)?) => {
        static $name: $crate::LocaleCatalog =
            $crate::LocaleCatalog::new(include_str!($zh_path), include_str!($en_path));
    };
}

static BENTO_LOCALES: LocaleCatalog = LocaleCatalog::new(
    include_str!("../assets/locales/zh-CN.json"),
    include_str!("../assets/locales/en-US.json"),
);

/// Supported UI locales for Bento shared components and desktop shell helpers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum BentoLocale {
    #[default]
    ZhCn,
    EnUs,
}

impl BentoLocale {
    /// Parses a BCP-47 language tag (e.g. `"zh-CN"`, `"en-US"`, `"en"`),
    /// defaulting to [`Self::ZhCn`].
    pub fn from_code(code: &str) -> Self {
        let lower = code.trim().to_ascii_lowercase();
        if lower.starts_with("en") {
            Self::EnUs
        } else {
            Self::ZhCn
        }
    }

    /// Canonical BCP-47 code (`"zh-CN"` or `"en-US"`).
    pub const fn as_code(self) -> &'static str {
        match self {
            Self::ZhCn => "zh-CN",
            Self::EnUs => "en-US",
        }
    }
}

nsh_core::static_reactive!(BentoLocale: BentoLocale);

#[derive(Default, Clone, Copy)]
struct BentoLocaleState(BentoLocale);

/// Reactively reads the active surface-global [`BentoLocale`] (subscribing inside
/// closures/effects). Falls back to [`BentoLocale::ZhCn`] outside an NSH runtime.
pub fn bento_locale() -> BentoLocale {
    try_global::<BentoLocaleState>()
        .map(|s| s.get().0)
        .unwrap_or_default()
}

/// Reads the active surface-global [`BentoLocale`] without creating a reactive
/// subscription (safe inside event handlers, worker threads, and unit tests).
pub fn bento_locale_untracked() -> BentoLocale {
    try_global::<BentoLocaleState>()
        .map(|s| s.get_untracked().0)
        .unwrap_or_default()
}

/// Updates the surface-global [`BentoLocale`], triggering live reactive updates
/// across all Bento shell controls and shared dialogs.
pub fn set_bento_locale(locale: BentoLocale) {
    if let Some(sig) = try_global::<BentoLocaleState>() {
        sig.set(BentoLocaleState(locale));
        if let Some(nsh_locale) = nsh_core::platform::Locale::parse(locale.as_code()) {
            nsh_core::i18n::set_locale(Some(nsh_locale));
        }
    }
}

fn lookup(locale: BentoLocale, key: &'static str) -> &'static str {
    BENTO_LOCALES.t(locale, key)
}

fn format_template(locale: BentoLocale, key: &'static str, args: &[(&str, &str)]) -> String {
    BENTO_LOCALES.tf(locale, key, args)
}

#[cfg_attr(
    not(all(feature = "desktop", feature = "tray", feature = "autostart")),
    allow(dead_code)
)]
#[derive(Debug, Clone, Copy)]
pub(crate) enum CopyKey {
    // Shell & title bar
    About,
    CloseBehaviorSubmenu,
    AutostartLabel,
    CloseDialogPrompt,
    CloseDialogTrayTitle,
    CloseDialogTrayDesc,
    CloseDialogExitTitle,
    CloseDialogRememberShort,
    CloseDialogRememberFull,
    Cancel,
    Confirm,

    // AutoStart toasts
    AutoStartEnabled,
    AutoStartDisabled,
    AutoStartUninitialized,

    // UI controls
    ClearSearch,
    DismissNotice,
    Loading,
    Retry,

    // Global hotkey
    HotkeyDisabled,
    HotkeyRegistering,
    HotkeyInvalid,
    HotkeyEnableLabel,
    HotkeyPresetsLabel,
    HotkeyPlaceholder,
    HotkeyInputA11y,
    HotkeyApplyBtn,
    HotkeyActivePrefix,
    HotkeyRegisteringHint,
    HotkeyHelpHint,

    // About & updater
    AboutCurrentVersion,
    AboutLicense,
    AboutRepo,
    AboutUpdates,
    AboutCheckingBtn,
    AboutCheckBtn,
    AboutIdle,
    AboutChecking,
    AboutNoRelease,
    AboutDownloadBtn,
    AboutReleasesLink,
    AboutCloseBtn,
    ErrMissingTagName,

    // Settings controls
    AccentSystem,
    AccentDefault,
    AccentCustomPlaceholder,
    AccentApply,
    AccentInvalidHex,
    CloseBehaviorAskDesc,
    CloseBehaviorTrayDesc,
    CloseBehaviorExitDesc,
    KeymapTitle,
    KeymapPressKeys,
    KeymapUnbound,
    KeymapUnbind,
    KeymapResetOne,
    KeymapResetAll,
    KeymapReplace,
    MotionPrefSystem,
    MotionPrefFull,
    MotionPrefReduced,
}

impl CopyKey {
    const fn as_key(self) -> &'static str {
        match self {
            Self::About => "About",
            Self::CloseBehaviorSubmenu => "CloseBehaviorSubmenu",
            Self::AutostartLabel => "AutostartLabel",
            Self::CloseDialogPrompt => "CloseDialogPrompt",
            Self::CloseDialogTrayTitle => "CloseDialogTrayTitle",
            Self::CloseDialogTrayDesc => "CloseDialogTrayDesc",
            Self::CloseDialogExitTitle => "CloseDialogExitTitle",
            Self::CloseDialogRememberShort => "CloseDialogRememberShort",
            Self::CloseDialogRememberFull => "CloseDialogRememberFull",
            Self::Cancel => "Cancel",
            Self::Confirm => "Confirm",
            Self::AutoStartEnabled => "AutoStartEnabled",
            Self::AutoStartDisabled => "AutoStartDisabled",
            Self::AutoStartUninitialized => "AutoStartUninitialized",
            Self::ClearSearch => "ClearSearch",
            Self::DismissNotice => "DismissNotice",
            Self::Loading => "Loading",
            Self::Retry => "Retry",
            Self::HotkeyDisabled => "HotkeyDisabled",
            Self::HotkeyRegistering => "HotkeyRegistering",
            Self::HotkeyInvalid => "HotkeyInvalid",
            Self::HotkeyEnableLabel => "HotkeyEnableLabel",
            Self::HotkeyPresetsLabel => "HotkeyPresetsLabel",
            Self::HotkeyPlaceholder => "HotkeyPlaceholder",
            Self::HotkeyInputA11y => "HotkeyInputA11y",
            Self::HotkeyApplyBtn => "HotkeyApplyBtn",
            Self::HotkeyActivePrefix => "HotkeyActivePrefix",
            Self::HotkeyRegisteringHint => "HotkeyRegisteringHint",
            Self::HotkeyHelpHint => "HotkeyHelpHint",
            Self::AboutCurrentVersion => "AboutCurrentVersion",
            Self::AboutLicense => "AboutLicense",
            Self::AboutRepo => "AboutRepo",
            Self::AboutUpdates => "AboutUpdates",
            Self::AboutCheckingBtn => "AboutCheckingBtn",
            Self::AboutCheckBtn => "AboutCheckBtn",
            Self::AboutIdle => "AboutIdle",
            Self::AboutChecking => "AboutChecking",
            Self::AboutNoRelease => "AboutNoRelease",
            Self::AboutDownloadBtn => "AboutDownloadBtn",
            Self::AboutReleasesLink => "AboutReleasesLink",
            Self::AboutCloseBtn => "AboutCloseBtn",
            Self::ErrMissingTagName => "ErrMissingTagName",
            Self::AccentSystem => "AccentSystem",
            Self::AccentDefault => "AccentDefault",
            Self::AccentCustomPlaceholder => "AccentCustomPlaceholder",
            Self::AccentApply => "AccentApply",
            Self::AccentInvalidHex => "AccentInvalidHex",
            Self::CloseBehaviorAskDesc => "CloseBehaviorAskDesc",
            Self::CloseBehaviorTrayDesc => "CloseBehaviorTrayDesc",
            Self::CloseBehaviorExitDesc => "CloseBehaviorExitDesc",
            Self::KeymapTitle => "KeymapTitle",
            Self::KeymapPressKeys => "KeymapPressKeys",
            Self::KeymapUnbound => "KeymapUnbound",
            Self::KeymapUnbind => "KeymapUnbind",
            Self::KeymapResetOne => "KeymapResetOne",
            Self::KeymapResetAll => "KeymapResetAll",
            Self::KeymapReplace => "KeymapReplace",
            Self::MotionPrefSystem => "MotionPrefSystem",
            Self::MotionPrefFull => "MotionPrefFull",
            Self::MotionPrefReduced => "MotionPrefReduced",
        }
    }
}

pub(crate) fn tr(locale: BentoLocale, key: CopyKey) -> &'static str {
    lookup(locale, key.as_key())
}

pub(crate) fn theme_mode_label(locale: BentoLocale, mode: ThemeMode) -> &'static str {
    let key = match mode {
        ThemeMode::System => "ThemeModeSystem",
        ThemeMode::Light => "ThemeModeLight",
        ThemeMode::Dark => "ThemeModeDark",
    };
    lookup(locale, key)
}

pub(crate) fn close_behavior_label(locale: BentoLocale, behavior: CloseBehavior) -> &'static str {
    let key = match behavior {
        CloseBehavior::Ask => "CloseBehaviorAsk",
        CloseBehavior::Tray => "CloseBehaviorTray",
        CloseBehavior::Exit => "CloseBehaviorExit",
    };
    lookup(locale, key)
}

#[cfg_attr(
    not(all(feature = "desktop", feature = "tray", feature = "autostart")),
    allow(dead_code)
)]
pub(crate) fn about_app(locale: BentoLocale, app_name: &str) -> String {
    format_template(locale, "AboutApp", &[("app_name", app_name)])
}

#[cfg_attr(
    not(all(feature = "desktop", feature = "tray", feature = "autostart")),
    allow(dead_code)
)]
pub(crate) fn about_update_available(locale: BentoLocale, version: &str) -> String {
    format_template(locale, "AboutUpdateAvailable", &[("version", version)])
}

#[cfg_attr(
    not(all(feature = "desktop", feature = "tray", feature = "autostart")),
    allow(dead_code)
)]
pub(crate) fn about_app_version(locale: BentoLocale, app_name: &str, version: &str) -> String {
    format_template(
        locale,
        "AboutAppVersion",
        &[("app_name", app_name), ("version", version)],
    )
}

#[cfg_attr(
    not(all(feature = "desktop", feature = "tray", feature = "autostart")),
    allow(dead_code)
)]
pub(crate) fn close_dialog_title(locale: BentoLocale, app_name: &str) -> String {
    format_template(locale, "CloseDialogTitle", &[("app_name", app_name)])
}

#[cfg_attr(
    not(all(feature = "desktop", feature = "tray", feature = "autostart")),
    allow(dead_code)
)]
pub(crate) fn close_dialog_exit_desc(locale: BentoLocale, app_name: &str) -> String {
    format_template(locale, "CloseDialogExitDesc", &[("app_name", app_name)])
}

#[cfg_attr(
    not(all(feature = "desktop", feature = "tray", feature = "autostart")),
    allow(dead_code)
)]
pub(crate) fn autostart_error(locale: BentoLocale, err: &dyn std::fmt::Display) -> String {
    let err_s = err.to_string();
    format_template(locale, "AutostartError", &[("err", &err_s)])
}

pub(crate) fn remove_tag(locale: BentoLocale, tag: &str) -> String {
    format_template(locale, "RemoveTag", &[("tag", tag)])
}

pub(crate) fn hotkey_registered(locale: BentoLocale, label: &str) -> String {
    format_template(locale, "HotkeyRegistered", &[("label", label)])
}

pub(crate) fn hotkey_conflict(locale: BentoLocale, label: &str) -> String {
    format_template(locale, "HotkeyConflict", &[("label", label)])
}

pub(crate) fn hotkey_conflict_hint(locale: BentoLocale, label: &str) -> String {
    format_template(locale, "HotkeyConflictHint", &[("label", label)])
}

pub(crate) fn about_up_to_date(locale: BentoLocale, latest: &str) -> String {
    format_template(locale, "AboutUpToDate", &[("latest", latest)])
}

pub(crate) fn about_available(
    locale: BentoLocale,
    version: &str,
    published_date: Option<&str>,
) -> String {
    match published_date {
        Some(date) => format_template(
            locale,
            "AboutAvailableWithDate",
            &[("version", version), ("date", date)],
        ),
        None => format_template(locale, "AboutAvailable", &[("version", version)]),
    }
}

pub(crate) fn about_check_error(locale: BentoLocale, err: &str) -> String {
    format_template(locale, "AboutCheckError", &[("err", err)])
}

#[cfg(feature = "keymap")]
pub(crate) fn keymap_conflict(locale: BentoLocale, target: &str) -> String {
    format_template(locale, "KeymapConflict", &[("target", target)])
}

pub(crate) fn err_parse_release(locale: BentoLocale, err: &dyn std::fmt::Display) -> String {
    let err_s = err.to_string();
    format_template(locale, "ErrParseRelease", &[("err", &err_s)])
}

pub(crate) fn err_github_http(locale: BentoLocale, status: u16) -> String {
    let s = status.to_string();
    format_template(locale, "ErrGithubHttp", &[("status", &s)])
}

#[cfg(feature = "updater")]
pub(crate) fn err_invalid_proxy(locale: BentoLocale, err: &dyn std::fmt::Display) -> String {
    let err_s = err.to_string();
    format_template(locale, "ErrInvalidProxy", &[("err", &err_s)])
}

#[cfg(feature = "updater")]
pub(crate) fn err_read_response(locale: BentoLocale, err: &dyn std::fmt::Display) -> String {
    let err_s = err.to_string();
    format_template(locale, "ErrReadResponse", &[("err", &err_s)])
}

#[cfg(feature = "updater")]
pub(crate) fn err_check_request(locale: BentoLocale, err: &dyn std::fmt::Display) -> String {
    let err_s = err.to_string();
    format_template(locale, "ErrCheckRequest", &[("err", &err_s)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bento_locale_parses_codes_and_defaults_to_zh_cn() {
        assert_eq!(BentoLocale::default(), BentoLocale::ZhCn);
        assert_eq!(BentoLocale::from_code("zh-CN"), BentoLocale::ZhCn);
        assert_eq!(BentoLocale::from_code("zh"), BentoLocale::ZhCn);
        assert_eq!(BentoLocale::from_code("en-US"), BentoLocale::EnUs);
        assert_eq!(BentoLocale::from_code(" EN "), BentoLocale::EnUs);
        assert_eq!(BentoLocale::from_code("unknown"), BentoLocale::ZhCn);
        assert_eq!(BentoLocale::ZhCn.as_code(), "zh-CN");
        assert_eq!(BentoLocale::EnUs.as_code(), "en-US");
        assert_eq!(bento_locale_untracked(), BentoLocale::ZhCn);
    }

    #[test]
    fn locale_json_files_have_identical_non_empty_keys() {
        BENTO_LOCALES.assert_valid("Bento");
        assert_eq!(tr(BentoLocale::ZhCn, CopyKey::About), "关于");
        assert_eq!(tr(BentoLocale::EnUs, CopyKey::About), "About");
        assert_eq!(about_app(BentoLocale::ZhCn, "Bento"), "关于 Bento");
        assert_eq!(about_app(BentoLocale::EnUs, "Bento"), "About Bento");
        assert_eq!(
            err_github_http(BentoLocale::EnUs, 404),
            "GitHub returned HTTP 404"
        );
    }
}
