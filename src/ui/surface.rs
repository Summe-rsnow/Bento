//! Surfaces, badges, hairlines, empty states, floating toasts, and modal dialogs.

use nsh_base::{dialog, theme};
use nsh_core::element::StyleRefinement;
use nsh_core::prelude::*;

use crate::i18n::{self, CopyKey, bento_locale};
use crate::motion::{
    DIALOG_ENTER_SCALE, MotionToken, OVERLAY_ENTER_MS, OVERLAY_SHIFT_PT, effective_duration_for,
    is_reduced_motion,
};

use super::button::{ButtonKind, IconKind, action, action_sm, icon_action_with_tip};
use super::progress::{progress_bar, progress_bar_indeterminate};
use super::{ControlDensity, RadiusTier, ValueTone, color, focus_ring, icons, radius_tier};

/// A grouped flat card surface with `1.5R` corner radius, hairline border, and zero base shadow.
pub fn card() -> View {
    view()
        .px_3p5()
        .py_3()
        .gap_2()
        .rounded(move || radius_tier(RadiusTier::Lg))
        .border_1()
        .border_color(move || theme().border)
        .bg(move || theme().card)
}

/// Interactive clickable card surface with `H` hover border/background wash and zero scale (`I01`).
pub fn card_interactive(
    selected: impl Fn() -> bool + Copy + 'static,
    on_press: impl Fn() + 'static,
) -> nsh_base::ButtonElement {
    nsh_base::button()
        .on_press(on_press)
        .selected(selected)
        .px_3p5()
        .py_3()
        .gap_2()
        .rounded(move || radius_tier(RadiusTier::Lg))
        .style_with(move |s| interactive_card_border(s, selected()))
        .hover(move |s| {
            s.bg(move || {
                if selected() {
                    theme().accent
                } else {
                    theme().muted
                }
            })
            .border_color(move || theme().ring.opacity(0.65))
        })
        .transition_colors()
        .duration(move || effective_duration_for(MotionToken::Hover))
        .focus_visible(focus_ring)
}

/// A horizontal 1pt hairline divider between regions.
pub fn divider() -> impl IntoElement {
    view().h(px(1.0)).bg(move || theme().border)
}

/// A vertical 1pt hairline separator for toolbars and title bars.
pub fn toolbar_separator() -> impl IntoElement {
    view()
        .w(px(1.0))
        .h(px(16.0))
        .mx(px(2.0))
        .bg(move || theme().border)
}

/// A section heading with `AccessibilityRole::Header` for screen-reader navigation.
pub fn section_header(title: impl IntoReactive<SharedString>) -> impl IntoElement {
    text(title)
        .role(AccessibilityRole::Header)
        .text_sm()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(move || theme().foreground)
}

/// Centered empty state describing what the view is waiting for and the next step.
pub fn empty_state(
    title: impl IntoReactive<SharedString>,
    hint: impl IntoReactive<SharedString>,
) -> impl IntoElement {
    empty_state_with_action(
        icons::LAYERS,
        title,
        hint,
        None::<(&'static str, Box<dyn Fn()>)>,
    )
}

/// Centered empty state with a 24pt semantic icon and optional primary action (`I05`).
pub fn empty_state_with_action<F>(
    icon_markup: &'static str,
    title: impl IntoReactive<SharedString>,
    hint: impl IntoReactive<SharedString>,
    cta: Option<(impl IntoReactive<SharedString>, F)>,
) -> impl IntoElement
where
    F: Fn() + 'static,
{
    let mut col = view()
        .flex_1()
        .items_center()
        .justify_center()
        .gap_2()
        .p_8()
        .child(
            view()
                .w(px(40.0))
                .h(px(40.0))
                .rounded_full()
                .bg(move || theme().muted)
                .items_center()
                .justify_center()
                .child(icons::svg_icon(icon_markup, 20.0, move || {
                    theme().muted_foreground
                })),
        )
        .child(
            text(title)
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || theme().foreground),
        )
        .child(
            text(hint)
                .text_xs()
                .text_color(move || theme().muted_foreground),
        );
    if let Some((label, on_press)) = cta {
        col = col.child(
            view()
                .pt_1()
                .child(action(ButtonKind::Primary, label, on_press)),
        );
    }
    col
}

