//! Skeleton placeholders and async loading/error/stale-refresh shells (`I05`, `I06`).

use nsh_base::theme;
use nsh_core::prelude::*;

use crate::i18n::{self, CopyKey, bento_locale};
use crate::motion::is_reduced_motion;

use super::super::button::{ButtonKind, action};
use super::super::icons;
use super::super::progress::progress_bar_indeterminate;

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
