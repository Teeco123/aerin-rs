use aerin_math::{Mat4, Vec3};
use aerin_renderer::{Renderer, renderer::DrawItem};
use aerin_time::Time;
use std::hash::{BuildHasher, Hasher, RandomState};

use crate::components::{
    material::MaterialComponent, mesh::MeshComponent, transform::TransformComponent,
};

fn rand_f32() -> f32 {
    let hash = RandomState::new().build_hasher().finish();
    let norm = (hash as f64 / u64::MAX as f64) as f32; // [0.0, 1.0]
    norm * 100.0 - 50.0 // [-10.0, 10.0]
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
        for entity in entities {
            let mut transform = ecs.get_component_mut::<TransformComponent>(*entity);
            transform.position += Vec3::new(rand_f32(), rand_f32(), rand_f32())
        }
    }
    fn update(&mut self, entities: &mut [crate::Entity], ecs: &mut crate::ECS) {
        let mut renderer = ecs.get_resource_mut::<Renderer>();
        let time = ecs.get_resource::<Time>();
        renderer.draw_items.clear();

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
