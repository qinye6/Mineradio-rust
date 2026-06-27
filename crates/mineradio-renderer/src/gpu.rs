use std::sync::Arc;

use anyhow::{Context, Result};
use bytemuck::{Pod, Zeroable};
use glyphon::{
    Attrs, Buffer, Cache, Color, Family, FontSystem, Metrics, Resolution, Shaping, SwashCache,
    TextArea, TextAtlas, TextBounds, TextRenderer, Viewport,
};
use mineradio_core::scene::SceneSnapshot;
use wgpu::util::DeviceExt;
use wgpu::{CompositeAlphaMode, PresentMode, TextureFormat, TextureUsages};
use winit::dpi::PhysicalSize;
use winit::window::Window;

use crate::color::{LinearRgba, MineradioPalette};
use crate::scene::build_scene_batches;

const QUAD_SHADER: &str = r#"
struct VertexIn {
    @location(0) position: vec2<f32>,
    @location(1) color: vec4<f32>,
};

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
};

@vertex
fn vs_main(input: VertexIn) -> VertexOut {
    var out: VertexOut;
    out.position = vec4<f32>(input.position, 0.0, 1.0);
    out.color = input.color;
    return out;
}

@fragment
fn fs_main(input: VertexOut) -> @location(0) vec4<f32> {
    return input.color;
}
"#;

pub struct GpuRenderer {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    size: PhysicalSize<u32>,
    palette: MineradioPalette,
    quad_pipeline: wgpu::RenderPipeline,
    font_system: FontSystem,
    swash_cache: SwashCache,
    text_viewport: Viewport,
    text_atlas: TextAtlas,
    text_renderer: TextRenderer,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
struct QuadVertex {
    position: [f32; 2],
    color: [f32; 4],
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

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Mineradio Quad Shader"),
            source: wgpu::ShaderSource::Wgsl(QUAD_SHADER.into()),
        });
        let quad_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Mineradio Quad Layout"),
            bind_group_layouts: &[],
            immediate_size: 0,
        });
        let quad_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Mineradio Quad Pipeline"),
            layout: Some(&quad_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<QuadVertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x2,
                            offset: 0,
                            shader_location: 0,
                        },
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x4,
                            offset: 8,
                            shader_location: 1,
                        },
                    ],
                }],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        let font_system = FontSystem::new();
        let swash_cache = SwashCache::new();
        let cache = Cache::new(&device);
        let mut text_viewport = Viewport::new(&device, &cache);
        text_viewport.update(
            &queue,
            Resolution {
                width: config.width,
                height: config.height,
            },
        );
        let mut text_atlas = TextAtlas::new(&device, &queue, &cache, config.format);
        let text_renderer = TextRenderer::new(
            &mut text_atlas,
            &device,
            wgpu::MultisampleState::default(),
            None,
        );

        Ok(Self {
            surface,
            device,
            queue,
            config,
            size: normalize_surface_size(size),
            palette: MineradioPalette::phase_one_default(),
            quad_pipeline,
            font_system,
            swash_cache,
            text_viewport,
            text_atlas,
            text_renderer,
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
        self.text_viewport.update(
            &self.queue,
            Resolution {
                width: size.width,
                height: size.height,
            },
        );
    }

    pub fn render(&mut self, snapshot: &SceneSnapshot) -> Result<()> {
        let output = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(output)
            | wgpu::CurrentSurfaceTexture::Suboptimal(output) => output,
            wgpu::CurrentSurfaceTexture::Lost | wgpu::CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.config);
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                anyhow::bail!("unexpected wgpu surface validation failure")
            }
        };

        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Mineradio Scene Encoder"),
            });

        let batches = build_scene_batches(snapshot, &self.palette);
        let quad_vertices = batches
            .quads
            .iter()
            .flat_map(|quad| {
                quad_vertices_for(
                    quad.rect,
                    quad.fill,
                    snapshot.viewport.width,
                    snapshot.viewport.height,
                )
            })
            .collect::<Vec<_>>();

        {
            let clear = self.palette.background;
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Mineradio Quad Pass"),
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

            if !quad_vertices.is_empty() {
                let quad_buffer =
                    self.device
                        .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                            label: Some("Mineradio Quad Buffer"),
                            contents: bytemuck::cast_slice(&quad_vertices),
                            usage: wgpu::BufferUsages::VERTEX,
                        });
                pass.set_pipeline(&self.quad_pipeline);
                pass.set_vertex_buffer(0, quad_buffer.slice(..));
                pass.draw(0..quad_vertices.len() as u32, 0..1);
            }
        }

        if !batches.text_runs.is_empty() {
            let mut text_buffers = Vec::with_capacity(batches.text_runs.len());
            for run in &batches.text_runs {
                let mut buffer = Buffer::new(&mut self.font_system, Metrics::new(20.0, 24.0));
                buffer.set_size(&mut self.font_system, Some(run.rect[2]), Some(run.rect[3]));
                buffer.set_text(
                    &mut self.font_system,
                    &run.text,
                    &Attrs::new().family(Family::SansSerif),
                    Shaping::Advanced,
                    None,
                );
                buffer.shape_until_scroll(&mut self.font_system, false);
                text_buffers.push(buffer);
            }

            let text_areas = text_buffers
                .iter()
                .zip(batches.text_runs.iter())
                .map(|(buffer, run)| TextArea {
                    buffer,
                    left: run.rect[0],
                    top: run.rect[1],
                    scale: 1.0,
                    bounds: TextBounds {
                        left: run.rect[0] as i32,
                        top: run.rect[1] as i32,
                        right: (run.rect[0] + run.rect[2]) as i32,
                        bottom: (run.rect[1] + run.rect[3]) as i32,
                    },
                    default_color: text_run_color(
                        &self.palette.text_muted,
                        &self.palette.text_primary,
                        run.emphasis,
                    ),
                    custom_glyphs: &[],
                })
                .collect::<Vec<_>>();

            self.text_renderer.prepare(
                &self.device,
                &self.queue,
                &mut self.font_system,
                &mut self.text_atlas,
                &self.text_viewport,
                text_areas,
                &mut self.swash_cache,
            )?;

            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Mineradio Text Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            self.text_renderer
                .render(&self.text_atlas, &self.text_viewport, &mut pass)?;
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();
        Ok(())
    }
}

