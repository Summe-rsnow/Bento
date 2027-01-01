//! Styled popovers, menus, context menus, menu items, and separators backed by `theme()`.

use nsh_base::{
    ContextMenuElement, MenuElement, MenuItemElement, MenuSeparatorElement, PopoverElement,
    context_menu, menu, menu_item, menu_separator, popover, theme,
};
use nsh_core::element::StyleRefinement;
use nsh_core::prelude::*;

use super::icons::{self, svg_icon};
use super::{
    BorderRole, ControlDensity, ControlRole, RadiusTier, SurfaceRole, TextRole, ValueTone,
    border_color, control_color, focus_ring, mono_font, radius_tier, surface_color,
    text_color_role,
};
use crate::motion::{MotionToken, effective_duration_for, is_reduced_motion};

fn popover_surface_style(s: StyleRefinement) -> StyleRefinement {
    s.rounded(move || radius_tier(RadiusTier::Xl))
        .border_1()
        .border_color(move || theme().border)
        .bg(move || theme().popover)
        .text_color(move || theme().popover_foreground)
        .shadow_md()
        .transition_all()
        .duration(move || effective_duration_for(MotionToken::OverlayExit))
}

fn overlay_hidden_style(s: StyleRefinement) -> StyleRefinement {
    s.opacity(move || {
        if is_reduced_motion() {
            1.0_f32
        } else {
            0.0_f32
        }
    })
    .scale(move || {
        if is_reduced_motion() {
            1.0_f32
        } else {
            0.96_f32
        }
    })
    .translate_y(move || {
        if is_reduced_motion() {
            px(0.0)
        } else {
            px(-4.0)
        }
    })
}

fn menu_surface_style(s: StyleRefinement) -> StyleRefinement {
    if crate::shell::is_mobile_platform() {
        popover_surface_style(s)
            .min_w(px(220.0))
            .rounded_2xl()
            .px_3()
            .pt_3()
            .pb(px(28.0))
            .gap_1()
    } else {
        popover_surface_style(s).min_w(px(168.0)).p_1()
    }
}

fn menu_item_base(on_select: impl Fn() + 'static) -> MenuItemElement {
    let is_mobile = crate::shell::is_mobile_platform();
    menu_item()
        .on_select(on_select)
        .h(px(if is_mobile { 48.0 } else { 30.0 }))
        .px(px(if is_mobile { 14.0 } else { 8.0 }))
        .flex_row()
        .items_center()
        .gap_2()
        .rounded(px(if is_mobile { 12.0 } else { 6.0 }))
        .hover(|s| s.bg(move || theme().accent))
        .focus(|s| s.bg(move || theme().accent))
        .active(|s| s.bg(move || theme().muted))
        .transition_colors()
        .duration(move || effective_duration_for(MotionToken::Hover))
        .disabled_style(|s| s.opacity(0.45))
}

/// A popover anchored to a trigger with Bento's semantic popover surface, border, radius,
/// shadow, and subtle fade/scale entrance and exit transitions.
pub fn styled_popover() -> PopoverElement {
    popover()
        .close_on_press_outside(true)
        .offset(px(6.0))
        .margin(px(8.0))
        .popup_style(|s| popover_surface_style(s).p_3())
        .popup_starting_style(overlay_hidden_style)
        .popup_ending_style(overlay_hidden_style)
}

/// A right-click / long-press context menu styled with Bento's popover surface tokens.
pub fn styled_context_menu() -> ContextMenuElement {
    let margin = if crate::shell::is_mobile_platform() {
        16.0
    } else {
        8.0
    };
    context_menu()
        .close_on_press_outside(true)
        .offset(px(4.0))
        .margin(px(margin))
        .popup_style(menu_surface_style)
        .popup_starting_style(overlay_hidden_style)
        .popup_ending_style(overlay_hidden_style)
}

/// A trigger-opened dropdown menu styled with Bento's popover surface tokens.
pub fn styled_menu() -> MenuElement {
    let margin = if crate::shell::is_mobile_platform() {
        16.0
    } else {
        8.0
    };
    menu()
        .close_on_press_outside(true)
        .offset(px(4.0))
        .margin(px(margin))
        .popup_style(menu_surface_style)
        .popup_starting_style(overlay_hidden_style)
        .popup_ending_style(overlay_hidden_style)
}

/// A styled menu item with hover/focus accent background and `popover_foreground` text.
pub fn styled_menu_item(
    label: impl IntoReactive<SharedString>,
    on_select: impl Fn() + 'static,
) -> MenuItemElement {
    styled_menu_item_with_shortcut(None, label, None::<SharedString>, || false, on_select)
}

/// A 3-column styled menu item with optional leading icon, label, trailing shortcut hint,
/// and reactive `disabled` state.
pub fn styled_menu_item_with_shortcut(
    icon: Option<&'static str>,
    label: impl IntoReactive<SharedString>,
    shortcut: Option<impl IntoReactive<SharedString>>,
    disabled: impl Fn() -> bool + 'static,
    on_select: impl Fn() + 'static,
) -> MenuItemElement {
    let is_mobile = crate::shell::is_mobile_platform();
    let label_el = text(label)
        .flex_1()
        .min_w(px(0.0))
        .text_color(move || theme().popover_foreground);
    let label_el = if is_mobile {
        label_el.text_sm().font_weight(FontWeight::MEDIUM)
    } else {
        label_el.text_xs()
    };
    let icon_size = if is_mobile { 16.0 } else { 14.0 };
    let mut item = menu_item_base(on_select).disabled(disabled);
    if let Some(markup) = icon {
        item = item.child(
            view()
                .w(px(16.0))
                .h(px(16.0))
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .child(svg_icon(markup, icon_size, move || {
                    theme().muted_foreground
                })),
        );
    }
    item = item.child(label_el);
    if let Some(hint) = shortcut {
        item = item.child(
            text(hint)
                .flex_shrink_0()
                .text_xs()
                .font_family(mono_font)
                .tabular_nums()
                .text_color(move || theme().muted_foreground),
        );
    }
    item
}

