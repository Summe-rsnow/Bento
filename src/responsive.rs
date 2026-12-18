//! Responsive layout metrics, viewport classes, and safe-area / display-cutout
//! geometry helpers shared across Desktop and Mobile (Android / iOS) NSH apps.

use crate::shell::is_mobile_platform;
use nsh_core::prelude::*;
use serde::{Deserialize, Serialize};

/// Semantic cover card size preset (`Small` / `Large`) replacing fixed 2/3-column mobile caps
/// so wide phones, foldables, and tablets dynamically display more columns when room allows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CardSize {
    /// Dense compact cards (`3` columns on standard phones, `6–9` on tablets).
    #[default]
    Small,
    /// Spacious large cards (`2` columns on standard phones, `4–6` on tablets).
    Large,
}

impl CardSize {
    pub const fn as_key(self) -> &'static str {
        match self {
            Self::Small => "small",
            Self::Large => "large",
        }
    }

    pub fn from_key(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "large" | "big" | "2" => Self::Large,
            _ => Self::Small,
        }
    }
}

/// Effective safe-area insets in logical points, incorporating platform fallbacks
/// for display cutouts (notches / punch-holes), system gesture bars, and modern
/// rounded screen corners (`corner_inset`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SafeInsets {
    /// Top inset below the status bar / notch / camera punch-hole.
    pub top: f32,
    /// Bottom inset above the system gesture indicator / navigation bar.
    pub bottom: f32,
    /// Left inset (non-zero in landscape with a left-side display cutout).
    pub left: f32,
    /// Right inset (non-zero in landscape with a right-side display cutout).
    pub right: f32,
    /// Horizontal inner margin keeping bottom floating bars / status bars
    /// visually concentric and clear of physical rounded display corners.
    pub corner_inset: f32,
}

impl SafeInsets {
    /// Zero insets used on desktop platforms.
    pub const ZERO: Self = Self {
        top: 0.0,
        bottom: 0.0,
        left: 0.0,
        right: 0.0,
        corner_inset: 0.0,
    };

    /// Computes effective safe insets from raw platform insets and mobile flag.
    ///
    /// On mobile devices, applies conservative minimums so notch / punch-hole
    /// cutouts and bottom gesture bars remain protected even on devices or
    /// early frames before the OS reports non-zero insets.
    pub fn compute(
        is_mobile: bool,
        raw_top: f32,
        raw_bottom: f32,
        raw_left: f32,
        raw_right: f32,
    ) -> Self {
        if !is_mobile {
            return Self::ZERO;
        }
        Self {
            top: raw_top.max(36.0),
            bottom: raw_bottom.max(12.0),
            left: raw_left.max(0.0),
            right: raw_right.max(0.0),
            corner_inset: 22.0,
        }
    }

    /// Horizontal inset that avoids both landscape cutouts and rounded corners.
    pub fn horizontal_safe_margin(self, min_margin: f32) -> (f32, f32) {
        (self.left.max(min_margin), self.right.max(min_margin))
    }

    /// Horizontal inset for bottom-anchored chrome (status bars, floating docks,
    /// reader HUDs) that must clear physical display R-corners.
    pub fn bottom_corner_horizontal(self) -> (f32, f32) {
        (
            self.left.max(self.corner_inset),
            self.right.max(self.corner_inset),
        )
    }

    /// Bottom offset for a floating bottom dock capsule above the gesture bar.
    pub fn floating_dock_bottom_offset(self) -> f32 {
        self.bottom + 10.0
    }

    /// Total bottom scroll clearance needed so scrolled content clears a
    /// floating bottom dock capsule without clipping the last row.
    pub fn floating_dock_scroll_clearance(self) -> f32 {
        self.floating_dock_bottom_offset() + 74.0
    }
}

/// Pure calculation for [`bottom_scroll_clearance_or`], usable outside a reactive runtime.
pub(crate) fn bottom_scroll_clearance_for(
    is_mobile: bool,
    insets: SafeInsets,
    desktop_fallback: f32,
) -> f32 {
    if is_mobile {
        insets.floating_dock_scroll_clearance()
    } else {
        desktop_fallback
    }
}

