//! Native desktop host for Genesis Chronicles.
//!
//! This crate owns OS windowing and input translation only. Rendering,
//! simulation, assets, and game rules remain owned by their canonical
//! Genesis Engine / Genesis Chronicles modules.

use std::time::{Duration, Instant};

use atc_game::engine::GameEngine;
use atc_genesis_renderer::{Camera, CameraMode, CameraRig};
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::{DeviceEvent, ElementState, MouseButton, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, DeviceId, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{CursorGrabMode, Window, WindowId},
};

const WINDOW_TITLE: &str = "Genesis Chronicles";
const DEFAULT_WINDOW_SIZE: PhysicalSize<u32> = PhysicalSize::new(1280, 720);
const FRAME_INTERVAL: Duration = Duration::from_millis(16);
const CAMERA_FOCUS: [f32; 3] = [0.0, 0.0, 0.0];

struct WindowsClient {
    window: Option<Window>,
    game: GameEngine,
    camera_rig: CameraRig,
    mouse_look_active: bool,
}

impl WindowsClient {
    fn new() -> Self {
        let mut game = GameEngine::new();
        game.start();

        Self {
            window: None,
            game,
            camera_rig: CameraRig::default(),
            mouse_look_active: false,
        }
    }

    fn create_main_window(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let attributes = Window::default_attributes()
            .with_title(WINDOW_TITLE)
            .with_inner_size(DEFAULT_WINDOW_SIZE)
            .with_min_inner_size(PhysicalSize::new(960, 540));

        match event_loop.create_window(attributes) {
            Ok(window) => self.window = Some(window),
            Err(error) => {
                eprintln!("Failed to create Genesis Chronicles window: {error}");
                event_loop.exit();
            }
        }
    }

    fn active_camera(&self) -> Camera {
        self.camera_rig.camera(CAMERA_FOCUS)
    }

    fn update_camera_title(&self) {
        if let Some(window) = self.window.as_ref() {
            let perspective = match self.camera_rig.mode() {
                CameraMode::FirstPerson => "First Person",
                CameraMode::ThirdPerson => "Third Person",
            };
            window.set_title(&format!("{WINDOW_TITLE} — {perspective}"));
        }
    }

    fn set_mouse_look(&mut self, active: bool) {
        let Some(window) = self.window.as_ref() else {
            self.mouse_look_active = false;
            return;
        };

        if active {
            let captured = window
                .set_cursor_grab(CursorGrabMode::Locked)
                .or_else(|_| window.set_cursor_grab(CursorGrabMode::Confined))
                .is_ok();
            self.mouse_look_active = captured;
            window.set_cursor_visible(!captured);
        } else {
            let _ = window.set_cursor_grab(CursorGrabMode::None);
            window.set_cursor_visible(true);
            self.mouse_look_active = false;
        }
    }
}

impl ApplicationHandler for WindowsClient {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.create_main_window(event_loop);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(window) = self.window.as_ref() else {
            return;
        };
        if window.id() != window_id {
            return;
        }

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::KeyboardInput { event, .. }
                if event.state == ElementState::Pressed
                    && event.physical_key == PhysicalKey::Code(KeyCode::Escape) =>
            {
                event_loop.exit();
            }
            WindowEvent::KeyboardInput { event, .. }
                if event.state == ElementState::Pressed
                    && event.physical_key == PhysicalKey::Code(KeyCode::KeyV) =>
            {
                self.camera_rig.toggle_mode();
                self.update_camera_title();
                let _ = self.active_camera();
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Right,
                ..
            } => self.set_mouse_look(state == ElementState::Pressed),
            WindowEvent::Focused(false) => self.set_mouse_look(false),
            WindowEvent::RedrawRequested => {
                // Camera state is supplied by the canonical Genesis Engine API.
                // No GPU backend is connected at this gate, so no scene is drawn.
                let _camera = self.active_camera();
                self.game.update();
            }
            _ => {}
        }
    }

    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device_id: DeviceId,
        event: DeviceEvent,
    ) {
        if let DeviceEvent::MouseMotion { delta } = event {
            if self.mouse_look_active {
                self.camera_rig.rotate(delta.0 as f32, delta.1 as f32);
            }
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        event_loop.set_control_flow(ControlFlow::WaitUntil(
            Instant::now() + FRAME_INTERVAL,
        ));
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
    }
}

fn main() {
    let event_loop = EventLoop::new().expect("failed to initialize Windows event loop");
    let mut client = WindowsClient::new();
    event_loop
        .run_app(&mut client)
        .expect("Genesis Chronicles Windows client failed");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_window_defaults_are_valid() {
        assert_eq!(WINDOW_TITLE, "Genesis Chronicles");
        assert!(DEFAULT_WINDOW_SIZE.width >= 960);
        assert!(DEFAULT_WINDOW_SIZE.height >= 540);
    }

    #[test]
    fn game_runtime_starts_and_advances() {
        let mut game = GameEngine::new();
        game.start();

        assert!(game.is_running());
        assert_eq!(game.update(), 1);
    }

    #[test]
    fn canonical_camera_rig_switches_perspective() {
        let mut rig = CameraRig::default();
        assert_eq!(rig.mode(), CameraMode::ThirdPerson);

        rig.toggle_mode();
        assert_eq!(rig.mode(), CameraMode::FirstPerson);

        let camera = rig.camera(CAMERA_FOCUS);
        assert!((camera.position[1] - 1.65).abs() < 0.0001);
        assert!(camera.far > camera.near);
    }

    #[test]
    fn camera_input_rejects_non_finite_deltas() {
        let mut rig = CameraRig::default();
        let before = rig.camera(CAMERA_FOCUS);

        rig.rotate(f32::NAN, f32::INFINITY);

        assert_eq!(rig.camera(CAMERA_FOCUS), before);
    }
}
