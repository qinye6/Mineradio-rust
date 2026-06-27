use mineradio_core::scene::{
    FocusRingItem, HighlightItem, IconItem, PanelItem, SceneItem, SceneLayer, SceneSnapshot,
    TextItem, VisualState,
};
use mineradio_core::time::FrameTiming;
use mineradio_core::ui::{GlassPreset, IconGlyph, TextAlign, UiPoint, UiRect, UiSize};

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
            self.console_fraction.current(),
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

    pub fn focus_search(&mut self) {
        self.focused = Some(FocusableNode::SearchField);
    }

    pub fn open_console(&mut self) {
        self.console_open = true;
        self.console_fraction.set_target(1.0);
    }

    pub fn snapshot(&self) -> SceneSnapshot {
        let frames = self.debug_frames();
        let mut snapshot = SceneSnapshot::new(self.viewport);

        snapshot.push(SceneItem::Panel(PanelItem {
            id: "control-bar".to_string(),
            layer: SceneLayer::Shell,
            bounds: frames.control_bar,
            preset: GlassPreset::ControlBar,
            state: VisualState::Idle,
            opacity: 1.0,
        }));
        snapshot.push(SceneItem::Panel(PanelItem {
            id: "playlist-panel".to_string(),
            layer: SceneLayer::Shell,
            bounds: frames.playlist_panel,
            preset: GlassPreset::Panel,
            state: VisualState::Idle,
            opacity: 1.0,
        }));
        snapshot.push(SceneItem::Panel(PanelItem {
            id: "search-surface".to_string(),
            layer: SceneLayer::Shell,
            bounds: frames.search_surface,
            preset: GlassPreset::Panel,
            state: VisualState::Idle,
            opacity: 1.0,
        }));
        snapshot.push(SceneItem::Panel(PanelItem {
            id: "console-drawer".to_string(),
            layer: SceneLayer::Overlay,
            bounds: frames.console_drawer,
            preset: GlassPreset::Drawer,
            state: if self.console_open {
                VisualState::Selected
            } else {
                VisualState::Idle
            },
            opacity: self.console_fraction.current(),
        }));
        snapshot.push(SceneItem::Panel(PanelItem {
            id: "search-field".to_string(),
            layer: SceneLayer::Shell,
            bounds: frames.search_field,
            preset: GlassPreset::SearchField,
            state: if self.focused == Some(FocusableNode::SearchField) {
                VisualState::Focused
            } else {
                VisualState::Idle
            },
            opacity: 1.0,
        }));

        snapshot.push(SceneItem::Text(TextItem {
            id: "search-title".to_string(),
            layer: SceneLayer::Shell,
            bounds: UiRect::new(
                frames.search_surface.x + 24.0,
                frames.search_surface.y + 132.0,
                280.0,
                32.0,
            ),
            text: "Search shell".to_string(),
            align: TextAlign::Start,
            emphasis: 0.95,
        }));
        snapshot.push(SceneItem::Text(TextItem {
            id: "console-title".to_string(),
            layer: SceneLayer::Overlay,
            bounds: UiRect::new(
                frames.console_drawer.x + 24.0,
                frames.console_drawer.y + 32.0,
                220.0,
                28.0,
            ),
            text: "Visual console".to_string(),
            align: TextAlign::Start,
            emphasis: 0.9,
        }));
        snapshot.push(SceneItem::Text(TextItem {
            id: "playlist-title".to_string(),
            layer: SceneLayer::Shell,
            bounds: UiRect::new(
                frames.playlist_panel.x + 20.0,
                frames.playlist_panel.y + 28.0,
                180.0,
                28.0,
            ),
            text: "Playlists".to_string(),
            align: TextAlign::Start,
            emphasis: 0.9,
        }));
        snapshot.push(SceneItem::Icon(IconItem {
            id: "search-icon".to_string(),
            layer: SceneLayer::Shell,
            bounds: UiRect::new(
                frames.search_field.x + 14.0,
                frames.search_field.y + 14.0,
                28.0,
                28.0,
            ),
            glyph: IconGlyph::Search,
            emphasis: 0.85,
        }));

        for (index, rect) in frames.playlist_rows.iter().enumerate() {
            let selected = self.selected_playlist_row == index as u8;
            snapshot.push(SceneItem::Panel(PanelItem {
                id: format!("playlist-row-{index}"),
                layer: SceneLayer::Shell,
                bounds: *rect,
                preset: GlassPreset::Button,
                state: if selected {
                    VisualState::Selected
                } else {
                    VisualState::Idle
                },
                opacity: 0.92,
            }));
            snapshot.push(SceneItem::Text(TextItem {
                id: format!("playlist-row-label-{index}"),
                layer: SceneLayer::Shell,
                bounds: rect.inset(12.0),
                text: format!("Mock playlist {}", index + 1),
                align: TextAlign::Start,
                emphasis: if selected { 1.0 } else { 0.72 },
            }));
        }

        for (index, rect) in frames.control_buttons.iter().enumerate() {
            snapshot.push(SceneItem::Panel(PanelItem {
                id: format!("control-button-{index}"),
                layer: SceneLayer::Shell,
                bounds: *rect,
                preset: GlassPreset::Button,
                state: VisualState::Idle,
                opacity: 0.95,
            }));
        }

        for (index, rect) in frames.console_toggles.iter().enumerate() {
            snapshot.push(SceneItem::Panel(PanelItem {
                id: format!("console-toggle-{index}"),
                layer: SceneLayer::Overlay,
                bounds: *rect,
                preset: GlassPreset::Button,
                state: if self.console_open && index == 0 {
                    VisualState::Selected
                } else {
                    VisualState::Idle
                },
                opacity: self.console_fraction.current(),
            }));
        }

        if self.focused == Some(FocusableNode::SearchField) {
            snapshot.push(SceneItem::FocusRing(FocusRingItem {
                id: "focus-search".to_string(),
                layer: SceneLayer::Overlay,
                bounds: frames.search_field.inset(-3.0),
                intensity: 1.0,
            }));
        }

        if let Some(HitNode::PlaylistRow(index)) = self.hovered {
            snapshot.push(SceneItem::Highlight(HighlightItem {
                id: format!("hover-playlist-{index}"),
                layer: SceneLayer::Overlay,
                bounds: frames.playlist_rows[index as usize],
                intensity: 0.4,
            }));
        }

        snapshot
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
                if index == 0 {
                    self.toggle_console();
                }
            }
            None => {}
        }
    }

    fn hit_test(&self, point: UiPoint) -> Option<HitNode> {
        let frames = self.debug_frames();

        for (index, rect) in frames.console_toggles.iter().enumerate().rev() {
            if self.console_fraction.current() > 0.01 && rect.contains(point) {
                return Some(HitNode::ConsoleToggle(index as u8));
            }
        }
        for (index, rect) in frames.control_buttons.iter().enumerate().rev() {
            if rect.contains(point) {
                return Some(HitNode::ControlButton(index as u8));
            }
        }
        if frames.search_field.contains(point) {
            return Some(HitNode::SearchField);
        }
        for (index, rect) in frames.playlist_rows.iter().enumerate().rev() {
            if rect.contains(point) {
                return Some(HitNode::PlaylistRow(index as u8));
            }
        }

        None
    }
}
