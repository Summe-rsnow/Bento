//! Persistent cross-app settings store unifying theme mode, dynamic accent color,
//! font scale, locale, window close behavior, Motion 2.1 preference, and desktop keymap.

use nsh_core::prelude::*;
use nsh_core::storage::Storage;
use serde::{Deserialize, Serialize};

use crate::i18n::{BentoLocale, set_bento_locale};
#[cfg(feature = "keymap")]
use crate::keymap::{DesktopKeymap, PersistedKeymap};
use crate::motion::{MotionPreference, set_motion_preference};
use crate::shell::{CloseBehavior, ThemeMode};
use crate::theme_accent::{bind_accent_theme, clamp_font_scale, normalize_hex};

fn normalize_accent_value(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("default") {
        return "default".to_owned();
    }
    if trimmed.eq_ignore_ascii_case("system") {
        return "system".to_owned();
    }
    normalize_hex(trimmed).unwrap_or_else(|| trimmed.to_ascii_lowercase())
}

/// Serializable common application settings persisted via `nsh_core::storage::Storage`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettingsData {
    pub theme_mode: ThemeMode,
    pub accent: String,
    pub font_scale: Option<f32>,
    pub locale: BentoLocale,
    pub close_behavior: CloseBehavior,
    pub motion_preference: MotionPreference,
    #[cfg(feature = "keymap")]
    pub keymap: PersistedKeymap,
}

impl Default for AppSettingsData {
    fn default() -> Self {
        Self {
            theme_mode: ThemeMode::System,
            accent: "default".to_owned(),
            font_scale: None,
            locale: BentoLocale::ZhCn,
            close_behavior: CloseBehavior::Ask,
            motion_preference: MotionPreference::System,
            #[cfg(feature = "keymap")]
            keymap: PersistedKeymap::default(),
        }
    }
}

/// Reactive settings store backed by a private [`Signal<AppSettingsData>`] and
/// persisted to [`Storage`] on every command mutation.
#[derive(Clone, Copy)]
pub struct AppSettingsStore {
    storage_key: &'static str,
    data: Signal<AppSettingsData>,
}

impl AppSettingsStore {
    /// Loads [`AppSettingsData`] from `storage_key` (falling back to `defaults` on
    /// first run or malformed JSON) and immediately applies theme/locale/motion/font scale.
    pub fn load_or_default(storage_key: &'static str, defaults: AppSettingsData) -> Self {
        let loaded = Storage::get_item(storage_key)
            .and_then(|raw| serde_json::from_str::<AppSettingsData>(&raw).ok())
            .map(|mut parsed| {
                parsed.accent = normalize_accent_value(&parsed.accent);
                parsed.font_scale = clamp_font_scale(parsed.font_scale);
                parsed
            })
            .unwrap_or(defaults);
        let store = Self {
            storage_key,
            data: signal(loaded),
        };
        store.apply_all();
        store
    }

    /// Returns a cloned snapshot tracking reactive reads.
    pub fn snapshot(&self) -> AppSettingsData {
        self.data.get()
    }

    /// Returns a cloned snapshot without registering a reactive dependency.
    pub fn snapshot_untracked(&self) -> AppSettingsData {
        self.data.get_untracked()
    }

    pub fn theme_mode(&self) -> ThemeMode {
        self.data.with(|d| d.theme_mode)
    }

    pub fn accent(&self) -> String {
        self.data.with(|d| d.accent.clone())
    }

    pub fn font_scale(&self) -> Option<f32> {
        self.data.with(|d| d.font_scale)
    }

    pub fn locale(&self) -> BentoLocale {
        self.data.with(|d| d.locale)
    }

    pub fn close_behavior(&self) -> CloseBehavior {
        self.data.with(|d| d.close_behavior)
    }

    pub fn motion_preference(&self) -> MotionPreference {
        self.data.with(|d| d.motion_preference)
    }

    #[cfg(feature = "keymap")]
    pub fn keymap(&self) -> PersistedKeymap {
        self.data.with(|d| d.keymap.clone())
    }

    /// Mutates settings atomically, applies runtime effects, and persists JSON to [`Storage`].
    pub fn update(&self, mutate: impl FnOnce(&mut AppSettingsData)) {
        self.data.update(mutate);
        let snap = self.data.get_untracked();
        apply_side_effects(&snap);
        self.persist(&snap);
    }

