use aerin_math::{Mat4, Vec2, Vec3};
use aerin_renderer::{Mesh, Renderer, Vertex, renderer::DrawItem};
use aerin_time::Time;
use std::hash::{BuildHasher, Hasher, RandomState};

use crate::components::{
    mesh::MeshComponent, shader::ShaderComponent, transform::TransformComponent,
};

fn rand_f32() -> f32 {
    let hash = RandomState::new().build_hasher().finish();
    let norm = (hash as f64 / u64::MAX as f64) as f32; // [0.0, 1.0]
    norm * 20.0 - 10.0 // [-10.0, 10.0]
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
        let mut renderer = ecs.get_resource_mut::<Renderer>();

        let vertices = &[
            // Front (+Z)
            Vertex {
                position: Vec3::new(-0.25, -0.25, 0.25),
                color: Vec3::new(0.25, 0.05, 0.05),
                uv: Vec2::new(0.0, 1.0),
            },
            Vertex {
                position: Vec3::new(0.25, -0.25, 0.25),
                color: Vec3::new(0.25, 0.05, 0.05),
                uv: Vec2::new(1.0, 1.0),
            },
            Vertex {
                position: Vec3::new(0.25, 0.25, 0.25),
                color: Vec3::new(0.25, 0.05, 0.05),
                uv: Vec2::new(1.0, 0.0),
            },
            Vertex {
                position: Vec3::new(-0.25, 0.25, 0.25),
                color: Vec3::new(0.25, 0.05, 0.05),
                uv: Vec2::new(0.0, 0.0),
            },
            // Back (-Z)
            Vertex {
                position: Vec3::new(0.25, -0.25, -0.25),
                color: Vec3::new(0.05, 0.25, 0.25),
                uv: Vec2::new(0.0, 1.0),
            },
            Vertex {
                position: Vec3::new(-0.25, -0.25, -0.25),
                color: Vec3::new(0.05, 0.25, 0.25),
                uv: Vec2::new(1.0, 1.0),
            },
            Vertex {
                position: Vec3::new(-0.25, 0.25, -0.25),
                color: Vec3::new(0.05, 0.25, 0.25),
                uv: Vec2::new(1.0, 0.0),
            },
            Vertex {
                position: Vec3::new(0.25, 0.25, -0.25),
                color: Vec3::new(0.05, 0.25, 0.25),
                uv: Vec2::new(0.0, 0.0),
            },
            // Right (+X)
            Vertex {
                position: Vec3::new(0.25, -0.25, 0.25),
                color: Vec3::new(0.05, 0.25, 0.05),
                uv: Vec2::new(0.0, 1.0),
            },
            Vertex {
                position: Vec3::new(0.25, -0.25, -0.25),
                color: Vec3::new(0.05, 0.25, 0.05),
                uv: Vec2::new(1.0, 1.0),
            },
            Vertex {
                position: Vec3::new(0.25, 0.25, -0.25),
                color: Vec3::new(0.05, 0.25, 0.05),
                uv: Vec2::new(1.0, 0.0),
            },
            Vertex {
                position: Vec3::new(0.25, 0.25, 0.25),
                color: Vec3::new(0.05, 0.25, 0.05),
                uv: Vec2::new(0.0, 0.0),
            },
            // Left (-X)
            Vertex {
                position: Vec3::new(-0.25, -0.25, -0.25),
                color: Vec3::new(0.25, 0.05, 0.25),
                uv: Vec2::new(0.0, 1.0),
            },
            Vertex {
                position: Vec3::new(-0.25, -0.25, 0.25),
                color: Vec3::new(0.25, 0.05, 0.25),
                uv: Vec2::new(1.0, 1.0),
            },
            Vertex {
                position: Vec3::new(-0.25, 0.25, 0.25),
                color: Vec3::new(0.25, 0.05, 0.25),
                uv: Vec2::new(1.0, 0.0),
            },
            Vertex {
                position: Vec3::new(-0.25, 0.25, -0.25),
                color: Vec3::new(0.25, 0.05, 0.25),
                uv: Vec2::new(0.0, 0.0),
            },
            // Top (+Y)
            Vertex {
                position: Vec3::new(-0.25, 0.25, 0.25),
                color: Vec3::new(0.05, 0.05, 0.25),
                uv: Vec2::new(0.0, 1.0),
            },
            Vertex {
                position: Vec3::new(0.25, 0.25, 0.25),
                color: Vec3::new(0.05, 0.05, 0.25),
                uv: Vec2::new(1.0, 1.0),
            },
            Vertex {
                position: Vec3::new(0.25, 0.25, -0.25),
                color: Vec3::new(0.05, 0.05, 0.25),
                uv: Vec2::new(1.0, 0.0),
            },
            Vertex {
                position: Vec3::new(-0.25, 0.25, -0.25),
                color: Vec3::new(0.05, 0.05, 0.25),
                uv: Vec2::new(0.0, 0.0),
            },
            // Bottom (-Y)
            Vertex {
                position: Vec3::new(-0.25, -0.25, -0.25),
                color: Vec3::new(0.25, 0.25, 0.05),
                uv: Vec2::new(0.0, 1.0),
            },
            Vertex {
                position: Vec3::new(0.25, -0.25, -0.25),
                color: Vec3::new(0.25, 0.25, 0.05),
                uv: Vec2::new(1.0, 1.0),
            },
            Vertex {
                position: Vec3::new(0.25, -0.25, 0.25),
                color: Vec3::new(0.25, 0.25, 0.05),
                uv: Vec2::new(1.0, 0.0),
            },
            Vertex {
                position: Vec3::new(-0.25, -0.25, 0.25),
                color: Vec3::new(0.25, 0.25, 0.05),
                uv: Vec2::new(0.0, 0.0),
            },
        ];

        let indices: &[u32] = &[
            0, 1, 2, 2, 3, 0, // Front
            4, 5, 6, 6, 7, 4, // Back
            8, 9, 10, 10, 11, 8, // Right
            12, 13, 14, 14, 15, 12, // Left
            16, 17, 18, 18, 19, 16, // Top
            20, 21, 22, 22, 23, 20, // Bottom
        ];

        let mesh = Mesh::new(renderer.device(), vertices, indices);
        let mesh_id = renderer.register_mesh(mesh);

        for entity in entities {
            let mut mesh = ecs.get_component_mut::<MeshComponent>(*entity);
            let mut transform = ecs.get_component_mut::<TransformComponent>(*entity);

            mesh.mesh_id = Some(mesh_id);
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
                let mesh_id = ecs.get_component::<MeshComponent>(*id).mesh_id.unwrap_or(0);
                let shader_id = ecs.get_component::<ShaderComponent>(*id).shader_id;

                renderer.draw_items.push(DrawItem {
                    shader: shader_id,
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