/// Pure calculation for [`page_horizontal_padding`], usable outside a reactive runtime.
pub(crate) fn page_horizontal_padding_for(is_mobile: bool, insets: SafeInsets) -> (f32, f32) {
    let base = LayoutMetrics::for_platform(is_mobile).page_padding;
    insets.horizontal_safe_margin(base)
}

/// Bottom padding required for scrollable pages so trailing cards/controls
/// always clear the floating bottom capsule dock on mobile (falling back to
/// `24.0` on desktop).
pub fn bottom_scroll_clearance() -> f32 {
    bottom_scroll_clearance_or(24.0)
}

/// Bottom padding required for scrollable pages so trailing cards/controls
/// always clear the floating bottom capsule dock on mobile, or `desktop_fallback`
/// on desktop.
pub fn bottom_scroll_clearance_or(desktop_fallback: f32) -> f32 {
    let mobile = is_mobile_platform();
    let insets = if mobile {
        effective_safe_insets()
    } else {
        SafeInsets::ZERO
    };
    bottom_scroll_clearance_for(mobile, insets, desktop_fallback)
}

/// Horizontal page padding `(left, right)` that combines [`LayoutMetrics::current().page_padding`]
/// with landscape display-cutout safe margins from [`effective_safe_insets()`].
pub fn page_horizontal_padding() -> (f32, f32) {
    page_horizontal_padding_for(is_mobile_platform(), effective_safe_insets())
}

/// Reads the live platform safe-area insets with mobile notch / gesture-bar /
/// rounded-corner safeguards.
pub fn effective_safe_insets() -> SafeInsets {
    let mobile = is_mobile_platform();
    if !mobile {
        return SafeInsets::ZERO;
    }
    let sa = nsh_core::element::safe_area();
    SafeInsets::compute(true, sa.top.0, sa.bottom.0, sa.left.0, sa.right.0)
}

/// Coarse viewport size class following Material 3 / HIG adaptive breakpoints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewportClass {
    /// Phones in portrait and narrow split windows.
    Compact,
    /// Large foldables, tablets in portrait, and medium desktop windows.
    Medium,
    /// Full desktop windows and landscape tablets.
    Expanded,
}

impl ViewportClass {
    /// Classifies a logical viewport width into `Compact`, `Medium`, or `Expanded`.
    pub fn from_width(width: f32, is_mobile: bool) -> Self {
        let compact_cutoff = if is_mobile { 760.0 } else { 680.0 };
        if width > 0.0 && width < compact_cutoff {
            Self::Compact
        } else if width > 0.0 && width < 1040.0 {
            Self::Medium
        } else {
            Self::Expanded
        }
    }

    pub fn is_compact(self) -> bool {
        matches!(self, Self::Compact)
    }
}

/// Centralized spacing, density, and grid geometry tokens for Desktop vs. Mobile.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutMetrics {
    pub is_mobile: bool,
    /// Outer page horizontal/top padding.
    pub page_padding: f32,
    /// Horizontal and vertical gap between cards in media grids.
    pub grid_gap: f32,
    /// Vertical spacing between major content sections.
    pub section_gap: f32,
    /// Minimum interactive target height/width (44dp mobile, 32px desktop).
    pub min_touch_target: f32,
    /// Maximum readable width for form / settings columns on wide displays.
    pub form_max_width: f32,
}

impl LayoutMetrics {
    /// Returns platform-tuned layout metrics.
    pub const fn for_platform(is_mobile: bool) -> Self {
        if is_mobile {
            Self {
                is_mobile: true,
                page_padding: 12.0,
                grid_gap: 8.0,
                section_gap: 16.0,
                min_touch_target: 44.0,
                form_max_width: 720.0,
            }
        } else {
            Self {
                is_mobile: false,
                page_padding: 20.0,
                grid_gap: 12.0,
                section_gap: 20.0,
                min_touch_target: 32.0,
                form_max_width: 920.0,
            }
        }
    }

    /// Returns layout metrics for the current runtime OS.
    pub fn current() -> Self {
        Self::for_platform(is_mobile_platform())
    }