/// A short semantic status pill: state is always named in words + glyph/dot, never color alone (`I04`).
pub fn status_badge(
    label: impl IntoReactive<SharedString>,
    tone: impl IntoReactive<ValueTone>,
) -> impl IntoElement {
    let tone_bg = tone.into_reactive();
    let tone_glyph = tone_bg.clone();
    let tone_neutral = tone_bg.clone();
    let tone_neutral_bg = tone_bg.clone();
    let tone_fg = tone_bg.clone();
    let glyph_slot = move |target: ValueTone, markup: &'static str| {
        let t_cond = tone_glyph.clone();
        let t_build = tone_glyph.clone();
        when(
            move || t_cond.get() == target,
            move || {
                let t_color = t_build.clone();
                icons::svg_icon(markup, 11.0, move || t_color.get().foreground_color())
            },
        )
    };
    view()
        .flex_shrink_0()
        .px_2()
        .h(px(22.0))
        .flex_row()
        .items_center()
        .justify_center()
        .gap_1()
        .rounded_full()
        .bg(move || tone_bg.get().surface_color())
        .transition_colors()
        .duration(move || effective_duration_for(MotionToken::Swap))
        .child(
            view()
                .size(px(12.0))
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .child(glyph_slot(ValueTone::Ok, icons::CHECK))
                .child(glyph_slot(ValueTone::Warn, icons::ALERT_TRIANGLE))
                .child(glyph_slot(ValueTone::Bad, icons::ALERT_CIRCLE))
                .child(glyph_slot(ValueTone::Info, icons::INFO))
                .child(when(
                    move || tone_neutral.get() == ValueTone::Neutral,
                    move || {
                        let t = tone_neutral_bg.clone();
                        view()
                            .size(px(6.0))
                            .rounded_full()
                            .bg(move || t.get().foreground_color())
                    },
                )),
        )
        .child(
            text(label)
                .text_xs()
                .tabular_nums()
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || tone_fg.get().foreground_color()),
        )
}

