//! Shortcut syntax validation, platform formatting, and live `KeyEvent` normalization.

use std::fmt;

use nsh_core::keymap::{Keystroke, apple_keys};
use nsh_core::platform::Os;
use nsh_core::prelude::KeyEvent;

/// Validation failure returned by [`validate_desktop_shortcut`] without panicking.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShortcutValidationError {
    Empty,
    InvalidSyntax {
        shortcut: String,
        reason: String,
    },
    Reserved {
        shortcut: String,
        reason: &'static str,
    },
}

impl fmt::Display for ShortcutValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "shortcut cannot be empty"),
            Self::InvalidSyntax { shortcut, reason } => {
                write!(f, "invalid shortcut `{shortcut}`: {reason}")
            }
            Self::Reserved { shortcut, reason } => {
                write!(f, "reserved OS shortcut `{shortcut}` ({reason})")
            }
        }
    }
}

impl std::error::Error for ShortcutValidationError {}

/// Validates `raw` against `Keystroke::parse` and OS-reserved rules (`Keystroke::reserved`),
/// rejecting reserved strokes like `F11` (Win/Linux/Android) or `Cmd+Q` without panicking.
pub fn validate_desktop_shortcut(
    raw: &str,
    os: Os,
) -> Result<(String, Keystroke), ShortcutValidationError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ShortcutValidationError::Empty);
    }
    let normalized = trimmed.to_ascii_lowercase();
    let parsed = Keystroke::parse(&normalized, os).map_err(|err| {
        ShortcutValidationError::InvalidSyntax {
            shortcut: trimmed.to_owned(),
            reason: err.to_string(),
        }
    })?;
    if let Some(reason) = parsed.reserved(os) {
        return Err(ShortcutValidationError::Reserved {
            shortcut: trimmed.to_owned(),
            reason,
        });
    }
    Ok((normalized, parsed))
}

/// Formats a shortcut string using NSH's platform conventions (`Ctrl+...` vs `⌘...`).
pub fn format_shortcut_label(raw: &str, os: Os) -> Option<String> {
    let (_, stroke) = validate_desktop_shortcut(raw, os).ok()?;
    Some(stroke.label(os, apple_keys(os, false)))
}

/// Converts a live [`KeyEvent`] into a normalized Bento shortcut string (e.g. `"mod+f"`,
/// `"alt+enter"`), ignoring standalone modifier presses, auto-repeats, and active IME
/// composition (`ISSUE-004`).
pub fn shortcut_from_key_event(ev: &KeyEvent, os: Os) -> Option<String> {
    if ev.repeat || ev.is_composing || ev.modifiers.alt_graph {
        return None;
    }
    let key_token = normalize_key_token(ev.key.as_str(), ev.code.as_str())?;
    let mut parts: Vec<&'static str> = Vec::with_capacity(5);
    let primary_mod = if os == Os::MacOs {
        ev.modifiers.cmd
    } else {
        ev.modifiers.ctrl
    };
    if primary_mod {
        parts.push("mod");
    }
    if os == Os::MacOs && ev.modifiers.ctrl {
        parts.push("ctrl");
    }
    if ev.modifiers.alt {
        parts.push("alt");
    }
    if ev.modifiers.shift {
        parts.push("shift");
    }
    if os != Os::MacOs && ev.modifiers.cmd {
        parts.push("super");
    }
    // Require at least one non-shift modifier or a function/navigation key so plain typing
    // isn't accidentally captured unless explicitly intended (function keys F1..F24 allowed bare).
    let is_fn_key = key_token.starts_with('f') && key_token[1..].parse::<u8>().is_ok();
    if parts.is_empty() && !is_fn_key {
        return None;
    }
    if !parts.is_empty() && parts.iter().all(|p| *p == "shift") {
        return None;
    }
    let joined = if parts.is_empty() {
        key_token
    } else {
        format!("{}+{}", parts.join("+"), key_token)
    };
    Some(joined)
}

fn normalize_key_token(key: &str, code: &str) -> Option<String> {
    let k = key.trim();
    match k {
        "" | "Unidentified" | "Control" | "Shift" | "Alt" | "Meta" | "Super" | "OS"
        | "AltGraph" | "CapsLock" | "NumLock" | "ScrollLock" => return None,
        _ => {}
    }
    let lower = k.to_ascii_lowercase();
    let mapped = match lower.as_str() {
        " " | "space" | "spacebar" => "space".to_owned(),
        "enter" | "return" => "enter".to_owned(),
        "escape" | "esc" => "escape".to_owned(),
        "tab" => "tab".to_owned(),
        "backspace" => "backspace".to_owned(),
        "delete" | "del" => "delete".to_owned(),
        "insert" => "insert".to_owned(),
        "arrowup" | "up" => "up".to_owned(),
        "arrowdown" | "down" => "down".to_owned(),
        "arrowleft" | "left" => "left".to_owned(),
        "arrowright" | "right" => "right".to_owned(),
        "home" => "home".to_owned(),
        "end" => "end".to_owned(),
        "pageup" => "pageup".to_owned(),
        "pagedown" => "pagedown".to_owned(),
        _ if lower.starts_with('f')
            && lower[1..]
                .parse::<u8>()
                .is_ok_and(|n| (1..=24).contains(&n)) =>
        {
            lower
        }
        _ => {
            // If Shift modified a symbol/letter (e.g. "F" or "?" from Shift+/), check `code` first
            // for physical key identity on US layout.
            if let Some(from_code) = token_from_code(code) {
                from_code
            } else if k.chars().count() == 1 {
                let ch = k.chars().next()?;
                if ch.is_ascii_graphic() {
                    ch.to_ascii_lowercase().to_string()
                } else {
                    return None;
                }
            } else {
                return None;
            }
        }
    };
    Some(mapped)
}

fn token_from_code(code: &str) -> Option<String> {
    if let Some(letter) = code.strip_prefix("Key")
        && letter.len() == 1
        && letter.bytes().all(|b| b.is_ascii_alphabetic())
    {
        return Some(letter.to_ascii_lowercase());
    }
    if let Some(digit) = code.strip_prefix("Digit")
        && digit.len() == 1
        && digit.bytes().all(|b| b.is_ascii_digit())
    {
        return Some(digit.to_owned());
    }
    Some(
        match code {
            "Comma" => ",",
            "Period" => ".",
            "Slash" => "/",
            "Semicolon" => ";",
            "Quote" => "'",
            "BracketLeft" => "[",
            "BracketRight" => "]",
            "Backslash" => "\\",
            "Minus" => "-",
            "Equal" => "=",
            "Backquote" => "`",
            _ => return None,
        }
        .to_owned(),
    )
}
