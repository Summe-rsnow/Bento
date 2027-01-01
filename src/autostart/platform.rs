//! OS-specific launch-at-login backends (Windows Registry, macOS LaunchAgents, Linux XDG).

use std::io;
use std::path::Path;
#[cfg(unix)]
use std::path::PathBuf;

#[cfg(target_os = "macos")]
use super::escaping::{macos_launch_agent_label, render_macos_plist};
#[cfg(all(unix, not(target_os = "macos")))]
use super::escaping::{render_linux_desktop_entry, sanitize_identifier};

/// Maximum allowed byte size when reading a Windows Run registry value.
#[cfg(any(target_os = "windows", test))]
const MAX_REG_VALUE_BYTES: u32 = 64 * 1024;

#[cfg(any(target_os = "windows", test))]
fn validate_reg_value_len(data_len: u32) -> io::Result<usize> {
    if data_len > MAX_REG_VALUE_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "registry value exceeds 64 KiB limit",
        ));
    }
    Ok((data_len as usize).div_ceil(std::mem::size_of::<u16>()))
}

#[cfg(target_os = "windows")]
pub(super) mod win {
    use std::ffi::c_void;
    use std::io;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;
    use std::ptr;

    use super::super::escaping::format_windows_run_command;

    type Hkey = *mut c_void;

    // `#define HKEY_CURRENT_USER ((HKEY)(ULONG_PTR)((LONG)0x80000001))`
    const HKEY_CURRENT_USER: Hkey = (0x8000_0001_u32 as i32 as isize) as Hkey;
    const ERROR_SUCCESS: i32 = 0;
    const ERROR_FILE_NOT_FOUND: i32 = 2;
    const KEY_QUERY_VALUE: u32 = 0x0001;
    const KEY_SET_VALUE: u32 = 0x0002;
    const REG_OPTION_NON_VOLATILE: u32 = 0;
    const REG_SZ: u32 = 1;
    const REG_EXPAND_SZ: u32 = 2;

