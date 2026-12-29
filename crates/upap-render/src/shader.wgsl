struct Uniforms {
    view_proj: mat4x4<f32>,
    light_dir: vec4<f32>,
    camera_pos: vec4<f32>,
    time: vec4<f32>,
    light_view_proj: mat4x4<f32>,
};

@group(0) @binding(0) var<uniform> uniforms: Uniforms;
@group(0) @binding(1) var albedo_tex: texture_2d<f32>;
@group(0) @binding(2) var albedo_samp: sampler;
@group(0) @binding(3) var shade_tex: texture_2d<f32>;
@group(0) @binding(4) var rim_tex: texture_2d<f32>;
@group(0) @binding(5) var matcap_tex: texture_2d<f32>;
@group(0) @binding(6) var emission_tex: texture_2d<f32>;
@group(0) @binding(7) var uv_mask_tex: texture_2d<f32>;
@group(0) @binding(8) var shading_shift_tex: texture_2d<f32>;
@group(0) @binding(10) var normal_tex: texture_2d<f32>;
@group(0) @binding(11) var shadow_tex: texture_2d<f32>;
@group(0) @binding(12) var shadow_samp: sampler;
@group(0) @binding(13) var receive_shadow_tex: texture_2d<f32>;
@group(0) @binding(14) var shade_samp: sampler;
@group(0) @binding(15) var rim_samp: sampler;
@group(0) @binding(16) var matcap_samp: sampler;
@group(0) @binding(17) var emission_samp: sampler;
@group(0) @binding(18) var uv_mask_samp: sampler;
@group(0) @binding(19) var shading_shift_samp: sampler;
@group(0) @binding(20) var normal_samp: sampler;
@group(0) @binding(21) var receive_shadow_samp: sampler;
@group(0) @binding(22) var occlusion_tex: texture_2d<f32>;
@group(0) @binding(23) var occlusion_samp: sampler;
@group(0) @binding(24) var metallic_roughness_tex: texture_2d<f32>;
@group(0) @binding(25) var metallic_roughness_samp: sampler;

struct TextureXform {
    offset: vec2<f32>,
    scale: vec2<f32>,
    rotation: f32,
    enabled: f32,
    tex_coord: f32,
    _pad: f32,
};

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
    outline_color: vec3<f32>,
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
    albedo_xform: TextureXform,
    shade_xform: TextureXform,
    rim_xform: TextureXform,
    matcap_xform: TextureXform,
    emission_xform: TextureXform,
    uv_mask_xform: TextureXform,
    shading_xform: TextureXform,
    normal_xform: TextureXform,
    receive_shadow_xform: TextureXform,
    occlusion_xform: TextureXform,
    metallic_roughness_xform: TextureXform,
};

@group(0) @binding(9) var<uniform> mesh_uniforms: MeshUniforms;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) color: vec4<f32>,
    @location(4) emission: vec3<f32>,
    @location(5) shade: vec3<f32>,
    @location(6) rim: vec3<f32>,
    @location(7) matcap: vec3<f32>,
    @location(8) matcap_textured: f32,
    @location(9) uv_scroll: vec2<f32>,
    @location(10) uv_rotation: f32,
    @location(11) uv_mask_blue: f32,
    @location(12) uv_scroll_first: f32,
    @location(13) shading_shift: f32,
    @location(14) shading_toony: f32,
    @location(15) shading_enabled: f32,
    @location(16) tangent: vec4<f32>,
    @location(17) uv1: vec2<f32>,
    @location(18) uv2: vec2<f32>,
    @location(19) uv3: vec2<f32>,
    @location(20) uv4: vec2<f32>,
    @location(21) uv5: vec2<f32>,
    @location(22) uv6: vec2<f32>,
    @location(23) uv7: vec2<f32>,
    @location(24) uv8: vec2<f32>,
    @location(25) uv9: vec2<f32>,
    @location(26) uv10: vec2<f32>,
    @location(27) uv11: vec2<f32>,
    @location(28) uv12: vec2<f32>,
    @location(29) uv13: vec2<f32>,
    @location(30) uv14: vec2<f32>,
    @location(31) uv15: vec2<f32>,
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
    @location(8) matcap_textured: f32,
    @location(9) uv_scroll: vec2<f32>,
    @location(10) uv_rotation: f32,
    @location(11) uv_mask_blue: f32,
    @location(12) uv_scroll_first: f32,
    @location(13) shading_shift: f32,
    @location(14) shading_toony: f32,
    @location(15) shading_enabled: f32,
    @location(16) tangent: vec4<f32>,
    @location(17) uv1: vec2<f32>,
    @location(18) uv2: vec2<f32>,
    @location(19) uv3: vec2<f32>,
    @location(20) uv4: vec2<f32>,
    @location(21) uv5: vec2<f32>,
    @location(22) uv6: vec2<f32>,
    @location(23) uv7: vec2<f32>,
    @location(24) uv8: vec2<f32>,
    @location(25) uv9: vec2<f32>,
    @location(26) uv10: vec2<f32>,
    @location(27) uv11: vec2<f32>,
    @location(28) uv12: vec2<f32>,
    @location(29) uv13: vec2<f32>,
    @location(30) uv14: vec2<f32>,
    @location(31) uv15: vec2<f32>,
};

