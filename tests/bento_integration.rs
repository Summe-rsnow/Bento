use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use bento::hotkey::{HotkeyBinding, HotkeyStatus, bind_global_hotkey, toggle_window_visibility};
use bento::keymap::DesktopKeymap;
use bento::notifications::{dismiss_notification, notify, notify_progress, set_app_badge};
use bento::shell::{
    BentoLocale, CloseBehavior, DesktopWindowOptions, NoticeCenter, NoticeTone, ThemeMode,
    WindowProgressState, about_icon_button, autostart_enabled, autostart_tray_item, bento_locale,
    bind_close_handler, bottom_scroll_clearance, bottom_scroll_clearance_or, clear_window_progress,
    close_behavior_submenu, confirm_close_dialog, desktop_window, desktop_window_with_options,
    floating_dock, floating_dock_item, init_autostart_for_test, is_window_fullscreen,
    mobile_aware_notice_overlay, mobile_top_bar, mobile_top_bar_with_below, mobile_touch_icon,
    on_app_quit, page_horizontal_padding, refresh_autostart, register_quit_cleanup,
    remember_window_placement_with_key, restore_and_focus_window, save_window_placement,
    set_autostart_enabled, set_bento_locale, set_silent_launch_for_test, set_window_fullscreen,
    set_window_progress, title_bar_autostart_toggle, title_bar_brand_clickable,
    title_bar_right_with_theme, title_bar_shell, toggle_window_fullscreen,
};
use bento::testing::MemoryStorage;
use bento::theme_accent::apply_accent_theme;
use bento::ui::{
    ActionSheetItem, ActionSheetTone, ButtonKind, IconKind, TabItem, accent_color_picker,
    action_busy, action_sheet, async_state_shell, bottom_nav_item, bottom_sheet,
    close_behavior_radio_group, close_behavior_selector, confirm_dialog, form_field, hotkey_badge,
    hotkey_editor, icon_action_spinning_with_tip, icons, keymap_settings_card, modal_dialog,
    motion_preference_picker, notice_toast, page_scroll_body, progress_modal_dialog,
    search_input_reactive, search_input_with_submit, section_title_with_icon, segmented_text_group,
    segmented_text_item, setting_row, sidebar_nav_item_reactive, skeleton_bar, skeleton_block,
    slider, sliding_tab_strip, styled_context_menu, styled_menu, styled_menu_item,
    styled_menu_item_checked, styled_menu_separator, styled_popover, svg_icon, tag_input,
    text_field,
};
use bento::updater::{
    UpdateStatus, about_dialog_with_tagline, about_panel_with_tagline, run_update_check,
    trigger_update_check,
};
use bento::{AppMeta, DEFAULT_THEME_JSON};
use nsh_base::theme;
use nsh_core::desktop::{
    CloseReason, DesktopCommand, Shortcut, WindowEvent, WindowMode, WindowPlacement, WindowRequest,
    WindowState,
};
use nsh_core::element::desktop::{current_window, set_tray, tray};
use nsh_core::element::{Environment, Root};
use nsh_core::platform::{Idiom, Os};
use nsh_core::prelude::*;
use nsh_core::{
    ApproxTextEngine, Command, Core, Edges, EventKind, EventPayload, MountBatch, MountItem, NodeId,
    PayloadValue, PressEvent, ROOT_ID, ViewKind,
};

fn make_placement(x: f32, y: f32, w: f32, h: f32) -> WindowPlacement {
    WindowPlacement::new(
        WindowMode::Normal,
        Bounds::new(point(px(x), px(y)), size(px(w), px(h))),
    )
}

fn make_window_state(
    placement: WindowPlacement,
    visible: bool,
    minimized: bool,
    focused: bool,
) -> WindowState {
    let mut st = WindowState::new(placement.bounds, placement);
    st.visible = visible;
    st.minimized = minimized;
    st.focused = focused;
    st
}

fn desktop_env(state: Option<WindowState>) -> Environment {
    Environment {
        os: Os::Windows,
        idiom: Idiom::Desktop,
        window: size(px(960.0), px(640.0)),
        window_state: state,
        ..Default::default()
    }
}

fn setup_core(storage: Arc<MemoryStorage>, env: Environment) -> Core<ApproxTextEngine> {
    let mut core = Core::new(ApproxTextEngine, size(px(960.0), px(640.0)));
    core.set_components(nsh_base::registry());
    if let Some(tokens) = core.theme_tokens().of(DEFAULT_THEME_JSON) {
        core.set_tokens(tokens);
    }
    core.set_storage(Some(storage));
    core.set_environment(env);
    core
}

fn desktop_commands(batch: &MountBatch) -> Vec<&DesktopCommand> {
    batch
        .items
        .iter()
        .filter_map(|item| match item {
            MountItem::Command {
                id: ROOT_ID,
                command: Command::Desktop(cmd),
            } => Some(cmd.as_ref()),
            _ => None,
        })
        .collect()
}

fn open_window_id(batch: &MountBatch, window_id: &str) -> NodeId {
    batch
        .items
        .iter()
        .find_map(|item| match item {
            MountItem::Command {
                id,
                command: Command::Desktop(cmd),
            } => match cmd.as_ref() {
                DesktopCommand::OpenWindow(open) if open.options.id == window_id => Some(*id),
                _ => None,
            },
            _ => None,
        })
        .unwrap_or_else(|| panic!("missing OpenWindow for `{window_id}` in mount batch"))
}

fn window_commands(batch: &MountBatch, win_id: NodeId) -> Vec<&DesktopCommand> {
    batch
        .items
        .iter()
        .filter_map(|item| match item {
            MountItem::Command {
                id,
                command: Command::Desktop(cmd),
            } if *id == win_id => Some(cmd.as_ref()),
            _ => None,
        })
        .collect()
}

fn send_window_state(core: &mut Core<ApproxTextEngine>, win_id: NodeId, state: WindowState) {
    let _ = core.component_event(
        win_id,
        EventKind::Window,
        &EventPayload::Window(Box::new(WindowEvent::State(Box::new(state)))),
    );
}

