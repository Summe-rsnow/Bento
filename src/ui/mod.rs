//! Styled UI layer built on `nsh_base` using 100% semantic `theme()` tokens.
//!
//! Apps compose these controls rather than styling `nsh_base` primitives directly.

pub mod button;
pub mod hotkey;
pub mod icons;
pub mod input;
#[cfg(feature = "keymap")]
pub mod keymap;
pub mod menu;
pub mod nav;
pub mod progress;
pub mod settings;
pub mod sheet;
pub mod surface;

pub use button::{
    ButtonKind, IconKind, action, action_busy, action_busy_with_icon, action_disabled, action_lg,
    action_sm, action_sm_disabled, action_with_icon, action_with_icon_ref, button, external_link,
    external_link_button, hint_tooltip, icon_action, icon_action_disabled,
    icon_action_spinning_with_tip, icon_action_with_tip, segmented_icon, segmented_icon_reactive,
    segmented_text_group, segmented_text_item, segmented_text_item_disabled,
};
pub use hotkey::{
    DEFAULT_HOTKEY_PRESETS, clickable_hotkey_badge, hotkey_badge, hotkey_editor,
    hotkey_editor_with_presets, hotkey_keycaps,
};
pub use icons::{
    CachedTrayIcon, bento_brand_mark, brand_mark_svg, png_data_uri, svg_icon, svg_icon_by_name,
};
pub use input::{
    checkbox, checkbox_labeled, radio_option, radio_option_labeled, search_input,
    search_input_reactive, search_input_with_busy, search_input_with_submit, slider,
    slider_with_readout, tag_input, text_field, text_field_reactive, textarea, textarea_reactive,
    toggle_switch, toggle_switch_labeled, toggle_switch_reactive,
};
#[cfg(feature = "keymap")]
pub use keymap::{keymap_settings_card, shortcut_recorder_button};
pub use menu::{
    destructive_menu_item, menu_button_trigger, more_menu_trigger, styled_context_menu,
    styled_menu, styled_menu_item, styled_menu_item_checked, styled_menu_item_with_shortcut,
    styled_menu_separator, styled_popover,
};
pub use nav::{
    TabItem, TabStripVariant, bottom_nav_item, filter_chip, filter_chip_with_count,
    sidebar_nav_item, sidebar_nav_item_reactive, sliding_tab_strip, sliding_tab_strip_styled,
};
pub use progress::{progress_bar, progress_bar_indeterminate, progress_bar_labeled};
pub use settings::{
    accent_color_picker, close_behavior_picker, close_behavior_radio_group,
    close_behavior_selector, motion_preference_picker, responsive_setting_row,
    section_title_with_icon, setting_row, setting_row_action, touch_wrap,
};
pub use sheet::{
    ActionSheetItem, ActionSheetTone, BOTTOM_SHEET_MAX_WIDTH, BOTTOM_SHEET_MIN_PAD_X,
    BOTTOM_SHEET_RADIUS, action_sheet, adaptive_popover_or_sheet,
    apply_bottom_sheet_horizontal_padding, bottom_sheet, bottom_sheet_grabber_style,
    bottom_sheet_horizontal_padding, bottom_sheet_surface_style,
};
pub use surface::{
    async_state_shell, async_state_shell_with_stale, card, card_interactive, confirm_dialog,
    divider, empty_state, empty_state_with_action, form_field, form_field_with_feedback,
    inline_notice_bar, interactive_card_border, meta_row, modal_dialog, notice_toast,
    notice_toast_with_action, page_scroll_body, page_scroll_body_adaptive,
    page_scroll_body_adaptive_padded, progress_modal_content, progress_modal_dialog,
    section_header, skeleton_bar, skeleton_block, status_badge, table_header_bar,
    table_header_cell, table_row_shell, toolbar_separator,
};

use nsh_base::theme;
use nsh_core::element::StyleRefinement;
use nsh_core::prelude::*;

/// Shared motion duration tokens (in milliseconds), aligned with NSH Design Guides.
pub const MOTION_INSTANT_MS: f32 = 120.0;
pub const MOTION_FAST_MS: f32 = 150.0;
pub const MOTION_BASE_MS: f32 = 240.0;
pub const MOTION_SLOW_MS: f32 = 360.0;

/// Reads a named semantic theme color from `theme.json`, falling back to
/// `theme().foreground` rather than panicking if a custom token is missing.
pub fn color(name: &'static str) -> AdaptiveColor {
    theme().color(name).unwrap_or_else(|| theme().foreground)
}

/// Semantic surface hierarchy roles (`surface/base`, `inset`, `raised`, `overlay`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceRole {
    /// Primary workspace background (`theme().background`).
    Base,
    /// Recessed track/well or secondary rail surface (`theme().muted`).
    Inset,
    /// Elevated card/grouped container (`theme().card`).
    Raised,
    /// Topmost popup/dialog/sheet surface (`theme().popover`).
    Overlay,
}

/// Resolves a [`SurfaceRole`] from the active theme without raw color literals.
pub fn surface_color(role: SurfaceRole) -> AdaptiveColor {
    match role {
        SurfaceRole::Base => theme().background,
        SurfaceRole::Inset => theme().muted,
        SurfaceRole::Raised => theme().card,
        SurfaceRole::Overlay => theme().popover,
    }
}

/// Semantic interactive control surface roles (`control/rest`, `hover`, `pressed`, `selected`, `disabled`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlRole {
    Rest,
    Hover,
    Pressed,
    Selected,
    Disabled,
}

/// Resolves a [`ControlRole`] from the active theme.
pub fn control_color(role: ControlRole) -> AdaptiveColor {
    match role {
        ControlRole::Rest => theme().background,
        ControlRole::Hover => theme().accent,
        ControlRole::Pressed => theme().muted,
        ControlRole::Selected => theme().accent,
        ControlRole::Disabled => theme().muted,
    }
}