@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    var output: VertexOutput;
    output.clip_position = uniforms.view_proj * vec4<f32>(input.position, 1.0);
    output.normal = input.normal;
    output.tangent = input.tangent;
    output.uv = input.uv;
    output.uv1 = input.uv1;
    output.uv2 = input.uv2;
    output.uv3 = input.uv3;
    output.uv4 = input.uv4;
    output.uv5 = input.uv5;
    output.uv6 = input.uv6;
    output.uv7 = input.uv7;
    output.uv8 = input.uv8;
    output.uv9 = input.uv9;
    output.uv10 = input.uv10;
    output.uv11 = input.uv11;
    output.uv12 = input.uv12;
    output.uv13 = input.uv13;
    output.uv14 = input.uv14;
    output.uv15 = input.uv15;
    output.color = input.color;
    output.emission = input.emission;
    output.shade = input.shade;
    output.rim = input.rim;
    output.matcap = input.matcap;
    output.matcap_textured = input.matcap_textured;
    output.uv_scroll = input.uv_scroll;
    output.uv_rotation = input.uv_rotation;
    output.uv_mask_blue = input.uv_mask_blue;
    output.uv_scroll_first = input.uv_scroll_first;
    output.shading_shift = input.shading_shift;
    output.shading_toony = input.shading_toony;
    output.shading_enabled = input.shading_enabled;
    output.tangent = input.tangent;
    output.world_pos = input.position;
    return output;
}

fn cull_discards(front_facing: bool, mode: f32, enabled: f32) -> bool {
    if enabled < 0.5 {
        return false;
    }
    if mode < 0.5 {
        return false;
    }
    if mode < 1.5 {
        return front_facing;
    }
    return !front_facing;
}

