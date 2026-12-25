//! Navigation controls: sidebar navigation rows with dynamic count badges and filter chips.

use std::rc::Rc;

use nsh_base::{button, theme};
use nsh_core::element::Spring;
use nsh_core::geometry::Axis;
use nsh_core::prelude::*;
use nsh_core::{AccessibilityState, Checked, LayoutTransition};

use super::icons::svg_icon;
use super::{
    BorderRole, RadiusTier, SurfaceRole, border_color, concentric_radius, focus_ring, radius_tier,
    surface_color,
};
use crate::motion::{
    MotionToken, PRESS_ICON_SCALE, PRESS_SCALE, effective_duration_for, effective_scale,
    is_reduced_motion,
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

/// Variant of [`filter_chip`] with a `.tabular_nums()` count badge.
/// Selected state is indicated by highlighted fill and accent border.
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

/// Visual track and sliding indicator pairing for [`sliding_tab_strip_styled`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TabStripVariant {
    /// Default Bento pill strip (`muted` track with `accent` sliding indicator).
    #[default]
    Muted,
    /// Dialog/inset pill strip (`SurfaceRole::Inset` track with `SurfaceRole::Base` indicator).
    Inset,
}

/// Tab descriptor for [`sliding_tab_strip`] and [`sliding_tab_strip_styled`].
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

/// Horizontal tab / segmented pill strip with native `View::follow` sliding indicator,
/// single-stop roving arrow-key navigation, pointer-click focus transfer (avoiding NSH 0.11.0
/// `roving::member`'s stale `focus_visible` ring on mouse clicks), horizontal `fadingEdgeLength`,
/// and reactive [`is_reduced_motion()`] fallback.
pub fn sliding_tab_strip<K: Clone + PartialEq + 'static>(
    items: Vec<TabItem<K>>,
    active: impl Fn() -> K + Copy + 'static,
    on_select: impl Fn(K) + Copy + 'static,
) -> impl IntoElement {
    sliding_tab_strip_styled(None, TabStripVariant::Muted, items, active, on_select)
}

