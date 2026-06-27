use std::time::{Duration, Instant};

use mineradio_core::scene::{PanelItem, SceneItem, SceneLayer, SceneSnapshot, VisualState};
use mineradio_core::time::FrameClock;
use mineradio_core::ui::{layout_tier_for, GlassPreset, LayoutTier, UiPoint, UiRect, UiSize};

#[test]
fn ui_rect_contains_expected_points() {
    let rect = UiRect::new(24.0, 32.0, 120.0, 48.0);

    assert!(rect.contains(UiPoint::new(40.0, 40.0)));
    assert!(!rect.contains(UiPoint::new(10.0, 10.0)));
}

#[test]
fn layout_tier_switches_at_phase_two_breakpoint() {
    assert_eq!(layout_tier_for(1280.0), LayoutTier::Wide);
    assert_eq!(layout_tier_for(1100.0), LayoutTier::Medium);
}

#[test]
fn scene_snapshot_collects_items_in_order() {
    let mut snapshot = SceneSnapshot::new(UiSize::new(1280.0, 720.0));
    snapshot.push(SceneItem::Panel(PanelItem {
        id: "control-bar".to_string(),
        layer: SceneLayer::Shell,
        bounds: UiRect::new(0.0, 608.0, 1280.0, 112.0),
        preset: GlassPreset::ControlBar,
        state: VisualState::Idle,
        opacity: 1.0,
    }));

    assert_eq!(snapshot.items.len(), 1);
    assert_eq!(snapshot.items[0].id(), "control-bar");
}

#[test]
fn frame_clock_ticks_forward() {
    let start = Instant::now();
    let mut clock = FrameClock::new(start);
    let frame = clock.tick(start + Duration::from_millis(16));

    assert_eq!(frame.frame_index, 1);
    assert_eq!(frame.delta, Duration::from_millis(16));
    assert_eq!(frame.elapsed, Duration::from_millis(16));
}
