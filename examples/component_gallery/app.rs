//! Standalone 3-Flow Bento 2.0 Component Gallery (prototype & verification target).
//!
//! Never wired into any downstream app menu. Exercises all 3 §05 flows across
//! 6 themes, Light/Dark/System, `zh-CN`/`en-US`, Standard/Compact density,
//! simulated `reduce_motion()`, and Normal/Busy/Error states.

use std::sync::Arc;

use bento::hotkey::{HotkeyBinding, HotkeyStatus};
use bento::keymap::{
    DesktopKeymap, KeymapRebindError, actions as keymap_actions, bind_desktop_keymap,
};
use bento::motion::{
    MotionToken, is_reduced_motion, set_simulated_reduce_motion, shared_element_transition,
    simulated_reduce_motion, trigger_layout_animation,
};
use bento::shell::{
    BentoLocale, CloseBehavior, DesktopWindowOptions, NoticeCenter, ThemeMode, bento_locale,
    desktop_window_with_options, floating_dock, floating_dock_item, mobile_aware_notice_overlay,
    mobile_top_bar, mobile_touch_icon, set_bento_locale, title_bar_brand,
    title_bar_right_with_theme, title_bar_shell,
};
use bento::theme_accent::apply_accent_theme;
use bento::ui::{
    ActionSheetItem, ActionSheetTone, BorderRole, ButtonKind, ControlDensity,
    DEFAULT_HOTKEY_PRESETS, IconKind, RadiusTier, SurfaceRole, TextRole, ValueTone,
    accent_color_picker, action, action_busy, action_lg, action_sheet, action_sm,
    async_state_shell, bento_brand_mark, border_color, bottom_nav_item, card, card_interactive,
    checkbox_labeled, close_behavior_picker, close_behavior_radio_group, close_behavior_selector,
    confirm_dialog, empty_state_with_action, external_link, external_link_button, filter_chip,
    filter_chip_with_count, focus_ring, form_field_with_feedback, hotkey_editor_with_presets,
    hotkey_keycaps, icon_action_disabled, icon_action_spinning_with_tip, icons, meta_row,
    progress_bar, progress_bar_indeterminate, progress_modal_content, progress_modal_dialog,
    radius_tier, search_input_with_busy, section_header, section_title_with_icon,
    segmented_text_group, segmented_text_item, setting_row, setting_row_action,
    sidebar_nav_item_reactive, skeleton_bar, skeleton_block, slider_with_readout, status_badge,
    styled_menu, styled_menu_item, styled_menu_item_checked, styled_menu_item_with_shortcut,
    styled_menu_separator, styled_popover, surface_color, svg_icon_by_name, table_header_bar,
    table_header_cell, table_row_shell, tag_input, text_color_role, text_field_reactive,
    textarea_reactive, toggle_switch_labeled,
};
use bento::{AppMeta, DEFAULT_THEME_JSON};
use nsh_base::{button as base_button, theme};
use nsh_core::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GalleryFlow {
    #[default]
    Workbench,
    Settings,
    ReaderMobile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SimState {
    #[default]
    Normal,
    Busy,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct FixtureRow {
    id: u32,
    name: &'static str,
    category: &'static str,
    status_zh: &'static str,
    status_en: &'static str,
    tone: ValueTone,
    size_kb: u32,
    bucket: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ReaderItem {
    id: &'static str,
    title_zh: &'static str,
    title_en: &'static str,
    author: &'static str,
    chapters: usize,
    tone: ValueTone,
}

#[derive(Clone, Copy)]
pub struct GalleryState {
    pub flow: Signal<GalleryFlow>,
    pub theme_id: Signal<String>,
    pub theme_mode: Signal<ThemeMode>,
    pub density: Signal<ControlDensity>,
    pub sim_state: Signal<SimState>,
    pub long_copy: Signal<bool>,
    pub keymap: DesktopKeymap,
    pub last_command: Signal<String>,
    // Flow 1: Workbench
    pub sidebar_tab: Signal<u8>,
    pub search_query: Signal<String>,
    pub active_bucket: Signal<Option<&'static str>>,
    pub selected_row_id: Signal<Option<u32>>,
    pub sort_desc: Signal<bool>,
    pub progress_pct: Signal<f32>,
    pub sync_count: Signal<u32>,
    // Flow 2: Settings & Confirm
    pub close_behavior: Signal<CloseBehavior>,
    pub auto_sync: Signal<bool>,
    pub remember_choice: Signal<bool>,
    pub indeterminate_choice: Signal<bool>,
    pub endpoint_name: Signal<String>,
    pub notes_text: Signal<String>,
    pub tags: Signal<Vec<String>>,
    pub hotkey_binding: Signal<HotkeyBinding>,
    pub hotkey_status: Signal<HotkeyStatus>,
    pub keymap_feedback: Signal<String>,
    pub confirm_open: Signal<bool>,
    pub progress_modal_open: Signal<bool>,
    pub last_confirm_action: Signal<String>,
    // Flow 3: Reader & Mobile
    pub selected_cover: Signal<Option<&'static str>>,
    pub dock_visible: Signal<bool>,
    pub dock_tab: Signal<u8>,
    pub sheet_open: Signal<bool>,
    pub font_size: Signal<f64>,
    pub queue_order: Signal<Vec<&'static str>>,
    pub last_sheet_action: Signal<String>,
}

impl GalleryState {
    fn new() -> Self {
        Self {
            flow: signal(GalleryFlow::Workbench),
            theme_id: signal("default".to_owned()),
            theme_mode: signal(ThemeMode::System),
            density: signal(ControlDensity::Standard),
            sim_state: signal(SimState::Normal),
            long_copy: signal(false),
            keymap: DesktopKeymap::with_desktop_defaults(),
            last_command: signal("none".to_owned()),
            sidebar_tab: signal(0),
            search_query: signal(String::new()),
            active_bucket: signal(None),
            selected_row_id: signal(Some(1)),
            sort_desc: signal(false),
            progress_pct: signal(68.0),
            sync_count: signal(0),
            close_behavior: signal(CloseBehavior::Ask),
            auto_sync: signal(true),
            remember_choice: signal(false),
            indeterminate_choice: signal(true),
            endpoint_name: signal("mirror-cn-01".to_owned()),
            notes_text: signal("NSH 0.9.0 + Motion 2.0 release notes".to_owned()),
            tags: signal(vec!["bento".to_owned(), "motion2".to_owned()]),
            hotkey_binding: signal(HotkeyBinding::new(true, "alt+space")),
            hotkey_status: signal(HotkeyStatus::Registered("Alt+Space".to_owned())),
            keymap_feedback: signal("ok".to_owned()),
            confirm_open: signal(false),
            progress_modal_open: signal(false),
            last_confirm_action: signal("none".to_owned()),
            selected_cover: signal(None),
            dock_visible: signal(true),
            dock_tab: signal(0),
            sheet_open: signal(false),
            font_size: signal(16.0),
            queue_order: signal(vec!["matcha-chronicles", "mango-summer", "bento-craft"]),
            last_sheet_action: signal("none".to_owned()),
        }
    }
}

fn fixture_rows() -> Vec<FixtureRow> {
    let templates = [
        (
            "ripgrep",
            "cli",
            "已就绪",
            "Ready",
            ValueTone::Ok,
            2_480,
            "main",
        ),
        (
            "fd-find",
            "cli",
            "更新中",
            "Updating",
            ValueTone::Info,
            1_920,
            "extras",
        ),
        (
            "zig-toolchain",
            "sdk",
            "校验警告",
            "Warn",
            ValueTone::Warn,
            48_120,
            "versions",
        ),
        (
            "broken-manifest",
            "plugin",
            "校验失败",
            "Error",
            ValueTone::Bad,
            640,
            "extras",
        ),
        (
            "rust-analyzer",
            "lsp",
            "空闲",
            "Idle",
            ValueTone::Neutral,
            34_560,
            "main",
        ),
        (
            "ffmpeg-full",
            "media",
            "已就绪",
            "Ready",
            ValueTone::Ok,
            92_400,
            "extras",
        ),
    ];
    (0..24_u32)
        .map(|i| {
            let tpl = templates[(i as usize) % templates.len()];
            FixtureRow {
                id: i + 1,
                name: tpl.0,
                category: tpl.1,
                status_zh: tpl.2,
                status_en: tpl.3,
                tone: tpl.4,
                size_kb: tpl.5 + i * 128,
                bucket: tpl.6,
            }
        })
        .collect()
}

fn reader_items() -> Vec<ReaderItem> {
    vec![
        ReaderItem {
            id: "matcha-chronicles",
            title_zh: "抹茶茶道手记",
            title_en: "Matcha Notes",
            author: "K. Sato",
            chapters: 42,
            tone: ValueTone::Ok,
        },
        ReaderItem {
            id: "mango-summer",
            title_zh: "盛夏芒果园",
            title_en: "Mango Summer",
            author: "L. Chen",
            chapters: 18,
            tone: ValueTone::Warn,
        },
        ReaderItem {
            id: "bento-craft",
            title_zh: "便当几何学",
            title_en: "Bento Craft",
            author: "M. Hayashi",
            chapters: 64,
            tone: ValueTone::Info,
        },
        ReaderItem {
            id: "mochi-moon",
            title_zh: "月见麻薯集",
            title_en: "Mochi Moon",
            author: "A. Takahashi",
            chapters: 27,
            tone: ValueTone::Neutral,
        },
    ]
}

fn loc(zh: &'static str, en: &'static str) -> &'static str {
    match bento_locale() {
        BentoLocale::ZhCn => zh,
        BentoLocale::EnUs => en,
    }
}

fn apply_gallery_theme(state: GalleryState, next_id: &str) {
    state.theme_id.set(next_id.to_owned());
    if let Err(err) = apply_accent_theme(DEFAULT_THEME_JSON, next_id) {
        NoticeCenter::global().notify_bad(err);
    } else {
        NoticeCenter::global().notify_info(format!(
            "{}: {next_id}",
            match bento_locale() {
                BentoLocale::ZhCn => "已切换主题",
                BentoLocale::EnUs => "Theme applied",
            }
        ));
    }
}

fn gallery_meta() -> AppMeta {
    AppMeta {
        name: "Bento Gallery",
        version: "2.0.0-m2",
        tagline: "3-Flow Design & Motion Prototype",
        github_repo: "Summe-rsnow/Bento",
        license: "Apache-2.0",
        brand_mark: |size| bento_brand_mark(size).into_element(),
    }
}

fn global_control_bar(state: GalleryState) -> impl IntoElement {
    let theme_choices: &[(&str, &str, &str)] = &[
        ("default", "默认", "Default"),
        ("matcha", "抹茶", "Matcha"),
        ("sakura", "樱花", "Sakura"),
        ("ocean", "海洋", "Ocean"),
        ("amber", "琥珀", "Amber"),
        ("violet", "紫罗兰", "Violet"),
    ];

    view()
        .w_full()
        .px_4()
        .py_2()
        .gap_2()
        .border_b_1()
        .border_color(move || border_color(BorderRole::Subtle))
        .bg(move || surface_color(SurfaceRole::Inset))
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    segmented_text_group()
                        .child(segmented_text_item(
                            move || state.flow.get() == GalleryFlow::Workbench,
                            move || SharedString::from(loc("1. 工具工作台", "1. Workbench")),
                            move || state.flow.set(GalleryFlow::Workbench),
                        ))
                        .child(segmented_text_item(
                            move || state.flow.get() == GalleryFlow::Settings,
                            move || SharedString::from(loc("2. 设置与确认", "2. Settings")),
                            move || state.flow.set(GalleryFlow::Settings),
                        ))
                        .child(segmented_text_item(
                            move || state.flow.get() == GalleryFlow::ReaderMobile,
                            move || SharedString::from(loc("3. 阅读与移动", "3. Reader & Mobile")),
                            move || state.flow.set(GalleryFlow::ReaderMobile),
                        )),
                )
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(
                            segmented_text_group()
                                .child(segmented_text_item(
                                    move || bento_locale() == BentoLocale::ZhCn,
                                    "中文",
                                    move || set_bento_locale(BentoLocale::ZhCn),
                                ))
                                .child(segmented_text_item(
                                    move || bento_locale() == BentoLocale::EnUs,
                                    "EN",
                                    move || set_bento_locale(BentoLocale::EnUs),
                                )),
                        )
                        .child(
                            segmented_text_group()
                                .child(segmented_text_item(
                                    move || state.density.get() == ControlDensity::Standard,
                                    move || SharedString::from(loc("标准密度", "Standard")),
                                    move || state.density.set(ControlDensity::Standard),
                                ))
                                .child(segmented_text_item(
                                    move || state.density.get() == ControlDensity::Compact,
                                    move || SharedString::from(loc("紧凑密度", "Compact")),
                                    move || state.density.set(ControlDensity::Compact),
                                )),
                        )
                        .child(
                            segmented_text_group()
                                .child(segmented_text_item(
                                    move || state.sim_state.get() == SimState::Normal,
                                    move || SharedString::from(loc("正常态", "Normal")),
                                    move || state.sim_state.set(SimState::Normal),
                                ))
                                .child(segmented_text_item(
                                    move || state.sim_state.get() == SimState::Busy,
                                    move || SharedString::from(loc("忙碌态", "Busy")),
                                    move || state.sim_state.set(SimState::Busy),
                                ))
                                .child(segmented_text_item(
                                    move || state.sim_state.get() == SimState::Error,
                                    move || SharedString::from(loc("错误态", "Error")),
                                    move || state.sim_state.set(SimState::Error),
                                )),
                        )
                        .child(action_sm(
                            ButtonKind::Secondary,
                            move || {
                                if is_reduced_motion() {
                                    SharedString::from(loc("减弱动画: 开", "Reduced: On"))
                                } else {
                                    SharedString::from(loc("减弱动画: 关", "Reduced: Off"))
                                }
                            },
                            move || {
                                let next = !simulated_reduce_motion();
                                set_simulated_reduce_motion(next);
                            },
                        ))
                        .child(action_sm(
                            ButtonKind::Ghost,
                            move || {
                                if state.long_copy.get() {
                                    SharedString::from(loc("长文案: 开", "Long Copy: On"))
                                } else {
                                    SharedString::from(loc("长文案: 关", "Long Copy: Off"))
                                }
                            },
                            move || state.long_copy.update(|v| *v = !*v),
                        )),
                ),
        )
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_1p5()
                .child(
                    text(move || loc("六套主题:", "Themes:"))
                        .text_xs()
                        .text_color(move || text_color_role(TextRole::Secondary)),
                )
                .children(theme_choices.iter().copied().map(|(id, zh, en)| {
                    filter_chip(
                        move || state.theme_id.get() == id,
                        move || SharedString::from(loc(zh, en)),
                        move || apply_gallery_theme(state, id),
                    )
                    .into_element()
                })),
        )
}

