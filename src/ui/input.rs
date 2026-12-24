//! Text fields, search inputs, textareas, switches, radio choices, and checkboxes.

use std::rc::Rc;

use nsh_base::{Input, SliderValue, button, input, radio, slider as base_slider, switch, theme};
use nsh_core::element::StyleRefinement;
use nsh_core::prelude::*;

use crate::i18n::{self, CopyKey, bento_locale};

use super::button::{IconKind, icon_action_with_tip};
use super::icons::{self, svg_icon};
use super::{RadiusTier, focus_ring, radius_tier};
use crate::motion::{
    MotionToken, effective_duration_for, effective_scale, is_reduced_motion,
    trigger_layout_animation,
};
use crate::shell::is_mobile_platform;

/// A one-line text field with the standard Bento frame (`34pt` height, outer focus ring).
pub fn text_field(
    value: impl IntoReactive<String>,
    placeholder: impl IntoReactive<String>,
    on_change: impl Fn(&str) + 'static,
) -> Input {
    input()
        .value(value)
        .on_change(on_change)
        .placeholder(placeholder)
        .app_class("placeholder:text-muted-foreground")
        .h(px(34.0))
        .px_3()
        .text_sm()
        .rounded(move || radius_tier(RadiusTier::Md))
        .border_1()
        .border_color(move || theme().input)
        .bg(move || theme().background)
        .text_color(move || theme().foreground)
        .hover(|s: StyleRefinement| s.border_color(move || theme().ring.opacity(0.65)))
        .focus(|s: StyleRefinement| s.border_color(move || theme().ring))
        .focus_visible(focus_ring)
        .transition_colors()
        .duration(move || effective_duration_for(MotionToken::Hover))
        .disabled_style(|s: StyleRefinement| s.opacity(0.5).bg(move || theme().muted))
}

/// A multiline text area with the standard Bento frame.
pub fn textarea(
    value: impl IntoReactive<String>,
    placeholder: impl IntoReactive<String>,
    on_change: impl Fn(&str) + 'static,
) -> Input {
    input()
        .value(value)
        .on_change(on_change)
        .multiline(true)
        .placeholder(placeholder)
        .app_class("placeholder:text-muted-foreground")
        .h(px(96.0))
        .px_3()
        .py_2()
        .text_sm()
        .rounded(move || radius_tier(RadiusTier::Md))
        .border_1()
        .border_color(move || theme().input)
        .bg(move || theme().background)
        .text_color(move || theme().foreground)
        .hover(|s: StyleRefinement| s.border_color(move || theme().ring.opacity(0.65)))
        .focus(|s: StyleRefinement| s.border_color(move || theme().ring))
        .focus_visible(focus_ring)
        .transition_colors()
        .duration(move || effective_duration_for(MotionToken::Hover))
        .disabled_style(|s: StyleRefinement| s.opacity(0.5).bg(move || theme().muted))
}

/// A one-line text field with reactive placeholder and accessibility label.
pub fn text_field_reactive(
    value: impl IntoReactive<String>,
    placeholder: impl IntoReactive<String>,
    a11y_label: impl IntoReactive<SharedString>,
    on_change: impl Fn(&str) + 'static,
) -> Input {
    text_field(value, placeholder, on_change).label(a11y_label)
}

/// A multiline text area with reactive placeholder and accessibility label.
pub fn textarea_reactive(
    value: impl IntoReactive<String>,
    placeholder: impl IntoReactive<String>,
    a11y_label: impl IntoReactive<SharedString>,
    on_change: impl Fn(&str) + 'static,
) -> Input {
    textarea(value, placeholder, on_change).label(a11y_label)
}

/// A search field with a leading magnifying glass icon and a one-click clear button.
pub fn search_input(
    value: impl Fn() -> String + Copy + 'static,
    placeholder: &'static str,
    accessibility_label: &'static str,
    on_change: impl Fn(&str) + 'static,
    on_clear: impl Fn() + 'static,
) -> View {
    search_input_reactive(value, placeholder, accessibility_label, on_change, on_clear)
}

