## ECS (wengine-ecs)

This crate provides a simple archetype-based ECS with:
- Components via `#[derive(Component)]`
- World and entity creation with `spawn!`
- Read-only queries `Query<T>` and tuple queries `Query<(A, B)>`
- Mutable queries `QueryMut<T>`
- Variadic read-only queries `VQuery<var_type!(...types...)>` using the `variadics` crate
- A minimal sequential `Schedule` to run systems with function-arg injection

### Components
```rust
use wengine_ecs::Component; // re-exported derive macro

#[derive(Component, Clone, Copy, Debug, PartialEq)]
struct Position(f32, f32);

#[derive(Component)]
struct Player;
```

### World and spawning
```rust
use wengine_ecs::{World, spawn};

let mut world = World::new();
let e1 = spawn!(world, Position(0.0, 0.0));
let e2 = spawn!(world, Position(1.0, 0.0));
```

### Query (read-only)
```rust
use wengine_ecs::Query;

let q = Query::<Position> { world: &world, _marker: std::marker::PhantomData };
for (entity, pos) in q.iter() {
    // read-only access
}

// Tuple query up to pairs
let q2 = Query::<(Position, Player)> { world: &world, _marker: std::marker::PhantomData };
for (entity, (pos, _player)) in q2.iter() {}
```

### QueryMut (mutable)
```rust
use wengine_ecs::QueryMut;

let mut q = QueryMut::<Position> { world: &mut world, _marker: std::marker::PhantomData };
q.for_each_mut(|entity, pos| {
    pos.0 += 1.0;
    pos.1 += 2.0;
});
```

### Variadic read-only queries
Powered by the `variadics` crate's tuple-lists. Define an arbitrary-length type list with `var_type!` and iterate `VQuery`:

```rust
use variadics::var_type; // https://hydro.run/rustdoc/variadics/
use wengine_ecs::VQuery;

type TL = var_type!(Position, Player /* , MoreTypes ... */);
let vq = VQuery::<TL>::new(&world);
for (entity, (pos, (_player, ()))) in vq.iter() {
    // nested tuple structure matches the type list
}
```

### Systems and Schedule
Systems are plain closures. `SystemParam` injects arguments at run time.

```rust
use wengine_ecs::{Schedule, Query, QueryMut};

let mut schedule = Schedule::new();

// Read-only system
schedule.add_system::<_, Query<Position>>(|q| {
    for (_e, _p) in q.iter() {}
});

// Mut system
schedule.add_system::<_, QueryMut<Position>>(|mut q| {
    q.for_each_mut(|_, p| { p.0 += 5.0; p.1 += 10.0; });
});

schedule.run(&mut world);
```

### Renderer resource and built-in sprite system
You can insert the `Renderer` as a resource and register built-in sprite systems from `wengine-render`.

```rust
use std::sync::Arc;
use wengine_render::{Renderer, register_sprite_systems};
use wengine_window::Window;
use wengine_ecs::{World, Schedule};

let window: Arc<Window> = /* created earlier via window app */ unimplemented!();
let mut renderer = pollster::block_on(Renderer::new(window)).expect("renderer");

let mut world = World::new();
world.insert_resource(renderer);

let mut schedule = Schedule::new();
register_sprite_systems(&mut schedule);
schedule.run(&mut world);
```

### Renderer integration (simple)
For now, capture external state (like a `Renderer`) in the system closure (e.g., `Arc<Mutex<Renderer>>`) and iterate a renderable component query. Sequential execution ensures no concurrent access.

### Limitations and roadmap
- Scheduler is sequential; no stages, labels, or parallelism yet
- Tuple `Query<(A, B)>` implemented for size 2; `VQuery` supports larger read-only sets
- No resource API yet (e.g., `Res<T>`); can be added easily if desired
- Archetype integrity relies on consistent component vector alignment during spawn

Variadic docs: https://hydro.run/rustdoc/variadics/


