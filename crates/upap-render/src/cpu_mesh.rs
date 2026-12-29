use crate::model::{
    animate_uv, apply_direct_light_color, apply_texture_transform, blend_is_transparent,
    cutoff_discards, gi_lighting, light_color_attenuation, light_direction, light_view_proj,
    metallic_roughness_specular, metallic_roughness_values, mtoon_shading, occlusion_factor,
    ordered_pass_meshes, outline_lighting_mix, outline_meshes, parametric_rim, perturb_normal,
    receive_shadow_factor, rim_lighting_mix, sample_texture_rgba, texture_sample_uv,
    triangle_culled, triangle_front_facing, view_proj_matrix, vrm0_mtoon_shading,
    vrm0_receive_shadow_rate, vrm0_shading_grade_factor, DrawMesh, MaterialBlend, MaterialCutoff,
    MaterialLightColorAttenuation, MaterialMetallicRoughness, MaterialOcclusion,
    MaterialTextureTransforms, ModelAsset, TextureImage, ViewCamera, SHADOW_BIAS, SHADOW_MAP_SIZE,
};
use crate::raster::Frame;
use glam::{Vec3, Vec4};

pub fn render_meshes(
    meshes: &[DrawMesh],
    textures: &[TextureImage],
    width: u32,
    height: u32,
    time: f32,
    view_camera: ViewCamera,
) -> Frame {
    let mut frame = Frame::new(width, height, rgb(16, 16, 24));
    let mut depth = vec![f32::INFINITY; (width * height) as usize];
    let view_proj = view_proj_matrix(width, height, view_camera);
    let light = light_direction();
    let camera = Vec3::from_array(view_camera.eye);
    let light_vp = light_view_proj(meshes);
    let shadow_map = build_shadow_map(meshes, textures, light_vp, time);
    let outlines = outline_meshes(meshes);
    for blend_pass in 0..3 {
        for mesh in ordered_pass_meshes(&outlines, blend_pass) {
            let texture = mesh.texture.and_then(|index| textures.get(index));
            let shade_texture = mesh.shade_texture.and_then(|index| textures.get(index));
            let rim_texture = mesh.rim_texture.and_then(|index| textures.get(index));
            let matcap_texture = mesh.matcap_texture.and_then(|index| textures.get(index));
            let emission_texture = mesh.emission_texture.and_then(|index| textures.get(index));
            let shading_shift_texture = mesh
                .shading
                .shift_texture
                .and_then(|index| textures.get(index));
            let shading_grade_texture = mesh
                .shading
                .grade_texture
                .and_then(|index| textures.get(index));
            let uv_mask_texture = mesh
                .uv_animation
                .mask_texture
                .and_then(|index| textures.get(index));
            let normal_texture = mesh.normal_texture.and_then(|index| textures.get(index));
            let receive_shadow_texture = mesh
                .receive_shadow
                .texture
                .and_then(|index| textures.get(index));
            let occlusion_texture = mesh.occlusion.texture.and_then(|index| textures.get(index));
            for triangle in mesh.indices.chunks_exact(3) {
                let a = &mesh.vertices[triangle[0] as usize];
                let b = &mesh.vertices[triangle[1] as usize];
                let c = &mesh.vertices[triangle[2] as usize];
                if triangle_culled(
                    mesh.cull,
                    true,
                    triangle_front_facing(a.position, b.position, c.position, camera.to_array()),
                ) {
                    continue;
                }
                raster_outline_triangle(
                    &mut OutlineRasterCtx {
                        frame: &mut frame,
                        depth: &mut depth,
                        view_proj,
                        light,
                        camera,
                        texture,
                        shade_texture,
                        rim_texture,
                        matcap_texture,
                        emission_texture,
                        shading_shift_texture,
                        shading_grade_texture,
                        uv_animation: mesh.uv_animation,
                        uv_mask_texture,
                        shading: mesh.shading,
                        rim_shape: mesh.rim_shape,
                        outline_lighting_mix: mesh.outline_lighting_mix,
                        gi: mesh.gi,
                        receive_shadow: mesh.receive_shadow,
                        receive_shadow_texture,
                        occlusion: mesh.occlusion,
                        occlusion_texture,
                        light_color_attenuation: mesh.light_color_attenuation,
                        shadow_map: &shadow_map,
                        light_view_proj: light_vp,
                        normal_texture,
                        normal_scale: mesh.normal_scale,
                        cutoff: mesh.cutoff,
                        blend: mesh.blend,
                        time,
                        texture_transforms: mesh.texture_transforms,
                    },
                    a,
                    b,
                    c,
                );
            }
        }
        for mesh in ordered_pass_meshes(meshes, blend_pass) {
            let texture = mesh.texture.and_then(|index| textures.get(index));
            let shade_texture = mesh.shade_texture.and_then(|index| textures.get(index));
            let rim_texture = mesh.rim_texture.and_then(|index| textures.get(index));
            let matcap_texture = mesh.matcap_texture.and_then(|index| textures.get(index));
            let emission_texture = mesh.emission_texture.and_then(|index| textures.get(index));
            let shading_shift_texture = mesh
                .shading
                .shift_texture
                .and_then(|index| textures.get(index));
            let shading_grade_texture = mesh
                .shading
                .grade_texture
                .and_then(|index| textures.get(index));
            let uv_mask_texture = mesh
                .uv_animation
                .mask_texture
                .and_then(|index| textures.get(index));
            let normal_texture = mesh.normal_texture.and_then(|index| textures.get(index));
            let receive_shadow_texture = mesh
                .receive_shadow
                .texture
                .and_then(|index| textures.get(index));
            let occlusion_texture = mesh.occlusion.texture.and_then(|index| textures.get(index));
            let metallic_roughness_texture = mesh
                .metallic_roughness
                .texture
                .and_then(|index| textures.get(index));
            for triangle in mesh.indices.chunks_exact(3) {
                let a = &mesh.vertices[triangle[0] as usize];
                let b = &mesh.vertices[triangle[1] as usize];
                let c = &mesh.vertices[triangle[2] as usize];
                if triangle_culled(
                    mesh.cull,
                    false,
                    triangle_front_facing(a.position, b.position, c.position, camera.to_array()),
                ) {
                    continue;
                }
                raster_triangle(
                    &mut RasterCtx {
                        frame: &mut frame,
                        depth: &mut depth,
                        view_proj,
                        light,
                        camera,
                        texture,
                        shade_texture,
                        rim_texture,
                        matcap_texture,
                        emission_texture,
                        shading_shift_texture,
                        shading_grade_texture,
                        uv_animation: mesh.uv_animation,
                        uv_mask_texture,
                        shading: mesh.shading,
                        rim_shape: mesh.rim_shape,
                        gi: mesh.gi,
                        receive_shadow: mesh.receive_shadow,
                        receive_shadow_texture,
                        occlusion: mesh.occlusion,
                        occlusion_texture,
                        metallic_roughness: mesh.metallic_roughness,
                        metallic_roughness_texture,
                        light_color_attenuation: mesh.light_color_attenuation,
                        shadow_map: &shadow_map,
                        light_view_proj: light_vp,
                        normal_texture,
                        normal_scale: mesh.normal_scale,
                        cutoff: mesh.cutoff,
                        blend: mesh.blend,
                        unlit: mesh.unlit.enabled,
                        time,
                        texture_transforms: mesh.texture_transforms,
                    },
                    a,
                    b,
                    c,
                );
            }
        }
    }
    frame
}