    pub(super) const RUN_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn RegOpenKeyExW(
            h_key: Hkey,
            lp_sub_key: *const u16,
            ul_options: u32,
            sam_desired: u32,
            phk_result: *mut Hkey,
        ) -> i32;
        fn RegCreateKeyExW(
            h_key: Hkey,
            lp_sub_key: *const u16,
            reserved: u32,
            lp_class: *const u16,
            dw_options: u32,
            sam_desired: u32,
            lp_security_attributes: *const c_void,
            phk_result: *mut Hkey,
            lpdw_disposition: *mut u32,
        ) -> i32;
        fn RegQueryValueExW(
            h_key: Hkey,
            lp_value_name: *const u16,
            lp_reserved: *const u32,
            lp_type: *mut u32,
            lp_data: *mut u8,
            lpcb_data: *mut u32,
        ) -> i32;
        fn RegSetValueExW(
            h_key: Hkey,
            lp_value_name: *const u16,
            reserved: u32,
            dw_type: u32,
            lp_data: *const u8,
            cb_data: u32,
        ) -> i32;
        fn RegDeleteValueW(h_key: Hkey, lp_value_name: *const u16) -> i32;
        #[cfg(test)]
        fn RegDeleteKeyW(h_key: Hkey, lp_sub_key: *const u16) -> i32;
        fn RegCloseKey(h_key: Hkey) -> i32;
    }

    struct RegKey(Hkey);

    impl Drop for RegKey {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: `self.0` is an open registry key handle returned by `RegOpenKeyExW` or `RegCreateKeyExW`.
                unsafe {
                    RegCloseKey(self.0);
                }
            }
        }
    }

    fn to_wide(s: &str) -> Vec<u16> {
        std::ffi::OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    pub(in super::super) fn read_value_in(
        subkey: &str,
        value_name: &str,
    ) -> io::Result<Option<String>> {
        let subkey_w = to_wide(subkey);
        let mut raw_key: Hkey = ptr::null_mut();
        // SAFETY: `subkey_w` is NUL-terminated UTF-16; `raw_key` receives the opened handle.
        let status = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                subkey_w.as_ptr(),
                0,
                KEY_QUERY_VALUE,
                &mut raw_key,
            )
        };
        if status == ERROR_FILE_NOT_FOUND {
            return Ok(None);
        }
        if status != ERROR_SUCCESS {
            return Err(io::Error::from_raw_os_error(status));
        }
        let key = RegKey(raw_key);

        let name_w = to_wide(value_name);
        let mut data_type: u32 = 0;
        let mut data_len: u32 = 0;
        // SAFETY: `key.0` is valid, `name_w` is NUL-terminated UTF-16, and passing null `lp_data`
        // queries the value's existence, type, and byte length without writing a buffer.
        let q_status = unsafe {
            RegQueryValueExW(
                key.0,
                name_w.as_ptr(),
                ptr::null(),
                &mut data_type,
                ptr::null_mut(),
                &mut data_len,
            )
        };
        if q_status == ERROR_FILE_NOT_FOUND {
            return Ok(None);
        }
        if q_status != ERROR_SUCCESS {
            return Err(io::Error::from_raw_os_error(q_status));
        }
        if (data_type != REG_SZ && data_type != REG_EXPAND_SZ) || data_len <= 2 {
            return Ok(None);
        }

        let u16_cap = super::validate_reg_value_len(data_len)?;
        let mut buf = vec![0u16; u16_cap];
        let mut actual_len = u32::try_from(buf.len() * std::mem::size_of::<u16>())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "registry value too large"))?;
        // SAFETY: `key.0` is valid and `buf` holds at least `actual_len` bytes for UTF-16 data.
        let r_status = unsafe {
            RegQueryValueExW(
                key.0,
                name_w.as_ptr(),
                ptr::null(),
                &mut data_type,
                buf.as_mut_ptr().cast::<u8>(),
                &mut actual_len,
            )
        };
        if r_status == ERROR_FILE_NOT_FOUND {
            return Ok(None);
        }
        if r_status != ERROR_SUCCESS {
            return Err(io::Error::from_raw_os_error(r_status));
        }
        let u16_len = (actual_len as usize / std::mem::size_of::<u16>()).min(buf.len());
        let slice = &buf[..u16_len];
        let trimmed_end = slice.iter().rposition(|&c| c != 0).map_or(0, |idx| idx + 1);
        if trimmed_end == 0 {
            return Ok(None);
        }
        String::from_utf16(&slice[..trimmed_end])
            .map(Some)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }

    pub(in super::super) fn is_enabled_in(subkey: &str, value_name: &str) -> io::Result<bool> {
        Ok(read_value_in(subkey, value_name)?.is_some())
    }

    pub(in super::super) fn matches_in(
        subkey: &str,
        value_name: &str,
        exe: &Path,
        args: &[String],
    ) -> io::Result<bool> {
        let expected = format_windows_run_command(exe, args);
        Ok(read_value_in(subkey, value_name)?.is_some_and(|actual| actual == expected))
    }

    pub(in super::super) fn enable_in(
        subkey: &str,
        value_name: &str,
        exe: &Path,
        args: &[String],
    ) -> io::Result<()> {
        let subkey_w = to_wide(subkey);
        let mut raw_key: Hkey = ptr::null_mut();
        // SAFETY: `subkey_w` is NUL-terminated UTF-16; optional pointers are null.
        let status = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                subkey_w.as_ptr(),
                0,
                ptr::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_SET_VALUE,
                ptr::null(),
                &mut raw_key,
                ptr::null_mut(),
            )
        };
        if status != ERROR_SUCCESS {
            return Err(io::Error::from_raw_os_error(status));
        }
        let key = RegKey(raw_key);

        let command = format_windows_run_command(exe, args);
        let name_w = to_wide(value_name);
        let data_w = to_wide(&command);
        let cb_data = u32::try_from(data_w.len() * std::mem::size_of::<u16>()).map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidInput, "autostart command too long")
        })?;
        // SAFETY: `key.0` is valid; `name_w` and `data_w` are NUL-terminated UTF-16 buffers
        // whose exact byte length is passed in `cb_data`.
        let set_status = unsafe {
            RegSetValueExW(
                key.0,
                name_w.as_ptr(),
                0,
                REG_SZ,
                data_w.as_ptr().cast::<u8>(),
                cb_data,
            )
        };
        if set_status != ERROR_SUCCESS {
            return Err(io::Error::from_raw_os_error(set_status));
        }
        Ok(())
    }

    pub(in super::super) fn disable_in(subkey: &str, value_name: &str) -> io::Result<()> {
        let subkey_w = to_wide(subkey);
        let mut raw_key: Hkey = ptr::null_mut();
        // SAFETY: `subkey_w` is NUL-terminated UTF-16; `raw_key` receives the opened handle.
        let status = unsafe {
            RegOpenKeyExW(
                HKEY_CURRENT_USER,
                subkey_w.as_ptr(),
                0,
                KEY_SET_VALUE,
                &mut raw_key,
            )
        };
        if status == ERROR_FILE_NOT_FOUND {
            return Ok(());
        }
        if status != ERROR_SUCCESS {
            return Err(io::Error::from_raw_os_error(status));
        }
        let key = RegKey(raw_key);

        let name_w = to_wide(value_name);
        // SAFETY: `key.0` is valid and `name_w` is NUL-terminated UTF-16.
        let del_status = unsafe { RegDeleteValueW(key.0, name_w.as_ptr()) };
        if del_status == ERROR_SUCCESS || del_status == ERROR_FILE_NOT_FOUND {
            Ok(())
        } else {
            Err(io::Error::from_raw_os_error(del_status))
        }
    }

    #[cfg(test)]
    pub(in super::super) fn delete_test_subkey(subkey: &str) {
        let subkey_w = to_wide(subkey);
        // SAFETY: `subkey_w` is NUL-terminated UTF-16; test-only cleanup of a temporary subkey.
        unsafe {
            let _ = RegDeleteKeyW(HKEY_CURRENT_USER, subkey_w.as_ptr());
        }
    }
}