/// Semantic border hierarchy roles (`border/subtle`, `strong`, `focus`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BorderRole {
    Subtle,
    Strong,
    Focus,
}

/// Resolves a [`BorderRole`] from the active theme.
pub fn border_color(role: BorderRole) -> AdaptiveColor {
    match role {
        BorderRole::Subtle => theme().border,
        BorderRole::Strong => theme().input,
        BorderRole::Focus => theme().ring,
    }
}

/// Semantic text hierarchy roles (`text/primary`, `secondary`, `disabled`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextRole {
    Primary,
    Secondary,
    Disabled,
}

/// Resolves a [`TextRole`] from the active theme.
pub fn text_color_role(role: TextRole) -> AdaptiveColor {
    match role {
        TextRole::Primary => theme().foreground,
        TextRole::Secondary => theme().muted_foreground,
        TextRole::Disabled => theme().muted_foreground.opacity(0.60),
    }
}

/// Derived corner radius tiers relative to `theme().radius` (`R`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RadiusTier {
    /// `0.75 * R` — tags, segmented items, small chips.
    Sm,
    /// `1.0 * R` — buttons, inputs, sidebar items, tooltips.
    Md,
    /// `1.5 * R` — cards and grouped surfaces.
    Lg,
    /// `2.0 * R` — popovers, menus, dialogs.
    Xl,
    /// Pill / circle (`9999pt`) — switches, status dots, circular icons, pill badges.
    Full,
}

/// Resolves a [`RadiusTier`] from `theme().radius`.
pub fn radius_tier(tier: RadiusTier) -> Length {
    let base = theme().radius.0;
    match tier {
        RadiusTier::Sm => px(base * 0.75).into(),
        RadiusTier::Md => px(base).into(),
        RadiusTier::Lg => px(base * 1.5).into(),
        RadiusTier::Xl => px(base * 2.0).into(),
        RadiusTier::Full => px(9999.0).into(),
    }
}

/// Computes a concentric inner radius (`max(0.0, outer - gap)`).
pub const fn concentric_radius(outer: f32, gap: f32) -> f32 {
    let inner = outer - gap;
    if inner > 0.0 { inner } else { 0.0 }
}

/// Canonical typography scale (`size_pt / line_height_pt`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeScale {
    /// `12 / 18` — captions, metadata, badges, shortcuts.
    Caption,
    /// `14 / 21` — body copy, inputs, buttons, list labels.
    Body,
    /// `16 / 24` — section titles, dialog titles, mobile body baseline.
    SectionTitle,
    /// `22 / 30` — page headings.
    PageTitle,
}

impl TypeScale {
    /// Returns `(font_size_pt, line_height_pt)`.
    pub const fn metrics(self) -> (f32, f32) {
        match self {
            Self::Caption => (12.0, 18.0),
            Self::Body => (14.0, 21.0),
            Self::SectionTitle => (16.0, 24.0),
            Self::PageTitle => (22.0, 30.0),
        }
    }

    pub const fn font_size(self) -> f32 {
        self.metrics().0
    }

    pub const fn line_height(self) -> f32 {
        self.metrics().1
    }
}

/// Density tier for desktop workspace controls and tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ControlDensity {
    #[default]
    Standard,
    Compact,
}

impl ControlDensity {
    pub const fn control_height(self) -> f32 {
        match self {
            Self::Standard => 34.0,
            Self::Compact => 28.0,
        }
    }

    pub const fn row_height(self) -> f32 {
        match self {
            Self::Standard => 36.0,
            Self::Compact => 28.0,
        }
    }

    pub const fn icon_size(self) -> f32 {
        match self {
            Self::Standard => 16.0,
            Self::Compact => 14.0,
        }
    }
}

/// The single shared corner radius for controls and surfaces (`theme().radius`).
pub fn radius() -> Length {
    theme().radius.into()
}

/// Monospace font family from the active theme, with a safe platform fallback.
pub fn mono_font() -> SharedString {
    theme()
        .font_mono
        .clone()
        .unwrap_or_else(|| "monospace".into())
}

/// Semantic tone for status values, badges, notices, and progress bars.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueTone {
    Ok,
    Warn,
    Bad,
    Info,
    Neutral,
}

impl ValueTone {
    /// Classifies a normalized ratio (`0.0..=1.0`): > 0.5 is healthy, >= 0.2 is warning, else low.
    pub fn of(remaining: f32) -> Self {
        if remaining > 0.5 {
            Self::Ok
        } else if remaining >= 0.2 {
            Self::Warn
        } else {
            Self::Bad
        }
    }

    /// Maps the tone to its semantic theme color.
    pub fn color(self) -> AdaptiveColor {
        match self {
            Self::Ok => color("success"),
            Self::Warn => color("warning"),
            Self::Bad => theme().destructive,
            Self::Info => color("info"),
            Self::Neutral => theme().muted_foreground,
        }
    }

    /// Soft tinted surface color for badges and inline status banners (`status/*/surface`).
    pub fn surface_color(self) -> AdaptiveColor {
        match self {
            Self::Neutral => theme().muted,
            _ => self.color().opacity(0.16),
        }
    }

    /// High-contrast foreground color paired with [`Self::surface_color`] (`status/*/foreground`).
    pub fn foreground_color(self) -> AdaptiveColor {
        self.color()
    }
}

nsh_core::static_reactive!(ValueTone: ValueTone);

/// Standard outward focus ring shown on keyboard focus (`focus_visible`).
pub fn focus_ring(s: StyleRefinement) -> StyleRefinement {
    s.outline(px(2.0)).outline_color(move || theme().ring)
}