    pub fn set_theme_mode(&self, mode: ThemeMode) {
        self.update(|d| d.theme_mode = mode);
    }

    pub fn set_accent(&self, accent: impl Into<String>) {
        let normalized = normalize_accent_value(&accent.into());
        self.update(|d| d.accent = normalized);
    }

    pub fn set_font_scale(&self, scale: Option<f32>) {
        let clamped = clamp_font_scale(scale);
        self.update(|d| d.font_scale = clamped);
    }

    pub fn set_locale(&self, locale: BentoLocale) {
        self.update(|d| d.locale = locale);
    }

    pub fn set_close_behavior(&self, behavior: CloseBehavior) {
        self.update(|d| d.close_behavior = behavior);
    }

    pub fn set_motion_preference(&self, preference: MotionPreference) {
        self.update(|d| d.motion_preference = preference);
    }

    #[cfg(feature = "keymap")]
    pub fn set_keymap(&self, keymap: PersistedKeymap) {
        self.update(|d| d.keymap = keymap);
    }

    /// Captures the current overrides from a [`DesktopKeymap`] registry and persists them.
    #[cfg(feature = "keymap")]
    pub fn sync_keymap(&self, registry: &DesktopKeymap) {
        self.set_keymap(registry.to_persisted());
    }

    /// Applies theme mode, locale, motion preference, and font scale to the active NSH surface.
    pub fn apply_all(&self) {
        apply_side_effects(&self.data.get_untracked());
    }

    /// Reactively binds [`bind_accent_theme`] to `self.accent()` inside a window/root component.
    pub fn bind_accent(&self, base_theme_json: &'static str) {
        let store = *self;
        bind_accent_theme(base_theme_json, move || store.accent());
    }

    fn persist(&self, snap: &AppSettingsData) {
        if let Ok(json) = serde_json::to_string(snap) {
            let _ = Storage::set_item(self.storage_key, json);
        }
    }
}

fn apply_side_effects(snap: &AppSettingsData) {
    snap.theme_mode.apply();
    set_bento_locale(snap.locale);
    set_motion_preference(snap.motion_preference);
    crate::theme_accent::apply_font_scale(snap.font_scale);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::motion_preference;
    use crate::testing::MemoryStorage;

    #[test]
    fn settings_store_loads_defaults_mutates_applies_and_persists() {
        use nsh_core::element::Root;
        use nsh_core::{ApproxTextEngine, Core};

        let storage = MemoryStorage::new();
        let mut core = Core::new(ApproxTextEngine, size(px(800.0), px(600.0)));
        core.set_storage(Some(storage.clone()));

        #[component]
        fn Harness() -> impl IntoElement {
            let store = AppSettingsStore::load_or_default(
                "test.app.settings",
                AppSettingsData {
                    accent: "matcha".into(),
                    ..Default::default()
                },
            );
            assert_eq!(store.accent(), "matcha");
            assert_eq!(store.locale(), BentoLocale::ZhCn);

            store.set_locale(BentoLocale::EnUs);
            store.set_motion_preference(MotionPreference::Reduced);
            store.set_font_scale(Some(1.25));
            store.set_close_behavior(CloseBehavior::Tray);
            store.set_theme_mode(ThemeMode::Dark);
            assert_eq!(motion_preference(), MotionPreference::Reduced);

            // Unified clamp matches theme_accent::MAX_FONT_SCALE (1.60) and rejects non-finite/non-positive values.
            store.set_font_scale(Some(1.75));
            assert_eq!(
                store.font_scale(),
                Some(crate::theme_accent::MAX_FONT_SCALE)
            );
            store.set_font_scale(Some(f32::NAN));
            assert_eq!(store.font_scale(), None);
            store.set_font_scale(Some(1.25));

            let reloaded =
                AppSettingsStore::load_or_default("test.app.settings", AppSettingsData::default());
            assert_eq!(reloaded.locale(), BentoLocale::EnUs);
            assert_eq!(reloaded.motion_preference(), MotionPreference::Reduced);
            assert_eq!(reloaded.font_scale(), Some(1.25));
            assert_eq!(reloaded.close_behavior(), CloseBehavior::Tray);
            assert_eq!(reloaded.theme_mode(), ThemeMode::Dark);

            view()
        }

        core.mount_root(&Root::of::<Harness>());
        let _ = core.commit();
        assert!(storage.get("test.app.settings").is_some());
    }
}
