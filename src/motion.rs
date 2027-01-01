//! Bento Motion 2.0 contract: semantic timing presets, reactive `reduce_motion()`
//! helpers, layout/shared-element transitions, and spring defaults.
//!
//! Legacy constants in `bento::ui` (`MOTION_INSTANT_MS`, `MOTION_FAST_MS`,
//! `MOTION_BASE_MS`, `MOTION_SLOW_MS`) remain unchanged for backward compatibility.

use std::sync::atomic::{AtomicBool, Ordering};

use nsh_core::prelude::*;
use nsh_core::{LayoutAnimation, LayoutCurve, LayoutTransition};
use serde::{Deserialize, Serialize};

/// `I` (Instant): focus rings, disabled states, hit-testing, and 1:1 drag tracking.
pub const INSTANT_MS: f32 = 0.0;
/// `P` (Press): pointer press down / release settle and button press scale.
pub const PRESS_DOWN_MS: f32 = 80.0;
pub const PRESS_RELEASE_MS: f32 = 120.0;
pub const PRESS_SCALE: f32 = 0.97;
pub const PRESS_ICON_SCALE: f32 = 0.95;
/// `H` (Hover): pointer-only hover wash.
pub const HOVER_MS: f32 = 120.0;
/// `G` (Glyph / Label Swap): cross-fading icons/text in a fixed-width slot.
pub const SWAP_MS: f32 = 150.0;
/// `S` (Selection): single sliding selection pill, tab indicator, or switch thumb.
pub const SELECTION_MS: f32 = 180.0;
/// `O` (Overlay): menus, popovers, dialogs, sheets, and toasts.
pub const OVERLAY_ENTER_MS: f32 = 200.0;
pub const OVERLAY_EXIT_MS: f32 = 140.0;
pub const OVERLAY_SHIFT_PT: f32 = 6.0;
pub const DIALOG_ENTER_SCALE: f32 = 0.97;
/// `L` (Layout): user-triggered one-shot local layout adjustments.
pub const LAYOUT_MS: f32 = 220.0;
/// `N` (Navigation): page fade + subtle directional offset.
pub const NAVIGATION_MS: f32 = 260.0;
pub const NAVIGATION_SHIFT_PT: f32 = 8.0;
/// `X` (Shared Element): continuous bounds/clip/radius handoff between mounted endpoints.
pub const SHARED_ELEMENT_MS: f32 = 300.0;
/// `D` (Drag Release): velocity-driven critically damped spring response.
pub const DRAG_RELEASE_MAX_MS: f32 = 300.0;
/// `B` (Busy): calm spinner / pulse cycle duration.
pub const BUSY_CYCLE_MS: f32 = 1000.0;
/// Hover intent delay before showing desktop tooltips.
pub const TOOLTIP_INTENT_DELAY_MS: f64 = 400.0;

/// Semantic Motion 2.0 preset categories (`I`, `P`, `H`, `G`, `S`, `O`, `L`, `N`, `X`, `D`, `B`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MotionToken {
    /// `I`: `0ms` immediate updates (focus, disabled, 1:1 drag).
    Instant,
    /// `P`: `80ms` down / `120ms` release feedback.
    Press,
    /// `H`: `120ms` pointer hover wash.
    Hover,
    /// `G`: `150ms` in-slot icon/text cross-fade.
    Swap,
    /// `S`: `180ms` sliding selection indicator or switch thumb.
    Selection,
    /// `O` (enter): `200ms` overlay/menu/dialog entrance.
    OverlayEnter,
    /// `O` (exit): `140ms` overlay/menu/dialog exit.
    OverlayExit,
    /// `L`: `220ms` user-triggered one-shot layout adjustment.
    Layout,
    /// `N`: `260ms` page navigation transition.
    Navigation,
    /// `X`: `300ms` shared-element transition.
    SharedElement,
    /// `D`: `<=300ms` critically damped drag-release settle.
    DragRelease,
    /// `B`: `~1000ms` busy indicator cycle.
    Busy,
}

