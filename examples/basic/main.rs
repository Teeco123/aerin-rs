mod systems;

use aerin_app::App;
use aerin_ecs::components::{
    camera::Camera, material::MaterialComponent, mesh::MeshComponent, transform::TransformComponent,
};
use aerin_window::WindowConfig;

use crate::systems::camera_movement::CameraMovementSystem;

fn main() {
    let mut app = App::new();
    let window_config = WindowConfig::default();

    app.ecs.register_system::<CameraMovementSystem>();
    app.ecs.update_signature::<CameraMovementSystem, Camera>();
    app.ecs
        .update_signature::<CameraMovementSystem, TransformComponent>();

    let camera = app.ecs.create_entity();
    app.ecs.insert_component::<Camera>(camera);
    app.ecs.insert_component::<TransformComponent>(camera);

    for _ in 0..=1000 {
        let i = app.ecs.create_entity();
        app.ecs.insert_component::<TransformComponent>(i);
        app.ecs.insert_component::<MaterialComponent>(i);
        app.ecs.insert_component::<MeshComponent>(i);
    }

    app.run(window_config);
}
