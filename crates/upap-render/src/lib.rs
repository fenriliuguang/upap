//! Render UPAP native snapshots for Live2D and VRM.
//!
//! Hosts stay backend-agnostic. Without a model file this crate draws a
//! software desktop-pet head. With a `.vrm` / glTF asset it loads meshes and
//! textures, applies blendshapes from the native snapshot, skins meshes when
//! the asset has joints, poses humanoid head and neck bones from head
//! channels, expands look-at channels onto VRM look shapes or humanoid eye
//! meshes, applies VRM expression material color binds, UV transforms,
//! emission color binds, shade color binds, rim color binds, matcap
//! color binds, outline color binds, outline widths, outline width
//! multiply textures, shade multiply textures, rim multiply
//! textures, matcap textures, emission multiply textures, UV
//! animation, MToon shading shift/toony, VRM 0.x shading grade
//! textures, VRM 1.0 shading shift textures, VRM rim fresnel/lift,
//! VRM rim lighting mix, VRM outline lighting mix, VRM GI
//! equalization, VRM normal maps, VRM receive-shadow rate, VRM 0.x
//! receive-shadow multiply textures, VRM 0.x light-color attenuation,
//! and VRM 0.x outline scaled max distance,
//! applies morph normal
//! deltas, snaps binary expressions,
//! applies VRM expression overrides, and draws with wgpu when an
//! adapter is available.

mod cpu_mesh;
mod fixture;
mod model;
mod pose;
mod raster;
mod scene;
mod wgpu_mesh;