impl MotionToken {
    /// Short Motion 2.0 specification code (`"I"`, `"P"`, ..., `"B"`).
    pub const fn code(self) -> &'static str {
        match self {
            Self::Instant => "I",
            Self::Press => "P",
            Self::Hover => "H",
            Self::Swap => "G",
            Self::Selection => "S",
            Self::OverlayEnter | Self::OverlayExit => "O",
            Self::Layout => "L",
            Self::Navigation => "N",
            Self::SharedElement => "X",
            Self::DragRelease => "D",
            Self::Busy => "B",
        }
    }

    /// Base duration in milliseconds when reduced motion is inactive.
    pub const fn duration_ms(self) -> f32 {
        match self {
            Self::Instant => INSTANT_MS,
            Self::Press => PRESS_RELEASE_MS,
            Self::Hover => HOVER_MS,
            Self::Swap => SWAP_MS,
            Self::Selection => SELECTION_MS,
            Self::OverlayEnter => OVERLAY_ENTER_MS,
            Self::OverlayExit => OVERLAY_EXIT_MS,
            Self::Layout => LAYOUT_MS,
            Self::Navigation => NAVIGATION_MS,
            Self::SharedElement => SHARED_ELEMENT_MS,
            Self::DragRelease => DRAG_RELEASE_MAX_MS,
            Self::Busy => BUSY_CYCLE_MS,
        }
    }
}

#[derive(Default, Clone, Copy)]
struct SimulatedReduceMotion(bool);

/// User-configurable 3-state motion preference (`System` / `Full` / `Reduced`).
///
/// Combines with the OS `reduce_motion()` setting:
/// - `System`: follows OS `reduce_motion()`
/// - `Full`: enables full motion unless OS accessibility forces reduced motion
/// - `Reduced`: forces reduced motion and disables glass effects regardless of OS setting
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MotionPreference {
    #[default]
    System,
    Full,
    Reduced,
}

impl MotionPreference {
    /// Parses a persisted string key (`"system"`, `"full"`, or `"reduced"`).
    pub fn from_key(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "full" => Self::Full,
            "reduced" | "reduce" => Self::Reduced,
            _ => Self::System,
        }
    }

    /// Canonical lowercase persistence key.
    pub const fn as_key(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Full => "full",
            Self::Reduced => "reduced",
        }
    }
}

nsh_core::static_reactive!(MotionPreference: MotionPreference);

#[derive(Default, Clone, Copy)]
struct AppMotionPreference(MotionPreference);

/// Updates the surface-global [`MotionPreference`].
pub fn set_motion_preference(pref: MotionPreference) {
    if let Some(sig) = try_global::<AppMotionPreference>() {
        sig.set(AppMotionPreference(pref));
    }
}

/// Reactively reads the surface-global [`MotionPreference`] (defaults to [`MotionPreference::System`]).
pub fn motion_preference() -> MotionPreference {
    try_global::<AppMotionPreference>()
        .map(|s| s.get().0)
        .unwrap_or_default()
}

/// Reads the surface-global [`MotionPreference`] without creating a reactive subscription.
pub fn motion_preference_untracked() -> MotionPreference {
    try_global::<AppMotionPreference>()
        .map(|s| s.get_untracked().0)
        .unwrap_or_default()
}

/// Enables or clears an in-surface simulated `reduce_motion` override (useful in
/// the component gallery and tests). System `reduce_motion()` always takes precedence:
/// setting simulation to `false` never disables OS-level reduced motion.
pub fn set_simulated_reduce_motion(enabled: bool) {
    if let Some(sig) = try_global::<SimulatedReduceMotion>() {
        sig.set(SimulatedReduceMotion(enabled));
    }
}

/// Reads the surface-global simulated `reduce_motion` override reactively.
pub fn simulated_reduce_motion() -> bool {
    try_global::<SimulatedReduceMotion>()
        .map(|s| s.get().0)
        .unwrap_or(false)
}

/// Reactively returns `true` when OS [`reduce_motion()`], [`set_simulated_reduce_motion`],
/// or [`MotionPreference::Reduced`] is active.
///
/// NSH 0.12.0 natively honors OS `reduce_motion()` inside `LayoutAnimation` and
/// `ShaderTransition` (`#8311`, `#8998`); this unified helper remains essential for Bento's
/// 3-state [`MotionPreference::Reduced`] override and gallery simulation.
/// Always call this inside reactive closures (`move || ...`, `style_with`, `effect`)
/// rather than snapshotting once at component mount.
pub fn is_reduced_motion() -> bool {
    reduce_motion() || simulated_reduce_motion() || motion_preference() == MotionPreference::Reduced
}

