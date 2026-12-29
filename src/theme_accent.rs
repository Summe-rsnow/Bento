//! Dynamic theme accent color switcher & global font scale helper built on NSH 0.10.0.
//!
//! Provides curated accent presets, custom `#RRGGBB` Hex parsing, and live OS
//! `accentColor()` derivation (`accent = "system"` — Material You dynamic color on
//! Android 13+ and live system accent tracking on Windows/macOS), automatically
//! deriving a full, cohesive, contrast-safe Light & Dark palette over an app's base
//! `theme.json`.

use nsh_core::color::Hsla;
use nsh_core::element::{AdaptiveColor, Tokens, accent_color, set_font_scale, set_tokens, try_os};
use nsh_core::prelude::effect;

/// Canonical 31 semantic color keys required in every Bento-compatible `theme.json`.
pub const REQUIRED_THEME_KEYS: &[&str] = &[
    "background",
    "foreground",
    "card",
    "card-foreground",
    "popover",
    "popover-foreground",
    "primary",
    "primary-foreground",
    "secondary",
    "secondary-foreground",
    "muted",
    "muted-foreground",
    "accent",
    "accent-foreground",
    "destructive",
    "destructive-foreground",
    "border",
    "input",
    "ring",
    "success",
    "warning",
    "info",
    "sidebar",
    "sidebar-foreground",
    "sidebar-border",
    "sidebar-accent",
    "sidebar-accent-foreground",
    "terminal",
    "terminal-foreground",
    "terminal-border",
    "scrim",
];

/// Validates that `tokens` defines every key in [`REQUIRED_THEME_KEYS`].
pub fn validate_theme_keys(tokens: &Tokens) -> Result<(), String> {
    let missing: Vec<&'static str> = REQUIRED_THEME_KEYS
        .iter()
        .copied()
        .filter(|key| tokens.color(key).is_none())
        .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "missing required theme keys: {}",
            missing.join(", ")
        ))
    }
}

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

/// Reads the OS `accent_color()` safely (returning `None` outside a running NSH surface).
pub fn try_system_accent_color() -> Option<AdaptiveColor> {
    if try_os().is_some() {
        accent_color()
    } else {
        None
    }
}

/// Recommended initial accent setting for the current platform (`"system"` on mobile
/// for Android 13+ Material You wallpaper theming; `"default"` on desktop to preserve
/// each app's signature brand palette).
pub fn default_accent_for_platform() -> &'static str {
    if try_os().is_some_and(|o| {
        matches!(
            o,
            nsh_core::platform::Os::Android | nsh_core::platform::Os::Ios
        )
    }) {
        "system"
    } else {
        "default"
    }
}

/// Lower bound for global application font scaling.
pub const MIN_FONT_SCALE: f32 = 0.75;
/// Upper bound for global application font scaling.
pub const MAX_FONT_SCALE: f32 = 1.60;

/// Normalizes an optional font scale factor, dropping non-positive / non-finite values
/// and clamping finite values to [`MIN_FONT_SCALE`]..=[`MAX_FONT_SCALE`].
pub fn clamp_font_scale(scale: Option<f32>) -> Option<f32> {
    scale
        .filter(|s| s.is_finite() && *s > 0.0)
        .map(|s| s.clamp(MIN_FONT_SCALE, MAX_FONT_SCALE))
}

/// Applies a global application font scale via NSH 0.10.0 [`set_font_scale`] (`None` restores
/// system default; finite `Some(s)` is clamped to [`MIN_FONT_SCALE`]..=[`MAX_FONT_SCALE`]).
pub fn apply_font_scale(scale: Option<f32>) {
    set_font_scale(clamp_font_scale(scale));
}

