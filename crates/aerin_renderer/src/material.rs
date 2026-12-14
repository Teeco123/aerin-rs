pub struct Material {
    pub shader: u32,
    pub bind_group: wgpu::BindGroup,
    pub uniform_buffer: Option<wgpu::Buffer>,
}

impl Material {
    pub fn write_uniform<T: bytemuck::Pod>(&self, queue: &wgpu::Queue, data: &T) {
        if let Some(buffer) = &self.uniform_buffer {
            queue.write_buffer(buffer, 0, bytemuck::bytes_of(data));
        }
    }
}
