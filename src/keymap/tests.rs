//! Unit tests for desktop keymap validation, conflict handling, and normalization.

use nsh_core::platform::Os;
use nsh_core::prelude::KeyEvent;

use super::*;

#[test]
fn default_actions_avoid_reserved_keys_and_validate_cleanly_across_os() {
    let reg = KeymapRegistry::with_desktop_defaults();
    for os in [Os::Windows, Os::MacOs, Os::Linux] {
        for action in reg.actions() {
            let raw = reg
                .effective_shortcut(&action.id)
                .expect("default desktop action must have shortcut");
            assert!(
                validate_desktop_shortcut(raw, os).is_ok(),
                "action `{}` default `{raw}` must be non-reserved on {os:?}",
                action.id
            );
        }
        assert_eq!(
            reg.effective_shortcut(actions::WINDOW_FULLSCREEN),
            Some("alt+enter")
        );
    }
    // F11 must fail safely with Reserved instead of panicking on Windows/Linux.
    assert!(matches!(
        validate_desktop_shortcut("f11", Os::Windows),
        Err(ShortcutValidationError::Reserved { .. })
    ));
}

#[test]
fn rebind_conflict_detection_replace_unbind_reset_and_persistence_roundtrip() {
    let mut reg = KeymapRegistry::with_desktop_defaults();
    let os = Os::Windows;

    // Reserved key rejected cleanly.
    assert!(matches!(
        reg.rebind(actions::WINDOW_FULLSCREEN, "F11", os),
        Err(KeymapRebindError::Validation(
            ShortcutValidationError::Reserved { .. }
        ))
    ));

    // Duplicate conflict across Global (`app.settings`) and Page("main") (`search.focus`).
    let conflict = reg.rebind(actions::SEARCH_FOCUS, "ctrl+,", os);
    assert!(matches!(
        conflict,
        Err(KeymapRebindError::Conflict {
            ref existing_action_id,
            ..
        }) if existing_action_id == actions::APP_SETTINGS
    ));

    // Unrelated page scopes do NOT conflict with each other.
    reg.register_action(KeymapAction::new(
        "reader.toggle_hud",
        KeymapScope::Page("reader".to_owned()),
        "切换 HUD",
        "Toggle HUD",
        Some("mod+h"),
    ));
    reg.register_action(KeymapAction::new(
        "settings.export",
        KeymapScope::Page("settings".to_owned()),
        "导出设置",
        "Export Settings",
        None,
    ));
    assert!(reg.rebind("settings.export", "ctrl+h", os).is_ok());

    // Replace conflict explicitly unbinds conflicting Global action.
    let displaced = reg
        .rebind_replacing_conflicts(actions::SEARCH_FOCUS, "ctrl+,", os)
        .unwrap();
    assert_eq!(displaced, vec![actions::APP_SETTINGS.to_owned()]);
    assert_eq!(reg.effective_shortcut(actions::APP_SETTINGS), None);
    assert_eq!(
        reg.effective_shortcut(actions::SEARCH_FOCUS),
        Some("ctrl+,")
    );

    // Persist JSON and reload cleanly into a fresh registry.
    let json = reg.to_persisted().to_json_string().unwrap();
    let mut restored = KeymapRegistry::with_desktop_defaults();
    restored.register_action(KeymapAction::new(
        "reader.toggle_hud",
        KeymapScope::Page("reader".to_owned()),
        "切换 HUD",
        "Toggle HUD",
        Some("mod+h"),
    ));
    restored.register_action(KeymapAction::new(
        "settings.export",
        KeymapScope::Page("settings".to_owned()),
        "导出设置",
        "Export Settings",
        None,
    ));
    let parsed = PersistedKeymap::from_json_str(&json).unwrap();
    restored.apply_persisted(&parsed, os);
    assert_eq!(restored.effective_shortcut(actions::APP_SETTINGS), None);
    assert_eq!(
        restored.effective_shortcut(actions::SEARCH_FOCUS),
        Some("ctrl+,")
    );

    // Reset single action vs reset all.
    restored.reset_action(actions::APP_SETTINGS).unwrap();
    assert_eq!(
        restored.effective_shortcut(actions::APP_SETTINGS),
        Some("mod+,")
    );
    restored.reset_all();
    assert_eq!(
        restored.effective_shortcut(actions::SEARCH_FOCUS),
        Some("mod+f")
    );
}

#[test]
fn shortcut_from_key_event_normalizes_chords_and_ignores_bare_modifiers() {
    let mut ev = KeyEvent::default();
    ev.key = "Control".into();
    ev.modifiers.ctrl = true;
    assert_eq!(shortcut_from_key_event(&ev, Os::Windows), None);

    ev.key = "F".into();
    ev.code = "KeyF".into();
    ev.modifiers.ctrl = true;
    ev.modifiers.shift = true;
    assert_eq!(
        shortcut_from_key_event(&ev, Os::Windows).as_deref(),
        Some("mod+shift+f")
    );

    let mut mac_ev = KeyEvent::default();
    mac_ev.key = ",".into();
    mac_ev.code = "Comma".into();
    mac_ev.modifiers.cmd = true;
    assert_eq!(
        shortcut_from_key_event(&mac_ev, Os::MacOs).as_deref(),
        Some("mod+,")
    );

    let mut fn_ev = KeyEvent::default();
    fn_ev.key = "F11".into();
    assert_eq!(
        shortcut_from_key_event(&fn_ev, Os::Windows).as_deref(),
        Some("f11")
    );
}

#[test]
fn keymap_store_loads_persists_rebinds_and_respects_persist_enabled() {
    use crate::testing::MemoryStorage;
    use nsh_core::element::Root;
    use nsh_core::prelude::*;
    use nsh_core::{ApproxTextEngine, Core};

    let storage = MemoryStorage::new();
    let mut core = Core::new(ApproxTextEngine, size(px(800.0), px(600.0)));
    core.set_storage(Some(storage.clone()));

    #[component]
    fn Harness() -> impl IntoElement {
        let store = KeymapStore::new("test.keymap.v1", KeymapRegistry::with_desktop_defaults());
        store.load();
        assert!(store.display_label(actions::APP_SETTINGS).is_some());

        let json = store
            .rebind(actions::SEARCH_FOCUS, "ctrl+shift+k")
            .expect("rebind succeeds")
            .expect("persist returns json");
        assert!(json.contains("search.focus"));

        store.set_persist_enabled(false);
        assert!(store.reset_all().is_none());

        store.set_persist_enabled(true);
        let reloaded = KeymapStore::new("test.keymap.v1", KeymapRegistry::with_desktop_defaults());
        reloaded.load();
        assert_eq!(
            reloaded.keymap().read(|r| r
                .effective_shortcut(actions::SEARCH_FOCUS)
                .map(str::to_owned)),
            Some("ctrl+shift+k".to_owned())
        );

        let _ = reloaded.reset_action(actions::SEARCH_FOCUS);
        let _ = reloaded.unbind(actions::APP_REFRESH);
        view()
    }

    core.mount_root(&Root::of::<Harness>());
    let _ = core.commit();
    let saved = storage.get("test.keymap.v1").expect("saved keymap");
    assert!(saved.contains("app.refresh"));
}
