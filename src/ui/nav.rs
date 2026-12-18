//! Navigation controls: sidebar navigation rows with dynamic count badges and filter chips.

use nsh_base::{button, theme};
use nsh_core::prelude::*;

use super::icons::{self, svg_icon};
use super::{RadiusTier, focus_ring, radius_tier};
use crate::motion::{
    MotionToken, PRESS_ICON_SCALE, PRESS_SCALE, effective_duration_for, effective_scale,
    is_reduced_motion, selection_spring,
};

/// A desktop sidebar navigation item with icon, label, and optional reactive count badge.
pub fn sidebar_nav_item(
    selected: impl Fn() -> bool + Copy + 'static,
    icon_markup: &'static str,
    label: &'static str,
    badge_count: impl Fn() -> Option<usize> + Copy + 'static,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    sidebar_nav_item_reactive(selected, icon_markup, label, badge_count, on_press)
}

/// A desktop sidebar navigation item accepting a reactive `label` (e.g. for live locale changes).
pub fn sidebar_nav_item_reactive(
    selected: impl Fn() -> bool + Copy + 'static,
    icon_markup: &'static str,
    label: impl IntoReactive<SharedString>,
    badge_count: impl Fn() -> Option<usize> + Copy + 'static,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    let label = label.into_reactive();
    let a11y_label = label.clone().map(Some);
    button()
        .on_press(on_press)
        .selected(selected)
        .accessibility_label(a11y_label)
        .w_full()
        .h(px(34.0))
        .px(px(10.0))
        .flex_row()
        .items_center()
        .gap_2()
        .rounded(move || radius_tier(RadiusTier::Md))
        .style_when(selected, |s| s.bg(move || theme().accent))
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
                .w(px(3.0))
                .h(move || px(if selected() { 16.0 } else { 8.0 }))
                .rounded_full()
                .flex_shrink_0()
                .bg(move || theme().primary)
                .opacity(move || if selected() { 1.0_f32 } else { 0.0_f32 })
                .transition()
                .ease_in_out()
                .duration(move || effective_duration_for(MotionToken::Selection)),
        )
        .child(svg_icon(icon_markup, 16.0, move || {
            if selected() {
                theme().accent_foreground
            } else {
                theme().muted_foreground
            }
        }))
        .child(
            text(label)
                .flex_1()
                .min_w(px(0.0))
                .number_of_lines(1)
                .text_sm()
                .style_with(move |s| {
                    if selected() {
                        s.font_weight(FontWeight::MEDIUM)
                            .text_color(move || theme().accent_foreground)
                    } else {
                        s.text_color(move || theme().sidebar_foreground)
                    }
                }),
        )
        .child(when(
            move || badge_count().is_some_and(|n| n > 0),
            move || {
                view()
                    .flex_shrink_0()
                    .px(px(6.0))
                    .h(px(18.0))
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(move || {
                        if selected() {
                            theme().primary.opacity(0.16)
                        } else {
                            theme().muted
                        }
                    })
                    .child(
                        text(move || badge_count().map(|n| n.to_string()).unwrap_or_default())
                            .text_xs()
                            .tabular_nums()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(move || {
                                if selected() {
                                    theme().primary
                                } else {
                                    theme().muted_foreground
                                }
                            }),
                    )
            },
        ))
}

/// A selectable pill-shaped filter chip (e.g. bucket filter in Discover view).
pub fn filter_chip(
    selected: impl Fn() -> bool + Copy + 'static,
    label: impl IntoReactive<SharedString>,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    filter_chip_with_count(selected, label, || None, on_press)
}

