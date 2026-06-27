use std::sync::Arc;

use anyhow::{Context, Result};
use wgpu::{CompositeAlphaMode, PresentMode, TextureFormat, TextureUsages};
use winit::dpi::PhysicalSize;
use winit::window::Window;

use crate::color::MineradioPalette;

pub struct GpuRenderer {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    size: PhysicalSize<u32>,
    palette: MineradioPalette,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SurfaceChoice {
    format: TextureFormat,
    present_mode: PresentMode,
    alpha_mode: CompositeAlphaMode,
}

fn normalize_surface_size(size: PhysicalSize<u32>) -> PhysicalSize<u32> {
    PhysicalSize::new(size.width.max(1), size.height.max(1))
}

fn choose_surface_choice(
    formats: &[TextureFormat],
    present_modes: &[PresentMode],
    alpha_modes: &[CompositeAlphaMode],
) -> SurfaceChoice {
    let format = formats
        .iter()
        .copied()
        .find(TextureFormat::is_srgb)
        .unwrap_or(formats[0]);
    let present_mode = present_modes
        .iter()
        .copied()
        .find(|mode| *mode == PresentMode::Mailbox)
        .unwrap_or(PresentMode::Fifo);

    SurfaceChoice {
        format,
        present_mode,
        alpha_mode: alpha_modes[0],
    }
}

fn build_surface_config(
    format: TextureFormat,
    present_mode: PresentMode,
    alpha_mode: CompositeAlphaMode,
    size: PhysicalSize<u32>,
) -> wgpu::SurfaceConfiguration {
    let size = normalize_surface_size(size);
    wgpu::SurfaceConfiguration {
        usage: TextureUsages::RENDER_ATTACHMENT,
        format,
        width: size.width,
        height: size.height,
        present_mode,
        alpha_mode,
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
    }
}

impl GpuRenderer {
    pub async fn new(window: Arc<Window>) -> Result<Self> {
        let size = window.inner_size();
        let instance = wgpu::Instance::default();
        let surface = instance
            .create_surface(window.clone())
            .context("failed to create wgpu surface")?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .context("failed to request wgpu adapter")?;

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("Mineradio Device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                experimental_features: wgpu::ExperimentalFeatures::disabled(),
                memory_hints: wgpu::MemoryHints::Performance,
                trace: wgpu::Trace::Off,
            })
            .await
            .context("failed to request wgpu device")?;

        let capabilities = surface.get_capabilities(&adapter);
        let choice = choose_surface_choice(
            &capabilities.formats,
            &capabilities.present_modes,
            &capabilities.alpha_modes,
        );
        let config =
            build_surface_config(choice.format, choice.present_mode, choice.alpha_mode, size);
        surface.configure(&device, &config);

        Ok(Self {
            surface,
            device,
            queue,
            config,
            size: normalize_surface_size(size),
            palette: MineradioPalette::phase_one_default(),
        })
    }

    pub fn resize(&mut self, size: PhysicalSize<u32>) {
        if size.width == 0 || size.height == 0 {
            return;
        }

        self.size = size;
        self.config.width = size.width;
        self.config.height = size.height;
        self.surface.configure(&self.device, &self.config);
    }

    pub fn render(&mut self) -> Result<()> {
        let mut reconfigured_surface = false;
        let output = loop {
            match self.surface.get_current_texture() {
                wgpu::CurrentSurfaceTexture::Success(output)
                | wgpu::CurrentSurfaceTexture::Suboptimal(output) => break output,
                wgpu::CurrentSurfaceTexture::Lost | wgpu::CurrentSurfaceTexture::Outdated
                    if !reconfigured_surface =>
                {
                    self.surface.configure(&self.device, &self.config);
                    reconfigured_surface = true;
                }
                wgpu::CurrentSurfaceTexture::Lost | wgpu::CurrentSurfaceTexture::Outdated => {
                    return Ok(());
                }
                wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                    return Ok(());
                }
                wgpu::CurrentSurfaceTexture::Validation => {
                    anyhow::bail!("unexpected wgpu surface validation failure")
                }
            }
        };

        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Mineradio Clear Encoder"),
            });

        {
            let clear = self.palette.background;
            let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Mineradio Clear Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: clear.r as f64,
                            g: clear.g as f64,
                            b: clear.b as f64,
                            a: clear.a as f64,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_surface_size_clamps_zero_dimension() {
        let normalized = normalize_surface_size(PhysicalSize::new(0, 720));

        assert_eq!(normalized, PhysicalSize::new(1, 720));
    }

    #[test]
    fn choose_surface_choice_prefers_srgb_and_mailbox() {
        let choice = choose_surface_choice(
            &[TextureFormat::Rgba8Unorm, TextureFormat::Bgra8UnormSrgb],
            &[PresentMode::Fifo, PresentMode::Mailbox],
            &[CompositeAlphaMode::Opaque],
        );

        assert_eq!(choice.format, TextureFormat::Bgra8UnormSrgb);
        assert_eq!(choice.present_mode, PresentMode::Mailbox);
        assert_eq!(choice.alpha_mode, CompositeAlphaMode::Opaque);
    }

    #[test]
    fn build_surface_config_uses_render_attachment_and_clamped_size() {
        let config = build_surface_config(
            TextureFormat::Bgra8UnormSrgb,
            PresentMode::Fifo,
            CompositeAlphaMode::Auto,
            normalize_surface_size(PhysicalSize::new(0, 0)),
        );

        assert_eq!(config.usage, TextureUsages::RENDER_ATTACHMENT);
        assert_eq!(config.width, 1);
        assert_eq!(config.height, 1);
        assert_eq!(config.desired_maximum_frame_latency, 2);
    }
}