/// A checkable styled menu item displaying a leading checkmark indicator when `checked()` is true.
pub fn styled_menu_item_checked(
    checked: impl Fn() -> bool + Copy + 'static,
    label: impl IntoReactive<SharedString>,
    on_select: impl Fn() + 'static,
) -> MenuItemElement {
    let is_mobile = crate::shell::is_mobile_platform();
    let label_el = text(label)
        .flex_1()
        .min_w(px(0.0))
        .text_color(move || theme().popover_foreground);
    let label_el = if is_mobile {
        label_el.text_sm().font_weight(FontWeight::MEDIUM)
    } else {
        label_el.text_xs()
    };
    let check_size = if is_mobile { 16.0 } else { 13.0 };
    menu_item_base(on_select)
        .checked(move || Some(checked()))
        .indicator_style(|s| {
            s.w(px(16.0))
                .h(px(16.0))
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .opacity(0.0)
                .transition_opacity()
                .duration(move || effective_duration_for(MotionToken::Swap))
                .checked(|s| s.opacity(1.0))
        })
        .indicator(svg_icon(icons::CHECK, check_size, move || theme().primary))
        .child(label_el)
}

/// A static 1pt horizontal separator inset cleanly inside [`styled_menu`] or [`styled_context_menu`].
pub fn styled_menu_separator() -> MenuSeparatorElement {
    menu_separator()
        .h(px(1.0))
        .my_1()
        .mx(px(6.0))
        .bg(move || theme().border)
}

/// Quiet 28×28 `...` overflow trigger view for `styled_menu().trigger(...)`.
pub fn more_menu_trigger(a11y_label: impl IntoReactive<SharedString>) -> View {
    let size = ControlDensity::Compact.control_height();
    view()
        .label(a11y_label)
        .w(px(size))
        .h(px(size))
        .items_center()
        .justify_center()
        .rounded(move || radius_tier(RadiusTier::Md))
        .hover(|s| s.bg(move || control_color(ControlRole::Hover)))
        .active(|s| s.bg(move || control_color(ControlRole::Pressed)))
        .transition_colors()
        .duration(move || effective_duration_for(MotionToken::Hover))
        .focus_visible(focus_ring)
        .child(svg_icon(icons::MORE_HORIZONTAL, 15.0, move || {
            text_color_role(TextRole::Secondary)
        }))
}

/// Quiet icon+label trigger view for toolbar dropdown menus.
pub fn menu_button_trigger(
    icon_markup: &'static str,
    label: impl IntoReactive<SharedString>,
) -> View {
    let label = label.into_reactive();
    view()
        .label(label.clone())
        .h(px(ControlDensity::Standard.control_height()))
        .px_3()
        .flex_row()
        .items_center()
        .gap_1p5()
        .rounded(move || radius_tier(RadiusTier::Md))
        .border_1()
        .border_color(move || border_color(BorderRole::Subtle))
        .bg(move || surface_color(SurfaceRole::Base))
        .hover(|s| s.bg(move || surface_color(SurfaceRole::Inset)))
        .active(|s| s.bg(move || control_color(ControlRole::Pressed)))
        .transition_colors()
        .duration(move || effective_duration_for(MotionToken::Hover))
        .focus_visible(focus_ring)
        .child(svg_icon(icon_markup, 14.0, move || {
            text_color_role(TextRole::Secondary)
        }))
        .child(
            text(label)
                .text_sm()
                .text_color(move || text_color_role(TextRole::Primary)),
        )
}

/// Destructive styled menu item for `styled_menu()` / `styled_context_menu()`.
pub fn destructive_menu_item(
    label: impl IntoReactive<SharedString>,
    on_select: impl Fn() + 'static,
) -> MenuItemElement {
    let is_mobile = crate::shell::is_mobile_platform();
    let label_el = text(label)
        .flex_1()
        .min_w(px(0.0))
        .text_color(move || ValueTone::Bad.foreground_color());
    let label_el = if is_mobile {
        label_el.text_sm().font_weight(FontWeight::MEDIUM)
    } else {
        label_el.text_xs()
    };
    let icon_size = if is_mobile { 16.0 } else { 14.0 };
    menu_item_base(on_select)
        .hover(|s| s.bg(move || theme().destructive.opacity(0.12)))
        .focus(|s| s.bg(move || theme().destructive.opacity(0.12)))
        .active(|s| s.bg(move || theme().destructive.opacity(0.18)))
        .child(
            view()
                .w(px(16.0))
                .h(px(16.0))
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .child(svg_icon(icons::TRASH, icon_size, move || {
                    ValueTone::Bad.foreground_color()
                })),
        )
        .child(label_el)
}