@fragment
fn fs_main(input: VertexOutput, @builtin(front_facing) front_facing: bool) -> @location(0) vec4<f32> {
    if cull_discards(front_facing, mesh_uniforms.cull_mode, mesh_uniforms.cull_enabled) {
        discard;
    }
    let uv = animated_uv(input);
    let uv1 = animated_uv1(input);
    let uv2 = animated_uv2(input);
    let uv3 = animated_uv3(input);
    let uv4 = animated_uv4(input);
    let uv5 = animated_uv5(input);
    let uv6 = animated_uv6(input);
    let uv7 = animated_uv7(input);
    let uv8 = animated_uv8(input);
    let uv9 = animated_uv9(input);
    let uv10 = animated_uv10(input);
    let uv11 = animated_uv11(input);
    let uv12 = animated_uv12(input);
    let uv13 = animated_uv13(input);
    let uv14 = animated_uv14(input);
    let uv15 = animated_uv15(input);
    let normal = shading_normal(input, uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13, uv14, uv15);
    let light = normalize(uniforms.light_dir.xyz);
    let shade_mul = textureSample(
        shade_tex,
        shade_samp,
        map_sample_uv(uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13, uv14, uv15, mesh_uniforms.shade_xform),
    ).rgb;
    let shade = input.shade * shade_mul;
    let albedo = textureSample(
        albedo_tex,
        albedo_samp,
        map_sample_uv(uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13, uv14, uv15, mesh_uniforms.albedo_xform),
    ) * input.color;
    if cutoff_discards(albedo.a) {
        discard;
    }
    if mesh_uniforms.unlit_enabled > 0.5 {
        let alpha = select(1.0, albedo.a, mesh_uniforms.blend_enabled > 0.5);
        return vec4<f32>(albedo.rgb, alpha);
    }
    var lit = albedo.rgb;
    var lighting = vec3<f32>(1.0);
    let received = receive_shadow_factor(input.world_pos, uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13, uv14, uv15);
    if input.shading_enabled > 0.5 {
        var shading = 0.0;
        if mesh_uniforms.shading_vrm0 > 0.5 {
            let grade = 1.0 - mesh_uniforms.shading_grade_rate
                * (1.0 - textureSample(shading_shift_tex, shading_shift_samp, map_sample_uv(uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13, uv14, uv15, mesh_uniforms.shading_xform)).r);
            shading = vrm0_mtoon_shading(dot(normal, light), input.shading_shift, input.shading_toony, grade, received);
        } else {
            let shift = input.shading_shift
                + textureSample(shading_shift_tex, shading_shift_samp, map_sample_uv(uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13, uv14, uv15, mesh_uniforms.shading_xform)).r * mesh_uniforms.shading_shift_scale;
            shading = mtoon_shading(dot(normal, light), shift, input.shading_toony) * received;
        }
        lighting = vec3<f32>(shading);
        lit = mix(albedo.rgb * shade, albedo.rgb, shading);
    } else {
        let lambert = max(dot(normal, light), 0.18) * received;
        let shadow = clamp(1.0 - lambert, 0.0, 1.0);
        let tint = mix(vec3<f32>(1.0), shade, shadow);
        lighting = vec3<f32>(lambert);
        lit = albedo.rgb * vec3<f32>(lambert) * tint;
    }
    if mesh_uniforms.light_color_attenuation_enabled > 0.5 {
        lit = lit * light_color_attenuation(vec3<f32>(1.0), mesh_uniforms.light_color_attenuation);
    }
    if mesh_uniforms.gi_enabled > 0.5 {
        var gi = gi_lighting(normal, mesh_uniforms.gi_equalization);
        if mesh_uniforms.light_color_attenuation_enabled > 0.5 {
            gi = light_color_attenuation(gi, mesh_uniforms.light_color_attenuation);
        }
        lit = lit + gi * albedo.rgb * occlusion_factor(uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13, uv14, uv15);
    }
    let view = normalize(uniforms.camera_pos.xyz - input.world_pos);
    lit = lit + metallic_roughness_highlight(albedo.rgb, normal, light, view, received, uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13, uv14, uv15);
    let emission_mul = textureSample(
        emission_tex,
        emission_samp,
        map_sample_uv(uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13, uv14, uv15, mesh_uniforms.emission_xform),
    ).rgb;
    let rim_fresnel = select(2.0, max(mesh_uniforms.rim_fresnel, 0.00001), mesh_uniforms.rim_shape_enabled > 0.5);
    let rim_lift = select(0.0, mesh_uniforms.rim_lift, mesh_uniforms.rim_shape_enabled > 0.5);
    let rim_factor = pow(clamp(1.0 - max(dot(normal, view), 0.0) + rim_lift, 0.0, 1.0), rim_fresnel);
    let rim_mul = textureSample(
        rim_tex,
        rim_samp,
        map_sample_uv(uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13, uv14, uv15, mesh_uniforms.rim_xform),
    ).rgb;
    let mix_factor = select(0.0, clamp(mesh_uniforms.rim_lighting_mix, 0.0, 1.0), mesh_uniforms.rim_lighting_mix_enabled > 0.5);
    let rim_lighting = mix(vec3<f32>(1.0), lighting, mix_factor);
    var matcap_sample = vec3<f32>(sphere_matcap(normal));
    if input.matcap_textured > 0.5 {
        matcap_sample = textureSample(
            matcap_tex,
            matcap_samp,
            apply_texture_xform(sphere_matcap_uv(normal), mesh_uniforms.matcap_xform),
        ).rgb;
    }
    let parametric_rim = input.rim * rim_factor;
    let matcap_term = input.matcap * matcap_sample;
    let rim_term = select(
        parametric_rim * rim_mul * rim_lighting + matcap_term,
        (parametric_rim + matcap_term) * rim_mul * rim_lighting,
        mesh_uniforms.rim_vrm1 > 0.5,
    );
    let alpha = select(1.0, albedo.a, mesh_uniforms.blend_enabled > 0.5);
    return vec4<f32>(
        lit + input.emission * emission_mul + rim_term,
        alpha,
    );
}

fn cutoff_discards(alpha: f32) -> bool {
    return mesh_uniforms.cutoff_enabled > 0.5 && alpha < clamp(mesh_uniforms.cutoff, 0.0, 1.0);
}

fn vrm0_mtoon_shading(dot_nl: f32, shift: f32, toony: f32, grade: f32, light_attenuation: f32) -> f32 {
    var light = dot_nl * 0.5 + 0.5;
    light = light * clamp(light_attenuation, 0.0, 1.0);
    light = light * grade;
    light = light * 2.0 - 1.0;
    let min_threshold = shift;
    let max_threshold = (1.0 - toony) + toony * shift;
    let width = max_threshold - min_threshold;
    if abs(width) < 0.00001 {
        return select(0.0, 1.0, light >= min_threshold);
    }
    return clamp((light - min_threshold) / width, 0.0, 1.0);
}

fn mtoon_shading(dot_nl: f32, shift: f32, toony: f32) -> f32 {
    let clamped_toony = clamp(toony, 0.0, 1.0);
    let shading = dot_nl + shift;
    let low = -1.0 + clamped_toony;
    let high = 1.0 - clamped_toony;
    let width = high - low;
    if abs(width) < 0.00001 {
        return select(0.0, 1.0, shading >= 0.0);
    }
    return clamp((shading - low) / width, 0.0, 1.0);
}

fn rotate_uv(uv: vec2<f32>, angle: f32) -> vec2<f32> {
    let c = cos(angle);
    let s = sin(angle);
    let centered = uv - vec2<f32>(0.5, 0.5);
    return vec2<f32>(c * centered.x + s * centered.y, -s * centered.x + c * centered.y)
        + vec2<f32>(0.5, 0.5);
}