/// A floating bottom feedback toast that occupies zero layout space in the main column (`I09`).
pub fn notice_toast(
    message: impl Fn() -> String + 'static,
    dot_color: impl Fn() -> AdaptiveColor + Copy + 'static,
    on_close: impl Fn() + 'static,
) -> impl IntoElement {
    notice_toast_with_action(
        message,
        dot_color,
        None::<(&'static str, Box<dyn Fn()>)>,
        on_close,
    )
}

/// Floating bottom feedback toast with optional inline action button and `LiveRegion::Polite`
/// announcement (`I09`).
pub fn notice_toast_with_action<F>(
    message: impl Fn() -> String + 'static,
    dot_color: impl Fn() -> AdaptiveColor + Copy + 'static,
    action_cta: Option<(impl IntoReactive<SharedString>, F)>,
    on_close: impl Fn() + 'static,
) -> impl IntoElement
where
    F: Fn() + 'static,
{
    let enter_y = animated_value(0.0);
    let enter_opacity = animated_value(1.0);
    if !untracked(is_reduced_motion) {
        enter_y.set(8.0);
        enter_opacity.set(0.0);
        enter_y.timing(0.0, OVERLAY_ENTER_MS, Easing::EaseOut);
        enter_opacity.timing(1.0, OVERLAY_ENTER_MS, Easing::EaseOut);
    }
    effect(move || {
        if is_reduced_motion() {
            enter_y.set(0.0);
            enter_opacity.set(1.0);
        }
    });

    let mut row = view()
        .accessibility_live_region(|| nsh_core::LiveRegion::Polite)
        .pointer_events(PointerEvents::Auto)
        .flex_row()
        .items_center()
        .gap_2()
        .pl_3()
        .pr_1()
        .py_1p5()
        .min_w(px(0.0))
        .max_w(relative(1.0))
        .rounded(move || radius_tier(RadiusTier::Xl))
        .border_1()
        .border_color(move || theme().border)
        .bg(move || theme().card)
        .shadow_md()
        .bind_translate_y(&enter_y)
        .bind_opacity(&enter_opacity)
        .child(view().size_2().flex_shrink_0().rounded_full().bg(dot_color))
        .child(
            text(message)
                .min_w(px(0.0))
                .flex_shrink(1.0)
                .number_of_lines(4)
                .truncate()
                .text_xs()
                .text_color(move || theme().foreground),
        );
    if let Some((action_label, on_action)) = action_cta {
        row = row.child(
            view()
                .flex_shrink_0()
                .child(action_sm(ButtonKind::Ghost, action_label, on_action)),
        );
    }
    row.child({
        let dismiss_label =
            move || SharedString::from(i18n::tr(bento_locale(), CopyKey::DismissNotice));
        icon_action_with_tip(
            IconKind::Subtle,
            icons::CLOSE,
            dismiss_label,
            dismiss_label,
            || false,
            on_close,
        )
    })
}

fn modal_card_frame(max_width: f32, content: impl IntoElement) -> View {
    let enter_scale = animated_value(1.0);
    let enter_y = animated_value(0.0);
    let enter_opacity = animated_value(1.0);
    if !untracked(is_reduced_motion) {
        enter_scale.set(DIALOG_ENTER_SCALE);
        enter_y.set(OVERLAY_SHIFT_PT);
        enter_opacity.set(0.0);
        enter_scale.timing(1.0, OVERLAY_ENTER_MS, Easing::EaseOut);
        enter_y.timing(0.0, OVERLAY_ENTER_MS, Easing::EaseOut);
        enter_opacity.timing(1.0, OVERLAY_ENTER_MS, Easing::EaseOut);
    }
    effect(move || {
        if is_reduced_motion() {
            enter_scale.set(1.0);
            enter_y.set(0.0);
            enter_opacity.set(1.0);
        }
    });

    view()
        .w_full()
        .max_w(px(max_width))
        .mx_4()
        .gap_4()
        .p_6()
        .rounded(move || radius_tier(RadiusTier::Xl))
        .border_1()
        .border_color(move || theme().border)
        .bg(move || theme().card)
        .shadow_lg()
        .bind_scale(&enter_scale)
        .bind_translate_y(&enter_y)
        .bind_opacity(&enter_opacity)
        .child(content)
}

/// Shared modal dialog frame: theme scrim backdrop + centered card with
/// consistent border, radius, elevation, Escape/backdrop cancel, and FadeInUp motion.
pub fn modal_dialog(
    max_width: f32,
    on_cancel: impl Fn() + 'static,
    content: impl IntoElement,
) -> impl IntoElement {
    dialog()
        .on_cancel(on_cancel)
        .flex_1()
        .items_center()
        .justify_center()
        .bg(move || color("scrim"))
        .child(modal_card_frame(max_width, content))
}

/// Non-dismissible modal dialog frame for in-flight progress (e.g. batch import).
pub fn progress_modal_dialog(max_width: f32, content: impl IntoElement) -> impl IntoElement {
    dialog()
        .flex_1()
        .items_center()
        .justify_center()
        .bg(move || color("scrim"))
        .child(modal_card_frame(max_width, content))
}

/// A two-column metadata row with a fixed muted label on the left and a value element on the right.
pub fn meta_row(
    label: impl IntoReactive<SharedString>,
    value: impl IntoElement,
) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_3()
        .child(
            text(label)
                .flex_shrink_0()
                .text_xs()
                .text_color(move || theme().muted_foreground),
        )
        .child(value)
}

/// A labeled form field wrapper (`label` above `control`).
pub fn form_field(
    label: impl IntoReactive<SharedString>,
    control: impl IntoElement,
) -> impl IntoElement {
    view()
        .gap_1()
        .child(
            text(label)
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || theme().muted_foreground),
        )
        .child(control)
}

/// A labeled form field wrapper with optional helper hint and reactive error feedback (`I02`).
pub fn form_field_with_feedback(
    label: impl IntoReactive<SharedString>,
    helper: Option<impl IntoReactive<SharedString>>,
    error: impl Fn() -> Option<String> + Copy + 'static,
    control: impl IntoElement,
) -> impl IntoElement {
    let mut col = view()
        .gap_1()
        .child(
            text(label)
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || theme().muted_foreground),
        )
        .child(control);
    if let Some(hint) = helper {
        col = col.child(
            text(hint)
                .text_xs()
                .text_color(move || theme().muted_foreground),
        );
    }
    col.child(when(
        move || error().is_some(),
        move || {
            view()
                .flex_row()
                .items_center()
                .gap_1()
                .child(icons::svg_icon(icons::ALERT_CIRCLE, 12.0, move || {
                    theme().destructive
                }))
                .child(
                    text(move || error().unwrap_or_default())
                        .text_xs()
                        .text_color(move || theme().destructive),
                )
        },
    ))
}