    /// Computes a balanced card width that fills `container_w` cleanly without
    /// ragged trailing whitespace (3 compact columns on typical phones, adaptive
    /// multi-column grid on tablets and desktops).
    pub fn compute_card_width(self, container_w: f32) -> f32 {
        let gap = self.grid_gap;
        if container_w <= 100.0 {
            return if self.is_mobile { 104.0 } else { 152.0 };
        }
        let compact = self.is_mobile || container_w < 540.0;
        if compact {
            let cols = ((container_w + gap) / (112.0 + gap)).floor().max(3.0);
            (((container_w - gap * (cols - 1.0) - 4.0) / cols).floor()).clamp(80.0, 152.0)
        } else {
            let cols = ((container_w + gap) / (168.0 + gap)).floor().max(2.0);
            (((container_w - gap * (cols - 1.0) - 4.0) / cols).floor()).clamp(110.0, 224.0)
        }
    }

    /// Computes a balanced chapter/tile width for dense multi-column pickers.
    pub fn compute_tile_width(self, container_w: f32, gap: f32) -> f32 {
        if container_w <= 120.0 {
            return if self.is_mobile { 148.0 } else { 176.0 };
        }
        let min_col = if self.is_mobile { 136.0 } else { 156.0 };
        let cols = ((container_w + gap) / (min_col + gap)).floor().max(2.0);
        (((container_w - gap * (cols - 1.0) - 2.0) / cols).floor()).clamp(108.0, 220.0)
    }

    /// Computes the number of columns and card width for a media grid.
    pub fn grid_columns_and_width(self, container_w: f32) -> (usize, f32) {
        let card_w = self.compute_card_width(container_w);
        let gap = self.grid_gap;
        let cols = if container_w <= 100.0 {
            if self.is_mobile { 3 } else { 4 }
        } else {
            (((container_w + gap) / (card_w + gap)).floor() as usize).max(1)
        };
        (cols, card_w)
    }
}

/// Configurable responsive grid geometry specification shared across media grids
/// (`Matcha`/`Mango`) and portrait account tiles (`Baozi`) (`ISSUE-003`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CardGridSpec {
    pub target_w: f32,
    pub min_w: f32,
    pub max_w: f32,
    pub min_cols: usize,
    pub gap: f32,
    pub compact_breakpoint: f32,
    pub compact_target_w: f32,
    pub compact_min_w: f32,
    pub compact_max_w: f32,
    pub compact_min_cols: usize,
    pub fallback_w: f32,
    pub compact_fallback_w: f32,
    pub is_mobile: bool,
}

impl CardGridSpec {
    /// Preset for book/comic cover cards (`Matcha` / `Mango`), defaulting to `Small` density.
    pub const fn media(is_mobile: bool) -> Self {
        Self::media_sized(is_mobile, CardSize::Small)
    }

    /// Adaptive book/comic cover grid specification tuned by [`CardSize`]:
    /// - `Small`: `~104pt` target on mobile (`3` cols on phones, `6–9` cols on tablets), `~144pt` on desktop
    /// - `Large`: `~152pt` target on mobile (`2` cols on phones, `4–6` cols on tablets), `~184pt` on desktop
    pub const fn media_sized(is_mobile: bool, size: CardSize) -> Self {
        match size {
            CardSize::Small => Self {
                target_w: 144.0,
                min_w: 108.0,
                max_w: 184.0,
                min_cols: 3,
                gap: if is_mobile { 8.0 } else { 12.0 },
                compact_breakpoint: 540.0,
                compact_target_w: 104.0,
                compact_min_w: 84.0,
                compact_max_w: 148.0,
                compact_min_cols: 3,
                fallback_w: 144.0,
                compact_fallback_w: 104.0,
                is_mobile,
            },
            CardSize::Large => Self {
                target_w: 184.0,
                min_w: 148.0,
                max_w: 236.0,
                min_cols: 2,
                gap: if is_mobile { 8.0 } else { 12.0 },
                compact_breakpoint: 540.0,
                compact_target_w: 152.0,
                compact_min_w: 132.0,
                compact_max_w: 196.0,
                compact_min_cols: 2,
                fallback_w: 184.0,
                compact_fallback_w: 152.0,
                is_mobile,
            },
        }
    }

