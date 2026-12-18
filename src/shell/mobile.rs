//! Adaptive mobile shell primitives shared across desktop-and-Android NSH apps:
//! - [`mobile_touch_icon`]: 44pt+ circular touch-target icon button with `reduce_motion()`
//! - [`mobile_top_bar`] / [`mobile_top_bar_with_below`]: Edge-to-Edge safe-area header bar
//! - [`floating_dock`] / [`floating_dock_item`]: floating capsule bottom dock with `99+` badges & auto-hide
//! - [`mobile_aware_notice_overlay`]: notice overlay lifted above the floating dock on mobile

use nsh_base::{button as base_button, theme};
use nsh_core::element::IntoProp;
use nsh_core::prelude::*;

use crate::motion::{
    MotionToken, PRESS_ICON_SCALE, effective_duration, effective_duration_for, effective_glass,
    effective_scale, is_glass_enabled, is_reduced_motion,
};
use crate::responsive::effective_safe_insets;
use crate::ui::{color, focus_ring, svg_icon};

use super::{NoticeCenter, NoticePosition, is_mobile_platform};

/// Standard mobile top-bar touch target (`44pt`).
pub const MOBILE_TOP_BAR_ICON_SIZE: f32 = 44.0;

/// 44pt+ circular touch-target icon button for mobile headers and toolbars.
///
/// Honors `reduce_motion()`, applies `focus_visible(focus_ring)`, and accepts
/// either static `&str` / `SharedString` or reactive `Fn() -> SharedString` /
/// `Fn() -> Option<SharedString>` for `a11y_label`.
pub fn mobile_touch_icon<M>(
    icon_svg: &'static str,
    a11y_label: impl IntoProp<Option<SharedString>, M>,
    active: impl Fn() -> bool + Copy + 'static,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    mobile_touch_icon_spinning(icon_svg, a11y_label, active, || false, on_press)
}

/// Variant of [`mobile_touch_icon`] with a reactive `spinning` busy state (`animate_spin`
/// gated by `!is_reduced_motion()`) and unified `44pt` circular hit area.
pub fn mobile_touch_icon_spinning<M>(
    icon_svg: &'static str,
    a11y_label: impl IntoProp<Option<SharedString>, M>,
    active: impl Fn() -> bool + Copy + 'static,
    spinning: impl Fn() -> bool + Copy + 'static,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    base_button()
        .on_press(on_press)
        .selected(active)
        .busy(spinning)
        .accessibility_label(a11y_label)
        .w(px(MOBILE_TOP_BAR_ICON_SIZE))
        .h(px(MOBILE_TOP_BAR_ICON_SIZE))
        .rounded_full()
        .items_center()
        .justify_center()
        .style_when(active, |s| s.bg(move || theme().accent))
        .active(|s| {
            s.bg(move || theme().muted)
                .scale(move || effective_scale(PRESS_ICON_SCALE))
        })
        .transition()
        .ease_out()
        .duration(move || effective_duration_for(MotionToken::Hover))
        .focus_visible(focus_ring)
        .child(
            view()
                .size(px(19.0))
                .items_center()
                .justify_center()
                .style_when(
                    move || spinning() && !is_reduced_motion(),
                    |s| s.animate_spin(),
                )
                .child(svg_icon(icon_svg, 19.0, move || {
                    if active() {
                        theme().primary
                    } else {
                        theme().foreground
                    }
                })),
        )
}

fn build_mobile_top_bar(
    left: impl IntoElement,
    right: impl IntoElements,
    below: Option<AnyElement>,
) -> View {
    view()
        .w_full()
        .bg(move || theme().sidebar)
        .border_b_1()
        .border_color(move || color("sidebar-border"))
        .pt(move || px(effective_safe_insets().top + 4.0))
        .pb_2()
        .pl(move || px(effective_safe_insets().horizontal_safe_margin(12.0).0))
        .pr(move || px(effective_safe_insets().horizontal_safe_margin(12.0).1))
        .gap_2()
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.0))
                        .overflow_hidden()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(left),
                )
                .child(
                    view()
                        .flex_shrink_0()
                        .flex_row()
                        .items_center()
                        .gap_0p5()
                        .children(right.into_elements()),
                ),
        )
        .child(below)
}

/// Edge-to-Edge compact top bar whose surface flows cleanly behind the status bar and display cutout.
pub fn mobile_top_bar(left: impl IntoElement, right: impl IntoElements) -> View {
    build_mobile_top_bar(left, right, None)
}

