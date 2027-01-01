//! Styled buttons, icon actions, segmented icon controls, tooltips, and external links.

use nsh_base::{button as base_button, link, theme, tooltip};
use nsh_core::element::IntoTooltip;
use nsh_core::prelude::*;

use super::icons::{self, svg_icon};
use super::{RadiusTier, color, concentric_radius, focus_ring, radius_tier};
use crate::motion::{
    MotionToken, PRESS_ICON_SCALE, PRESS_SCALE, TOOLTIP_INTENT_DELAY_MS, effective_duration_for,
    effective_scale, is_reduced_motion,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActionSize {
    Compact,
    Standard,
    Large,
}

impl ActionSize {
    const fn height(self) -> f32 {
        match self {
            Self::Compact => 28.0,
            Self::Standard => 34.0,
            Self::Large => 40.0,
        }
    }

    const fn px_pad(self) -> f32 {
        match self {
            Self::Compact => 10.0,
            Self::Standard => 12.0,
            Self::Large => 16.0,
        }
    }

    const fn gap(self) -> f32 {
        match self {
            Self::Compact => 4.0,
            Self::Standard | Self::Large => 6.0,
        }
    }

    const fn icon_size(self) -> f32 {
        match self {
            Self::Compact => 14.0,
            Self::Standard | Self::Large => 16.0,
        }
    }

    fn radius_tier(self) -> RadiusTier {
        match self {
            Self::Compact => RadiusTier::Sm,
            Self::Standard | Self::Large => RadiusTier::Md,
        }
    }
}

/// Semantic button emphasis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    /// The one committal action of a region.
    Primary,
    /// An ordinary visible action.
    Secondary,
    /// A quiet toolbar or inline action.
    Ghost,
    /// An irreversible destructive action (e.g. confirming deletion/uninstall).
    Destructive,
}

/// Visual emphasis for non-text icon buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    /// Solid primary accent icon CTA (30pt toolbar scale).
    Primary,
    /// Bordered toolbar icon button (30pt scale).
    Secondary,
    /// Bordered destructive toolbar icon button (30pt scale).
    ToolbarDanger,
    /// Bordered toolbar launcher button (30pt scale).
    ToolbarLaunch,
    /// Compact bordered launcher button (26pt row scale).
    Launch,
    /// Borderless utility action (export, refresh, dismiss).
    Subtle,
    /// Borderless destructive trigger.
    Danger,
}

/// Convenience alias for [`action`].
pub fn button(
    kind: ButtonKind,
    label: impl IntoReactive<SharedString>,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    action(kind, label, on_press)
}

/// A labeled action button (34pt desktop standard scale), enabled.
pub fn action(
    kind: ButtonKind,
    label: impl IntoReactive<SharedString>,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    build_action(
        ActionSpec {
            kind,
            size: ActionSize::Standard,
            icon_markup: None,
            show_busy_spinner: false,
            el_ref: None,
        },
        label,
        || false,
        || false,
        on_press,
    )
}

/// A labeled action button (34pt desktop standard scale), disabled while `disabled` reads true.
pub fn action_disabled(
    kind: ButtonKind,
    label: impl IntoReactive<SharedString>,
    disabled: impl Fn() -> bool + 'static,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    build_action(
        ActionSpec {
            kind,
            size: ActionSize::Standard,
            icon_markup: None,
            show_busy_spinner: false,
            el_ref: None,
        },
        label,
        disabled,
        || false,
        on_press,
    )
}

/// A labeled action button (34pt desktop standard scale) that marks itself busy for screen readers,
/// renders an inline busy spinner (`B` / static under `reduce_motion()`), and disables activation while `busy` reads true.
pub fn action_busy(
    kind: ButtonKind,
    label: impl IntoReactive<SharedString>,
    busy: impl Fn() -> bool + Copy + 'static,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    build_action(
        ActionSpec {
            kind,
            size: ActionSize::Standard,
            icon_markup: None,
            show_busy_spinner: true,
            el_ref: None,
        },
        label,
        busy,
        busy,
        on_press,
    )
}

