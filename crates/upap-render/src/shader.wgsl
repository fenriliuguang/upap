struct Uniforms {
    view_proj: mat4x4<f32>,
    light_dir: vec4<f32>,
    camera_pos: vec4<f32>,
};

@group(0) @binding(0) var<uniform> uniforms: Uniforms;
@group(0) @binding(1) var albedo_tex: texture_2d<f32>;
@group(0) @binding(2) var albedo_samp: sampler;
@group(0) @binding(3) var shade_tex: texture_2d<f32>;
@group(0) @binding(4) var rim_tex: texture_2d<f32>;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) color: vec4<f32>,
    @location(4) emission: vec3<f32>,
    @location(5) shade: vec3<f32>,
    @location(6) rim: vec3<f32>,
    @location(7) matcap: vec3<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) emission: vec3<f32>,
    @location(4) shade: vec3<f32>,
    @location(5) rim: vec3<f32>,
    @location(6) world_pos: vec3<f32>,
    @location(7) matcap: vec3<f32>,
};

@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    var output: VertexOutput;
    output.clip_position = uniforms.view_proj * vec4<f32>(input.position, 1.0);
    output.normal = input.normal;
    output.uv = input.uv;
    output.color = input.color;
    output.emission = input.emission;
    output.shade = input.shade;
    output.rim = input.rim;
    output.matcap = input.matcap;
    output.world_pos = input.position;
    return output;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    let normal = normalize(input.normal);
    let light = normalize(uniforms.light_dir.xyz);
    let lambert = max(dot(normal, light), 0.18);
    let shadow = clamp(1.0 - lambert, 0.0, 1.0);
    let shade_mul = textureSample(shade_tex, albedo_samp, input.uv).rgb;
    let tint = mix(vec3<f32>(1.0), input.shade * shade_mul, shadow);
    let albedo = textureSample(albedo_tex, albedo_samp, input.uv) * input.color;
    let view = normalize(uniforms.camera_pos.xyz - input.world_pos);
    let rim_factor = pow(clamp(1.0 - max(dot(normal, view), 0.0), 0.0, 1.0), 2.0);
    let rim_mul = textureSample(rim_tex, albedo_samp, input.uv).rgb;
    let matcap_factor = sphere_matcap(normal);
    return vec4<f32>(
        albedo.rgb * lambert * tint + input.emission + input.rim * rim_mul * rim_factor + input.matcap * matcap_factor,
        albedo.a,
    );
}

fn sphere_matcap(normal: vec3<f32>) -> f32 {
    let eye = uniforms.camera_pos.xyz;
    let forward = normalize(vec3<f32>(0.0, 0.0, 0.0) - eye);
    let right = normalize(cross(forward, vec3<f32>(0.0, 1.0, 0.0)));
    let up = cross(right, forward);
    let view_n = vec3<f32>(dot(normal, right), dot(normal, up), dot(normal, -forward));
    return clamp(1.0 - length(view_n.xy), 0.0, 1.0);
}

@vertex
fn vs_outline(input: VertexInput) -> VertexOutput {
    var output: VertexOutput;
    output.clip_position = uniforms.view_proj * vec4<f32>(input.position, 1.0);
    output.normal = input.normal;
    output.uv = input.uv;
    output.color = input.color;
    output.emission = input.emission;
    output.shade = input.shade;
    output.rim = input.rim;
    output.matcap = input.matcap;
    output.world_pos = input.position;
    return output;
}

@fragment
fn fs_outline(input: VertexOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(input.color.rgb, 1.0);
}
