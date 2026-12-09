//! Shared settings layout primitives: setting rows, icon section titles,
//! close-behavior selectors, and accent-color pickers.

use nsh_base::{button as base_button, theme};
use nsh_core::color::Hsla;
use nsh_core::prelude::*;

use crate::i18n::{self, bento_locale, BentoLocale, CopyKey};
use crate::shell::{CloseBehavior, NoticeCenter};
use crate::theme_accent::{normalize_hex, ACCENT_PRESETS};

use super::button::{action_sm, segmented_text_group, segmented_text_item, ButtonKind};
use super::icons;
use super::input::{radio_option_labeled, text_field};
use super::surface::section_header;
use super::{focus_ring, MOTION_FAST_MS};

/// A two-column setting row with title & description on the left and a control on the right.
pub fn setting_row(
    title: impl IntoReactive<SharedString>,
    description: impl IntoReactive<SharedString>,
    control: impl IntoElement,
) -> impl IntoElement {
    view()
        .w_full()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_4()
        .py_1()
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .gap(px(2.0))
                .child(
                    text(title)
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || theme().foreground),
                )
                .child(
                    text(description)
                        .text_xs()
                        .text_color(move || theme().muted_foreground),
                ),
        )
        .child(view().flex_shrink_0().child(control))
}

/// A section heading preceded by a 16pt semantic primary-tinted SVG icon.
pub fn section_title_with_icon(
    icon_markup: &'static str,
    title: impl IntoReactive<SharedString>,
) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .gap_2()
        .child(icons::svg_icon(icon_markup, 16.0, move || theme().primary))
        .child(section_header(title))
}

/// Compact 3-segment selector (`Ask` / `Tray` / `Exit`) for [`CloseBehavior`],
/// reacting live to [`bento_locale()`].
pub fn close_behavior_selector(
    current: impl Fn() -> CloseBehavior + Copy + 'static,
    on_change: impl Fn(CloseBehavior) + Copy + 'static,
) -> impl IntoElement {
    let item = |behavior: CloseBehavior| {
        segmented_text_item(
            move || current() == behavior,
            move || SharedString::from(behavior.localized_label(bento_locale())),
            move || on_change(behavior),
        )
    };
    segmented_text_group()
        .child(item(CloseBehavior::Ask))
        .child(item(CloseBehavior::Tray))
        .child(item(CloseBehavior::Exit))
}

/// Stacked 3-option radio group (`Ask` / `Tray` / `Exit`) with localized descriptions
/// for [`CloseBehavior`].
pub fn close_behavior_radio_group(
    current: impl Fn() -> CloseBehavior + Copy + 'static,
    on_change: impl Fn(CloseBehavior) + Copy + 'static,
) -> impl IntoElement {
    let option = |behavior: CloseBehavior, desc_key: CopyKey| {
        let label = move || SharedString::from(behavior.localized_label(bento_locale()));
        radio_option_labeled(
            move || current() == behavior,
            label,
            move || SharedString::from(i18n::tr(bento_locale(), desc_key)),
            label,
            move || on_change(behavior),
        )
    };
    view()
        .w_full()
        .gap_2()
        .child(option(CloseBehavior::Ask, CopyKey::CloseBehaviorAskDesc))
        .child(option(CloseBehavior::Tray, CopyKey::CloseBehaviorTrayDesc))
        .child(option(CloseBehavior::Exit, CopyKey::CloseBehaviorExitDesc))
}

fn accent_chip(
    active: impl Fn() -> bool + Copy + 'static,
    dot_color: impl IntoReactive<AdaptiveColor>,
    label: impl IntoReactive<SharedString>,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    let label = label.into_reactive();
    let a11y_label = label.clone().map(Some);
    let mut btn = base_button()
        .on_press(on_press)
        .selected(active)
        .accessibility_label(a11y_label)
        .h(px(30.0))
        .px_2p5()
        .flex_row()
        .items_center()
        .gap_1p5()
        .rounded_full()
        .border_1()
        .border_color(move || {
            if active() {
                theme().primary
            } else {
                theme().border
            }
        })
        .bg(move || {
            if active() {
                theme().accent
            } else {
                theme().muted
            }
        })
        .hover(move |s| {
            s.bg(move || {
                if active() {
                    theme().accent
                } else {
                    theme().secondary
                }
            })
        })
        .transition_transform()
        .duration(move || if reduce_motion() { 0.0 } else { MOTION_FAST_MS })
        .focus_visible(focus_ring);
    if !reduce_motion() {
        btn = btn.active(|s| s.scale(0.97));
    }
    btn.child(view().w(px(12.0)).h(px(12.0)).rounded_full().bg(dot_color))
        .child(
            text(label)
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || {
                    if active() {
                        theme().accent_foreground
                    } else {
                        theme().foreground
                    }
                }),
        )
}

