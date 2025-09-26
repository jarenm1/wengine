use wengine_core::run_with;
use wengine_ecs::{spawn, Schedule, World};
use wengine_render::Sprite;

fn main() {
    run_with(|world, schedule| {
        schedule.add_system(setup_sprite);
    });
}

fn setup_sprite(world: &mut World) {
    spawn!(
        world,
        Sprite {
            x: 100.0,
            y: 100.0,
            size: 32.0,
            color: [0.9, 0.2, 0.3, 1.0],
            texture: None,
        }
    );
}