/// Standard interactive card surface style helper highlighting selected borders (`I01`).
pub fn interactive_card_border(s: StyleRefinement, selected: bool) -> StyleRefinement {
    s.border_1()
        .border_color(move || {
            if selected {
                theme().primary
            } else {
                theme().border
            }
        })
        .bg(move || {
            if selected {
                theme().accent
            } else {
                theme().card
            }
        })
}

/// Standard confirmation modal dialog with optional warning icon, description, custom content slot,
/// platform-ordered Cancel / Confirm buttons, and `AccessibilityRole::Header` title (`I07`).
#[allow(clippy::too_many_arguments)]
pub fn confirm_dialog(
    max_width: f32,
    danger_icon: bool,
    title: impl IntoReactive<SharedString>,
    description: impl IntoReactive<SharedString>,
    extra: Option<AnyElement>,
    cancel_label: impl IntoReactive<SharedString>,
    confirm_label: impl IntoReactive<SharedString>,
    confirm_kind: ButtonKind,
    on_cancel: impl Fn() + Clone + 'static,
    on_confirm: impl Fn() + 'static,
) -> impl IntoElement {
    let title_view = text(title)
        .role(AccessibilityRole::Header)
        .text_base()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(move || theme().foreground);

    let header = if danger_icon {
        view()
            .flex_row()
            .items_center()
            .gap_2p5()
            .child(icons::svg_icon(icons::ALERT_TRIANGLE, 18.0, move || {
                theme().destructive
            }))
            .child(title_view)
            .into_element()
    } else {
        title_view.into_element()
    };

    let body = view().gap_4().child(header).child(
        text(description)
            .text_xs()
            .text_color(move || theme().muted_foreground),
    );
    let body = if let Some(extra_el) = extra {
        body.child(extra_el)
    } else {
        body
    };

    let cancel_btn = action(ButtonKind::Secondary, cancel_label, on_cancel.clone());
    let confirm_btn = action(confirm_kind, confirm_label, on_confirm);
    let footer = if cfg!(target_os = "macos") {
        view()
            .flex_row()
            .justify_end()
            .gap_2()
            .child(cancel_btn)
            .child(confirm_btn)
    } else {
        view()
            .flex_row()
            .justify_end()
            .gap_2()
            .child(confirm_btn)
            .child(cancel_btn)
    };

    modal_dialog(max_width, on_cancel, body.child(footer))
}

/// Structured inner layout for [`progress_modal_dialog`] with fixed title, stage caption,
/// `F01` progress bar (determinate or indeterminate), and optional fixed cancel slot (`I08`).
pub fn progress_modal_content(
    title: impl IntoReactive<SharedString>,
    stage: impl IntoReactive<SharedString>,
    progress: impl Fn() -> Option<f32> + Copy + 'static,
    canceling: impl Fn() -> bool + Copy + 'static,
    cancel_label: Option<impl IntoReactive<SharedString>>,
    on_cancel: Option<impl Fn() + 'static>,
) -> impl IntoElement {
    let title_rc = title.into_reactive();
    let title_a11y = title_rc.clone().map(Some);
    let title_a11y_indet = title_a11y.clone();
    let mut root = view()
        .gap_3()
        .child(section_header(title_rc))
        .child(
            text(stage)
                .text_xs()
                .text_color(move || theme().muted_foreground),
        )
        .child(
            view()
                .gap_1p5()
                .child(when(
                    move || progress().is_none(),
                    move || progress_bar_indeterminate(title_a11y_indet.clone()),
                ))
                .child(when(
                    move || progress().is_some(),
                    move || {
                        view()
                            .gap_1()
                            .child(
                                text(move || {
                                    format!("{:.0}%", progress().unwrap_or(0.0).clamp(0.0, 100.0))
                                })
                                .text_xs()
                                .tabular_nums()
                                .text_right()
                                .text_color(move || theme().foreground),
                            )
                            .child(progress_bar(
                                move || progress().unwrap_or(0.0),
                                title_a11y.clone(),
                            ))
                    },
                )),
        );
    if let (Some(label), Some(cb)) = (cancel_label, on_cancel) {
        root = root.child(view().flex_row().justify_end().child(action_sm(
            ButtonKind::Secondary,
            label,
            move || {
                if !canceling() {
                    cb();
                }
            },
        )));
    }
    root
}