fn workbench_flow(state: GalleryState) -> impl IntoElement {
    let rows = Arc::new(fixture_rows());
    let rows_for_filter = Arc::clone(&rows);
    let filtered_rows = move || {
        let q = state.search_query.get().trim().to_ascii_lowercase();
        let tab = state.sidebar_tab.get();
        let bucket = state.active_bucket.get();
        let mut out: Vec<FixtureRow> = rows_for_filter
            .iter()
            .filter(|r| match tab {
                1 => r.tone == ValueTone::Info || r.tone == ValueTone::Ok,
                2 => r.tone == ValueTone::Neutral || r.tone == ValueTone::Bad,
                _ => true,
            })
            .filter(|r| bucket.is_none_or(|b| r.bucket == b))
            .filter(|r| q.is_empty() || r.name.to_ascii_lowercase().contains(&q))
            .cloned()
            .collect();
        if state.sort_desc.get() {
            out.sort_by(|a, b| b.size_kb.cmp(&a.size_kb));
        } else {
            out.sort_by(|a, b| a.id.cmp(&b.id));
        }
        out
    };

    let sidebar = view()
        .w(px(210.0))
        .flex_shrink_0()
        .p_3()
        .gap_1p5()
        .border_r_1()
        .border_color(move || border_color(BorderRole::Subtle))
        .bg(move || theme().sidebar)
        .child(section_header(move || loc("工作台分区", "Workbench")))
        .child(sidebar_nav_item_reactive(
            move || state.sidebar_tab.get() == 0,
            icons::LAYERS,
            move || SharedString::from(loc("全部条目", "All Packages")),
            || Some(24),
            move || state.sidebar_tab.set(0),
        ))
        .child(sidebar_nav_item_reactive(
            move || state.sidebar_tab.get() == 1,
            icons::ACTIVITY,
            move || SharedString::from(loc("活动队列", "Active Queue")),
            || Some(12),
            move || state.sidebar_tab.set(1),
        ))
        .child(sidebar_nav_item_reactive(
            move || state.sidebar_tab.get() == 2,
            icons::ARCHIVE,
            move || SharedString::from(loc("归档与异常", "Archived")),
            || Some(8),
            move || state.sidebar_tab.set(2),
        ));

    let toolbar = view()
        .w_full()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap_2()
        .child(
            view()
                .flex_1()
                .min_w(px(180.0))
                .child(search_input_with_busy(
                    move || state.search_query.get(),
                    move || loc("筛选条目名称…", "Filter packages…").to_owned(),
                    move || SharedString::from(loc("搜索工作台条目", "Search workbench items")),
                    move || state.sim_state.get() == SimState::Busy,
                    move |next| state.search_query.set(next.to_owned()),
                    move |_| {
                        NoticeCenter::global().notify_info(loc("已应用筛选", "Filter submitted"));
                    },
                    move || state.search_query.set(String::new()),
                )),
        )
        .child(filter_chip_with_count(
            move || state.active_bucket.get().is_none(),
            move || SharedString::from(loc("全部源", "All Buckets")),
            || Some(24),
            move || {
                trigger_layout_animation(MotionToken::Layout);
                state.active_bucket.set(None);
            },
        ))
        .child(filter_chip_with_count(
            move || state.active_bucket.get() == Some("main"),
            "main",
            || Some(8),
            move || {
                trigger_layout_animation(MotionToken::Layout);
                state.active_bucket.set(Some("main"));
            },
        ))
        .child(filter_chip_with_count(
            move || state.active_bucket.get() == Some("extras"),
            "extras",
            || Some(12),
            move || {
                trigger_layout_animation(MotionToken::Layout);
                state.active_bucket.set(Some("extras"));
            },
        ))
        .child(
            styled_menu()
                .trigger(
                    base_button()
                        .h(px(30.0))
                        .px_2p5()
                        .rounded(radius_tier(RadiusTier::Md))
                        .border_1()
                        .border_color(move || border_color(BorderRole::Subtle))
                        .bg(move || surface_color(SurfaceRole::Raised))
                        .focus_visible(focus_ring)
                        .child(
                            text(move || loc("排序与操作", "Sort & Actions"))
                                .text_xs()
                                .text_color(move || text_color_role(TextRole::Primary)),
                        ),
                )
                .child(styled_menu_item_checked(
                    move || state.sort_desc.get(),
                    move || SharedString::from(loc("按体积降序", "Sort by size desc")),
                    move || state.sort_desc.update(|v| *v = !*v),
                ))
                .child(styled_menu_separator())
                .child(styled_menu_item_with_shortcut(
                    Some(icons::ARROW_UP),
                    move || SharedString::from(loc("推进进度 +10%", "Advance progress +10%")),
                    Some("Alt+P"),
                    || false,
                    move || {
                        state.progress_pct.update(|p| *p = (*p + 10.0).min(100.0));
                        NoticeCenter::global().notify_ok(loc("进度已更新", "Progress updated"));
                    },
                ))
                .child(styled_menu_item(
                    move || SharedString::from(loc("重置进度 0%", "Reset progress 0%")),
                    move || state.progress_pct.set(0.0),
                )),
        )
        .child(
            styled_popover()
                .trigger(action_sm(
                    ButtonKind::Ghost,
                    move || SharedString::from(loc("快捷键提示", "Keymap Hints")),
                    || {},
                ))
                .child(
                    view()
                        .gap_1p5()
                        .child(section_header(move || loc("桌面快捷键", "Desktop Keymap")))
                        .child(meta_row(
                            move || loc("全屏", "Fullscreen"),
                            hotkey_keycaps("Alt+Enter"),
                        ))
                        .child(meta_row(
                            move || loc("刷新", "Refresh"),
                            hotkey_keycaps("Ctrl+R"),
                        ))
                        .child(external_link(
                            move || SharedString::from(loc("查看 NSH 文档", "NSH Docs")),
                            Some(SharedString::from("https://github.com/Summe-rsnow/Bento")),
                        )),
                ),
        )
        .child(icon_action_spinning_with_tip(
            IconKind::Secondary,
            icons::REFRESH,
            move || SharedString::from(loc("刷新工作台", "Refresh workbench")),
            move || SharedString::from(loc("刷新列表", "Refresh list")),
            move || state.sim_state.get() == SimState::Busy,
            move || state.sim_state.get() == SimState::Busy,
            move || {
                state.sync_count.update(|n| *n += 1);
                NoticeCenter::global().notify_ok(loc("工作台已刷新", "Workbench refreshed"));
            },
        ))
        .child(icon_action_disabled(
            IconKind::Danger,
            icons::TRASH,
            "Remove selected",
            move || state.selected_row_id.get().is_none(),
            move || {
                NoticeCenter::global()
                    .notify_warn(loc("已触发低强调破坏图标", "Danger icon pressed"))
            },
        ))
        .child(action_busy(
            ButtonKind::Primary,
            move || {
                if state.sim_state.get() == SimState::Busy {
                    SharedString::from(loc("同步中…", "Syncing…"))
                } else {
                    SharedString::from(loc("执行同步", "Sync Now"))
                }
            },
            move || state.sim_state.get() == SimState::Busy,
            move || {
                state.sync_count.update(|n| *n += 1);
                NoticeCenter::global().notify_ok(loc("同步完成", "Sync completed"));
            },
        ));

    let table_header = table_header_bar()
        .child(view().flex_1().child(table_header_cell(
            move || {
                if state.long_copy.get() {
                    SharedString::from(loc(
                        "软件包名称 / 仓库源与超长多语言截断校验列",
                        "Package Name / Repository Source & Overflow Guard Column",
                    ))
                } else {
                    SharedString::from(loc("名称 / 源", "Package / Bucket"))
                }
            },
            false,
        )))
        .child(view().w(px(110.0)).items_center().child(table_header_cell(
            move || SharedString::from(loc("状态", "Status")),
            false,
        )))
        .child(view().w(px(96.0)).items_end().child(table_header_cell(
            move || SharedString::from(loc("体积 (KB)", "Size (KB)")),
            true,
        )));

    let filtered_memo = computed(filtered_rows);

    let list_body = async_state_shell(
        move || state.sim_state.get() == SimState::Busy,
        move || {
            (state.sim_state.get() == SimState::Error).then(|| {
                loc(
                    "模拟仓库索引拉取失败，请重试",
                    "Simulated fetch error; retry to recover",
                )
                .to_owned()
            })
        },
        move || state.sim_state.set(SimState::Normal),
        move || {
            when(
                move || filtered_memo.with(|rows| rows.is_empty()),
                move || {
                    empty_state_with_action(
                        icons::SEARCH,
                        move || loc("无匹配条目", "No matching items"),
                        move || {
                            loc(
                                "请清空搜索关键字或切换左侧分区",
                                "Clear search query or switch section",
                            )
                        },
                        Some((
                            move || SharedString::from(loc("重置筛选", "Reset Filters")),
                            move || {
                                state.search_query.set(String::new());
                                state.active_bucket.set(None);
                            },
                        )),
                    )
                },
            )
            .otherwise(move || {
                list(
                    move || filtered_memo.with(|rows| rows.len()),
                    move |at| {
                        let row_data =
                            move || filtered_memo.with(|rows| rows.get(at.index()).cloned());
                        let is_selected = move || {
                            row_data().is_some_and(|r| state.selected_row_id.get() == Some(r.id))
                        };
                        table_row_shell(move || state.density.get(), is_selected)
                            .on_press(move || {
                                if let Some(row) = row_data() {
                                    state.selected_row_id.set(Some(row.id));
                                }
                            })
                            .child(
                                view()
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        text(move || {
                                            row_data()
                                                .map(|r| {
                                                    format!("#{} {} ({})", r.id, r.name, r.bucket)
                                                })
                                                .unwrap_or_default()
                                        })
                                        .truncate()
                                        .text_sm()
                                        .text_color(move || text_color_role(TextRole::Primary)),
                                    )
                                    .child(
                                        text(move || format!("r{}", at.index()))
                                            .text_xs()
                                            .tabular_nums()
                                            .text_color(move || {
                                                text_color_role(TextRole::Secondary)
                                            }),
                                    ),
                            )
                            .child(view().w(px(110.0)).items_center().child(status_badge(
                                move || {
                                    let locale = bento_locale();
                                    SharedString::from(
                                        row_data()
                                            .map(|r| match locale {
                                                BentoLocale::ZhCn => r.status_zh,
                                                BentoLocale::EnUs => r.status_en,
                                            })
                                            .unwrap_or(""),
                                    )
                                },
                                move || row_data().map(|r| r.tone).unwrap_or(ValueTone::Neutral),
                            )))
                            .child(
                                view().w(px(96.0)).items_end().child(
                                    text(move || {
                                        row_data()
                                            .map(|r| format!("{}", r.size_kb))
                                            .unwrap_or_default()
                                    })
                                    .text_xs()
                                    .tabular_nums()
                                    .text_color(move || text_color_role(TextRole::Primary)),
                                ),
                            )
                    },
                )
                .key_at(move |idx| {
                    filtered_memo.with(|rows| rows.get(idx).map(|r| r.id).unwrap_or(0))
                })
                .flex_1()
            })
        },
    );

    view()
        .flex_1()
        .min_h(px(0.0))
        .flex_row()
        .child(sidebar)
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .min_h(px(0.0))
                .p_4()
                .gap_3()
                .child(toolbar)
                .child(
                    view()
                        .gap_1()
                        .child(
                            view()
                                .flex_row()
                                .justify_between()
                                .items_center()
                                .child(
                                    text(move || loc("任务队列进度", "Pipeline Progress"))
                                        .text_xs()
                                        .text_color(move || text_color_role(TextRole::Secondary)),
                                )
                                .child(
                                    text(move || format!("{:.0}%", state.progress_pct.get()))
                                        .text_xs()
                                        .tabular_nums()
                                        .text_color(move || text_color_role(TextRole::Primary)),
                                ),
                        )
                        .child(when(
                            move || state.sim_state.get() == SimState::Busy,
                            || progress_bar_indeterminate("Pipeline busy"),
                        ))
                        .child(when(
                            move || state.sim_state.get() != SimState::Busy,
                            move || {
                                progress_bar(
                                    move || state.progress_pct.get(),
                                    move || {
                                        SharedString::from(loc("任务进度", "Pipeline progress"))
                                    },
                                )
                            },
                        )),
                )
                .child(
                    card()
                        .flex_1()
                        .min_h(px(0.0))
                        .p_0()
                        .gap_0()
                        .overflow_hidden()
                        .child(table_header)
                        .child(list_body),
                ),
        )
}