/// A search field accepting reactive `placeholder` and `accessibility_label` values
/// (e.g. for bilingual apps).
pub fn search_input_reactive(
    value: impl Fn() -> String + Copy + 'static,
    placeholder: impl IntoReactive<String>,
    accessibility_label: impl IntoReactive<SharedString>,
    on_change: impl Fn(&str) + 'static,
    on_clear: impl Fn() + 'static,
) -> View {
    build_search_input(
        value,
        placeholder,
        accessibility_label,
        || false,
        on_change,
        None,
        on_clear,
    )
}

/// A search field with reactive labels and an `on_submit` callback (e.g. pressing Enter to run remote search).
pub fn search_input_with_submit(
    value: impl Fn() -> String + Copy + 'static,
    placeholder: impl IntoReactive<String>,
    accessibility_label: impl IntoReactive<SharedString>,
    on_change: impl Fn(&str) + 'static,
    on_submit: impl Fn(&str) + 'static,
    on_clear: impl Fn() + 'static,
) -> View {
    build_search_input(
        value,
        placeholder,
        accessibility_label,
        || false,
        on_change,
        Some(Box::new(on_submit)),
        on_clear,
    )
}

/// Full-featured search field with `on_submit` and a reactive `busy` spinner inside a fixed trailing slot.
pub fn search_input_with_busy(
    value: impl Fn() -> String + Copy + 'static,
    placeholder: impl IntoReactive<String>,
    accessibility_label: impl IntoReactive<SharedString>,
    busy: impl Fn() -> bool + Copy + 'static,
    on_change: impl Fn(&str) + 'static,
    on_submit: impl Fn(&str) + 'static,
    on_clear: impl Fn() + 'static,
) -> View {
    build_search_input(
        value,
        placeholder,
        accessibility_label,
        busy,
        on_change,
        Some(Box::new(on_submit)),
        on_clear,
    )
}

fn build_search_input(
    value: impl Fn() -> String + Copy + 'static,
    placeholder: impl IntoReactive<String>,
    accessibility_label: impl IntoReactive<SharedString>,
    busy: impl Fn() -> bool + Copy + 'static,
    on_change: impl Fn(&str) + 'static,
    on_submit: Option<Box<dyn Fn(&str) + 'static>>,
    on_clear: impl Fn() + 'static,
) -> View {
    let on_clear = Rc::new(on_clear);
    let mut field = input()
        .value(value)
        .on_change(on_change)
        .auto_correct(false)
        .placeholder(placeholder)
        .app_class("placeholder:text-muted-foreground")
        .label(accessibility_label)
        .flex_1()
        .min_w(px(0.0))
        .h_full()
        .text_sm()
        .text_color(move || theme().foreground);
    if let Some(submit_cb) = on_submit {
        field = field
            .submit_behavior(SubmitBehavior::Submit)
            .on_submit(move |v: &str| submit_cb(v));
    }
    view()
        .h(px(34.0))
        .pl(px(10.0))
        .pr(px(4.0))
        .flex_row()
        .items_center()
        .gap_2()
        .rounded(move || radius_tier(RadiusTier::Md))
        .border_1()
        .border_color(move || theme().input)
        .bg(move || theme().background)
        .hover(|s: StyleRefinement| s.border_color(move || theme().ring.opacity(0.65)))
        .focus_within(|s: StyleRefinement| s.border_color(move || theme().ring))
        .transition_colors()
        .duration(move || effective_duration_for(MotionToken::Hover))
        .child(svg_icon(icons::SEARCH, 16.0, move || {
            theme().muted_foreground
        }))
        .child(field)
        .child(
            // Fixed trailing slot so clear/busy toggles never shift the input baseline.
            view()
                .w(px(26.0))
                .h(px(26.0))
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .child(when(busy, move || {
                    view()
                        .size(px(16.0))
                        .items_center()
                        .justify_center()
                        .style_when(move || !is_reduced_motion(), |s| s.animate_spin())
                        .child(svg_icon(icons::ROTATE_CW, 14.0, move || {
                            theme().muted_foreground
                        }))
                }))
                .child(when(
                    move || !busy() && !value().is_empty(),
                    move || {
                        let on_clear = Rc::clone(&on_clear);
                        let clear_label = move || {
                            SharedString::from(i18n::tr(bento_locale(), CopyKey::ClearSearch))
                        };
                        icon_action_with_tip(
                            IconKind::Subtle,
                            icons::CLOSE,
                            clear_label,
                            clear_label,
                            || false,
                            move || on_clear(),
                        )
                    },
                )),
        )
}

