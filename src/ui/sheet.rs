//! Bottom action sheet for touch-friendly mobile command menus (and compact overlays).
//!
//! Honors system safe-area bottom/horizontal insets, rounded display corners,
//! minimum 48dp touch targets, semantic theme tokens, and `reduce_motion()`.

use std::rc::Rc;

use nsh_base::{button as base_button, dialog, theme};
use nsh_core::prelude::*;

use crate::i18n::{self, bento_locale, CopyKey};
use crate::motion::{
    drag_release_spring, effective_duration_for, is_reduced_motion, MotionToken, OVERLAY_ENTER_MS,
};
use crate::responsive::effective_safe_insets;

use super::{color, focus_ring, icons};

/// Visual tone for an [`ActionSheetItem`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ActionSheetTone {
    #[default]
    Normal,
    Primary,
    Destructive,
}

/// A single actionable row inside [`action_sheet`].
pub struct ActionSheetItem {
    pub label: SharedString,
    pub icon: Option<&'static str>,
    pub tone: ActionSheetTone,
    pub on_select: Rc<dyn Fn()>,
}

impl ActionSheetItem {
    pub fn new(label: impl Into<SharedString>, on_select: impl Fn() + 'static) -> Self {
        Self {
            label: label.into(),
            icon: None,
            tone: ActionSheetTone::Normal,
            on_select: Rc::new(on_select),
        }
    }

    pub fn with_icon(mut self, icon: &'static str) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn with_tone(mut self, tone: ActionSheetTone) -> Self {
        self.tone = tone;
        self
    }
}

/// Renders a bottom-anchored modal action sheet with a scrim backdrop, drag handle,
/// optional title/subtitle, touch-sized action rows, and a safe-area-padded Cancel button.
pub fn action_sheet(
    title: impl Into<SharedString>,
    subtitle: Option<SharedString>,
    items: Vec<ActionSheetItem>,
    on_close: impl Fn() + Clone + 'static,
) -> impl IntoElement {
    let insets = effective_safe_insets();
    let (pad_l, pad_r) = insets.horizontal_safe_margin(16.0);
    let pad_b = insets.bottom + 14.0;
    let title_str: SharedString = title.into();

    let on_dialog_cancel = on_close.clone();
    let on_scrim = on_close.clone();
    let on_cancel = on_close.clone();
    let on_drag_dismiss = on_close.clone();

    let sheet_y = animated_value(0.0);
    let sheet_opacity = animated_value(1.0);
    let scrim_opacity = signal(1.0_f32);

    if !untracked(is_reduced_motion) {
        sheet_y.set(24.0);
        sheet_opacity.set(0.0);
        sheet_y.timing(0.0, OVERLAY_ENTER_MS, Easing::EaseOut);
        sheet_opacity.timing(1.0, OVERLAY_ENTER_MS, Easing::EaseOut);
    }

    effect(move || {
        if is_reduced_motion() {
            sheet_y.set(0.0);
            sheet_opacity.set(1.0);
            scrim_opacity.set(1.0);
        }
    });

    let mut rows = view().w_full().gap_1();
    for item in items {
        let on_sel = Rc::clone(&item.on_select);
        let close_after = on_close.clone();
        let tone = item.tone;
        let fg_fn = move || match tone {
            ActionSheetTone::Normal => theme().popover_foreground,
            ActionSheetTone::Primary => theme().primary,
            ActionSheetTone::Destructive => theme().destructive,
        };
        let mut row = base_button()
            .on_press(move || {
                close_after();
                on_sel();
            })
            .w_full()
            .min_h(px(48.0))
            .px_3p5()
            .py_2p5()
            .rounded_xl()
            .flex_row()
            .items_center()
            .gap_3()
            .hover(|s| s.bg(move || theme().accent))
            .active(|s| s.bg(move || theme().muted))
            .transition_colors()
            .duration(move || effective_duration_for(MotionToken::Hover))
            .focus_visible(focus_ring);

        if let Some(svg_markup) = item.icon {
            row = row.child(icons::svg_icon(svg_markup, 18.0, fg_fn));
        }

        row = row.child(
            text(item.label)
                .flex_1()
                .min_w(px(0.0))
                .truncate()
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .text_color(fg_fn),
        );

        rows = rows.child(row);
    }

    let dialog_label = (!title_str.is_empty()).then(|| title_str.clone());
    let mut header = view().w_full().px_2().pb_1().gap_0p5();
    if !title_str.is_empty() {
        header = header.child(
            text(title_str)
                .role(AccessibilityRole::Header)
                .text_sm()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(move || theme().foreground)
                .truncate(),
        );
    }
    if let Some(sub) = subtitle.filter(|s| !s.is_empty()) {
        header = header.child(
            text(sub)
                .text_xs()
                .text_color(move || theme().muted_foreground)
                .truncate(),
        );
    }

    let sheet_card = view()
        .w_full()
        .max_w(px(520.0))
        .rounded_t(px(22.0))
        .border_t_1()
        .border_l_1()
        .border_r_1()
        .border_color(move || theme().border)
        .bg(move || theme().popover)
        .shadow_lg()
        .pt_2p5()
        .pl(px(pad_l))
        .pr(px(pad_r))
        .pb(px(pad_b))
        .gap_2()
        .bind_translate_y(&sheet_y)
        .bind_opacity(&sheet_opacity)
        .pan_activation(PanActivation::default().direction(PanDirection::Down))
        .pan_values(None, Some(&sheet_y))
        .on_pan_start(move |_: &PanEvent| {
            scrim_opacity.set(0.85);
        })
        .on_pan_end(move |ev: &PanEvent| {
            scrim_opacity.set(1.0);
            if !ev.cancelled && (ev.translation.y.0 >= 72.0 || ev.velocity_y >= 420.0) {
                on_drag_dismiss();
            } else if is_reduced_motion() {
                sheet_y.set(0.0);
            } else {
                let mut spring = drag_release_spring();
                spring.velocity = Some(ev.velocity_y);
                sheet_y.spring(0.0, spring);
            }
        })
        // Visual grab handle
        .child(
            view().w_full().items_center().pb_1().child(
                view()
                    .w(px(36.0))
                    .h(px(4.0))
                    .rounded_full()
                    .bg(move || theme().muted_foreground.opacity(0.35)),
            ),
        )
        .child(header)
        .child(view().h(px(1.0)).w_full().bg(move || theme().border))
        .child(rows)
        .child(view().h(px(1.0)).w_full().bg(move || theme().border))
        .child(
            base_button()
                .on_press(on_cancel)
                .w_full()
                .min_h(px(48.0))
                .rounded_xl()
                .items_center()
                .justify_center()
                .bg(move || theme().muted)
                .hover(|s| s.bg(move || theme().accent))
                .active(|s| s.opacity(0.85))
                .transition_colors()
                .duration(move || effective_duration_for(MotionToken::Hover))
                .focus_visible(focus_ring)
                .child(
                    text(move || i18n::tr(bento_locale(), CopyKey::Cancel))
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || theme().foreground),
                ),
        );

    let mut modal = dialog()
        .on_cancel(on_dialog_cancel)
        .flex_1()
        .justify_end()
        .items_center();
    if let Some(label) = dialog_label {
        modal = modal.label(label);
    }
    modal
        .child(
            view()
                .absolute()
                .inset_0()
                .bg(move || color("scrim"))
                .opacity(move || scrim_opacity.get())
                .on_press(on_scrim),
        )
        .child(sheet_card)
}