/// Semantic skeleton placeholder block (`B` pulse suppressed under `is_reduced_motion()`,
/// hidden from screen readers as decorative placeholder geometry, `I06`).
pub fn skeleton_block(w: f32, h: f32, r: f32) -> View {
    view()
        .accessible(false)
        .w(px(w))
        .h(px(h))
        .rounded(px(r))
        .bg(move || theme().muted)
        .style_when(move || !is_reduced_motion(), |s| s.animate_pulse())
}

/// Semantic single-line text skeleton placeholder bar (`I06`).
pub fn skeleton_bar(w: f32, h: f32) -> View {
    view()
        .accessible(false)
        .w(px(w))
        .h(px(h))
        .rounded(px((h * 0.5).clamp(3.0, 6.0)))
        .bg(move || theme().muted)
        .style_when(move || !is_reduced_motion(), |s| s.animate_pulse())
}

/// Shared loading / error-with-retry / ready body wrapper for async screens (`I05`).
pub fn async_state_shell<FReady, EReady>(
    is_loading_empty: impl Fn() -> bool + Copy + 'static,
    error_when_empty: impl Fn() -> Option<String> + Copy + 'static,
    on_retry: impl Fn() + Copy + 'static,
    ready: FReady,
) -> impl IntoElement
where
    FReady: Fn() -> EReady + 'static,
    EReady: IntoElement + 'static,
{
    async_state_shell_with_stale(
        is_loading_empty,
        || false,
        error_when_empty,
        on_retry,
        ready,
    )
}

/// Variant of [`async_state_shell`] supporting `is_refreshing_stale`: keeps already-loaded content
/// visible under a thin top progress bar while refreshing in the background (no blank flash, `I05`).
pub fn async_state_shell_with_stale<FReady, EReady>(
    is_loading_empty: impl Fn() -> bool + Copy + 'static,
    is_refreshing_stale: impl Fn() -> bool + Copy + 'static,
    error_when_empty: impl Fn() -> Option<String> + Copy + 'static,
    on_retry: impl Fn() + Copy + 'static,
    ready: FReady,
) -> impl IntoElement
where
    FReady: Fn() -> EReady + 'static,
    EReady: IntoElement + 'static,
{
    let ready = std::rc::Rc::new(ready);
    when(is_loading_empty, || {
        view()
            .flex_1()
            .items_center()
            .justify_center()
            .gap_3()
            .p_6()
            .child(
                view()
                    .w(px(160.0))
                    .child(progress_bar_indeterminate(move || {
                        SharedString::from(i18n::tr(bento_locale(), CopyKey::Loading))
                    })),
            )
            .child(
                text(move || i18n::tr(bento_locale(), CopyKey::Loading))
                    .text_sm()
                    .text_color(move || theme().muted_foreground),
            )
    })
    .otherwise(move || {
        let ready_inner = std::rc::Rc::clone(&ready);
        when(
            move || error_when_empty().is_some(),
            move || {
                view()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .gap_3()
                    .px_6()
                    .child(
                        view()
                            .w(px(36.0))
                            .h(px(36.0))
                            .rounded_full()
                            .bg(move || theme().destructive.opacity(0.14))
                            .items_center()
                            .justify_center()
                            .child(icons::svg_icon(icons::ALERT_TRIANGLE, 18.0, move || {
                                theme().destructive
                            })),
                    )
                    .child(
                        text(move || error_when_empty().unwrap_or_default())
                            .text_sm()
                            .text_color(move || theme().destructive),
                    )
                    .child(action(
                        ButtonKind::Primary,
                        move || SharedString::from(i18n::tr(bento_locale(), CopyKey::Retry)),
                        on_retry,
                    ))
            },
        )
        .otherwise(move || {
            view()
                .flex_1()
                .min_h(px(0.0))
                .child(when(is_refreshing_stale, || {
                    view().w_full().child(progress_bar_indeterminate(move || {
                        SharedString::from(i18n::tr(bento_locale(), CopyKey::Loading))
                    }))
                }))
                .child((ready_inner)().into_element())
        })
    })
}

