//! Native desktop host for Genesis Chronicles.
//!
//! This crate owns OS windowing and input translation only. Rendering,
//! simulation, assets, and game rules remain owned by their canonical
//! Genesis Engine / Genesis Chronicles modules.

use std::time::Instant;

use atc_game::engine::GameEngine;
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::{ElementState, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowId},
};

const WINDOW_TITLE: &str = "Genesis Chronicles";
const DEFAULT_WINDOW_SIZE: PhysicalSize<u32> = PhysicalSize::new(1280, 720);

struct WindowsClient {
    window: Option<Window>,
    game: GameEngine,
    last_redraw: Instant,
}

impl WindowsClient {
    fn new() -> Self {
        let mut game = GameEngine::new();
        game.start();

        Self {
            window: None,
            game,
            last_redraw: Instant::now(),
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
            WindowEvent::RedrawRequested => {
                // The native host is intentionally renderer-agnostic.
                // A production renderer must be supplied by genesis-engine;
                // this client must not introduce a second rendering SSOT.
                self.game.update();
                self.last_redraw = Instant::now();
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        event_loop.set_control_flow(ControlFlow::Wait);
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
}