#[cfg(target_os = "windows")]
pub(super) fn platform_is_enabled(app_name: &str) -> io::Result<bool> {
    win::is_enabled_in(win::RUN_SUBKEY, app_name)
}

#[cfg(target_os = "windows")]
pub(super) fn platform_matches(app_name: &str, exe: &Path, args: &[String]) -> io::Result<bool> {
    win::matches_in(win::RUN_SUBKEY, app_name, exe, args)
}

#[cfg(target_os = "windows")]
pub(super) fn platform_enable(app_name: &str, exe: &Path, args: &[String]) -> io::Result<()> {
    win::enable_in(win::RUN_SUBKEY, app_name, exe, args)
}

#[cfg(target_os = "windows")]
pub(super) fn platform_disable(app_name: &str) -> io::Result<()> {
    win::disable_in(win::RUN_SUBKEY, app_name)
}

#[cfg(target_os = "macos")]
fn macos_plist_path(app_name: &str) -> io::Result<(String, PathBuf)> {
    let home = std::env::var_os("HOME").ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "HOME environment variable is not set",
        )
    })?;
    let label = macos_launch_agent_label(app_name);
    let path = PathBuf::from(home)
        .join("Library")
        .join("LaunchAgents")
        .join(format!("{label}.plist"));
    Ok((label, path))
}

#[cfg(target_os = "macos")]
pub(super) fn platform_is_enabled(app_name: &str) -> io::Result<bool> {
    let (_, path) = macos_plist_path(app_name)?;
    Ok(path.is_file())
}

