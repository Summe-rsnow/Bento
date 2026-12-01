//! Bilingual (`zh-CN` / `en-US`) UI copy and surface-global reactive locale for Bento.

use nsh_core::prelude::*;
use serde::{Deserialize, Serialize};

use crate::shell::{CloseBehavior, ThemeMode};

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
    }
}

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
}

pub(crate) fn tr(locale: BentoLocale, key: CopyKey) -> &'static str {
    match (locale, key) {
        (BentoLocale::ZhCn, CopyKey::About) => "关于",
        (BentoLocale::EnUs, CopyKey::About) => "About",

        (BentoLocale::ZhCn, CopyKey::CloseBehaviorSubmenu) => "点击关闭按钮时",
        (BentoLocale::EnUs, CopyKey::CloseBehaviorSubmenu) => "When closing",

        (BentoLocale::ZhCn, CopyKey::AutostartLabel) => "开机自启",
        (BentoLocale::EnUs, CopyKey::AutostartLabel) => "Launch at login",

        (BentoLocale::ZhCn, CopyKey::CloseDialogPrompt) => "点击关闭按钮时希望如何处理？",
        (BentoLocale::EnUs, CopyKey::CloseDialogPrompt) => {
            "What should happen when you close the window?"
        }

        (BentoLocale::ZhCn, CopyKey::CloseDialogTrayTitle) => "最小化到系统托盘",
        (BentoLocale::EnUs, CopyKey::CloseDialogTrayTitle) => "Minimize to tray",

        (BentoLocale::ZhCn, CopyKey::CloseDialogTrayDesc) => {
            "隐藏主窗口，可从右下角托盘图标随时恢复"
        }
        (BentoLocale::EnUs, CopyKey::CloseDialogTrayDesc) => {
            "Hide the window and restore it anytime from the system tray"
        }

        (BentoLocale::ZhCn, CopyKey::CloseDialogExitTitle) => "退出应用",
        (BentoLocale::EnUs, CopyKey::CloseDialogExitTitle) => "Exit application",

        (BentoLocale::ZhCn, CopyKey::CloseDialogRememberShort) => "不再提示",
        (BentoLocale::EnUs, CopyKey::CloseDialogRememberShort) => "Don't ask again",

        (BentoLocale::ZhCn, CopyKey::CloseDialogRememberFull) => {
            "不再提示（可在托盘右键菜单随时修改）"
        }
        (BentoLocale::EnUs, CopyKey::CloseDialogRememberFull) => {
            "Don't ask again (changeable in the tray menu)"
        }

        (BentoLocale::ZhCn, CopyKey::Cancel) => "取消",
        (BentoLocale::EnUs, CopyKey::Cancel) => "Cancel",

        (BentoLocale::ZhCn, CopyKey::Confirm) => "确定",
        (BentoLocale::EnUs, CopyKey::Confirm) => "Confirm",

        (BentoLocale::ZhCn, CopyKey::AutoStartEnabled) => "已开启开机自启",
        (BentoLocale::EnUs, CopyKey::AutoStartEnabled) => "Launch at login enabled",

        (BentoLocale::ZhCn, CopyKey::AutoStartDisabled) => "已关闭开机自启",
        (BentoLocale::EnUs, CopyKey::AutoStartDisabled) => "Launch at login disabled",

        (BentoLocale::ZhCn, CopyKey::AutoStartUninitialized) => {
            "设置开机自启失败：未初始化自启配置"
        }
        (BentoLocale::EnUs, CopyKey::AutoStartUninitialized) => {
            "Failed to set launch at login: autostart not initialized"
        }

        (BentoLocale::ZhCn, CopyKey::ClearSearch) => "清空搜索",
        (BentoLocale::EnUs, CopyKey::ClearSearch) => "Clear search",

        (BentoLocale::ZhCn, CopyKey::DismissNotice) => "关闭提示",
        (BentoLocale::EnUs, CopyKey::DismissNotice) => "Dismiss notice",

        (BentoLocale::ZhCn, CopyKey::HotkeyDisabled) => "未启用",
        (BentoLocale::EnUs, CopyKey::HotkeyDisabled) => "Disabled",

        (BentoLocale::ZhCn, CopyKey::HotkeyRegistering) => "正在注册…",
        (BentoLocale::EnUs, CopyKey::HotkeyRegistering) => "Registering…",

        (BentoLocale::ZhCn, CopyKey::HotkeyInvalid) => "快捷键无效",
        (BentoLocale::EnUs, CopyKey::HotkeyInvalid) => "Invalid shortcut",

        (BentoLocale::ZhCn, CopyKey::HotkeyEnableLabel) => "启用全局快捷键",
        (BentoLocale::EnUs, CopyKey::HotkeyEnableLabel) => "Enable global shortcut",

        (BentoLocale::ZhCn, CopyKey::HotkeyPresetsLabel) => "预设",
        (BentoLocale::EnUs, CopyKey::HotkeyPresetsLabel) => "Presets",

        (BentoLocale::ZhCn, CopyKey::HotkeyPlaceholder) => "例如 alt+space 或 ctrl+shift+space",
        (BentoLocale::EnUs, CopyKey::HotkeyPlaceholder) => "e.g. alt+space or ctrl+shift+space",

        (BentoLocale::ZhCn, CopyKey::HotkeyInputA11y) => "自定义快捷键",
        (BentoLocale::EnUs, CopyKey::HotkeyInputA11y) => "Custom shortcut",

        (BentoLocale::ZhCn, CopyKey::HotkeyApplyBtn) => "应用",
        (BentoLocale::EnUs, CopyKey::HotkeyApplyBtn) => "Apply",

        (BentoLocale::ZhCn, CopyKey::HotkeyActivePrefix) => "当前生效：",
        (BentoLocale::EnUs, CopyKey::HotkeyActivePrefix) => "Active:",

        (BentoLocale::ZhCn, CopyKey::HotkeyRegisteringHint) => "正在向系统注册全局快捷键…",
        (BentoLocale::EnUs, CopyKey::HotkeyRegisteringHint) => {
            "Registering global shortcut with the system…"
        }

        (BentoLocale::ZhCn, CopyKey::HotkeyHelpHint) => {
            "支持 alt / ctrl / shift / mod / win + 按键（如 alt+space）"
        }
        (BentoLocale::EnUs, CopyKey::HotkeyHelpHint) => {
            "Supports alt / ctrl / shift / mod / win + key (e.g. alt+space)"
        }

        (BentoLocale::ZhCn, CopyKey::AboutCurrentVersion) => "当前版本",
        (BentoLocale::EnUs, CopyKey::AboutCurrentVersion) => "Version",

        (BentoLocale::ZhCn, CopyKey::AboutLicense) => "开源协议",
        (BentoLocale::EnUs, CopyKey::AboutLicense) => "License",

        (BentoLocale::ZhCn, CopyKey::AboutRepo) => "项目仓库",
        (BentoLocale::EnUs, CopyKey::AboutRepo) => "Repository",

        (BentoLocale::ZhCn, CopyKey::AboutUpdates) => "版本更新",
        (BentoLocale::EnUs, CopyKey::AboutUpdates) => "Updates",

        (BentoLocale::ZhCn, CopyKey::AboutCheckingBtn) => "正在检测…",
        (BentoLocale::EnUs, CopyKey::AboutCheckingBtn) => "Checking…",

        (BentoLocale::ZhCn, CopyKey::AboutCheckBtn) => "检测更新",
        (BentoLocale::EnUs, CopyKey::AboutCheckBtn) => "Check for updates",

        (BentoLocale::ZhCn, CopyKey::AboutIdle) => {
            "点击“检测更新”，从 GitHub Releases 获取最新版本。"
        }
        (BentoLocale::EnUs, CopyKey::AboutIdle) => {
            "Click \"Check for updates\" to fetch the latest GitHub Release."
        }

        (BentoLocale::ZhCn, CopyKey::AboutChecking) => "正在检查 GitHub Releases…",
        (BentoLocale::EnUs, CopyKey::AboutChecking) => "Checking GitHub Releases…",

        (BentoLocale::ZhCn, CopyKey::AboutNoRelease) => {
            "暂未检测到已发布的正式 Release，可前往 GitHub Releases 查看。"
        }
        (BentoLocale::EnUs, CopyKey::AboutNoRelease) => {
            "No published releases found yet. Visit GitHub Releases for details."
        }

        (BentoLocale::ZhCn, CopyKey::AboutDownloadBtn) => "前往 GitHub Release 下载",
        (BentoLocale::EnUs, CopyKey::AboutDownloadBtn) => "Download on GitHub",

        (BentoLocale::ZhCn, CopyKey::AboutReleasesLink) => "打开发布页 (GitHub Releases)",
        (BentoLocale::EnUs, CopyKey::AboutReleasesLink) => "Open GitHub Releases",

        (BentoLocale::ZhCn, CopyKey::AboutCloseBtn) => "关闭",
        (BentoLocale::EnUs, CopyKey::AboutCloseBtn) => "Close",

        (BentoLocale::ZhCn, CopyKey::ErrMissingTagName) => "发布信息里缺少 tag_name",
        (BentoLocale::EnUs, CopyKey::ErrMissingTagName) => "Release metadata is missing tag_name",
    }
}