pub use fixture::{
    demo_textured_vrm1_binary_glb, demo_textured_vrm1_emission_glb,
    demo_textured_vrm1_emission_multiply_glb, demo_textured_vrm1_emission_multiply_zero_glb,
    demo_textured_vrm1_gi_glb, demo_textured_vrm1_gi_zero_glb, demo_textured_vrm1_glb,
    demo_textured_vrm1_light_color_attenuation_full_glb,
    demo_textured_vrm1_light_color_attenuation_glb, demo_textured_vrm1_look_glb,
    demo_textured_vrm1_matcap_glb, demo_textured_vrm1_matcap_texture_glb,
    demo_textured_vrm1_matcap_texture_zero_glb, demo_textured_vrm1_material_glb,
    demo_textured_vrm1_normal_glb, demo_textured_vrm1_normal_map_glb,
    demo_textured_vrm1_normal_map_omitted_glb, demo_textured_vrm1_normal_map_zero_glb,
    demo_textured_vrm1_outline_glb, demo_textured_vrm1_outline_lighting_mix_full_glb,
    demo_textured_vrm1_outline_lighting_mix_glb, demo_textured_vrm1_outline_lighting_mix_zero_glb,
    demo_textured_vrm1_outline_scaled_max_distance_glb,
    demo_textured_vrm1_outline_scaled_max_distance_near_glb, demo_textured_vrm1_outline_width_glb,
    demo_textured_vrm1_outline_width_multiply_glb,
    demo_textured_vrm1_outline_width_multiply_zero_glb, demo_textured_vrm1_outline_width_thick_glb,
    demo_textured_vrm1_override_glb, demo_textured_vrm1_receive_shadow_glb,
    demo_textured_vrm1_receive_shadow_multiply_zero_glb,
    demo_textured_vrm1_receive_shadow_zero_glb, demo_textured_vrm1_rim_glb,
    demo_textured_vrm1_rim_lighting_mix_full_glb, demo_textured_vrm1_rim_lighting_mix_glb,
    demo_textured_vrm1_rim_lighting_mix_zero_glb, demo_textured_vrm1_rim_multiply_glb,
    demo_textured_vrm1_rim_multiply_zero_glb, demo_textured_vrm1_rim_shape_glb,
    demo_textured_vrm1_rim_shape_lifted_glb, demo_textured_vrm1_rim_shape_sharp_glb,
    demo_textured_vrm1_shade_glb, demo_textured_vrm1_shade_multiply_glb,
    demo_textured_vrm1_shade_multiply_zero_glb, demo_textured_vrm1_shading_base_glb,
    demo_textured_vrm1_shading_glb, demo_textured_vrm1_shading_shift_texture_glb,
    demo_textured_vrm1_shading_shift_texture_mid_glb,
    demo_textured_vrm1_shading_shift_texture_zero_glb, demo_textured_vrm1_shading_shifted_glb,
    demo_textured_vrm1_skinned_glb, demo_textured_vrm1_uv_animation_glb,
    demo_textured_vrm1_uv_animation_masked_zero_glb, demo_textured_vrm1_uv_animation_rotation_glb,
    demo_textured_vrm1_uv_animation_scroll_y_glb, demo_textured_vrm1_uv_glb,
    demo_textured_vrm_binary_glb, demo_textured_vrm_emission_glb,
    demo_textured_vrm_emission_multiply_glb, demo_textured_vrm_emission_multiply_zero_glb,
    demo_textured_vrm_gi_full_glb, demo_textured_vrm_gi_glb, demo_textured_vrm_glb,
    demo_textured_vrm_light_color_attenuation_full_glb,
    demo_textured_vrm_light_color_attenuation_glb,
    demo_textured_vrm_light_color_attenuation_zero_glb, demo_textured_vrm_look_glb,
    demo_textured_vrm_matcap_glb, demo_textured_vrm_matcap_texture_glb,
    demo_textured_vrm_matcap_texture_zero_glb, demo_textured_vrm_material_glb,
    demo_textured_vrm_normal_glb, demo_textured_vrm_normal_map_full_glb,
    demo_textured_vrm_normal_map_glb, demo_textured_vrm_outline_glb,
    demo_textured_vrm_outline_lighting_mix_full_glb, demo_textured_vrm_outline_lighting_mix_glb,
    demo_textured_vrm_outline_scaled_max_distance_far_glb,
    demo_textured_vrm_outline_scaled_max_distance_glb,
    demo_textured_vrm_outline_scaled_max_distance_near_glb,
    demo_textured_vrm_outline_scaled_max_distance_world_glb,
    demo_textured_vrm_outline_scaled_max_distance_world_near_glb,
    demo_textured_vrm_outline_width_glb, demo_textured_vrm_outline_width_multiply_glb,
    demo_textured_vrm_outline_width_multiply_zero_glb, demo_textured_vrm_receive_shadow_full_glb,
    demo_textured_vrm_receive_shadow_glb, demo_textured_vrm_receive_shadow_multiply_glb,
    demo_textured_vrm_receive_shadow_multiply_zero_glb, demo_textured_vrm_rim_glb,
    demo_textured_vrm_rim_lighting_mix_full_glb, demo_textured_vrm_rim_lighting_mix_glb,
    demo_textured_vrm_rim_multiply_glb, demo_textured_vrm_rim_multiply_zero_glb,
    demo_textured_vrm_rim_shape_glb, demo_textured_vrm_rim_shape_lifted_glb,
    demo_textured_vrm_rim_shape_sharp_glb, demo_textured_vrm_shade_glb,
    demo_textured_vrm_shade_multiply_glb, demo_textured_vrm_shade_multiply_zero_glb,
    demo_textured_vrm_shading_base_glb, demo_textured_vrm_shading_glb,
    demo_textured_vrm_shading_shift_texture_glb, demo_textured_vrm_shading_shift_texture_mid_glb,
    demo_textured_vrm_shading_shift_texture_zero_glb, demo_textured_vrm_shading_shifted_glb,
    demo_textured_vrm_skinned_glb, demo_textured_vrm_uv_animation_glb,
    demo_textured_vrm_uv_animation_masked_zero_glb, demo_textured_vrm_uv_animation_rotation_glb,
    demo_textured_vrm_uv_animation_scroll_y_glb, demo_textured_vrm_uv_glb, write_demo_textured_vrm,
    write_demo_textured_vrm1, write_demo_textured_vrm1_binary, write_demo_textured_vrm1_emission,
    write_demo_textured_vrm1_emission_multiply, write_demo_textured_vrm1_emission_multiply_zero,
    write_demo_textured_vrm1_gi, write_demo_textured_vrm1_gi_zero,
    write_demo_textured_vrm1_light_color_attenuation,
    write_demo_textured_vrm1_light_color_attenuation_full, write_demo_textured_vrm1_look,
    write_demo_textured_vrm1_matcap, write_demo_textured_vrm1_matcap_texture,
    write_demo_textured_vrm1_matcap_texture_zero, write_demo_textured_vrm1_material,
    write_demo_textured_vrm1_normal, write_demo_textured_vrm1_normal_map,
    write_demo_textured_vrm1_normal_map_omitted, write_demo_textured_vrm1_normal_map_zero,
    write_demo_textured_vrm1_outline, write_demo_textured_vrm1_outline_lighting_mix,
    write_demo_textured_vrm1_outline_lighting_mix_full,
    write_demo_textured_vrm1_outline_lighting_mix_zero,
    write_demo_textured_vrm1_outline_scaled_max_distance,
    write_demo_textured_vrm1_outline_scaled_max_distance_near,
    write_demo_textured_vrm1_outline_width, write_demo_textured_vrm1_outline_width_multiply,
    write_demo_textured_vrm1_outline_width_multiply_zero,
    write_demo_textured_vrm1_outline_width_thick, write_demo_textured_vrm1_override,
    write_demo_textured_vrm1_receive_shadow, write_demo_textured_vrm1_receive_shadow_multiply_zero,
    write_demo_textured_vrm1_receive_shadow_zero, write_demo_textured_vrm1_rim,
    write_demo_textured_vrm1_rim_lighting_mix, write_demo_textured_vrm1_rim_lighting_mix_full,
    write_demo_textured_vrm1_rim_lighting_mix_zero, write_demo_textured_vrm1_rim_multiply,
    write_demo_textured_vrm1_rim_multiply_zero, write_demo_textured_vrm1_rim_shape,
    write_demo_textured_vrm1_rim_shape_lifted, write_demo_textured_vrm1_rim_shape_sharp,
    write_demo_textured_vrm1_shade, write_demo_textured_vrm1_shade_multiply,
    write_demo_textured_vrm1_shade_multiply_zero, write_demo_textured_vrm1_shading,
    write_demo_textured_vrm1_shading_base, write_demo_textured_vrm1_shading_shift_texture,
    write_demo_textured_vrm1_shading_shift_texture_mid,
    write_demo_textured_vrm1_shading_shift_texture_zero, write_demo_textured_vrm1_shading_shifted,
    write_demo_textured_vrm1_skinned, write_demo_textured_vrm1_uv,
    write_demo_textured_vrm1_uv_animation, write_demo_textured_vrm1_uv_animation_masked_zero,
    write_demo_textured_vrm1_uv_animation_rotation, write_demo_textured_vrm1_uv_animation_scroll_y,
    write_demo_textured_vrm_binary, write_demo_textured_vrm_emission,
    write_demo_textured_vrm_emission_multiply, write_demo_textured_vrm_emission_multiply_zero,
    write_demo_textured_vrm_gi, write_demo_textured_vrm_gi_full,
    write_demo_textured_vrm_light_color_attenuation,
    write_demo_textured_vrm_light_color_attenuation_full,
    write_demo_textured_vrm_light_color_attenuation_zero, write_demo_textured_vrm_look,
    write_demo_textured_vrm_matcap, write_demo_textured_vrm_matcap_texture,
    write_demo_textured_vrm_matcap_texture_zero, write_demo_textured_vrm_material,
    write_demo_textured_vrm_normal, write_demo_textured_vrm_normal_map,
    write_demo_textured_vrm_normal_map_full, write_demo_textured_vrm_outline,
    write_demo_textured_vrm_outline_lighting_mix,
    write_demo_textured_vrm_outline_lighting_mix_full,
    write_demo_textured_vrm_outline_scaled_max_distance,
    write_demo_textured_vrm_outline_scaled_max_distance_far,
    write_demo_textured_vrm_outline_scaled_max_distance_near,
    write_demo_textured_vrm_outline_scaled_max_distance_world,
    write_demo_textured_vrm_outline_scaled_max_distance_world_near,
    write_demo_textured_vrm_outline_width, write_demo_textured_vrm_outline_width_multiply,
    write_demo_textured_vrm_outline_width_multiply_zero, write_demo_textured_vrm_receive_shadow,
    write_demo_textured_vrm_receive_shadow_full, write_demo_textured_vrm_receive_shadow_multiply,
    write_demo_textured_vrm_receive_shadow_multiply_zero, write_demo_textured_vrm_rim,
    write_demo_textured_vrm_rim_lighting_mix, write_demo_textured_vrm_rim_lighting_mix_full,
    write_demo_textured_vrm_rim_multiply, write_demo_textured_vrm_rim_multiply_zero,
    write_demo_textured_vrm_rim_shape, write_demo_textured_vrm_rim_shape_lifted,
    write_demo_textured_vrm_rim_shape_sharp, write_demo_textured_vrm_shade,
    write_demo_textured_vrm_shade_multiply, write_demo_textured_vrm_shade_multiply_zero,
    write_demo_textured_vrm_shading, write_demo_textured_vrm_shading_base,
    write_demo_textured_vrm_shading_shift_texture,
    write_demo_textured_vrm_shading_shift_texture_mid,
    write_demo_textured_vrm_shading_shift_texture_zero, write_demo_textured_vrm_shading_shifted,
    write_demo_textured_vrm_skinned, write_demo_textured_vrm_uv,
    write_demo_textured_vrm_uv_animation, write_demo_textured_vrm_uv_animation_masked_zero,
    write_demo_textured_vrm_uv_animation_rotation, write_demo_textured_vrm_uv_animation_scroll_y,
};
pub use model::{
    animate_uv, apply_direct_light_color, camera_view_depth, convert_vrm0_gi_equalization,
    convert_vrm0_shading, gi_lighting, light_color_attenuation, light_direction, light_view_proj,
    load_model, mtoon_shading, outline_lighting_mix, outline_meshes,
    outline_scaled_max_distance_scale, outline_visible, parametric_rim, perturb_normal, raw_gi,
    receive_shadow_factor, rim_lighting_mix, sample_shading_shift_texture,
    sample_uv_animation_mask, vrm0_mtoon_shading, vrm0_receive_shadow_rate,
    vrm0_shading_grade_factor, DrawMesh, DrawVertex, ExpressionOverride, MaterialGi,
    MaterialLightColorAttenuation, MaterialOutlineLightingMix, MaterialOutlineScaledMaxDistance,
    MaterialOutlineWidth, MaterialReceiveShadow, MaterialRimShape, MaterialShading,
    MaterialUvAnimation, ModelAsset, OutlineWidthMode, TextureImage, CAMERA_POS, LIGHT_COLOR,
    LIGHT_DIR, OUTLINE_WIDTH, SHADOW_BIAS, SHADOW_MAP_SIZE,
};
pub use pose::{pose_from_native, FacePose};
pub use raster::{render_face, Frame};
pub use scene::{PuppetRenderer, RenderKind};

pub const DEFAULT_WIDTH: u32 = 800;
pub const DEFAULT_HEIGHT: u32 = 600;