#[cfg(target_os = "macos")]
pub(super) fn platform_matches(app_name: &str, exe: &Path, args: &[String]) -> io::Result<bool> {
    let (label, path) = macos_plist_path(app_name)?;
    match std::fs::read_to_string(path) {
        Ok(actual) => Ok(actual == render_macos_plist(&label, exe, args)),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(err) => Err(err),
    }
}

#[cfg(target_os = "macos")]
pub(super) fn platform_enable(app_name: &str, exe: &Path, args: &[String]) -> io::Result<()> {
    let (label, path) = macos_plist_path(app_name)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let content = render_macos_plist(&label, exe, args);
    std::fs::write(path, content)
}

#[cfg(target_os = "macos")]
pub(super) fn platform_disable(app_name: &str) -> io::Result<()> {
    let (_, path) = macos_plist_path(app_name)?;
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err),
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
fn linux_desktop_entry_path(app_name: &str) -> io::Result<PathBuf> {
    let config_dir = match std::env::var_os("XDG_CONFIG_HOME") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => {
            let home = std::env::var_os("HOME").ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    "neither XDG_CONFIG_HOME nor HOME environment variable is set",
                )
            })?;
            PathBuf::from(home).join(".config")
        }
    };
    let stem = sanitize_identifier(app_name).to_ascii_lowercase();
    Ok(config_dir.join("autostart").join(format!("{stem}.desktop")))
}

#[cfg(all(unix, not(target_os = "macos")))]
pub(super) fn platform_is_enabled(app_name: &str) -> io::Result<bool> {
    let path = linux_desktop_entry_path(app_name)?;
    Ok(path.is_file())
}

#[cfg(all(unix, not(target_os = "macos")))]
pub(super) fn platform_matches(app_name: &str, exe: &Path, args: &[String]) -> io::Result<bool> {
    let path = linux_desktop_entry_path(app_name)?;
    match std::fs::read_to_string(path) {
        Ok(actual) => Ok(actual == render_linux_desktop_entry(app_name, exe, args)),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(err) => Err(err),
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
pub(super) fn platform_enable(app_name: &str, exe: &Path, args: &[String]) -> io::Result<()> {
    let path = linux_desktop_entry_path(app_name)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let content = render_linux_desktop_entry(app_name, exe, args);
    std::fs::write(path, content)
}

#[cfg(all(unix, not(target_os = "macos")))]
pub(super) fn platform_disable(app_name: &str) -> io::Result<()> {
    let path = linux_desktop_entry_path(app_name)?;
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err),
    }
}

#[cfg(not(any(target_os = "windows", unix)))]
pub(super) fn platform_is_enabled(_app_name: &str) -> io::Result<bool> {
    Ok(false)
}

#[cfg(not(any(target_os = "windows", unix)))]
pub(super) fn platform_matches(_app_name: &str, _exe: &Path, _args: &[String]) -> io::Result<bool> {
    Ok(false)
}

#[cfg(not(any(target_os = "windows", unix)))]
pub(super) fn platform_enable(_app_name: &str, _exe: &Path, _args: &[String]) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "autostart is not supported on this platform",
    ))
}

#[cfg(not(any(target_os = "windows", unix)))]
pub(super) fn platform_disable(_app_name: &str) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caps_registry_value_allocation_at_64_kib() {
        assert_eq!(validate_reg_value_len(4).unwrap(), 2);
        assert_eq!(validate_reg_value_len(5).unwrap(), 3);
        assert_eq!(
            validate_reg_value_len(MAX_REG_VALUE_BYTES).unwrap(),
            (MAX_REG_VALUE_BYTES as usize) / 2
        );
        let err = validate_reg_value_len(MAX_REG_VALUE_BYTES + 1).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        let err_max = validate_reg_value_len(u32::MAX).unwrap_err();
        assert_eq!(err_max.kind(), io::ErrorKind::InvalidData);
    }
}