pub(crate) fn theme_mode_label(locale: BentoLocale, mode: ThemeMode) -> &'static str {
    match (locale, mode) {
        (BentoLocale::ZhCn, ThemeMode::System) => "跟随系统",
        (BentoLocale::EnUs, ThemeMode::System) => "System",
        (BentoLocale::ZhCn, ThemeMode::Light) => "浅色模式",
        (BentoLocale::EnUs, ThemeMode::Light) => "Light",
        (BentoLocale::ZhCn, ThemeMode::Dark) => "深色模式",
        (BentoLocale::EnUs, ThemeMode::Dark) => "Dark",
    }
}

pub(crate) fn close_behavior_label(locale: BentoLocale, behavior: CloseBehavior) -> &'static str {
    match (locale, behavior) {
        (BentoLocale::ZhCn, CloseBehavior::Ask) => "每次询问",
        (BentoLocale::EnUs, CloseBehavior::Ask) => "Ask every time",
        (BentoLocale::ZhCn, CloseBehavior::Tray) => "最小化到托盘",
        (BentoLocale::EnUs, CloseBehavior::Tray) => "Minimize to tray",
        (BentoLocale::ZhCn, CloseBehavior::Exit) => "直接退出应用",
        (BentoLocale::EnUs, CloseBehavior::Exit) => "Exit application",
    }
}