/// Shared accent color preset chips + custom `#RRGGBB` Hex picker backed by
/// [`crate::theme_accent::ACCENT_PRESETS`] and [`crate::theme_accent::normalize_hex`].
///
/// Pass `default_dot_color = Some(primary)` to include a leading `"Default"` chip
/// that emits `"default"`.
pub fn accent_color_picker(
    current: impl Fn() -> String + Copy + 'static,
    default_dot_color: Option<AdaptiveColor>,
    on_select: impl Fn(String) + Copy + 'static,
) -> impl IntoElement {
    let initial_custom = untracked(|| {
        let cur = current();
        if cur.trim().starts_with('#') {
            cur
        } else {
            String::new()
        }
    });
    let custom_hex = signal(initial_custom);
    let invalid_hex = signal(false);

    let mut chips = view().flex_row().flex_wrap().items_center().gap_1p5();
    if let Some(default_color) = default_dot_color {
        chips = chips.child(accent_chip(
            move || {
                let cur = current();
                let trimmed = cur.trim();
                trimmed.is_empty() || trimmed.eq_ignore_ascii_case("default")
            },
            default_color,
            move || SharedString::from(i18n::tr(bento_locale(), CopyKey::AccentDefault)),
            move || {
                custom_hex.set(String::new());
                invalid_hex.set(false);
                on_select("default".to_owned());
            },
        ));
    }
    for preset in ACCENT_PRESETS {
        let pid = preset.id;
        let dot_color = AdaptiveColor::from(Hsla::parse_hex(preset.hex).unwrap_or_default());
        chips = chips.child(accent_chip(
            move || current().trim().eq_ignore_ascii_case(pid),
            dot_color,
            move || {
                SharedString::from(match bento_locale() {
                    BentoLocale::ZhCn => preset.name_zh,
                    BentoLocale::EnUs => preset.name_en,
                })
            },
            move || {
                custom_hex.set(String::new());
                invalid_hex.set(false);
                on_select(pid.to_owned());
            },
        ));
    }

    let apply_custom = move || {
        let raw = custom_hex.get_untracked();
        if let Some(norm) = normalize_hex(&raw) {
            invalid_hex.set(false);
            custom_hex.set(norm.clone());
            on_select(norm);
        } else {
            invalid_hex.set(true);
            let msg = i18n::tr(crate::i18n::bento_locale_untracked(), CopyKey::AccentInvalidHex);
            NoticeCenter::global().notify_bad(msg);
        }
    };
    let apply_submit = apply_custom;

    view()
        .w_full()
        .gap_2p5()
        .child(chips)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .child(
                    view().flex_1().min_w(px(0.0)).child(
                        text_field(
                            move || custom_hex.get(),
                            move || i18n::tr(bento_locale(), CopyKey::AccentCustomPlaceholder).to_owned(),
                            move |v: &str| {
                                invalid_hex.set(false);
                                custom_hex.set(v.to_owned());
                            },
                        )
                        .label(move || {
                            SharedString::from(i18n::tr(
                                bento_locale(),
                                CopyKey::AccentCustomPlaceholder,
                            ))
                        })
                        .on_submit(move |_: &str| apply_submit()),
                    ),
                )
                .child(action_sm(
                    ButtonKind::Primary,
                    move || SharedString::from(i18n::tr(bento_locale(), CopyKey::AccentApply)),
                    apply_custom,
                )),
        )
        .child(when(
            move || invalid_hex.get(),
            || {
                text(move || i18n::tr(bento_locale(), CopyKey::AccentInvalidHex))
                    .text_xs()
                    .text_color(move || theme().destructive)
            },
        ))
}
