use mineradio_core::time::FrameTiming;
use mineradio_core::ui::{UiPoint, UiSize};

use crate::animation::AnimatedValue;
use crate::input::UiInputEvent;
use crate::layout::ShellFrames;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusableNode {
    SearchField,
    PlaylistRow(u8),
    ControlButton(u8),
    ConsoleToggle(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HitNode {
    SearchField,
    PlaylistRow(u8),
    ControlButton(u8),
    ConsoleToggle(u8),
}

#[derive(Debug, Clone)]
pub struct UiModel {
    viewport: UiSize,
    pointer: UiPoint,
    hovered: Option<HitNode>,
    pressed: Option<HitNode>,
    focused: Option<FocusableNode>,
    selected_playlist_row: u8,
    console_open: bool,
    console_fraction: AnimatedValue,
    playlist_scroll: f32,
    console_scroll: f32,
}

impl UiModel {
    pub fn new(viewport: UiSize) -> Self {
        Self {
            viewport,
            pointer: UiPoint::new(0.0, 0.0),
            hovered: None,
            pressed: None,
            focused: None,
            selected_playlist_row: 0,
            console_open: true,
            console_fraction: AnimatedValue::new(1.0),
            playlist_scroll: 0.0,
            console_scroll: 0.0,
        }
    }

    pub fn debug_frames(&self) -> ShellFrames {
        ShellFrames::for_viewport(
            self.viewport,
            self.console_fraction.current().max(0.0001),
            self.playlist_scroll,
            self.console_scroll,
        )
    }

    pub fn selected_playlist_row(&self) -> u8 {
        self.selected_playlist_row
    }

    pub fn focused_node(&self) -> Option<FocusableNode> {
        self.focused
    }

    pub fn console_fraction(&self) -> f32 {
        self.console_fraction.current()
    }

    pub fn playlist_scroll(&self) -> f32 {
        self.playlist_scroll
    }

    pub fn handle_input(&mut self, event: UiInputEvent) {
        match event {
            UiInputEvent::Resized(viewport) => self.viewport = viewport,
            UiInputEvent::PointerMoved(point) => {
                self.pointer = point;
                self.hovered = self.hit_test(point);
            }
            UiInputEvent::PointerPressedPrimary => {
                self.pressed = self.hovered;
            }
            UiInputEvent::PointerReleasedPrimary => {
                if self.pressed == self.hovered {
                    self.activate_hit(self.hovered);
                }
                self.pressed = None;
            }
            UiInputEvent::WheelScrolled { delta_y } => {
                if matches!(self.hovered, Some(HitNode::PlaylistRow(_))) {
                    self.playlist_scroll =
                        (self.playlist_scroll - delta_y * 20.0).clamp(0.0, 120.0);
                }
                if matches!(self.hovered, Some(HitNode::ConsoleToggle(_))) {
                    self.console_scroll = (self.console_scroll - delta_y * 20.0).clamp(0.0, 80.0);
                }
            }
            UiInputEvent::FocusNext => self.focus_next(),
            UiInputEvent::ActivateFocused => self.activate_focused(),
            UiInputEvent::ToggleConsoleDrawer => self.toggle_console(),
        }
    }

    pub fn tick(&mut self, frame: FrameTiming) {
        self.console_fraction.tick(frame.delta.as_secs_f32());
    }

    fn toggle_console(&mut self) {
        self.console_open = !self.console_open;
        self.console_fraction
            .set_target(if self.console_open { 1.0 } else { 0.0 });
    }

    fn focus_next(&mut self) {
        self.focused = match self.focused {
            None => Some(FocusableNode::SearchField),
            Some(FocusableNode::SearchField) => Some(FocusableNode::PlaylistRow(0)),
            Some(FocusableNode::PlaylistRow(0)) => Some(FocusableNode::PlaylistRow(1)),
            Some(FocusableNode::PlaylistRow(1)) => Some(FocusableNode::ControlButton(0)),
            Some(FocusableNode::ControlButton(0)) => Some(FocusableNode::ConsoleToggle(0)),
            Some(FocusableNode::ConsoleToggle(0)) => Some(FocusableNode::SearchField),
            _ => Some(FocusableNode::SearchField),
        };
    }

    fn activate_focused(&mut self) {
        match self.focused {
            Some(FocusableNode::SearchField) => {}
            Some(FocusableNode::PlaylistRow(index)) => self.selected_playlist_row = index,
            Some(FocusableNode::ControlButton(_)) => {}
            Some(FocusableNode::ConsoleToggle(_)) => self.toggle_console(),
            None => {}
        }
    }

    fn activate_hit(&mut self, hit: Option<HitNode>) {
        match hit {
            Some(HitNode::SearchField) => self.focused = Some(FocusableNode::SearchField),
            Some(HitNode::PlaylistRow(index)) => {
                self.selected_playlist_row = index;
                self.focused = Some(FocusableNode::PlaylistRow(index));
            }
            Some(HitNode::ControlButton(index)) => {
                self.focused = Some(FocusableNode::ControlButton(index));
            }
            Some(HitNode::ConsoleToggle(index)) => {
                self.focused = Some(FocusableNode::ConsoleToggle(index));
                self.toggle_console();
            }
            None => {}
        }
    }

    fn hit_test(&self, point: UiPoint) -> Option<HitNode> {
        let frames = ShellFrames::for_viewport(
            self.viewport,
            self.console_fraction.target(),
            self.playlist_scroll,
            self.console_scroll,
        );

        for (index, rect) in frames.console_toggles.iter().enumerate() {
            if rect.contains(point) {
                return Some(HitNode::ConsoleToggle(index as u8));
            }
        }
        for (index, rect) in frames.control_buttons.iter().enumerate() {
            if rect.contains(point) {
                return Some(HitNode::ControlButton(index as u8));
            }
        }
        if frames.search_field.contains(point) {
            return Some(HitNode::SearchField);
        }
        for (index, rect) in frames.playlist_rows.iter().enumerate() {
            if rect.contains(point) {
                return Some(HitNode::PlaylistRow(index as u8));
            }
        }

        None
    }
}
