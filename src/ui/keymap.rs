//! Reusable desktop shortcut keycap recorder & settings card (`ISSUE-004`).

use std::rc::Rc;

use nsh_base::theme;
use nsh_core::prelude::*;

use crate::hotkey::current_os;
use crate::i18n::{self, BentoLocale, CopyKey, bento_locale};
use crate::keymap::{DesktopKeymap, KeymapRebindError, shortcut_from_key_event};
use crate::motion::{MotionToken, effective_duration_for};

use super::button::{ButtonKind, IconKind, action_sm, icon_action_with_tip};
use super::hotkey::{hotkey_badge, hotkey_keycaps};
use super::icons;
use super::surface::{card, divider};
use super::{RadiusTier, ValueTone, focus_ring, radius_tier};

#[derive(Debug, Clone, PartialEq, Eq)]
enum RecorderFeedback {
    None,
    Invalid(String),
    Conflict {
        action_id: String,
        existing_title_zh: String,
        existing_title_en: String,
        normalized_shortcut: String,
    },
}

/// Interactive key-capture recorder button for a single action in [`DesktopKeymap`].
///
/// Clicking enters recording mode (`keymap.set_recording(true)`), captures the next
/// key combination via `on_key_down`, supports `Escape` to cancel, `Backspace`/`Delete`
/// to unbind, and exposes an inline conflict-replace or clear action (`ISSUE-004`).
pub fn shortcut_recorder_button(
    keymap: DesktopKeymap,
    action_id: impl Into<String>,
    on_persisted_change: impl Fn() + Clone + 'static,
) -> impl IntoElement {
    let action_id = Rc::<str>::from(action_id.into());
    let feedback = signal(RecorderFeedback::None);
    let pill_ref = element_ref();
    let pill_ref_key = pill_ref;

    let aid_active = Rc::clone(&action_id);
    let aid_label = Rc::clone(&action_id);
    let aid_press = Rc::clone(&action_id);
    let aid_blur = Rc::clone(&action_id);
    let aid_border = Rc::clone(&action_id);
    let aid_bg = Rc::clone(&action_id);
    let aid_dyn = Rc::clone(&action_id);
    let aid_cap = Rc::clone(&action_id);
    let aid_key = Rc::clone(&action_id);
    let aid_clear = Rc::clone(&action_id);
    let aid_clear_vis = Rc::clone(&action_id);
    let aid_reset = Rc::clone(&action_id);
    let aid_reset_vis = Rc::clone(&action_id);
    let aid_replace = Rc::clone(&action_id);

    let on_change_key = on_persisted_change.clone();
    let on_change_clear = on_persisted_change.clone();
    let on_change_reset = on_persisted_change.clone();
    let on_change_replace = on_persisted_change;

    let aid_cleanup = Rc::clone(&action_id);
    cleanup(move || {
        keymap.stop_recording_action(&aid_cleanup);
    });

    // Align with `nsh_base::ShortcutInput`: suspend app/global shortcuts while recording.
    let aid_suspend = Rc::clone(&action_id);
    effect(move || {
        if keymap.is_recording_action(&aid_suspend) {
            nsh_core::element::suspend_shortcuts();
        }
    });

    let toggle_record = move || {
        if keymap.is_recording_action_untracked(&aid_press) {
            keymap.stop_recording_action(&aid_press);
        } else {
            keymap.start_recording_action(&*aid_press);
            feedback.set(RecorderFeedback::None);
            pill_ref.focus();
        }
    };

    let capture_pill = view()
        .element_ref(&pill_ref)
        .focusable(true)
        .role(AccessibilityRole::Button)
        .cursor(Cursor::Pointer)
        .on_press(move |_: &()| toggle_record())
        .on_blur(move || {
            keymap.stop_recording_action(&aid_blur);
        })
        .label(move || {
            let loc = bento_locale();
            let cur = keymap
                .display_label(&aid_label)
                .unwrap_or_else(|| i18n::tr(loc, CopyKey::KeymapUnbound).to_owned());
            SharedString::from(cur)
        })
        .min_h(px(28.0))
        .px_2p5()
        .flex_row()
        .items_center()
        .justify_center()
        .gap_1p5()
        .rounded(move || radius_tier(RadiusTier::Md))
        .border_1()
        .border_color(move || {
            if keymap.is_recording_action(&aid_border) {
                theme().ring
            } else {
                theme().border
            }
        })
        .bg(move || {
            if keymap.is_recording_action(&aid_bg) {
                theme().accent
            } else {
                theme().background
            }
        })
        .hover(|s| s.bg(move || theme().muted))
        .transition_colors()
        .duration(move || effective_duration_for(MotionToken::Hover))
        .focus_visible(focus_ring)
        .child(dynamic(move || {
            let loc = bento_locale();
            if keymap.is_recording_action(&aid_dyn) {
                return text(i18n::tr(loc, CopyKey::KeymapPressKeys))
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(move || theme().primary)
                    .into_element();
            }
            match keymap.display_label(&aid_active) {
                Some(label) => hotkey_keycaps(label).into_element(),
                None => hotkey_badge(i18n::tr(loc, CopyKey::KeymapUnbound)).into_element(),
            }
        }));

    let capture_host = view()
        .capture_keys(move || {
            if keymap.is_recording_action(&aid_cap) {
                nsh_core::KeyCapture::All
            } else {
                nsh_core::KeyCapture::None
            }
        })
        .on_key_down(move |ev: &KeyEvent| {
            if !keymap.is_recording_action_untracked(&aid_key) {
                if (ev.key == "Enter" || ev.key == " ")
                    && !ev.modifiers.ctrl
                    && !ev.modifiers.alt
                    && !ev.modifiers.cmd
                    && !ev.modifiers.shift
                {
                    keymap.start_recording_action(&*aid_key);
                    feedback.set(RecorderFeedback::None);
                    pill_ref_key.focus();
                }
                return;
            }
            if ev.key == "Escape" {
                keymap.stop_recording_action(&aid_key);
                feedback.set(RecorderFeedback::None);
                return;
            }
            if (ev.key == "Backspace" || ev.key == "Delete")
                && !ev.modifiers.ctrl
                && !ev.modifiers.alt
                && !ev.modifiers.cmd
                && !ev.modifiers.shift
            {
                let _ = keymap.unbind(&aid_key);
                keymap.stop_recording_action(&aid_key);
                feedback.set(RecorderFeedback::None);
                on_change_key();
                return;
            }
            let os = current_os();
            let Some(raw) = shortcut_from_key_event(ev, os) else {
                return;
            };
            match keymap.rebind(&aid_key, &raw) {
                Ok(()) => {
                    keymap.stop_recording_action(&aid_key);
                    feedback.set(RecorderFeedback::None);
                    on_change_key();
                }
                Err(KeymapRebindError::Conflict {
                    action_id,
                    existing_title_zh,
                    existing_title_en,
                    normalized_shortcut,
                    ..
                }) => {
                    keymap.stop_recording_action(&aid_key);
                    feedback.set(RecorderFeedback::Conflict {
                        action_id,
                        existing_title_zh,
                        existing_title_en,
                        normalized_shortcut,
                    });
                }
                Err(KeymapRebindError::Validation(err)) => {
                    feedback.set(RecorderFeedback::Invalid(err.to_string()));
                }
                Err(KeymapRebindError::UnknownAction(id)) => {
                    feedback.set(RecorderFeedback::Invalid(id));
                }
            }
        })
        .child(capture_pill);

    let has_binding = move || keymap.read(|reg| reg.effective_shortcut(&aid_clear_vis).is_some());
    let is_modified = move || {
        keymap.read(|reg| {
            let cur = reg.effective_shortcut(&aid_reset_vis);
            let def = reg
                .action(&aid_reset_vis)
                .and_then(|a| a.default_shortcut.as_deref());
            cur != def
        })
    };

    view()
        .gap_1p5()
        .items_end()
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_1()
                .child(capture_host)
                .child(when(has_binding, move || {
                    let aid = Rc::clone(&aid_clear);
                    let cb = on_change_clear.clone();
                    icon_action_with_tip(
                        IconKind::Subtle,
                        icons::CLOSE,
                        move || SharedString::from(i18n::tr(bento_locale(), CopyKey::KeymapUnbind)),
                        move || SharedString::from(i18n::tr(bento_locale(), CopyKey::KeymapUnbind)),
                        || false,
                        move || {
                            let _ = keymap.unbind(&aid);
                            keymap.stop_recording_action(&aid);
                            feedback.set(RecorderFeedback::None);
                            cb();
                        },
                    )
                }))
                .child(when(is_modified, move || {
                    let aid = Rc::clone(&aid_reset);
                    let cb = on_change_reset.clone();
                    icon_action_with_tip(
                        IconKind::Subtle,
                        icons::ROTATE_CW,
                        move || {
                            SharedString::from(i18n::tr(bento_locale(), CopyKey::KeymapResetOne))
                        },
                        move || {
                            SharedString::from(i18n::tr(bento_locale(), CopyKey::KeymapResetOne))
                        },
                        || false,
                        move || {
                            let _ = keymap.reset_action(&aid);
                            keymap.stop_recording_action(&aid);
                            feedback.set(RecorderFeedback::None);
                            cb();
                        },
                    )
                })),
        )
        .child(dynamic(move || {
            let loc = bento_locale();
            match feedback.get() {
                RecorderFeedback::None => view().into_element(),
                RecorderFeedback::Invalid(err) => text(err)
                    .text_xs()
                    .text_color(move || ValueTone::Bad.color())
                    .into_element(),
                RecorderFeedback::Conflict {
                    existing_title_zh,
                    existing_title_en,
                    normalized_shortcut,
                    ..
                } => {
                    let title = match loc {
                        BentoLocale::ZhCn => existing_title_zh,
                        BentoLocale::EnUs => existing_title_en,
                    };
                    let aid = Rc::clone(&aid_replace);
                    let cb = on_change_replace.clone();
                    let norm = normalized_shortcut.clone();
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(
                            text(i18n::keymap_conflict(loc, &title))
                                .text_xs()
                                .text_color(move || ValueTone::Warn.color()),
                        )
                        .child(action_sm(
                            ButtonKind::Secondary,
                            move || {
                                SharedString::from(i18n::tr(bento_locale(), CopyKey::KeymapReplace))
                            },
                            move || {
                                let _ = keymap.rebind_replacing_conflicts(&aid, &norm);
                                feedback.set(RecorderFeedback::None);
                                cb();
                            },
                        ))
                        .into_element()
                }
            }
        }))
}