/// A compact labeled action button (28pt row/toolbar compact scale), enabled.
pub fn action_sm(
    kind: ButtonKind,
    label: impl IntoReactive<SharedString>,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    build_action(
        ActionSpec {
            kind,
            size: ActionSize::Compact,
            icon_markup: None,
            show_busy_spinner: false,
            el_ref: None,
        },
        label,
        || false,
        || false,
        on_press,
    )
}

/// A compact labeled action button (28pt row/toolbar compact scale), disabled while `disabled` reads true.
pub fn action_sm_disabled(
    kind: ButtonKind,
    label: impl IntoReactive<SharedString>,
    disabled: impl Fn() -> bool + 'static,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    build_action(
        ActionSpec {
            kind,
            size: ActionSize::Compact,
            icon_markup: None,
            show_busy_spinner: false,
            el_ref: None,
        },
        label,
        disabled,
        || false,
        on_press,
    )
}

/// An emphasized labeled action button (40pt desktop emphasized scale), enabled.
pub fn action_lg(
    kind: ButtonKind,
    label: impl IntoReactive<SharedString>,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    build_action(
        ActionSpec {
            kind,
            size: ActionSize::Large,
            icon_markup: None,
            show_busy_spinner: false,
            el_ref: None,
        },
        label,
        || false,
        || false,
        on_press,
    )
}

/// A labeled action button with a leading 16pt SVG icon.
pub fn action_with_icon(
    kind: ButtonKind,
    icon_markup: &'static str,
    label: impl IntoReactive<SharedString>,
    disabled: impl Fn() -> bool + 'static,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    build_action(
        ActionSpec {
            kind,
            size: ActionSize::Standard,
            icon_markup: Some(icon_markup),
            show_busy_spinner: false,
            el_ref: None,
        },
        label,
        disabled,
        || false,
        on_press,
    )
}

/// A labeled 34pt action button with a leading 16pt icon slot that swaps to a busy spinner
/// (respecting `is_reduced_motion()`) and disables activation while `busy` reads true.
pub fn action_busy_with_icon(
    kind: ButtonKind,
    icon_markup: &'static str,
    label: impl IntoReactive<SharedString>,
    busy: impl Fn() -> bool + Copy + 'static,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    build_action(
        ActionSpec {
            kind,
            size: ActionSize::Standard,
            icon_markup: Some(icon_markup),
            show_busy_spinner: true,
            el_ref: None,
        },
        label,
        busy,
        busy,
        on_press,
    )
}

/// Standard 34pt icon CTA exposing an [`ElementRef`] for keyboard focus restoration.
pub fn action_with_icon_ref(
    kind: ButtonKind,
    icon_markup: &'static str,
    label: impl IntoReactive<SharedString>,
    el_ref: &ElementRef,
    disabled: impl Fn() -> bool + 'static,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    build_action(
        ActionSpec {
            kind,
            size: ActionSize::Standard,
            icon_markup: Some(icon_markup),
            show_busy_spinner: false,
            el_ref: Some(el_ref),
        },
        label,
        disabled,
        || false,
        on_press,
    )
}

struct ActionSpec<'a> {
    kind: ButtonKind,
    size: ActionSize,
    icon_markup: Option<&'static str>,
    show_busy_spinner: bool,
    el_ref: Option<&'a ElementRef>,
}