pub fn render_model_cpu(
    model: &ModelAsset,
    meshes: &[DrawMesh],
    width: u32,
    height: u32,
    time: f32,
    camera: ViewCamera,
) -> Frame {
    render_meshes(meshes, &model.textures, width, height, time, camera)
}

struct RasterCtx<'a> {
    frame: &'a mut Frame,
    depth: &'a mut [f32],
    view_proj: glam::Mat4,
    light: Vec3,
    camera: Vec3,
    texture: Option<&'a TextureImage>,
    shade_texture: Option<&'a TextureImage>,
    rim_texture: Option<&'a TextureImage>,
    matcap_texture: Option<&'a TextureImage>,
    emission_texture: Option<&'a TextureImage>,
    shading_shift_texture: Option<&'a TextureImage>,
    shading_grade_texture: Option<&'a TextureImage>,
    uv_animation: crate::model::MaterialUvAnimation,
    uv_mask_texture: Option<&'a TextureImage>,
    shading: crate::model::MaterialShading,
    rim_shape: crate::model::MaterialRimShape,
    gi: crate::model::MaterialGi,
    receive_shadow: crate::model::MaterialReceiveShadow,
    receive_shadow_texture: Option<&'a TextureImage>,
    occlusion: MaterialOcclusion,
    occlusion_texture: Option<&'a TextureImage>,
    metallic_roughness: MaterialMetallicRoughness,
    metallic_roughness_texture: Option<&'a TextureImage>,
    light_color_attenuation: MaterialLightColorAttenuation,
    shadow_map: &'a [f32],
    light_view_proj: glam::Mat4,
    normal_texture: Option<&'a TextureImage>,
    normal_scale: f32,
    cutoff: MaterialCutoff,
    blend: MaterialBlend,
    unlit: bool,
    time: f32,
    texture_transforms: MaterialTextureTransforms,
}

