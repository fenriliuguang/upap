use std::collections::BTreeMap;
use upap_render::{
    apply_texture_transform, blend_is_transparent, clamp_render_queue_offset,
    convert_vrm0_gi_equalization, convert_vrm0_shading, cutoff_discards, default_render_queue,
    effective_outline_lighting_mix, first_person_flag, first_person_mesh_drawn, gi_lighting,
    light_color_attenuation, load_model, map_look_range, metallic_roughness_specular,
    metallic_roughness_values, mtoon_shading, multiply_rgba, occlusion_factor,
    outline_cull_from_body, outline_cull_from_univrm, outline_lighting_mix,
    outline_scaled_max_distance_scale, parametric_rim, parse_blend_mode, parse_cull_mode,
    parse_first_person_flag, parse_look_at_type, parse_outline_color_mode, perturb_normal, raw_gi,
    receive_shadow_factor, rim_lighting_mix, select_tex_coord, shader_is_unlit, triangle_culled,
    triangle_front_facing, vrm0_mtoon_shading, vrm0_receive_shadow_rate, vrm0_shading_grade_factor,
    wrap_tex_coord, write_demo_textured_vrm, write_demo_textured_vrm1,
    write_demo_textured_vrm1_binary, write_demo_textured_vrm1_blend,
    write_demo_textured_vrm1_blend_alpha, write_demo_textured_vrm1_blend_leftover,
    write_demo_textured_vrm1_blend_zwrite, write_demo_textured_vrm1_color0,
    write_demo_textured_vrm1_color0_and_color1, write_demo_textured_vrm1_color0_leftover,
    write_demo_textured_vrm1_color0_omitted, write_demo_textured_vrm1_color0_vec3,
    write_demo_textured_vrm1_color0_white, write_demo_textured_vrm1_color1,
    write_demo_textured_vrm1_color10, write_demo_textured_vrm1_color10_and_color11,
    write_demo_textured_vrm1_color10_vec3, write_demo_textured_vrm1_color11,
    write_demo_textured_vrm1_color11_and_color12, write_demo_textured_vrm1_color11_vec3,
    write_demo_textured_vrm1_color12, write_demo_textured_vrm1_color12_and_color13,
    write_demo_textured_vrm1_color12_vec3, write_demo_textured_vrm1_color13,
    write_demo_textured_vrm1_color13_and_color14, write_demo_textured_vrm1_color13_vec3,
    write_demo_textured_vrm1_color14, write_demo_textured_vrm1_color14_and_color15,
    write_demo_textured_vrm1_color14_vec3, write_demo_textured_vrm1_color15,
    write_demo_textured_vrm1_color15_and_color16, write_demo_textured_vrm1_color15_vec3,
    write_demo_textured_vrm1_color16, write_demo_textured_vrm1_color16_and_color17,
    write_demo_textured_vrm1_color16_vec3, write_demo_textured_vrm1_color17,
    write_demo_textured_vrm1_color17_and_color18, write_demo_textured_vrm1_color17_vec3,
    write_demo_textured_vrm1_color18, write_demo_textured_vrm1_color18_and_color19,
    write_demo_textured_vrm1_color18_vec3, write_demo_textured_vrm1_color19,
    write_demo_textured_vrm1_color19_and_color20, write_demo_textured_vrm1_color19_vec3,
    write_demo_textured_vrm1_color1_and_color2, write_demo_textured_vrm1_color1_vec3,
    write_demo_textured_vrm1_color2, write_demo_textured_vrm1_color20,
    write_demo_textured_vrm1_color20_and_color21, write_demo_textured_vrm1_color20_vec3,
    write_demo_textured_vrm1_color21, write_demo_textured_vrm1_color21_and_color22,
    write_demo_textured_vrm1_color21_vec3, write_demo_textured_vrm1_color22,
    write_demo_textured_vrm1_color22_and_color23, write_demo_textured_vrm1_color22_vec3,
    write_demo_textured_vrm1_color23, write_demo_textured_vrm1_color23_and_color24,
    write_demo_textured_vrm1_color23_vec3, write_demo_textured_vrm1_color24,
    write_demo_textured_vrm1_color24_and_color25, write_demo_textured_vrm1_color24_vec3,
    write_demo_textured_vrm1_color25, write_demo_textured_vrm1_color25_and_color26,
    write_demo_textured_vrm1_color25_vec3, write_demo_textured_vrm1_color26,
    write_demo_textured_vrm1_color26_and_color27, write_demo_textured_vrm1_color26_vec3,
    write_demo_textured_vrm1_color27, write_demo_textured_vrm1_color27_and_color28,
    write_demo_textured_vrm1_color27_vec3, write_demo_textured_vrm1_color28,
    write_demo_textured_vrm1_color28_and_color29, write_demo_textured_vrm1_color28_vec3,
    write_demo_textured_vrm1_color29, write_demo_textured_vrm1_color29_and_color30,
    write_demo_textured_vrm1_color29_vec3, write_demo_textured_vrm1_color2_and_color3,
    write_demo_textured_vrm1_color2_vec3, write_demo_textured_vrm1_color3,
    write_demo_textured_vrm1_color30, write_demo_textured_vrm1_color30_and_color31,
    write_demo_textured_vrm1_color30_vec3, write_demo_textured_vrm1_color31,
    write_demo_textured_vrm1_color31_and_color32, write_demo_textured_vrm1_color31_vec3,
    write_demo_textured_vrm1_color32, write_demo_textured_vrm1_color32_and_color33,
    write_demo_textured_vrm1_color32_vec3, write_demo_textured_vrm1_color33,
    write_demo_textured_vrm1_color33_and_color34, write_demo_textured_vrm1_color33_vec3,
    write_demo_textured_vrm1_color34, write_demo_textured_vrm1_color34_and_color35,
    write_demo_textured_vrm1_color34_vec3, write_demo_textured_vrm1_color35,
    write_demo_textured_vrm1_color35_and_color36, write_demo_textured_vrm1_color35_vec3,
    write_demo_textured_vrm1_color36, write_demo_textured_vrm1_color36_and_color37,
    write_demo_textured_vrm1_color36_vec3, write_demo_textured_vrm1_color37,
    write_demo_textured_vrm1_color37_vec3, write_demo_textured_vrm1_color3_and_color4,
    write_demo_textured_vrm1_color3_vec3, write_demo_textured_vrm1_color4,
    write_demo_textured_vrm1_color4_and_color5, write_demo_textured_vrm1_color4_vec3,
    write_demo_textured_vrm1_color5, write_demo_textured_vrm1_color5_and_color6,
    write_demo_textured_vrm1_color5_vec3, write_demo_textured_vrm1_color6,
    write_demo_textured_vrm1_color6_and_color7, write_demo_textured_vrm1_color6_vec3,
    write_demo_textured_vrm1_color7, write_demo_textured_vrm1_color7_and_color8,
    write_demo_textured_vrm1_color7_vec3, write_demo_textured_vrm1_color8,
    write_demo_textured_vrm1_color8_and_color9, write_demo_textured_vrm1_color8_vec3,
    write_demo_textured_vrm1_color9, write_demo_textured_vrm1_color9_and_color10,
    write_demo_textured_vrm1_color9_vec3, write_demo_textured_vrm1_constraint_aim,
    write_demo_textured_vrm1_constraint_omitted, write_demo_textured_vrm1_constraint_roll,
    write_demo_textured_vrm1_constraint_rotation,
    write_demo_textured_vrm1_constraint_rotation_zero, write_demo_textured_vrm1_cull,
    write_demo_textured_vrm1_cull_double_sided, write_demo_textured_vrm1_cull_front,
    write_demo_textured_vrm1_cutoff, write_demo_textured_vrm1_cutoff_leftover,
    write_demo_textured_vrm1_cutoff_mask, write_demo_textured_vrm1_cutoff_shadow_mask,
    write_demo_textured_vrm1_emission, write_demo_textured_vrm1_emission_multiply,
    write_demo_textured_vrm1_emission_multiply_zero, write_demo_textured_vrm1_first_person,
    write_demo_textured_vrm1_first_person_auto, write_demo_textured_vrm1_first_person_first_only,
    write_demo_textured_vrm1_first_person_leftover, write_demo_textured_vrm1_first_person_offset,
    write_demo_textured_vrm1_first_person_offset_leftover,
    write_demo_textured_vrm1_first_person_offset_omitted,
    write_demo_textured_vrm1_first_person_third_only, write_demo_textured_vrm1_gi,
    write_demo_textured_vrm1_gi_zero, write_demo_textured_vrm1_light_color_attenuation,
    write_demo_textured_vrm1_light_color_attenuation_full, write_demo_textured_vrm1_look,
    write_demo_textured_vrm1_look_range, write_demo_textured_vrm1_look_range_bone,
    write_demo_textured_vrm1_look_range_bone_omitted, write_demo_textured_vrm1_look_range_leftover,
    write_demo_textured_vrm1_look_range_omitted, write_demo_textured_vrm1_look_range_zero,
    write_demo_textured_vrm1_matcap, write_demo_textured_vrm1_matcap_texture,
    write_demo_textured_vrm1_matcap_texture_zero, write_demo_textured_vrm1_material,
    write_demo_textured_vrm1_metallic_roughness,
    write_demo_textured_vrm1_metallic_roughness_factors,
    write_demo_textured_vrm1_metallic_roughness_factors_rough,
    write_demo_textured_vrm1_metallic_roughness_leftover,
    write_demo_textured_vrm1_metallic_roughness_omitted,
    write_demo_textured_vrm1_metallic_roughness_rough, write_demo_textured_vrm1_normal,
    write_demo_textured_vrm1_normal_map, write_demo_textured_vrm1_normal_map_omitted,
    write_demo_textured_vrm1_normal_map_zero, write_demo_textured_vrm1_occlusion,
    write_demo_textured_vrm1_occlusion_leftover, write_demo_textured_vrm1_occlusion_omitted,
    write_demo_textured_vrm1_occlusion_white, write_demo_textured_vrm1_occlusion_zero,
    write_demo_textured_vrm1_outline, write_demo_textured_vrm1_outline_color_mode,
    write_demo_textured_vrm1_outline_color_mode_mixed,
    write_demo_textured_vrm1_outline_lighting_mix,
    write_demo_textured_vrm1_outline_lighting_mix_full,
    write_demo_textured_vrm1_outline_lighting_mix_zero,
    write_demo_textured_vrm1_outline_scaled_max_distance,
    write_demo_textured_vrm1_outline_scaled_max_distance_near,
    write_demo_textured_vrm1_outline_width, write_demo_textured_vrm1_outline_width_multiply,
    write_demo_textured_vrm1_outline_width_multiply_zero,
    write_demo_textured_vrm1_outline_width_thick, write_demo_textured_vrm1_override,
    write_demo_textured_vrm1_receive_shadow, write_demo_textured_vrm1_receive_shadow_multiply_zero,
    write_demo_textured_vrm1_receive_shadow_zero, write_demo_textured_vrm1_render_queue,
    write_demo_textured_vrm1_render_queue_later, write_demo_textured_vrm1_render_queue_leftover,
    write_demo_textured_vrm1_render_queue_zero, write_demo_textured_vrm1_rim,
    write_demo_textured_vrm1_rim_lighting_mix, write_demo_textured_vrm1_rim_lighting_mix_full,
    write_demo_textured_vrm1_rim_lighting_mix_zero, write_demo_textured_vrm1_rim_multiply,
    write_demo_textured_vrm1_rim_multiply_zero, write_demo_textured_vrm1_rim_shape,
    write_demo_textured_vrm1_rim_shape_lifted, write_demo_textured_vrm1_rim_shape_sharp,
    write_demo_textured_vrm1_sampler_clamp, write_demo_textured_vrm1_sampler_omitted,
    write_demo_textured_vrm1_shade, write_demo_textured_vrm1_shade_multiply,
    write_demo_textured_vrm1_shade_multiply_zero, write_demo_textured_vrm1_shading,
    write_demo_textured_vrm1_shading_base, write_demo_textured_vrm1_shading_shift_texture,
    write_demo_textured_vrm1_shading_shift_texture_mid,
    write_demo_textured_vrm1_shading_shift_texture_zero, write_demo_textured_vrm1_shading_shifted,
    write_demo_textured_vrm1_skinned, write_demo_textured_vrm1_spring,
    write_demo_textured_vrm1_spring_center, write_demo_textured_vrm1_spring_collider,
    write_demo_textured_vrm1_spring_head, write_demo_textured_vrm1_spring_leftover,
    write_demo_textured_vrm1_spring_omitted, write_demo_textured_vrm1_texcoord,
    write_demo_textured_vrm1_texcoord_eight, write_demo_textured_vrm1_texcoord_eleven,
    write_demo_textured_vrm1_texcoord_fifteen, write_demo_textured_vrm1_texcoord_five,
    write_demo_textured_vrm1_texcoord_four, write_demo_textured_vrm1_texcoord_fourteen,
    write_demo_textured_vrm1_texcoord_leftover, write_demo_textured_vrm1_texcoord_missing,
    write_demo_textured_vrm1_texcoord_missing_eight,
    write_demo_textured_vrm1_texcoord_missing_eleven,
    write_demo_textured_vrm1_texcoord_missing_fifteen,
    write_demo_textured_vrm1_texcoord_missing_five, write_demo_textured_vrm1_texcoord_missing_four,
    write_demo_textured_vrm1_texcoord_missing_fourteen,
    write_demo_textured_vrm1_texcoord_missing_nine,
    write_demo_textured_vrm1_texcoord_missing_seven, write_demo_textured_vrm1_texcoord_missing_six,
    write_demo_textured_vrm1_texcoord_missing_ten,
    write_demo_textured_vrm1_texcoord_missing_thirteen,
    write_demo_textured_vrm1_texcoord_missing_three,
    write_demo_textured_vrm1_texcoord_missing_twelve,
    write_demo_textured_vrm1_texcoord_missing_two, write_demo_textured_vrm1_texcoord_nine,
    write_demo_textured_vrm1_texcoord_omitted, write_demo_textured_vrm1_texcoord_override,
    write_demo_textured_vrm1_texcoord_override_eight,
    write_demo_textured_vrm1_texcoord_override_eleven,
    write_demo_textured_vrm1_texcoord_override_fifteen,
    write_demo_textured_vrm1_texcoord_override_five,
    write_demo_textured_vrm1_texcoord_override_four,
    write_demo_textured_vrm1_texcoord_override_fourteen,
    write_demo_textured_vrm1_texcoord_override_nine,
    write_demo_textured_vrm1_texcoord_override_seven,
    write_demo_textured_vrm1_texcoord_override_six, write_demo_textured_vrm1_texcoord_override_ten,
    write_demo_textured_vrm1_texcoord_override_thirteen,
    write_demo_textured_vrm1_texcoord_override_three,
    write_demo_textured_vrm1_texcoord_override_twelve,
    write_demo_textured_vrm1_texcoord_override_two, write_demo_textured_vrm1_texcoord_secondary,
    write_demo_textured_vrm1_texcoord_secondary_eight,
    write_demo_textured_vrm1_texcoord_secondary_eleven,
    write_demo_textured_vrm1_texcoord_secondary_fifteen,
    write_demo_textured_vrm1_texcoord_secondary_five,
    write_demo_textured_vrm1_texcoord_secondary_four,
    write_demo_textured_vrm1_texcoord_secondary_fourteen,
    write_demo_textured_vrm1_texcoord_secondary_nine,
    write_demo_textured_vrm1_texcoord_secondary_seven,
    write_demo_textured_vrm1_texcoord_secondary_six,
    write_demo_textured_vrm1_texcoord_secondary_ten,
    write_demo_textured_vrm1_texcoord_secondary_thirteen,
    write_demo_textured_vrm1_texcoord_secondary_three,
    write_demo_textured_vrm1_texcoord_secondary_twelve,
    write_demo_textured_vrm1_texcoord_secondary_two, write_demo_textured_vrm1_texcoord_seven,
    write_demo_textured_vrm1_texcoord_six, write_demo_textured_vrm1_texcoord_sixteen,
    write_demo_textured_vrm1_texcoord_ten, write_demo_textured_vrm1_texcoord_thirteen,
    write_demo_textured_vrm1_texcoord_three, write_demo_textured_vrm1_texcoord_twelve,
    write_demo_textured_vrm1_texcoord_two, write_demo_textured_vrm1_texcoord_zero,
    write_demo_textured_vrm1_texture_transform,
    write_demo_textured_vrm1_texture_transform_identity,
    write_demo_textured_vrm1_texture_transform_leftover,
    write_demo_textured_vrm1_texture_transform_omitted,
    write_demo_textured_vrm1_texture_transform_rotate,
    write_demo_textured_vrm1_texture_transform_secondary, write_demo_textured_vrm1_unlit,
    write_demo_textured_vrm1_unlit_leftover, write_demo_textured_vrm1_unlit_omitted,
    write_demo_textured_vrm1_uv, write_demo_textured_vrm1_uv_animation,
    write_demo_textured_vrm1_uv_animation_masked_zero,
    write_demo_textured_vrm1_uv_animation_rotation, write_demo_textured_vrm1_uv_animation_scroll_y,
    write_demo_textured_vrm_binary, write_demo_textured_vrm_blend,
    write_demo_textured_vrm_blend_opaque, write_demo_textured_vrm_blend_shadow_transparent,
    write_demo_textured_vrm_blend_shadow_zwrite, write_demo_textured_vrm_blend_transparent,
    write_demo_textured_vrm_blend_zwrite, write_demo_textured_vrm_color0,
    write_demo_textured_vrm_color0_and_color1, write_demo_textured_vrm_color0_leftover,
    write_demo_textured_vrm_color0_omitted, write_demo_textured_vrm_color0_vec3,
    write_demo_textured_vrm_color0_white, write_demo_textured_vrm_color1,
    write_demo_textured_vrm_color10, write_demo_textured_vrm_color10_and_color11,
    write_demo_textured_vrm_color10_vec3, write_demo_textured_vrm_color11,
    write_demo_textured_vrm_color11_and_color12, write_demo_textured_vrm_color11_vec3,
    write_demo_textured_vrm_color12, write_demo_textured_vrm_color12_and_color13,
    write_demo_textured_vrm_color12_vec3, write_demo_textured_vrm_color13,
    write_demo_textured_vrm_color13_and_color14, write_demo_textured_vrm_color13_vec3,
    write_demo_textured_vrm_color14, write_demo_textured_vrm_color14_and_color15,
    write_demo_textured_vrm_color14_vec3, write_demo_textured_vrm_color15,
    write_demo_textured_vrm_color15_and_color16, write_demo_textured_vrm_color15_vec3,
    write_demo_textured_vrm_color16, write_demo_textured_vrm_color16_and_color17,
    write_demo_textured_vrm_color16_vec3, write_demo_textured_vrm_color17,
    write_demo_textured_vrm_color17_and_color18, write_demo_textured_vrm_color17_vec3,
    write_demo_textured_vrm_color18, write_demo_textured_vrm_color18_and_color19,
    write_demo_textured_vrm_color18_vec3, write_demo_textured_vrm_color19,
    write_demo_textured_vrm_color19_and_color20, write_demo_textured_vrm_color19_vec3,
    write_demo_textured_vrm_color1_and_color2, write_demo_textured_vrm_color1_vec3,
    write_demo_textured_vrm_color2, write_demo_textured_vrm_color20,
    write_demo_textured_vrm_color20_and_color21, write_demo_textured_vrm_color20_vec3,
    write_demo_textured_vrm_color21, write_demo_textured_vrm_color21_and_color22,
    write_demo_textured_vrm_color21_vec3, write_demo_textured_vrm_color22,
    write_demo_textured_vrm_color22_and_color23, write_demo_textured_vrm_color22_vec3,
    write_demo_textured_vrm_color23, write_demo_textured_vrm_color23_and_color24,
    write_demo_textured_vrm_color23_vec3, write_demo_textured_vrm_color24,
    write_demo_textured_vrm_color24_and_color25, write_demo_textured_vrm_color24_vec3,
    write_demo_textured_vrm_color25, write_demo_textured_vrm_color25_and_color26,
    write_demo_textured_vrm_color25_vec3, write_demo_textured_vrm_color26,
    write_demo_textured_vrm_color26_and_color27, write_demo_textured_vrm_color26_vec3,
    write_demo_textured_vrm_color27, write_demo_textured_vrm_color27_and_color28,
    write_demo_textured_vrm_color27_vec3, write_demo_textured_vrm_color28,
    write_demo_textured_vrm_color28_and_color29, write_demo_textured_vrm_color28_vec3,
    write_demo_textured_vrm_color29, write_demo_textured_vrm_color29_and_color30,
    write_demo_textured_vrm_color29_vec3, write_demo_textured_vrm_color2_and_color3,
    write_demo_textured_vrm_color2_vec3, write_demo_textured_vrm_color3,
    write_demo_textured_vrm_color30, write_demo_textured_vrm_color30_and_color31,
    write_demo_textured_vrm_color30_vec3, write_demo_textured_vrm_color31,
    write_demo_textured_vrm_color31_and_color32, write_demo_textured_vrm_color31_vec3,
    write_demo_textured_vrm_color32, write_demo_textured_vrm_color32_and_color33,
    write_demo_textured_vrm_color32_vec3, write_demo_textured_vrm_color33,
    write_demo_textured_vrm_color33_and_color34, write_demo_textured_vrm_color33_vec3,
    write_demo_textured_vrm_color34, write_demo_textured_vrm_color34_and_color35,
    write_demo_textured_vrm_color34_vec3, write_demo_textured_vrm_color35,
    write_demo_textured_vrm_color35_and_color36, write_demo_textured_vrm_color35_vec3,
    write_demo_textured_vrm_color36, write_demo_textured_vrm_color36_and_color37,
    write_demo_textured_vrm_color36_vec3, write_demo_textured_vrm_color37,
    write_demo_textured_vrm_color37_vec3, write_demo_textured_vrm_color3_and_color4,
    write_demo_textured_vrm_color3_vec3, write_demo_textured_vrm_color4,
    write_demo_textured_vrm_color4_and_color5, write_demo_textured_vrm_color4_vec3,
    write_demo_textured_vrm_color5, write_demo_textured_vrm_color5_and_color6,
    write_demo_textured_vrm_color5_vec3, write_demo_textured_vrm_color6,
    write_demo_textured_vrm_color6_and_color7, write_demo_textured_vrm_color6_vec3,
    write_demo_textured_vrm_color7, write_demo_textured_vrm_color7_and_color8,
    write_demo_textured_vrm_color7_vec3, write_demo_textured_vrm_color8,
    write_demo_textured_vrm_color8_and_color9, write_demo_textured_vrm_color8_vec3,
    write_demo_textured_vrm_color9, write_demo_textured_vrm_color9_and_color10,
    write_demo_textured_vrm_color9_vec3, write_demo_textured_vrm_constraint_leftover,
    write_demo_textured_vrm_cull, write_demo_textured_vrm_cull_back,
    write_demo_textured_vrm_cull_front, write_demo_textured_vrm_cull_off,
    write_demo_textured_vrm_cutoff, write_demo_textured_vrm_cutoff_cutout,
    write_demo_textured_vrm_cutoff_cutout_to_transparent, write_demo_textured_vrm_cutoff_opaque,
    write_demo_textured_vrm_cutoff_opaque_to_cutout, write_demo_textured_vrm_cutoff_shadow_cutout,
    write_demo_textured_vrm_cutoff_shadow_opaque, write_demo_textured_vrm_cutoff_zero,
    write_demo_textured_vrm_emission, write_demo_textured_vrm_emission_multiply,
    write_demo_textured_vrm_emission_multiply_zero, write_demo_textured_vrm_first_person,
    write_demo_textured_vrm_first_person_auto, write_demo_textured_vrm_first_person_first_only,
    write_demo_textured_vrm_first_person_offset,
    write_demo_textured_vrm_first_person_offset_leftover,
    write_demo_textured_vrm_first_person_offset_omitted,
    write_demo_textured_vrm_first_person_offset_z, write_demo_textured_vrm_first_person_third_only,
    write_demo_textured_vrm_gi, write_demo_textured_vrm_gi_full,
    write_demo_textured_vrm_light_color_attenuation,
    write_demo_textured_vrm_light_color_attenuation_full,
    write_demo_textured_vrm_light_color_attenuation_zero, write_demo_textured_vrm_look,
    write_demo_textured_vrm_look_range, write_demo_textured_vrm_look_range_leftover,
    write_demo_textured_vrm_look_range_omitted, write_demo_textured_vrm_matcap,
    write_demo_textured_vrm_matcap_texture, write_demo_textured_vrm_matcap_texture_zero,
    write_demo_textured_vrm_material, write_demo_textured_vrm_metallic_roughness,
    write_demo_textured_vrm_metallic_roughness_factors,
    write_demo_textured_vrm_metallic_roughness_factors_rough,
    write_demo_textured_vrm_metallic_roughness_leftover,
    write_demo_textured_vrm_metallic_roughness_omitted,
    write_demo_textured_vrm_metallic_roughness_rough, write_demo_textured_vrm_normal,
    write_demo_textured_vrm_normal_map, write_demo_textured_vrm_normal_map_full,
    write_demo_textured_vrm_occlusion, write_demo_textured_vrm_occlusion_leftover,
    write_demo_textured_vrm_occlusion_omitted, write_demo_textured_vrm_occlusion_white,
    write_demo_textured_vrm_occlusion_zero, write_demo_textured_vrm_outline,
    write_demo_textured_vrm_outline_color_mode,
    write_demo_textured_vrm_outline_color_mode_fixed_mix,
    write_demo_textured_vrm_outline_color_mode_mix,
    write_demo_textured_vrm_outline_color_mode_mixed, write_demo_textured_vrm_outline_lighting_mix,
    write_demo_textured_vrm_outline_lighting_mix_full,
    write_demo_textured_vrm_outline_scaled_max_distance,
    write_demo_textured_vrm_outline_scaled_max_distance_far,
    write_demo_textured_vrm_outline_scaled_max_distance_near,
    write_demo_textured_vrm_outline_scaled_max_distance_world,
    write_demo_textured_vrm_outline_scaled_max_distance_world_near,
    write_demo_textured_vrm_outline_width, write_demo_textured_vrm_outline_width_multiply,
    write_demo_textured_vrm_outline_width_multiply_zero, write_demo_textured_vrm_receive_shadow,
    write_demo_textured_vrm_receive_shadow_full, write_demo_textured_vrm_receive_shadow_multiply,
    write_demo_textured_vrm_receive_shadow_multiply_zero, write_demo_textured_vrm_render_queue,
    write_demo_textured_vrm_render_queue_default, write_demo_textured_vrm_render_queue_later,
    write_demo_textured_vrm_rim, write_demo_textured_vrm_rim_lighting_mix,
    write_demo_textured_vrm_rim_lighting_mix_full, write_demo_textured_vrm_rim_multiply,
    write_demo_textured_vrm_rim_multiply_zero, write_demo_textured_vrm_rim_shape,
    write_demo_textured_vrm_rim_shape_lifted, write_demo_textured_vrm_rim_shape_sharp,
    write_demo_textured_vrm_sampler_clamp, write_demo_textured_vrm_sampler_linear,
    write_demo_textured_vrm_sampler_mirror, write_demo_textured_vrm_sampler_nearest,
    write_demo_textured_vrm_sampler_omitted, write_demo_textured_vrm_sampler_repeat,
    write_demo_textured_vrm_shade, write_demo_textured_vrm_shade_multiply,
    write_demo_textured_vrm_shade_multiply_zero, write_demo_textured_vrm_shading,
    write_demo_textured_vrm_shading_base, write_demo_textured_vrm_shading_shift_texture,
    write_demo_textured_vrm_shading_shift_texture_mid,
    write_demo_textured_vrm_shading_shift_texture_zero, write_demo_textured_vrm_shading_shifted,
    write_demo_textured_vrm_skinned, write_demo_textured_vrm_spring,
    write_demo_textured_vrm_spring_branch, write_demo_textured_vrm_spring_center,
    write_demo_textured_vrm_spring_collider, write_demo_textured_vrm_spring_head,
    write_demo_textured_vrm_spring_omitted, write_demo_textured_vrm_texcoord,
    write_demo_textured_vrm_texcoord_eight, write_demo_textured_vrm_texcoord_eleven,
    write_demo_textured_vrm_texcoord_fifteen, write_demo_textured_vrm_texcoord_five,
    write_demo_textured_vrm_texcoord_four, write_demo_textured_vrm_texcoord_fourteen,
    write_demo_textured_vrm_texcoord_leftover, write_demo_textured_vrm_texcoord_missing,
    write_demo_textured_vrm_texcoord_missing_eight,
    write_demo_textured_vrm_texcoord_missing_eleven,
    write_demo_textured_vrm_texcoord_missing_fifteen,
    write_demo_textured_vrm_texcoord_missing_five, write_demo_textured_vrm_texcoord_missing_four,
    write_demo_textured_vrm_texcoord_missing_fourteen,
    write_demo_textured_vrm_texcoord_missing_nine, write_demo_textured_vrm_texcoord_missing_seven,
    write_demo_textured_vrm_texcoord_missing_six, write_demo_textured_vrm_texcoord_missing_ten,
    write_demo_textured_vrm_texcoord_missing_thirteen,
    write_demo_textured_vrm_texcoord_missing_three,
    write_demo_textured_vrm_texcoord_missing_twelve, write_demo_textured_vrm_texcoord_missing_two,
    write_demo_textured_vrm_texcoord_nine, write_demo_textured_vrm_texcoord_omitted,
    write_demo_textured_vrm_texcoord_override, write_demo_textured_vrm_texcoord_override_eight,
    write_demo_textured_vrm_texcoord_override_eleven,
    write_demo_textured_vrm_texcoord_override_fifteen,
    write_demo_textured_vrm_texcoord_override_five, write_demo_textured_vrm_texcoord_override_four,
    write_demo_textured_vrm_texcoord_override_fourteen,
    write_demo_textured_vrm_texcoord_override_nine,
    write_demo_textured_vrm_texcoord_override_seven, write_demo_textured_vrm_texcoord_override_six,
    write_demo_textured_vrm_texcoord_override_ten,
    write_demo_textured_vrm_texcoord_override_thirteen,
    write_demo_textured_vrm_texcoord_override_three,
    write_demo_textured_vrm_texcoord_override_twelve,
    write_demo_textured_vrm_texcoord_override_two, write_demo_textured_vrm_texcoord_secondary,
    write_demo_textured_vrm_texcoord_secondary_eight,
    write_demo_textured_vrm_texcoord_secondary_eleven,
    write_demo_textured_vrm_texcoord_secondary_fifteen,
    write_demo_textured_vrm_texcoord_secondary_five,
    write_demo_textured_vrm_texcoord_secondary_four,
    write_demo_textured_vrm_texcoord_secondary_fourteen,
    write_demo_textured_vrm_texcoord_secondary_nine,
    write_demo_textured_vrm_texcoord_secondary_seven,
    write_demo_textured_vrm_texcoord_secondary_six, write_demo_textured_vrm_texcoord_secondary_ten,
    write_demo_textured_vrm_texcoord_secondary_thirteen,
    write_demo_textured_vrm_texcoord_secondary_three,
    write_demo_textured_vrm_texcoord_secondary_twelve,
    write_demo_textured_vrm_texcoord_secondary_two, write_demo_textured_vrm_texcoord_seven,
    write_demo_textured_vrm_texcoord_six, write_demo_textured_vrm_texcoord_sixteen,
    write_demo_textured_vrm_texcoord_ten, write_demo_textured_vrm_texcoord_thirteen,
    write_demo_textured_vrm_texcoord_three, write_demo_textured_vrm_texcoord_twelve,
    write_demo_textured_vrm_texcoord_two, write_demo_textured_vrm_texcoord_zero,
    write_demo_textured_vrm_texture_transform, write_demo_textured_vrm_texture_transform_identity,
    write_demo_textured_vrm_texture_transform_leftover,
    write_demo_textured_vrm_texture_transform_omitted,
    write_demo_textured_vrm_texture_transform_rotate,
    write_demo_textured_vrm_texture_transform_secondary, write_demo_textured_vrm_unlit,
    write_demo_textured_vrm_unlit_leftover, write_demo_textured_vrm_unlit_omitted,
    write_demo_textured_vrm_uv, write_demo_textured_vrm_uv_animation,
    write_demo_textured_vrm_uv_animation_masked_zero,
    write_demo_textured_vrm_uv_animation_rotation, write_demo_textured_vrm_uv_animation_scroll_y,
    BlendMode, ConstraintKind, CullMode, FirstPersonFlag, LookAtRangeMap, LookAtType,
    MaterialBlend, MaterialCull, MaterialCutoff, MaterialOutlineColorMode,
    MaterialOutlineLightingMix, MaterialRenderQueue, MaterialTextureTransform, OutlineColorMode,
    OutlineWidthMode, PuppetRenderer, RenderKind, RollAxis, SpringSim, TextureFilter, TextureWrap,
    ViewMode, DEFAULT_HEIGHT, DEFAULT_WIDTH,
};

fn fixture_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-{name}.vrm"));
    write_demo_textured_vrm(&path).unwrap();
    path
}

fn fixture_vrm1_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-vrm1-{name}.vrm"));
    write_demo_textured_vrm1(&path).unwrap();
    path
}

fn fixture_look_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-look-{name}.vrm"));
    write_demo_textured_vrm_look(&path).unwrap();
    path
}

fn fixture_vrm1_look_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-vrm1-look-{name}.vrm"));
    write_demo_textured_vrm1_look(&path).unwrap();
    path
}

fn fixture_look_range_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-look-range-{name}.vrm"));
    write_demo_textured_vrm_look_range(&path).unwrap();
    path
}

fn fixture_look_range_omitted_path(name: &str) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("upap-demo-textured-look-range-omitted-{name}.vrm"));
    write_demo_textured_vrm_look_range_omitted(&path).unwrap();
    path
}

fn fixture_look_range_leftover_path(name: &str) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("upap-demo-textured-look-range-leftover-{name}.vrm"));
    write_demo_textured_vrm_look_range_leftover(&path).unwrap();
    path
}

fn fixture_vrm1_look_range_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-vrm1-look-range-{name}.vrm"));
    write_demo_textured_vrm1_look_range(&path).unwrap();
    path
}

fn fixture_vrm1_look_range_zero_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-look-range-zero-{name}.vrm"
    ));
    write_demo_textured_vrm1_look_range_zero(&path).unwrap();
    path
}

fn fixture_vrm1_look_range_omitted_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-look-range-omitted-{name}.vrm"
    ));
    write_demo_textured_vrm1_look_range_omitted(&path).unwrap();
    path
}

fn fixture_vrm1_look_range_bone_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-look-range-bone-{name}.vrm"
    ));
    write_demo_textured_vrm1_look_range_bone(&path).unwrap();
    path
}

fn fixture_vrm1_look_range_bone_omitted_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-look-range-bone-omitted-{name}.vrm"
    ));
    write_demo_textured_vrm1_look_range_bone_omitted(&path).unwrap();
    path
}

fn fixture_vrm1_look_range_leftover_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-look-range-leftover-{name}.vrm"
    ));
    write_demo_textured_vrm1_look_range_leftover(&path).unwrap();
    path
}

fn fixture_skinned_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-skinned-{name}.vrm"));
    write_demo_textured_vrm_skinned(&path).unwrap();
    path
}

fn fixture_vrm1_skinned_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-vrm1-skinned-{name}.vrm"));
    write_demo_textured_vrm1_skinned(&path).unwrap();
    path
}

fn fixture_material_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-material-{name}.vrm"));
    write_demo_textured_vrm_material(&path).unwrap();
    path
}

fn fixture_vrm1_material_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-vrm1-material-{name}.vrm"));
    write_demo_textured_vrm1_material(&path).unwrap();
    path
}

fn fixture_uv_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-uv-{name}.vrm"));
    write_demo_textured_vrm_uv(&path).unwrap();
    path
}

fn fixture_vrm1_uv_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-vrm1-uv-{name}.vrm"));
    write_demo_textured_vrm1_uv(&path).unwrap();
    path
}

fn fixture_emission_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-emission-{name}.vrm"));
    write_demo_textured_vrm_emission(&path).unwrap();
    path
}

fn fixture_vrm1_emission_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-vrm1-emission-{name}.vrm"));
    write_demo_textured_vrm1_emission(&path).unwrap();
    path
}

fn fixture_shade_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-shade-{name}.vrm"));
    write_demo_textured_vrm_shade(&path).unwrap();
    path
}

fn fixture_vrm1_shade_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-vrm1-shade-{name}.vrm"));
    write_demo_textured_vrm1_shade(&path).unwrap();
    path
}

fn fixture_rim_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-rim-{name}.vrm"));
    write_demo_textured_vrm_rim(&path).unwrap();
    path
}

fn fixture_vrm1_rim_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-vrm1-rim-{name}.vrm"));
    write_demo_textured_vrm1_rim(&path).unwrap();
    path
}

fn fixture_rim_shape_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-rim-shape-{name}.vrm"));
    write_demo_textured_vrm_rim_shape(&path).unwrap();
    path
}

fn fixture_rim_shape_sharp_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-rim-shape-sharp-{name}.vrm"));
    write_demo_textured_vrm_rim_shape_sharp(&path).unwrap();
    path
}

fn fixture_rim_shape_lifted_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-rim-shape-lifted-{name}.vrm"));
    write_demo_textured_vrm_rim_shape_lifted(&path).unwrap();
    path
}

fn fixture_vrm1_rim_shape_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-vrm1-rim-shape-{name}.vrm"));
    write_demo_textured_vrm1_rim_shape(&path).unwrap();
    path
}

fn fixture_vrm1_rim_shape_sharp_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-rim-shape-sharp-{name}.vrm"
    ));
    write_demo_textured_vrm1_rim_shape_sharp(&path).unwrap();
    path
}

fn fixture_vrm1_rim_shape_lifted_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-rim-shape-lifted-{name}.vrm"
    ));
    write_demo_textured_vrm1_rim_shape_lifted(&path).unwrap();
    path
}

fn fixture_rim_lighting_mix_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-rim-lighting-mix-{name}.vrm"));
    write_demo_textured_vrm_rim_lighting_mix(&path).unwrap();
    path
}

fn fixture_rim_lighting_mix_full_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-rim-lighting-mix-full-{name}.vrm"
    ));
    write_demo_textured_vrm_rim_lighting_mix_full(&path).unwrap();
    path
}

fn fixture_vrm1_rim_lighting_mix_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-rim-lighting-mix-{name}.vrm"
    ));
    write_demo_textured_vrm1_rim_lighting_mix(&path).unwrap();
    path
}

fn fixture_vrm1_rim_lighting_mix_full_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-rim-lighting-mix-full-{name}.vrm"
    ));
    write_demo_textured_vrm1_rim_lighting_mix_full(&path).unwrap();
    path
}

fn fixture_gi_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-gi-{name}.vrm"));
    write_demo_textured_vrm_gi(&path).unwrap();
    path
}

fn fixture_gi_full_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-gi-full-{name}.vrm"));
    write_demo_textured_vrm_gi_full(&path).unwrap();
    path
}

fn fixture_vrm1_gi_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-vrm1-gi-{name}.vrm"));
    write_demo_textured_vrm1_gi(&path).unwrap();
    path
}

fn fixture_vrm1_gi_zero_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-vrm1-gi-zero-{name}.vrm"));
    write_demo_textured_vrm1_gi_zero(&path).unwrap();
    path
}

fn fixture_light_color_attenuation_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-light-color-attenuation-{name}.vrm"
    ));
    write_demo_textured_vrm_light_color_attenuation(&path).unwrap();
    path
}

fn fixture_light_color_attenuation_full_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-light-color-attenuation-full-{name}.vrm"
    ));
    write_demo_textured_vrm_light_color_attenuation_full(&path).unwrap();
    path
}

fn fixture_light_color_attenuation_zero_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-light-color-attenuation-zero-{name}.vrm"
    ));
    write_demo_textured_vrm_light_color_attenuation_zero(&path).unwrap();
    path
}

fn fixture_vrm1_light_color_attenuation_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-light-color-attenuation-{name}.vrm"
    ));
    write_demo_textured_vrm1_light_color_attenuation(&path).unwrap();
    path
}

fn fixture_vrm1_light_color_attenuation_full_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-light-color-attenuation-full-{name}.vrm"
    ));
    write_demo_textured_vrm1_light_color_attenuation_full(&path).unwrap();
    path
}

fn fixture_outline_lighting_mix_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-outline-lighting-mix-{name}.vrm"
    ));
    write_demo_textured_vrm_outline_lighting_mix(&path).unwrap();
    path
}

fn fixture_outline_lighting_mix_full_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-outline-lighting-mix-full-{name}.vrm"
    ));
    write_demo_textured_vrm_outline_lighting_mix_full(&path).unwrap();
    path
}

fn fixture_vrm1_outline_lighting_mix_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-outline-lighting-mix-{name}.vrm"
    ));
    write_demo_textured_vrm1_outline_lighting_mix(&path).unwrap();
    path
}

fn fixture_vrm1_outline_lighting_mix_full_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-outline-lighting-mix-full-{name}.vrm"
    ));
    write_demo_textured_vrm1_outline_lighting_mix_full(&path).unwrap();
    path
}

fn fixture_vrm1_outline_lighting_mix_zero_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-outline-lighting-mix-zero-{name}.vrm"
    ));
    write_demo_textured_vrm1_outline_lighting_mix_zero(&path).unwrap();
    path
}

fn fixture_vrm1_rim_lighting_mix_zero_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-rim-lighting-mix-zero-{name}.vrm"
    ));
    write_demo_textured_vrm1_rim_lighting_mix_zero(&path).unwrap();
    path
}

fn fixture_matcap_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-matcap-{name}.vrm"));
    write_demo_textured_vrm_matcap(&path).unwrap();
    path
}

fn fixture_vrm1_matcap_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-vrm1-matcap-{name}.vrm"));
    write_demo_textured_vrm1_matcap(&path).unwrap();
    path
}

fn fixture_outline_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-outline-{name}.vrm"));
    write_demo_textured_vrm_outline(&path).unwrap();
    path
}

fn fixture_vrm1_outline_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-vrm1-outline-{name}.vrm"));
    write_demo_textured_vrm1_outline(&path).unwrap();
    path
}

fn fixture_outline_width_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-outline-width-{name}.vrm"));
    write_demo_textured_vrm_outline_width(&path).unwrap();
    path
}

fn fixture_vrm1_outline_width_path(name: &str) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("upap-demo-textured-vrm1-outline-width-{name}.vrm"));
    write_demo_textured_vrm1_outline_width(&path).unwrap();
    path
}

fn fixture_vrm1_outline_width_thick_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-outline-width-thick-{name}.vrm"
    ));
    write_demo_textured_vrm1_outline_width_thick(&path).unwrap();
    path
}

fn fixture_outline_width_multiply_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-outline-width-multiply-{name}.vrm"
    ));
    write_demo_textured_vrm_outline_width_multiply(&path).unwrap();
    path
}

fn fixture_outline_width_multiply_zero_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-outline-width-multiply-zero-{name}.vrm"
    ));
    write_demo_textured_vrm_outline_width_multiply_zero(&path).unwrap();
    path
}

fn fixture_vrm1_outline_width_multiply_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-outline-width-multiply-{name}.vrm"
    ));
    write_demo_textured_vrm1_outline_width_multiply(&path).unwrap();
    path
}

fn fixture_vrm1_outline_width_multiply_zero_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-outline-width-multiply-zero-{name}.vrm"
    ));
    write_demo_textured_vrm1_outline_width_multiply_zero(&path).unwrap();
    path
}

fn fixture_outline_color_mode_path(name: &str) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("upap-demo-textured-outline-color-mode-{name}.vrm"));
    write_demo_textured_vrm_outline_color_mode(&path).unwrap();
    path
}

fn fixture_outline_color_mode_mixed_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-outline-color-mode-mixed-{name}.vrm"
    ));
    write_demo_textured_vrm_outline_color_mode_mixed(&path).unwrap();
    path
}

fn fixture_outline_color_mode_fixed_mix_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-outline-color-mode-fixed-mix-{name}.vrm"
    ));
    write_demo_textured_vrm_outline_color_mode_fixed_mix(&path).unwrap();
    path
}

fn fixture_outline_color_mode_mix_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-outline-color-mode-mix-{name}.vrm"
    ));
    write_demo_textured_vrm_outline_color_mode_mix(&path).unwrap();
    path
}

fn fixture_vrm1_outline_color_mode_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-outline-color-mode-{name}.vrm"
    ));
    write_demo_textured_vrm1_outline_color_mode(&path).unwrap();
    path
}

fn fixture_cull_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-cull-{name}.vrm"));
    write_demo_textured_vrm_cull(&path).unwrap();
    path
}

fn fixture_cull_off_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-cull-off-{name}.vrm"));
    write_demo_textured_vrm_cull_off(&path).unwrap();
    path
}

fn fixture_cull_front_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-cull-front-{name}.vrm"));
    write_demo_textured_vrm_cull_front(&path).unwrap();
    path
}

fn fixture_cull_back_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-cull-back-{name}.vrm"));
    write_demo_textured_vrm_cull_back(&path).unwrap();
    path
}

fn fixture_vrm1_cull_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-vrm1-cull-{name}.vrm"));
    write_demo_textured_vrm1_cull(&path).unwrap();
    path
}

fn fixture_vrm1_cull_front_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-vrm1-cull-front-{name}.vrm"));
    write_demo_textured_vrm1_cull_front(&path).unwrap();
    path
}

fn fixture_blend_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-blend-{name}.vrm"));
    write_demo_textured_vrm_blend(&path).unwrap();
    path
}

fn fixture_blend_opaque_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-blend-opaque-{name}.vrm"));
    write_demo_textured_vrm_blend_opaque(&path).unwrap();
    path
}

fn fixture_blend_transparent_path(name: &str) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("upap-demo-textured-blend-transparent-{name}.vrm"));
    write_demo_textured_vrm_blend_transparent(&path).unwrap();
    path
}

fn fixture_blend_zwrite_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-blend-zwrite-{name}.vrm"));
    write_demo_textured_vrm_blend_zwrite(&path).unwrap();
    path
}

fn fixture_blend_shadow_transparent_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-blend-shadow-transparent-{name}.vrm"
    ));
    write_demo_textured_vrm_blend_shadow_transparent(&path).unwrap();
    path
}

fn fixture_blend_shadow_zwrite_path(name: &str) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("upap-demo-textured-blend-shadow-zwrite-{name}.vrm"));
    write_demo_textured_vrm_blend_shadow_zwrite(&path).unwrap();
    path
}

fn fixture_cutoff_opaque_to_cutout_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-cutoff-opaque-to-cutout-{name}.vrm"
    ));
    write_demo_textured_vrm_cutoff_opaque_to_cutout(&path).unwrap();
    path
}

fn fixture_cutoff_cutout_to_transparent_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-cutoff-cutout-to-transparent-{name}.vrm"
    ));
    write_demo_textured_vrm_cutoff_cutout_to_transparent(&path).unwrap();
    path
}

fn fixture_vrm1_blend_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-vrm1-blend-{name}.vrm"));
    write_demo_textured_vrm1_blend(&path).unwrap();
    path
}

fn fixture_vrm1_blend_leftover_path(name: &str) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("upap-demo-textured-vrm1-blend-leftover-{name}.vrm"));
    write_demo_textured_vrm1_blend_leftover(&path).unwrap();
    path
}

fn fixture_vrm1_blend_alpha_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-vrm1-blend-alpha-{name}.vrm"));
    write_demo_textured_vrm1_blend_alpha(&path).unwrap();
    path
}

fn fixture_render_queue_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-render-queue-{name}.vrm"));
    write_demo_textured_vrm_render_queue(&path).unwrap();
    path
}

fn fixture_render_queue_default_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-render-queue-default-{name}.vrm"
    ));
    write_demo_textured_vrm_render_queue_default(&path).unwrap();
    path
}

fn fixture_render_queue_later_path(name: &str) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("upap-demo-textured-render-queue-later-{name}.vrm"));
    write_demo_textured_vrm_render_queue_later(&path).unwrap();
    path
}

fn fixture_vrm1_render_queue_path(name: &str) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("upap-demo-textured-vrm1-render-queue-{name}.vrm"));
    write_demo_textured_vrm1_render_queue(&path).unwrap();
    path
}

fn fixture_vrm1_render_queue_zero_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-render-queue-zero-{name}.vrm"
    ));
    write_demo_textured_vrm1_render_queue_zero(&path).unwrap();
    path
}

fn fixture_vrm1_render_queue_later_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-render-queue-later-{name}.vrm"
    ));
    write_demo_textured_vrm1_render_queue_later(&path).unwrap();
    path
}

fn fixture_vrm1_render_queue_leftover_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-render-queue-leftover-{name}.vrm"
    ));
    write_demo_textured_vrm1_render_queue_leftover(&path).unwrap();
    path
}

fn fixture_first_person_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-first-person-{name}.vrm"));
    write_demo_textured_vrm_first_person(&path).unwrap();
    path
}

fn fixture_first_person_third_only_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-first-person-third-only-{name}.vrm"
    ));
    write_demo_textured_vrm_first_person_third_only(&path).unwrap();
    path
}

fn fixture_first_person_first_only_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-first-person-first-only-{name}.vrm"
    ));
    write_demo_textured_vrm_first_person_first_only(&path).unwrap();
    path
}

fn fixture_first_person_auto_path(name: &str) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("upap-demo-textured-first-person-auto-{name}.vrm"));
    write_demo_textured_vrm_first_person_auto(&path).unwrap();
    path
}

fn fixture_vrm1_first_person_path(name: &str) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("upap-demo-textured-vrm1-first-person-{name}.vrm"));
    write_demo_textured_vrm1_first_person(&path).unwrap();
    path
}

fn fixture_vrm1_first_person_third_only_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-first-person-third-only-{name}.vrm"
    ));
    write_demo_textured_vrm1_first_person_third_only(&path).unwrap();
    path
}

fn fixture_vrm1_first_person_first_only_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-first-person-first-only-{name}.vrm"
    ));
    write_demo_textured_vrm1_first_person_first_only(&path).unwrap();
    path
}

fn fixture_vrm1_first_person_leftover_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-first-person-leftover-{name}.vrm"
    ));
    write_demo_textured_vrm1_first_person_leftover(&path).unwrap();
    path
}

fn fixture_vrm1_first_person_auto_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-first-person-auto-{name}.vrm"
    ));
    write_demo_textured_vrm1_first_person_auto(&path).unwrap();
    path
}

fn fixture_first_person_offset_path(name: &str) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("upap-demo-textured-first-person-offset-{name}.vrm"));
    write_demo_textured_vrm_first_person_offset(&path).unwrap();
    path
}

fn fixture_first_person_offset_omitted_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-first-person-offset-omitted-{name}.vrm"
    ));
    write_demo_textured_vrm_first_person_offset_omitted(&path).unwrap();
    path
}

fn fixture_first_person_offset_leftover_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-first-person-offset-leftover-{name}.vrm"
    ));
    write_demo_textured_vrm_first_person_offset_leftover(&path).unwrap();
    path
}

fn fixture_first_person_offset_z_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-first-person-offset-z-{name}.vrm"
    ));
    write_demo_textured_vrm_first_person_offset_z(&path).unwrap();
    path
}

fn fixture_vrm1_first_person_offset_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-first-person-offset-{name}.vrm"
    ));
    write_demo_textured_vrm1_first_person_offset(&path).unwrap();
    path
}

fn fixture_vrm1_first_person_offset_omitted_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-first-person-offset-omitted-{name}.vrm"
    ));
    write_demo_textured_vrm1_first_person_offset_omitted(&path).unwrap();
    path
}

fn fixture_vrm1_first_person_offset_leftover_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-first-person-offset-leftover-{name}.vrm"
    ));
    write_demo_textured_vrm1_first_person_offset_leftover(&path).unwrap();
    path
}

fn fixture_spring_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-spring-{name}.vrm"));
    write_demo_textured_vrm_spring(&path).unwrap();
    path
}

fn fixture_spring_omitted_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-spring-omitted-{name}.vrm"));
    write_demo_textured_vrm_spring_omitted(&path).unwrap();
    path
}

fn fixture_spring_collider_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-spring-collider-{name}.vrm"));
    write_demo_textured_vrm_spring_collider(&path).unwrap();
    path
}

fn fixture_vrm1_spring_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-vrm1-spring-{name}.vrm"));
    write_demo_textured_vrm1_spring(&path).unwrap();
    path
}

fn fixture_vrm1_spring_omitted_path(name: &str) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("upap-demo-textured-vrm1-spring-omitted-{name}.vrm"));
    write_demo_textured_vrm1_spring_omitted(&path).unwrap();
    path
}

fn fixture_vrm1_spring_leftover_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-spring-leftover-{name}.vrm"
    ));
    write_demo_textured_vrm1_spring_leftover(&path).unwrap();
    path
}

fn fixture_vrm1_spring_collider_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-spring-collider-{name}.vrm"
    ));
    write_demo_textured_vrm1_spring_collider(&path).unwrap();
    path
}

fn fixture_spring_center_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-spring-center-{name}.vrm"));
    write_demo_textured_vrm_spring_center(&path).unwrap();
    path
}

fn fixture_spring_head_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-spring-head-{name}.vrm"));
    write_demo_textured_vrm_spring_head(&path).unwrap();
    path
}

fn fixture_spring_branch_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-spring-branch-{name}.vrm"));
    write_demo_textured_vrm_spring_branch(&path).unwrap();
    path
}

fn fixture_vrm1_spring_center_path(name: &str) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("upap-demo-textured-vrm1-spring-center-{name}.vrm"));
    write_demo_textured_vrm1_spring_center(&path).unwrap();
    path
}

fn fixture_vrm1_spring_head_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-vrm1-spring-head-{name}.vrm"));
    write_demo_textured_vrm1_spring_head(&path).unwrap();
    path
}

fn fixture_vrm1_blend_zwrite_path(name: &str) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("upap-demo-textured-vrm1-blend-zwrite-{name}.vrm"));
    write_demo_textured_vrm1_blend_zwrite(&path).unwrap();
    path
}

fn fixture_cutoff_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-cutoff-{name}.vrm"));
    write_demo_textured_vrm_cutoff(&path).unwrap();
    path
}

fn fixture_cutoff_opaque_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-cutoff-opaque-{name}.vrm"));
    write_demo_textured_vrm_cutoff_opaque(&path).unwrap();
    path
}

fn fixture_cutoff_cutout_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-cutoff-cutout-{name}.vrm"));
    write_demo_textured_vrm_cutoff_cutout(&path).unwrap();
    path
}

fn fixture_cutoff_zero_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-cutoff-zero-{name}.vrm"));
    write_demo_textured_vrm_cutoff_zero(&path).unwrap();
    path
}

fn fixture_vrm1_cutoff_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-vrm1-cutoff-{name}.vrm"));
    write_demo_textured_vrm1_cutoff(&path).unwrap();
    path
}

fn fixture_vrm1_cutoff_leftover_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-cutoff-leftover-{name}.vrm"
    ));
    write_demo_textured_vrm1_cutoff_leftover(&path).unwrap();
    path
}

fn fixture_vrm1_cutoff_mask_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-vrm1-cutoff-mask-{name}.vrm"));
    write_demo_textured_vrm1_cutoff_mask(&path).unwrap();
    path
}

fn fixture_cutoff_shadow_opaque_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-cutoff-shadow-opaque-{name}.vrm"
    ));
    write_demo_textured_vrm_cutoff_shadow_opaque(&path).unwrap();
    path
}

fn fixture_cutoff_shadow_cutout_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-cutoff-shadow-cutout-{name}.vrm"
    ));
    write_demo_textured_vrm_cutoff_shadow_cutout(&path).unwrap();
    path
}

fn fixture_vrm1_cutoff_shadow_mask_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-cutoff-shadow-mask-{name}.vrm"
    ));
    write_demo_textured_vrm1_cutoff_shadow_mask(&path).unwrap();
    path
}

fn fixture_vrm1_cull_double_sided_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-cull-double-sided-{name}.vrm"
    ));
    write_demo_textured_vrm1_cull_double_sided(&path).unwrap();
    path
}

fn fixture_vrm1_outline_color_mode_mixed_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-outline-color-mode-mixed-{name}.vrm"
    ));
    write_demo_textured_vrm1_outline_color_mode_mixed(&path).unwrap();
    path
}

fn fixture_outline_scaled_max_distance_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-outline-scaled-max-distance-{name}.vrm"
    ));
    write_demo_textured_vrm_outline_scaled_max_distance(&path).unwrap();
    path
}

fn fixture_outline_scaled_max_distance_near_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-outline-scaled-max-distance-near-{name}.vrm"
    ));
    write_demo_textured_vrm_outline_scaled_max_distance_near(&path).unwrap();
    path
}

fn fixture_outline_scaled_max_distance_far_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-outline-scaled-max-distance-far-{name}.vrm"
    ));
    write_demo_textured_vrm_outline_scaled_max_distance_far(&path).unwrap();
    path
}

fn fixture_outline_scaled_max_distance_world_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-outline-scaled-max-distance-world-{name}.vrm"
    ));
    write_demo_textured_vrm_outline_scaled_max_distance_world(&path).unwrap();
    path
}

fn fixture_outline_scaled_max_distance_world_near_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-outline-scaled-max-distance-world-near-{name}.vrm"
    ));
    write_demo_textured_vrm_outline_scaled_max_distance_world_near(&path).unwrap();
    path
}

fn fixture_vrm1_outline_scaled_max_distance_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-outline-scaled-max-distance-{name}.vrm"
    ));
    write_demo_textured_vrm1_outline_scaled_max_distance(&path).unwrap();
    path
}

fn fixture_vrm1_outline_scaled_max_distance_near_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-outline-scaled-max-distance-near-{name}.vrm"
    ));
    write_demo_textured_vrm1_outline_scaled_max_distance_near(&path).unwrap();
    path
}

fn fixture_shade_multiply_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-shade-multiply-{name}.vrm"));
    write_demo_textured_vrm_shade_multiply(&path).unwrap();
    path
}

fn fixture_shade_multiply_zero_path(name: &str) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("upap-demo-textured-shade-multiply-zero-{name}.vrm"));
    write_demo_textured_vrm_shade_multiply_zero(&path).unwrap();
    path
}

fn fixture_vrm1_shade_multiply_path(name: &str) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("upap-demo-textured-vrm1-shade-multiply-{name}.vrm"));
    write_demo_textured_vrm1_shade_multiply(&path).unwrap();
    path
}

fn fixture_vrm1_shade_multiply_zero_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-shade-multiply-zero-{name}.vrm"
    ));
    write_demo_textured_vrm1_shade_multiply_zero(&path).unwrap();
    path
}

fn fixture_rim_multiply_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-rim-multiply-{name}.vrm"));
    write_demo_textured_vrm_rim_multiply(&path).unwrap();
    path
}

fn fixture_rim_multiply_zero_path(name: &str) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("upap-demo-textured-rim-multiply-zero-{name}.vrm"));
    write_demo_textured_vrm_rim_multiply_zero(&path).unwrap();
    path
}

fn fixture_vrm1_rim_multiply_path(name: &str) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("upap-demo-textured-vrm1-rim-multiply-{name}.vrm"));
    write_demo_textured_vrm1_rim_multiply(&path).unwrap();
    path
}

fn fixture_vrm1_rim_multiply_zero_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-rim-multiply-zero-{name}.vrm"
    ));
    write_demo_textured_vrm1_rim_multiply_zero(&path).unwrap();
    path
}

fn fixture_matcap_texture_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-matcap-texture-{name}.vrm"));
    write_demo_textured_vrm_matcap_texture(&path).unwrap();
    path
}

fn fixture_matcap_texture_zero_path(name: &str) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("upap-demo-textured-matcap-texture-zero-{name}.vrm"));
    write_demo_textured_vrm_matcap_texture_zero(&path).unwrap();
    path
}

fn fixture_vrm1_matcap_texture_path(name: &str) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("upap-demo-textured-vrm1-matcap-texture-{name}.vrm"));
    write_demo_textured_vrm1_matcap_texture(&path).unwrap();
    path
}

fn fixture_emission_multiply_path(name: &str) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("upap-demo-textured-emission-multiply-{name}.vrm"));
    write_demo_textured_vrm_emission_multiply(&path).unwrap();
    path
}

fn fixture_emission_multiply_zero_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-emission-multiply-zero-{name}.vrm"
    ));
    write_demo_textured_vrm_emission_multiply_zero(&path).unwrap();
    path
}

fn fixture_vrm1_emission_multiply_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-emission-multiply-{name}.vrm"
    ));
    write_demo_textured_vrm1_emission_multiply(&path).unwrap();
    path
}

fn fixture_vrm1_emission_multiply_zero_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-emission-multiply-zero-{name}.vrm"
    ));
    write_demo_textured_vrm1_emission_multiply_zero(&path).unwrap();
    path
}

fn fixture_uv_animation_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-uv-animation-{name}.vrm"));
    write_demo_textured_vrm_uv_animation(&path).unwrap();
    path
}

fn fixture_uv_animation_masked_zero_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-uv-animation-masked-zero-{name}.vrm"
    ));
    write_demo_textured_vrm_uv_animation_masked_zero(&path).unwrap();
    path
}

fn fixture_vrm1_uv_animation_path(name: &str) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("upap-demo-textured-vrm1-uv-animation-{name}.vrm"));
    write_demo_textured_vrm1_uv_animation(&path).unwrap();
    path
}

fn fixture_vrm1_uv_animation_masked_zero_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-uv-animation-masked-zero-{name}.vrm"
    ));
    write_demo_textured_vrm1_uv_animation_masked_zero(&path).unwrap();
    path
}

fn fixture_uv_animation_scroll_y_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-uv-animation-scroll-y-{name}.vrm"
    ));
    write_demo_textured_vrm_uv_animation_scroll_y(&path).unwrap();
    path
}

fn fixture_uv_animation_rotation_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-uv-animation-rotation-{name}.vrm"
    ));
    write_demo_textured_vrm_uv_animation_rotation(&path).unwrap();
    path
}

fn fixture_vrm1_uv_animation_scroll_y_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-uv-animation-scroll-y-{name}.vrm"
    ));
    write_demo_textured_vrm1_uv_animation_scroll_y(&path).unwrap();
    path
}

fn fixture_vrm1_uv_animation_rotation_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-uv-animation-rotation-{name}.vrm"
    ));
    write_demo_textured_vrm1_uv_animation_rotation(&path).unwrap();
    path
}

fn fixture_shading_base_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-shading-base-{name}.vrm"));
    write_demo_textured_vrm_shading_base(&path).unwrap();
    path
}

fn fixture_shading_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-shading-{name}.vrm"));
    write_demo_textured_vrm_shading(&path).unwrap();
    path
}

fn fixture_shading_shifted_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-shading-shifted-{name}.vrm"));
    write_demo_textured_vrm_shading_shifted(&path).unwrap();
    path
}

fn fixture_vrm1_shading_base_path(name: &str) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("upap-demo-textured-vrm1-shading-base-{name}.vrm"));
    write_demo_textured_vrm1_shading_base(&path).unwrap();
    path
}

fn fixture_vrm1_shading_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-vrm1-shading-{name}.vrm"));
    write_demo_textured_vrm1_shading(&path).unwrap();
    path
}

fn fixture_vrm1_shading_shifted_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-shading-shifted-{name}.vrm"
    ));
    write_demo_textured_vrm1_shading_shifted(&path).unwrap();
    path
}

fn fixture_shading_shift_texture_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-shading-shift-texture-{name}.vrm"
    ));
    write_demo_textured_vrm_shading_shift_texture(&path).unwrap();
    path
}

fn fixture_shading_shift_texture_zero_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-shading-shift-texture-zero-{name}.vrm"
    ));
    write_demo_textured_vrm_shading_shift_texture_zero(&path).unwrap();
    path
}

fn fixture_shading_shift_texture_mid_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-shading-shift-texture-mid-{name}.vrm"
    ));
    write_demo_textured_vrm_shading_shift_texture_mid(&path).unwrap();
    path
}

fn fixture_vrm1_shading_shift_texture_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-shading-shift-texture-{name}.vrm"
    ));
    write_demo_textured_vrm1_shading_shift_texture(&path).unwrap();
    path
}

fn fixture_vrm1_shading_shift_texture_zero_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-shading-shift-texture-zero-{name}.vrm"
    ));
    write_demo_textured_vrm1_shading_shift_texture_zero(&path).unwrap();
    path
}

fn fixture_vrm1_shading_shift_texture_mid_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-shading-shift-texture-mid-{name}.vrm"
    ));
    write_demo_textured_vrm1_shading_shift_texture_mid(&path).unwrap();
    path
}

fn fixture_vrm1_matcap_texture_zero_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-matcap-texture-zero-{name}.vrm"
    ));
    write_demo_textured_vrm1_matcap_texture_zero(&path).unwrap();
    path
}

fn fixture_normal_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-normal-{name}.vrm"));
    write_demo_textured_vrm_normal(&path).unwrap();
    path
}

fn fixture_vrm1_normal_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-vrm1-normal-{name}.vrm"));
    write_demo_textured_vrm1_normal(&path).unwrap();
    path
}

fn fixture_normal_map_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-normal-map-{name}.vrm"));
    write_demo_textured_vrm_normal_map(&path).unwrap();
    path
}

fn fixture_normal_map_full_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-normal-map-full-{name}.vrm"));
    write_demo_textured_vrm_normal_map_full(&path).unwrap();
    path
}

fn fixture_vrm1_normal_map_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-vrm1-normal-map-{name}.vrm"));
    write_demo_textured_vrm1_normal_map(&path).unwrap();
    path
}

fn fixture_vrm1_normal_map_omitted_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-normal-map-omitted-{name}.vrm"
    ));
    write_demo_textured_vrm1_normal_map_omitted(&path).unwrap();
    path
}

fn fixture_vrm1_normal_map_zero_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-normal-map-zero-{name}.vrm"
    ));
    write_demo_textured_vrm1_normal_map_zero(&path).unwrap();
    path
}

fn fixture_receive_shadow_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-receive-shadow-{name}.vrm"));
    write_demo_textured_vrm_receive_shadow(&path).unwrap();
    path
}

fn fixture_receive_shadow_full_path(name: &str) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("upap-demo-textured-receive-shadow-full-{name}.vrm"));
    write_demo_textured_vrm_receive_shadow_full(&path).unwrap();
    path
}

fn fixture_vrm1_receive_shadow_path(name: &str) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("upap-demo-textured-vrm1-receive-shadow-{name}.vrm"));
    write_demo_textured_vrm1_receive_shadow(&path).unwrap();
    path
}

fn fixture_vrm1_receive_shadow_zero_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-receive-shadow-zero-{name}.vrm"
    ));
    write_demo_textured_vrm1_receive_shadow_zero(&path).unwrap();
    path
}

fn fixture_receive_shadow_multiply_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-receive-shadow-multiply-{name}.vrm"
    ));
    write_demo_textured_vrm_receive_shadow_multiply(&path).unwrap();
    path
}

fn fixture_receive_shadow_multiply_zero_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-receive-shadow-multiply-zero-{name}.vrm"
    ));
    write_demo_textured_vrm_receive_shadow_multiply_zero(&path).unwrap();
    path
}

fn fixture_vrm1_receive_shadow_multiply_zero_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-receive-shadow-multiply-zero-{name}.vrm"
    ));
    write_demo_textured_vrm1_receive_shadow_multiply_zero(&path).unwrap();
    path
}

fn fixture_binary_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-binary-{name}.vrm"));
    write_demo_textured_vrm_binary(&path).unwrap();
    path
}

fn fixture_vrm1_binary_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-vrm1-binary-{name}.vrm"));
    write_demo_textured_vrm1_binary(&path).unwrap();
    path
}

fn fixture_vrm1_override_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-vrm1-override-{name}.vrm"));
    write_demo_textured_vrm1_override(&path).unwrap();
    path
}

#[test]
fn loads_textured_vrm_meshes_and_blendshapes() {
    let path = fixture_path("load");
    let model = load_model(&path).unwrap();
    assert_eq!(model.primitives.len(), 1);
    assert_eq!(model.textures.len(), 1);
    assert_eq!(model.primitives[0].morphs.len(), 2);
    assert_eq!(model.primitives[0].morphs[0].name, "A");
    assert!(model
        .groups
        .iter()
        .any(|group| group.names.iter().any(|name| name == "A")));
}

#[test]
fn textured_renderer_changes_with_mouth_and_blink() {
    let path = fixture_path("draw");
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    assert!(matches!(
        renderer.kind(),
        RenderKind::Wgpu | RenderKind::CpuMesh
    ));
    let idle = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut speaking = BTreeMap::new();
    speaking.insert("A".into(), 1.0);
    speaking.insert("Head.yaw".into(), 12.0);
    let spoken = renderer.render("vrm", &speaking, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut wink = BTreeMap::new();
    wink.insert("Blink_L".into(), 1.0);
    let winked = renderer.render("vrm", &wink, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(idle.checksum(), spoken.checksum());
    assert_ne!(idle.checksum(), winked.checksum());
    assert!(idle.pixels.iter().any(|pixel| {
        let r = (pixel >> 16) & 0xff;
        let g = (pixel >> 8) & 0xff;
        r > 140 && g > 80 && g < 220
    }));
}

#[test]
fn vrm1_node_binds_and_preset_aliases_drive_the_mesh() {
    let path = fixture_vrm1_path("draw");
    let model = load_model(&path).unwrap();
    assert_eq!(model.primitives[0].mesh_index, 0);
    assert_eq!(model.primitives[0].node_index, 1);
    assert!(model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "aa")
            && group.binds.iter().any(|bind| bind.mesh_index == 0)
    }));
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let idle = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut mapped = BTreeMap::new();
    mapped.insert("A".into(), 1.0);
    mapped.insert("Blink_L".into(), 1.0);
    let spoken = renderer.render("vrm", &mapped, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut preset = BTreeMap::new();
    preset.insert("aa".into(), 1.0);
    let preset_spoken = renderer.render("vrm", &preset, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(idle.checksum(), spoken.checksum());
    assert_ne!(idle.checksum(), preset_spoken.checksum());
}

#[test]
fn vrm_look_blendshapes_follow_gaze() {
    let path = fixture_look_path("draw");
    let model = load_model(&path).unwrap();
    assert!(model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "LookRight")
            && group.binds.iter().any(|bind| bind.morph_index == 2)
    }));
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let idle = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut gaze = BTreeMap::new();
    gaze.insert("LookX".into(), 1.0);
    let looked = renderer.render("vrm", &gaze, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(idle.checksum(), looked.checksum());
}

#[test]
fn vrm1_look_expressions_follow_gaze_aliases() {
    let path = fixture_vrm1_look_path("draw");
    let model = load_model(&path).unwrap();
    assert!(model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "lookRight")
            && group.binds.iter().any(|bind| bind.mesh_index == 0)
    }));
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let idle = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut mapped = BTreeMap::new();
    mapped.insert("LookX".into(), 1.0);
    let looked = renderer.render("vrm", &mapped, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut preset = BTreeMap::new();
    preset.insert("lookRight".into(), 1.0);
    let preset_looked = renderer.render("vrm", &preset, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(idle.checksum(), looked.checksum());
    assert_ne!(idle.checksum(), preset_looked.checksum());
}

#[test]
fn skinned_vrm_head_yaw_and_mouth_change_the_frame() {
    let path = fixture_skinned_path("draw");
    let model = load_model(&path).unwrap();
    assert_eq!(model.skins.len(), 1);
    assert_eq!(model.head.head, Some(1));
    assert!(model.primitives[0].skin.is_some());
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let idle = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut speaking = BTreeMap::new();
    speaking.insert("A".into(), 1.0);
    let spoken = renderer.render("vrm", &speaking, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut turned = BTreeMap::new();
    turned.insert("Head.yaw".into(), 18.0);
    let yawed = renderer.render("vrm", &turned, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(idle.checksum(), spoken.checksum());
    assert_ne!(idle.checksum(), yawed.checksum());
}

#[test]
fn skinned_vrm1_head_bone_drives_textured_playback() {
    let path = fixture_vrm1_skinned_path("draw");
    let model = load_model(&path).unwrap();
    assert_eq!(model.head.head, Some(1));
    assert!(model.primitives[0].skin.is_some());
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let idle = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut mapped = BTreeMap::new();
    mapped.insert("A".into(), 1.0);
    mapped.insert("Head.yaw".into(), -16.0);
    let posed = renderer.render("vrm", &mapped, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut preset = BTreeMap::new();
    preset.insert("aa".into(), 1.0);
    let preset_spoken = renderer.render("vrm", &preset, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(idle.checksum(), posed.checksum());
    assert_ne!(idle.checksum(), preset_spoken.checksum());
}

#[test]
fn vrm_expression_material_color_changes_the_frame() {
    let path = fixture_material_path("draw");
    let model = load_model(&path).unwrap();
    assert!(model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "happy")
            && group
                .material_binds
                .iter()
                .any(|bind| bind.material_index == 0)
    }));
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let idle = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut happy = BTreeMap::new();
    happy.insert("happy".into(), 1.0);
    let smiled = renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut joy = BTreeMap::new();
    joy.insert("joy".into(), 1.0);
    let aliased = renderer.render("vrm", &joy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(idle.checksum(), smiled.checksum());
    assert_ne!(idle.checksum(), aliased.checksum());
}

#[test]
fn vrm1_expression_material_color_changes_the_frame() {
    let path = fixture_vrm1_material_path("draw");
    let model = load_model(&path).unwrap();
    assert!(model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "happy")
            && group
                .material_binds
                .iter()
                .any(|bind| bind.material_index == 0)
    }));
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let idle = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut mapped = BTreeMap::new();
    mapped.insert("happy".into(), 1.0);
    let smiled = renderer.render("vrm", &mapped, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut speaking = BTreeMap::new();
    speaking.insert("A".into(), 1.0);
    let spoken = renderer.render("vrm", &speaking, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(idle.checksum(), smiled.checksum());
    assert_ne!(idle.checksum(), spoken.checksum());
}

#[test]
fn vrm_expression_uv_transform_changes_the_frame() {
    let path = fixture_uv_path("draw");
    let model = load_model(&path).unwrap();
    assert!(model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "happy")
            && group.uv_binds.iter().any(|bind| {
                bind.material_index == 0
                    && (bind.scale[1] - 1.0).abs() < 1e-5
                    && (bind.offset[1] + 0.25).abs() < 1e-5
            })
    }));
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let idle = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut happy = BTreeMap::new();
    happy.insert("happy".into(), 1.0);
    let smiled = renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut joy = BTreeMap::new();
    joy.insert("joy".into(), 1.0);
    let aliased = renderer.render("vrm", &joy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(idle.checksum(), smiled.checksum());
    assert_ne!(idle.checksum(), aliased.checksum());
}

#[test]
fn vrm1_expression_uv_transform_changes_the_frame() {
    let path = fixture_vrm1_uv_path("draw");
    let model = load_model(&path).unwrap();
    assert!(model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "happy")
            && group.uv_binds.iter().any(|bind| {
                bind.material_index == 0
                    && (bind.offset[0] - 0.5).abs() < 1e-5
                    && bind.offset[1].abs() < 1e-5
            })
    }));
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let idle = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut mapped = BTreeMap::new();
    mapped.insert("happy".into(), 1.0);
    let smiled = renderer.render("vrm", &mapped, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut speaking = BTreeMap::new();
    speaking.insert("A".into(), 1.0);
    let spoken = renderer.render("vrm", &speaking, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(idle.checksum(), smiled.checksum());
    assert_ne!(idle.checksum(), spoken.checksum());
}

#[test]
fn vrm_expression_emission_changes_the_frame() {
    let path = fixture_emission_path("draw");
    let model = load_model(&path).unwrap();
    assert!(model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "happy")
            && group
                .emission_binds
                .iter()
                .any(|bind| bind.material_index == 0)
    }));
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let idle = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut happy = BTreeMap::new();
    happy.insert("happy".into(), 1.0);
    let smiled = renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut joy = BTreeMap::new();
    joy.insert("joy".into(), 1.0);
    let aliased = renderer.render("vrm", &joy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(idle.checksum(), smiled.checksum());
    assert_ne!(idle.checksum(), aliased.checksum());
}

#[test]
fn vrm1_expression_emission_changes_the_frame() {
    let path = fixture_vrm1_emission_path("draw");
    let model = load_model(&path).unwrap();
    assert!(model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "happy")
            && group
                .emission_binds
                .iter()
                .any(|bind| bind.material_index == 0)
    }));
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let idle = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut mapped = BTreeMap::new();
    mapped.insert("happy".into(), 1.0);
    let smiled = renderer.render("vrm", &mapped, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut speaking = BTreeMap::new();
    speaking.insert("A".into(), 1.0);
    let spoken = renderer.render("vrm", &speaking, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(idle.checksum(), smiled.checksum());
    assert_ne!(idle.checksum(), spoken.checksum());
}

#[test]
fn vrm_expression_shade_changes_the_frame() {
    let path = fixture_shade_path("draw");
    let model = load_model(&path).unwrap();
    assert!(model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "happy")
            && group
                .shade_binds
                .iter()
                .any(|bind| bind.material_index == 0)
    }));
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let idle = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut happy = BTreeMap::new();
    happy.insert("happy".into(), 1.0);
    let smiled = renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut joy = BTreeMap::new();
    joy.insert("joy".into(), 1.0);
    let aliased = renderer.render("vrm", &joy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(idle.checksum(), smiled.checksum());
    assert_ne!(idle.checksum(), aliased.checksum());
}

#[test]
fn vrm1_expression_shade_changes_the_frame() {
    let path = fixture_vrm1_shade_path("draw");
    let model = load_model(&path).unwrap();
    assert!(model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "happy")
            && group
                .shade_binds
                .iter()
                .any(|bind| bind.material_index == 0)
    }));
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let idle = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut mapped = BTreeMap::new();
    mapped.insert("happy".into(), 1.0);
    let smiled = renderer.render("vrm", &mapped, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut speaking = BTreeMap::new();
    speaking.insert("A".into(), 1.0);
    let spoken = renderer.render("vrm", &speaking, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(idle.checksum(), smiled.checksum());
    assert_ne!(idle.checksum(), spoken.checksum());
}

#[test]
fn vrm_expression_rim_changes_the_frame() {
    let path = fixture_rim_path("draw");
    let model = load_model(&path).unwrap();
    assert!(model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "happy")
            && group.rim_binds.iter().any(|bind| bind.material_index == 0)
    }));
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let idle = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut happy = BTreeMap::new();
    happy.insert("happy".into(), 1.0);
    let smiled = renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut joy = BTreeMap::new();
    joy.insert("joy".into(), 1.0);
    let aliased = renderer.render("vrm", &joy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(idle.checksum(), smiled.checksum());
    assert_ne!(idle.checksum(), aliased.checksum());
}

#[test]
fn vrm1_expression_rim_changes_the_frame() {
    let path = fixture_vrm1_rim_path("draw");
    let model = load_model(&path).unwrap();
    assert!(model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "happy")
            && group.rim_binds.iter().any(|bind| bind.material_index == 0)
    }));
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let idle = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut mapped = BTreeMap::new();
    mapped.insert("happy".into(), 1.0);
    let smiled = renderer.render("vrm", &mapped, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut speaking = BTreeMap::new();
    speaking.insert("A".into(), 1.0);
    let spoken = renderer.render("vrm", &speaking, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(idle.checksum(), smiled.checksum());
    assert_ne!(idle.checksum(), spoken.checksum());
}

#[test]
fn vrm_expression_matcap_changes_the_frame() {
    let path = fixture_matcap_path("draw");
    let model = load_model(&path).unwrap();
    assert!(model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "happy")
            && group
                .matcap_binds
                .iter()
                .any(|bind| bind.material_index == 0)
    }));
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let idle = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut happy = BTreeMap::new();
    happy.insert("happy".into(), 1.0);
    let smiled = renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut joy = BTreeMap::new();
    joy.insert("joy".into(), 1.0);
    let aliased = renderer.render("vrm", &joy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(idle.checksum(), smiled.checksum());
    assert_ne!(idle.checksum(), aliased.checksum());
}

#[test]
fn vrm1_expression_matcap_changes_the_frame() {
    let path = fixture_vrm1_matcap_path("draw");
    let model = load_model(&path).unwrap();
    assert!(model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "happy")
            && group
                .matcap_binds
                .iter()
                .any(|bind| bind.material_index == 0)
    }));
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let idle = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut mapped = BTreeMap::new();
    mapped.insert("happy".into(), 1.0);
    let smiled = renderer.render("vrm", &mapped, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut speaking = BTreeMap::new();
    speaking.insert("A".into(), 1.0);
    let spoken = renderer.render("vrm", &speaking, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(idle.checksum(), smiled.checksum());
    assert_ne!(idle.checksum(), spoken.checksum());
}

#[test]
fn vrm_expression_outline_changes_the_frame() {
    let path = fixture_outline_path("draw");
    let model = load_model(&path).unwrap();
    assert!(model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "happy")
            && group
                .outline_binds
                .iter()
                .any(|bind| bind.material_index == 0)
    }));
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let idle = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut happy = BTreeMap::new();
    happy.insert("happy".into(), 1.0);
    let smiled = renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut joy = BTreeMap::new();
    joy.insert("joy".into(), 1.0);
    let aliased = renderer.render("vrm", &joy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(idle.checksum(), smiled.checksum());
    assert_ne!(idle.checksum(), aliased.checksum());
}

#[test]
fn vrm1_expression_outline_changes_the_frame() {
    let path = fixture_vrm1_outline_path("draw");
    let model = load_model(&path).unwrap();
    assert!(model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "happy")
            && group
                .outline_binds
                .iter()
                .any(|bind| bind.material_index == 0)
    }));
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let idle = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut mapped = BTreeMap::new();
    mapped.insert("happy".into(), 1.0);
    let smiled = renderer.render("vrm", &mapped, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut speaking = BTreeMap::new();
    speaking.insert("A".into(), 1.0);
    let spoken = renderer.render("vrm", &speaking, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(idle.checksum(), smiled.checksum());
    assert_ne!(idle.checksum(), spoken.checksum());
}

#[test]
fn vrm_outline_width_changes_the_frame() {
    let path = fixture_outline_width_path("draw");
    let model = load_model(&path).unwrap();
    assert!(model.material_outline_widths.iter().any(|width| {
        width.mode == OutlineWidthMode::World && (width.factor - 0.02).abs() < 1e-5
    }));
    assert!(model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "happy")
            && group
                .outline_width_binds
                .iter()
                .any(|bind| bind.material_index == 0)
    }));
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let idle = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut happy = BTreeMap::new();
    happy.insert("happy".into(), 1.0);
    let smiled = renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut joy = BTreeMap::new();
    joy.insert("joy".into(), 1.0);
    let aliased = renderer.render("vrm", &joy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(idle.checksum(), smiled.checksum());
    assert_ne!(idle.checksum(), aliased.checksum());
}

#[test]
fn vrm1_outline_width_changes_the_frame() {
    let thin = fixture_vrm1_outline_width_path("draw");
    let thick = fixture_vrm1_outline_width_thick_path("draw");
    let thin_model = load_model(&thin).unwrap();
    let thick_model = load_model(&thick).unwrap();
    assert!(thin_model.material_outline_widths.iter().any(|width| {
        width.mode == OutlineWidthMode::World && (width.factor - 0.02).abs() < 1e-5
    }));
    assert!(thick_model.material_outline_widths.iter().any(|width| {
        width.mode == OutlineWidthMode::World && (width.factor - 0.18).abs() < 1e-5
    }));
    let mut thin_renderer = PuppetRenderer::from_model_path(&thin).unwrap();
    let mut thick_renderer = PuppetRenderer::from_model_path(&thick).unwrap();
    let thin_frame = thin_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let thick_frame = thick_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(thin_frame.checksum(), thick_frame.checksum());
}

#[test]
fn vrm_outline_width_multiply_changes_the_frame() {
    let full = fixture_outline_width_multiply_path("draw");
    let zero = fixture_outline_width_multiply_zero_path("draw");
    let full_model = load_model(&full).unwrap();
    let zero_model = load_model(&zero).unwrap();
    assert_eq!(full_model.material_outline_width_textures, vec![Some(1)]);
    assert_eq!(zero_model.material_outline_width_textures, vec![Some(1)]);
    let mut full_renderer = PuppetRenderer::from_model_path(&full).unwrap();
    let mut zero_renderer = PuppetRenderer::from_model_path(&zero).unwrap();
    let full_frame = full_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let zero_frame = zero_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(full_frame.checksum(), zero_frame.checksum());
}

#[test]
fn outline_scaled_max_distance_matches_mtoon_formula() {
    assert!((outline_scaled_max_distance_scale(2.6, 1.0, false) - 1.0).abs() < 1e-5);
    assert!((outline_scaled_max_distance_scale(2.6, 10.0, true) - 1.0).abs() < 1e-5);
    assert!((outline_scaled_max_distance_scale(2.6, 1.0, true) - (1.0 / 2.6)).abs() < 1e-5);
    assert!(outline_scaled_max_distance_scale(2.6, 0.0, true).abs() < 1e-5);
}

#[test]
fn vrm_outline_scaled_max_distance_changes_the_frame() {
    let omitted = fixture_outline_scaled_max_distance_path("draw");
    let near = fixture_outline_scaled_max_distance_near_path("draw");
    let far = fixture_outline_scaled_max_distance_far_path("draw");
    let omitted_model = load_model(&omitted).unwrap();
    let near_model = load_model(&near).unwrap();
    let far_model = load_model(&far).unwrap();
    assert!(!omitted_model.material_outline_scaled_max_distances[0].enabled);
    assert!(near_model.material_outline_scaled_max_distances[0].enabled);
    assert!((near_model.material_outline_scaled_max_distances[0].distance - 1.0).abs() < 1e-5);
    assert!(far_model.material_outline_scaled_max_distances[0].enabled);
    assert!((far_model.material_outline_scaled_max_distances[0].distance - 10.0).abs() < 1e-5);
    assert!(omitted_model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "happy")
            && group
                .outline_scaled_max_distance_binds
                .iter()
                .any(|bind| bind.material_index == 0)
    }));
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut near_renderer = PuppetRenderer::from_model_path(&near).unwrap();
    let mut far_renderer = PuppetRenderer::from_model_path(&far).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let near_frame = near_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let far_frame = far_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut happy = BTreeMap::new();
    happy.insert("happy".into(), 1.0);
    let smiled = omitted_renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(omitted_frame.checksum(), near_frame.checksum());
    assert_eq!(omitted_frame.checksum(), far_frame.checksum());
    assert_ne!(omitted_frame.checksum(), smiled.checksum());
}

#[test]
fn vrm_world_outline_ignores_scaled_max_distance() {
    let world = fixture_outline_scaled_max_distance_world_path("draw");
    let world_near = fixture_outline_scaled_max_distance_world_near_path("draw");
    let world_model = load_model(&world).unwrap();
    let world_near_model = load_model(&world_near).unwrap();
    assert!(world_model
        .material_outline_widths
        .iter()
        .any(|width| width.mode == OutlineWidthMode::World));
    assert!(world_near_model.material_outline_scaled_max_distances[0].enabled);
    let mut world_renderer = PuppetRenderer::from_model_path(&world).unwrap();
    let mut world_near_renderer = PuppetRenderer::from_model_path(&world_near).unwrap();
    let world_frame = world_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let world_near_frame =
        world_near_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(world_frame.checksum(), world_near_frame.checksum());
}

#[test]
fn outline_color_mode_matches_mtoon_formula() {
    assert_eq!(parse_outline_color_mode(0.0), OutlineColorMode::Fixed);
    assert_eq!(parse_outline_color_mode(1.0), OutlineColorMode::Mixed);
    let omitted = MaterialOutlineColorMode::default();
    let mixed = MaterialOutlineColorMode {
        mode: OutlineColorMode::Mixed,
        value: 1.0,
        enabled: true,
        vrm1: false,
    };
    let fixed = MaterialOutlineColorMode {
        mode: OutlineColorMode::Fixed,
        value: 0.0,
        enabled: true,
        vrm1: false,
    };
    let declared_mix = MaterialOutlineLightingMix {
        mix: 1.0,
        enabled: true,
        vrm1: false,
    };
    let omitted_mix = MaterialOutlineLightingMix::default();
    assert!(!effective_outline_lighting_mix(omitted, omitted_mix).enabled);
    assert!(effective_outline_lighting_mix(omitted, declared_mix).enabled);
    assert!(!effective_outline_lighting_mix(fixed, declared_mix).enabled);
    let mixed_default = effective_outline_lighting_mix(mixed, omitted_mix);
    assert!(mixed_default.enabled);
    assert!((mixed_default.mix - 1.0).abs() < 1e-5);
}

#[test]
fn vrm_outline_color_mode_changes_the_frame() {
    let omitted = fixture_outline_color_mode_path("draw");
    let mixed = fixture_outline_color_mode_mixed_path("draw");
    let fixed_mix = fixture_outline_color_mode_fixed_mix_path("draw");
    let mix_only = fixture_outline_color_mode_mix_path("draw");
    let omitted_model = load_model(&omitted).unwrap();
    let mixed_model = load_model(&mixed).unwrap();
    let fixed_model = load_model(&fixed_mix).unwrap();
    let mix_model = load_model(&mix_only).unwrap();
    assert!(!omitted_model.material_outline_color_modes[0].enabled);
    assert!(mixed_model.material_outline_color_modes[0].enabled);
    assert_eq!(
        mixed_model.material_outline_color_modes[0].mode,
        OutlineColorMode::Mixed
    );
    assert!(fixed_model.material_outline_color_modes[0].enabled);
    assert_eq!(
        fixed_model.material_outline_color_modes[0].mode,
        OutlineColorMode::Fixed
    );
    assert!(mix_model.material_outline_lighting_mixes[0].enabled);
    assert!(!mix_model.material_outline_color_modes[0].enabled);
    assert!(omitted_model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "happy")
            && group
                .outline_color_mode_binds
                .iter()
                .any(|bind| bind.material_index == 0)
    }));
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut mixed_renderer = PuppetRenderer::from_model_path(&mixed).unwrap();
    let mut fixed_renderer = PuppetRenderer::from_model_path(&fixed_mix).unwrap();
    let mut mix_renderer = PuppetRenderer::from_model_path(&mix_only).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mixed_frame = mixed_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let fixed_frame = fixed_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mix_frame = mix_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut happy = BTreeMap::new();
    happy.insert("happy".into(), 1.0);
    let smiled = omitted_renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(omitted_frame.checksum(), mixed_frame.checksum());
    assert_eq!(omitted_frame.checksum(), fixed_frame.checksum());
    assert_eq!(mixed_frame.checksum(), mix_frame.checksum());
    assert_ne!(omitted_frame.checksum(), smiled.checksum());
}

#[test]
fn cull_mode_matches_mtoon_formula() {
    assert_eq!(parse_cull_mode(0.0), CullMode::Off);
    assert_eq!(parse_cull_mode(1.0), CullMode::Front);
    assert_eq!(parse_cull_mode(2.0), CullMode::Back);
    assert_eq!(outline_cull_from_body(CullMode::Back), CullMode::Back);
    assert_eq!(outline_cull_from_body(CullMode::Front), CullMode::Front);
    assert_eq!(outline_cull_from_body(CullMode::Off), CullMode::Off);
    assert_eq!(outline_cull_from_univrm(CullMode::Front), CullMode::Back);
    assert_eq!(outline_cull_from_univrm(CullMode::Back), CullMode::Front);
    let omitted = MaterialCull::default();
    let front = MaterialCull {
        mode: CullMode::Front,
        outline_mode: CullMode::Front,
        value: 1.0,
        enabled: true,
        vrm1: false,
    };
    assert!(!triangle_culled(omitted, false, true));
    assert!(triangle_culled(front, false, true));
    assert!(!triangle_culled(front, false, false));
    assert!(triangle_culled(front, true, true));
    assert!(!triangle_culled(front, true, false));
    assert!(triangle_front_facing(
        [-0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, 0.9, 0.0],
        [0.0, 0.12, 2.6]
    ));
}

#[test]
fn vrm_cull_mode_changes_the_frame() {
    let omitted = fixture_cull_path("draw");
    let off = fixture_cull_off_path("draw");
    let front = fixture_cull_front_path("draw");
    let back = fixture_cull_back_path("draw");
    let omitted_model = load_model(&omitted).unwrap();
    let off_model = load_model(&off).unwrap();
    let front_model = load_model(&front).unwrap();
    let back_model = load_model(&back).unwrap();
    assert!(!omitted_model.material_culls[0].enabled);
    assert!(off_model.material_culls[0].enabled);
    assert_eq!(off_model.material_culls[0].mode, CullMode::Off);
    assert!(front_model.material_culls[0].enabled);
    assert_eq!(front_model.material_culls[0].mode, CullMode::Front);
    assert!(back_model.material_culls[0].enabled);
    assert_eq!(back_model.material_culls[0].mode, CullMode::Back);
    assert_eq!(back_model.material_culls[0].outline_mode, CullMode::Back);
    assert_eq!(off_model.material_culls[0].outline_mode, CullMode::Off);
    assert!(omitted_model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "happy")
            && group.cull_binds.iter().any(|bind| bind.material_index == 0)
    }));
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut off_renderer = PuppetRenderer::from_model_path(&off).unwrap();
    let mut front_renderer = PuppetRenderer::from_model_path(&front).unwrap();
    let mut back_renderer = PuppetRenderer::from_model_path(&back).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let off_frame = off_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let front_frame = front_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let back_frame = back_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut happy = BTreeMap::new();
    happy.insert("happy".into(), 1.0);
    let smiled = omitted_renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(omitted_frame.checksum(), off_frame.checksum());
    assert_eq!(omitted_frame.checksum(), back_frame.checksum());
    assert_ne!(omitted_frame.checksum(), front_frame.checksum());
    assert_ne!(front_frame.checksum(), back_frame.checksum());
    assert_ne!(off_frame.checksum(), front_frame.checksum());
    assert_ne!(omitted_frame.checksum(), smiled.checksum());
    assert!(outline_pixel_count(&omitted_frame) > 0);
    assert!(outline_pixel_count(&off_frame) > 0);
    assert!(outline_pixel_count(&back_frame) > 0);
}

fn outline_pixel_count(frame: &upap_render::Frame) -> usize {
    frame
        .pixels
        .iter()
        .filter(|pixel| {
            let red = (*pixel >> 16) & 0xff;
            let green = (*pixel >> 8) & 0xff;
            let blue = *pixel & 0xff;
            green > 180 && blue > 180 && green > red + 40 && blue > red + 40
        })
        .count()
}

#[test]
fn cutoff_matches_mtoon_formula() {
    let omitted = MaterialCutoff::default();
    let cutout = MaterialCutoff {
        cutoff: 0.5,
        enabled: true,
        vrm1: false,
    };
    assert!(!cutoff_discards(omitted, 0.25));
    assert!(cutoff_discards(cutout, 0.25));
    assert!(!cutoff_discards(cutout, 0.5));
    assert!(!cutoff_discards(cutout, 0.75));
}

#[test]
fn vrm_cutoff_changes_the_frame() {
    let omitted = fixture_cutoff_path("draw");
    let opaque = fixture_cutoff_opaque_path("draw");
    let cutout = fixture_cutoff_cutout_path("draw");
    let zero = fixture_cutoff_zero_path("draw");
    let omitted_model = load_model(&omitted).unwrap();
    let opaque_model = load_model(&opaque).unwrap();
    let cutout_model = load_model(&cutout).unwrap();
    let zero_model = load_model(&zero).unwrap();
    assert!(!omitted_model.material_cutoffs[0].enabled);
    assert!(!opaque_model.material_cutoffs[0].enabled);
    assert!(cutout_model.material_cutoffs[0].enabled);
    assert!((cutout_model.material_cutoffs[0].cutoff - 0.5).abs() < 1e-5);
    assert!(zero_model.material_cutoffs[0].enabled);
    assert!(zero_model.material_cutoffs[0].cutoff.abs() < 1e-5);
    assert!(cutout_model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "happy")
            && group
                .cutoff_binds
                .iter()
                .any(|bind| bind.material_index == 0)
    }));
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut opaque_renderer = PuppetRenderer::from_model_path(&opaque).unwrap();
    let mut cutout_renderer = PuppetRenderer::from_model_path(&cutout).unwrap();
    let mut zero_renderer = PuppetRenderer::from_model_path(&zero).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let opaque_frame =
        opaque_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let cutout_frame =
        cutout_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let zero_frame = zero_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut happy = BTreeMap::new();
    happy.insert("happy".into(), 1.0);
    let omitted_smiled = omitted_renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let opaque_smiled = opaque_renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let cutout_smiled = cutout_renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(omitted_frame.checksum(), opaque_frame.checksum());
    assert_ne!(omitted_frame.checksum(), cutout_frame.checksum());
    assert_ne!(zero_frame.checksum(), cutout_frame.checksum());
    assert_eq!(omitted_frame.checksum(), omitted_smiled.checksum());
    assert_eq!(opaque_frame.checksum(), opaque_smiled.checksum());
    assert_ne!(cutout_frame.checksum(), cutout_smiled.checksum());
}

fn fully_shadowed_pixels(frame: &upap_render::Frame) -> usize {
    frame
        .pixels
        .iter()
        .filter(|pixel| {
            let r = (*pixel >> 16) & 0xff;
            let g = (*pixel >> 8) & 0xff;
            let b = *pixel & 0xff;
            r < 8 && g < 8 && b < 8
        })
        .count()
}

#[test]
fn vrm_cutoff_skips_shadow_casters() {
    let opaque = fixture_cutoff_shadow_opaque_path("draw");
    let cutout = fixture_cutoff_shadow_cutout_path("draw");
    let mask = fixture_vrm1_cutoff_shadow_mask_path("draw");
    let opaque_model = load_model(&opaque).unwrap();
    let cutout_model = load_model(&cutout).unwrap();
    let mask_model = load_model(&mask).unwrap();
    assert!(!opaque_model.material_cutoffs[1].enabled);
    assert!(cutout_model.material_cutoffs[1].enabled);
    assert!(mask_model.material_cutoffs[1].enabled);
    assert!(mask_model.material_cutoffs[1].vrm1);
    let mut opaque_renderer = PuppetRenderer::from_model_path(&opaque).unwrap();
    let mut cutout_renderer = PuppetRenderer::from_model_path(&cutout).unwrap();
    let mut mask_renderer = PuppetRenderer::from_model_path(&mask).unwrap();
    let opaque_frame =
        opaque_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let cutout_frame =
        cutout_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mask_frame = mask_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert!(fully_shadowed_pixels(&opaque_frame) > 0);
    assert_eq!(fully_shadowed_pixels(&cutout_frame), 0);
    assert_eq!(fully_shadowed_pixels(&mask_frame), 0);
    assert_ne!(opaque_frame.checksum(), cutout_frame.checksum());
    assert_ne!(opaque_frame.checksum(), mask_frame.checksum());
}

#[test]
fn blend_matches_mtoon_modes() {
    assert_eq!(parse_blend_mode(0.0), BlendMode::Opaque);
    assert_eq!(parse_blend_mode(1.0), BlendMode::Cutout);
    assert_eq!(parse_blend_mode(2.0), BlendMode::Transparent);
    assert_eq!(parse_blend_mode(3.0), BlendMode::TransparentWithZWrite);
    assert!(!blend_is_transparent(MaterialBlend::default()));
    assert!(blend_is_transparent(MaterialBlend {
        mode: BlendMode::Transparent,
        value: 2.0,
        enabled: true,
        zwrite: false,
        vrm1: false,
    }));
}

#[test]
fn vrm_blend_changes_the_frame() {
    let omitted = fixture_blend_path("draw");
    let opaque = fixture_blend_opaque_path("draw");
    let transparent = fixture_blend_transparent_path("draw");
    let zwrite = fixture_blend_zwrite_path("draw");
    let omitted_model = load_model(&omitted).unwrap();
    let opaque_model = load_model(&opaque).unwrap();
    let transparent_model = load_model(&transparent).unwrap();
    let zwrite_model = load_model(&zwrite).unwrap();
    assert!(!omitted_model.material_blends[0].enabled);
    assert!(!opaque_model.material_blends[0].enabled);
    assert_eq!(opaque_model.material_blends[0].mode, BlendMode::Opaque);
    assert!(transparent_model.material_blends[0].enabled);
    assert_eq!(
        transparent_model.material_blends[0].mode,
        BlendMode::Transparent
    );
    assert!(!transparent_model.material_blends[0].zwrite);
    assert!(zwrite_model.material_blends[0].enabled);
    assert_eq!(
        zwrite_model.material_blends[0].mode,
        BlendMode::TransparentWithZWrite
    );
    assert!(zwrite_model.material_blends[0].zwrite);
    assert!(transparent_model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "happy")
            && group
                .blend_binds
                .iter()
                .any(|bind| bind.material_index == 0)
    }));
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut opaque_renderer = PuppetRenderer::from_model_path(&opaque).unwrap();
    let mut transparent_renderer = PuppetRenderer::from_model_path(&transparent).unwrap();
    let mut zwrite_renderer = PuppetRenderer::from_model_path(&zwrite).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let opaque_frame =
        opaque_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let transparent_frame =
        transparent_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let zwrite_frame =
        zwrite_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut happy = BTreeMap::new();
    happy.insert("happy".into(), 1.0);
    let omitted_smiled = omitted_renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let opaque_smiled = opaque_renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let transparent_smiled =
        transparent_renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(omitted_frame.checksum(), opaque_frame.checksum());
    assert_ne!(omitted_frame.checksum(), transparent_frame.checksum());
    assert_ne!(omitted_frame.checksum(), zwrite_frame.checksum());
    assert_ne!(omitted_frame.checksum(), omitted_smiled.checksum());
    assert_ne!(opaque_frame.checksum(), opaque_smiled.checksum());
    assert_eq!(transparent_frame.checksum(), transparent_smiled.checksum());
    let omitted_center = frame_center_rgb(&omitted_frame);
    let opaque_center = frame_center_rgb(&opaque_frame);
    let transparent_center = frame_center_rgb(&transparent_frame);
    let zwrite_center = frame_center_rgb(&zwrite_frame);
    assert_eq!(omitted_center, opaque_center);
    assert!(
        opaque_center.0 > transparent_center.0 + 10,
        "opaque center {opaque_center:?} should hide the green back more than transparent {transparent_center:?}"
    );
    assert!(
        opaque_center.0 > zwrite_center.0 + 10,
        "opaque center {opaque_center:?} should hide the green back more than TransparentWithZWrite {zwrite_center:?}"
    );
}

fn frame_center_rgb(frame: &upap_render::Frame) -> (u32, u32, u32) {
    let pixel = frame.pixels[((frame.height / 2) * frame.width + frame.width / 2) as usize];
    ((pixel >> 16) & 0xff, (pixel >> 8) & 0xff, pixel & 0xff)
}

fn frame_has_model_pixels(frame: &upap_render::Frame) -> bool {
    // CPU mesh clear is 0x00101018. wgpu writes the same linear clear into an
    // sRGB target, which reads back as 0x00474756.
    const CPU_CLEAR: u32 = 0x0010_1018;
    const WGPU_CLEAR: u32 = 0x0047_4756;
    frame
        .pixels
        .iter()
        .any(|pixel| *pixel != CPU_CLEAR && *pixel != WGPU_CLEAR)
}

#[test]
fn vrm_blend_zwrite_casts_shadow() {
    let transparent = fixture_blend_shadow_transparent_path("draw");
    let zwrite = fixture_blend_shadow_zwrite_path("draw");
    let transparent_model = load_model(&transparent).unwrap();
    let zwrite_model = load_model(&zwrite).unwrap();
    assert!(transparent_model.material_blends[1].enabled);
    assert!(!transparent_model.material_blends[1].zwrite);
    assert!(zwrite_model.material_blends[1].enabled);
    assert!(zwrite_model.material_blends[1].zwrite);
    let mut transparent_renderer = PuppetRenderer::from_model_path(&transparent).unwrap();
    let mut zwrite_renderer = PuppetRenderer::from_model_path(&zwrite).unwrap();
    let transparent_frame =
        transparent_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let zwrite_frame =
        zwrite_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(fully_shadowed_pixels(&transparent_frame), 0);
    assert!(fully_shadowed_pixels(&zwrite_frame) > 0);
    assert_ne!(transparent_frame.checksum(), zwrite_frame.checksum());
}

#[test]
fn vrm_blend_bind_updates_cutoff() {
    let opaque_to_cutout = fixture_cutoff_opaque_to_cutout_path("draw");
    let cutout_to_transparent = fixture_cutoff_cutout_to_transparent_path("draw");
    let opaque_model = load_model(&opaque_to_cutout).unwrap();
    let cutout_model = load_model(&cutout_to_transparent).unwrap();
    assert!(!opaque_model.material_cutoffs[0].enabled);
    assert_eq!(opaque_model.material_blends[0].mode, BlendMode::Opaque);
    assert!(cutout_model.material_cutoffs[0].enabled);
    assert_eq!(cutout_model.material_blends[0].mode, BlendMode::Cutout);
    let mut opaque_renderer = PuppetRenderer::from_model_path(&opaque_to_cutout).unwrap();
    let mut cutout_renderer = PuppetRenderer::from_model_path(&cutout_to_transparent).unwrap();
    let opaque_idle =
        opaque_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let cutout_idle =
        cutout_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut happy = BTreeMap::new();
    happy.insert("happy".into(), 1.0);
    let opaque_cutout = opaque_renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let cutout_transparent = cutout_renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(opaque_idle.checksum(), opaque_cutout.checksum());
    assert_ne!(cutout_idle.checksum(), cutout_transparent.checksum());
    assert_ne!(opaque_idle.checksum(), cutout_idle.checksum());
}

#[test]
fn vrm1_blend_uses_gltf_alpha_mode() {
    let base = fixture_vrm1_blend_path("draw");
    let leftover = fixture_vrm1_blend_leftover_path("draw");
    let alpha = fixture_vrm1_blend_alpha_path("draw");
    let zwrite = fixture_vrm1_blend_zwrite_path("draw");
    let base_model = load_model(&base).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    let alpha_model = load_model(&alpha).unwrap();
    let zwrite_model = load_model(&zwrite).unwrap();
    assert!(!base_model.material_blends[0].enabled);
    assert!(base_model.material_blends[0].vrm1);
    assert!(!leftover_model.material_blends[0].enabled);
    assert!(leftover_model.material_blends[0].vrm1);
    assert!(alpha_model.material_blends[0].enabled);
    assert_eq!(alpha_model.material_blends[0].mode, BlendMode::Transparent);
    assert!(zwrite_model.material_blends[0].enabled);
    assert_eq!(
        zwrite_model.material_blends[0].mode,
        BlendMode::TransparentWithZWrite
    );
    let mut base_renderer = PuppetRenderer::from_model_path(&base).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let mut alpha_renderer = PuppetRenderer::from_model_path(&alpha).unwrap();
    let mut zwrite_renderer = PuppetRenderer::from_model_path(&zwrite).unwrap();
    let base_frame = base_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let alpha_frame = alpha_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let zwrite_frame =
        zwrite_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(base_frame.checksum(), leftover_frame.checksum());
    assert_ne!(base_frame.checksum(), alpha_frame.checksum());
    assert_ne!(base_frame.checksum(), zwrite_frame.checksum());
    assert_ne!(alpha_frame.checksum(), zwrite_frame.checksum());
    let base_center = frame_center_rgb(&base_frame);
    let alpha_center = frame_center_rgb(&alpha_frame);
    assert!(
        base_center.0 > alpha_center.0 + 10,
        "VRM 1.0 opaque center {base_center:?} should hide the green back more than BLEND {alpha_center:?}"
    );
}

#[test]
fn render_queue_matches_mtoon_defaults() {
    assert_eq!(
        default_render_queue(MaterialBlend {
            mode: BlendMode::Opaque,
            value: 0.0,
            enabled: false,
            zwrite: true,
            vrm1: false,
        }),
        2000
    );
    assert_eq!(
        default_render_queue(MaterialBlend {
            mode: BlendMode::Cutout,
            value: 1.0,
            enabled: false,
            zwrite: true,
            vrm1: false,
        }),
        2450
    );
    assert_eq!(
        default_render_queue(MaterialBlend {
            mode: BlendMode::TransparentWithZWrite,
            value: 3.0,
            enabled: true,
            zwrite: true,
            vrm1: false,
        }),
        2501
    );
    assert_eq!(
        default_render_queue(MaterialBlend {
            mode: BlendMode::Transparent,
            value: 2.0,
            enabled: true,
            zwrite: false,
            vrm1: false,
        }),
        3000
    );
    let transparent = MaterialBlend {
        mode: BlendMode::Transparent,
        value: 2.0,
        enabled: true,
        zwrite: false,
        vrm1: true,
    };
    let zwrite = MaterialBlend {
        mode: BlendMode::TransparentWithZWrite,
        value: 3.0,
        enabled: true,
        zwrite: true,
        vrm1: true,
    };
    let opaque = MaterialBlend {
        mode: BlendMode::Opaque,
        value: 0.0,
        enabled: false,
        zwrite: true,
        vrm1: true,
    };
    assert_eq!(clamp_render_queue_offset(20, transparent), 0);
    assert_eq!(clamp_render_queue_offset(-20, transparent), -9);
    assert_eq!(clamp_render_queue_offset(20, zwrite), 9);
    assert_eq!(clamp_render_queue_offset(-1, zwrite), 0);
    assert_eq!(clamp_render_queue_offset(4, opaque), 0);
    assert!(!MaterialRenderQueue::default().enabled);
}

#[test]
fn vrm_render_queue_changes_the_frame() {
    let omitted = fixture_render_queue_path("draw");
    let default_queue = fixture_render_queue_default_path("draw");
    let later = fixture_render_queue_later_path("draw");
    let omitted_model = load_model(&omitted).unwrap();
    let default_model = load_model(&default_queue).unwrap();
    let later_model = load_model(&later).unwrap();
    assert!(!omitted_model.material_render_queues[0].enabled);
    assert!(default_model.material_render_queues[0].enabled);
    assert_eq!(default_model.material_render_queues[0].queue, 3000);
    assert!(later_model.material_render_queues[0].enabled);
    assert_eq!(later_model.material_render_queues[0].queue, 3001);
    assert_eq!(later_model.material_render_queues[1].queue, 3000);
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut default_renderer = PuppetRenderer::from_model_path(&default_queue).unwrap();
    let mut later_renderer = PuppetRenderer::from_model_path(&later).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let default_frame =
        default_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let later_frame = later_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(omitted_frame.checksum(), default_frame.checksum());
    assert_ne!(omitted_frame.checksum(), later_frame.checksum());
    let omitted_center = frame_center_rgb(&omitted_frame);
    let later_center = frame_center_rgb(&later_frame);
    assert!(
        later_center.0 > omitted_center.0 + 8,
        "later Face queue {later_center:?} should keep more of the front color than default order {omitted_center:?}"
    );
}

#[test]
fn vrm1_render_queue_uses_offset() {
    let omitted = fixture_vrm1_render_queue_path("draw");
    let zero = fixture_vrm1_render_queue_zero_path("draw");
    let later = fixture_vrm1_render_queue_later_path("draw");
    let leftover = fixture_vrm1_render_queue_leftover_path("draw");
    let omitted_model = load_model(&omitted).unwrap();
    let zero_model = load_model(&zero).unwrap();
    let later_model = load_model(&later).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert!(!omitted_model.material_render_queues[0].enabled);
    assert!(omitted_model.material_render_queues[0].vrm1);
    assert_eq!(omitted_model.material_render_queues[0].queue, 3000);
    assert!(zero_model.material_render_queues[0].enabled);
    assert_eq!(zero_model.material_render_queues[0].offset, 0);
    assert_eq!(zero_model.material_render_queues[0].queue, 3000);
    assert!(later_model.material_render_queues[1].enabled);
    assert_eq!(later_model.material_render_queues[1].offset, -1);
    assert_eq!(later_model.material_render_queues[1].queue, 2999);
    assert_eq!(later_model.material_render_queues[0].queue, 3000);
    assert!(!leftover_model.material_render_queues[0].enabled);
    assert_eq!(leftover_model.material_render_queues[0].queue, 3000);
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut zero_renderer = PuppetRenderer::from_model_path(&zero).unwrap();
    let mut later_renderer = PuppetRenderer::from_model_path(&later).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let zero_frame = zero_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let later_frame = later_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(omitted_frame.checksum(), zero_frame.checksum());
    assert_eq!(omitted_frame.checksum(), leftover_frame.checksum());
    assert_ne!(omitted_frame.checksum(), later_frame.checksum());
    let omitted_center = frame_center_rgb(&omitted_frame);
    let later_center = frame_center_rgb(&later_frame);
    assert!(
        later_center.0 > omitted_center.0 + 8,
        "VRM 1.0 later Face offset {later_center:?} should keep more of the front color than default order {omitted_center:?}"
    );
}

#[test]
fn first_person_flags_match_vrm_names() {
    assert_eq!(parse_first_person_flag("Auto"), FirstPersonFlag::Auto);
    assert_eq!(parse_first_person_flag("both"), FirstPersonFlag::Both);
    assert_eq!(
        parse_first_person_flag("ThirdPersonOnly"),
        FirstPersonFlag::ThirdPersonOnly
    );
    assert_eq!(
        parse_first_person_flag("firstPersonOnly"),
        FirstPersonFlag::FirstPersonOnly
    );
    assert!(first_person_mesh_drawn(
        FirstPersonFlag::ThirdPersonOnly,
        ViewMode::ThirdPerson
    ));
    assert!(!first_person_mesh_drawn(
        FirstPersonFlag::ThirdPersonOnly,
        ViewMode::FirstPerson
    ));
    assert!(!first_person_mesh_drawn(
        FirstPersonFlag::FirstPersonOnly,
        ViewMode::ThirdPerson
    ));
    assert!(first_person_mesh_drawn(
        FirstPersonFlag::FirstPersonOnly,
        ViewMode::FirstPerson
    ));
}

#[test]
fn vrm_first_person_changes_the_frame() {
    let omitted = fixture_first_person_path("draw");
    let third_only = fixture_first_person_third_only_path("draw");
    let first_only = fixture_first_person_first_only_path("draw");
    let auto = fixture_first_person_auto_path("draw");
    let omitted_model = load_model(&omitted).unwrap();
    let third_model = load_model(&third_only).unwrap();
    let first_model = load_model(&first_only).unwrap();
    let auto_model = load_model(&auto).unwrap();
    assert!(!omitted_model.first_person.declared);
    assert_eq!(
        first_person_flag(&omitted_model, &omitted_model.primitives[0]),
        FirstPersonFlag::Auto
    );
    assert_eq!(
        first_person_flag(&third_model, &third_model.primitives[0]),
        FirstPersonFlag::ThirdPersonOnly
    );
    assert_eq!(
        first_person_flag(&first_model, &first_model.primitives[0]),
        FirstPersonFlag::FirstPersonOnly
    );
    assert_eq!(
        first_person_flag(&auto_model, &auto_model.primitives[0]),
        FirstPersonFlag::Auto
    );
    assert_eq!(auto_model.first_person.bone, Some(1));

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut third_renderer = PuppetRenderer::from_model_path(&third_only).unwrap();
    let mut first_renderer = PuppetRenderer::from_model_path(&first_only).unwrap();
    let mut auto_renderer = PuppetRenderer::from_model_path(&auto).unwrap();
    let omitted_third =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let third_third = third_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let first_third = first_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    omitted_renderer.set_view(ViewMode::FirstPerson);
    third_renderer.set_view(ViewMode::FirstPerson);
    first_renderer.set_view(ViewMode::FirstPerson);
    auto_renderer.set_view(ViewMode::FirstPerson);
    let omitted_first =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let third_first = third_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let first_first = first_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let auto_first = auto_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    auto_renderer.set_view(ViewMode::ThirdPerson);
    let auto_third = auto_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);

    assert_eq!(omitted_third.checksum(), third_third.checksum());
    assert_eq!(omitted_third.checksum(), omitted_first.checksum());
    assert_ne!(omitted_third.checksum(), first_third.checksum());
    assert_ne!(omitted_third.checksum(), third_first.checksum());
    assert_eq!(first_first.checksum(), omitted_third.checksum());
    assert_ne!(auto_third.checksum(), auto_first.checksum());
    let omitted_center = frame_center_rgb(&omitted_third);
    let hidden_center = frame_center_rgb(&third_first);
    assert!(
        hidden_center.0 + 8 < omitted_center.0 && hidden_center.1 > hidden_center.0,
        "first-person ThirdPersonOnly {hidden_center:?} should show the back mesh instead of the face {omitted_center:?}"
    );
}

#[test]
fn vrm1_first_person_uses_node_annotations() {
    let omitted = fixture_vrm1_first_person_path("draw");
    let third_only = fixture_vrm1_first_person_third_only_path("draw");
    let first_only = fixture_vrm1_first_person_first_only_path("draw");
    let leftover = fixture_vrm1_first_person_leftover_path("draw");
    let auto = fixture_vrm1_first_person_auto_path("draw");
    let omitted_model = load_model(&omitted).unwrap();
    let third_model = load_model(&third_only).unwrap();
    let first_model = load_model(&first_only).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    let auto_model = load_model(&auto).unwrap();
    assert!(omitted_model.first_person.vrm1);
    assert!(!omitted_model.first_person.declared);
    assert_eq!(
        first_person_flag(&third_model, &third_model.primitives[0]),
        FirstPersonFlag::ThirdPersonOnly
    );
    assert_eq!(
        first_person_flag(&first_model, &first_model.primitives[0]),
        FirstPersonFlag::FirstPersonOnly
    );
    assert_eq!(
        first_person_flag(&leftover_model, &leftover_model.primitives[0]),
        FirstPersonFlag::Auto
    );
    assert_eq!(auto_model.first_person.bone, Some(1));

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut third_renderer = PuppetRenderer::from_model_path(&third_only).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let mut auto_renderer = PuppetRenderer::from_model_path(&auto).unwrap();
    let omitted_third =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    leftover_renderer.set_view(ViewMode::FirstPerson);
    third_renderer.set_view(ViewMode::FirstPerson);
    auto_renderer.set_view(ViewMode::FirstPerson);
    omitted_renderer.set_view(ViewMode::FirstPerson);
    let omitted_first =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_first =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let third_first = third_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let auto_first = auto_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(omitted_third.checksum(), omitted_first.checksum());
    assert_eq!(omitted_first.checksum(), leftover_first.checksum());
    assert_ne!(omitted_first.checksum(), third_first.checksum());
    assert_ne!(omitted_first.checksum(), auto_first.checksum());
}

#[test]
fn vrm_first_person_offset_changes_the_first_person_frame() {
    let mapped = fixture_first_person_offset_path("draw");
    let omitted = fixture_first_person_offset_omitted_path("draw");
    let leftover = fixture_first_person_offset_leftover_path("draw");
    let z_offset = fixture_first_person_offset_z_path("draw");
    let mapped_model = load_model(&mapped).unwrap();
    let omitted_model = load_model(&omitted).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    let z_model = load_model(&z_offset).unwrap();
    assert!(mapped_model.first_person.offset_declared);
    assert!((mapped_model.first_person.offset[0] - 0.45).abs() < 1e-5);
    assert!(z_model.first_person.offset_declared);
    assert!((z_model.first_person.offset[2] + 0.08).abs() < 1e-5);
    assert!(!omitted_model.first_person.offset_declared);
    assert_eq!(
        omitted_model.first_person.offset,
        upap_render::DEFAULT_FIRST_PERSON_OFFSET
    );
    assert!(!leftover_model.first_person.offset_declared);
    assert_eq!(mapped_model.first_person.bone, Some(1));

    let mut mapped_renderer = PuppetRenderer::from_model_path(&mapped).unwrap();
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let mut z_renderer = PuppetRenderer::from_model_path(&z_offset).unwrap();
    let mapped_third =
        mapped_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let omitted_third =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    mapped_renderer.set_view(ViewMode::FirstPerson);
    omitted_renderer.set_view(ViewMode::FirstPerson);
    leftover_renderer.set_view(ViewMode::FirstPerson);
    z_renderer.set_view(ViewMode::FirstPerson);
    let mapped_first =
        mapped_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let omitted_first =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_first =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let z_first = z_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(mapped_third.checksum(), omitted_third.checksum());
    assert_ne!(mapped_first.checksum(), omitted_first.checksum());
    assert_ne!(omitted_first.checksum(), omitted_third.checksum());
    assert_eq!(leftover_first.checksum(), omitted_first.checksum());
    assert_ne!(z_first.checksum(), omitted_first.checksum());
    assert!(
        frame_has_model_pixels(&omitted_first),
        "VRM 0.x first-person playback should see the -Z facing mesh"
    );
    assert!(
        frame_has_model_pixels(&z_first),
        "VRM 0.x non-zero Z offset should still see the mesh"
    );

    let auto = fixture_first_person_auto_path("body");
    let mut auto_renderer = PuppetRenderer::from_model_path(&auto).unwrap();
    auto_renderer.set_view(ViewMode::FirstPerson);
    let auto_first = auto_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert!(
        frame_has_model_pixels(&auto_first),
        "VRM 0.x first-person Auto should still see the remaining body"
    );
}

#[test]
fn vrm1_first_person_offset_uses_look_at_origin() {
    let mapped = fixture_vrm1_first_person_offset_path("draw");
    let omitted = fixture_vrm1_first_person_offset_omitted_path("draw");
    let leftover = fixture_vrm1_first_person_offset_leftover_path("draw");
    let mapped_model = load_model(&mapped).unwrap();
    let omitted_model = load_model(&omitted).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert!(mapped_model.first_person.vrm1);
    assert!(mapped_model.look_at.offset_declared);
    assert!((mapped_model.look_at.offset_from_head[0] - 0.45).abs() < 1e-5);
    assert!(!omitted_model.look_at.offset_declared);
    assert_eq!(
        omitted_model.look_at.offset_from_head,
        upap_render::DEFAULT_FIRST_PERSON_OFFSET
    );
    assert!(!leftover_model.look_at.offset_declared);
    assert_eq!(mapped_model.first_person.bone, Some(1));

    let mut mapped_renderer = PuppetRenderer::from_model_path(&mapped).unwrap();
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let mapped_third =
        mapped_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let omitted_third =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    mapped_renderer.set_view(ViewMode::FirstPerson);
    omitted_renderer.set_view(ViewMode::FirstPerson);
    leftover_renderer.set_view(ViewMode::FirstPerson);
    let mapped_first =
        mapped_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let omitted_first =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_first =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(mapped_third.checksum(), omitted_third.checksum());
    assert_ne!(mapped_first.checksum(), omitted_first.checksum());
    assert_ne!(omitted_first.checksum(), omitted_third.checksum());
    assert_eq!(leftover_first.checksum(), omitted_first.checksum());
    assert!(
        frame_has_model_pixels(&omitted_first),
        "VRM 1.0 first-person playback should see the +Z facing mesh"
    );

    let auto = fixture_vrm1_first_person_auto_path("body");
    let mut auto_renderer = PuppetRenderer::from_model_path(&auto).unwrap();
    auto_renderer.set_view(ViewMode::FirstPerson);
    let auto_first = auto_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert!(
        frame_has_model_pixels(&auto_first),
        "VRM 1.0 first-person Auto should still see the remaining body"
    );
}

#[test]
fn vrm1_cutoff_uses_mask_alpha_mode() {
    let base = fixture_vrm1_cutoff_path("draw");
    let leftover = fixture_vrm1_cutoff_leftover_path("draw");
    let mask = fixture_vrm1_cutoff_mask_path("draw");
    let base_model = load_model(&base).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    let mask_model = load_model(&mask).unwrap();
    assert!(!base_model.material_cutoffs[0].enabled);
    assert!(base_model.material_cutoffs[0].vrm1);
    assert!(!leftover_model.material_cutoffs[0].enabled);
    assert!(leftover_model.material_cutoffs[0].vrm1);
    assert!(mask_model.material_cutoffs[0].enabled);
    assert!(mask_model.material_cutoffs[0].vrm1);
    assert!((mask_model.material_cutoffs[0].cutoff - 0.5).abs() < 1e-5);
    assert_eq!(mask_model.material_blends[0].mode, BlendMode::Cutout);
    assert_eq!(mask_model.material_render_queues[0].queue, 2450);
    assert_eq!(default_render_queue(mask_model.material_blends[0]), 2450);
    let mut base_renderer = PuppetRenderer::from_model_path(&base).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let mut mask_renderer = PuppetRenderer::from_model_path(&mask).unwrap();
    let base_frame = base_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mask_frame = mask_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(base_frame.checksum(), leftover_frame.checksum());
    assert_ne!(base_frame.checksum(), mask_frame.checksum());
}

#[test]
fn vrm1_cull_mode_is_ignored() {
    let base = fixture_vrm1_cull_path("draw");
    let leftover = fixture_vrm1_cull_front_path("draw");
    let double_sided = fixture_vrm1_cull_double_sided_path("draw");
    let base_model = load_model(&base).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    let double_model = load_model(&double_sided).unwrap();
    assert!(!base_model.material_culls[0].enabled);
    assert!(base_model.material_culls[0].vrm1);
    assert!(!leftover_model.material_culls[0].enabled);
    assert!(leftover_model.material_culls[0].vrm1);
    assert!(double_model.material_culls[0].enabled);
    assert_eq!(double_model.material_culls[0].mode, CullMode::Off);
    assert_eq!(double_model.material_culls[0].outline_mode, CullMode::Off);
    let mut base_renderer = PuppetRenderer::from_model_path(&base).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let mut double_renderer = PuppetRenderer::from_model_path(&double_sided).unwrap();
    let base_frame = base_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let double_frame =
        double_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(base_frame.checksum(), leftover_frame.checksum());
    assert_eq!(base_frame.checksum(), double_frame.checksum());
}

#[test]
fn vrm1_outline_color_mode_is_ignored() {
    let base = fixture_vrm1_outline_color_mode_path("draw");
    let leftover = fixture_vrm1_outline_color_mode_mixed_path("draw");
    let base_model = load_model(&base).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert!(!base_model.material_outline_color_modes[0].enabled);
    assert!(base_model.material_outline_color_modes[0].vrm1);
    assert!(!leftover_model.material_outline_color_modes[0].enabled);
    assert!(leftover_model.material_outline_color_modes[0].vrm1);
    let mut base_renderer = PuppetRenderer::from_model_path(&base).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let base_frame = base_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(base_frame.checksum(), leftover_frame.checksum());
}

#[test]
fn vrm1_outline_scaled_max_distance_is_ignored() {
    let base = fixture_vrm1_outline_scaled_max_distance_path("draw");
    let leftover = fixture_vrm1_outline_scaled_max_distance_near_path("draw");
    let base_model = load_model(&base).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert!(!base_model.material_outline_scaled_max_distances[0].enabled);
    assert!(base_model.material_outline_scaled_max_distances[0].vrm1);
    assert!(!leftover_model.material_outline_scaled_max_distances[0].enabled);
    assert!(leftover_model.material_outline_scaled_max_distances[0].vrm1);
    let mut base_renderer = PuppetRenderer::from_model_path(&base).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let base_frame = base_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(base_frame.checksum(), leftover_frame.checksum());
}

#[test]
fn vrm1_outline_width_multiply_changes_the_frame() {
    let full = fixture_vrm1_outline_width_multiply_path("draw");
    let zero = fixture_vrm1_outline_width_multiply_zero_path("draw");
    let full_model = load_model(&full).unwrap();
    let zero_model = load_model(&zero).unwrap();
    assert_eq!(full_model.material_outline_width_textures, vec![Some(1)]);
    assert_eq!(zero_model.material_outline_width_textures, vec![Some(1)]);
    let mut full_renderer = PuppetRenderer::from_model_path(&full).unwrap();
    let mut zero_renderer = PuppetRenderer::from_model_path(&zero).unwrap();
    let full_frame = full_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let zero_frame = zero_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(full_frame.checksum(), zero_frame.checksum());
}

#[test]
fn vrm_shade_multiply_changes_the_frame() {
    let full = fixture_shade_multiply_path("draw");
    let zero = fixture_shade_multiply_zero_path("draw");
    let full_model = load_model(&full).unwrap();
    let zero_model = load_model(&zero).unwrap();
    assert_eq!(full_model.material_shade_textures, vec![Some(1)]);
    assert_eq!(zero_model.material_shade_textures, vec![Some(1)]);
    let mut full_renderer = PuppetRenderer::from_model_path(&full).unwrap();
    let mut zero_renderer = PuppetRenderer::from_model_path(&zero).unwrap();
    let full_frame = full_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let zero_frame = zero_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(full_frame.checksum(), zero_frame.checksum());
}

#[test]
fn vrm1_shade_multiply_changes_the_frame() {
    let full = fixture_vrm1_shade_multiply_path("draw");
    let zero = fixture_vrm1_shade_multiply_zero_path("draw");
    let full_model = load_model(&full).unwrap();
    let zero_model = load_model(&zero).unwrap();
    assert_eq!(full_model.material_shade_textures, vec![Some(1)]);
    assert_eq!(zero_model.material_shade_textures, vec![Some(1)]);
    let mut full_renderer = PuppetRenderer::from_model_path(&full).unwrap();
    let mut zero_renderer = PuppetRenderer::from_model_path(&zero).unwrap();
    let full_frame = full_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let zero_frame = zero_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(full_frame.checksum(), zero_frame.checksum());
}

#[test]
fn vrm_rim_multiply_changes_the_frame() {
    let full = fixture_rim_multiply_path("draw");
    let zero = fixture_rim_multiply_zero_path("draw");
    let full_model = load_model(&full).unwrap();
    let zero_model = load_model(&zero).unwrap();
    assert_eq!(full_model.material_rim_textures, vec![Some(1)]);
    assert_eq!(zero_model.material_rim_textures, vec![Some(1)]);
    let mut full_renderer = PuppetRenderer::from_model_path(&full).unwrap();
    let mut zero_renderer = PuppetRenderer::from_model_path(&zero).unwrap();
    let full_frame = full_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let zero_frame = zero_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(full_frame.checksum(), zero_frame.checksum());
}

#[test]
fn vrm1_rim_multiply_changes_the_frame() {
    let full = fixture_vrm1_rim_multiply_path("draw");
    let zero = fixture_vrm1_rim_multiply_zero_path("draw");
    let full_model = load_model(&full).unwrap();
    let zero_model = load_model(&zero).unwrap();
    assert_eq!(full_model.material_rim_textures, vec![Some(1)]);
    assert_eq!(zero_model.material_rim_textures, vec![Some(1)]);
    let mut full_renderer = PuppetRenderer::from_model_path(&full).unwrap();
    let mut zero_renderer = PuppetRenderer::from_model_path(&zero).unwrap();
    let full_frame = full_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let zero_frame = zero_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(full_frame.checksum(), zero_frame.checksum());
}

#[test]
fn parametric_rim_matches_mtoon_formula() {
    assert!((parametric_rim(1.0, 2.0, 0.0) - 0.0).abs() < 1e-5);
    assert!((parametric_rim(0.0, 2.0, 0.0) - 1.0).abs() < 1e-5);
    let grazing = parametric_rim(0.54, 2.0, 0.0);
    assert!(parametric_rim(0.54, 8.0, 0.0) < grazing);
    assert!(parametric_rim(0.54, 2.0, 0.85) > grazing);
}

#[test]
fn vrm_rim_fresnel_and_lift_change_the_frame() {
    let base = fixture_rim_shape_path("draw");
    let sharp = fixture_rim_shape_sharp_path("draw");
    let lifted = fixture_rim_shape_lifted_path("draw");
    let base_model = load_model(&base).unwrap();
    let sharp_model = load_model(&sharp).unwrap();
    let lifted_model = load_model(&lifted).unwrap();
    assert!(!base_model.material_rim_shapes[0].enabled);
    assert!(sharp_model.material_rim_shapes[0].enabled);
    assert!((sharp_model.material_rim_shapes[0].fresnel - 8.0).abs() < 1e-5);
    assert!(sharp_model.material_rim_shapes[0].lift.abs() < 1e-5);
    assert!(lifted_model.material_rim_shapes[0].enabled);
    assert!((lifted_model.material_rim_shapes[0].fresnel - 2.0).abs() < 1e-5);
    assert!((lifted_model.material_rim_shapes[0].lift - 0.85).abs() < 1e-5);
    let mut base_renderer = PuppetRenderer::from_model_path(&base).unwrap();
    let mut sharp_renderer = PuppetRenderer::from_model_path(&sharp).unwrap();
    let mut lifted_renderer = PuppetRenderer::from_model_path(&lifted).unwrap();
    let base_frame = base_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let sharp_frame = sharp_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let lifted_frame =
        lifted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut happy = BTreeMap::new();
    happy.insert("happy".into(), 1.0);
    let smiled = base_renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(base_frame.checksum(), sharp_frame.checksum());
    assert_ne!(base_frame.checksum(), lifted_frame.checksum());
    assert_ne!(sharp_frame.checksum(), lifted_frame.checksum());
    assert_ne!(base_frame.checksum(), smiled.checksum());
}

#[test]
fn vrm1_rim_fresnel_and_lift_change_the_frame() {
    let base = fixture_vrm1_rim_shape_path("draw");
    let sharp = fixture_vrm1_rim_shape_sharp_path("draw");
    let lifted = fixture_vrm1_rim_shape_lifted_path("draw");
    let base_model = load_model(&base).unwrap();
    let sharp_model = load_model(&sharp).unwrap();
    let lifted_model = load_model(&lifted).unwrap();
    assert!(!base_model.material_rim_shapes[0].enabled);
    assert!(sharp_model.material_rim_shapes[0].enabled);
    assert!((sharp_model.material_rim_shapes[0].fresnel - 8.0).abs() < 1e-5);
    assert!(lifted_model.material_rim_shapes[0].enabled);
    assert!((lifted_model.material_rim_shapes[0].lift - 0.85).abs() < 1e-5);
    let mut base_renderer = PuppetRenderer::from_model_path(&base).unwrap();
    let mut sharp_renderer = PuppetRenderer::from_model_path(&sharp).unwrap();
    let mut lifted_renderer = PuppetRenderer::from_model_path(&lifted).unwrap();
    let base_frame = base_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let sharp_frame = sharp_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let lifted_frame =
        lifted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(base_frame.checksum(), sharp_frame.checksum());
    assert_ne!(base_frame.checksum(), lifted_frame.checksum());
    assert_ne!(sharp_frame.checksum(), lifted_frame.checksum());
}

#[test]
fn rim_lighting_mix_matches_mtoon_formula() {
    assert_eq!(rim_lighting_mix([0.25, 0.5, 0.75], 0.0), [1.0, 1.0, 1.0]);
    assert_eq!(rim_lighting_mix([0.25, 0.5, 0.75], 1.0), [0.25, 0.5, 0.75]);
    let mixed = rim_lighting_mix([0.2, 0.4, 0.6], 0.5);
    assert!((mixed[0] - 0.6).abs() < 1e-5);
    assert!((mixed[1] - 0.7).abs() < 1e-5);
    assert!((mixed[2] - 0.8).abs() < 1e-5);
}

#[test]
fn vrm_rim_lighting_mix_changes_the_frame() {
    let base = fixture_rim_lighting_mix_path("draw");
    let mixed = fixture_rim_lighting_mix_full_path("draw");
    let base_model = load_model(&base).unwrap();
    let mixed_model = load_model(&mixed).unwrap();
    assert!(!base_model.material_rim_shapes[0].lighting_mix_enabled);
    assert!(mixed_model.material_rim_shapes[0].lighting_mix_enabled);
    assert!((mixed_model.material_rim_shapes[0].lighting_mix - 1.0).abs() < 1e-5);
    let mut base_renderer = PuppetRenderer::from_model_path(&base).unwrap();
    let mut mixed_renderer = PuppetRenderer::from_model_path(&mixed).unwrap();
    let base_frame = base_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mixed_frame = mixed_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut happy = BTreeMap::new();
    happy.insert("happy".into(), 1.0);
    let smiled = base_renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(base_frame.checksum(), mixed_frame.checksum());
    assert_ne!(base_frame.checksum(), smiled.checksum());
}

#[test]
fn vrm1_rim_lighting_mix_changes_the_frame() {
    let omitted = fixture_vrm1_rim_lighting_mix_path("draw");
    let mixed = fixture_vrm1_rim_lighting_mix_full_path("draw");
    let zero = fixture_vrm1_rim_lighting_mix_zero_path("draw");
    let omitted_model = load_model(&omitted).unwrap();
    let mixed_model = load_model(&mixed).unwrap();
    let zero_model = load_model(&zero).unwrap();
    assert!(omitted_model.material_rim_shapes[0].lighting_mix_enabled);
    assert!((omitted_model.material_rim_shapes[0].lighting_mix - 1.0).abs() < 1e-5);
    assert!(mixed_model.material_rim_shapes[0].lighting_mix_enabled);
    assert!((mixed_model.material_rim_shapes[0].lighting_mix - 1.0).abs() < 1e-5);
    assert!(zero_model.material_rim_shapes[0].lighting_mix_enabled);
    assert!(zero_model.material_rim_shapes[0].lighting_mix.abs() < 1e-5);
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut mixed_renderer = PuppetRenderer::from_model_path(&mixed).unwrap();
    let mut zero_renderer = PuppetRenderer::from_model_path(&zero).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mixed_frame = mixed_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let zero_frame = zero_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(omitted_frame.checksum(), mixed_frame.checksum());
    assert_ne!(zero_frame.checksum(), mixed_frame.checksum());
}

#[test]
fn outline_lighting_mix_matches_mtoon_formula() {
    // MToon mixes the outline with the surface shading result, not the lighting factor.
    let surface = [0.25, 0.5, 0.75];
    assert_eq!(outline_lighting_mix(surface, 0.0), [1.0, 1.0, 1.0]);
    assert_eq!(outline_lighting_mix(surface, 1.0), surface);
    let mixed = outline_lighting_mix([0.2, 0.4, 0.6], 0.5);
    assert!((mixed[0] - 0.6).abs() < 1e-5);
    assert!((mixed[1] - 0.7).abs() < 1e-5);
    assert!((mixed[2] - 0.8).abs() < 1e-5);
}

#[test]
fn vrm_outline_lighting_mix_changes_the_frame() {
    let base = fixture_outline_lighting_mix_path("draw");
    let mixed = fixture_outline_lighting_mix_full_path("draw");
    let base_model = load_model(&base).unwrap();
    let mixed_model = load_model(&mixed).unwrap();
    assert!(!base_model.material_outline_lighting_mixes[0].enabled);
    assert!(mixed_model.material_outline_lighting_mixes[0].enabled);
    assert!((mixed_model.material_outline_lighting_mixes[0].mix - 1.0).abs() < 1e-5);
    assert!(base_model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "happy")
            && group
                .outline_lighting_mix_binds
                .iter()
                .any(|bind| bind.material_index == 0)
    }));
    let mut base_renderer = PuppetRenderer::from_model_path(&base).unwrap();
    let mut mixed_renderer = PuppetRenderer::from_model_path(&mixed).unwrap();
    let base_frame = base_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mixed_frame = mixed_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut happy = BTreeMap::new();
    happy.insert("happy".into(), 1.0);
    let smiled = base_renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(base_frame.checksum(), mixed_frame.checksum());
    assert_ne!(base_frame.checksum(), smiled.checksum());
}

#[test]
fn vrm1_outline_lighting_mix_changes_the_frame() {
    let omitted = fixture_vrm1_outline_lighting_mix_path("draw");
    let mixed = fixture_vrm1_outline_lighting_mix_full_path("draw");
    let zero = fixture_vrm1_outline_lighting_mix_zero_path("draw");
    let omitted_model = load_model(&omitted).unwrap();
    let mixed_model = load_model(&mixed).unwrap();
    let zero_model = load_model(&zero).unwrap();
    assert!(omitted_model.material_outline_lighting_mixes[0].enabled);
    assert!((omitted_model.material_outline_lighting_mixes[0].mix - 1.0).abs() < 1e-5);
    assert!(mixed_model.material_outline_lighting_mixes[0].enabled);
    assert!((mixed_model.material_outline_lighting_mixes[0].mix - 1.0).abs() < 1e-5);
    assert!(zero_model.material_outline_lighting_mixes[0].enabled);
    assert!(zero_model.material_outline_lighting_mixes[0].mix.abs() < 1e-5);
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut mixed_renderer = PuppetRenderer::from_model_path(&mixed).unwrap();
    let mut zero_renderer = PuppetRenderer::from_model_path(&zero).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mixed_frame = mixed_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let zero_frame = zero_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(omitted_frame.checksum(), mixed_frame.checksum());
    assert_ne!(zero_frame.checksum(), mixed_frame.checksum());
}

#[test]
fn gi_lighting_matches_mtoon_formula() {
    assert!((convert_vrm0_gi_equalization(0.1) - 0.9).abs() < 1e-5);
    assert!((convert_vrm0_gi_equalization(0.0) - 1.0).abs() < 1e-5);
    let up = raw_gi([0.0, 1.0, 0.0]);
    let down = raw_gi([0.0, -1.0, 0.0]);
    let uniformed = [
        (up[0] + down[0]) * 0.5,
        (up[1] + down[1]) * 0.5,
        (up[2] + down[2]) * 0.5,
    ];
    assert_eq!(gi_lighting([0.0, 1.0, 0.0], 0.0), up);
    let equalized = gi_lighting([0.0, 1.0, 0.0], 1.0);
    assert!((equalized[0] - uniformed[0]).abs() < 1e-5);
    assert!((equalized[1] - uniformed[1]).abs() < 1e-5);
    assert!((equalized[2] - uniformed[2]).abs() < 1e-5);
    let mixed = gi_lighting([0.0, 1.0, 0.0], 0.5);
    assert!((mixed[0] - (up[0] + uniformed[0]) * 0.5).abs() < 1e-5);
}

#[test]
fn vrm_gi_equalization_changes_the_frame() {
    let base = fixture_gi_path("draw");
    let mixed = fixture_gi_full_path("draw");
    let base_model = load_model(&base).unwrap();
    let mixed_model = load_model(&mixed).unwrap();
    assert!(!base_model.material_gis[0].enabled);
    assert!(mixed_model.material_gis[0].enabled);
    assert!((mixed_model.material_gis[0].equalization - 1.0).abs() < 1e-5);
    assert!(base_model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "happy")
            && group.gi_binds.iter().any(|bind| bind.material_index == 0)
    }));
    let mut base_renderer = PuppetRenderer::from_model_path(&base).unwrap();
    let mut mixed_renderer = PuppetRenderer::from_model_path(&mixed).unwrap();
    let base_frame = base_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mixed_frame = mixed_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut happy = BTreeMap::new();
    happy.insert("happy".into(), 1.0);
    let smiled = base_renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(base_frame.checksum(), mixed_frame.checksum());
    assert_ne!(base_frame.checksum(), smiled.checksum());
}

#[test]
fn vrm1_gi_equalization_changes_the_frame() {
    let omitted = fixture_vrm1_gi_path("draw");
    let zero = fixture_vrm1_gi_zero_path("draw");
    let omitted_model = load_model(&omitted).unwrap();
    let zero_model = load_model(&zero).unwrap();
    assert!(omitted_model.material_gis[0].enabled);
    assert!((omitted_model.material_gis[0].equalization - 0.9).abs() < 1e-5);
    assert!(zero_model.material_gis[0].enabled);
    assert!(zero_model.material_gis[0].equalization.abs() < 1e-5);
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut zero_renderer = PuppetRenderer::from_model_path(&zero).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let zero_frame = zero_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(omitted_frame.checksum(), zero_frame.checksum());
}

#[test]
fn perturb_normal_matches_tangent_space() {
    let flat = perturb_normal(
        [0.0, 0.0, 1.0],
        [1.0, 0.0, 0.0, 1.0],
        [128.0 / 255.0, 128.0 / 255.0, 1.0],
        1.0,
    );
    assert!(flat[2] > 0.99);
    let tilted = perturb_normal(
        [0.0, 0.0, 1.0],
        [1.0, 0.0, 0.0, 1.0],
        [229.0 / 255.0, 128.0 / 255.0, 204.0 / 255.0],
        1.0,
    );
    assert!(tilted[0] > 0.5);
    let scaled = perturb_normal(
        [0.0, 0.0, 1.0],
        [1.0, 0.0, 0.0, 1.0],
        [229.0 / 255.0, 128.0 / 255.0, 204.0 / 255.0],
        0.0,
    );
    assert!(scaled[2] > 0.99);
}

#[test]
fn vrm_normal_map_changes_the_frame() {
    let base = fixture_normal_map_path("draw");
    let mapped = fixture_normal_map_full_path("draw");
    let base_model = load_model(&base).unwrap();
    let mapped_model = load_model(&mapped).unwrap();
    assert_eq!(base_model.material_normal_textures, vec![None]);
    assert_eq!(mapped_model.material_normal_textures, vec![Some(1)]);
    assert!((mapped_model.material_normal_scales[0] - 1.0).abs() < 1e-5);
    assert!(base_model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "happy")
            && group
                .normal_scale_binds
                .iter()
                .any(|bind| bind.material_index == 0)
    }));
    let mut base_renderer = PuppetRenderer::from_model_path(&base).unwrap();
    let mut mapped_renderer = PuppetRenderer::from_model_path(&mapped).unwrap();
    let base_frame = base_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mapped_frame =
        mapped_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut happy = BTreeMap::new();
    happy.insert("happy".into(), 1.0);
    let smiled = mapped_renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(base_frame.checksum(), mapped_frame.checksum());
    assert_ne!(mapped_frame.checksum(), smiled.checksum());
}

#[test]
fn vrm1_normal_map_changes_the_frame() {
    let omitted = fixture_vrm1_normal_map_omitted_path("draw");
    let mapped = fixture_vrm1_normal_map_path("draw");
    let zero = fixture_vrm1_normal_map_zero_path("draw");
    let omitted_model = load_model(&omitted).unwrap();
    let mapped_model = load_model(&mapped).unwrap();
    let zero_model = load_model(&zero).unwrap();
    assert_eq!(omitted_model.material_normal_textures, vec![None]);
    assert_eq!(mapped_model.material_normal_textures, vec![Some(1)]);
    assert!((mapped_model.material_normal_scales[0] - 1.0).abs() < 1e-5);
    assert_eq!(zero_model.material_normal_textures, vec![Some(1)]);
    assert!(zero_model.material_normal_scales[0].abs() < 1e-5);
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut mapped_renderer = PuppetRenderer::from_model_path(&mapped).unwrap();
    let mut zero_renderer = PuppetRenderer::from_model_path(&zero).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mapped_frame =
        mapped_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let zero_frame = zero_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(omitted_frame.checksum(), mapped_frame.checksum());
    assert_ne!(mapped_frame.checksum(), zero_frame.checksum());
}

#[test]
fn light_color_attenuation_matches_mtoon_formula() {
    let sky = [0.42, 0.46, 0.52];
    assert_eq!(light_color_attenuation(sky, 0.0), sky);
    let attenuated = light_color_attenuation(sky, 1.0);
    assert!((attenuated[0] - 0.52).abs() < 1e-5);
    assert!((attenuated[1] - 0.52).abs() < 1e-5);
    assert!((attenuated[2] - 0.52).abs() < 1e-5);
    let mixed = light_color_attenuation(sky, 0.5);
    assert!((mixed[0] - 0.47).abs() < 1e-5);
    assert!((mixed[1] - 0.49).abs() < 1e-5);
    assert!((mixed[2] - 0.52).abs() < 1e-5);
}

#[test]
fn vrm_light_color_attenuation_changes_the_frame() {
    let base = fixture_light_color_attenuation_path("draw");
    let attenuated = fixture_light_color_attenuation_full_path("draw");
    let zero = fixture_light_color_attenuation_zero_path("draw");
    let base_model = load_model(&base).unwrap();
    let attenuated_model = load_model(&attenuated).unwrap();
    let zero_model = load_model(&zero).unwrap();
    assert!(!base_model.material_light_color_attenuations[0].enabled);
    assert!(attenuated_model.material_light_color_attenuations[0].enabled);
    assert!((attenuated_model.material_light_color_attenuations[0].attenuation - 1.0).abs() < 1e-5);
    assert!(zero_model.material_light_color_attenuations[0].enabled);
    assert!(
        zero_model.material_light_color_attenuations[0]
            .attenuation
            .abs()
            < 1e-5
    );
    assert!(base_model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "happy")
            && group
                .light_color_attenuation_binds
                .iter()
                .any(|bind| bind.material_index == 0)
    }));
    let mut base_renderer = PuppetRenderer::from_model_path(&base).unwrap();
    let mut attenuated_renderer = PuppetRenderer::from_model_path(&attenuated).unwrap();
    let mut zero_renderer = PuppetRenderer::from_model_path(&zero).unwrap();
    let base_frame = base_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let attenuated_frame =
        attenuated_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let zero_frame = zero_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut happy = BTreeMap::new();
    happy.insert("happy".into(), 1.0);
    let smiled = base_renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(base_frame.checksum(), attenuated_frame.checksum());
    assert_eq!(base_frame.checksum(), zero_frame.checksum());
    assert_ne!(base_frame.checksum(), smiled.checksum());
}

#[test]
fn vrm1_light_color_attenuation_is_ignored() {
    let base = fixture_vrm1_light_color_attenuation_path("draw");
    let leftover = fixture_vrm1_light_color_attenuation_full_path("draw");
    let base_model = load_model(&base).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert!(!base_model.material_light_color_attenuations[0].enabled);
    assert!(base_model.material_light_color_attenuations[0].vrm1);
    assert!(!leftover_model.material_light_color_attenuations[0].enabled);
    assert!(leftover_model.material_light_color_attenuations[0].vrm1);
    let mut base_renderer = PuppetRenderer::from_model_path(&base).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let base_frame = base_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(base_frame.checksum(), leftover_frame.checksum());
}

#[test]
fn receive_shadow_factor_matches_mtoon_formula() {
    assert!((receive_shadow_factor(1.0, false, 0.0, false) - 1.0).abs() < 1e-5);
    assert!((receive_shadow_factor(1.0, true, 1.0, false) - 1.0).abs() < 1e-5);
    assert!(receive_shadow_factor(1.0, true, 0.0, false).abs() < 1e-5);
    assert!(receive_shadow_factor(0.5, true, 0.0, false).abs() < 1e-5);
    assert!(receive_shadow_factor(0.0, true, 0.0, false).abs() < 1e-5);
    assert!((receive_shadow_factor(0.0, true, 0.5, false) - 0.5).abs() < 1e-5);
    assert!((receive_shadow_factor(1.0, true, 0.5, false) - 0.25).abs() < 1e-5);
    assert!((receive_shadow_factor(0.0, true, 0.4, true) - 0.4).abs() < 1e-5);
    assert!((vrm0_receive_shadow_rate(1.0, 1.0) - 1.0).abs() < 1e-5);
    assert!(vrm0_receive_shadow_rate(1.0, 0.0).abs() < 1e-5);
    assert!((vrm0_receive_shadow_rate(0.5, 0.5) - 0.25).abs() < 1e-5);
    assert!(
        (receive_shadow_factor(vrm0_receive_shadow_rate(1.0, 0.0), true, 0.5, false) - 0.5).abs()
            < 1e-5
    );
}

#[test]
fn vrm_receive_shadow_changes_the_frame() {
    let base = fixture_receive_shadow_path("draw");
    let shadowed = fixture_receive_shadow_full_path("draw");
    let base_model = load_model(&base).unwrap();
    let shadowed_model = load_model(&shadowed).unwrap();
    assert!(!base_model.material_receive_shadows[0].enabled);
    assert!(shadowed_model.material_receive_shadows[0].enabled);
    assert!((shadowed_model.material_receive_shadows[0].rate - 1.0).abs() < 1e-5);
    assert!(base_model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "happy")
            && group
                .receive_shadow_binds
                .iter()
                .any(|bind| bind.material_index == 0)
    }));
    let mut base_renderer = PuppetRenderer::from_model_path(&base).unwrap();
    let mut shadowed_renderer = PuppetRenderer::from_model_path(&shadowed).unwrap();
    let base_frame = base_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let shadowed_frame =
        shadowed_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut happy = BTreeMap::new();
    happy.insert("happy".into(), 1.0);
    let smiled = shadowed_renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(base_frame.checksum(), shadowed_frame.checksum());
    assert_ne!(shadowed_frame.checksum(), smiled.checksum());
}

#[test]
fn vrm1_receive_shadow_changes_the_frame() {
    let vrm0_omitted = fixture_receive_shadow_path("draw");
    let vrm1 = fixture_vrm1_receive_shadow_path("draw");
    let ignored = fixture_vrm1_receive_shadow_zero_path("draw");
    let vrm0_model = load_model(&vrm0_omitted).unwrap();
    let vrm1_model = load_model(&vrm1).unwrap();
    let ignored_model = load_model(&ignored).unwrap();
    assert!(!vrm0_model.material_receive_shadows[0].enabled);
    assert!(vrm1_model.material_receive_shadows[0].enabled);
    assert!(vrm1_model.material_receive_shadows[0].vrm1);
    assert!(ignored_model.material_receive_shadows[0].enabled);
    assert!(ignored_model.material_receive_shadows[0].vrm1);
    let mut vrm0_renderer = PuppetRenderer::from_model_path(&vrm0_omitted).unwrap();
    let mut vrm1_renderer = PuppetRenderer::from_model_path(&vrm1).unwrap();
    let mut ignored_renderer = PuppetRenderer::from_model_path(&ignored).unwrap();
    let vrm0_frame = vrm0_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vrm1_frame = vrm1_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let ignored_frame =
        ignored_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(vrm0_frame.checksum(), vrm1_frame.checksum());
    assert_eq!(vrm1_frame.checksum(), ignored_frame.checksum());
}

#[test]
fn vrm_receive_shadow_multiply_changes_the_frame() {
    let omitted = fixture_receive_shadow_full_path("draw");
    let white = fixture_receive_shadow_multiply_path("draw");
    let black = fixture_receive_shadow_multiply_zero_path("draw");
    let omitted_model = load_model(&omitted).unwrap();
    let white_model = load_model(&white).unwrap();
    let black_model = load_model(&black).unwrap();
    assert_eq!(omitted_model.material_receive_shadows[0].texture, None);
    assert_eq!(white_model.material_receive_shadows[0].texture, Some(1));
    assert_eq!(black_model.material_receive_shadows[0].texture, Some(1));
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut white_renderer = PuppetRenderer::from_model_path(&white).unwrap();
    let mut black_renderer = PuppetRenderer::from_model_path(&black).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let white_frame = white_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let black_frame = black_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(omitted_frame.checksum(), white_frame.checksum());
    assert_ne!(white_frame.checksum(), black_frame.checksum());
}

#[test]
fn vrm1_receive_shadow_multiply_is_ignored() {
    let base = fixture_vrm1_receive_shadow_path("draw");
    let leftover = fixture_vrm1_receive_shadow_multiply_zero_path("draw");
    let base_model = load_model(&base).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(base_model.material_receive_shadows[0].texture, None);
    assert_eq!(leftover_model.material_receive_shadows[0].texture, None);
    assert!(leftover_model.material_receive_shadows[0].vrm1);
    let mut base_renderer = PuppetRenderer::from_model_path(&base).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let base_frame = base_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(base_frame.checksum(), leftover_frame.checksum());
}

#[test]
fn vrm_matcap_texture_changes_the_frame() {
    let full = fixture_matcap_texture_path("draw");
    let zero = fixture_matcap_texture_zero_path("draw");
    let full_model = load_model(&full).unwrap();
    let zero_model = load_model(&zero).unwrap();
    assert_eq!(full_model.material_matcap_textures, vec![Some(1)]);
    assert_eq!(zero_model.material_matcap_textures, vec![Some(1)]);
    let mut full_renderer = PuppetRenderer::from_model_path(&full).unwrap();
    let mut zero_renderer = PuppetRenderer::from_model_path(&zero).unwrap();
    let full_frame = full_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let zero_frame = zero_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(full_frame.checksum(), zero_frame.checksum());
}

#[test]
fn vrm1_matcap_texture_changes_the_frame() {
    let full = fixture_vrm1_matcap_texture_path("draw");
    let zero = fixture_vrm1_matcap_texture_zero_path("draw");
    let full_model = load_model(&full).unwrap();
    let zero_model = load_model(&zero).unwrap();
    assert_eq!(full_model.material_matcap_textures, vec![Some(1)]);
    assert_eq!(zero_model.material_matcap_textures, vec![Some(1)]);
    let mut full_renderer = PuppetRenderer::from_model_path(&full).unwrap();
    let mut zero_renderer = PuppetRenderer::from_model_path(&zero).unwrap();
    let full_frame = full_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let zero_frame = zero_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(full_frame.checksum(), zero_frame.checksum());
}

#[test]
fn vrm_emission_multiply_changes_the_frame() {
    let full = fixture_emission_multiply_path("draw");
    let zero = fixture_emission_multiply_zero_path("draw");
    let full_model = load_model(&full).unwrap();
    let zero_model = load_model(&zero).unwrap();
    assert_eq!(full_model.material_emission_textures, vec![Some(1)]);
    assert_eq!(zero_model.material_emission_textures, vec![Some(1)]);
    let mut full_renderer = PuppetRenderer::from_model_path(&full).unwrap();
    let mut zero_renderer = PuppetRenderer::from_model_path(&zero).unwrap();
    let full_frame = full_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let zero_frame = zero_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(full_frame.checksum(), zero_frame.checksum());
}

#[test]
fn vrm1_emission_multiply_changes_the_frame() {
    let full = fixture_vrm1_emission_multiply_path("draw");
    let zero = fixture_vrm1_emission_multiply_zero_path("draw");
    let full_model = load_model(&full).unwrap();
    let zero_model = load_model(&zero).unwrap();
    assert_eq!(full_model.material_emission_textures, vec![Some(1)]);
    assert_eq!(zero_model.material_emission_textures, vec![Some(1)]);
    let mut full_renderer = PuppetRenderer::from_model_path(&full).unwrap();
    let mut zero_renderer = PuppetRenderer::from_model_path(&zero).unwrap();
    let full_frame = full_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let zero_frame = zero_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(full_frame.checksum(), zero_frame.checksum());
}

#[test]
fn vrm_uv_animation_changes_the_frame() {
    let path = fixture_uv_animation_path("draw");
    let masked = fixture_uv_animation_masked_zero_path("draw");
    let model = load_model(&path).unwrap();
    let masked_model = load_model(&masked).unwrap();
    assert_eq!(model.material_uv_animations[0].scroll, [1.0, 0.0]);
    assert!(!model.material_uv_animations[0].mask_blue);
    assert!(model.material_uv_animations[0].scroll_first);
    assert_eq!(masked_model.material_uv_animations[0].mask_texture, Some(1));
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let mut masked_renderer = PuppetRenderer::from_model_path(&masked).unwrap();
    let start = renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.0);
    let later = renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.5);
    let masked_later =
        masked_renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.5);
    assert_ne!(start.checksum(), later.checksum());
    assert_eq!(start.checksum(), masked_later.checksum());
}

#[test]
fn vrm1_uv_animation_changes_the_frame() {
    let path = fixture_vrm1_uv_animation_path("draw");
    let masked = fixture_vrm1_uv_animation_masked_zero_path("draw");
    let model = load_model(&path).unwrap();
    let masked_model = load_model(&masked).unwrap();
    assert_eq!(model.material_uv_animations[0].scroll, [1.0, 0.0]);
    assert!(model.material_uv_animations[0].mask_blue);
    assert!(!model.material_uv_animations[0].scroll_first);
    assert_eq!(masked_model.material_uv_animations[0].mask_texture, Some(1));
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let mut masked_renderer = PuppetRenderer::from_model_path(&masked).unwrap();
    let start = renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.0);
    let later = renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.5);
    let masked_later =
        masked_renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.5);
    assert_ne!(start.checksum(), later.checksum());
    assert_eq!(start.checksum(), masked_later.checksum());
}

#[test]
fn vrm_uv_animation_scroll_y_changes_the_frame() {
    let path = fixture_uv_animation_scroll_y_path("draw");
    let model = load_model(&path).unwrap();
    assert_eq!(model.material_uv_animations[0].scroll, [0.0, -1.0]);
    assert!(model.material_uv_animations[0].scroll_first);
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let start = renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.0);
    let later = renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.5);
    assert_ne!(start.checksum(), later.checksum());
}

#[test]
fn vrm_uv_animation_rotation_changes_the_frame() {
    let path = fixture_uv_animation_rotation_path("draw");
    let model = load_model(&path).unwrap();
    assert!((model.material_uv_animations[0].rotation - std::f32::consts::FRAC_PI_2).abs() < 1e-5);
    assert!(model.material_uv_animations[0].scroll_first);
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let start = renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.0);
    let later = renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 1.0);
    assert_ne!(start.checksum(), later.checksum());
}

#[test]
fn vrm1_uv_animation_scroll_y_changes_the_frame() {
    let path = fixture_vrm1_uv_animation_scroll_y_path("draw");
    let model = load_model(&path).unwrap();
    assert_eq!(model.material_uv_animations[0].scroll, [0.0, 1.0]);
    assert!(!model.material_uv_animations[0].scroll_first);
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let start = renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.0);
    let later = renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.5);
    assert_ne!(start.checksum(), later.checksum());
}

#[test]
fn vrm1_uv_animation_rotation_changes_the_frame() {
    let path = fixture_vrm1_uv_animation_rotation_path("draw");
    let model = load_model(&path).unwrap();
    assert!((model.material_uv_animations[0].rotation - std::f32::consts::FRAC_PI_2).abs() < 1e-5);
    assert!(!model.material_uv_animations[0].scroll_first);
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let start = renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.0);
    let later = renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 1.0);
    assert_ne!(start.checksum(), later.checksum());
}

#[test]
fn vrm_morph_normal_deltas_change_the_frame() {
    let path = fixture_normal_path("draw");
    let model = load_model(&path).unwrap();
    assert!(model.primitives.iter().any(|primitive| {
        primitive.morphs.iter().any(|morph| {
            morph.name == "A"
                && morph
                    .normal_deltas
                    .iter()
                    .any(|delta| delta.iter().any(|channel| channel.abs() > 0.0))
        })
    }));
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let idle = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut happy = BTreeMap::new();
    happy.insert("happy".into(), 1.0);
    let smiled = renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut speaking = BTreeMap::new();
    speaking.insert("A".into(), 1.0);
    let spoken = renderer.render("vrm", &speaking, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(idle.checksum(), smiled.checksum());
    assert_ne!(idle.checksum(), spoken.checksum());
}

#[test]
fn vrm1_morph_normal_deltas_change_the_frame() {
    let path = fixture_vrm1_normal_path("draw");
    let model = load_model(&path).unwrap();
    assert!(model.primitives.iter().any(|primitive| {
        primitive.morphs.iter().any(|morph| {
            morph.name == "A"
                && morph
                    .normal_deltas
                    .iter()
                    .any(|delta| delta.iter().any(|channel| channel.abs() > 0.0))
        })
    }));
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let idle = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut mapped = BTreeMap::new();
    mapped.insert("happy".into(), 1.0);
    let smiled = renderer.render("vrm", &mapped, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut speaking = BTreeMap::new();
    speaking.insert("aa".into(), 1.0);
    let spoken = renderer.render("vrm", &speaking, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(idle.checksum(), smiled.checksum());
    assert_ne!(idle.checksum(), spoken.checksum());
}

#[test]
fn vrm_binary_expression_snaps_the_frame() {
    let path = fixture_binary_path("draw");
    let model = load_model(&path).unwrap();
    assert!(model
        .groups
        .iter()
        .any(|group| { group.names.iter().any(|name| name == "happy") && group.is_binary }));
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let idle = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut half = BTreeMap::new();
    half.insert("happy".into(), 0.4);
    let below = renderer.render("vrm", &half, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut snap = BTreeMap::new();
    snap.insert("happy".into(), 0.6);
    let above = renderer.render("vrm", &snap, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut full = BTreeMap::new();
    full.insert("happy".into(), 1.0);
    let smiled = renderer.render("vrm", &full, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(idle.checksum(), below.checksum());
    assert_eq!(above.checksum(), smiled.checksum());
    assert_ne!(idle.checksum(), smiled.checksum());
}

#[test]
fn vrm1_binary_expression_snaps_the_frame() {
    let path = fixture_vrm1_binary_path("draw");
    let model = load_model(&path).unwrap();
    assert!(model
        .groups
        .iter()
        .any(|group| { group.names.iter().any(|name| name == "happy") && group.is_binary }));
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let idle = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut half = BTreeMap::new();
    half.insert("happy".into(), 0.4);
    let below = renderer.render("vrm", &half, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut snap = BTreeMap::new();
    snap.insert("happy".into(), 0.6);
    let above = renderer.render("vrm", &snap, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut full = BTreeMap::new();
    full.insert("happy".into(), 1.0);
    let smiled = renderer.render("vrm", &full, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(idle.checksum(), below.checksum());
    assert_eq!(above.checksum(), smiled.checksum());
    assert_ne!(idle.checksum(), smiled.checksum());
}

#[test]
fn vrm1_expression_override_blocks_blink_and_mouth() {
    let path = fixture_vrm1_override_path("draw");
    let model = load_model(&path).unwrap();
    assert!(model.groups.iter().any(|group| {
        group.names.iter().any(|name| name == "happy")
            && group.override_blink == upap_render::ExpressionOverride::Block
            && group.override_mouth == upap_render::ExpressionOverride::Block
    }));
    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let idle = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut blink = BTreeMap::new();
    blink.insert("blinkLeft".into(), 1.0);
    let blinked = renderer.render("vrm", &blink, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut happy = BTreeMap::new();
    happy.insert("happy".into(), 1.0);
    let smiled = renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut happy_blink = happy.clone();
    happy_blink.insert("blinkLeft".into(), 1.0);
    let blocked_blink = renderer.render("vrm", &happy_blink, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut happy_mouth = happy.clone();
    happy_mouth.insert("aa".into(), 1.0);
    let blocked_mouth = renderer.render("vrm", &happy_mouth, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(idle.checksum(), blinked.checksum());
    assert_ne!(idle.checksum(), smiled.checksum());
    assert_eq!(smiled.checksum(), blocked_blink.checksum());
    assert_eq!(smiled.checksum(), blocked_mouth.checksum());
}

#[test]
fn vrm0_shading_conversion_matches_univrm_defaults() {
    let (shift, toony) = convert_vrm0_shading(0.9, 0.0);
    assert!((shift + 0.05).abs() < 1e-5);
    assert!((toony - 0.95).abs() < 1e-5);
    assert!((mtoon_shading(0.0, 0.0, 1.0) - 1.0).abs() < 1e-5);
    assert!((mtoon_shading(-0.2, 0.0, 1.0) - 0.0).abs() < 1e-5);
    assert!((vrm0_shading_grade_factor(1.0, 1.0) - 1.0).abs() < 1e-5);
    assert!((vrm0_shading_grade_factor(0.0, 1.0) - 0.0).abs() < 1e-5);
    assert!((vrm0_shading_grade_factor(128.0 / 255.0, 1.0) - 128.0 / 255.0).abs() < 1e-5);
    assert!(
        vrm0_mtoon_shading(0.75, -0.5, 0.0, 1.0, 1.0)
            > vrm0_mtoon_shading(0.75, -0.5, 0.0, 0.5, 1.0)
    );
    assert!(
        vrm0_mtoon_shading(0.75, -0.5, 0.0, 1.0, 1.0)
            > vrm0_mtoon_shading(0.75, -0.5, 0.0, 1.0, 0.0)
    );
}

#[test]
fn vrm_shading_shift_and_toony_change_the_frame() {
    let base = fixture_shading_base_path("draw");
    let shaded = fixture_shading_path("draw");
    let shifted = fixture_shading_shifted_path("draw");
    let base_model = load_model(&base).unwrap();
    let shaded_model = load_model(&shaded).unwrap();
    let shifted_model = load_model(&shifted).unwrap();
    assert!(!base_model.material_shadings[0].enabled);
    assert!(shaded_model.material_shadings[0].enabled);
    assert!(shaded_model.material_shadings[0].vrm0);
    assert!(shaded_model.material_shadings[0].shift.abs() < 1e-5);
    assert!((shaded_model.material_shadings[0].toony - 0.9).abs() < 1e-5);
    assert!((shifted_model.material_shadings[0].shift - 0.8).abs() < 1e-5);
    assert!(shifted_model.material_shadings[0].toony.abs() < 1e-5);
    assert!(shifted_model.material_shadings[0].enabled);
    let mut base_renderer = PuppetRenderer::from_model_path(&base).unwrap();
    let mut shaded_renderer = PuppetRenderer::from_model_path(&shaded).unwrap();
    let mut shifted_renderer = PuppetRenderer::from_model_path(&shifted).unwrap();
    let base_frame = base_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let shaded_frame =
        shaded_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let shifted_frame =
        shifted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mut happy = BTreeMap::new();
    happy.insert("happy".into(), 1.0);
    let smiled = shaded_renderer.render("vrm", &happy, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(base_frame.checksum(), shaded_frame.checksum());
    assert_ne!(shaded_frame.checksum(), shifted_frame.checksum());
    assert_ne!(shaded_frame.checksum(), smiled.checksum());
}

#[test]
fn vrm1_shading_shift_and_toony_change_the_frame() {
    let base = fixture_vrm1_shading_base_path("draw");
    let shaded = fixture_vrm1_shading_path("draw");
    let shifted = fixture_vrm1_shading_shifted_path("draw");
    let base_model = load_model(&base).unwrap();
    let shaded_model = load_model(&shaded).unwrap();
    let shifted_model = load_model(&shifted).unwrap();
    assert!(!base_model.material_shadings[0].enabled);
    assert!(shaded_model.material_shadings[0].enabled);
    assert!(!shaded_model.material_shadings[0].vrm0);
    assert!(shaded_model.material_shadings[0].shift.abs() < 1e-5);
    assert!((shaded_model.material_shadings[0].toony - 0.9).abs() < 1e-5);
    assert!((shifted_model.material_shadings[0].shift + 0.9).abs() < 1e-5);
    let mut base_renderer = PuppetRenderer::from_model_path(&base).unwrap();
    let mut shaded_renderer = PuppetRenderer::from_model_path(&shaded).unwrap();
    let mut shifted_renderer = PuppetRenderer::from_model_path(&shifted).unwrap();
    let base_frame = base_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let shaded_frame =
        shaded_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let shifted_frame =
        shifted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(base_frame.checksum(), shaded_frame.checksum());
    assert_ne!(shaded_frame.checksum(), shifted_frame.checksum());
}

#[test]
fn vrm_shading_shift_texture_changes_the_frame() {
    let full = fixture_shading_shift_texture_path("draw");
    let zero = fixture_shading_shift_texture_zero_path("draw");
    let mid = fixture_shading_shift_texture_mid_path("draw");
    let full_model = load_model(&full).unwrap();
    let zero_model = load_model(&zero).unwrap();
    let mid_model = load_model(&mid).unwrap();
    assert_eq!(full_model.material_shadings[0].grade_texture, Some(1));
    assert_eq!(zero_model.material_shadings[0].grade_texture, Some(1));
    assert_eq!(mid_model.material_shadings[0].grade_texture, Some(1));
    assert!((full_model.material_shadings[0].grade_rate - 1.0).abs() < 1e-5);
    assert!(full_model.material_shadings[0].enabled);
    assert!(full_model.material_shadings[0].vrm0);
    let mut full_renderer = PuppetRenderer::from_model_path(&full).unwrap();
    let mut zero_renderer = PuppetRenderer::from_model_path(&zero).unwrap();
    let mut mid_renderer = PuppetRenderer::from_model_path(&mid).unwrap();
    let full_frame = full_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let zero_frame = zero_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mid_frame = mid_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(full_frame.checksum(), zero_frame.checksum());
    assert_ne!(full_frame.checksum(), mid_frame.checksum());
    assert_ne!(zero_frame.checksum(), mid_frame.checksum());
}

#[test]
fn vrm1_shading_shift_texture_changes_the_frame() {
    let full = fixture_vrm1_shading_shift_texture_path("draw");
    let zero = fixture_vrm1_shading_shift_texture_zero_path("draw");
    let mid = fixture_vrm1_shading_shift_texture_mid_path("draw");
    let full_model = load_model(&full).unwrap();
    let zero_model = load_model(&zero).unwrap();
    let mid_model = load_model(&mid).unwrap();
    assert_eq!(full_model.material_shadings[0].shift_texture, Some(1));
    assert_eq!(zero_model.material_shadings[0].shift_texture, Some(1));
    assert_eq!(mid_model.material_shadings[0].shift_texture, Some(1));
    assert!((full_model.material_shadings[0].shift_scale - 1.0).abs() < 1e-5);
    assert!(full_model.material_shadings[0].enabled);
    assert!(!full_model.material_shadings[0].vrm0);
    let mut full_renderer = PuppetRenderer::from_model_path(&full).unwrap();
    let mut zero_renderer = PuppetRenderer::from_model_path(&zero).unwrap();
    let mut mid_renderer = PuppetRenderer::from_model_path(&mid).unwrap();
    let full_frame = full_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let zero_frame = zero_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mid_frame = mid_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(full_frame.checksum(), zero_frame.checksum());
    assert_ne!(mid_frame.checksum(), zero_frame.checksum());
    // Linear 128/255 plus shift -0.9 lights the fixture; sRGB decoding would not.
    assert_eq!(full_frame.checksum(), mid_frame.checksum());
}

#[test]
fn vrm_spring_bones_change_the_frame() {
    let path = fixture_spring_path("draw");
    let omitted = fixture_spring_omitted_path("draw");
    let collider = fixture_spring_collider_path("draw");
    let model = load_model(&path).unwrap();
    let omitted_model = load_model(&omitted).unwrap();
    let collider_model = load_model(&collider).unwrap();
    assert!(model.springs.declared);
    assert!(!model.springs.vrm1);
    assert_eq!(model.springs.chains.len(), 1);
    assert_eq!(model.springs.chains[0].joints.len(), 2);
    assert_eq!(model.springs.chains[0].joints[0].node, 2);
    assert!((model.springs.chains[0].joints[0].stiffness - 0.08).abs() < 1e-5);
    assert!(!omitted_model.springs.declared);
    assert_eq!(collider_model.springs.colliders.len(), 1);

    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut collider_renderer = PuppetRenderer::from_model_path(&collider).unwrap();
    let start = renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.0);
    let later = renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.5);
    let omitted_start =
        omitted_renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.0);
    let omitted_later =
        omitted_renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.5);
    let _collider_start =
        collider_renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.0);
    let collider_later =
        collider_renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.5);
    assert_eq!(start.checksum(), omitted_start.checksum());
    assert_ne!(start.checksum(), later.checksum());
    assert_eq!(omitted_start.checksum(), omitted_later.checksum());
    assert_ne!(later.checksum(), collider_later.checksum());
}

#[test]
fn vrm1_spring_bones_use_vrmc_spring_bone() {
    let path = fixture_vrm1_spring_path("draw");
    let omitted = fixture_vrm1_spring_omitted_path("draw");
    let leftover = fixture_vrm1_spring_leftover_path("draw");
    let collider = fixture_vrm1_spring_collider_path("draw");
    let model = load_model(&path).unwrap();
    let omitted_model = load_model(&omitted).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    let collider_model = load_model(&collider).unwrap();
    assert!(model.springs.declared);
    assert!(model.springs.vrm1);
    assert_eq!(model.springs.chains.len(), 1);
    assert_eq!(model.springs.chains[0].joints.len(), 1);
    assert_eq!(model.springs.chains[0].joints[0].node, 2);
    assert_eq!(model.springs.chains[0].tail, Some(3));
    assert!((model.springs.chains[0].joints[0].stiffness - 0.08).abs() < 1e-5);
    assert!(!omitted_model.springs.declared);
    assert!(leftover_model.springs.vrm1);
    assert!(!leftover_model.springs.declared);
    assert_eq!(collider_model.springs.colliders.len(), 1);

    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let mut collider_renderer = PuppetRenderer::from_model_path(&collider).unwrap();
    let start = renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.0);
    let later = renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.5);
    let omitted_later =
        omitted_renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.5);
    let leftover_start =
        leftover_renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.0);
    let leftover_later =
        leftover_renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.5);
    let _collider_start =
        collider_renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.0);
    let collider_later =
        collider_renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.5);
    assert_ne!(start.checksum(), later.checksum());
    assert_eq!(start.checksum(), omitted_later.checksum());
    assert_eq!(leftover_start.checksum(), leftover_later.checksum());
    assert_ne!(later.checksum(), collider_later.checksum());

    let mut sim = SpringSim::new(&model.springs);
    let rest = sim.model_local_rotations(&model, 0.0);
    let posed = sim.model_local_rotations(&model, 0.5);
    assert_eq!(
        rest[3], posed[3],
        "VRM 1.0 tail joint must not rotate on its own"
    );
    assert_ne!(
        rest[2], posed[2],
        "VRM 1.0 simulated joint should rotate toward the tail"
    );
}

#[test]
fn vrm_spring_center_uses_center_space_inertia() {
    let centered = fixture_spring_center_path("draw");
    let world = fixture_spring_head_path("draw");
    let centered_model = load_model(&centered).unwrap();
    let world_model = load_model(&world).unwrap();
    assert_eq!(centered_model.springs.chains[0].center, Some(1));
    assert_eq!(world_model.springs.chains[0].center, None);

    let mut yaw = BTreeMap::new();
    yaw.insert("Head.yaw".into(), 28.0);
    let mut centered_renderer = PuppetRenderer::from_model_path(&centered).unwrap();
    let mut world_renderer = PuppetRenderer::from_model_path(&world).unwrap();
    let _centered_start =
        centered_renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.0);
    let _world_start =
        world_renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.0);
    let centered_later =
        centered_renderer.render_at("vrm", &yaw, DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.5);
    let world_later = world_renderer.render_at("vrm", &yaw, DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.5);
    assert_ne!(centered_later.checksum(), world_later.checksum());
}

#[test]
fn vrm1_spring_center_uses_center_space_inertia() {
    let centered = fixture_vrm1_spring_center_path("draw");
    let world = fixture_vrm1_spring_head_path("draw");
    let centered_model = load_model(&centered).unwrap();
    let world_model = load_model(&world).unwrap();
    assert_eq!(centered_model.springs.chains[0].center, Some(1));
    assert_eq!(world_model.springs.chains[0].center, None);

    let mut yaw = BTreeMap::new();
    yaw.insert("Head.yaw".into(), 28.0);
    let mut centered_renderer = PuppetRenderer::from_model_path(&centered).unwrap();
    let mut world_renderer = PuppetRenderer::from_model_path(&world).unwrap();
    let _centered_start =
        centered_renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.0);
    let _world_start =
        world_renderer.render_at("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.0);
    let centered_later =
        centered_renderer.render_at("vrm", &yaw, DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.5);
    let world_later = world_renderer.render_at("vrm", &yaw, DEFAULT_WIDTH, DEFAULT_HEIGHT, 0.5);
    assert_ne!(centered_later.checksum(), world_later.checksum());
}

#[test]
fn vrm_spring_branch_uses_first_child_or_leaf_tail() {
    let path = fixture_spring_branch_path("draw");
    let model = load_model(&path).unwrap();
    assert_eq!(model.springs.chains.len(), 1);
    assert_eq!(
        model.springs.chains[0]
            .joints
            .iter()
            .map(|joint| joint.node)
            .collect::<Vec<_>>(),
        vec![2, 3, 4]
    );

    let mut sim = SpringSim::new(&model.springs);
    let _ = sim.model_world_tails(&model, 0.0);
    let tails = sim.model_world_tails(&model, 0.5);
    let left_tail = tails[1];
    let right = [0.60, 0.75, 0.0];
    let to_right = ((left_tail[0] - right[0]).powi(2)
        + (left_tail[1] - right[1]).powi(2)
        + (left_tail[2] - right[2]).powi(2))
    .sqrt();
    assert!(
        to_right > 0.25,
        "branched VRM 0.x leaf must not use the sibling as its Tail: {left_tail:?}"
    );
}

fn fixture_constraint_rotation_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-constraint-rotation-{name}.vrm"
    ));
    write_demo_textured_vrm1_constraint_rotation(&path).unwrap();
    path
}

fn fixture_constraint_rotation_zero_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-constraint-rotation-zero-{name}.vrm"
    ));
    write_demo_textured_vrm1_constraint_rotation_zero(&path).unwrap();
    path
}

fn fixture_constraint_roll_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-constraint-roll-{name}.vrm"
    ));
    write_demo_textured_vrm1_constraint_roll(&path).unwrap();
    path
}

fn fixture_constraint_aim_path(name: &str) -> std::path::PathBuf {
    let path =
        std::env::temp_dir().join(format!("upap-demo-textured-vrm1-constraint-aim-{name}.vrm"));
    write_demo_textured_vrm1_constraint_aim(&path).unwrap();
    path
}

fn fixture_constraint_omitted_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm1-constraint-omitted-{name}.vrm"
    ));
    write_demo_textured_vrm1_constraint_omitted(&path).unwrap();
    path
}

fn fixture_constraint_leftover_path(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "upap-demo-textured-vrm-constraint-leftover-{name}.vrm"
    ));
    write_demo_textured_vrm_constraint_leftover(&path).unwrap();
    path
}

#[test]
fn vrm1_node_constraints_parse_and_ignore_vrm0_leftovers() {
    let rotation = load_model(fixture_constraint_rotation_path("parse")).unwrap();
    let omitted = load_model(fixture_constraint_omitted_path("parse")).unwrap();
    let leftover = load_model(fixture_constraint_leftover_path("parse")).unwrap();
    let roll = load_model(fixture_constraint_roll_path("parse")).unwrap();
    let aim = load_model(fixture_constraint_aim_path("parse")).unwrap();
    assert!(rotation.constraints.declared);
    assert!(rotation.constraints.vrm1);
    assert_eq!(rotation.constraints.constraints.len(), 1);
    assert_eq!(rotation.constraints.constraints[0].destination, 3);
    assert_eq!(rotation.constraints.constraints[0].source, 1);
    assert_eq!(
        rotation.constraints.constraints[0].kind,
        ConstraintKind::Rotation
    );
    assert!(!omitted.constraints.declared);
    assert!(omitted.constraints.constraints.is_empty());
    assert!(!leftover.constraints.declared);
    assert!(!leftover.constraints.vrm1);
    assert!(leftover.constraints.constraints.is_empty());
    assert_eq!(
        roll.constraints.constraints[0].kind,
        ConstraintKind::Roll {
            roll_axis: RollAxis::Z
        }
    );
    assert!(matches!(
        aim.constraints.constraints[0].kind,
        ConstraintKind::Aim { .. }
    ));
}

#[test]
fn vrm1_rotation_constraint_copies_head_yaw() {
    let path = fixture_constraint_rotation_path("draw");
    let omitted = fixture_constraint_omitted_path("draw-yaw");
    let zero = fixture_constraint_rotation_zero_path("draw");
    let leftover = fixture_constraint_leftover_path("draw");
    let mut yaw = BTreeMap::new();
    yaw.insert("Head.yaw".into(), 28.0);

    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut zero_renderer = PuppetRenderer::from_model_path(&zero).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let rest = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let posed = renderer.render("vrm", &yaw, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let omitted_rest =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let omitted_posed = omitted_renderer.render("vrm", &yaw, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let zero_posed = zero_renderer.render("vrm", &yaw, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_posed = leftover_renderer.render("vrm", &yaw, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(rest.checksum(), omitted_rest.checksum());
    assert_ne!(posed.checksum(), omitted_posed.checksum());
    assert_eq!(zero_posed.checksum(), omitted_posed.checksum());
    assert_eq!(leftover_posed.checksum(), omitted_posed.checksum());
}

#[test]
fn vrm1_roll_constraint_copies_head_roll() {
    let path = fixture_constraint_roll_path("draw");
    let omitted = fixture_constraint_omitted_path("draw-roll");
    let mut roll = BTreeMap::new();
    roll.insert("Head.roll".into(), 24.0);

    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let posed = renderer.render("vrm", &roll, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let omitted_posed = omitted_renderer.render("vrm", &roll, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(posed.checksum(), omitted_posed.checksum());
}

#[test]
fn vrm1_aim_constraint_points_at_moved_source() {
    let path = fixture_constraint_aim_path("draw");
    let omitted = fixture_constraint_omitted_path("draw-aim");
    let mut yaw = BTreeMap::new();
    yaw.insert("Head.yaw".into(), 28.0);

    let mut renderer = PuppetRenderer::from_model_path(&path).unwrap();
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let rest = renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let posed = renderer.render("vrm", &yaw, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let omitted_rest =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let omitted_posed = omitted_renderer.render("vrm", &yaw, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(rest.checksum(), omitted_rest.checksum());
    assert_ne!(posed.checksum(), omitted_posed.checksum());
    assert_ne!(rest.checksum(), posed.checksum());
}

#[test]
fn look_range_maps_follow_vrm_formula() {
    assert_eq!(parse_look_at_type("bone"), LookAtType::Bone);
    assert_eq!(parse_look_at_type("BlendShape"), LookAtType::Expression);
    let mapped = map_look_range(90.0, LookAtRangeMap::expression_default());
    assert!((mapped - 1.0).abs() < 1e-5);
    let half = map_look_range(45.0, LookAtRangeMap::bone_default());
    assert!((half - 5.0).abs() < 1e-5);
    let saturated = map_look_range(
        90.0,
        LookAtRangeMap {
            input_max: 45.0,
            output_scale: 0.4,
            curve: [0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 0.0],
        },
    );
    assert!((saturated - 0.4).abs() < 1e-5);
}

#[test]
fn vrm_look_range_maps_change_the_frame() {
    let mapped = fixture_look_range_path("draw");
    let omitted = fixture_look_range_omitted_path("draw");
    let leftover = fixture_look_range_leftover_path("draw");
    let mapped_model = load_model(&mapped).unwrap();
    assert_eq!(mapped_model.look_at.kind, LookAtType::Expression);
    assert!(mapped_model.look_at.maps_declared);
    assert!((mapped_model.look_at.horizontal_outer.output_scale - 0.35).abs() < 1e-5);

    let mut gaze = BTreeMap::new();
    gaze.insert("LookX".into(), 1.0);
    let mut mapped_renderer = PuppetRenderer::from_model_path(&mapped).unwrap();
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let mapped_looked = mapped_renderer.render("vrm", &gaze, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let omitted_looked = omitted_renderer.render("vrm", &gaze, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_looked = leftover_renderer.render("vrm", &gaze, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(mapped_looked.checksum(), omitted_looked.checksum());
    assert_eq!(leftover_looked.checksum(), omitted_looked.checksum());
}

#[test]
fn vrm1_look_range_maps_and_bone_type_change_the_frame() {
    let mapped = fixture_vrm1_look_range_path("draw");
    let zero = fixture_vrm1_look_range_zero_path("draw");
    let omitted = fixture_vrm1_look_range_omitted_path("draw");
    let leftover = fixture_vrm1_look_range_leftover_path("draw");
    let bone = fixture_vrm1_look_range_bone_path("draw");
    let bone_omitted = fixture_vrm1_look_range_bone_omitted_path("draw");
    let mapped_model = load_model(&mapped).unwrap();
    assert!(mapped_model.look_at.vrm1);
    assert_eq!(mapped_model.look_at.kind, LookAtType::Expression);
    assert!((mapped_model.look_at.horizontal_outer.output_scale - 0.35).abs() < 1e-5);
    let bone_model = load_model(&bone).unwrap();
    assert_eq!(bone_model.look_at.kind, LookAtType::Bone);
    assert_eq!(bone_model.look_at.left_eye_nodes.first().copied(), Some(2));
    assert!((bone_model.look_at.horizontal_inner.output_scale - 0.0).abs() < 1e-5);
    assert!((bone_model.look_at.horizontal_outer.output_scale - 28.0).abs() < 1e-5);

    let mut gaze = BTreeMap::new();
    gaze.insert("LookX".into(), 1.0);
    let mut mapped_renderer = PuppetRenderer::from_model_path(&mapped).unwrap();
    let mut zero_renderer = PuppetRenderer::from_model_path(&zero).unwrap();
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let mut bone_renderer = PuppetRenderer::from_model_path(&bone).unwrap();
    let mut bone_omitted_renderer = PuppetRenderer::from_model_path(&bone_omitted).unwrap();
    let mapped_looked = mapped_renderer.render("vrm", &gaze, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let zero_idle = zero_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let zero_looked = zero_renderer.render("vrm", &gaze, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let omitted_looked = omitted_renderer.render("vrm", &gaze, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_looked = leftover_renderer.render("vrm", &gaze, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let bone_rest = bone_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let bone_looked = bone_renderer.render("vrm", &gaze, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let bone_omitted_looked =
        bone_omitted_renderer.render("vrm", &gaze, DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(mapped_looked.checksum(), omitted_looked.checksum());
    assert_eq!(zero_looked.checksum(), zero_idle.checksum());
    assert_eq!(leftover_looked.checksum(), omitted_looked.checksum());
    assert_ne!(bone_looked.checksum(), bone_rest.checksum());
    assert_ne!(bone_looked.checksum(), bone_omitted_looked.checksum());
}

#[test]
fn vrm_look_range_maps_apply_on_adapter_snapshot() {
    let mapped = fixture_look_range_path("adapter");
    let mut renderer = PuppetRenderer::from_model_path(&mapped).unwrap();
    let mut gaze = BTreeMap::new();
    gaze.insert("LookX".into(), 1.0);
    let mapped_looked = renderer.render("vrm", &gaze, DEFAULT_WIDTH, DEFAULT_HEIGHT);

    let mut adapter = BTreeMap::new();
    adapter.insert("LookX".into(), 1.0);
    adapter.insert("LookLeft".into(), 0.0);
    adapter.insert("LookRight".into(), 1.0);
    adapter.insert("LookUp".into(), 0.0);
    adapter.insert("LookDown".into(), 0.0);
    let adapter_looked = renderer.render("vrm", &adapter, DEFAULT_WIDTH, DEFAULT_HEIGHT);

    let mut linear = BTreeMap::new();
    linear.insert("LookRight".into(), 1.0);
    let linear_looked = renderer.render("vrm", &linear, DEFAULT_WIDTH, DEFAULT_HEIGHT);

    assert_eq!(adapter_looked.checksum(), mapped_looked.checksum());
    assert_ne!(linear_looked.checksum(), mapped_looked.checksum());
}

#[test]
fn vrm1_look_range_maps_apply_on_adapter_snapshot() {
    let mapped = fixture_vrm1_look_range_path("adapter");
    let mut renderer = PuppetRenderer::from_model_path(&mapped).unwrap();
    let mut gaze = BTreeMap::new();
    gaze.insert("LookX".into(), 1.0);
    let mapped_looked = renderer.render("vrm", &gaze, DEFAULT_WIDTH, DEFAULT_HEIGHT);

    let mut adapter = BTreeMap::new();
    adapter.insert("LookX".into(), 1.0);
    adapter.insert("lookLeft".into(), 0.0);
    adapter.insert("lookRight".into(), 1.0);
    adapter.insert("lookUp".into(), 0.0);
    adapter.insert("lookDown".into(), 0.0);
    let adapter_looked = renderer.render("vrm", &adapter, DEFAULT_WIDTH, DEFAULT_HEIGHT);

    let mut linear = BTreeMap::new();
    linear.insert("lookRight".into(), 1.0);
    let linear_looked = renderer.render("vrm", &linear, DEFAULT_WIDTH, DEFAULT_HEIGHT);

    assert_eq!(adapter_looked.checksum(), mapped_looked.checksum());
    assert_ne!(linear_looked.checksum(), mapped_looked.checksum());
}

#[test]
fn wgpu_backend_is_preferred_when_an_adapter_exists() {
    let path = fixture_path("wgpu");
    let renderer = PuppetRenderer::from_model_path(&path).unwrap();
    eprintln!("textured renderer backend={}", renderer.kind().as_str());
    assert_eq!(renderer.kind(), RenderKind::Wgpu);
    let mut renderer = renderer;
    let frame = renderer.render("vrm", &BTreeMap::new(), 160, 120);
    assert_eq!(frame.pixels.len(), 160 * 120);
}

fn fixture_sampler_path(
    name: &str,
    write: fn(&std::path::Path) -> Result<(), String>,
) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-sampler-{name}.vrm"));
    write(&path).unwrap();
    path
}

#[test]
fn sampler_wrap_helpers_cover_repeat_clamp_and_mirror() {
    assert!((wrap_tex_coord(1.25, TextureWrap::Repeat) - 0.25).abs() < 1e-5);
    assert!((wrap_tex_coord(1.25, TextureWrap::ClampToEdge) - 1.0).abs() < 1e-5);
    assert!((wrap_tex_coord(1.25, TextureWrap::MirroredRepeat) - 0.75).abs() < 1e-5);
}

#[test]
fn gltf_sampler_wrap_and_filter_change_the_textured_frame() {
    let omitted = fixture_sampler_path("omitted", |path| {
        write_demo_textured_vrm_sampler_omitted(path)
    });
    let repeat = fixture_sampler_path("repeat", |path| {
        write_demo_textured_vrm_sampler_repeat(path)
    });
    let clamp = fixture_sampler_path("clamp", |path| write_demo_textured_vrm_sampler_clamp(path));
    let mirror = fixture_sampler_path("mirror", |path| {
        write_demo_textured_vrm_sampler_mirror(path)
    });
    let nearest = fixture_sampler_path("nearest", |path| {
        write_demo_textured_vrm_sampler_nearest(path)
    });
    let linear = fixture_sampler_path("linear", |path| {
        write_demo_textured_vrm_sampler_linear(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let repeat_model = load_model(&repeat).unwrap();
    let clamp_model = load_model(&clamp).unwrap();
    let nearest_model = load_model(&nearest).unwrap();
    let linear_model = load_model(&linear).unwrap();
    assert!(!omitted_model.textures[0].sampler.declared);
    assert!(repeat_model.textures[0].sampler.declared);
    assert_eq!(repeat_model.textures[0].sampler.wrap_s, TextureWrap::Repeat);
    assert_eq!(
        clamp_model.textures[0].sampler.wrap_s,
        TextureWrap::ClampToEdge
    );
    assert_eq!(
        nearest_model.textures[0].sampler.mag_filter,
        TextureFilter::Nearest
    );
    assert_eq!(
        linear_model.textures[0].sampler.mag_filter,
        TextureFilter::Linear
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut repeat_renderer = PuppetRenderer::from_model_path(&repeat).unwrap();
    let mut clamp_renderer = PuppetRenderer::from_model_path(&clamp).unwrap();
    let mut mirror_renderer = PuppetRenderer::from_model_path(&mirror).unwrap();
    let mut nearest_renderer = PuppetRenderer::from_model_path(&nearest).unwrap();
    let mut linear_renderer = PuppetRenderer::from_model_path(&linear).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let repeat_frame =
        repeat_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let clamp_frame = clamp_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let mirror_frame =
        mirror_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let nearest_frame =
        nearest_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let linear_frame =
        linear_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(repeat_frame.checksum(), clamp_frame.checksum());
    assert_ne!(repeat_frame.checksum(), mirror_frame.checksum());
    assert_ne!(clamp_frame.checksum(), mirror_frame.checksum());
    assert_ne!(nearest_frame.checksum(), linear_frame.checksum());
    assert_ne!(omitted_frame.checksum(), clamp_frame.checksum());
}

#[test]
fn vrm1_gltf_sampler_clamp_changes_the_textured_frame() {
    let omitted = fixture_sampler_path("vrm1-omitted", |path| {
        write_demo_textured_vrm1_sampler_omitted(path)
    });
    let clamp = fixture_sampler_path("vrm1-clamp", |path| {
        write_demo_textured_vrm1_sampler_clamp(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let clamp_model = load_model(&clamp).unwrap();
    assert!(!omitted_model.textures[0].sampler.declared);
    assert!(clamp_model.textures[0].sampler.declared);
    assert_eq!(
        clamp_model.textures[0].sampler.wrap_s,
        TextureWrap::ClampToEdge
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut clamp_renderer = PuppetRenderer::from_model_path(&clamp).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let clamp_frame = clamp_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(omitted_frame.checksum(), clamp_frame.checksum());
}

fn fixture_unlit_path(
    name: &str,
    write: fn(&std::path::Path) -> Result<(), String>,
) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-unlit-{name}.vrm"));
    write(&path).unwrap();
    path
}

#[test]
fn unlit_shader_helper_matches_vrm0_unlit_names() {
    assert!(shader_is_unlit("VRM/UnlitTexture"));
    assert!(shader_is_unlit("VRM/UnlitTransparent"));
    assert!(shader_is_unlit("UniGLTF/UniUnlit"));
    assert!(!shader_is_unlit("VRM/MToon"));
}

#[test]
fn vrm_unlit_shader_skips_lighting_on_the_textured_frame() {
    let omitted = fixture_unlit_path("omitted", |path| {
        write_demo_textured_vrm_unlit_omitted(path)
    });
    let unlit = fixture_unlit_path("unlit", |path| write_demo_textured_vrm_unlit(path));
    let leftover = fixture_unlit_path("leftover", |path| {
        write_demo_textured_vrm_unlit_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let unlit_model = load_model(&unlit).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert!(!omitted_model.material_unlits[0].enabled);
    assert!(unlit_model.material_unlits[0].enabled);
    assert!(!leftover_model.material_unlits[0].enabled);

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut unlit_renderer = PuppetRenderer::from_model_path(&unlit).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let unlit_frame = unlit_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(unlit_frame.checksum(), omitted_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_khr_materials_unlit_skips_lighting_on_the_textured_frame() {
    let omitted = fixture_unlit_path("vrm1-omitted", |path| {
        write_demo_textured_vrm1_unlit_omitted(path)
    });
    let unlit = fixture_unlit_path("vrm1-unlit", |path| write_demo_textured_vrm1_unlit(path));
    let leftover = fixture_unlit_path("vrm1-leftover", |path| {
        write_demo_textured_vrm1_unlit_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let unlit_model = load_model(&unlit).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert!(!omitted_model.material_unlits[0].enabled);
    assert!(unlit_model.material_unlits[0].enabled);
    assert!(unlit_model.material_unlits[0].vrm1);
    assert!(!leftover_model.material_unlits[0].enabled);

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut unlit_renderer = PuppetRenderer::from_model_path(&unlit).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let unlit_frame = unlit_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(unlit_frame.checksum(), omitted_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

fn fixture_color0_path(
    name: &str,
    write: fn(&std::path::Path) -> Result<(), String>,
) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-color0-{name}.vrm"));
    write(&path).unwrap();
    path
}

#[test]
fn multiply_rgba_scales_each_channel() {
    assert_eq!(
        multiply_rgba([1.0, 0.5, 0.25, 0.8], [0.5, 0.5, 1.0, 0.5]),
        [0.5, 0.25, 0.25, 0.4]
    );
}

#[test]
fn vrm_color0_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let white = fixture_color0_path("white", |path| write_demo_textured_vrm_color0_white(path));
    let tinted = fixture_color0_path("tint", |path| write_demo_textured_vrm_color0(path));
    let vec3 = fixture_color0_path("vec3", |path| write_demo_textured_vrm_color0_vec3(path));
    let leftover = fixture_color0_path("leftover", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let white_model = load_model(&white).unwrap();
    let tinted_model = load_model(&tinted).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        white_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        tinted_model.primitives[0].colors,
        vec![[1.0, 0.18, 0.18, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[1.0, 0.18, 0.18, 1.0]; 4]
    );
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut white_renderer = PuppetRenderer::from_model_path(&white).unwrap();
    let mut tinted_renderer = PuppetRenderer::from_model_path(&tinted).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let white_frame = white_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let tinted_frame =
        tinted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(white_frame.checksum(), omitted_frame.checksum());
    assert_ne!(tinted_frame.checksum(), omitted_frame.checksum());
    assert_eq!(vec3_frame.checksum(), tinted_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color0_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let white = fixture_color0_path("vrm1-white", |path| {
        write_demo_textured_vrm1_color0_white(path)
    });
    let tinted = fixture_color0_path("vrm1-tint", |path| write_demo_textured_vrm1_color0(path));
    let vec3 = fixture_color0_path("vrm1-vec3", |path| {
        write_demo_textured_vrm1_color0_vec3(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let tinted_model = load_model(&tinted).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        tinted_model.primitives[0].colors,
        vec![[1.0, 0.18, 0.18, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut white_renderer = PuppetRenderer::from_model_path(&white).unwrap();
    let mut tinted_renderer = PuppetRenderer::from_model_path(&tinted).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let white_frame = white_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let tinted_frame =
        tinted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(white_frame.checksum(), omitted_frame.checksum());
    assert_ne!(tinted_frame.checksum(), omitted_frame.checksum());
    assert_eq!(vec3_frame.checksum(), tinted_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color1_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color1", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color0 = fixture_color0_path("color0-color1", |path| write_demo_textured_vrm_color0(path));
    let color1 = fixture_color0_path("color1", |path| write_demo_textured_vrm_color1(path));
    let vec3 = fixture_color0_path("color1-vec3", |path| {
        write_demo_textured_vrm_color1_vec3(path)
    });
    let both = fixture_color0_path("color0-and-color1", |path| {
        write_demo_textured_vrm_color0_and_color1(path)
    });
    let leftover = fixture_color0_path("leftover-color1", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color0_model = load_model(&color0).unwrap();
    let color1_model = load_model(&color1).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color1_model.primitives[0].colors,
        vec![[0.1, 0.9, 0.2, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.1, 0.9, 0.2, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.1).abs() < 1e-5);
        assert!((color[1] - 0.162).abs() < 1e-5);
        assert!((color[2] - 0.036).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color0_model.primitives[0].colors,
        vec![[1.0, 0.18, 0.18, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color0_renderer = PuppetRenderer::from_model_path(&color0).unwrap();
    let mut color1_renderer = PuppetRenderer::from_model_path(&color1).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color0_frame =
        color0_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color1_frame =
        color1_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color1_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color1_frame.checksum(), color0_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color1_frame.checksum());
    assert_ne!(both_frame.checksum(), color0_frame.checksum());
    assert_ne!(both_frame.checksum(), color1_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color1_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color1", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color0 = fixture_color0_path("vrm1-color0-color1", |path| {
        write_demo_textured_vrm1_color0(path)
    });
    let color1 = fixture_color0_path("vrm1-color1", |path| write_demo_textured_vrm1_color1(path));
    let vec3 = fixture_color0_path("vrm1-color1-vec3", |path| {
        write_demo_textured_vrm1_color1_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color0-and-color1", |path| {
        write_demo_textured_vrm1_color0_and_color1(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color1", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color1_model = load_model(&color1).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color1_model.primitives[0].colors,
        vec![[0.1, 0.9, 0.2, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.1).abs() < 1e-5);
        assert!((color[1] - 0.162).abs() < 1e-5);
        assert!((color[2] - 0.036).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color0_renderer = PuppetRenderer::from_model_path(&color0).unwrap();
    let mut color1_renderer = PuppetRenderer::from_model_path(&color1).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color0_frame =
        color0_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color1_frame =
        color1_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color1_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color1_frame.checksum(), color0_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color1_frame.checksum());
    assert_ne!(both_frame.checksum(), color0_frame.checksum());
    assert_ne!(both_frame.checksum(), color1_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color2_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color2", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color1 = fixture_color0_path("color1-color2", |path| write_demo_textured_vrm_color1(path));
    let color2 = fixture_color0_path("color2", |path| write_demo_textured_vrm_color2(path));
    let vec3 = fixture_color0_path("color2-vec3", |path| {
        write_demo_textured_vrm_color2_vec3(path)
    });
    let both = fixture_color0_path("color1-and-color2", |path| {
        write_demo_textured_vrm_color1_and_color2(path)
    });
    let leftover = fixture_color0_path("leftover-color2", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color1_model = load_model(&color1).unwrap();
    let color2_model = load_model(&color2).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color2_model.primitives[0].colors,
        vec![[0.25, 0.5, 0.8, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.25, 0.5, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.025).abs() < 1e-5);
        assert!((color[1] - 0.45).abs() < 1e-5);
        assert!((color[2] - 0.16).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color1_model.primitives[0].colors,
        vec![[0.1, 0.9, 0.2, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color1_renderer = PuppetRenderer::from_model_path(&color1).unwrap();
    let mut color2_renderer = PuppetRenderer::from_model_path(&color2).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color1_frame =
        color1_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color2_frame =
        color2_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color2_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color2_frame.checksum(), color1_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color2_frame.checksum());
    assert_ne!(both_frame.checksum(), color1_frame.checksum());
    assert_ne!(both_frame.checksum(), color2_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color2_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color2", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color1 = fixture_color0_path("vrm1-color1-color2", |path| {
        write_demo_textured_vrm1_color1(path)
    });
    let color2 = fixture_color0_path("vrm1-color2", |path| write_demo_textured_vrm1_color2(path));
    let vec3 = fixture_color0_path("vrm1-color2-vec3", |path| {
        write_demo_textured_vrm1_color2_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color1-and-color2", |path| {
        write_demo_textured_vrm1_color1_and_color2(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color2", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color2_model = load_model(&color2).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color2_model.primitives[0].colors,
        vec![[0.25, 0.5, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.025).abs() < 1e-5);
        assert!((color[1] - 0.45).abs() < 1e-5);
        assert!((color[2] - 0.16).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color1_renderer = PuppetRenderer::from_model_path(&color1).unwrap();
    let mut color2_renderer = PuppetRenderer::from_model_path(&color2).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color1_frame =
        color1_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color2_frame =
        color2_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color2_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color2_frame.checksum(), color1_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color2_frame.checksum());
    assert_ne!(both_frame.checksum(), color1_frame.checksum());
    assert_ne!(both_frame.checksum(), color2_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color3_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color3", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color2 = fixture_color0_path("color2-color3", |path| write_demo_textured_vrm_color2(path));
    let color3 = fixture_color0_path("color3", |path| write_demo_textured_vrm_color3(path));
    let vec3 = fixture_color0_path("color3-vec3", |path| {
        write_demo_textured_vrm_color3_vec3(path)
    });
    let both = fixture_color0_path("color2-and-color3", |path| {
        write_demo_textured_vrm_color2_and_color3(path)
    });
    let leftover = fixture_color0_path("leftover-color3", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color2_model = load_model(&color2).unwrap();
    let color3_model = load_model(&color3).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color3_model.primitives[0].colors,
        vec![[0.5, 0.4, 0.25, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.5, 0.4, 0.25, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.125).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color2_model.primitives[0].colors,
        vec![[0.25, 0.5, 0.8, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color2_renderer = PuppetRenderer::from_model_path(&color2).unwrap();
    let mut color3_renderer = PuppetRenderer::from_model_path(&color3).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color2_frame =
        color2_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color3_frame =
        color3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color3_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color3_frame.checksum(), color2_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color3_frame.checksum());
    assert_ne!(both_frame.checksum(), color2_frame.checksum());
    assert_ne!(both_frame.checksum(), color3_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color3_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color3", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color2 = fixture_color0_path("vrm1-color2-color3", |path| {
        write_demo_textured_vrm1_color2(path)
    });
    let color3 = fixture_color0_path("vrm1-color3", |path| write_demo_textured_vrm1_color3(path));
    let vec3 = fixture_color0_path("vrm1-color3-vec3", |path| {
        write_demo_textured_vrm1_color3_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color2-and-color3", |path| {
        write_demo_textured_vrm1_color2_and_color3(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color3", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color3_model = load_model(&color3).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color3_model.primitives[0].colors,
        vec![[0.5, 0.4, 0.25, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.125).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color2_renderer = PuppetRenderer::from_model_path(&color2).unwrap();
    let mut color3_renderer = PuppetRenderer::from_model_path(&color3).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color2_frame =
        color2_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color3_frame =
        color3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color3_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color3_frame.checksum(), color2_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color3_frame.checksum());
    assert_ne!(both_frame.checksum(), color2_frame.checksum());
    assert_ne!(both_frame.checksum(), color3_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color4_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color4", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color3 = fixture_color0_path("color3-color4", |path| write_demo_textured_vrm_color3(path));
    let color4 = fixture_color0_path("color4", |path| write_demo_textured_vrm_color4(path));
    let vec3 = fixture_color0_path("color4-vec3", |path| {
        write_demo_textured_vrm_color4_vec3(path)
    });
    let both = fixture_color0_path("color3-and-color4", |path| {
        write_demo_textured_vrm_color3_and_color4(path)
    });
    let leftover = fixture_color0_path("leftover-color4", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color3_model = load_model(&color3).unwrap();
    let color4_model = load_model(&color4).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color4_model.primitives[0].colors,
        vec![[0.8, 0.2, 0.5, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.8, 0.2, 0.5, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.4).abs() < 1e-5);
        assert!((color[1] - 0.08).abs() < 1e-5);
        assert!((color[2] - 0.125).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color3_model.primitives[0].colors,
        vec![[0.5, 0.4, 0.25, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color3_renderer = PuppetRenderer::from_model_path(&color3).unwrap();
    let mut color4_renderer = PuppetRenderer::from_model_path(&color4).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color3_frame =
        color3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color4_frame =
        color4_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color4_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color4_frame.checksum(), color3_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color4_frame.checksum());
    assert_ne!(both_frame.checksum(), color3_frame.checksum());
    assert_ne!(both_frame.checksum(), color4_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color4_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color4", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color3 = fixture_color0_path("vrm1-color3-color4", |path| {
        write_demo_textured_vrm1_color3(path)
    });
    let color4 = fixture_color0_path("vrm1-color4", |path| write_demo_textured_vrm1_color4(path));
    let vec3 = fixture_color0_path("vrm1-color4-vec3", |path| {
        write_demo_textured_vrm1_color4_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color3-and-color4", |path| {
        write_demo_textured_vrm1_color3_and_color4(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color4", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color4_model = load_model(&color4).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color4_model.primitives[0].colors,
        vec![[0.8, 0.2, 0.5, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.4).abs() < 1e-5);
        assert!((color[1] - 0.08).abs() < 1e-5);
        assert!((color[2] - 0.125).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color3_renderer = PuppetRenderer::from_model_path(&color3).unwrap();
    let mut color4_renderer = PuppetRenderer::from_model_path(&color4).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color3_frame =
        color3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color4_frame =
        color4_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color4_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color4_frame.checksum(), color3_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color4_frame.checksum());
    assert_ne!(both_frame.checksum(), color3_frame.checksum());
    assert_ne!(both_frame.checksum(), color4_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color5_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color5", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color4 = fixture_color0_path("color4-color5", |path| write_demo_textured_vrm_color4(path));
    let color5 = fixture_color0_path("color5", |path| write_demo_textured_vrm_color5(path));
    let vec3 = fixture_color0_path("color5-vec3", |path| {
        write_demo_textured_vrm_color5_vec3(path)
    });
    let both = fixture_color0_path("color4-and-color5", |path| {
        write_demo_textured_vrm_color4_and_color5(path)
    });
    let leftover = fixture_color0_path("leftover-color5", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color4_model = load_model(&color4).unwrap();
    let color5_model = load_model(&color5).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color5_model.primitives[0].colors,
        vec![[0.4, 0.6, 0.2, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.4, 0.6, 0.2, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.32).abs() < 1e-5);
        assert!((color[1] - 0.12).abs() < 1e-5);
        assert!((color[2] - 0.1).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color4_model.primitives[0].colors,
        vec![[0.8, 0.2, 0.5, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color4_renderer = PuppetRenderer::from_model_path(&color4).unwrap();
    let mut color5_renderer = PuppetRenderer::from_model_path(&color5).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color4_frame =
        color4_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color5_frame =
        color5_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color5_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color5_frame.checksum(), color4_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color5_frame.checksum());
    assert_ne!(both_frame.checksum(), color4_frame.checksum());
    assert_ne!(both_frame.checksum(), color5_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color5_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color5", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color4 = fixture_color0_path("vrm1-color4-color5", |path| {
        write_demo_textured_vrm1_color4(path)
    });
    let color5 = fixture_color0_path("vrm1-color5", |path| write_demo_textured_vrm1_color5(path));
    let vec3 = fixture_color0_path("vrm1-color5-vec3", |path| {
        write_demo_textured_vrm1_color5_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color4-and-color5", |path| {
        write_demo_textured_vrm1_color4_and_color5(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color5", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color5_model = load_model(&color5).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color5_model.primitives[0].colors,
        vec![[0.4, 0.6, 0.2, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.32).abs() < 1e-5);
        assert!((color[1] - 0.12).abs() < 1e-5);
        assert!((color[2] - 0.1).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color4_renderer = PuppetRenderer::from_model_path(&color4).unwrap();
    let mut color5_renderer = PuppetRenderer::from_model_path(&color5).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color4_frame =
        color4_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color5_frame =
        color5_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color5_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color5_frame.checksum(), color4_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color5_frame.checksum());
    assert_ne!(both_frame.checksum(), color4_frame.checksum());
    assert_ne!(both_frame.checksum(), color5_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color6_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color6", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color5 = fixture_color0_path("color5-color6", |path| write_demo_textured_vrm_color5(path));
    let color6 = fixture_color0_path("color6", |path| write_demo_textured_vrm_color6(path));
    let vec3 = fixture_color0_path("color6-vec3", |path| {
        write_demo_textured_vrm_color6_vec3(path)
    });
    let both = fixture_color0_path("color5-and-color6", |path| {
        write_demo_textured_vrm_color5_and_color6(path)
    });
    let leftover = fixture_color0_path("leftover-color6", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color5_model = load_model(&color5).unwrap();
    let color6_model = load_model(&color6).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color6_model.primitives[0].colors,
        vec![[0.5, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.5, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.15).abs() < 1e-5);
        assert!((color[2] - 0.16).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color5_model.primitives[0].colors,
        vec![[0.4, 0.6, 0.2, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color5_renderer = PuppetRenderer::from_model_path(&color5).unwrap();
    let mut color6_renderer = PuppetRenderer::from_model_path(&color6).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color5_frame =
        color5_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color6_frame =
        color6_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color6_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color6_frame.checksum(), color5_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color6_frame.checksum());
    assert_ne!(both_frame.checksum(), color5_frame.checksum());
    assert_ne!(both_frame.checksum(), color6_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color6_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color6", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color5 = fixture_color0_path("vrm1-color5-color6", |path| {
        write_demo_textured_vrm1_color5(path)
    });
    let color6 = fixture_color0_path("vrm1-color6", |path| write_demo_textured_vrm1_color6(path));
    let vec3 = fixture_color0_path("vrm1-color6-vec3", |path| {
        write_demo_textured_vrm1_color6_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color5-and-color6", |path| {
        write_demo_textured_vrm1_color5_and_color6(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color6", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color6_model = load_model(&color6).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color6_model.primitives[0].colors,
        vec![[0.5, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.15).abs() < 1e-5);
        assert!((color[2] - 0.16).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color5_renderer = PuppetRenderer::from_model_path(&color5).unwrap();
    let mut color6_renderer = PuppetRenderer::from_model_path(&color6).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color5_frame =
        color5_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color6_frame =
        color6_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color6_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color6_frame.checksum(), color5_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color6_frame.checksum());
    assert_ne!(both_frame.checksum(), color5_frame.checksum());
    assert_ne!(both_frame.checksum(), color6_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color7_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color7", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color6 = fixture_color0_path("color6-color7", |path| write_demo_textured_vrm_color6(path));
    let color7 = fixture_color0_path("color7", |path| write_demo_textured_vrm_color7(path));
    let vec3 = fixture_color0_path("color7-vec3", |path| {
        write_demo_textured_vrm_color7_vec3(path)
    });
    let both = fixture_color0_path("color6-and-color7", |path| {
        write_demo_textured_vrm_color6_and_color7(path)
    });
    let leftover = fixture_color0_path("leftover-color7", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color6_model = load_model(&color6).unwrap();
    let color7_model = load_model(&color7).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color7_model.primitives[0].colors,
        vec![[0.25, 0.8, 0.4, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.25, 0.8, 0.4, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.125).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.32).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color6_model.primitives[0].colors,
        vec![[0.5, 0.25, 0.8, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color6_renderer = PuppetRenderer::from_model_path(&color6).unwrap();
    let mut color7_renderer = PuppetRenderer::from_model_path(&color7).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color6_frame =
        color6_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color7_frame =
        color7_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color7_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color7_frame.checksum(), color6_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color7_frame.checksum());
    assert_ne!(both_frame.checksum(), color6_frame.checksum());
    assert_ne!(both_frame.checksum(), color7_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color7_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color7", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color6 = fixture_color0_path("vrm1-color6-color7", |path| {
        write_demo_textured_vrm1_color6(path)
    });
    let color7 = fixture_color0_path("vrm1-color7", |path| write_demo_textured_vrm1_color7(path));
    let vec3 = fixture_color0_path("vrm1-color7-vec3", |path| {
        write_demo_textured_vrm1_color7_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color6-and-color7", |path| {
        write_demo_textured_vrm1_color6_and_color7(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color7", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color7_model = load_model(&color7).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color7_model.primitives[0].colors,
        vec![[0.25, 0.8, 0.4, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.125).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.32).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color6_renderer = PuppetRenderer::from_model_path(&color6).unwrap();
    let mut color7_renderer = PuppetRenderer::from_model_path(&color7).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color6_frame =
        color6_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color7_frame =
        color7_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color7_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color7_frame.checksum(), color6_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color7_frame.checksum());
    assert_ne!(both_frame.checksum(), color6_frame.checksum());
    assert_ne!(both_frame.checksum(), color7_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color8_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color8", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color7 = fixture_color0_path("color7-color8", |path| write_demo_textured_vrm_color7(path));
    let color8 = fixture_color0_path("color8", |path| write_demo_textured_vrm_color8(path));
    let vec3 = fixture_color0_path("color8-vec3", |path| {
        write_demo_textured_vrm_color8_vec3(path)
    });
    let both = fixture_color0_path("color7-and-color8", |path| {
        write_demo_textured_vrm_color7_and_color8(path)
    });
    let leftover = fixture_color0_path("leftover-color8", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color7_model = load_model(&color7).unwrap();
    let color8_model = load_model(&color8).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color8_model.primitives[0].colors,
        vec![[0.8, 0.5, 0.25, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.8, 0.5, 0.25, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.4).abs() < 1e-5);
        assert!((color[2] - 0.1).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color7_model.primitives[0].colors,
        vec![[0.25, 0.8, 0.4, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color7_renderer = PuppetRenderer::from_model_path(&color7).unwrap();
    let mut color8_renderer = PuppetRenderer::from_model_path(&color8).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color7_frame =
        color7_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color8_frame =
        color8_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color8_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color8_frame.checksum(), color7_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color8_frame.checksum());
    assert_ne!(both_frame.checksum(), color7_frame.checksum());
    assert_ne!(both_frame.checksum(), color8_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color8_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color8", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color7 = fixture_color0_path("vrm1-color7-color8", |path| {
        write_demo_textured_vrm1_color7(path)
    });
    let color8 = fixture_color0_path("vrm1-color8", |path| write_demo_textured_vrm1_color8(path));
    let vec3 = fixture_color0_path("vrm1-color8-vec3", |path| {
        write_demo_textured_vrm1_color8_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color7-and-color8", |path| {
        write_demo_textured_vrm1_color7_and_color8(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color8", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color8_model = load_model(&color8).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color8_model.primitives[0].colors,
        vec![[0.8, 0.5, 0.25, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.4).abs() < 1e-5);
        assert!((color[2] - 0.1).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color7_renderer = PuppetRenderer::from_model_path(&color7).unwrap();
    let mut color8_renderer = PuppetRenderer::from_model_path(&color8).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color7_frame =
        color7_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color8_frame =
        color8_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color8_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color8_frame.checksum(), color7_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color8_frame.checksum());
    assert_ne!(both_frame.checksum(), color7_frame.checksum());
    assert_ne!(both_frame.checksum(), color8_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color9_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color9", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color8 = fixture_color0_path("color8-color9", |path| write_demo_textured_vrm_color8(path));
    let color9 = fixture_color0_path("color9", |path| write_demo_textured_vrm_color9(path));
    let vec3 = fixture_color0_path("color9-vec3", |path| {
        write_demo_textured_vrm_color9_vec3(path)
    });
    let both = fixture_color0_path("color8-and-color9", |path| {
        write_demo_textured_vrm_color8_and_color9(path)
    });
    let leftover = fixture_color0_path("leftover-color9", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color8_model = load_model(&color8).unwrap();
    let color9_model = load_model(&color9).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color9_model.primitives[0].colors,
        vec![[0.5, 0.4, 0.8, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.5, 0.4, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.4).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color8_model.primitives[0].colors,
        vec![[0.8, 0.5, 0.25, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color8_renderer = PuppetRenderer::from_model_path(&color8).unwrap();
    let mut color9_renderer = PuppetRenderer::from_model_path(&color9).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color8_frame =
        color8_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color9_frame =
        color9_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color9_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color9_frame.checksum(), color8_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color9_frame.checksum());
    assert_ne!(both_frame.checksum(), color8_frame.checksum());
    assert_ne!(both_frame.checksum(), color9_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color9_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color9", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color8 = fixture_color0_path("vrm1-color8-color9", |path| {
        write_demo_textured_vrm1_color8(path)
    });
    let color9 = fixture_color0_path("vrm1-color9", |path| write_demo_textured_vrm1_color9(path));
    let vec3 = fixture_color0_path("vrm1-color9-vec3", |path| {
        write_demo_textured_vrm1_color9_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color8-and-color9", |path| {
        write_demo_textured_vrm1_color8_and_color9(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color9", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color9_model = load_model(&color9).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color9_model.primitives[0].colors,
        vec![[0.5, 0.4, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.4).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color8_renderer = PuppetRenderer::from_model_path(&color8).unwrap();
    let mut color9_renderer = PuppetRenderer::from_model_path(&color9).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color8_frame =
        color8_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color9_frame =
        color9_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color9_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color9_frame.checksum(), color8_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color9_frame.checksum());
    assert_ne!(both_frame.checksum(), color8_frame.checksum());
    assert_ne!(both_frame.checksum(), color9_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color10_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color10", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color9 = fixture_color0_path("color9-color10", |path| {
        write_demo_textured_vrm_color9(path)
    });
    let color10 = fixture_color0_path("color10", |path| write_demo_textured_vrm_color10(path));
    let vec3 = fixture_color0_path("color10-vec3", |path| {
        write_demo_textured_vrm_color10_vec3(path)
    });
    let both = fixture_color0_path("color9-and-color10", |path| {
        write_demo_textured_vrm_color9_and_color10(path)
    });
    let leftover = fixture_color0_path("leftover-color10", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color9_model = load_model(&color9).unwrap();
    let color10_model = load_model(&color10).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color10_model.primitives[0].colors,
        vec![[0.4, 0.8, 0.5, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.4, 0.8, 0.5, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.32).abs() < 1e-5);
        assert!((color[2] - 0.4).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color9_model.primitives[0].colors,
        vec![[0.5, 0.4, 0.8, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color9_renderer = PuppetRenderer::from_model_path(&color9).unwrap();
    let mut color10_renderer = PuppetRenderer::from_model_path(&color10).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color9_frame =
        color9_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color10_frame =
        color10_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color10_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color10_frame.checksum(), color9_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color10_frame.checksum());
    assert_ne!(both_frame.checksum(), color9_frame.checksum());
    assert_ne!(both_frame.checksum(), color10_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color10_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color10", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color9 = fixture_color0_path("vrm1-color9-color10", |path| {
        write_demo_textured_vrm1_color9(path)
    });
    let color10 = fixture_color0_path("vrm1-color10", |path| {
        write_demo_textured_vrm1_color10(path)
    });
    let vec3 = fixture_color0_path("vrm1-color10-vec3", |path| {
        write_demo_textured_vrm1_color10_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color9-and-color10", |path| {
        write_demo_textured_vrm1_color9_and_color10(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color10", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color10_model = load_model(&color10).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color10_model.primitives[0].colors,
        vec![[0.4, 0.8, 0.5, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.32).abs() < 1e-5);
        assert!((color[2] - 0.4).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color9_renderer = PuppetRenderer::from_model_path(&color9).unwrap();
    let mut color10_renderer = PuppetRenderer::from_model_path(&color10).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color9_frame =
        color9_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color10_frame =
        color10_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color10_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color10_frame.checksum(), color9_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color10_frame.checksum());
    assert_ne!(both_frame.checksum(), color9_frame.checksum());
    assert_ne!(both_frame.checksum(), color10_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color11_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color11", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color10 = fixture_color0_path("color10-color11", |path| {
        write_demo_textured_vrm_color10(path)
    });
    let color11 = fixture_color0_path("color11", |path| write_demo_textured_vrm_color11(path));
    let vec3 = fixture_color0_path("color11-vec3", |path| {
        write_demo_textured_vrm_color11_vec3(path)
    });
    let both = fixture_color0_path("color10-and-color11", |path| {
        write_demo_textured_vrm_color10_and_color11(path)
    });
    let leftover = fixture_color0_path("leftover-color11", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color10_model = load_model(&color10).unwrap();
    let color11_model = load_model(&color11).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color11_model.primitives[0].colors,
        vec![[0.8, 0.4, 0.25, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.8, 0.4, 0.25, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.32).abs() < 1e-5);
        assert!((color[1] - 0.32).abs() < 1e-5);
        assert!((color[2] - 0.125).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color10_model.primitives[0].colors,
        vec![[0.4, 0.8, 0.5, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color10_renderer = PuppetRenderer::from_model_path(&color10).unwrap();
    let mut color11_renderer = PuppetRenderer::from_model_path(&color11).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color10_frame =
        color10_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color11_frame =
        color11_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color11_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color11_frame.checksum(), color10_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color11_frame.checksum());
    assert_ne!(both_frame.checksum(), color10_frame.checksum());
    assert_ne!(both_frame.checksum(), color11_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color11_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color11", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color10 = fixture_color0_path("vrm1-color10-color11", |path| {
        write_demo_textured_vrm1_color10(path)
    });
    let color11 = fixture_color0_path("vrm1-color11", |path| {
        write_demo_textured_vrm1_color11(path)
    });
    let vec3 = fixture_color0_path("vrm1-color11-vec3", |path| {
        write_demo_textured_vrm1_color11_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color10-and-color11", |path| {
        write_demo_textured_vrm1_color10_and_color11(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color11", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color11_model = load_model(&color11).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color11_model.primitives[0].colors,
        vec![[0.8, 0.4, 0.25, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.32).abs() < 1e-5);
        assert!((color[1] - 0.32).abs() < 1e-5);
        assert!((color[2] - 0.125).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color10_renderer = PuppetRenderer::from_model_path(&color10).unwrap();
    let mut color11_renderer = PuppetRenderer::from_model_path(&color11).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color10_frame =
        color10_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color11_frame =
        color11_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color11_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color11_frame.checksum(), color10_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color11_frame.checksum());
    assert_ne!(both_frame.checksum(), color10_frame.checksum());
    assert_ne!(both_frame.checksum(), color11_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color12_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color12", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color11 = fixture_color0_path("color11-color12", |path| {
        write_demo_textured_vrm_color11(path)
    });
    let color12 = fixture_color0_path("color12", |path| write_demo_textured_vrm_color12(path));
    let vec3 = fixture_color0_path("color12-vec3", |path| {
        write_demo_textured_vrm_color12_vec3(path)
    });
    let both = fixture_color0_path("color11-and-color12", |path| {
        write_demo_textured_vrm_color11_and_color12(path)
    });
    let leftover = fixture_color0_path("leftover-color12", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color11_model = load_model(&color11).unwrap();
    let color12_model = load_model(&color12).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color12_model.primitives[0].colors,
        vec![[0.5, 0.25, 0.4, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.5, 0.25, 0.4, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.4).abs() < 1e-5);
        assert!((color[1] - 0.1).abs() < 1e-5);
        assert!((color[2] - 0.1).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color11_model.primitives[0].colors,
        vec![[0.8, 0.4, 0.25, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color11_renderer = PuppetRenderer::from_model_path(&color11).unwrap();
    let mut color12_renderer = PuppetRenderer::from_model_path(&color12).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color11_frame =
        color11_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color12_frame =
        color12_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color12_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color12_frame.checksum(), color11_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color12_frame.checksum());
    assert_ne!(both_frame.checksum(), color11_frame.checksum());
    assert_ne!(both_frame.checksum(), color12_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color12_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color12", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color11 = fixture_color0_path("vrm1-color11-color12", |path| {
        write_demo_textured_vrm1_color11(path)
    });
    let color12 = fixture_color0_path("vrm1-color12", |path| {
        write_demo_textured_vrm1_color12(path)
    });
    let vec3 = fixture_color0_path("vrm1-color12-vec3", |path| {
        write_demo_textured_vrm1_color12_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color11-and-color12", |path| {
        write_demo_textured_vrm1_color11_and_color12(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color12", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color12_model = load_model(&color12).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color12_model.primitives[0].colors,
        vec![[0.5, 0.25, 0.4, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.4).abs() < 1e-5);
        assert!((color[1] - 0.1).abs() < 1e-5);
        assert!((color[2] - 0.1).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color11_renderer = PuppetRenderer::from_model_path(&color11).unwrap();
    let mut color12_renderer = PuppetRenderer::from_model_path(&color12).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color11_frame =
        color11_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color12_frame =
        color12_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color12_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color12_frame.checksum(), color11_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color12_frame.checksum());
    assert_ne!(both_frame.checksum(), color11_frame.checksum());
    assert_ne!(both_frame.checksum(), color12_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color13_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color13", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color12 = fixture_color0_path("color12-color13", |path| {
        write_demo_textured_vrm_color12(path)
    });
    let color13 = fixture_color0_path("color13", |path| write_demo_textured_vrm_color13(path));
    let vec3 = fixture_color0_path("color13-vec3", |path| {
        write_demo_textured_vrm_color13_vec3(path)
    });
    let both = fixture_color0_path("color12-and-color13", |path| {
        write_demo_textured_vrm_color12_and_color13(path)
    });
    let leftover = fixture_color0_path("leftover-color13", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color12_model = load_model(&color12).unwrap();
    let color13_model = load_model(&color13).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color13_model.primitives[0].colors,
        vec![[0.4, 0.5, 0.8, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.4, 0.5, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.125).abs() < 1e-5);
        assert!((color[2] - 0.32).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color12_model.primitives[0].colors,
        vec![[0.5, 0.25, 0.4, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color12_renderer = PuppetRenderer::from_model_path(&color12).unwrap();
    let mut color13_renderer = PuppetRenderer::from_model_path(&color13).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color12_frame =
        color12_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color13_frame =
        color13_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color13_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color13_frame.checksum(), color12_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color13_frame.checksum());
    assert_ne!(both_frame.checksum(), color12_frame.checksum());
    assert_ne!(both_frame.checksum(), color13_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color13_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color13", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color12 = fixture_color0_path("vrm1-color12-color13", |path| {
        write_demo_textured_vrm1_color12(path)
    });
    let color13 = fixture_color0_path("vrm1-color13", |path| {
        write_demo_textured_vrm1_color13(path)
    });
    let vec3 = fixture_color0_path("vrm1-color13-vec3", |path| {
        write_demo_textured_vrm1_color13_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color12-and-color13", |path| {
        write_demo_textured_vrm1_color12_and_color13(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color13", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color13_model = load_model(&color13).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color13_model.primitives[0].colors,
        vec![[0.4, 0.5, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.125).abs() < 1e-5);
        assert!((color[2] - 0.32).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color12_renderer = PuppetRenderer::from_model_path(&color12).unwrap();
    let mut color13_renderer = PuppetRenderer::from_model_path(&color13).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color12_frame =
        color12_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color13_frame =
        color13_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color13_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color13_frame.checksum(), color12_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color13_frame.checksum());
    assert_ne!(both_frame.checksum(), color12_frame.checksum());
    assert_ne!(both_frame.checksum(), color13_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color14_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color14", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color13 = fixture_color0_path("color13-color14", |path| {
        write_demo_textured_vrm_color13(path)
    });
    let color14 = fixture_color0_path("color14", |path| write_demo_textured_vrm_color14(path));
    let vec3 = fixture_color0_path("color14-vec3", |path| {
        write_demo_textured_vrm_color14_vec3(path)
    });
    let both = fixture_color0_path("color13-and-color14", |path| {
        write_demo_textured_vrm_color13_and_color14(path)
    });
    let leftover = fixture_color0_path("leftover-color14", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color13_model = load_model(&color13).unwrap();
    let color14_model = load_model(&color14).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color14_model.primitives[0].colors,
        vec![[0.8, 0.5, 0.4, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.8, 0.5, 0.4, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.32).abs() < 1e-5);
        assert!((color[1] - 0.25).abs() < 1e-5);
        assert!((color[2] - 0.32).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color13_model.primitives[0].colors,
        vec![[0.4, 0.5, 0.8, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color13_renderer = PuppetRenderer::from_model_path(&color13).unwrap();
    let mut color14_renderer = PuppetRenderer::from_model_path(&color14).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color13_frame =
        color13_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color14_frame =
        color14_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color14_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color14_frame.checksum(), color13_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color14_frame.checksum());
    assert_ne!(both_frame.checksum(), color13_frame.checksum());
    assert_ne!(both_frame.checksum(), color14_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color14_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color14", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color13 = fixture_color0_path("vrm1-color13-color14", |path| {
        write_demo_textured_vrm1_color13(path)
    });
    let color14 = fixture_color0_path("vrm1-color14", |path| {
        write_demo_textured_vrm1_color14(path)
    });
    let vec3 = fixture_color0_path("vrm1-color14-vec3", |path| {
        write_demo_textured_vrm1_color14_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color13-and-color14", |path| {
        write_demo_textured_vrm1_color13_and_color14(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color14", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color14_model = load_model(&color14).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color14_model.primitives[0].colors,
        vec![[0.8, 0.5, 0.4, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.32).abs() < 1e-5);
        assert!((color[1] - 0.25).abs() < 1e-5);
        assert!((color[2] - 0.32).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color13_renderer = PuppetRenderer::from_model_path(&color13).unwrap();
    let mut color14_renderer = PuppetRenderer::from_model_path(&color14).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color13_frame =
        color13_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color14_frame =
        color14_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color14_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color14_frame.checksum(), color13_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color14_frame.checksum());
    assert_ne!(both_frame.checksum(), color13_frame.checksum());
    assert_ne!(both_frame.checksum(), color14_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color15_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color15", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color14 = fixture_color0_path("color14-color15", |path| {
        write_demo_textured_vrm_color14(path)
    });
    let color15 = fixture_color0_path("color15", |path| write_demo_textured_vrm_color15(path));
    let vec3 = fixture_color0_path("color15-vec3", |path| {
        write_demo_textured_vrm_color15_vec3(path)
    });
    let both = fixture_color0_path("color14-and-color15", |path| {
        write_demo_textured_vrm_color14_and_color15(path)
    });
    let leftover = fixture_color0_path("leftover-color15", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color14_model = load_model(&color14).unwrap();
    let color15_model = load_model(&color15).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color15_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.4, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.4, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.4).abs() < 1e-5);
        assert!((color[1] - 0.4).abs() < 1e-5);
        assert!((color[2] - 0.16).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color14_model.primitives[0].colors,
        vec![[0.8, 0.5, 0.4, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color14_renderer = PuppetRenderer::from_model_path(&color14).unwrap();
    let mut color15_renderer = PuppetRenderer::from_model_path(&color15).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color14_frame =
        color14_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color15_frame =
        color15_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color15_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color15_frame.checksum(), color14_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color15_frame.checksum());
    assert_ne!(both_frame.checksum(), color14_frame.checksum());
    assert_ne!(both_frame.checksum(), color15_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color15_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color15", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color14 = fixture_color0_path("vrm1-color14-color15", |path| {
        write_demo_textured_vrm1_color14(path)
    });
    let color15 = fixture_color0_path("vrm1-color15", |path| {
        write_demo_textured_vrm1_color15(path)
    });
    let vec3 = fixture_color0_path("vrm1-color15-vec3", |path| {
        write_demo_textured_vrm1_color15_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color14-and-color15", |path| {
        write_demo_textured_vrm1_color14_and_color15(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color15", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color15_model = load_model(&color15).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color15_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.4, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.4).abs() < 1e-5);
        assert!((color[1] - 0.4).abs() < 1e-5);
        assert!((color[2] - 0.16).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color14_renderer = PuppetRenderer::from_model_path(&color14).unwrap();
    let mut color15_renderer = PuppetRenderer::from_model_path(&color15).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color14_frame =
        color14_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color15_frame =
        color15_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color15_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color15_frame.checksum(), color14_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color15_frame.checksum());
    assert_ne!(both_frame.checksum(), color14_frame.checksum());
    assert_ne!(both_frame.checksum(), color15_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color16_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color16", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color15 = fixture_color0_path("color15-color16", |path| {
        write_demo_textured_vrm_color15(path)
    });
    let color16 = fixture_color0_path("color16", |path| write_demo_textured_vrm_color16(path));
    let vec3 = fixture_color0_path("color16-vec3", |path| {
        write_demo_textured_vrm_color16_vec3(path)
    });
    let both = fixture_color0_path("color15-and-color16", |path| {
        write_demo_textured_vrm_color15_and_color16(path)
    });
    let leftover = fixture_color0_path("leftover-color16", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color15_model = load_model(&color15).unwrap();
    let color16_model = load_model(&color16).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color16_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.32).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color15_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.4, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color15_renderer = PuppetRenderer::from_model_path(&color15).unwrap();
    let mut color16_renderer = PuppetRenderer::from_model_path(&color16).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color15_frame =
        color15_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color16_frame =
        color16_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color16_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color16_frame.checksum(), color15_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color16_frame.checksum());
    assert_ne!(both_frame.checksum(), color15_frame.checksum());
    assert_ne!(both_frame.checksum(), color16_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color16_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color16", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color15 = fixture_color0_path("vrm1-color15-color16", |path| {
        write_demo_textured_vrm1_color15(path)
    });
    let color16 = fixture_color0_path("vrm1-color16", |path| {
        write_demo_textured_vrm1_color16(path)
    });
    let vec3 = fixture_color0_path("vrm1-color16-vec3", |path| {
        write_demo_textured_vrm1_color16_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color15-and-color16", |path| {
        write_demo_textured_vrm1_color15_and_color16(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color16", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color16_model = load_model(&color16).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color16_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.32).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color15_renderer = PuppetRenderer::from_model_path(&color15).unwrap();
    let mut color16_renderer = PuppetRenderer::from_model_path(&color16).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color15_frame =
        color15_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color16_frame =
        color16_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color16_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color16_frame.checksum(), color15_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color16_frame.checksum());
    assert_ne!(both_frame.checksum(), color15_frame.checksum());
    assert_ne!(both_frame.checksum(), color16_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color17_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color17", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color16 = fixture_color0_path("color16-color17", |path| {
        write_demo_textured_vrm_color16(path)
    });
    let color17 = fixture_color0_path("color17", |path| write_demo_textured_vrm_color17(path));
    let vec3 = fixture_color0_path("color17-vec3", |path| {
        write_demo_textured_vrm_color17_vec3(path)
    });
    let both = fixture_color0_path("color16-and-color17", |path| {
        write_demo_textured_vrm_color16_and_color17(path)
    });
    let leftover = fixture_color0_path("leftover-color17", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color16_model = load_model(&color16).unwrap();
    let color17_model = load_model(&color17).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color17_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color16_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color16_renderer = PuppetRenderer::from_model_path(&color16).unwrap();
    let mut color17_renderer = PuppetRenderer::from_model_path(&color17).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color16_frame =
        color16_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color17_frame =
        color17_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color17_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color17_frame.checksum(), color16_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color17_frame.checksum());
    assert_ne!(both_frame.checksum(), color16_frame.checksum());
    assert_ne!(both_frame.checksum(), color17_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color17_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color17", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color16 = fixture_color0_path("vrm1-color16-color17", |path| {
        write_demo_textured_vrm1_color16(path)
    });
    let color17 = fixture_color0_path("vrm1-color17", |path| {
        write_demo_textured_vrm1_color17(path)
    });
    let vec3 = fixture_color0_path("vrm1-color17-vec3", |path| {
        write_demo_textured_vrm1_color17_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color16-and-color17", |path| {
        write_demo_textured_vrm1_color16_and_color17(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color17", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color17_model = load_model(&color17).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color17_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color16_renderer = PuppetRenderer::from_model_path(&color16).unwrap();
    let mut color17_renderer = PuppetRenderer::from_model_path(&color17).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color16_frame =
        color16_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color17_frame =
        color17_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color17_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color17_frame.checksum(), color16_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color17_frame.checksum());
    assert_ne!(both_frame.checksum(), color16_frame.checksum());
    assert_ne!(both_frame.checksum(), color17_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color18_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color18", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color17 = fixture_color0_path("color17-color18", |path| {
        write_demo_textured_vrm_color17(path)
    });
    let color18 = fixture_color0_path("color18", |path| write_demo_textured_vrm_color18(path));
    let vec3 = fixture_color0_path("color18-vec3", |path| {
        write_demo_textured_vrm_color18_vec3(path)
    });
    let both = fixture_color0_path("color17-and-color18", |path| {
        write_demo_textured_vrm_color17_and_color18(path)
    });
    let leftover = fixture_color0_path("leftover-color18", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color17_model = load_model(&color17).unwrap();
    let color18_model = load_model(&color18).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color18_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color17_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color17_renderer = PuppetRenderer::from_model_path(&color17).unwrap();
    let mut color18_renderer = PuppetRenderer::from_model_path(&color18).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color17_frame =
        color17_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color18_frame =
        color18_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color18_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color18_frame.checksum(), color17_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color18_frame.checksum());
    assert_ne!(both_frame.checksum(), color17_frame.checksum());
    assert_ne!(both_frame.checksum(), color18_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color18_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color18", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color17 = fixture_color0_path("vrm1-color17-color18", |path| {
        write_demo_textured_vrm1_color17(path)
    });
    let color18 = fixture_color0_path("vrm1-color18", |path| {
        write_demo_textured_vrm1_color18(path)
    });
    let vec3 = fixture_color0_path("vrm1-color18-vec3", |path| {
        write_demo_textured_vrm1_color18_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color17-and-color18", |path| {
        write_demo_textured_vrm1_color17_and_color18(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color18", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color18_model = load_model(&color18).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color18_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color17_renderer = PuppetRenderer::from_model_path(&color17).unwrap();
    let mut color18_renderer = PuppetRenderer::from_model_path(&color18).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color17_frame =
        color17_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color18_frame =
        color18_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color18_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color18_frame.checksum(), color17_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color18_frame.checksum());
    assert_ne!(both_frame.checksum(), color17_frame.checksum());
    assert_ne!(both_frame.checksum(), color18_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color19_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color19", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color18 = fixture_color0_path("color18-color19", |path| {
        write_demo_textured_vrm_color18(path)
    });
    let color19 = fixture_color0_path("color19", |path| write_demo_textured_vrm_color19(path));
    let vec3 = fixture_color0_path("color19-vec3", |path| {
        write_demo_textured_vrm_color19_vec3(path)
    });
    let both = fixture_color0_path("color18-and-color19", |path| {
        write_demo_textured_vrm_color18_and_color19(path)
    });
    let leftover = fixture_color0_path("leftover-color19", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color18_model = load_model(&color18).unwrap();
    let color19_model = load_model(&color19).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color19_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color18_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color18_renderer = PuppetRenderer::from_model_path(&color18).unwrap();
    let mut color19_renderer = PuppetRenderer::from_model_path(&color19).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color18_frame =
        color18_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color19_frame =
        color19_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color19_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color19_frame.checksum(), color18_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color19_frame.checksum());
    assert_ne!(both_frame.checksum(), color18_frame.checksum());
    assert_ne!(both_frame.checksum(), color19_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color19_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color19", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color18 = fixture_color0_path("vrm1-color18-color19", |path| {
        write_demo_textured_vrm1_color18(path)
    });
    let color19 = fixture_color0_path("vrm1-color19", |path| {
        write_demo_textured_vrm1_color19(path)
    });
    let vec3 = fixture_color0_path("vrm1-color19-vec3", |path| {
        write_demo_textured_vrm1_color19_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color18-and-color19", |path| {
        write_demo_textured_vrm1_color18_and_color19(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color19", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color19_model = load_model(&color19).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color19_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color18_renderer = PuppetRenderer::from_model_path(&color18).unwrap();
    let mut color19_renderer = PuppetRenderer::from_model_path(&color19).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color18_frame =
        color18_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color19_frame =
        color19_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color19_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color19_frame.checksum(), color18_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color19_frame.checksum());
    assert_ne!(both_frame.checksum(), color18_frame.checksum());
    assert_ne!(both_frame.checksum(), color19_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color20_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color20", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color19 = fixture_color0_path("color19-color20", |path| {
        write_demo_textured_vrm_color19(path)
    });
    let color20 = fixture_color0_path("color20", |path| write_demo_textured_vrm_color20(path));
    let vec3 = fixture_color0_path("color20-vec3", |path| {
        write_demo_textured_vrm_color20_vec3(path)
    });
    let both = fixture_color0_path("color19-and-color20", |path| {
        write_demo_textured_vrm_color19_and_color20(path)
    });
    let leftover = fixture_color0_path("leftover-color20", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color19_model = load_model(&color19).unwrap();
    let color20_model = load_model(&color20).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color20_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color19_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color19_renderer = PuppetRenderer::from_model_path(&color19).unwrap();
    let mut color20_renderer = PuppetRenderer::from_model_path(&color20).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color19_frame =
        color19_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color20_frame =
        color20_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color20_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color20_frame.checksum(), color19_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color20_frame.checksum());
    assert_ne!(both_frame.checksum(), color19_frame.checksum());
    assert_ne!(both_frame.checksum(), color20_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color20_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color20", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color19 = fixture_color0_path("vrm1-color19-color20", |path| {
        write_demo_textured_vrm1_color19(path)
    });
    let color20 = fixture_color0_path("vrm1-color20", |path| {
        write_demo_textured_vrm1_color20(path)
    });
    let vec3 = fixture_color0_path("vrm1-color20-vec3", |path| {
        write_demo_textured_vrm1_color20_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color19-and-color20", |path| {
        write_demo_textured_vrm1_color19_and_color20(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color20", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color20_model = load_model(&color20).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color20_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color19_renderer = PuppetRenderer::from_model_path(&color19).unwrap();
    let mut color20_renderer = PuppetRenderer::from_model_path(&color20).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color19_frame =
        color19_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color20_frame =
        color20_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color20_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color20_frame.checksum(), color19_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color20_frame.checksum());
    assert_ne!(both_frame.checksum(), color19_frame.checksum());
    assert_ne!(both_frame.checksum(), color20_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color21_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color21", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color20 = fixture_color0_path("color20-color21", |path| {
        write_demo_textured_vrm_color20(path)
    });
    let color21 = fixture_color0_path("color21", |path| write_demo_textured_vrm_color21(path));
    let vec3 = fixture_color0_path("color21-vec3", |path| {
        write_demo_textured_vrm_color21_vec3(path)
    });
    let both = fixture_color0_path("color20-and-color21", |path| {
        write_demo_textured_vrm_color20_and_color21(path)
    });
    let leftover = fixture_color0_path("leftover-color21", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color20_model = load_model(&color20).unwrap();
    let color21_model = load_model(&color21).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color21_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color20_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color20_renderer = PuppetRenderer::from_model_path(&color20).unwrap();
    let mut color21_renderer = PuppetRenderer::from_model_path(&color21).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color20_frame =
        color20_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color21_frame =
        color21_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color21_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color21_frame.checksum(), color20_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color21_frame.checksum());
    assert_ne!(both_frame.checksum(), color20_frame.checksum());
    assert_ne!(both_frame.checksum(), color21_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color21_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color21", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color20 = fixture_color0_path("vrm1-color20-color21", |path| {
        write_demo_textured_vrm1_color20(path)
    });
    let color21 = fixture_color0_path("vrm1-color21", |path| {
        write_demo_textured_vrm1_color21(path)
    });
    let vec3 = fixture_color0_path("vrm1-color21-vec3", |path| {
        write_demo_textured_vrm1_color21_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color20-and-color21", |path| {
        write_demo_textured_vrm1_color20_and_color21(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color21", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color21_model = load_model(&color21).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color21_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color20_renderer = PuppetRenderer::from_model_path(&color20).unwrap();
    let mut color21_renderer = PuppetRenderer::from_model_path(&color21).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color20_frame =
        color20_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color21_frame =
        color21_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color21_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color21_frame.checksum(), color20_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color21_frame.checksum());
    assert_ne!(both_frame.checksum(), color20_frame.checksum());
    assert_ne!(both_frame.checksum(), color21_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color22_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color22", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color21 = fixture_color0_path("color21-color22", |path| {
        write_demo_textured_vrm_color21(path)
    });
    let color22 = fixture_color0_path("color22", |path| write_demo_textured_vrm_color22(path));
    let vec3 = fixture_color0_path("color22-vec3", |path| {
        write_demo_textured_vrm_color22_vec3(path)
    });
    let both = fixture_color0_path("color21-and-color22", |path| {
        write_demo_textured_vrm_color21_and_color22(path)
    });
    let leftover = fixture_color0_path("leftover-color22", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color21_model = load_model(&color21).unwrap();
    let color22_model = load_model(&color22).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color22_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color21_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color21_renderer = PuppetRenderer::from_model_path(&color21).unwrap();
    let mut color22_renderer = PuppetRenderer::from_model_path(&color22).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color21_frame =
        color21_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color22_frame =
        color22_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color22_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color22_frame.checksum(), color21_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color22_frame.checksum());
    assert_ne!(both_frame.checksum(), color21_frame.checksum());
    assert_ne!(both_frame.checksum(), color22_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color22_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color22", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color21 = fixture_color0_path("vrm1-color21-color22", |path| {
        write_demo_textured_vrm1_color21(path)
    });
    let color22 = fixture_color0_path("vrm1-color22", |path| {
        write_demo_textured_vrm1_color22(path)
    });
    let vec3 = fixture_color0_path("vrm1-color22-vec3", |path| {
        write_demo_textured_vrm1_color22_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color21-and-color22", |path| {
        write_demo_textured_vrm1_color21_and_color22(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color22", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color22_model = load_model(&color22).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color22_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color21_renderer = PuppetRenderer::from_model_path(&color21).unwrap();
    let mut color22_renderer = PuppetRenderer::from_model_path(&color22).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color21_frame =
        color21_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color22_frame =
        color22_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color22_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color22_frame.checksum(), color21_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color22_frame.checksum());
    assert_ne!(both_frame.checksum(), color21_frame.checksum());
    assert_ne!(both_frame.checksum(), color22_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color23_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color23", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color22 = fixture_color0_path("color22-color23", |path| {
        write_demo_textured_vrm_color22(path)
    });
    let color23 = fixture_color0_path("color23", |path| write_demo_textured_vrm_color23(path));
    let vec3 = fixture_color0_path("color23-vec3", |path| {
        write_demo_textured_vrm_color23_vec3(path)
    });
    let both = fixture_color0_path("color22-and-color23", |path| {
        write_demo_textured_vrm_color22_and_color23(path)
    });
    let leftover = fixture_color0_path("leftover-color23", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color22_model = load_model(&color22).unwrap();
    let color23_model = load_model(&color23).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color23_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color22_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color22_renderer = PuppetRenderer::from_model_path(&color22).unwrap();
    let mut color23_renderer = PuppetRenderer::from_model_path(&color23).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color22_frame =
        color22_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color23_frame =
        color23_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color23_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color23_frame.checksum(), color22_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color23_frame.checksum());
    assert_ne!(both_frame.checksum(), color22_frame.checksum());
    assert_ne!(both_frame.checksum(), color23_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color23_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color23", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color22 = fixture_color0_path("vrm1-color22-color23", |path| {
        write_demo_textured_vrm1_color22(path)
    });
    let color23 = fixture_color0_path("vrm1-color23", |path| {
        write_demo_textured_vrm1_color23(path)
    });
    let vec3 = fixture_color0_path("vrm1-color23-vec3", |path| {
        write_demo_textured_vrm1_color23_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color22-and-color23", |path| {
        write_demo_textured_vrm1_color22_and_color23(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color23", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color23_model = load_model(&color23).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color23_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color22_renderer = PuppetRenderer::from_model_path(&color22).unwrap();
    let mut color23_renderer = PuppetRenderer::from_model_path(&color23).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color22_frame =
        color22_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color23_frame =
        color23_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color23_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color23_frame.checksum(), color22_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color23_frame.checksum());
    assert_ne!(both_frame.checksum(), color22_frame.checksum());
    assert_ne!(both_frame.checksum(), color23_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color24_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color24", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color23 = fixture_color0_path("color23-color24", |path| {
        write_demo_textured_vrm_color23(path)
    });
    let color24 = fixture_color0_path("color24", |path| write_demo_textured_vrm_color24(path));
    let vec3 = fixture_color0_path("color24-vec3", |path| {
        write_demo_textured_vrm_color24_vec3(path)
    });
    let both = fixture_color0_path("color23-and-color24", |path| {
        write_demo_textured_vrm_color23_and_color24(path)
    });
    let leftover = fixture_color0_path("leftover-color24", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color23_model = load_model(&color23).unwrap();
    let color24_model = load_model(&color24).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color24_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color23_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color23_renderer = PuppetRenderer::from_model_path(&color23).unwrap();
    let mut color24_renderer = PuppetRenderer::from_model_path(&color24).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color23_frame =
        color23_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color24_frame =
        color24_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color24_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color24_frame.checksum(), color23_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color24_frame.checksum());
    assert_ne!(both_frame.checksum(), color23_frame.checksum());
    assert_ne!(both_frame.checksum(), color24_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color24_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color24", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color23 = fixture_color0_path("vrm1-color23-color24", |path| {
        write_demo_textured_vrm1_color23(path)
    });
    let color24 = fixture_color0_path("vrm1-color24", |path| {
        write_demo_textured_vrm1_color24(path)
    });
    let vec3 = fixture_color0_path("vrm1-color24-vec3", |path| {
        write_demo_textured_vrm1_color24_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color23-and-color24", |path| {
        write_demo_textured_vrm1_color23_and_color24(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color24", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color24_model = load_model(&color24).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color24_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color23_renderer = PuppetRenderer::from_model_path(&color23).unwrap();
    let mut color24_renderer = PuppetRenderer::from_model_path(&color24).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color23_frame =
        color23_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color24_frame =
        color24_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color24_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color24_frame.checksum(), color23_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color24_frame.checksum());
    assert_ne!(both_frame.checksum(), color23_frame.checksum());
    assert_ne!(both_frame.checksum(), color24_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color25_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color25", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color24 = fixture_color0_path("color24-color25", |path| {
        write_demo_textured_vrm_color24(path)
    });
    let color25 = fixture_color0_path("color25", |path| write_demo_textured_vrm_color25(path));
    let vec3 = fixture_color0_path("color25-vec3", |path| {
        write_demo_textured_vrm_color25_vec3(path)
    });
    let both = fixture_color0_path("color24-and-color25", |path| {
        write_demo_textured_vrm_color24_and_color25(path)
    });
    let leftover = fixture_color0_path("leftover-color25", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color24_model = load_model(&color24).unwrap();
    let color25_model = load_model(&color25).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color25_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color24_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color24_renderer = PuppetRenderer::from_model_path(&color24).unwrap();
    let mut color25_renderer = PuppetRenderer::from_model_path(&color25).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color24_frame =
        color24_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color25_frame =
        color25_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color25_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color25_frame.checksum(), color24_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color25_frame.checksum());
    assert_ne!(both_frame.checksum(), color24_frame.checksum());
    assert_ne!(both_frame.checksum(), color25_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color25_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color25", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color24 = fixture_color0_path("vrm1-color24-color25", |path| {
        write_demo_textured_vrm1_color24(path)
    });
    let color25 = fixture_color0_path("vrm1-color25", |path| {
        write_demo_textured_vrm1_color25(path)
    });
    let vec3 = fixture_color0_path("vrm1-color25-vec3", |path| {
        write_demo_textured_vrm1_color25_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color24-and-color25", |path| {
        write_demo_textured_vrm1_color24_and_color25(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color25", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color25_model = load_model(&color25).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color25_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color24_renderer = PuppetRenderer::from_model_path(&color24).unwrap();
    let mut color25_renderer = PuppetRenderer::from_model_path(&color25).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color24_frame =
        color24_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color25_frame =
        color25_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color25_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color25_frame.checksum(), color24_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color25_frame.checksum());
    assert_ne!(both_frame.checksum(), color24_frame.checksum());
    assert_ne!(both_frame.checksum(), color25_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color26_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color26", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color25 = fixture_color0_path("color25-color26", |path| {
        write_demo_textured_vrm_color25(path)
    });
    let color26 = fixture_color0_path("color26", |path| write_demo_textured_vrm_color26(path));
    let vec3 = fixture_color0_path("color26-vec3", |path| {
        write_demo_textured_vrm_color26_vec3(path)
    });
    let both = fixture_color0_path("color25-and-color26", |path| {
        write_demo_textured_vrm_color25_and_color26(path)
    });
    let leftover = fixture_color0_path("leftover-color26", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color25_model = load_model(&color25).unwrap();
    let color26_model = load_model(&color26).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color26_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color25_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color25_renderer = PuppetRenderer::from_model_path(&color25).unwrap();
    let mut color26_renderer = PuppetRenderer::from_model_path(&color26).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color25_frame =
        color25_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color26_frame =
        color26_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color26_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color26_frame.checksum(), color25_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color26_frame.checksum());
    assert_ne!(both_frame.checksum(), color25_frame.checksum());
    assert_ne!(both_frame.checksum(), color26_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color26_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color26", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color25 = fixture_color0_path("vrm1-color25-color26", |path| {
        write_demo_textured_vrm1_color25(path)
    });
    let color26 = fixture_color0_path("vrm1-color26", |path| {
        write_demo_textured_vrm1_color26(path)
    });
    let vec3 = fixture_color0_path("vrm1-color26-vec3", |path| {
        write_demo_textured_vrm1_color26_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color25-and-color26", |path| {
        write_demo_textured_vrm1_color25_and_color26(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color26", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color26_model = load_model(&color26).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color26_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color25_renderer = PuppetRenderer::from_model_path(&color25).unwrap();
    let mut color26_renderer = PuppetRenderer::from_model_path(&color26).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color25_frame =
        color25_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color26_frame =
        color26_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color26_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color26_frame.checksum(), color25_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color26_frame.checksum());
    assert_ne!(both_frame.checksum(), color25_frame.checksum());
    assert_ne!(both_frame.checksum(), color26_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color27_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color27", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color26 = fixture_color0_path("color26-color27", |path| {
        write_demo_textured_vrm_color26(path)
    });
    let color27 = fixture_color0_path("color27", |path| write_demo_textured_vrm_color27(path));
    let vec3 = fixture_color0_path("color27-vec3", |path| {
        write_demo_textured_vrm_color27_vec3(path)
    });
    let both = fixture_color0_path("color26-and-color27", |path| {
        write_demo_textured_vrm_color26_and_color27(path)
    });
    let leftover = fixture_color0_path("leftover-color27", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color26_model = load_model(&color26).unwrap();
    let color27_model = load_model(&color27).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color27_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color26_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color26_renderer = PuppetRenderer::from_model_path(&color26).unwrap();
    let mut color27_renderer = PuppetRenderer::from_model_path(&color27).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color26_frame =
        color26_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color27_frame =
        color27_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color27_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color27_frame.checksum(), color26_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color27_frame.checksum());
    assert_ne!(both_frame.checksum(), color26_frame.checksum());
    assert_ne!(both_frame.checksum(), color27_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color27_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color27", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color26 = fixture_color0_path("vrm1-color26-color27", |path| {
        write_demo_textured_vrm1_color26(path)
    });
    let color27 = fixture_color0_path("vrm1-color27", |path| {
        write_demo_textured_vrm1_color27(path)
    });
    let vec3 = fixture_color0_path("vrm1-color27-vec3", |path| {
        write_demo_textured_vrm1_color27_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color26-and-color27", |path| {
        write_demo_textured_vrm1_color26_and_color27(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color27", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color27_model = load_model(&color27).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color27_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color26_renderer = PuppetRenderer::from_model_path(&color26).unwrap();
    let mut color27_renderer = PuppetRenderer::from_model_path(&color27).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color26_frame =
        color26_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color27_frame =
        color27_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color27_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color27_frame.checksum(), color26_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color27_frame.checksum());
    assert_ne!(both_frame.checksum(), color26_frame.checksum());
    assert_ne!(both_frame.checksum(), color27_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color28_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color28", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color27 = fixture_color0_path("color27-color28", |path| {
        write_demo_textured_vrm_color27(path)
    });
    let color28 = fixture_color0_path("color28", |path| write_demo_textured_vrm_color28(path));
    let vec3 = fixture_color0_path("color28-vec3", |path| {
        write_demo_textured_vrm_color28_vec3(path)
    });
    let both = fixture_color0_path("color27-and-color28", |path| {
        write_demo_textured_vrm_color27_and_color28(path)
    });
    let leftover = fixture_color0_path("leftover-color28", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color27_model = load_model(&color27).unwrap();
    let color28_model = load_model(&color28).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color28_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color27_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color27_renderer = PuppetRenderer::from_model_path(&color27).unwrap();
    let mut color28_renderer = PuppetRenderer::from_model_path(&color28).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color27_frame =
        color27_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color28_frame =
        color28_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color28_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color28_frame.checksum(), color27_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color28_frame.checksum());
    assert_ne!(both_frame.checksum(), color27_frame.checksum());
    assert_ne!(both_frame.checksum(), color28_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color28_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color28", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color27 = fixture_color0_path("vrm1-color27-color28", |path| {
        write_demo_textured_vrm1_color27(path)
    });
    let color28 = fixture_color0_path("vrm1-color28", |path| {
        write_demo_textured_vrm1_color28(path)
    });
    let vec3 = fixture_color0_path("vrm1-color28-vec3", |path| {
        write_demo_textured_vrm1_color28_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color27-and-color28", |path| {
        write_demo_textured_vrm1_color27_and_color28(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color28", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color28_model = load_model(&color28).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color28_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color27_renderer = PuppetRenderer::from_model_path(&color27).unwrap();
    let mut color28_renderer = PuppetRenderer::from_model_path(&color28).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color27_frame =
        color27_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color28_frame =
        color28_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color28_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color28_frame.checksum(), color27_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color28_frame.checksum());
    assert_ne!(both_frame.checksum(), color27_frame.checksum());
    assert_ne!(both_frame.checksum(), color28_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color29_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color29", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color28 = fixture_color0_path("color28-color29", |path| {
        write_demo_textured_vrm_color28(path)
    });
    let color29 = fixture_color0_path("color29", |path| write_demo_textured_vrm_color29(path));
    let vec3 = fixture_color0_path("color29-vec3", |path| {
        write_demo_textured_vrm_color29_vec3(path)
    });
    let both = fixture_color0_path("color28-and-color29", |path| {
        write_demo_textured_vrm_color28_and_color29(path)
    });
    let leftover = fixture_color0_path("leftover-color29", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color28_model = load_model(&color28).unwrap();
    let color29_model = load_model(&color29).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color29_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color28_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color28_renderer = PuppetRenderer::from_model_path(&color28).unwrap();
    let mut color29_renderer = PuppetRenderer::from_model_path(&color29).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color28_frame =
        color28_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color29_frame =
        color29_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color29_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color29_frame.checksum(), color28_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color29_frame.checksum());
    assert_ne!(both_frame.checksum(), color28_frame.checksum());
    assert_ne!(both_frame.checksum(), color29_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color29_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color29", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color28 = fixture_color0_path("vrm1-color28-color29", |path| {
        write_demo_textured_vrm1_color28(path)
    });
    let color29 = fixture_color0_path("vrm1-color29", |path| {
        write_demo_textured_vrm1_color29(path)
    });
    let vec3 = fixture_color0_path("vrm1-color29-vec3", |path| {
        write_demo_textured_vrm1_color29_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color28-and-color29", |path| {
        write_demo_textured_vrm1_color28_and_color29(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color29", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color29_model = load_model(&color29).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color29_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color28_renderer = PuppetRenderer::from_model_path(&color28).unwrap();
    let mut color29_renderer = PuppetRenderer::from_model_path(&color29).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color28_frame =
        color28_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color29_frame =
        color29_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color29_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color29_frame.checksum(), color28_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color29_frame.checksum());
    assert_ne!(both_frame.checksum(), color28_frame.checksum());
    assert_ne!(both_frame.checksum(), color29_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color30_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color30", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color29 = fixture_color0_path("color29-color30", |path| {
        write_demo_textured_vrm_color29(path)
    });
    let color30 = fixture_color0_path("color30", |path| write_demo_textured_vrm_color30(path));
    let vec3 = fixture_color0_path("color30-vec3", |path| {
        write_demo_textured_vrm_color30_vec3(path)
    });
    let both = fixture_color0_path("color29-and-color30", |path| {
        write_demo_textured_vrm_color29_and_color30(path)
    });
    let leftover = fixture_color0_path("leftover-color30", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color29_model = load_model(&color29).unwrap();
    let color30_model = load_model(&color30).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color30_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color29_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color29_renderer = PuppetRenderer::from_model_path(&color29).unwrap();
    let mut color30_renderer = PuppetRenderer::from_model_path(&color30).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color29_frame =
        color29_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color30_frame =
        color30_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color30_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color30_frame.checksum(), color29_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color30_frame.checksum());
    assert_ne!(both_frame.checksum(), color29_frame.checksum());
    assert_ne!(both_frame.checksum(), color30_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color30_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color30", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color29 = fixture_color0_path("vrm1-color29-color30", |path| {
        write_demo_textured_vrm1_color29(path)
    });
    let color30 = fixture_color0_path("vrm1-color30", |path| {
        write_demo_textured_vrm1_color30(path)
    });
    let vec3 = fixture_color0_path("vrm1-color30-vec3", |path| {
        write_demo_textured_vrm1_color30_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color29-and-color30", |path| {
        write_demo_textured_vrm1_color29_and_color30(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color30", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color30_model = load_model(&color30).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color30_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color29_renderer = PuppetRenderer::from_model_path(&color29).unwrap();
    let mut color30_renderer = PuppetRenderer::from_model_path(&color30).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color29_frame =
        color29_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color30_frame =
        color30_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color30_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color30_frame.checksum(), color29_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color30_frame.checksum());
    assert_ne!(both_frame.checksum(), color29_frame.checksum());
    assert_ne!(both_frame.checksum(), color30_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color31_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color31", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color30 = fixture_color0_path("color30-color31", |path| {
        write_demo_textured_vrm_color30(path)
    });
    let color31 = fixture_color0_path("color31", |path| write_demo_textured_vrm_color31(path));
    let vec3 = fixture_color0_path("color31-vec3", |path| {
        write_demo_textured_vrm_color31_vec3(path)
    });
    let both = fixture_color0_path("color30-and-color31", |path| {
        write_demo_textured_vrm_color30_and_color31(path)
    });
    let leftover = fixture_color0_path("leftover-color31", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color30_model = load_model(&color30).unwrap();
    let color31_model = load_model(&color31).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color31_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color30_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color30_renderer = PuppetRenderer::from_model_path(&color30).unwrap();
    let mut color31_renderer = PuppetRenderer::from_model_path(&color31).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color30_frame =
        color30_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color31_frame =
        color31_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color31_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color31_frame.checksum(), color30_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color31_frame.checksum());
    assert_ne!(both_frame.checksum(), color30_frame.checksum());
    assert_ne!(both_frame.checksum(), color31_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color31_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color31", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color30 = fixture_color0_path("vrm1-color30-color31", |path| {
        write_demo_textured_vrm1_color30(path)
    });
    let color31 = fixture_color0_path("vrm1-color31", |path| {
        write_demo_textured_vrm1_color31(path)
    });
    let vec3 = fixture_color0_path("vrm1-color31-vec3", |path| {
        write_demo_textured_vrm1_color31_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color30-and-color31", |path| {
        write_demo_textured_vrm1_color30_and_color31(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color31", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color31_model = load_model(&color31).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color31_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color30_renderer = PuppetRenderer::from_model_path(&color30).unwrap();
    let mut color31_renderer = PuppetRenderer::from_model_path(&color31).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color30_frame =
        color30_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color31_frame =
        color31_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color31_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color31_frame.checksum(), color30_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color31_frame.checksum());
    assert_ne!(both_frame.checksum(), color30_frame.checksum());
    assert_ne!(both_frame.checksum(), color31_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color32_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color32", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color31 = fixture_color0_path("color31-color32", |path| {
        write_demo_textured_vrm_color31(path)
    });
    let color32 = fixture_color0_path("color32", |path| write_demo_textured_vrm_color32(path));
    let vec3 = fixture_color0_path("color32-vec3", |path| {
        write_demo_textured_vrm_color32_vec3(path)
    });
    let both = fixture_color0_path("color31-and-color32", |path| {
        write_demo_textured_vrm_color31_and_color32(path)
    });
    let leftover = fixture_color0_path("leftover-color32", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color31_model = load_model(&color31).unwrap();
    let color32_model = load_model(&color32).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color32_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color31_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color31_renderer = PuppetRenderer::from_model_path(&color31).unwrap();
    let mut color32_renderer = PuppetRenderer::from_model_path(&color32).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color31_frame =
        color31_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color32_frame =
        color32_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color32_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color32_frame.checksum(), color31_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color32_frame.checksum());
    assert_ne!(both_frame.checksum(), color31_frame.checksum());
    assert_ne!(both_frame.checksum(), color32_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color32_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color32", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color31 = fixture_color0_path("vrm1-color31-color32", |path| {
        write_demo_textured_vrm1_color31(path)
    });
    let color32 = fixture_color0_path("vrm1-color32", |path| {
        write_demo_textured_vrm1_color32(path)
    });
    let vec3 = fixture_color0_path("vrm1-color32-vec3", |path| {
        write_demo_textured_vrm1_color32_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color31-and-color32", |path| {
        write_demo_textured_vrm1_color31_and_color32(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color32", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color32_model = load_model(&color32).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color32_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color31_renderer = PuppetRenderer::from_model_path(&color31).unwrap();
    let mut color32_renderer = PuppetRenderer::from_model_path(&color32).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color31_frame =
        color31_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color32_frame =
        color32_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color32_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color32_frame.checksum(), color31_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color32_frame.checksum());
    assert_ne!(both_frame.checksum(), color31_frame.checksum());
    assert_ne!(both_frame.checksum(), color32_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color33_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color33", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color32 = fixture_color0_path("color32-color33", |path| {
        write_demo_textured_vrm_color32(path)
    });
    let color33 = fixture_color0_path("color33", |path| write_demo_textured_vrm_color33(path));
    let vec3 = fixture_color0_path("color33-vec3", |path| {
        write_demo_textured_vrm_color33_vec3(path)
    });
    let both = fixture_color0_path("color32-and-color33", |path| {
        write_demo_textured_vrm_color32_and_color33(path)
    });
    let leftover = fixture_color0_path("leftover-color33", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color32_model = load_model(&color32).unwrap();
    let color33_model = load_model(&color33).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color33_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color32_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color32_renderer = PuppetRenderer::from_model_path(&color32).unwrap();
    let mut color33_renderer = PuppetRenderer::from_model_path(&color33).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color32_frame =
        color32_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color33_frame =
        color33_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color33_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color33_frame.checksum(), color32_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color33_frame.checksum());
    assert_ne!(both_frame.checksum(), color32_frame.checksum());
    assert_ne!(both_frame.checksum(), color33_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color33_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color33", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color32 = fixture_color0_path("vrm1-color32-color33", |path| {
        write_demo_textured_vrm1_color32(path)
    });
    let color33 = fixture_color0_path("vrm1-color33", |path| {
        write_demo_textured_vrm1_color33(path)
    });
    let vec3 = fixture_color0_path("vrm1-color33-vec3", |path| {
        write_demo_textured_vrm1_color33_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color32-and-color33", |path| {
        write_demo_textured_vrm1_color32_and_color33(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color33", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color33_model = load_model(&color33).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color33_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color32_renderer = PuppetRenderer::from_model_path(&color32).unwrap();
    let mut color33_renderer = PuppetRenderer::from_model_path(&color33).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color32_frame =
        color32_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color33_frame =
        color33_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color33_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color33_frame.checksum(), color32_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color33_frame.checksum());
    assert_ne!(both_frame.checksum(), color32_frame.checksum());
    assert_ne!(both_frame.checksum(), color33_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color34_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color34", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color33 = fixture_color0_path("color33-color34", |path| {
        write_demo_textured_vrm_color33(path)
    });
    let color34 = fixture_color0_path("color34", |path| write_demo_textured_vrm_color34(path));
    let vec3 = fixture_color0_path("color34-vec3", |path| {
        write_demo_textured_vrm_color34_vec3(path)
    });
    let both = fixture_color0_path("color33-and-color34", |path| {
        write_demo_textured_vrm_color33_and_color34(path)
    });
    let leftover = fixture_color0_path("leftover-color34", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color33_model = load_model(&color33).unwrap();
    let color34_model = load_model(&color34).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color34_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color33_model.primitives[0].colors,
        vec![[0.5, 0.8, 0.25, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color33_renderer = PuppetRenderer::from_model_path(&color33).unwrap();
    let mut color34_renderer = PuppetRenderer::from_model_path(&color34).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color33_frame =
        color33_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color34_frame =
        color34_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color34_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color34_frame.checksum(), color33_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color34_frame.checksum());
    assert_ne!(both_frame.checksum(), color33_frame.checksum());
    assert_ne!(both_frame.checksum(), color34_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color34_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color34", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color33 = fixture_color0_path("vrm1-color33-color34", |path| {
        write_demo_textured_vrm1_color33(path)
    });
    let color34 = fixture_color0_path("vrm1-color34", |path| {
        write_demo_textured_vrm1_color34(path)
    });
    let vec3 = fixture_color0_path("vrm1-color34-vec3", |path| {
        write_demo_textured_vrm1_color34_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color33-and-color34", |path| {
        write_demo_textured_vrm1_color33_and_color34(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color34", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color34_model = load_model(&color34).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color34_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.2).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color33_renderer = PuppetRenderer::from_model_path(&color33).unwrap();
    let mut color34_renderer = PuppetRenderer::from_model_path(&color34).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color33_frame =
        color33_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color34_frame =
        color34_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color34_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color34_frame.checksum(), color33_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color34_frame.checksum());
    assert_ne!(both_frame.checksum(), color33_frame.checksum());
    assert_ne!(both_frame.checksum(), color34_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color35_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color35", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color34 = fixture_color0_path("color34-color35", |path| {
        write_demo_textured_vrm_color34(path)
    });
    let color35 = fixture_color0_path("color35", |path| write_demo_textured_vrm_color35(path));
    let vec3 = fixture_color0_path("color35-vec3", |path| {
        write_demo_textured_vrm_color35_vec3(path)
    });
    let both = fixture_color0_path("color34-and-color35", |path| {
        write_demo_textured_vrm_color34_and_color35(path)
    });
    let leftover = fixture_color0_path("leftover-color35", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color34_model = load_model(&color34).unwrap();
    let color35_model = load_model(&color35).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color35_model.primitives[0].colors,
        vec![[0.8, 0.5, 0.25, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.8, 0.5, 0.25, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.32).abs() < 1e-5);
        assert!((color[1] - 0.125).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color34_model.primitives[0].colors,
        vec![[0.4, 0.25, 0.8, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color34_renderer = PuppetRenderer::from_model_path(&color34).unwrap();
    let mut color35_renderer = PuppetRenderer::from_model_path(&color35).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color34_frame =
        color34_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color35_frame =
        color35_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color35_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color35_frame.checksum(), color34_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color35_frame.checksum());
    assert_ne!(both_frame.checksum(), color34_frame.checksum());
    assert_ne!(both_frame.checksum(), color35_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color35_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color35", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color34 = fixture_color0_path("vrm1-color34-color35", |path| {
        write_demo_textured_vrm1_color34(path)
    });
    let color35 = fixture_color0_path("vrm1-color35", |path| {
        write_demo_textured_vrm1_color35(path)
    });
    let vec3 = fixture_color0_path("vrm1-color35-vec3", |path| {
        write_demo_textured_vrm1_color35_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color34-and-color35", |path| {
        write_demo_textured_vrm1_color34_and_color35(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color35", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color35_model = load_model(&color35).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color35_model.primitives[0].colors,
        vec![[0.8, 0.5, 0.25, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.32).abs() < 1e-5);
        assert!((color[1] - 0.125).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color34_renderer = PuppetRenderer::from_model_path(&color34).unwrap();
    let mut color35_renderer = PuppetRenderer::from_model_path(&color35).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color34_frame =
        color34_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color35_frame =
        color35_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color35_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color35_frame.checksum(), color34_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color35_frame.checksum());
    assert_ne!(both_frame.checksum(), color34_frame.checksum());
    assert_ne!(both_frame.checksum(), color35_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color36_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color36", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color35 = fixture_color0_path("color35-color36", |path| {
        write_demo_textured_vrm_color35(path)
    });
    let color36 = fixture_color0_path("color36", |path| write_demo_textured_vrm_color36(path));
    let vec3 = fixture_color0_path("color36-vec3", |path| {
        write_demo_textured_vrm_color36_vec3(path)
    });
    let both = fixture_color0_path("color35-and-color36", |path| {
        write_demo_textured_vrm_color35_and_color36(path)
    });
    let leftover = fixture_color0_path("leftover-color36", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color35_model = load_model(&color35).unwrap();
    let color36_model = load_model(&color36).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color36_model.primitives[0].colors,
        vec![[0.5, 0.4, 0.8, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.5, 0.4, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.4).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color35_model.primitives[0].colors,
        vec![[0.8, 0.5, 0.25, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color35_renderer = PuppetRenderer::from_model_path(&color35).unwrap();
    let mut color36_renderer = PuppetRenderer::from_model_path(&color36).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color35_frame =
        color35_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color36_frame =
        color36_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color36_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color36_frame.checksum(), color35_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color36_frame.checksum());
    assert_ne!(both_frame.checksum(), color35_frame.checksum());
    assert_ne!(both_frame.checksum(), color36_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color36_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color36", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color35 = fixture_color0_path("vrm1-color35-color36", |path| {
        write_demo_textured_vrm1_color35(path)
    });
    let color36 = fixture_color0_path("vrm1-color36", |path| {
        write_demo_textured_vrm1_color36(path)
    });
    let vec3 = fixture_color0_path("vrm1-color36-vec3", |path| {
        write_demo_textured_vrm1_color36_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color35-and-color36", |path| {
        write_demo_textured_vrm1_color35_and_color36(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color36", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color36_model = load_model(&color36).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color36_model.primitives[0].colors,
        vec![[0.5, 0.4, 0.8, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.4).abs() < 1e-5);
        assert!((color[1] - 0.2).abs() < 1e-5);
        assert!((color[2] - 0.2).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color35_renderer = PuppetRenderer::from_model_path(&color35).unwrap();
    let mut color36_renderer = PuppetRenderer::from_model_path(&color36).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color35_frame =
        color35_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color36_frame =
        color36_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color36_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color36_frame.checksum(), color35_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color36_frame.checksum());
    assert_ne!(both_frame.checksum(), color35_frame.checksum());
    assert_ne!(both_frame.checksum(), color36_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_color37_tints_the_textured_frame() {
    let omitted = fixture_color0_path("omitted-color37", |path| {
        write_demo_textured_vrm_color0_omitted(path)
    });
    let color36 = fixture_color0_path("color36-color37", |path| {
        write_demo_textured_vrm_color36(path)
    });
    let color37 = fixture_color0_path("color37", |path| write_demo_textured_vrm_color37(path));
    let vec3 = fixture_color0_path("color37-vec3", |path| {
        write_demo_textured_vrm_color37_vec3(path)
    });
    let both = fixture_color0_path("color36-and-color37", |path| {
        write_demo_textured_vrm_color36_and_color37(path)
    });
    let leftover = fixture_color0_path("leftover-color37", |path| {
        write_demo_textured_vrm_color0_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let color36_model = load_model(&color36).unwrap();
    let color37_model = load_model(&color37).unwrap();
    let vec3_model = load_model(&vec3).unwrap();
    let both_model = load_model(&both).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert_eq!(
        omitted_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color37_model.primitives[0].colors,
        vec![[0.25, 0.8, 0.5, 1.0]; 4]
    );
    assert_eq!(
        vec3_model.primitives[0].colors,
        vec![[0.25, 0.8, 0.5, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.125).abs() < 1e-5);
        assert!((color[1] - 0.32).abs() < 1e-5);
        assert!((color[2] - 0.4).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }
    assert_eq!(
        leftover_model.primitives[0].colors,
        vec![[1.0, 1.0, 1.0, 1.0]; 4]
    );
    assert_eq!(
        color36_model.primitives[0].colors,
        vec![[0.5, 0.4, 0.8, 1.0]; 4]
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color36_renderer = PuppetRenderer::from_model_path(&color36).unwrap();
    let mut color37_renderer = PuppetRenderer::from_model_path(&color37).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color36_frame =
        color36_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color37_frame =
        color37_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color37_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color37_frame.checksum(), color36_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color37_frame.checksum());
    assert_ne!(both_frame.checksum(), color36_frame.checksum());
    assert_ne!(both_frame.checksum(), color37_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_color37_tints_the_textured_frame() {
    let omitted = fixture_color0_path("vrm1-omitted-color37", |path| {
        write_demo_textured_vrm1_color0_omitted(path)
    });
    let color36 = fixture_color0_path("vrm1-color36-color37", |path| {
        write_demo_textured_vrm1_color36(path)
    });
    let color37 = fixture_color0_path("vrm1-color37", |path| {
        write_demo_textured_vrm1_color37(path)
    });
    let vec3 = fixture_color0_path("vrm1-color37-vec3", |path| {
        write_demo_textured_vrm1_color37_vec3(path)
    });
    let both = fixture_color0_path("vrm1-color36-and-color37", |path| {
        write_demo_textured_vrm1_color36_and_color37(path)
    });
    let leftover = fixture_color0_path("vrm1-leftover-color37", |path| {
        write_demo_textured_vrm1_color0_leftover(path)
    });
    let color37_model = load_model(&color37).unwrap();
    let both_model = load_model(&both).unwrap();
    assert_eq!(
        color37_model.primitives[0].colors,
        vec![[0.25, 0.8, 0.5, 1.0]; 4]
    );
    assert_eq!(both_model.primitives[0].colors.len(), 4);
    for color in &both_model.primitives[0].colors {
        assert!((color[0] - 0.125).abs() < 1e-5);
        assert!((color[1] - 0.32).abs() < 1e-5);
        assert!((color[2] - 0.4).abs() < 1e-5);
        assert!((color[3] - 1.0).abs() < 1e-5);
    }

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut color36_renderer = PuppetRenderer::from_model_path(&color36).unwrap();
    let mut color37_renderer = PuppetRenderer::from_model_path(&color37).unwrap();
    let mut vec3_renderer = PuppetRenderer::from_model_path(&vec3).unwrap();
    let mut both_renderer = PuppetRenderer::from_model_path(&both).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color36_frame =
        color36_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let color37_frame =
        color37_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let vec3_frame = vec3_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let both_frame = both_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(color37_frame.checksum(), omitted_frame.checksum());
    assert_ne!(color37_frame.checksum(), color36_frame.checksum());
    assert_eq!(vec3_frame.checksum(), color37_frame.checksum());
    assert_ne!(both_frame.checksum(), color36_frame.checksum());
    assert_ne!(both_frame.checksum(), color37_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

fn fixture_occlusion_path(
    name: &str,
    write: fn(&std::path::Path) -> Result<(), String>,
) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-occlusion-{name}.vrm"));
    write(&path).unwrap();
    path
}

#[test]
fn occlusion_factor_matches_gltf_strength() {
    assert!((occlusion_factor(1.0, 1.0) - 1.0).abs() < 1e-6);
    assert!((occlusion_factor(0.0, 1.0) - 0.0).abs() < 1e-6);
    assert!((occlusion_factor(0.0, 0.0) - 1.0).abs() < 1e-6);
    assert!((occlusion_factor(0.25, 0.5) - 0.625).abs() < 1e-6);
}

#[test]
fn vrm_occlusion_texture_darkens_gi_on_the_textured_frame() {
    let omitted = fixture_occlusion_path("omitted", |path| {
        write_demo_textured_vrm_occlusion_omitted(path)
    });
    let dark = fixture_occlusion_path("dark", |path| write_demo_textured_vrm_occlusion(path));
    let white = fixture_occlusion_path("white", |path| {
        write_demo_textured_vrm_occlusion_white(path)
    });
    let zero = fixture_occlusion_path("zero", |path| write_demo_textured_vrm_occlusion_zero(path));
    let leftover = fixture_occlusion_path("leftover", |path| {
        write_demo_textured_vrm_occlusion_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let dark_model = load_model(&dark).unwrap();
    let white_model = load_model(&white).unwrap();
    let zero_model = load_model(&zero).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert!(!omitted_model.material_occlusions[0].enabled());
    assert!(dark_model.material_occlusions[0].enabled());
    assert!((dark_model.material_occlusions[0].strength - 1.0).abs() < 1e-6);
    assert!(white_model.material_occlusions[0].enabled());
    assert!(zero_model.material_occlusions[0].enabled());
    assert!((zero_model.material_occlusions[0].strength - 0.0).abs() < 1e-6);
    assert!(!leftover_model.material_occlusions[0].enabled());

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut dark_renderer = PuppetRenderer::from_model_path(&dark).unwrap();
    let mut white_renderer = PuppetRenderer::from_model_path(&white).unwrap();
    let mut zero_renderer = PuppetRenderer::from_model_path(&zero).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let dark_frame = dark_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let white_frame = white_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let zero_frame = zero_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(dark_frame.checksum(), omitted_frame.checksum());
    assert_eq!(white_frame.checksum(), omitted_frame.checksum());
    assert_eq!(zero_frame.checksum(), omitted_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_occlusion_texture_darkens_gi_on_the_textured_frame() {
    let omitted = fixture_occlusion_path("vrm1-omitted", |path| {
        write_demo_textured_vrm1_occlusion_omitted(path)
    });
    let dark = fixture_occlusion_path("vrm1-dark", |path| write_demo_textured_vrm1_occlusion(path));
    let white = fixture_occlusion_path("vrm1-white", |path| {
        write_demo_textured_vrm1_occlusion_white(path)
    });
    let zero = fixture_occlusion_path("vrm1-zero", |path| {
        write_demo_textured_vrm1_occlusion_zero(path)
    });
    let leftover = fixture_occlusion_path("vrm1-leftover", |path| {
        write_demo_textured_vrm1_occlusion_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let dark_model = load_model(&dark).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert!(!omitted_model.material_occlusions[0].enabled());
    assert!(dark_model.material_occlusions[0].enabled());
    assert!(!leftover_model.material_occlusions[0].enabled());

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut dark_renderer = PuppetRenderer::from_model_path(&dark).unwrap();
    let mut white_renderer = PuppetRenderer::from_model_path(&white).unwrap();
    let mut zero_renderer = PuppetRenderer::from_model_path(&zero).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let dark_frame = dark_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let white_frame = white_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let zero_frame = zero_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(dark_frame.checksum(), omitted_frame.checksum());
    assert_eq!(white_frame.checksum(), omitted_frame.checksum());
    assert_eq!(zero_frame.checksum(), omitted_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

fn fixture_metallic_roughness_path(
    name: &str,
    write: fn(&std::path::Path) -> Result<(), String>,
) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-mr-{name}.vrm"));
    write(&path).unwrap();
    path
}

#[test]
fn metallic_roughness_values_follow_gltf_channels() {
    let (metallic, roughness) = metallic_roughness_values(1.0, 0.0, 1.0, 1.0);
    assert!((metallic - 0.0).abs() < 1e-6);
    assert!((roughness - 1.0).abs() < 1e-6);
    let (metallic, roughness) = metallic_roughness_values(0.0, 1.0, 1.0, 0.5);
    assert!((metallic - 1.0).abs() < 1e-6);
    assert!((roughness - 0.0).abs() < 1e-6);
    let highlight = metallic_roughness_specular(
        [1.0, 1.0, 1.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        1.0,
        0.0,
        1.0,
    );
    assert!(highlight[0] > 0.5);
    let rough = metallic_roughness_specular(
        [1.0, 1.0, 1.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        1.0,
        1.0,
        1.0,
    );
    assert_eq!(rough, [0.0, 0.0, 0.0]);
}

#[test]
fn vrm_metallic_roughness_texture_adds_a_highlight_on_the_textured_frame() {
    let omitted = fixture_metallic_roughness_path("omitted", |path| {
        write_demo_textured_vrm_metallic_roughness_omitted(path)
    });
    let shiny = fixture_metallic_roughness_path("shiny", |path| {
        write_demo_textured_vrm_metallic_roughness(path)
    });
    let rough = fixture_metallic_roughness_path("rough", |path| {
        write_demo_textured_vrm_metallic_roughness_rough(path)
    });
    let leftover = fixture_metallic_roughness_path("leftover", |path| {
        write_demo_textured_vrm_metallic_roughness_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let shiny_model = load_model(&shiny).unwrap();
    let rough_model = load_model(&rough).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert!(!omitted_model.material_metallic_roughnesses[0].enabled());
    assert!(shiny_model.material_metallic_roughnesses[0].enabled());
    assert!((shiny_model.material_metallic_roughnesses[0].metallic_factor - 1.0).abs() < 1e-6);
    assert!((shiny_model.material_metallic_roughnesses[0].roughness_factor - 0.0).abs() < 1e-6);
    assert!(rough_model.material_metallic_roughnesses[0].enabled());
    assert!(!leftover_model.material_metallic_roughnesses[0].enabled());

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut shiny_renderer = PuppetRenderer::from_model_path(&shiny).unwrap();
    let mut rough_renderer = PuppetRenderer::from_model_path(&rough).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let shiny_frame = shiny_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let rough_frame = rough_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(shiny_frame.checksum(), omitted_frame.checksum());
    assert_eq!(rough_frame.checksum(), omitted_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_metallic_roughness_factors_add_a_highlight_without_a_texture() {
    let omitted = fixture_metallic_roughness_path("factors-omitted", |path| {
        write_demo_textured_vrm_metallic_roughness_omitted(path)
    });
    let factors = fixture_metallic_roughness_path("factors", |path| {
        write_demo_textured_vrm_metallic_roughness_factors(path)
    });
    let rough = fixture_metallic_roughness_path("factors-rough", |path| {
        write_demo_textured_vrm_metallic_roughness_factors_rough(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let factors_model = load_model(&factors).unwrap();
    let rough_model = load_model(&rough).unwrap();
    assert!(!omitted_model.material_metallic_roughnesses[0].enabled());
    assert!(factors_model.material_metallic_roughnesses[0].enabled());
    assert!(factors_model.material_metallic_roughnesses[0]
        .texture
        .is_none());
    assert!(factors_model.material_metallic_roughnesses[0].factors_declared);
    assert!((factors_model.material_metallic_roughnesses[0].metallic_factor - 1.0).abs() < 1e-6);
    assert!((factors_model.material_metallic_roughnesses[0].roughness_factor - 0.0).abs() < 1e-6);
    assert!(rough_model.material_metallic_roughnesses[0].enabled());
    assert!(rough_model.material_metallic_roughnesses[0]
        .texture
        .is_none());

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut factors_renderer = PuppetRenderer::from_model_path(&factors).unwrap();
    let mut rough_renderer = PuppetRenderer::from_model_path(&rough).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let factors_frame =
        factors_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let rough_frame = rough_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(factors_frame.checksum(), omitted_frame.checksum());
    assert_eq!(rough_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_metallic_roughness_factors_add_a_highlight_without_a_texture() {
    let omitted = fixture_metallic_roughness_path("vrm1-factors-omitted", |path| {
        write_demo_textured_vrm1_metallic_roughness_omitted(path)
    });
    let factors = fixture_metallic_roughness_path("vrm1-factors", |path| {
        write_demo_textured_vrm1_metallic_roughness_factors(path)
    });
    let rough = fixture_metallic_roughness_path("vrm1-factors-rough", |path| {
        write_demo_textured_vrm1_metallic_roughness_factors_rough(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let factors_model = load_model(&factors).unwrap();
    let rough_model = load_model(&rough).unwrap();
    assert!(!omitted_model.material_metallic_roughnesses[0].enabled());
    assert!(factors_model.material_metallic_roughnesses[0].enabled());
    assert!(factors_model.material_metallic_roughnesses[0]
        .texture
        .is_none());
    assert!(rough_model.material_metallic_roughnesses[0].enabled());

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut factors_renderer = PuppetRenderer::from_model_path(&factors).unwrap();
    let mut rough_renderer = PuppetRenderer::from_model_path(&rough).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let factors_frame =
        factors_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let rough_frame = rough_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(factors_frame.checksum(), omitted_frame.checksum());
    assert_eq!(rough_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_metallic_roughness_texture_adds_a_highlight_on_the_textured_frame() {
    let omitted = fixture_metallic_roughness_path("vrm1-omitted", |path| {
        write_demo_textured_vrm1_metallic_roughness_omitted(path)
    });
    let shiny = fixture_metallic_roughness_path("vrm1-shiny", |path| {
        write_demo_textured_vrm1_metallic_roughness(path)
    });
    let rough = fixture_metallic_roughness_path("vrm1-rough", |path| {
        write_demo_textured_vrm1_metallic_roughness_rough(path)
    });
    let leftover = fixture_metallic_roughness_path("vrm1-leftover", |path| {
        write_demo_textured_vrm1_metallic_roughness_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let shiny_model = load_model(&shiny).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert!(!omitted_model.material_metallic_roughnesses[0].enabled());
    assert!(shiny_model.material_metallic_roughnesses[0].enabled());
    assert!(!leftover_model.material_metallic_roughnesses[0].enabled());

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut shiny_renderer = PuppetRenderer::from_model_path(&shiny).unwrap();
    let mut rough_renderer = PuppetRenderer::from_model_path(&rough).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let shiny_frame = shiny_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let rough_frame = rough_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(shiny_frame.checksum(), omitted_frame.checksum());
    assert_eq!(rough_frame.checksum(), omitted_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

fn fixture_texture_transform_path(
    name: &str,
    write: fn(&std::path::Path) -> Result<(), String>,
) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-xform-{name}.vrm"));
    write(&path).unwrap();
    path
}

#[test]
fn texture_transform_follows_gltf_scale_rotate_translate() {
    let shifted = apply_texture_transform(
        [0.25, 0.5],
        MaterialTextureTransform {
            offset: [0.5, 0.0],
            rotation: 0.0,
            scale: [1.0, 1.0],
            enabled: true,
            tex_coord: 0,
        },
    );
    assert!((shifted[0] - 0.75).abs() < 1e-5);
    assert!((shifted[1] - 0.5).abs() < 1e-5);
    let rotated = apply_texture_transform(
        [1.0, 0.0],
        MaterialTextureTransform {
            offset: [0.0, 0.0],
            rotation: std::f32::consts::FRAC_PI_2,
            scale: [1.0, 1.0],
            enabled: true,
            tex_coord: 0,
        },
    );
    assert!(rotated[0].abs() < 1e-5);
    assert!((rotated[1] - 1.0).abs() < 1e-5);
    let omitted = apply_texture_transform([0.25, 0.5], MaterialTextureTransform::default());
    assert_eq!(omitted, [0.25, 0.5]);
}

#[test]
fn vrm_texture_transform_changes_the_frame() {
    let omitted = fixture_texture_transform_path("omitted", |path| {
        write_demo_textured_vrm_texture_transform_omitted(path)
    });
    let offset = fixture_texture_transform_path("offset", |path| {
        write_demo_textured_vrm_texture_transform(path)
    });
    let identity = fixture_texture_transform_path("identity", |path| {
        write_demo_textured_vrm_texture_transform_identity(path)
    });
    let rotate = fixture_texture_transform_path("rotate", |path| {
        write_demo_textured_vrm_texture_transform_rotate(path)
    });
    let leftover = fixture_texture_transform_path("leftover", |path| {
        write_demo_textured_vrm_texture_transform_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let offset_model = load_model(&offset).unwrap();
    let identity_model = load_model(&identity).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert!(!omitted_model.material_texture_transforms[0].albedo.enabled);
    assert!(offset_model.material_texture_transforms[0].albedo.enabled);
    assert!((offset_model.material_texture_transforms[0].albedo.offset[0] - 0.5).abs() < 1e-5);
    assert!(identity_model.material_texture_transforms[0].albedo.enabled);
    assert!(!leftover_model.material_texture_transforms[0].albedo.enabled);

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut offset_renderer = PuppetRenderer::from_model_path(&offset).unwrap();
    let mut identity_renderer = PuppetRenderer::from_model_path(&identity).unwrap();
    let mut rotate_renderer = PuppetRenderer::from_model_path(&rotate).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let offset_frame =
        offset_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let identity_frame =
        identity_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let rotate_frame =
        rotate_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(offset_frame.checksum(), omitted_frame.checksum());
    assert_ne!(rotate_frame.checksum(), omitted_frame.checksum());
    assert_eq!(identity_frame.checksum(), omitted_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_texture_transform_changes_the_frame() {
    let omitted = fixture_texture_transform_path("vrm1-omitted", |path| {
        write_demo_textured_vrm1_texture_transform_omitted(path)
    });
    let offset = fixture_texture_transform_path("vrm1-offset", |path| {
        write_demo_textured_vrm1_texture_transform(path)
    });
    let identity = fixture_texture_transform_path("vrm1-identity", |path| {
        write_demo_textured_vrm1_texture_transform_identity(path)
    });
    let rotate = fixture_texture_transform_path("vrm1-rotate", |path| {
        write_demo_textured_vrm1_texture_transform_rotate(path)
    });
    let leftover = fixture_texture_transform_path("vrm1-leftover", |path| {
        write_demo_textured_vrm1_texture_transform_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let offset_model = load_model(&offset).unwrap();
    let leftover_model = load_model(&leftover).unwrap();
    assert!(!omitted_model.material_texture_transforms[0].albedo.enabled);
    assert!(offset_model.material_texture_transforms[0].albedo.enabled);
    assert!(!leftover_model.material_texture_transforms[0].albedo.enabled);

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut offset_renderer = PuppetRenderer::from_model_path(&offset).unwrap();
    let mut identity_renderer = PuppetRenderer::from_model_path(&identity).unwrap();
    let mut rotate_renderer = PuppetRenderer::from_model_path(&rotate).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let offset_frame =
        offset_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let identity_frame =
        identity_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let rotate_frame =
        rotate_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(offset_frame.checksum(), omitted_frame.checksum());
    assert_ne!(rotate_frame.checksum(), omitted_frame.checksum());
    assert_eq!(identity_frame.checksum(), omitted_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_secondary_texture_transform_does_not_move_albedo() {
    let omitted = fixture_texture_transform_path("secondary-omitted", |path| {
        write_demo_textured_vrm_texture_transform_omitted(path)
    });
    let secondary = fixture_texture_transform_path("secondary", |path| {
        write_demo_textured_vrm_texture_transform_secondary(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert!(
        !secondary_model.material_texture_transforms[0]
            .albedo
            .enabled
    );
    assert!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .enabled
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_secondary_texture_transform_does_not_move_albedo() {
    let omitted = fixture_texture_transform_path("vrm1-secondary-omitted", |path| {
        write_demo_textured_vrm1_texture_transform_omitted(path)
    });
    let secondary = fixture_texture_transform_path("vrm1-secondary", |path| {
        write_demo_textured_vrm1_texture_transform_secondary(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert!(
        !secondary_model.material_texture_transforms[0]
            .albedo
            .enabled
    );
    assert!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .enabled
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

fn fixture_texcoord_path(
    name: &str,
    write: fn(&std::path::Path) -> Result<(), String>,
) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("upap-demo-textured-texcoord-{name}.vrm"));
    write(&path).unwrap();
    path
}

#[test]
fn tex_coord_selects_the_declared_uv_set() {
    assert_eq!(
        select_tex_coord(
            [
                [0.25, 0.5],
                [0.75, 0.5],
                [1.0, 0.5],
                [0.0, 0.5],
                [0.5, 0.5],
                [0.125, 0.5],
                [0.875, 0.5],
                [0.375, 0.5],
                [0.625, 0.5],
                [0.4375, 0.5],
                [0.5625, 0.5],
                [0.3125, 0.5],
                [0.6875, 0.5],
                [0.1875, 0.5],
                [0.8125, 0.5],
                [0.0625, 0.5],
            ],
            0
        ),
        [0.25, 0.5]
    );
    assert_eq!(
        select_tex_coord(
            [
                [0.25, 0.5],
                [0.75, 0.5],
                [1.0, 0.5],
                [0.0, 0.5],
                [0.5, 0.5],
                [0.125, 0.5],
                [0.875, 0.5],
                [0.375, 0.5],
                [0.625, 0.5],
                [0.4375, 0.5],
                [0.5625, 0.5],
                [0.3125, 0.5],
                [0.6875, 0.5],
                [0.1875, 0.5],
                [0.8125, 0.5],
                [0.0625, 0.5],
            ],
            1
        ),
        [0.75, 0.5]
    );
    assert_eq!(
        select_tex_coord(
            [
                [0.25, 0.5],
                [0.75, 0.5],
                [1.0, 0.5],
                [0.0, 0.5],
                [0.5, 0.5],
                [0.125, 0.5],
                [0.875, 0.5],
                [0.375, 0.5],
                [0.625, 0.5],
                [0.4375, 0.5],
                [0.5625, 0.5],
                [0.3125, 0.5],
                [0.6875, 0.5],
                [0.1875, 0.5],
                [0.8125, 0.5],
                [0.0625, 0.5],
            ],
            2
        ),
        [1.0, 0.5]
    );
    assert_eq!(
        select_tex_coord(
            [
                [0.25, 0.5],
                [0.75, 0.5],
                [1.0, 0.5],
                [0.0, 0.5],
                [0.5, 0.5],
                [0.125, 0.5],
                [0.875, 0.5],
                [0.375, 0.5],
                [0.625, 0.5],
                [0.4375, 0.5],
                [0.5625, 0.5],
                [0.3125, 0.5],
                [0.6875, 0.5],
                [0.1875, 0.5],
                [0.8125, 0.5],
                [0.0625, 0.5],
            ],
            3
        ),
        [0.0, 0.5]
    );
    assert_eq!(
        select_tex_coord(
            [
                [0.25, 0.5],
                [0.75, 0.5],
                [1.0, 0.5],
                [0.0, 0.5],
                [0.5, 0.5],
                [0.125, 0.5],
                [0.875, 0.5],
                [0.375, 0.5],
                [0.625, 0.5],
                [0.4375, 0.5],
                [0.5625, 0.5],
                [0.3125, 0.5],
                [0.6875, 0.5],
                [0.1875, 0.5],
                [0.8125, 0.5],
                [0.0625, 0.5],
            ],
            4
        ),
        [0.5, 0.5]
    );
    assert_eq!(
        select_tex_coord(
            [
                [0.25, 0.5],
                [0.75, 0.5],
                [1.0, 0.5],
                [0.0, 0.5],
                [0.5, 0.5],
                [0.125, 0.5],
                [0.875, 0.5],
                [0.375, 0.5],
                [0.625, 0.5],
                [0.4375, 0.5],
                [0.5625, 0.5],
                [0.3125, 0.5],
                [0.6875, 0.5],
                [0.1875, 0.5],
                [0.8125, 0.5],
                [0.0625, 0.5],
            ],
            5
        ),
        [0.125, 0.5]
    );
    assert_eq!(
        select_tex_coord(
            [
                [0.25, 0.5],
                [0.75, 0.5],
                [1.0, 0.5],
                [0.0, 0.5],
                [0.5, 0.5],
                [0.125, 0.5],
                [0.875, 0.5],
                [0.375, 0.5],
                [0.625, 0.5],
                [0.4375, 0.5],
                [0.5625, 0.5],
                [0.3125, 0.5],
                [0.6875, 0.5],
                [0.1875, 0.5],
                [0.8125, 0.5],
                [0.0625, 0.5],
            ],
            6
        ),
        [0.875, 0.5]
    );
    assert_eq!(
        select_tex_coord(
            [
                [0.25, 0.5],
                [0.75, 0.5],
                [1.0, 0.5],
                [0.0, 0.5],
                [0.5, 0.5],
                [0.125, 0.5],
                [0.875, 0.5],
                [0.375, 0.5],
                [0.625, 0.5],
                [0.4375, 0.5],
                [0.5625, 0.5],
                [0.3125, 0.5],
                [0.6875, 0.5],
                [0.1875, 0.5],
                [0.8125, 0.5],
                [0.0625, 0.5],
            ],
            7
        ),
        [0.375, 0.5]
    );
    assert_eq!(
        select_tex_coord(
            [
                [0.25, 0.5],
                [0.75, 0.5],
                [1.0, 0.5],
                [0.0, 0.5],
                [0.5, 0.5],
                [0.125, 0.5],
                [0.875, 0.5],
                [0.375, 0.5],
                [0.625, 0.5],
                [0.4375, 0.5],
                [0.5625, 0.5],
                [0.3125, 0.5],
                [0.6875, 0.5],
                [0.1875, 0.5],
                [0.8125, 0.5],
                [0.0625, 0.5],
            ],
            8
        ),
        [0.625, 0.5]
    );
    assert_eq!(
        select_tex_coord(
            [
                [0.25, 0.5],
                [0.75, 0.5],
                [1.0, 0.5],
                [0.0, 0.5],
                [0.5, 0.5],
                [0.125, 0.5],
                [0.875, 0.5],
                [0.375, 0.5],
                [0.625, 0.5],
                [0.4375, 0.5],
                [0.5625, 0.5],
                [0.3125, 0.5],
                [0.6875, 0.5],
                [0.1875, 0.5],
                [0.8125, 0.5],
                [0.0625, 0.5],
            ],
            9
        ),
        [0.4375, 0.5]
    );
    assert_eq!(
        select_tex_coord(
            [
                [0.25, 0.5],
                [0.75, 0.5],
                [1.0, 0.5],
                [0.0, 0.5],
                [0.5, 0.5],
                [0.125, 0.5],
                [0.875, 0.5],
                [0.375, 0.5],
                [0.625, 0.5],
                [0.4375, 0.5],
                [0.5625, 0.5],
                [0.3125, 0.5],
                [0.6875, 0.5],
                [0.1875, 0.5],
                [0.8125, 0.5],
                [0.0625, 0.5],
            ],
            10
        ),
        [0.5625, 0.5]
    );
    assert_eq!(
        select_tex_coord(
            [
                [0.25, 0.5],
                [0.75, 0.5],
                [1.0, 0.5],
                [0.0, 0.5],
                [0.5, 0.5],
                [0.125, 0.5],
                [0.875, 0.5],
                [0.375, 0.5],
                [0.625, 0.5],
                [0.4375, 0.5],
                [0.5625, 0.5],
                [0.3125, 0.5],
                [0.6875, 0.5],
                [0.1875, 0.5],
                [0.8125, 0.5],
                [0.0625, 0.5],
            ],
            11
        ),
        [0.3125, 0.5]
    );
    assert_eq!(
        select_tex_coord(
            [
                [0.25, 0.5],
                [0.75, 0.5],
                [1.0, 0.5],
                [0.0, 0.5],
                [0.5, 0.5],
                [0.125, 0.5],
                [0.875, 0.5],
                [0.375, 0.5],
                [0.625, 0.5],
                [0.4375, 0.5],
                [0.5625, 0.5],
                [0.3125, 0.5],
                [0.6875, 0.5],
                [0.1875, 0.5],
                [0.8125, 0.5],
                [0.0625, 0.5],
            ],
            12
        ),
        [0.6875, 0.5]
    );
    assert_eq!(
        select_tex_coord(
            [
                [0.25, 0.5],
                [0.75, 0.5],
                [1.0, 0.5],
                [0.0, 0.5],
                [0.5, 0.5],
                [0.125, 0.5],
                [0.875, 0.5],
                [0.375, 0.5],
                [0.625, 0.5],
                [0.4375, 0.5],
                [0.5625, 0.5],
                [0.3125, 0.5],
                [0.6875, 0.5],
                [0.1875, 0.5],
                [0.8125, 0.5],
                [0.0625, 0.5],
            ],
            13
        ),
        [0.1875, 0.5]
    );
    assert_eq!(
        select_tex_coord(
            [
                [0.25, 0.5],
                [0.75, 0.5],
                [1.0, 0.5],
                [0.0, 0.5],
                [0.5, 0.5],
                [0.125, 0.5],
                [0.875, 0.5],
                [0.375, 0.5],
                [0.625, 0.5],
                [0.4375, 0.5],
                [0.5625, 0.5],
                [0.3125, 0.5],
                [0.6875, 0.5],
                [0.1875, 0.5],
                [0.8125, 0.5],
                [0.0625, 0.5],
            ],
            14
        ),
        [0.8125, 0.5]
    );
    assert_eq!(
        select_tex_coord(
            [
                [0.25, 0.5],
                [0.75, 0.5],
                [1.0, 0.5],
                [0.0, 0.5],
                [0.5, 0.5],
                [0.125, 0.5],
                [0.875, 0.5],
                [0.375, 0.5],
                [0.625, 0.5],
                [0.4375, 0.5],
                [0.5625, 0.5],
                [0.3125, 0.5],
                [0.6875, 0.5],
                [0.1875, 0.5],
                [0.8125, 0.5],
                [0.0625, 0.5],
            ],
            15
        ),
        [0.0625, 0.5]
    );
    assert_eq!(
        select_tex_coord(
            [
                [0.25, 0.5],
                [0.75, 0.5],
                [1.0, 0.5],
                [0.0, 0.5],
                [0.5, 0.5],
                [0.125, 0.5],
                [0.875, 0.5],
                [0.375, 0.5],
                [0.625, 0.5],
                [0.4375, 0.5],
                [0.5625, 0.5],
                [0.3125, 0.5],
                [0.6875, 0.5],
                [0.1875, 0.5],
                [0.8125, 0.5],
                [0.0625, 0.5],
            ],
            16
        ),
        [0.25, 0.5]
    );
}

#[test]
fn vrm_texcoord_1_changes_the_frame() {
    let omitted = fixture_texcoord_path("omitted", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let tex1 = fixture_texcoord_path("tex1", |path| write_demo_textured_vrm_texcoord(path));
    let tex0 = fixture_texcoord_path("tex0", |path| write_demo_textured_vrm_texcoord_zero(path));
    let missing = fixture_texcoord_path("missing", |path| {
        write_demo_textured_vrm_texcoord_missing(path)
    });
    let override_coord = fixture_texcoord_path("override", |path| {
        write_demo_textured_vrm_texcoord_override(path)
    });
    let leftover = fixture_texcoord_path("leftover", |path| {
        write_demo_textured_vrm_texcoord_leftover(path)
    });
    let omitted_model = load_model(&omitted).unwrap();
    let tex1_model = load_model(&tex1).unwrap();
    let tex0_model = load_model(&tex0).unwrap();
    let missing_model = load_model(&missing).unwrap();
    let override_model = load_model(&override_coord).unwrap();
    assert_eq!(
        omitted_model.material_texture_transforms[0]
            .albedo
            .tex_coord,
        0
    );
    assert_eq!(
        tex1_model.material_texture_transforms[0].albedo.tex_coord,
        1
    );
    assert_eq!(
        tex0_model.material_texture_transforms[0].albedo.tex_coord,
        0
    );
    assert_eq!(
        missing_model.material_texture_transforms[0]
            .albedo
            .tex_coord,
        1
    );
    assert_eq!(
        override_model.material_texture_transforms[0]
            .albedo
            .tex_coord,
        1
    );
    assert_ne!(tex1_model.primitives[0].uvs, tex1_model.primitives[0].uvs1);

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut tex1_renderer = PuppetRenderer::from_model_path(&tex1).unwrap();
    let mut tex0_renderer = PuppetRenderer::from_model_path(&tex0).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let tex1_frame = tex1_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let tex0_frame = tex0_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(tex1_frame.checksum(), omitted_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(tex0_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_texcoord_2_changes_the_frame() {
    let omitted = fixture_texcoord_path("omitted-two", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let tex1 = fixture_texcoord_path("tex1-two", |path| write_demo_textured_vrm_texcoord(path));
    let two = fixture_texcoord_path("two-now", |path| write_demo_textured_vrm_texcoord_two(path));
    let missing = fixture_texcoord_path("missing-two", |path| {
        write_demo_textured_vrm_texcoord_missing_two(path)
    });
    let six = fixture_texcoord_path("seven-two", |path| {
        write_demo_textured_vrm_texcoord_sixteen(path)
    });
    let override_coord = fixture_texcoord_path("override-two", |path| {
        write_demo_textured_vrm_texcoord_override_two(path)
    });
    let two_model = load_model(&two).unwrap();
    assert_eq!(two_model.material_texture_transforms[0].albedo.tex_coord, 2);
    assert_ne!(two_model.primitives[0].uvs, two_model.primitives[0].uvs2);
    assert_ne!(two_model.primitives[0].uvs1, two_model.primitives[0].uvs2);

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut tex1_renderer = PuppetRenderer::from_model_path(&tex1).unwrap();
    let mut two_renderer = PuppetRenderer::from_model_path(&two).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut six_renderer = PuppetRenderer::from_model_path(&six).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let tex1_frame = tex1_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let two_frame = two_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let six_frame = six_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(two_frame.checksum(), omitted_frame.checksum());
    assert_ne!(two_frame.checksum(), tex1_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(six_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_texcoord_3_changes_the_frame() {
    let omitted = fixture_texcoord_path("omitted-three", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let two = fixture_texcoord_path("two-three", |path| {
        write_demo_textured_vrm_texcoord_two(path)
    });
    let three = fixture_texcoord_path("three-now", |path| {
        write_demo_textured_vrm_texcoord_three(path)
    });
    let missing = fixture_texcoord_path("missing-three", |path| {
        write_demo_textured_vrm_texcoord_missing_three(path)
    });
    let six = fixture_texcoord_path("seven-unread", |path| {
        write_demo_textured_vrm_texcoord_sixteen(path)
    });
    let override_coord = fixture_texcoord_path("override-three", |path| {
        write_demo_textured_vrm_texcoord_override_three(path)
    });
    let three_model = load_model(&three).unwrap();
    assert_eq!(
        three_model.material_texture_transforms[0].albedo.tex_coord,
        3
    );
    assert_ne!(
        three_model.primitives[0].uvs,
        three_model.primitives[0].uvs3
    );
    assert_ne!(
        three_model.primitives[0].uvs2,
        three_model.primitives[0].uvs3
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut two_renderer = PuppetRenderer::from_model_path(&two).unwrap();
    let mut three_renderer = PuppetRenderer::from_model_path(&three).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut six_renderer = PuppetRenderer::from_model_path(&six).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let two_frame = two_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let three_frame = three_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let six_frame = six_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(three_frame.checksum(), omitted_frame.checksum());
    assert_ne!(three_frame.checksum(), two_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(six_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_texcoord_1_changes_the_frame() {
    let omitted = fixture_texcoord_path("vrm1-omitted", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let tex1 = fixture_texcoord_path("vrm1-tex1", |path| write_demo_textured_vrm1_texcoord(path));
    let tex0 = fixture_texcoord_path("vrm1-tex0", |path| {
        write_demo_textured_vrm1_texcoord_zero(path)
    });
    let missing = fixture_texcoord_path("vrm1-missing", |path| {
        write_demo_textured_vrm1_texcoord_missing(path)
    });
    let override_coord = fixture_texcoord_path("vrm1-override", |path| {
        write_demo_textured_vrm1_texcoord_override(path)
    });
    let leftover = fixture_texcoord_path("vrm1-leftover", |path| {
        write_demo_textured_vrm1_texcoord_leftover(path)
    });
    let tex1_model = load_model(&tex1).unwrap();
    assert_eq!(
        tex1_model.material_texture_transforms[0].albedo.tex_coord,
        1
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut tex1_renderer = PuppetRenderer::from_model_path(&tex1).unwrap();
    let mut tex0_renderer = PuppetRenderer::from_model_path(&tex0).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let mut leftover_renderer = PuppetRenderer::from_model_path(&leftover).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let tex1_frame = tex1_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let tex0_frame = tex0_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let leftover_frame =
        leftover_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(tex1_frame.checksum(), omitted_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(tex0_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(leftover_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_texcoord_2_changes_the_frame() {
    let omitted = fixture_texcoord_path("vrm1-omitted-two", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let tex1 = fixture_texcoord_path("vrm1-tex1-two", |path| {
        write_demo_textured_vrm1_texcoord(path)
    });
    let two = fixture_texcoord_path("vrm1-two-now", |path| {
        write_demo_textured_vrm1_texcoord_two(path)
    });
    let missing = fixture_texcoord_path("vrm1-missing-two", |path| {
        write_demo_textured_vrm1_texcoord_missing_two(path)
    });
    let six = fixture_texcoord_path("vrm1-seven-two", |path| {
        write_demo_textured_vrm1_texcoord_sixteen(path)
    });
    let override_coord = fixture_texcoord_path("vrm1-override-two", |path| {
        write_demo_textured_vrm1_texcoord_override_two(path)
    });
    let two_model = load_model(&two).unwrap();
    assert_eq!(two_model.material_texture_transforms[0].albedo.tex_coord, 2);

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut tex1_renderer = PuppetRenderer::from_model_path(&tex1).unwrap();
    let mut two_renderer = PuppetRenderer::from_model_path(&two).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut six_renderer = PuppetRenderer::from_model_path(&six).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let tex1_frame = tex1_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let two_frame = two_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let six_frame = six_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(two_frame.checksum(), omitted_frame.checksum());
    assert_ne!(two_frame.checksum(), tex1_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(six_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_texcoord_3_changes_the_frame() {
    let omitted = fixture_texcoord_path("vrm1-omitted-three", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let two = fixture_texcoord_path("vrm1-two-three", |path| {
        write_demo_textured_vrm1_texcoord_two(path)
    });
    let three = fixture_texcoord_path("vrm1-three-now", |path| {
        write_demo_textured_vrm1_texcoord_three(path)
    });
    let missing = fixture_texcoord_path("vrm1-missing-three", |path| {
        write_demo_textured_vrm1_texcoord_missing_three(path)
    });
    let six = fixture_texcoord_path("vrm1-seven-unread", |path| {
        write_demo_textured_vrm1_texcoord_sixteen(path)
    });
    let override_coord = fixture_texcoord_path("vrm1-override-three", |path| {
        write_demo_textured_vrm1_texcoord_override_three(path)
    });
    let three_model = load_model(&three).unwrap();
    assert_eq!(
        three_model.material_texture_transforms[0].albedo.tex_coord,
        3
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut two_renderer = PuppetRenderer::from_model_path(&two).unwrap();
    let mut three_renderer = PuppetRenderer::from_model_path(&three).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut six_renderer = PuppetRenderer::from_model_path(&six).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let two_frame = two_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let three_frame = three_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let six_frame = six_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(three_frame.checksum(), omitted_frame.checksum());
    assert_ne!(three_frame.checksum(), two_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(six_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_secondary_texcoord_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("secondary-omitted", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("secondary", |path| {
        write_demo_textured_vrm_texcoord_secondary(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .albedo
            .tex_coord,
        0
    );
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        1
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_secondary_texcoord_2_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("secondary-two-omitted", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("secondary-two", |path| {
        write_demo_textured_vrm_texcoord_secondary_two(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .albedo
            .tex_coord,
        0
    );
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        2
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_secondary_texcoord_2_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("vrm1-secondary-two-omitted", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("vrm1-secondary-two", |path| {
        write_demo_textured_vrm1_texcoord_secondary_two(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        2
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_secondary_texcoord_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("vrm1-secondary-omitted", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("vrm1-secondary", |path| {
        write_demo_textured_vrm1_texcoord_secondary(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        1
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_secondary_texcoord_3_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("secondary-three-omitted", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("secondary-three", |path| {
        write_demo_textured_vrm_texcoord_secondary_three(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .albedo
            .tex_coord,
        0
    );
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        3
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_secondary_texcoord_3_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("vrm1-secondary-three-omitted", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("vrm1-secondary-three", |path| {
        write_demo_textured_vrm1_texcoord_secondary_three(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        3
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_texcoord_4_changes_the_frame() {
    let omitted = fixture_texcoord_path("omitted-four", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let three = fixture_texcoord_path("three-four", |path| {
        write_demo_textured_vrm_texcoord_three(path)
    });
    let four = fixture_texcoord_path("four-now", |path| {
        write_demo_textured_vrm_texcoord_four(path)
    });
    let missing = fixture_texcoord_path("missing-four", |path| {
        write_demo_textured_vrm_texcoord_missing_four(path)
    });
    let six = fixture_texcoord_path("seven-four", |path| {
        write_demo_textured_vrm_texcoord_sixteen(path)
    });
    let override_coord = fixture_texcoord_path("override-four", |path| {
        write_demo_textured_vrm_texcoord_override_four(path)
    });
    let four_model = load_model(&four).unwrap();
    assert_eq!(
        four_model.material_texture_transforms[0].albedo.tex_coord,
        4
    );
    assert_ne!(four_model.primitives[0].uvs, four_model.primitives[0].uvs4);
    assert_ne!(four_model.primitives[0].uvs3, four_model.primitives[0].uvs4);

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut three_renderer = PuppetRenderer::from_model_path(&three).unwrap();
    let mut four_renderer = PuppetRenderer::from_model_path(&four).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut six_renderer = PuppetRenderer::from_model_path(&six).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let three_frame = three_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let four_frame = four_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let six_frame = six_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(four_frame.checksum(), omitted_frame.checksum());
    assert_ne!(four_frame.checksum(), three_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(six_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_texcoord_4_changes_the_frame() {
    let omitted = fixture_texcoord_path("vrm1-omitted-four", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let three = fixture_texcoord_path("vrm1-three-four", |path| {
        write_demo_textured_vrm1_texcoord_three(path)
    });
    let four = fixture_texcoord_path("vrm1-four-now", |path| {
        write_demo_textured_vrm1_texcoord_four(path)
    });
    let missing = fixture_texcoord_path("vrm1-missing-four", |path| {
        write_demo_textured_vrm1_texcoord_missing_four(path)
    });
    let six = fixture_texcoord_path("vrm1-seven-four", |path| {
        write_demo_textured_vrm1_texcoord_sixteen(path)
    });
    let override_coord = fixture_texcoord_path("vrm1-override-four", |path| {
        write_demo_textured_vrm1_texcoord_override_four(path)
    });
    let four_model = load_model(&four).unwrap();
    assert_eq!(
        four_model.material_texture_transforms[0].albedo.tex_coord,
        4
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut three_renderer = PuppetRenderer::from_model_path(&three).unwrap();
    let mut four_renderer = PuppetRenderer::from_model_path(&four).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut six_renderer = PuppetRenderer::from_model_path(&six).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let three_frame = three_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let four_frame = four_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let six_frame = six_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(four_frame.checksum(), omitted_frame.checksum());
    assert_ne!(four_frame.checksum(), three_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(six_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_secondary_texcoord_4_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("secondary-four-omitted", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("secondary-four", |path| {
        write_demo_textured_vrm_texcoord_secondary_four(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .albedo
            .tex_coord,
        0
    );
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        4
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_secondary_texcoord_4_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("vrm1-secondary-four-omitted", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("vrm1-secondary-four", |path| {
        write_demo_textured_vrm1_texcoord_secondary_four(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        4
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_texcoord_5_changes_the_frame() {
    let omitted = fixture_texcoord_path("omitted-five", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let four = fixture_texcoord_path("four-five", |path| {
        write_demo_textured_vrm_texcoord_four(path)
    });
    let five = fixture_texcoord_path("five-now", |path| {
        write_demo_textured_vrm_texcoord_five(path)
    });
    let missing = fixture_texcoord_path("missing-five", |path| {
        write_demo_textured_vrm_texcoord_missing_five(path)
    });
    let six = fixture_texcoord_path("seven-five", |path| {
        write_demo_textured_vrm_texcoord_sixteen(path)
    });
    let override_coord = fixture_texcoord_path("override-five", |path| {
        write_demo_textured_vrm_texcoord_override_five(path)
    });
    let five_model = load_model(&five).unwrap();
    assert_eq!(
        five_model.material_texture_transforms[0].albedo.tex_coord,
        5
    );
    assert_ne!(five_model.primitives[0].uvs, five_model.primitives[0].uvs5);
    assert_ne!(five_model.primitives[0].uvs4, five_model.primitives[0].uvs5);

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut four_renderer = PuppetRenderer::from_model_path(&four).unwrap();
    let mut five_renderer = PuppetRenderer::from_model_path(&five).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut six_renderer = PuppetRenderer::from_model_path(&six).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let four_frame = four_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let five_frame = five_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let six_frame = six_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(five_frame.checksum(), omitted_frame.checksum());
    assert_ne!(five_frame.checksum(), four_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(six_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_texcoord_5_changes_the_frame() {
    let omitted = fixture_texcoord_path("vrm1-omitted-five", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let four = fixture_texcoord_path("vrm1-four-five", |path| {
        write_demo_textured_vrm1_texcoord_four(path)
    });
    let five = fixture_texcoord_path("vrm1-five-now", |path| {
        write_demo_textured_vrm1_texcoord_five(path)
    });
    let missing = fixture_texcoord_path("vrm1-missing-five", |path| {
        write_demo_textured_vrm1_texcoord_missing_five(path)
    });
    let six = fixture_texcoord_path("vrm1-seven-five", |path| {
        write_demo_textured_vrm1_texcoord_sixteen(path)
    });
    let override_coord = fixture_texcoord_path("vrm1-override-five", |path| {
        write_demo_textured_vrm1_texcoord_override_five(path)
    });
    let five_model = load_model(&five).unwrap();
    assert_eq!(
        five_model.material_texture_transforms[0].albedo.tex_coord,
        5
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut four_renderer = PuppetRenderer::from_model_path(&four).unwrap();
    let mut five_renderer = PuppetRenderer::from_model_path(&five).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut six_renderer = PuppetRenderer::from_model_path(&six).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let four_frame = four_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let five_frame = five_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let six_frame = six_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(five_frame.checksum(), omitted_frame.checksum());
    assert_ne!(five_frame.checksum(), four_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(six_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_secondary_texcoord_5_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("secondary-five-omitted", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("secondary-five", |path| {
        write_demo_textured_vrm_texcoord_secondary_five(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .albedo
            .tex_coord,
        0
    );
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        5
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_secondary_texcoord_5_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("vrm1-secondary-five-omitted", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("vrm1-secondary-five", |path| {
        write_demo_textured_vrm1_texcoord_secondary_five(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        5
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_texcoord_6_changes_the_frame() {
    let omitted = fixture_texcoord_path("omitted-six", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let five = fixture_texcoord_path("five-six", |path| {
        write_demo_textured_vrm_texcoord_five(path)
    });
    let six = fixture_texcoord_path("six-now", |path| write_demo_textured_vrm_texcoord_six(path));
    let missing = fixture_texcoord_path("missing-six", |path| {
        write_demo_textured_vrm_texcoord_missing_six(path)
    });
    let seven = fixture_texcoord_path("seven-six", |path| {
        write_demo_textured_vrm_texcoord_sixteen(path)
    });
    let override_coord = fixture_texcoord_path("override-six", |path| {
        write_demo_textured_vrm_texcoord_override_six(path)
    });
    let six_model = load_model(&six).unwrap();
    assert_eq!(six_model.material_texture_transforms[0].albedo.tex_coord, 6);
    assert_ne!(six_model.primitives[0].uvs, six_model.primitives[0].uvs6);
    assert_ne!(six_model.primitives[0].uvs5, six_model.primitives[0].uvs6);

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut five_renderer = PuppetRenderer::from_model_path(&five).unwrap();
    let mut six_renderer = PuppetRenderer::from_model_path(&six).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut seven_renderer = PuppetRenderer::from_model_path(&seven).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let five_frame = five_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let six_frame = six_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let seven_frame = seven_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(six_frame.checksum(), omitted_frame.checksum());
    assert_ne!(six_frame.checksum(), five_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(seven_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_texcoord_6_changes_the_frame() {
    let omitted = fixture_texcoord_path("vrm1-omitted-six", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let five = fixture_texcoord_path("vrm1-five-six", |path| {
        write_demo_textured_vrm1_texcoord_five(path)
    });
    let six = fixture_texcoord_path("vrm1-six-now", |path| {
        write_demo_textured_vrm1_texcoord_six(path)
    });
    let missing = fixture_texcoord_path("vrm1-missing-six", |path| {
        write_demo_textured_vrm1_texcoord_missing_six(path)
    });
    let seven = fixture_texcoord_path("vrm1-seven-six", |path| {
        write_demo_textured_vrm1_texcoord_sixteen(path)
    });
    let override_coord = fixture_texcoord_path("vrm1-override-six", |path| {
        write_demo_textured_vrm1_texcoord_override_six(path)
    });
    let six_model = load_model(&six).unwrap();
    assert_eq!(six_model.material_texture_transforms[0].albedo.tex_coord, 6);

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut five_renderer = PuppetRenderer::from_model_path(&five).unwrap();
    let mut six_renderer = PuppetRenderer::from_model_path(&six).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut seven_renderer = PuppetRenderer::from_model_path(&seven).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let five_frame = five_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let six_frame = six_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let seven_frame = seven_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(six_frame.checksum(), omitted_frame.checksum());
    assert_ne!(six_frame.checksum(), five_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(seven_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_secondary_texcoord_6_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("secondary-six-omitted", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("secondary-six", |path| {
        write_demo_textured_vrm_texcoord_secondary_six(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .albedo
            .tex_coord,
        0
    );
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        6
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_secondary_texcoord_6_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("vrm1-secondary-six-omitted", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("vrm1-secondary-six", |path| {
        write_demo_textured_vrm1_texcoord_secondary_six(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        6
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_texcoord_7_changes_the_frame() {
    let omitted = fixture_texcoord_path("omitted-seven", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let six = fixture_texcoord_path("six-seven", |path| {
        write_demo_textured_vrm_texcoord_six(path)
    });
    let seven = fixture_texcoord_path("seven-now", |path| {
        write_demo_textured_vrm_texcoord_seven(path)
    });
    let missing = fixture_texcoord_path("missing-seven", |path| {
        write_demo_textured_vrm_texcoord_missing_seven(path)
    });
    let eight = fixture_texcoord_path("eight-seven", |path| {
        write_demo_textured_vrm_texcoord_sixteen(path)
    });
    let override_coord = fixture_texcoord_path("override-seven", |path| {
        write_demo_textured_vrm_texcoord_override_seven(path)
    });
    let seven_model = load_model(&seven).unwrap();
    assert_eq!(
        seven_model.material_texture_transforms[0].albedo.tex_coord,
        7
    );
    assert_ne!(
        seven_model.primitives[0].uvs,
        seven_model.primitives[0].uvs7
    );
    assert_ne!(
        seven_model.primitives[0].uvs6,
        seven_model.primitives[0].uvs7
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut six_renderer = PuppetRenderer::from_model_path(&six).unwrap();
    let mut seven_renderer = PuppetRenderer::from_model_path(&seven).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut eight_renderer = PuppetRenderer::from_model_path(&eight).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let six_frame = six_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let seven_frame = seven_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let eight_frame = eight_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(seven_frame.checksum(), omitted_frame.checksum());
    assert_ne!(seven_frame.checksum(), six_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(eight_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_texcoord_7_changes_the_frame() {
    let omitted = fixture_texcoord_path("vrm1-omitted-seven", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let six = fixture_texcoord_path("vrm1-six-seven", |path| {
        write_demo_textured_vrm1_texcoord_six(path)
    });
    let seven = fixture_texcoord_path("vrm1-seven-now", |path| {
        write_demo_textured_vrm1_texcoord_seven(path)
    });
    let missing = fixture_texcoord_path("vrm1-missing-seven", |path| {
        write_demo_textured_vrm1_texcoord_missing_seven(path)
    });
    let eight = fixture_texcoord_path("vrm1-eight-seven", |path| {
        write_demo_textured_vrm1_texcoord_sixteen(path)
    });
    let override_coord = fixture_texcoord_path("vrm1-override-seven", |path| {
        write_demo_textured_vrm1_texcoord_override_seven(path)
    });
    let seven_model = load_model(&seven).unwrap();
    assert_eq!(
        seven_model.material_texture_transforms[0].albedo.tex_coord,
        7
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut six_renderer = PuppetRenderer::from_model_path(&six).unwrap();
    let mut seven_renderer = PuppetRenderer::from_model_path(&seven).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut eight_renderer = PuppetRenderer::from_model_path(&eight).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let six_frame = six_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let seven_frame = seven_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let eight_frame = eight_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(seven_frame.checksum(), omitted_frame.checksum());
    assert_ne!(seven_frame.checksum(), six_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(eight_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_secondary_texcoord_7_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("secondary-seven-omitted", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("secondary-seven", |path| {
        write_demo_textured_vrm_texcoord_secondary_seven(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .albedo
            .tex_coord,
        0
    );
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        7
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_secondary_texcoord_7_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("vrm1-secondary-seven-omitted", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("vrm1-secondary-seven", |path| {
        write_demo_textured_vrm1_texcoord_secondary_seven(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        7
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_texcoord_8_changes_the_frame() {
    let omitted = fixture_texcoord_path("omitted-eight", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let seven = fixture_texcoord_path("seven-eight", |path| {
        write_demo_textured_vrm_texcoord_seven(path)
    });
    let eight = fixture_texcoord_path("eight-now", |path| {
        write_demo_textured_vrm_texcoord_eight(path)
    });
    let missing = fixture_texcoord_path("missing-eight", |path| {
        write_demo_textured_vrm_texcoord_missing_eight(path)
    });
    let nine = fixture_texcoord_path("nine-eight", |path| {
        write_demo_textured_vrm_texcoord_sixteen(path)
    });
    let override_coord = fixture_texcoord_path("override-eight", |path| {
        write_demo_textured_vrm_texcoord_override_eight(path)
    });
    let eight_model = load_model(&eight).unwrap();
    assert_eq!(
        eight_model.material_texture_transforms[0].albedo.tex_coord,
        8
    );
    assert_ne!(
        eight_model.primitives[0].uvs,
        eight_model.primitives[0].uvs8
    );
    assert_ne!(
        eight_model.primitives[0].uvs7,
        eight_model.primitives[0].uvs8
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut seven_renderer = PuppetRenderer::from_model_path(&seven).unwrap();
    let mut eight_renderer = PuppetRenderer::from_model_path(&eight).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut nine_renderer = PuppetRenderer::from_model_path(&nine).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let seven_frame = seven_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let eight_frame = eight_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let nine_frame = nine_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(eight_frame.checksum(), omitted_frame.checksum());
    assert_ne!(eight_frame.checksum(), seven_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(nine_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_texcoord_8_changes_the_frame() {
    let omitted = fixture_texcoord_path("vrm1-omitted-eight", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let seven = fixture_texcoord_path("vrm1-seven-eight", |path| {
        write_demo_textured_vrm1_texcoord_seven(path)
    });
    let eight = fixture_texcoord_path("vrm1-eight-now", |path| {
        write_demo_textured_vrm1_texcoord_eight(path)
    });
    let missing = fixture_texcoord_path("vrm1-missing-eight", |path| {
        write_demo_textured_vrm1_texcoord_missing_eight(path)
    });
    let nine = fixture_texcoord_path("vrm1-nine-eight", |path| {
        write_demo_textured_vrm1_texcoord_sixteen(path)
    });
    let override_coord = fixture_texcoord_path("vrm1-override-eight", |path| {
        write_demo_textured_vrm1_texcoord_override_eight(path)
    });
    let eight_model = load_model(&eight).unwrap();
    assert_eq!(
        eight_model.material_texture_transforms[0].albedo.tex_coord,
        8
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut seven_renderer = PuppetRenderer::from_model_path(&seven).unwrap();
    let mut eight_renderer = PuppetRenderer::from_model_path(&eight).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut nine_renderer = PuppetRenderer::from_model_path(&nine).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let seven_frame = seven_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let eight_frame = eight_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let nine_frame = nine_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(eight_frame.checksum(), omitted_frame.checksum());
    assert_ne!(eight_frame.checksum(), seven_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(nine_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_secondary_texcoord_8_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("secondary-eight-omitted", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("secondary-eight", |path| {
        write_demo_textured_vrm_texcoord_secondary_eight(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .albedo
            .tex_coord,
        0
    );
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        8
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_secondary_texcoord_8_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("vrm1-secondary-eight-omitted", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("vrm1-secondary-eight", |path| {
        write_demo_textured_vrm1_texcoord_secondary_eight(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        8
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_texcoord_9_changes_the_frame() {
    let omitted = fixture_texcoord_path("omitted-nine", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let eight = fixture_texcoord_path("eight-nine", |path| {
        write_demo_textured_vrm_texcoord_eight(path)
    });
    let nine = fixture_texcoord_path("nine-now", |path| {
        write_demo_textured_vrm_texcoord_nine(path)
    });
    let missing = fixture_texcoord_path("missing-nine", |path| {
        write_demo_textured_vrm_texcoord_missing_nine(path)
    });
    let ten = fixture_texcoord_path("ten-nine", |path| {
        write_demo_textured_vrm_texcoord_sixteen(path)
    });
    let override_coord = fixture_texcoord_path("override-nine", |path| {
        write_demo_textured_vrm_texcoord_override_nine(path)
    });
    let nine_model = load_model(&nine).unwrap();
    assert_eq!(
        nine_model.material_texture_transforms[0].albedo.tex_coord,
        9
    );
    assert_ne!(nine_model.primitives[0].uvs, nine_model.primitives[0].uvs9);
    assert_ne!(nine_model.primitives[0].uvs8, nine_model.primitives[0].uvs9);

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut eight_renderer = PuppetRenderer::from_model_path(&eight).unwrap();
    let mut nine_renderer = PuppetRenderer::from_model_path(&nine).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut ten_renderer = PuppetRenderer::from_model_path(&ten).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let eight_frame = eight_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let nine_frame = nine_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let ten_frame = ten_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(nine_frame.checksum(), omitted_frame.checksum());
    assert_ne!(nine_frame.checksum(), eight_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(ten_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_texcoord_9_changes_the_frame() {
    let omitted = fixture_texcoord_path("vrm1-omitted-nine", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let eight = fixture_texcoord_path("vrm1-eight-nine", |path| {
        write_demo_textured_vrm1_texcoord_eight(path)
    });
    let nine = fixture_texcoord_path("vrm1-nine-now", |path| {
        write_demo_textured_vrm1_texcoord_nine(path)
    });
    let missing = fixture_texcoord_path("vrm1-missing-nine", |path| {
        write_demo_textured_vrm1_texcoord_missing_nine(path)
    });
    let ten = fixture_texcoord_path("vrm1-ten-nine", |path| {
        write_demo_textured_vrm1_texcoord_sixteen(path)
    });
    let override_coord = fixture_texcoord_path("vrm1-override-nine", |path| {
        write_demo_textured_vrm1_texcoord_override_nine(path)
    });
    let nine_model = load_model(&nine).unwrap();
    assert_eq!(
        nine_model.material_texture_transforms[0].albedo.tex_coord,
        9
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut eight_renderer = PuppetRenderer::from_model_path(&eight).unwrap();
    let mut nine_renderer = PuppetRenderer::from_model_path(&nine).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut ten_renderer = PuppetRenderer::from_model_path(&ten).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let eight_frame = eight_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let nine_frame = nine_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let ten_frame = ten_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(nine_frame.checksum(), omitted_frame.checksum());
    assert_ne!(nine_frame.checksum(), eight_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(ten_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_secondary_texcoord_9_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("secondary-nine-omitted", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("secondary-nine", |path| {
        write_demo_textured_vrm_texcoord_secondary_nine(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .albedo
            .tex_coord,
        0
    );
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        9
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_secondary_texcoord_9_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("vrm1-secondary-nine-omitted", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("vrm1-secondary-nine", |path| {
        write_demo_textured_vrm1_texcoord_secondary_nine(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        9
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_texcoord_10_changes_the_frame() {
    let omitted = fixture_texcoord_path("omitted-ten", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let nine = fixture_texcoord_path("nine-ten", |path| {
        write_demo_textured_vrm_texcoord_nine(path)
    });
    let ten = fixture_texcoord_path("ten-now", |path| write_demo_textured_vrm_texcoord_ten(path));
    let missing = fixture_texcoord_path("missing-ten", |path| {
        write_demo_textured_vrm_texcoord_missing_ten(path)
    });
    let eleven = fixture_texcoord_path("eleven-ten", |path| {
        write_demo_textured_vrm_texcoord_sixteen(path)
    });
    let override_coord = fixture_texcoord_path("override-ten", |path| {
        write_demo_textured_vrm_texcoord_override_ten(path)
    });
    let ten_model = load_model(&ten).unwrap();
    assert_eq!(
        ten_model.material_texture_transforms[0].albedo.tex_coord,
        10
    );
    assert_ne!(ten_model.primitives[0].uvs, ten_model.primitives[0].uvs10);
    assert_ne!(ten_model.primitives[0].uvs9, ten_model.primitives[0].uvs10);

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut nine_renderer = PuppetRenderer::from_model_path(&nine).unwrap();
    let mut ten_renderer = PuppetRenderer::from_model_path(&ten).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut eleven_renderer = PuppetRenderer::from_model_path(&eleven).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let nine_frame = nine_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let ten_frame = ten_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let eleven_frame =
        eleven_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(ten_frame.checksum(), omitted_frame.checksum());
    assert_ne!(ten_frame.checksum(), nine_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(eleven_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_texcoord_10_changes_the_frame() {
    let omitted = fixture_texcoord_path("vrm1-omitted-ten", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let nine = fixture_texcoord_path("vrm1-nine-ten", |path| {
        write_demo_textured_vrm1_texcoord_nine(path)
    });
    let ten = fixture_texcoord_path("vrm1-ten-now", |path| {
        write_demo_textured_vrm1_texcoord_ten(path)
    });
    let missing = fixture_texcoord_path("vrm1-missing-ten", |path| {
        write_demo_textured_vrm1_texcoord_missing_ten(path)
    });
    let eleven = fixture_texcoord_path("vrm1-eleven-ten", |path| {
        write_demo_textured_vrm1_texcoord_sixteen(path)
    });
    let override_coord = fixture_texcoord_path("vrm1-override-ten", |path| {
        write_demo_textured_vrm1_texcoord_override_ten(path)
    });
    let ten_model = load_model(&ten).unwrap();
    assert_eq!(
        ten_model.material_texture_transforms[0].albedo.tex_coord,
        10
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut nine_renderer = PuppetRenderer::from_model_path(&nine).unwrap();
    let mut ten_renderer = PuppetRenderer::from_model_path(&ten).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut eleven_renderer = PuppetRenderer::from_model_path(&eleven).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let nine_frame = nine_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let ten_frame = ten_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let eleven_frame =
        eleven_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(ten_frame.checksum(), omitted_frame.checksum());
    assert_ne!(ten_frame.checksum(), nine_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(eleven_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_secondary_texcoord_10_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("secondary-ten-omitted", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("secondary-ten", |path| {
        write_demo_textured_vrm_texcoord_secondary_ten(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .albedo
            .tex_coord,
        0
    );
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        10
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_secondary_texcoord_10_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("vrm1-secondary-ten-omitted", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("vrm1-secondary-ten", |path| {
        write_demo_textured_vrm1_texcoord_secondary_ten(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        10
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_texcoord_11_changes_the_frame() {
    let omitted = fixture_texcoord_path("omitted-eleven", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let ten = fixture_texcoord_path("ten-eleven", |path| {
        write_demo_textured_vrm_texcoord_ten(path)
    });
    let eleven = fixture_texcoord_path("eleven-now", |path| {
        write_demo_textured_vrm_texcoord_eleven(path)
    });
    let missing = fixture_texcoord_path("missing-eleven", |path| {
        write_demo_textured_vrm_texcoord_missing_eleven(path)
    });
    let twelve = fixture_texcoord_path("twelve-eleven", |path| {
        write_demo_textured_vrm_texcoord_sixteen(path)
    });
    let override_coord = fixture_texcoord_path("override-eleven", |path| {
        write_demo_textured_vrm_texcoord_override_eleven(path)
    });
    let eleven_model = load_model(&eleven).unwrap();
    assert_eq!(
        eleven_model.material_texture_transforms[0].albedo.tex_coord,
        11
    );
    assert_ne!(
        eleven_model.primitives[0].uvs,
        eleven_model.primitives[0].uvs11
    );
    assert_ne!(
        eleven_model.primitives[0].uvs10,
        eleven_model.primitives[0].uvs11
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut ten_renderer = PuppetRenderer::from_model_path(&ten).unwrap();
    let mut eleven_renderer = PuppetRenderer::from_model_path(&eleven).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut twelve_renderer = PuppetRenderer::from_model_path(&twelve).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let ten_frame = ten_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let eleven_frame =
        eleven_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let twelve_frame =
        twelve_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(eleven_frame.checksum(), omitted_frame.checksum());
    assert_ne!(eleven_frame.checksum(), ten_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(twelve_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_texcoord_11_changes_the_frame() {
    let omitted = fixture_texcoord_path("vrm1-omitted-eleven", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let ten = fixture_texcoord_path("vrm1-ten-eleven", |path| {
        write_demo_textured_vrm1_texcoord_ten(path)
    });
    let eleven = fixture_texcoord_path("vrm1-eleven-now", |path| {
        write_demo_textured_vrm1_texcoord_eleven(path)
    });
    let missing = fixture_texcoord_path("vrm1-missing-eleven", |path| {
        write_demo_textured_vrm1_texcoord_missing_eleven(path)
    });
    let twelve = fixture_texcoord_path("vrm1-twelve-eleven", |path| {
        write_demo_textured_vrm1_texcoord_sixteen(path)
    });
    let override_coord = fixture_texcoord_path("vrm1-override-eleven", |path| {
        write_demo_textured_vrm1_texcoord_override_eleven(path)
    });
    let eleven_model = load_model(&eleven).unwrap();
    assert_eq!(
        eleven_model.material_texture_transforms[0].albedo.tex_coord,
        11
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut ten_renderer = PuppetRenderer::from_model_path(&ten).unwrap();
    let mut eleven_renderer = PuppetRenderer::from_model_path(&eleven).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut twelve_renderer = PuppetRenderer::from_model_path(&twelve).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let ten_frame = ten_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let eleven_frame =
        eleven_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let twelve_frame =
        twelve_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(eleven_frame.checksum(), omitted_frame.checksum());
    assert_ne!(eleven_frame.checksum(), ten_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(twelve_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_secondary_texcoord_11_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("secondary-eleven-omitted", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("secondary-eleven", |path| {
        write_demo_textured_vrm_texcoord_secondary_eleven(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .albedo
            .tex_coord,
        0
    );
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        11
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_secondary_texcoord_11_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("vrm1-secondary-eleven-omitted", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("vrm1-secondary-eleven", |path| {
        write_demo_textured_vrm1_texcoord_secondary_eleven(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        11
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_texcoord_12_changes_the_frame() {
    let omitted = fixture_texcoord_path("omitted-twelve", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let eleven = fixture_texcoord_path("eleven-twelve", |path| {
        write_demo_textured_vrm_texcoord_eleven(path)
    });
    let twelve = fixture_texcoord_path("twelve-now", |path| {
        write_demo_textured_vrm_texcoord_twelve(path)
    });
    let missing = fixture_texcoord_path("missing-twelve", |path| {
        write_demo_textured_vrm_texcoord_missing_twelve(path)
    });
    let fourteen = fixture_texcoord_path("fourteen-twelve", |path| {
        write_demo_textured_vrm_texcoord_sixteen(path)
    });
    let override_coord = fixture_texcoord_path("override-twelve", |path| {
        write_demo_textured_vrm_texcoord_override_twelve(path)
    });
    let twelve_model = load_model(&twelve).unwrap();
    assert_eq!(
        twelve_model.material_texture_transforms[0].albedo.tex_coord,
        12
    );
    assert_ne!(
        twelve_model.primitives[0].uvs,
        twelve_model.primitives[0].uvs12
    );
    assert_ne!(
        twelve_model.primitives[0].uvs11,
        twelve_model.primitives[0].uvs12
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut eleven_renderer = PuppetRenderer::from_model_path(&eleven).unwrap();
    let mut twelve_renderer = PuppetRenderer::from_model_path(&twelve).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut fourteen_renderer = PuppetRenderer::from_model_path(&fourteen).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let eleven_frame =
        eleven_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let twelve_frame =
        twelve_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let fourteen_frame =
        fourteen_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(twelve_frame.checksum(), omitted_frame.checksum());
    assert_ne!(twelve_frame.checksum(), eleven_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(fourteen_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_texcoord_12_changes_the_frame() {
    let omitted = fixture_texcoord_path("vrm1-omitted-twelve", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let eleven = fixture_texcoord_path("vrm1-eleven-twelve", |path| {
        write_demo_textured_vrm1_texcoord_eleven(path)
    });
    let twelve = fixture_texcoord_path("vrm1-twelve-now", |path| {
        write_demo_textured_vrm1_texcoord_twelve(path)
    });
    let missing = fixture_texcoord_path("vrm1-missing-twelve", |path| {
        write_demo_textured_vrm1_texcoord_missing_twelve(path)
    });
    let fourteen = fixture_texcoord_path("vrm1-fourteen-twelve", |path| {
        write_demo_textured_vrm1_texcoord_sixteen(path)
    });
    let override_coord = fixture_texcoord_path("vrm1-override-twelve", |path| {
        write_demo_textured_vrm1_texcoord_override_twelve(path)
    });
    let twelve_model = load_model(&twelve).unwrap();
    assert_eq!(
        twelve_model.material_texture_transforms[0].albedo.tex_coord,
        12
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut eleven_renderer = PuppetRenderer::from_model_path(&eleven).unwrap();
    let mut twelve_renderer = PuppetRenderer::from_model_path(&twelve).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut fourteen_renderer = PuppetRenderer::from_model_path(&fourteen).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let eleven_frame =
        eleven_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let twelve_frame =
        twelve_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let fourteen_frame =
        fourteen_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(twelve_frame.checksum(), omitted_frame.checksum());
    assert_ne!(twelve_frame.checksum(), eleven_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(fourteen_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_secondary_texcoord_12_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("secondary-twelve-omitted", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("secondary-twelve", |path| {
        write_demo_textured_vrm_texcoord_secondary_twelve(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .albedo
            .tex_coord,
        0
    );
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        12
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_secondary_texcoord_12_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("vrm1-secondary-twelve-omitted", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("vrm1-secondary-twelve", |path| {
        write_demo_textured_vrm1_texcoord_secondary_twelve(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        12
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_texcoord_13_changes_the_frame() {
    let omitted = fixture_texcoord_path("omitted-thirteen", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let twelve = fixture_texcoord_path("twelve-thirteen", |path| {
        write_demo_textured_vrm_texcoord_twelve(path)
    });
    let thirteen = fixture_texcoord_path("thirteen-now", |path| {
        write_demo_textured_vrm_texcoord_thirteen(path)
    });
    let missing = fixture_texcoord_path("missing-thirteen", |path| {
        write_demo_textured_vrm_texcoord_missing_thirteen(path)
    });
    let fourteen = fixture_texcoord_path("fourteen-thirteen", |path| {
        write_demo_textured_vrm_texcoord_sixteen(path)
    });
    let override_coord = fixture_texcoord_path("override-thirteen", |path| {
        write_demo_textured_vrm_texcoord_override_thirteen(path)
    });
    let thirteen_model = load_model(&thirteen).unwrap();
    assert_eq!(
        thirteen_model.material_texture_transforms[0]
            .albedo
            .tex_coord,
        13
    );
    assert_ne!(
        thirteen_model.primitives[0].uvs,
        thirteen_model.primitives[0].uvs13
    );
    assert_ne!(
        thirteen_model.primitives[0].uvs12,
        thirteen_model.primitives[0].uvs13
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut twelve_renderer = PuppetRenderer::from_model_path(&twelve).unwrap();
    let mut thirteen_renderer = PuppetRenderer::from_model_path(&thirteen).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut fourteen_renderer = PuppetRenderer::from_model_path(&fourteen).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let twelve_frame =
        twelve_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let thirteen_frame =
        thirteen_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let fourteen_frame =
        fourteen_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(thirteen_frame.checksum(), omitted_frame.checksum());
    assert_ne!(thirteen_frame.checksum(), twelve_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(fourteen_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_texcoord_13_changes_the_frame() {
    let omitted = fixture_texcoord_path("vrm1-omitted-thirteen", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let twelve = fixture_texcoord_path("vrm1-twelve-thirteen", |path| {
        write_demo_textured_vrm1_texcoord_twelve(path)
    });
    let thirteen = fixture_texcoord_path("vrm1-thirteen-now", |path| {
        write_demo_textured_vrm1_texcoord_thirteen(path)
    });
    let missing = fixture_texcoord_path("vrm1-missing-thirteen", |path| {
        write_demo_textured_vrm1_texcoord_missing_thirteen(path)
    });
    let fourteen = fixture_texcoord_path("vrm1-fourteen-thirteen", |path| {
        write_demo_textured_vrm1_texcoord_sixteen(path)
    });
    let override_coord = fixture_texcoord_path("vrm1-override-thirteen", |path| {
        write_demo_textured_vrm1_texcoord_override_thirteen(path)
    });
    let thirteen_model = load_model(&thirteen).unwrap();
    assert_eq!(
        thirteen_model.material_texture_transforms[0]
            .albedo
            .tex_coord,
        13
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut twelve_renderer = PuppetRenderer::from_model_path(&twelve).unwrap();
    let mut thirteen_renderer = PuppetRenderer::from_model_path(&thirteen).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut fourteen_renderer = PuppetRenderer::from_model_path(&fourteen).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let twelve_frame =
        twelve_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let thirteen_frame =
        thirteen_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let fourteen_frame =
        fourteen_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(thirteen_frame.checksum(), omitted_frame.checksum());
    assert_ne!(thirteen_frame.checksum(), twelve_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(fourteen_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_secondary_texcoord_13_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("secondary-thirteen-omitted", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("secondary-thirteen", |path| {
        write_demo_textured_vrm_texcoord_secondary_thirteen(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .albedo
            .tex_coord,
        0
    );
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        13
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_secondary_texcoord_13_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("vrm1-secondary-thirteen-omitted", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("vrm1-secondary-thirteen", |path| {
        write_demo_textured_vrm1_texcoord_secondary_thirteen(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        13
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_texcoord_14_changes_the_frame() {
    let omitted = fixture_texcoord_path("omitted-fourteen", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let thirteen = fixture_texcoord_path("thirteen-fourteen", |path| {
        write_demo_textured_vrm_texcoord_thirteen(path)
    });
    let fourteen = fixture_texcoord_path("fourteen-now", |path| {
        write_demo_textured_vrm_texcoord_fourteen(path)
    });
    let missing = fixture_texcoord_path("missing-fourteen", |path| {
        write_demo_textured_vrm_texcoord_missing_fourteen(path)
    });
    let sixteen = fixture_texcoord_path("sixteen-fourteen", |path| {
        write_demo_textured_vrm_texcoord_sixteen(path)
    });
    let override_coord = fixture_texcoord_path("override-fourteen", |path| {
        write_demo_textured_vrm_texcoord_override_fourteen(path)
    });
    let fourteen_model = load_model(&fourteen).unwrap();
    assert_eq!(
        fourteen_model.material_texture_transforms[0]
            .albedo
            .tex_coord,
        14
    );
    assert_ne!(
        fourteen_model.primitives[0].uvs,
        fourteen_model.primitives[0].uvs14
    );
    assert_ne!(
        fourteen_model.primitives[0].uvs13,
        fourteen_model.primitives[0].uvs14
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut thirteen_renderer = PuppetRenderer::from_model_path(&thirteen).unwrap();
    let mut fourteen_renderer = PuppetRenderer::from_model_path(&fourteen).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut sixteen_renderer = PuppetRenderer::from_model_path(&sixteen).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let thirteen_frame =
        thirteen_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let fourteen_frame =
        fourteen_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let sixteen_frame =
        sixteen_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(fourteen_frame.checksum(), omitted_frame.checksum());
    assert_ne!(fourteen_frame.checksum(), thirteen_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(sixteen_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_texcoord_14_changes_the_frame() {
    let omitted = fixture_texcoord_path("vrm1-omitted-fourteen", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let thirteen = fixture_texcoord_path("vrm1-thirteen-fourteen", |path| {
        write_demo_textured_vrm1_texcoord_thirteen(path)
    });
    let fourteen = fixture_texcoord_path("vrm1-fourteen-now", |path| {
        write_demo_textured_vrm1_texcoord_fourteen(path)
    });
    let missing = fixture_texcoord_path("vrm1-missing-fourteen", |path| {
        write_demo_textured_vrm1_texcoord_missing_fourteen(path)
    });
    let sixteen = fixture_texcoord_path("vrm1-sixteen-fourteen", |path| {
        write_demo_textured_vrm1_texcoord_sixteen(path)
    });
    let override_coord = fixture_texcoord_path("vrm1-override-fourteen", |path| {
        write_demo_textured_vrm1_texcoord_override_fourteen(path)
    });
    let fourteen_model = load_model(&fourteen).unwrap();
    assert_eq!(
        fourteen_model.material_texture_transforms[0]
            .albedo
            .tex_coord,
        14
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut thirteen_renderer = PuppetRenderer::from_model_path(&thirteen).unwrap();
    let mut fourteen_renderer = PuppetRenderer::from_model_path(&fourteen).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut sixteen_renderer = PuppetRenderer::from_model_path(&sixteen).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let thirteen_frame =
        thirteen_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let fourteen_frame =
        fourteen_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let sixteen_frame =
        sixteen_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(fourteen_frame.checksum(), omitted_frame.checksum());
    assert_ne!(fourteen_frame.checksum(), thirteen_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(sixteen_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_secondary_texcoord_14_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("secondary-fourteen-omitted", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("secondary-fourteen", |path| {
        write_demo_textured_vrm_texcoord_secondary_fourteen(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .albedo
            .tex_coord,
        0
    );
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        14
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_secondary_texcoord_14_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("vrm1-secondary-fourteen-omitted", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("vrm1-secondary-fourteen", |path| {
        write_demo_textured_vrm1_texcoord_secondary_fourteen(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        14
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_texcoord_15_changes_the_frame() {
    let omitted = fixture_texcoord_path("omitted-fifteen", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let fourteen = fixture_texcoord_path("fourteen-fifteen", |path| {
        write_demo_textured_vrm_texcoord_fourteen(path)
    });
    let fifteen = fixture_texcoord_path("fifteen-now", |path| {
        write_demo_textured_vrm_texcoord_fifteen(path)
    });
    let missing = fixture_texcoord_path("missing-fifteen", |path| {
        write_demo_textured_vrm_texcoord_missing_fifteen(path)
    });
    let sixteen = fixture_texcoord_path("sixteen-fifteen", |path| {
        write_demo_textured_vrm_texcoord_sixteen(path)
    });
    let override_coord = fixture_texcoord_path("override-fifteen", |path| {
        write_demo_textured_vrm_texcoord_override_fifteen(path)
    });
    let fifteen_model = load_model(&fifteen).unwrap();
    assert_eq!(
        fifteen_model.material_texture_transforms[0]
            .albedo
            .tex_coord,
        15
    );
    assert_ne!(
        fifteen_model.primitives[0].uvs,
        fifteen_model.primitives[0].uvs15
    );
    assert_ne!(
        fifteen_model.primitives[0].uvs14,
        fifteen_model.primitives[0].uvs15
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut fourteen_renderer = PuppetRenderer::from_model_path(&fourteen).unwrap();
    let mut fifteen_renderer = PuppetRenderer::from_model_path(&fifteen).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut sixteen_renderer = PuppetRenderer::from_model_path(&sixteen).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let fourteen_frame =
        fourteen_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let fifteen_frame =
        fifteen_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let sixteen_frame =
        sixteen_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(fifteen_frame.checksum(), omitted_frame.checksum());
    assert_ne!(fifteen_frame.checksum(), fourteen_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(sixteen_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_texcoord_15_changes_the_frame() {
    let omitted = fixture_texcoord_path("vrm1-omitted-fifteen", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let fourteen = fixture_texcoord_path("vrm1-fourteen-fifteen", |path| {
        write_demo_textured_vrm1_texcoord_fourteen(path)
    });
    let fifteen = fixture_texcoord_path("vrm1-fifteen-now", |path| {
        write_demo_textured_vrm1_texcoord_fifteen(path)
    });
    let missing = fixture_texcoord_path("vrm1-missing-fifteen", |path| {
        write_demo_textured_vrm1_texcoord_missing_fifteen(path)
    });
    let sixteen = fixture_texcoord_path("vrm1-sixteen-fifteen", |path| {
        write_demo_textured_vrm1_texcoord_sixteen(path)
    });
    let override_coord = fixture_texcoord_path("vrm1-override-fifteen", |path| {
        write_demo_textured_vrm1_texcoord_override_fifteen(path)
    });
    let fifteen_model = load_model(&fifteen).unwrap();
    assert_eq!(
        fifteen_model.material_texture_transforms[0]
            .albedo
            .tex_coord,
        15
    );

    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut fourteen_renderer = PuppetRenderer::from_model_path(&fourteen).unwrap();
    let mut fifteen_renderer = PuppetRenderer::from_model_path(&fifteen).unwrap();
    let mut missing_renderer = PuppetRenderer::from_model_path(&missing).unwrap();
    let mut sixteen_renderer = PuppetRenderer::from_model_path(&sixteen).unwrap();
    let mut override_renderer = PuppetRenderer::from_model_path(&override_coord).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let fourteen_frame =
        fourteen_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let fifteen_frame =
        fifteen_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let missing_frame =
        missing_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let sixteen_frame =
        sixteen_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let override_frame =
        override_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_ne!(fifteen_frame.checksum(), omitted_frame.checksum());
    assert_ne!(fifteen_frame.checksum(), fourteen_frame.checksum());
    assert_ne!(override_frame.checksum(), omitted_frame.checksum());
    assert_eq!(missing_frame.checksum(), omitted_frame.checksum());
    assert_eq!(sixteen_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm_secondary_texcoord_15_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("secondary-fifteen-omitted", |path| {
        write_demo_textured_vrm_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("secondary-fifteen", |path| {
        write_demo_textured_vrm_texcoord_secondary_fifteen(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .albedo
            .tex_coord,
        0
    );
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        15
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}

#[test]
fn vrm1_secondary_texcoord_15_does_not_move_albedo() {
    let omitted = fixture_texcoord_path("vrm1-secondary-fifteen-omitted", |path| {
        write_demo_textured_vrm1_texcoord_omitted(path)
    });
    let secondary = fixture_texcoord_path("vrm1-secondary-fifteen", |path| {
        write_demo_textured_vrm1_texcoord_secondary_fifteen(path)
    });
    let secondary_model = load_model(&secondary).unwrap();
    assert_eq!(
        secondary_model.material_texture_transforms[0]
            .metallic_roughness
            .tex_coord,
        15
    );
    let mut omitted_renderer = PuppetRenderer::from_model_path(&omitted).unwrap();
    let mut secondary_renderer = PuppetRenderer::from_model_path(&secondary).unwrap();
    let omitted_frame =
        omitted_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    let secondary_frame =
        secondary_renderer.render("vrm", &BTreeMap::new(), DEFAULT_WIDTH, DEFAULT_HEIGHT);
    assert_eq!(secondary_frame.checksum(), omitted_frame.checksum());
}
