use std::f32::consts::FRAC_PI_2;

use aerin_ecs::{
    ECS, Entity, SystemTrait,
    components::{camera::Camera, transform::TransformComponent},
};
use aerin_input::{Input, KeyCode};
use aerin_math::{Mat4, Vec3};
use aerin_renderer::Renderer;

const MAX_PITCH: f32 = FRAC_PI_2 - 0.01;

#[derive(Default)]
pub struct CameraMovementSystem;

impl SystemTrait for CameraMovementSystem {
    fn type_of() -> &'static str
    where
        Self: Sized,
    {
        "CameraMovement"
    }

    fn start(&mut self, _entities: &mut [Entity], _ecs: &mut ECS) {}

    fn update(&mut self, entities: &mut [Entity], ecs: &mut ECS) {
        let (forward_input, right_input, up_input, mouse_dx, mouse_dy) = {
            let input = ecs.get_resource::<Input>();
            let mut forward = 0.0_f32;
            let mut right = 0.0_f32;
            let mut up = 0.0_f32;

            if input.is_key_held(KeyCode::KeyW) {
                forward += 1.0;
            }
            if input.is_key_held(KeyCode::KeyS) {
                forward -= 1.0;
            }
            if input.is_key_held(KeyCode::KeyD) {
                right += 1.0;
            }
            if input.is_key_held(KeyCode::KeyA) {
                right -= 1.0;
            }
            if input.is_key_held(KeyCode::Space) {
                up += 1.0;
            }
            if input.is_key_held(KeyCode::ShiftLeft) {
                up -= 1.0;
            }

            let (dx, dy) = input.mouse_delta();

            (forward, right, up, dx, dy)
        };

        let speed = 20.0;
        let sensitivity = 0.002;
        let dt = 0.016;

        let Some(&camera_id) = entities.first() else {
            return;
        };

        let view = {
            let mut cmp = ecs.get_component_mut::<TransformComponent>(camera_id);

            // Apply mouse look (yaw around Y, clamped pitch around X)
            cmp.rotation.y -= mouse_dx * sensitivity;
            cmp.rotation.x = (cmp.rotation.x - mouse_dy * sensitivity).clamp(-MAX_PITCH, MAX_PITCH);

            // Forward (-Z) and Right (+X) vectors derived from yaw (rotation.y)
            let (sin_y, cos_y) = cmp.rotation.y.sin_cos();
            let forward = Vec3::new(-sin_y, 0.0, -cos_y);
            let right = Vec3::new(cos_y, 0.0, -sin_y);

            cmp.position.x += (forward.x * forward_input + right.x * right_input) * speed * dt;
            cmp.position.y += up_input * speed * dt;
            cmp.position.z += (forward.z * forward_input + right.z * right_input) * speed * dt;

            // View matrix = inverse of camera transform: R_z(-z) * R_x(-x) * R_y(-y) * T(-pos)
            let inv_translation =
                Mat4::translate(Vec3::new(-cmp.position.x, -cmp.position.y, -cmp.position.z));
            let inv_rotation = Mat4::rotate_z(-cmp.rotation.z)
                * Mat4::rotate_x(-cmp.rotation.x)
                * Mat4::rotate_y(-cmp.rotation.y);

            inv_rotation * inv_translation
        };

        let renderer = ecs.get_resource::<Renderer>();
        let window = ecs.get_resource::<aerin_window::Window>();
        let camera_cmp = ecs.get_component::<Camera>(camera_id);

        let proj = Mat4::projection(
            camera_cmp.fov,
            window.width() as f32,
            window.height() as f32,
            camera_cmp.near_plane,
            camera_cmp.far_plane,
        );

        let view_proj = (proj * view).to_array();

        renderer.camera_buffer.write(renderer.queue(), &view_proj);
    }

    fn fixed_update(&mut self, _entities: &mut [Entity]) {}
}
