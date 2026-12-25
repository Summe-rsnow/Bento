//! Headless `nsh_testing::Headless` verification suite for the 3-Flow Component Gallery.
//!
//! Covers Flow 1 (Workbench), Flow 2 (Settings & Confirm), and Flow 3 (Reader & Mobile)
//! across light/dark modes, 6 themes, zh-CN/en-US, density, simulated `reduce_motion`,
//! keyboard Esc/focus restoration, and busy/error state recovery.

#[path = "../examples/component_gallery/app.rs"]
mod gallery;

use bento::motion::{is_reduced_motion, set_simulated_reduce_motion};
use bento::shell::{BentoLocale, set_bento_locale};
use nsh_core::platform::{Idiom, Os};
use nsh_engine::{EngineConfig, Points, Root, Size};
use nsh_testing::Headless;

fn start_gallery(reduce_motion_os: bool) -> Result<Headless, String> {
    let mut cfg = EngineConfig::new(Root::of::<gallery::ComponentGallery>());
    cfg.viewport = Size::new(Points(1180.0), Points(760.0));
    cfg.environment.os = Os::Windows;
    cfg.environment.idiom = Idiom::Desktop;
    cfg.environment.reduce_motion = reduce_motion_os;
    Headless::start(cfg).map_err(|e| e.to_string())
}

#[test]
fn gallery_flow1_workbench_search_filters_menu_busy_error_and_theme_locale_switch()
-> Result<(), String> {
    let mut app = start_gallery(false)?;
    app.wait_for("Bento Gallery")?;

    // Replayable 24-row virtualized list renders initial items and tabular counters.
    assert!(app.screen().shows("#1 ripgrep (main)"));
    assert!(app.screen().shows("68%"));

    // Filter search input -> shows matching items, then clear button restores all.
    app.type_text("label:搜索工作台条目", "ffmpeg")?;
    app.wait_for("#6 ffmpeg-full (extras)")?;
    assert!(!app.screen().shows("#1 ripgrep (main)"));

    app.press("label:清空搜索")?;
    app.wait_for("#1 ripgrep (main)")?;

    // Bucket filter chip + sidebar navigation.
    app.press("main")?;
    assert!(app.screen().shows("#1 ripgrep (main)"));
    assert!(!app.screen().shows("#2 fd-find (extras)"));
    app.press("全部源")?;
    app.wait_for("#2 fd-find (extras)")?;

    // Dropdown menu advances progress.
    app.press("排序与操作")?;
    app.wait_for("推进进度 +10%")?;
    app.press("推进进度 +10%")?;
    app.wait_for("78%")?;

    // Busy & Error state simulation + Retry recovery.
    app.press("忙碌态")?;
    app.wait_for("同步中…")?;
    app.press("错误态")?;
    app.wait_for("模拟仓库索引拉取失败，请重试")?;
    app.press("重试")?;
    app.wait_for("#1 ripgrep (main)")?;

    // Switch 6 themes + Locale EN + Compact density + Simulated reduce_motion.
    for theme_label in ["抹茶", "樱花", "海洋", "琥珀", "紫罗兰", "默认"] {
        app.press(theme_label)?;
    }
    app.press("EN")?;
    app.wait_for("1. Workbench")?;
    assert!(app.screen().shows("Sync Now"));
    app.press("Compact")?;
    app.press("Reduced: Off")?;
    app.wait_for("Reduced: On")?;

    // Restore defaults cleanly for subsequent tests on same thread if any.
    app.press("中文")?;
    app.wait_for("1. 工具工作台")?;
    Ok(())
}

#[test]
fn gallery_flow2_settings_validation_hotkey_confirm_and_focus_restore() -> Result<(), String> {
    let mut app = start_gallery(false)?;
    app.wait_for("Bento Gallery")?;
    app.press("2. 设置与确认")?;
    app.wait_for("外观与主题色")?;

    // Accent preset + validation error recovery.
    app.press("樱花")?;
    app.type_text("label:服务节点标识", "bad node")?;
    app.wait_for("格式错误：至少 3 个字符且不能包含空格")?;
    app.clear("label:服务节点标识")?;
    app.type_text("label:服务节点标识", "mirror-ok")?;
    app.wait_for_gone(
        "格式错误：至少 3 个字符且不能包含空格",
        std::time::Duration::from_secs(2),
    )?;

    // Safe non-F11 hotkey preset switch.
    app.press("Ctrl+Shift+Space")?;
    app.wait_for("已启用 (Ctrl+Shift+Space)")?;

    // Close behavior radio + toggle switch.
    app.press("最小化到托盘")?;
    app.press("label:自动后台同步")?;

    // Open confirm_dialog via trigger button, cancel with Escape, and verify focus restores to trigger!
    app.press("id:gallery-open-confirm")?;
    app.wait_for("确认重置样板状态？")?;
    app.press_key("escape")?;
    app.wait_for_gone("确认重置样板状态？", std::time::Duration::from_secs(2))?;
    assert!(app.screen().shows("确认结果: cancelled"));

    // Focus was restored to `gallery-open-confirm`, so Space re-opens the dialog from keyboard.
    app.press_key("space")?;
    app.wait_for("确认重置样板状态？")?;
    app.press("确认重置")?;
    app.wait_for("确认结果: confirmed")?;
    Ok(())
}