fn text_run_color(muted: &LinearRgba, primary: &LinearRgba, emphasis: f32) -> Color {
    let t = emphasis.clamp(0.0, 1.0);
    let lerp = |low: f32, high: f32| low + (high - low) * t;
    Color::rgba(
        linear_to_srgb_u8(lerp(muted.r, primary.r)),
        linear_to_srgb_u8(lerp(muted.g, primary.g)),
        linear_to_srgb_u8(lerp(muted.b, primary.b)),
        linear_to_srgb_u8(lerp(muted.a, primary.a)),
    )
}

fn linear_to_srgb_u8(value: f32) -> u8 {
    let value = value.clamp(0.0, 1.0);
    let srgb = if value <= 0.003_130_8 {
        value * 12.92
    } else {
        1.055 * value.powf(1.0 / 2.4) - 0.055
    };
    (srgb.clamp(0.0, 1.0) * 255.0).round() as u8
}

fn quad_vertices_for(
    rect: [f32; 4],
    color: LinearRgba,
    viewport_width: f32,
    viewport_height: f32,
) -> [QuadVertex; 6] {
    let x0 = rect[0] / viewport_width * 2.0 - 1.0;
    let x1 = (rect[0] + rect[2]) / viewport_width * 2.0 - 1.0;
    let y0 = 1.0 - rect[1] / viewport_height * 2.0;
    let y1 = 1.0 - (rect[1] + rect[3]) / viewport_height * 2.0;
    let tint = [color.r, color.g, color.b, color.a];

    [
        QuadVertex {
            position: [x0, y0],
            color: tint,
        },
        QuadVertex {
            position: [x1, y0],
            color: tint,
        },
        QuadVertex {
            position: [x1, y1],
            color: tint,
        },
        QuadVertex {
            position: [x0, y0],
            color: tint,
        },
        QuadVertex {
            position: [x1, y1],
            color: tint,
        },
        QuadVertex {
            position: [x0, y1],
            color: tint,
        },
    ]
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

    #[test]
    fn text_run_color_tracks_emphasis_endpoints() {
        let muted = LinearRgba::new(0.1, 0.1, 0.1, 1.0);
        let primary = LinearRgba::new(1.0, 1.0, 1.0, 1.0);

        assert_eq!(
            text_run_color(&muted, &primary, 0.0),
            Color::rgb(89, 89, 89)
        );
        assert_eq!(
            text_run_color(&muted, &primary, 1.0),
            Color::rgba(255, 255, 255, 255)
        );
    }
}
