//! Reactive controller and overlay for transient floating notice toasts.

use std::time::Duration;

use nsh_base::theme;
use nsh_core::prelude::*;

use crate::ui::{notice_toast, ValueTone};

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
    seq: u64,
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

    /// Shows a notice with the given tone, incrementing the sequence counter.
    pub fn notify(&self, text: impl Into<String>, tone: NoticeTone) {
        let notice = Notice {
            text: text.into(),
            tone,
        };
        self.state.update(|s| {
            s.notice = Some(notice);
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

    /// Returns the monotonic sequence number of the latest notice.
    pub fn seq(&self) -> u64 {
        self.state.with(|s| s.seq)
    }

    /// Clears the active notice immediately.
    pub fn clear(&self) {
        self.state.update(|s| s.notice = None);
    }

    /// Clears the active notice only if `seq` still matches the latest notice.
    pub fn clear_if_seq(&self, seq: u64) {
        self.state.update(|s| {
            if s.seq == seq {
                s.notice = None;
            }
        });
    }

    /// Installs the reactive auto-dismiss effect (`3s` for ok/info/warn, `6s` for bad).
    pub fn install_auto_dismiss(&self) {
        let center = *self;
        effect(move || {
            if let Some(notice) = center.current() {
                let seq = center.seq();
                let task = set_timeout(notice.tone.ttl(), move || center.clear_if_seq(seq));
                cleanup(move || task.cancel());
            }
        });
    }

    /// Renders the bottom-centered floating [`notice_toast`] overlay when `visible()` is true
    /// and a notice is active.
    pub fn overlay(&self, visible: impl Fn() -> bool + Copy + 'static) -> impl IntoElement {
        let center = *self;
        when(
            move || visible() && center.current().is_some(),
            move || {
                view()
                    .absolute()
                    .bottom(px(16.0))
                    .left(px(16.0))
                    .right(px(16.0))
                    .items_center()
                    .z_index(10)
                    .pointer_events(PointerEvents::BoxNone)
                    .child(notice_toast(
                        move || center.current().map(|n| n.text).unwrap_or_default(),
                        move || {
                            center
                                .current()
                                .map(|n| n.tone.color())
                                .unwrap_or_else(|| theme().muted_foreground)
                        },
                        move || center.clear(),
                    ))
            },
        )
    }
}

impl Default for NoticeCenter {
    fn default() -> Self {
        Self::new()
    }
}