fn append_unique_tags(mut current: Vec<String>, raw: &str) -> Option<Vec<String>> {
    let mut changed = false;
    for part in raw.split(',') {
        let trimmed = part.trim();
        if !trimmed.is_empty() && !current.iter().any(|t| t == trimmed) {
            current.push(trimmed.to_owned());
            changed = true;
        }
    }
    changed.then_some(current)
}

/// A tag chip editor showing removable chips and an inline input that appends
/// trimmed, non-empty, unique tags when submitting or typing a comma.
pub fn tag_input(
    tags: impl Fn() -> Vec<String> + 'static,
    placeholder: impl IntoReactive<String>,
    on_change: impl Fn(Vec<String>) + 'static,
) -> impl IntoElement {
    let tags: Rc<dyn Fn() -> Vec<String>> = Rc::new(tags);
    let on_change: Rc<dyn Fn(Vec<String>)> = Rc::new(on_change);
    let draft = signal(String::new());

    let tags_each = Rc::clone(&tags);
    let tags_remove = Rc::clone(&tags);
    let on_change_remove = Rc::clone(&on_change);
    let tags_input = Rc::clone(&tags);
    let on_change_input = Rc::clone(&on_change);
    let tags_backspace = Rc::clone(&tags);
    let on_change_backspace = Rc::clone(&on_change);

    view()
        .min_h(px(34.0))
        .px_2()
        .py_1()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap_1p5()
        .rounded(move || radius_tier(RadiusTier::Md))
        .border_1()
        .border_color(move || theme().input)
        .bg(move || theme().background)
        .focus_within(|s: StyleRefinement| s.border_color(move || theme().ring))
        .child(each(
            move || tags_each(),
            |tag| tag.clone(),
            move |tag, _| {
                let tags_remove = Rc::clone(&tags_remove);
                let on_change_remove = Rc::clone(&on_change_remove);
                view()
                    .flex_row()
                    .items_center()
                    .gap_1()
                    .h(px(22.0))
                    .pl_2()
                    .pr_1()
                    .rounded_full()
                    .border_1()
                    .border_color(move || theme().border)
                    .bg(move || theme().secondary)
                    .child(
                        text(move || tag.get())
                            .text_xs()
                            .text_color(move || theme().secondary_foreground),
                    )
                    .child(
                        button()
                            .on_press(move || {
                                let target = tag.get_untracked();
                                let mut next = tags_remove();
                                next.retain(|t| t != &target);
                                trigger_layout_animation(MotionToken::Layout);
                                on_change_remove(next);
                            })
                            .accessibility_label(move || {
                                SharedString::from(i18n::remove_tag(bento_locale(), &tag.get()))
                            })
                            .w(px(16.0))
                            .h(px(16.0))
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .hover(|s| s.bg(move || theme().accent))
                            .active(|s| s.scale(move || effective_scale(0.92)))
                            .transition()
                            .duration(move || effective_duration_for(MotionToken::Press))
                            .focus_visible(focus_ring)
                            .child(svg_icon(icons::CLOSE, 10.0, move || {
                                theme().muted_foreground
                            })),
                    )
            },
        ))
        .child(
            input()
                .value(move || draft.get())
                .auto_correct(false)
                .placeholder(placeholder)
                .app_class("placeholder:text-muted-foreground")
                .submit_behavior(SubmitBehavior::Submit)
                .flex_1()
                .min_w(px(100.0))
                .h(px(24.0))
                .text_xs()
                .text_color(move || theme().foreground)
                .on_key_down(move |ev: &KeyEvent| {
                    if ev.key == "Backspace" && draft.get_untracked().is_empty() {
                        let mut next = tags_backspace();
                        if next.pop().is_some() {
                            trigger_layout_animation(MotionToken::Layout);
                            on_change_backspace(next);
                        }
                    }
                })
                .on_change(move |raw: &str| {
                    if let Some((prefix, rest)) = raw.rsplit_once(',') {
                        if let Some(next) = append_unique_tags(tags_input(), prefix) {
                            trigger_layout_animation(MotionToken::Layout);
                            on_change_input(next);
                        }
                        draft.set(rest.trim_start().to_owned());
                    } else {
                        draft.set(raw.to_owned());
                    }
                })
                .on_submit(move |raw: &str| {
                    if let Some(next) = append_unique_tags(tags(), raw) {
                        trigger_layout_animation(MotionToken::Layout);
                        on_change(next);
                    }
                    draft.set(String::new());
                }),
        )
}