fn apply_texture_xform(uv: vec2<f32>, xform: TextureXform) -> vec2<f32> {
    if xform.enabled < 0.5 {
        return uv;
    }
    let scaled = uv * xform.scale;
    let c = cos(xform.rotation);
    let s = sin(xform.rotation);
    return vec2<f32>(c * scaled.x - s * scaled.y, s * scaled.x + c * scaled.y) + xform.offset;
}

fn select_tex_coord(uv0: vec2<f32>, uv1: vec2<f32>, uv2: vec2<f32>, uv3: vec2<f32>, uv4: vec2<f32>, uv5: vec2<f32>, uv6: vec2<f32>, uv7: vec2<f32>, uv8: vec2<f32>, uv9: vec2<f32>, uv10: vec2<f32>, uv11: vec2<f32>, uv12: vec2<f32>, uv13: vec2<f32>, uv14: vec2<f32>, uv15: vec2<f32>, tex_coord: f32) -> vec2<f32> {
    if tex_coord > 14.5 {
        return uv15;
    }
    if tex_coord > 13.5 {
        return uv14;
    }
    if tex_coord > 12.5 {
        return uv13;
    }
    if tex_coord > 11.5 {
        return uv12;
    }
    if tex_coord > 10.5 {
        return uv11;
    }
    if tex_coord > 9.5 {
        return uv10;
    }
    if tex_coord > 8.5 {
        return uv9;
    }
    if tex_coord > 7.5 {
        return uv8;
    }
    if tex_coord > 6.5 {
        return uv7;
    }
    if tex_coord > 5.5 {
        return uv6;
    }
    if tex_coord > 4.5 {
        return uv5;
    }
    if tex_coord > 3.5 {
        return uv4;
    }
    if tex_coord > 2.5 {
        return uv3;
    }
    if tex_coord > 1.5 {
        return uv2;
    }
    return select(uv0, uv1, tex_coord > 0.5);
}

fn map_sample_uv(uv0: vec2<f32>, uv1: vec2<f32>, uv2: vec2<f32>, uv3: vec2<f32>, uv4: vec2<f32>, uv5: vec2<f32>, uv6: vec2<f32>, uv7: vec2<f32>, uv8: vec2<f32>, uv9: vec2<f32>, uv10: vec2<f32>, uv11: vec2<f32>, uv12: vec2<f32>, uv13: vec2<f32>, uv14: vec2<f32>, uv15: vec2<f32>, xform: TextureXform) -> vec2<f32> {
    return apply_texture_xform(select_tex_coord(uv0, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13, uv14, uv15, xform.tex_coord), xform);
}

fn animate_uv_set(input: VertexOutput, uv: vec2<f32>, mask: f32) -> vec2<f32> {
    let phase = uniforms.time.x * mask;
    let angle = input.uv_rotation * phase;
    let scroll = input.uv_scroll * phase;
    if input.uv_scroll_first > 0.5 {
        return rotate_uv(uv + scroll, angle);
    }
    return rotate_uv(uv, angle) + scroll;
}

fn uv_animation_mask(input: VertexOutput) -> f32 {
    let mask_uv = select_tex_coord(input.uv, input.uv1, input.uv2, input.uv3, input.uv4, input.uv5, input.uv6, input.uv7, input.uv8, input.uv9, input.uv10, input.uv11, input.uv12, input.uv13, input.uv14, input.uv15, mesh_uniforms.uv_mask_xform.tex_coord);
    let mask_sample = textureSample(
        uv_mask_tex,
        uv_mask_samp,
        apply_texture_xform(mask_uv, mesh_uniforms.uv_mask_xform),
    );
    return select(mask_sample.r, mask_sample.b, input.uv_mask_blue > 0.5);
}

fn animated_uv(input: VertexOutput) -> vec2<f32> {
    return animate_uv_set(input, input.uv, uv_animation_mask(input));
}

fn animated_uv1(input: VertexOutput) -> vec2<f32> {
    return animate_uv_set(input, input.uv1, uv_animation_mask(input));
}

fn animated_uv2(input: VertexOutput) -> vec2<f32> {
    return animate_uv_set(input, input.uv2, uv_animation_mask(input));
}

fn animated_uv3(input: VertexOutput) -> vec2<f32> {
    return animate_uv_set(input, input.uv3, uv_animation_mask(input));
}

fn animated_uv4(input: VertexOutput) -> vec2<f32> {
    return animate_uv_set(input, input.uv4, uv_animation_mask(input));
}

fn animated_uv5(input: VertexOutput) -> vec2<f32> {
    return animate_uv_set(input, input.uv5, uv_animation_mask(input));
}

fn animated_uv6(input: VertexOutput) -> vec2<f32> {
    return animate_uv_set(input, input.uv6, uv_animation_mask(input));
}

fn animated_uv7(input: VertexOutput) -> vec2<f32> {
    return animate_uv_set(input, input.uv7, uv_animation_mask(input));
}