fn raster_triangle(
    ctx: &mut RasterCtx<'_>,
    a: &crate::model::DrawVertex,
    b: &crate::model::DrawVertex,
    c: &crate::model::DrawVertex,
) {
    let frame = &mut *ctx.frame;
    let depth = &mut *ctx.depth;
    let view_proj = ctx.view_proj;
    let light = ctx.light;
    let camera = ctx.camera;
    let texture = ctx.texture;
    let shade_texture = ctx.shade_texture;
    let rim_texture = ctx.rim_texture;
    let matcap_texture = ctx.matcap_texture;
    let emission_texture = ctx.emission_texture;
    let shading_shift_texture = ctx.shading_shift_texture;
    let shading_grade_texture = ctx.shading_grade_texture;
    let uv_animation = ctx.uv_animation;
    let uv_mask_texture = ctx.uv_mask_texture;
    let shading_params = ctx.shading;
    let rim_shape = ctx.rim_shape;
    let gi = ctx.gi;
    let receive_shadow = ctx.receive_shadow;
    let receive_shadow_texture = ctx.receive_shadow_texture;
    let occlusion = ctx.occlusion;
    let occlusion_texture = ctx.occlusion_texture;
    let metallic_roughness = ctx.metallic_roughness;
    let metallic_roughness_texture = ctx.metallic_roughness_texture;
    let color_attenuation = ctx.light_color_attenuation;
    let shadow_map = ctx.shadow_map;
    let light_view_proj = ctx.light_view_proj;
    let normal_texture = ctx.normal_texture;
    let normal_scale = ctx.normal_scale;
    let cutoff = ctx.cutoff;
    let blend = ctx.blend;
    let unlit = ctx.unlit;
    let time = ctx.time;
    let xforms = ctx.texture_transforms;
    let pa = project(view_proj, a.position, frame.width, frame.height);
    let pb = project(view_proj, b.position, frame.width, frame.height);
    let pc = project(view_proj, c.position, frame.width, frame.height);
    let min_x = pa.x.min(pb.x).min(pc.x).floor().max(0.0) as i32;
    let max_x =
        pa.x.max(pb.x)
            .max(pc.x)
            .ceil()
            .min(frame.width as f32 - 1.0) as i32;
    let min_y = pa.y.min(pb.y).min(pc.y).floor().max(0.0) as i32;
    let max_y =
        pa.y.max(pb.y)
            .max(pc.y)
            .ceil()
            .min(frame.height as f32 - 1.0) as i32;
    let area = edge(pa, pb, pc.x, pc.y);
    if area.abs() < 0.001 {
        return;
    }
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let w0 = edge(pb, pc, px, py);
            let w1 = edge(pc, pa, px, py);
            let w2 = edge(pa, pb, px, py);
            if !((w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0) || (w0 <= 0.0 && w1 <= 0.0 && w2 <= 0.0)) {
                continue;
            }
            let inv = 1.0 / area;
            let b0 = w0 * inv;
            let b1 = w1 * inv;
            let b2 = w2 * inv;
            let z = pa.z * b0 + pb.z * b1 + pc.z * b2;
            let index = (y as u32 * frame.width + x as u32) as usize;
            let uv = [
                a.uv[0] * b0 + b.uv[0] * b1 + c.uv[0] * b2,
                a.uv[1] * b0 + b.uv[1] * b1 + c.uv[1] * b2,
            ];
            let uv1 = [
                a.uv1[0] * b0 + b.uv1[0] * b1 + c.uv1[0] * b2,
                a.uv1[1] * b0 + b.uv1[1] * b1 + c.uv1[1] * b2,
            ];
            let uv2 = [
                a.uv2[0] * b0 + b.uv2[0] * b1 + c.uv2[0] * b2,
                a.uv2[1] * b0 + b.uv2[1] * b1 + c.uv2[1] * b2,
            ];
            let uv3 = [
                a.uv3[0] * b0 + b.uv3[0] * b1 + c.uv3[0] * b2,
                a.uv3[1] * b0 + b.uv3[1] * b1 + c.uv3[1] * b2,
            ];
            let uv4 = [
                a.uv4[0] * b0 + b.uv4[0] * b1 + c.uv4[0] * b2,
                a.uv4[1] * b0 + b.uv4[1] * b1 + c.uv4[1] * b2,
            ];
            let uv5 = [
                a.uv5[0] * b0 + b.uv5[0] * b1 + c.uv5[0] * b2,
                a.uv5[1] * b0 + b.uv5[1] * b1 + c.uv5[1] * b2,
            ];
            let uv6 = [
                a.uv6[0] * b0 + b.uv6[0] * b1 + c.uv6[0] * b2,
                a.uv6[1] * b0 + b.uv6[1] * b1 + c.uv6[1] * b2,
            ];
            let uv7 = [
                a.uv7[0] * b0 + b.uv7[0] * b1 + c.uv7[0] * b2,
                a.uv7[1] * b0 + b.uv7[1] * b1 + c.uv7[1] * b2,
            ];
            let uv8 = [
                a.uv8[0] * b0 + b.uv8[0] * b1 + c.uv8[0] * b2,
                a.uv8[1] * b0 + b.uv8[1] * b1 + c.uv8[1] * b2,
            ];
            let uv9 = [
                a.uv9[0] * b0 + b.uv9[0] * b1 + c.uv9[0] * b2,
                a.uv9[1] * b0 + b.uv9[1] * b1 + c.uv9[1] * b2,
            ];
            let uv10 = [
                a.uv10[0] * b0 + b.uv10[0] * b1 + c.uv10[0] * b2,
                a.uv10[1] * b0 + b.uv10[1] * b1 + c.uv10[1] * b2,
            ];
            let uv11 = [
                a.uv11[0] * b0 + b.uv11[0] * b1 + c.uv11[0] * b2,
                a.uv11[1] * b0 + b.uv11[1] * b1 + c.uv11[1] * b2,
            ];
            let uv12 = [
                a.uv12[0] * b0 + b.uv12[0] * b1 + c.uv12[0] * b2,
                a.uv12[1] * b0 + b.uv12[1] * b1 + c.uv12[1] * b2,
            ];
            let uv13 = [
                a.uv13[0] * b0 + b.uv13[0] * b1 + c.uv13[0] * b2,
                a.uv13[1] * b0 + b.uv13[1] * b1 + c.uv13[1] * b2,
            ];
            let uv14 = [
                a.uv14[0] * b0 + b.uv14[0] * b1 + c.uv14[0] * b2,
                a.uv14[1] * b0 + b.uv14[1] * b1 + c.uv14[1] * b2,
            ];
            let uv15 = [
                a.uv15[0] * b0 + b.uv15[0] * b1 + c.uv15[0] * b2,
                a.uv15[1] * b0 + b.uv15[1] * b1 + c.uv15[1] * b2,
            ];
            let mask = if uv_mask_texture.is_some() {
                sample_mask_channel(
                    uv_mask_texture,
                    texture_sample_uv(
                        [
                            uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12,
                            uv13, uv14, uv15,
                        ],
                        xforms.uv_mask,
                    ),
                    uv_animation.mask_blue,
                )
            } else {
                1.0
            };
            let uv = animate_uv(uv, uv_animation, time, mask);
            let uv1 = animate_uv(uv1, uv_animation, time, mask);
            let uv2 = animate_uv(uv2, uv_animation, time, mask);
            let uv3 = animate_uv(uv3, uv_animation, time, mask);
            let uv4 = animate_uv(uv4, uv_animation, time, mask);
            let uv5 = animate_uv(uv5, uv_animation, time, mask);
            let uv6 = animate_uv(uv6, uv_animation, time, mask);
            let uv7 = animate_uv(uv7, uv_animation, time, mask);
            let uv8 = animate_uv(uv8, uv_animation, time, mask);
            let uv9 = animate_uv(uv9, uv_animation, time, mask);
            let uv10 = animate_uv(uv10, uv_animation, time, mask);
            let uv11 = animate_uv(uv11, uv_animation, time, mask);
            let uv12 = animate_uv(uv12, uv_animation, time, mask);
            let uv13 = animate_uv(uv13, uv_animation, time, mask);
            let uv14 = animate_uv(uv14, uv_animation, time, mask);
            let uv15 = animate_uv(uv15, uv_animation, time, mask);
            let color = Vec4::from_array(a.color) * b0
                + Vec4::from_array(b.color) * b1
                + Vec4::from_array(c.color) * b2;
            let albedo = sample(
                texture,
                texture_sample_uv(
                    [
                        uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13,
                        uv14, uv15,
                    ],
                    xforms.albedo,
                ),
            ) * color;
            if cutoff_discards(cutoff, albedo.w) {
                continue;
            }
            if z >= depth[index] {
                continue;
            }
            if !blend_is_transparent(blend) || blend.zwrite {
                depth[index] = z;
            }
            let geometric = (Vec3::from_array(a.normal) * b0
                + Vec3::from_array(b.normal) * b1
                + Vec3::from_array(c.normal) * b2)
                .normalize_or_zero();
            let tangent = interpolate_tangent(a, b, c, b0, b1, b2);
            let normal = apply_normal_map(
                geometric,
                tangent,
                normal_texture,
                texture_sample_uv(
                    [
                        uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13,
                        uv14, uv15,
                    ],
                    xforms.normal,
                ),
                normal_scale,
            );
            let emission_mul = sample(
                emission_texture,
                texture_sample_uv(
                    [
                        uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13,
                        uv14, uv15,
                    ],
                    xforms.emission,
                ),
            );
            let emission = (Vec3::from_array(a.emission) * b0
                + Vec3::from_array(b.emission) * b1
                + Vec3::from_array(c.emission) * b2)
                * Vec3::new(emission_mul.x, emission_mul.y, emission_mul.z);
            let shade_mul = sample(
                shade_texture,
                texture_sample_uv(
                    [
                        uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13,
                        uv14, uv15,
                    ],
                    xforms.shade,
                ),
            );
            let shade = (Vec3::from_array(a.shade) * b0
                + Vec3::from_array(b.shade) * b1
                + Vec3::from_array(c.shade) * b2)
                * Vec3::new(shade_mul.x, shade_mul.y, shade_mul.z);
            let rim_mul = sample(
                rim_texture,
                texture_sample_uv(
                    [
                        uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13,
                        uv14, uv15,
                    ],
                    xforms.rim,
                ),
            );
            let rim = Vec3::from_array(a.rim) * b0
                + Vec3::from_array(b.rim) * b1
                + Vec3::from_array(c.rim) * b2;
            let matcap = Vec3::from_array(a.matcap) * b0
                + Vec3::from_array(b.matcap) * b1
                + Vec3::from_array(c.matcap) * b2;
            let world = Vec3::from_array(a.position) * b0
                + Vec3::from_array(b.position) * b1
                + Vec3::from_array(c.position) * b2;
            if albedo.w < 0.05 {
                continue;
            }
            if unlit {
                let shaded = [
                    (albedo.x * 255.0).clamp(0.0, 255.0) as u8,
                    (albedo.y * 255.0).clamp(0.0, 255.0) as u8,
                    (albedo.z * 255.0).clamp(0.0, 255.0) as u8,
                ];
                frame.pixels[index] = if blend_is_transparent(blend) {
                    blend_pixel(frame.pixels[index], shaded, albedo.w)
                } else {
                    rgb(shaded[0], shaded[1], shaded[2])
                };
                continue;
            }
            let received = sample_receive_shadow(
                receive_shadow,
                receive_shadow_texture,
                shadow_map,
                light_view_proj,
                world,
                texture_sample_uv(
                    [
                        uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13,
                        uv14, uv15,
                    ],
                    xforms.receive_shadow,
                ),
            );
            let (lit, lighting) = if shading_params.enabled {
                let shading = if shading_params.vrm0 {
                    let texture_r = shading_grade_texture
                        .map(|texture| {
                            sample_shift_r(
                                texture,
                                texture_sample_uv(
                                    [
                                        uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10,
                                        uv11, uv12, uv13, uv14, uv15,
                                    ],
                                    xforms.shading,
                                ),
                            )
                        })
                        .unwrap_or(1.0);
                    let grade = vrm0_shading_grade_factor(texture_r, shading_params.grade_rate);
                    vrm0_mtoon_shading(
                        normal.dot(light),
                        shading_params.shift,
                        shading_params.toony,
                        grade,
                        received,
                    )
                } else {
                    let (mut shift, toony) = shading_params.factors();
                    if let Some(texture) = shading_shift_texture {
                        shift += sample_shift_r(
                            texture,
                            texture_sample_uv(
                                [
                                    uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11,
                                    uv12, uv13, uv14, uv15,
                                ],
                                xforms.shading,
                            ),
                        ) * shading_params.shift_scale;
                    }
                    mtoon_shading(normal.dot(light), shift, toony) * received
                };
                let lighting = Vec3::splat(shading);
                let shade_term =
                    Vec3::new(albedo.x * shade.x, albedo.y * shade.y, albedo.z * shade.z);
                (
                    shade_term.lerp(Vec3::new(albedo.x, albedo.y, albedo.z), shading),
                    lighting,
                )
            } else {
                let lambert = normal.dot(light).max(0.18) * received;
                let shadow = (1.0 - lambert).clamp(0.0, 1.0);
                let tint = Vec3::ONE.lerp(shade, shadow);
                let lighting = Vec3::splat(lambert);
                (
                    Vec3::new(
                        albedo.x * lambert * tint.x,
                        albedo.y * lambert * tint.y,
                        albedo.z * lambert * tint.z,
                    ),
                    lighting,
                )
            };
            let lit = Vec3::from_array(apply_direct_light_color(lit.to_array(), color_attenuation));
            let occluded = sample_occlusion(
                occlusion,
                occlusion_texture,
                texture_sample_uv(
                    [
                        uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13,
                        uv14, uv15,
                    ],
                    xforms.occlusion,
                ),
            );
            let lit = apply_gi(lit, albedo, normal, gi, color_attenuation, occluded);
            let view = (camera - world).normalize_or_zero();
            let lit = lit
                + Vec3::from_array(sample_metallic_roughness(
                    metallic_roughness,
                    metallic_roughness_texture,
                    texture_sample_uv(
                        [
                            uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12,
                            uv13, uv14, uv15,
                        ],
                        xforms.metallic_roughness,
                    ),
                    albedo,
                    (normal, light, view, received),
                ));
            let (rim_fresnel, rim_lift) = rim_shape.factors();
            let rim_factor = parametric_rim(normal.dot(view), rim_fresnel, rim_lift);
            let rim_light = Vec3::from_array(rim_lighting_mix(
                lighting.to_array(),
                rim_shape.lighting_mix_factor(),
            ));
            let matcap_sample = if matcap_texture.is_some() {
                let sampled = sample(
                    matcap_texture,
                    apply_texture_transform(sphere_matcap_uv(normal, camera), xforms.matcap),
                );
                Vec3::new(sampled.x, sampled.y, sampled.z)
            } else {
                Vec3::splat(sphere_matcap(normal, camera))
            };
            let rim_mul = Vec3::new(rim_mul.x, rim_mul.y, rim_mul.z);
            let parametric_rim = rim * rim_factor;
            let matcap_term = matcap * matcap_sample;
            let rim_term = if rim_shape.vrm1 {
                (parametric_rim + matcap_term) * rim_mul * rim_light
            } else {
                parametric_rim * rim_mul * rim_light + matcap_term
            };
            let shaded = [
                ((lit.x + emission.x + rim_term.x) * 255.0).clamp(0.0, 255.0) as u8,
                ((lit.y + emission.y + rim_term.y) * 255.0).clamp(0.0, 255.0) as u8,
                ((lit.z + emission.z + rim_term.z) * 255.0).clamp(0.0, 255.0) as u8,
            ];
            frame.pixels[index] = if blend_is_transparent(blend) {
                blend_pixel(frame.pixels[index], shaded, albedo.w)
            } else {
                rgb(shaded[0], shaded[1], shaded[2])
            };
        }
    }
}