fn settings_flow(state: GalleryState) -> impl IntoElement {
    let confirm_trigger_ref = element_ref();
    let confirm_trigger_for_bind = confirm_trigger_ref.clone();
    let confirm_trigger_for_cancel = confirm_trigger_ref.clone();
    let confirm_trigger_for_ok = confirm_trigger_ref.clone();

    let name_valid = move || {
        let trimmed = state.endpoint_name.get().trim().to_owned();
        trimmed.len() >= 3 && !trimmed.contains(' ')
    };

    let content = view()
        .flex_1()
        .p_5()
        .gap_4()
        .max_w(px(760.0))
        .child(section_title_with_icon(icons::SLIDERS, move || {
            SharedString::from(loc("外观与主题色", "Appearance & Accent"))
        }))
        .child(
            card()
                .gap_3()
                .child(setting_row(
                    move || SharedString::from(loc("强调色预设与自定义 Hex", "Accent Color")),
                    move || {
                        SharedString::from(loc(
                            "实时切换六套预设或输入 #RRGGBB",
                            "Switch 6 presets or custom #RRGGBB",
                        ))
                    },
                    accent_color_picker(
                        move || state.theme_id.get(),
                        Some(theme().primary),
                        move |next| apply_gallery_theme(state, &next),
                    ),
                ))
                .child(setting_row(
                    move || SharedString::from(loc("自动后台同步", "Background Sync")),
                    move || {
                        SharedString::from(loc(
                            "定时检查并刷新元信息",
                            "Periodically check metadata",
                        ))
                    },
                    toggle_switch_labeled(
                        move || state.auto_sync.get(),
                        move || SharedString::from(loc("自动后台同步", "Background Sync")),
                        None,
                        move |next| state.auto_sync.set(next),
                    ),
                ))
                .child(setting_row(
                    move || SharedString::from(loc("记住关闭选择", "Remember Close Choice")),
                    move || {
                        SharedString::from(loc(
                            "展示勾选与半选复选框",
                            "Checkbox & indeterminate states",
                        ))
                    },
                    checkbox_labeled(
                        move || state.remember_choice.get(),
                        move || state.indeterminate_choice.get(),
                        move || SharedString::from(loc("记住关闭选择", "Remember Close Choice")),
                        move || SharedString::from(loc("不再提示", "Don't ask again")),
                        move |next| {
                            state.indeterminate_choice.set(false);
                            state.remember_choice.set(next);
                        },
                    ),
                )),
        )
        .child(section_title_with_icon(icons::SETTINGS, move || {
            SharedString::from(loc("关闭行为与校验", "Close Behavior & Validation"))
        }))
        .child(
            card()
                .gap_3()
                .child(setting_row(
                    move || SharedString::from(loc("关闭按钮分段切换", "Close Behavior Selector")),
                    move || SharedString::from(loc("切换 Ask / Tray / Exit", "Ask / Tray / Exit")),
                    close_behavior_selector(
                        move || state.close_behavior.get(),
                        move |b| state.close_behavior.set(b),
                    ),
                ))
                .child(setting_row(
                    move || {
                        SharedString::from(loc(
                            "自适应选择器 (紧凑密度切换单选)",
                            "Adaptive Close Picker",
                        ))
                    },
                    move || {
                        SharedString::from(loc(
                            "宽屏分段、紧凑密度自动切列表",
                            "Inline wide, list when compact",
                        ))
                    },
                    close_behavior_picker(
                        move || state.density.get() == ControlDensity::Compact,
                        move || state.close_behavior.get(),
                        move |b| state.close_behavior.set(b),
                    ),
                ))
                .child(close_behavior_radio_group(
                    move || state.close_behavior.get(),
                    move |b| state.close_behavior.set(b),
                ))
                .child(form_field_with_feedback(
                    move || {
                        SharedString::from(loc(
                            "服务节点标识 (≥3字符且无空格)",
                            "Node Identifier (min 3 chars, no spaces)",
                        ))
                    },
                    Some(move || {
                        SharedString::from(loc(
                            "支持实时错误提示与图标关联",
                            "Live validation error with icon",
                        ))
                    }),
                    move || {
                        (!name_valid()).then(|| {
                            loc(
                                "格式错误：至少 3 个字符且不能包含空格",
                                "Validation error: at least 3 chars and no spaces",
                            )
                            .to_owned()
                        })
                    },
                    text_field_reactive(
                        move || state.endpoint_name.get(),
                        move || "mirror-cn-01".to_owned(),
                        move || SharedString::from(loc("服务节点标识", "Node Identifier")),
                        move |v| state.endpoint_name.set(v.to_owned()),
                    ),
                ))
                .child(form_field_with_feedback(
                    move || SharedString::from(loc("标签组与多行备注", "Tags & Notes")),
                    None::<&'static str>,
                    || None,
                    view()
                        .gap_2()
                        .child(tag_input(
                            move || state.tags.get(),
                            move || {
                                loc("输入标签回车或逗号添加…", "Add tag with Enter or comma…")
                                    .to_owned()
                            },
                            move |next| state.tags.set(next),
                        ))
                        .child(textarea_reactive(
                            move || state.notes_text.get(),
                            move || loc("多行备注…", "Multiline notes…").to_owned(),
                            move || SharedString::from(loc("多行备注", "Multiline notes")),
                            move |v| state.notes_text.set(v.to_owned()),
                        )),
                ))
                .child(setting_row_action(
                    move || SharedString::from(loc("查看 Bento 更新页", "Open Bento Repository")),
                    move || {
                        SharedString::from(loc(
                            "点击行演示可交互设置项",
                            "Clickable setting row action",
                        ))
                    },
                    Some(move || SharedString::from("v2.0.0-m3")),
                    move || state.flow.set(GalleryFlow::Workbench),
                )),
        )
        .child(section_title_with_icon(icons::KEYBOARD, move || {
            SharedString::from(loc(
                "全局快捷键与桌面 Keymap / 确认弹窗",
                "Global Hotkey, Keymap & Confirm",
            ))
        }))
        .child(
            card()
                .gap_3()
                .child(hotkey_editor_with_presets(
                    move || state.hotkey_binding.get(),
                    move || state.hotkey_status.get(),
                    DEFAULT_HOTKEY_PRESETS,
                    move |binding| {
                        state.hotkey_binding.set(binding.clone());
                        if !binding.enabled {
                            state.hotkey_status.set(HotkeyStatus::Disabled);
                        } else {
                            match binding.validate() {
                                Ok(_) => state
                                    .hotkey_status
                                    .set(HotkeyStatus::Registered(binding.display_label())),
                                Err(err) => state.hotkey_status.set(HotkeyStatus::Invalid(err)),
                            }
                        }
                    },
                ))
                .child(
                    view()
                        .gap_2()
                        .pt_2()
                        .border_t_1()
                        .border_color(move || border_color(BorderRole::Subtle))
                        .child(meta_row(
                            move || {
                                loc(
                                    "全屏桌面 Keymap (禁用 F11)",
                                    "Desktop Fullscreen Keymap (non-F11)",
                                )
                            },
                            hotkey_keycaps(
                                state
                                    .keymap
                                    .display_label(keymap_actions::WINDOW_FULLSCREEN)
                                    .unwrap_or_else(|| "Unbound".to_owned()),
                            ),
                        ))
                        .child(
                            view()
                                .flex_row()
                                .flex_wrap()
                                .items_center()
                                .gap_2()
                                .child(action_sm(
                                    ButtonKind::Secondary,
                                    move || {
                                        SharedString::from(loc(
                                            "测试冲突改绑",
                                            "Test Conflict Rebind",
                                        ))
                                    },
                                    move || match state
                                        .keymap
                                        .rebind(keymap_actions::SEARCH_FOCUS, "ctrl+,")
                                    {
                                        Ok(()) => state.keymap_feedback.set("rebound".to_owned()),
                                        Err(KeymapRebindError::Conflict {
                                            existing_action_id,
                                            ..
                                        }) => state
                                            .keymap_feedback
                                            .set(format!("conflict:{existing_action_id}")),
                                        Err(err) => state.keymap_feedback.set(err.to_string()),
                                    },
                                ))
                                .child(action_sm(
                                    ButtonKind::Secondary,
                                    move || {
                                        SharedString::from(loc("恢复默认 Keymap", "Reset Keymap"))
                                    },
                                    move || {
                                        state.keymap.reset_all();
                                        state.keymap_feedback.set("reset".to_owned());
                                    },
                                ))
                                .child(
                                    text(move || {
                                        format!(
                                            "keymap:{} · cmd:{}",
                                            state.keymap_feedback.get(),
                                            state.last_command.get()
                                        )
                                    })
                                    .text_xs()
                                    .text_color(move || text_color_role(TextRole::Secondary)),
                                ),
                        ),
                )
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            text(move || {
                                format!(
                                    "{} {}",
                                    loc("确认结果:", "Last action:"),
                                    state.last_confirm_action.get()
                                )
                            })
                            .text_xs()
                            .text_color(move || text_color_role(TextRole::Secondary)),
                        )
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .child(action_sm(
                                    ButtonKind::Secondary,
                                    move || SharedString::from(loc("进度弹窗…", "Progress Modal…")),
                                    move || state.progress_modal_open.set(true),
                                ))
                                .child(external_link_button(
                                    ButtonKind::Secondary,
                                    move || SharedString::from(loc("下载发布版", "Releases")),
                                    Some(SharedString::from(
                                        "https://github.com/Summe-rsnow/Bento/releases",
                                    )),
                                ))
                                .child(
                                    base_button()
                                        .test_id("gallery-open-confirm")
                                        .element_ref(&confirm_trigger_for_bind)
                                        .on_press(move || state.confirm_open.set(true))
                                        .h(px(34.0))
                                        .px_3()
                                        .rounded(radius_tier(RadiusTier::Md))
                                        .bg(move || theme().destructive)
                                        .hover(|s| s.opacity(0.9))
                                        .focus_visible(focus_ring)
                                        .child(
                                            text(move || {
                                                loc("重置测试数据…", "Reset Fixture Data…")
                                            })
                                            .text_sm()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(move || {
                                                bento::ui::color("destructive-foreground")
                                            }),
                                        ),
                                ),
                        ),
                ),
        );

    view()
        .flex_1()
        .min_h(px(0.0))
        .child(scroll().flex_1().child(content))
        .child(when(
            move || state.progress_modal_open.get(),
            move || {
                progress_modal_dialog(
                    380.0,
                    progress_modal_content(
                        move || SharedString::from(loc("校验索引包", "Validating Index")),
                        move || SharedString::from(loc("正在核对组件台账与六主题对比度…", "Checking ledger & 6-theme contrast…")),
                        move || Some(state.progress_pct.get()),
                        || false,
                        Some(move || SharedString::from(loc("收起", "Close"))),
                        Some(move || state.progress_modal_open.set(false)),
                    ),
                )
            },
        ))
        .child(when(
            move || state.confirm_open.get(),
            move || {
                let trigger_cancel = confirm_trigger_for_cancel.clone();
                let trigger_ok = confirm_trigger_for_ok.clone();
                confirm_dialog(
                    420.0,
                    true,
                    move || SharedString::from(loc("确认重置样板状态？", "Reset gallery fixture state?")),
                    move || SharedString::from(loc("此操作将清空工作台搜索与筛选条件，并在关闭弹窗后把焦点还给触发按钮。", "Resets workbench filters and restores focus to the trigger button upon dismissal.")),
                    None,
                    move || SharedString::from(loc("取消", "Cancel")),
                    move || SharedString::from(loc("确认重置", "Reset")),
                    ButtonKind::Destructive,
                    move || {
                        state.confirm_open.set(false);
                        state.last_confirm_action.set("cancelled".to_owned());
                        trigger_cancel.focus();
                    },
                    move || {
                        state.confirm_open.set(false);
                        state.search_query.set(String::new());
                        state.active_bucket.set(None);
                        state.last_confirm_action.set("confirmed".to_owned());
                        NoticeCenter::global().notify_ok(loc("已重置样板数据", "Fixture data reset"));
                        trigger_ok.focus();
                    },
                )
            },
        ))
}