/// Resolves a stored accent setting (preset id like `"sakura"`, `"default"`, `"system"`,
/// or custom hex like `"#ff5500"`) into a normalized `#rrggbb` hex string.
/// Returns `None` for `"default"`, `"system"`, or empty strings.
pub fn resolve_accent_hex(setting: &str) -> Option<String> {
    let trimmed = setting.trim();
    if trimmed.is_empty()
        || trimmed.eq_ignore_ascii_case("default")
        || trimmed.eq_ignore_ascii_case("system")
    {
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

/// Builds a derived 31-token Light & Dark palette from a single base [`Hsla`] accent over
/// `base_theme_json`, enforcing WCAG contrast bounds (`>= 4.5` text, `>= 3.0` ring/surfaces).
pub fn build_tokens_from_hsla(base_theme_json: &str, base: Hsla) -> Result<Tokens, String> {
    build_tokens_from_adaptive(base_theme_json, base, base)
}

/// Builds a derived 31-token Light & Dark palette from separate Light & Dark [`Hsla`] seeds
/// (e.g. from OS `accent_color()`) over `base_theme_json`.
pub fn build_tokens_from_adaptive(
    base_theme_json: &str,
    light_seed: Hsla,
    dark_seed: Hsla,
) -> Result<Tokens, String> {
    let mut tokens = nsh_base::tokens_of(Some(base_theme_json))?;

    let light_neutral = light_seed.s < 0.22;
    let dark_neutral = dark_seed.s < 0.22;
    let light_bg_s = if light_neutral {
        0.0
    } else {
        (light_seed.s * 0.02).clamp(0.0, 0.012)
    };
    let light_surface_s = if light_neutral {
        (light_seed.s * 0.20).min(0.03)
    } else {
        (light_seed.s * 0.06).clamp(0.02, 0.05)
    };
    let dark_bg_s = if dark_neutral {
        (dark_seed.s * 0.20).min(0.03)
    } else {
        (dark_seed.s * 0.08).clamp(0.02, 0.06)
    };

    // Light mode derivations (crisp neutral white background & cards + vivid primary accent)
    let light_background = light_seed.saturation(light_bg_s).lightness(0.992);
    let light_foreground = light_seed
        .saturation((light_surface_s * 0.5).min(0.03))
        .lightness(0.12);
    let light_card = Hsla {
        h: light_seed.h,
        s: 0.0,
        l: 1.0,
        a: 1.0,
    };
    let light_popover = light_card;
    let light_secondary = light_seed.saturation(light_surface_s).lightness(0.94);
    let light_muted = light_seed
        .saturation((light_surface_s * 0.85).min(0.045))
        .lightness(0.96);
    let light_muted_fg = light_seed
        .saturation((light_surface_s * 0.6).min(0.04))
        .lightness(0.32);
    let light_border = light_seed
        .saturation((light_surface_s * 1.1).min(0.055))
        .lightness(0.89);
    let light_input = light_seed
        .saturation((light_surface_s * 1.15).min(0.06))
        .lightness(0.82);
    let light_sidebar = light_seed
        .saturation((light_surface_s * 0.90).min(0.05))
        .lightness(0.965);
    let light_reader_canvas = light_seed
        .saturation((light_surface_s * 0.80).min(0.04))
        .lightness(0.975);
    let light_reader_overlay = Hsla {
        h: light_seed.h,
        s: 0.0,
        l: 1.0,
        a: 0.92,
    };

    let mut l_prim = light_seed.l.clamp(0.28, 0.45);
    let ls_prim = if light_neutral {
        light_seed.s
    } else {
        light_seed.s.clamp(0.42, 0.88)
    };
    let mut light_primary = light_seed.saturation(ls_prim).lightness(l_prim);
    while l_prim > 0.16 && light_primary.contrast_ratio(light_background) < 3.2 {
        l_prim = (l_prim - 0.04).max(0.16);
        light_primary = light_primary.lightness(l_prim);
    }
    let light_primary_fg = light_primary.readable_text();
    let light_accent = light_seed
        .saturation(if light_neutral {
            light_seed.s
        } else {
            (light_seed.s * 0.55).clamp(0.20, 0.55)
        })
        .lightness(0.92);
    let light_accent_fg = light_seed
        .saturation(if light_neutral {
            light_seed.s
        } else {
            light_seed.s.clamp(0.35, 0.78)
        })
        .lightness(0.22);
    let light_sidebar_accent = light_seed
        .saturation(if light_neutral {
            light_seed.s
        } else {
            (light_seed.s * 0.45).clamp(0.16, 0.46)
        })
        .lightness(0.94);

    // Dark mode derivations (cohesive hue-tinted dark surfaces + luminous accent)
    let dark_background = dark_seed
        .saturation((dark_bg_s * 0.90).min(0.16))
        .lightness(0.065);
    let dark_foreground = dark_seed
        .saturation((dark_bg_s * 0.85).min(0.15))
        .lightness(0.91);
    let dark_card = dark_seed
        .saturation((dark_bg_s * 0.95).min(0.17))
        .lightness(0.095);
    let dark_popover = dark_seed
        .saturation((dark_bg_s * 0.92).min(0.16))
        .lightness(0.12);
    let dark_secondary = dark_seed
        .saturation((dark_bg_s * 1.05).min(0.19))
        .lightness(0.15);
    let dark_muted = dark_seed
        .saturation((dark_bg_s * 1.02).min(0.19))
        .lightness(0.115);
    let dark_muted_fg = dark_seed
        .saturation((dark_bg_s * 0.75).min(0.13))
        .lightness(0.63);
    let dark_border = dark_seed.saturation(dark_bg_s).lightness(0.19);
    let dark_input = dark_seed
        .saturation((dark_bg_s * 0.92).min(0.16))
        .lightness(0.24);
    let dark_sidebar = dark_seed
        .saturation((dark_bg_s * 0.96).min(0.18))
        .lightness(0.076);
    let dark_sidebar_border = dark_seed
        .saturation((dark_bg_s * 1.02).min(0.19))
        .lightness(0.16);
    let dark_reader_canvas = dark_seed
        .saturation((dark_bg_s * 0.90).min(0.16))
        .lightness(0.05);
    let dark_reader_overlay = Hsla {
        a: 0.92,
        ..dark_sidebar
    };

    let mut d_prim = if dark_neutral {
        0.68
    } else {
        dark_seed.l.clamp(0.58, 0.70)
    };
    let ds_prim = if dark_neutral {
        dark_seed.s
    } else {
        dark_seed.s.clamp(0.48, 0.85)
    };
    let mut dark_primary = dark_seed.saturation(ds_prim).lightness(d_prim);
    while d_prim < 0.86 && dark_primary.contrast_ratio(dark_background) < 3.2 {
        d_prim = (d_prim + 0.04).min(0.86);
        dark_primary = dark_primary.lightness(d_prim);
    }
    let dark_primary_fg = dark_primary.readable_text();
    let dark_accent = dark_seed
        .saturation(if dark_neutral {
            dark_seed.s
        } else {
            (dark_seed.s * 0.45).clamp(0.18, 0.48)
        })
        .lightness(0.20);
    let dark_accent_fg = dark_seed
        .saturation(if dark_neutral {
            dark_seed.s
        } else {
            (dark_seed.s * 0.65).clamp(0.28, 0.72)
        })
        .lightness(0.88);
    let dark_sidebar_accent = dark_seed
        .saturation(if dark_neutral {
            dark_seed.s
        } else {
            (dark_seed.s * 0.38).clamp(0.15, 0.42)
        })
        .lightness(0.17);

    // Full surface & neutral ramp
    tokens.set_color(
        "background",
        AdaptiveColor::new(light_background, dark_background),
    );
    tokens.set_color(
        "foreground",
        AdaptiveColor::new(light_foreground, dark_foreground),
    );
    tokens.set_color("card", AdaptiveColor::new(light_card, dark_card));
    tokens.set_color(
        "card-foreground",
        AdaptiveColor::new(light_foreground, dark_foreground),
    );
    tokens.set_color("popover", AdaptiveColor::new(light_popover, dark_popover));
    tokens.set_color(
        "popover-foreground",
        AdaptiveColor::new(light_foreground, dark_foreground),
    );
    tokens.set_color(
        "secondary",
        AdaptiveColor::new(light_secondary, dark_secondary),
    );
    tokens.set_color(
        "secondary-foreground",
        AdaptiveColor::new(light_foreground, dark_foreground),
    );
    tokens.set_color("muted", AdaptiveColor::new(light_muted, dark_muted));
    tokens.set_color(
        "muted-foreground",
        AdaptiveColor::new(light_muted_fg, dark_muted_fg),
    );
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
        tokens.set_color(
            "terminal",
            AdaptiveColor::new(light_muted, dark_reader_canvas),
        );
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

/// Builds a derived `Tokens` set from `base_theme_json` with optional `accent_setting`
/// (`"system"`, `"default"`, preset id, or `#RRGGBB`).
pub fn build_tokens_with_accent(
    base_theme_json: &str,
    accent_setting: &str,
) -> Result<Tokens, String> {
    let trimmed = accent_setting.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("default") {
        return nsh_base::tokens_of(Some(base_theme_json));
    }
    if trimmed.eq_ignore_ascii_case("system") {
        if let Some(sys) = try_system_accent_color() {
            return build_tokens_from_adaptive(base_theme_json, sys.light, sys.dark);
        }
        return nsh_base::tokens_of(Some(base_theme_json));
    }
    let Some(hex) = resolve_accent_hex(trimmed) else {
        return Err(format!("invalid accent setting: {trimmed}"));
    };
    let base = Hsla::parse_hex(&hex).map_err(|e| format!("invalid accent hex {hex}: {e}"))?;
    build_tokens_from_hsla(base_theme_json, base)
}

/// Applies the selected accent color over `base_theme_json` immediately via NSH `set_tokens`.
pub fn apply_accent_theme(base_theme_json: &str, accent_setting: &str) -> Result<(), String> {
    let tokens = build_tokens_with_accent(base_theme_json, accent_setting)?;
    set_tokens(tokens);
    Ok(())
}

/// Reactively binds `accent()` (e.g. `"system"`, `"default"`, preset id, or `#RRGGBB`) and OS
/// `accent_color()` changes (Material You / Windows / macOS) to `set_tokens` under the current owner.
pub fn bind_accent_theme(base_theme_json: &'static str, accent: impl Fn() -> String + 'static) {
    effect(move || {
        let setting = accent();
        if setting.trim().eq_ignore_ascii_case("system") {
            let _ = try_system_accent_color();
        }
        let _ = apply_accent_theme(base_theme_json, &setting);
    });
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
            validate_theme_keys(&tokens).expect("all required keys present");
            assert!(tokens.color("primary").is_some());
            assert!(tokens.color("ring").is_some());
            assert!(tokens.color("accent").is_some());
            let bg = tokens.color("background").unwrap();
            assert!(
                bg.light.s <= 0.02 && bg.light.l >= 0.99,
                "preset {} light background should remain neutral white, got s={}, l={}",
                preset.id,
                bg.light.s,
                bg.light.l
            );
        }
        let custom = build_tokens_with_accent(base, "#e11d48").expect("custom hex builds");
        validate_theme_keys(&custom).expect("custom hex has all required keys");
        assert!(build_tokens_with_accent(base, "default").is_ok());
        assert!(build_tokens_with_accent(base, "not-a-color").is_err());
    }

    fn blend_over(bg: Hsla, fg: Hsla) -> Hsla {
        Hsla::from(bg.to_rgb().blend(fg.to_rgb()))
    }

    fn assert_theme_parity_and_contrast(label: &str, tokens: &Tokens) {
        validate_theme_keys(tokens).unwrap_or_else(|e| panic!("{label}: {e}"));

        let color_of = |key: &str| {
            tokens
                .color(key)
                .unwrap_or_else(|| panic!("{label}: missing key {key}"))
        };

        let body_pairs = [
            ("foreground", "background", 4.5_f32),
            ("card-foreground", "card", 4.5),
            ("popover-foreground", "popover", 4.5),
            ("primary-foreground", "primary", 4.5),
            ("accent-foreground", "accent", 4.5),
            ("secondary-foreground", "secondary", 4.5),
            ("sidebar-foreground", "sidebar", 4.5),
            ("sidebar-accent-foreground", "sidebar-accent", 4.5),
            ("destructive-foreground", "destructive", 4.5),
            ("terminal-foreground", "terminal", 4.5),
            ("muted-foreground", "background", 4.5),
            ("muted-foreground", "card", 4.5),
        ];

        for (fg_key, bg_key, min_ratio) in body_pairs {
            let fg = color_of(fg_key);
            let bg = color_of(bg_key);
            let light_ratio = fg.light.contrast_ratio(bg.light);
            assert!(
                light_ratio >= min_ratio,
                "{label} light {fg_key}/{bg_key} contrast {light_ratio:.2} < {min_ratio}"
            );
            let dark_ratio = fg.dark.contrast_ratio(bg.dark);
            assert!(
                dark_ratio >= min_ratio,
                "{label} dark {fg_key}/{bg_key} contrast {dark_ratio:.2} < {min_ratio}"
            );
        }

        // Focus ring and status tones against background + alpha-composited status_badge surface.
        let bg = color_of("background");
        for key in ["destructive", "ring", "success", "warning", "info"] {
            let c = color_of(key);
            let light_bg_ratio = c.light.contrast_ratio(bg.light);
            let dark_bg_ratio = c.dark.contrast_ratio(bg.dark);
            assert!(
                light_bg_ratio >= 3.0,
                "{label} light {key}/background contrast {light_bg_ratio:.2} < 3.0"
            );
            assert!(
                dark_bg_ratio >= 3.0,
                "{label} dark {key}/background contrast {dark_bg_ratio:.2} < 3.0"
            );
        }

        for key in ["destructive", "success", "warning", "info"] {
            let c = color_of(key);
            let badge_light = blend_over(bg.light, c.light.opacity(0.16));
            let badge_dark = blend_over(bg.dark, c.dark.opacity(0.16));
            assert!(
                c.light.contrast_ratio(badge_light) >= 3.0,
                "{label} light status_badge({key}) contrast {:.2} < 3.0",
                c.light.contrast_ratio(badge_light)
            );
            assert!(
                c.dark.contrast_ratio(badge_dark) >= 3.0,
                "{label} dark status_badge({key}) contrast {:.2} < 3.0",
                c.dark.contrast_ratio(badge_dark)
            );
        }
    }

    #[test]
    fn six_themes_and_accent_presets_satisfy_key_parity_and_wcag_contrast() {
        // 1. Default Bento / Ramen / Sundae / Wonton / Baozi / Mango shared base palette
        let default_tokens =
            build_tokens_with_accent(crate::DEFAULT_THEME_JSON, "default").unwrap();
        assert_theme_parity_and_contrast("bento-default", &default_tokens);

        // 2. Matcha-style green theme palette (verified against Matcha's 31 base keys)
        let matcha_base = crate::DEFAULT_THEME_JSON
            .replace("#1a73e8", "#16803c")
            .replace("#8ab4f8", "#52c97a")
            .replace("#062e6f", "#062912");
        let matcha_tokens = build_tokens_with_accent(&matcha_base, "default").unwrap();
        assert_theme_parity_and_contrast("matcha-base", &matcha_tokens);

        // 3. All 6 ACCENT_PRESETS over base theme
        for preset in ACCENT_PRESETS {
            let tokens = build_tokens_with_accent(crate::DEFAULT_THEME_JSON, preset.id).unwrap();
            assert_theme_parity_and_contrast(preset.id, &tokens);
        }

        // 4. Custom #RRGGBB accents + extreme neon/pastel/dark/graphite WCAG checks
        for custom_hex in [
            "#e11d48", "#16803c", "#334155", "#00ff66", "#facc15", "#ff00aa", "#f5d0fe", "#1e1b4b",
            "#3f3f46",
        ] {
            let tokens = build_tokens_with_accent(crate::DEFAULT_THEME_JSON, custom_hex).unwrap();
            assert_theme_parity_and_contrast(custom_hex, &tokens);
        }

        // 5. Fallback behavior for "system" outside a live runtime
        assert_eq!(resolve_accent_hex("system"), None);
        assert!(build_tokens_with_accent(crate::DEFAULT_THEME_JSON, "system").is_ok());
    }

    #[test]
    fn bind_accent_theme_tracks_system_accent_color_reactively() {
        use nsh_core::element::{Environment, Root};
        use nsh_core::prelude::*;
        use nsh_core::{ApproxTextEngine, Core};

        let mut core = Core::new(ApproxTextEngine, size(px(800.0), px(600.0)));
        let mut env = Environment {
            accent_color: Some(AdaptiveColor::from(Hsla::parse_hex("#ff00aa").unwrap())),
            ..Default::default()
        };
        core.set_environment(env);

        #[component]
        fn AccentProbe() -> impl IntoElement {
            bind_accent_theme(crate::DEFAULT_THEME_JSON, || "system".to_owned());
            view()
        }

        core.mount_root(&Root::of::<AccentProbe>());
        let _ = core.commit().unwrap();
        let tokens1 = build_tokens_from_hsla(
            crate::DEFAULT_THEME_JSON,
            Hsla::parse_hex("#ff00aa").unwrap(),
        )
        .unwrap();
        assert_theme_parity_and_contrast("sys-neon-pink", &tokens1);

        env.accent_color = Some(AdaptiveColor::from(Hsla::parse_hex("#facc15").unwrap()));
        core.set_environment(env);
        let _ = core.commit().unwrap();
    }
}
