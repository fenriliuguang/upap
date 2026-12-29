use crate::model::{
    blend_is_transparent, light_view_proj, ordered_pass_meshes, outline_meshes, view_proj_matrix,
    CullMode, DrawMesh, MaterialTextureTransform, TextureFilter, TextureImage, TextureSampler,
    TextureWrap, ViewCamera, SHADOW_MAP_SIZE,
};
use crate::raster::Frame;
use bytemuck::{Pod, Zeroable};
use std::sync::{Mutex, MutexGuard, OnceLock};
use wgpu::util::DeviceExt;

const COLOR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct GpuVertex {
    position: [f32; 3],
    normal: [f32; 3],
    uv: [f32; 2],
    color: [f32; 4],
    emission: [f32; 3],
    shade: [f32; 3],
    rim: [f32; 3],
    matcap: [f32; 3],
    matcap_textured: f32,
    uv_scroll: [f32; 2],
    uv_rotation: f32,
    uv_mask_blue: f32,
    uv_scroll_first: f32,
    shading_shift: f32,
    shading_toony: f32,
    shading_enabled: f32,
    tangent: [f32; 4],
    uv1: [f32; 2],
    uv2: [f32; 2],
    uv3: [f32; 2],
    uv4: [f32; 2],
    uv5: [f32; 2],
    uv6: [f32; 2],
    uv7: [f32; 2],
    uv8: [f32; 2],
    uv9: [f32; 2],
    uv10: [f32; 2],
    uv11: [f32; 2],
    uv12: [f32; 2],
    uv13: [f32; 2],
    uv14: [f32; 2],
    uv15: [f32; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    view_proj: [[f32; 4]; 4],
    light_dir: [f32; 4],
    camera_pos: [f32; 4],
    time: [f32; 4],
    light_view_proj: [[f32; 4]; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct MeshUniforms {
    shading_shift_scale: f32,
    shading_grade_rate: f32,
    shading_vrm0: f32,
    rim_fresnel: f32,
    rim_lift: f32,
    rim_shape_enabled: f32,
    rim_lighting_mix: f32,
    rim_lighting_mix_enabled: f32,
    rim_vrm1: f32,
    outline_lighting_mix: f32,
    outline_lighting_mix_enabled: f32,
    outline_vrm1: f32,
    outline_color: [f32; 3],
    _outline_color_pad: f32,
    gi_equalization: f32,
    gi_enabled: f32,
    normal_scale: f32,
    normal_enabled: f32,
    receive_shadow_rate: f32,
    receive_shadow_enabled: f32,
    receive_shadow_vrm1: f32,
    light_color_attenuation: f32,
    light_color_attenuation_enabled: f32,
    cull_mode: f32,
    cull_enabled: f32,
    outline_cull_mode: f32,
    outline_cull_enabled: f32,
    cutoff: f32,
    cutoff_enabled: f32,
    blend_enabled: f32,
    blend_zwrite: f32,
    unlit_enabled: f32,
    occlusion_strength: f32,
    occlusion_enabled: f32,
    metallic_factor: f32,
    roughness_factor: f32,
    metallic_roughness_enabled: f32,
    _pad9: f32,
    albedo_xform: GpuTextureXform,
    shade_xform: GpuTextureXform,
    rim_xform: GpuTextureXform,
    matcap_xform: GpuTextureXform,
    emission_xform: GpuTextureXform,
    uv_mask_xform: GpuTextureXform,
    shading_xform: GpuTextureXform,
    normal_xform: GpuTextureXform,
    receive_shadow_xform: GpuTextureXform,
    occlusion_xform: GpuTextureXform,
    metallic_roughness_xform: GpuTextureXform,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct GpuTextureXform {
    offset: [f32; 2],
    scale: [f32; 2],
    rotation: f32,
    enabled: f32,
    tex_coord: f32,
    _pad: f32,
}

fn gpu_texture_xform(transform: MaterialTextureTransform) -> GpuTextureXform {
    GpuTextureXform {
        offset: transform.offset,
        scale: transform.scale,
        rotation: transform.rotation,
        enabled: if transform.enabled { 1.0 } else { 0.0 },
        tex_coord: f32::from(transform.tex_coord),
        _pad: 0.0,
    }
}

fn mesh_texture_xforms(mesh: &DrawMesh) -> [GpuTextureXform; 11] {
    let xforms = mesh.texture_transforms;
    [
        gpu_texture_xform(xforms.albedo),
        gpu_texture_xform(xforms.shade),
        gpu_texture_xform(xforms.rim),
        gpu_texture_xform(xforms.matcap),
        gpu_texture_xform(xforms.emission),
        gpu_texture_xform(xforms.uv_mask),
        gpu_texture_xform(xforms.shading),
        gpu_texture_xform(xforms.normal),
        gpu_texture_xform(xforms.receive_shadow),
        gpu_texture_xform(xforms.occlusion),
        gpu_texture_xform(xforms.metallic_roughness),
    ]
}

pub struct WgpuRenderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    outline_pipeline: wgpu::RenderPipeline,
    transparent_pipeline: wgpu::RenderPipeline,
    transparent_outline_pipeline: wgpu::RenderPipeline,
    zwrite_pipeline: wgpu::RenderPipeline,
    zwrite_outline_pipeline: wgpu::RenderPipeline,
    shadow_pipeline: wgpu::RenderPipeline,
    bind_layout: wgpu::BindGroupLayout,
    shadow_bind_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    shadow_sampler: wgpu::Sampler,
    uniform_buffer: wgpu::Buffer,
    textures: Vec<GpuTexture>,
    linear_textures: Vec<GpuTexture>,
    samplers: Vec<wgpu::Sampler>,
    white: GpuTexture,
    white_linear: GpuTexture,
    black_linear: GpuTexture,
    flat_normal: GpuTexture,
}

struct GpuTexture {
    view: wgpu::TextureView,
}

struct GpuShared {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    outline_pipeline: wgpu::RenderPipeline,
    transparent_pipeline: wgpu::RenderPipeline,
    transparent_outline_pipeline: wgpu::RenderPipeline,
    zwrite_pipeline: wgpu::RenderPipeline,
    zwrite_outline_pipeline: wgpu::RenderPipeline,
    shadow_pipeline: wgpu::RenderPipeline,
    bind_layout: wgpu::BindGroupLayout,
    shadow_bind_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    shadow_sampler: wgpu::Sampler,
}

fn gpu_lock() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(|poison| poison.into_inner())
}

fn shared_gpu() -> Result<&'static GpuShared, String> {
    static GPU: OnceLock<Result<GpuShared, String>> = OnceLock::new();
    match GPU.get_or_init(|| pollster::block_on(GpuShared::new_async())) {
        Ok(gpu) => Ok(gpu),
        Err(err) => Err(err.clone()),
    }
}

impl GpuShared {
    async fn new_async() -> Result<Self, String> {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::VULKAN | wgpu::Backends::GL,
            flags: wgpu::InstanceFlags::empty(),
            ..Default::default()
        });
        let adapter = request_adapter(&instance).await?;
        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    required_limits: adapter.limits(),
                    ..Default::default()
                },
                None,
            )
            .await
            .map_err(|err| err.to_string())?;
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("upap-textured"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });
        let bind_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("upap-textured-bind"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 5,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 6,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 7,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 8,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 9,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 10,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 11,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 12,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::NonFiltering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 13,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                sampler_layout_entry(14),
                sampler_layout_entry(15),
                sampler_layout_entry(16),
                sampler_layout_entry(17),
                sampler_layout_entry(18),
                sampler_layout_entry(19),
                sampler_layout_entry(20),
                sampler_layout_entry(21),
                wgpu::BindGroupLayoutEntry {
                    binding: 22,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                sampler_layout_entry(23),
                wgpu::BindGroupLayoutEntry {
                    binding: 24,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                sampler_layout_entry(25),
            ],
        });
        let shadow_bind_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("upap-shadow-bind"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 2,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 7,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 9,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                    sampler_layout_entry(18),
                ],
            });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("upap-textured-pipeline"),
            bind_group_layouts: &[&bind_layout],
            push_constant_ranges: &[],
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("upap-textured-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<GpuVertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![
                        0 => Float32x3,
                        1 => Float32x3,
                        2 => Float32x2,
                        3 => Float32x4,
                        4 => Float32x3,
                        5 => Float32x3,
                        6 => Float32x3,
                        7 => Float32x3,
                        8 => Float32,
                        9 => Float32x2,
                        10 => Float32,
                        11 => Float32,
                        12 => Float32,
                        13 => Float32,
                        14 => Float32,
                        15 => Float32,
                        16 => Float32x4,
                        17 => Float32x2,
                        18 => Float32x2,
                        19 => Float32x2,
                        20 => Float32x2,
                        21 => Float32x2,
                        22 => Float32x2,
                        23 => Float32x2,
                        24 => Float32x2,
                        25 => Float32x2,
                        26 => Float32x2,
                        27 => Float32x2,
                        28 => Float32x2,
                        29 => Float32x2,
                        30 => Float32x2,
                        31 => Float32x2
                    ],
                }],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: COLOR_FORMAT,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });
        let outline_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("upap-outline-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_outline"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<GpuVertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![
                        0 => Float32x3,
                        1 => Float32x3,
                        2 => Float32x2,
                        3 => Float32x4,
                        4 => Float32x3,
                        5 => Float32x3,
                        6 => Float32x3,
                        7 => Float32x3,
                        8 => Float32,
                        9 => Float32x2,
                        10 => Float32,
                        11 => Float32,
                        12 => Float32,
                        13 => Float32,
                        14 => Float32,
                        15 => Float32,
                        16 => Float32x4,
                        17 => Float32x2,
                        18 => Float32x2,
                        19 => Float32x2,
                        20 => Float32x2,
                        21 => Float32x2,
                        22 => Float32x2,
                        23 => Float32x2,
                        24 => Float32x2,
                        25 => Float32x2,
                        26 => Float32x2,
                        27 => Float32x2,
                        28 => Float32x2,
                        29 => Float32x2,
                        30 => Float32x2,
                        31 => Float32x2
                    ],
                }],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_outline"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: COLOR_FORMAT,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });
        let transparent_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("upap-transparent-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<GpuVertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![
                        0 => Float32x3,
                        1 => Float32x3,
                        2 => Float32x2,
                        3 => Float32x4,
                        4 => Float32x3,
                        5 => Float32x3,
                        6 => Float32x3,
                        7 => Float32x3,
                        8 => Float32,
                        9 => Float32x2,
                        10 => Float32,
                        11 => Float32,
                        12 => Float32,
                        13 => Float32,
                        14 => Float32,
                        15 => Float32,
                        16 => Float32x4,
                        17 => Float32x2,
                        18 => Float32x2,
                        19 => Float32x2,
                        20 => Float32x2,
                        21 => Float32x2,
                        22 => Float32x2,
                        23 => Float32x2,
                        24 => Float32x2,
                        25 => Float32x2,
                        26 => Float32x2,
                        27 => Float32x2,
                        28 => Float32x2,
                        29 => Float32x2,
                        30 => Float32x2,
                        31 => Float32x2
                    ],
                }],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: COLOR_FORMAT,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: false,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });
        let transparent_outline_pipeline =
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("upap-transparent-outline-pipeline"),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_outline"),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    buffers: &[wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<GpuVertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![
                            0 => Float32x3,
                            1 => Float32x3,
                            2 => Float32x2,
                            3 => Float32x4,
                            4 => Float32x3,
                            5 => Float32x3,
                            6 => Float32x3,
                            7 => Float32x3,
                            8 => Float32,
                            9 => Float32x2,
                            10 => Float32,
                            11 => Float32,
                            12 => Float32,
                            13 => Float32,
                            14 => Float32,
                            15 => Float32,
                            16 => Float32x4,
                        17 => Float32x2,
                        18 => Float32x2,
                        19 => Float32x2,
                        20 => Float32x2,
                        21 => Float32x2,
                        22 => Float32x2,
                        23 => Float32x2,
                        24 => Float32x2,
                        25 => Float32x2,
                        26 => Float32x2,
                        27 => Float32x2,
                        28 => Float32x2,
                        29 => Float32x2,
                        30 => Float32x2,
                        31 => Float32x2
                        ],
                    }],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_outline"),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: COLOR_FORMAT,
                        blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                primitive: wgpu::PrimitiveState {
                    cull_mode: None,
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: false,
                    depth_compare: wgpu::CompareFunction::Less,
                    stencil: wgpu::StencilState::default(),
                    bias: wgpu::DepthBiasState::default(),
                }),
                multisample: wgpu::MultisampleState::default(),
                multiview: None,
                cache: None,
            });
        let zwrite_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("upap-zwrite-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<GpuVertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![
                        0 => Float32x3,
                        1 => Float32x3,
                        2 => Float32x2,
                        3 => Float32x4,
                        4 => Float32x3,
                        5 => Float32x3,
                        6 => Float32x3,
                        7 => Float32x3,
                        8 => Float32,
                        9 => Float32x2,
                        10 => Float32,
                        11 => Float32,
                        12 => Float32,
                        13 => Float32,
                        14 => Float32,
                        15 => Float32,
                        16 => Float32x4,
                        17 => Float32x2,
                        18 => Float32x2,
                        19 => Float32x2,
                        20 => Float32x2,
                        21 => Float32x2,
                        22 => Float32x2,
                        23 => Float32x2,
                        24 => Float32x2,
                        25 => Float32x2,
                        26 => Float32x2,
                        27 => Float32x2,
                        28 => Float32x2,
                        29 => Float32x2,
                        30 => Float32x2,
                        31 => Float32x2
                    ],
                }],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: COLOR_FORMAT,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });
        let zwrite_outline_pipeline =
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("upap-zwrite-outline-pipeline"),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_outline"),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    buffers: &[wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<GpuVertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![
                            0 => Float32x3,
                            1 => Float32x3,
                            2 => Float32x2,
                            3 => Float32x4,
                            4 => Float32x3,
                            5 => Float32x3,
                            6 => Float32x3,
                            7 => Float32x3,
                            8 => Float32,
                            9 => Float32x2,
                            10 => Float32,
                            11 => Float32,
                            12 => Float32,
                            13 => Float32,
                            14 => Float32,
                            15 => Float32,
                            16 => Float32x4,
                        17 => Float32x2,
                        18 => Float32x2,
                        19 => Float32x2,
                        20 => Float32x2,
                        21 => Float32x2,
                        22 => Float32x2,
                        23 => Float32x2,
                        24 => Float32x2,
                        25 => Float32x2,
                        26 => Float32x2,
                        27 => Float32x2,
                        28 => Float32x2,
                        29 => Float32x2,
                        30 => Float32x2,
                        31 => Float32x2
                        ],
                    }],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_outline"),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: COLOR_FORMAT,
                        blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                primitive: wgpu::PrimitiveState {
                    cull_mode: None,
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: true,
                    depth_compare: wgpu::CompareFunction::Less,
                    stencil: wgpu::StencilState::default(),
                    bias: wgpu::DepthBiasState::default(),
                }),
                multisample: wgpu::MultisampleState::default(),
                multiview: None,
                cache: None,
            });
        let shadow_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("upap-shadow-pipeline"),
                bind_group_layouts: &[&shadow_bind_layout],
                push_constant_ranges: &[],
            });
        let shadow_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("upap-shadow-pipeline"),
            layout: Some(&shadow_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_shadow"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<GpuVertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![
                        0 => Float32x3,
                        1 => Float32x3,
                        2 => Float32x2,
                        3 => Float32x4,
                        4 => Float32x3,
                        5 => Float32x3,
                        6 => Float32x3,
                        7 => Float32x3,
                        8 => Float32,
                        9 => Float32x2,
                        10 => Float32,
                        11 => Float32,
                        12 => Float32,
                        13 => Float32,
                        14 => Float32,
                        15 => Float32,
                        16 => Float32x4,
                        17 => Float32x2,
                        18 => Float32x2,
                        19 => Float32x2,
                        20 => Float32x2,
                        21 => Float32x2,
                        22 => Float32x2,
                        23 => Float32x2,
                        24 => Float32x2,
                        25 => Float32x2,
                        26 => Float32x2,
                        27 => Float32x2,
                        28 => Float32x2,
                        29 => Float32x2,
                        30 => Float32x2,
                        31 => Float32x2
                    ],
                }],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_shadow"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: wgpu::TextureFormat::R32Float,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            ..Default::default()
        });
        let shadow_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });
        Ok(Self {
            device,
            queue,
            pipeline,
            outline_pipeline,
            transparent_pipeline,
            transparent_outline_pipeline,
            zwrite_pipeline,
            zwrite_outline_pipeline,
            shadow_pipeline,
            bind_layout,
            shadow_bind_layout,
            sampler,
            shadow_sampler,
        })
    }
}

