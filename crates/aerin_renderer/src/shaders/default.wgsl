struct CameraUniform {
    view_proj: mat4x4<f32>,
};

struct TimeUniform {
    elapsed: f32,
    delta: f32,
    _pad: vec2<f32>,
};

struct MaterialUniform {
		base_color: vec4<f32>,
		rougness: f32,
		_pad0: f32,
    _pad1: f32,
    _pad2: f32,
}

@group(0) @binding(0)
var<uniform> camera: CameraUniform;

@group(0) @binding(1)
var<uniform> time: TimeUniform;

@group(1) @binding(0)
var<uniform> material: MaterialUniform;

@group(2) @binding(0)
var<storage, read> models: array<mat4x4<f32>>;


struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) color: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec3<f32>,
    @location(1) uv: vec2<f32>,
};

@vertex
fn vs_main(in: VertexInput, @builtin(instance_index) instance_idx: u32) -> VertexOutput {
    let model = models[instance_idx];

    var out: VertexOutput;
    out.clip_position = camera.view_proj * model * vec4<f32>(in.position, 1.0);
    out.color = in.color;
    out.uv = in.uv;
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    return material.base_color;
}