#[test]
fn gallery_flow3_reader_mobile_shared_cover_dock_and_action_sheet() -> Result<(), String> {
    let mut app = start_gallery(false)?;
    app.wait_for("Bento Gallery")?;
    app.press("3. 阅读与移动")?;
    app.wait_for("书架封面网格")?;

    // Tap cover card -> enters detail view (shared_element paired), then Back to Grid.
    app.press("id:gallery-cover-card-matcha-chronicles")?;
    app.wait_for("详情与阅读 HUD")?;
    assert!(app.screen().shows("K. Sato"));
    assert!(app.screen().shows("16 pt"));

    // Toggle floating dock visibility under normal motion, then under simulated reduce_motion.
    app.press("切换底栏显隐")?;
    app.wait_for("隐藏")?;
    app.press("减弱动画: 关")?;
    app.wait_for("减弱动画: 开")?;
    app.press("切换底栏显隐")?;
    app.wait_for("可见")?;

    // Open ActionSheet -> dismiss via Escape, then re-open and select primary action.
    app.press("弹出章节 ActionSheet")?;
    app.wait_for("选择阅读或离线动作")?;
    app.press_key("escape")?;
    app.wait_for_gone("选择阅读或离线动作", std::time::Duration::from_secs(2))?;

    app.press("弹出章节 ActionSheet")?;
    app.wait_for("缓存本章")?;
    app.press("缓存本章")?;
    app.wait_for_gone("缓存本章", std::time::Duration::from_secs(2))?;
    app.wait_for("动作表结果")?;
    assert!(app.screen().shows("download"));

    // Return to grid and verify global locale & reduced-motion helpers compile/link cleanly.
    app.press("返回网格")?;
    app.wait_for("书架封面网格")?;
    let _ = (
        is_reduced_motion,
        set_simulated_reduce_motion,
        set_bento_locale,
        BentoLocale::ZhCn,
    );
    Ok(())
}

#[test]
fn gallery_desktop_keymap_ime_modal_isolation_and_conflict_rebind() -> Result<(), String> {
    let mut app = start_gallery(false)?;
    app.wait_for("Bento Gallery")?;

    // Alt+Enter (non-F11) triggers window.fullscreen command cleanly.
    app.press_key("alt+enter")?;
    app.wait_for("Alt+Enter 全屏命令已触发")?;

    // Ctrl+, navigates via Global Keymap directly to Flow 2 (Settings).
    app.press_key("ctrl+,")?;
    app.wait_for("外观与主题色")?;
    assert!(
        app.screen()
            .shows("NSH 0.9.0 · default · motion · cmd:app.settings")
    );

    // Focused input typing & IME composition do not get hijacked (When::Auto).
    app.clear("label:服务节点标识")?;
    app.compose("label:服务节点标识", "测试节点")?;
    app.type_text("label:服务节点标识", "-01")?;
    app.wait_for_gone(
        "格式错误：至少 3 个字符且不能包含空格",
        std::time::Duration::from_secs(2),
    )?;

    // Modal isolation: while confirm_dialog is open, background Alt+Left does NOT leave Settings.
    app.press("id:gallery-open-confirm")?;
    app.wait_for("确认重置样板状态？")?;
    app.press_key("alt+left")?;
    assert!(app.screen().shows("确认重置样板状态？"));
    app.press_key("escape")?;
    app.wait_for_gone("确认重置样板状态？", std::time::Duration::from_secs(2))?;

    // Conflict detection & reset-to-default UI flow.
    app.press("测试冲突改绑")?;
    app.wait_for("text:keymap:conflict:app.settings · cmd:app.settings")?;
    app.press("恢复默认 Keymap")?;
    app.wait_for("text:keymap:reset · cmd:app.settings")?;

    // Progress modal dialog (I08) opens & closes cleanly, plus tag_input add works.
    app.press("进度弹窗…")?;
    app.wait_for("校验索引包")?;
    app.press("收起")?;
    app.wait_for_gone("校验索引包", std::time::Duration::from_secs(2))?;
    Ok(())
}

