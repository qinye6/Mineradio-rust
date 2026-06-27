use mineradio_core::ui::{layout_tier_for, LayoutTier, UiRect, UiSize};

#[derive(Debug, Clone, PartialEq)]
pub struct ShellFrames {
    pub control_bar: UiRect,
    pub playlist_panel: UiRect,
    pub search_surface: UiRect,
    pub search_field: UiRect,
    pub console_drawer: UiRect,
    pub playlist_rows: Vec<UiRect>,
    pub control_buttons: Vec<UiRect>,
    pub console_toggles: Vec<UiRect>,
}

impl ShellFrames {
    pub fn for_viewport(
        viewport: UiSize,
        console_fraction: f32,
        playlist_scroll: f32,
        console_scroll: f32,
    ) -> Self {
        let tier = layout_tier_for(viewport.width);
        let control_bar_height = 112.0;
        let playlist_width = match tier {
            LayoutTier::Wide => 280.0,
            LayoutTier::Medium => 224.0,
        };
        let console_width = match tier {
            LayoutTier::Wide => 340.0 * console_fraction.max(0.0),
            LayoutTier::Medium => (viewport.width - 48.0).min(320.0) * console_fraction.max(0.0),
        };

        let control_bar = UiRect::new(
            24.0,
            viewport.height - control_bar_height - 24.0,
            viewport.width - 48.0,
            control_bar_height,
        );
        let playlist_panel = UiRect::new(24.0, 24.0, playlist_width, viewport.height - 184.0);
        let search_x = playlist_panel.x + playlist_panel.width + 20.0;
        let search_width = viewport.width - search_x - 24.0 - console_width;
        let search_surface = UiRect::new(
            search_x,
            24.0,
            search_width.max(320.0),
            viewport.height - 184.0,
        );
        let search_field = UiRect::new(
            search_surface.x + 24.0,
            48.0,
            search_surface.width - 48.0,
            56.0,
        );

        let console_drawer = match tier {
            LayoutTier::Wide => UiRect::new(
                viewport.width - 24.0 - console_width,
                24.0,
                console_width,
                viewport.height - 184.0,
            ),
            LayoutTier::Medium => UiRect::new(
                viewport.width - 24.0 - console_width,
                40.0,
                console_width,
                viewport.height - 216.0,
            ),
        };

        let playlist_rows = (0..4)
            .map(|index| {
                UiRect::new(
                    playlist_panel.x + 20.0,
                    playlist_panel.y + 84.0 + index as f32 * 64.0 - playlist_scroll,
                    playlist_panel.width - 40.0,
                    52.0,
                )
            })
            .collect::<Vec<_>>();

        let control_buttons = (0..3)
            .map(|index| {
                UiRect::new(
                    control_bar.x + 32.0 + index as f32 * 76.0,
                    control_bar.y + 28.0,
                    56.0,
                    56.0,
                )
            })
            .collect::<Vec<_>>();

        let console_toggles = (0..3)
            .map(|index| {
                UiRect::new(
                    console_drawer.x + 24.0,
                    console_drawer.y + 92.0 + index as f32 * 54.0 - console_scroll,
                    (console_drawer.width - 48.0).max(120.0),
                    42.0,
                )
            })
            .collect::<Vec<_>>();

        Self {
            control_bar,
            playlist_panel,
            search_surface,
            search_field,
            console_drawer,
            playlist_rows,
            control_buttons,
            console_toggles,
        }
    }
}
