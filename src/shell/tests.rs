use std::path::Path;

use nsh_core::desktop::WindowMode;
use nsh_core::prelude::*;

use super::launcher::{
    linux_reveal_dir, validate_local_file_path, windows_fallback_dir, windows_select_raw_arg,
};
use super::*;

fn make_placement(x: f32, y: f32, w: f32, h: f32) -> nsh_core::desktop::WindowPlacement {
    nsh_core::desktop::WindowPlacement::new(
        WindowMode::Normal,
        Bounds::new(point(px(x), px(y)), size(px(w), px(h))),
    )
}

#[test]
fn theme_mode_key_round_trips() {
    for mode in [ThemeMode::System, ThemeMode::Light, ThemeMode::Dark] {
        assert_eq!(ThemeMode::from_key(mode.as_key()), mode);
    }
    assert_eq!(ThemeMode::from_key(" Light "), ThemeMode::Light);
    assert_eq!(ThemeMode::from_key("DARK"), ThemeMode::Dark);
    assert_eq!(ThemeMode::from_key("unknown"), ThemeMode::System);
    assert_eq!(ThemeMode::from_key(""), ThemeMode::System);
}

#[test]
fn close_behavior_key_round_trips() {
    for behavior in [CloseBehavior::Ask, CloseBehavior::Tray, CloseBehavior::Exit] {
        assert_eq!(CloseBehavior::from_key(behavior.as_key()), behavior);
    }
    assert_eq!(CloseBehavior::from_key("quit"), CloseBehavior::Exit);
    assert_eq!(CloseBehavior::from_key(" TRAY "), CloseBehavior::Tray);
    assert_eq!(CloseBehavior::from_key("QUIT"), CloseBehavior::Exit);
    assert_eq!(CloseBehavior::from_key("unexpected"), CloseBehavior::Ask);
    assert_eq!(CloseBehavior::from_key(""), CloseBehavior::Ask);
}

#[test]
fn validates_window_placement_bounds_and_minimums() {
    assert!(is_valid_window_placement(
        &make_placement(100.0, 80.0, 960.0, 640.0),
        820.0,
        540.0
    ));
    // Negative origin coordinates (secondary monitor left/above primary) are valid if finite.
    assert!(is_valid_window_placement(
        &make_placement(-1200.0, -40.0, 820.0, 540.0),
        820.0,
        540.0
    ));
    // Below minimum width or height.
    assert!(!is_valid_window_placement(
        &make_placement(0.0, 0.0, 819.0, 540.0),
        820.0,
        540.0
    ));
    assert!(!is_valid_window_placement(
        &make_placement(0.0, 0.0, 820.0, 539.0),
        820.0,
        540.0
    ));
    // Zero / negative dimensions.
    assert!(!is_valid_window_placement(
        &make_placement(0.0, 0.0, 0.0, 0.0),
        0.0,
        0.0
    ));
    assert!(!is_valid_window_placement(
        &make_placement(0.0, 0.0, -100.0, 600.0),
        0.0,
        0.0
    ));
    // Non-finite values.
    assert!(!is_valid_window_placement(
        &make_placement(f32::NAN, 0.0, 900.0, 600.0),
        820.0,
        540.0
    ));
    assert!(!is_valid_window_placement(
        &make_placement(0.0, f32::INFINITY, 900.0, 600.0),
        820.0,
        540.0
    ));
    assert!(!is_valid_window_placement(
        &make_placement(0.0, 0.0, f32::INFINITY, 600.0),
        820.0,
        540.0
    ));
    assert!(!is_valid_window_placement(
        &make_placement(0.0, 0.0, 900.0, f32::NAN),
        820.0,
        540.0
    ));
}

#[test]
fn windows_reveal_formats_select_arg_and_handles_roots() {
    let dir = std::env::temp_dir();
    let file = dir.join("bento_reveal_probe.txt");
    std::fs::write(&file, b"ok").expect("create temp probe file");
    let raw = windows_select_raw_arg(&file).expect("raw /select arg");
    assert!(raw.starts_with("/select,\""));
    assert!(raw.ends_with('"'));
    assert!(!raw["/select,".len()..].contains('/'));
    let _ = std::fs::remove_file(&file);

    // Existing path with forward slashes gets normalized to backslashes.
    let forward_path_str = file.to_string_lossy().replace('\\', "/");
    std::fs::write(&file, b"ok").expect("recreate temp probe file");
    let raw_forward =
        windows_select_raw_arg(Path::new(&forward_path_str)).expect("normalized /select arg");
    assert!(raw_forward.starts_with("/select,\""));
    assert!(!raw_forward["/select,".len()..].contains('/'));
    let _ = std::fs::remove_file(&file);

    // Missing file inside an existing parent directory falls back to the parent directory.
    let missing = dir.join("bento_missing_probe_99999.txt");
    assert_eq!(windows_select_raw_arg(&missing), None);
    assert_eq!(windows_fallback_dir(&missing), Some(dir.as_path()));

    assert_eq!(windows_select_raw_arg(Path::new("")), None);
    #[cfg(windows)]
    {
        assert_eq!(windows_select_raw_arg(Path::new("C:\\")), None);
        assert_eq!(
            windows_fallback_dir(Path::new("C:\\")),
            Some(Path::new("C:\\"))
        );
    }
    #[cfg(not(windows))]
    {
        assert_eq!(windows_select_raw_arg(Path::new("/")), None);
        assert_eq!(
            windows_fallback_dir(Path::new("/")),
            Some(Path::new("/"))
        );
    }
    assert_eq!(linux_reveal_dir(Path::new("file.txt")), Path::new("."));
    assert_eq!(
        linux_reveal_dir(Path::new("/tmp/test/file.txt")),
        Path::new("/tmp/test")
    );
}

#[test]
fn validate_local_file_path_rejects_empty_nul_and_missing_files() {
    let empty_err = validate_local_file_path(Path::new("")).unwrap_err();
    assert_eq!(empty_err.kind(), std::io::ErrorKind::InvalidInput);

    let nul_err = validate_local_file_path(Path::new("bad\0file.txt")).unwrap_err();
    assert_eq!(nul_err.kind(), std::io::ErrorKind::InvalidInput);

    let missing = std::env::temp_dir().join("bento_nonexistent_open_probe_99999.txt");
    let missing_err = validate_local_file_path(&missing).unwrap_err();
    assert_eq!(missing_err.kind(), std::io::ErrorKind::NotFound);

    #[cfg(windows)]
    {
        assert_eq!(
            open_local_file(Path::new("")).unwrap_err().kind(),
            std::io::ErrorKind::InvalidInput
        );
        assert_eq!(
            open_local_file(&missing).unwrap_err().kind(),
            std::io::ErrorKind::NotFound
        );
    }
}
