//! Modal, confirmation, and progress dialog shells (`I07`, `I08`).

use nsh_base::{dialog, theme};
use nsh_core::prelude::*;

use crate::motion::{
    DIALOG_ENTER_SCALE, OVERLAY_ENTER_MS, OVERLAY_SHIFT_PT, is_reduced_motion,
};

use super::super::button::{ButtonKind, action, action_sm};
use super::super::progress::{progress_bar, progress_bar_indeterminate};
use super::super::{RadiusTier, color, icons, radius_tier};
use super::section_header;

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
