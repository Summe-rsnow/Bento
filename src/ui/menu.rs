//! Styled popovers, menus, context menus, menu items, and separators backed by `theme()`.

use nsh_base::{
    context_menu, menu, menu_item, menu_separator, popover, theme, ContextMenuElement,
    MenuElement, MenuItemElement, MenuSeparatorElement, PopoverElement,
};
use nsh_core::element::StyleRefinement;
use nsh_core::prelude::*;

use super::icons::{self, svg_icon};
use super::{radius, MOTION_INSTANT_MS};

fn popover_surface_style(s: StyleRefinement) -> StyleRefinement {
    s.rounded(radius)
        .border_1()
        .border_color(move || theme().border)
        .bg(move || theme().popover)
        .text_color(move || theme().popover_foreground)
        .shadow_md()
        .transition_all()
        .duration(MOTION_INSTANT_MS)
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
        popover_surface_style(s).min_w(px(160.0)).p_1()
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
        .disabled_style(|s| s.opacity(0.4))
}

/// A popover anchored to a trigger with Bento's semantic popover surface, border, radius,
/// shadow, and subtle fade/scale entrance and exit transitions.
pub fn styled_popover() -> PopoverElement {
    popover()
        .offset(px(6.0))
        .margin(px(8.0))
        .popup_style(|s| popover_surface_style(s).p_3())
        .popup_starting_style(|s| s.opacity(0.0).scale(0.96))
        .popup_ending_style(|s| s.opacity(0.0).scale(0.96))
}

/// A right-click / long-press context menu styled with Bento's popover surface tokens.
pub fn styled_context_menu() -> ContextMenuElement {
    let margin = if crate::shell::is_mobile_platform() { 16.0 } else { 8.0 };
    context_menu()
        .offset(px(4.0))
        .margin(px(margin))
        .popup_style(menu_surface_style)
        .popup_starting_style(|s| s.opacity(0.0).scale(0.96))
        .popup_ending_style(|s| s.opacity(0.0).scale(0.96))
}

/// A trigger-opened dropdown menu styled with Bento's popover surface tokens.
pub fn styled_menu() -> MenuElement {
    let margin = if crate::shell::is_mobile_platform() { 16.0 } else { 8.0 };
    menu()
        .offset(px(4.0))
        .margin(px(margin))
        .popup_style(menu_surface_style)
        .popup_starting_style(|s| s.opacity(0.0).scale(0.96))
        .popup_ending_style(|s| s.opacity(0.0).scale(0.96))
}

/// A styled menu item with hover/focus accent background and `popover_foreground` text.
pub fn styled_menu_item(
    label: impl IntoReactive<SharedString>,
    on_select: impl Fn() + 'static,
) -> MenuItemElement {
    let is_mobile = crate::shell::is_mobile_platform();
    let label_el = text(label).text_color(move || theme().popover_foreground);
    let label_el = if is_mobile {
        label_el.text_sm().font_weight(FontWeight::MEDIUM)
    } else {
        label_el.text_xs()
    };
    menu_item_base(on_select).child(label_el)
}

/// A checkable styled menu item displaying a leading checkmark indicator when `checked()` is true.
pub fn styled_menu_item_checked(
    checked: impl Fn() -> bool + Copy + 'static,
    label: impl IntoReactive<SharedString>,
    on_select: impl Fn() + 'static,
) -> MenuItemElement {
    let is_mobile = crate::shell::is_mobile_platform();
    let label_el = text(label).text_color(move || theme().popover_foreground);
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
                .checked(|s| s.opacity(1.0))
        })
        .indicator(svg_icon(icons::CHECK, check_size, move || theme().primary))
        .child(label_el)
}

/// A 1pt horizontal separator between groups in [`styled_menu`] or [`styled_context_menu`].
pub fn styled_menu_separator() -> MenuSeparatorElement {
    menu_separator()
        .h(px(1.0))
        .my_1()
        .mx(px(4.0))
        .bg(move || theme().border)
}
