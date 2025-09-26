## Renderer crate (wengine-render)

`wengine-render` wraps `wgpu` to render to a `winit::window::Window` surface. It is intentionally minimal and independent of ECS/window orchestration.

### API
- `Renderer::new(window: Arc<Window>) -> Result<Renderer, RenderError>`: async init (use `pollster::block_on` on desktop)
- `Renderer::resize(new_size: PhysicalSize<u32>)`: reconfigure surface when the window size changes
- `Renderer::render() -> Result<(), RenderError>`: render a frame (clears to a color)

### Errors (`RenderError`)
- `SurfaceLost`: surface needs reconfiguration; call `resize(current_size)`
- `OutOfMemory`: unrecoverable; exit the app
- `Timeout`: not fatal; try again later
- `OtherSurface(wgpu::SurfaceError)`: other surface errors (log/warn)
- Plus creation-time errors: `SurfaceCreation`, `RequestAdapter`, `RequestDevice`, `GetAdapter`

### Example
```rust
use std::sync::Arc;
use wengine_window::{Window, PhysicalSize};
use wengine_render::{Renderer, RenderError};

fn create_renderer(window: Arc<Window>) -> Renderer {
    let mut renderer = pollster::block_on(Renderer::new(window.clone())).expect("renderer");
    renderer.resize(window.inner_size());
    renderer
}
```

### Notes
- Chooses an sRGB format if available
- Configures desired maximum frame latency to 2
- Present mode/alpha mode chosen from surface capabilities


