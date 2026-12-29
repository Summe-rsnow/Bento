//! Cross-platform launch-at-login ("开机自启") registration for desktop apps.
//!
//! - **Windows**: `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` via direct Win32
//!   `advapi32` UTF-16 registry APIs (zero extra crate dependencies, no console flicker).
//! - **macOS**: `~/Library/LaunchAgents/<label>.plist`.
//! - **Linux**: `$XDG_CONFIG_HOME/autostart/<id>.desktop` (falling back to
//!   `~/.config/autostart/<id>.desktop`).

mod controller;
mod escaping;
mod platform;
#[cfg(test)]
mod tests;

use std::io;
use std::path::{Path, PathBuf};

pub use controller::*;

use escaping::{validate_app_name, validate_args};
use platform::{platform_disable, platform_enable, platform_is_enabled, platform_matches};

/// Canonical command-line argument passed by Bento autostart entries so launch-at-login
/// starts minimized/hidden in the system tray rather than popping up a window.
pub const AUTOSTART_SILENT_ARG: &str = "--silent";

/// Returns `true` if any argument in `args` requests silent startup in the tray
/// (`--silent`, `--minimized`, or `--tray`).
pub fn has_silent_launch_arg<I, S>(args: I) -> bool
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    args.into_iter()
        .any(|arg| matches!(arg.as_ref().trim(), "--silent" | "--minimized" | "--tray"))
}

/// Returns `true` if the current process was launched with a silent-startup flag
/// (`--silent`, `--minimized`, or `--tray`).
pub fn is_silent_launch() -> bool {
    has_silent_launch_arg(std::env::args().skip(1))
}

/// Configuration for registering or querying an application's launch-at-login entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutoStartConfig {
    /// Canonical application identifier (used as the Windows Run value name, Linux `.desktop`
    /// display name / filename stem, and macOS LaunchAgent label suffix — e.g. `com.xcmm.wonton`).
    pub app_name: String,
    /// Optional legacy application names (e.g. `"Wonton"`) that older versions may have written.
    ///
    /// - [`Self::is_enabled`] returns `true` if `app_name` or any legacy name is registered.
    /// - [`Self::enable`] writes the canonical `app_name` entry and removes any legacy entries.
    /// - [`Self::disable`] removes both `app_name` and all legacy entries.
    pub legacy_names: Vec<String>,
    /// Optional explicit executable path. When `None`, [`std::env::current_exe`] is used.
    pub exe_path: Option<PathBuf>,
    /// Optional command-line arguments passed when the OS launches the app at login
    /// (for example `["--minimized"]` or `["--tray"]`).
    pub args: Vec<String>,
}

impl AutoStartConfig {
    /// Creates an auto-start configuration for `app_name` using the current executable
    /// and no extra arguments.
    pub fn new(app_name: impl Into<String>) -> Self {
        Self {
            app_name: app_name.into(),
            legacy_names: Vec::new(),
            exe_path: None,
            args: Vec::new(),
        }
    }

    /// Appends a legacy application name to migrate from or clean up alongside `app_name`.
    pub fn with_legacy_name(mut self, name: impl Into<String>) -> Self {
        self.legacy_names.push(name.into());
        self
    }

    /// Appends multiple legacy application names to migrate from or clean up alongside `app_name`.
    pub fn with_legacy_names<I, S>(mut self, names: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.legacy_names.extend(names.into_iter().map(Into::into));
        self
    }

