//! Cross-platform system status reader (local wall-clock time & battery level).
//!
//! NSH 0.9.0 does not expose a built-in battery API, so Bento provides a thin,
//! zero-extra-dependency abstraction across Windows, macOS, Linux, and Android
//! that returns `None` on desktops without batteries or unsupported platforms.

/// Battery charge snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatteryState {
    /// Charge percentage clamped to `0..=100`.
    pub percent: u8,
    /// `true` when plugged in / actively charging.
    pub charging: bool,
}

/// Combined local time + optional battery state for reader status bars.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemStatusSnapshot {
    /// Local wall-clock time formatted as `"HH:MM"`.
    pub time_hhmm: String,
    /// Current battery level and charging state, or `None` if unavailable.
    pub battery: Option<BatteryState>,
}

/// Reads the current local time (`HH:MM`) and battery status.
pub fn read_system_status() -> SystemStatusSnapshot {
    SystemStatusSnapshot {
        time_hhmm: current_time_hhmm(),
        battery: read_battery(),
    }
}

/// Returns the local wall-clock time formatted as `"HH:MM"`.
pub fn current_time_hhmm() -> String {
    #[cfg(target_os = "windows")]
    {
        #[repr(C)]
        struct SystemTimeWin {
            year: u16,
            month: u16,
            day_of_week: u16,
            day: u16,
            hour: u16,
            minute: u16,
            second: u16,
            milliseconds: u16,
        }
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetLocalTime(lp_system_time: *mut SystemTimeWin);
        }
        let mut st = SystemTimeWin {
            year: 0,
            month: 0,
            day_of_week: 0,
            day: 0,
            hour: 0,
            minute: 0,
            second: 0,
            milliseconds: 0,
        };
        unsafe {
            GetLocalTime(&mut st);
        }
        format!("{:02}:{:02}", st.hour % 24, st.minute % 60)
    }

    #[cfg(unix)]
    {
        let now = unsafe { libc::time(std::ptr::null_mut()) };
        let mut tm = std::mem::MaybeUninit::<libc::tm>::zeroed();
        let ptr = unsafe { libc::localtime_r(&now, tm.as_mut_ptr()) };
        if !ptr.is_null() {
            let tm = unsafe { tm.assume_init() };
            return format!(
                "{:02}:{:02}",
                tm.tm_hour.clamp(0, 23),
                tm.tm_min.clamp(0, 59)
            );
        }
        "--:--".to_string()
    }

    #[cfg(not(any(target_os = "windows", unix)))]
    {
        "--:--".to_string()
    }
}

/// Reads the current battery percentage and charging status, returning `None`
/// on desktop systems without a battery or when unavailable.
pub fn read_battery() -> Option<BatteryState> {
    #[cfg(target_os = "windows")]
    {
        #[repr(C)]
        struct SystemPowerStatus {
            ac_line_status: u8,
            battery_flag: u8,
            battery_life_percent: u8,
            system_status_flag: u8,
            battery_life_time: u32,
            battery_full_life_time: u32,
        }
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetSystemPowerStatus(lp_system_power_status: *mut SystemPowerStatus) -> i32;
        }
        let mut status = SystemPowerStatus {
            ac_line_status: 255,
            battery_flag: 255,
            battery_life_percent: 255,
            system_status_flag: 0,
            battery_life_time: u32::MAX,
            battery_full_life_time: u32::MAX,
        };
        let ok = unsafe { GetSystemPowerStatus(&mut status) };
        if ok == 0 {
            return None;
        }
        // 128 = No system battery; 255 = Unknown status
        if status.battery_flag & 128 != 0 || status.battery_life_percent == 255 {
            return None;
        }
        let charging = status.ac_line_status == 1 || (status.battery_flag & 8 != 0);
        Some(BatteryState {
            percent: status.battery_life_percent.min(100),
            charging,
        })
    }

    #[cfg(target_os = "linux")]
    {
        read_sysfs_battery()
    }

    #[cfg(target_os = "android")]
    {
        read_android_battery().or_else(read_sysfs_battery)
    }

    #[cfg(target_os = "macos")]
    {
        read_macos_battery()
    }

    #[cfg(not(any(
        target_os = "windows",
        target_os = "linux",
        target_os = "android",
        target_os = "macos"
    )))]
    {
        None
    }
}