    /// Preset for portrait account cards (`Baozi`, eliminates trailing whitespace on resize).
    pub const fn portrait_tile() -> Self {
        Self {
            target_w: 166.0,
            min_w: 146.0,
            max_w: 220.0,
            min_cols: 2,
            gap: 12.0,
            compact_breakpoint: 420.0,
            compact_target_w: 148.0,
            compact_min_w: 120.0,
            compact_max_w: 180.0,
            compact_min_cols: 2,
            fallback_w: 166.0,
            compact_fallback_w: 148.0,
            is_mobile: false,
        }
    }
}

/// Computes a balanced responsive card width for `container_w` using `spec`, avoiding
/// ragged trailing gaps.
pub fn compute_responsive_card_width(container_w: f32, spec: CardGridSpec) -> f32 {
    let gap = spec.gap.max(0.0);
    if container_w <= 100.0 {
        return if spec.is_mobile {
            spec.compact_fallback_w
        } else {
            spec.fallback_w
        };
    }
    let compact = spec.is_mobile || container_w < spec.compact_breakpoint;
    if compact {
        let cols = ((container_w + gap) / (spec.compact_target_w + gap))
            .floor()
            .max(spec.compact_min_cols.max(1) as f32);
        ((container_w - gap * (cols - 1.0) - 4.0) / cols)
            .floor()
            .clamp(spec.compact_min_w, spec.compact_max_w)
    } else {
        let cols = ((container_w + gap) / (spec.target_w + gap))
            .floor()
            .max(spec.min_cols.max(1) as f32);
        ((container_w - gap * (cols - 1.0) - 4.0) / cols)
            .floor()
            .clamp(spec.min_w, spec.max_w)
    }
}

/// Computes `(columns, card_width)` for `container_w` and `spec`.
pub fn grid_columns_and_width_for(container_w: f32, spec: CardGridSpec) -> (usize, f32) {
    let card_w = compute_responsive_card_width(container_w, spec);
    let gap = spec.gap.max(0.0);
    let cols = if container_w <= 100.0 {
        if spec.is_mobile {
            spec.compact_min_cols.max(1)
        } else {
            spec.min_cols.max(1)
        }
    } else {
        (((container_w + gap) / (card_w + gap)).floor() as usize).max(1)
    };
    (cols, card_w)
}

