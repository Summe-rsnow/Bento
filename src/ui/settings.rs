//! Shared settings layout primitives: setting rows, icon section titles,
//! close-behavior selectors, and accent-color pickers.

use std::rc::Rc;

use nsh_base::{button as base_button, theme};
use nsh_core::color::Hsla;
use nsh_core::geometry::Axis;
use nsh_core::prelude::*;

use crate::i18n::{self, BentoLocale, CopyKey, bento_locale};
use crate::shell::{CloseBehavior, NoticeCenter};
use crate::theme_accent::{ACCENT_PRESETS, normalize_hex, try_system_accent_color};

use super::button::{ButtonKind, action_sm, segmented_text_group, segmented_text_item};
use super::icons::{self, svg_icon};
use super::input::text_field;
use super::nav::{RovingRadioItem, roving_radio_group};
use super::surface::section_header;
use super::{RadiusTier, focus_ring, radius_tier};
use crate::motion::{
    MotionPreference, MotionToken, PRESS_SCALE, effective_duration_for, effective_scale,
    is_reduced_motion,
};

/// A two-column setting row with title & description on the left and a control on the right.
/// Automatically stacks vertically in narrow containers (`min_w(220pt)` text column + `flex_wrap`).
pub fn setting_row(
    title: impl IntoReactive<SharedString>,
    description: impl IntoReactive<SharedString>,
    control: impl IntoElement,
) -> impl IntoElement {
    view()
        .w_full()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_4()
        .py_1()
        .child(
            view()
                .flex_1()
                .min_w(px(220.0))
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

/// Responsive setting row: stacks vertically with a >=44pt touch target wrapper on mobile,
/// and delegates to [`setting_row`] on desktop.
pub fn responsive_setting_row(
    is_mobile: bool,
    title: impl IntoReactive<SharedString>,
    description: impl IntoReactive<SharedString>,
    control: impl IntoElement,
) -> impl IntoElement {
    if is_mobile {
        view()
            .w_full()
            .py_1()
            .gap_2()
            .child(
                view()
                    .w_full()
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
            .child(
                view()
                    .w_full()
                    .min_h(px(44.0))
                    .items_start()
                    .justify_center()
                    .child(control),
            )
            .into_element()
    } else {
        setting_row(title, description, control).into_element()
    }
}

/// Wraps a control in a >=44pt touch target container on mobile while passing through unchanged on desktop.
pub fn touch_wrap(is_mobile: bool, el: AnyElement) -> AnyElement {
    if is_mobile {
        view()
            .min_h(px(44.0))
            .justify_center()
            .child(el)
            .into_element()
    } else {
        el
    }
}

/// Clickable setting row with `H` hover wash, `focus_ring`, optional trailing value text,
/// and a leading chevron indicator (`§04 G01`).
pub fn setting_row_action(
    title: impl IntoReactive<SharedString>,
    description: impl IntoReactive<SharedString>,
    value_label: Option<impl IntoReactive<SharedString>>,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    let mut row = base_button()
        .on_press(on_press)
        .w_full()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_3()
        .px_2p5()
        .py_2()
        .rounded(move || radius_tier(RadiusTier::Md))
        .hover(|s| s.bg(move || theme().accent))
        .active(|s| s.bg(move || theme().muted))
        .transition_colors()
        .duration(move || effective_duration_for(MotionToken::Hover))
        .focus_visible(focus_ring)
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
        );
    let mut trailing = view().flex_shrink_0().flex_row().items_center().gap_1p5();
    if let Some(val) = value_label {
        trailing = trailing.child(
            text(val)
                .text_xs()
                .text_color(move || theme().muted_foreground),
        );
    }
    row = row.child(
        trailing.child(svg_icon(icons::CHEVRON_RIGHT, 14.0, move || {
            theme().muted_foreground
        })),
    );
    row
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

/// Stacked 3-option radio group (`Ask` / `Tray` / `Exit`) with localized descriptions,
/// roving arrow-key navigation, and immediate focus transfer on mouse clicks.
pub fn close_behavior_radio_group(
    current: impl Fn() -> CloseBehavior + Copy + 'static,
    on_change: impl Fn(CloseBehavior) + Copy + 'static,
) -> impl IntoElement {
    let option = |behavior: CloseBehavior, desc_key: CopyKey| {
        let label =
            (move || SharedString::from(behavior.localized_label(bento_locale()))).into_reactive();
        RovingRadioItem {
            selected: Rc::new(move || current() == behavior),
            title: label.clone(),
            subtitle: (move || SharedString::from(i18n::tr(bento_locale(), desc_key)))
                .into_reactive(),
            accessibility_label: label,
            on_select: Rc::new(move || on_change(behavior)),
        }
    };
    roving_radio_group(
        Axis::Vertical,
        vec![
            option(CloseBehavior::Ask, CopyKey::CloseBehaviorAskDesc),
            option(CloseBehavior::Tray, CopyKey::CloseBehaviorTrayDesc),
            option(CloseBehavior::Exit, CopyKey::CloseBehaviorExitDesc),
        ],
    )
}

/// Adaptive [`CloseBehavior`] picker rendering inline segments on wide layouts and a stacked
/// radio group when `compact()` is true (`§04 G03`).
pub fn close_behavior_picker(
    compact: impl Fn() -> bool + Copy + 'static,
    current: impl Fn() -> CloseBehavior + Copy + 'static,
    on_change: impl Fn(CloseBehavior) + Copy + 'static,
) -> impl IntoElement {
    when(compact, move || {
        close_behavior_radio_group(current, on_change)
    })
    .otherwise(move || close_behavior_selector(current, on_change))
}

fn accent_chip(
    id: impl AsRef<str>,
    active: impl Fn() -> bool + Copy + 'static,
    dot_color: impl IntoReactive<AdaptiveColor>,
    label: impl IntoReactive<SharedString>,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    let label = label.into_reactive();
    let a11y_label = label.clone().map(Some);
    let btn = base_button()
        .test_id(id.as_ref())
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
        .active(|s| s.scale(move || effective_scale(PRESS_SCALE)))
        .transition()
        .ease_in_out()
        .duration(move || effective_duration_for(MotionToken::Selection))
        .focus_visible(focus_ring);
    let dot_rx = dot_color.into_reactive();
    let dot_check = dot_rx.clone();
    btn.child(
        view()
            .w(px(14.0))
            .h(px(14.0))
            .rounded_full()
            .bg(dot_rx)
            .items_center()
            .justify_center()
            .style_when(active, |s| s.border_1().border_color(move || theme().ring))
            .child(when(active, move || {
                let dot_check = dot_check.clone();
                svg_icon(icons::CHECK, 9.0, move || {
                    let c = dot_check.get();
                    AdaptiveColor::new(c.light.readable_text(), c.dark.readable_text())
                })
            })),
    )
    .child(
        text(label)
            .text_xs()
            .style_when(move || !is_reduced_motion(), |s| s.transition_colors())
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
    let current_memo = computed(current);
    let initial_cur = current_memo.get_untracked();
    let initial_custom = if initial_cur.trim().starts_with('#') {
        initial_cur.clone()
    } else {
        String::new()
    };
    let custom_hex = signal(initial_custom);
    let last_external = stored(initial_cur);
    let invalid_hex = signal(false);

    effect(move || {
        let cur = current_memo.get();
        if last_external.replace(cur.clone()) != cur {
            let next_custom = if cur.trim().starts_with('#') {
                cur
            } else {
                String::new()
            };
            untracked(|| {
                custom_hex.set(next_custom);
                invalid_hex.set(false);
            });
        }
    });

    let mut chips = view().flex_row().flex_wrap().items_center().gap_1p5();
    chips = chips.child(accent_chip(
        "accent-chip-system",
        move || current().trim().eq_ignore_ascii_case("system"),
        move || try_system_accent_color().unwrap_or_else(|| theme().primary),
        move || SharedString::from(i18n::tr(bento_locale(), CopyKey::AccentSystem)),
        move || {
            custom_hex.set(String::new());
            invalid_hex.set(false);
            on_select("system".to_owned());
        },
    ));
    if let Some(default_color) = default_dot_color {
        chips = chips.child(accent_chip(
            "accent-chip-default",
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
            format!("accent-chip-{pid}"),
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
            let msg = i18n::tr(
                crate::i18n::bento_locale_untracked(),
                CopyKey::AccentInvalidHex,
            );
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
                            move || {
                                i18n::tr(bento_locale(), CopyKey::AccentCustomPlaceholder)
                                    .to_owned()
                            },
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
                        .auto_correct(false)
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

/// Segmented 3-state selector (`System` / `Full Motion` / `Reduced`) driving [`crate::motion::MotionPreference`].
pub fn motion_preference_picker(
    current: impl Fn() -> MotionPreference + Copy + 'static,
    on_select: impl Fn(MotionPreference) + Clone + 'static,
) -> impl IntoElement {
    let item = |pref: MotionPreference, key: CopyKey| {
        let on_select = on_select.clone();
        segmented_text_item(
            move || current() == pref,
            move || SharedString::from(i18n::tr(bento_locale(), key)),
            move || on_select(pref),
        )
    };
    segmented_text_group()
        .child(item(MotionPreference::System, CopyKey::MotionPrefSystem))
        .child(item(MotionPreference::Full, CopyKey::MotionPrefFull))
        .child(item(MotionPreference::Reduced, CopyKey::MotionPrefReduced))
}
