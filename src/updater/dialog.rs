//! Shared About & Update Check panel and modal dialog UI.

use nsh_base::theme;
use nsh_core::prelude::*;

use crate::i18n::{self, CopyKey, bento_locale};
use crate::ui::{
    ButtonKind, ValueTone, action, action_busy, external_link, external_link_button, meta_row,
    modal_dialog, radius,
};

use super::{AppMeta, UpdateStatus};

/// Shared About & Update Check modal dialog driven by [`AppMeta`] and [`UpdateStatus`].
///
/// Reacts live to [`crate::bento_locale()`]; for a localized or reactive `tagline`, use
/// [`about_dialog_with_tagline`].
pub fn about_dialog(
    meta: AppMeta,
    status: impl Fn() -> UpdateStatus + Copy + 'static,
    on_check_updates: impl Fn() + 'static,
    on_close: impl Fn() + 'static,
) -> impl IntoElement {
    about_dialog_with_tagline(meta, meta.tagline, status, on_check_updates, on_close)
}

/// Shared About & Update Check panel (without modal dialog chrome) suitable for
/// embedding directly inside a mobile Settings "About" tab or wrapping inside [`about_dialog_with_tagline`] (`ISSUE-012`).
pub fn about_panel_with_tagline(
    meta: AppMeta,
    tagline: impl IntoReactive<SharedString>,
    status: impl Fn() -> UpdateStatus + Copy + 'static,
    on_check_updates: impl Fn() + 'static,
) -> impl IntoElement {
    let repo_url = SharedString::from(meta.github_repo_url());
    let releases_url = SharedString::from(meta.github_releases_url());
    let releases_url_for_btn = releases_url.clone();

    let status_memo = computed(status);
    let checking = move || matches!(status_memo.get(), UpdateStatus::Checking);

    let status_text = move || {
        let loc = bento_locale();
        match status_memo.get() {
            UpdateStatus::Idle => i18n::tr(loc, CopyKey::AboutIdle).to_owned(),
            UpdateStatus::Checking => i18n::tr(loc, CopyKey::AboutChecking).to_owned(),
            UpdateStatus::UpToDate { latest } => i18n::about_up_to_date(loc, &latest),
            UpdateStatus::Available(info) => {
                i18n::about_available(loc, &info.version, info.published_date.as_deref())
            }
            UpdateStatus::NoRelease => i18n::tr(loc, CopyKey::AboutNoRelease).to_owned(),
            UpdateStatus::Error(err) => i18n::about_check_error(loc, &err),
        }
    };

    let status_color = move || match status_memo.get() {
        UpdateStatus::UpToDate { .. } | UpdateStatus::Available(_) => ValueTone::Ok.color(),
        UpdateStatus::Error(_) => ValueTone::Bad.color(),
        UpdateStatus::Idle | UpdateStatus::Checking | UpdateStatus::NoRelease => {
            theme().muted_foreground
        }
    };

    let release_notes = computed(move || match status_memo.get() {
        UpdateStatus::Available(info) => info.notes,
        _ => None,
    });

    let has_update = move || matches!(status_memo.get(), UpdateStatus::Available(_));

    let mut root = view()
        .gap_4()
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_3()
                .child((meta.brand_mark)(40.0))
                .child(
                    view()
                        .flex_1()
                        .min_w(px(0.0))
                        .gap_1()
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .child(
                                    text(meta.name)
                                        .text_base()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(move || theme().foreground),
                                )
                                .child(
                                    view()
                                        .px_2()
                                        .py(px(2.0))
                                        .rounded(px(6.0))
                                        .bg(move || theme().muted)
                                        .child(
                                            text(format!("v{}", meta.version))
                                                .text_xs()
                                                .tabular_nums()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(move || theme().muted_foreground),
                                        ),
                                ),
                        )
                        .child(
                            text(tagline)
                                .text_xs()
                                .text_color(move || theme().muted_foreground),
                        ),
                ),
        )
        .child(
            view()
                .p_3()
                .gap_2()
                .rounded(radius)
                .border_1()
                .border_color(move || theme().border)
                .bg(move || theme().muted)
                .child(meta_row(
                    move || i18n::tr(bento_locale(), CopyKey::AboutCurrentVersion),
                    text(format!("v{}", meta.version))
                        .text_xs()
                        .tabular_nums()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(move || theme().foreground),
                ))
                .child(meta_row(
                    move || i18n::tr(bento_locale(), CopyKey::AboutLicense),
                    text(meta.license)
                        .text_xs()
                        .text_color(move || theme().foreground),
                ))
                .child(meta_row(
                    move || i18n::tr(bento_locale(), CopyKey::AboutRepo),
                    external_link(meta.github_repo, Some(repo_url)),
                )),
        );

    if cfg!(feature = "updater") {
        root = root.child(
            view()
                .p_3()
                .gap_2()
                .rounded(radius)
                .border_1()
                .border_color(move || theme().border)
                .bg(move || theme().background)
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(
                            text(move || i18n::tr(bento_locale(), CopyKey::AboutUpdates))
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(move || theme().foreground),
                        )
                        .child(action_busy(
                            ButtonKind::Secondary,
                            move || {
                                let loc = bento_locale();
                                if checking() {
                                    i18n::tr(loc, CopyKey::AboutCheckingBtn)
                                } else {
                                    i18n::tr(loc, CopyKey::AboutCheckBtn)
                                }
                            },
                            checking,
                            on_check_updates,
                        )),
                )
                .child(text(status_text).text_xs().text_color(status_color))
                .child(when(
                    move || release_notes.with(Option::is_some),
                    move || {
                        text(move || release_notes.get().unwrap_or_default())
                            .text_xs()
                            .number_of_lines(3)
                            .text_color(move || theme().muted_foreground)
                    },
                ))
                .child(
                    view()
                        .pt_1()
                        .flex_row()
                        .items_center()
                        .child(when(has_update, move || {
                            let fallback_url = releases_url_for_btn.clone();
                            external_link_button(
                                ButtonKind::Primary,
                                move || i18n::tr(bento_locale(), CopyKey::AboutDownloadBtn),
                                move || match status_memo.get() {
                                    UpdateStatus::Available(info) => {
                                        Some(SharedString::from(info.html_url))
                                    }
                                    _ => Some(fallback_url.clone()),
                                },
                            )
                        }))
                        .child(when(
                            move || !has_update(),
                            move || {
                                external_link(
                                    move || i18n::tr(bento_locale(), CopyKey::AboutReleasesLink),
                                    Some(releases_url.clone()),
                                )
                            },
                        )),
                ),
        );
    } else {
        let _ = on_check_updates;
        root = root.child(
            view()
                .p_3()
                .rounded(radius)
                .border_1()
                .border_color(move || theme().border)
                .bg(move || theme().background)
                .child(external_link(
                    move || i18n::tr(bento_locale(), CopyKey::AboutReleasesLink),
                    Some(releases_url),
                )),
        );
    }

    root
}

/// Variant of [`about_dialog`] accepting a reactive `tagline` (e.g. bilingual copy
/// switching live alongside [`crate::bento_locale()`]).
pub fn about_dialog_with_tagline(
    meta: AppMeta,
    tagline: impl IntoReactive<SharedString>,
    status: impl Fn() -> UpdateStatus + Copy + 'static,
    on_check_updates: impl Fn() + 'static,
    on_close: impl Fn() + 'static,
) -> impl IntoElement {
    let on_close_rc = std::rc::Rc::new(on_close);
    let close_cancel = {
        let cb = std::rc::Rc::clone(&on_close_rc);
        move || cb()
    };
    let close_btn = {
        let cb = std::rc::Rc::clone(&on_close_rc);
        move || cb()
    };

    modal_dialog(
        440.0,
        close_cancel,
        view()
            .gap_4()
            .child(about_panel_with_tagline(
                meta,
                tagline,
                status,
                on_check_updates,
            ))
            .child(view().flex_row().justify_end().child(action(
                ButtonKind::Ghost,
                move || i18n::tr(bento_locale(), CopyKey::AboutCloseBtn),
                close_btn,
            ))),
    )
}
