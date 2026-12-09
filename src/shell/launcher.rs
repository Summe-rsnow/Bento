//! Cross-platform file manager and local document launchers.

use std::path::Path;
use std::process::Command;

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

/// Validates a Windows local file path before passing it to `ShellExecuteW` (never `cmd.exe`).
#[cfg(any(target_os = "windows", test))]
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

#[cfg(target_os = "windows")]
fn windows_shell_open(path: &Path) -> std::io::Result<()> {
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;

    validate_local_file_path(path)?;

    const SW_SHOWNORMAL: i32 = 1;

    #[link(name = "shell32")]
    unsafe extern "system" {
        fn ShellExecuteW(
            hwnd: *mut c_void,
            lp_operation: *const u16,
            lp_file: *const u16,
            lp_parameters: *const u16,
            lp_directory: *const u16,
            n_show_cmd: i32,
        ) -> isize;
    }

    let op_w: Vec<u16> = std::ffi::OsStr::new("open")
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let file_w: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    // SAFETY: `op_w` and `file_w` are NUL-terminated UTF-16 buffers; null pointers are
    // valid for optional `hwnd`, `lp_parameters`, and `lp_directory` arguments.
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            op_w.as_ptr(),
            file_w.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if result > 32 {
        Ok(())
    } else if result == 0 {
        Err(std::io::Error::other(
            "ShellExecuteW failed (out of memory or resources)",
        ))
    } else {
        Err(std::io::Error::from_raw_os_error(result as i32))
    }
}

/// Opens a local directory in the system file manager.
///
/// Uses OS commands instead of `nsh_core::open_url` (which rejects Windows drive-letter paths in NSH 0.6.1).
pub fn open_directory(path: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer").arg(path).spawn().map(|_| ())
    }
    #[cfg(not(target_os = "windows"))]
    {
        open_with_system_launcher(path)
    }
}

/// Opens a local file (e.g. `manifest.json`) in the default editor/viewer.
///
/// On Windows, calls Win32 `ShellExecuteW` directly instead of `cmd /c start` so filenames
/// containing `&`, `|`, `^`, `%`, or spaces cannot trigger shell metacharacter interpretation.
pub fn open_local_file(path: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        windows_shell_open(path)
    }
    #[cfg(not(target_os = "windows"))]
    {
        open_with_system_launcher(path)
    }
}

/// Reveals and selects `path` in the system file manager (falling back to opening its
/// containing directory when `path` is a root or cannot be selected directly).
pub fn reveal_in_file_manager(path: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;

        if path.as_os_str().is_empty() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "cannot reveal an empty path",
            ));
        }
        if let Some(raw_arg) = windows_select_raw_arg(path) {
            Command::new("explorer")
                .raw_arg(raw_arg)
                .spawn()
                .map(|_| ())
        } else if let Some(dir) = windows_fallback_dir(path) {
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
        Command::new("open").arg("-R").arg(path).spawn().map(|_| ())
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        let dir = linux_reveal_dir(path);
        Command::new("xdg-open").arg(dir).spawn().map(|_| ())
    }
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

#[cfg(any(target_os = "windows", test))]
pub(super) fn windows_fallback_dir(path: &Path) -> Option<&Path> {
    if path.file_name().is_none() && !path.as_os_str().is_empty() {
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

#[cfg(any(all(not(target_os = "windows"), not(target_os = "macos")), test))]
pub(super) fn linux_reveal_dir(path: &Path) -> &Path {
    match path.parent() {
        Some(parent) if parent.as_os_str().is_empty() => Path::new("."),
        Some(parent) => parent,
        None => path,
    }
}
