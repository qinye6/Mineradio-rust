use mineradio_core::scene::{
    PanelItem, SceneItem, SceneLayer, SceneSnapshot, TextItem, VisualState,
};
use mineradio_core::ui::{GlassPreset, TextAlign, UiRect, UiSize};
use mineradio_renderer::color::MineradioPalette;
use mineradio_renderer::scene::build_scene_batches;

#[test]
fn build_scene_batches_emits_quads_and_text_runs() {
    let mut snapshot = SceneSnapshot::new(UiSize::new(1280.0, 720.0));
    snapshot.push(SceneItem::Panel(PanelItem {
        id: "control-bar".to_string(),
        layer: SceneLayer::Shell,
        bounds: UiRect::new(24.0, 608.0, 1232.0, 88.0),
        preset: GlassPreset::ControlBar,
        state: VisualState::Idle,
        opacity: 1.0,
    }));
    snapshot.push(SceneItem::Text(TextItem {
        id: "control-label".to_string(),
        layer: SceneLayer::Shell,
        bounds: UiRect::new(48.0, 632.0, 180.0, 28.0),
        text: "Now playing".to_string(),
        align: TextAlign::Start,
        emphasis: 0.9,
    }));

    let batches = build_scene_batches(&snapshot, &MineradioPalette::phase_one_default());

    assert!(!batches.quads.is_empty());
    assert_eq!(batches.text_runs.len(), 1);
}