/// Variant of [`filter_chip`] with a `.tabular_nums()` count badge and leading check indicator.
pub fn filter_chip_with_count(
    selected: impl Fn() -> bool + Copy + 'static,
    label: impl IntoReactive<SharedString>,
    count: impl Fn() -> Option<usize> + Copy + 'static,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    button()
        .on_press(on_press)
        .selected(selected)
        .h(px(28.0))
        .px(px(10.0))
        .flex_shrink_0()
        .flex_row()
        .items_center()
        .justify_center()
        .gap_1p5()
        .rounded_full()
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
        .active(|s| s.scale(move || effective_scale(PRESS_SCALE)))
        .transition()
        .ease_out()
        .duration(move || effective_duration_for(MotionToken::Hover))
        .focus_visible(focus_ring)
        .child(when(selected, || {
            svg_icon(icons::CHECK, 12.0, move || theme().primary)
        }))
        .child(text(label).text_xs().style_with(move |s| {
            if selected() {
                s.font_weight(FontWeight::MEDIUM)
                    .text_color(move || theme().accent_foreground)
            } else {
                s.text_color(move || theme().muted_foreground)
            }
        }))
        .child(when(
            move || count().is_some(),
            move || {
                text(move || count().map(|n| n.to_string()).unwrap_or_default())
                    .text_xs()
                    .tabular_nums()
                    .text_color(move || {
                        if selected() {
                            theme().primary
                        } else {
                            theme().muted_foreground
                        }
                    })
            },
        ))
}

/// A mobile bottom-bar navigation tab with 48dp+ touch target, active pill indicator,
/// icon, label, and optional numeric badge.
pub fn bottom_nav_item(
    selected: impl Fn() -> bool + Copy + 'static,
    icon_markup: &'static str,
    label: impl IntoReactive<SharedString>,
    badge_count: impl Fn() -> Option<usize> + Copy + 'static,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    let label = label.into_reactive();
    let a11y_label = label.clone().map(Some);
    button()
        .on_press(on_press)
        .selected(selected)
        .accessibility_label(a11y_label)
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(52.0))
        .py_1p5()
        .items_center()
        .justify_center()
        .gap(px(3.0))
        .active(|s| s.scale(move || effective_scale(PRESS_ICON_SCALE)))
        .transition_transform()
        .duration(move || effective_duration_for(MotionToken::Press))
        .focus_visible(focus_ring)
        .child(
            view()
                .relative()
                .w(px(48.0))
                .h(px(28.0))
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(move || {
                    if selected() {
                        theme().accent
                    } else {
                        theme().background.opacity(0.0)
                    }
                })
                .transition_colors()
                .ease_in_out()
                .duration(move || effective_duration_for(MotionToken::Selection))
                .child(svg_icon(icon_markup, 18.0, move || {
                    if selected() {
                        theme().primary
                    } else {
                        theme().muted_foreground
                    }
                }))
                .style_when(
                    move || !is_reduced_motion() && selected(),
                    |s| s.scale(1.0_f32),
                )
                .child(when(
                    move || badge_count().is_some_and(|n| n > 0),
                    move || {
                        view()
                            .absolute()
                            .top(px(-2.0))
                            .right(px(4.0))
                            .min_w(px(16.0))
                            .h(px(16.0))
                            .px(px(4.0))
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(move || theme().primary)
                            .child(
                                text(move || {
                                    badge_count()
                                        .map(|n| {
                                            if n > 99 {
                                                "99+".to_owned()
                                            } else {
                                                n.to_string()
                                            }
                                        })
                                        .unwrap_or_default()
                                })
                                .text_xs()
                                .tabular_nums()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(move || theme().primary_foreground),
                            )
                    },
                )),
        )
        .child(
            text(label)
                .number_of_lines(1)
                .text_xs()
                .style_with(move |s| {
                    if selected() {
                        s.font_weight(FontWeight::SEMIBOLD)
                            .text_color(move || theme().primary)
                    } else {
                        s.text_color(move || theme().muted_foreground)
                    }
                }),
        )
}

/// Tab descriptor for [`sliding_tab_strip`].
#[derive(Clone)]
pub struct TabItem<K: Clone + PartialEq + 'static> {
    pub key: K,
    pub label: Reactive<SharedString>,
}

impl<K: Clone + PartialEq + 'static> TabItem<K> {
    pub fn new(key: K, label: impl IntoReactive<SharedString>) -> Self {
        Self {
            key,
            label: label.into_reactive(),
        }
    }
}

