//! Crisp 24×24 stroke vector icons auto-loaded from `assets/icons/*.svg` and SVG/image helpers.
//!
//! Consumers can look up any icon by name via [`by_name`] / [`svg_icon_by_name`]
//! (e.g. `svg_icon_by_name("search", 16.0, color)`), or reference the generated
//! `pub const` identifiers (e.g. `SEARCH`, `PLUS`).

use std::sync::OnceLock;

use base64::Engine;
use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

include!(concat!(env!("OUT_DIR"), "/icons_generated.rs"));

/// Embedded Bento family brand mark SVG (`assets/logo-mark.svg`).
pub const BENTO_BRAND_MARK: &str = include_str!("../../assets/logo-mark.svg");

/// Renders a full-color brand mark SVG at `size` points without overriding its authored gradients.
pub fn brand_mark_svg(markup: &'static str, size: f32) -> impl IntoElement {
    svg(ImageSrc::svg_markup(markup)).size(px(size))
}

/// Renders Bento's own full-color vector brand mark at `size` points.
pub fn bento_brand_mark(size: f32) -> impl IntoElement {
    brand_mark_svg(BENTO_BRAND_MARK, size)
}

/// Renders an inline SVG vector icon whose stroke/fill tracks `color`.
pub fn svg_icon(
    markup: &'static str,
    size: f32,
    color: impl Fn() -> AdaptiveColor + 'static,
) -> impl IntoElement {
    svg(ImageSrc::svg_markup(markup))
        .size(px(size))
        .text_color(color)
}

/// Renders a built-in SVG icon looked up by name (e.g. `"plus"`, `"arrow-left"`).
///
/// Falls back to an empty `<svg>` if `name` is unknown (and asserts in debug builds).
pub fn svg_icon_by_name(
    name: &str,
    size: f32,
    color: impl Fn() -> AdaptiveColor + 'static,
) -> impl IntoElement {
    let markup = by_name(name).unwrap_or_else(|| {
        debug_assert!(false, "unknown Bento icon name: {name}");
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"></svg>"#
    });
    svg_icon(markup, size, color)
}

/// Encodes PNG bytes into a `data:image/png;base64,...` [`ImageSrc`] suitable
/// for system tray icons or embedded images.
pub fn png_data_uri(png_bytes: &[u8]) -> ImageSrc {
    let b64 = base64::engine::general_purpose::STANDARD.encode(png_bytes);
    ImageSrc::from(format!("data:image/png;base64,{b64}"))
}

/// Lazily-encoded static PNG tray icon cache eliminating per-app `OnceLock` boilerplate.
pub struct CachedTrayIcon {
    png_bytes: &'static [u8],
    cache: OnceLock<ImageSrc>,
}

impl CachedTrayIcon {
    /// Creates a static tray icon handle from `include_bytes!("...tray-icon.png")`.
    pub const fn new(png_bytes: &'static [u8]) -> Self {
        Self {
            png_bytes,
            cache: OnceLock::new(),
        }
    }

    /// Returns the cached `data:image/png;base64,...` [`ImageSrc`].
    pub fn get(&self) -> ImageSrc {
        self.cache
            .get_or_init(|| png_data_uri(self.png_bytes))
            .clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_icons_are_valid_24x24_svgs_and_resolvable_by_name() {
        assert!(!ALL_ICONS.is_empty(), "assets/icons must contain SVG icons");
        for &(name, markup) in ALL_ICONS {
            assert_eq!(by_name(name), Some(markup), "by_name({name}) mismatch");
            assert_eq!(
                by_name(&name.to_ascii_uppercase().replace('-', "_")),
                Some(markup),
                "case/underscore normalized lookup failed for {name}"
            );
            assert!(
                markup.starts_with(r#"<svg xmlns="http://www.w3.org/2000/svg""#),
                "{name} must start with an <svg> root element"
            );
            assert!(markup.ends_with("</svg>"), "{name} must close </svg>");
            assert!(
                markup.contains(r#"viewBox="0 0 24 24""#),
                "{name} must use 24x24 viewBox"
            );
            let open_end = markup.find('>').expect("opening svg tag end");
            let body = &markup[open_end + 1..markup.len() - "</svg>".len()];
            assert!(!body.trim().is_empty(), "{name} must contain SVG geometry");
        }
        assert_eq!(by_name("plus"), Some(PLUS));
        assert_eq!(by_name("arrow-left"), Some(ARROW_LEFT));
        assert_eq!(by_name("nonexistent-icon"), None);
    }
}