/// Reactively returns `true` when progressive glass materials (`GlassEffect`) may be
/// rendered; enabled on Android 13+ as well since NSH 0.11.0+ fixed backdrop blur under
/// held stretch overscroll (`#7331`) and moved shaders to a dedicated thread (`#7315`).
/// Falls back to `false` whenever [`is_reduced_motion()`] is active.
pub fn is_glass_enabled() -> bool {
    !is_reduced_motion()
}

static HAPTICS_ENABLED: AtomicBool = AtomicBool::new(false);

#[derive(Default, Clone, Copy)]
struct AppHapticsEnabled(bool);

/// Enables or disables optional UI/reader haptics globally (defaults to `false` on mobile).
pub fn set_haptics_enabled(enabled: bool) {
    HAPTICS_ENABLED.store(enabled, Ordering::Relaxed);
    if let Some(sig) = try_global::<AppHapticsEnabled>() {
        sig.set(AppHapticsEnabled(enabled));
    }
}

/// Returns whether UI/reader haptics are enabled (defaults to `false`).
pub fn haptics_enabled() -> bool {
    if let Some(sig) = try_global::<AppHapticsEnabled>() {
        return sig.get().0;
    }
    HAPTICS_ENABLED.load(Ordering::Relaxed)
}

/// Reads whether haptics are enabled without creating a reactive subscription.
pub fn haptics_enabled_untracked() -> bool {
    HAPTICS_ENABLED.load(Ordering::Relaxed)
}

/// Triggers haptic feedback only when [`haptics_enabled()`] is `true`.
pub fn trigger_haptic(kind: nsh_core::Haptic) {
    if haptics_enabled_untracked() {
        haptic(kind);
    }
}

/// Returns `glass` when [`is_glass_enabled()`] is true, or `GlassEffect::None` otherwise.
pub fn effective_glass(glass: impl Into<nsh_core::Glass>) -> nsh_core::Glass {
    if is_glass_enabled() {
        glass.into()
    } else {
        nsh_core::GlassEffect::None.into()
    }
}

/// Returns `ScreenAnimation::Shared` when motion is enabled, or `ScreenAnimation::None`
/// under [`is_reduced_motion()`].
pub fn shared_screen_animation() -> ScreenAnimation {
    if is_reduced_motion() {
        ScreenAnimation::None
    } else {
        ScreenAnimation::Shared
    }
}

/// Returns `ScreenAnimation::Slide` when motion is enabled, or `ScreenAnimation::None`
/// under [`is_reduced_motion()`]. Explicit `Slide` keeps desktop `NavStack` transitions
/// animated after NSH 0.11.0 changed `ScreenAnimation::Default` to instant on desktop (`#7443`).
pub fn slide_screen_animation() -> ScreenAnimation {
    if is_reduced_motion() {
        ScreenAnimation::None
    } else {
        ScreenAnimation::Slide
    }
}

/// Returns `0.0` when [`is_reduced_motion()`] is active, otherwise `ms`.
pub fn effective_duration(ms: f32) -> f32 {
    if is_reduced_motion() {
        0.0
    } else {
        ms.max(0.0)
    }
}

/// Returns `0.0` when [`is_reduced_motion()`] is active, otherwise `token.duration_ms()`.
pub fn effective_duration_for(token: MotionToken) -> f32 {
    effective_duration(token.duration_ms())
}

/// Returns `1.0` when [`is_reduced_motion()`] is active, otherwise `active_scale`.
pub fn effective_scale(active_scale: f32) -> f32 {
    if is_reduced_motion() {
        1.0
    } else {
        active_scale
    }
}

