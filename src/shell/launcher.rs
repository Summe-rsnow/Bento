//! Cross-platform file manager and local document launchers backed by NSH 0.11.0 native APIs.

use std::path::{Path, PathBuf};

use nsh_core::element::Answer;
use nsh_core::file_dialog::FileDialog;
use nsh_core::prelude::{move_to_trash, open_path, reveal_path, try_os};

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

fn runtime_unavailable() -> std::io::Error {
    std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "NSH runtime is not available for native file launcher",
    )
}

/// Opens a local directory in the system file manager using NSH 0.11.0 `open_path`.
pub fn open_directory(path: &Path) -> std::io::Result<()> {
    validate_local_file_path(path)?;
    let abs = normalize_absolute_path(path)?;
    if try_os().is_some() {
        drop(open_path(abs));
        return Ok(());
    }
    Err(runtime_unavailable())
}

/// Opens a local file (e.g. `manifest.json`) in the default editor/viewer using NSH 0.11.0 `open_path`.
pub fn open_local_file(path: &Path) -> std::io::Result<()> {
    validate_local_file_path(path)?;
    let abs = normalize_absolute_path(path)?;
    if try_os().is_some() {
        drop(open_path(abs));
        return Ok(());
    }
    Err(runtime_unavailable())
}

/// Reveals and selects `path` in the system file manager using NSH 0.11.0 `reveal_path`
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
            drop(reveal_path(abs));
            return Ok(());
        }
        if let Some(dir) = existing_fallback_dir(&abs) {
            drop(open_path(dir.to_path_buf()));
            return Ok(());
        }
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("path does not exist: {}", path.display()),
        ));
    }
    Err(runtime_unavailable())
}

/// Async NSH 0.11.0 native file/folder open (`open_path`).
pub fn open_path_async(path: impl Into<PathBuf>) -> Answer<Result<(), String>> {
    open_path(path)
}

/// Async NSH 0.11.0 native file-manager reveal (`reveal_path`).
pub fn reveal_path_async(path: impl Into<PathBuf>) -> Answer<Result<(), String>> {
    reveal_path(path)
}

/// Async NSH 0.11.0 native safe delete to OS Trash / Recycle Bin (`move_to_trash`).
pub fn move_to_trash_async(path: impl Into<PathBuf>) -> Answer<Result<Option<PathBuf>, String>> {
    move_to_trash(path)
}

/// Async NSH 0.11.0 native system save dialog (`FileDialog::save_file`).
pub fn pick_save_path_async(dialog: FileDialog) -> Answer<Result<Option<PathBuf>, String>> {
    dialog.save_file()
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