fn animated_uv8(input: VertexOutput) -> vec2<f32> {
    return animate_uv_set(input, input.uv8, uv_animation_mask(input));
}

fn animated_uv9(input: VertexOutput) -> vec2<f32> {
    return animate_uv_set(input, input.uv9, uv_animation_mask(input));
}

fn animated_uv10(input: VertexOutput) -> vec2<f32> {
    return animate_uv_set(input, input.uv10, uv_animation_mask(input));
}

fn animated_uv11(input: VertexOutput) -> vec2<f32> {
    return animate_uv_set(input, input.uv11, uv_animation_mask(input));
}

fn animated_uv12(input: VertexOutput) -> vec2<f32> {
    return animate_uv_set(input, input.uv12, uv_animation_mask(input));
}

fn animated_uv13(input: VertexOutput) -> vec2<f32> {
    return animate_uv_set(input, input.uv13, uv_animation_mask(input));
}

fn animated_uv14(input: VertexOutput) -> vec2<f32> {
    return animate_uv_set(input, input.uv14, uv_animation_mask(input));
}

fn animated_uv15(input: VertexOutput) -> vec2<f32> {
    return animate_uv_set(input, input.uv15, uv_animation_mask(input));
}

fn sphere_view_normal(normal: vec3<f32>) -> vec3<f32> {
    let eye = uniforms.camera_pos.xyz;
    let forward = normalize(vec3<f32>(0.0, 0.0, 0.0) - eye);
    let right = normalize(cross(forward, vec3<f32>(0.0, 1.0, 0.0)));
    let up = cross(right, forward);
    return vec3<f32>(dot(normal, right), dot(normal, up), dot(normal, -forward));
}

fn raw_gi(normal: vec3<f32>) -> vec3<f32> {
    let n = normalize(normal);
    let up = clamp(n.y * 0.5 + 0.5, 0.0, 1.0);
    let sky = vec3<f32>(0.42, 0.46, 0.52);
    let ground = vec3<f32>(0.10, 0.09, 0.08);
    return mix(ground, sky, up);
}

fn shading_normal(input: VertexOutput, uv: vec2<f32>, uv1: vec2<f32>, uv2: vec2<f32>, uv3: vec2<f32>, uv4: vec2<f32>, uv5: vec2<f32>, uv6: vec2<f32>, uv7: vec2<f32>, uv8: vec2<f32>, uv9: vec2<f32>, uv10: vec2<f32>, uv11: vec2<f32>, uv12: vec2<f32>, uv13: vec2<f32>, uv14: vec2<f32>, uv15: vec2<f32>) -> vec3<f32> {
    let geometric = normalize(input.normal);
    if mesh_uniforms.normal_enabled < 0.5 {
        return geometric;
    }
    var sampled = textureSample(
        normal_tex,
        normal_samp,
        map_sample_uv(uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13, uv14, uv15, mesh_uniforms.normal_xform),
    ).xyz * 2.0 - vec3<f32>(1.0);
    sampled = vec3<f32>(sampled.x * mesh_uniforms.normal_scale, sampled.y * mesh_uniforms.normal_scale, sampled.z);
    sampled = normalize(sampled);
    let n = geometric;
    var t = input.tangent.xyz;
    t = normalize(t - n * dot(n, t));
    let handedness = select(1.0, -1.0, input.tangent.w < 0.0);
    let b = cross(n, t) * handedness;
    return normalize(t * sampled.x + b * sampled.y + n * sampled.z);
}

fn shadow_sample(uv: vec2<f32>, current: f32) -> f32 {
    if uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0 {
        return 1.0;
    }
    let stored = textureSample(shadow_tex, shadow_samp, uv).r;
    return select(0.0, 1.0, current <= stored + 0.0025);
}

fn receive_shadow_factor(world_pos: vec3<f32>, uv: vec2<f32>, uv1: vec2<f32>, uv2: vec2<f32>, uv3: vec2<f32>, uv4: vec2<f32>, uv5: vec2<f32>, uv6: vec2<f32>, uv7: vec2<f32>, uv8: vec2<f32>, uv9: vec2<f32>, uv10: vec2<f32>, uv11: vec2<f32>, uv12: vec2<f32>, uv13: vec2<f32>, uv14: vec2<f32>, uv15: vec2<f32>) -> f32 {
    if mesh_uniforms.receive_shadow_enabled < 0.5 {
        return 1.0;
    }
    let clip = uniforms.light_view_proj * vec4<f32>(world_pos, 1.0);
    let ndc = clip.xyz / max(clip.w, 0.00001);
    let shadow_uv = vec2<f32>(ndc.x * 0.5 + 0.5, 1.0 - (ndc.y * 0.5 + 0.5));
    let texel = 1.0 / 512.0;
    var attenuation = 0.0;
    for (var y = -1; y <= 1; y = y + 1) {
        for (var x = -1; x <= 1; x = x + 1) {
            attenuation = attenuation + shadow_sample(shadow_uv + vec2<f32>(f32(x), f32(y)) * texel, ndc.z);
        }
    }
    attenuation = attenuation / 9.0;
    if mesh_uniforms.receive_shadow_vrm1 > 0.5 {
        return attenuation;
    }
    let texture_r = textureSample(
        receive_shadow_tex,
        receive_shadow_samp,
        map_sample_uv(uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13, uv14, uv15, mesh_uniforms.receive_shadow_xform),
    ).r;
    let rate = clamp(mesh_uniforms.receive_shadow_rate, 0.0, 1.0) * clamp(texture_r, 0.0, 1.0);
    let mixed = 1.0 - rate * (1.0 - attenuation);
    return attenuation * mixed;
}