#[cfg(target_os = "android")]
fn read_android_battery() -> Option<BatteryState> {
    use jni::objects::{JObject, JValue};
    use jni::sys::jint;

    let ctx = ndk_context::android_context();
    let vm_ptr = ctx.vm();
    let app_ptr = ctx.context();
    if vm_ptr.is_null() || app_ptr.is_null() {
        return None;
    }

    let vm = unsafe { jni::JavaVM::from_raw(vm_ptr.cast()) }.ok()?;
    let mut env = vm.attach_current_thread().ok()?;
    // SAFETY: `ndk_context` stores a valid global reference to Android's Application Context
    // owned by the host runtime; `jni::objects::JObject::from_raw` is non-owning and does not
    // delete the Java reference on drop.
    let app = unsafe { JObject::from_raw(app_ptr.cast()) };

    // Run all JNI calls inside a bounded local frame so periodic 30s polls never leak local refs.
    let result = env.with_local_frame(24, |env| -> jni::errors::Result<Option<BatteryState>> {
        // 1. Primary path: official public sticky broadcast `ACTION_BATTERY_CHANGED`
        let sticky_res: Option<BatteryState> = (|| {
            let action = env.new_string("android.intent.action.BATTERY_CHANGED").ok()?;
            let filter = env
                .new_object(
                    "android/content/IntentFilter",
                    "(Ljava/lang/String;)V",
                    &[JValue::Object(&action)],
                )
                .ok()?;
            let null_receiver = JObject::null();
            let intent = env
                .call_method(
                    &app,
                    "registerReceiver",
                    "(Landroid/content/BroadcastReceiver;Landroid/content/IntentFilter;)Landroid/content/Intent;",
                    &[JValue::Object(&null_receiver), JValue::Object(&filter)],
                )
                .ok()?
                .l()
                .ok()?;
            if intent.is_null() {
                return None;
            }

            let key_level = env.new_string("level").ok()?;
            let level = env
                .call_method(
                    &intent,
                    "getIntExtra",
                    "(Ljava/lang/String;I)I",
                    &[JValue::Object(&key_level), JValue::Int(-1)],
                )
                .ok()?
                .i()
                .ok()?;

            let key_scale = env.new_string("scale").ok()?;
            let scale = env
                .call_method(
                    &intent,
                    "getIntExtra",
                    "(Ljava/lang/String;I)I",
                    &[JValue::Object(&key_scale), JValue::Int(100)],
                )
                .ok()?
                .i()
                .ok()?;

            if level < 0 || scale <= 0 {
                return None;
            }

            let key_status = env.new_string("status").ok()?;
            let status = env
                .call_method(
                    &intent,
                    "getIntExtra",
                    "(Ljava/lang/String;I)I",
                    &[JValue::Object(&key_status), JValue::Int(-1)],
                )
                .ok()
                .and_then(|v| v.i().ok())
                .unwrap_or(-1);

            // BatteryManager.BATTERY_STATUS_CHARGING = 2, BATTERY_STATUS_FULL = 5
            let charging = status == 2 || status == 5;
            let pct = ((level as f32 * 100.0) / (scale as f32))
                .round()
                .clamp(0.0, 100.0) as u8;
            Some(BatteryState {
                percent: pct,
                charging,
            })
        })();

        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_clear();
        }
        if sticky_res.is_some() {
            return Ok(sticky_res);
        }

        // 2. Fallback path: `BatteryManager.getIntProperty(BATTERY_PROPERTY_CAPACITY)`
        let bm_res: Option<BatteryState> = (|| {
            let svc_name = env.new_string("batterymanager").ok()?;
            let bm = env
                .call_method(
                    &app,
                    "getSystemService",
                    "(Ljava/lang/String;)Ljava/lang/Object;",
                    &[JValue::Object(&svc_name)],
                )
                .ok()?
                .l()
                .ok()?;
            if bm.is_null() {
                return None;
            }

            const BATTERY_PROPERTY_CAPACITY: jint = 4;
            let cap = env
                .call_method(
                    &bm,
                    "getIntProperty",
                    "(I)I",
                    &[JValue::Int(BATTERY_PROPERTY_CAPACITY)],
                )
                .ok()?
                .i()
                .ok()?;
            if !(0..=100).contains(&cap) {
                return None;
            }

            let charging = env
                .call_method(&bm, "isCharging", "()Z", &[])
                .ok()
                .and_then(|v| v.z().ok())
                .unwrap_or(false);

            Some(BatteryState {
                percent: cap as u8,
                charging,
            })
        })();

        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_clear();
        }
        Ok(bm_res)
    });

    result.ok().flatten()
}

