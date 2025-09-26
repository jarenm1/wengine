## Core crate (wengine-core)

`wengine-core` wires the window and renderer into a minimal runnable application without introducing coupling between the two crates.

### How it works
- Implements a `CoreWindowDelegate` that owns an optional `Renderer`
- On `on_resumed`: initialize the renderer for the current window
- On `Resized`: call `renderer.resize(new_size)`
- On `RedrawRequested`: call `renderer.render()` and handle `RenderError`
- On `CloseRequested`: call `event_loop.exit()`

### Running
```bash
cargo run -p wengine-core
```

### Entry points
- `wengine_core::run()`: sets up logging, builds a `WindowConfig`, and runs `WindowApp` with `CoreWindowDelegate`
- `bin`: `crates/wengine-core/src/main.rs` calls `wengine_core::run()`

### Related docs
- ECS overview: `docs/ecs.md`

### Error handling policy
- `SurfaceLost`: reconfigure via `resize(current_size)` and continue
- `OutOfMemory`: exit the event loop
- `Timeout`: request another redraw and continue
- Other errors: log at warn/error as appropriate