fn light_color_attenuation(color: vec3<f32>, attenuation: f32) -> vec3<f32> {
    let max_channel = max(max(color.x, max(color.y, color.z)), 0.0009765625);
    return mix(color, vec3<f32>(max_channel), clamp(attenuation, 0.0, 1.0));
}

fn occlusion_factor(uv: vec2<f32>, uv1: vec2<f32>, uv2: vec2<f32>, uv3: vec2<f32>, uv4: vec2<f32>, uv5: vec2<f32>, uv6: vec2<f32>, uv7: vec2<f32>, uv8: vec2<f32>, uv9: vec2<f32>, uv10: vec2<f32>, uv11: vec2<f32>, uv12: vec2<f32>, uv13: vec2<f32>, uv14: vec2<f32>, uv15: vec2<f32>) -> f32 {
    if mesh_uniforms.occlusion_enabled < 0.5 {
        return 1.0;
    }
    let sampled = clamp(
        textureSample(
            occlusion_tex,
            occlusion_samp,
            map_sample_uv(uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13, uv14, uv15, mesh_uniforms.occlusion_xform),
        ).r,
        0.0,
        1.0,
    );
    let strength = clamp(mesh_uniforms.occlusion_strength, 0.0, 1.0);
    return 1.0 + strength * (sampled - 1.0);
}

fn metallic_roughness_highlight(
    albedo: vec3<f32>,
    normal: vec3<f32>,
    light: vec3<f32>,
    view: vec3<f32>,
    received: f32,
    uv: vec2<f32>,
    uv1: vec2<f32>,
    uv2: vec2<f32>,
    uv3: vec2<f32>,
    uv4: vec2<f32>,
    uv5: vec2<f32>,
    uv6: vec2<f32>,
    uv7: vec2<f32>,
    uv8: vec2<f32>,
    uv9: vec2<f32>,
    uv10: vec2<f32>,
    uv11: vec2<f32>,
    uv12: vec2<f32>,
    uv13: vec2<f32>,
    uv14: vec2<f32>,
    uv15: vec2<f32>,
) -> vec3<f32> {
    if mesh_uniforms.metallic_roughness_enabled < 0.5 {
        return vec3<f32>(0.0);
    }
    let sampled = textureSample(
        metallic_roughness_tex,
        metallic_roughness_samp,
        map_sample_uv(uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13, uv14, uv15, mesh_uniforms.metallic_roughness_xform),
    );
    let metallic = clamp(mesh_uniforms.metallic_factor * sampled.b, 0.0, 1.0);
    let roughness = clamp(mesh_uniforms.roughness_factor * sampled.g, 0.0, 1.0);
    let ndotl = max(dot(normal, light), 0.0);
    if ndotl <= 0.0 {
        return vec3<f32>(0.0);
    }
    let half_dir = normalize(light + view);
    let ndoth = max(dot(normal, half_dir), 0.0);
    let smoothness = 1.0 - roughness;
    if smoothness <= 0.0 {
        return vec3<f32>(0.0);
    }
    let shininess = 8.0 + smoothness * 24.0;
    let spec = pow(ndoth, shininess) * ndotl * clamp(received, 0.0, 1.0) * smoothness;
    let f0 = mix(vec3<f32>(0.04), albedo, metallic);
    return f0 * spec;
}

fn gi_lighting(normal: vec3<f32>, equalization: f32) -> vec3<f32> {
    let passthrough = raw_gi(normal);
    let uniformed = (raw_gi(vec3<f32>(0.0, 1.0, 0.0)) + raw_gi(vec3<f32>(0.0, -1.0, 0.0))) * 0.5;
    return mix(passthrough, uniformed, clamp(equalization, 0.0, 1.0));
}

fn sphere_matcap(normal: vec3<f32>) -> f32 {
    let view_n = sphere_view_normal(normal);
    return clamp(1.0 - length(view_n.xy), 0.0, 1.0);
}

fn sphere_matcap_uv(normal: vec3<f32>) -> vec2<f32> {
    let view_n = sphere_view_normal(normal);
    return view_n.xy * 0.5 + vec2<f32>(0.5, 0.5);
}