/// Builds a [`LayoutAnimation`] for `token`, collapsing to empty (instant) when
/// [`is_reduced_motion()`] is active.
///
/// NSH 0.12.0 also applies OS Reduce Motion natively to `LayoutAnimation` and supports
/// mid-animation interruption/redirection in place; checking [`is_reduced_motion()`] keeps
/// Bento's 3-state [`MotionPreference::Reduced`] and unit tests deterministic.
pub fn layout_animation(token: MotionToken) -> LayoutAnimation {
    if is_reduced_motion() {
        return LayoutAnimation::default();
    }
    let ms = token.duration_ms();
    if ms <= 0.0 {
        return LayoutAnimation::default();
    }
    LayoutAnimation::all(LayoutTransition::new(LayoutCurve::EaseInEaseOut, ms))
}

/// Triggers a one-shot [`animate_layout`] for user-initiated local layout changes
/// (`L` by default). Does nothing when [`is_reduced_motion()`] is active.
pub fn trigger_layout_animation(token: MotionToken) {
    if !is_reduced_motion() && token.duration_ms() > 0.0 {
        animate_layout(layout_animation(token));
    }
}

/// Returns a [`LayoutTransition`] for shared-element pairing (`X`), or `None` when
/// [`is_reduced_motion()`] is active.
pub fn shared_element_transition() -> Option<LayoutTransition> {
    if is_reduced_motion() {
        None
    } else {
        Some(LayoutTransition::new(
            LayoutCurve::EaseInEaseOut,
            SHARED_ELEMENT_MS,
        ))
    }
}

/// Wraps a `shared_element` node as the sole child of an unclipped slot container.
///
/// Prevents `nsh-core`'s `lift_shared` (`set_shared_z`) from emitting `MountItem::Insert`
/// (restack) on the animating node itself when it has later siblings — kept as a defensive
/// wrapper after NSH 0.12.0 interrupted-motion improvements until verified on Android devices.
pub fn shared_element_slot(child: impl IntoElement) -> View {
    view().w_full().h_full().child(child)
}

/// Standard `O` modal dialog entrance motion (`200ms` EaseOut, `0.97 -> 1.0` scale + `6pt` rise).
/// `Motion::entering` honors NSH `reduce_motion()` natively; callers also gated by
/// [`is_reduced_motion()`] skip binding when simulated reduction is enabled.
pub fn dialog_enter_motion() -> MotionSpec {
    let timing = KeyframeTiming::new(OVERLAY_ENTER_MS).easing(Easing::EaseOut);
    MotionSpec::new(timing)
        .values(MotionChannel::Opacity, [0.0, 1.0])
        .values(MotionChannel::Scale, [DIALOG_ENTER_SCALE, 1.0])
        .values(MotionChannel::TranslateY, [OVERLAY_SHIFT_PT, 0.0])
}

/// Standard `O` bottom sheet entrance motion (`200ms` EaseOut, `24pt` vertical rise + fade).
pub fn sheet_enter_motion() -> MotionSpec {
    let timing = KeyframeTiming::new(OVERLAY_ENTER_MS).easing(Easing::EaseOut);
    MotionSpec::new(timing)
        .values(MotionChannel::Opacity, [0.0, 1.0])
        .values(MotionChannel::TranslateY, [24.0, 0.0])
}

/// Critically damped spring (`no overshoot`) for drag-release settles (`D`).
pub fn drag_release_spring() -> Spring {
    Spring::new(DRAG_RELEASE_MAX_MS)
}

/// Critically damped drag-release spring (`D`) seeded with initial pointer `velocity` (pt/s).
pub fn drag_release_spring_with_velocity(velocity: f32) -> Spring {
    let mut s = drag_release_spring();
    s.velocity = Some(velocity);
    s
}

/// Crisp critically damped physical spring (`P`) for tactile button press settle.
pub fn press_spring(velocity: Option<f32>) -> Spring {
    let mut s = Spring::new(140.0).damping_ratio(1.0);
    s.velocity = velocity;
    s
}

/// Critically damped physical spring (`S`) for sliding selection pills, tab indicators, and switches.
pub fn selection_spring(velocity: Option<f32>) -> Spring {
    let mut s = Spring::new(200.0).damping_ratio(1.0);
    s.velocity = velocity;
    s
}