/// Variant of [`sliding_tab_strip`] accepting an optional `accessibility_label` and [`TabStripVariant`].
pub fn sliding_tab_strip_styled<K: Clone + PartialEq + 'static>(
    accessibility_label: Option<&'static str>,
    variant: TabStripVariant,
    items: Vec<TabItem<K>>,
    active: impl Fn() -> K + Copy + 'static,
    on_select: impl Fn(K) + Copy + 'static,
) -> impl IntoElement {
    let count = items.len();
    let focused_idx = signal(None::<usize>);
    let keys: Rc<Vec<K>> = Rc::new(items.iter().map(|it| it.key.clone()).collect());
    let item_refs: Rc<Vec<ElementRef>> = Rc::new((0..count).map(|_| element_ref()).collect());

    let keys_stop = Rc::clone(&keys);
    let stop_idx = computed(move || {
        if let Some(i) = focused_idx.get()
            && i < count
        {
            return Some(i);
        }
        let cur = active();
        keys_stop
            .iter()
            .position(|k| *k == cur)
            .or_else(|| (count > 0).then_some(0))
    });

    let keys_ind = Rc::clone(&keys);
    let refs_ind = Rc::clone(&item_refs);
    let active_ref = computed(move || {
        let cur = active();
        keys_ind
            .iter()
            .position(|k| *k == cur)
            .and_then(|i| refs_ind.get(i).copied())
    });

    let indicator = view()
        .absolute()
        .top(px(2.0))
        .bottom(px(2.0))
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .follow(move || active_ref.get())
        .style_when(move || active_ref.get().is_none(), |s| s.hidden())
        .follow_transition(move || {
            (!is_reduced_motion()).then_some(LayoutTransition::spring(
                Spring::new(280.0).damping_ratio(0.85),
            ))
        })
        .rounded(move || px(concentric_radius(theme().radius.0, 2.0)))
        .bg(move || match variant {
            TabStripVariant::Muted => theme().accent,
            TabStripVariant::Inset => surface_color(SurfaceRole::Base),
        });

    let mut row = view()
        .role(AccessibilityRole::Tablist)
        .accessibility_orientation(Some(Axis::Horizontal))
        .optional_label(accessibility_label.map(SharedString::from))
        .flex_row()
        .self_start()
        .items_center()
        .gap(px(2.0))
        .p(px(2.0))
        .rounded(move || radius_tier(RadiusTier::Md))
        .border_1()
        .border_color(move || match variant {
            TabStripVariant::Muted => theme().border,
            TabStripVariant::Inset => border_color(BorderRole::Subtle),
        })
        .bg(move || match variant {
            TabStripVariant::Muted => theme().muted,
            TabStripVariant::Inset => surface_color(SurfaceRole::Inset),
        })
        .child(indicator);

    for (i, item) in items.into_iter().enumerate() {
        let item_ref = item_refs[i];
        let key_sel = item.key.clone();
        let key_press = item.key.clone();
        let key_text = item.key.clone();
        let key_hover = item.key.clone();
        let a11y_label = item.label.clone().map(Some);
        let keys_nav = Rc::clone(&keys);
        let refs_nav = Rc::clone(&item_refs);

        row = row.child(
            view()
                .element_ref(&item_ref)
                .role(AccessibilityRole::Tab)
                .accessible(true)
                .optional_label(a11y_label)
                .accessibility_state(move || AccessibilityState {
                    selected: active() == key_sel,
                    ..AccessibilityState::default()
                })
                .focusable(move || stop_idx.get() == Some(i))
                .on_focus(move || {
                    focused_idx.try_set(Some(i));
                })
                .on_blur(move || {
                    if focused_idx.try_get() == Some(Some(i)) {
                        focused_idx.try_set(None);
                    }
                })
                .on_press(move || {
                    // Move focus onto the clicked tab immediately (ready_focused ensures
                    // `focusable: true` applies before `Command::Focus`) so the focus ring
                    // never stays frozen on the previously selected tab.
                    focused_idx.set(Some(i));
                    on_select(key_press.clone());
                    item_ref.focus();
                })
                .on_key_down(move |ev: &KeyEvent| {
                    if count == 0 || ev.modifiers.holds_shortcut() {
                        return;
                    }
                    let next = match ev.key.as_str() {
                        "ArrowLeft" => (i + count - 1) % count,
                        "ArrowRight" => (i + 1) % count,
                        "Home" => 0,
                        "End" => count - 1,
                        _ => return,
                    };
                    if next == i {
                        return;
                    }
                    focused_idx.set(Some(next));
                    refs_nav[next].focus();
                    on_select(keys_nav[next].clone());
                })
                .h(px(26.0))
                .px_3()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .rounded(move || px(concentric_radius(theme().radius.0, 2.0)))
                .hover(move |s| {
                    let key_h = key_hover.clone();
                    s.style_when(
                        move || active() != key_h,
                        |s| s.bg(move || theme().secondary.opacity(0.75)),
                    )
                })
                .active(|s| s.scale(move || effective_scale(PRESS_SCALE)))
                .transition()
                .ease_in_out()
                .duration(move || effective_duration_for(MotionToken::Selection))
                .focus_visible(focus_ring)
                .child(text(item.label).text_xs().style_with(move |s| {
                    if active() == key_text {
                        s.font_weight(FontWeight::MEDIUM)
                            .text_color(move || match variant {
                                TabStripVariant::Muted => theme().accent_foreground,
                                TabStripVariant::Inset => theme().foreground,
                            })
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

/// Option descriptor for [`roving_radio_group`].
pub(crate) struct RovingRadioItem {
    pub(crate) selected: Rc<dyn Fn() -> bool>,
    pub(crate) title: Reactive<SharedString>,
    pub(crate) subtitle: Reactive<SharedString>,
    pub(crate) accessibility_label: Reactive<SharedString>,
    pub(crate) on_select: Rc<dyn Fn()>,
}

/// Single-stop roving radio group that moves focus on mouse clicks as well as arrow/Home/End
/// keys, avoiding stale `focus_visible` rings when switching options by pointer.
pub(crate) fn roving_radio_group(axis: Axis, items: Vec<RovingRadioItem>) -> View {
    let count = items.len();
    let focused_idx = signal(None::<usize>);
    let item_refs: Rc<Vec<ElementRef>> = Rc::new((0..count).map(|_| element_ref()).collect());
    let selected_fns: Rc<Vec<Rc<dyn Fn() -> bool>>> =
        Rc::new(items.iter().map(|it| Rc::clone(&it.selected)).collect());
    let select_cbs: Rc<Vec<Rc<dyn Fn()>>> =
        Rc::new(items.iter().map(|it| Rc::clone(&it.on_select)).collect());

    let sel_stop = Rc::clone(&selected_fns);
    let stop_idx = computed(move || {
        if let Some(i) = focused_idx.get()
            && i < count
        {
            return Some(i);
        }
        sel_stop
            .iter()
            .position(|f| f())
            .or_else(|| (count > 0).then_some(0))
    });

    let mut group = view()
        .role(AccessibilityRole::Radiogroup)
        .accessibility_orientation(Some(axis))
        .w_full()
        .gap_2();

    for (i, item) in items.into_iter().enumerate() {
        let item_ref = item_refs[i];
        let sel_state = Rc::clone(&item.selected);
        let sel_border = Rc::clone(&item.selected);
        let sel_bg = Rc::clone(&item.selected);
        let sel_hover = Rc::clone(&item.selected);
        let sel_ring = Rc::clone(&item.selected);
        let sel_dot_op = Rc::clone(&item.selected);
        let sel_dot_sc = Rc::clone(&item.selected);
        let sel_title = Rc::clone(&item.selected);
        let on_sel_press = Rc::clone(&item.on_select);
        let refs_nav = Rc::clone(&item_refs);
        let cbs_nav = Rc::clone(&select_cbs);

        group = group.child(
            view()
                .element_ref(&item_ref)
                .role(AccessibilityRole::Radio)
                .accessible(true)
                .optional_label(item.accessibility_label.map(Some))
                .accessibility_state(move || {
                    let on = sel_state();
                    AccessibilityState {
                        checked: Some(if on { Checked::True } else { Checked::False }),
                        selected: on,
                        ..AccessibilityState::default()
                    }
                })
                .focusable(move || stop_idx.get() == Some(i))
                .on_focus(move || {
                    focused_idx.try_set(Some(i));
                })
                .on_blur(move || {
                    if focused_idx.try_get() == Some(Some(i)) {
                        focused_idx.try_set(None);
                    }
                })
                .on_press(move || {
                    focused_idx.set(Some(i));
                    on_sel_press();
                    item_ref.focus();
                })
                .on_key_down(move |ev: &KeyEvent| {
                    if count == 0 || ev.modifiers.holds_shortcut() {
                        return;
                    }
                    let next = match ev.key.as_str() {
                        "ArrowUp" | "ArrowLeft" => (i + count - 1) % count,
                        "ArrowDown" | "ArrowRight" => (i + 1) % count,
                        "Home" => 0,
                        "End" => count - 1,
                        _ => return,
                    };
                    if next == i {
                        return;
                    }
                    focused_idx.set(Some(next));
                    refs_nav[next].focus();
                    cbs_nav[next]();
                })
                .w_full()
                .px_3()
                .py(px(10.0))
                .flex_row()
                .items_center()
                .gap_3()
                .rounded(move || radius_tier(RadiusTier::Md))
                .border_1()
                .border_color(move || {
                    if sel_border() {
                        theme().primary
                    } else {
                        theme().border
                    }
                })
                .bg(move || {
                    if sel_bg() {
                        theme().accent
                    } else {
                        theme().background
                    }
                })
                .hover(move |s| {
                    let sel_h = Rc::clone(&sel_hover);
                    s.bg(move || {
                        if sel_h() {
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
                            if sel_ring() {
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
                                .opacity(move || if sel_dot_op() { 1.0_f32 } else { 0.0_f32 })
                                .scale(move || {
                                    if sel_dot_sc() || is_reduced_motion() {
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
                            text(item.title)
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(move || {
                                    if sel_title() {
                                        theme().accent_foreground
                                    } else {
                                        theme().foreground
                                    }
                                }),
                        )
                        .child(
                            text(item.subtitle)
                                .text_xs()
                                .text_color(move || theme().muted_foreground),
                        ),
                ),
        );
    }

    group
}