fn build_action(
    spec: ActionSpec<'_>,
    label: impl IntoReactive<SharedString>,
    disabled: impl Fn() -> bool + 'static,
    busy: impl Fn() -> bool + Copy + 'static,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    let ActionSpec {
        kind,
        size,
        icon_markup,
        show_busy_spinner,
        el_ref,
    } = spec;
    let mut element = base_button()
        .on_press(on_press)
        .disabled(disabled)
        .busy(busy)
        .h(px(size.height()))
        .px(px(size.px_pad()))
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(size.gap()))
        .rounded(move || radius_tier(size.radius_tier()))
        .transition()
        .ease_out()
        .duration(move || effective_duration_for(MotionToken::Hover))
        .active(|s| s.scale(move || effective_scale(PRESS_SCALE)))
        .focus_visible(focus_ring)
        .disabled_style(|s| s.opacity(0.45));
    if let Some(r) = el_ref {
        element = element.element_ref(r);
    }

    let compact = size == ActionSize::Compact;
    let emphasized = size == ActionSize::Large;
    let label_view = |fg: fn() -> AdaptiveColor, medium: bool| {
        let t = text(label).text_color(fg);
        let t = if compact { t.text_xs() } else { t.text_sm() };
        if emphasized {
            t.font_weight(FontWeight::SEMIBOLD)
        } else if medium {
            t.font_weight(FontWeight::MEDIUM)
        } else {
            t
        }
    };
    let icon_size = size.icon_size();

    let leading_slot = move |fg: fn() -> AdaptiveColor| {
        if show_busy_spinner {
            if let Some(m) = icon_markup {
                Some(
                    view()
                        .size(px(icon_size))
                        .flex_shrink_0()
                        .items_center()
                        .justify_center()
                        .child(when(busy, move || {
                            view()
                                .size(px(icon_size))
                                .items_center()
                                .justify_center()
                                .style_when(move || !is_reduced_motion(), |s| s.animate_spin())
                                .child(svg_icon(icons::ROTATE_CW, icon_size, fg))
                        }))
                        .child(when(move || !busy(), move || svg_icon(m, icon_size, fg)))
                        .into_element(),
                )
            } else {
                Some(
                    when(busy, move || {
                        view()
                            .size(px(icon_size))
                            .items_center()
                            .justify_center()
                            .style_when(move || !is_reduced_motion(), |s| s.animate_spin())
                            .child(svg_icon(icons::ROTATE_CW, icon_size, fg))
                    })
                    .into_element(),
                )
            }
        } else {
            icon_markup.map(|m| svg_icon(m, icon_size, fg).into_element())
        }
    };

    match kind {
        ButtonKind::Primary => element
            .bg(move || theme().primary)
            .hover(|s| s.opacity(0.9))
            .active(|s| s.opacity(0.85))
            .child(leading_slot(|| theme().primary_foreground))
            .child(label_view(|| theme().primary_foreground, true)),
        ButtonKind::Secondary => element
            .border_1()
            .border_color(move || theme().border)
            .bg(move || theme().background)
            .hover(|s| s.bg(move || theme().accent))
            .active(|s| s.bg(move || theme().muted))
            .child(leading_slot(|| theme().foreground))
            .child(label_view(|| theme().foreground, false)),
        ButtonKind::Ghost => element
            .hover(|s| s.bg(move || theme().accent))
            .active(|s| s.bg(move || theme().muted))
            .child(leading_slot(|| theme().muted_foreground))
            .child(label_view(|| theme().muted_foreground, false)),
        ButtonKind::Destructive => element
            .bg(move || theme().destructive)
            .hover(|s| s.opacity(0.9))
            .active(|s| s.opacity(0.85))
            .child(leading_slot(|| color("destructive-foreground")))
            .child(label_view(|| color("destructive-foreground"), true)),
    }
}