struct OutlineRasterCtx<'a> {
    frame: &'a mut Frame,
    depth: &'a mut [f32],
    view_proj: glam::Mat4,
    light: Vec3,
    camera: Vec3,
    texture: Option<&'a TextureImage>,
    shade_texture: Option<&'a TextureImage>,
    rim_texture: Option<&'a TextureImage>,
    matcap_texture: Option<&'a TextureImage>,
    emission_texture: Option<&'a TextureImage>,
    shading_shift_texture: Option<&'a TextureImage>,
    shading_grade_texture: Option<&'a TextureImage>,
    uv_animation: crate::model::MaterialUvAnimation,
    uv_mask_texture: Option<&'a TextureImage>,
    shading: crate::model::MaterialShading,
    rim_shape: crate::model::MaterialRimShape,
    outline_lighting_mix: crate::model::MaterialOutlineLightingMix,
    gi: crate::model::MaterialGi,
    receive_shadow: crate::model::MaterialReceiveShadow,
    receive_shadow_texture: Option<&'a TextureImage>,
    occlusion: MaterialOcclusion,
    occlusion_texture: Option<&'a TextureImage>,
    light_color_attenuation: MaterialLightColorAttenuation,
    shadow_map: &'a [f32],
    light_view_proj: glam::Mat4,
    normal_texture: Option<&'a TextureImage>,
    normal_scale: f32,
    cutoff: MaterialCutoff,
    blend: MaterialBlend,
    time: f32,
    texture_transforms: MaterialTextureTransforms,
}