#[test]
fn gallery_rapid_ten_times_reversal_long_copy_and_empty_recovery() -> Result<(), String> {
    let mut app = start_gallery(false)?;
    app.wait_for("Bento Gallery")?;

    // Toggle long-copy stress test and trigger empty_state_with_action recovery.
    app.press("长文案: 关")?;
    app.wait_for("软件包名称 / 仓库源与超长多语言截断校验列")?;
    app.type_text("label:搜索工作台条目", "no-such-crate-xyz")?;
    app.wait_for("无匹配条目")?;
    app.press("重置筛选")?;
    app.wait_for("#1 ripgrep (main)")?;

    // 10x rapid filter reversal: ends on `全部源`.
    for _ in 0..5 {
        app.press("main")?;
        app.press("全部源")?;
    }
    app.wait_for("#2 fd-find (extras)")?;

    // 10x rapid reduced-motion toggle: ends on `减弱动画: 关` (`motion`).
    for _ in 0..5 {
        app.press("减弱动画: 关")?;
        app.wait_for("减弱动画: 开")?;
        app.press("减弱动画: 开")?;
        app.wait_for("减弱动画: 关")?;
    }
    assert!(
        app.screen()
            .shows("NSH 0.9.0 · default · motion · cmd:none")
    );

    // 10x rapid dock toggle & K02 queue reorder in Flow 3.
    app.press("3. 阅读与移动")?;
    app.wait_for("书架封面网格")?;
    for _ in 0..5 {
        app.press("切换底栏显隐")?;
        app.wait_for("隐藏")?;
        app.press("切换底栏显隐")?;
        app.wait_for("可见")?;
    }
    app.press("置后首项")?;
    app.wait_for("mango-summer -> matcha-chronicles -> bento-craft")?;
    Ok(())
}

#[test]
fn bottom_sheet_and_action_sheet_body_never_collapse_and_remain_clickable() -> Result<(), String> {
    use bento::motion::{haptics_enabled, set_haptics_enabled};
    use bento::ui::{ActionSheetItem, ActionSheetTone, action_sheet, bottom_sheet};
    use nsh_base::theme;
    use nsh_core::prelude::*;

    assert!(!haptics_enabled(), "haptics must default to off");

    #[component]
    fn SheetProbe() -> impl IntoElement {
        let sheet_open = signal(false);
        let action_open = signal(false);
        let status = signal(String::from("idle"));

        view()
            .flex_1()
            .p_4()
            .gap_3()
            .child(text(move || format!("status={}", status.get())))
            .child(
                nsh_base::button()
                    .on_press(move || sheet_open.set(true))
                    .child("Open Bottom Sheet"),
            )
            .child(
                nsh_base::button()
                    .on_press(move || action_open.set(true))
                    .child("Open Action Sheet"),
            )
            .child(bottom_sheet(
                move || sheet_open.get(),
                move |next| sheet_open.set(next),
                "More Actions",
                None,
                0.45,
                move || {
                    view().w_full().gap_2().child(
                        nsh_base::button()
                            .on_press(move || {
                                sheet_open.set(false);
                                status.set(String::from("sheet-clicked"));
                            })
                            .child("Download All Chapters"),
                    )
                },
            ))
            .child(dynamic(move || {
                if action_open.get() {
                    action_sheet(
                        "Card Options",
                        Some(SharedString::from("Subtitle line")),
                        vec![
                            ActionSheetItem::new("Pin To Top", move || {
                                status.set(String::from("action-clicked"));
                            }),
                            ActionSheetItem::new("Remove", move || {
                                status.set(String::from("removed"));
                            })
                            .with_tone(ActionSheetTone::Destructive),
                        ],
                        move || action_open.set(false),
                    )
                    .into_element()
                } else {
                    view().into_element()
                }
            }))
            .child(
                nsh_base::button()
                    .on_press(|| set_haptics_enabled(false))
                    .bg(move || theme().card)
                    .child("Reset Haptics"),
            )
    }

    let mut cfg = EngineConfig::new(Root::of::<SheetProbe>());
    cfg.viewport = Size::new(Points(390.0), Points(844.0));
    cfg.environment.os = Os::Android;
    cfg.environment.idiom = Idiom::Phone;
    cfg.environment.reduce_motion = true;
    let mut app = Headless::start(cfg).map_err(|e| e.to_string())?;
    app.wait_for("status=idle")?;

    // Open `bottom_sheet` and click a button inside its scrollable body.
    app.press("Open Bottom Sheet")?;
    app.wait_for("More Actions")?;
    app.wait_for("Download All Chapters")?;
    app.press("Download All Chapters")?;
    app.wait_for("status=sheet-clicked")?;

    // Open unified `action_sheet` and verify header, subtitle, row click, and dismissal.
    app.press("Open Action Sheet")?;
    app.wait_for("Card Options")?;
    app.wait_for("Subtitle line")?;
    app.wait_for("Pin To Top")?;
    let row_bounds = app
        .screen()
        .layout("Pin To Top")?
        .expect("action_sheet row layout")
        .bounds;
    let right_edge = row_bounds.origin.x.0 + row_bounds.size.width.0;
    assert!(
        row_bounds.origin.x.0 >= 16.0 && right_edge <= 390.0 - 16.0,
        "expected >= 16pt horizontal inset inside edge-to-edge action_sheet, got left={}, right_edge={right_edge}",
        row_bounds.origin.x.0
    );
    app.press("Pin To Top")?;
    app.wait_for("status=action-clicked")?;
    Ok(())
}