impl WgpuRenderer {
    pub fn new(textures: &[TextureImage]) -> Result<Self, String> {
        let _guard = gpu_lock();
        let gpu = shared_gpu()?;
        let device = gpu.device.clone();
        let queue = gpu.queue.clone();
        let uniform_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("upap-uniforms"),
            size: std::mem::size_of::<Uniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let white_image = TextureImage {
            width: 1,
            height: 1,
            rgba: vec![255, 255, 255, 255],
            sampler: TextureSampler::default(),
        };
        let black_image = TextureImage {
            width: 1,
            height: 1,
            rgba: vec![0, 0, 0, 255],
            sampler: TextureSampler::default(),
        };
        let white = upload_texture(&device, &queue, &white_image, true);
        let white_linear = upload_texture(&device, &queue, &white_image, false);
        let black_linear = upload_texture(&device, &queue, &black_image, false);
        let flat_normal_image = TextureImage {
            width: 1,
            height: 1,
            rgba: vec![128, 128, 255, 255],
            sampler: TextureSampler::default(),
        };
        let flat_normal = upload_texture(&device, &queue, &flat_normal_image, false);
        let gpu_textures = textures
            .iter()
            .map(|texture| upload_texture(&device, &queue, texture, true))
            .collect();
        let linear_textures = textures
            .iter()
            .map(|texture| upload_texture(&device, &queue, texture, false))
            .collect();
        let samplers = textures
            .iter()
            .map(|texture| create_texture_sampler(&device, texture.sampler))
            .collect();
        Ok(Self {
            device,
            queue,
            pipeline: gpu.pipeline.clone(),
            outline_pipeline: gpu.outline_pipeline.clone(),
            transparent_pipeline: gpu.transparent_pipeline.clone(),
            transparent_outline_pipeline: gpu.transparent_outline_pipeline.clone(),
            zwrite_pipeline: gpu.zwrite_pipeline.clone(),
            zwrite_outline_pipeline: gpu.zwrite_outline_pipeline.clone(),
            shadow_pipeline: gpu.shadow_pipeline.clone(),
            bind_layout: gpu.bind_layout.clone(),
            shadow_bind_layout: gpu.shadow_bind_layout.clone(),
            sampler: gpu.sampler.clone(),
            shadow_sampler: gpu.shadow_sampler.clone(),
            uniform_buffer,
            textures: gpu_textures,
            linear_textures,
            samplers,
            white,
            white_linear,
            black_linear,
            flat_normal,
        })
    }

