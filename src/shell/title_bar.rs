//! Title-bar frame, brand lockups, About button, appearance switcher, and autostart switch.

use nsh_base::{TitleBarElement, button as base_button, theme, title_bar as base_title_bar};
use nsh_core::element::desktop::title_bar as window_title_bar;
use nsh_core::prelude::*;

#[cfg(feature = "autostart")]
use crate::autostart::{autostart_enabled, set_global_autostart_enabled as set_autostart_enabled};
use crate::i18n::{self, CopyKey, bento_locale};
use crate::motion::{MotionToken, PRESS_SCALE, effective_duration_for, effective_scale};
use crate::shell::ThemeMode;
#[cfg(feature = "autostart")]
use crate::ui::toggle_switch_labeled;
use crate::ui::{
    IconKind, focus_ring, icon_action_with_tip, icons, segmented_icon_reactive, toolbar_separator,
};

/// Builds a draggable hidden-title-bar frame backed by `nsh_base::title_bar()`.
pub fn title_bar_shell(
    height: f32,
    left: impl IntoElement,
    center: impl IntoElement,
    right: impl IntoElement,
) -> TitleBarElement {
    // NSH 0.12.0 (#8994): TitleBar horizontal padding now adds *into* window-button inset space
    // instead of replacing it, so outer padding lives directly on `base_title_bar()`.
    base_title_bar()
        .h(move || px(window_title_bar().top.0.max(height)))
        .px(px(16.0))
        .border_b_1()
        .border_color(move || theme().border)
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .flex_row()
                .items_center()
                .gap_3()
                .child(
                    view()
                        .flex_shrink_0()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(left),
                )
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.0))
                        .flex_row()
                        .items_center()
                        .child(center),
                )
                .child(
                    view()
                        .window_drag(false)
                        .flex_shrink_0()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .child(right),
                ),
        )
}

/// Builds the non-interactive brand lockup (mark, name, and version pill) for a title bar.
pub fn title_bar_brand(meta: crate::AppMeta) -> impl IntoElement {
    view()
        .flex_shrink_0()
        .flex_row()
        .items_center()
        .gap_2()
        .child((meta.brand_mark)(20.0))
        .child(
            text(meta.name)
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(move || theme().foreground),
        )
        .child(
            view()
                .px(px(6.0))
                .py(px(2.0))
                .rounded(px(6.0))
                .bg(move || theme().muted)
                .child(
                    text(format!("v{}", meta.version))
                        .text_xs()
                        .tabular_nums()
                        .text_color(move || theme().muted_foreground),
                ),
        )
}

/// Builds the brand lockup with a clickable version pill that opens the About dialog.
pub fn title_bar_brand_clickable(
    meta: crate::AppMeta,
    on_about: impl Fn() + 'static,
) -> impl IntoElement {
    view()
        .flex_shrink_0()
        .flex_row()
        .items_center()
        .gap_2()
        .child((meta.brand_mark)(22.0))
        .child(
            text(meta.name)
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(move || theme().foreground),
        )
        .child(
            view().window_drag(false).child(
                base_button()
                    .on_press(on_about)
                    .accessibility_label(move || {
                        SharedString::from(i18n::about_app(bento_locale(), meta.name))
                    })
                    .px_2()
                    .h(px(22.0))
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(move || theme().muted)
                    .hover(|s| s.bg(move || theme().accent))
                    .active(|s| s.scale(move || effective_scale(PRESS_SCALE)))
                    .transition_transform()
                    .duration(move || effective_duration_for(MotionToken::Press))
                    .focus_visible(focus_ring)
                    .child(
                        text(format!("v{}", meta.version))
                            .text_xs()
                            .tabular_nums()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(move || theme().muted_foreground),
                    ),
            ),
        )
}

/// Builds the title-bar About icon button with a live update tooltip and unread badge dot.
pub fn about_icon_button(
    meta: crate::AppMeta,
    available_version: impl Fn() -> Option<String> + Copy + 'static,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    view()
        .relative()
        .child(icon_action_with_tip(
            IconKind::Secondary,
            icons::INFO,
            move || SharedString::from(i18n::tr(bento_locale(), CopyKey::About)),
            move || {
                let loc = bento_locale();
                SharedString::from(match available_version() {
                    Some(version) => i18n::about_update_available(loc, &version),
                    None => i18n::about_app_version(loc, meta.name, meta.version),
                })
            },
            || false,
            on_press,
        ))
        .child(when(
            move || available_version().is_some(),
            || {
                view()
                    .absolute()
                    .top(px(-2.0))
                    .right(px(-2.0))
                    .w(px(8.0))
                    .h(px(8.0))
                    .rounded_full()
                    .bg(move || theme().primary)
            },
        ))
}

/// Standard 3-segment appearance switcher (`System` / `Light` / `Dark`).
pub fn theme_mode_segmented(
    current: impl Fn() -> ThemeMode + Copy + 'static,
    on_change: impl Fn(ThemeMode) + Copy + 'static,
) -> impl IntoElement {
    view()
        .flex_row()
        .self_start()
        .flex_shrink_0()
        .items_center()
        .gap(px(2.0))
        .p(px(2.0))
        .rounded(crate::ui::radius)
        .border_1()
        .border_color(move || theme().border)
        .bg(move || theme().muted)
        .child(segmented_icon_reactive(
            move || current() == ThemeMode::System,
            icons::MONITOR,
            move || ThemeMode::System.localized_label(bento_locale()),
            move || on_change(ThemeMode::System),
        ))
        .child(segmented_icon_reactive(
            move || current() == ThemeMode::Light,
            icons::SUN,
            move || ThemeMode::Light.localized_label(bento_locale()),
            move || on_change(ThemeMode::Light),
        ))
        .child(segmented_icon_reactive(
            move || current() == ThemeMode::Dark,
            icons::MOON,
            move || ThemeMode::Dark.localized_label(bento_locale()),
            move || on_change(ThemeMode::Dark),
        ))
}

/// Renders `[actions] | [theme_mode_segmented]` in a horizontal row (`gap(px(6.0))`),
/// guaranteeing the theme switcher always stays on the far right of the title bar.
pub fn title_bar_right_with_theme(
    actions: impl IntoElement,
    current_theme: impl Fn() -> ThemeMode + Copy + 'static,
    on_theme_change: impl Fn(ThemeMode) + Copy + 'static,
) -> impl IntoElement {
    view()
        .window_drag(false)
        .flex_shrink_0()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .child(actions)
        .child(toolbar_separator())
        .child(theme_mode_segmented(current_theme, on_theme_change))
}

/// Renders the standard non-draggable title-bar `开机自启` toggle switch wired to the global
/// [`crate::autostart::init_autostart`] controller.
#[cfg(feature = "autostart")]
pub fn title_bar_autostart_toggle() -> impl IntoElement {
    let autostart_label =
        move || SharedString::from(i18n::tr(bento_locale(), CopyKey::AutostartLabel));
    view()
        .window_drag(false)
        .flex_shrink_0()
        .flex_row()
        .items_center()
        .child(toggle_switch_labeled(
            autostart_enabled,
            autostart_label,
            Some(autostart_label.into_reactive()),
            set_autostart_enabled,
        ))
}