/// A desktop hover/focus tooltip following the popover surface tokens and
/// subtle fade/scale entrance/exit motion (automatically skipped when `reduce_motion` is set).
pub fn hint_tooltip(label: impl IntoReactive<SharedString>) -> impl IntoTooltip {
    tooltip()
        .delay(TOOLTIP_INTENT_DELAY_MS)
        .margin(px(8.0))
        .transition_all()
        .duration(move || effective_duration_for(MotionToken::OverlayExit))
        .starting_style(|s| {
            s.opacity(move || {
                if is_reduced_motion() {
                    1.0_f32
                } else {
                    0.0_f32
                }
            })
            .scale(move || {
                if is_reduced_motion() {
                    1.0_f32
                } else {
                    0.96_f32
                }
            })
        })
        .ending_style(|s| {
            s.opacity(move || {
                if is_reduced_motion() {
                    1.0_f32
                } else {
                    0.0_f32
                }
            })
            .scale(move || {
                if is_reduced_motion() {
                    1.0_f32
                } else {
                    0.96_f32
                }
            })
        })
        .child(
            view()
                .max_w(px(260.0))
                .px_2p5()
                .py_1()
                .rounded(move || radius_tier(RadiusTier::Md))
                .border_1()
                .border_color(move || theme().border)
                .bg(move || theme().popover)
                .shadow_sm()
                .child(
                    text(label)
                        .text_xs()
                        .text_color(move || theme().popover_foreground),
                ),
        )
}

/// A non-text vector icon action with screen-reader label and hover tooltip.
pub fn icon_action(
    kind: IconKind,
    markup: &'static str,
    label: &'static str,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    icon_action_with_tip(kind, markup, label, label, || false, on_press)
}

/// A non-text vector icon action that disables cleanly while `disabled` reads true.
pub fn icon_action_disabled(
    kind: IconKind,
    markup: &'static str,
    label: &'static str,
    disabled: impl Fn() -> bool + 'static,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    icon_action_with_tip(kind, markup, label, label, disabled, on_press)
}

/// A non-text vector icon action with separate reactive tooltip text.
pub fn icon_action_with_tip<M>(
    kind: IconKind,
    markup: &'static str,
    a11y_label: impl nsh_core::element::IntoProp<Option<SharedString>, M>,
    tooltip_label: impl IntoReactive<SharedString>,
    disabled: impl Fn() -> bool + 'static,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    icon_action_spinning_with_tip(
        kind,
        markup,
        a11y_label,
        tooltip_label,
        disabled,
        || false,
        on_press,
    )
}

