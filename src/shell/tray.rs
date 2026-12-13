//! Close-button interception, system tray menus, and close-confirmation modal.

use nsh_base::theme;
use nsh_core::element::desktop::{quit, MenuItem, WindowRef};
use nsh_core::prelude::*;
use serde::{Deserialize, Serialize};

use crate::autostart::{autostart_enabled, set_global_autostart_enabled as set_autostart_enabled};
use crate::i18n::{self, bento_locale, BentoLocale, CopyKey};
use crate::ui::{action, checkbox_labeled, modal_dialog, radio_option_labeled, ButtonKind};

use super::window::{bind_reopen_handler, flush_registered_window_placement};

/// Action taken when the user clicks the main window's close button.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CloseBehavior {
    /// Prompt the user each time (default).
    #[default]
    Ask,
    /// Hide the main window to the system tray.
    Tray,
    /// Quit the application cleanly.
    Exit,
}

impl CloseBehavior {
    /// Parses a persisted string key (`"tray"`, `"exit"`/`"quit"`, or `"ask"`) into [`CloseBehavior`].
    pub fn from_key(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "tray" => Self::Tray,
            "exit" | "quit" => Self::Exit,
            _ => Self::Ask,
        }
    }

    /// Stable lowercase key used when persisting [`CloseBehavior`] in preferences.
    pub fn as_key(self) -> &'static str {
        match self {
            Self::Ask => "ask",
            Self::Tray => "tray",
            Self::Exit => "exit",
        }
    }

    /// Human-readable label in the active [`BentoLocale`] for tray menus and settings.
    pub fn label(self) -> &'static str {
        self.localized_label(crate::i18n::bento_locale_untracked())
    }

    /// Human-readable label in `locale`.
    pub fn localized_label(self, locale: BentoLocale) -> &'static str {
        i18n::close_behavior_label(locale, self)
    }
}

/// Installs the standard close-button handler on `window` and ensures `on_reopen`
/// restores and focuses `window` when relaunched via `singleInstance`.
pub fn bind_close_handler(
    window: WindowRef,
    get_behavior: impl Fn() -> CloseBehavior + 'static,
    on_ask: impl Fn() + 'static,
) {
    bind_reopen_handler(window.clone());
    let win = window.clone();
    window.on_close_press(move |_reason| match get_behavior() {
        CloseBehavior::Ask => {
            win.focus();
            on_ask();
        }
        CloseBehavior::Tray => {
            flush_registered_window_placement(&win);
            win.hide();
        }
        CloseBehavior::Exit => {
            flush_registered_window_placement(&win);
            quit();
        }
    });
}

/// Builds the standard system tray submenu for switching [`CloseBehavior`].
pub fn close_behavior_submenu(
    current: CloseBehavior,
    on_change: impl Fn(CloseBehavior) + Copy + 'static,
) -> MenuItem {
    let locale = bento_locale();
    MenuItem::submenu(
        i18n::tr(locale, CopyKey::CloseBehaviorSubmenu),
        [
            MenuItem::new(CloseBehavior::Ask.localized_label(locale))
                .checked(current == CloseBehavior::Ask)
                .on_select(move || on_change(CloseBehavior::Ask)),
            MenuItem::new(CloseBehavior::Tray.localized_label(locale))
                .checked(current == CloseBehavior::Tray)
                .on_select(move || on_change(CloseBehavior::Tray)),
            MenuItem::new(CloseBehavior::Exit.localized_label(locale))
                .checked(current == CloseBehavior::Exit)
                .on_select(move || on_change(CloseBehavior::Exit)),
        ],
    )
}

/// Builds a checkable system tray menu item for toggling launch-at-login (`开机自启`).
pub fn autostart_menu_item(enabled: bool, on_toggle: impl Fn(bool) + 'static) -> MenuItem {
    MenuItem::new(i18n::tr(bento_locale(), CopyKey::AutostartLabel))
        .checked(enabled)
        .on_select(move || on_toggle(!enabled))
}

/// Builds a checkable system tray menu item wired to the global [`crate::autostart::init_autostart`] controller.
pub fn autostart_tray_item() -> MenuItem {
    autostart_menu_item(autostart_enabled(), set_autostart_enabled)
}

/// Modal dialog asking whether clicking close should minimize to tray or quit,
/// with an optional "不再提示" checkbox that persists the chosen [`CloseBehavior`].
pub fn confirm_close_dialog(
    open_sig: Signal<bool>,
    window: WindowRef,
    app_name: &'static str,
    on_choose_behavior: impl Fn(CloseBehavior) + 'static,
) -> impl IntoElement {
    let chosen_tray = signal(true);
    let remember = signal(false);
    let cancel = move || open_sig.set(false);
    let confirm = move || {
        let to_tray = chosen_tray.get_untracked();
        let save_choice = remember.get_untracked();
        open_sig.set(false);
        if save_choice {
            on_choose_behavior(if to_tray {
                CloseBehavior::Tray
            } else {
                CloseBehavior::Exit
            });
        }
        flush_registered_window_placement(&window);
        if to_tray {
            window.hide();
        } else {
            quit();
        }
    };

    modal_dialog(
        400.0,
        cancel,
        view()
            .gap_4()
            .child(
                view()
                    .gap_1()
                    .child(
                        text(move || i18n::close_dialog_title(bento_locale(), app_name))
                            .role(AccessibilityRole::Header)
                            .text_base()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(move || theme().foreground),
                    )
                    .child(
                        text(move || i18n::tr(bento_locale(), CopyKey::CloseDialogPrompt))
                            .text_xs()
                            .text_color(move || theme().muted_foreground),
                    ),
            )
            .child(
                view()
                    .gap_2()
                    .child(radio_option_labeled(
                        move || chosen_tray.get(),
                        move || i18n::tr(bento_locale(), CopyKey::CloseDialogTrayTitle),
                        move || i18n::tr(bento_locale(), CopyKey::CloseDialogTrayDesc),
                        move || i18n::tr(bento_locale(), CopyKey::CloseDialogTrayTitle),
                        move || chosen_tray.set(true),
                    ))
                    .child(radio_option_labeled(
                        move || !chosen_tray.get(),
                        move || i18n::tr(bento_locale(), CopyKey::CloseDialogExitTitle),
                        move || i18n::close_dialog_exit_desc(bento_locale(), app_name),
                        move || i18n::tr(bento_locale(), CopyKey::CloseDialogExitTitle),
                        move || chosen_tray.set(false),
                    )),
            )
            .child(checkbox_labeled(
                move || remember.get(),
                || false,
                move || i18n::tr(bento_locale(), CopyKey::CloseDialogRememberShort),
                move || i18n::tr(bento_locale(), CopyKey::CloseDialogRememberFull),
                move |next| remember.set(next),
            ))
            .child(
                view()
                    .flex_row()
                    .justify_end()
                    .gap_2()
                    .child(action(
                        ButtonKind::Secondary,
                        move || i18n::tr(bento_locale(), CopyKey::Cancel),
                        cancel,
                    ))
                    .child(action(
                        ButtonKind::Primary,
                        move || i18n::tr(bento_locale(), CopyKey::Confirm),
                        confirm,
                    )),
            ),
    )
}