fn reader_mobile_flow(state: GalleryState) -> impl IntoElement {
    let items = reader_items();
    let items_for_detail = items.clone();

    let mobile_frame = view()
        .relative()
        .w(px(390.0))
        .h(px(620.0))
        .rounded(radius_tier(RadiusTier::Xl))
        .border_1()
        .border_color(move || border_color(BorderRole::Strong))
        .bg(move || surface_color(SurfaceRole::Base))
        .overflow_hidden()
        .child(mobile_top_bar(
            text(move || {
                if state.selected_cover.get().is_some() {
                    loc("详情与阅读 HUD", "Detail & HUD")
                } else {
                    loc("书架封面网格", "Library Grid")
                }
            })
            .text_sm()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(move || text_color_role(TextRole::Primary)),
            view()
                .flex_row()
                .items_center()
                .gap_1()
                .child(mobile_touch_icon(
                    icons::MORE_HORIZONTAL,
                    move || SharedString::from(loc("打开章节动作表", "Open chapter actions")),
                    move || state.sheet_open.get(),
                    move || state.sheet_open.set(true),
                ))
                .child(mobile_touch_icon(
                    icons::EYE,
                    move || SharedString::from(loc("切换悬浮底栏", "Toggle floating dock")),
                    move || state.dock_visible.get(),
                    move || state.dock_visible.update(|v| *v = !*v),
                )),
        ))
        .child(
            scroll().flex_1().child(
                view()
                    .p_3()
                    .pb(px(96.0))
                    .gap_3()
                    .child(when(
                        move || state.sim_state.get() == SimState::Busy,
                        || {
                            view()
                                .gap_2()
                                .child(skeleton_block(360.0, 96.0, 12.0))
                                .child(skeleton_bar(240.0, 14.0))
                                .child(skeleton_bar(180.0, 12.0))
                        },
                    ))
                    .child(when(
                        move || state.selected_cover.get().is_none(),
                        move || {
                            let grid_items = items.clone();
                            view().flex_row().flex_wrap().gap_3().children(
                                grid_items.into_iter().map(|item| {
                                    let id = item.id;
                                    let shared_key: Option<Arc<str>> =
                                        Some(Arc::from(format!("gallery-cover-{id}")));
                                    let cover = view()
                                        .w(px(164.0))
                                        .h(px(96.0))
                                        .rounded(radius_tier(RadiusTier::Lg))
                                        .bg(move || surface_color(SurfaceRole::Inset))
                                        .border_1()
                                        .border_color(move || border_color(BorderRole::Subtle))
                                        .items_center()
                                        .justify_center()
                                        .shared_element(shared_key)
                                        .shared_transition(move || shared_element_transition())
                                        .child(svg_icon_by_name("book-open", 24.0, move || {
                                            theme().primary
                                        }));

                                    card_interactive(
                                        move || state.selected_cover.get() == Some(id),
                                        move || state.selected_cover.set(Some(id)),
                                    )
                                    .test_id(&format!("gallery-cover-card-{id}"))
                                    .w(px(172.0))
                                    .p_2()
                                    .gap_2()
                                    .child(cover)
                                    .child(
                                        text(move || loc(item.title_zh, item.title_en))
                                            .text_sm()
                                            .font_weight(FontWeight::MEDIUM)
                                            .truncate()
                                            .text_color(move || text_color_role(TextRole::Primary)),
                                    )
                                    .child(status_badge(format!("{} ch", item.chapters), item.tone))
                                    .into_element()
                                }),
                            )
                        },
                    ))
                    .child(when(
                        move || state.selected_cover.get().is_some(),
                        move || {
                            let detail_id =
                                state.selected_cover.get().unwrap_or("matcha-chronicles");
                            let item = items_for_detail
                                .iter()
                                .find(|it| it.id == detail_id)
                                .cloned()
                                .unwrap_or_else(|| items_for_detail[0].clone());
                            let shared_key: Option<Arc<str>> =
                                Some(Arc::from(format!("gallery-cover-{}", item.id)));

                            card()
                                .gap_3()
                                .child(
                                    view()
                                        .flex_row()
                                        .items_center()
                                        .gap_3()
                                        .child(
                                            view()
                                                .w(px(88.0))
                                                .h(px(120.0))
                                                .rounded(radius_tier(RadiusTier::Lg))
                                                .bg(move || surface_color(SurfaceRole::Inset))
                                                .border_1()
                                                .border_color(move || {
                                                    border_color(BorderRole::Strong)
                                                })
                                                .items_center()
                                                .justify_center()
                                                .shared_element(shared_key)
                                                .shared_transition(move || {
                                                    shared_element_transition()
                                                })
                                                .child(svg_icon_by_name(
                                                    "book-open",
                                                    28.0,
                                                    move || theme().primary,
                                                )),
                                        )
                                        .child(
                                            view()
                                                .flex_1()
                                                .gap_1p5()
                                                .child(
                                                    text(move || loc(item.title_zh, item.title_en))
                                                        .text_base()
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(move || {
                                                            text_color_role(TextRole::Primary)
                                                        }),
                                                )
                                                .child(meta_row(
                                                    move || loc("作者", "Author"),
                                                    text(item.author).text_xs().text_color(
                                                        move || text_color_role(TextRole::Primary),
                                                    ),
                                                ))
                                                .child(meta_row(
                                                    move || loc("字号", "Font Size"),
                                                    text(move || {
                                                        format!("{:.0} pt", state.font_size.get())
                                                    })
                                                    .text_xs()
                                                    .tabular_nums()
                                                    .text_color(move || {
                                                        text_color_role(TextRole::Primary)
                                                    }),
                                                )),
                                        ),
                                )
                                .child(slider_with_readout(
                                    move || state.font_size.get(),
                                    12.0,
                                    28.0,
                                    1.0,
                                    move || SharedString::from(loc("阅读字号", "Reader font size")),
                                    |v| format!("{v:.0} pt"),
                                    move |v| state.font_size.set(v),
                                    move |v| state.font_size.set(v),
                                ))
                                .child(
                                    view()
                                        .flex_row()
                                        .gap_2()
                                        .child(action(
                                            ButtonKind::Secondary,
                                            move || {
                                                SharedString::from(loc("返回网格", "Back to Grid"))
                                            },
                                            move || state.selected_cover.set(None),
                                        ))
                                        .child(action_lg(
                                            ButtonKind::Primary,
                                            move || {
                                                SharedString::from(loc("章节操作", "Chapter Sheet"))
                                            },
                                            move || state.sheet_open.set(true),
                                        )),
                                )
                        },
                    )),
            ),
        )
        .child(floating_dock(
            move || state.dock_visible.get(),
            [
                floating_dock_item(
                    move || state.dock_tab.get() == 0,
                    icons::BOOK_OPEN,
                    move || SharedString::from(loc("书架", "Shelf")),
                    || None,
                    move || state.dock_tab.set(0),
                )
                .into_element(),
                floating_dock_item(
                    move || state.dock_tab.get() == 1,
                    icons::DOWNLOAD,
                    move || SharedString::from(loc("下载", "Downloads")),
                    || Some(128),
                    move || state.dock_tab.set(1),
                )
                .into_element(),
            ],
        ));

    view()
        .flex_1()
        .min_h(px(0.0))
        .p_4()
        .flex_row()
        .flex_wrap()
        .items_start()
        .justify_center()
        .gap_6()
        .child(mobile_frame)
        .child(
            card()
                .w(px(300.0))
                .gap_3()
                .child(section_header(move || {
                    loc("移动与阅读状态", "Reader & Mobile Status")
                }))
                .child(meta_row(
                    move || loc("底栏状态", "Floating Dock"),
                    text(move || {
                        if state.dock_visible.get() {
                            loc("可见", "Visible")
                        } else {
                            loc("隐藏", "Hidden")
                        }
                    })
                    .text_xs()
                    .text_color(move || text_color_role(TextRole::Primary)),
                ))
                .child(meta_row(
                    move || loc("动作表结果", "Sheet Action"),
                    text(move || state.last_sheet_action.get())
                        .text_xs()
                        .text_color(move || text_color_role(TextRole::Primary)),
                ))
                .child(action(
                    ButtonKind::Primary,
                    move || SharedString::from(loc("弹出章节 ActionSheet", "Open ActionSheet")),
                    move || state.sheet_open.set(true),
                ))
                .child(action(
                    ButtonKind::Secondary,
                    move || SharedString::from(loc("切换底栏显隐", "Toggle Floating Dock")),
                    move || state.dock_visible.update(|v| *v = !*v),
                ))
                .child(
                    view()
                        .pt_2()
                        .border_t_1()
                        .border_color(move || border_color(BorderRole::Subtle))
                        .gap_1p5()
                        .child(section_header(move || {
                            loc("阅读队列 (键盘调序)", "Queue Order (K02)")
                        }))
                        .child(
                            text(move || state.queue_order.get().join(" -> "))
                                .text_xs()
                                .text_color(move || text_color_role(TextRole::Secondary)),
                        )
                        .child(action_sm(
                            ButtonKind::Secondary,
                            move || SharedString::from(loc("置后首项", "Move First Down")),
                            move || {
                                trigger_layout_animation(MotionToken::Layout);
                                state.queue_order.update(|q| {
                                    if q.len() >= 2 {
                                        q.swap(0, 1);
                                    }
                                });
                            },
                        )),
                )
                .child(
                    view()
                        .flex_row()
                        .border_t_1()
                        .border_color(move || border_color(BorderRole::Subtle))
                        .pt_1()
                        .child(bottom_nav_item(
                            move || state.dock_tab.get() == 0,
                            icons::BOOK_OPEN,
                            move || SharedString::from(loc("书架", "Shelf")),
                            || None,
                            move || state.dock_tab.set(0),
                        ))
                        .child(bottom_nav_item(
                            move || state.dock_tab.get() == 1,
                            icons::DOWNLOAD,
                            move || SharedString::from(loc("下载", "Downloads")),
                            || Some(128),
                            move || state.dock_tab.set(1),
                        )),
                ),
        )
        .child(when(
            move || state.sheet_open.get(),
            move || {
                action_sheet(
                    loc("章节操作", "Chapter Actions"),
                    Some(SharedString::from(loc(
                        "选择阅读或离线动作",
                        "Choose chapter action",
                    ))),
                    vec![
                        ActionSheetItem::new(loc("缓存本章", "Download Chapter"), move || {
                            state.last_sheet_action.set("download".to_owned());
                            NoticeCenter::global()
                                .notify_ok(loc("已加入缓存队列", "Queued for download"));
                        })
                        .with_icon(icons::DOWNLOAD)
                        .with_tone(ActionSheetTone::Primary),
                        ActionSheetItem::new(loc("标记已读", "Mark Read"), move || {
                            state.last_sheet_action.set("mark-read".to_owned());
                        })
                        .with_icon(icons::CHECK),
                        ActionSheetItem::new(loc("移除缓存", "Delete Cache"), move || {
                            state.last_sheet_action.set("delete".to_owned());
                        })
                        .with_icon(icons::TRASH)
                        .with_tone(ActionSheetTone::Destructive),
                    ],
                    move || state.sheet_open.set(false),
                )
            },
        ))
}

