## Window crate (wengine-window)

`wengine-window` provides a thin, decoupled wrapper around `winit` that:
- Owns the platform window
- Implements `ApplicationHandler`
- Delegates lifecycle and input events to user code via a trait

No coupling to rendering or ECS; consumers integrate by implementing the delegate.

### Key types
- `WindowConfig`: minimal configuration (title, fullscreen)
- `WindowEventDelegate`: trait to handle lifecycle and `WindowEvent`s
- `WindowApp<T>`: owns the `winit::window::Window` and forwards events to `T`
- Re-exports: `Window`, `PhysicalSize`

### Platform support
- Desktop and Web (`wasm32`). On Web, a `<canvas id="wengine-canvas">` is created and attached to the document body and used by `winit`.

### Usage
```rust
use std::sync::Arc;
use wengine_window::prelude::{WindowApp, WindowConfig, WindowEventDelegate};
use wengine_window::Window;
use winit::{event::WindowEvent, event_loop::ActiveEventLoop};

#[derive(Default)]
struct MyDelegate;

impl WindowEventDelegate for MyDelegate {
    fn on_resumed(&mut self, _window: &Arc<Window>, _event_loop: &ActiveEventLoop) {}
    fn on_window_event(&mut self, _window: &Arc<Window>, _loop: &ActiveEventLoop, event: WindowEvent) {
        if let WindowEvent::CloseRequested = event { _loop.exit(); }
    }
}

fn main() {
    let config = WindowConfig { title: "My App".into(), fullscreen: false };
    WindowApp::run(config, MyDelegate::default());
}
```

### Design notes
- `WindowApp` filters events by owned `WindowId`
- `about_to_wait` requests a redraw each tick to drive a steady loop
- Thread-safe `Arc<Window>` is passed to the delegate


