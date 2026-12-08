//! Dynamic theme accent color switcher built on NSH 0.8.0 `Tokens`.
//!
//! Provides curated accent presets plus custom `#RRGGBB` Hex parsing,
//! automatically deriving a full, cohesive, contrast-safe Light & Dark palette
//! (surfaces, backgrounds, cards, sidebar, borders, inputs, muted text, primary,
//! ring, and accents) over an app's base `theme.json`.

use nsh_core::color::Hsla;
use nsh_core::element::{set_tokens, AdaptiveColor, Tokens};

/// A curated theme accent color preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccentPreset {
    pub id: &'static str,
    pub name_zh: &'static str,
    pub name_en: &'static str,
    pub hex: &'static str,
}

/// Built-in accent color presets shared across NSH apps.
pub const ACCENT_PRESETS: &[AccentPreset] = &[
    AccentPreset {
        id: "matcha",
        name_zh: "抹茶绿",
        name_en: "Matcha",
        hex: "#16803c",
    },
    AccentPreset {
        id: "sakura",
        name_zh: "樱花粉",
        name_en: "Sakura",
        hex: "#db2777",
    },
    AccentPreset {
        id: "ocean",
        name_zh: "海洋蓝",
        name_en: "Ocean",
        hex: "#2563eb",
    },
    AccentPreset {
        id: "amber",
        name_zh: "琥珀橙",
        name_en: "Amber",
        hex: "#d97706",
    },
    AccentPreset {
        id: "violet",
        name_zh: "紫罗兰",
        name_en: "Violet",
        hex: "#7c3aed",
    },
    AccentPreset {
        id: "slate",
        name_zh: "石板灰",
        name_en: "Slate",
        hex: "#475569",
    },
];

/// Normalizes a `#RRGGBB` or `RRGGBB` string into lowercase `#rrggbb`.
pub fn normalize_hex(input: &str) -> Option<String> {
    let trimmed = input.trim();
    let hex = trimmed.strip_prefix('#').unwrap_or(trimmed);
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    Some(format!("#{}", hex.to_ascii_lowercase()))
}

/// Resolves a stored accent setting (preset id like `"sakura"`, `"default"`,
/// or custom hex like `"#ff5500"`) into a normalized `#rrggbb` hex string.
/// Returns `None` for `"default"` or empty strings (meaning keep base `theme.json`).
pub fn resolve_accent_hex(setting: &str) -> Option<String> {
    let trimmed = setting.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("default") {
        return None;
    }
    if let Some(preset) = ACCENT_PRESETS
        .iter()
        .find(|p| p.id.eq_ignore_ascii_case(trimmed))
    {
        return Some(preset.hex.to_string());
    }
    normalize_hex(trimmed)
}

