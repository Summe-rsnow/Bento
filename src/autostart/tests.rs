use std::path::Path;

use super::escaping::{
    format_windows_run_command, macos_launch_agent_label, render_linux_desktop_entry,
    render_macos_plist, validate_app_name,
};
#[cfg(target_os = "windows")]
use super::platform::win;
use super::*;

#[test]
fn validates_app_names_and_rejects_invalid_inputs() {
    assert_eq!(validate_app_name("Wonton").unwrap(), "Wonton");
    assert_eq!(validate_app_name("  Ramen  ").unwrap(), "Ramen");
    assert!(validate_app_name("").is_err());
    assert!(validate_app_name("   ").is_err());
    assert!(validate_app_name("bad/name").is_err());
    assert!(validate_app_name(r"bad\name").is_err());
    assert!(validate_app_name("bad\0name").is_err());
    assert!(validate_app_name("bad\nname").is_err());
}

#[test]
fn formats_windows_run_command_with_quoting_and_verbatim_stripping() {
    assert_eq!(
        format_windows_run_command(Path::new(r"C:\Program Files\Wonton\wonton.exe"), &[]),
        r#""C:\Program Files\Wonton\wonton.exe""#
    );
    assert_eq!(
        format_windows_run_command(
            Path::new(r"\\?\C:\Users\Alice\AppData\Local\Ramen\ramen.exe"),
            &["--minimized".to_owned(), "--profile=my work".to_owned()],
        ),
        r#""C:\Users\Alice\AppData\Local\Ramen\ramen.exe" --minimized "--profile=my work""#
    );
    assert_eq!(
        format_windows_run_command(
            Path::new(r"\\?\UNC\server\share\Sundae\sundae.exe"),
            &[r#"say "hi""#.to_owned()],
        ),
        r#""\\server\share\Sundae\sundae.exe" "say \"hi\"""#
    );
}

#[test]
fn renders_macos_launch_agent_plist_with_xml_escaping() {
    assert_eq!(macos_launch_agent_label("Wonton"), "com.bento.wonton");
    assert_eq!(
        macos_launch_agent_label("com.example.Ramen"),
        "com.example.Ramen"
    );
    assert_eq!(
        macos_launch_agent_label("My Cool App!"),
        "com.bento.my-cool-app"
    );

    let plist = render_macos_plist(
        "com.bento.wonton",
        Path::new("/Applications/Wonton & Co.app/Contents/MacOS/wonton"),
        &["--tray".to_owned(), "--tag=<dev>".to_owned()],
    );
    assert!(plist.contains("<key>Label</key>\n    <string>com.bento.wonton</string>"));
    assert!(
        plist.contains("<string>/Applications/Wonton &amp; Co.app/Contents/MacOS/wonton</string>")
    );
    assert!(plist.contains("<string>--tray</string>"));
    assert!(plist.contains("<string>--tag=&lt;dev&gt;</string>"));
    assert!(plist.contains("<key>RunAtLoad</key>\n    <true/>"));
}

#[test]
fn renders_linux_desktop_entry_with_exec_escaping() {
    let entry = render_linux_desktop_entry(
        "Sundae",
        Path::new("/opt/My Apps/sundae"),
        &["--minimized".to_owned(), "--fmt=%s$1".to_owned()],
    );
    assert!(entry.contains("[Desktop Entry]\n"));
    assert!(entry.contains("Type=Application\n"));
    assert!(entry.contains("Name=Sundae\n"));
    assert!(entry.contains("Exec=\"/opt/My Apps/sundae\" --minimized \"--fmt=%%s\\$1\"\n"));
    assert!(entry.contains("X-GNOME-Autostart-enabled=true\n"));

    let injected = render_linux_desktop_entry(
        "Sundae",
        Path::new("/opt/sundae"),
        &["--ok\nExec=/bin/evil\r\n\0".to_owned()],
    );
    assert!(
        !injected.contains("\nExec=/bin/evil"),
        "newlines in args must never inject .desktop keys: {injected:?}"
    );
}

#[test]
fn non_existent_app_queries_false_and_disables_idempotently() {
    let unique = format!("BentoNonExistentProbe_{}", std::process::id());
    assert!(!is_autostart_enabled(&unique).expect("query non-existent entry"));
    disable_autostart(&unique).expect("disable non-existent entry is idempotent");
}

#[test]
fn config_builder_preserves_fields_and_rejects_empty_exe_path() {
    let cfg = AutoStartConfig::new("com.xcmm.wonton")
        .with_legacy_name("Wonton")
        .with_legacy_names(["WontonLegacy"])
        .with_exe_path(r"C:\Apps\wonton.exe")
        .with_arg("--minimized")
        .with_args(["--silent"]);
    assert_eq!(cfg.app_name, "com.xcmm.wonton");
    assert_eq!(cfg.legacy_names, vec!["Wonton", "WontonLegacy"]);
    assert_eq!(
        cfg.exe_path.as_deref(),
        Some(Path::new(r"C:\Apps\wonton.exe"))
    );
    assert_eq!(cfg.args, vec!["--minimized", "--silent"]);

    let empty_exe = AutoStartConfig::new("com.xcmm.wonton").with_exe_path("");
    assert!(empty_exe.enable().is_err());

    let invalid_legacy = AutoStartConfig::new("com.xcmm.wonton").with_legacy_name("bad/name");
    assert!(invalid_legacy.is_enabled().is_err());
    assert!(invalid_legacy.disable().is_err());

    for bad_arg in ["--a\nExec=evil", "--b\rflag", "--c\0nul"] {
        let bad = AutoStartConfig::new("com.xcmm.wonton")
            .with_exe_path(r"C:\Apps\wonton.exe")
            .with_arg(bad_arg);
        assert!(
            bad.enable_with(|_, _, _| Ok(()), |_| Ok(())).is_err(),
            "expected error for arg {bad_arg:?}"
        );
        assert!(
            bad.matches_registration_with(|_, _, _| Ok(true), |_| Ok(false))
                .is_err(),
            "expected matches error for arg {bad_arg:?}"
        );
    }
}

#[test]
fn legacy_names_migration_reads_migrates_and_cleans_up_both() {
    use std::cell::RefCell;
    use std::collections::BTreeSet;

    let store = RefCell::new(BTreeSet::from(["Wonton".to_owned()]));
    let cfg = AutoStartConfig::new("com.xcmm.wonton")
        .with_legacy_name("Wonton")
        .with_exe_path(r"C:\Program Files\Wonton\Wonton.exe");

    // `is_enabled` sees the legacy key before migration.
    assert!(
        cfg.is_enabled_with(|name| Ok(store.borrow().contains(name)))
            .unwrap()
    );

    // `enable` writes canonical key and deletes legacy key.
    cfg.enable_with(
        |name, _, _| {
            store.borrow_mut().insert(name.to_owned());
            Ok(())
        },
        |name| {
            store.borrow_mut().remove(name);
            Ok(())
        },
    )
    .unwrap();
    assert!(store.borrow().contains("com.xcmm.wonton"));
    assert!(!store.borrow().contains("Wonton"));
    assert!(
        cfg.is_enabled_with(|name| Ok(store.borrow().contains(name)))
            .unwrap()
    );

    // Re-seed legacy key alongside canonical key: `disable` removes BOTH.
    store.borrow_mut().insert("Wonton".to_owned());
    cfg.disable_with(|name| {
        store.borrow_mut().remove(name);
        Ok(())
    })
    .unwrap();
    assert!(store.borrow().is_empty());
    assert!(
        !cfg.is_enabled_with(|name| Ok(store.borrow().contains(name)))
            .unwrap()
    );
}

#[cfg(target_os = "windows")]
#[test]
fn windows_registry_round_trips_and_migrates_legacy_in_isolated_test_subkey() {
    struct TestKeyGuard(String);
    impl Drop for TestKeyGuard {
        fn drop(&mut self) {
            win::delete_test_subkey(&self.0);
        }
    }

    let subkey = format!(r"Software\BentoAutostartUnitTest_{}", std::process::id());
    let _guard = TestKeyGuard(subkey.clone());

    let cfg = AutoStartConfig::new("com.xcmm.wonton.test")
        .with_legacy_name("WontonLegacyTest")
        .with_exe_path(r"C:\Program Files\Wonton\Wonton.exe")
        .with_arg("--minimized");

    assert!(
        !cfg.is_enabled_with(|n| win::is_enabled_in(&subkey, n))
            .unwrap()
    );

    // Simulate a legacy v1.1.0/v1.3.0 entry.
    win::enable_in(
        &subkey,
        "WontonLegacyTest",
        Path::new(r"C:\Program Files\Wonton\Wonton.exe"),
        &[],
    )
    .unwrap();
    assert!(
        cfg.is_enabled_with(|n| win::is_enabled_in(&subkey, n))
            .unwrap()
    );

    // Enabling canonical migrates and deletes the legacy value.
    cfg.enable_with(
        |n, exe, args| win::enable_in(&subkey, n, exe, args),
        |n| win::disable_in(&subkey, n),
    )
    .unwrap();
    assert!(win::is_enabled_in(&subkey, "com.xcmm.wonton.test").unwrap());
    assert!(!win::is_enabled_in(&subkey, "WontonLegacyTest").unwrap());
    assert!(
        win::matches_in(
            &subkey,
            "com.xcmm.wonton.test",
            Path::new(r"C:\Program Files\Wonton\Wonton.exe"),
            &["--minimized".to_owned()],
        )
        .unwrap()
    );

    // `sync_if_enabled` upgrades a non-silent canonical entry to `--silent`.
    let silent_cfg = AutoStartConfig::new("com.xcmm.wonton.test")
        .with_legacy_name("WontonLegacyTest")
        .with_exe_path(r"C:\Program Files\Wonton\Wonton.exe")
        .with_silent_arg();
    assert!(
        silent_cfg
            .sync_if_enabled_with(
                |n| win::is_enabled_in(&subkey, n),
                |n, exe, args| win::matches_in(&subkey, n, exe, args),
                |n, exe, args| win::enable_in(&subkey, n, exe, args),
                |n| win::disable_in(&subkey, n),
            )
            .unwrap()
    );
    assert_eq!(
        win::read_value_in(&subkey, "com.xcmm.wonton.test")
            .unwrap()
            .as_deref(),
        Some(r#""C:\Program Files\Wonton\Wonton.exe" --silent"#)
    );
    // Calling sync a second time is a no-op.
    assert!(
        !silent_cfg
            .sync_if_enabled_with(
                |n| win::is_enabled_in(&subkey, n),
                |n, exe, args| win::matches_in(&subkey, n, exe, args),
                |n, exe, args| win::enable_in(&subkey, n, exe, args),
                |n| win::disable_in(&subkey, n),
            )
            .unwrap()
    );

    // Re-add legacy value and verify `disable` removes both.
    win::enable_in(
        &subkey,
        "WontonLegacyTest",
        Path::new(r"C:\Program Files\Wonton\Wonton.exe"),
        &[],
    )
    .unwrap();
    cfg.disable_with(|n| win::disable_in(&subkey, n)).unwrap();
    assert!(!win::is_enabled_in(&subkey, "com.xcmm.wonton.test").unwrap());
    assert!(!win::is_enabled_in(&subkey, "WontonLegacyTest").unwrap());
    // Second disable is idempotent.
    cfg.disable_with(|n| win::disable_in(&subkey, n)).unwrap();
    // Disabled entry is not re-enabled by `sync_if_enabled`.
    assert!(
        !silent_cfg
            .sync_if_enabled_with(
                |n| win::is_enabled_in(&subkey, n),
                |n, exe, args| win::matches_in(&subkey, n, exe, args),
                |n, exe, args| win::enable_in(&subkey, n, exe, args),
                |n| win::disable_in(&subkey, n),
            )
            .unwrap()
    );
}

#[test]
fn silent_launch_args_and_sync_migration_behave_cleanly() {
    assert!(!has_silent_launch_arg::<[&str; 0], &str>([]));
    assert!(!has_silent_launch_arg(["--nocapture", "--verbose"]));
    assert!(has_silent_launch_arg(["--silent"]));
    assert!(has_silent_launch_arg([" --minimized "]));
    assert!(has_silent_launch_arg(["--foo", "--tray"]));

    let cfg = AutoStartConfig::new("com.xcmm.ramen")
        .with_exe_path(r"C:\Program Files\Ramen\Ramen.exe")
        .with_silent_arg()
        .with_silent_arg();
    assert_eq!(cfg.args, vec![AUTOSTART_SILENT_ARG]);

    use std::cell::RefCell;
    use std::collections::BTreeMap;

    let reg = RefCell::new(BTreeMap::from([(
        "com.xcmm.ramen".to_owned(),
        r#""C:\Program Files\Ramen\Ramen.exe""#.to_owned(),
    )]));

    let migrated = cfg
        .sync_if_enabled_with(
            |name| Ok(reg.borrow().contains_key(name)),
            |name, exe, args| {
                let expected = format_windows_run_command(exe, args);
                Ok(reg.borrow().get(name) == Some(&expected))
            },
            |name, exe, args| {
                reg.borrow_mut()
                    .insert(name.to_owned(), format_windows_run_command(exe, args));
                Ok(())
            },
            |name| {
                reg.borrow_mut().remove(name);
                Ok(())
            },
        )
        .unwrap();
    assert!(migrated);
    assert_eq!(
        reg.borrow().get("com.xcmm.ramen").map(String::as_str),
        Some(r#""C:\Program Files\Ramen\Ramen.exe" --silent"#)
    );
}
