use winit::dpi::PhysicalPosition;
use winit::event::MouseScrollDelta;

use mineradio_app::app::{pointer_to_ui_point, scroll_delta_to_lines};

#[test]
fn pointer_conversion_preserves_coordinates() {
    let point = pointer_to_ui_point(PhysicalPosition::new(320.0, 180.0));
    assert_eq!(point.x, 320.0);
    assert_eq!(point.y, 180.0);
}

#[test]
fn line_scroll_is_normalized() {
    let delta = scroll_delta_to_lines(MouseScrollDelta::LineDelta(0.0, -3.0));
    assert_eq!(delta, -3.0);
}

#[test]
fn pixel_scroll_is_normalized() {
    let delta = scroll_delta_to_lines(MouseScrollDelta::PixelDelta(PhysicalPosition::new(
        0.0, -64.0,
    )));
    assert_eq!(delta, -2.0);
}