#[component]
pub fn ComponentGallery() -> impl IntoElement {
    let state = GalleryState::new();
    let notices = NoticeCenter::global();
    notices.install_auto_dismiss();

    bind_desktop_keymap(
        state.keymap,
        move || match state.flow.get() {
            GalleryFlow::Workbench => vec!["main".to_owned()],
            GalleryFlow::Settings => vec!["settings".to_owned()],
            GalleryFlow::ReaderMobile => vec!["reader".to_owned()],
        },
        move || {
            state.confirm_open.get() || state.progress_modal_open.get() || state.sheet_open.get()
        },
        move |action_id| {
            state.last_command.set(action_id.to_owned());
            match action_id {
                keymap_actions::APP_SETTINGS => state.flow.set(GalleryFlow::Settings),
                keymap_actions::APP_REFRESH => state.sync_count.update(|n| *n += 1),
                keymap_actions::NAVIGATION_BACK => {
                    if state.selected_cover.get().is_some() {
                        state.selected_cover.set(None);
                    } else {
                        state.flow.set(GalleryFlow::Workbench);
                    }
                }
                keymap_actions::WINDOW_FULLSCREEN => {
                    NoticeCenter::global().notify_info(loc(
                        "Alt+Enter 全屏命令已触发",
                        "Fullscreen command triggered",
                    ));
                }
                keymap_actions::SEARCH_FOCUS => {
                    NoticeCenter::global()
                        .notify_info(loc("搜索命令已触发", "Search focus command triggered"));
                }
                _ => {}
            }
        },
    );

    desktop_window_with_options(
        "Bento 2.0 Component Gallery",
        DesktopWindowOptions::new(920.0, 620.0, 48.0).start_hidden(false),
        move || {
            view()
                .flex_1()
                .relative()
                .bg(move || surface_color(SurfaceRole::Base))
                .text_color(move || text_color_role(TextRole::Primary))
                .child(title_bar_shell(
                    48.0,
                    title_bar_brand(gallery_meta()),
                    text(move || {
                        format!(
                            "NSH 0.9.0 · {} · {} · cmd:{}",
                            state.theme_id.get(),
                            if is_reduced_motion() {
                                "reduced"
                            } else {
                                "motion"
                            },
                            state.last_command.get()
                        )
                    })
                    .text_xs()
                    .text_color(move || text_color_role(TextRole::Secondary)),
                    title_bar_right_with_theme(
                        view(),
                        move || state.theme_mode.get(),
                        move |next| {
                            state.theme_mode.set(next);
                            next.apply();
                        },
                    ),
                ))
                .child(global_control_bar(state))
                .child(
                    view()
                        .flex_1()
                        .min_h(px(0.0))
                        .child(when(
                            move || state.flow.get() == GalleryFlow::Workbench,
                            move || workbench_flow(state),
                        ))
                        .child(when(
                            move || state.flow.get() == GalleryFlow::Settings,
                            move || settings_flow(state),
                        ))
                        .child(when(
                            move || state.flow.get() == GalleryFlow::ReaderMobile,
                            move || reader_mobile_flow(state),
                        )),
                )
                .child(mobile_aware_notice_overlay(&notices, || true))
        },
    )
}
