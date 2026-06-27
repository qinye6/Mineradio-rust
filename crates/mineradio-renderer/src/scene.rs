use mineradio_core::scene::SceneItem;
use mineradio_core::scene::SceneSnapshot;
use mineradio_core::ui::GlassPreset;

use crate::color::{LinearRgba, MineradioPalette};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuadSpec {
    pub rect: [f32; 4],
    pub fill: LinearRgba,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TextRun {
    pub rect: [f32; 4],
    pub text: String,
    pub emphasis: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SceneBatches {
    pub quads: Vec<QuadSpec>,
    pub text_runs: Vec<TextRun>,
}

pub fn build_scene_batches(snapshot: &SceneSnapshot, palette: &MineradioPalette) -> SceneBatches {
    let mut batches = SceneBatches {
        quads: Vec::new(),
        text_runs: Vec::new(),
    };

    for item in &snapshot.items {
        match item {
            SceneItem::Panel(panel) => {
                let fill = match panel.preset {
                    GlassPreset::ControlBar => palette.panel_fill,
                    GlassPreset::Panel => palette.panel_fill,
                    GlassPreset::SearchField => palette.search_fill,
                    GlassPreset::Drawer => palette.drawer_fill,
                    GlassPreset::Button => palette.search_fill,
                };
                batches.quads.push(QuadSpec {
                    rect: [
                        panel.bounds.x,
                        panel.bounds.y,
                        panel.bounds.width,
                        panel.bounds.height,
                    ],
                    fill: LinearRgba::new(fill.r, fill.g, fill.b, fill.a * panel.opacity),
                });
            }
            SceneItem::Text(text) => batches.text_runs.push(TextRun {
                rect: [
                    text.bounds.x,
                    text.bounds.y,
                    text.bounds.width,
                    text.bounds.height,
                ],
                text: text.text.clone(),
                emphasis: text.emphasis,
            }),
            SceneItem::FocusRing(ring) => batches.quads.push(QuadSpec {
                rect: [
                    ring.bounds.x,
                    ring.bounds.y,
                    ring.bounds.width,
                    ring.bounds.height,
                ],
                fill: LinearRgba::new(
                    palette.edge_light.r,
                    palette.edge_light.g,
                    palette.edge_light.b,
                    0.30 * ring.intensity,
                ),
            }),
            SceneItem::Highlight(highlight) => batches.quads.push(QuadSpec {
                rect: [
                    highlight.bounds.x,
                    highlight.bounds.y,
                    highlight.bounds.width,
                    highlight.bounds.height,
                ],
                fill: LinearRgba::new(
                    palette.highlight.r,
                    palette.highlight.g,
                    palette.highlight.b,
                    0.18 * highlight.intensity,
                ),
            }),
            SceneItem::Icon(icon) => batches.quads.push(QuadSpec {
                rect: [
                    icon.bounds.x,
                    icon.bounds.y,
                    icon.bounds.width,
                    icon.bounds.height,
                ],
                fill: LinearRgba::new(
                    palette.edge_light.r,
                    palette.edge_light.g,
                    palette.edge_light.b,
                    icon.emphasis,
                ),
            }),
            SceneItem::Divider(divider) => batches.quads.push(QuadSpec {
                rect: [
                    divider.bounds.x,
                    divider.bounds.y,
                    divider.bounds.width,
                    divider.bounds.height,
                ],
                fill: LinearRgba::new(
                    palette.edge_light.r,
                    palette.edge_light.g,
                    palette.edge_light.b,
                    divider.opacity,
                ),
            }),
        }
    }

    batches
}