    pub fn render(
        &self,
        meshes: &[DrawMesh],
        width: u32,
        height: u32,
        time: f32,
        camera: ViewCamera,
    ) -> Result<Frame, String> {
        let _guard = gpu_lock();
        let width = width.max(1);
        let height = height.max(1);
        let uniforms = Uniforms {
            view_proj: view_proj_matrix(width, height, camera).to_cols_array_2d(),
            light_dir: [-0.35, 0.55, 0.75, 0.0],
            camera_pos: [camera.eye[0], camera.eye[1], camera.eye[2], 1.0],
            time: [time, 0.0, 0.0, 0.0],
            light_view_proj: light_view_proj(meshes).to_cols_array_2d(),
        };
        self.queue
            .write_buffer(&self.uniform_buffer, 0, bytemuck::bytes_of(&uniforms));

        let color = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("upap-color"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: COLOR_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let color_view = color.create_view(&wgpu::TextureViewDescriptor::default());
        let depth = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("upap-depth"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let depth_view = depth.create_view(&wgpu::TextureViewDescriptor::default());
        let shadow_color = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("upap-shadow-color"),
            size: wgpu::Extent3d {
                width: SHADOW_MAP_SIZE,
                height: SHADOW_MAP_SIZE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let shadow_color_view = shadow_color.create_view(&wgpu::TextureViewDescriptor::default());
        let shadow_depth = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("upap-shadow-depth"),
            size: wgpu::Extent3d {
                width: SHADOW_MAP_SIZE,
                height: SHADOW_MAP_SIZE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let shadow_depth_view = shadow_depth.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("upap-frame"),
            });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("upap-shadow-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &shadow_color_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 1.0,
                            g: 0.0,
                            b: 0.0,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &shadow_depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.shadow_pipeline);
            for mesh in meshes {
                if blend_is_transparent(mesh.blend) && !mesh.blend.zwrite {
                    continue;
                }
                self.draw_shadow_mesh(&mut pass, mesh);
            }
        }
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("upap-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &color_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 16.0 / 255.0,
                            g: 16.0 / 255.0,
                            b: 24.0 / 255.0,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            let outlines = outline_meshes(meshes);
            pass.set_pipeline(&self.outline_pipeline);
            for mesh in ordered_pass_meshes(&outlines, 0) {
                self.draw_mesh(&mut pass, mesh, &shadow_color_view);
            }
            pass.set_pipeline(&self.pipeline);
            for mesh in ordered_pass_meshes(meshes, 0) {
                self.draw_mesh(&mut pass, mesh, &shadow_color_view);
            }
            pass.set_pipeline(&self.zwrite_outline_pipeline);
            for mesh in ordered_pass_meshes(&outlines, 1) {
                self.draw_mesh(&mut pass, mesh, &shadow_color_view);
            }
            pass.set_pipeline(&self.zwrite_pipeline);
            for mesh in ordered_pass_meshes(meshes, 1) {
                self.draw_mesh(&mut pass, mesh, &shadow_color_view);
            }
            pass.set_pipeline(&self.transparent_outline_pipeline);
            for mesh in ordered_pass_meshes(&outlines, 2) {
                self.draw_mesh(&mut pass, mesh, &shadow_color_view);
            }
            pass.set_pipeline(&self.transparent_pipeline);
            for mesh in ordered_pass_meshes(meshes, 2) {
                self.draw_mesh(&mut pass, mesh, &shadow_color_view);
            }
        }

        let padded_row = padded_bytes_per_row(width);
        let readback = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("upap-readback"),
            size: u64::from(padded_row * height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &color,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_row),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit(Some(encoder.finish()));

        let slice = readback.slice(..);
        let (sender, receiver) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |result| {
            let _ = sender.send(result);
        });
        self.device.poll(wgpu::Maintain::Wait);
        receiver
            .recv()
            .map_err(|err| err.to_string())?
            .map_err(|err| err.to_string())?;
        let mapped = slice.get_mapped_range();
        let mut frame = Frame::new(width, height, 0);
        let row_stride = (width * 4) as usize;
        for y in 0..height as usize {
            let start = y * padded_row as usize;
            for x in 0..width as usize {
                let index = start + x * 4;
                let pixel = [
                    mapped[index],
                    mapped[index + 1],
                    mapped[index + 2],
                    mapped[index + 3],
                ];
                frame.pixels[y * width as usize + x] =
                    (u32::from(pixel[0]) << 16) | (u32::from(pixel[1]) << 8) | u32::from(pixel[2]);
            }
            let _ = row_stride;
        }
        drop(mapped);
        readback.unmap();
        Ok(frame)
    }

