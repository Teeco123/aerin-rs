use aerin_math::{Mat4, Vec2, Vec3};
use aerin_window::Window;
use std::{collections::HashMap, sync::Arc};

use crate::{
    BindGroupBuilder, Mesh, Shader, StorageBuffer, Uniform, Vertex, material::Material,
    models::CUBE_BINARY, shaders::DEFAULT_SHADER_SOURCE,
};

pub struct DrawItem {
    pub material: u32,
    pub mesh: u32,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct TimeUniform {
    pub elapsed: f32,
    pub delta: f32,
    pub _pad: [f32; 2],
}

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct StandardUniforms {
    pub base_color: [f32; 4],
    pub roughness: f32,
    pub _pad: [f32; 3],
}

pub struct RenderPass<'a> {
    pub renderer: &'a Renderer,
    pub encoder: &'a mut wgpu::CommandEncoder,
    pub view: &'a wgpu::TextureView,
}

impl<'a> RenderPass<'a> {
    pub fn begin_pass(&mut self, target_view: &wgpu::TextureView) -> wgpu::RenderPass<'_> {
        self.encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Aerin Render Pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        })
    }
}

pub struct Renderer {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,

    pub meshes: HashMap<u32, Mesh>,
    pub next_mesh_id: u32,

    pub shaders: HashMap<u32, Shader>,
    pub next_shader_id: u32,

    pub materials: HashMap<u32, Material>,
    pub next_material_id: u32,

    // Group 0
    pub global_bind_group: wgpu::BindGroup,
    pub global_bind_group_layout: wgpu::BindGroupLayout,
    pub camera_buffer: Uniform<[f32; 16]>,
    pub time_buffer: Uniform<TimeUniform>,

    //Group 2
    pub entity_bind_group: wgpu::BindGroup,
    pub entity_bind_group_layout: wgpu::BindGroupLayout,
    pub entity_buffer: StorageBuffer<[f32; 16]>,
    pub entities_count: u64,
    pub draw_items: Vec<DrawItem>,
}

impl Renderer {
    pub async fn new(window: &Window) -> Self {
        let (width, height) = window.inner_size();

        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            flags: Default::default(),
            memory_budget_thresholds: Default::default(),
            backend_options: Default::default(),
            display: None,
        });

        let surface = instance
            .create_surface(Arc::new(window.clone()))
            .expect("Failed to create surface");

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::default(),
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
                apply_limit_buckets: true,
            })
            .await
            .expect("Failed to create an adapter");

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: None,
                required_features: wgpu::Features::empty(),
                experimental_features: wgpu::ExperimentalFeatures::disabled(),
                required_limits: wgpu::Limits::default(),
                memory_hints: Default::default(),
                trace: wgpu::Trace::Off,
            })
            .await
            .expect("Failed to create device & queue");

        let surface_caps = surface.get_capabilities(&adapter);

        let surface_format = surface_caps
            .formats
            .iter()
            .find(|f| f.is_srgb())
            .copied()
            .unwrap_or(surface_caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width,
            height,
            present_mode: surface_caps.present_modes[0],
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Auto,
        };

        // Bind groups and layouts
        let camera_buffer = Uniform::new(&device, Mat4::IDENTITY.to_array());
        let time_buffer = Uniform::new(
            &device,
            TimeUniform {
                elapsed: 0.0,
                delta: 0.0,
                _pad: [0.0; 2],
            },
        );
        let (global_layout, global_bind_group) = BindGroupBuilder::new()
            .add_uniform(&camera_buffer, wgpu::ShaderStages::VERTEX)
            .add_uniform(&time_buffer, wgpu::ShaderStages::VERTEX)
            .build(&device);

        const MAX_ENTITIES: usize = 1024;
        let initial_data = vec![Mat4::IDENTITY.to_array(); MAX_ENTITIES];
        let entity_buffer = StorageBuffer::new(&device, &initial_data, true);
        let (entity_layout, entity_bind_group) = BindGroupBuilder::new()
            .add_storage_buffer(&entity_buffer, wgpu::ShaderStages::VERTEX)
            .build(&device);

        let mut renderer = Renderer {
            surface,
            device,
            queue,
            config,
            meshes: HashMap::new(),
            next_mesh_id: 0,
            shaders: HashMap::new(),
            next_shader_id: 0,
            materials: HashMap::new(),
            next_material_id: 0,
            global_bind_group,
            global_bind_group_layout: global_layout,
            camera_buffer,
            time_buffer,
            entity_bind_group,
            entity_bind_group_layout: entity_layout,
            entity_buffer,
            entities_count: 0,
            draw_items: Vec::new(),
        };

        renderer.load_mesh(CUBE_BINARY);

        let material_uniform = Uniform::new(
            renderer.device(),
            StandardUniforms {
                base_color: [1.0; 4],
                roughness: 1.0,
                _pad: [0.0; 3],
            },
        );

        let (material_layout, material_bind_group) = BindGroupBuilder::new()
            .add_uniform(&material_uniform, wgpu::ShaderStages::VERTEX_FRAGMENT)
            .build(renderer.device());

        let shader = renderer.load_shader(DEFAULT_SHADER_SOURCE, Some(&material_layout));
        let material = Material {
            shader,
            bind_group: material_bind_group,
            uniform_buffer: Some(material_uniform.buffer),
        };
        renderer.register_material(material);

        renderer
    }
}