/// A selection checkbox with optional adjacent label and generous hit area.
pub fn checkbox<M>(
    checked: impl Fn() -> bool + Copy + 'static,
    indeterminate: impl Fn() -> bool + Copy + 'static,
    accessibility_label: impl nsh_core::element::IntoProp<Option<SharedString>, M>,
    label: Option<&'static str>,
    on_change: impl Fn(bool) + 'static,
) -> impl IntoElement {
    build_checkbox(
        checked,
        indeterminate,
        accessibility_label,
        label.map(|l| Reactive::Static(SharedString::from(l))),
        on_change,
    )
}

/// A selection checkbox with reactive accessibility and adjacent label (e.g. for live locale changes).
pub fn checkbox_labeled(
    checked: impl Fn() -> bool + Copy + 'static,
    indeterminate: impl Fn() -> bool + Copy + 'static,
    accessibility_label: impl IntoReactive<SharedString>,
    label: impl IntoReactive<SharedString>,
    on_change: impl Fn(bool) + 'static,
) -> impl IntoElement {
    build_checkbox(
        checked,
        indeterminate,
        accessibility_label.into_reactive().map(Some),
        Some(label.into_reactive()),
        on_change,
    )
}

fn build_checkbox<M>(
    checked: impl Fn() -> bool + Copy + 'static,
    indeterminate: impl Fn() -> bool + Copy + 'static,
    accessibility_label: impl nsh_core::element::IntoProp<Option<SharedString>, M>,
    label: Option<Reactive<SharedString>>,
    on_change: impl Fn(bool) + 'static,
) -> AnyElement {
    let base = nsh_base::checkbox()
        .checked(checked)
        .indeterminate(indeterminate)
        .accessibility_label(accessibility_label)
        .hit_slop(Points(6.0))
        .min_h(px(28.0))
        .flex_row()
        .items_center()
        .gap_2()
        .focus_visible(focus_ring)
        .disabled_style(|s: StyleRefinement| s.opacity(0.45))
        .on_change(move |next: &bool| on_change(*next))
        .indicator_class("w-4 h-4 items-center justify-center border border-input bg-background checked:bg-primary checked:border-primary indeterminate:bg-primary indeterminate:border-primary")
        .indicator_style(|s| {
            s.rounded(px(4.0))
                .transition_colors()
                .duration(move || effective_duration_for(MotionToken::Swap))
        })
        .indicator(
            view()
                .items_center()
                .justify_center()
                .child(when(indeterminate, || {
                    svg_icon(icons::MINUS, 12.0, move || theme().primary_foreground)
                }))
                .child(when(
                    move || checked() && !indeterminate(),
                    || svg_icon(icons::CHECK, 12.0, move || theme().primary_foreground),
                )),
        );
    match label {
        Some(text_label) => base
            .child(
                text(text_label)
                    .text_xs()
                    .text_color(move || theme().muted_foreground),
            )
            .into_element(),
        None => base.into_element(),
    }
}