fn raster_outline_triangle(
    ctx: &mut OutlineRasterCtx<'_>,
    a: &crate::model::DrawVertex,
    b: &crate::model::DrawVertex,
    c: &crate::model::DrawVertex,
) {
    let frame = &mut *ctx.frame;
    let depth = &mut *ctx.depth;
    let view_proj = ctx.view_proj;
    let light = ctx.light;
    let camera = ctx.camera;
    let texture = ctx.texture;
    let shade_texture = ctx.shade_texture;
    let rim_texture = ctx.rim_texture;
    let matcap_texture = ctx.matcap_texture;
    let emission_texture = ctx.emission_texture;
    let shading_shift_texture = ctx.shading_shift_texture;
    let shading_grade_texture = ctx.shading_grade_texture;
    let uv_animation = ctx.uv_animation;
    let uv_mask_texture = ctx.uv_mask_texture;
    let shading_params = ctx.shading;
    let rim_shape = ctx.rim_shape;
    let mix = ctx.outline_lighting_mix;
    let gi = ctx.gi;
    let receive_shadow = ctx.receive_shadow;
    let receive_shadow_texture = ctx.receive_shadow_texture;
    let occlusion = ctx.occlusion;
    let occlusion_texture = ctx.occlusion_texture;
    let color_attenuation = ctx.light_color_attenuation;
    let shadow_map = ctx.shadow_map;
    let light_view_proj = ctx.light_view_proj;
    let normal_texture = ctx.normal_texture;
    let normal_scale = ctx.normal_scale;
    let cutoff = ctx.cutoff;
    let blend = ctx.blend;
    let time = ctx.time;
    let xforms = ctx.texture_transforms;
    let pa = project(view_proj, a.position, frame.width, frame.height);
    let pb = project(view_proj, b.position, frame.width, frame.height);
    let pc = project(view_proj, c.position, frame.width, frame.height);
    let min_x = pa.x.min(pb.x).min(pc.x).floor().max(0.0) as i32;
    let max_x =
        pa.x.max(pb.x)
            .max(pc.x)
            .ceil()
            .min(frame.width as f32 - 1.0) as i32;
    let min_y = pa.y.min(pb.y).min(pc.y).floor().max(0.0) as i32;
    let max_y =
        pa.y.max(pb.y)
            .max(pc.y)
            .ceil()
            .min(frame.height as f32 - 1.0) as i32;
    let area = edge(pa, pb, pc.x, pc.y);
    if area.abs() < 0.001 {
        return;
    }
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let w0 = edge(pb, pc, px, py);
            let w1 = edge(pc, pa, px, py);
            let w2 = edge(pa, pb, px, py);
            if !((w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0) || (w0 <= 0.0 && w1 <= 0.0 && w2 <= 0.0)) {
                continue;
            }
            let inv = 1.0 / area;
            let b0 = w0 * inv;
            let b1 = w1 * inv;
            let b2 = w2 * inv;
            let z = pa.z * b0 + pb.z * b1 + pc.z * b2;
            let index = (y as u32 * frame.width + x as u32) as usize;
            let uv = [
                a.uv[0] * b0 + b.uv[0] * b1 + c.uv[0] * b2,
                a.uv[1] * b0 + b.uv[1] * b1 + c.uv[1] * b2,
            ];
            let uv1 = [
                a.uv1[0] * b0 + b.uv1[0] * b1 + c.uv1[0] * b2,
                a.uv1[1] * b0 + b.uv1[1] * b1 + c.uv1[1] * b2,
            ];
            let uv2 = [
                a.uv2[0] * b0 + b.uv2[0] * b1 + c.uv2[0] * b2,
                a.uv2[1] * b0 + b.uv2[1] * b1 + c.uv2[1] * b2,
            ];
            let uv3 = [
                a.uv3[0] * b0 + b.uv3[0] * b1 + c.uv3[0] * b2,
                a.uv3[1] * b0 + b.uv3[1] * b1 + c.uv3[1] * b2,
            ];
            let uv4 = [
                a.uv4[0] * b0 + b.uv4[0] * b1 + c.uv4[0] * b2,
                a.uv4[1] * b0 + b.uv4[1] * b1 + c.uv4[1] * b2,
            ];
            let uv5 = [
                a.uv5[0] * b0 + b.uv5[0] * b1 + c.uv5[0] * b2,
                a.uv5[1] * b0 + b.uv5[1] * b1 + c.uv5[1] * b2,
            ];
            let uv6 = [
                a.uv6[0] * b0 + b.uv6[0] * b1 + c.uv6[0] * b2,
                a.uv6[1] * b0 + b.uv6[1] * b1 + c.uv6[1] * b2,
            ];
            let uv7 = [
                a.uv7[0] * b0 + b.uv7[0] * b1 + c.uv7[0] * b2,
                a.uv7[1] * b0 + b.uv7[1] * b1 + c.uv7[1] * b2,
            ];
            let uv8 = [
                a.uv8[0] * b0 + b.uv8[0] * b1 + c.uv8[0] * b2,
                a.uv8[1] * b0 + b.uv8[1] * b1 + c.uv8[1] * b2,
            ];
            let uv9 = [
                a.uv9[0] * b0 + b.uv9[0] * b1 + c.uv9[0] * b2,
                a.uv9[1] * b0 + b.uv9[1] * b1 + c.uv9[1] * b2,
            ];
            let uv10 = [
                a.uv10[0] * b0 + b.uv10[0] * b1 + c.uv10[0] * b2,
                a.uv10[1] * b0 + b.uv10[1] * b1 + c.uv10[1] * b2,
            ];
            let uv11 = [
                a.uv11[0] * b0 + b.uv11[0] * b1 + c.uv11[0] * b2,
                a.uv11[1] * b0 + b.uv11[1] * b1 + c.uv11[1] * b2,
            ];
            let uv12 = [
                a.uv12[0] * b0 + b.uv12[0] * b1 + c.uv12[0] * b2,
                a.uv12[1] * b0 + b.uv12[1] * b1 + c.uv12[1] * b2,
            ];
            let uv13 = [
                a.uv13[0] * b0 + b.uv13[0] * b1 + c.uv13[0] * b2,
                a.uv13[1] * b0 + b.uv13[1] * b1 + c.uv13[1] * b2,
            ];
            let uv14 = [
                a.uv14[0] * b0 + b.uv14[0] * b1 + c.uv14[0] * b2,
                a.uv14[1] * b0 + b.uv14[1] * b1 + c.uv14[1] * b2,
            ];
            let uv15 = [
                a.uv15[0] * b0 + b.uv15[0] * b1 + c.uv15[0] * b2,
                a.uv15[1] * b0 + b.uv15[1] * b1 + c.uv15[1] * b2,
            ];
            let mask = if uv_mask_texture.is_some() {
                sample_mask_channel(
                    uv_mask_texture,
                    texture_sample_uv(
                        [
                            uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12,
                            uv13, uv14, uv15,
                        ],
                        xforms.uv_mask,
                    ),
                    uv_animation.mask_blue,
                )
            } else {
                1.0
            };
            let uv = animate_uv(uv, uv_animation, time, mask);
            let uv1 = animate_uv(uv1, uv_animation, time, mask);
            let uv2 = animate_uv(uv2, uv_animation, time, mask);
            let uv3 = animate_uv(uv3, uv_animation, time, mask);
            let uv4 = animate_uv(uv4, uv_animation, time, mask);
            let uv5 = animate_uv(uv5, uv_animation, time, mask);
            let uv6 = animate_uv(uv6, uv_animation, time, mask);
            let uv7 = animate_uv(uv7, uv_animation, time, mask);
            let uv8 = animate_uv(uv8, uv_animation, time, mask);
            let uv9 = animate_uv(uv9, uv_animation, time, mask);
            let uv10 = animate_uv(uv10, uv_animation, time, mask);
            let uv11 = animate_uv(uv11, uv_animation, time, mask);
            let uv12 = animate_uv(uv12, uv_animation, time, mask);
            let uv13 = animate_uv(uv13, uv_animation, time, mask);
            let uv14 = animate_uv(uv14, uv_animation, time, mask);
            let uv15 = animate_uv(uv15, uv_animation, time, mask);
            let color = Vec4::from_array(a.color) * b0
                + Vec4::from_array(b.color) * b1
                + Vec4::from_array(c.color) * b2;
            let albedo = sample(
                texture,
                texture_sample_uv(
                    [
                        uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13,
                        uv14, uv15,
                    ],
                    xforms.albedo,
                ),
            ) * color;
            if cutoff_discards(cutoff, albedo.w) {
                continue;
            }
            if z >= depth[index] {
                continue;
            }
            if !blend_is_transparent(blend) || blend.zwrite {
                depth[index] = z;
            }
            let outline = Vec3::from_array(a.outline) * b0
                + Vec3::from_array(b.outline) * b1
                + Vec3::from_array(c.outline) * b2;
            let geometric = (Vec3::from_array(a.normal) * b0
                + Vec3::from_array(b.normal) * b1
                + Vec3::from_array(c.normal) * b2)
                .normalize_or_zero();
            let tangent = interpolate_tangent(a, b, c, b0, b1, b2);
            let normal = apply_normal_map(
                geometric,
                tangent,
                normal_texture,
                texture_sample_uv(
                    [
                        uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13,
                        uv14, uv15,
                    ],
                    xforms.normal,
                ),
                normal_scale,
            );
            let emission_mul = sample(
                emission_texture,
                texture_sample_uv(
                    [
                        uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13,
                        uv14, uv15,
                    ],
                    xforms.emission,
                ),
            );
            let emission = (Vec3::from_array(a.emission) * b0
                + Vec3::from_array(b.emission) * b1
                + Vec3::from_array(c.emission) * b2)
                * Vec3::new(emission_mul.x, emission_mul.y, emission_mul.z);
            let shade_mul = sample(
                shade_texture,
                texture_sample_uv(
                    [
                        uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13,
                        uv14, uv15,
                    ],
                    xforms.shade,
                ),
            );
            let shade = (Vec3::from_array(a.shade) * b0
                + Vec3::from_array(b.shade) * b1
                + Vec3::from_array(c.shade) * b2)
                * Vec3::new(shade_mul.x, shade_mul.y, shade_mul.z);
            let rim_mul = sample(
                rim_texture,
                texture_sample_uv(
                    [
                        uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13,
                        uv14, uv15,
                    ],
                    xforms.rim,
                ),
            );
            let rim = Vec3::from_array(a.rim) * b0
                + Vec3::from_array(b.rim) * b1
                + Vec3::from_array(c.rim) * b2;
            let matcap = Vec3::from_array(a.matcap) * b0
                + Vec3::from_array(b.matcap) * b1
                + Vec3::from_array(c.matcap) * b2;
            let world = Vec3::from_array(a.position) * b0
                + Vec3::from_array(b.position) * b1
                + Vec3::from_array(c.position) * b2;
            let received = sample_receive_shadow(
                receive_shadow,
                receive_shadow_texture,
                shadow_map,
                light_view_proj,
                world,
                texture_sample_uv(
                    [
                        uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13,
                        uv14, uv15,
                    ],
                    xforms.receive_shadow,
                ),
            );
            let (lit, lighting) = if shading_params.enabled {
                let shading = if shading_params.vrm0 {
                    let texture_r = shading_grade_texture
                        .map(|texture| {
                            sample_shift_r(
                                texture,
                                texture_sample_uv(
                                    [
                                        uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10,
                                        uv11, uv12, uv13, uv14, uv15,
                                    ],
                                    xforms.shading,
                                ),
                            )
                        })
                        .unwrap_or(1.0);
                    let grade = vrm0_shading_grade_factor(texture_r, shading_params.grade_rate);
                    vrm0_mtoon_shading(
                        normal.dot(light),
                        shading_params.shift,
                        shading_params.toony,
                        grade,
                        received,
                    )
                } else {
                    let (mut shift, toony) = shading_params.factors();
                    if let Some(texture) = shading_shift_texture {
                        shift += sample_shift_r(
                            texture,
                            texture_sample_uv(
                                [
                                    uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11,
                                    uv12, uv13, uv14, uv15,
                                ],
                                xforms.shading,
                            ),
                        ) * shading_params.shift_scale;
                    }
                    mtoon_shading(normal.dot(light), shift, toony) * received
                };
                let lighting = Vec3::splat(shading);
                let shade_term =
                    Vec3::new(albedo.x * shade.x, albedo.y * shade.y, albedo.z * shade.z);
                (
                    shade_term.lerp(Vec3::new(albedo.x, albedo.y, albedo.z), shading),
                    lighting,
                )
            } else {
                let lambert = normal.dot(light).max(0.18) * received;
                let shadow = (1.0 - lambert).clamp(0.0, 1.0);
                let tint = Vec3::ONE.lerp(shade, shadow);
                let lighting = Vec3::splat(lambert);
                (
                    Vec3::new(
                        albedo.x * lambert * tint.x,
                        albedo.y * lambert * tint.y,
                        albedo.z * lambert * tint.z,
                    ),
                    lighting,
                )
            };
            let lit = Vec3::from_array(apply_direct_light_color(lit.to_array(), color_attenuation));
            let occluded = sample_occlusion(
                occlusion,
                occlusion_texture,
                texture_sample_uv(
                    [
                        uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13,
                        uv14, uv15,
                    ],
                    xforms.occlusion,
                ),
            );
            let lit = apply_gi(lit, albedo, normal, gi, color_attenuation, occluded);
            let mut surface = lit;
            if mix.vrm1 {
                let view = (camera - world).normalize_or_zero();
                let (rim_fresnel, rim_lift) = rim_shape.factors();
                let rim_factor = parametric_rim(normal.dot(view), rim_fresnel, rim_lift);
                let rim_light = Vec3::from_array(rim_lighting_mix(
                    lighting.to_array(),
                    rim_shape.lighting_mix_factor(),
                ));
                let matcap_sample = if matcap_texture.is_some() {
                    let sampled = sample(
                        matcap_texture,
                        apply_texture_transform(sphere_matcap_uv(normal, camera), xforms.matcap),
                    );
                    Vec3::new(sampled.x, sampled.y, sampled.z)
                } else {
                    Vec3::splat(sphere_matcap(normal, camera))
                };
                let rim_mul = Vec3::new(rim_mul.x, rim_mul.y, rim_mul.z);
                let parametric_rim = rim * rim_factor;
                let matcap_term = matcap * matcap_sample;
                let rim_term = (parametric_rim + matcap_term) * rim_mul * rim_light;
                surface = lit + emission + rim_term;
            }
            let outline_light =
                Vec3::from_array(outline_lighting_mix(surface.to_array(), mix.factor()));
            let shaded = [
                (outline.x * outline_light.x * 255.0).clamp(0.0, 255.0) as u8,
                (outline.y * outline_light.y * 255.0).clamp(0.0, 255.0) as u8,
                (outline.z * outline_light.z * 255.0).clamp(0.0, 255.0) as u8,
            ];
            frame.pixels[index] = if blend_is_transparent(blend) {
                blend_pixel(frame.pixels[index], shaded, albedo.w)
            } else {
                rgb(shaded[0], shaded[1], shaded[2])
            };
        }
    }
}