/// Table header bar container aligned with [`table_row_shell`] (`K03`).
pub fn table_header_bar() -> View {
    view()
        .w_full()
        .flex_row()
        .items_center()
        .px_3()
        .py_1p5()
        .border_b_1()
        .border_color(move || theme().border)
        .bg(move || theme().muted)
}

/// Column header label inside [`table_header_bar`] supporting optional end-alignment (`K03`).
pub fn table_header_cell(
    label: impl IntoReactive<SharedString>,
    align_end: bool,
) -> impl IntoElement {
    let txt = text(label)
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(move || theme().muted_foreground);
    if align_end { txt.text_right() } else { txt }
}

/// Semantic single-value scroll container placing horizontal/bottom padding inside the scroll
/// viewport so overlay scrollbars stay flush against the outer edge (`ISSUE-011`).
pub fn page_scroll_body(pad_x: f32, pad_bottom: f32, content: impl IntoElement) -> Scroll {
    scroll()
        .w_full()
        .flex_1()
        .min_h(px(0.0))
        .keyboard_dismiss_mode(KeyboardDismissMode::Interactive)
        .child(
            view()
                .w_full()
                .px(px(pad_x))
                .pb(px(pad_bottom))
                .child(content),
        )
}

/// Adaptive variant of [`page_scroll_body`] reading [`crate::responsive::page_horizontal_padding`]
/// and [`crate::responsive::bottom_scroll_clearance`] reactively (`ISSUE-011`).
pub fn page_scroll_body_adaptive(content: impl IntoElement) -> Scroll {
    scroll()
        .w_full()
        .flex_1()
        .min_h(px(0.0))
        .keyboard_dismiss_mode(KeyboardDismissMode::Interactive)
        .child(
            view()
                .w_full()
                .pl(move || px(crate::responsive::page_horizontal_padding().0))
                .pr(move || px(crate::responsive::page_horizontal_padding().1))
                .pb(move || px(crate::responsive::bottom_scroll_clearance()))
                .child(content),
        )
}

/// Adaptive variant of [`page_scroll_body`] that also places
/// [`crate::responsive::LayoutMetrics::page_padding`] (`12pt` mobile / `20pt` desktop) at the top
/// of the scroll content, for full-height screens without a separate header spacer above the scroll
/// viewport (so content clears the top bar at rest while still scrolling cleanly beneath it).
pub fn page_scroll_body_adaptive_padded(content: impl IntoElement) -> Scroll {
    scroll()
        .w_full()
        .flex_1()
        .min_h(px(0.0))
        .keyboard_dismiss_mode(KeyboardDismissMode::Interactive)
        .child(
            view()
                .w_full()
                .pt(move || px(crate::responsive::LayoutMetrics::current().page_padding))
                .pl(move || px(crate::responsive::page_horizontal_padding().0))
                .pr(move || px(crate::responsive::page_horizontal_padding().1))
                .pb(move || px(crate::responsive::bottom_scroll_clearance()))
                .child(content),
        )
}

/// Virtualized-safe table/list row shell using [`ControlDensity`] height, `H` hover wash,
/// and `I` selection surface — zero per-row press scale or animations (`K03`).
pub fn table_row_shell(
    density: impl Fn() -> ControlDensity + Copy + 'static,
    selected: impl Fn() -> bool + Copy + 'static,
) -> View {
    view()
        .w_full()
        .h(move || px(density().row_height()))
        .px_3()
        .flex_row()
        .items_center()
        .border_b_1()
        .border_color(move || theme().border)
        .bg(move || {
            if selected() {
                theme().accent
            } else {
                theme().card
            }
        })
        .hover(move |s| {
            s.bg(move || {
                if selected() {
                    theme().accent
                } else {
                    theme().muted
                }
            })
        })
        .transition_colors()
        .duration(move || effective_duration_for(MotionToken::Hover))
}
