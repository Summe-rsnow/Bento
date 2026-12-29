//! Platform-specific command quoting, identifier sanitization, and manifest rendering.

use std::io;
#[cfg(any(
    target_os = "windows",
    target_os = "macos",
    all(unix, not(target_os = "macos")),
    test
))]
use std::path::Path;

pub(super) fn validate_app_name(raw: &str) -> io::Result<&str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "autostart app_name cannot be empty",
        ));
    }
    if trimmed.contains(['\0', '/', '\\', '\r', '\n']) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "autostart app_name contains invalid characters",
        ));
    }
    Ok(trimmed)
}

pub(super) fn validate_args(args: &[String]) -> io::Result<()> {
    for arg in args {
        if arg.contains(['\0', '\r', '\n']) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "autostart arg contains control characters (NUL/CR/LF)",
            ));
        }
    }
    Ok(())
}

/// Strips Windows extended-length path prefixes (`\\?\` / `\\?\UNC\`) that Explorer's
/// `Run` key launcher does not accept cleanly.
#[cfg(any(target_os = "windows", test))]
pub(super) fn strip_windows_verbatim_prefix(raw: &str) -> String {
    if let Some(unc) = raw.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{unc}")
    } else if let Some(rest) = raw.strip_prefix(r"\\?\") {
        rest.to_owned()
    } else {
        raw.to_owned()
    }
}

/// Quotes a single Windows command-line token following `CommandLineToArgvW` rules.
#[cfg(any(target_os = "windows", test))]
pub(super) fn quote_windows_arg(arg: &str, always_quote: bool) -> String {
    let needs_quotes = always_quote
        || arg.is_empty()
        || arg
            .chars()
            .any(|c| matches!(c, ' ' | '\t' | '\n' | '\r' | '"'));
    if !needs_quotes {
        return arg.to_owned();
    }

    let mut out = String::with_capacity(arg.len() + 2);
    out.push('"');
    let mut backslashes = 0usize;
    for ch in arg.chars() {
        match ch {
            '\\' => {
                backslashes += 1;
            }
            '"' => {
                for _ in 0..(backslashes * 2 + 1) {
                    out.push('\\');
                }
                backslashes = 0;
                out.push('"');
            }
            _ => {
                for _ in 0..backslashes {
                    out.push('\\');
                }
                backslashes = 0;
                out.push(ch);
            }
        }
    }
    for _ in 0..(backslashes * 2) {
        out.push('\\');
    }
    out.push('"');
    out
}

/// Formats a Windows `HKCU\...\Run` command string with the executable always quoted
/// and any arguments safely escaped.
#[cfg(any(target_os = "windows", test))]
pub(super) fn format_windows_run_command(exe: &Path, args: &[String]) -> String {
    let exe_str = strip_windows_verbatim_prefix(&exe.to_string_lossy());
    let mut out = quote_windows_arg(&exe_str, true);
    for arg in args {
        out.push(' ');
        out.push_str(&quote_windows_arg(arg, false));
    }
    out
}

/// Sanitizes an application name into a safe filename/identifier stem (`[A-Za-z0-9._-]`).
#[cfg(any(not(target_os = "windows"), test))]
pub(super) fn sanitize_identifier(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut prev_dash = false;
    for ch in name.trim().chars() {
        if ch.is_ascii_alphanumeric() || ch == '.' || ch == '_' || ch == '-' {
            out.push(ch);
            prev_dash = false;
        } else if !prev_dash {
            out.push('-');
            prev_dash = true;
        }
    }
    let trimmed = out.trim_matches(['-', '.']);
    if trimmed.is_empty() {
        "app".to_owned()
    } else {
        trimmed.to_owned()
    }
}

/// Derives the macOS LaunchAgent label for `app_name`.
///
/// Reverse-DNS names containing `.` are preserved (sanitized); plain names become
/// `com.bento.<lowercase_sanitized>`.
#[cfg(any(target_os = "macos", test))]
pub(super) fn macos_launch_agent_label(app_name: &str) -> String {
    let sanitized = sanitize_identifier(app_name);
    if sanitized.contains('.') {
        sanitized
    } else {
        format!("com.bento.{}", sanitized.to_ascii_lowercase())
    }
}

#[cfg(any(target_os = "macos", test))]
pub(super) fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Renders a macOS `LaunchAgents` `.plist` file for `label`, `exe`, and `args`.
#[cfg(any(target_os = "macos", test))]
pub(super) fn render_macos_plist(label: &str, exe: &Path, args: &[String]) -> String {
    let mut program_args = String::new();
    program_args.push_str(&format!(
        "        <string>{}</string>\n",
        xml_escape(&exe.to_string_lossy())
    ));
    for arg in args {
        program_args.push_str(&format!("        <string>{}</string>\n", xml_escape(arg)));
    }

    format!(
        concat!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
            "<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n",
            "<plist version=\"1.0\">\n",
            "<dict>\n",
            "    <key>Label</key>\n",
            "    <string>{label}</string>\n",
            "    <key>ProgramArguments</key>\n",
            "    <array>\n",
            "{program_args}",
            "    </array>\n",
            "    <key>RunAtLoad</key>\n",
            "    <true/>\n",
            "</dict>\n",
            "</plist>\n",
        ),
        label = xml_escape(label),
        program_args = program_args,
    )
}

#[cfg(any(all(unix, not(target_os = "macos")), test))]
pub(super) fn quote_desktop_exec_arg(arg: &str) -> String {
    // Per FreeDesktop Desktop Entry Spec: double-quote if empty or containing reserved chars,
    // escaping `"`, `` ` ``, `$`, `\` with a backslash and `%` as `%%`.
    let needs_quotes = arg.is_empty()
        || arg.chars().any(|c| {
            matches!(
                c,
                ' ' | '\t'
                    | '"'
                    | '\''
                    | '\\'
                    | '>'
                    | '<'
                    | '~'
                    | '|'
                    | '&'
                    | ';'
                    | '$'
                    | '*'
                    | '?'
                    | '#'
                    | '('
                    | ')'
                    | '`'
            )
        });

    let mut out = String::with_capacity(arg.len() + 2);
    if needs_quotes {
        out.push('"');
    }
    for ch in arg.chars() {
        match ch {
            '\0' | '\r' | '\n' => {}
            '"' | '`' | '$' | '\\' => {
                out.push('\\');
                out.push(ch);
            }
            '%' => out.push_str("%%"),
            _ => out.push(ch),
        }
    }
    if needs_quotes {
        out.push('"');
    }
    out
}

/// Renders an XDG autostart `.desktop` entry for `app_name`, `exe`, and `args`.
#[cfg(any(all(unix, not(target_os = "macos")), test))]
pub(super) fn render_linux_desktop_entry(app_name: &str, exe: &Path, args: &[String]) -> String {
    let mut exec = quote_desktop_exec_arg(&exe.to_string_lossy());
    for arg in args {
        exec.push(' ');
        exec.push_str(&quote_desktop_exec_arg(arg));
    }
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Version=1.0\n\
         Name={app_name}\n\
         Exec={exec}\n\
         X-GNOME-Autostart-enabled=true\n"
    )
}