fn interpolate_tangent(
    a: &crate::model::DrawVertex,
    b: &crate::model::DrawVertex,
    c: &crate::model::DrawVertex,
    b0: f32,
    b1: f32,
    b2: f32,
) -> [f32; 4] {
    let xyz = (Vec3::new(a.tangent[0], a.tangent[1], a.tangent[2]) * b0
        + Vec3::new(b.tangent[0], b.tangent[1], b.tangent[2]) * b1
        + Vec3::new(c.tangent[0], c.tangent[1], c.tangent[2]) * b2)
        .normalize_or_zero();
    let handedness = a.tangent[3] * b0 + b.tangent[3] * b1 + c.tangent[3] * b2;
    [xyz.x, xyz.y, xyz.z, handedness]
}

fn apply_normal_map(
    normal: Vec3,
    tangent: [f32; 4],
    texture: Option<&TextureImage>,
    uv: [f32; 2],
    scale: f32,
) -> Vec3 {
    let Some(texture) = texture else {
        return normal;
    };
    let sampled = sample(Some(texture), uv);
    Vec3::from_array(perturb_normal(
        normal.to_array(),
        tangent,
        [sampled.x, sampled.y, sampled.z],
        scale,
    ))
}

fn apply_gi(
    lit: Vec3,
    albedo: Vec4,
    normal: Vec3,
    gi: crate::model::MaterialGi,
    attenuation: MaterialLightColorAttenuation,
    occlusion: f32,
) -> Vec3 {
    if !gi.enabled {
        return lit;
    }
    let mut gi_color = gi_lighting(normal.to_array(), gi.factor());
    if attenuation.enabled {
        gi_color = light_color_attenuation(gi_color, attenuation.factor());
    }
    let occlusion = occlusion.clamp(0.0, 1.0);
    lit + Vec3::new(
        albedo.x * gi_color[0] * occlusion,
        albedo.y * gi_color[1] * occlusion,
        albedo.z * gi_color[2] * occlusion,
    )
}

