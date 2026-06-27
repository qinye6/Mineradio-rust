use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LinearRgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl LinearRgba {
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub fn from_srgb_u8(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self {
            r: srgb_to_linear(r),
            g: srgb_to_linear(g),
            b: srgb_to_linear(b),
            a: a as f32 / 255.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MineradioPalette {
    pub background: LinearRgba,
    pub panel_fill: LinearRgba,
    pub drawer_fill: LinearRgba,
    pub search_fill: LinearRgba,
    pub edge_light: LinearRgba,
    pub highlight: LinearRgba,
    pub text_primary: LinearRgba,
    pub text_muted: LinearRgba,
}

impl MineradioPalette {
    pub fn phase_one_default() -> Self {
        Self {
            background: LinearRgba::from_srgb_u8(5, 7, 12, 255),
            panel_fill: LinearRgba::from_srgb_u8(16, 20, 28, 230),
            drawer_fill: LinearRgba::from_srgb_u8(12, 18, 26, 242),
            search_fill: LinearRgba::from_srgb_u8(22, 26, 34, 234),
            edge_light: LinearRgba::from_srgb_u8(210, 240, 255, 138),
            highlight: LinearRgba::from_srgb_u8(242, 212, 148, 180),
            text_primary: LinearRgba::from_srgb_u8(240, 244, 248, 255),
            text_muted: LinearRgba::from_srgb_u8(176, 186, 196, 255),
        }
    }
}

fn srgb_to_linear(v: u8) -> f32 {
    let channel = v as f32 / 255.0;
    if channel <= 0.04045 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn srgb_white_maps_to_linear_one() {
        let white = LinearRgba::from_srgb_u8(255, 255, 255, 255);
        assert_eq!(white, LinearRgba::new(1.0, 1.0, 1.0, 1.0));
    }

    #[test]
    fn default_palette_keeps_dark_background() {
        let palette = MineradioPalette::phase_one_default();
        assert!(palette.background.r < 0.01);
        assert!(palette.background.g < 0.01);
        assert!(palette.background.b < 0.01);
        assert!(palette.text_primary.a > 0.99);
    }
}
