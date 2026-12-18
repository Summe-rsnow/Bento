//! Linear progress bar with theme tokens, `H` value tracking, `B` indeterminate pulse,
//! and right-aligned `.tabular_nums()` numeric readout (`F01`).

use nsh_base::{progress, theme};
use nsh_core::prelude::*;

use crate::motion::{MotionToken, effective_duration_for, is_reduced_motion};

/// A horizontal determinate progress bar (`0.0..=100.0`).
///
/// Tracks the latest target with `H` (`120ms`) and snaps immediately (`I`) on reset (`<= 0.0`)
/// or when [`is_reduced_motion()`] is active.
pub fn progress_bar<M>(
    value: impl Fn() -> f32 + Copy + 'static,
    accessibility_label: impl nsh_core::element::IntoProp<Option<SharedString>, M>,
) -> impl IntoElement {
    progress()
        .value(value)
        .accessibility_label(accessibility_label)
        .w_full()
        .track_style(|s| {
            s.w_full()
                .h(px(6.0))
                .rounded_full()
                .overflow_hidden()
                .bg(move || theme().muted)
        })
        .indicator_style(move |s| {
            s.h_full()
                .rounded_full()
                .bg(move || theme().primary)
                .transition_all()
                .duration(move || {
                    if value() <= 0.0 {
                        0.0
                    } else {
                        effective_duration_for(MotionToken::Hover)
                    }
                })
        })
}

/// Determinate [`progress_bar`] paired with a label and right-aligned `.tabular_nums()`
/// percentage readout (`0%`..`100%`).
pub fn progress_bar_labeled(
    label: impl IntoReactive<SharedString>,
    value: impl Fn() -> f32 + Copy + 'static,
) -> impl IntoElement {
    let label = label.into_reactive();
    let a11y = label.clone().map(Some);
    view()
        .w_full()
        .gap_1()
        .child(
            view()
                .w_full()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    text(label)
                        .text_xs()
                        .text_color(move || theme().muted_foreground),
                )
                .child(
                    text(move || format!("{:.0}%", value().clamp(0.0, 100.0)))
                        .min_w(px(36.0))
                        .text_right()
                        .text_xs()
                        .tabular_nums()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || theme().foreground),
                ),
        )
        .child(progress_bar(value, a11y))
}

/// An indeterminate progress bar (`B` busy indicator) that automatically pauses
/// visual pulse when [`is_reduced_motion()`] is active.
pub fn progress_bar_indeterminate<M>(
    accessibility_label: impl nsh_core::element::IntoProp<Option<SharedString>, M>,
) -> impl IntoElement {
    progress()
        .indeterminate(true)
        .accessibility_label(accessibility_label)
        .w_full()
        .track_style(|s| {
            s.w_full()
                .h(px(6.0))
                .rounded_full()
                .overflow_hidden()
                .bg(move || theme().muted)
        })
        .indicator_style(|s| {
            s.h_full()
                .rounded_full()
                .bg(move || theme().primary)
                .style_when(move || !is_reduced_motion(), |s| s.animate_pulse())
        })
}
