use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BaselineKind {
    Screenshot,
    Recording,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BaselineCapture {
    pub id: String,
    pub kind: BaselineKind,
    pub file_name: String,
    pub width: u32,
    pub height: u32,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BaselineManifest {
    pub generated_by: String,
    pub source_project_root: String,
    pub captures: Vec<BaselineCapture>,
    pub missing_capture_ids: Vec<String>,
}

pub fn required_baseline_ids() -> &'static [&'static str] {
    &[
        "normal-playback-1280x720",
        "full-stage-1920x1080",
        "narrow-layout-390x720",
        "splash-ready",
        "empty-home",
        "search-results-open",
        "playlist-panel-open",
        "shelf-passive",
        "shelf-hovered",
        "shelf-selected",
        "shelf-detail",
        "lyrics-normal",
        "lyrics-3d-stage",
        "visual-console-open",
        "desktop-lyrics-dark-bg",
        "desktop-lyrics-light-bg",
        "phase2-shell-default",
        "phase2-console-drawer-open",
        "phase2-playlist-row-selected",
        "phase2-search-focused",
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn required_baseline_ids_are_stable_and_unique() {
        let ids = required_baseline_ids();
        assert_eq!(ids.len(), 20);

        let mut sorted = ids.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), ids.len());
        assert!(ids.contains(&"phase2-shell-default"));
        assert!(ids.contains(&"phase2-console-drawer-open"));
        assert!(ids.contains(&"phase2-playlist-row-selected"));
        assert!(ids.contains(&"phase2-search-focused"));
    }

    #[test]
    fn manifest_serializes_kind_as_kebab_case() {
        let capture = BaselineCapture {
            id: "splash-ready".to_string(),
            kind: BaselineKind::Screenshot,
            file_name: "splash-ready.png".to_string(),
            width: 1280,
            height: 720,
            description: "Splash ready state".to_string(),
        };

        let text = serde_json::to_string(&capture).unwrap();
        assert!(text.contains("\"kind\":\"screenshot\""));
    }
}