pub(crate) fn about_app(locale: BentoLocale, app_name: &str) -> String {
    match locale {
        BentoLocale::ZhCn => format!("关于 {app_name}"),
        BentoLocale::EnUs => format!("About {app_name}"),
    }
}

pub(crate) fn about_update_available(locale: BentoLocale, version: &str) -> String {
    match locale {
        BentoLocale::ZhCn => format!("关于与更新（发现新版本 v{version}）"),
        BentoLocale::EnUs => format!("About & updates (v{version} available)"),
    }
}

pub(crate) fn about_app_version(locale: BentoLocale, app_name: &str, version: &str) -> String {
    match locale {
        BentoLocale::ZhCn => format!("关于 {app_name} v{version}"),
        BentoLocale::EnUs => format!("About {app_name} v{version}"),
    }
}

pub(crate) fn close_dialog_title(locale: BentoLocale, app_name: &str) -> String {
    match locale {
        BentoLocale::ZhCn => format!("关闭 {app_name}"),
        BentoLocale::EnUs => format!("Close {app_name}"),
    }
}

pub(crate) fn close_dialog_exit_desc(locale: BentoLocale, app_name: &str) -> String {
    match locale {
        BentoLocale::ZhCn => format!("完全关闭 {app_name} 主窗口及系统托盘"),
        BentoLocale::EnUs => format!("Completely quit {app_name} and remove its tray icon"),
    }
}

