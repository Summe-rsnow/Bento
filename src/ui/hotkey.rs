//! Reusable global hotkey display badge and interactive shortcut editor controls.

use std::rc::Rc;

use nsh_base::{button as base_button, theme};
use nsh_core::prelude::*;

use crate::hotkey::{HotkeyBinding, HotkeyStatus};
use crate::i18n::{self, CopyKey, bento_locale};
use crate::motion::{MotionToken, PRESS_SCALE, effective_duration_for, effective_scale};

use super::button::{ButtonKind, action_busy, hint_tooltip};
use super::icons::{self, svg_icon};
use super::input::{text_field, toggle_switch_labeled};
use super::nav::filter_chip;
use super::surface::status_badge;
use super::{RadiusTier, ValueTone, focus_ring, mono_font, radius_tier};

/// Built-in global hotkey preset combinations offered by [`hotkey_editor`].
pub const DEFAULT_HOTKEY_PRESETS: &[&str] = &["alt+space", "ctrl+shift+space", "ctrl+alt+f"];

/// Compact monospace keycap badge displaying a formatted shortcut (e.g. `"Alt+Space"`).
///
/// Static by design (`I`), carrying an explicit accessible label so screen readers
/// read the shortcut as a single coherent chord rather than fragmented symbols.
pub fn hotkey_badge(label: impl IntoReactive<SharedString>) -> impl IntoElement {
    let label = label.into_reactive();
    let a11y_label = label.clone();
    view()
        .accessible(true)
        .label(a11y_label)
        .flex_shrink_0()
        .px_2()
        .h(px(22.0))
        .items_center()
        .justify_center()
        .rounded(px(5.0))
        .border_1()
        .border_color(move || theme().border)
        .bg(move || theme().muted)
        .child(
            text(label)
                .text_xs()
                .font_family(mono_font)
                .tabular_nums()
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || theme().muted_foreground),
        )
}

/// Interactive pill wrapping [`hotkey_badge`] with tooltip and focus ring (e.g. status-bar shortcut entry).
pub fn clickable_hotkey_badge(
    label: impl IntoReactive<SharedString>,
    tooltip_label: impl IntoReactive<SharedString>,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    let tooltip_reactive = tooltip_label.into_reactive();
    let a11y_label = tooltip_reactive.clone().map(Some);
    view()
        .flex_shrink_0()
        .tooltip(hint_tooltip(tooltip_reactive))
        .child(
            base_button()
                .on_press(on_press)
                .accessibility_label(a11y_label)
                .rounded(move || radius_tier(RadiusTier::Full))
                .hover(|s| s.opacity(0.85))
                .active(|s| s.scale(move || effective_scale(PRESS_SCALE)))
                .transition()
                .ease_out()
                .duration(move || effective_duration_for(MotionToken::Hover))
                .focus_visible(focus_ring)
                .child(hotkey_badge(label)),
        )
}

/// Multi-keycap shortcut display splitting `+`-delimited chords (e.g. `"Ctrl+Shift+K"`)
/// into uniform equal-height keycaps with `+` separators and a unified accessible label.
pub fn hotkey_keycaps(shortcut_label: impl Into<SharedString>) -> impl IntoElement {
    let full = shortcut_label.into();
    let parts: Vec<String> = full
        .split('+')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect();
    let mut row = view()
        .accessible(true)
        .label(full.clone())
        .flex_shrink_0()
        .flex_row()
        .items_center()
        .gap_1();
    if parts.is_empty() {
        return row.child(hotkey_badge(full));
    }
    for (idx, part) in parts.into_iter().enumerate() {
        if idx > 0 {
            row = row.child(
                text("+")
                    .text_xs()
                    .text_color(move || theme().muted_foreground),
            );
        }
        row = row.child(
            view()
                .h(px(22.0))
                .min_w(px(22.0))
                .px_1p5()
                .items_center()
                .justify_center()
                .rounded(px(5.0))
                .border_1()
                .border_color(move || theme().border)
                .bg(move || theme().muted)
                .child(
                    text(part)
                        .text_xs()
                        .font_family(mono_font)
                        .tabular_nums()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || theme().foreground),
                ),
        );
    }
    row
}

/// Reusable global hotkey configuration control with enable/disable switch, preset chips,
/// custom keystroke input + Apply button, and a live [`status_badge`].
pub fn hotkey_editor(
    binding: impl Fn() -> HotkeyBinding + Clone + 'static,
    status: impl Fn() -> HotkeyStatus + Clone + 'static,
    on_change: impl Fn(HotkeyBinding) + Clone + 'static,
) -> impl IntoElement {
    hotkey_editor_with_presets(binding, status, DEFAULT_HOTKEY_PRESETS, on_change)
}