/// Horizontal tab / segmented pill strip with a compositor-driven sliding pill indicator
/// (`selection_spring`), horizontal `fadingEdgeLength`, and instant `is_reduced_motion()` fallback.
pub fn sliding_tab_strip<K: Clone + PartialEq + 'static>(
    items: Vec<TabItem<K>>,
    active: impl Fn() -> K + Copy + 'static,
    on_select: impl Fn(K) + Copy + 'static,
) -> impl IntoElement {
    use std::cell::RefCell;
    use std::rc::Rc;

    let item_layouts: Rc<RefCell<Vec<(f32, f32)>>> =
        Rc::new(RefCell::new(vec![(0.0, 0.0); items.len()]));
    let pill_x = animated_value(0.0);
    let pill_w = signal(0.0_f32);
    let has_measured = stored(false);
    let keys: Vec<K> = items.iter().map(|i| i.key.clone()).collect();

    {
        let item_layouts = Rc::clone(&item_layouts);
        let keys = keys.clone();
        let pill_x = pill_x.clone();
        effect(move || {
            let cur = active();
            let Some(idx) = keys.iter().position(|k| k == &cur) else {
                return;
            };
            let (x, w) = item_layouts
                .borrow()
                .get(idx)
                .copied()
                .unwrap_or((0.0, 0.0));
            if w <= 0.0 {
                return;
            }
            pill_w.set(w);
            if is_reduced_motion() || !has_measured.get() {
                pill_x.set(x);
            } else {
                pill_x.spring(x, selection_spring(None));
            }
        });
    }

    let mut row = view()
        .relative()
        .flex_row()
        .items_center()
        .gap(px(2.0))
        .p(px(2.0))
        .rounded(move || radius_tier(RadiusTier::Md))
        .border_1()
        .border_color(move || theme().border)
        .bg(move || theme().muted)
        .child(
            view()
                .pointer_events(PointerEvents::None)
                .absolute()
                .top(px(2.0))
                .bottom(px(2.0))
                .left_0()
                .w(move || px(pill_w.get()))
                .rounded(move || px(super::concentric_radius(theme().radius.0, 2.0)))
                .bg(move || theme().accent)
                .transition()
                .ease_in_out()
                .duration(move || effective_duration_for(MotionToken::Selection))
                .bind_translate_x(&pill_x),
        );

    for (idx, item) in items.into_iter().enumerate() {
        let key_sel = item.key.clone();
        let key_press = item.key.clone();
        let key_text = item.key.clone();
        let layouts_ref = Rc::clone(&item_layouts);
        let px_ref = pill_x.clone();
        row = row.child(
            button()
                .on_press(move || on_select(key_press.clone()))
                .selected(move || active() == key_sel)
                .on_layout(move |bounds: &Bounds<Points>| {
                    let x = bounds.origin.x.0;
                    let w = bounds.size.width.0;
                    if let Some(slot) = layouts_ref.borrow_mut().get_mut(idx) {
                        *slot = (x, w);
                    }
                    if untracked(active) == key_text && w > 0.0 {
                        pill_w.set(w);
                        if !has_measured.get() || untracked(is_reduced_motion) {
                            px_ref.set(x);
                            has_measured.replace(true);
                        } else {
                            px_ref.spring(x, selection_spring(None));
                        }
                    }
                })
                .h(px(26.0))
                .px_3()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .rounded(move || px(super::concentric_radius(theme().radius.0, 2.0)))
                .active(|s| s.scale(move || effective_scale(PRESS_SCALE)))
                .transition_transform()
                .duration(move || effective_duration_for(MotionToken::Press))
                .focus_visible(focus_ring)
                .child(text(item.label).text_xs().style_with(move |s| {
                    if active() == item.key {
                        s.font_weight(FontWeight::MEDIUM)
                            .text_color(move || theme().accent_foreground)
                    } else {
                        s.text_color(move || theme().muted_foreground)
                    }
                })),
        );
    }

    scroll()
        .horizontal()
        .scrollbar(false)
        .fading_edge_length(|| nsh_core::FadingEdge::both(px(12.0)))
        .child(row)
}