/// A non-text vector icon action whose inner icon spins while `spinning` reads true.
pub fn icon_action_spinning_with_tip<M>(
    kind: IconKind,
    markup: &'static str,
    a11y_label: impl nsh_core::element::IntoProp<Option<SharedString>, M>,
    tooltip_label: impl IntoReactive<SharedString>,
    disabled: impl Fn() -> bool + 'static,
    spinning: impl Fn() -> bool + Copy + 'static,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    let size = match kind {
        IconKind::Primary
        | IconKind::Secondary
        | IconKind::ToolbarDanger
        | IconKind::ToolbarLaunch => 30.0,
        IconKind::Launch | IconKind::Subtle | IconKind::Danger => 26.0,
    };
    let icon_size = match kind {
        IconKind::Primary
        | IconKind::Secondary
        | IconKind::ToolbarDanger
        | IconKind::ToolbarLaunch => 16.0,
        IconKind::Launch | IconKind::Subtle | IconKind::Danger => 14.0,
    };
    let render_icon = move |color_fn: fn() -> AdaptiveColor| {
        view()
            .size(px(icon_size))
            .items_center()
            .justify_center()
            .style_when(
                move || spinning() && !is_reduced_motion(),
                |s| s.animate_spin(),
            )
            .child(svg_icon(markup, icon_size, color_fn))
    };
    let base = base_button()
        .on_press(on_press)
        .disabled(disabled)
        .busy(spinning)
        .accessibility_label(a11y_label)
        .w(px(size))
        .h(px(size))
        .items_center()
        .justify_center()
        .rounded(move || {
            if size <= 28.0 {
                radius_tier(RadiusTier::Sm)
            } else {
                radius_tier(RadiusTier::Md)
            }
        })
        .transition()
        .ease_out()
        .duration(move || effective_duration_for(MotionToken::Hover))
        .active(|s| s.scale(move || effective_scale(PRESS_ICON_SCALE)))
        .focus_visible(focus_ring)
        .disabled_style(|s| s.opacity(0.45));

    let styled = match kind {
        IconKind::Primary => base
            .bg(move || theme().primary)
            .hover(|s| s.opacity(0.9))
            .active(|s| s.opacity(0.85))
            .child(render_icon(|| theme().primary_foreground)),
        IconKind::Secondary => base
            .border_1()
            .border_color(move || theme().border)
            .bg(move || theme().background)
            .hover(|s| {
                s.bg(move || theme().accent)
                    .border_color(move || theme().ring)
            })
            .active(|s| s.bg(move || theme().muted))
            .child(render_icon(|| theme().foreground)),
        IconKind::ToolbarDanger => base
            .border_1()
            .border_color(move || theme().border)
            .bg(move || theme().background)
            .hover(|s| {
                s.bg(move || theme().destructive.opacity(0.12))
                    .border_color(move || theme().destructive)
            })
            .active(|s| s.bg(move || theme().destructive.opacity(0.18)))
            .child(render_icon(|| theme().destructive.opacity(0.85))),
        IconKind::ToolbarLaunch | IconKind::Launch => base
            .border_1()
            .border_color(move || theme().border)
            .bg(move || theme().secondary)
            .hover(|s| {
                s.bg(move || theme().accent)
                    .border_color(move || theme().ring)
            })
            .active(|s| s.bg(move || theme().muted))
            .child(render_icon(|| theme().foreground)),
        IconKind::Subtle => base
            .hover(|s| s.bg(move || theme().accent))
            .active(|s| s.bg(move || theme().muted))
            .child(render_icon(|| theme().muted_foreground)),
        IconKind::Danger => base
            .hover(|s| s.bg(move || theme().destructive.opacity(0.12)))
            .active(|s| s.bg(move || theme().destructive.opacity(0.18)))
            .child(render_icon(|| theme().muted_foreground)),
    };

    view()
        .flex_shrink_0()
        .tooltip(hint_tooltip(tooltip_label))
        .child(styled)
}

/// One segment of a compact non-text segmented control (e.g. appearance modes).
pub fn segmented_icon(
    active: impl Fn() -> bool + Copy + 'static,
    markup: &'static str,
    label: &'static str,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    segmented_icon_reactive(active, markup, label, on_press)
}

/// Reactive variant of [`segmented_icon`] whose tooltip and accessibility label update live
/// when `label` changes (e.g. across locale switches).
pub fn segmented_icon_reactive(
    active: impl Fn() -> bool + Copy + 'static,
    markup: &'static str,
    label: impl IntoReactive<SharedString>,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    let label = label.into_reactive();
    let a11y_label = label.clone().map(Some);
    view().flex_shrink_0().tooltip(hint_tooltip(label)).child(
        base_button()
            .on_press(on_press)
            .selected(active)
            .accessibility_label(a11y_label)
            .w(px(26.0))
            .h(px(24.0))
            .items_center()
            .justify_center()
            .rounded(move || px(concentric_radius(theme().radius.0, 2.0)))
            .style_when(active, |s| s.bg(move || theme().accent))
            .hover(|s| s.bg(move || theme().secondary))
            .active(|s| s.scale(move || effective_scale(PRESS_ICON_SCALE)))
            .transition()
            .ease_in_out()
            .duration(move || effective_duration_for(MotionToken::Selection))
            .focus_visible(focus_ring)
            .child(svg_icon(markup, 14.0, move || {
                if active() {
                    theme().accent_foreground
                } else {
                    theme().muted_foreground
                }
            })),
    )
}

/// Pill container for text-based segmented controls, matching `theme_mode_segmented`.
///
/// Defaults to hugging its children (`self_start` + `flex_shrink_0`) so it never
/// stretches with empty trailing space inside vertical flex columns or collapses
/// inside crowded horizontal rows.
pub fn segmented_text_group() -> View {
    view()
        .flex_row()
        .self_start()
        .flex_shrink_0()
        .items_center()
        .gap(px(2.0))
        .p(px(2.0))
        .rounded(move || radius_tier(RadiusTier::Md))
        .border_1()
        .border_color(move || theme().border)
        .bg(move || theme().muted)
}