/// Smooth critically damped physical spring (`O`/`D`) for bottom sheets and reader drawers.
pub fn sheet_spring(velocity: Option<f32>) -> Spring {
    let mut s = Spring::new(280.0).damping_ratio(1.0);
    s.velocity = velocity;
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use nsh_core::element::{Environment, Root};
    use nsh_core::{ApproxTextEngine, Core, MountBatch, MountItem};

    #[test]
    fn motion_tokens_expose_expected_codes_and_durations() {
        assert_eq!(MotionToken::Instant.code(), "I");
        assert_eq!(MotionToken::Instant.duration_ms(), 0.0);
        assert_eq!(MotionToken::Press.code(), "P");
        assert_eq!(MotionToken::Hover.code(), "H");
        assert_eq!(MotionToken::Hover.duration_ms(), 120.0);
        assert_eq!(MotionToken::Swap.code(), "G");
        assert_eq!(MotionToken::Selection.code(), "S");
        assert_eq!(MotionToken::Selection.duration_ms(), 180.0);
        assert_eq!(MotionToken::OverlayEnter.code(), "O");
        assert_eq!(MotionToken::OverlayEnter.duration_ms(), 200.0);
        assert_eq!(MotionToken::OverlayExit.code(), "O");
        assert_eq!(MotionToken::OverlayExit.duration_ms(), 140.0);
        assert_eq!(MotionToken::Layout.code(), "L");
        assert_eq!(MotionToken::Layout.duration_ms(), 220.0);
        assert_eq!(MotionToken::Navigation.code(), "N");
        assert_eq!(MotionToken::SharedElement.code(), "X");
        assert_eq!(MotionToken::DragRelease.code(), "D");
        assert_eq!(MotionToken::Busy.code(), "B");
    }

    #[test]
    fn simulated_reduce_motion_collapses_durations_scales_and_transitions_in_core() {
        let mut core = Core::new(ApproxTextEngine, size(px(800.0), px(600.0)));
        let mut env = Environment {
            reduce_motion: false,
            ..Default::default()
        };
        core.set_environment(env);

        #[component]
        fn Probe() -> impl IntoElement {
            view()
                .test_id("toggle-sim")
                .on_press(|| set_simulated_reduce_motion(!simulated_reduce_motion()))
                .child(text(move || {
                    format!(
                        "reduced:{}:dur:{}:scale:{:.2}:shared:{}",
                        is_reduced_motion(),
                        effective_duration_for(MotionToken::Selection),
                        effective_scale(PRESS_SCALE),
                        shared_element_transition().is_some(),
                    )
                }))
        }

        core.mount_root(&Root::of::<Probe>());
        let init = core.commit().unwrap();
        let has_text = |b: &MountBatch, expected: &str| {
            b.items
                .iter()
                .any(|i| matches!(i, MountItem::Text { text, .. } if text.text == expected))
        };
        assert!(has_text(
            &init,
            "reduced:false:dur:180:scale:0.97:shared:true"
        ));

        // Toggle simulated reduce motion ON inside runtime.
        let toggle_id = init
            .items
            .iter()
            .find_map(|i| match i {
                MountItem::ViewProps { id, props }
                    if props.test_id.as_deref() == Some("toggle-sim") =>
                {
                    Some(*id)
                }
                _ => None,
            })
            .unwrap();
        core.component_event(
            toggle_id,
            EventKind::Press,
            &EventPayload::Press(PressEvent::default()),
        );
        core.run_component_tasks();
        let sim_on = core.commit().unwrap();
        assert!(has_text(
            &sim_on,
            "reduced:true:dur:0:scale:1.00:shared:false"
        ));

        // Toggle simulated OFF, then turn OS reduce_motion ON -> OS always wins.
        core.component_event(
            toggle_id,
            EventKind::Press,
            &EventPayload::Press(PressEvent::default()),
        );
        core.run_component_tasks();
        let _ = core.commit().unwrap();
        env.reduce_motion = true;
        core.set_environment(env);
        let os_on = core.commit().unwrap();
        assert!(has_text(
            &os_on,
            "reduced:true:dur:0:scale:1.00:shared:false"
        ));
    }

    #[test]
    fn motion_specs_and_spring_build_cleanly() {
        let dlg = dialog_enter_motion();
        assert_eq!(dlg.timing.duration_ms, OVERLAY_ENTER_MS);
        assert_eq!(dlg.tracks.len(), 3);

        let sht = sheet_enter_motion();
        assert_eq!(sht.timing.duration_ms, OVERLAY_ENTER_MS);
        assert_eq!(sht.tracks.len(), 2);

        let sp = drag_release_spring();
        assert!(sp.stiffness > 0.0 && sp.damping > 0.0);

        let press = press_spring(Some(120.0));
        assert!(press.stiffness > 0.0 && press.damping > 0.0);
        assert_eq!(press.velocity, Some(120.0));

        let sel = selection_spring(None);
        assert!(sel.stiffness > 0.0 && sel.damping > 0.0);
        assert_eq!(sel.velocity, None);

        let sheet = sheet_spring(Some(-320.0));
        assert!(sheet.stiffness > 0.0 && sheet.damping > 0.0);
        assert_eq!(sheet.velocity, Some(-320.0));
    }

    #[test]
    fn motion_preference_respects_user_reduced_and_os_override() {
        assert_eq!(MotionPreference::from_key("full"), MotionPreference::Full);
        assert_eq!(
            MotionPreference::from_key("reduced"),
            MotionPreference::Reduced
        );
        assert_eq!(
            MotionPreference::from_key("unknown"),
            MotionPreference::System
        );
        assert_eq!(MotionPreference::Reduced.as_key(), "reduced");

        let mut core = Core::new(ApproxTextEngine, size(px(400.0), px(300.0)));
        let mut env = Environment {
            reduce_motion: false,
            ..Default::default()
        };
        core.set_environment(env);

        #[component]
        fn PrefProbe() -> impl IntoElement {
            view()
                .test_id("set-reduced")
                .on_press(|| set_motion_preference(MotionPreference::Reduced))
                .child(
                    view()
                        .test_id("set-full")
                        .on_press(|| set_motion_preference(MotionPreference::Full)),
                )
                .child(text(move || {
                    format!(
                        "pref:{}:reduced:{}:glass:{}:slide:{:?}",
                        motion_preference().as_key(),
                        is_reduced_motion(),
                        is_glass_enabled(),
                        slide_screen_animation(),
                    )
                }))
        }

        core.mount_root(&Root::of::<PrefProbe>());
        let init = core.commit().unwrap();
        let has_text = |b: &MountBatch, expected: &str| {
            b.items
                .iter()
                .any(|i| matches!(i, MountItem::Text { text, .. } if text.text == expected))
        };
        assert!(has_text(
            &init,
            "pref:system:reduced:false:glass:true:slide:Slide"
        ));

        let red_id = init
            .items
            .iter()
            .find_map(|i| match i {
                MountItem::ViewProps { id, props }
                    if props.test_id.as_deref() == Some("set-reduced") =>
                {
                    Some(*id)
                }
                _ => None,
            })
            .unwrap();
        core.component_event(
            red_id,
            EventKind::Press,
            &EventPayload::Press(PressEvent::default()),
        );
        core.run_component_tasks();
        let after_red = core.commit().unwrap();
        assert!(has_text(
            &after_red,
            "pref:reduced:reduced:true:glass:false:slide:None"
        ));

        let full_id = init
            .items
            .iter()
            .find_map(|i| match i {
                MountItem::ViewProps { id, props }
                    if props.test_id.as_deref() == Some("set-full") =>
                {
                    Some(*id)
                }
                _ => None,
            })
            .unwrap();
        core.component_event(
            full_id,
            EventKind::Press,
            &EventPayload::Press(PressEvent::default()),
        );
        core.run_component_tasks();
        let after_full = core.commit().unwrap();
        assert!(has_text(
            &after_full,
            "pref:full:reduced:false:glass:true:slide:Slide"
        ));

        // OS reduce_motion always wins even if preference is Full.
        env.reduce_motion = true;
        core.set_environment(env);
        let os_wins = core.commit().unwrap();
        assert!(has_text(
            &os_wins,
            "pref:full:reduced:true:glass:false:slide:None"
        ));
    }
}
