use std::sync::Arc;
use std::time::Instant;

use mineradio_core::time::FrameClock;
use mineradio_core::ui::{UiPoint, UiSize};
use mineradio_renderer::gpu::GpuRenderer;
use mineradio_ui::input::UiInputEvent;
use mineradio_ui::model::UiModel;
use tracing::{debug, error, info};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use winit::event::{ElementState, MouseScrollDelta, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowAttributes, WindowId};

const PIXELS_PER_SCROLL_LINE: f32 = 32.0;

pub fn pointer_to_ui_point(position: PhysicalPosition<f64>) -> UiPoint {
    UiPoint::new(position.x as f32, position.y as f32)
}

pub fn scroll_delta_to_lines(delta: MouseScrollDelta) -> f32 {
    match delta {
        MouseScrollDelta::LineDelta(_, y) => y,
        MouseScrollDelta::PixelDelta(position) => position.y as f32 / PIXELS_PER_SCROLL_LINE,
    }
}

pub struct MineradioNativeApp {
    window: Option<Arc<Window>>,
    renderer: Option<GpuRenderer>,
    frame_clock: Option<FrameClock>,
    ui: Option<UiModel>,
}

impl MineradioNativeApp {
    pub fn new() -> Self {
        Self {
            window: None,
            renderer: None,
            frame_clock: None,
            ui: None,
        }
    }

    fn resize_ui(&mut self, size: PhysicalSize<u32>) {
        if let Some(ui) = self.ui.as_mut() {
            ui.handle_input(UiInputEvent::Resized(UiSize::new(
                size.width as f32,
                size.height as f32,
            )));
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
            .with_title("Mineradio Rust Native")
            .with_inner_size(LogicalSize::new(1280.0, 720.0))
            .with_min_inner_size(LogicalSize::new(960.0, 540.0));

        let window = Arc::new(
            event_loop
                .create_window(attrs)
                .expect("failed to create Mineradio native window"),
        );
        let renderer = pollster::block_on(GpuRenderer::new(window.clone()))
            .expect("failed to create Mineradio GPU renderer");
        let size = window.inner_size();

        self.ui = Some(UiModel::new(UiSize::new(
            size.width as f32,
            size.height as f32,
        )));
        self.frame_clock = Some(FrameClock::new(Instant::now()));
        self.renderer = Some(renderer);
        self.window = Some(window.clone());

        info!("created native window {:?}", window.id());
        window.request_redraw();
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(window) = self.window.clone() else {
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
                self.resize_ui(size);
                window.request_redraw();
            }
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(ui) = self.ui.as_mut() {
                    ui.handle_input(UiInputEvent::PointerMoved(pointer_to_ui_point(position)));
                }
                window.request_redraw();
            }
            WindowEvent::MouseInput { state, .. } => {
                if let Some(ui) = self.ui.as_mut() {
                    match state {
                        ElementState::Pressed => {
                            ui.handle_input(UiInputEvent::PointerPressedPrimary)
                        }
                        ElementState::Released => {
                            ui.handle_input(UiInputEvent::PointerReleasedPrimary)
                        }
                    }
                }
                window.request_redraw();
            }
            WindowEvent::MouseWheel { delta, .. } => {
                if let Some(ui) = self.ui.as_mut() {
                    ui.handle_input(UiInputEvent::WheelScrolled {
                        delta_y: scroll_delta_to_lines(delta),
                    });
                }
                window.request_redraw();
            }
            WindowEvent::KeyboardInput { event, .. } => {
                // The current UI model reacts to discrete keyboard actions on key press only.
                // Release events do not carry additional state transitions yet.
                if event.state == ElementState::Pressed {
                    if let Some(ui) = self.ui.as_mut() {
                        match event.logical_key {
                            Key::Named(NamedKey::Tab) => ui.handle_input(UiInputEvent::FocusNext),
                            Key::Named(NamedKey::Enter) => {
                                ui.handle_input(UiInputEvent::ActivateFocused)
                            }
                            Key::Character(ref text) if text.eq_ignore_ascii_case("v") => {
                                ui.handle_input(UiInputEvent::ToggleConsoleDrawer)
                            }
                            _ => {}
                        }
                    }
                }
                window.request_redraw();
            }
            WindowEvent::RedrawRequested => {
                if let (Some(ui), Some(clock), Some(renderer)) = (
                    self.ui.as_mut(),
                    self.frame_clock.as_mut(),
                    self.renderer.as_mut(),
                ) {
                    let frame = clock.tick(Instant::now());
                    ui.tick(frame);
                    let snapshot = ui.snapshot();
                    if let Err(err) = renderer.render(&snapshot) {
                        error!("render failed: {err:?}");
                    }
                }
                window.request_redraw();
            }
            _ => {}
        }
    }
}