/// Edge-to-Edge compact top bar with a secondary row below the main header (e.g. an inline search input).
pub fn mobile_top_bar_with_below(
    left: impl IntoElement,
    right: impl IntoElements,
    below: impl IntoElement,
) -> View {
    build_mobile_top_bar(left, right, Some(below.into_element()))
}

/// Capsule navigation tab for [`floating_dock`] with 62×48pt minimum touch target,
/// active pill highlight, `99+` capped badge, `reduce_motion()`, and `focus_visible(focus_ring)`.
pub fn floating_dock_item(
    active: impl Fn() -> bool + Copy + 'static,
    icon_svg: &'static str,
    label: impl IntoReactive<SharedString>,
    badge: impl Fn() -> Option<usize> + Copy + 'static,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    let label = label.into_reactive();
    let a11y_label = label.clone().map(Some);
    base_button()
        .on_press(move || {
            if is_mobile_platform() {
                crate::motion::trigger_haptic(nsh_core::Haptic::Selection);
            }
            on_press();
        })
        .selected(active)
        .accessibility_label(a11y_label)
        .min_w(px(62.0))
        .min_h(px(48.0))
        .px_3p5()
        .py_1p5()
        .rounded_full()
        .items_center()
        .justify_center()
        .gap_0p5()
        .style_when(active, |s| s.bg(move || theme().accent))
        .active(|s| s.scale(move || effective_scale(0.96)))
        .transition()
        .ease_out()
        .duration(move || effective_duration_for(MotionToken::Hover))
        .focus_visible(focus_ring)
        .child(
            view()
                .relative()
                .items_center()
                .justify_center()
                .child(svg_icon(icon_svg, 19.0, move || {
                    if active() {
                        theme().primary
                    } else {
                        theme().muted_foreground
                    }
                }))
                .child(when(
                    move || badge().is_some_and(|n| n > 0),
                    move || {
                        view()
                            .absolute()
                            .top(px(-4.0))
                            .right(px(-10.0))
                            .px_1()
                            .rounded_full()
                            .bg(move || theme().primary)
                            .child(
                                text(move || {
                                    let n = badge().unwrap_or(0);
                                    if n > 99 {
                                        "99+".to_owned()
                                    } else {
                                        n.to_string()
                                    }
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
                    if active() {
                        s.font_weight(FontWeight::SEMIBOLD)
                            .text_color(move || theme().primary)
                    } else {
                        s.text_color(move || theme().muted_foreground)
                    }
                }),
        )
}

/// Floating bottom capsule dock positioned above the system gesture bar with
/// concentric display R-corner clearance and scroll auto-hide animation honoring `reduce_motion()`.
pub fn floating_dock(
    visible: impl Fn() -> bool + Copy + 'static,
    content: impl IntoElements,
) -> View {
    view()
        .test_id("mobile-bottom-dock")
        .absolute()
        .bottom(move || px(effective_safe_insets().floating_dock_bottom_offset()))
        .left_0()
        .right_0()
        .pl(move || px(effective_safe_insets().bottom_corner_horizontal().0))
        .pr(move || px(effective_safe_insets().bottom_corner_horizontal().1))
        .z_index(25)
        .items_center()
        .pointer_events(PointerEvents::BoxNone)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_1()
                .p_1p5()
                .rounded_full()
                .bg(move || {
                    if is_glass_enabled() {
                        theme().card.opacity(0.86)
                    } else {
                        theme().card.opacity(0.96)
                    }
                })
                .style_when(is_glass_enabled, |s| {
                    s.glass_effect(effective_glass(
                        nsh_core::GlassEffect::Regular.interactive(),
                    ))
                })
                .border_1()
                .border_color(move || theme().border)
                .shadow_lg()
                .pointer_events(move || {
                    if visible() {
                        PointerEvents::Auto
                    } else {
                        PointerEvents::None
                    }
                })
                .translate_y(move || {
                    if visible() || is_reduced_motion() {
                        px(0.0)
                    } else {
                        px(112.0)
                    }
                })
                .opacity(move || if visible() { 1.0_f32 } else { 0.0_f32 })
                .transition_all()
                .duration(move || effective_duration(200.0))
                .children(content.into_elements()),
        )
}

/// Hysteresis scroll tracker for [`floating_dock`] auto-hide, preventing micro-jitter
/// on small finger tremors (`hide_delta = 20pt`, `show_delta = 10pt`, `top_pin_y = 24pt`).
#[derive(Debug, Clone, Copy)]
pub struct DockScrollTracker {
    last_y: f32,
    acc_delta: f32,
    visible: bool,
}

impl Default for DockScrollTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl DockScrollTracker {
    pub const fn new() -> Self {
        Self {
            last_y: 0.0,
            acc_delta: 0.0,
            visible: true,
        }
    }

    pub const fn is_visible(&self) -> bool {
        self.visible
    }

    /// Feeds the current scroll `offset_y` (in points) and returns the updated dock visibility.
    pub fn update(&mut self, offset_y: f32) -> bool {
        if offset_y <= 24.0 {
            self.last_y = offset_y.max(0.0);
            self.acc_delta = 0.0;
            self.visible = true;
            return true;
        }
        let dy = offset_y - self.last_y;
        self.last_y = offset_y;
        if (dy > 0.0 && self.acc_delta < 0.0) || (dy < 0.0 && self.acc_delta > 0.0) {
            self.acc_delta = 0.0;
        }
        self.acc_delta += dy;
        if self.visible && self.acc_delta >= 20.0 {
            self.visible = false;
            self.acc_delta = 0.0;
        } else if !self.visible && self.acc_delta <= -10.0 {
            self.visible = true;
            self.acc_delta = 0.0;
        }
        self.visible
    }

    pub fn reset(&mut self) {
        self.last_y = 0.0;
        self.acc_delta = 0.0;
        self.visible = true;
    }
}

/// Wraps [`NoticeCenter::overlay`] with mobile safe-area clearance matching the active
/// [`NoticePosition`] (top notch/status-bar inset for [`NoticePosition::Top`], floating dock
/// clearance for [`NoticePosition::Bottom`]; `0.0` on desktop) and `z_index(60)` pass-through
/// pointer events.
pub fn mobile_aware_notice_overlay(
    notices: &NoticeCenter,
    visible: impl Fn() -> bool + Copy + 'static,
) -> impl IntoElement {
    let center = *notices;
    mobile_aware_notice_overlay_with_position(center, move || center.position(), visible)
}

/// Same as [`mobile_aware_notice_overlay`], pinned to an explicit [`NoticePosition`] without
/// changing `notices`'s default position.
pub fn mobile_aware_notice_overlay_at(
    notices: &NoticeCenter,
    position: NoticePosition,
    visible: impl Fn() -> bool + Copy + 'static,
) -> impl IntoElement {
    let center = *notices;
    view()
        .test_id("mobile-aware-notice-overlay")
        .absolute()
        .inset_0()
        .pt(move || {
            if is_mobile_platform() && position == NoticePosition::Top {
                px(effective_safe_insets().top)
            } else {
                px(0.0)
            }
        })
        .pb(move || {
            if is_mobile_platform() && position == NoticePosition::Bottom {
                px(effective_safe_insets().floating_dock_scroll_clearance())
            } else {
                px(0.0)
            }
        })
        .z_index(60)
        .pointer_events(PointerEvents::BoxNone)
        .child(
            view()
                .flex_1()
                .w_full()
                .relative()
                .pointer_events(PointerEvents::BoxNone)
                .child(center.overlay_at(position, visible)),
        )
}

fn mobile_aware_notice_overlay_with_position(
    center: NoticeCenter,
    position: impl Fn() -> NoticePosition + Copy + 'static,
    visible: impl Fn() -> bool + Copy + 'static,
) -> impl IntoElement {
    view()
        .test_id("mobile-aware-notice-overlay")
        .absolute()
        .inset_0()
        .pt(move || {
            if is_mobile_platform() && position() == NoticePosition::Top {
                px(effective_safe_insets().top)
            } else {
                px(0.0)
            }
        })
        .pb(move || {
            if is_mobile_platform() && position() == NoticePosition::Bottom {
                px(effective_safe_insets().floating_dock_scroll_clearance())
            } else {
                px(0.0)
            }
        })
        .z_index(60)
        .pointer_events(PointerEvents::BoxNone)
        .child(
            view()
                .flex_1()
                .w_full()
                .relative()
                .pointer_events(PointerEvents::BoxNone)
                .child(center.overlay(visible)),
        )
}