    fn draw_shadow_mesh(&self, pass: &mut wgpu::RenderPass<'_>, mesh: &DrawMesh) {
        if mesh.vertices.is_empty() || mesh.indices.is_empty() {
            return;
        }
        let vertices = mesh
            .vertices
            .iter()
            .map(|vertex| GpuVertex {
                position: vertex.position,
                normal: vertex.normal,
                uv: vertex.uv,
                color: vertex.color,
                emission: vertex.emission,
                shade: vertex.shade,
                rim: vertex.rim,
                matcap: vertex.matcap,
                matcap_textured: 0.0,
                uv_scroll: mesh.uv_animation.scroll,
                uv_rotation: mesh.uv_animation.rotation,
                uv_mask_blue: if mesh.uv_animation.mask_blue {
                    1.0
                } else {
                    0.0
                },
                uv_scroll_first: if mesh.uv_animation.scroll_first {
                    1.0
                } else {
                    0.0
                },
                shading_shift: 0.0,
                shading_toony: 0.0,
                shading_enabled: 0.0,
                tangent: vertex.tangent,
                uv1: vertex.uv1,
                uv2: vertex.uv2,
                uv3: vertex.uv3,
                uv4: vertex.uv4,
                uv5: vertex.uv5,
                uv6: vertex.uv6,
                uv7: vertex.uv7,
                uv8: vertex.uv8,
                uv9: vertex.uv9,
                uv10: vertex.uv10,
                uv11: vertex.uv11,
                uv12: vertex.uv12,
                uv13: vertex.uv13,
                uv14: vertex.uv14,
                uv15: vertex.uv15,
            })
            .collect::<Vec<_>>();
        let vertex_buffer = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("upap-shadow-vertices"),
                contents: bytemuck::cast_slice(&vertices),
                usage: wgpu::BufferUsages::VERTEX,
            });
        let index_buffer = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("upap-shadow-indices"),
                contents: bytemuck::cast_slice(&mesh.indices),
                usage: wgpu::BufferUsages::INDEX,
            });
        let texture = mesh
            .texture
            .and_then(|index| self.textures.get(index))
            .unwrap_or(&self.white);
        let uv_mask_texture = mesh
            .uv_animation
            .mask_texture
            .and_then(|index| self.textures.get(index))
            .unwrap_or(&self.white);
        let albedo_sampler = self.sampler_for(mesh.texture);
        let uv_mask_sampler = self.sampler_for(mesh.uv_animation.mask_texture);
        let mesh_uniform_buffer =
            self.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("upap-shadow-mesh-uniforms"),
                    contents: bytemuck::bytes_of(&MeshUniforms {
                        shading_shift_scale: 0.0,
                        shading_grade_rate: 0.0,
                        shading_vrm0: 0.0,
                        rim_fresnel: 0.0,
                        rim_lift: 0.0,
                        rim_shape_enabled: 0.0,
                        rim_lighting_mix: 0.0,
                        rim_lighting_mix_enabled: 0.0,
                        rim_vrm1: 0.0,
                        outline_lighting_mix: 0.0,
                        outline_lighting_mix_enabled: 0.0,
                        outline_vrm1: 0.0,
                        outline_color: [0.0, 0.0, 0.0],
                        _outline_color_pad: 0.0,
                        gi_equalization: 0.0,
                        gi_enabled: 0.0,
                        normal_scale: 1.0,
                        normal_enabled: 0.0,
                        receive_shadow_rate: 0.0,
                        receive_shadow_enabled: 0.0,
                        receive_shadow_vrm1: 0.0,
                        light_color_attenuation: 0.0,
                        light_color_attenuation_enabled: 0.0,
                        cull_mode: 0.0,
                        cull_enabled: 0.0,
                        outline_cull_mode: 0.0,
                        outline_cull_enabled: 0.0,
                        cutoff: mesh.cutoff.cutoff,
                        cutoff_enabled: if mesh.cutoff.enabled { 1.0 } else { 0.0 },
                        blend_enabled: if blend_is_transparent(mesh.blend) {
                            1.0
                        } else {
                            0.0
                        },
                        blend_zwrite: if mesh.blend.zwrite { 1.0 } else { 0.0 },
                        unlit_enabled: if mesh.unlit.enabled { 1.0 } else { 0.0 },
                        occlusion_strength: 1.0,
                        occlusion_enabled: 0.0,
                        metallic_factor: 1.0,
                        roughness_factor: 1.0,
                        metallic_roughness_enabled: 0.0,
                        _pad9: 0.0,
                        albedo_xform: mesh_texture_xforms(mesh)[0],
                        shade_xform: mesh_texture_xforms(mesh)[1],
                        rim_xform: mesh_texture_xforms(mesh)[2],
                        matcap_xform: mesh_texture_xforms(mesh)[3],
                        emission_xform: mesh_texture_xforms(mesh)[4],
                        uv_mask_xform: mesh_texture_xforms(mesh)[5],
                        shading_xform: mesh_texture_xforms(mesh)[6],
                        normal_xform: mesh_texture_xforms(mesh)[7],
                        receive_shadow_xform: mesh_texture_xforms(mesh)[8],
                        occlusion_xform: mesh_texture_xforms(mesh)[9],
                        metallic_roughness_xform: mesh_texture_xforms(mesh)[10],
                    }),
                    usage: wgpu::BufferUsages::UNIFORM,
                });
        let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("upap-shadow-bind"),
            layout: &self.shadow_bind_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.uniform_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(albedo_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 7,
                    resource: wgpu::BindingResource::TextureView(&uv_mask_texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: 9,
                    resource: mesh_uniform_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 18,
                    resource: wgpu::BindingResource::Sampler(uv_mask_sampler),
                },
            ],
        });
        pass.set_bind_group(0, &bind_group, &[]);
        pass.set_vertex_buffer(0, vertex_buffer.slice(..));
        pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..mesh.indices.len() as u32, 0, 0..1);
    }

    fn draw_mesh(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        mesh: &DrawMesh,
        shadow_view: &wgpu::TextureView,
    ) {
        if mesh.vertices.is_empty() || mesh.indices.is_empty() {
            return;
        }
        let matcap_textured = if mesh.matcap_texture.is_some() {
            1.0
        } else {
            0.0
        };
        let (shading_shift, shading_toony) = if mesh.shading.vrm0 {
            (mesh.shading.shift, mesh.shading.toony)
        } else {
            mesh.shading.factors()
        };
        let shading_enabled = if mesh.shading.enabled { 1.0 } else { 0.0 };
        let (rim_fresnel, rim_lift) = mesh.rim_shape.factors();
        let rim_shape_enabled = if mesh.rim_shape.enabled { 1.0 } else { 0.0 };
        let rim_lighting_mix = mesh.rim_shape.lighting_mix_factor();
        let rim_lighting_mix_enabled = if mesh.rim_shape.lighting_mix_enabled {
            1.0
        } else {
            0.0
        };
        let outline_lighting_mix = mesh.outline_lighting_mix.factor();
        let outline_lighting_mix_enabled = if mesh.outline_lighting_mix.enabled {
            1.0
        } else {
            0.0
        };
        let gi_equalization = mesh.gi.factor();
        let gi_enabled = if mesh.gi.enabled { 1.0 } else { 0.0 };
        let normal_enabled = if mesh.normal_texture.is_some() {
            1.0
        } else {
            0.0
        };
        let receive_shadow_rate = mesh.receive_shadow.factor();
        let receive_shadow_enabled = if mesh.receive_shadow.enabled {
            1.0
        } else {
            0.0
        };
        let light_color_attenuation = mesh.light_color_attenuation.factor();
        let light_color_attenuation_enabled = if mesh.light_color_attenuation.enabled {
            1.0
        } else {
            0.0
        };
        let vertices = mesh
            .vertices
            .iter()
            .map(|vertex| GpuVertex {
                position: vertex.position,
                normal: vertex.normal,
                uv: vertex.uv,
                color: vertex.color,
                emission: vertex.emission,
                shade: vertex.shade,
                rim: vertex.rim,
                matcap: vertex.matcap,
                matcap_textured,
                uv_scroll: mesh.uv_animation.scroll,
                uv_rotation: mesh.uv_animation.rotation,
                uv_mask_blue: if mesh.uv_animation.mask_blue {
                    1.0
                } else {
                    0.0
                },
                uv_scroll_first: if mesh.uv_animation.scroll_first {
                    1.0
                } else {
                    0.0
                },
                shading_shift,
                shading_toony,
                shading_enabled,
                tangent: vertex.tangent,
                uv1: vertex.uv1,
                uv2: vertex.uv2,
                uv3: vertex.uv3,
                uv4: vertex.uv4,
                uv5: vertex.uv5,
                uv6: vertex.uv6,
                uv7: vertex.uv7,
                uv8: vertex.uv8,
                uv9: vertex.uv9,
                uv10: vertex.uv10,
                uv11: vertex.uv11,
                uv12: vertex.uv12,
                uv13: vertex.uv13,
                uv14: vertex.uv14,
                uv15: vertex.uv15,
            })
            .collect::<Vec<_>>();
        let vertex_buffer = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("upap-vertices"),
                contents: bytemuck::cast_slice(&vertices),
                usage: wgpu::BufferUsages::VERTEX,
            });
        let index_buffer = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("upap-indices"),
                contents: bytemuck::cast_slice(&mesh.indices),
                usage: wgpu::BufferUsages::INDEX,
            });
        let texture = mesh
            .texture
            .and_then(|index| self.textures.get(index))
            .unwrap_or(&self.white);
        let shade_texture = mesh
            .shade_texture
            .and_then(|index| self.textures.get(index))
            .unwrap_or(&self.white);
        let rim_texture = mesh
            .rim_texture
            .and_then(|index| self.textures.get(index))
            .unwrap_or(&self.white);
        let matcap_texture = mesh
            .matcap_texture
            .and_then(|index| self.textures.get(index))
            .unwrap_or(&self.white);
        let emission_texture = mesh
            .emission_texture
            .and_then(|index| self.textures.get(index))
            .unwrap_or(&self.white);
        let uv_mask_texture = mesh
            .uv_animation
            .mask_texture
            .and_then(|index| self.textures.get(index))
            .unwrap_or(&self.white);
        let normal_texture = mesh
            .normal_texture
            .and_then(|index| self.linear_textures.get(index))
            .unwrap_or(&self.flat_normal);
        let shading_shift_texture = if mesh.shading.vrm0 {
            mesh.shading
                .grade_texture
                .and_then(|index| self.linear_textures.get(index))
                .unwrap_or(&self.white_linear)
        } else {
            mesh.shading
                .shift_texture
                .and_then(|index| self.linear_textures.get(index))
                .unwrap_or(&self.black_linear)
        };
        let receive_shadow_texture = mesh
            .receive_shadow
            .texture
            .and_then(|index| self.linear_textures.get(index))
            .unwrap_or(&self.white_linear);
        let occlusion_texture = mesh
            .occlusion
            .texture
            .and_then(|index| self.linear_textures.get(index))
            .unwrap_or(&self.white_linear);
        let metallic_roughness_texture = mesh
            .metallic_roughness
            .texture
            .and_then(|index| self.linear_textures.get(index))
            .unwrap_or(&self.white_linear);
        let albedo_sampler = self.sampler_for(mesh.texture);
        let shade_sampler = self.sampler_for(mesh.shade_texture);
        let rim_sampler = self.sampler_for(mesh.rim_texture);
        let matcap_sampler = self.sampler_for(mesh.matcap_texture);
        let emission_sampler = self.sampler_for(mesh.emission_texture);
        let uv_mask_sampler = self.sampler_for(mesh.uv_animation.mask_texture);
        let shading_shift_sampler = if mesh.shading.vrm0 {
            self.sampler_for(mesh.shading.grade_texture)
        } else {
            self.sampler_for(mesh.shading.shift_texture)
        };
        let normal_sampler = self.sampler_for(mesh.normal_texture);
        let receive_shadow_sampler = self.sampler_for(mesh.receive_shadow.texture);
        let occlusion_sampler = self.sampler_for(mesh.occlusion.texture);
        let metallic_roughness_sampler = self.sampler_for(mesh.metallic_roughness.texture);
        let mesh_uniform_buffer =
            self.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("upap-mesh-uniforms"),
                    contents: bytemuck::bytes_of(&MeshUniforms {
                        shading_shift_scale: mesh.shading.shift_scale,
                        shading_grade_rate: mesh.shading.grade_rate,
                        shading_vrm0: if mesh.shading.vrm0 { 1.0 } else { 0.0 },
                        rim_fresnel,
                        rim_lift,
                        rim_shape_enabled,
                        rim_lighting_mix,
                        rim_lighting_mix_enabled,
                        rim_vrm1: if mesh.rim_shape.vrm1 { 1.0 } else { 0.0 },
                        outline_lighting_mix,
                        outline_lighting_mix_enabled,
                        outline_vrm1: if mesh.outline_lighting_mix.vrm1 {
                            1.0
                        } else {
                            0.0
                        },
                        outline_color: mesh
                            .vertices
                            .first()
                            .map(|vertex| vertex.outline)
                            .unwrap_or([0.0, 0.0, 0.0]),
                        _outline_color_pad: 0.0,
                        gi_equalization,
                        gi_enabled,
                        normal_scale: mesh.normal_scale,
                        normal_enabled,
                        receive_shadow_rate,
                        receive_shadow_enabled,
                        receive_shadow_vrm1: if mesh.receive_shadow.vrm1 { 1.0 } else { 0.0 },
                        light_color_attenuation,
                        light_color_attenuation_enabled,
                        cull_mode: cull_mode_code(mesh.cull.mode),
                        cull_enabled: if mesh.cull.enabled { 1.0 } else { 0.0 },
                        outline_cull_mode: cull_mode_code(mesh.cull.outline_mode),
                        outline_cull_enabled: if mesh.cull.enabled { 1.0 } else { 0.0 },
                        cutoff: mesh.cutoff.cutoff,
                        cutoff_enabled: if mesh.cutoff.enabled { 1.0 } else { 0.0 },
                        blend_enabled: if blend_is_transparent(mesh.blend) {
                            1.0
                        } else {
                            0.0
                        },
                        blend_zwrite: if mesh.blend.zwrite { 1.0 } else { 0.0 },
                        unlit_enabled: if mesh.unlit.enabled { 1.0 } else { 0.0 },
                        occlusion_strength: mesh.occlusion.strength,
                        occlusion_enabled: if mesh.occlusion.enabled() { 1.0 } else { 0.0 },
                        metallic_factor: mesh.metallic_roughness.metallic_factor,
                        roughness_factor: mesh.metallic_roughness.roughness_factor,
                        metallic_roughness_enabled: if mesh.metallic_roughness.enabled() {
                            1.0
                        } else {
                            0.0
                        },
                        _pad9: 0.0,
                        albedo_xform: mesh_texture_xforms(mesh)[0],
                        shade_xform: mesh_texture_xforms(mesh)[1],
                        rim_xform: mesh_texture_xforms(mesh)[2],
                        matcap_xform: mesh_texture_xforms(mesh)[3],
                        emission_xform: mesh_texture_xforms(mesh)[4],
                        uv_mask_xform: mesh_texture_xforms(mesh)[5],
                        shading_xform: mesh_texture_xforms(mesh)[6],
                        normal_xform: mesh_texture_xforms(mesh)[7],
                        receive_shadow_xform: mesh_texture_xforms(mesh)[8],
                        occlusion_xform: mesh_texture_xforms(mesh)[9],
                        metallic_roughness_xform: mesh_texture_xforms(mesh)[10],
                    }),
                    usage: wgpu::BufferUsages::UNIFORM,
                });
        let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("upap-bind"),
            layout: &self.bind_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.uniform_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(albedo_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(&shade_texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(&rim_texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::TextureView(&matcap_texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: 6,
                    resource: wgpu::BindingResource::TextureView(&emission_texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: 7,
                    resource: wgpu::BindingResource::TextureView(&uv_mask_texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: 8,
                    resource: wgpu::BindingResource::TextureView(&shading_shift_texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: 9,
                    resource: mesh_uniform_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 10,
                    resource: wgpu::BindingResource::TextureView(&normal_texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: 11,
                    resource: wgpu::BindingResource::TextureView(shadow_view),
                },
                wgpu::BindGroupEntry {
                    binding: 12,
                    resource: wgpu::BindingResource::Sampler(&self.shadow_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 13,
                    resource: wgpu::BindingResource::TextureView(&receive_shadow_texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: 14,
                    resource: wgpu::BindingResource::Sampler(shade_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 15,
                    resource: wgpu::BindingResource::Sampler(rim_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 16,
                    resource: wgpu::BindingResource::Sampler(matcap_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 17,
                    resource: wgpu::BindingResource::Sampler(emission_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 18,
                    resource: wgpu::BindingResource::Sampler(uv_mask_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 19,
                    resource: wgpu::BindingResource::Sampler(shading_shift_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 20,
                    resource: wgpu::BindingResource::Sampler(normal_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 21,
                    resource: wgpu::BindingResource::Sampler(receive_shadow_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 22,
                    resource: wgpu::BindingResource::TextureView(&occlusion_texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: 23,
                    resource: wgpu::BindingResource::Sampler(occlusion_sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 24,
                    resource: wgpu::BindingResource::TextureView(&metallic_roughness_texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: 25,
                    resource: wgpu::BindingResource::Sampler(metallic_roughness_sampler),
                },
            ],
        });
        pass.set_bind_group(0, &bind_group, &[]);
        pass.set_vertex_buffer(0, vertex_buffer.slice(..));
        pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..mesh.indices.len() as u32, 0, 0..1);
    }

    fn sampler_for(&self, index: Option<usize>) -> &wgpu::Sampler {
        index
            .and_then(|index| self.samplers.get(index))
            .unwrap_or(&self.sampler)
    }
}

async fn request_adapter(instance: &wgpu::Instance) -> Result<wgpu::Adapter, String> {
    if let Some(adapter) = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: None,
            force_fallback_adapter: false,
        })
        .await
    {
        return Ok(adapter);
    }
    instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: None,
            force_fallback_adapter: true,
        })
        .await
        .ok_or_else(|| "no wgpu adapter available".to_string())
}

fn upload_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    image: &TextureImage,
    srgb: bool,
) -> GpuTexture {
    let width = image.width.max(1);
    let height = image.height.max(1);
    let mut rgba = image.rgba.clone();
    let expected = (width * height * 4) as usize;
    rgba.resize(expected, 255);
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("upap-albedo"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: if srgb {
            wgpu::TextureFormat::Rgba8UnormSrgb
        } else {
            wgpu::TextureFormat::Rgba8Unorm
        },
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &rgba,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(width * 4),
            rows_per_image: Some(height),
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    GpuTexture {
        view: texture.create_view(&wgpu::TextureViewDescriptor::default()),
    }
}

fn sampler_layout_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
        count: None,
    }
}

fn create_texture_sampler(device: &wgpu::Device, sampler: TextureSampler) -> wgpu::Sampler {
    let mag_filter = match sampler.wgpu_filter() {
        TextureFilter::Nearest => wgpu::FilterMode::Nearest,
        TextureFilter::Linear => wgpu::FilterMode::Linear,
    };
    let min_filter = match if sampler.declared {
        sampler.min_filter
    } else {
        TextureFilter::Linear
    } {
        TextureFilter::Nearest => wgpu::FilterMode::Nearest,
        TextureFilter::Linear => wgpu::FilterMode::Linear,
    };
    let wrap_s = wgpu_wrap(if sampler.declared {
        sampler.wrap_s
    } else {
        TextureWrap::Repeat
    });
    let wrap_t = wgpu_wrap(if sampler.declared {
        sampler.wrap_t
    } else {
        TextureWrap::Repeat
    });
    device.create_sampler(&wgpu::SamplerDescriptor {
        mag_filter,
        min_filter,
        address_mode_u: wrap_s,
        address_mode_v: wrap_t,
        ..Default::default()
    })
}

fn wgpu_wrap(wrap: TextureWrap) -> wgpu::AddressMode {
    match wrap {
        TextureWrap::Repeat => wgpu::AddressMode::Repeat,
        TextureWrap::ClampToEdge => wgpu::AddressMode::ClampToEdge,
        TextureWrap::MirroredRepeat => wgpu::AddressMode::MirrorRepeat,
    }
}

fn cull_mode_code(mode: CullMode) -> f32 {
    match mode {
        CullMode::Off => 0.0,
        CullMode::Front => 1.0,
        CullMode::Back => 2.0,
        CullMode::Unspecified => 0.0,
    }
}

fn padded_bytes_per_row(width: u32) -> u32 {
    let unpadded = width * 4;
    let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    unpadded.div_ceil(align) * align
}