    /// Overrides the executable path instead of resolving [`std::env::current_exe`].
    pub fn with_exe_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.exe_path = Some(path.into());
        self
    }

    /// Appends a single launch argument (e.g. `"--minimized"`).
    pub fn with_arg(mut self, arg: impl Into<String>) -> Self {
        self.args.push(arg.into());
        self
    }

    /// Appends multiple launch arguments.
    pub fn with_args<I, S>(mut self, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.args.extend(args.into_iter().map(Into::into));
        self
    }

    /// Appends [`AUTOSTART_SILENT_ARG`] (`"--silent"`) if not already present.
    pub fn with_silent_arg(mut self) -> Self {
        if !self.args.iter().any(|arg| arg == AUTOSTART_SILENT_ARG) {
            self.args.push(AUTOSTART_SILENT_ARG.to_owned());
        }
        self
    }

    /// Returns whether launch-at-login is currently registered under `app_name`
    /// or any entry in [`Self::legacy_names`].
    pub fn is_enabled(&self) -> io::Result<bool> {
        self.is_enabled_with(platform_is_enabled)
    }

    /// Returns `true` when the canonical `app_name` registration matches this configuration's
    /// executable path and `args`, and no [`Self::legacy_names`] entries remain.
    pub fn matches_registration(&self) -> io::Result<bool> {
        self.matches_registration_with(platform_matches, platform_is_enabled)
    }

    /// If launch-at-login is already enabled (under `app_name` or any legacy name), ensures
    /// the registration is migrated/rewritten to match the canonical `app_name`, current
    /// executable path, and `args` (e.g. adding [`AUTOSTART_SILENT_ARG`]).
    ///
    /// Returns `Ok(true)` if an entry was updated/migrated, or `Ok(false)` if disabled or
    /// already up-to-date.
    pub fn sync_if_enabled(&self) -> io::Result<bool> {
        self.sync_if_enabled_with(
            platform_is_enabled,
            platform_matches,
            platform_enable,
            platform_disable,
        )
    }

    /// Registers launch-at-login under `app_name` (overwriting any previous entry)
    /// and removes any entries in [`Self::legacy_names`].
    pub fn enable(&self) -> io::Result<()> {
        self.enable_with(platform_enable, platform_disable)
    }

    /// Removes the launch-at-login registration for `app_name` and all [`Self::legacy_names`].
    /// Succeeds if already disabled.
    pub fn disable(&self) -> io::Result<()> {
        self.disable_with(platform_disable)
    }

    /// Enables or disables launch-at-login according to `enabled`.
    pub fn set_enabled(&self, enabled: bool) -> io::Result<()> {
        if enabled {
            self.enable()
        } else {
            self.disable()
        }
    }

    pub(super) fn is_enabled_with(
        &self,
        mut check: impl FnMut(&str) -> io::Result<bool>,
    ) -> io::Result<bool> {
        let (name, legacy) = self.validated_names()?;
        if check(name)? {
            return Ok(true);
        }
        for old in legacy {
            if check(old)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(super) fn enable_with(
        &self,
        mut enable_fn: impl FnMut(&str, &Path, &[String]) -> io::Result<()>,
        mut disable_fn: impl FnMut(&str) -> io::Result<()>,
    ) -> io::Result<()> {
        let (name, legacy) = self.validated_names()?;
        validate_args(&self.args)?;
        let exe = self.resolve_exe_path()?;
        enable_fn(name, &exe, &self.args)?;
        for old in legacy {
            disable_fn(old)?;
        }
        Ok(())
    }

    pub(super) fn disable_with(
        &self,
        mut disable_fn: impl FnMut(&str) -> io::Result<()>,
    ) -> io::Result<()> {
        let (name, legacy) = self.validated_names()?;
        disable_fn(name)?;
        for old in legacy {
            disable_fn(old)?;
        }
        Ok(())
    }

    pub(super) fn matches_registration_with(
        &self,
        mut matches_fn: impl FnMut(&str, &Path, &[String]) -> io::Result<bool>,
        mut exists_fn: impl FnMut(&str) -> io::Result<bool>,
    ) -> io::Result<bool> {
        let (name, legacy) = self.validated_names()?;
        validate_args(&self.args)?;
        let exe = self.resolve_exe_path()?;
        if !matches_fn(name, &exe, &self.args)? {
            return Ok(false);
        }
        for old in legacy {
            if exists_fn(old)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub(super) fn sync_if_enabled_with(
        &self,
        mut is_enabled_fn: impl FnMut(&str) -> io::Result<bool>,
        matches_fn: impl FnMut(&str, &Path, &[String]) -> io::Result<bool>,
        mut enable_fn: impl FnMut(&str, &Path, &[String]) -> io::Result<()>,
        mut disable_fn: impl FnMut(&str) -> io::Result<()>,
    ) -> io::Result<bool> {
        if !self.is_enabled_with(&mut is_enabled_fn)? {
            return Ok(false);
        }
        if self.matches_registration_with(matches_fn, &mut is_enabled_fn)? {
            return Ok(false);
        }
        self.enable_with(&mut enable_fn, &mut disable_fn)?;
        Ok(true)
    }

    fn validated_names(&self) -> io::Result<(&str, Vec<&str>)> {
        let canonical = validate_app_name(&self.app_name)?;
        let mut legacy = Vec::with_capacity(self.legacy_names.len());
        for raw in &self.legacy_names {
            let valid = validate_app_name(raw)?;
            if valid != canonical && !legacy.contains(&valid) {
                legacy.push(valid);
            }
        }
        Ok((canonical, legacy))
    }

    fn resolve_exe_path(&self) -> io::Result<PathBuf> {
        let path = match &self.exe_path {
            Some(p) => p.clone(),
            None => std::env::current_exe()?,
        };
        if path.as_os_str().is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "autostart executable path cannot be empty",
            ));
        }
        if path.to_string_lossy().contains('\0') {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "autostart executable path cannot contain NUL characters",
            ));
        }
        Ok(path)
    }
}