/// Variant of [`hotkey_editor`] accepting a custom list of preset keystroke strings.
pub fn hotkey_editor_with_presets(
    binding: impl Fn() -> HotkeyBinding + Clone + 'static,
    status: impl Fn() -> HotkeyStatus + Clone + 'static,
    presets: &'static [&'static str],
    on_change: impl Fn(HotkeyBinding) + Clone + 'static,
) -> impl IntoElement {
    let binding_fn = Rc::new(binding);
    let status_fn = Rc::new(status);
    let on_change = Rc::new(on_change);

    let binding_memo = computed(move || binding_fn());
    let status_memo = computed(move || status_fn());

    let initial = binding_memo.get_untracked();
    let draft = signal(initial.keystroke.clone());
    let last_committed = stored(initial.keystroke);

    effect(move || {
        let next = binding_memo.get().keystroke;
        if last_committed.replace(next.clone()) != next {
            untracked(|| draft.set(next));
        }
    });

    let on_toggle = {
        let on_change = Rc::clone(&on_change);
        move |enabled: bool| {
            let current = binding_memo.get_untracked();
            on_change(HotkeyBinding::new(enabled, current.keystroke));
        }
    };

    let apply_custom = {
        let on_change = Rc::clone(&on_change);
        move || {
            let trimmed = draft.get_untracked().trim().to_owned();
            draft.set(trimmed.clone());
            on_change(HotkeyBinding::new(true, trimmed));
        }
    };
    let apply_submit = apply_custom.clone();

    let enable_label =
        move || SharedString::from(i18n::tr(bento_locale(), CopyKey::HotkeyEnableLabel));
    let header_row = view()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_3()
        .child(toggle_switch_labeled(
            move || binding_memo.get().enabled,
            enable_label,
            Some(enable_label.into_reactive()),
            on_toggle,
        ))
        .child(status_badge(
            move || status_memo.get().localized_label(bento_locale()),
            move || status_memo.get().tone(),
        ));

    let presets_row = (!presets.is_empty()).then(|| {
        view()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap_1p5()
            .child(
                text(move || i18n::tr(bento_locale(), CopyKey::HotkeyPresetsLabel))
                    .text_xs()
                    .text_color(move || theme().muted_foreground),
            )
            .children(presets.iter().copied().map(|preset| {
                let chip_label = HotkeyBinding::new(true, preset).display_label();
                let on_change = Rc::clone(&on_change);
                filter_chip(
                    move || {
                        binding_memo
                            .get()
                            .keystroke
                            .trim()
                            .eq_ignore_ascii_case(preset)
                    },
                    chip_label,
                    move || {
                        draft.set(preset.to_owned());
                        on_change(HotkeyBinding::new(true, preset));
                    },
                )
                .into_element()
            }))
    });

    let input_row = view()
        .flex_row()
        .items_center()
        .gap_2()
        .child(
            text_field(
                move || draft.get(),
                move || i18n::tr(bento_locale(), CopyKey::HotkeyPlaceholder),
                move |t| draft.set(t.to_owned()),
            )
            .flex_1()
            .min_w(px(0.0))
            .font_family(mono_font)
            .auto_correct(false)
            .label(move || i18n::tr(bento_locale(), CopyKey::HotkeyInputA11y))
            .on_key_down(move |ev: &KeyEvent| {
                if ev.key == "Escape" {
                    let committed = last_committed.with(|s| s.clone());
                    draft.set(committed);
                }
            })
            .on_submit(move |_: &str| apply_submit()),
        )
        .child(action_busy(
            ButtonKind::Secondary,
            move || i18n::tr(bento_locale(), CopyKey::HotkeyApplyBtn),
            move || matches!(status_memo.get(), HotkeyStatus::Registering),
            apply_custom,
        ));

    let feedback_row = view()
        .flex_row()
        .items_center()
        .gap_2()
        .child(when(
            move || !matches!(status_memo.get(), HotkeyStatus::Disabled),
            move || {
                let icon_fn = move || match status_memo.get() {
                    HotkeyStatus::Registered(_) => icons::CHECK,
                    HotkeyStatus::Conflict(_) => icons::ALERT_TRIANGLE,
                    HotkeyStatus::Invalid(_) => icons::ALERT_CIRCLE,
                    HotkeyStatus::Registering => icons::ROTATE_CW,
                    HotkeyStatus::Disabled => icons::INFO,
                };
                // Keep icon slot non-color-only alongside message text.
                view()
                    .flex_shrink_0()
                    .child(when(
                        move || matches!(status_memo.get(), HotkeyStatus::Invalid(_)),
                        move || svg_icon(icon_fn(), 13.0, move || ValueTone::Bad.color()),
                    ))
                    .child(when(
                        move || matches!(status_memo.get(), HotkeyStatus::Conflict(_)),
                        move || svg_icon(icon_fn(), 13.0, move || ValueTone::Warn.color()),
                    ))
                    .child(when(
                        move || matches!(status_memo.get(), HotkeyStatus::Registered(_)),
                        move || svg_icon(icon_fn(), 13.0, move || ValueTone::Ok.color()),
                    ))
                    .child(when(
                        move || matches!(status_memo.get(), HotkeyStatus::Registering),
                        move || svg_icon(icon_fn(), 13.0, move || theme().muted_foreground),
                    ))
            },
        ))
        .child(
            text(move || {
                let loc = bento_locale();
                match status_memo.get() {
                    HotkeyStatus::Invalid(err) => err,
                    HotkeyStatus::Conflict(label) => i18n::hotkey_conflict_hint(loc, &label),
                    HotkeyStatus::Registered(_) => {
                        i18n::tr(loc, CopyKey::HotkeyActivePrefix).to_owned()
                    }
                    HotkeyStatus::Registering => {
                        i18n::tr(loc, CopyKey::HotkeyRegisteringHint).to_owned()
                    }
                    HotkeyStatus::Disabled => i18n::tr(loc, CopyKey::HotkeyHelpHint).to_owned(),
                }
            })
            .min_w(px(0.0))
            .flex_shrink(1.0)
            .text_xs()
            .text_color(move || match status_memo.get() {
                HotkeyStatus::Invalid(_) => ValueTone::Bad.color(),
                HotkeyStatus::Conflict(_) => ValueTone::Warn.color(),
                _ => theme().muted_foreground,
            }),
        )
        .child(when(
            move || matches!(status_memo.get(), HotkeyStatus::Registered(_)),
            move || {
                hotkey_badge(move || match status_memo.get() {
                    HotkeyStatus::Registered(label) => label,
                    _ => String::new(),
                })
            },
        ));

    let root = view().gap_2p5().child(header_row);
    let root = match presets_row {
        Some(row) => root.child(row),
        None => root,
    };
    root.child(input_row).child(feedback_row)
}
