//! Bento Motion 2.0 contract: semantic timing presets, reactive `reduce_motion()`
//! helpers, layout/shared-element transitions, and spring defaults.
//!
//! Legacy constants in `bento::ui` (`MOTION_INSTANT_MS`, `MOTION_FAST_MS`,
//! `MOTION_BASE_MS`, `MOTION_SLOW_MS`) remain unchanged for backward compatibility.

use nsh_core::prelude::*;
use nsh_core::{LayoutAnimation, LayoutCurve, LayoutTransition};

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

/// Reactively returns `true` when either the OS [`reduce_motion()`] or the
/// surface-global [`set_simulated_reduce_motion`] flag is enabled.
///
/// Always call this inside reactive closures (`move || ...`, `style_with`, `effect`)
/// rather than snapshotting once at component mount.
pub fn is_reduced_motion() -> bool {
    reduce_motion() || simulated_reduce_motion()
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
/// (restack) on the animating node itself when it has later siblings — which on NSH 0.9.0
/// Android (`Mounter.insert`) cancels the in-flight `ValueAnimator` at `k = 0` and freezes
/// the shared element at its source frame.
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
        let mut env = Environment::default();
        env.reduce_motion = false;
        core.set_environment(env.clone());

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
            b.items.iter().any(|i| matches!(i, MountItem::Text { text, .. } if text.text == expected))
        };
        assert!(has_text(&init, "reduced:false:dur:180:scale:0.97:shared:true"));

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
        core.component_event(toggle_id, EventKind::Press, &EventPayload::Press(PressEvent::default()));
        core.run_component_tasks();
        let sim_on = core.commit().unwrap();
        assert!(has_text(&sim_on, "reduced:true:dur:0:scale:1.00:shared:false"));

        // Toggle simulated OFF, then turn OS reduce_motion ON -> OS always wins.
        core.component_event(toggle_id, EventKind::Press, &EventPayload::Press(PressEvent::default()));
        core.run_component_tasks();
        let _ = core.commit().unwrap();
        env.reduce_motion = true;
        core.set_environment(env);
        let os_on = core.commit().unwrap();
        assert!(has_text(&os_on, "reduced:true:dur:0:scale:1.00:shared:false"));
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
    }
}