/// Complete settings card listing all registered [`DesktopKeymap`] actions with
/// live key-recording buttons, unbind, single reset, and "Reset All" (`ISSUE-004`).
pub fn keymap_settings_card(
    keymap: DesktopKeymap,
    on_persisted_change: impl Fn() + Clone + 'static,
) -> impl IntoElement {
    let actions_memo = computed(move || {
        keymap.read(|reg| {
            reg.actions()
                .iter()
                .map(|a| (a.id.clone(), a.title_zh.clone(), a.title_en.clone()))
                .collect::<Vec<_>>()
        })
    });
    let on_reset_all = on_persisted_change.clone();

    let rows = view().w_full().gap_2().child(each(
        move || actions_memo.get(),
        |(id, _, _)| id.clone(),
        move |entry, idx| {
            let aid = entry.with_untracked(|(id, _, _)| id.clone());
            let on_change_row = on_persisted_change.clone();
            view()
                .w_full()
                .gap_2()
                .child(when(move || idx.get() > 0, divider))
                .child(
                    view()
                        .w_full()
                        .py_1()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            text(move || {
                                let loc = bento_locale();
                                entry.with(|(_, zh, en)| match loc {
                                    BentoLocale::ZhCn => zh.clone(),
                                    BentoLocale::EnUs => en.clone(),
                                })
                            })
                            .text_sm()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(move || theme().foreground),
                        )
                        .child(shortcut_recorder_button(keymap, aid, on_change_row)),
                )
        },
    ));

    card()
        .w_full()
        .gap_3()
        .child(
            view()
                .w_full()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    text(move || {
                        SharedString::from(i18n::tr(bento_locale(), CopyKey::KeymapTitle))
                    })
                    .role(AccessibilityRole::Header)
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(move || theme().foreground),
                )
                .child(action_sm(
                    ButtonKind::Ghost,
                    move || SharedString::from(i18n::tr(bento_locale(), CopyKey::KeymapResetAll)),
                    move || {
                        keymap.reset_all();
                        keymap.set_recording(false);
                        on_reset_all();
                    },
                )),
        )
        .child(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unmounting_shortcut_recorder_clears_recording_state() {
        use nsh_core::element::Root;
        use nsh_core::{ApproxTextEngine, Core, EventKind, EventPayload, MountItem, PressEvent};

        let mut core = Core::new(ApproxTextEngine, size(px(640.0), px(400.0)));
        #[component]
        fn RecorderHost() -> impl IntoElement {
            let km = DesktopKeymap::with_desktop_defaults();
            let show = signal(true);
            view()
                .child(view().test_id("start-rec").on_press(move || {
                    km.start_recording_action(crate::keymap::actions::APP_SETTINGS)
                }))
                .child(view().test_id("hide-rec").on_press(move || show.set(false)))
                .child(text(move || format!("recording:{}", km.is_recording())))
                .child(when(
                    move || show.get(),
                    move || {
                        shortcut_recorder_button(km, crate::keymap::actions::APP_SETTINGS, || {})
                    },
                ))
        }

        core.mount_root(&Root::of::<RecorderHost>());
        let init = core.commit().unwrap();
        let find_id = |test_id: &str| {
            init.items
                .iter()
                .find_map(|i| match i {
                    MountItem::ViewProps { id, props }
                        if props.test_id.as_deref() == Some(test_id) =>
                    {
                        Some(*id)
                    }
                    _ => None,
                })
                .unwrap()
        };
        let has_text = |b: &nsh_core::MountBatch, expected: &str| {
            b.items
                .iter()
                .any(|i| matches!(i, MountItem::Text { text, .. } if text.text == expected))
        };
        assert!(has_text(&init, "recording:false"));

        let start_id = find_id("start-rec");
        let hide_id = find_id("hide-rec");
        core.component_event(
            start_id,
            EventKind::Press,
            &EventPayload::Press(PressEvent::default()),
        );
        core.run_component_tasks();
        let started = core.commit().unwrap();
        assert!(has_text(&started, "recording:true"));

        core.component_event(
            hide_id,
            EventKind::Press,
            &EventPayload::Press(PressEvent::default()),
        );
        core.run_component_tasks();
        let unmounted = core.commit().unwrap();
        assert!(
            has_text(&unmounted, "recording:false"),
            "unmounting shortcut_recorder_button mid-record must clear recording state"
        );
    }
}