/// One segment of a compact text-based segmented control inside [`segmented_text_group`].
pub fn segmented_text_item(
    active: impl Fn() -> bool + Copy + 'static,
    label: impl IntoReactive<SharedString>,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    segmented_text_item_disabled(active, || false, label, on_press)
}

/// Disabled-aware variant of [`segmented_text_item`]; disabled segments stay skipped from interaction.
pub fn segmented_text_item_disabled(
    active: impl Fn() -> bool + Copy + 'static,
    disabled: impl Fn() -> bool + 'static,
    label: impl IntoReactive<SharedString>,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    base_button()
        .on_press(on_press)
        .disabled(disabled)
        .selected(active)
        .h(px(24.0))
        .px(px(10.0))
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(move || px(concentric_radius(theme().radius.0, 2.0)))
        .style_when(active, |s| s.bg(move || theme().accent))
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
        .focus_visible(focus_ring)
        .disabled_style(|s| s.opacity(0.45))
        .child(text(label).text_xs().style_with(move |s| {
            if active() {
                s.font_weight(FontWeight::MEDIUM)
                    .text_color(move || theme().accent_foreground)
            } else {
                s.text_color(move || theme().muted_foreground)
            }
        }))
}

/// An inline external hyperlink with underline, external indicator, and `H` color hover (zero shift).
pub fn external_link<M>(
    label: impl IntoReactive<SharedString>,
    href: impl nsh_core::element::IntoProp<Option<SharedString>, M>,
) -> impl IntoElement {
    link()
        .href(href)
        .flex_row()
        .items_center()
        .gap_1()
        .rounded(px(4.0))
        .transition_colors()
        .duration(move || effective_duration_for(MotionToken::Hover))
        .focus_visible(focus_ring)
        .hover(|s| s.opacity(0.8))
        .active(|s| s.opacity(0.65))
        .child(
            text(label)
                .text_xs()
                .underline()
                .underline_offset(px(2.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(move || theme().primary),
        )
        .child(svg_icon(super::icons::EXTERNAL_LINK, 13.0, move || {
            theme().primary
        }))
}

/// A button-styled external hyperlink (34pt desktop scale, e.g. primary release download CTA).
pub fn external_link_button<M>(
    kind: ButtonKind,
    label: impl IntoReactive<SharedString>,
    href: impl nsh_core::element::IntoProp<Option<SharedString>, M>,
) -> impl IntoElement {
    let base = link()
        .href(href)
        .h(px(ActionSize::Standard.height()))
        .px_3()
        .flex_row()
        .items_center()
        .justify_center()
        .gap_1p5()
        .rounded(move || radius_tier(RadiusTier::Md))
        .transition()
        .ease_out()
        .duration(move || effective_duration_for(MotionToken::Hover))
        .active(|s| s.scale(move || effective_scale(PRESS_SCALE)))
        .focus_visible(focus_ring);
    match kind {
        ButtonKind::Primary => base
            .bg(move || theme().primary)
            .hover(|s| s.opacity(0.9))
            .active(|s| s.opacity(0.85))
            .child(
                text(label)
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(move || theme().primary_foreground),
            )
            .child(svg_icon(super::icons::EXTERNAL_LINK, 16.0, move || {
                theme().primary_foreground
            })),
        _ => base
            .border_1()
            .border_color(move || theme().border)
            .bg(move || theme().background)
            .hover(|s| s.bg(move || theme().accent))
            .active(|s| s.bg(move || theme().muted))
            .child(text(label).text_sm().text_color(move || theme().foreground))
            .child(svg_icon(super::icons::EXTERNAL_LINK, 16.0, move || {
                theme().foreground
            })),
    }
}