fn sample_occlusion(
    occlusion: MaterialOcclusion,
    texture: Option<&TextureImage>,
    uv: [f32; 2],
) -> f32 {
    let Some(texture) = texture.filter(|_| occlusion.enabled()) else {
        return 1.0;
    };
    occlusion_factor(sample(Some(texture), uv).x, occlusion.strength)
}

fn sample_metallic_roughness(
    material: MaterialMetallicRoughness,
    texture: Option<&TextureImage>,
    uv: [f32; 2],
    albedo: Vec4,
    shading: (Vec3, Vec3, Vec3, f32),
) -> [f32; 3] {
    if !material.enabled() {
        return [0.0, 0.0, 0.0];
    }
    let (sampled_g, sampled_b) = if let Some(texture) = texture {
        let sampled = sample(Some(texture), uv);
        (sampled.y, sampled.z)
    } else {
        (1.0, 1.0)
    };
    let (metallic, roughness) = metallic_roughness_values(
        sampled_g,
        sampled_b,
        material.metallic_factor,
        material.roughness_factor,
    );
    let (normal, light, view, received) = shading;
    metallic_roughness_specular(
        [albedo.x, albedo.y, albedo.z],
        normal.to_array(),
        light.to_array(),
        view.to_array(),
        metallic,
        roughness,
        received,
    )
}

fn sphere_view_normal(normal: Vec3, camera: Vec3) -> Vec3 {
    let forward = (Vec3::ZERO - camera).normalize_or_zero();
    let right = forward.cross(Vec3::Y).normalize_or_zero();
    let up = right.cross(forward);
    Vec3::new(normal.dot(right), normal.dot(up), normal.dot(-forward))
}

fn sphere_matcap(normal: Vec3, camera: Vec3) -> f32 {
    (1.0 - sphere_view_normal(normal, camera).truncate().length()).clamp(0.0, 1.0)
}

fn sphere_matcap_uv(normal: Vec3, camera: Vec3) -> [f32; 2] {
    let view_n = sphere_view_normal(normal, camera);
    [view_n.x * 0.5 + 0.5, view_n.y * 0.5 + 0.5]
}

fn sample_mask_channel(texture: Option<&TextureImage>, uv: [f32; 2], mask_blue: bool) -> f32 {
    let sampled = sample(texture, uv);
    if mask_blue {
        sampled.z
    } else {
        sampled.x
    }
}

fn sample_shift_r(texture: &TextureImage, uv: [f32; 2]) -> f32 {
    sample(Some(texture), uv).x
}

fn sample(texture: Option<&TextureImage>, uv: [f32; 2]) -> Vec4 {
    let Some(texture) = texture else {
        return Vec4::ONE;
    };
    Vec4::from_array(sample_texture_rgba(texture, uv))
}

fn build_shadow_map(
    meshes: &[DrawMesh],
    textures: &[TextureImage],
    light_vp: glam::Mat4,
    time: f32,
) -> Vec<f32> {
    let size = SHADOW_MAP_SIZE;
    let mut depth = vec![f32::INFINITY; (size * size) as usize];
    for mesh in meshes {
        if blend_is_transparent(mesh.blend) && !mesh.blend.zwrite {
            continue;
        }
        let texture = mesh.texture.and_then(|index| textures.get(index));
        let uv_mask_texture = mesh
            .uv_animation
            .mask_texture
            .and_then(|index| textures.get(index));
        for triangle in mesh.indices.chunks_exact(3) {
            let a = &mesh.vertices[triangle[0] as usize];
            let b = &mesh.vertices[triangle[1] as usize];
            let c = &mesh.vertices[triangle[2] as usize];
            let pa = project(light_vp, a.position, size, size);
            let pb = project(light_vp, b.position, size, size);
            let pc = project(light_vp, c.position, size, size);
            let min_x = pa.x.min(pb.x).min(pc.x).floor().max(0.0) as i32;
            let max_x = pa.x.max(pb.x).max(pc.x).ceil().min(size as f32 - 1.0) as i32;
            let min_y = pa.y.min(pb.y).min(pc.y).floor().max(0.0) as i32;
            let max_y = pa.y.max(pb.y).max(pc.y).ceil().min(size as f32 - 1.0) as i32;
            let area = edge(pa, pb, pc.x, pc.y);
            if area.abs() < 0.001 {
                continue;
            }
            for y in min_y..=max_y {
                for x in min_x..=max_x {
                    let px = x as f32 + 0.5;
                    let py = y as f32 + 0.5;
                    let w0 = edge(pb, pc, px, py);
                    let w1 = edge(pc, pa, px, py);
                    let w2 = edge(pa, pb, px, py);
                    if !((w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0)
                        || (w0 <= 0.0 && w1 <= 0.0 && w2 <= 0.0))
                    {
                        continue;
                    }
                    let inv = 1.0 / area;
                    let b0 = w0 * inv;
                    let b1 = w1 * inv;
                    let b2 = w2 * inv;
                    let uv = [
                        a.uv[0] * b0 + b.uv[0] * b1 + c.uv[0] * b2,
                        a.uv[1] * b0 + b.uv[1] * b1 + c.uv[1] * b2,
                    ];
                    let uv1 = [
                        a.uv1[0] * b0 + b.uv1[0] * b1 + c.uv1[0] * b2,
                        a.uv1[1] * b0 + b.uv1[1] * b1 + c.uv1[1] * b2,
                    ];
                    let uv2 = [
                        a.uv2[0] * b0 + b.uv2[0] * b1 + c.uv2[0] * b2,
                        a.uv2[1] * b0 + b.uv2[1] * b1 + c.uv2[1] * b2,
                    ];
                    let uv3 = [
                        a.uv3[0] * b0 + b.uv3[0] * b1 + c.uv3[0] * b2,
                        a.uv3[1] * b0 + b.uv3[1] * b1 + c.uv3[1] * b2,
                    ];
                    let uv4 = [
                        a.uv4[0] * b0 + b.uv4[0] * b1 + c.uv4[0] * b2,
                        a.uv4[1] * b0 + b.uv4[1] * b1 + c.uv4[1] * b2,
                    ];
                    let uv5 = [
                        a.uv5[0] * b0 + b.uv5[0] * b1 + c.uv5[0] * b2,
                        a.uv5[1] * b0 + b.uv5[1] * b1 + c.uv5[1] * b2,
                    ];
                    let uv6 = [
                        a.uv6[0] * b0 + b.uv6[0] * b1 + c.uv6[0] * b2,
                        a.uv6[1] * b0 + b.uv6[1] * b1 + c.uv6[1] * b2,
                    ];
                    let uv7 = [
                        a.uv7[0] * b0 + b.uv7[0] * b1 + c.uv7[0] * b2,
                        a.uv7[1] * b0 + b.uv7[1] * b1 + c.uv7[1] * b2,
                    ];
                    let uv8 = [
                        a.uv8[0] * b0 + b.uv8[0] * b1 + c.uv8[0] * b2,
                        a.uv8[1] * b0 + b.uv8[1] * b1 + c.uv8[1] * b2,
                    ];
                    let uv9 = [
                        a.uv9[0] * b0 + b.uv9[0] * b1 + c.uv9[0] * b2,
                        a.uv9[1] * b0 + b.uv9[1] * b1 + c.uv9[1] * b2,
                    ];
                    let uv10 = [
                        a.uv10[0] * b0 + b.uv10[0] * b1 + c.uv10[0] * b2,
                        a.uv10[1] * b0 + b.uv10[1] * b1 + c.uv10[1] * b2,
                    ];
                    let uv11 = [
                        a.uv11[0] * b0 + b.uv11[0] * b1 + c.uv11[0] * b2,
                        a.uv11[1] * b0 + b.uv11[1] * b1 + c.uv11[1] * b2,
                    ];
                    let uv12 = [
                        a.uv12[0] * b0 + b.uv12[0] * b1 + c.uv12[0] * b2,
                        a.uv12[1] * b0 + b.uv12[1] * b1 + c.uv12[1] * b2,
                    ];
                    let uv13 = [
                        a.uv13[0] * b0 + b.uv13[0] * b1 + c.uv13[0] * b2,
                        a.uv13[1] * b0 + b.uv13[1] * b1 + c.uv13[1] * b2,
                    ];
                    let uv14 = [
                        a.uv14[0] * b0 + b.uv14[0] * b1 + c.uv14[0] * b2,
                        a.uv14[1] * b0 + b.uv14[1] * b1 + c.uv14[1] * b2,
                    ];
                    let uv15 = [
                        a.uv15[0] * b0 + b.uv15[0] * b1 + c.uv15[0] * b2,
                        a.uv15[1] * b0 + b.uv15[1] * b1 + c.uv15[1] * b2,
                    ];
                    let mask = if uv_mask_texture.is_some() {
                        sample_mask_channel(
                            uv_mask_texture,
                            texture_sample_uv(
                                [
                                    uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11,
                                    uv12, uv13, uv14, uv15,
                                ],
                                mesh.texture_transforms.uv_mask,
                            ),
                            mesh.uv_animation.mask_blue,
                        )
                    } else {
                        1.0
                    };
                    let uv = animate_uv(uv, mesh.uv_animation, time, mask);
                    let uv1 = animate_uv(uv1, mesh.uv_animation, time, mask);
                    let uv2 = animate_uv(uv2, mesh.uv_animation, time, mask);
                    let uv3 = animate_uv(uv3, mesh.uv_animation, time, mask);
                    let uv4 = animate_uv(uv4, mesh.uv_animation, time, mask);
                    let uv5 = animate_uv(uv5, mesh.uv_animation, time, mask);
                    let uv6 = animate_uv(uv6, mesh.uv_animation, time, mask);
                    let uv7 = animate_uv(uv7, mesh.uv_animation, time, mask);
                    let uv8 = animate_uv(uv8, mesh.uv_animation, time, mask);
                    let uv9 = animate_uv(uv9, mesh.uv_animation, time, mask);
                    let uv10 = animate_uv(uv10, mesh.uv_animation, time, mask);
                    let uv11 = animate_uv(uv11, mesh.uv_animation, time, mask);
                    let uv12 = animate_uv(uv12, mesh.uv_animation, time, mask);
                    let uv13 = animate_uv(uv13, mesh.uv_animation, time, mask);
                    let uv14 = animate_uv(uv14, mesh.uv_animation, time, mask);
                    let uv15 = animate_uv(uv15, mesh.uv_animation, time, mask);
                    let color = Vec4::from_array(a.color) * b0
                        + Vec4::from_array(b.color) * b1
                        + Vec4::from_array(c.color) * b2;
                    let albedo = sample(
                        texture,
                        texture_sample_uv(
                            [
                                uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12,
                                uv13, uv14, uv15,
                            ],
                            mesh.texture_transforms.albedo,
                        ),
                    ) * color;
                    if cutoff_discards(mesh.cutoff, albedo.w) {
                        continue;
                    }
                    let z = pa.z * b0 + pb.z * b1 + pc.z * b2;
                    let index = (y as u32 * size + x as u32) as usize;
                    if z < depth[index] {
                        depth[index] = z;
                    }
                }
            }
        }
    }
    depth
}

