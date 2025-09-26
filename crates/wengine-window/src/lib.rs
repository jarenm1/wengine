use std::sync::Arc;
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::WindowAttributes,
};

pub use winit::{dpi::PhysicalSize, window::Window};


#[cfg(target_arch = "wasm32")]
use winit::platform::web::{EventLoopExtWebSys, WindowAttributesExtWebSys};

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use web_sys::{Document, HtmlCanvasElement, Window as WebWindow};

/// Public re-exports for convenience
pub mod prelude {
    pub use crate::{WindowApp, WindowConfig, WindowEventDelegate};
}

/// Configuration for window creation across platforms.
#[derive(Debug, Clone)]
pub struct WindowConfig {
    pub title: String,
    pub fullscreen: bool,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            title: String::from("wengine"),
            fullscreen: false,
        }
    }
}

/// Trait for consuming window lifecycle and events without depending on rendering.
pub trait WindowEventDelegate {
    fn on_resumed(&mut self, _window: &Arc<Window>, _event_loop: &ActiveEventLoop) {}
    fn on_window_event(
        &mut self,
        _window: &Arc<Window>,
        _event_loop: &ActiveEventLoop,
        _event: WindowEvent,
    ) {
    }
    fn on_about_to_wait(&mut self, _window: &Arc<Window>, _event_loop: &ActiveEventLoop) {}
}

/// Application that owns the `winit::window::Window` and delegates events.
pub struct WindowApp<T: WindowEventDelegate + 'static> {
    config: WindowConfig,
    window: Option<Arc<Window>>,
    window_id: Option<winit::window::WindowId>,
    delegate: T,
}

impl<T: WindowEventDelegate + 'static> WindowApp<T> {
    pub fn new(config: WindowConfig, delegate: T) -> Self {
        Self {
            config,
            window: None,
            window_id: None,
            delegate,
        }
    }

    /// Returns a cloned handle to the window if it exists yet.
    pub fn window(&self) -> Option<Arc<Window>> {
        self.window.clone()
    }

    /// Create and run the app on the current platform.
    pub fn run(config: WindowConfig, delegate: T)
    where
        T: Sized,
    {
        let event_loop = EventLoop::new().expect("Failed to create event loop");
        let mut app = WindowApp::new(config, delegate);

        #[cfg(target_arch = "wasm32")]
        {
            event_loop.spawn_app(app);
            return;
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            event_loop
                .run_app(&mut app)
                .expect("Failed to run event loop");
        }
    }

    fn create_window(&self, event_loop: &ActiveEventLoop) -> Window {
        #[cfg(target_arch = "wasm32")]
        {
            let (window, document, body) = self.web_window_document_body();

            let canvas: HtmlCanvasElement = document
                .create_element("canvas")
                .expect("create canvas")
                .dyn_into::<HtmlCanvasElement>()
                .expect("cast to HtmlCanvasElement");

            canvas.set_id("wengine-canvas");
            let _ = body.append_child(&canvas);

            let attrs = WindowAttributes::default()
                .with_title(&self.config.title)
                .with_canvas(Some(canvas));

            return event_loop
                .create_window(attrs)
                .expect("create winit window");
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            use winit::window::Fullscreen;
            let mut attrs = WindowAttributes::default().with_title(&self.config.title);
            if self.config.fullscreen {
                attrs = attrs.with_fullscreen(Some(Fullscreen::Borderless(None)));
            }
            return event_loop
                .create_window(attrs)
                .expect("create winit window");
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn web_window_document_body(&self) -> (WebWindow, Document, web_sys::HtmlElement) {
        let window: WebWindow = web_sys::window().expect("web window");
        let document: Document = window.document().expect("web document");
        let body = document.body().expect("document body");
        (window, document, body)
    }
}

impl<T: WindowEventDelegate + 'static> ApplicationHandler for WindowApp<T> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let window = self.create_window(event_loop);
            let window_id = window.id();
            let window = Arc::new(window);
            self.window = Some(window.clone());
            self.window_id = Some(window_id);
            self.delegate.on_resumed(&window, event_loop);
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        if let (Some(owned_id), Some(window)) = (self.window_id, self.window.as_ref()) {
            if owned_id != window_id {
                return;
            }
            // Forward all events to delegate. Consumers can branch on the variant they care about.
            self.delegate.on_window_event(window, event_loop, event);
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(window) = self.window.as_ref() {
            // Keep the redraw cycle running by default; consumers can ignore if undesired.
            window.request_redraw();
            self.delegate.on_about_to_wait(window, event_loop);
        }
    }
}
