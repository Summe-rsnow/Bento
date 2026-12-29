//! Reactive controller and overlay for transient floating notice toasts.

use std::time::Duration;

use nsh_base::theme;
use nsh_core::prelude::*;

use crate::ui::{ValueTone, notice_toast};

/// Screen edge where a floating notice toast is anchored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NoticePosition {
    /// Anchored near the top edge of the window (default; avoids mobile bottom dock & gesture bar).
    #[default]
    Top,
    /// Anchored near the bottom edge of the window.
    Bottom,
}

/// Severity tone of a transient toast notice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeTone {
    Info,
    Ok,
    Warn,
    Bad,
}

impl NoticeTone {
    /// Maps this tone to its semantic indicator color.
    pub fn color(self) -> AdaptiveColor {
        match self {
            Self::Info => theme().muted_foreground,
            Self::Ok => ValueTone::Ok.color(),
            Self::Warn => ValueTone::Warn.color(),
            Self::Bad => ValueTone::Bad.color(),
        }
    }

    /// Default auto-dismiss lifetime (`6s` for errors, `3s` otherwise).
    pub fn ttl(self) -> Duration {
        match self {
            Self::Bad => Duration::from_secs(6),
            _ => Duration::from_secs(3),
        }
    }
}

/// A single transient feedback notice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub text: String,
    pub tone: NoticeTone,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct NoticeState {
    notice: Option<Notice>,
    repeat_count: u32,
    seq: u64,
    paused: bool,
    position: NoticePosition,
}

/// Reactive controller for global or component-scoped floating notice toasts.
#[derive(Clone, Copy)]
pub struct NoticeCenter {
    state: Signal<NoticeState>,
}

impl NoticeCenter {
    /// Creates a new locally owned notice center for the current component scope.
    pub fn new() -> Self {
        Self {
            state: signal(NoticeState::default()),
        }
    }

    /// Returns the surface-global notice center (safe to call from stores, listeners, and tasks).
    pub fn global() -> Self {
        Self {
            state: global::<NoticeState>(),
        }
    }

    /// Configures the default anchor edge for [`Self::overlay`] in builder style.
    pub fn with_position(self, position: NoticePosition) -> Self {
        self.set_position(position);
        self
    }

    /// Updates the default anchor edge for [`Self::overlay`].
    pub fn set_position(&self, position: NoticePosition) {
        self.state.update(|s| s.position = position);
    }

    /// Returns the current default anchor edge (defaults to [`NoticePosition::Top`]).
    pub fn position(&self) -> NoticePosition {
        self.state.with(|s| s.position)
    }

    /// Shows a notice with the given tone, coalescing identical consecutive messages
    /// and incrementing the monotonic sequence counter (`I09`).
    pub fn notify(&self, text: impl Into<String>, tone: NoticeTone) {
        let notice = Notice {
            text: text.into(),
            tone,
        };
        self.state.update(|s| {
            let is_repeat = s.notice.as_ref().is_some_and(|prev| prev == &notice);
            if is_repeat {
                s.repeat_count = s.repeat_count.saturating_add(1);
            } else {
                s.notice = Some(notice);
                s.repeat_count = 1;
            }
            s.seq = s.seq.wrapping_add(1);
        });
    }

    /// Shows an informational notice.
    pub fn notify_info(&self, text: impl Into<String>) {
        self.notify(text, NoticeTone::Info);
    }

    /// Shows a success notice.
    pub fn notify_ok(&self, text: impl Into<String>) {
        self.notify(text, NoticeTone::Ok);
    }

    /// Shows a warning notice.
    pub fn notify_warn(&self, text: impl Into<String>) {
        self.notify(text, NoticeTone::Warn);
    }

    /// Shows an error notice (auto-dismisses after 6s).
    pub fn notify_bad(&self, text: impl Into<String>) {
        self.notify(text, NoticeTone::Bad);
    }

    /// Returns the currently active notice (tracked where read).
    pub fn current(&self) -> Option<Notice> {
        self.state.with(|s| s.notice.clone())
    }