fn texts_of(batch: &MountBatch) -> Vec<String> {
    batch
        .items
        .iter()
        .filter_map(|item| match item {
            MountItem::Text { text, .. } => Some(text.text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn window_placement_restores_debounces_ignores_minimized_and_flushes_on_quit() {
    let saved = make_placement(120.0, 90.0, 1024.0, 700.0);
    let saved_json = serde_json::to_string(&saved).unwrap();
    let key = "test.window.placement.v1";
    let storage = MemoryStorage::seeded([(key, saved_json.clone())]);

    let mut core = setup_core(storage.clone(), desktop_env(None));

    #[component]
    fn PlacementApp() -> impl IntoElement {
        desktop_window("PlacementTest", 820.0, 540.0, 42.0, || {
            let win = current_window();
            remember_window_placement_with_key(win, "test.window.placement.v1", 820.0, 540.0);
            view().flex_1()
        })
    }

    core.mount_root(&Root::of::<PlacementApp>());
    let batch = core.commit().unwrap();
    let win_id = open_window_id(&batch, "main");
    assert!(
        window_commands(&batch, win_id).iter().any(|cmd| matches!(
            cmd,
            DesktopCommand::Request(WindowRequest::SetPlacement(p)) if *p == saved
        )),
        "expected SetPlacement on startup, got {:?}",
        window_commands(&batch, win_id)
    );

    // Seed initial window state matching `saved`: no redundant write is scheduled.
    send_window_state(
        &mut core,
        win_id,
        make_window_state(saved, true, false, true),
    );
    let _ = core.commit();
    core.run_component_tasks();
    assert_eq!(core.next_task_timer(), None);

    // Move window to B: before 250ms debounce expires, storage still holds A.
    let moved_b = make_placement(200.0, 150.0, 1100.0, 720.0);
    send_window_state(
        &mut core,
        win_id,
        make_window_state(moved_b, true, false, true),
    );
    let _ = core.commit();
    core.run_component_tasks();
    let due_b = core
        .next_task_timer()
        .expect("expected 250ms debounce timer after move B");
    assert_eq!(storage.get(key).as_deref(), Some(saved_json.as_str()));

    // Wait briefly (< 250ms) then move window to C -> resets 250ms timer cleanly.
    std::thread::sleep(Duration::from_millis(80));
    let moved_c = make_placement(240.0, 180.0, 1180.0, 760.0);
    send_window_state(
        &mut core,
        win_id,
        make_window_state(moved_c, true, false, true),
    );
    let _ = core.commit();
    core.run_component_tasks();
    let due_c = core
        .next_task_timer()
        .expect("expected rescheduled 250ms debounce timer after move C");
    assert!(
        due_c > due_b,
        "rescheduled timer should move deadline forward"
    );

    // Advance past B's original deadline while still before C's deadline -> B must have been cancelled.
    let after_b_before_c = due_b + Duration::from_millis(15);
    if after_b_before_c < due_c {
        std::thread::sleep(after_b_before_c.saturating_duration_since(Instant::now()));
        core.run_component_tasks();
        assert_eq!(storage.get(key).as_deref(), Some(saved_json.as_str()));
    }

    // Complete the 250ms quiet period after C -> C is persisted.
    std::thread::sleep(
        (due_c + Duration::from_millis(15)).saturating_duration_since(Instant::now()),
    );
    core.run_component_tasks();
    let expected_c = serde_json::to_string(&moved_c).unwrap();
    assert_eq!(storage.get(key).as_deref(), Some(expected_c.as_str()));
    assert_eq!(core.next_task_timer(), None);

    // Move to valid D, then minimize immediately -> minimized state must NOT overwrite
    // and cancels D's pending timer, while cached valid D flushes synchronously on quit.
    let moved_d = make_placement(300.0, 220.0, 1200.0, 800.0);
    send_window_state(
        &mut core,
        win_id,
        make_window_state(moved_d, true, false, true),
    );
    let _ = core.commit();
    core.run_component_tasks();
    assert!(core.next_task_timer().is_some());

    let minimized_bad = make_placement(-32000.0, -32000.0, 160.0, 28.0);
    send_window_state(
        &mut core,
        win_id,
        make_window_state(minimized_bad, false, true, false),
    );
    let _ = core.commit();
    core.run_component_tasks();
    assert_eq!(core.next_task_timer(), None);
    assert_eq!(storage.get(key).as_deref(), Some(expected_c.as_str()));

    // Quit synchronously flushes cached valid placement D.
    let _ = core.start_quit();
    let expected_d = serde_json::to_string(&moved_d).unwrap();
    assert_eq!(storage.get(key).as_deref(), Some(expected_d.as_str()));
}

#[test]
fn bind_close_handler_flushes_placement_before_tray_hide_reopens_and_filters_invalid() {
    let storage = MemoryStorage::new();
    let initial = make_placement(50.0, 60.0, 900.0, 600.0);
    let mut core = setup_core(storage.clone(), desktop_env(None));

    #[component]
    fn CloseApp() -> impl IntoElement {
        desktop_window("CloseTest", 820.0, 540.0, 42.0, || {
            let win = current_window();
            remember_window_placement_with_key(win.clone(), "close.key", 820.0, 540.0);
            bind_close_handler(win.clone(), || CloseBehavior::Tray, || {});
            view()
                .flex_1()
                .child(view().test_id("save-direct").on_press(move || {
                    // Direct save_window_placement with too-high min_width does not save.
                    save_window_placement(&win, "direct.too_small", 2000.0, 540.0);
                    save_window_placement(&win, "direct.ok", 820.0, 540.0);
                }))
        })
    }

    core.mount_root(&Root::of::<CloseApp>());
    let batch = core.commit().unwrap();
    let win_id = open_window_id(&batch, "main");
    let save_btn = find_test_id(&batch, "save-direct");

    send_window_state(
        &mut core,
        win_id,
        make_window_state(initial, true, false, true),
    );
    let _ = core.commit();
    let _ = press_node(&mut core, save_btn);

    assert!(storage.get("direct.too_small").is_none());
    assert_eq!(
        storage.get("direct.ok").as_deref(),
        Some(serde_json::to_string(&initial).unwrap().as_str())
    );

    // Move window and immediately press close BEFORE 250ms debounce expires.
    let updated = make_placement(310.0, 210.0, 1080.0, 680.0);
    send_window_state(
        &mut core,
        win_id,
        make_window_state(updated, true, false, true),
    );
    let _ = core.commit();
    assert!(storage.get("close.key").is_none());

    let _ = core.component_event(
        win_id,
        EventKind::Window,
        &EventPayload::Window(Box::new(WindowEvent::ClosePress {
            reason: CloseReason::CloseButton,
        })),
    );
    let batch = core.commit().unwrap();
    assert!(
        window_commands(&batch, win_id)
            .iter()
            .any(|cmd| matches!(cmd, DesktopCommand::Request(WindowRequest::Hide)))
    );
    assert_eq!(
        storage.get("close.key").as_deref(),
        Some(serde_json::to_string(&updated).unwrap().as_str())
    );

    // Single-instance reopen restores, shows, and focuses the window exactly once.
    core.reopened();
    let batch = core.commit().unwrap();
    let reqs: Vec<WindowRequest> = window_commands(&batch, win_id)
        .into_iter()
        .filter_map(|cmd| match cmd {
            DesktopCommand::Request(req) => Some(req.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(
        reqs,
        vec![
            WindowRequest::Restore,
            WindowRequest::Show,
            WindowRequest::Focus
        ]
    );
}

fn find_test_id(batch: &MountBatch, test_id: &str) -> NodeId {
    batch
        .items
        .iter()
        .find_map(|item| match item {
            MountItem::ViewProps { id, props } if props.test_id.as_deref() == Some(test_id) => {
                Some(*id)
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("missing test_id `{test_id}` in mount batch"))
}

fn press_node(core: &mut Core<ApproxTextEngine>, id: NodeId) -> MountBatch {
    assert!(
        core.component_event(
            id,
            EventKind::Press,
            &EventPayload::Press(PressEvent::default()),
        ),
        "expected Press event on node {id:?} to be handled"
    );
    core.run_component_tasks();
    core.commit().unwrap_or_default()
}

fn register_commands(batch: &MountBatch) -> Vec<(u32, Shortcut)> {
    desktop_commands(batch)
        .into_iter()
        .filter_map(|cmd| match cmd {
            DesktopCommand::RegisterGlobalShortcut { id, shortcut } => Some((*id, *shortcut)),
            _ => None,
        })
        .collect()
}

fn unregister_commands(batch: &MountBatch) -> Vec<u32> {
    desktop_commands(batch)
        .into_iter()
        .filter_map(|cmd| match cmd {
            DesktopCommand::UnregisterGlobalShortcut(id) => Some(*id),
            _ => None,
        })
        .collect()
}

fn send_shortcut_answer(
    core: &mut Core<ApproxTextEngine>,
    id: u32,
    registered: bool,
) -> MountBatch {
    let _ = core.component_event(
        ROOT_ID,
        EventKind::Menu,
        &EventPayload::Map(vec![
            ("id", PayloadValue::Number(f64::from(id))),
            ("registered", PayloadValue::Bool(registered)),
        ]),
    );
    core.run_component_tasks();
    core.commit().unwrap_or_default()
}

fn send_shortcut_trigger(core: &mut Core<ApproxTextEngine>, id: u32) -> MountBatch {
    let _ = core.component_event(
        ROOT_ID,
        EventKind::Menu,
        &EventPayload::Map(vec![("id", PayloadValue::Number(f64::from(id)))]),
    );
    core.run_component_tasks();
    core.commit().unwrap_or_default()
}

#[test]
fn bind_global_hotkey_validates_registers_handles_stale_generations_and_triggers() {
    type HotkeyOutputs = (Rc<RefCell<Vec<HotkeyStatus>>>, Rc<RefCell<usize>>);
    thread_local! {
        static QUEUE: RefCell<VecDeque<HotkeyBinding>> = const { RefCell::new(VecDeque::new()) };
        static OUTPUTS: RefCell<Option<HotkeyOutputs>> = const { RefCell::new(None) };
    }

    QUEUE.with(|q| {
        q.borrow_mut().extend([
            HotkeyBinding::new(true, "not++valid"),
            HotkeyBinding::new(true, "alt+space"),
            HotkeyBinding::new(true, "ctrl+shift+space"),
            HotkeyBinding::new(true, "ctrl+alt+f"),
            HotkeyBinding::new(true, "alt+space"),
            HotkeyBinding::disabled(),
        ]);
    });

    let storage = MemoryStorage::new();
    let mut core = setup_core(storage, desktop_env(None));

    #[component]
    fn HotkeyApp() -> impl IntoElement {
        let binding = signal(HotkeyBinding::disabled());
        let statuses = Rc::new(RefCell::new(Vec::new()));
        let triggers = Rc::new(RefCell::new(0_usize));

        let statuses_cb = Rc::clone(&statuses);
        let triggers_cb = Rc::clone(&triggers);
        bind_global_hotkey(
            move || binding.get(),
            move |st| statuses_cb.borrow_mut().push(st),
            move || *triggers_cb.borrow_mut() += 1,
        );

        OUTPUTS.with(|slot| *slot.borrow_mut() = Some((statuses, triggers)));
        view()
            .flex_1()
            .child(view().test_id("hotkey-driver").on_press(move || {
                if let Some(next) = QUEUE.with(|q| q.borrow_mut().pop_front()) {
                    binding.set(next);
                }
            }))
    }

    core.mount_root(&Root::of::<HotkeyApp>());
    let batch = core.commit().unwrap();
    assert!(
        register_commands(&batch).is_empty() && unregister_commands(&batch).is_empty(),
        "expected no global shortcut commands on initial disabled mount, got {:?}",
        desktop_commands(&batch)
    );
    let driver_id = find_test_id(&batch, "hotkey-driver");
    let (statuses, triggers) = OUTPUTS.with(|slot| slot.borrow_mut().take().unwrap());
    assert_eq!(statuses.borrow().as_slice(), &[HotkeyStatus::Disabled]);

    // 1. Invalid syntax emits HotkeyStatus::Invalid without panicking or issuing desktop commands.
    statuses.borrow_mut().clear();
    let batch = press_node(&mut core, driver_id);
    assert!(register_commands(&batch).is_empty());
    assert!(unregister_commands(&batch).is_empty());
    assert!(
        matches!(statuses.borrow().as_slice(), [HotkeyStatus::Invalid(msg)] if !msg.is_empty()),
        "expected Invalid status, got {:?}",
        statuses.borrow()
    );

    // 2. Valid shortcut registers and enters Registering state before answer.
    statuses.borrow_mut().clear();
    let batch = press_node(&mut core, driver_id);
    let regs = register_commands(&batch);
    assert_eq!(regs.len(), 1);
    let (id1, sc1) = regs[0];
    assert_eq!(sc1, Shortcut::parse("alt+space", false).unwrap());
    assert_eq!(statuses.borrow().as_slice(), &[HotkeyStatus::Registering]);

    // 3. Change shortcut BEFORE id1's answer arrives: unregisters id1 and requests id2.
    statuses.borrow_mut().clear();
    let batch = press_node(&mut core, driver_id);
    assert_eq!(unregister_commands(&batch), vec![id1]);
    let regs = register_commands(&batch);
    assert_eq!(regs.len(), 1);
    let (id2, sc2) = regs[0];
    assert_ne!(id1, id2);
    assert_eq!(sc2, Shortcut::parse("ctrl+shift+space", false).unwrap());
    assert_eq!(statuses.borrow().as_slice(), &[HotkeyStatus::Registering]);

    // Stale answer for id1 must be ignored because generation moved to id2.
    statuses.borrow_mut().clear();
    let _ = send_shortcut_answer(&mut core, id1, true);
    assert!(
        statuses.borrow().is_empty(),
        "stale answer should be ignored, got {:?}",
        statuses.borrow()
    );

    // Answer for active id2 succeeds and activates the trigger callback.
    let _ = send_shortcut_answer(&mut core, id2, true);
    assert_eq!(
        statuses.borrow().as_slice(),
        &[HotkeyStatus::Registered("Ctrl+Shift+Space".to_owned())]
    );

    let _ = send_shortcut_trigger(&mut core, id2);
    assert_eq!(*triggers.borrow(), 1);

    // 4. Switch to ctrl+alt+f and simulate OS conflict (registered = false).
    statuses.borrow_mut().clear();
    let batch = press_node(&mut core, driver_id);
    assert_eq!(unregister_commands(&batch), vec![id2]);
    let regs = register_commands(&batch);
    assert_eq!(regs.len(), 1);
    let (id3, sc3) = regs[0];
    assert_eq!(sc3, Shortcut::parse("ctrl+alt+f", false).unwrap());

    let _ = send_shortcut_answer(&mut core, id3, false);
    assert_eq!(
        statuses.borrow().as_slice(),
        &[
            HotkeyStatus::Registering,
            HotkeyStatus::Conflict("Ctrl+Alt+F".to_owned()),
        ]
    );

    // 5. Re-register after conflict succeeds without spuriously unregistering rejected id3.
    statuses.borrow_mut().clear();
    let batch = press_node(&mut core, driver_id);
    assert!(unregister_commands(&batch).is_empty());
    let regs = register_commands(&batch);
    assert_eq!(regs.len(), 1);
    let (id4, _) = regs[0];
    let _ = send_shortcut_answer(&mut core, id4, true);
    assert_eq!(
        statuses.borrow().as_slice(),
        &[
            HotkeyStatus::Registering,
            HotkeyStatus::Registered("Alt+Space".to_owned()),
        ]
    );

    // 6. Disable binding: unregisters active id4 and reports Disabled.
    statuses.borrow_mut().clear();
    let batch = press_node(&mut core, driver_id);
    assert_eq!(unregister_commands(&batch), vec![id4]);
    assert!(register_commands(&batch).is_empty());
    assert_eq!(statuses.borrow().as_slice(), &[HotkeyStatus::Disabled]);
}

#[test]
fn toggle_window_visibility_respects_focus_visibility_and_minimized_state() {
    let storage = MemoryStorage::new();
    let mut core = setup_core(storage.clone(), desktop_env(None));

    #[component]
    fn ToggleApp() -> impl IntoElement {
        desktop_window("ToggleTest", 820.0, 540.0, 42.0, || {
            let win = current_window();
            remember_window_placement_with_key(win.clone(), "toggle.placement.v1", 820.0, 540.0);
            view()
                .flex_1()
                .child(view().test_id("toggle-btn").on_press(move || {
                    toggle_window_visibility(&win);
                }))
        })
    }

    core.mount_root(&Root::of::<ToggleApp>());
    let batch = core.commit().unwrap();
    let win_id = open_window_id(&batch, "main");
    let btn_id = find_test_id(&batch, "toggle-btn");

    let window_requests = |batch: &MountBatch| -> Vec<WindowRequest> {
        window_commands(batch, win_id)
            .into_iter()
            .filter_map(|cmd| match cmd {
                DesktopCommand::Request(req) => Some(req.clone()),
                _ => None,
            })
            .collect()
    };

    // Case 1: visible && focused && !minimized -> flush placement + Hide.
    let updated = make_placement(220.0, 140.0, 1040.0, 680.0);
    send_window_state(
        &mut core,
        win_id,
        make_window_state(updated, true, false, true),
    );
    let _ = core.commit();
    assert!(storage.get("toggle.placement.v1").is_none());

    let batch = press_node(&mut core, btn_id);
    assert_eq!(window_requests(&batch), vec![WindowRequest::Hide]);
    assert_eq!(
        storage.get("toggle.placement.v1").as_deref(),
        Some(serde_json::to_string(&updated).unwrap().as_str())
    );

    // Case 2: hidden -> Restore + Show + Focus.
    send_window_state(
        &mut core,
        win_id,
        make_window_state(updated, false, false, false),
    );
    let _ = core.commit();
    let batch = press_node(&mut core, btn_id);
    assert_eq!(
        window_requests(&batch),
        vec![
            WindowRequest::Restore,
            WindowRequest::Show,
            WindowRequest::Focus
        ]
    );

    // Case 3: visible but unfocused -> Restore + Show + Focus.
    send_window_state(
        &mut core,
        win_id,
        make_window_state(updated, true, false, false),
    );
    let _ = core.commit();
    let batch = press_node(&mut core, btn_id);
    assert_eq!(
        window_requests(&batch),
        vec![
            WindowRequest::Restore,
            WindowRequest::Show,
            WindowRequest::Focus
        ]
    );

    // Case 4: visible && focused but minimized -> Restore + Show + Focus.
    send_window_state(
        &mut core,
        win_id,
        make_window_state(updated, true, true, true),
    );
    let _ = core.commit();
    let batch = press_node(&mut core, btn_id);
    assert_eq!(
        window_requests(&batch),
        vec![
            WindowRequest::Restore,
            WindowRequest::Show,
            WindowRequest::Focus
        ]
    );
}

#[test]
fn window_progress_sets_clamps_and_clears_progress_attributes() {
    let storage = MemoryStorage::new();
    let mut core = setup_core(storage, desktop_env(None));

    #[component]
    fn ProgressApp() -> impl IntoElement {
        desktop_window("ProgressTest", 820.0, 540.0, 42.0, || {
            let win = current_window();
            let win_set = win.clone();
            let win_clear = win;
            view()
                .flex_1()
                .child(view().test_id("set-progress").on_press(move || {
                    set_window_progress(&win_set, WindowProgressState::Normal, Some(1.5));
                }))
                .child(view().test_id("clear-progress").on_press(move || {
                    clear_window_progress(&win_clear);
                }))
        })
    }

    core.mount_root(&Root::of::<ProgressApp>());
    let batch = core.commit().unwrap();
    let win_id = open_window_id(&batch, "main");
    let set_id = find_test_id(&batch, "set-progress");
    let clear_id = find_test_id(&batch, "clear-progress");

    let batch = press_node(&mut core, set_id);
    let attrs = window_commands(&batch, win_id)
        .into_iter()
        .find_map(|cmd| match cmd {
            DesktopCommand::SetAttributes(a) => Some(a),
            _ => None,
        })
        .expect("expected SetAttributes with clamped progress");
    let wp = attrs
        .progress
        .flatten()
        .expect("expected Some(WindowProgress)");
    assert_eq!(wp.state, WindowProgressState::Normal);
    assert_eq!(wp.value, Some(Percentage(1.0)));

    let batch = press_node(&mut core, clear_id);
    let attrs = window_commands(&batch, win_id)
        .into_iter()
        .find_map(|cmd| match cmd {
            DesktopCommand::SetAttributes(a) => Some(a),
            _ => None,
        })
        .expect("expected SetAttributes clearing progress");
    assert_eq!(attrs.progress, Some(None));
}

#[test]
fn busy_actions_expose_accessibility_busy_and_disabled_state() {
    let storage = MemoryStorage::new();
    let mut core = setup_core(storage, desktop_env(None));

    #[component]
    fn BusyApp() -> impl IntoElement {
        let is_busy = signal(false);
        let clicks = signal(0_usize);
        view()
            .flex_1()
            .child(action_busy(
                ButtonKind::Primary,
                move || {
                    if is_busy.get() {
                        "同步中…"
                    } else {
                        "立即同步"
                    }
                },
                move || is_busy.get(),
                move || {
                    clicks.update(|n| *n += 1);
                    is_busy.set(true);
                },
            ))
            .child(icon_action_spinning_with_tip(
                IconKind::Secondary,
                icons::REFRESH,
                "刷新",
                "刷新列表",
                move || is_busy.get(),
                move || is_busy.get(),
                move || {},
            ))
            .child(text(move || format!("clicks:{}", clicks.get())))
    }

    core.mount_root(&Root::of::<BusyApp>());
    let batch = core.commit().unwrap();
    let texts = texts_of(&batch);
    assert!(texts.iter().any(|t| t == "立即同步"));
    assert!(texts.iter().any(|t| t == "clicks:0"));

    // Find the button node carrying label text "立即同步" and press it.
    let btn_id = batch
        .items
        .iter()
        .find_map(|item| match item {
            MountItem::ViewProps { id, props }
                if props.accessibility.role == AccessibilityRole::Button =>
            {
                Some(*id)
            }
            _ => None,
        })
        .expect("expected button node");
    let batch = press_node(&mut core, btn_id);
    let texts = texts_of(&batch);
    assert!(texts.iter().any(|t| t == "同步中…"));
    assert!(texts.iter().any(|t| t == "clicks:1"));
    assert!(batch.items.iter().any(|item| match item {
        MountItem::ViewProps { props, .. } => {
            props.accessibility.state.busy && props.accessibility.state.disabled
        }
        _ => false,
    }));
}

#[test]
fn ui_controls_render_title_bar_hotkey_badge_and_editor_across_statuses() {
    thread_local! {
        static UI_STEPS: RefCell<VecDeque<(ThemeMode, HotkeyBinding, HotkeyStatus)>> = const { RefCell::new(VecDeque::new()) };
    }

    UI_STEPS.with(|q| {
        q.borrow_mut().extend([
            (
                ThemeMode::Dark,
                HotkeyBinding::new(true, "ctrl+shift+space"),
                HotkeyStatus::Registering,
            ),
            (
                ThemeMode::Dark,
                HotkeyBinding::new(true, "ctrl+shift+space"),
                HotkeyStatus::Registered("Ctrl+Shift+Space".to_owned()),
            ),
            (
                ThemeMode::Light,
                HotkeyBinding::new(true, "ctrl+alt+f"),
                HotkeyStatus::Conflict("Ctrl+Alt+F".to_owned()),
            ),
            (
                ThemeMode::Light,
                HotkeyBinding::new(true, "bad++key"),
                HotkeyStatus::Invalid("invalid keystroke syntax".to_owned()),
            ),
        ]);
    });

    let storage = MemoryStorage::new();
    let mut core = setup_core(storage, desktop_env(None));

    #[component]
    fn ControlsApp() -> impl IntoElement {
        let mode = signal(ThemeMode::Light);
        let binding = signal(HotkeyBinding::disabled());
        let status = signal(HotkeyStatus::Disabled);

        let driver = view().test_id("ui-driver").on_press(move || {
            if let Some((next_mode, next_binding, next_status)) =
                UI_STEPS.with(|q| q.borrow_mut().pop_front())
            {
                mode.set(next_mode);
                binding.set(next_binding);
                status.set(next_status);
            }
        });

        view()
            .flex_1()
            .flex_col()
            .gap_3()
            .bg(move || theme().background)
            .child(title_bar_shell(
                42.0,
                text("TestApp"),
                view(),
                title_bar_right_with_theme(
                    text("Actions"),
                    move || mode.get(),
                    move |next| mode.set(next),
                ),
            ))
            .child(hotkey_badge("Alt+Space"))
            .child(hotkey_editor(
                move || binding.get(),
                move || status.get(),
                move |next| binding.set(next),
            ))
            .child(driver)
    }

    core.mount_root(&Root::of::<ControlsApp>());
    let batch = core.commit().unwrap();
    let driver_id = find_test_id(&batch, "ui-driver");
    let initial_texts = texts_of(&batch);
    for expected in [
        "TestApp",
        "Actions",
        "Alt+Space",
        "Ctrl+Shift+Space",
        "Ctrl+Alt+F",
        "未启用",
        "应用",
    ] {
        assert!(
            initial_texts.iter().any(|t| t == expected),
            "expected `{expected}` in initial texts: {initial_texts:?}"
        );
    }

    let batch = press_node(&mut core, driver_id);
    let registering_texts = texts_of(&batch);
    assert!(registering_texts.iter().any(|t| t == "正在注册…"));
    assert!(
        registering_texts
            .iter()
            .any(|t| t == "正在向系统注册全局快捷键…")
    );

    let batch = press_node(&mut core, driver_id);
    let registered_texts = texts_of(&batch);
    assert!(
        registered_texts
            .iter()
            .any(|t| t == "已启用 (Ctrl+Shift+Space)")
    );
    assert!(registered_texts.iter().any(|t| t == "当前生效："));

    let batch = press_node(&mut core, driver_id);
    let conflict_texts = texts_of(&batch);
    assert!(conflict_texts.iter().any(|t| t == "热键冲突 (Ctrl+Alt+F)"));
    assert!(
        conflict_texts
            .iter()
            .any(|t| t.contains("已被其他程序占用"))
    );

    let batch = press_node(&mut core, driver_id);
    let invalid_texts = texts_of(&batch);
    assert!(invalid_texts.iter().any(|t| t == "快捷键无效"));
    assert!(
        invalid_texts
            .iter()
            .any(|t| t == "invalid keystroke syntax")
    );
}

#[test]
fn autostart_controller_test_mode_toggles_state_and_emits_notices_without_os_mutation() {
    thread_local! {
        static STATE_LOG: RefCell<Vec<(bool, Option<(String, NoticeTone)>)>> = const { RefCell::new(Vec::new()) };
    }
    STATE_LOG.with(|log| log.borrow_mut().clear());

    let storage = MemoryStorage::new();
    let mut core = setup_core(storage, desktop_env(None));

    #[component]
    fn AutoStartApp() -> impl IntoElement {
        init_autostart_for_test(false);
        // `refresh_autostart` must be a no-op in test mode.
        refresh_autostart();
        let _tray_item = autostart_tray_item();

        let toggle_driver = view().test_id("autostart-driver").on_press(move || {
            let next = !autostart_enabled();
            set_autostart_enabled(next);
            refresh_autostart();
            let notice = NoticeCenter::global().current().map(|n| (n.text, n.tone));
            STATE_LOG.with(|log| log.borrow_mut().push((autostart_enabled(), notice)));
        });

        view()
            .flex_1()
            .flex_col()
            .child(title_bar_shell(
                42.0,
                text("AutoStartApp"),
                view(),
                title_bar_autostart_toggle(),
            ))
            .child(toggle_driver)
    }

    core.mount_root(&Root::of::<AutoStartApp>());
    let batch = core.commit().unwrap();
    let texts = texts_of(&batch);
    assert!(
        texts.iter().any(|t| t == "开机自启"),
        "expected title_bar_autostart_toggle to render `开机自启`, got {texts:?}"
    );
    let driver_id = find_test_id(&batch, "autostart-driver");

    // Toggle false -> true
    let _ = press_node(&mut core, driver_id);
    // Toggle true -> false
    let _ = press_node(&mut core, driver_id);

    STATE_LOG.with(|log| {
        let entries = log.borrow();
        assert_eq!(entries.len(), 2);
        assert_eq!(
            entries[0],
            (true, Some(("已开启开机自启".to_owned(), NoticeTone::Ok)))
        );
        assert_eq!(
            entries[1],
            (false, Some(("已关闭开机自启".to_owned(), NoticeTone::Ok)))
        );
    });
}

#[test]
fn window_fullscreen_helpers_report_state_and_emit_set_mode_requests() {
    let storage = MemoryStorage::new();
    let mut core = setup_core(storage, desktop_env(None));

    #[component]
    fn FullscreenApp() -> impl IntoElement {
        desktop_window("FullscreenTest", 900.0, 600.0, 48.0, || {
            let win = current_window();
            let win_enter = win.clone();
            let win_exit = win.clone();
            let win_toggle = win.clone();
            view()
                .flex_1()
                .child(text(move || format!("fs:{}", is_window_fullscreen(&win))))
                .child(view().test_id("fs-enter").on_press(move || {
                    set_window_fullscreen(&win_enter, true);
                }))
                .child(view().test_id("fs-exit").on_press(move || {
                    set_window_fullscreen(&win_exit, false);
                }))
                .child(view().test_id("fs-toggle").on_press(move || {
                    toggle_window_fullscreen(&win_toggle);
                }))
        })
    }

    core.mount_root(&Root::of::<FullscreenApp>());
    let batch = core.commit().unwrap();
    let win_id = open_window_id(&batch, "main");
    let enter_id = find_test_id(&batch, "fs-enter");
    let exit_id = find_test_id(&batch, "fs-exit");
    let toggle_id = find_test_id(&batch, "fs-toggle");
    assert!(texts_of(&batch).iter().any(|t| t == "fs:false"));

    let window_requests = |batch: &MountBatch| -> Vec<WindowRequest> {
        window_commands(batch, win_id)
            .into_iter()
            .filter_map(|cmd| match cmd {
                DesktopCommand::Request(req) => Some(req.clone()),
                _ => None,
            })
            .collect()
    };

    // Enter fullscreen
    let batch = press_node(&mut core, enter_id);
    assert_eq!(
        window_requests(&batch),
        vec![WindowRequest::SetMode(WindowMode::FullScreen)]
    );

    // Platform reports FullScreen state -> reactive text updates and toggle exits fullscreen
    let fs_placement = WindowPlacement::new(
        WindowMode::FullScreen,
        Bounds::new(point(px(0.0), px(0.0)), size(px(1280.0), px(800.0))),
    );
    let mut fs_state = make_window_state(fs_placement, true, false, true);
    fs_state.mode = WindowMode::FullScreen;
    send_window_state(&mut core, win_id, fs_state);
    let batch = core.commit().unwrap();
    assert!(texts_of(&batch).iter().any(|t| t == "fs:true"));

    let batch = press_node(&mut core, toggle_id);
    assert_eq!(
        window_requests(&batch),
        vec![WindowRequest::SetMode(WindowMode::Normal)]
    );

    // Platform reports Normal state -> toggle enters fullscreen
    let normal_placement = make_placement(100.0, 100.0, 960.0, 640.0);
    send_window_state(
        &mut core,
        win_id,
        make_window_state(normal_placement, true, false, true),
    );
    let batch = core.commit().unwrap();
    assert!(texts_of(&batch).iter().any(|t| t == "fs:false"));

    let batch = press_node(&mut core, toggle_id);
    assert_eq!(
        window_requests(&batch),
        vec![WindowRequest::SetMode(WindowMode::FullScreen)]
    );

    let batch = press_node(&mut core, exit_id);
    assert_eq!(
        window_requests(&batch),
        vec![WindowRequest::SetMode(WindowMode::Normal)]
    );
}

#[test]
fn ui_v130_controls_and_icons_render_and_update_reactively() {
    let all_new_icons = [
        ("BOOK", icons::BOOK, false),
        ("STAR", icons::STAR, false),
        ("STAR_FILLED", icons::STAR_FILLED, true),
        ("CHEVRON_LEFT", icons::CHEVRON_LEFT, false),
        ("CHEVRONS_LEFT", icons::CHEVRONS_LEFT, false),
        ("CHEVRONS_RIGHT", icons::CHEVRONS_RIGHT, false),
        ("ARROW_LEFT", icons::ARROW_LEFT, false),
        ("EDIT", icons::EDIT, false),
        ("MAXIMIZE", icons::MAXIMIZE, false),
        ("MINIMIZE", icons::MINIMIZE, false),
        ("ZOOM_IN", icons::ZOOM_IN, false),
        ("ZOOM_OUT", icons::ZOOM_OUT, false),
        ("LAYOUT_GRID", icons::LAYOUT_GRID, false),
        ("COLUMNS", icons::COLUMNS, false),
        ("CHECK_SQUARE", icons::CHECK_SQUARE, false),
        ("TAG", icons::TAG, false),
        ("CAMERA", icons::CAMERA, false),
        ("LIST", icons::LIST, false),
    ];
    for (name, svg_src, is_filled) in all_new_icons {
        assert!(svg_src.contains("viewBox=\"0 0 24 24\""), "{name}");
        assert!(svg_src.contains("stroke=\"currentColor\""), "{name}");
        assert!(svg_src.contains("stroke-width=\"1.9\""), "{name}");
        if is_filled {
            assert!(svg_src.contains("fill=\"currentColor\""), "{name}");
        } else {
            assert!(svg_src.contains("fill=\"none\""), "{name}");
        }
    }

    let storage = MemoryStorage::new();
    let mut core = setup_core(storage, desktop_env(None));

    #[component]
    fn V130ControlsApp() -> impl IntoElement {
        let lang_en = signal(false);
        let view_mode = signal("grid");
        let search = signal(String::new());
        let tags = signal(vec!["Action".to_owned(), "Sci-Fi".to_owned()]);
        let checked_item = signal(true);
        let selected_menu = signal("none");

        view()
            .flex_1()
            .flex_col()
            .gap_3()
            .bg(move || theme().background)
            .child(
                view()
                    .test_id("lang-toggle")
                    .on_press(move || lang_en.update(|b| *b = !*b)),
            )
            .child(sidebar_nav_item_reactive(
                || true,
                icons::BOOK,
                move || if lang_en.get() { "Library" } else { "书库" },
                || Some(4),
                || {},
            ))
            .child(search_input_reactive(
                move || search.get(),
                move || {
                    if lang_en.get() {
                        "Search comics...".to_owned()
                    } else {
                        "搜索漫画…".to_owned()
                    }
                },
                move || {
                    if lang_en.get() {
                        "Search comics"
                    } else {
                        "搜索漫画"
                    }
                },
                move |next| search.set(next.to_owned()),
                move || search.set(String::new()),
            ))
            .child(
                segmented_text_group()
                    .child(segmented_text_item(
                        move || view_mode.get() == "grid",
                        "网格",
                        move || view_mode.set("grid"),
                    ))
                    .child(segmented_text_item(
                        move || view_mode.get() == "list",
                        "列表",
                        move || view_mode.set("list"),
                    )),
            )
            .child(text(move || format!("mode:{}", view_mode.get())))
            .child(tag_input(
                move || tags.get(),
                move || {
                    if lang_en.get() {
                        "Add tag...".to_owned()
                    } else {
                        "添加标签…".to_owned()
                    }
                },
                move |next| tags.set(next),
            ))
            .child(text(move || format!("tags:{}", tags.get().join("|"))))
            .child(
                styled_popover()
                    .trigger(
                        view()
                            .test_id("popover-trigger")
                            .child(text("Open Popover")),
                    )
                    .child(text("Popover Content")),
            )
            .child(
                styled_menu()
                    .trigger(view().test_id("menu-trigger").child(text("Open Menu")))
                    .child(styled_menu_item("重命名", move || {
                        selected_menu.set("rename")
                    }))
                    .child(styled_menu_separator())
                    .child(styled_menu_item_checked(
                        move || checked_item.get(),
                        "从右到左",
                        move || {
                            checked_item.update(|v| *v = !*v);
                            selected_menu.set("rtl");
                        },
                    )),
            )
            .child(
                styled_context_menu()
                    .trigger(view().test_id("ctx-trigger").child(text("Context Target")))
                    .child(styled_menu_item("收藏", || {})),
            )
            .child(text(move || format!("menu:{}", selected_menu.get())))
            .child(svg_icon(icons::STAR_FILLED, 16.0, move || theme().primary))
            .child(svg_icon(icons::ZOOM_IN, 16.0, move || theme().foreground))
    }

    core.mount_root(&Root::of::<V130ControlsApp>());
    let batch = core.commit().unwrap();
    let initial_texts = texts_of(&batch);
    for expected in [
        "书库",
        "4",
        "网格",
        "列表",
        "mode:grid",
        "Action",
        "Sci-Fi",
        "tags:Action|Sci-Fi",
        "Open Popover",
        "Open Menu",
        "Context Target",
    ] {
        assert!(
            initial_texts.iter().any(|t| t == expected),
            "expected `{expected}` in initial texts: {initial_texts:?}"
        );
    }

    // 1. Toggle language -> reactive nav label and search placeholder/a11y label update
    let lang_btn = find_test_id(&batch, "lang-toggle");
    let batch = press_node(&mut core, lang_btn);
    assert!(texts_of(&batch).iter().any(|t| t == "Library"));
    assert!(batch.items.iter().any(|item| match item {
        MountItem::Input { config, .. } => config.placeholder == "Search comics...",
        _ => false,
    }));
    assert!(batch.items.iter().any(|item| match item {
        MountItem::AccessibilityLabel { label, .. } => label.as_deref() == Some("Search comics"),
        _ => false,
    }));

    // 2. Press segmented_text_item ("列表")
    let mut text_parents = BTreeMap::new();
    let mut text_ids = BTreeMap::new();
    let full_batch = {
        // Re-mount cleanly to capture the full tree hierarchy for button/input targeting.
        let mut core2 = setup_core(MemoryStorage::new(), desktop_env(None));
        core2.mount_root(&Root::of::<V130ControlsApp>());
        let init_batch = core2.commit().unwrap();
        for item in &init_batch.items {
            match item {
                MountItem::Insert { parent, child, .. } => {
                    text_parents.insert(*child, *parent);
                }
                MountItem::Text { id, text, .. } => {
                    text_ids.insert(text.text.clone(), *id);
                }
                _ => {}
            }
        }
        (core2, init_batch)
    };
    let (mut core2, init_batch) = full_batch;

    let list_text_id = text_ids["列表"];
    let list_btn_id = text_parents[&list_text_id];
    let batch = press_node(&mut core2, list_btn_id);
    assert!(texts_of(&batch).iter().any(|t| t == "mode:list"));

    // 3. Test tag_input: comma appends unique tag, submit appends tag, duplicate is ignored, close removes chip
    let tag_input_id = init_batch
        .items
        .iter()
        .filter_map(|item| match item {
            MountItem::Input { id, .. } => Some(*id),
            _ => None,
        })
        .nth(1)
        .expect("expected second input (tag_input)");

    core2.input_changed(tag_input_id, " Fantasy , Action , ", 1);
    assert!(core2.component_event(
        tag_input_id,
        EventKind::ChangeText,
        &EventPayload::Text {
            text: " Fantasy , Action , ".into(),
            count: 1,
        },
    ));
    let batch = core2.commit().unwrap();
    assert!(
        texts_of(&batch)
            .iter()
            .any(|t| t == "tags:Action|Sci-Fi|Fantasy"),
        "expected Fantasy added and duplicate Action skipped, got {:?}",
        texts_of(&batch)
    );

    assert!(core2.component_event(
        tag_input_id,
        EventKind::SubmitEditing,
        &EventPayload::Text {
            text: "  Mystery  ".into(),
            count: 2,
        },
    ));
    let batch = core2.commit().unwrap();
    assert!(
        texts_of(&batch)
            .iter()
            .any(|t| t == "tags:Action|Sci-Fi|Fantasy|Mystery"),
        "expected Mystery added on submit, got {:?}",
        texts_of(&batch)
    );

    // Find remove button for "Sci-Fi" chip
    let remove_scifi_btn = init_batch
        .items
        .iter()
        .find_map(|item| match item {
            MountItem::ViewProps { id, props }
                if props.accessibility.label.as_deref() == Some("移除标签 Sci-Fi") =>
            {
                Some(*id)
            }
            _ => None,
        })
        .expect("expected remove chip button for Sci-Fi");
    let batch = press_node(&mut core2, remove_scifi_btn);
    assert!(
        texts_of(&batch)
            .iter()
            .any(|t| t == "tags:Action|Fantasy|Mystery"),
        "expected Sci-Fi removed, got {:?}",
        texts_of(&batch)
    );

    // 4. Open styled_popover and styled_menu
    let popover_trigger = find_test_id(&init_batch, "popover-trigger");
    let batch = press_node(&mut core2, popover_trigger);
    assert!(
        texts_of(&batch).iter().any(|t| t == "Popover Content"),
        "expected popover content when opened, got {:?}",
        texts_of(&batch)
    );

    let menu_trigger = find_test_id(&init_batch, "menu-trigger");
    let batch = press_node(&mut core2, menu_trigger);
    let menu_texts = texts_of(&batch);
    assert!(menu_texts.iter().any(|t| t == "重命名"));
    assert!(menu_texts.iter().any(|t| t == "从右到左"));

    let rtl_item_id = batch
        .items
        .iter()
        .find_map(|item| match item {
            MountItem::ViewProps { id, props }
                if props.accessibility.role == AccessibilityRole::MenuItemCheckbox =>
            {
                Some(*id)
            }
            _ => None,
        })
        .expect("expected checkable menu item");
    let batch = press_node(&mut core2, rtl_item_id);
    assert!(texts_of(&batch).iter().any(|t| t == "menu:rtl"));
}

#[test]
fn v140_icons_render_and_quit_cleanup_hooks_fire_on_quit() {
    thread_local! {
        static QUIT_EVENTS: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    }
    QUIT_EVENTS.with(|ev| ev.borrow_mut().clear());

    let v140_icons = [
        ("USERS", icons::USERS),
        ("USER", icons::USER),
        ("BOT", icons::BOT),
        ("KEY", icons::KEY),
        ("SERVER", icons::SERVER),
        ("SHIELD", icons::SHIELD),
        ("WIFI", icons::WIFI),
        ("GAMEPAD", icons::GAMEPAD),
        ("FILE_CODE", icons::FILE_CODE),
        ("PIN", icons::PIN),
        ("LOG_OUT", icons::LOG_OUT),
        ("CPU", icons::CPU),
        ("ROTATE_CW", icons::ROTATE_CW),
    ];
    for (name, svg_src) in v140_icons {
        assert!(svg_src.contains(r#"viewBox="0 0 24 24""#), "{name}");
        assert!(svg_src.contains(r#"fill="none""#), "{name}");
        assert!(svg_src.contains(r#"stroke="currentColor""#), "{name}");
        assert!(svg_src.contains(r#"stroke-width="1.9""#), "{name}");
        assert!(svg_src.contains(r#"stroke-linecap="round""#), "{name}");
        assert!(svg_src.contains(r#"stroke-linejoin="round""#), "{name}");
    }

    let storage = MemoryStorage::new();
    let mut core = setup_core(storage, desktop_env(None));

    #[component]
    fn V140IconsAndQuitApp() -> impl IntoElement {
        register_quit_cleanup(|| {
            QUIT_EVENTS.with(|ev| ev.borrow_mut().push("sync_cleanup"));
        });
        on_app_quit(|| {
            QUIT_EVENTS.with(|ev| ev.borrow_mut().push("async_quit"));
            std::future::ready(())
        });

        view()
            .flex_1()
            .flex_row()
            .child(svg_icon(icons::USERS, 16.0, move || theme().foreground))
            .child(svg_icon(icons::USER, 16.0, move || theme().foreground))
            .child(svg_icon(icons::BOT, 16.0, move || theme().foreground))
            .child(svg_icon(icons::KEY, 16.0, move || theme().foreground))
            .child(svg_icon(icons::SERVER, 16.0, move || theme().foreground))
            .child(svg_icon(icons::SHIELD, 16.0, move || theme().foreground))
            .child(svg_icon(icons::WIFI, 16.0, move || theme().foreground))
            .child(svg_icon(icons::GAMEPAD, 16.0, move || theme().foreground))
            .child(svg_icon(icons::FILE_CODE, 16.0, move || theme().foreground))
            .child(svg_icon(icons::PIN, 16.0, move || theme().foreground))
            .child(svg_icon(icons::LOG_OUT, 16.0, move || theme().foreground))
            .child(svg_icon(icons::CPU, 16.0, move || theme().foreground))
            .child(svg_icon(icons::ROTATE_CW, 16.0, move || theme().foreground))
    }

    core.mount_root(&Root::of::<V140IconsAndQuitApp>());
    let _ = core.commit().unwrap();
    assert!(QUIT_EVENTS.with(|ev| ev.borrow().is_empty()));

    let _ = core.start_quit();
    QUIT_EVENTS.with(|ev| {
        let events = ev.borrow();
        assert!(events.contains(&"sync_cleanup"), "got {events:?}");
        assert!(events.contains(&"async_quit"), "got {events:?}");
    });
}

#[test]
fn desktop_window_silent_launch_starts_hidden_and_restores_on_reopen_or_tray() {
    let saved = make_placement(100.0, 80.0, 1024.0, 680.0);
    let saved_json = serde_json::to_string(&saved).unwrap();
    let key = "silent.window.placement.v1";
    let storage = MemoryStorage::seeded([(key, saved_json.clone())]);

    let mut core = setup_core(storage.clone(), desktop_env(None));

    #[component]
    fn SilentLaunchApp() -> impl IntoElement {
        set_silent_launch_for_test(true);
        desktop_window("SilentApp", 820.0, 540.0, 48.0, || {
            let win = current_window();
            remember_window_placement_with_key(
                win.clone(),
                "silent.window.placement.v1",
                820.0,
                540.0,
            );
            bind_close_handler(win.clone(), || CloseBehavior::Tray, || {});
            view().flex_1().child(
                view()
                    .test_id("tray-restore")
                    .on_press(move || restore_and_focus_window(&win)),
            )
        })
    }

    core.mount_root(&Root::of::<SilentLaunchApp>());
    let batch = core.commit().unwrap();
    let win_id = open_window_id(&batch, "main");
    let cmds: Vec<_> = window_commands(&batch, win_id)
        .into_iter()
        .cloned()
        .collect();
    assert!(
        cmds.iter()
            .any(|c| matches!(c, DesktopCommand::OpenWindow(_))),
        "expected OpenWindow, got {cmds:?}"
    );
    assert!(
        cmds.iter()
            .any(|c| matches!(c, DesktopCommand::Request(WindowRequest::Hide))),
        "expected WindowRequest::Hide on silent launch, got {cmds:?}"
    );
    assert!(
        cmds.iter().any(
            |c| matches!(c, DesktopCommand::Request(WindowRequest::SetPlacement(p)) if *p == saved)
        ),
        "expected SetPlacement alongside Hide on silent launch, got {cmds:?}"
    );

    // Hidden state reported by platform must not overwrite saved placement.
    let hidden_state =
        make_window_state(make_placement(0.0, 0.0, 960.0, 640.0), false, false, false);
    send_window_state(&mut core, win_id, hidden_state);
    let _ = core.commit();
    assert_eq!(storage.get(key).as_deref(), Some(saved_json.as_str()));

    // Single-instance reopen restores, shows, and focuses the window.
    core.reopened();
    let batch = core.commit().unwrap();
    let reqs: Vec<WindowRequest> = window_commands(&batch, win_id)
        .into_iter()
        .filter_map(|cmd| match cmd {
            DesktopCommand::Request(req) => Some(req.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(
        reqs,
        vec![
            WindowRequest::Restore,
            WindowRequest::Show,
            WindowRequest::Focus
        ]
    );

    // Tray click restore_and_focus_window also restores, shows, and focuses.
    let mut core_tray = setup_core(MemoryStorage::new(), desktop_env(None));
    core_tray.mount_root(&Root::of::<SilentLaunchApp>());
    let init_batch = core_tray.commit().unwrap();
    let tray_win_id = open_window_id(&init_batch, "main");
    let tray_btn = find_test_id(&init_batch, "tray-restore");
    let tray_batch = press_node(&mut core_tray, tray_btn);
    let tray_reqs: Vec<WindowRequest> = window_commands(&tray_batch, tray_win_id)
        .into_iter()
        .filter_map(|cmd| match cmd {
            DesktopCommand::Request(req) => Some(req.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(
        tray_reqs,
        vec![
            WindowRequest::Restore,
            WindowRequest::Show,
            WindowRequest::Focus
        ]
    );

    // Normal launch (and explicit start_hidden(false) overriding test signal) does not emit Hide.
    #[component]
    fn ExplicitVisibleApp() -> impl IntoElement {
        set_silent_launch_for_test(true);
        desktop_window_with_options(
            "VisibleApp",
            DesktopWindowOptions::new(820.0, 540.0, 48.0).start_hidden(false),
            || view().flex_1(),
        )
    }

    let mut core_visible = setup_core(MemoryStorage::new(), desktop_env(None));
    core_visible.mount_root(&Root::of::<ExplicitVisibleApp>());
    let visible_batch = core_visible.commit().unwrap();
    let visible_win_id = open_window_id(&visible_batch, "main");
    assert!(
        !window_commands(&visible_batch, visible_win_id)
            .iter()
            .any(|c| matches!(c, DesktopCommand::Request(WindowRequest::Hide))),
        "start_hidden(false) must not emit WindowRequest::Hide"
    );
}

#[test]
fn bento_i18n_switches_about_dialog_shell_controls_and_ui_live() {
    fn dummy_mark(_size: f32) -> AnyElement {
        view().into_element()
    }

    const TEST_META: AppMeta = AppMeta {
        name: "Mango",
        version: "1.0.0",
        tagline: "轻量高性能原生本地漫画阅读器",
        github_repo: "Summe-rsnow/Mango",
        license: "Apache-2.0",
        brand_mark: dummy_mark,
    };

    let storage = MemoryStorage::new();
    let mut core = setup_core(storage, desktop_env(None));

    #[component]
    fn I18nApp() -> impl IntoElement {
        init_autostart_for_test(false);
        let confirm_open = signal(false);
        let query = signal("naruto".to_owned());
        let tags = signal(vec!["Tag1".to_owned()]);
        let theme_mode = signal(ThemeMode::System);
        let notices = NoticeCenter::global();

        desktop_window("Mango", 900.0, 600.0, 48.0, move || {
            let win = current_window();
            effect(move || {
                set_tray(tray().menu([
                    autostart_tray_item(),
                    close_behavior_submenu(CloseBehavior::Tray, |_| {}),
                ]));
            });
            view()
                .flex_1()
                .child(title_bar_shell(
                    48.0,
                    title_bar_brand_clickable(TEST_META, || {}),
                    view(),
                    title_bar_right_with_theme(
                        view()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(title_bar_autostart_toggle())
                            .child(about_icon_button(
                                TEST_META,
                                || Some("1.5.0".to_owned()),
                                || {},
                            )),
                        move || theme_mode.get(),
                        move |next| theme_mode.set(next),
                    ),
                ))
                .child(
                    view()
                        .test_id("set-en")
                        .on_press(|| set_bento_locale(BentoLocale::EnUs)),
                )
                .child(
                    view()
                        .test_id("set-zh")
                        .on_press(|| set_bento_locale(BentoLocale::ZhCn)),
                )
                .child(
                    view()
                        .test_id("toggle-autostart")
                        .on_press(|| set_autostart_enabled(true)),
                )
                .child(
                    view()
                        .test_id("open-close-confirm")
                        .on_press(move || confirm_open.set(true)),
                )
                .child(search_input_reactive(
                    move || query.get(),
                    "Search",
                    "Search",
                    move |v| query.set(v.to_owned()),
                    move || query.set(String::new()),
                ))
                .child(tag_input(
                    move || tags.get(),
                    "Tags",
                    move |next| tags.set(next),
                ))
                .child(hotkey_editor(
                    HotkeyBinding::default,
                    || HotkeyStatus::Disabled,
                    |_| {},
                ))
                .child(notice_toast(
                    move || notices.current().map(|n| n.text).unwrap_or_default(),
                    || theme().foreground,
                    || {},
                ))
                .child(about_dialog_with_tagline(
                    TEST_META,
                    move || {
                        if bento_locale() == BentoLocale::EnUs {
                            "A lightweight native local comic reader"
                        } else {
                            TEST_META.tagline
                        }
                    },
                    || UpdateStatus::Idle,
                    || {},
                    || {},
                ))
                .child(when(
                    move || confirm_open.get(),
                    move || confirm_close_dialog(confirm_open, win.clone(), "Mango", |_| {}),
                ))
        })
    }

    core.mount_root(&Root::of::<I18nApp>());
    let init_batch = core.commit().unwrap();
    let initial_texts = texts_of(&init_batch);
    for expected in [
        "轻量高性能原生本地漫画阅读器",
        "当前版本",
        "检测更新",
        "开机自启",
        "启用全局快捷键",
        "预设",
        "应用",
        "关闭",
    ] {
        assert!(
            initial_texts.iter().any(|t| t == expected),
            "expected `{expected}` in initial ZhCn texts: {initial_texts:?}"
        );
    }

    let a11y_labels_of = |batch: &MountBatch| -> Vec<String> {
        batch
            .items
            .iter()
            .filter_map(|item| match item {
                MountItem::AccessibilityLabel {
                    label: Some(label), ..
                } => Some(label.to_string()),
                MountItem::ViewProps { props, .. } => {
                    props.accessibility.label.as_deref().map(str::to_owned)
                }
                _ => None,
            })
            .collect()
    };
    let initial_a11y = a11y_labels_of(&init_batch);
    for expected in [
        "关于 Mango",
        "关于",
        "清空搜索",
        "移除标签 Tag1",
        "关闭提示",
    ] {
        assert!(
            initial_a11y.iter().any(|l| l == expected),
            "expected a11y label `{expected}` in initial ZhCn labels: {initial_a11y:?}"
        );
    }

    // Switch Bento locale to English live while everything is mounted.
    let set_en_btn = find_test_id(&init_batch, "set-en");
    let en_batch = press_node(&mut core, set_en_btn);
    let en_texts = texts_of(&en_batch);
    for expected in [
        "A lightweight native local comic reader",
        "Version",
        "License",
        "Repository",
        "Updates",
        "Check for updates",
        "Open GitHub Releases",
        "Close",
        "Launch at login",
        "Enable global shortcut",
        "Presets",
        "Apply",
    ] {
        assert!(
            en_texts.iter().any(|t| t == expected),
            "expected `{expected}` in EnUs texts: {en_texts:?}"
        );
    }
    let en_a11y = a11y_labels_of(&en_batch);
    for expected in [
        "About Mango",
        "About",
        "Clear search",
        "Remove tag Tag1",
        "Dismiss notice",
        "System",
        "Light",
        "Dark",
    ] {
        assert!(
            en_a11y.iter().any(|l| l == expected),
            "expected a11y label `{expected}` in EnUs labels: {en_a11y:?}"
        );
    }

    // Toggle autostart in EnUs -> toast message is in English.
    let toggle_btn = find_test_id(&init_batch, "toggle-autostart");
    let toast_batch = press_node(&mut core, toggle_btn);
    assert!(
        texts_of(&toast_batch)
            .iter()
            .any(|t| t == "Launch at login enabled"),
        "expected English autostart toast, got {:?}",
        texts_of(&toast_batch)
    );

    // Open confirm_close_dialog in EnUs -> dialog copy is in English.
    let open_confirm_btn = find_test_id(&init_batch, "open-close-confirm");
    let confirm_batch = press_node(&mut core, open_confirm_btn);
    let confirm_texts = texts_of(&confirm_batch);
    for expected in [
        "Close Mango",
        "Minimize to tray",
        "Exit application",
        "Don't ask again (changeable in the tray menu)",
        "Cancel",
        "Confirm",
    ] {
        assert!(
            confirm_texts.iter().any(|t| t == expected),
            "expected `{expected}` in EnUs close dialog: {confirm_texts:?}"
        );
    }

    // Verify tray menu items reactively switched to English as well.
    let tray_labels_of = |batch: &MountBatch| -> Vec<String> {
        fn collect_menu(items: &[nsh_core::desktop::MenuItem], out: &mut Vec<String>) {
            for item in items {
                match item {
                    nsh_core::desktop::MenuItem::Action(action) => out.push(action.label.clone()),
                    nsh_core::desktop::MenuItem::Submenu { label, items, .. } => {
                        out.push(label.clone());
                        collect_menu(items, out);
                    }
                    nsh_core::desktop::MenuItem::Separator => {}
                }
            }
        }
        let mut out = Vec::new();
        for cmd in desktop_commands(batch) {
            if let DesktopCommand::SetTray(Some(tray_opts)) = cmd {
                collect_menu(&tray_opts.menu, &mut out);
            }
        }
        out
    };
    assert!(
        tray_labels_of(&init_batch)
            .iter()
            .any(|l| l == "点击关闭按钮时"),
        "expected ZhCn tray submenu, got {:?}",
        tray_labels_of(&init_batch)
    );
    let en_tray = tray_labels_of(&en_batch);
    for expected in [
        "Launch at login",
        "When closing",
        "Ask every time",
        "Minimize to tray",
        "Exit application",
    ] {
        assert!(
            en_tray.iter().any(|l| l == expected),
            "expected `{expected}` in EnUs tray menu: {en_tray:?}"
        );
    }

    // Switch back to Chinese live -> verified via set-zh button.
    let set_zh_btn = find_test_id(&init_batch, "set-zh");
    let zh_batch = press_node(&mut core, set_zh_btn);
    assert!(texts_of(&zh_batch).iter().any(|t| t == "当前版本"));
    assert!(
        tray_labels_of(&zh_batch)
            .iter()
            .any(|l| l == "点击关闭按钮时")
    );
}

fn find_modal_id(batch: &MountBatch) -> NodeId {
    batch
        .items
        .iter()
        .find_map(|item| match item {
            MountItem::Create {
                id,
                kind: ViewKind::Modal,
            } => Some(*id),
            _ => None,
        })
        .expect("expected Modal node in mount batch")
}

fn find_a11y_label(batch: &MountBatch, expected: &str) -> NodeId {
    batch
        .items
        .iter()
        .find_map(|item| match item {
            MountItem::ViewProps { id, props }
                if props.accessibility.label.as_deref() == Some(expected) =>
            {
                Some(*id)
            }
            MountItem::AccessibilityLabel {
                id,
                label: Some(label),
            } if label.as_ref() == expected => Some(*id),
            _ => None,
        })
        .unwrap_or_else(|| panic!("missing node with accessibility_label `{expected}`"))
}

fn parent_map(batch: &MountBatch) -> BTreeMap<NodeId, NodeId> {
    let mut parents = BTreeMap::new();
    for item in &batch.items {
        if let MountItem::Insert { parent, child, .. } = item {
            parents.insert(*child, *parent);
        }
    }
    parents
}

fn text_node_id(batch: &MountBatch, needle: &str) -> NodeId {
    batch
        .items
        .iter()
        .find_map(|item| match item {
            MountItem::Text { id, text, .. } if text.text == needle => Some(*id),
            _ => None,
        })
        .unwrap_or_else(|| panic!("missing text node `{needle}`"))
}

#[test]
fn action_sheet_and_modal_dialogs_respect_reduce_motion_and_escape_cancel() {
    let mut env = desktop_env(None);
    env.reduce_motion = true;
    let mut core = setup_core(MemoryStorage::new(), env);

    #[component]
    fn OverlayApp() -> impl IntoElement {
        let sheet_open = signal(false);
        let confirm_open = signal(false);
        let progress_open = signal(false);
        let modal_open = signal(false);
        let log = signal(String::new());

        view()
            .flex_1()
            .child(
                view()
                    .test_id("open-sheet")
                    .on_press(move || sheet_open.set(true)),
            )
            .child(
                view()
                    .test_id("open-confirm")
                    .on_press(move || confirm_open.set(true)),
            )
            .child(
                view()
                    .test_id("open-progress")
                    .on_press(move || progress_open.set(true)),
            )
            .child(
                view()
                    .test_id("open-modal")
                    .on_press(move || modal_open.set(true)),
            )
            .child(text(move || format!("log:{}", log.get())))
            .child(when(
                move || sheet_open.get(),
                move || {
                    action_sheet(
                        "Chapter Actions",
                        Some("Vol 1".into()),
                        vec![
                            ActionSheetItem::new("Download", move || {
                                log.set("download".to_owned())
                            })
                            .with_icon(icons::DOWNLOAD)
                            .with_tone(ActionSheetTone::Primary),
                            ActionSheetItem::new("Delete", move || log.set("delete".to_owned()))
                                .with_tone(ActionSheetTone::Destructive),
                        ],
                        move || sheet_open.set(false),
                    )
                },
            ))
            .child(when(
                move || confirm_open.get(),
                move || {
                    confirm_dialog(
                        420.0,
                        true,
                        "Delete library?",
                        "This removes local metadata.",
                        Some(text("Extra slot").into_element()),
                        "Cancel",
                        "Confirm",
                        ButtonKind::Destructive,
                        move || {
                            log.set("cancelled".to_owned());
                            confirm_open.set(false);
                        },
                        move || {
                            log.set("confirmed".to_owned());
                            confirm_open.set(false);
                        },
                    )
                },
            ))
            .child(when(
                move || progress_open.get(),
                move || progress_modal_dialog(360.0, text("Importing...")),
            ))
            .child(when(
                move || modal_open.get(),
                move || modal_dialog(360.0, move || modal_open.set(false), text("Plain modal")),
            ))
    }

    core.mount_root(&Root::of::<OverlayApp>());
    let init = core.commit().unwrap();

    // Open action_sheet with reduce_motion = true and dismiss via Escape (RequestClose on Modal).
    let open_sheet_btn = find_test_id(&init, "open-sheet");
    let sheet_batch = press_node(&mut core, open_sheet_btn);
    let sheet_texts = texts_of(&sheet_batch);
    assert!(sheet_texts.iter().any(|t| t == "Chapter Actions"));
    assert!(sheet_texts.iter().any(|t| t == "Vol 1"));
    assert!(sheet_texts.iter().any(|t| t == "Download"));
    assert!(sheet_texts.iter().any(|t| t == "Delete"));

    let sheet_modal = find_modal_id(&sheet_batch);
    assert!(core.component_event(sheet_modal, EventKind::RequestClose, &EventPayload::None));
    core.run_component_tasks();
    let closed_batch = core.commit().unwrap();
    assert!(
        !texts_of(&closed_batch)
            .iter()
            .any(|t| t == "Chapter Actions"),
        "expected action_sheet to close on Escape/RequestClose"
    );

    // Re-open action_sheet and press Download item -> closes sheet and runs callback.
    let sheet_batch2 = press_node(&mut core, open_sheet_btn);
    let parents = parent_map(&sheet_batch2);
    let dl_text = text_node_id(&sheet_batch2, "Download");
    let dl_btn = parents[&dl_text];
    let after_dl = press_node(&mut core, dl_btn);
    assert!(texts_of(&after_dl).iter().any(|t| t == "log:download"));

    // Open confirm_dialog, verify extra slot, and press Confirm.
    let open_confirm_btn = find_test_id(&init, "open-confirm");
    let confirm_batch = press_node(&mut core, open_confirm_btn);
    let confirm_texts = texts_of(&confirm_batch);
    assert!(confirm_texts.iter().any(|t| t == "Delete library?"));
    assert!(confirm_texts.iter().any(|t| t == "Extra slot"));
    let confirm_parents = parent_map(&confirm_batch);
    let confirm_text = text_node_id(&confirm_batch, "Confirm");
    let confirm_btn = confirm_parents[&confirm_text];
    let after_confirm = press_node(&mut core, confirm_btn);
    assert!(
        texts_of(&after_confirm)
            .iter()
            .any(|t| t == "log:confirmed")
    );

    // progress_modal_dialog & modal_dialog under reduce_motion = true render cleanly.
    let prog_batch = press_node(&mut core, find_test_id(&init, "open-progress"));
    assert!(texts_of(&prog_batch).iter().any(|t| t == "Importing..."));

    let modal_batch = press_node(&mut core, find_test_id(&init, "open-modal"));
    assert!(texts_of(&modal_batch).iter().any(|t| t == "Plain modal"));
}

#[test]
fn async_state_shell_form_field_skeletons_and_bottom_nav_render_and_transition() {
    let mut core = setup_core(MemoryStorage::new(), desktop_env(None));

    #[component]
    fn LayoutAndNavApp() -> impl IntoElement {
        let phase = signal(0_u8); // 0 = loading, 1 = error, 2 = ready
        let tab = signal(0_u8);

        view()
            .flex_1()
            .child(view().test_id("to-error").on_press(move || phase.set(1)))
            .child(async_state_shell(
                move || phase.get() == 0,
                move || (phase.get() == 1).then(|| "Network error".to_owned()),
                move || phase.set(2),
                move || {
                    view()
                        .gap_2()
                        .child(text("Ready Content"))
                        .child(form_field(
                            "Title",
                            text_field(|| "Sample".to_owned(), "Enter title", |_| {}),
                        ))
                        .child(skeleton_block(120.0, 80.0, 8.0))
                        .child(skeleton_bar(200.0, 14.0))
                },
            ))
            .child(
                view()
                    .flex_row()
                    .child(bottom_nav_item(
                        move || tab.get() == 0,
                        icons::BOOK_OPEN,
                        "Library",
                        || Some(5),
                        move || tab.set(0),
                    ))
                    .child(bottom_nav_item(
                        move || tab.get() == 1,
                        icons::DOWNLOAD,
                        "Downloads",
                        || Some(120),
                        move || tab.set(1),
                    )),
            )
            .child(text(move || format!("tab:{}", tab.get())))
    }

    core.mount_root(&Root::of::<LayoutAndNavApp>());
    let init = core.commit().unwrap();
    let init_texts = texts_of(&init);
    assert!(init_texts.iter().any(|t| t == "正在加载..."));
    assert!(init_texts.iter().any(|t| t == "5"));
    assert!(init_texts.iter().any(|t| t == "99+"));
    assert!(init_texts.iter().any(|t| t == "tab:0"));

    // Switch bottom nav tab via a11y label.
    let downloads_btn = find_a11y_label(&init, "Downloads");
    let tab_batch = press_node(&mut core, downloads_btn);
    assert!(texts_of(&tab_batch).iter().any(|t| t == "tab:1"));

    // Transition async_state_shell to error state and press Retry -> ready state.
    let err_batch = press_node(&mut core, find_test_id(&init, "to-error"));
    assert!(texts_of(&err_batch).iter().any(|t| t == "Network error"));
    let parents = parent_map(&err_batch);
    let retry_text = text_node_id(&err_batch, "重试");
    let retry_btn = parents[&retry_text];
    let ready_batch = press_node(&mut core, retry_btn);
    let ready_texts = texts_of(&ready_batch);
    assert!(ready_texts.iter().any(|t| t == "Ready Content"));
    assert!(ready_texts.iter().any(|t| t == "Title"));
}

#[test]
fn slider_and_search_input_with_submit_dispatch_events() {
    let mut core = setup_core(MemoryStorage::new(), desktop_env(None));

    #[component]
    fn InputControlsApp() -> impl IntoElement {
        let volume = signal(20.0_f64);
        let committed = signal(20.0_f64);
        let query = signal(String::new());
        let submitted = signal(String::new());

        view()
            .flex_1()
            .child(slider(
                move || volume.get(),
                0.0,
                100.0,
                5.0,
                "Volume",
                move |v| volume.set(v),
                move |v| committed.set(v),
            ))
            .child(text(move || {
                format!("vol:{}:{}", volume.get(), committed.get())
            }))
            .child(search_input_with_submit(
                move || query.get(),
                "Search packages",
                "Package search",
                move |v| query.set(v.to_owned()),
                move |v| submitted.set(v.to_owned()),
                move || query.set(String::new()),
            ))
            .child(text(move || {
                format!("search:{}:{}", query.get(), submitted.get())
            }))
    }

    core.mount_root(&Root::of::<InputControlsApp>());
    let init = core.commit().unwrap();
    assert!(texts_of(&init).iter().any(|t| t == "vol:20:20"));

    // Drive slider via AccessibilityAction("increment").
    let thumb_id = init
        .items
        .iter()
        .find_map(|item| match item {
            MountItem::ViewProps { id, props }
                if props.accessibility.role == AccessibilityRole::Adjustable =>
            {
                Some(*id)
            }
            _ => None,
        })
        .expect("expected Adjustable slider thumb");
    assert!(core.component_event(
        thumb_id,
        EventKind::AccessibilityAction,
        &EventPayload::Map(vec![("actionName", PayloadValue::Str("increment".into()))]),
    ));
    let after_slider = core.commit().unwrap();
    assert!(
        texts_of(&after_slider).iter().any(|t| t == "vol:25:25"),
        "expected slider increment to update vol to 25, got {:?}",
        texts_of(&after_slider)
    );

    // Drive search_input_with_submit: type, submit, then clear.
    let search_id = init
        .items
        .iter()
        .find_map(|item| match item {
            MountItem::Input { id, .. } => Some(*id),
            _ => None,
        })
        .expect("expected search Input node");

    core.input_changed(search_id, "rust", 1);
    assert!(core.component_event(
        search_id,
        EventKind::ChangeText,
        &EventPayload::Text {
            text: "rust".into(),
            count: 1,
        },
    ));
    let typed_batch = core.commit().unwrap();
    assert!(texts_of(&typed_batch).iter().any(|t| t == "search:rust:"));

    assert!(core.component_event(
        search_id,
        EventKind::SubmitEditing,
        &EventPayload::Text {
            text: "rust".into(),
            count: 2,
        },
    ));
    let submitted_batch = core.commit().unwrap();
    assert!(
        texts_of(&submitted_batch)
            .iter()
            .any(|t| t == "search:rust:rust")
    );

    let clear_btn = find_a11y_label(&typed_batch, "清空搜索");
    let cleared_batch = press_node(&mut core, clear_btn);
    assert!(texts_of(&cleared_batch).iter().any(|t| t == "search::rust"));
}

#[test]
fn settings_primitives_and_accent_theme_work_end_to_end() {
    let mut core = setup_core(MemoryStorage::new(), desktop_env(None));

    #[component]
    fn SettingsPrimitivesApp() -> impl IntoElement {
        let close_behavior = signal(CloseBehavior::Ask);
        let accent = signal("default".to_owned());
        let notices = NoticeCenter::global();

        view()
            .flex_1()
            .child(
                view()
                    .test_id("locale-en")
                    .on_press(|| set_bento_locale(BentoLocale::EnUs)),
            )
            .child(view().test_id("reset-accent-direct").on_press(move || {
                apply_accent_theme(DEFAULT_THEME_JSON, "sakura").expect("apply sakura");
                apply_accent_theme(DEFAULT_THEME_JSON, "default").expect("reset default");
                accent.set("default".to_owned());
            }))
            .child(section_title_with_icon(icons::SETTINGS, "General"))
            .child(setting_row(
                "Close behavior",
                "Action when clicking close",
                close_behavior_selector(
                    move || close_behavior.get(),
                    move |b| close_behavior.set(b),
                ),
            ))
            .child(close_behavior_radio_group(
                move || close_behavior.get(),
                move |b| close_behavior.set(b),
            ))
            .child(accent_color_picker(
                move || accent.get(),
                Some(theme().primary),
                move |next| {
                    accent.set(next.clone());
                    let _ = apply_accent_theme(DEFAULT_THEME_JSON, &next);
                },
            ))
            .child(text(move || {
                format!("state:{}:{}", close_behavior.get().as_key(), accent.get())
            }))
            .child(notices.overlay(|| true))
    }

    core.mount_root(&Root::of::<SettingsPrimitivesApp>());
    let init = core.commit().unwrap();
    assert!(texts_of(&init).iter().any(|t| t == "state:ask:default"));

    // Select CloseBehavior::Tray in close_behavior_selector.
    let parents = parent_map(&init);
    let tray_text = text_node_id(&init, "最小化到托盘");
    let after_tray = press_node(&mut core, parents[&tray_text]);
    assert!(
        texts_of(&after_tray)
            .iter()
            .any(|t| t == "state:tray:default")
    );

    // Switch locale to English -> accent chips and close options update live.
    let en_batch = press_node(&mut core, find_test_id(&init, "locale-en"));
    let en_texts = texts_of(&en_batch);
    assert!(en_texts.iter().any(|t| t == "Minimize to tray"));
    assert!(en_texts.iter().any(|t| t == "Default"));
    assert!(en_texts.iter().any(|t| t == "Apply"));

    // Select Sakura preset chip.
    let sakura_btn = find_a11y_label(&en_batch, "Sakura");
    let after_sakura = press_node(&mut core, sakura_btn);
    assert!(
        texts_of(&after_sakura)
            .iter()
            .any(|t| t == "state:tray:sakura")
    );

    // Enter invalid hex -> inline error + notice toast appear.
    let hex_input = init
        .items
        .iter()
        .find_map(|item| match item {
            MountItem::Input { id, .. } => Some(*id),
            _ => None,
        })
        .expect("expected custom hex input");
    core.input_changed(hex_input, "badhex", 1);
    assert!(core.component_event(
        hex_input,
        EventKind::ChangeText,
        &EventPayload::Text {
            text: "badhex".into(),
            count: 1,
        },
    ));
    let _ = core.commit();

    let apply_text = text_node_id(&en_batch, "Apply");
    let apply_btn = parents[&apply_text];
    let invalid_batch = press_node(&mut core, apply_btn);
    assert!(
        texts_of(&invalid_batch)
            .iter()
            .any(|t| t == "Please enter a valid 6-digit hex color (e.g. #16803c)")
    );

    // Enter valid hex with mixed case & spaces -> normalized to lowercase `#ff8800`.
    core.input_changed(hex_input, " #FF8800 ", 2);
    assert!(core.component_event(
        hex_input,
        EventKind::ChangeText,
        &EventPayload::Text {
            text: " #FF8800 ".into(),
            count: 2,
        },
    ));
    let _ = core.commit();
    let valid_batch = press_node(&mut core, apply_btn);
    assert!(
        texts_of(&valid_batch)
            .iter()
            .any(|t| t == "state:tray:#ff8800")
    );

    // Direct `apply_accent_theme` inside engine/UI thread transitions cleanly back to default.
    let reset_batch = press_node(&mut core, find_test_id(&init, "reset-accent-direct"));
    assert!(
        texts_of(&reset_batch)
            .iter()
            .any(|t| t == "state:tray:default")
    );
}

#[test]
fn updater_and_notifications_helpers_enforce_guards_and_never_panic() {
    fn dummy_mark(_size: f32) -> AnyElement {
        view().into_element()
    }
    const META: AppMeta = AppMeta {
        name: "BentoProbe",
        version: "1.11.0",
        tagline: "Probe",
        github_repo: "Summe-rsnow/Bento",
        license: "Apache-2.0",
        brand_mark: dummy_mark,
    };

    let mut core = setup_core(MemoryStorage::new(), desktop_env(None));

    #[component]
    fn UpdaterAndNotifyApp() -> impl IntoElement {
        let status = signal(UpdateStatus::Idle);
        let guard_result = signal("none".to_owned());

        view()
            .flex_1()
            .child(view().test_id("check-when-checking").on_press(move || {
                let started = run_update_check(META, None, || true, move |s| status.set(s));
                guard_result.set(format!("guard:{started}"));
            }))
            .child(view().test_id("trigger-check").on_press(move || {
                let started = trigger_update_check(status, META, None);
                let second = trigger_update_check(status, META, None);
                guard_result.set(format!("trigger:{started}:{second}"));
            }))
            .child(view().test_id("fire-notifications").on_press(|| {
                notify("bento-test", "Title", "Body", false);
                notify_progress("bento-prog", "Downloading", "50%", false);
                dismiss_notification("bento-prog");
                set_app_badge(3);
                set_app_badge(0);
            }))
            .child(text(move || guard_result.get()))
            .child(text(move || {
                if matches!(status.get(), UpdateStatus::Checking) {
                    "status:checking".to_owned()
                } else {
                    "status:other".to_owned()
                }
            }))
    }

    core.mount_root(&Root::of::<UpdaterAndNotifyApp>());
    let init = core.commit().unwrap();
    assert!(texts_of(&init).iter().any(|t| t == "status:other"));

    // `run_update_check` returns false when `is_checking()` is true.
    let guard_batch = press_node(&mut core, find_test_id(&init, "check-when-checking"));
    assert!(texts_of(&guard_batch).iter().any(|t| t == "guard:false"));
    assert!(
        !texts_of(&guard_batch)
            .iter()
            .any(|t| t == "status:checking")
    );

    // `trigger_update_check` transitions Idle -> Checking and skips immediate second call.
    let trigger_batch = press_node(&mut core, find_test_id(&init, "trigger-check"));
    assert!(
        texts_of(&trigger_batch)
            .iter()
            .any(|t| t == "trigger:true:false")
    );
    assert!(
        texts_of(&trigger_batch)
            .iter()
            .any(|t| t == "status:checking")
    );

    // Notifications degrade gracefully in headless runtime.
    let _ = press_node(&mut core, find_test_id(&init, "fire-notifications"));
}

#[test]
fn mobile_shell_primitives_render_handle_badges_reduce_motion_and_notice_overlay() {
    let mut env = desktop_env(None);
    env.reduce_motion = true;
    let mut core = setup_core(MemoryStorage::new(), env);

    #[component]
    fn MobileShellPrimitivesApp() -> impl IntoElement {
        let search_open = signal(false);
        let refresh_busy = signal(false);
        let dock_visible = signal(true);
        let overlay_visible = signal(true);
        let active_tab = signal(0_u8);
        let notices = NoticeCenter::global();

        view()
            .flex_1()
            .relative()
            .child(mobile_top_bar_with_below(
                text("Library"),
                [
                    mobile_touch_icon(
                        icons::REFRESH,
                        move || {
                            if refresh_busy.get() {
                                SharedString::from("Refreshing")
                            } else {
                                SharedString::from("Refresh")
                            }
                        },
                        move || refresh_busy.get(),
                        move || refresh_busy.update(|b| *b = !*b),
                    )
                    .into_element(),
                    mobile_touch_icon(
                        icons::SEARCH,
                        "Search",
                        move || search_open.get(),
                        move || search_open.update(|v| *v = !*v),
                    )
                    .into_element(),
                ],
                when(move || search_open.get(), || text("SearchBarRow")),
            ))
            .child(mobile_top_bar(
                text("SimpleHeader"),
                mobile_touch_icon(icons::SETTINGS, "HeaderSettings", || false, || {}),
            ))
            .child(
                view()
                    .test_id("toggle-dock")
                    .on_press(move || dock_visible.update(|v| *v = !*v)),
            )
            .child(
                view()
                    .test_id("emit-notice")
                    .on_press(move || notices.notify_info("Saved page")),
            )
            .child(
                view()
                    .test_id("toggle-notice-overlay")
                    .on_press(move || overlay_visible.update(|v| *v = !*v)),
            )
            .child(text(move || {
                format!(
                    "state:tab={}:search={}:dock={}:clearance={}:pad={:?}",
                    active_tab.get(),
                    search_open.get(),
                    dock_visible.get(),
                    bottom_scroll_clearance(),
                    page_horizontal_padding(),
                )
            }))
            .child(text(move || {
                format!("fallback:{}", bottom_scroll_clearance_or(16.0))
            }))
            .child(floating_dock(
                move || dock_visible.get(),
                [
                    floating_dock_item(
                        move || active_tab.get() == 0,
                        icons::BOOK_OPEN,
                        "Bookshelf",
                        || Some(5),
                        move || active_tab.set(0),
                    )
                    .into_element(),
                    floating_dock_item(
                        move || active_tab.get() == 1,
                        icons::DOWNLOAD,
                        "Downloads",
                        || Some(120),
                        move || active_tab.set(1),
                    )
                    .into_element(),
                ],
            ))
            .child(mobile_aware_notice_overlay(&notices, move || {
                overlay_visible.get()
            }))
    }

    core.mount_root(&Root::of::<MobileShellPrimitivesApp>());
    let init = core.commit().unwrap();
    let init_texts = texts_of(&init);
    assert!(init_texts.iter().any(|t| t == "Library"));
    assert!(init_texts.iter().any(|t| t == "SimpleHeader"));
    assert!(init_texts.iter().any(|t| t == "Bookshelf"));
    assert!(init_texts.iter().any(|t| t == "Downloads"));
    assert!(init_texts.iter().any(|t| t == "5"));
    assert!(init_texts.iter().any(|t| t == "99+"));
    assert!(init_texts.iter().any(|t| t == "fallback:16"));
    assert!(
        init_texts
            .iter()
            .any(|t| t == "state:tab=0:search=false:dock=true:clearance=24:pad=(20.0, 20.0)")
    );
    assert!(!init_texts.iter().any(|t| t == "SearchBarRow"));

    // Verify floating_dock outer wrapper test_id & mobile-aware notice overlay node exist.
    let dock_id = find_test_id(&init, "mobile-bottom-dock");
    let _overlay_id = find_test_id(&init, "mobile-aware-notice-overlay");
    let parents = parent_map(&init);
    let dock_card_id = init
        .items
        .iter()
        .find_map(|item| match item {
            MountItem::Insert { parent, child, .. } if *parent == dock_id => Some(*child),
            _ => None,
        })
        .expect("expected inner capsule card inside mobile-bottom-dock");
    let _ = parents;

    // Press reactive mobile_touch_icon ("Refresh") -> label updates to "Refreshing".
    let refresh_btn = find_a11y_label(&init, "Refresh");
    let after_refresh = press_node(&mut core, refresh_btn);
    let _ = find_a11y_label(&after_refresh, "Refreshing");

    // Press static mobile_touch_icon ("Search") -> reveals `below` slot row.
    let search_btn = find_a11y_label(&init, "Search");
    let after_search = press_node(&mut core, search_btn);
    assert!(texts_of(&after_search).iter().any(|t| t == "SearchBarRow"));

    // Press floating_dock_item ("Downloads") -> switches active tab to 1.
    let downloads_btn = find_a11y_label(&init, "Downloads");
    let after_tab = press_node(&mut core, downloads_btn);
    assert!(
        texts_of(&after_tab)
            .iter()
            .any(|t| t.starts_with("state:tab=1:"))
    );

    // Toggle floating_dock visibility under reduce_motion = true:
    // pointer_events becomes None, opacity drops to 0.0, and translate_y stays 0.0.
    let hidden_dock = press_node(&mut core, find_test_id(&init, "toggle-dock"));
    let hidden_props = hidden_dock
        .items
        .iter()
        .find_map(|item| match item {
            MountItem::ViewProps { id, props } if *id == dock_card_id => Some(props),
            _ => None,
        })
        .expect("expected updated ViewProps for hidden dock card");
    assert_eq!(hidden_props.pointer_events, PointerEvents::None);
    let hidden_style = hidden_dock
        .items
        .iter()
        .find_map(|item| match item {
            MountItem::ViewStyle { id, style } if *id == dock_card_id => Some(style),
            _ => None,
        })
        .expect("expected updated ViewStyle for hidden dock card");
    assert_eq!(hidden_style.opacity, 0.0);
    assert!(
        hidden_style.transform.is_identity(),
        "expected no translate_y motion when reduce_motion is true, got {:?}",
        hidden_style.transform
    );

    // Emit notice -> mobile_aware_notice_overlay renders toast, then hides when visible() = false.
    let notice_batch = press_node(&mut core, find_test_id(&init, "emit-notice"));
    assert!(texts_of(&notice_batch).iter().any(|t| t == "Saved page"));
    let hidden_notice_batch = press_node(&mut core, find_test_id(&init, "toggle-notice-overlay"));
    assert!(
        !texts_of(&hidden_notice_batch)
            .iter()
            .any(|t| t == "Saved page")
    );
}

#[test]
fn floating_dock_translates_on_hide_when_reduce_motion_is_false() {
    let mut env = desktop_env(None);
    env.reduce_motion = false;
    let mut core = setup_core(MemoryStorage::new(), env);

    #[component]
    fn DockMotionApp() -> impl IntoElement {
        let dock_visible = signal(true);
        view()
            .flex_1()
            .relative()
            .child(
                view()
                    .test_id("hide-dock")
                    .on_press(move || dock_visible.set(false)),
            )
            .child(floating_dock(
                move || dock_visible.get(),
                floating_dock_item(|| true, icons::BOOK_OPEN, "Bookshelf", || None, || {}),
            ))
    }

    core.mount_root(&Root::of::<DockMotionApp>());
    let init = core.commit().unwrap();
    let dock_id = find_test_id(&init, "mobile-bottom-dock");
    let dock_card_id = init
        .items
        .iter()
        .find_map(|item| match item {
            MountItem::Insert { parent, child, .. } if *parent == dock_id => Some(*child),
            _ => None,
        })
        .expect("expected inner capsule card inside mobile-bottom-dock");

    let hidden_dock = press_node(&mut core, find_test_id(&init, "hide-dock"));
    let hidden_style = hidden_dock
        .items
        .iter()
        .find_map(|item| match item {
            MountItem::ViewStyle { id, style } if *id == dock_card_id => Some(style),
            _ => None,
        })
        .expect("expected ViewStyle for hidden dock card");
    assert_eq!(hidden_style.opacity, 0.0);
    assert!(
        !hidden_style.transform.is_identity(),
        "expected translate_y slide-down when reduce_motion is false"
    );
}

#[test]
fn mobile_shell_primitives_apply_android_safe_area_and_scroll_clearance() {
    let env = Environment {
        os: Os::Android,
        idiom: Idiom::Phone,
        window: size(px(390.0), px(844.0)),
        safe_area: Edges {
            top: px(48.0),
            right: px(8.0),
            bottom: px(24.0),
            left: px(32.0),
        },
        ..Default::default()
    };
    let mut core = setup_core(MemoryStorage::new(), env);

    #[component]
    fn AndroidMobileShellApp() -> impl IntoElement {
        let notices = NoticeCenter::global();
        view()
            .flex_1()
            .relative()
            .child(mobile_top_bar(
                text("AndroidTitle"),
                mobile_touch_icon(icons::SEARCH, "Search", || false, || {}),
            ))
            .child(text(move || {
                format!(
                    "android:clr={}:or={}:pad={:?}",
                    bottom_scroll_clearance(),
                    bottom_scroll_clearance_or(16.0),
                    page_horizontal_padding(),
                )
            }))
            .child(floating_dock(
                || true,
                floating_dock_item(|| true, icons::BOOK_OPEN, "Library", || Some(3), || {}),
            ))
            .child(mobile_aware_notice_overlay(&notices, || true))
    }

    core.mount_root(&Root::of::<AndroidMobileShellApp>());
    let init = core.commit().unwrap();
    let texts = texts_of(&init);
    assert!(texts.iter().any(|t| t == "AndroidTitle"));
    assert!(
        texts
            .iter()
            .any(|t| t == "android:clr=108:or=108:pad=(32.0, 12.0)")
    );
}

#[test]
fn keymap_recorder_page_scroll_about_panel_and_sliding_tabs_render_and_interact() {
    let mut core = setup_core(MemoryStorage::new(), desktop_env(None));

    #[component]
    fn ExtendedUiApp() -> impl IntoElement {
        let keymap = DesktopKeymap::with_desktop_defaults();
        let active_tab = signal("general");
        let sheet_open = signal(false);
        let change_count = signal(0usize);
        let motion_pref = signal(bento::motion::MotionPreference::System);
        let meta = AppMeta {
            name: "Matcha",
            version: "1.7.0",
            tagline: "Cross-platform manga & light novel reader",
            github_repo: "Summe-rsnow/Matcha",
            license: "Apache-2.0",
            brand_mark: |sz| svg_icon(icons::BOOK_OPEN, sz, move || theme().primary).into_element(),
        };

        view()
            .flex_1()
            .gap_3()
            .child(text(move || format!("changes:{}", change_count.get())))
            .child(sliding_tab_strip(
                vec![
                    TabItem::new("general", "General"),
                    TabItem::new("about", "About"),
                ],
                move || active_tab.get(),
                move |key| active_tab.set(key),
            ))
            .child(page_scroll_body(
                16.0,
                24.0,
                view()
                    .gap_3()
                    .child(motion_preference_picker(
                        move || motion_pref.get(),
                        move |p| motion_pref.set(p),
                    ))
                    .child(keymap_settings_card(keymap, move || {
                        change_count.update(|n| *n += 1);
                    }))
                    .child(about_panel_with_tagline(
                        meta,
                        "Reader engine",
                        || UpdateStatus::Idle,
                        || {},
                    )),
            ))
            .child(bottom_sheet(
                move || sheet_open.get(),
                move |next| sheet_open.set(next),
                "Filter Sheet",
                None,
                0.7,
                || text("SheetBody"),
            ))
    }

    core.mount_root(&Root::of::<ExtendedUiApp>());
    let init = core.commit().unwrap();
    let init_texts = texts_of(&init);
    assert!(init_texts.iter().any(|t| t == "General"));
    assert!(init_texts.iter().any(|t| t == "About"));
    assert!(init_texts.iter().any(|t| t == "Matcha"));
    assert!(init_texts.iter().any(|t| t.contains("v1.7.0")));
    assert!(init_texts.iter().any(|t| t == "Reader engine"));
    assert!(
        init_texts
            .iter()
            .any(|t| t == "桌面快捷键" || t == "Desktop Shortcuts")
    );

    // Click the search.focus recorder button, press Ctrl+K on capture_host to rebind, and verify UI update.
    let search_pill = find_a11y_label(&init, "Ctrl+F");
    let capture_host = parent_map(&init)[&search_pill];
    let rec_batch = press_node(&mut core, search_pill);
    assert!(
        texts_of(&rec_batch)
            .iter()
            .any(|t| t == "请按下快捷键，Esc 取消" || t == "Press keys (Esc to cancel)")
    );

    // Clicking the same recorder pill a second time must toggle recording back off.
    let toggle_off_batch = press_node(&mut core, search_pill);
    assert!(
        texts_of(&toggle_off_batch).iter().any(|t| t == "F"),
        "expected second click on same recorder pill to cancel recording"
    );

    // Re-enter recording on search_pill, then click a second recorder button to verify exclusivity.
    let _ = press_node(&mut core, search_pill);
    let settings_pill = find_a11y_label(&init, "Ctrl+,");
    let switch_batch = press_node(&mut core, settings_pill);
    let switch_texts = texts_of(&switch_batch);
    assert!(
        switch_texts.iter().any(|t| t == "F"),
        "expected first recorder to exit recording mode and restore its keycap, got {switch_texts:?}"
    );
    assert!(
        switch_texts
            .iter()
            .any(|t| t == "请按下快捷键，Esc 取消" || t == "Press keys (Esc to cancel)")
    );

    // Blurring the active recorder pill must exit recording mode cleanly.
    assert!(
        core.component_event(settings_pill, EventKind::Blur, &EventPayload::None),
        "expected Blur on recorder pill to be handled"
    );
    core.run_component_tasks();
    let blur_batch = core.commit().unwrap_or_default();
    let blur_texts = texts_of(&blur_batch);
    assert!(
        blur_texts.iter().any(|t| t == ","),
        "expected blurred recorder to restore its keycap, got {blur_texts:?}"
    );

    // Re-enter recording on search_pill and press Ctrl+K on capture_host to rebind.
    let _ = press_node(&mut core, search_pill);
    let mut ev = nsh_core::KeyEvent::default();
    ev.key = "k".into();
    ev.code = "KeyK".into();
    ev.modifiers.ctrl = true;
    assert!(
        core.component_event(capture_host, EventKind::KeyDown, &EventPayload::Key(ev)),
        "expected KeyDown to be handled by keymap capture_host"
    );
    core.run_component_tasks();
    let after_rebind = core.commit().unwrap_or_default();
    let rebind_texts = texts_of(&after_rebind);
    assert!(rebind_texts.iter().any(|t| t == "changes:1"));
    assert!(rebind_texts.iter().any(|t| t == "K"));
}

#[test]
fn filter_chip_omits_leading_checkmark_and_roving_controls_focus_on_click() {
    let storage = Arc::new(MemoryStorage::default());
    let mut core = setup_core(storage, desktop_env(None));

    #[component]
    fn RegressionApp() -> impl IntoElement {
        let chip_on = signal(true);
        let tab_now = signal("classic");
        let close_now = signal(CloseBehavior::Ask);

        view()
            .flex_1()
            .gap_3()
            .child(bento::ui::filter_chip(
                move || chip_on.get(),
                "Most Popular",
                move || chip_on.update(|v| *v = !*v),
            ))
            .child(bento::ui::sliding_tab_strip_styled(
                Some("Target"),
                bento::ui::TabStripVariant::Inset,
                vec![
                    TabItem::new("classic", "Classic"),
                    TabItem::new("ide", "IDE"),
                    TabItem::new("cli", "CLI"),
                ],
                move || tab_now.get(),
                move |k| tab_now.set(k),
            ))
            .child(close_behavior_radio_group(
                move || close_now.get(),
                move |b| close_now.set(b),
            ))
    }

    core.mount_root(&Root::of::<RegressionApp>());
    let init = core.commit().unwrap();
    let parents = parent_map(&init);

    // 1. Selected filter_chip highlights with fill + border and renders no checkmark SVG child.
    let chip_text = text_node_id(&init, "Most Popular");
    let chip_btn = parents[&chip_text];
    let chip_has_icon = init.items.iter().any(|item| match item {
        MountItem::Insert { parent, child, .. } if *parent == chip_btn => {
            init.items.iter().any(|m| {
                matches!(
                    m,
                    MountItem::Create { id, kind: ViewKind::Image, .. } if *id == *child
                )
            })
        }
        _ => false,
    });
    assert!(
        !chip_has_icon,
        "selected filter_chip must not render a leading checkmark icon"
    );

    // 2. Clicking an unselected tab immediately shifts `focusable` stop and emits `Command::Focus`.
    let ide_label = text_node_id(&init, "IDE");
    let ide_tab = parents[&ide_label];
    let classic_label = text_node_id(&init, "Classic");
    let classic_tab = parents[&classic_label];
    let tab_batch = press_node(&mut core, ide_tab);
    let ide_focused = tab_batch.items.iter().any(|item| {
        matches!(
            item,
            MountItem::Command {
                id,
                command: Command::Focus
            } if *id == ide_tab
        )
    });
    assert!(ide_focused, "clicking IDE tab must emit Command::Focus");
    let classic_stop = tab_batch.items.iter().rev().find_map(|item| match item {
        MountItem::ViewProps { id, props } if *id == classic_tab => props.focusable,
        _ => None,
    });
    let ide_stop = tab_batch.items.iter().rev().find_map(|item| match item {
        MountItem::ViewProps { id, props } if *id == ide_tab => props.focusable,
        _ => None,
    });
    assert_eq!(classic_stop, Some(false));
    assert_eq!(ide_stop, Some(true));

    // 3. Clicking an unselected radio option immediately shifts `focusable` stop and emits `Command::Focus`.
    let tray_text = text_node_id(&init, "最小化到托盘");
    let tray_radio = parents[&parents[&tray_text]];
    let ask_text = text_node_id(&init, "每次询问");
    let ask_radio = parents[&parents[&ask_text]];
    let radio_batch = press_node(&mut core, tray_radio);
    let tray_focused = radio_batch.items.iter().any(|item| {
        matches!(
            item,
            MountItem::Command {
                id,
                command: Command::Focus
            } if *id == tray_radio
        )
    });
    assert!(
        tray_focused,
        "clicking Tray radio option must emit Command::Focus"
    );
    let ask_stop = radio_batch.items.iter().rev().find_map(|item| match item {
        MountItem::ViewProps { id, props } if *id == ask_radio => props.focusable,
        _ => None,
    });
    let tray_stop = radio_batch.items.iter().rev().find_map(|item| match item {
        MountItem::ViewProps { id, props } if *id == tray_radio => props.focusable,
        _ => None,
    });
    assert_eq!(ask_stop, Some(false));
    assert_eq!(tray_stop, Some(true));
}

#[test]
fn segmented_groups_hug_content_instead_of_stretching_in_columns() {
    #[component]
    fn SegmentedHugApp() -> impl IntoElement {
        view()
            .test_id("seg-col")
            .w(px(420.0))
            .gap_2()
            .child(
                segmented_text_group()
                    .test_id("seg-text-group")
                    .child(segmented_text_item(|| true, "左", || {}))
                    .child(segmented_text_item(|| false, "右", || {})),
            )
            .child(
                view()
                    .test_id("theme-seg-wrap")
                    .child(bento::shell::theme_mode_segmented(
                        || ThemeMode::System,
                        |_| {},
                    )),
            )
    }

    let tokens = nsh_base::tokens_of(Some(DEFAULT_THEME_JSON)).expect("tokens");
    let mut cfg = nsh_engine::EngineConfig::new(
        nsh_testing::windowed_root_with::<SegmentedHugApp>(|| ()).tokens(tokens),
    );
    cfg.viewport = nsh_engine::Size::new(Points(480.0), Points(320.0));
    cfg.environment.os = Os::Windows;
    cfg.environment.idiom = Idiom::Desktop;
    let mut app = nsh_testing::Headless::start(cfg).expect("start headless");
    app.wait_for("左").expect("initial frame");

    let seg_bounds = app
        .screen()
        .layout("id:seg-text-group")
        .expect("query seg-text-group")
        .expect("seg-text-group bounds")
        .bounds;
    assert!(
        seg_bounds.size.width.0 < 200.0,
        "segmented_text_group stretched to {} inside 420px column",
        seg_bounds.size.width.0
    );

    let theme_wrap_bounds = app
        .screen()
        .layout("id:theme-seg-wrap")
        .expect("query theme-seg-wrap")
        .expect("theme-seg-wrap bounds")
        .bounds;
    assert!(
        theme_wrap_bounds.size.width.0 >= 400.0,
        "sanity check: wrapper spans column"
    );
    let light_sel = format!("label:{}", ThemeMode::Light.label());
    let sun_bounds = app
        .screen()
        .layout(&light_sel)
        .expect("query sun segment")
        .expect("sun segment bounds")
        .bounds;
    assert!(
        sun_bounds.size.width.0 <= 32.0,
        "theme_mode_segmented item stretched unexpectedly to {}",
        sun_bounds.size.width.0
    );
}
