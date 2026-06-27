use serde::{Deserialize, Serialize};

use crate::ui::{GlassPreset, IconGlyph, TextAlign, UiRect, UiSize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SceneLayer {
    Background,
    Shell,
    Overlay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VisualState {
    Idle,
    Hovered,
    Pressed,
    Focused,
    Selected,
    Disabled,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PanelItem {
    pub id: String,
    pub layer: SceneLayer,
    pub bounds: UiRect,
    pub preset: GlassPreset,
    pub state: VisualState,
    pub opacity: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextItem {
    pub id: String,
    pub layer: SceneLayer,
    pub bounds: UiRect,
    pub text: String,
    pub align: TextAlign,
    pub emphasis: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IconItem {
    pub id: String,
    pub layer: SceneLayer,
    pub bounds: UiRect,
    pub glyph: IconGlyph,
    pub emphasis: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DividerItem {
    pub id: String,
    pub layer: SceneLayer,
    pub bounds: UiRect,
    pub opacity: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FocusRingItem {
    pub id: String,
    pub layer: SceneLayer,
    pub bounds: UiRect,
    pub intensity: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HighlightItem {
    pub id: String,
    pub layer: SceneLayer,
    pub bounds: UiRect,
    pub intensity: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SceneItem {
    Panel(PanelItem),
    Text(TextItem),
    Icon(IconItem),
    Divider(DividerItem),
    FocusRing(FocusRingItem),
    Highlight(HighlightItem),
}

impl SceneItem {
    pub fn id(&self) -> &str {
        match self {
            SceneItem::Panel(item) => &item.id,
            SceneItem::Text(item) => &item.id,
            SceneItem::Icon(item) => &item.id,
            SceneItem::Divider(item) => &item.id,
            SceneItem::FocusRing(item) => &item.id,
            SceneItem::Highlight(item) => &item.id,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneSnapshot {
    pub viewport: UiSize,
    pub items: Vec<SceneItem>,
}

impl SceneSnapshot {
    pub fn new(viewport: UiSize) -> Self {
        Self {
            viewport,
            items: Vec::new(),
        }
    }

    pub fn push(&mut self, item: SceneItem) {
        self.items.push(item);
    }
}