@vertex
fn vs_outline(input: VertexInput) -> VertexOutput {
    var output: VertexOutput;
    output.clip_position = uniforms.view_proj * vec4<f32>(input.position, 1.0);
    output.normal = input.normal;
    output.uv = input.uv;
    output.uv1 = input.uv1;
    output.uv2 = input.uv2;
    output.uv3 = input.uv3;
    output.uv4 = input.uv4;
    output.uv5 = input.uv5;
    output.uv6 = input.uv6;
    output.uv7 = input.uv7;
    output.uv8 = input.uv8;
    output.uv9 = input.uv9;
    output.uv10 = input.uv10;
    output.uv11 = input.uv11;
    output.uv12 = input.uv12;
    output.uv13 = input.uv13;
    output.uv14 = input.uv14;
    output.uv15 = input.uv15;
    output.color = input.color;
    output.emission = input.emission;
    output.shade = input.shade;
    output.rim = input.rim;
    output.matcap = input.matcap;
    output.matcap_textured = input.matcap_textured;
    output.uv_scroll = input.uv_scroll;
    output.uv_rotation = input.uv_rotation;
    output.uv_mask_blue = input.uv_mask_blue;
    output.uv_scroll_first = input.uv_scroll_first;
    output.shading_shift = input.shading_shift;
    output.shading_toony = input.shading_toony;
    output.shading_enabled = input.shading_enabled;
    output.tangent = input.tangent;
    output.world_pos = input.position;
    return output;
}

@fragment
fn fs_outline(input: VertexOutput, @builtin(front_facing) front_facing: bool) -> @location(0) vec4<f32> {
    if cull_discards(front_facing, mesh_uniforms.outline_cull_mode, mesh_uniforms.outline_cull_enabled) {
        discard;
    }
    let uv = animated_uv(input);
    let uv1 = animated_uv1(input);
    let uv2 = animated_uv2(input);
    let uv3 = animated_uv3(input);
    let uv4 = animated_uv4(input);
    let uv5 = animated_uv5(input);
    let uv6 = animated_uv6(input);
    let uv7 = animated_uv7(input);
    let uv8 = animated_uv8(input);
    let uv9 = animated_uv9(input);
    let uv10 = animated_uv10(input);
    let uv11 = animated_uv11(input);
    let uv12 = animated_uv12(input);
    let uv13 = animated_uv13(input);
    let uv14 = animated_uv14(input);
    let uv15 = animated_uv15(input);
    let normal = shading_normal(input, uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13, uv14, uv15);
    let light = normalize(uniforms.light_dir.xyz);
    let shade_mul = textureSample(
        shade_tex,
        shade_samp,
        map_sample_uv(uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13, uv14, uv15, mesh_uniforms.shade_xform),
    ).rgb;
    let shade = input.shade * shade_mul;
    let albedo = textureSample(
        albedo_tex,
        albedo_samp,
        map_sample_uv(uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13, uv14, uv15, mesh_uniforms.albedo_xform),
    ) * input.color;
    if cutoff_discards(albedo.a) {
        discard;
    }
    var lit = albedo.rgb;
    var lighting = vec3<f32>(1.0);
    let received = receive_shadow_factor(input.world_pos, uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13, uv14, uv15);
    if input.shading_enabled > 0.5 {
        var shading = 0.0;
        if mesh_uniforms.shading_vrm0 > 0.5 {
            let grade = 1.0 - mesh_uniforms.shading_grade_rate
                * (1.0 - textureSample(shading_shift_tex, shading_shift_samp, map_sample_uv(uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13, uv14, uv15, mesh_uniforms.shading_xform)).r);
            shading = vrm0_mtoon_shading(dot(normal, light), input.shading_shift, input.shading_toony, grade, received);
        } else {
            let shift = input.shading_shift
                + textureSample(shading_shift_tex, shading_shift_samp, map_sample_uv(uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13, uv14, uv15, mesh_uniforms.shading_xform)).r * mesh_uniforms.shading_shift_scale;
            shading = mtoon_shading(dot(normal, light), shift, input.shading_toony) * received;
        }
        lighting = vec3<f32>(shading);
        lit = mix(albedo.rgb * shade, albedo.rgb, shading);
    } else {
        let lambert = max(dot(normal, light), 0.18) * received;
        let shadow = clamp(1.0 - lambert, 0.0, 1.0);
        let tint = mix(vec3<f32>(1.0), shade, shadow);
        lighting = vec3<f32>(lambert);
        lit = albedo.rgb * vec3<f32>(lambert) * tint;
    }
    if mesh_uniforms.light_color_attenuation_enabled > 0.5 {
        lit = lit * light_color_attenuation(vec3<f32>(1.0), mesh_uniforms.light_color_attenuation);
    }
    if mesh_uniforms.gi_enabled > 0.5 {
        var gi = gi_lighting(normal, mesh_uniforms.gi_equalization);
        if mesh_uniforms.light_color_attenuation_enabled > 0.5 {
            gi = light_color_attenuation(gi, mesh_uniforms.light_color_attenuation);
        }
        lit = lit + gi * albedo.rgb * occlusion_factor(uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13, uv14, uv15);
    }
    var surface = lit;
    if mesh_uniforms.outline_vrm1 > 0.5 {
        let emission_mul = textureSample(
            emission_tex,
            emission_samp,
            map_sample_uv(uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13, uv14, uv15, mesh_uniforms.emission_xform),
        ).rgb;
        let view = normalize(uniforms.camera_pos.xyz - input.world_pos);
        let rim_fresnel = select(2.0, max(mesh_uniforms.rim_fresnel, 0.00001), mesh_uniforms.rim_shape_enabled > 0.5);
        let rim_lift = select(0.0, mesh_uniforms.rim_lift, mesh_uniforms.rim_shape_enabled > 0.5);
        let rim_factor = pow(clamp(1.0 - max(dot(normal, view), 0.0) + rim_lift, 0.0, 1.0), rim_fresnel);
        let rim_mul = textureSample(
            rim_tex,
            rim_samp,
            map_sample_uv(uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13, uv14, uv15, mesh_uniforms.rim_xform),
        ).rgb;
        let mix_factor = select(0.0, clamp(mesh_uniforms.rim_lighting_mix, 0.0, 1.0), mesh_uniforms.rim_lighting_mix_enabled > 0.5);
        let rim_lighting = mix(vec3<f32>(1.0), lighting, mix_factor);
        var matcap_sample = vec3<f32>(sphere_matcap(normal));
        if input.matcap_textured > 0.5 {
            matcap_sample = textureSample(
                matcap_tex,
                matcap_samp,
                apply_texture_xform(sphere_matcap_uv(normal), mesh_uniforms.matcap_xform),
            ).rgb;
        }
        let parametric_rim = input.rim * rim_factor;
        let matcap_term = input.matcap * matcap_sample;
        let rim_term = (parametric_rim + matcap_term) * rim_mul * rim_lighting;
        surface = lit + input.emission * emission_mul + rim_term;
    }
    let outline_mix = select(
        0.0,
        clamp(mesh_uniforms.outline_lighting_mix, 0.0, 1.0),
        mesh_uniforms.outline_lighting_mix_enabled > 0.5,
    );
    let outline_lighting = mix(vec3<f32>(1.0), surface, outline_mix);
    let alpha = select(1.0, albedo.a, mesh_uniforms.blend_enabled > 0.5);
    return vec4<f32>(mesh_uniforms.outline_color * outline_lighting, alpha);
}