/// Creates a debounced reactive card-width signal (`> 1.5pt` hysteresis) and an `on_layout`
/// callback to attach to the grid container (`ISSUE-003`).
pub fn responsive_card_width_state(
    spec: CardGridSpec,
    initial_container_w: f32,
) -> (Signal<f32>, impl Fn(&Bounds<Points>) + Clone + 'static) {
    let card_w = signal(compute_responsive_card_width(initial_container_w, spec));
    let last_container_w = signal(initial_container_w);
    let on_layout = move |bounds: &Bounds<Points>| {
        let w = bounds.size.width.0;
        if w <= 40.0 {
            return;
        }
        let prev = last_container_w.get_untracked();
        if (w - prev).abs() > 1.5 {
            last_container_w.set(w);
            let next_card = compute_responsive_card_width(w, spec);
            if (next_card - card_w.get_untracked()).abs() > 0.5 {
                card_w.set(next_card);
            }
        }
    };
    (card_w, on_layout)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_insets_desktop_is_zero_and_mobile_applies_cutout_floors() {
        assert_eq!(
            SafeInsets::compute(false, 48.0, 34.0, 24.0, 24.0),
            SafeInsets::ZERO
        );

        let mobile_fallback = SafeInsets::compute(true, 0.0, 0.0, 0.0, 0.0);
        assert_eq!(mobile_fallback.top, 36.0);
        assert_eq!(mobile_fallback.bottom, 12.0);
        assert_eq!(mobile_fallback.corner_inset, 22.0);
        assert!(mobile_fallback.floating_dock_scroll_clearance() > 90.0);

        let tall_notch = SafeInsets::compute(true, 52.0, 28.0, 40.0, 12.0);
        assert_eq!(tall_notch.top, 52.0);
        assert_eq!(tall_notch.bottom, 28.0);
        assert_eq!(tall_notch.bottom_corner_horizontal(), (40.0, 22.0));
    }

    #[test]
    fn viewport_class_distinguishes_compact_medium_expanded() {
        assert_eq!(
            ViewportClass::from_width(390.0, true),
            ViewportClass::Compact
        );
        assert_eq!(
            ViewportClass::from_width(720.0, true),
            ViewportClass::Compact
        );
        assert_eq!(
            ViewportClass::from_width(820.0, true),
            ViewportClass::Medium
        );
        assert_eq!(
            ViewportClass::from_width(640.0, false),
            ViewportClass::Compact
        );
        assert_eq!(
            ViewportClass::from_width(960.0, false),
            ViewportClass::Medium
        );
        assert_eq!(
            ViewportClass::from_width(1280.0, false),
            ViewportClass::Expanded
        );
    }

    #[test]
    fn card_width_fits_3_columns_on_phone_and_scales_on_desktop() {
        let mobile = LayoutMetrics::for_platform(true);
        let (cols, cw) = mobile.grid_columns_and_width(366.0);
        assert_eq!(cols, 3);
        assert!((100.0..=124.0).contains(&cw));

        let desktop = LayoutMetrics::for_platform(false);
        let (d_cols, d_cw) = desktop.grid_columns_and_width(1080.0);
        assert!(d_cols >= 5);
        assert!((150.0..=210.0).contains(&d_cw));
    }

    #[test]
    fn bottom_scroll_clearance_and_page_padding_follow_platform_defaults() {
        assert_eq!(
            bottom_scroll_clearance_for(false, SafeInsets::ZERO, 24.0),
            24.0
        );
        assert_eq!(
            bottom_scroll_clearance_for(false, SafeInsets::ZERO, 16.0),
            16.0
        );
        assert_eq!(
            page_horizontal_padding_for(false, SafeInsets::ZERO),
            (20.0, 20.0)
        );

        let mobile_insets = SafeInsets::compute(true, 48.0, 24.0, 32.0, 0.0);
        assert_eq!(
            bottom_scroll_clearance_for(true, mobile_insets, 24.0),
            24.0 + 10.0 + 74.0
        );
        assert_eq!(
            page_horizontal_padding_for(true, mobile_insets),
            (32.0, 12.0)
        );
    }

    #[test]
    fn card_grid_spec_covers_media_and_portrait_tile_widths() {
        let media_m = CardGridSpec::media(true);
        let (m_cols, m_w) = grid_columns_and_width_for(366.0, media_m);
        assert_eq!(m_cols, 3);
        assert!((100.0..=124.0).contains(&m_w));

        // Large shows 2 cols on a 366dp phone, while scaling up to 4-5+ cols on an 800dp tablet
        let phone_large =
            grid_columns_and_width_for(366.0, CardGridSpec::media_sized(true, CardSize::Large));
        assert_eq!(phone_large.0, 2);
        let tablet_large =
            grid_columns_and_width_for(800.0, CardGridSpec::media_sized(true, CardSize::Large));
        assert!(
            tablet_large.0 >= 4,
            "tablet Large cols = {}",
            tablet_large.0
        );
        let tablet_small =
            grid_columns_and_width_for(800.0, CardGridSpec::media_sized(true, CardSize::Small));
        assert!(
            tablet_small.0 >= 6,
            "tablet Small cols = {}",
            tablet_small.0
        );

        let tile = CardGridSpec::portrait_tile();
        for container_w in [540.0_f32, 760.0, 1020.0, 1280.0] {
            let (cols, cw) = grid_columns_and_width_for(container_w, tile);
            assert!(cols >= 2);
            let used = cols as f32 * cw + (cols.saturating_sub(1) as f32) * tile.gap;
            let trailing_gap = container_w - used;
            assert!(
                trailing_gap >= 0.0 && trailing_gap < cw * 0.45,
                "portrait_tile({container_w}) left ragged gap {trailing_gap} (cols={cols}, cw={cw})"
            );
        }
    }
}