/// A themed toggle switch with optional adjacent label.
pub fn toggle_switch(
    checked: impl Fn() -> bool + Copy + 'static,
    accessibility_label: &'static str,
    label: Option<&'static str>,
    on_change: impl Fn(bool) + 'static,
) -> impl IntoElement {
    build_toggle_switch(
        checked,
        accessibility_label,
        label.map(|l| Reactive::Static(SharedString::from(l))),
        on_change,
    )
}

/// A themed toggle switch with reactive accessibility and adjacent label (e.g. for live locale changes).
pub fn toggle_switch_labeled(
    checked: impl Fn() -> bool + Copy + 'static,
    accessibility_label: impl IntoReactive<SharedString>,
    label: Option<Reactive<SharedString>>,
    on_change: impl Fn(bool) + 'static,
) -> impl IntoElement {
    build_toggle_switch(
        checked,
        accessibility_label.into_reactive().map(Some),
        label,
        on_change,
    )
}

/// A themed toggle switch without adjacent label accepting any reactive accessibility label prop.
pub fn toggle_switch_reactive<M>(
    checked: impl Fn() -> bool + Copy + 'static,
    accessibility_label: impl nsh_core::element::IntoProp<Option<SharedString>, M>,
    on_change: impl Fn(bool) + 'static,
) -> impl IntoElement {
    build_toggle_switch(checked, accessibility_label, None, on_change)
}

fn build_toggle_switch<M>(
    checked: impl Fn() -> bool + Copy + 'static,
    accessibility_label: impl nsh_core::element::IntoProp<Option<SharedString>, M>,
    label: Option<Reactive<SharedString>>,
    on_change: impl Fn(bool) + 'static,
) -> AnyElement {
    let base = switch()
        .checked(checked)
        .accessibility_label(accessibility_label)
        .on_change(move |next: &bool| on_change(*next))
        .focus_visible(focus_ring)
        .disabled_style(|s: StyleRefinement| s.opacity(0.45))
        .h(px(34.0))
        .flex_row()
        .items_center()
        .gap_2()
        .track_class("w-9 h-5 rounded-full bg-muted border border-border px-0.5 justify-center checked:bg-primary checked:border-primary")
        .track_style(|s| {
            s.transition_colors()
                .ease_in_out()
                .duration(move || effective_duration_for(MotionToken::Selection))
        })
        .thumb_class("size-3.5 rounded-full bg-foreground checked:translate-x-4 checked:bg-primary-foreground")
        .thumb_style(|s| {
            s.transition()
                .ease_in_out()
                .duration(move || effective_duration_for(MotionToken::Selection))
        });
    match label {
        Some(text_label) => base
            .child(
                text(text_label)
                    .text_xs()
                    .text_color(move || theme().muted_foreground),
            )
            .into_element(),
        None => base.into_element(),
    }
}

/// A themed radio option row with indicator ring, title, and muted subtitle.
pub fn radio_option(
    selected: impl Fn() -> bool + Copy + 'static,
    title: impl IntoReactive<SharedString>,
    subtitle: impl IntoReactive<SharedString>,
    accessibility_label: &'static str,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    build_radio_option(selected, title, subtitle, accessibility_label, on_press)
}

/// Reactive variant of [`radio_option`] accepting a reactive `accessibility_label`.
pub fn radio_option_labeled(
    selected: impl Fn() -> bool + Copy + 'static,
    title: impl IntoReactive<SharedString>,
    subtitle: impl IntoReactive<SharedString>,
    accessibility_label: impl IntoReactive<SharedString>,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    build_radio_option(
        selected,
        title,
        subtitle,
        accessibility_label.into_reactive().map(Some),
        on_press,
    )
}

