use std::time::Duration;

use mineradio_core::scene::SceneItem;
use mineradio_core::time::FrameTiming;
use mineradio_core::ui::UiSize;
use mineradio_ui::input::UiInputEvent;
use mineradio_ui::model::UiModel;

#[test]
fn default_snapshot_contains_four_shell_panels() {
    let model = UiModel::new(UiSize::new(1280.0, 720.0));
    let snapshot = model.snapshot();

    let panel_ids = snapshot
        .items
        .iter()
        .filter_map(|item| match item {
            SceneItem::Panel(panel) => Some(panel.id.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>();

    assert!(panel_ids.contains(&"control-bar"));
    assert!(panel_ids.contains(&"playlist-panel"));
    assert!(panel_ids.contains(&"search-surface"));
    assert!(panel_ids.contains(&"console-drawer"));
}

#[test]
fn focused_search_snapshot_emits_focus_ring() {
    let mut model = UiModel::new(UiSize::new(1280.0, 720.0));
    model.handle_input(UiInputEvent::FocusNext);
    let snapshot = model.snapshot();

    assert!(snapshot
        .items
        .iter()
        .any(|item| matches!(item, SceneItem::FocusRing(_))));
}

#[test]
fn opened_console_snapshot_uses_nonzero_drawer_opacity() {
    let mut model = UiModel::new(UiSize::new(1280.0, 720.0));
    model.handle_input(UiInputEvent::ToggleConsoleDrawer);
    model.tick(FrameTiming {
        frame_index: 1,
        delta: Duration::from_millis(16),
        elapsed: Duration::from_millis(16),
    });

    let snapshot = model.snapshot();
    let drawer = snapshot.items.iter().find_map(|item| match item {
        SceneItem::Panel(panel) if panel.id == "console-drawer" => Some(panel.opacity),
        _ => None,
    });

    assert!(drawer.unwrap_or(0.0) > 0.0);
}
