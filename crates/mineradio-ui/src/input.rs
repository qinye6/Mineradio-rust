use mineradio_core::ui::{UiPoint, UiSize};

#[derive(Debug, Clone, PartialEq)]
pub enum UiInputEvent {
    Resized(UiSize),
    PointerMoved(UiPoint),
    PointerPressedPrimary,
    PointerReleasedPrimary,
    WheelScrolled { delta_y: f32 },
    FocusNext,
    ActivateFocused,
    ToggleConsoleDrawer,
}