@vertex
fn vs_shadow(input: VertexInput) -> VertexOutput {
    var output: VertexOutput;
    output.clip_position = uniforms.light_view_proj * vec4<f32>(input.position, 1.0);
    output.normal = input.normal;
    output.tangent = input.tangent;
    output.uv = input.uv;
    output.uv1 = input.uv1;
    output.uv2 = input.uv2;
    output.uv3 = input.uv3;
    output.uv4 = input.uv4;
    output.uv5 = input.uv5;
    output.uv6 = input.uv6;
    output.uv7 = input.uv7;
    output.uv8 = input.uv8;
    output.uv9 = input.uv9;
    output.uv10 = input.uv10;
    output.uv11 = input.uv11;
    output.uv12 = input.uv12;
    output.uv13 = input.uv13;
    output.uv14 = input.uv14;
    output.uv15 = input.uv15;
    output.color = input.color;
    output.emission = input.emission;
    output.shade = input.shade;
    output.rim = input.rim;
    output.matcap = input.matcap;
    output.matcap_textured = input.matcap_textured;
    output.uv_scroll = input.uv_scroll;
    output.uv_rotation = input.uv_rotation;
    output.uv_mask_blue = input.uv_mask_blue;
    output.uv_scroll_first = input.uv_scroll_first;
    output.shading_shift = input.shading_shift;
    output.shading_toony = input.shading_toony;
    output.shading_enabled = input.shading_enabled;
    output.world_pos = input.position;
    return output;
}

@fragment
fn fs_shadow(input: VertexOutput) -> @location(0) f32 {
    let uv = animated_uv(input);
    let uv1 = animated_uv1(input);
    let uv2 = animated_uv2(input);
    let uv3 = animated_uv3(input);
    let uv4 = animated_uv4(input);
    let uv5 = animated_uv5(input);
    let uv6 = animated_uv6(input);
    let uv7 = animated_uv7(input);
    let uv8 = animated_uv8(input);
    let uv9 = animated_uv9(input);
    let uv10 = animated_uv10(input);
    let uv11 = animated_uv11(input);
    let uv12 = animated_uv12(input);
    let uv13 = animated_uv13(input);
    let uv14 = animated_uv14(input);
    let uv15 = animated_uv15(input);
    let albedo = textureSample(
        albedo_tex,
        albedo_samp,
        map_sample_uv(uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13, uv14, uv15, mesh_uniforms.albedo_xform),
    ) * input.color;
    if cutoff_discards(albedo.a) {
        discard;
    }
    return input.clip_position.z;
}