impl Renderer {
    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }

    pub fn format(&self) -> wgpu::TextureFormat {
        self.config.format
    }

    pub fn register_material(&mut self, material: Material) -> u32 {
        let id = self.next_material_id;
        self.materials.insert(id, material);
        self.next_material_id += 1;
        id
    }

    pub fn register_mesh(&mut self, mesh: Mesh) -> u32 {
        let id = self.next_mesh_id;
        self.meshes.insert(id, mesh);
        self.next_mesh_id += 1;
        id
    }

    pub fn load_mesh(&mut self, bytes: &[u8]) -> u32 {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        let (document, buffers, _) = gltf::import_slice(bytes).unwrap();

        for mesh in document.meshes() {
            for primitive in mesh.primitives() {
                let reader = primitive.reader(|buffer| Some(&buffers[buffer.index()]));

                let Some(positions) = reader.read_positions() else {
                    continue;
                };

                let base_vertex = vertices.len() as u32;

                let mut colors = reader.read_colors(0).map(|uv| uv.into_rgb_f32());
                let mut uvs = reader.read_tex_coords(0).map(|uv| uv.into_f32());
                for pos in positions {
                    let color = colors
                        .as_mut()
                        .and_then(|iter| iter.next())
                        .unwrap_or([1.0, 0.7, 0.8]);
                    let uv = uvs
                        .as_mut()
                        .and_then(|iter| iter.next())
                        .unwrap_or([0.0, 0.0]);

                    vertices.push(Vertex {
                        position: Vec3::new(pos[0], pos[1], pos[2]),
                        color: Vec3::new(color[0], color[1], color[2]),
                        uv: Vec2::new(uv[0], uv[1]),
                    });
                }

                let added_vertices = vertices.len() as u32 - base_vertex;

                if let Some(read_indices) = reader.read_indices() {
                    indices.extend(read_indices.into_u32().map(|i| base_vertex + i));
                } else {
                    indices.extend(base_vertex..(base_vertex + added_vertices));
                }
            }
        }

        let mesh = Mesh::new(self.device(), &vertices, &indices);
        self.register_mesh(mesh)
    }

    pub fn load_shader(&mut self, source: &str, layout: Option<&wgpu::BindGroupLayout>) -> u32 {
        let shader = Shader::new(
            self.device(),
            source,
            self.format(),
            &[
                Some(&self.global_bind_group_layout),
                layout,
                Some(&self.entity_bind_group_layout),
            ],
        );
        self.register_shader(shader)
    }

    pub fn register_shader(&mut self, shader: Shader) -> u32 {
        let id = self.next_mesh_id;
        self.shaders.insert(id, shader);
        self.next_shader_id += 1;
        id
    }
}

impl Renderer {
    pub fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(&self.device, &self.config);
        }
    }

    pub fn render(&mut self) {
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.device, &self.config);
                return;
            }
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                return;
            }
            _ => return,
        };

        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });

        {
            let mut ctx = RenderPass {
                renderer: self,
                encoder: &mut encoder,
                view: &view,
            };

            let mut render_pass = ctx.begin_pass(&view);
            render_pass.set_bind_group(0, &self.global_bind_group, &[]);
            render_pass.set_bind_group(2, &self.entity_bind_group, &[]);

            let mut current_material: Option<u32> = None;
            let mut current_pipeline: Option<u32> = None;

            for (i, item) in self.draw_items.iter().enumerate() {
                if let (Some(material), Some(mesh)) = (
                    self.materials.get(&item.material),
                    self.meshes.get(&item.mesh),
                ) {
                    if current_pipeline != Some(material.shader) {
                        let shader = self.shaders.get(&material.shader).unwrap();
                        shader.bind(&mut render_pass);
                        current_pipeline = Some(material.shader);
                    }

                    if current_material != Some(item.material) {
                        render_pass.set_bind_group(1, &material.bind_group, &[]);
                        current_material = Some(item.material);
                    }

                    render_pass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
                    render_pass
                        .set_index_buffer(mesh.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                    let idx = i as u32;
                    render_pass.draw_indexed(0..mesh.index_count, 0, idx..(idx + 1));
                }
            }
        }

        self.queue.submit(Some(encoder.finish()));
        self.queue.present(frame);
    }
}
