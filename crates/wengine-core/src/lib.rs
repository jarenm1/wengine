use std::sync::Arc;
use wengine_ecs::{Schedule, World};
use wengine_render::{register_sprite_systems, Renderer};
use wengine_window::prelude::{WindowApp, WindowConfig, WindowEventDelegate};
use wengine_window::{PhysicalSize, Window};
use winit::{event::WindowEvent, event_loop::ActiveEventLoop};

/// Delegate that wires the window events to the renderer without coupling either crate.
pub struct CoreWindowDelegate {
    world: World,
    schedule: Schedule,
}

impl Default for CoreWindowDelegate {
    fn default() -> Self {
        let mut schedule = Schedule::new();
        // Bake-in built-in sprite render systems
        register_sprite_systems(&mut schedule);
        Self {
            world: World::new(),
            schedule,
        }
    }
}

impl WindowEventDelegate for CoreWindowDelegate {
    fn on_resumed(&mut self, window: &Arc<Window>, _event_loop: &ActiveEventLoop) {
        if self.world.get_resource::<Renderer>().is_none() {
            match pollster::block_on(Renderer::new(window.clone())) {
                Ok(mut renderer) => {
                    renderer.resize(window.inner_size());
                    self.world.insert_resource(renderer);
                }
                Err(err) => log::error!("renderer init failed: {err}"),
            }
        }
    }

    fn on_window_event(
        &mut self,
        window: &Arc<Window>,
        event_loop: &ActiveEventLoop,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::Resized(new_size) => {
                if let Some(renderer) = self.world.get_resource_mut::<Renderer>() {
                    renderer.resize(new_size);
                }
            }
            WindowEvent::RedrawRequested => {
                // Run scheduled systems; a render system should call Renderer::render
                self.schedule.run(&mut self.world);
            }
            _ => {}
        }
    }

    fn on_about_to_wait(&mut self, window: &Arc<Window>, _event_loop: &ActiveEventLoop) {
        // Drive continuous redraws; WindowApp also requests redraw, so this is redundant but harmless
        window.request_redraw();
    }
}

/// Run a minimal application that opens a window and clears the screen each frame.
pub fn run() {
    let _ = env_logger::try_init();
    let config = WindowConfig::default();
    WindowApp::run(config, CoreWindowDelegate::default());
}

/// Run the app and expose `World` and `Schedule` to register systems/resources before the loop.
pub fn run_with<F>(configure: F)
where
    F: FnOnce(&mut World, &mut Schedule),
{
    let _ = env_logger::try_init();
    let config = WindowConfig::default();
    let mut delegate = CoreWindowDelegate::default();
    configure(&mut delegate.world, &mut delegate.schedule);
    WindowApp::run(config, delegate);
}