    /// Number of consecutive coalesced repetitions of the active notice (`1` on first show).
    pub fn repeat_count(&self) -> u32 {
        self.state.with(|s| s.repeat_count)
    }

    /// Display text with coalesced count suffix (`"(×N)"`) when repeated.
    pub fn display_text(&self) -> String {
        self.state.with(|s| match &s.notice {
            Some(n) if s.repeat_count > 1 => format!("{} (×{})", n.text, s.repeat_count),
            Some(n) => n.text.clone(),
            None => String::new(),
        })
    }

    /// Pauses or resumes auto-dismiss timers (e.g. while pointer hovers the toast).
    pub fn set_paused(&self, paused: bool) {
        self.state.update(|s| {
            s.paused = paused;
        });
    }

    /// Whether auto-dismiss is currently paused.
    pub fn is_paused(&self) -> bool {
        self.state.with(|s| s.paused)
    }

    /// Returns the monotonic sequence number of the latest notice.
    pub fn seq(&self) -> u64 {
        self.state.with(|s| s.seq)
    }

    /// Clears the active notice immediately.
    pub fn clear(&self) {
        self.state.update(|s| {
            s.notice = None;
            s.repeat_count = 0;
            s.paused = false;
        });
    }

    /// Clears the active notice only if `seq` still matches the latest notice.
    pub fn clear_if_seq(&self, seq: u64) {
        self.state.update(|s| {
            if s.seq == seq {
                s.notice = None;
                s.repeat_count = 0;
                s.paused = false;
            }
        });
    }

    /// Installs the reactive auto-dismiss effect (`3s` for ok/info/warn, `6s` for bad),
    /// automatically pausing while hovered (`I09`).
    pub fn install_auto_dismiss(&self) {
        let center = *self;
        effect(move || {
            if let Some(notice) = center.current() {
                if center.is_paused() {
                    return;
                }
                let seq = center.seq();
                let task = set_timeout(notice.tone.ttl(), move || center.clear_if_seq(seq));
                cleanup(move || task.cancel());
            }
        });
    }

    /// Renders the floating [`notice_toast`] overlay when `visible()` is true and a notice
    /// is active, anchored at [`Self::position`] (default [`NoticePosition::Top`]), pausing
    /// auto-dismiss on pointer hover.
    pub fn overlay(&self, visible: impl Fn() -> bool + Copy + 'static) -> impl IntoElement {
        let center = *self;
        self.overlay_with_position(move || center.position(), visible)
    }

    /// Renders the floating [`notice_toast`] overlay pinned to an explicit [`NoticePosition`]
    /// without mutating this controller's default position.
    pub fn overlay_at(
        &self,
        position: NoticePosition,
        visible: impl Fn() -> bool + Copy + 'static,
    ) -> impl IntoElement {
        self.overlay_with_position(move || position, visible)
    }

    fn overlay_with_position(
        &self,
        position: impl Fn() -> NoticePosition + Copy + 'static,
        visible: impl Fn() -> bool + Copy + 'static,
    ) -> impl IntoElement {
        let center = *self;
        when(
            move || visible() && center.current().is_some(),
            move || {
                view()
                    .absolute()
                    .inset_0()
                    .p(px(16.0))
                    .items_center()
                    .justify_start()
                    .style_when(
                        move || position() == NoticePosition::Bottom,
                        |s| s.justify_end(),
                    )
                    .z_index(10)
                    .pointer_events(PointerEvents::BoxNone)
                    .child(
                        view().max_w(relative(1.0)).min_w(px(0.0)).child(
                            view()
                                .max_w(px(560.0))
                                .min_w(px(0.0))
                                .on_mouse_enter(move |_: &MouseEvent| center.set_paused(true))
                                .on_mouse_leave(move |_: &MouseEvent| center.set_paused(false))
                                .child(notice_toast(
                                    move || center.display_text(),
                                    move || {
                                        center
                                            .current()
                                            .map(|n| n.tone.color())
                                            .unwrap_or_else(|| theme().muted_foreground)
                                    },
                                    move || center.clear(),
                                )),
                        ),
                    )
            },
        )
    }
}

impl Default for NoticeCenter {
    fn default() -> Self {
        Self::new()
    }
}
