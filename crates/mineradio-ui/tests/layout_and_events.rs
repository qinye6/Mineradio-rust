use std::time::Duration;

use mineradio_core::time::FrameTiming;
use mineradio_core::ui::UiSize;
use mineradio_ui::input::UiInputEvent;
use mineradio_ui::model::{FocusableNode, UiModel};

#[test]
fn wide_layout_keeps_console_docked() {
    let model = UiModel::new(UiSize::new(1280.0, 720.0));
    let frames = model.debug_frames();

    assert!(frames.console_drawer.width >= 320.0);
    assert!(frames.playlist_panel.width >= 260.0);
}

#[test]
fn medium_layout_uses_overlay_console_width() {
    let model = UiModel::new(UiSize::new(1000.0, 720.0));
    let frames = model.debug_frames();

    assert!(frames.console_drawer.width <= 320.0);
    assert!(frames.search_surface.width > 0.0);
}

#[test]
fn pointer_press_and_release_on_same_node_selects_it() {
    let mut model = UiModel::new(UiSize::new(1280.0, 720.0));
    let target = model.debug_frames().playlist_rows[1].center();

    model.handle_input(UiInputEvent::PointerMoved(target));
    model.handle_input(UiInputEvent::PointerPressedPrimary);
    model.handle_input(UiInputEvent::PointerReleasedPrimary);

    assert_eq!(model.selected_playlist_row(), 1);
}

#[test]
fn tab_focus_advances_through_focus_order() {
    let mut model = UiModel::new(UiSize::new(1280.0, 720.0));

    model.handle_input(UiInputEvent::FocusNext);
    assert_eq!(model.focused_node(), Some(FocusableNode::SearchField));

    model.handle_input(UiInputEvent::FocusNext);
    assert_eq!(model.focused_node(), Some(FocusableNode::PlaylistRow(0)));
}

#[test]
fn drawer_animation_moves_after_toggle() {
    let mut model = UiModel::new(UiSize::new(1280.0, 720.0));

    model.handle_input(UiInputEvent::ToggleConsoleDrawer);
    model.tick(FrameTiming {
        frame_index: 1,
        delta: Duration::from_millis(16),
        elapsed: Duration::from_millis(16),
    });

    assert!(model.console_fraction() > 0.0);
}

#[test]
fn wheel_scroll_changes_playlist_offset_when_hovering_playlist() {
    let mut model = UiModel::new(UiSize::new(1280.0, 720.0));
    let target = model.debug_frames().playlist_rows[0].center();

    model.handle_input(UiInputEvent::PointerMoved(target));
    model.handle_input(UiInputEvent::WheelScrolled { delta_y: -3.0 });

    assert!(model.playlist_scroll() > 0.0);
}
