use aerin_math::{Mat4, Vec3};
use aerin_renderer::{
    Renderer,
    renderer::{DrawItem, StandardUniforms},
};
use aerin_time::Time;
use std::{
    f32::consts::TAU,
    hash::{BuildHasher, Hasher, RandomState},
};

use crate::components::{
    material::MaterialComponent, mesh::MeshComponent, transform::TransformComponent,
};

fn rand_f32() -> f32 {
    let hash = RandomState::new().build_hasher().finish();
    let norm = (hash as f64 / u64::MAX as f64) as f32; // [0.0, 1.0]
    norm * 100.0 - 50.0 // [-10.0, 10.0]
}

fn rand_f32_0_1() -> f32 {
    let hash = RandomState::new().build_hasher().finish();
    let norm = (hash as f64 / u64::MAX as f64) as f32; // [0.0, 1.0]
    norm
}

#[derive(Default)]
pub struct RenderableSystem;

impl crate::SystemTrait for RenderableSystem {
    fn type_of() -> &'static str
    where
        Self: Sized,
    {
        "Renderable"
    }

    fn start(&mut self, entities: &mut [crate::Entity], ecs: &mut crate::ECS) {
        let renderer = ecs.get_resource::<Renderer>();
        let material = renderer.materials.get(&0);
        let uniform = StandardUniforms {
            base_color: [
                rand_f32_0_1(),
                rand_f32_0_1(),
                rand_f32_0_1(),
                rand_f32_0_1(),
            ],
            roughness: 0.0,
            _pad: [0.0; 3],
        };
        material.unwrap().write_uniform(renderer.queue(), &uniform);

        for entity in entities {
            let mut transform = ecs.get_component_mut::<TransformComponent>(*entity);
            transform.position += Vec3::new(rand_f32(), rand_f32(), rand_f32());
            transform.rotation = Vec3::new(
                rand_f32_0_1() * TAU,
                rand_f32_0_1() * TAU,
                rand_f32_0_1() * TAU,
            )
        }
    }
    fn update(&mut self, entities: &mut [crate::Entity], ecs: &mut crate::ECS) {
        let mut renderer = ecs.get_resource_mut::<Renderer>();
        let time = ecs.get_resource::<Time>();
        renderer.draw_items.clear();

        let speed = 0.2;
        let angle = time.elapsed() * speed * TAU;

        let r = angle.sin() * 0.5 + 0.5;
        let g = (angle + TAU / 3.0).sin() * 0.5 + 0.5;
        let b = (angle + 2.0 * TAU / 3.0).sin() * 0.5 + 0.5;

        let uniform = StandardUniforms {
            base_color: [r, g, b, 1.0],
            roughness: 0.0,
            _pad: [0.0; 3],
        };
        let material = renderer.materials.get(&0);
        material.unwrap().write_uniform(renderer.queue(), &uniform);

        let transforms: Vec<[f32; 16]> = entities
            .iter()
            .map(|id| {
                let cmp = ecs.get_component::<TransformComponent>(*id);
                let mesh_id = ecs.get_component::<MeshComponent>(*id).mesh_id;
                let material_id = ecs.get_component::<MaterialComponent>(*id).material_id;

                renderer.draw_items.push(DrawItem {
                    material: material_id,
                    mesh: mesh_id,
                });

                let translation = Mat4::translate(cmp.position);
                let rotation = Mat4::rotate_y(cmp.rotation.y + time.elapsed())
                    * Mat4::rotate_x(cmp.rotation.x + time.elapsed())
                    * Mat4::rotate_z(cmp.rotation.z + time.elapsed());
                let scale = Mat4::scale(cmp.scale);

                (translation * rotation * scale).to_array()
            })
            .collect();

        if !transforms.is_empty() {
            renderer.entity_buffer.write(renderer.queue(), &transforms);
            renderer.entities_count = transforms.len() as u64;
        }
    }
    fn fixed_update(&mut self, _entities: &mut [crate::Entity]) {}
}
