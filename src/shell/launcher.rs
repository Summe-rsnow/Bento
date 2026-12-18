//! Cross-platform file manager and local document launchers backed by NSH 0.10.0 native APIs.

use std::path::{Path, PathBuf};
use std::process::Command;

use nsh_core::element::Answer;
use nsh_core::file_dialog::SaveDialog;
use nsh_core::prelude::{move_to_trash, open_path, pick_save_path, reveal_path, try_os};

fn normalize_absolute_path(path: &Path) -> std::io::Result<PathBuf> {
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::path::absolute(path)?
    };
    #[cfg(target_os = "windows")]
    {
        let s = abs.to_string_lossy();
        if let Some(stripped) = s.strip_prefix(r"\\?\UNC\") {
            return Ok(PathBuf::from(format!(r"\\{stripped}")));
        }
        if let Some(stripped) = s.strip_prefix(r"\\?\") {
            return Ok(PathBuf::from(stripped));
        }
    }
    Ok(abs)
}

#[cfg(not(target_os = "windows"))]
fn open_with_system_launcher(path: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "macos")]
    {
        Command::new("open").arg(path).spawn().map(|_| ())
    }
    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open").arg(path).spawn().map(|_| ())
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        let _ = path;
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "System file launcher is not available on this platform",
        ))
    }
}

/// Validates a local file path before passing it to native OS launchers.
pub(super) fn validate_local_file_path(path: &Path) -> std::io::Result<()> {
    if path.as_os_str().is_empty() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "cannot open an empty file path",
        ));
    }
    if path.to_string_lossy().contains('\0') {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "file path cannot contain NUL characters",
        ));
    }
    if !path.exists() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("file does not exist: {}", path.display()),
        ));
    }
    Ok(())
}

/// Opens a local directory in the system file manager using NSH 0.10.0 `open_path`.
pub fn open_directory(path: &Path) -> std::io::Result<()> {
    validate_local_file_path(path)?;
    let abs = normalize_absolute_path(path)?;
    if try_os().is_some() {
        let _ = open_path(abs);
        return Ok(());
    }
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer").arg(abs).spawn().map(|_| ())
    }
    #[cfg(not(target_os = "windows"))]
    {
        open_with_system_launcher(&abs)
    }
}

/// Opens a local file (e.g. `manifest.json`) in the default editor/viewer using NSH 0.10.0 `open_path`.
pub fn open_local_file(path: &Path) -> std::io::Result<()> {
    validate_local_file_path(path)?;
    let abs = normalize_absolute_path(path)?;
    if try_os().is_some() {
        let _ = open_path(abs);
        return Ok(());
    }
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler"])
            .arg(abs)
            .spawn()?;
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        open_with_system_launcher(&abs)
    }
}

/// Reveals and selects `path` in the system file manager using NSH 0.10.0 `reveal_path`
/// (falling back to opening its containing directory when `path` does not exist or is a root).
pub fn reveal_in_file_manager(path: &Path) -> std::io::Result<()> {
    if path.as_os_str().is_empty() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "cannot reveal an empty path",
        ));
    }
    if path.to_string_lossy().contains('\0') {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "file path cannot contain NUL characters",
        ));
    }
    let abs = normalize_absolute_path(path)?;
    if try_os().is_some() {
        if abs.exists() && abs.file_name().is_some() {
            let _ = reveal_path(abs);
            return Ok(());
        }
        if let Some(dir) = existing_fallback_dir(&abs) {
            let _ = open_path(dir.to_path_buf());
            return Ok(());
        }
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("path does not exist: {}", path.display()),
        ));
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;

        if let Some(raw_arg) = windows_select_raw_arg(&abs) {
            Command::new("explorer")
                .raw_arg(raw_arg)
                .spawn()
                .map(|_| ())
        } else if let Some(dir) = existing_fallback_dir(&abs) {
            Command::new("explorer").arg(dir).spawn().map(|_| ())
        } else {
            Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("path does not exist: {}", path.display()),
            ))
        }
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open").arg("-R").arg(&abs).spawn().map(|_| ())
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        let dir = linux_reveal_dir(&abs);
        Command::new("xdg-open").arg(dir).spawn().map(|_| ())
    }
}

/// Async NSH 0.10.0 native file/folder open (`open_path`).
pub fn open_path_async(path: impl Into<PathBuf>) -> Answer<Result<(), String>> {
    open_path(path)
}

/// Async NSH 0.10.0 native file-manager reveal (`reveal_path`).
pub fn reveal_path_async(path: impl Into<PathBuf>) -> Answer<Result<(), String>> {
    reveal_path(path)
}

/// Async NSH 0.10.0 native safe delete to OS Trash / Recycle Bin (`move_to_trash`).
pub fn move_to_trash_async(path: impl Into<PathBuf>) -> Answer<Result<Option<PathBuf>, String>> {
    move_to_trash(path)
}

/// Async NSH 0.10.0 native system save dialog (`pick_save_path`).
pub fn pick_save_path_async(dialog: SaveDialog) -> Answer<Result<Option<PathBuf>, String>> {
    pick_save_path(dialog)
}

#[cfg(any(target_os = "windows", test))]
pub(super) fn windows_select_raw_arg(path: &Path) -> Option<String> {
    if path.as_os_str().is_empty() || path.file_name().is_none() {
        return None;
    }
    let raw = path.to_string_lossy();
    if raw.contains('"') || !path.exists() {
        return None;
    }
    let normalized = raw.replace('/', "\\");
    Some(format!("/select,\"{normalized}\""))
}

pub(super) fn existing_fallback_dir(path: &Path) -> Option<&Path> {
    if path.file_name().is_none() && !path.as_os_str().is_empty() && path.exists() {
        return Some(path);
    }
    let mut cur = path.parent();
    while let Some(dir) = cur {
        if !dir.as_os_str().is_empty() && dir.is_dir() {
            return Some(dir);
        }
        cur = dir.parent();
    }
    None
}

#[cfg(test)]
pub(super) fn windows_fallback_dir(path: &Path) -> Option<&Path> {
    existing_fallback_dir(path)
}

#[cfg(any(all(not(target_os = "windows"), not(target_os = "macos")), test))]
pub(super) fn linux_reveal_dir(path: &Path) -> &Path {
    match path.parent() {
        Some(parent) if parent.as_os_str().is_empty() => Path::new("."),
        Some(parent) => parent,
        None => path,
    }
}