pub(crate) fn autostart_error(locale: BentoLocale, err: &dyn std::fmt::Display) -> String {
    match locale {
        BentoLocale::ZhCn => format!("设置开机自启失败：{err}"),
        BentoLocale::EnUs => format!("Failed to set launch at login: {err}"),
    }
}

pub(crate) fn remove_tag(locale: BentoLocale, tag: &str) -> String {
    match locale {
        BentoLocale::ZhCn => format!("移除标签 {tag}"),
        BentoLocale::EnUs => format!("Remove tag {tag}"),
    }
}

pub(crate) fn hotkey_registered(locale: BentoLocale, label: &str) -> String {
    match locale {
        BentoLocale::ZhCn => format!("已启用 ({label})"),
        BentoLocale::EnUs => format!("Active ({label})"),
    }
}

pub(crate) fn hotkey_conflict(locale: BentoLocale, label: &str) -> String {
    match locale {
        BentoLocale::ZhCn => format!("热键冲突 ({label})"),
        BentoLocale::EnUs => format!("Conflict ({label})"),
    }
}

pub(crate) fn hotkey_conflict_hint(locale: BentoLocale, label: &str) -> String {
    match locale {
        BentoLocale::ZhCn => format!("{label} 已被其他程序占用，请更换快捷键"),
        BentoLocale::EnUs => {
            format!("{label} is already in use by another app. Choose another shortcut.")
        }
    }
}

pub(crate) fn about_up_to_date(locale: BentoLocale, latest: &str) -> String {
    match locale {
        BentoLocale::ZhCn => format!("当前已是最新版本（v{latest}）"),
        BentoLocale::EnUs => format!("Up to date (v{latest})"),
    }
}

pub(crate) fn about_available(
    locale: BentoLocale,
    version: &str,
    published_date: Option<&str>,
) -> String {
    match (locale, published_date) {
        (BentoLocale::ZhCn, Some(date)) => format!("发现新版本 v{version}（发布于 {date}）"),
        (BentoLocale::ZhCn, None) => format!("发现新版本 v{version}"),
        (BentoLocale::EnUs, Some(date)) => {
            format!("Update available: v{version} (published {date})")
        }
        (BentoLocale::EnUs, None) => format!("Update available: v{version}"),
    }
}

pub(crate) fn about_check_error(locale: BentoLocale, err: &str) -> String {
    match locale {
        BentoLocale::ZhCn => format!("检测失败：{err}"),
        BentoLocale::EnUs => format!("Check failed: {err}"),
    }
}

pub(crate) fn err_parse_release(locale: BentoLocale, err: &dyn std::fmt::Display) -> String {
    match locale {
        BentoLocale::ZhCn => format!("解析发布信息失败：{err}"),
        BentoLocale::EnUs => format!("Failed to parse release metadata: {err}"),
    }
}

pub(crate) fn err_github_http(locale: BentoLocale, status: u16) -> String {
    match locale {
        BentoLocale::ZhCn => format!("GitHub 返回 HTTP {status}"),
        BentoLocale::EnUs => format!("GitHub returned HTTP {status}"),
    }
}

pub(crate) fn err_invalid_proxy(locale: BentoLocale, err: &dyn std::fmt::Display) -> String {
    match locale {
        BentoLocale::ZhCn => format!("代理地址无效：{err}"),
        BentoLocale::EnUs => format!("Invalid proxy URL: {err}"),
    }
}

pub(crate) fn err_read_response(locale: BentoLocale, err: &dyn std::fmt::Display) -> String {
    match locale {
        BentoLocale::ZhCn => format!("读取响应失败：{err}"),
        BentoLocale::EnUs => format!("Failed to read response: {err}"),
    }
}

pub(crate) fn err_check_request(locale: BentoLocale, err: &dyn std::fmt::Display) -> String {
    match locale {
        BentoLocale::ZhCn => format!("检查更新请求失败：{err}"),
        BentoLocale::EnUs => format!("Update check request failed: {err}"),
    }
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
}