#[cfg(any(target_os = "linux", target_os = "android"))]
fn read_battery_dir(dir: &std::path::Path) -> Option<BatteryState> {
    let cap_str = std::fs::read_to_string(dir.join("capacity")).ok()?;
    let percent = cap_str.trim().parse::<u8>().ok()?.min(100);
    let status_str = std::fs::read_to_string(dir.join("status")).unwrap_or_default();
    let st = status_str.trim().to_ascii_lowercase();
    let charging = st == "charging" || st == "full";
    Some(BatteryState { percent, charging })
}

#[cfg(any(target_os = "linux", target_os = "android"))]
fn read_sysfs_battery() -> Option<BatteryState> {
    // Probe direct well-known paths first: Android SELinux often denies read_dir
    // on /sys/class/power_supply even when direct file reads succeed.
    for name in ["battery", "Battery", "BAT0", "BAT1", "bms"] {
        let dir = std::path::Path::new("/sys/class/power_supply").join(name);
        if let Some(state) = read_battery_dir(&dir) {
            return Some(state);
        }
    }
    let base = std::path::Path::new("/sys/class/power_supply");
    let entries = std::fs::read_dir(base).ok()?;
    for entry in entries.flatten() {
        let dir = entry.path();
        let kind = std::fs::read_to_string(dir.join("type")).unwrap_or_default();
        if !kind.trim().eq_ignore_ascii_case("battery") {
            continue;
        }
        let scope = std::fs::read_to_string(dir.join("scope")).unwrap_or_default();
        if scope.trim().eq_ignore_ascii_case("device") {
            continue;
        }
        if let Some(state) = read_battery_dir(&dir) {
            return Some(state);
        }
    }
    None
}

#[cfg(any(target_os = "macos", test))]
fn parse_macos_pmset(text: &str) -> Option<BatteryState> {
    let pct_pos = text.find('%')?;
    let before = &text[..pct_pos];
    let digits: String = before
        .chars()
        .rev()
        .take_while(|c| c.is_ascii_digit())
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    let percent = digits.parse::<u8>().ok()?.min(100);
    let lower = text.to_ascii_lowercase();
    let discharging = lower.contains("discharging");
    let charging = !discharging
        && (lower.contains("; charging;")
            || lower.contains("; charged;")
            || lower.contains("finishing charge;")
            || lower.contains("ac power"));
    Some(BatteryState { percent, charging })
}

#[cfg(target_os = "macos")]
fn read_macos_battery() -> Option<BatteryState> {
    let out = std::process::Command::new("pmset")
        .args(["-g", "batt"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    parse_macos_pmset(&text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_hhmm_has_valid_format() {
        let t = current_time_hhmm();
        assert_eq!(t.len(), 5, "expected HH:MM, got {t}");
        assert_eq!(&t[2..3], ":");
        let hh: u8 = t[0..2].parse().expect("valid hour");
        let mm: u8 = t[3..5].parse().expect("valid minute");
        assert!(hh < 24);
        assert!(mm < 60);
    }

    #[test]
    fn battery_read_never_panics() {
        if let Some(b) = read_battery() {
            assert!(b.percent <= 100);
        }
    }

    #[test]
    fn parses_macos_pmset_states() {
        let discharging = "Now drawing from 'Battery Power'\n -InternalBattery-0 (id=123)\t85%; discharging; 5:32 remaining present: true\n";
        assert_eq!(
            parse_macos_pmset(discharging),
            Some(BatteryState {
                percent: 85,
                charging: false
            })
        );

        let charging = "Now drawing from 'AC Power'\n -InternalBattery-0 (id=123)\t42%; charging; 1:12 remaining present: true\n";
        assert_eq!(
            parse_macos_pmset(charging),
            Some(BatteryState {
                percent: 42,
                charging: true
            })
        );

        let charged = "Now drawing from 'AC Power'\n -InternalBattery-0 (id=123)\t100%; charged; 0:00 remaining present: true\n";
        assert_eq!(
            parse_macos_pmset(charged),
            Some(BatteryState {
                percent: 100,
                charging: true
            })
        );

        assert_eq!(parse_macos_pmset("Now drawing from 'AC Power'\n"), None);
    }
}
