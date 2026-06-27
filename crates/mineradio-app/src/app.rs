use std::sync::Arc;

use mineradio_core::APP_NAME;
use mineradio_renderer::gpu::GpuRenderer;
use tracing::{debug, error, info};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowAttributes, WindowId};

pub struct MineradioNativeApp {
    window: Option<Arc<Window>>,
    renderer: Option<GpuRenderer>,
}

impl MineradioNativeApp {
    pub fn new() -> Self {
        Self {
            window: None,
            renderer: None,
        }
    }
}

impl Default for MineradioNativeApp {
    fn default() -> Self {
        Self::new()
    }
}

impl ApplicationHandler for MineradioNativeApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let attrs = WindowAttributes::default()
            .with_title(format!("{APP_NAME} Rust Native"))
            .with_inner_size(LogicalSize::new(1280.0, 720.0))
            .with_min_inner_size(LogicalSize::new(960.0, 540.0));

        let window = Arc::new(
            event_loop
                .create_window(attrs)
                .expect("failed to create Mineradio native window"),
        );
        let renderer = pollster::block_on(GpuRenderer::new(window.clone()))
            .expect("failed to create Mineradio GPU renderer");

        info!("created native window {:?}", window.id());
        self.renderer = Some(renderer);
        self.window = Some(window.clone());
        window.request_redraw();
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(window) = self.window.as_ref() else {
            return;
        };
        if window.id() != id {
            return;
        }

        match event {
            WindowEvent::CloseRequested => {
                info!("close requested");
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                debug!("window resized to {}x{}", size.width, size.height);
                if let Some(renderer) = self.renderer.as_mut() {
                    renderer.resize(size);
                }
                window.request_redraw();
            }
            WindowEvent::RedrawRequested => {
                if let Some(renderer) = self.renderer.as_mut() {
                    if let Err(err) = renderer.render() {
                        error!("render failed: {err:?}");
                    }
                }
            }
            _ => {}
        }
    }
}