fn sample_receive_shadow(
    receive_shadow: crate::model::MaterialReceiveShadow,
    receive_shadow_texture: Option<&TextureImage>,
    shadow_map: &[f32],
    light_vp: glam::Mat4,
    world: Vec3,
    uv: [f32; 2],
) -> f32 {
    if !receive_shadow.enabled {
        return 1.0;
    }
    let projected = project(light_vp, world.to_array(), SHADOW_MAP_SIZE, SHADOW_MAP_SIZE);
    if projected.x < 0.0
        || projected.y < 0.0
        || projected.x >= SHADOW_MAP_SIZE as f32
        || projected.y >= SHADOW_MAP_SIZE as f32
    {
        return 1.0;
    }
    let x = (projected.x as u32).min(SHADOW_MAP_SIZE - 1);
    let y = (projected.y as u32).min(SHADOW_MAP_SIZE - 1);
    let mut lit = 0.0;
    for dy in -1..=1 {
        for dx in -1..=1 {
            let sx = x as i32 + dx;
            let sy = y as i32 + dy;
            if sx < 0 || sy < 0 || sx >= SHADOW_MAP_SIZE as i32 || sy >= SHADOW_MAP_SIZE as i32 {
                lit += 1.0;
                continue;
            }
            let stored = shadow_map[(sy as u32 * SHADOW_MAP_SIZE + sx as u32) as usize];
            if projected.z <= stored + SHADOW_BIAS {
                lit += 1.0;
            }
        }
    }
    let texture_r = receive_shadow_texture
        .map(|texture| sample_shift_r(texture, uv))
        .unwrap_or(1.0);
    let rate = if receive_shadow.vrm1 {
        receive_shadow.factor()
    } else {
        vrm0_receive_shadow_rate(receive_shadow.factor(), texture_r)
    };
    receive_shadow_factor(rate, true, lit / 9.0, receive_shadow.vrm1)
}

fn project(view_proj: glam::Mat4, position: [f32; 3], width: u32, height: u32) -> Vec3 {
    let clip = view_proj * Vec4::new(position[0], position[1], position[2], 1.0);
    let ndc = clip.truncate() / clip.w.max(1e-5);
    Vec3::new(
        (ndc.x * 0.5 + 0.5) * width as f32,
        (1.0 - (ndc.y * 0.5 + 0.5)) * height as f32,
        ndc.z,
    )
}

fn edge(a: Vec3, b: Vec3, x: f32, y: f32) -> f32 {
    (x - a.x) * (b.y - a.y) - (y - a.y) * (b.x - a.x)
}

fn rgb(r: u8, g: u8, b: u8) -> u32 {
    (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b)
}

fn blend_pixel(dst: u32, src: [u8; 3], alpha: f32) -> u32 {
    let alpha = alpha.clamp(0.0, 1.0);
    let inv = 1.0 - alpha;
    let dst_r = ((dst >> 16) & 0xff) as f32;
    let dst_g = ((dst >> 8) & 0xff) as f32;
    let dst_b = (dst & 0xff) as f32;
    rgb(
        (src[0] as f32 * alpha + dst_r * inv)
            .round()
            .clamp(0.0, 255.0) as u8,
        (src[1] as f32 * alpha + dst_g * inv)
            .round()
            .clamp(0.0, 255.0) as u8,
        (src[2] as f32 * alpha + dst_b * inv)
            .round()
            .clamp(0.0, 255.0) as u8,
    )
}