fn build_radio_option<M>(
    selected: impl Fn() -> bool + Copy + 'static,
    title: impl IntoReactive<SharedString>,
    subtitle: impl IntoReactive<SharedString>,
    accessibility_label: impl nsh_core::element::IntoProp<Option<SharedString>, M>,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    radio()
        .checked(selected)
        .on_change(move |checked: &bool| {
            if *checked {
                on_press();
            }
        })
        .accessibility_label(accessibility_label)
        .w_full()
        .px_3()
        .py(px(10.0))
        .flex_row()
        .items_center()
        .gap_3()
        .rounded(move || radius_tier(RadiusTier::Md))
        .border_1()
        .border_color(move || {
            if selected() {
                theme().primary
            } else {
                theme().border
            }
        })
        .bg(move || {
            if selected() {
                theme().accent
            } else {
                theme().background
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
        .focus_visible(focus_ring)
        .child(
            view()
                .w(px(16.0))
                .h(px(16.0))
                .flex_shrink_0()
                .rounded_full()
                .border_1()
                .border_color(move || {
                    if selected() {
                        theme().primary
                    } else {
                        theme().input
                    }
                })
                .items_center()
                .justify_center()
                .child(
                    view()
                        .w(px(8.0))
                        .h(px(8.0))
                        .rounded_full()
                        .bg(move || theme().primary)
                        .opacity(move || if selected() { 1.0_f32 } else { 0.0_f32 })
                        .scale(move || {
                            if selected() || is_reduced_motion() {
                                1.0_f32
                            } else {
                                0.4_f32
                            }
                        })
                        .transition()
                        .ease_in_out()
                        .duration(move || effective_duration_for(MotionToken::Selection)),
                ),
        )
        .child(
            view()
                .flex_1()
                .gap(px(2.0))
                .child(
                    text(title)
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || {
                            if selected() {
                                theme().accent_foreground
                            } else {
                                theme().foreground
                            }
                        }),
                )
                .child(
                    text(subtitle)
                        .text_xs()
                        .text_color(move || theme().muted_foreground),
                ),
        )
}

/// A themed single-value horizontal slider backed by `nsh_base::slider()`.
///
/// `on_change` fires continuously while dragging; `on_change_end` fires once
/// when the pointer lifts or a keyboard step completes (ideal for persisting limits).
pub fn slider(
    value: impl Fn() -> f64 + Copy + 'static,
    min: f64,
    max: f64,
    step: f64,
    accessibility_label: impl IntoReactive<SharedString>,
    on_change: impl Fn(f64) + 'static,
    on_change_end: impl Fn(f64) + 'static,
) -> impl IntoElement {
    let track_height = if is_mobile_platform() { 44.0 } else { 32.0 };
    base_slider()
        .value(move || SliderValue::Single(value()))
        .min(min)
        .max(max)
        .step(step)
        .accessibility_label(accessibility_label.into_reactive().map(Some))
        .track_class("w-full justify-center")
        .track_style(move |s| s.h(px(track_height)))
        .indicator_class("h-1.5 rounded-full bg-muted")
        .range_class("rounded-full bg-primary")
        .thumb_class("size-4 rounded-full bg-background border-2 border-primary hover:scale-110 active:scale-95 data-dragging:scale-110 focus-visible:outline-2 focus-visible:outline-ring")
        .thumb_style(|s| {
            s.transition_transform()
                .ease_out()
                .duration(move || effective_duration_for(MotionToken::Hover))
        })
        .on_change(move |v: &SliderValue| on_change(v.end()))
        .on_change_end(move |v: &SliderValue| on_change_end(v.end()))
}

/// Single-value horizontal [`slider`] paired with a fixed-width `.tabular_nums()` numeric readout.
#[allow(clippy::too_many_arguments)]
pub fn slider_with_readout(
    value: impl Fn() -> f64 + Copy + 'static,
    min: f64,
    max: f64,
    step: f64,
    accessibility_label: impl IntoReactive<SharedString>,
    format_readout: impl Fn(f64) -> String + 'static,
    on_change: impl Fn(f64) + 'static,
    on_change_end: impl Fn(f64) + 'static,
) -> impl IntoElement {
    view()
        .w_full()
        .flex_row()
        .items_center()
        .gap_3()
        .child(view().flex_1().min_w(px(0.0)).child(slider(
            value,
            min,
            max,
            step,
            accessibility_label,
            on_change,
            on_change_end,
        )))
        .child(
            text(move || format_readout(value()))
                .min_w(px(48.0))
                .text_right()
                .text_xs()
                .tabular_nums()
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || theme().muted_foreground),
        )
}