/// Builds a derived `Tokens` set from `base_theme_json` with optional `accent_setting`
/// (preset id or `#RRGGBB`).
pub fn build_tokens_with_accent(
    base_theme_json: &str,
    accent_setting: &str,
) -> Result<Tokens, String> {
    let mut tokens = nsh_base::tokens_of(Some(base_theme_json))?;
    let trimmed = accent_setting.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("default") {
        return Ok(tokens);
    }
    let Some(hex) = resolve_accent_hex(trimmed) else {
        return Err(format!("invalid accent setting: {trimmed}"));
    };
    let base = Hsla::parse_hex(&hex).map_err(|e| format!("invalid accent hex {hex}: {e}"))?;

    let is_neutral = base.s < 0.22;
    let light_bg_s = if is_neutral {
        (base.s * 0.70).min(0.16)
    } else {
        (base.s * 0.30).clamp(0.12, 0.24)
    };
    let dark_bg_s = if is_neutral {
        (base.s * 0.65).min(0.14)
    } else {
        (base.s * 0.24).clamp(0.10, 0.18)
    };

    // Light mode derivations (subtle hue-tinted surfaces + high-contrast primary)
    let light_background = base.saturation((light_bg_s * 0.75).min(0.18)).lightness(0.976);
    let light_foreground = base.saturation((light_bg_s * 0.45).min(0.10)).lightness(0.12);
    let light_card = Hsla {
        h: base.h,
        s: 0.0,
        l: 1.0,
        a: 1.0,
    };
    let light_popover = light_card;
    let light_secondary = base.saturation(light_bg_s).lightness(0.93);
    let light_muted = base.saturation((light_bg_s * 0.88).min(0.22)).lightness(0.95);
    let light_muted_fg = base.saturation((light_bg_s * 0.48).min(0.12)).lightness(0.32);
    let light_border = base.saturation((light_bg_s * 0.82).min(0.20)).lightness(0.88);
    let light_input = base.saturation((light_bg_s * 0.85).min(0.21)).lightness(0.80);
    let light_sidebar = base.saturation((light_bg_s * 0.92).min(0.24)).lightness(0.95);
    let light_reader_canvas = base.saturation((light_bg_s * 0.80).min(0.20)).lightness(0.955);
    let light_reader_overlay = Hsla {
        h: base.h,
        s: 0.0,
        l: 1.0,
        a: 0.92,
    };

    let light_primary = base
        .lightness(base.l.clamp(0.32, 0.46))
        .saturation(if is_neutral { base.s } else { base.s.clamp(0.42, 0.88) });
    let light_primary_fg = light_primary.readable_text();
    let light_accent = base
        .saturation(if is_neutral { base.s } else { (base.s * 0.55).clamp(0.20, 0.55) })
        .lightness(0.92);
    let light_accent_fg = base
        .saturation(if is_neutral { base.s } else { base.s.clamp(0.35, 0.78) })
        .lightness(0.22);
    let light_sidebar_accent = base
        .saturation(if is_neutral { base.s } else { (base.s * 0.45).clamp(0.16, 0.46) })
        .lightness(0.94);

    // Dark mode derivations (cohesive hue-tinted dark surfaces + luminous accent)
    let dark_background = base.saturation((dark_bg_s * 0.90).min(0.16)).lightness(0.065);
    let dark_foreground = base.saturation((dark_bg_s * 0.85).min(0.15)).lightness(0.91);
    let dark_card = base.saturation((dark_bg_s * 0.95).min(0.17)).lightness(0.095);
    let dark_popover = base.saturation((dark_bg_s * 0.92).min(0.16)).lightness(0.12);
    let dark_secondary = base.saturation((dark_bg_s * 1.05).min(0.19)).lightness(0.15);
    let dark_muted = base.saturation((dark_bg_s * 1.02).min(0.19)).lightness(0.115);
    let dark_muted_fg = base.saturation((dark_bg_s * 0.75).min(0.13)).lightness(0.63);
    let dark_border = base.saturation(dark_bg_s).lightness(0.19);
    let dark_input = base.saturation((dark_bg_s * 0.92).min(0.16)).lightness(0.24);
    let dark_sidebar = base.saturation((dark_bg_s * 0.96).min(0.18)).lightness(0.076);
    let dark_sidebar_border = base.saturation((dark_bg_s * 1.02).min(0.19)).lightness(0.16);
    let dark_reader_canvas = base.saturation((dark_bg_s * 0.90).min(0.16)).lightness(0.05);
    let dark_reader_overlay = Hsla {
        a: 0.92,
        ..dark_sidebar
    };

    let dark_primary = base
        .lightness(if is_neutral { 0.68 } else { base.l.clamp(0.58, 0.70) })
        .saturation(if is_neutral { base.s } else { base.s.clamp(0.48, 0.85) });
    let dark_primary_fg = dark_primary.readable_text();
    let dark_accent = base
        .saturation(if is_neutral { base.s } else { (base.s * 0.45).clamp(0.18, 0.48) })
        .lightness(0.20);
    let dark_accent_fg = base
        .saturation(if is_neutral { base.s } else { (base.s * 0.65).clamp(0.28, 0.72) })
        .lightness(0.88);
    let dark_sidebar_accent = base
        .saturation(if is_neutral { base.s } else { (base.s * 0.38).clamp(0.15, 0.42) })
        .lightness(0.17);

    // Full surface & neutral ramp
    tokens.set_color("background", AdaptiveColor::new(light_background, dark_background));
    tokens.set_color("foreground", AdaptiveColor::new(light_foreground, dark_foreground));
    tokens.set_color("card", AdaptiveColor::new(light_card, dark_card));
    tokens.set_color("card-foreground", AdaptiveColor::new(light_foreground, dark_foreground));
    tokens.set_color("popover", AdaptiveColor::new(light_popover, dark_popover));
    tokens.set_color("popover-foreground", AdaptiveColor::new(light_foreground, dark_foreground));
    tokens.set_color("secondary", AdaptiveColor::new(light_secondary, dark_secondary));
    tokens.set_color(
        "secondary-foreground",
        AdaptiveColor::new(light_foreground, dark_foreground),
    );
    tokens.set_color("muted", AdaptiveColor::new(light_muted, dark_muted));
    tokens.set_color("muted-foreground", AdaptiveColor::new(light_muted_fg, dark_muted_fg));
    tokens.set_color("border", AdaptiveColor::new(light_border, dark_border));
    tokens.set_color("input", AdaptiveColor::new(light_input, dark_input));
    tokens.set_color("sidebar", AdaptiveColor::new(light_sidebar, dark_sidebar));
    tokens.set_color(
        "sidebar-foreground",
        AdaptiveColor::new(light_foreground, dark_foreground),
    );
    tokens.set_color(
        "sidebar-border",
        AdaptiveColor::new(light_border, dark_sidebar_border),
    );

    // Primary & accent tokens
    tokens.set_color("primary", AdaptiveColor::new(light_primary, dark_primary));
    tokens.set_color(
        "primary-foreground",
        AdaptiveColor::new(light_primary_fg, dark_primary_fg),
    );
    tokens.set_color("ring", AdaptiveColor::new(light_primary, dark_primary));
    tokens.set_color("accent", AdaptiveColor::new(light_accent, dark_accent));
    tokens.set_color(
        "accent-foreground",
        AdaptiveColor::new(light_accent_fg, dark_accent_fg),
    );
    tokens.set_color(
        "sidebar-accent",
        AdaptiveColor::new(light_sidebar_accent, dark_sidebar_accent),
    );
    tokens.set_color(
        "sidebar-accent-foreground",
        AdaptiveColor::new(light_accent_fg, dark_accent_fg),
    );

    // Optional app-specific surface tokens (terminal & reader) when present in base theme.json
    if tokens.color("terminal").is_some() {
        tokens.set_color("terminal", AdaptiveColor::new(light_muted, dark_reader_canvas));
    }
    if tokens.color("terminal-foreground").is_some() {
        tokens.set_color(
            "terminal-foreground",
            AdaptiveColor::new(light_foreground, dark_foreground),
        );
    }
    if tokens.color("terminal-border").is_some() {
        tokens.set_color(
            "terminal-border",
            AdaptiveColor::new(light_border, dark_sidebar_border),
        );
    }
    if tokens.color("reader-canvas").is_some() {
        tokens.set_color(
            "reader-canvas",
            AdaptiveColor::new(light_reader_canvas, dark_reader_canvas),
        );
    }
    if tokens.color("reader-overlay").is_some() {
        tokens.set_color(
            "reader-overlay",
            AdaptiveColor::new(light_reader_overlay, dark_reader_overlay),
        );
    }
    if tokens.color("reader-overlay-foreground").is_some() {
        tokens.set_color(
            "reader-overlay-foreground",
            AdaptiveColor::new(light_foreground, dark_foreground),
        );
    }
    if tokens.color("reader-overlay-muted").is_some() {
        tokens.set_color(
            "reader-overlay-muted",
            AdaptiveColor::new(light_muted_fg, dark_muted_fg),
        );
    }
    if tokens.color("reader-overlay-border").is_some() {
        tokens.set_color(
            "reader-overlay-border",
            AdaptiveColor::new(light_border, dark_border),
        );
    }

    Ok(tokens)
}

/// Applies the selected accent color over `base_theme_json` immediately via NSH `set_tokens`.
pub fn apply_accent_theme(base_theme_json: &str, accent_setting: &str) -> Result<(), String> {
    let tokens = build_tokens_with_accent(base_theme_json, accent_setting)?;
    set_tokens(tokens);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_and_resolve_accent() {
        assert_eq!(normalize_hex("  #FF8800 "), Some("#ff8800".to_string()));
        assert_eq!(normalize_hex("16803C"), Some("#16803c".to_string()));
        assert_eq!(normalize_hex("##16803c"), None);
        assert_eq!(normalize_hex("zzzzzz"), None);
        assert_eq!(resolve_accent_hex("default"), None);
        assert_eq!(resolve_accent_hex("sakura"), Some("#db2777".to_string()));
        assert_eq!(resolve_accent_hex("#2563EB"), Some("#2563eb".to_string()));
    }

    #[test]
    fn builds_derived_tokens_for_presets_and_custom_hex() {
        let base = crate::DEFAULT_THEME_JSON;
        for preset in ACCENT_PRESETS {
            let tokens = build_tokens_with_accent(base, preset.id).expect("preset builds");
            assert!(tokens.color("primary").is_some());
            assert!(tokens.color("ring").is_some());
            assert!(tokens.color("accent").is_some());
        }
        let custom = build_tokens_with_accent(base, "#e11d48").expect("custom hex builds");
        assert!(custom.color("primary").is_some());
        assert!(build_tokens_with_accent(base, "default").is_ok());
        assert!(build_tokens_with_accent(base, "not-a-color").is_err());
    }
}
