use image::{ImageFormat, Rgba, RgbaImage};
use serde_json::json;
use std::io::Cursor;
use std::path::Path;

pub fn demo_textured_vrm_glb() -> Vec<u8> {
    let png = face_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [{ "mesh": 0, "name": "Head" }],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 6, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }],
        "extensionsUsed": ["VRM"],
        "extensions": {
            "VRM": {
                "meta": { "title": "Demo Textured VRM" },
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] }
                    ]
                }
            }
        }
    });
    pack_glb(&json.to_string(), &bin)
}

pub fn write_demo_textured_vrm(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_glb()).map_err(|err| err.to_string())
}

pub fn demo_textured_vrm1_glb() -> Vec<u8> {
    let png = face_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-vrm1" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["mouth_open_shape", "eye_close_l"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 6, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }],
        "extensionsUsed": ["VRMC_vrm"],
        "extensions": {
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] },
                        "happy": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 0.35 }] }
                    }
                }
            }
        }
    });
    pack_glb(&json.to_string(), &bin)
}

pub fn write_demo_textured_vrm1(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_glb()).map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_look_glb() -> Vec<u8> {
    look_glb(false)
}

pub fn demo_textured_vrm1_look_glb() -> Vec<u8> {
    look_glb(true)
}

pub fn write_demo_textured_vrm_look(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_look_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_look(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_look_glb()).map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_look_range_glb() -> Vec<u8> {
    look_range_glb(LookRangeFixture::Vrm0Mapped)
}

pub fn demo_textured_vrm_look_range_omitted_glb() -> Vec<u8> {
    look_range_glb(LookRangeFixture::Vrm0Omitted)
}

pub fn demo_textured_vrm1_look_range_glb() -> Vec<u8> {
    look_range_glb(LookRangeFixture::Vrm1Mapped)
}

pub fn demo_textured_vrm1_look_range_zero_glb() -> Vec<u8> {
    look_range_glb(LookRangeFixture::Vrm1Zero)
}

pub fn demo_textured_vrm1_look_range_omitted_glb() -> Vec<u8> {
    look_range_glb(LookRangeFixture::Vrm1Omitted)
}

pub fn demo_textured_vrm1_look_range_bone_glb() -> Vec<u8> {
    look_range_glb(LookRangeFixture::Vrm1Bone)
}

pub fn demo_textured_vrm1_look_range_bone_omitted_glb() -> Vec<u8> {
    look_range_glb(LookRangeFixture::Vrm1BoneOmitted)
}

pub fn demo_textured_vrm1_look_range_leftover_glb() -> Vec<u8> {
    look_range_glb(LookRangeFixture::Vrm1Leftover)
}

pub fn demo_textured_vrm_look_range_leftover_glb() -> Vec<u8> {
    look_range_glb(LookRangeFixture::Vrm0Leftover)
}

pub fn write_demo_textured_vrm_look_range(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_look_range_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_look_range_omitted(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_look_range_omitted_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_look_range(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_look_range_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_look_range_zero(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_look_range_zero_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_look_range_omitted(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_look_range_omitted_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_look_range_bone(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_look_range_bone_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_look_range_bone_omitted(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_look_range_bone_omitted_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_look_range_leftover(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_look_range_leftover_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_look_range_leftover(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_look_range_leftover_glb()).map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_skinned_glb() -> Vec<u8> {
    skinned_glb(false)
}

pub fn demo_textured_vrm1_skinned_glb() -> Vec<u8> {
    skinned_glb(true)
}

pub fn write_demo_textured_vrm_skinned(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_skinned_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_skinned(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_skinned_glb()).map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_material_glb() -> Vec<u8> {
    material_glb(false)
}

pub fn demo_textured_vrm1_material_glb() -> Vec<u8> {
    material_glb(true)
}

pub fn write_demo_textured_vrm_material(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_material_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_material(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_material_glb()).map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_uv_glb() -> Vec<u8> {
    uv_glb(false)
}

pub fn demo_textured_vrm1_uv_glb() -> Vec<u8> {
    uv_glb(true)
}

pub fn write_demo_textured_vrm_uv(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_uv_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_uv(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_uv_glb()).map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_emission_glb() -> Vec<u8> {
    emission_glb(false)
}

pub fn demo_textured_vrm1_emission_glb() -> Vec<u8> {
    emission_glb(true)
}

pub fn write_demo_textured_vrm_emission(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_emission_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_emission(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_emission_glb()).map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_shade_glb() -> Vec<u8> {
    shade_glb(false)
}

pub fn demo_textured_vrm1_shade_glb() -> Vec<u8> {
    shade_glb(true)
}

pub fn write_demo_textured_vrm_shade(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_shade_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_shade(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_shade_glb()).map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_rim_glb() -> Vec<u8> {
    rim_glb(false)
}

pub fn demo_textured_vrm1_rim_glb() -> Vec<u8> {
    rim_glb(true)
}

pub fn write_demo_textured_vrm_rim(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_rim_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_rim(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_rim_glb()).map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_rim_shape_glb() -> Vec<u8> {
    rim_shape_glb(false, None, None)
}

pub fn demo_textured_vrm_rim_shape_sharp_glb() -> Vec<u8> {
    rim_shape_glb(false, Some(8.0), Some(0.0))
}

pub fn demo_textured_vrm_rim_shape_lifted_glb() -> Vec<u8> {
    rim_shape_glb(false, Some(2.0), Some(0.85))
}

pub fn demo_textured_vrm1_rim_shape_glb() -> Vec<u8> {
    rim_shape_glb(true, None, None)
}

pub fn demo_textured_vrm1_rim_shape_sharp_glb() -> Vec<u8> {
    rim_shape_glb(true, Some(8.0), Some(0.0))
}

pub fn demo_textured_vrm1_rim_shape_lifted_glb() -> Vec<u8> {
    rim_shape_glb(true, Some(2.0), Some(0.85))
}

pub fn write_demo_textured_vrm_rim_shape(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_rim_shape_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_rim_shape_sharp(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_rim_shape_sharp_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_rim_shape_lifted(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_rim_shape_lifted_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_rim_shape(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_rim_shape_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_rim_shape_sharp(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_rim_shape_sharp_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_rim_shape_lifted(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_rim_shape_lifted_glb()).map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_rim_lighting_mix_glb() -> Vec<u8> {
    rim_lighting_mix_glb(false, None)
}

pub fn demo_textured_vrm_rim_lighting_mix_full_glb() -> Vec<u8> {
    rim_lighting_mix_glb(false, Some(1.0))
}

pub fn demo_textured_vrm1_rim_lighting_mix_glb() -> Vec<u8> {
    rim_lighting_mix_glb(true, None)
}

pub fn demo_textured_vrm1_rim_lighting_mix_full_glb() -> Vec<u8> {
    rim_lighting_mix_glb(true, Some(1.0))
}

pub fn demo_textured_vrm1_rim_lighting_mix_zero_glb() -> Vec<u8> {
    rim_lighting_mix_glb(true, Some(0.0))
}

pub fn write_demo_textured_vrm_rim_lighting_mix(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_rim_lighting_mix_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_rim_lighting_mix_full(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_rim_lighting_mix_full_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_rim_lighting_mix(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_rim_lighting_mix_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_rim_lighting_mix_full(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_rim_lighting_mix_full_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_rim_lighting_mix_zero(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_rim_lighting_mix_zero_glb())
        .map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_matcap_glb() -> Vec<u8> {
    matcap_glb(false)
}

pub fn demo_textured_vrm1_matcap_glb() -> Vec<u8> {
    matcap_glb(true)
}

pub fn write_demo_textured_vrm_matcap(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_matcap_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_matcap(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_matcap_glb()).map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_outline_glb() -> Vec<u8> {
    outline_glb(false)
}

pub fn demo_textured_vrm1_outline_glb() -> Vec<u8> {
    outline_glb(true)
}

pub fn write_demo_textured_vrm_outline(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_outline_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_outline(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_outline_glb()).map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_outline_width_glb() -> Vec<u8> {
    outline_width_glb(false, 0.02)
}

pub fn demo_textured_vrm1_outline_width_glb() -> Vec<u8> {
    outline_width_glb(true, 0.02)
}

pub fn demo_textured_vrm1_outline_width_thick_glb() -> Vec<u8> {
    outline_width_glb(true, 0.18)
}

pub fn write_demo_textured_vrm_outline_width(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_outline_width_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_outline_width(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_outline_width_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_outline_width_thick(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_outline_width_thick_glb())
        .map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_outline_width_multiply_glb() -> Vec<u8> {
    outline_width_multiply_glb(false, 255)
}

pub fn demo_textured_vrm_outline_width_multiply_zero_glb() -> Vec<u8> {
    outline_width_multiply_glb(false, 0)
}

pub fn demo_textured_vrm1_outline_width_multiply_glb() -> Vec<u8> {
    outline_width_multiply_glb(true, 255)
}

pub fn demo_textured_vrm1_outline_width_multiply_zero_glb() -> Vec<u8> {
    outline_width_multiply_glb(true, 0)
}

pub fn write_demo_textured_vrm_outline_width_multiply(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_outline_width_multiply_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_outline_width_multiply_zero(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_outline_width_multiply_zero_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_outline_width_multiply(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_outline_width_multiply_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_outline_width_multiply_zero(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_outline_width_multiply_zero_glb())
        .map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_outline_scaled_max_distance_glb() -> Vec<u8> {
    outline_scaled_max_distance_glb(false, false, None)
}

pub fn demo_textured_vrm_outline_scaled_max_distance_near_glb() -> Vec<u8> {
    outline_scaled_max_distance_glb(false, false, Some(1.0))
}

pub fn demo_textured_vrm_outline_scaled_max_distance_far_glb() -> Vec<u8> {
    outline_scaled_max_distance_glb(false, false, Some(10.0))
}

pub fn demo_textured_vrm_outline_scaled_max_distance_world_glb() -> Vec<u8> {
    outline_scaled_max_distance_glb(false, true, None)
}

pub fn demo_textured_vrm_outline_scaled_max_distance_world_near_glb() -> Vec<u8> {
    outline_scaled_max_distance_glb(false, true, Some(1.0))
}

pub fn demo_textured_vrm1_outline_scaled_max_distance_glb() -> Vec<u8> {
    outline_scaled_max_distance_glb(true, false, None)
}

pub fn demo_textured_vrm1_outline_scaled_max_distance_near_glb() -> Vec<u8> {
    outline_scaled_max_distance_glb(true, false, Some(1.0))
}

pub fn write_demo_textured_vrm_outline_scaled_max_distance(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_outline_scaled_max_distance_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_outline_scaled_max_distance_near(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(
        path,
        demo_textured_vrm_outline_scaled_max_distance_near_glb(),
    )
    .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_outline_scaled_max_distance_far(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(
        path,
        demo_textured_vrm_outline_scaled_max_distance_far_glb(),
    )
    .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_outline_scaled_max_distance_world(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(
        path,
        demo_textured_vrm_outline_scaled_max_distance_world_glb(),
    )
    .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_outline_scaled_max_distance_world_near(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(
        path,
        demo_textured_vrm_outline_scaled_max_distance_world_near_glb(),
    )
    .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_outline_scaled_max_distance(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_outline_scaled_max_distance_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_outline_scaled_max_distance_near(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(
        path,
        demo_textured_vrm1_outline_scaled_max_distance_near_glb(),
    )
    .map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_outline_color_mode_glb() -> Vec<u8> {
    outline_color_mode_glb(false, None, None)
}

pub fn demo_textured_vrm_outline_color_mode_mixed_glb() -> Vec<u8> {
    outline_color_mode_glb(false, Some(1.0), None)
}

pub fn demo_textured_vrm_outline_color_mode_fixed_mix_glb() -> Vec<u8> {
    outline_color_mode_glb(false, Some(0.0), Some(1.0))
}

pub fn demo_textured_vrm_outline_color_mode_mix_glb() -> Vec<u8> {
    outline_color_mode_glb(false, None, Some(1.0))
}

pub fn demo_textured_vrm1_outline_color_mode_glb() -> Vec<u8> {
    outline_color_mode_glb(true, None, None)
}

pub fn demo_textured_vrm1_outline_color_mode_mixed_glb() -> Vec<u8> {
    outline_color_mode_glb(true, Some(1.0), None)
}

pub fn write_demo_textured_vrm_outline_color_mode(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_outline_color_mode_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_outline_color_mode_mixed(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_outline_color_mode_mixed_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_outline_color_mode_fixed_mix(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_outline_color_mode_fixed_mix_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_outline_color_mode_mix(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_outline_color_mode_mix_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_outline_color_mode(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_outline_color_mode_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_outline_color_mode_mixed(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_outline_color_mode_mixed_glb())
        .map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_cull_glb() -> Vec<u8> {
    cull_mode_glb(false, None, false)
}

pub fn demo_textured_vrm_cull_off_glb() -> Vec<u8> {
    cull_mode_glb(false, Some(0.0), false)
}

pub fn demo_textured_vrm_cull_front_glb() -> Vec<u8> {
    cull_mode_glb(false, Some(1.0), false)
}

pub fn demo_textured_vrm_cull_back_glb() -> Vec<u8> {
    cull_mode_glb(false, Some(2.0), false)
}

pub fn demo_textured_vrm1_cull_glb() -> Vec<u8> {
    cull_mode_glb(true, None, false)
}

pub fn demo_textured_vrm1_cull_front_glb() -> Vec<u8> {
    cull_mode_glb(true, Some(1.0), false)
}

pub fn demo_textured_vrm1_cull_double_sided_glb() -> Vec<u8> {
    cull_mode_glb(true, None, true)
}

pub fn demo_textured_vrm_cutoff_glb() -> Vec<u8> {
    cutoff_glb(false, None, None, false, None)
}

pub fn demo_textured_vrm_cutoff_opaque_glb() -> Vec<u8> {
    cutoff_glb(false, Some(0.0), Some(0.5), false, None)
}

pub fn demo_textured_vrm_cutoff_cutout_glb() -> Vec<u8> {
    cutoff_glb(false, Some(1.0), Some(0.5), false, None)
}

pub fn demo_textured_vrm_cutoff_zero_glb() -> Vec<u8> {
    cutoff_glb(false, Some(1.0), Some(0.0), false, None)
}

pub fn demo_textured_vrm_cutoff_opaque_to_cutout_glb() -> Vec<u8> {
    cutoff_glb(false, Some(0.0), Some(0.5), false, Some(1.0))
}

pub fn demo_textured_vrm_cutoff_cutout_to_transparent_glb() -> Vec<u8> {
    cutoff_glb(false, Some(1.0), Some(0.5), false, Some(2.0))
}

pub fn demo_textured_vrm1_cutoff_glb() -> Vec<u8> {
    cutoff_glb(true, None, None, false, None)
}

pub fn demo_textured_vrm1_cutoff_leftover_glb() -> Vec<u8> {
    cutoff_glb(true, None, Some(0.5), false, None)
}

pub fn demo_textured_vrm1_cutoff_mask_glb() -> Vec<u8> {
    cutoff_glb(true, None, Some(0.5), true, None)
}

pub fn demo_textured_vrm_cutoff_shadow_opaque_glb() -> Vec<u8> {
    cutoff_shadow_glb(false, false, false)
}

pub fn demo_textured_vrm_cutoff_shadow_cutout_glb() -> Vec<u8> {
    cutoff_shadow_glb(false, true, false)
}

pub fn demo_textured_vrm_blend_shadow_transparent_glb() -> Vec<u8> {
    blend_shadow_glb(2.0)
}

pub fn demo_textured_vrm_blend_shadow_zwrite_glb() -> Vec<u8> {
    blend_shadow_glb(3.0)
}

pub fn demo_textured_vrm1_cutoff_shadow_mask_glb() -> Vec<u8> {
    cutoff_shadow_glb(true, false, true)
}

pub fn write_demo_textured_vrm_cull(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_cull_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_cull_off(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_cull_off_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_cull_front(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_cull_front_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_cull_back(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_cull_back_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_cull(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_cull_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_cull_front(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_cull_front_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_cull_double_sided(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_cull_double_sided_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_cutoff(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_cutoff_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_cutoff_opaque(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_cutoff_opaque_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_cutoff_cutout(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_cutoff_cutout_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_cutoff_zero(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_cutoff_zero_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_cutoff_opaque_to_cutout(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_cutoff_opaque_to_cutout_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_cutoff_cutout_to_transparent(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_cutoff_cutout_to_transparent_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_cutoff(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_cutoff_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_cutoff_leftover(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_cutoff_leftover_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_cutoff_mask(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_cutoff_mask_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_cutoff_shadow_opaque(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_cutoff_shadow_opaque_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_cutoff_shadow_cutout(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_cutoff_shadow_cutout_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_blend_shadow_transparent(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_blend_shadow_transparent_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_blend_shadow_zwrite(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_blend_shadow_zwrite_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_cutoff_shadow_mask(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_cutoff_shadow_mask_glb()).map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_blend_glb() -> Vec<u8> {
    blend_glb(false, None, false, false)
}

pub fn demo_textured_vrm_blend_opaque_glb() -> Vec<u8> {
    blend_glb(false, Some(0.0), false, false)
}

pub fn demo_textured_vrm_blend_transparent_glb() -> Vec<u8> {
    blend_glb(false, Some(2.0), false, false)
}

pub fn demo_textured_vrm_blend_zwrite_glb() -> Vec<u8> {
    blend_glb(false, Some(3.0), false, false)
}

pub fn demo_textured_vrm1_blend_glb() -> Vec<u8> {
    blend_glb(true, None, false, false)
}

pub fn demo_textured_vrm1_blend_leftover_glb() -> Vec<u8> {
    blend_glb(true, Some(2.0), false, false)
}

pub fn demo_textured_vrm1_blend_alpha_glb() -> Vec<u8> {
    blend_glb(true, None, true, false)
}

pub fn demo_textured_vrm1_blend_zwrite_glb() -> Vec<u8> {
    blend_glb(true, None, true, true)
}

pub fn write_demo_textured_vrm_blend(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_blend_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_blend_opaque(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_blend_opaque_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_blend_transparent(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_blend_transparent_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_blend_zwrite(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_blend_zwrite_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_blend(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_blend_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_blend_leftover(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_blend_leftover_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_blend_alpha(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_blend_alpha_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_blend_zwrite(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_blend_zwrite_glb()).map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_render_queue_glb() -> Vec<u8> {
    render_queue_glb(false, None, false, None)
}

pub fn demo_textured_vrm_render_queue_default_glb() -> Vec<u8> {
    render_queue_glb(false, Some(3000), false, None)
}

pub fn demo_textured_vrm_render_queue_later_glb() -> Vec<u8> {
    render_queue_glb(false, Some(3001), false, None)
}

pub fn demo_textured_vrm1_render_queue_glb() -> Vec<u8> {
    render_queue_glb(true, None, false, None)
}

pub fn demo_textured_vrm1_render_queue_zero_glb() -> Vec<u8> {
    render_queue_glb(true, Some(0), false, None)
}

pub fn demo_textured_vrm1_render_queue_later_glb() -> Vec<u8> {
    render_queue_glb(true, None, false, Some(-1))
}

pub fn demo_textured_vrm1_render_queue_leftover_glb() -> Vec<u8> {
    render_queue_glb(true, None, true, None)
}

pub fn write_demo_textured_vrm_render_queue(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_render_queue_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_render_queue_default(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_render_queue_default_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_render_queue_later(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_render_queue_later_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_render_queue(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_render_queue_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_render_queue_zero(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_render_queue_zero_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_render_queue_later(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_render_queue_later_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_render_queue_leftover(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_render_queue_leftover_glb())
        .map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_first_person_glb() -> Vec<u8> {
    first_person_glb(false, None, false)
}

pub fn demo_textured_vrm_first_person_third_only_glb() -> Vec<u8> {
    first_person_glb(false, Some("ThirdPersonOnly"), false)
}

pub fn demo_textured_vrm_first_person_first_only_glb() -> Vec<u8> {
    first_person_glb(false, Some("FirstPersonOnly"), false)
}

pub fn demo_textured_vrm_first_person_auto_glb() -> Vec<u8> {
    first_person_auto_glb(false)
}

pub fn demo_textured_vrm1_first_person_glb() -> Vec<u8> {
    first_person_glb(true, None, false)
}

pub fn demo_textured_vrm1_first_person_third_only_glb() -> Vec<u8> {
    first_person_glb(true, Some("thirdPersonOnly"), false)
}

pub fn demo_textured_vrm1_first_person_first_only_glb() -> Vec<u8> {
    first_person_glb(true, Some("firstPersonOnly"), false)
}

pub fn demo_textured_vrm1_first_person_leftover_glb() -> Vec<u8> {
    first_person_glb(true, Some("thirdPersonOnly"), true)
}

pub fn demo_textured_vrm1_first_person_auto_glb() -> Vec<u8> {
    first_person_auto_glb(true)
}

pub fn demo_textured_vrm_first_person_offset_glb() -> Vec<u8> {
    first_person_offset_glb(false, Some([0.45, 0.06, 0.0]), false)
}

pub fn demo_textured_vrm_first_person_offset_omitted_glb() -> Vec<u8> {
    first_person_offset_glb(false, None, false)
}

pub fn demo_textured_vrm_first_person_offset_leftover_glb() -> Vec<u8> {
    first_person_offset_glb(false, None, true)
}

pub fn demo_textured_vrm_first_person_offset_z_glb() -> Vec<u8> {
    first_person_offset_glb(false, Some([0.0, 0.06, 0.08]), false)
}

pub fn demo_textured_vrm1_first_person_offset_glb() -> Vec<u8> {
    first_person_offset_glb(true, Some([0.45, 0.06, 0.0]), false)
}

pub fn demo_textured_vrm1_first_person_offset_omitted_glb() -> Vec<u8> {
    first_person_offset_glb(true, None, false)
}

pub fn demo_textured_vrm1_first_person_offset_leftover_glb() -> Vec<u8> {
    first_person_offset_glb(true, None, true)
}

pub fn write_demo_textured_vrm_first_person(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_first_person_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_first_person_third_only(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_first_person_third_only_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_first_person_first_only(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_first_person_first_only_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_first_person_auto(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_first_person_auto_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_first_person(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_first_person_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_first_person_third_only(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_first_person_third_only_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_first_person_first_only(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_first_person_first_only_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_first_person_leftover(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_first_person_leftover_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_first_person_auto(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_first_person_auto_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_first_person_offset(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_first_person_offset_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_first_person_offset_omitted(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_first_person_offset_omitted_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_first_person_offset_leftover(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_first_person_offset_leftover_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_first_person_offset_z(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_first_person_offset_z_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_first_person_offset(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_first_person_offset_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_first_person_offset_omitted(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_first_person_offset_omitted_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_first_person_offset_leftover(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_first_person_offset_leftover_glb())
        .map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_outline_lighting_mix_glb() -> Vec<u8> {
    outline_lighting_mix_glb(false, None)
}

pub fn demo_textured_vrm_outline_lighting_mix_full_glb() -> Vec<u8> {
    outline_lighting_mix_glb(false, Some(1.0))
}

pub fn demo_textured_vrm1_outline_lighting_mix_glb() -> Vec<u8> {
    outline_lighting_mix_glb(true, None)
}

pub fn demo_textured_vrm1_outline_lighting_mix_full_glb() -> Vec<u8> {
    outline_lighting_mix_glb(true, Some(1.0))
}

pub fn demo_textured_vrm1_outline_lighting_mix_zero_glb() -> Vec<u8> {
    outline_lighting_mix_glb(true, Some(0.0))
}

pub fn write_demo_textured_vrm_outline_lighting_mix(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_outline_lighting_mix_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_outline_lighting_mix_full(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_outline_lighting_mix_full_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_outline_lighting_mix(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_outline_lighting_mix_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_outline_lighting_mix_full(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_outline_lighting_mix_full_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_outline_lighting_mix_zero(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_outline_lighting_mix_zero_glb())
        .map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_gi_glb() -> Vec<u8> {
    gi_glb(false, None)
}

pub fn demo_textured_vrm_gi_full_glb() -> Vec<u8> {
    // VRM 0.x `_IndirectLightIntensity` 0.0 maps to giEqualization 1.0.
    gi_glb(false, Some(0.0))
}

pub fn demo_textured_vrm1_gi_glb() -> Vec<u8> {
    gi_glb(true, None)
}

pub fn demo_textured_vrm1_gi_zero_glb() -> Vec<u8> {
    gi_glb(true, Some(0.0))
}

pub fn write_demo_textured_vrm_gi(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_gi_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_gi_full(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_gi_full_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_gi(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_gi_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_gi_zero(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_gi_zero_glb()).map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_light_color_attenuation_glb() -> Vec<u8> {
    light_color_attenuation_glb(false, None)
}

pub fn demo_textured_vrm_light_color_attenuation_full_glb() -> Vec<u8> {
    light_color_attenuation_glb(false, Some(1.0))
}

pub fn demo_textured_vrm_light_color_attenuation_zero_glb() -> Vec<u8> {
    light_color_attenuation_glb(false, Some(0.0))
}

pub fn demo_textured_vrm1_light_color_attenuation_glb() -> Vec<u8> {
    light_color_attenuation_glb(true, None)
}

pub fn demo_textured_vrm1_light_color_attenuation_full_glb() -> Vec<u8> {
    light_color_attenuation_glb(true, Some(1.0))
}

pub fn write_demo_textured_vrm_light_color_attenuation(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_light_color_attenuation_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_light_color_attenuation_full(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_light_color_attenuation_full_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_light_color_attenuation_zero(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_light_color_attenuation_zero_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_light_color_attenuation(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_light_color_attenuation_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_light_color_attenuation_full(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_light_color_attenuation_full_glb())
        .map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_normal_map_glb() -> Vec<u8> {
    normal_map_glb(false, None)
}

pub fn demo_textured_vrm_normal_map_full_glb() -> Vec<u8> {
    normal_map_glb(false, Some(1.0))
}

pub fn demo_textured_vrm1_normal_map_omitted_glb() -> Vec<u8> {
    normal_map_glb(true, None)
}

pub fn demo_textured_vrm1_normal_map_glb() -> Vec<u8> {
    normal_map_glb(true, Some(1.0))
}

pub fn demo_textured_vrm1_normal_map_zero_glb() -> Vec<u8> {
    normal_map_glb(true, Some(0.0))
}

pub fn write_demo_textured_vrm_normal_map(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_normal_map_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_normal_map_full(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_normal_map_full_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_normal_map_omitted(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_normal_map_omitted_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_normal_map(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_normal_map_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_normal_map_zero(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_normal_map_zero_glb()).map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_receive_shadow_glb() -> Vec<u8> {
    receive_shadow_glb(false, None, None)
}

pub fn demo_textured_vrm_receive_shadow_full_glb() -> Vec<u8> {
    receive_shadow_glb(false, Some(1.0), None)
}

pub fn demo_textured_vrm_receive_shadow_multiply_glb() -> Vec<u8> {
    receive_shadow_glb(false, Some(1.0), Some(255))
}

pub fn demo_textured_vrm_receive_shadow_multiply_zero_glb() -> Vec<u8> {
    receive_shadow_glb(false, Some(1.0), Some(0))
}

pub fn demo_textured_vrm1_receive_shadow_glb() -> Vec<u8> {
    receive_shadow_glb(true, None, None)
}

pub fn demo_textured_vrm1_receive_shadow_zero_glb() -> Vec<u8> {
    receive_shadow_glb(true, Some(0.0), None)
}

pub fn demo_textured_vrm1_receive_shadow_multiply_zero_glb() -> Vec<u8> {
    receive_shadow_glb(true, None, Some(0))
}

pub fn write_demo_textured_vrm_receive_shadow(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_receive_shadow_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_receive_shadow_full(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_receive_shadow_full_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_receive_shadow(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_receive_shadow_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_receive_shadow_zero(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_receive_shadow_zero_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_receive_shadow_multiply(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_receive_shadow_multiply_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_receive_shadow_multiply_zero(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_receive_shadow_multiply_zero_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_receive_shadow_multiply_zero(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_receive_shadow_multiply_zero_glb())
        .map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_shade_multiply_glb() -> Vec<u8> {
    shade_multiply_glb(false, 255)
}

pub fn demo_textured_vrm_shade_multiply_zero_glb() -> Vec<u8> {
    shade_multiply_glb(false, 0)
}

pub fn demo_textured_vrm1_shade_multiply_glb() -> Vec<u8> {
    shade_multiply_glb(true, 255)
}

pub fn demo_textured_vrm1_shade_multiply_zero_glb() -> Vec<u8> {
    shade_multiply_glb(true, 0)
}

pub fn write_demo_textured_vrm_shade_multiply(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_shade_multiply_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_shade_multiply_zero(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_shade_multiply_zero_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_shade_multiply(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_shade_multiply_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_shade_multiply_zero(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_shade_multiply_zero_glb())
        .map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_rim_multiply_glb() -> Vec<u8> {
    rim_multiply_glb(false, 255)
}

pub fn demo_textured_vrm_rim_multiply_zero_glb() -> Vec<u8> {
    rim_multiply_glb(false, 0)
}

pub fn demo_textured_vrm1_rim_multiply_glb() -> Vec<u8> {
    rim_multiply_glb(true, 255)
}

pub fn demo_textured_vrm1_rim_multiply_zero_glb() -> Vec<u8> {
    rim_multiply_glb(true, 0)
}

pub fn write_demo_textured_vrm_rim_multiply(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_rim_multiply_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_rim_multiply_zero(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_rim_multiply_zero_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_rim_multiply(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_rim_multiply_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_rim_multiply_zero(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_rim_multiply_zero_glb()).map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_matcap_texture_glb() -> Vec<u8> {
    matcap_texture_glb(false, 255)
}

pub fn demo_textured_vrm_matcap_texture_zero_glb() -> Vec<u8> {
    matcap_texture_glb(false, 0)
}

pub fn demo_textured_vrm1_matcap_texture_glb() -> Vec<u8> {
    matcap_texture_glb(true, 255)
}

pub fn demo_textured_vrm1_matcap_texture_zero_glb() -> Vec<u8> {
    matcap_texture_glb(true, 0)
}

pub fn write_demo_textured_vrm_matcap_texture(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_matcap_texture_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_matcap_texture_zero(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_matcap_texture_zero_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_matcap_texture(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_matcap_texture_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_matcap_texture_zero(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_matcap_texture_zero_glb())
        .map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_emission_multiply_glb() -> Vec<u8> {
    emission_multiply_glb(false, 255)
}

pub fn demo_textured_vrm_emission_multiply_zero_glb() -> Vec<u8> {
    emission_multiply_glb(false, 0)
}

pub fn demo_textured_vrm1_emission_multiply_glb() -> Vec<u8> {
    emission_multiply_glb(true, 255)
}

pub fn demo_textured_vrm1_emission_multiply_zero_glb() -> Vec<u8> {
    emission_multiply_glb(true, 0)
}

pub fn write_demo_textured_vrm_emission_multiply(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_emission_multiply_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_emission_multiply_zero(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_emission_multiply_zero_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_emission_multiply(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_emission_multiply_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_emission_multiply_zero(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_emission_multiply_zero_glb())
        .map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_uv_animation_glb() -> Vec<u8> {
    uv_animation_glb(false, None, UvAnimKind::ScrollX)
}

pub fn demo_textured_vrm_uv_animation_masked_zero_glb() -> Vec<u8> {
    uv_animation_glb(false, Some(0), UvAnimKind::ScrollX)
}

pub fn demo_textured_vrm_uv_animation_scroll_y_glb() -> Vec<u8> {
    uv_animation_glb(false, None, UvAnimKind::ScrollY)
}

pub fn demo_textured_vrm_uv_animation_rotation_glb() -> Vec<u8> {
    uv_animation_glb(false, None, UvAnimKind::Rotation)
}

pub fn demo_textured_vrm1_uv_animation_glb() -> Vec<u8> {
    uv_animation_glb(true, None, UvAnimKind::ScrollX)
}

pub fn demo_textured_vrm1_uv_animation_masked_zero_glb() -> Vec<u8> {
    uv_animation_glb(true, Some(0), UvAnimKind::ScrollX)
}

pub fn demo_textured_vrm1_uv_animation_scroll_y_glb() -> Vec<u8> {
    uv_animation_glb(true, None, UvAnimKind::ScrollY)
}

pub fn demo_textured_vrm1_uv_animation_rotation_glb() -> Vec<u8> {
    uv_animation_glb(true, None, UvAnimKind::Rotation)
}

pub fn write_demo_textured_vrm_uv_animation(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_uv_animation_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_uv_animation_masked_zero(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_uv_animation_masked_zero_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_uv_animation_scroll_y(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_uv_animation_scroll_y_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_uv_animation_rotation(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_uv_animation_rotation_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_uv_animation(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_uv_animation_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_uv_animation_masked_zero(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_uv_animation_masked_zero_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_uv_animation_scroll_y(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_uv_animation_scroll_y_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_uv_animation_rotation(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_uv_animation_rotation_glb())
        .map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_shading_base_glb() -> Vec<u8> {
    shading_glb(false, None, None)
}

pub fn demo_textured_vrm_shading_glb() -> Vec<u8> {
    shading_glb(false, Some(0.0), Some(0.9))
}

pub fn demo_textured_vrm_shading_shifted_glb() -> Vec<u8> {
    shading_glb(false, Some(0.8), Some(0.0))
}

pub fn demo_textured_vrm1_shading_base_glb() -> Vec<u8> {
    shading_glb(true, None, None)
}

pub fn demo_textured_vrm1_shading_glb() -> Vec<u8> {
    shading_glb(true, Some(0.0), Some(0.9))
}

pub fn demo_textured_vrm1_shading_shifted_glb() -> Vec<u8> {
    shading_glb(true, Some(-0.9), Some(0.9))
}

pub fn write_demo_textured_vrm_shading_base(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_shading_base_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_shading(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_shading_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_shading_shifted(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_shading_shifted_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_shading_base(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_shading_base_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_shading(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_shading_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_shading_shifted(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_shading_shifted_glb()).map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_shading_shift_texture_glb() -> Vec<u8> {
    shading_shift_texture_glb(false, 255)
}

pub fn demo_textured_vrm_shading_shift_texture_zero_glb() -> Vec<u8> {
    shading_shift_texture_glb(false, 0)
}

pub fn demo_textured_vrm_shading_shift_texture_mid_glb() -> Vec<u8> {
    shading_shift_texture_glb(false, 128)
}

pub fn demo_textured_vrm1_shading_shift_texture_glb() -> Vec<u8> {
    shading_shift_texture_glb(true, 255)
}

pub fn demo_textured_vrm1_shading_shift_texture_zero_glb() -> Vec<u8> {
    shading_shift_texture_glb(true, 0)
}

pub fn demo_textured_vrm1_shading_shift_texture_mid_glb() -> Vec<u8> {
    shading_shift_texture_glb(true, 128)
}

pub fn write_demo_textured_vrm_shading_shift_texture(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_shading_shift_texture_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_shading_shift_texture_zero(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_shading_shift_texture_zero_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_shading_shift_texture_mid(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_shading_shift_texture_mid_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_shading_shift_texture(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_shading_shift_texture_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_shading_shift_texture_zero(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_shading_shift_texture_zero_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_shading_shift_texture_mid(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_shading_shift_texture_mid_glb())
        .map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_normal_glb() -> Vec<u8> {
    normal_glb(false)
}

pub fn demo_textured_vrm1_normal_glb() -> Vec<u8> {
    normal_glb(true)
}

pub fn write_demo_textured_vrm_normal(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_normal_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_normal(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_normal_glb()).map_err(|err| err.to_string())
}

pub fn demo_textured_vrm_binary_glb() -> Vec<u8> {
    binary_glb(false)
}

pub fn demo_textured_vrm1_binary_glb() -> Vec<u8> {
    binary_glb(true)
}

pub fn write_demo_textured_vrm_binary(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_binary_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_binary(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_binary_glb()).map_err(|err| err.to_string())
}

pub fn demo_textured_vrm1_override_glb() -> Vec<u8> {
    override_glb()
}

pub fn write_demo_textured_vrm1_override(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_override_glb()).map_err(|err| err.to_string())
}

fn look_glb(vrm1: bool) -> Vec<u8> {
    let png = face_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];
    let morph_look: [[f32; 3]; 4] = [
        [0.22, 0.0, 0.0],
        [0.22, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    let morph_look_offset = push_f32s(&mut bin, morph_look.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let mesh_name = if vrm1 { "lookRight" } else { "LookRight" };
    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-look" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": if vrm1 {
            json!([
                { "name": "Root", "children": [1] },
                { "mesh": 0, "name": "Face" }
            ])
        } else {
            json!([{ "mesh": 0, "name": "Head" }])
        },
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L", mesh_name] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }, { "POSITION": 6 }]
            }]
        }],
        "materials": [{
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 7, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 6, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_look_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm"]);
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Look" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] },
                        "lookRight": { "morphTargetBinds": [{ "node": 1, "index": 2, "weight": 1.0 }] }
                    }
                },
                "lookAt": { "type": "expression" }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Look" },
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] },
                        { "name": "LookRight", "presetName": "lookright", "binds": [{ "mesh": 0, "index": 2, "weight": 100 }] }
                    ]
                },
                "firstPerson": { "lookAtTypeName": "BlendShape" }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn skinned_glb(vrm1: bool) -> Vec<u8> {
    let png = face_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];
    let joints: [[u16; 4]; 4] = [[0, 0, 0, 0]; 4];
    let weights: [[f32; 4]; 4] = [[1.0, 0.0, 0.0, 0.0]; 4];
    let inverse_bind: [f32; 16] = [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    let joints_offset = push_u16s(&mut bin, joints.iter().flatten().copied());
    let weights_offset = push_f32s(&mut bin, weights.iter().flatten().copied());
    let ibm_offset = push_f32s(&mut bin, inverse_bind);
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-skinned" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1, 2] },
            { "name": "Head" },
            { "mesh": 0, "name": "Face", "skin": 0 }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": {
                    "POSITION": 0,
                    "NORMAL": 1,
                    "TEXCOORD_0": 2,
                    "JOINTS_0": 6,
                    "WEIGHTS_0": 7
                },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "skins": [{ "joints": [1], "inverseBindMatrices": 8 }],
        "materials": [{
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 9, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 6, "componentType": 5123, "count": 4, "type": "VEC4" },
            { "bufferView": 7, "componentType": 5126, "count": 4, "type": "VEC4" },
            { "bufferView": 8, "componentType": 5126, "count": 1, "type": "MAT4" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": joints_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": weights_offset, "byteLength": 64, "target": 34962 },
            { "buffer": 0, "byteOffset": ibm_offset, "byteLength": 64 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm"]);
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Skinned" },
                "humanoid": { "humanBones": { "head": { "node": 1 } } },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 2, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 2, "index": 1, "weight": 1.0 }] }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Skinned" },
                "humanoid": { "humanBones": [{ "bone": "head", "node": 1 }] },
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn material_glb(vrm1: bool) -> Vec<u8> {
    let png = face_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-material" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 6, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm"]);
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Material" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] },
                        "happy": {
                            "materialColorBinds": [{
                                "material": 0,
                                "type": "color",
                                "targetValue": [1.0, 0.28, 0.42, 1.0]
                            }]
                        }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Material" },
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] },
                        {
                            "name": "happy",
                            "presetName": "joy",
                            "binds": [],
                            "materialValues": [{
                                "materialName": "FaceMat",
                                "propertyName": "_Color",
                                "targetValue": [1.0, 0.28, 0.42, 1.0]
                            }]
                        }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn uv_glb(vrm1: bool) -> Vec<u8> {
    let png = if vrm1 { uv_png() } else { uv_png_vertical() };
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-uv" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 6, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm"]);
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 UV" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] },
                        "happy": {
                            "textureTransformBinds": [{
                                "material": 0,
                                "scale": [1.0, 1.0],
                                "offset": [0.5, 0.0]
                            }]
                        }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM UV" },
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] },
                        {
                            "name": "happy",
                            "presetName": "joy",
                            "binds": [],
                            "materialValues": [{
                                "materialName": "FaceMat",
                                "propertyName": "_MainTex_ST",
                                "targetValue": [1.0, 1.0, 0.0, 0.25]
                            }]
                        }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn emission_glb(vrm1: bool) -> Vec<u8> {
    let png = face_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-emission" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            },
            "emissiveFactor": [0.0, 0.0, 0.0]
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 6, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm"]);
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Emission" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] },
                        "happy": {
                            "materialColorBinds": [{
                                "material": 0,
                                "type": "emissionColor",
                                "targetValue": [0.95, 0.42, 0.18]
                            }]
                        }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Emission" },
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] },
                        {
                            "name": "happy",
                            "presetName": "joy",
                            "binds": [],
                            "materialValues": [{
                                "materialName": "FaceMat",
                                "propertyName": "_EmissionColor",
                                "targetValue": [0.95, 0.42, 0.18, 1.0]
                            }]
                        }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn shade_glb(vrm1: bool) -> Vec<u8> {
    let png = face_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-shade" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 6, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm"]);
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Shade" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] },
                        "happy": {
                            "materialColorBinds": [{
                                "material": 0,
                                "type": "shadeColor",
                                "targetValue": [0.12, 0.28, 0.95]
                            }]
                        }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Shade" },
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] },
                        {
                            "name": "happy",
                            "presetName": "joy",
                            "binds": [],
                            "materialValues": [{
                                "materialName": "FaceMat",
                                "propertyName": "_ShadeColor",
                                "targetValue": [0.12, 0.28, 0.95, 1.0]
                            }]
                        }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn rim_glb(vrm1: bool) -> Vec<u8> {
    let png = face_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    // Grazing normals keep the fresnel rim visible on this camera-facing quad.
    let normals = [
        [-0.82, 0.18, 0.54],
        [0.82, 0.18, 0.54],
        [-0.82, -0.18, 0.54],
        [0.82, -0.18, 0.54],
    ];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-rim" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 6, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm"]);
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Rim" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] },
                        "happy": {
                            "materialColorBinds": [{
                                "material": 0,
                                "type": "rimColor",
                                "targetValue": [0.18, 0.92, 0.86]
                            }]
                        }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Rim" },
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] },
                        {
                            "name": "happy",
                            "presetName": "joy",
                            "binds": [],
                            "materialValues": [{
                                "materialName": "FaceMat",
                                "propertyName": "_RimColor",
                                "targetValue": [0.18, 0.92, 0.86, 1.0]
                            }]
                        }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn matcap_glb(vrm1: bool) -> Vec<u8> {
    let png = face_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    // Camera-facing normals keep the sphere matcap sample bright on this quad.
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-matcap" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 6, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm"]);
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Matcap" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] },
                        "happy": {
                            "materialColorBinds": [{
                                "material": 0,
                                "type": "matcapColor",
                                "targetValue": [0.18, 0.92, 0.86]
                            }]
                        }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Matcap" },
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] },
                        {
                            "name": "happy",
                            "presetName": "joy",
                            "binds": [],
                            "materialValues": [{
                                "materialName": "FaceMat",
                                "propertyName": "_MatCapColor",
                                "targetValue": [0.18, 0.92, 0.86, 1.0]
                            }]
                        }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn outline_glb(vrm1: bool) -> Vec<u8> {
    let png = face_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-outline" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 6, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm"]);
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Outline" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] },
                        "happy": {
                            "materialColorBinds": [{
                                "material": 0,
                                "type": "outlineColor",
                                "targetValue": [0.18, 0.92, 0.86]
                            }]
                        }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Outline" },
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] },
                        {
                            "name": "happy",
                            "presetName": "joy",
                            "binds": [],
                            "materialValues": [{
                                "materialName": "FaceMat",
                                "propertyName": "_OutlineColor",
                                "targetValue": [0.18, 0.92, 0.86, 1.0]
                            }]
                        }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn outline_width_glb(vrm1: bool, width: f32) -> Vec<u8> {
    let png = face_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-outline-width" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 6, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm", "VRMC_materials_mtoon"]);
        json["materials"][0]["extensions"] = json!({
            "VRMC_materials_mtoon": {
                "specVersion": "1.0",
                "outlineColorFactor": [0.18, 0.92, 0.86],
                "outlineWidthMode": "worldCoordinates",
                "outlineWidthFactor": width
            }
        });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Outline Width" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Outline Width" },
                "materialProperties": [{
                    "name": "FaceMat",
                    "vectorProperties": {
                        "_OutlineColor": [0.18, 0.92, 0.86, 1.0]
                    },
                    "floatProperties": {
                        "_OutlineWidthMode": 1.0,
                        "_OutlineWidth": width * 100.0
                    }
                }],
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] },
                        {
                            "name": "happy",
                            "presetName": "joy",
                            "binds": [],
                            "materialValues": [{
                                "materialName": "FaceMat",
                                "propertyName": "_OutlineWidth",
                                "targetValue": [18.0]
                            }]
                        }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn outline_scaled_max_distance_glb(vrm1: bool, world: bool, max_distance: Option<f32>) -> Vec<u8> {
    let png = face_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-outline-scaled-max-distance" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 6, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm", "VRMC_materials_mtoon"]);
        let mut mtoon = json!({
            "specVersion": "1.0",
            "outlineColorFactor": [0.18, 0.92, 0.86],
            "outlineWidthMode": if world { "worldCoordinates" } else { "screenCoordinates" },
            "outlineWidthFactor": if world { 0.18 } else { 0.04 }
        });
        if let Some(value) = max_distance {
            // VRMC_materials_mtoon 1.0 has no outline scaled max distance field.
            mtoon["outlineScaledMaxDistance"] = json!(value);
        }
        json["materials"][0]["extensions"] = json!({
            "VRMC_materials_mtoon": mtoon
        });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Outline Scaled Max Distance" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        let mut floats = json!({
            "_OutlineWidthMode": if world { 1.0 } else { 2.0 },
            "_OutlineWidth": if world { 18.0 } else { 8.0 }
        });
        if let Some(value) = max_distance {
            floats["_OutlineScaledMaxDistance"] = json!(value);
        }
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Outline Scaled Max Distance" },
                "materialProperties": [{
                    "name": "FaceMat",
                    "vectorProperties": {
                        "_OutlineColor": [0.18, 0.92, 0.86, 1.0]
                    },
                    "floatProperties": floats
                }],
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] },
                        {
                            "name": "happy",
                            "presetName": "joy",
                            "binds": [],
                            "materialValues": [{
                                "materialName": "FaceMat",
                                "propertyName": "_OutlineScaledMaxDistance",
                                "targetValue": [1.0]
                            }]
                        }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn outline_color_mode_glb(vrm1: bool, color_mode: Option<f32>, mix: Option<f32>) -> Vec<u8> {
    let png = face_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-outline-color-mode" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 6, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm", "VRMC_materials_mtoon"]);
        let mut mtoon = json!({
            "specVersion": "1.0",
            "outlineColorFactor": [0.18, 0.92, 0.86],
            "outlineWidthMode": "worldCoordinates",
            "outlineWidthFactor": 0.18
        });
        if let Some(value) = color_mode {
            // VRMC_materials_mtoon 1.0 has no outline color mode field.
            mtoon["outlineColorMode"] = json!(value);
        }
        json["materials"][0]["extensions"] = json!({
            "VRMC_materials_mtoon": mtoon
        });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Outline Color Mode" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        let mut floats = json!({
            "_OutlineWidthMode": 1.0,
            "_OutlineWidth": 18.0
        });
        if let Some(value) = color_mode {
            floats["_OutlineColorMode"] = json!(value);
        }
        if let Some(value) = mix {
            floats["_OutlineLightingMix"] = json!(value);
        }
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Outline Color Mode" },
                "materialProperties": [{
                    "name": "FaceMat",
                    "shader": "VRM/MToon",
                    "floatProperties": floats,
                    "vectorProperties": {
                        "_OutlineColor": [0.18, 0.92, 0.86, 1.0]
                    }
                }],
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] },
                        {
                            "name": "happy",
                            "presetName": "joy",
                            "binds": [],
                            "materialValues": [{
                                "materialName": "FaceMat",
                                "propertyName": "_OutlineColorMode",
                                "targetValue": [1.0]
                            }]
                        }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn cull_mode_glb(vrm1: bool, cull_mode: Option<f32>, double_sided: bool) -> Vec<u8> {
    let png = face_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-cull-mode" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "doubleSided": double_sided,
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 6, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm", "VRMC_materials_mtoon"]);
        let mut mtoon = json!({
            "specVersion": "1.0",
            "outlineColorFactor": [0.18, 0.92, 0.86],
            "outlineWidthMode": "worldCoordinates",
            "outlineWidthFactor": 0.18
        });
        if let Some(value) = cull_mode {
            // VRMC_materials_mtoon 1.0 has no cull mode field.
            mtoon["cullMode"] = json!(value);
        }
        json["materials"][0]["extensions"] = json!({
            "VRMC_materials_mtoon": mtoon
        });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Cull Mode" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        let mut floats = json!({
            "_OutlineWidthMode": 1.0,
            "_OutlineWidth": 18.0
        });
        if let Some(value) = cull_mode {
            floats["_CullMode"] = json!(value);
        }
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Cull Mode" },
                "materialProperties": [{
                    "name": "FaceMat",
                    "shader": "VRM/MToon",
                    "floatProperties": floats,
                    "vectorProperties": {
                        "_OutlineColor": [0.18, 0.92, 0.86, 1.0]
                    }
                }],
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] },
                        {
                            "name": "happy",
                            "presetName": "joy",
                            "binds": [],
                            "materialValues": [{
                                "materialName": "FaceMat",
                                "propertyName": "_CullMode",
                                "targetValue": [1.0]
                            }]
                        }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn cutoff_glb(
    vrm1: bool,
    blend_mode: Option<f32>,
    cutoff: Option<f32>,
    mask: bool,
    blend_bind: Option<f32>,
) -> Vec<u8> {
    let png = cutoff_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-cutoff" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 6, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if mask {
        json["materials"][0]["alphaMode"] = json!("MASK");
        json["materials"][0]["alphaCutoff"] = json!(cutoff.unwrap_or(0.5));
    }
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm", "VRMC_materials_mtoon"]);
        let mut mtoon = json!({
            "specVersion": "1.0",
            "outlineColorFactor": [0.18, 0.92, 0.86],
            "outlineWidthMode": "worldCoordinates",
            "outlineWidthFactor": 0.18
        });
        if let Some(value) = cutoff {
            // VRMC_materials_mtoon 1.0 has no cutoff field.
            mtoon["cutoff"] = json!(value);
        }
        json["materials"][0]["extensions"] = json!({
            "VRMC_materials_mtoon": mtoon
        });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Cutoff" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        let mut floats = json!({
            "_OutlineWidthMode": 1.0,
            "_OutlineWidth": 18.0
        });
        if let Some(value) = blend_mode {
            floats["_BlendMode"] = json!(value);
        }
        if let Some(value) = cutoff {
            floats["_Cutoff"] = json!(value);
        }
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Cutoff" },
                "materialProperties": [{
                    "name": "FaceMat",
                    "shader": "VRM/MToon",
                    "floatProperties": floats,
                    "vectorProperties": {
                        "_OutlineColor": [0.18, 0.92, 0.86, 1.0]
                    }
                }],
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] },
                        {
                            "name": "happy",
                            "presetName": "joy",
                            "binds": [],
                            "materialValues": [{
                                "materialName": "FaceMat",
                                "propertyName": if blend_bind.is_some() { "_BlendMode" } else { "_Cutoff" },
                                "targetValue": [blend_bind.unwrap_or(0.0)]
                            }]
                        }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn blend_glb(vrm1: bool, blend_mode: Option<f32>, blend: bool, zwrite: bool) -> Vec<u8> {
    let front_png = blend_front_png();
    let back_png = blend_back_png();
    let mut bin = Vec::new();
    let front_pos: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.18],
        [0.7, 0.9, 0.18],
        [-0.7, -0.9, 0.18],
        [0.7, -0.9, 0.18],
    ];
    let back_pos: [[f32; 3]; 4] = [
        [-0.85, 0.95, 0.0],
        [0.85, 0.95, 0.0],
        [-0.85, -0.95, 0.0],
        [0.85, -0.95, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let front_pos_offset = push_f32s(&mut bin, front_pos.iter().flatten().copied());
    let back_pos_offset = push_f32s(&mut bin, back_pos.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let front_png_offset = bin.len();
    bin.extend_from_slice(&front_png);
    pad4(&mut bin);
    let back_png_offset = bin.len();
    bin.extend_from_slice(&back_png);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-blend" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1, 2] },
            { "mesh": 0, "name": "Face" },
            { "mesh": 1, "name": "Back" }
        ],
        "meshes": [
            {
                "name": "Face",
                "weights": [0.0, 0.0],
                "extras": { "targetNames": ["A", "Blink_L"] },
                "primitives": [{
                    "attributes": { "POSITION": 0, "NORMAL": 2, "TEXCOORD_0": 3 },
                    "indices": 4,
                    "material": 0,
                    "targets": [{ "POSITION": 5 }, { "POSITION": 6 }]
                }]
            },
            {
                "name": "Back",
                "primitives": [{
                    "attributes": { "POSITION": 1, "NORMAL": 2, "TEXCOORD_0": 3 },
                    "indices": 4,
                    "material": 1
                }]
            }
        ],
        "materials": [
            {
                "name": "FaceMat",
                "pbrMetallicRoughness": {
                    "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                    "baseColorTexture": { "index": 0 },
                    "metallicFactor": 0.0,
                    "roughnessFactor": 1.0
                }
            },
            {
                "name": "BackMat",
                "pbrMetallicRoughness": {
                    "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                    "baseColorTexture": { "index": 1 },
                    "metallicFactor": 0.0,
                    "roughnessFactor": 1.0
                }
            }
        ],
        "textures": [{ "source": 0 }, { "source": 1 }],
        "images": [
            { "bufferView": 7, "mimeType": "image/png" },
            { "bufferView": 8, "mimeType": "image/png" }
        ],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.18], "max": [0.7, 0.9, 0.18] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.85, -0.95, 0.0], "max": [0.85, 0.95, 0.0] },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 3, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 4, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 6, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": front_pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": back_pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": front_png_offset, "byteLength": front_png.len() },
            { "buffer": 0, "byteOffset": back_png_offset, "byteLength": back_png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if blend {
        json["materials"][0]["alphaMode"] = json!("BLEND");
    }
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm", "VRMC_materials_mtoon"]);
        let mut face_mtoon = json!({
            "specVersion": "1.0"
        });
        if let Some(value) = blend_mode {
            // VRMC_materials_mtoon 1.0 has no blendMode field.
            face_mtoon["blendMode"] = json!(value);
        }
        if zwrite {
            face_mtoon["transparentWithZWrite"] = json!(true);
        }
        json["materials"][0]["extensions"] = json!({
            "VRMC_materials_mtoon": face_mtoon
        });
        json["materials"][1]["extensions"] = json!({
            "VRMC_materials_mtoon": { "specVersion": "1.0" }
        });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Blend" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        let mut face_floats = json!({});
        if let Some(value) = blend_mode {
            face_floats["_BlendMode"] = json!(value);
        }
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Blend" },
                "materialProperties": [
                    {
                        "name": "FaceMat",
                        "shader": "VRM/MToon",
                        "floatProperties": face_floats
                    },
                    {
                        "name": "BackMat",
                        "shader": "VRM/MToon",
                        "floatProperties": { "_BlendMode": 0.0 }
                    }
                ],
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] },
                        {
                            "name": "happy",
                            "presetName": "joy",
                            "binds": [],
                            "materialValues": [{
                                "materialName": "FaceMat",
                                "propertyName": "_BlendMode",
                                "targetValue": [2.0]
                            }]
                        }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn render_queue_glb(
    vrm1: bool,
    face_queue: Option<i32>,
    leftover: bool,
    back_offset: Option<i32>,
) -> Vec<u8> {
    let front_png = blend_front_png();
    let back_png = render_queue_back_png();
    let mut bin = Vec::new();
    let front_pos: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.18],
        [0.7, 0.9, 0.18],
        [-0.7, -0.9, 0.18],
        [0.7, -0.9, 0.18],
    ];
    let back_pos: [[f32; 3]; 4] = [
        [-0.85, 0.95, 0.0],
        [0.85, 0.95, 0.0],
        [-0.85, -0.95, 0.0],
        [0.85, -0.95, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let front_pos_offset = push_f32s(&mut bin, front_pos.iter().flatten().copied());
    let back_pos_offset = push_f32s(&mut bin, back_pos.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let front_png_offset = bin.len();
    bin.extend_from_slice(&front_png);
    pad4(&mut bin);
    let back_png_offset = bin.len();
    bin.extend_from_slice(&back_png);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-render-queue" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1, 2] },
            { "mesh": 0, "name": "Face" },
            { "mesh": 1, "name": "Back" }
        ],
        "meshes": [
            {
                "name": "Face",
                "weights": [0.0, 0.0],
                "extras": { "targetNames": ["A", "Blink_L"] },
                "primitives": [{
                    "attributes": { "POSITION": 0, "NORMAL": 2, "TEXCOORD_0": 3 },
                    "indices": 4,
                    "material": 0,
                    "targets": [{ "POSITION": 5 }, { "POSITION": 6 }]
                }]
            },
            {
                "name": "Back",
                "primitives": [{
                    "attributes": { "POSITION": 1, "NORMAL": 2, "TEXCOORD_0": 3 },
                    "indices": 4,
                    "material": 1
                }]
            }
        ],
        "materials": [
            {
                "name": "FaceMat",
                "alphaMode": "BLEND",
                "pbrMetallicRoughness": {
                    "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                    "baseColorTexture": { "index": 0 },
                    "metallicFactor": 0.0,
                    "roughnessFactor": 1.0
                }
            },
            {
                "name": "BackMat",
                "alphaMode": "BLEND",
                "pbrMetallicRoughness": {
                    "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                    "baseColorTexture": { "index": 1 },
                    "metallicFactor": 0.0,
                    "roughnessFactor": 1.0
                }
            }
        ],
        "textures": [{ "source": 0 }, { "source": 1 }],
        "images": [
            { "bufferView": 7, "mimeType": "image/png" },
            { "bufferView": 8, "mimeType": "image/png" }
        ],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.18], "max": [0.7, 0.9, 0.18] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.85, -0.95, 0.0], "max": [0.85, 0.95, 0.0] },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 3, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 4, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 6, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": front_pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": back_pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": front_png_offset, "byteLength": front_png.len() },
            { "buffer": 0, "byteOffset": back_png_offset, "byteLength": back_png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm", "VRMC_materials_mtoon"]);
        let mut face_mtoon = json!({
            "specVersion": "1.0"
        });
        if leftover {
            // VRMC_materials_mtoon 1.0 has no renderQueue field.
            face_mtoon["renderQueue"] = json!(3001);
        }
        if let Some(value) = face_queue {
            face_mtoon["renderQueueOffsetNumber"] = json!(value);
        }
        json["materials"][0]["extensions"] = json!({
            "VRMC_materials_mtoon": face_mtoon
        });
        let mut back_mtoon = json!({
            "specVersion": "1.0"
        });
        if let Some(value) = back_offset {
            back_mtoon["renderQueueOffsetNumber"] = json!(value);
        }
        json["materials"][1]["extensions"] = json!({
            "VRMC_materials_mtoon": back_mtoon
        });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Render Queue" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        let mut face_mat = json!({
            "name": "FaceMat",
            "shader": "VRM/MToon",
            "floatProperties": { "_BlendMode": 2.0 }
        });
        if let Some(value) = face_queue {
            face_mat["renderQueue"] = json!(value);
        }
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Render Queue" },
                "materialProperties": [
                    face_mat,
                    {
                        "name": "BackMat",
                        "shader": "VRM/MToon",
                        "renderQueue": 3000,
                        "floatProperties": { "_BlendMode": 2.0 }
                    }
                ],
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn cutoff_shadow_glb(vrm1: bool, cutout: bool, mask: bool) -> Vec<u8> {
    let receiver_png = face_png();
    let occluder_png = cutoff_clear_png();
    let mut bin = Vec::new();
    // Receiver sits on z=0. The occluder is closer to the light, so a solid
    // caster darkens a visible part of the receiver.
    let receiver_pos: [[f32; 3]; 4] = [
        [-0.85, 0.95, 0.0],
        [0.85, 0.95, 0.0],
        [-0.85, -0.95, 0.0],
        [0.85, -0.95, 0.0],
    ];
    let occluder_pos: [[f32; 3]; 4] = [
        [-0.22, 0.22, 0.42],
        [0.22, 0.22, 0.42],
        [-0.22, -0.22, 0.42],
        [0.22, -0.22, 0.42],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let recv_pos = push_f32s(&mut bin, receiver_pos.iter().flatten().copied());
    let occ_pos = push_f32s(&mut bin, occluder_pos.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let receiver_png_offset = bin.len();
    bin.extend_from_slice(&receiver_png);
    pad4(&mut bin);
    let occluder_png_offset = bin.len();
    bin.extend_from_slice(&occluder_png);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-cutoff-shadow" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [
                {
                    "attributes": { "POSITION": 0, "NORMAL": 2, "TEXCOORD_0": 3 },
                    "indices": 4,
                    "material": 0,
                    "targets": [{ "POSITION": 5 }, { "POSITION": 6 }]
                },
                {
                    "attributes": { "POSITION": 1, "NORMAL": 2, "TEXCOORD_0": 3 },
                    "indices": 4,
                    "material": 1
                }
            ]
        }],
        "materials": [
            {
                "name": "FaceMat",
                "pbrMetallicRoughness": {
                    "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                    "baseColorTexture": { "index": 0 },
                    "metallicFactor": 0.0,
                    "roughnessFactor": 1.0
                }
            },
            {
                "name": "OccluderMat",
                "pbrMetallicRoughness": {
                    "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                    "baseColorTexture": { "index": 1 },
                    "metallicFactor": 0.0,
                    "roughnessFactor": 1.0
                }
            }
        ],
        "textures": [{ "source": 0 }, { "source": 1 }],
        "images": [
            { "bufferView": 7, "mimeType": "image/png" },
            { "bufferView": 8, "mimeType": "image/png" }
        ],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.85, -0.95, 0.0], "max": [0.85, 0.95, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.22, -0.22, 0.42], "max": [0.22, 0.22, 0.42] },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 3, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 4, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 6, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": recv_pos, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": occ_pos, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": receiver_png_offset, "byteLength": receiver_png.len() },
            { "buffer": 0, "byteOffset": occluder_png_offset, "byteLength": occluder_png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if mask {
        json["materials"][1]["alphaMode"] = json!("MASK");
        json["materials"][1]["alphaCutoff"] = json!(0.5);
    }
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm", "VRMC_materials_mtoon"]);
        json["materials"][0]["extensions"] = json!({
            "VRMC_materials_mtoon": {
                "specVersion": "1.0",
                "outlineWidthMode": "none",
                "outlineWidthFactor": 0.0
            }
        });
        json["materials"][1]["extensions"] = json!({
            "VRMC_materials_mtoon": {
                "specVersion": "1.0",
                "outlineWidthMode": "none",
                "outlineWidthFactor": 0.0
            }
        });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Cutoff Shadow" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        let mut occluder_floats = json!({
            "_OutlineWidthMode": 0.0,
            "_OutlineWidth": 0.0,
            "_ReceiveShadowRate": 1.0
        });
        if cutout {
            occluder_floats["_BlendMode"] = json!(1.0);
            occluder_floats["_Cutoff"] = json!(0.5);
        }
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Cutoff Shadow" },
                "materialProperties": [
                    {
                        "name": "FaceMat",
                        "shader": "VRM/MToon",
                        "floatProperties": {
                            "_OutlineWidthMode": 0.0,
                            "_OutlineWidth": 0.0,
                            "_ReceiveShadowRate": 1.0
                        },
                        "vectorProperties": {
                            "_ShadeColor": [0.18, 0.22, 0.55, 1.0]
                        }
                    },
                    {
                        "name": "OccluderMat",
                        "shader": "VRM/MToon",
                        "floatProperties": occluder_floats,
                        "vectorProperties": {
                            "_ShadeColor": [0.18, 0.22, 0.55, 1.0]
                        }
                    }
                ],
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn blend_shadow_glb(blend_mode: f32) -> Vec<u8> {
    let receiver_png = face_png();
    let occluder_png = blend_front_png();
    let mut bin = Vec::new();
    let receiver_pos: [[f32; 3]; 4] = [
        [-0.85, 0.95, 0.0],
        [0.85, 0.95, 0.0],
        [-0.85, -0.95, 0.0],
        [0.85, -0.95, 0.0],
    ];
    let occluder_pos: [[f32; 3]; 4] = [
        [-0.22, 0.22, 0.42],
        [0.22, 0.22, 0.42],
        [-0.22, -0.22, 0.42],
        [0.22, -0.22, 0.42],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let recv_pos = push_f32s(&mut bin, receiver_pos.iter().flatten().copied());
    let occ_pos = push_f32s(&mut bin, occluder_pos.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let receiver_png_offset = bin.len();
    bin.extend_from_slice(&receiver_png);
    pad4(&mut bin);
    let occluder_png_offset = bin.len();
    bin.extend_from_slice(&occluder_png);
    pad4(&mut bin);

    let json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-blend-shadow" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [
                {
                    "attributes": { "POSITION": 0, "NORMAL": 2, "TEXCOORD_0": 3 },
                    "indices": 4,
                    "material": 0,
                    "targets": [{ "POSITION": 5 }, { "POSITION": 6 }]
                },
                {
                    "attributes": { "POSITION": 1, "NORMAL": 2, "TEXCOORD_0": 3 },
                    "indices": 4,
                    "material": 1
                }
            ]
        }],
        "materials": [
            {
                "name": "FaceMat",
                "pbrMetallicRoughness": {
                    "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                    "baseColorTexture": { "index": 0 },
                    "metallicFactor": 0.0,
                    "roughnessFactor": 1.0
                }
            },
            {
                "name": "OccluderMat",
                "pbrMetallicRoughness": {
                    "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                    "baseColorTexture": { "index": 1 },
                    "metallicFactor": 0.0,
                    "roughnessFactor": 1.0
                }
            }
        ],
        "textures": [{ "source": 0 }, { "source": 1 }],
        "images": [
            { "bufferView": 7, "mimeType": "image/png" },
            { "bufferView": 8, "mimeType": "image/png" }
        ],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.85, -0.95, 0.0], "max": [0.85, 0.95, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.22, -0.22, 0.42], "max": [0.22, 0.22, 0.42] },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 3, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 4, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 6, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": recv_pos, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": occ_pos, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": receiver_png_offset, "byteLength": receiver_png.len() },
            { "buffer": 0, "byteOffset": occluder_png_offset, "byteLength": occluder_png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }],
        "extensionsUsed": ["VRM"],
        "extensions": {
            "VRM": {
                "meta": { "title": "Demo Textured VRM Blend Shadow" },
                "materialProperties": [
                    {
                        "name": "FaceMat",
                        "shader": "VRM/MToon",
                        "floatProperties": {
                            "_OutlineWidthMode": 0.0,
                            "_OutlineWidth": 0.0,
                            "_ReceiveShadowRate": 1.0
                        },
                        "vectorProperties": {
                            "_ShadeColor": [0.18, 0.22, 0.55, 1.0]
                        }
                    },
                    {
                        "name": "OccluderMat",
                        "shader": "VRM/MToon",
                        "floatProperties": {
                            "_OutlineWidthMode": 0.0,
                            "_OutlineWidth": 0.0,
                            "_BlendMode": blend_mode,
                            "_ReceiveShadowRate": 1.0
                        },
                        "vectorProperties": {
                            "_ShadeColor": [0.18, 0.22, 0.55, 1.0]
                        }
                    }
                ],
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] }
                    ]
                }
            }
        }
    });
    pack_glb(&json.to_string(), &bin)
}

fn outline_width_multiply_glb(vrm1: bool, green: u8) -> Vec<u8> {
    let png = face_png();
    let multiply = outline_width_multiply_png(green);
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);
    let multiply_offset = bin.len();
    bin.extend_from_slice(&multiply);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-outline-width-multiply" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }, { "source": 1 }],
        "images": [
            { "bufferView": 6, "mimeType": "image/png" },
            { "bufferView": 7, "mimeType": "image/png" }
        ],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() },
            { "buffer": 0, "byteOffset": multiply_offset, "byteLength": multiply.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm", "VRMC_materials_mtoon"]);
        json["materials"][0]["extensions"] = json!({
            "VRMC_materials_mtoon": {
                "specVersion": "1.0",
                "outlineColorFactor": [0.18, 0.92, 0.86],
                "outlineWidthMode": "worldCoordinates",
                "outlineWidthFactor": 0.18,
                "outlineWidthMultiplyTexture": { "index": 1 }
            }
        });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Outline Width Multiply" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Outline Width Multiply" },
                "materialProperties": [{
                    "name": "FaceMat",
                    "vectorProperties": {
                        "_OutlineColor": [0.18, 0.92, 0.86, 1.0]
                    },
                    "floatProperties": {
                        "_OutlineWidthMode": 1.0,
                        "_OutlineWidth": 18.0
                    },
                    "textureProperties": {
                        "_OutlineWidthTexture": 1
                    }
                }],
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn outline_width_multiply_png(green: u8) -> Vec<u8> {
    let image = RgbaImage::from_pixel(64, 64, Rgba([0, green, 0, 255]));
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("encode outline width multiply png");
    png
}

fn shading_glb(vrm1: bool, shift: Option<f32>, toony: Option<f32>) -> Vec<u8> {
    let png = face_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-shading" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 6, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm", "VRMC_materials_mtoon"]);
        let mut mtoon = json!({
            "specVersion": "1.0",
            "shadeColorFactor": [0.18, 0.22, 0.55]
        });
        if let Some(shift) = shift {
            mtoon["shadingShiftFactor"] = json!(shift);
        }
        if let Some(toony) = toony {
            mtoon["shadingToonyFactor"] = json!(toony);
        }
        json["materials"][0]["extensions"] = json!({
            "VRMC_materials_mtoon": mtoon
        });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Shading" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        let mut floats = json!({});
        if let Some(shift) = shift {
            floats["_ShadeShift"] = json!(shift);
        }
        if let Some(toony) = toony {
            floats["_ShadeToony"] = json!(toony);
        }
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Shading" },
                "materialProperties": [{
                    "name": "FaceMat",
                    "shader": "VRM/MToon",
                    "floatProperties": floats,
                    "vectorProperties": {
                        "_ShadeColor": [0.18, 0.22, 0.55, 1.0]
                    }
                }],
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] },
                        {
                            "name": "happy",
                            "presetName": "joy",
                            "binds": [],
                            "materialValues": [
                                {
                                    "materialName": "FaceMat",
                                    "propertyName": "_ShadeShift",
                                    "targetValue": [0.8]
                                },
                                {
                                    "materialName": "FaceMat",
                                    "propertyName": "_ShadeToony",
                                    "targetValue": [0.0]
                                }
                            ]
                        }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn shading_shift_texture_glb(vrm1: bool, value: u8) -> Vec<u8> {
    let png = face_png();
    let shift = shading_shift_png(value);
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);
    let shift_offset = bin.len();
    bin.extend_from_slice(&shift);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-shading-shift-texture" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }, { "source": 1 }],
        "images": [
            { "bufferView": 6, "mimeType": "image/png" },
            { "bufferView": 7, "mimeType": "image/png" }
        ],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() },
            { "buffer": 0, "byteOffset": shift_offset, "byteLength": shift.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm", "VRMC_materials_mtoon"]);
        json["materials"][0]["extensions"] = json!({
            "VRMC_materials_mtoon": {
                "specVersion": "1.0",
                "shadeColorFactor": [0.18, 0.22, 0.55],
                "shadingShiftFactor": -0.9,
                "shadingToonyFactor": 0.9,
                "shadingShiftTexture": { "index": 1, "scale": 1.0 }
            }
        });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Shading Shift Texture" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Shading Shift Texture" },
                "materialProperties": [{
                    "name": "FaceMat",
                    "shader": "VRM/MToon",
                    "floatProperties": {
                        "_ShadeShift": -0.5,
                        "_ShadeToony": 0.0,
                        "_ShadingGradeRate": 1.0
                    },
                    "vectorProperties": {
                        "_ShadeColor": [0.18, 0.22, 0.55, 1.0]
                    },
                    "textureProperties": {
                        "_ShadingGradeTexture": 1
                    }
                }],
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn shading_shift_png(value: u8) -> Vec<u8> {
    let image = RgbaImage::from_pixel(64, 64, Rgba([value, 0, 0, 255]));
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("encode shading shift png");
    png
}

fn shade_multiply_glb(vrm1: bool, value: u8) -> Vec<u8> {
    let png = face_png();
    let multiply = shade_multiply_png(value);
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);
    let multiply_offset = bin.len();
    bin.extend_from_slice(&multiply);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-shade-multiply" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }, { "source": 1 }],
        "images": [
            { "bufferView": 6, "mimeType": "image/png" },
            { "bufferView": 7, "mimeType": "image/png" }
        ],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() },
            { "buffer": 0, "byteOffset": multiply_offset, "byteLength": multiply.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm", "VRMC_materials_mtoon"]);
        json["materials"][0]["extensions"] = json!({
            "VRMC_materials_mtoon": {
                "specVersion": "1.0",
                "shadeColorFactor": [0.42, 0.28, 0.22],
                "shadeMultiplyTexture": { "index": 1 }
            }
        });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Shade Multiply" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Shade Multiply" },
                "materialProperties": [{
                    "name": "FaceMat",
                    "vectorProperties": {
                        "_ShadeColor": [0.42, 0.28, 0.22, 1.0]
                    },
                    "textureProperties": {
                        "_ShadeTexture": 1
                    }
                }],
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn shade_multiply_png(value: u8) -> Vec<u8> {
    let image = RgbaImage::from_pixel(64, 64, Rgba([value, value, value, 255]));
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("encode shade multiply png");
    png
}

fn rim_multiply_glb(vrm1: bool, value: u8) -> Vec<u8> {
    let png = face_png();
    let multiply = rim_multiply_png(value);
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    // Grazing normals keep the fresnel rim visible on this camera-facing quad.
    let normals = [
        [-0.82, 0.18, 0.54],
        [0.82, 0.18, 0.54],
        [-0.82, -0.18, 0.54],
        [0.82, -0.18, 0.54],
    ];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);
    let multiply_offset = bin.len();
    bin.extend_from_slice(&multiply);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-rim-multiply" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }, { "source": 1 }],
        "images": [
            { "bufferView": 6, "mimeType": "image/png" },
            { "bufferView": 7, "mimeType": "image/png" }
        ],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() },
            { "buffer": 0, "byteOffset": multiply_offset, "byteLength": multiply.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm", "VRMC_materials_mtoon"]);
        json["materials"][0]["extensions"] = json!({
            "VRMC_materials_mtoon": {
                "specVersion": "1.0",
                "parametricRimColorFactor": [0.18, 0.92, 0.86],
                "rimMultiplyTexture": { "index": 1 }
            }
        });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Rim Multiply" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Rim Multiply" },
                "materialProperties": [{
                    "name": "FaceMat",
                    "vectorProperties": {
                        "_RimColor": [0.18, 0.92, 0.86, 1.0]
                    },
                    "textureProperties": {
                        "_RimTexture": 1
                    }
                }],
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn rim_multiply_png(value: u8) -> Vec<u8> {
    let image = RgbaImage::from_pixel(64, 64, Rgba([value, value, value, 255]));
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("encode rim multiply png");
    png
}

fn matcap_texture_glb(vrm1: bool, value: u8) -> Vec<u8> {
    let png = face_png();
    let matcap = matcap_texture_png(value);
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    // Camera-facing normals keep the sphere matcap sample near the texture center.
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);
    let matcap_offset = bin.len();
    bin.extend_from_slice(&matcap);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-matcap-texture" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }, { "source": 1 }],
        "images": [
            { "bufferView": 6, "mimeType": "image/png" },
            { "bufferView": 7, "mimeType": "image/png" }
        ],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() },
            { "buffer": 0, "byteOffset": matcap_offset, "byteLength": matcap.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm", "VRMC_materials_mtoon"]);
        json["materials"][0]["extensions"] = json!({
            "VRMC_materials_mtoon": {
                "specVersion": "1.0",
                "matcapFactor": [0.18, 0.92, 0.86],
                "matcapTexture": { "index": 1 }
            }
        });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Matcap Texture" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Matcap Texture" },
                "materialProperties": [{
                    "name": "FaceMat",
                    "vectorProperties": {
                        "_MatCapColor": [0.18, 0.92, 0.86, 1.0]
                    },
                    "textureProperties": {
                        "_SphereAdd": 1
                    }
                }],
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn matcap_texture_png(value: u8) -> Vec<u8> {
    let image = RgbaImage::from_pixel(64, 64, Rgba([value, value, value, 255]));
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("encode matcap texture png");
    png
}

fn emission_multiply_glb(vrm1: bool, value: u8) -> Vec<u8> {
    let png = face_png();
    let multiply = emission_multiply_png(value);
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);
    let multiply_offset = bin.len();
    bin.extend_from_slice(&multiply);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-emission-multiply" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            },
            "emissiveFactor": [0.95, 0.42, 0.18],
            "emissiveTexture": { "index": 1 }
        }],
        "textures": [{ "source": 0 }, { "source": 1 }],
        "images": [
            { "bufferView": 6, "mimeType": "image/png" },
            { "bufferView": 7, "mimeType": "image/png" }
        ],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() },
            { "buffer": 0, "byteOffset": multiply_offset, "byteLength": multiply.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm", "VRMC_materials_mtoon"]);
        json["materials"][0]["extensions"] = json!({
            "VRMC_materials_mtoon": {
                "specVersion": "1.0"
            }
        });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Emission Multiply" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Emission Multiply" },
                "materialProperties": [{
                    "name": "FaceMat",
                    "vectorProperties": {
                        "_EmissionColor": [0.95, 0.42, 0.18, 1.0]
                    },
                    "textureProperties": {
                        "_EmissionMap": 1
                    }
                }],
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn emission_multiply_png(value: u8) -> Vec<u8> {
    let image = RgbaImage::from_pixel(64, 64, Rgba([value, value, value, 255]));
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("encode emission multiply png");
    png
}

#[derive(Clone, Copy)]
enum UvAnimKind {
    ScrollX,
    ScrollY,
    Rotation,
}

fn uv_animation_glb(vrm1: bool, mask: Option<u8>, kind: UvAnimKind) -> Vec<u8> {
    let png = match kind {
        UvAnimKind::ScrollY => uv_animation_y_png(),
        UvAnimKind::ScrollX | UvAnimKind::Rotation => uv_animation_png(),
    };
    let mask_png = mask.map(uv_animation_mask_png);
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);
    let mask_offset = mask_png.as_ref().map(|bytes| {
        let offset = bin.len();
        bin.extend_from_slice(bytes);
        pad4(&mut bin);
        offset
    });

    let mut textures = vec![json!({ "source": 0 })];
    let mut images = vec![json!({ "bufferView": 6, "mimeType": "image/png" })];
    let mut buffer_views = vec![
        json!({ "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 }),
        json!({ "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 }),
        json!({ "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 }),
        json!({ "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 }),
        json!({ "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 }),
        json!({ "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 }),
        json!({ "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }),
    ];
    if let (Some(bytes), Some(offset)) = (mask_png.as_ref(), mask_offset) {
        textures.push(json!({ "source": 1 }));
        images.push(json!({ "bufferView": 7, "mimeType": "image/png" }));
        buffer_views.push(json!({ "buffer": 0, "byteOffset": offset, "byteLength": bytes.len() }));
    }

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-uv-animation" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": textures,
        "images": images,
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": buffer_views,
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm", "VRMC_materials_mtoon"]);
        let mut mtoon = json!({
            "specVersion": "1.0"
        });
        match kind {
            UvAnimKind::ScrollX => mtoon["uvAnimationScrollXSpeedFactor"] = json!(1.0),
            UvAnimKind::ScrollY => mtoon["uvAnimationScrollYSpeedFactor"] = json!(1.0),
            UvAnimKind::Rotation => {
                mtoon["uvAnimationRotationSpeedFactor"] = json!(std::f32::consts::FRAC_PI_2)
            }
        }
        if mask.is_some() {
            mtoon["uvAnimationMaskTexture"] = json!({ "index": 1 });
        }
        json["materials"][0]["extensions"] = json!({
            "VRMC_materials_mtoon": mtoon
        });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 UV Animation" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        let mut floats = json!({});
        match kind {
            UvAnimKind::ScrollX => floats["_UvAnimScrollX"] = json!(1.0),
            UvAnimKind::ScrollY => floats["_UvAnimScrollY"] = json!(1.0),
            UvAnimKind::Rotation => floats["_UvAnimRotation"] = json!(0.25),
        }
        let mut material = json!({
            "name": "FaceMat",
            "floatProperties": floats
        });
        if mask.is_some() {
            material["textureProperties"] = json!({
                "_UvAnimMaskTexture": 1
            });
        }
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM UV Animation" },
                "materialProperties": [material],
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn uv_animation_png() -> Vec<u8> {
    let mut image = RgbaImage::from_pixel(64, 64, Rgba([36, 92, 196, 255]));
    for y in 0..64 {
        for x in 0..32 {
            image.put_pixel(x, y, Rgba([214, 72, 64, 255]));
        }
    }
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("encode uv animation png");
    png
}

fn uv_animation_y_png() -> Vec<u8> {
    let mut image = RgbaImage::from_pixel(64, 64, Rgba([36, 92, 196, 255]));
    for y in 0..32 {
        for x in 0..64 {
            image.put_pixel(x, y, Rgba([214, 72, 64, 255]));
        }
    }
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("encode uv animation y png");
    png
}

fn uv_animation_mask_png(value: u8) -> Vec<u8> {
    let image = RgbaImage::from_pixel(64, 64, Rgba([value, value, value, 255]));
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("encode uv animation mask png");
    png
}

fn normal_glb(vrm1: bool) -> Vec<u8> {
    let png = face_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    // Tilt every vertex from camera-facing +Z toward +X so lighting changes
    // without moving the silhouette.
    let morph_a_normals: [[f32; 3]; 4] = [[1.0, 0.0, -1.0]; 4];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a_normals.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-normal" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "NORMAL": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 6, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm"]);
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Normal" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] },
                        "happy": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Normal" },
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] },
                        { "name": "happy", "presetName": "joy", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn binary_glb(vrm1: bool) -> Vec<u8> {
    let png = face_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-binary" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 6, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm"]);
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Binary" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] },
                        "happy": {
                            "isBinary": true,
                            "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }]
                        }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Binary" },
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] },
                        { "name": "happy", "presetName": "joy", "isBinary": true, "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn override_glb() -> Vec<u8> {
    let png = face_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-override" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["mouth_open_shape", "eye_close_l"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 6, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }],
        "extensionsUsed": ["VRMC_vrm"],
        "extensions": {
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Override" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] },
                        "happy": {
                            "overrideBlink": "block",
                            "overrideMouth": "block",
                            "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 0.35 }]
                        }
                    }
                }
            }
        }
    });
    pack_glb(&json.to_string(), &bin)
}

fn uv_png() -> Vec<u8> {
    let mut image = RgbaImage::from_pixel(64, 64, Rgba([48, 168, 196, 255]));
    for y in 0..64 {
        for x in 32..64 {
            image.put_pixel(x, y, Rgba([214, 72, 96, 255]));
        }
    }
    encode_png(&image)
}

fn uv_png_vertical() -> Vec<u8> {
    let mut image = RgbaImage::from_pixel(64, 64, Rgba([48, 168, 196, 255]));
    for y in 32..64 {
        for x in 0..64 {
            image.put_pixel(x, y, Rgba([214, 72, 96, 255]));
        }
    }
    encode_png(&image)
}

fn encode_png(image: &RgbaImage) -> Vec<u8> {
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("encode uv fixture png");
    png
}

fn cutoff_clear_png() -> Vec<u8> {
    let image = RgbaImage::from_pixel(8, 8, Rgba([232, 196, 168, 64]));
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("encode cutoff shadow fixture png");
    png
}

fn blend_front_png() -> Vec<u8> {
    let image = RgbaImage::from_pixel(8, 8, Rgba([232, 196, 168, 128]));
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("encode blend front fixture png");
    png
}

fn blend_back_png() -> Vec<u8> {
    let image = RgbaImage::from_pixel(8, 8, Rgba([36, 168, 92, 255]));
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("encode blend back fixture png");
    png
}

fn render_queue_back_png() -> Vec<u8> {
    let image = RgbaImage::from_pixel(8, 8, Rgba([36, 168, 92, 128]));
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("encode render queue back fixture png");
    png
}

fn cutoff_png() -> Vec<u8> {
    let mut image = RgbaImage::from_pixel(64, 64, Rgba([232, 196, 168, 255]));
    for y in 18..30 {
        for x in 14..26 {
            image.put_pixel(x, y, Rgba([36, 36, 42, 255]));
        }
        for x in 38..50 {
            image.put_pixel(x, y, Rgba([36, 36, 42, 255]));
        }
    }
    for y in 42..52 {
        for x in 22..42 {
            image.put_pixel(x, y, Rgba([176, 72, 78, 255]));
        }
    }
    for y in 0..16 {
        for x in 0..64 {
            image.put_pixel(x, y, Rgba([232, 196, 168, 64]));
        }
    }
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("encode cutoff fixture png");
    png
}

fn face_png() -> Vec<u8> {
    let mut image = RgbaImage::from_pixel(64, 64, Rgba([232, 196, 168, 255]));
    for y in 18..30 {
        for x in 14..26 {
            image.put_pixel(x, y, Rgba([36, 36, 42, 255]));
        }
        for x in 38..50 {
            image.put_pixel(x, y, Rgba([36, 36, 42, 255]));
        }
    }
    for y in 42..52 {
        for x in 22..42 {
            image.put_pixel(x, y, Rgba([176, 72, 78, 255]));
        }
    }
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("encode fixture png");
    png
}

fn push_f32s(bin: &mut Vec<u8>, values: impl IntoIterator<Item = f32>) -> usize {
    pad4(bin);
    let offset = bin.len();
    for value in values {
        bin.extend_from_slice(&value.to_le_bytes());
    }
    offset
}

fn push_u16s(bin: &mut Vec<u8>, values: impl IntoIterator<Item = u16>) -> usize {
    pad4(bin);
    let offset = bin.len();
    for value in values {
        bin.extend_from_slice(&value.to_le_bytes());
    }
    offset
}

fn rim_shape_glb(vrm1: bool, fresnel: Option<f32>, lift: Option<f32>) -> Vec<u8> {
    let png = face_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    // Grazing normals keep the fresnel rim visible on this camera-facing quad.
    let normals = [
        [-0.82, 0.18, 0.54],
        [0.82, 0.18, 0.54],
        [-0.82, -0.18, 0.54],
        [0.82, -0.18, 0.54],
    ];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-rim-shape" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 6, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm", "VRMC_materials_mtoon"]);
        let mut mtoon = json!({
            "specVersion": "1.0",
            "parametricRimColorFactor": [0.18, 0.92, 0.86]
        });
        if let Some(fresnel) = fresnel {
            mtoon["parametricRimFresnelPowerFactor"] = json!(fresnel);
        }
        if let Some(lift) = lift {
            mtoon["parametricRimLiftFactor"] = json!(lift);
        }
        json["materials"][0]["extensions"] = json!({
            "VRMC_materials_mtoon": mtoon
        });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Rim Shape" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        let mut floats = json!({});
        if let Some(fresnel) = fresnel {
            floats["_RimFresnelPower"] = json!(fresnel);
        }
        if let Some(lift) = lift {
            floats["_RimLift"] = json!(lift);
        }
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Rim Shape" },
                "materialProperties": [{
                    "name": "FaceMat",
                    "shader": "VRM/MToon",
                    "floatProperties": floats,
                    "vectorProperties": {
                        "_RimColor": [0.18, 0.92, 0.86, 1.0]
                    }
                }],
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] },
                        {
                            "name": "happy",
                            "presetName": "joy",
                            "binds": [],
                            "materialValues": [
                                {
                                    "materialName": "FaceMat",
                                    "propertyName": "_RimFresnelPower",
                                    "targetValue": [8.0]
                                },
                                {
                                    "materialName": "FaceMat",
                                    "propertyName": "_RimLift",
                                    "targetValue": [0.85]
                                }
                            ]
                        }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn rim_lighting_mix_glb(vrm1: bool, mix: Option<f32>) -> Vec<u8> {
    let png = face_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    // Grazing normals keep the fresnel rim visible on this camera-facing quad.
    let normals = [
        [-0.82, 0.18, 0.54],
        [0.82, 0.18, 0.54],
        [-0.82, -0.18, 0.54],
        [0.82, -0.18, 0.54],
    ];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-rim-lighting-mix" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 6, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm", "VRMC_materials_mtoon"]);
        let mut mtoon = json!({
            "specVersion": "1.0",
            "parametricRimColorFactor": [0.18, 0.92, 0.86]
        });
        if let Some(mix) = mix {
            mtoon["rimLightingMixFactor"] = json!(mix);
        }
        json["materials"][0]["extensions"] = json!({
            "VRMC_materials_mtoon": mtoon
        });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Rim Lighting Mix" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        let mut floats = json!({});
        if let Some(mix) = mix {
            floats["_RimLightingMix"] = json!(mix);
        }
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Rim Lighting Mix" },
                "materialProperties": [{
                    "name": "FaceMat",
                    "shader": "VRM/MToon",
                    "floatProperties": floats,
                    "vectorProperties": {
                        "_RimColor": [0.18, 0.92, 0.86, 1.0]
                    }
                }],
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] },
                        {
                            "name": "happy",
                            "presetName": "joy",
                            "binds": [],
                            "materialValues": [
                                {
                                    "materialName": "FaceMat",
                                    "propertyName": "_RimLightingMix",
                                    "targetValue": [1.0]
                                }
                            ]
                        }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn outline_lighting_mix_glb(vrm1: bool, mix: Option<f32>) -> Vec<u8> {
    let png = face_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-outline-lighting-mix" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 6, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm", "VRMC_materials_mtoon"]);
        let mut mtoon = json!({
            "specVersion": "1.0",
            "outlineColorFactor": [0.18, 0.92, 0.86],
            "outlineWidthMode": "worldCoordinates",
            "outlineWidthFactor": 0.18
        });
        if let Some(mix) = mix {
            mtoon["outlineLightingMixFactor"] = json!(mix);
        }
        json["materials"][0]["extensions"] = json!({
            "VRMC_materials_mtoon": mtoon
        });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Outline Lighting Mix" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        let mut floats = json!({
            "_OutlineWidthMode": 1.0,
            "_OutlineWidth": 18.0
        });
        if let Some(mix) = mix {
            floats["_OutlineLightingMix"] = json!(mix);
        }
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Outline Lighting Mix" },
                "materialProperties": [{
                    "name": "FaceMat",
                    "shader": "VRM/MToon",
                    "floatProperties": floats,
                    "vectorProperties": {
                        "_OutlineColor": [0.18, 0.92, 0.86, 1.0]
                    }
                }],
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] },
                        {
                            "name": "happy",
                            "presetName": "joy",
                            "binds": [],
                            "materialValues": [
                                {
                                    "materialName": "FaceMat",
                                    "propertyName": "_OutlineLightingMix",
                                    "targetValue": [1.0]
                                }
                            ]
                        }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn gi_glb(vrm1: bool, value: Option<f32>) -> Vec<u8> {
    let png = face_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    // Upward normals make raw GI differ from the two-point uniform sample.
    let normals = [[0.0, 1.0, 0.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-gi" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 6, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm", "VRMC_materials_mtoon"]);
        let mut mtoon = json!({
            "specVersion": "1.0"
        });
        if let Some(equalization) = value {
            mtoon["giEqualizationFactor"] = json!(equalization);
        }
        json["materials"][0]["extensions"] = json!({
            "VRMC_materials_mtoon": mtoon
        });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 GI" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        let mut floats = json!({});
        if let Some(intensity) = value {
            floats["_IndirectLightIntensity"] = json!(intensity);
        }
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM GI" },
                "materialProperties": [{
                    "name": "FaceMat",
                    "shader": "VRM/MToon",
                    "floatProperties": floats
                }],
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] },
                        {
                            "name": "happy",
                            "presetName": "joy",
                            "binds": [],
                            "materialValues": [
                                {
                                    "materialName": "FaceMat",
                                    "propertyName": "_IndirectLightIntensity",
                                    "targetValue": [0.0]
                                }
                            ]
                        }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn light_color_attenuation_glb(vrm1: bool, attenuation: Option<f32>) -> Vec<u8> {
    let png = face_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    // Upward normals keep GI on the colored sky sample so attenuation can
    // desaturate it toward the max channel.
    let normals = [[0.0, 1.0, 0.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-light-color-attenuation" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 6, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm", "VRMC_materials_mtoon"]);
        let mut mtoon = json!({
            "specVersion": "1.0",
            "giEqualizationFactor": 0.0
        });
        if let Some(value) = attenuation {
            // VRMC_materials_mtoon 1.0 has no light-color attenuation field.
            // Keep a leftover key so tests can confirm playback ignores it.
            mtoon["lightColorAttenuation"] = json!(value);
        }
        json["materials"][0]["extensions"] = json!({
            "VRMC_materials_mtoon": mtoon
        });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Light Color Attenuation" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        let mut floats = json!({
            "_IndirectLightIntensity": 1.0
        });
        if let Some(value) = attenuation {
            floats["_LightColorAttenuation"] = json!(value);
        }
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Light Color Attenuation" },
                "materialProperties": [{
                    "name": "FaceMat",
                    "shader": "VRM/MToon",
                    "floatProperties": floats
                }],
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] },
                        {
                            "name": "happy",
                            "presetName": "joy",
                            "binds": [],
                            "materialValues": [
                                {
                                    "materialName": "FaceMat",
                                    "propertyName": "_LightColorAttenuation",
                                    "targetValue": [1.0]
                                }
                            ]
                        }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn normal_map_glb(vrm1: bool, scale: Option<f32>) -> Vec<u8> {
    let png = face_png();
    let bump = normal_map_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);
    let bump_offset = bin.len();
    bin.extend_from_slice(&bump);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-normal-map" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }, { "POSITION": 5 }]
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }, { "source": 1 }],
        "images": [
            { "bufferView": 6, "mimeType": "image/png" },
            { "bufferView": 7, "mimeType": "image/png" }
        ],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() },
            { "buffer": 0, "byteOffset": bump_offset, "byteLength": bump.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm", "VRMC_materials_mtoon"]);
        if let Some(normal_scale) = scale {
            json["materials"][0]["normalTexture"] = json!({
                "index": 1,
                "scale": normal_scale
            });
        }
        json["materials"][0]["extensions"] = json!({
            "VRMC_materials_mtoon": { "specVersion": "1.0" }
        });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Normal Map" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        let mut textures = json!({});
        let mut floats = json!({});
        if let Some(normal_scale) = scale {
            textures["_BumpMap"] = json!(1);
            floats["_BumpScale"] = json!(normal_scale);
        }
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Normal Map" },
                "materialProperties": [{
                    "name": "FaceMat",
                    "shader": "VRM/MToon",
                    "floatProperties": floats,
                    "textureProperties": textures
                }],
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] },
                        {
                            "name": "happy",
                            "presetName": "joy",
                            "binds": [],
                            "materialValues": [
                                {
                                    "materialName": "FaceMat",
                                    "propertyName": "_BumpScale",
                                    "targetValue": [0.0]
                                }
                            ]
                        }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn receive_shadow_glb(vrm1: bool, rate: Option<f32>, texture: Option<u8>) -> Vec<u8> {
    let png = face_png();
    let multiply = texture.map(receive_shadow_multiply_png);
    let mut bin = Vec::new();
    // Receiver sits on z=0. The occluder is closer to the light, so its
    // shadow lands on a visible part of the receiver.
    let receiver_pos: [[f32; 3]; 4] = [
        [-0.85, 0.95, 0.0],
        [0.85, 0.95, 0.0],
        [-0.85, -0.95, 0.0],
        [0.85, -0.95, 0.0],
    ];
    let occluder_pos: [[f32; 3]; 4] = [
        [-0.22, 0.22, 0.42],
        [0.22, 0.22, 0.42],
        [-0.22, -0.22, 0.42],
        [0.22, -0.22, 0.42],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];

    let recv_pos = push_f32s(&mut bin, receiver_pos.iter().flatten().copied());
    let occ_pos = push_f32s(&mut bin, occluder_pos.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);
    let multiply_offset = bin.len();
    if let Some(multiply) = &multiply {
        bin.extend_from_slice(multiply);
        pad4(&mut bin);
    }

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-receive-shadow" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [{
            "name": "Face",
            "weights": [0.0, 0.0],
            "extras": { "targetNames": ["A", "Blink_L"] },
            "primitives": [
                {
                    "attributes": { "POSITION": 0, "NORMAL": 2, "TEXCOORD_0": 3 },
                    "indices": 4,
                    "material": 0,
                    "targets": [{ "POSITION": 5 }, { "POSITION": 6 }]
                },
                {
                    "attributes": { "POSITION": 1, "NORMAL": 2, "TEXCOORD_0": 3 },
                    "indices": 4,
                    "material": 0
                }
            ]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 7, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.85, -0.95, 0.0], "max": [0.85, 0.95, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.22, -0.22, 0.42], "max": [0.22, 0.22, 0.42] },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 3, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 4, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 6, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": recv_pos, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": occ_pos, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if let Some(multiply) = &multiply {
        json["textures"] = json!([{ "source": 0 }, { "source": 1 }]);
        json["images"] = json!([
            { "bufferView": 7, "mimeType": "image/png" },
            { "bufferView": 8, "mimeType": "image/png" }
        ]);
        json["bufferViews"]
            .as_array_mut()
            .expect("receive shadow buffer views")
            .push(json!({
                "buffer": 0,
                "byteOffset": multiply_offset,
                "byteLength": multiply.len()
            }));
    }
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm", "VRMC_materials_mtoon"]);
        let mut mtoon = json!({
            "specVersion": "1.0",
            "shadingShiftFactor": 0.0,
            "shadingToonyFactor": 0.9
        });
        if let Some(receive_rate) = rate {
            // VRMC_materials_mtoon 1.0 has no receive-shadow field. Keep a
            // leftover key so tests can confirm playback ignores it.
            mtoon["receiveShadowRate"] = json!(receive_rate);
        }
        if texture.is_some() {
            // VRMC_materials_mtoon 1.0 has no receive-shadow texture. Keep a
            // leftover key so tests can confirm playback ignores it.
            mtoon["receiveShadowTexture"] = json!({ "index": 1 });
        }
        json["materials"][0]["extensions"] = json!({
            "VRMC_materials_mtoon": mtoon
        });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Receive Shadow" },
                "expressions": {
                    "preset": {
                        "aa": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] },
                        "blinkLeft": { "morphTargetBinds": [{ "node": 1, "index": 1, "weight": 1.0 }] }
                    }
                }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        let mut floats = json!({
            "_ShadeShift": 0.0,
            "_ShadeToony": 0.9
        });
        if let Some(receive_rate) = rate {
            floats["_ReceiveShadowRate"] = json!(receive_rate);
        }
        let mut material = json!({
            "name": "FaceMat",
            "shader": "VRM/MToon",
            "floatProperties": floats,
            "vectorProperties": {
                "_ShadeColor": [0.18, 0.22, 0.55, 1.0]
            }
        });
        if texture.is_some() {
            material["textureProperties"] = json!({
                "_ReceiveShadowTexture": 1
            });
        }
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Receive Shadow" },
                "materialProperties": [material],
                "blendShapeMaster": {
                    "blendShapeGroups": [
                        { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                        { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] },
                        {
                            "name": "happy",
                            "presetName": "joy",
                            "binds": [],
                            "materialValues": [
                                {
                                    "materialName": "FaceMat",
                                    "propertyName": "_ReceiveShadowRate",
                                    "targetValue": [0.0]
                                }
                            ]
                        }
                    ]
                }
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn receive_shadow_multiply_png(value: u8) -> Vec<u8> {
    let image = RgbaImage::from_pixel(8, 8, Rgba([value, value, value, 255]));
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("encode receive shadow multiply png");
    png
}

fn normal_map_png() -> Vec<u8> {
    // Tilt toward +X so lambert lighting differs from the camera-facing geometric normal.
    let image = RgbaImage::from_pixel(8, 8, Rgba([229, 128, 204, 255]));
    encode_png(&image)
}

fn first_person_glb(vrm1: bool, face_flag: Option<&str>, leftover: bool) -> Vec<u8> {
    first_person_meshes_glb(vrm1, face_flag, leftover, None, false)
}

fn first_person_auto_glb(vrm1: bool) -> Vec<u8> {
    first_person_meshes_glb(
        vrm1,
        Some(if vrm1 { "auto" } else { "Auto" }),
        false,
        None,
        false,
    )
}

fn first_person_offset_glb(vrm1: bool, offset: Option<[f32; 3]>, leftover: bool) -> Vec<u8> {
    first_person_meshes_glb(
        vrm1,
        Some(if vrm1 { "both" } else { "Both" }),
        false,
        offset,
        leftover,
    )
}

fn first_person_meshes_glb(
    vrm1: bool,
    face_flag: Option<&str>,
    leftover: bool,
    camera_offset: Option<[f32; 3]>,
    leftover_offset: bool,
) -> Vec<u8> {
    let skinned = face_flag
        .map(|flag| flag.eq_ignore_ascii_case("auto") || flag.eq_ignore_ascii_case("both"))
        .unwrap_or(false)
        || camera_offset.is_some()
        || leftover_offset;
    let front_png = if face_flag
        .map(|flag| flag.eq_ignore_ascii_case("both"))
        .unwrap_or(false)
    {
        first_person_offset_face_png()
    } else {
        first_person_face_png()
    };
    let back_png = first_person_back_png();
    let mut bin = Vec::new();
    let face_z = if !vrm1 && skinned { -0.18 } else { 0.18 };
    let front_pos: [[f32; 3]; 4] = [
        [-0.7, 0.9, face_z],
        [0.7, 0.9, face_z],
        [-0.7, -0.9, face_z],
        [0.7, -0.9, face_z],
    ];
    let body_z = if skinned {
        if vrm1 {
            0.16
        } else {
            -0.16
        }
    } else {
        0.0
    };
    let back_pos: [[f32; 3]; 4] = if skinned {
        [
            [-0.85, -0.15, body_z],
            [0.85, -0.15, body_z],
            [-0.85, -1.55, body_z],
            [0.85, -1.55, body_z],
        ]
    } else {
        [
            [-0.85, 0.95, 0.0],
            [0.85, 0.95, 0.0],
            [-0.85, -0.95, 0.0],
            [0.85, -0.95, 0.0],
        ]
    };
    let body_min = if skinned {
        [-0.85, -1.55, body_z]
    } else {
        [-0.85, -0.95, 0.0]
    };
    let body_max = if skinned {
        [0.85, -0.15, body_z]
    } else {
        [0.85, 0.95, 0.0]
    };
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_a: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [-0.08, -0.28, 0.0],
        [0.08, -0.28, 0.0],
    ];
    let morph_blink: [[f32; 3]; 4] = [
        [0.0, -0.18, 0.0],
        [0.0, -0.18, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
    ];
    let face_joints: [[u16; 4]; 4] = [[0, 0, 0, 0]; 4];
    let back_joints: [[u16; 4]; 4] = [[1, 0, 0, 0]; 4];
    let weights: [[f32; 4]; 4] = [[1.0, 0.0, 0.0, 0.0]; 4];
    let inverse_bind: [f32; 32] = [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0,
        0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];

    let front_pos_offset = push_f32s(&mut bin, front_pos.iter().flatten().copied());
    let back_pos_offset = push_f32s(&mut bin, back_pos.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_a_offset = push_f32s(&mut bin, morph_a.iter().flatten().copied());
    let morph_blink_offset = push_f32s(&mut bin, morph_blink.iter().flatten().copied());
    let face_joints_offset = push_u16s(&mut bin, face_joints.iter().flatten().copied());
    let back_joints_offset = push_u16s(&mut bin, back_joints.iter().flatten().copied());
    let weights_offset = push_f32s(&mut bin, weights.iter().flatten().copied());
    let ibm_offset = push_f32s(&mut bin, inverse_bind);
    pad4(&mut bin);
    let front_png_offset = bin.len();
    bin.extend_from_slice(&front_png);
    pad4(&mut bin);
    let back_png_offset = bin.len();
    bin.extend_from_slice(&back_png);
    pad4(&mut bin);

    let mut json = if skinned {
        json!({
            "asset": { "version": "2.0", "generator": "upap-render-fixture-first-person" },
            "scene": 0,
            "scenes": [{ "nodes": [0] }],
            "nodes": [
                { "name": "Root", "children": [1, 2, 3, 4] },
                { "name": "Head" },
                { "name": "Body" },
                { "mesh": 0, "name": "Face", "skin": 0 },
                { "mesh": 1, "name": "Back", "skin": 0 }
            ],
            "meshes": [
                {
                    "name": "Face",
                    "weights": [0.0, 0.0],
                    "extras": { "targetNames": ["A", "Blink_L"] },
                    "primitives": [{
                        "attributes": {
                            "POSITION": 0,
                            "NORMAL": 2,
                            "TEXCOORD_0": 3,
                            "JOINTS_0": 7,
                            "WEIGHTS_0": 9
                        },
                        "indices": 4,
                        "material": 0,
                        "targets": [{ "POSITION": 5 }, { "POSITION": 6 }]
                    }]
                },
                {
                    "name": "Back",
                    "primitives": [{
                        "attributes": {
                            "POSITION": 1,
                            "NORMAL": 2,
                            "TEXCOORD_0": 3,
                            "JOINTS_0": 8,
                            "WEIGHTS_0": 9
                        },
                        "indices": 4,
                        "material": 1
                    }]
                }
            ],
            "skins": [{ "joints": [1, 2], "inverseBindMatrices": 10 }],
            "materials": [
                {
                    "name": "FaceMat",
                    "pbrMetallicRoughness": {
                        "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                        "baseColorTexture": { "index": 0 },
                        "metallicFactor": 0.0,
                        "roughnessFactor": 1.0
                    }
                },
                {
                    "name": "BackMat",
                    "pbrMetallicRoughness": {
                        "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                        "baseColorTexture": { "index": 1 },
                        "metallicFactor": 0.0,
                        "roughnessFactor": 1.0
                    }
                }
            ],
            "textures": [{ "source": 0 }, { "source": 1 }],
            "images": [
                { "bufferView": 11, "mimeType": "image/png" },
                { "bufferView": 12, "mimeType": "image/png" }
            ],
            "accessors": [
                { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, face_z], "max": [0.7, 0.9, face_z] },
                { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3", "min": body_min, "max": body_max },
                { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC3" },
                { "bufferView": 3, "componentType": 5126, "count": 4, "type": "VEC2" },
                { "bufferView": 4, "componentType": 5123, "count": 6, "type": "SCALAR" },
                { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" },
                { "bufferView": 6, "componentType": 5126, "count": 4, "type": "VEC3" },
                { "bufferView": 7, "componentType": 5123, "count": 4, "type": "VEC4" },
                { "bufferView": 8, "componentType": 5123, "count": 4, "type": "VEC4" },
                { "bufferView": 9, "componentType": 5126, "count": 4, "type": "VEC4" },
                { "bufferView": 10, "componentType": 5126, "count": 2, "type": "MAT4" }
            ],
            "bufferViews": [
                { "buffer": 0, "byteOffset": front_pos_offset, "byteLength": 48, "target": 34962 },
                { "buffer": 0, "byteOffset": back_pos_offset, "byteLength": 48, "target": 34962 },
                { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
                { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
                { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
                { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
                { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
                { "buffer": 0, "byteOffset": face_joints_offset, "byteLength": 32, "target": 34962 },
                { "buffer": 0, "byteOffset": back_joints_offset, "byteLength": 32, "target": 34962 },
                { "buffer": 0, "byteOffset": weights_offset, "byteLength": 64, "target": 34962 },
                { "buffer": 0, "byteOffset": ibm_offset, "byteLength": 128 },
                { "buffer": 0, "byteOffset": front_png_offset, "byteLength": front_png.len() },
                { "buffer": 0, "byteOffset": back_png_offset, "byteLength": back_png.len() }
            ],
            "buffers": [{ "byteLength": bin.len() }]
        })
    } else {
        json!({
            "asset": { "version": "2.0", "generator": "upap-render-fixture-first-person" },
            "scene": 0,
            "scenes": [{ "nodes": [0] }],
            "nodes": [
                { "name": "Root", "children": [1, 2] },
                { "mesh": 0, "name": "Face" },
                { "mesh": 1, "name": "Back" }
            ],
            "meshes": [
                {
                    "name": "Face",
                    "weights": [0.0, 0.0],
                    "extras": { "targetNames": ["A", "Blink_L"] },
                    "primitives": [{
                        "attributes": { "POSITION": 0, "NORMAL": 2, "TEXCOORD_0": 3 },
                        "indices": 4,
                        "material": 0,
                        "targets": [{ "POSITION": 5 }, { "POSITION": 6 }]
                    }]
                },
                {
                    "name": "Back",
                    "primitives": [{
                        "attributes": { "POSITION": 1, "NORMAL": 2, "TEXCOORD_0": 3 },
                        "indices": 4,
                        "material": 1
                    }]
                }
            ],
            "materials": [
                {
                    "name": "FaceMat",
                    "pbrMetallicRoughness": {
                        "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                        "baseColorTexture": { "index": 0 },
                        "metallicFactor": 0.0,
                        "roughnessFactor": 1.0
                    }
                },
                {
                    "name": "BackMat",
                    "pbrMetallicRoughness": {
                        "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                        "baseColorTexture": { "index": 1 },
                        "metallicFactor": 0.0,
                        "roughnessFactor": 1.0
                    }
                }
            ],
            "textures": [{ "source": 0 }, { "source": 1 }],
            "images": [
                { "bufferView": 7, "mimeType": "image/png" },
                { "bufferView": 8, "mimeType": "image/png" }
            ],
            "accessors": [
                { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, face_z], "max": [0.7, 0.9, face_z] },
                { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3", "min": body_min, "max": body_max },
                { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC3" },
                { "bufferView": 3, "componentType": 5126, "count": 4, "type": "VEC2" },
                { "bufferView": 4, "componentType": 5123, "count": 6, "type": "SCALAR" },
                { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC3" },
                { "bufferView": 6, "componentType": 5126, "count": 4, "type": "VEC3" }
            ],
            "bufferViews": [
                { "buffer": 0, "byteOffset": front_pos_offset, "byteLength": 48, "target": 34962 },
                { "buffer": 0, "byteOffset": back_pos_offset, "byteLength": 48, "target": 34962 },
                { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
                { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
                { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
                { "buffer": 0, "byteOffset": morph_a_offset, "byteLength": 48 },
                { "buffer": 0, "byteOffset": morph_blink_offset, "byteLength": 48 },
                { "buffer": 0, "byteOffset": front_png_offset, "byteLength": front_png.len() },
                { "buffer": 0, "byteOffset": back_png_offset, "byteLength": back_png.len() }
            ],
            "buffers": [{ "byteLength": bin.len() }]
        })
    };

    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm"]);
        let mut first_person = json!({});
        if leftover {
            first_person["meshAnnotations"] = json!([{
                "node": if skinned { 3 } else { 1 },
                "firstPersonFlag": "ThirdPersonOnly"
            }]);
        } else if let Some(flag) = face_flag {
            first_person["meshAnnotations"] = json!([{
                "node": if skinned { 3 } else { 1 },
                "type": flag
            }]);
        }
        let mut vrm = json!({
            "specVersion": "1.0",
            "meta": { "name": "Demo Textured VRM1 First Person" },
            "expressions": {
                "preset": {
                    "aa": { "morphTargetBinds": [{ "node": if skinned { 3 } else { 1 }, "index": 0, "weight": 1.0 }] },
                    "blinkLeft": { "morphTargetBinds": [{ "node": if skinned { 3 } else { 1 }, "index": 1, "weight": 1.0 }] }
                }
            }
        });
        if skinned {
            vrm["humanoid"] = json!({ "humanBones": { "head": { "node": 1 } } });
        }
        if leftover || face_flag.is_some() || leftover_offset {
            vrm["firstPerson"] = first_person;
        }
        if leftover_offset {
            vrm["firstPerson"]["firstPersonBoneOffset"] = json!({
                "x": 0.45,
                "y": 0.06,
                "z": 0.0
            });
        } else if let Some(offset) = camera_offset {
            vrm["lookAt"] = json!({ "offsetFromHeadBone": offset });
        }
        json["extensions"] = json!({ "VRMC_vrm": vrm });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        let mut first_person = json!({
            "firstPersonBone": if skinned { 1 } else { -1 }
        });
        if let Some(flag) = face_flag {
            first_person["meshAnnotations"] = json!([{
                "mesh": 0,
                "firstPersonFlag": flag
            }]);
        }
        let mut vrm = json!({
            "meta": { "title": "Demo Textured VRM First Person" },
            "blendShapeMaster": {
                "blendShapeGroups": [
                    { "name": "A", "presetName": "a", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] },
                    { "name": "Blink_L", "presetName": "blink_l", "binds": [{ "mesh": 0, "index": 1, "weight": 100 }] }
                ]
            }
        });
        if skinned {
            vrm["humanoid"] = json!({ "humanBones": [{ "bone": "head", "node": 1 }] });
        }
        if face_flag.is_some() || skinned {
            vrm["firstPerson"] = first_person;
        }
        if leftover_offset {
            vrm["lookAt"] = json!({ "offsetFromHeadBone": [0.45, 0.06, 0.0] });
        } else if let Some(offset) = camera_offset {
            vrm["firstPerson"]["firstPersonBoneOffset"] = json!({
                "x": offset[0],
                "y": offset[1],
                "z": offset[2]
            });
        }
        json["extensions"] = json!({ "VRM": vrm });
    }
    pack_glb(&json.to_string(), &bin)
}

fn first_person_offset_face_png() -> Vec<u8> {
    let mut image = RgbaImage::from_pixel(8, 8, Rgba([232, 196, 168, 255]));
    for y in 0..8 {
        for x in 0..8 {
            let color = if x < 4 {
                Rgba([232, 72, 64, 255])
            } else {
                Rgba([64, 96, 232, 255])
            };
            image.put_pixel(x, y, color);
        }
    }
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("encode first person offset fixture png");
    png
}

fn first_person_face_png() -> Vec<u8> {
    let image = RgbaImage::from_pixel(8, 8, Rgba([232, 196, 168, 255]));
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("encode first person face fixture png");
    png
}

fn first_person_back_png() -> Vec<u8> {
    let image = RgbaImage::from_pixel(8, 8, Rgba([36, 168, 92, 255]));
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("encode first person back fixture png");
    png
}

pub fn demo_textured_vrm_spring_glb() -> Vec<u8> {
    spring_glb(false, SpringFixture::Gravity)
}

pub fn demo_textured_vrm_spring_omitted_glb() -> Vec<u8> {
    spring_glb(false, SpringFixture::Omitted)
}

pub fn demo_textured_vrm_spring_collider_glb() -> Vec<u8> {
    spring_glb(false, SpringFixture::Collider)
}

pub fn demo_textured_vrm_spring_center_glb() -> Vec<u8> {
    spring_glb(false, SpringFixture::Center)
}

pub fn demo_textured_vrm_spring_head_glb() -> Vec<u8> {
    spring_glb(false, SpringFixture::HeadWorld)
}

pub fn demo_textured_vrm_spring_branch_glb() -> Vec<u8> {
    spring_branch_glb()
}

pub fn demo_textured_vrm1_spring_glb() -> Vec<u8> {
    spring_glb(true, SpringFixture::Gravity)
}

pub fn demo_textured_vrm1_spring_omitted_glb() -> Vec<u8> {
    spring_glb(true, SpringFixture::Omitted)
}

pub fn demo_textured_vrm1_spring_leftover_glb() -> Vec<u8> {
    spring_glb(true, SpringFixture::Leftover)
}

pub fn demo_textured_vrm1_spring_collider_glb() -> Vec<u8> {
    spring_glb(true, SpringFixture::Collider)
}

pub fn demo_textured_vrm1_spring_center_glb() -> Vec<u8> {
    spring_glb(true, SpringFixture::Center)
}

pub fn demo_textured_vrm1_spring_head_glb() -> Vec<u8> {
    spring_glb(true, SpringFixture::HeadWorld)
}

pub fn write_demo_textured_vrm_spring(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_spring_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_spring_omitted(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_spring_omitted_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_spring_collider(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_spring_collider_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_spring_center(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_spring_center_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_spring_head(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_spring_head_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_spring_branch(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_spring_branch_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_spring(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_spring_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_spring_omitted(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_spring_omitted_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_spring_leftover(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_spring_leftover_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_spring_collider(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_spring_collider_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_spring_center(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_spring_center_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_spring_head(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_spring_head_glb()).map_err(|err| err.to_string())
}

pub fn demo_textured_vrm1_constraint_rotation_glb() -> Vec<u8> {
    constraint_glb(ConstraintFixture::Rotation)
}

pub fn demo_textured_vrm1_constraint_rotation_zero_glb() -> Vec<u8> {
    constraint_glb(ConstraintFixture::RotationZero)
}

pub fn demo_textured_vrm1_constraint_roll_glb() -> Vec<u8> {
    constraint_glb(ConstraintFixture::Roll)
}

pub fn demo_textured_vrm1_constraint_aim_glb() -> Vec<u8> {
    constraint_glb(ConstraintFixture::Aim)
}

pub fn demo_textured_vrm1_constraint_omitted_glb() -> Vec<u8> {
    constraint_glb(ConstraintFixture::Omitted)
}

pub fn demo_textured_vrm_constraint_leftover_glb() -> Vec<u8> {
    constraint_glb(ConstraintFixture::Vrm0Leftover)
}

pub fn write_demo_textured_vrm1_constraint_rotation(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_constraint_rotation_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_constraint_rotation_zero(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_constraint_rotation_zero_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_constraint_roll(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_constraint_roll_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_constraint_aim(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_constraint_aim_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_constraint_omitted(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_constraint_omitted_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_constraint_leftover(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_constraint_leftover_glb()).map_err(|err| err.to_string())
}

#[derive(Clone, Copy)]
enum ConstraintFixture {
    Rotation,
    RotationZero,
    Roll,
    Aim,
    Omitted,
    Vrm0Leftover,
}

fn constraint_glb(kind: ConstraintFixture) -> Vec<u8> {
    let face_png = spring_face_png();
    let patch_png = spring_hair_png();
    let mut bin = Vec::new();
    let face_pos: [[f32; 3]; 4] = [
        [-0.55, 0.85, 0.0],
        [0.55, 0.85, 0.0],
        [-0.55, -0.85, 0.0],
        [0.55, -0.85, 0.0],
    ];
    let patch_pos: [[f32; 3]; 4] = [
        [0.22, 0.18, 0.12],
        [0.78, 0.18, 0.12],
        [0.22, -0.18, 0.12],
        [0.78, -0.18, 0.12],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];

    let face_pos_offset = push_f32s(&mut bin, face_pos.iter().flatten().copied());
    let patch_pos_offset = push_f32s(&mut bin, patch_pos.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    pad4(&mut bin);
    let face_png_offset = bin.len();
    bin.extend_from_slice(&face_png);
    pad4(&mut bin);
    let patch_png_offset = bin.len();
    bin.extend_from_slice(&patch_png);
    pad4(&mut bin);

    let mut constrained = json!({
        "name": "Constrained",
        "children": [5]
    });
    match kind {
        ConstraintFixture::Rotation => {
            constrained["extensions"] = json!({
                "VRMC_node_constraint": {
                    "specVersion": "1.0",
                    "constraint": { "rotation": { "source": 1, "weight": 1.0 } }
                }
            });
        }
        ConstraintFixture::RotationZero => {
            constrained["extensions"] = json!({
                "VRMC_node_constraint": {
                    "specVersion": "1.0",
                    "constraint": { "rotation": { "source": 1, "weight": 0.0 } }
                }
            });
        }
        ConstraintFixture::Roll => {
            constrained["extensions"] = json!({
                "VRMC_node_constraint": {
                    "specVersion": "1.0",
                    "constraint": { "roll": { "source": 1, "rollAxis": "Z", "weight": 1.0 } }
                }
            });
        }
        ConstraintFixture::Aim => {
            constrained["extensions"] = json!({
                "VRMC_node_constraint": {
                    "specVersion": "1.0",
                    "constraint": { "aim": { "source": 2, "aimAxis": "PositiveX", "weight": 1.0 } }
                }
            });
        }
        ConstraintFixture::Omitted => {}
        ConstraintFixture::Vrm0Leftover => {
            constrained["extensions"] = json!({
                "VRMC_node_constraint": {
                    "specVersion": "1.0",
                    "constraint": { "rotation": { "source": 1, "weight": 1.0 } }
                }
            });
        }
    }

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-constraint" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1, 3, 4] },
            { "name": "Head", "children": [2] },
            { "name": "AimSource", "translation": [0.42, 0.28, 0.0] },
            constrained,
            { "mesh": 0, "name": "Face" },
            { "mesh": 1, "name": "Patch" }
        ],
        "meshes": [
            {
                "name": "Face",
                "primitives": [{
                    "attributes": { "POSITION": 0, "NORMAL": 2, "TEXCOORD_0": 3 },
                    "indices": 4,
                    "material": 0
                }]
            },
            {
                "name": "Patch",
                "primitives": [{
                    "attributes": { "POSITION": 1, "NORMAL": 2, "TEXCOORD_0": 3 },
                    "indices": 4,
                    "material": 1
                }]
            }
        ],
        "materials": [
            {
                "name": "FaceMat",
                "pbrMetallicRoughness": {
                    "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                    "baseColorTexture": { "index": 0 },
                    "metallicFactor": 0.0,
                    "roughnessFactor": 1.0
                }
            },
            {
                "name": "PatchMat",
                "pbrMetallicRoughness": {
                    "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                    "baseColorTexture": { "index": 1 },
                    "metallicFactor": 0.0,
                    "roughnessFactor": 1.0
                }
            }
        ],
        "textures": [{ "source": 0 }, { "source": 1 }],
        "images": [
            { "mimeType": "image/png", "bufferView": 5 },
            { "mimeType": "image/png", "bufferView": 6 }
        ],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "max": [0.55, 0.85, 0.0], "min": [-0.55, -0.85, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3", "max": [0.78, 0.18, 0.12], "min": [0.22, -0.18, 0.12] },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 3, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 4, "componentType": 5123, "count": 6, "type": "SCALAR" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": face_pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": patch_pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": face_png_offset, "byteLength": face_png.len() },
            { "buffer": 0, "byteOffset": patch_png_offset, "byteLength": patch_png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });

    if matches!(kind, ConstraintFixture::Vrm0Leftover) {
        json["extensionsUsed"] = json!(["VRM", "VRMC_node_constraint"]);
        json["extensions"] = json!({
            "VRM": {
                "exporterVersion": "upap",
                "meta": { "title": "ConstraintFixture" },
                "humanoid": { "humanBones": [{ "bone": "head", "node": 1 }] }
            }
        });
    } else {
        json["extensionsUsed"] = json!(if matches!(kind, ConstraintFixture::Omitted) {
            vec!["VRMC_vrm"]
        } else {
            vec!["VRMC_vrm", "VRMC_node_constraint"]
        });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "ConstraintFixture" },
                "humanoid": { "humanBones": { "head": { "node": 1 } } }
            }
        });
    }

    pack_glb(&json.to_string(), &bin)
}

#[derive(Clone, Copy)]
enum SpringFixture {
    Gravity,
    Omitted,
    Leftover,
    Collider,
    Center,
    HeadWorld,
}

fn spring_glb(vrm1: bool, kind: SpringFixture) -> Vec<u8> {
    let face_png = spring_face_png();
    let hair_png = spring_hair_png();
    let mut bin = Vec::new();
    let face_pos: [[f32; 3]; 4] = [
        [-0.55, 0.85, 0.0],
        [0.55, 0.85, 0.0],
        [-0.55, -0.85, 0.0],
        [0.55, -0.85, 0.0],
    ];
    let hair_pos: [[f32; 3]; 4] = [
        [0.28, 0.68, 0.14],
        [0.92, 0.68, 0.14],
        [0.28, 0.38, 0.14],
        [0.92, 0.38, 0.14],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let hair_joints: [[u16; 4]; 4] = [[0, 0, 0, 0], [1, 0, 0, 0], [0, 0, 0, 0], [1, 0, 0, 0]];
    let weights: [[f32; 4]; 4] = [[1.0, 0.0, 0.0, 0.0]; 4];
    let inverse_bind: [f32; 32] = [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -0.28, -0.53, 0.0, 1.0, 1.0,
        0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -0.86, -0.53, 0.0, 1.0,
    ];

    let face_pos_offset = push_f32s(&mut bin, face_pos.iter().flatten().copied());
    let hair_pos_offset = push_f32s(&mut bin, hair_pos.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let joints_offset = push_u16s(&mut bin, hair_joints.iter().flatten().copied());
    let weights_offset = push_f32s(&mut bin, weights.iter().flatten().copied());
    let ibm_offset = push_f32s(&mut bin, inverse_bind);
    pad4(&mut bin);
    let face_png_offset = bin.len();
    bin.extend_from_slice(&face_png);
    pad4(&mut bin);
    let hair_png_offset = bin.len();
    bin.extend_from_slice(&hair_png);
    pad4(&mut bin);

    let collider = matches!(kind, SpringFixture::Collider);
    let headed = matches!(kind, SpringFixture::Center | SpringFixture::HeadWorld);
    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-spring" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1, 2, 4, 5] },
            { "name": "Head" },
            { "name": "HairRoot", "children": [3], "translation": [0.28, 0.53, 0.0] },
            { "name": "HairTip", "translation": [0.58, 0.0, 0.0] },
            { "mesh": 0, "name": "Face" },
            { "mesh": 1, "name": "Hair", "skin": 0 }
        ],
        "meshes": [
            {
                "name": "Face",
                "primitives": [{
                    "attributes": { "POSITION": 0, "NORMAL": 2, "TEXCOORD_0": 3 },
                    "indices": 4,
                    "material": 0
                }]
            },
            {
                "name": "Hair",
                "primitives": [{
                    "attributes": {
                        "POSITION": 1,
                        "NORMAL": 2,
                        "TEXCOORD_0": 3,
                        "JOINTS_0": 5,
                        "WEIGHTS_0": 6
                    },
                    "indices": 4,
                    "material": 1
                }]
            }
        ],
        "skins": [{ "joints": [2, 3], "inverseBindMatrices": 7 }],
        "materials": [
            {
                "name": "FaceMat",
                "pbrMetallicRoughness": {
                    "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                    "baseColorTexture": { "index": 0 },
                    "metallicFactor": 0.0,
                    "roughnessFactor": 1.0
                }
            },
            {
                "name": "HairMat",
                "pbrMetallicRoughness": {
                    "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                    "baseColorTexture": { "index": 1 },
                    "metallicFactor": 0.0,
                    "roughnessFactor": 1.0
                }
            }
        ],
        "textures": [{ "source": 0 }, { "source": 1 }],
        "images": [
            { "mimeType": "image/png", "bufferView": 8 },
            { "mimeType": "image/png", "bufferView": 9 }
        ],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "max": [0.55, 0.85, 0.0], "min": [-0.55, -0.85, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3", "max": [0.92, 0.68, 0.14], "min": [0.28, 0.38, 0.14] },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 3, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 4, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 5, "componentType": 5123, "count": 4, "type": "VEC4" },
            { "bufferView": 6, "componentType": 5126, "count": 4, "type": "VEC4" },
            { "bufferView": 7, "componentType": 5126, "count": 2, "type": "MAT4" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": face_pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": hair_pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": joints_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": weights_offset, "byteLength": 64, "target": 34962 },
            { "buffer": 0, "byteOffset": ibm_offset, "byteLength": 128 },
            { "buffer": 0, "byteOffset": face_png_offset, "byteLength": face_png.len() },
            { "buffer": 0, "byteOffset": hair_png_offset, "byteLength": hair_png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if collider {
        json["nodes"] = json!([
            { "name": "Root", "children": [1, 2, 4, 5, 6] },
            { "name": "Head" },
            { "name": "HairRoot", "children": [3], "translation": [0.28, 0.53, 0.0] },
            { "name": "HairTip", "translation": [0.58, 0.0, 0.0] },
            { "mesh": 0, "name": "Face" },
            { "mesh": 1, "name": "Hair", "skin": 0 },
            { "name": "Collider", "translation": [0.86, 0.18, 0.0] }
        ]);
    }
    if headed {
        json["nodes"] = json!([
            { "name": "Root", "children": [1, 4, 5] },
            { "name": "Head", "children": [2] },
            { "name": "HairRoot", "children": [3], "translation": [0.28, 0.53, 0.0] },
            { "name": "HairTip", "translation": [0.58, 0.0, 0.0] },
            { "mesh": 0, "name": "Face" },
            { "mesh": 1, "name": "Hair", "skin": 0 }
        ]);
    }
    if vrm1 {
        json["extensionsUsed"] = json!(if matches!(
            kind,
            SpringFixture::Omitted | SpringFixture::Leftover
        ) {
            vec!["VRMC_vrm"]
        } else {
            vec!["VRMC_vrm", "VRMC_springBone"]
        });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "SpringFixture" },
                "humanoid": { "humanBones": { "head": { "node": 1 } } }
            }
        });
        if matches!(
            kind,
            SpringFixture::Gravity
                | SpringFixture::Collider
                | SpringFixture::Center
                | SpringFixture::HeadWorld
        ) {
            json["extensions"]["VRMC_springBone"] =
                vrm1_spring_ext(collider, matches!(kind, SpringFixture::Center));
        }
        if matches!(kind, SpringFixture::Leftover) {
            json["extensions"]["VRM"] = json!({
                "secondaryAnimation": vrm0_spring_ext(false, false)
            });
        }
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        let mut vrm = json!({
            "exporterVersion": "upap",
            "meta": { "title": "SpringFixture" },
            "humanoid": { "humanBones": [{ "bone": "head", "node": 1 }] }
        });
        if matches!(
            kind,
            SpringFixture::Gravity
                | SpringFixture::Collider
                | SpringFixture::Center
                | SpringFixture::HeadWorld
        ) {
            vrm["secondaryAnimation"] =
                vrm0_spring_ext(collider, matches!(kind, SpringFixture::Center));
        }
        json["extensions"] = json!({ "VRM": vrm });
    }
    pack_glb(&json.to_string(), &bin)
}

fn vrm0_spring_ext(collider: bool, center: bool) -> serde_json::Value {
    let collider_groups = if collider {
        json!([{
            "node": 6,
            "colliders": [{ "offset": { "x": 0.0, "y": 0.0, "z": 0.0 }, "radius": 0.22 }]
        }])
    } else {
        json!([])
    };
    json!({
        "boneGroups": [{
            "comment": "hair",
            "stiffiness": 0.08,
            "gravityPower": 1.2,
            "gravityDir": { "x": 0.0, "y": -1.0, "z": 0.0 },
            "dragForce": 0.35,
            "center": if center { 1 } else { -1 },
            "hitRadius": 0.03,
            "bones": [2],
            "colliderGroups": if collider { json!([0]) } else { json!([]) }
        }],
        "colliderGroups": collider_groups
    })
}

fn vrm1_spring_ext(collider: bool, center: bool) -> serde_json::Value {
    let mut spring = json!({
        "specVersion": "1.0",
        "springs": [{
            "name": "hair",
            "joints": [
                {
                    "node": 2,
                    "hitRadius": 0.03,
                    "stiffness": 0.08,
                    "gravityPower": 1.2,
                    "gravityDir": [0.0, -1.0, 0.0],
                    "dragForce": 0.35
                },
                {
                    "node": 3,
                    "hitRadius": 9.0,
                    "stiffness": 99.0,
                    "gravityPower": 0.0,
                    "gravityDir": [1.0, 0.0, 0.0],
                    "dragForce": 0.0
                }
            ],
            "colliderGroups": if collider { json!([0]) } else { json!([]) }
        }]
    });
    if center {
        spring["springs"][0]["center"] = json!(1);
    }
    if collider {
        spring["colliders"] = json!([{
            "node": 6,
            "shape": { "sphere": { "offset": [0.0, 0.0, 0.0], "radius": 0.22 } }
        }]);
        spring["colliderGroups"] = json!([{ "name": "body", "colliders": [0] }]);
    } else {
        spring["colliders"] = json!([]);
        spring["colliderGroups"] = json!([]);
    }
    spring
}

fn spring_branch_glb() -> Vec<u8> {
    let face_png = spring_face_png();
    let hair_png = spring_hair_png();
    let mut bin = Vec::new();
    let face_pos: [[f32; 3]; 4] = [
        [-0.55, 0.85, 0.0],
        [0.55, 0.85, 0.0],
        [-0.55, -0.85, 0.0],
        [0.55, -0.85, 0.0],
    ];
    let hair_pos: [[f32; 3]; 8] = [
        [0.52, 0.40, 0.14],
        [0.78, 0.40, 0.14],
        [0.52, 0.18, 0.14],
        [0.78, 0.18, 0.14],
        [0.52, 0.86, 0.14],
        [0.78, 0.86, 0.14],
        [0.52, 0.64, 0.14],
        [0.78, 0.64, 0.14],
    ];
    let normals = [[0.0, 0.0, 1.0]; 8];
    let uvs = [
        [0.0, 0.0],
        [1.0, 0.0],
        [0.0, 1.0],
        [1.0, 1.0],
        [0.0, 0.0],
        [1.0, 0.0],
        [0.0, 1.0],
        [1.0, 1.0],
    ];
    let indices: [u16; 12] = [0, 2, 1, 1, 2, 3, 4, 6, 5, 5, 6, 7];
    let hair_joints: [[u16; 4]; 8] = [
        [0, 0, 0, 0],
        [0, 0, 0, 0],
        [0, 0, 0, 0],
        [0, 0, 0, 0],
        [1, 0, 0, 0],
        [1, 0, 0, 0],
        [1, 0, 0, 0],
        [1, 0, 0, 0],
    ];
    let weights: [[f32; 4]; 8] = [[1.0, 0.0, 0.0, 0.0]; 8];
    let inverse_bind: [f32; 32] = [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -0.60, -0.31, 0.0, 1.0, 1.0,
        0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -0.60, -0.75, 0.0, 1.0,
    ];

    let face_pos_offset = push_f32s(&mut bin, face_pos.iter().flatten().copied());
    let hair_pos_offset = push_f32s(&mut bin, hair_pos.iter().flatten().copied());
    let face_nrm_offset = push_f32s(&mut bin, [[0.0, 0.0, 1.0]; 4].iter().flatten().copied());
    let hair_nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let face_uv_offset = push_f32s(
        &mut bin,
        [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]]
            .iter()
            .flatten()
            .copied(),
    );
    let hair_uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let face_idx_offset = push_u16s(&mut bin, [0, 2, 1, 1, 2, 3]);
    let hair_idx_offset = push_u16s(&mut bin, indices);
    let joints_offset = push_u16s(&mut bin, hair_joints.iter().flatten().copied());
    let weights_offset = push_f32s(&mut bin, weights.iter().flatten().copied());
    let ibm_offset = push_f32s(&mut bin, inverse_bind);
    pad4(&mut bin);
    let face_png_offset = bin.len();
    bin.extend_from_slice(&face_png);
    pad4(&mut bin);
    let hair_png_offset = bin.len();
    bin.extend_from_slice(&hair_png);
    pad4(&mut bin);

    let json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-spring-branch" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1, 2, 5, 6] },
            { "name": "Head" },
            { "name": "HairRoot", "children": [3, 4], "translation": [0.28, 0.53, 0.0] },
            { "name": "Left", "translation": [0.32, -0.22, 0.0] },
            { "name": "Right", "translation": [0.32, 0.22, 0.0] },
            { "mesh": 0, "name": "Face" },
            { "mesh": 1, "name": "Hair", "skin": 0 }
        ],
        "meshes": [
            {
                "name": "Face",
                "primitives": [{
                    "attributes": { "POSITION": 0, "NORMAL": 2, "TEXCOORD_0": 4 },
                    "indices": 6,
                    "material": 0
                }]
            },
            {
                "name": "Hair",
                "primitives": [{
                    "attributes": {
                        "POSITION": 1,
                        "NORMAL": 3,
                        "TEXCOORD_0": 5,
                        "JOINTS_0": 8,
                        "WEIGHTS_0": 9
                    },
                    "indices": 7,
                    "material": 1
                }]
            }
        ],
        "skins": [{ "joints": [3, 4], "inverseBindMatrices": 10 }],
        "materials": [
            {
                "name": "FaceMat",
                "pbrMetallicRoughness": {
                    "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                    "baseColorTexture": { "index": 0 },
                    "metallicFactor": 0.0,
                    "roughnessFactor": 1.0
                }
            },
            {
                "name": "HairMat",
                "pbrMetallicRoughness": {
                    "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                    "baseColorTexture": { "index": 1 },
                    "metallicFactor": 0.0,
                    "roughnessFactor": 1.0
                }
            }
        ],
        "textures": [{ "source": 0 }, { "source": 1 }],
        "images": [
            { "mimeType": "image/png", "bufferView": 11 },
            { "mimeType": "image/png", "bufferView": 12 }
        ],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "max": [0.55, 0.85, 0.0], "min": [-0.55, -0.85, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 8, "type": "VEC3", "max": [0.78, 0.86, 0.14], "min": [0.52, 0.18, 0.14] },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 3, "componentType": 5126, "count": 8, "type": "VEC3" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 5, "componentType": 5126, "count": 8, "type": "VEC2" },
            { "bufferView": 6, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 7, "componentType": 5123, "count": 12, "type": "SCALAR" },
            { "bufferView": 8, "componentType": 5123, "count": 8, "type": "VEC4" },
            { "bufferView": 9, "componentType": 5126, "count": 8, "type": "VEC4" },
            { "bufferView": 10, "componentType": 5126, "count": 2, "type": "MAT4" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": face_pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": hair_pos_offset, "byteLength": 96, "target": 34962 },
            { "buffer": 0, "byteOffset": face_nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": hair_nrm_offset, "byteLength": 96, "target": 34962 },
            { "buffer": 0, "byteOffset": face_uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": hair_uv_offset, "byteLength": 64, "target": 34962 },
            { "buffer": 0, "byteOffset": face_idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": hair_idx_offset, "byteLength": 24, "target": 34963 },
            { "buffer": 0, "byteOffset": joints_offset, "byteLength": 64, "target": 34962 },
            { "buffer": 0, "byteOffset": weights_offset, "byteLength": 128, "target": 34962 },
            { "buffer": 0, "byteOffset": ibm_offset, "byteLength": 128 },
            { "buffer": 0, "byteOffset": face_png_offset, "byteLength": face_png.len() },
            { "buffer": 0, "byteOffset": hair_png_offset, "byteLength": hair_png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }],
        "extensionsUsed": ["VRM"],
        "extensions": {
            "VRM": {
                "exporterVersion": "upap",
                "meta": { "title": "SpringBranchFixture" },
                "humanoid": { "humanBones": [{ "bone": "head", "node": 1 }] },
                "secondaryAnimation": {
                    "boneGroups": [{
                        "comment": "branch",
                        "stiffiness": 0.08,
                        "gravityPower": 1.2,
                        "gravityDir": { "x": 0.0, "y": -1.0, "z": 0.0 },
                        "dragForce": 0.35,
                        "center": -1,
                        "hitRadius": 0.03,
                        "bones": [2],
                        "colliderGroups": []
                    }],
                    "colliderGroups": []
                }
            }
        }
    });
    pack_glb(&json.to_string(), &bin)
}

fn spring_face_png() -> Vec<u8> {
    let image = RgbaImage::from_pixel(8, 8, Rgba([232, 196, 168, 255]));
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("encode spring face fixture png");
    png
}

fn spring_hair_png() -> Vec<u8> {
    let image = RgbaImage::from_pixel(8, 8, Rgba([196, 48, 168, 255]));
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("encode spring hair fixture png");
    png
}

#[derive(Clone, Copy)]
enum LookRangeFixture {
    Vrm0Mapped,
    Vrm0Omitted,
    Vrm0Leftover,
    Vrm1Mapped,
    Vrm1Zero,
    Vrm1Omitted,
    Vrm1Bone,
    Vrm1BoneOmitted,
    Vrm1Leftover,
}

fn look_range_glb(kind: LookRangeFixture) -> Vec<u8> {
    let bone = matches!(
        kind,
        LookRangeFixture::Vrm1Bone | LookRangeFixture::Vrm1BoneOmitted
    );
    if bone {
        look_range_bone_glb(kind)
    } else {
        look_range_expression_glb(kind)
    }
}

fn look_range_expression_glb(kind: LookRangeFixture) -> Vec<u8> {
    let vrm1 = matches!(
        kind,
        LookRangeFixture::Vrm1Mapped
            | LookRangeFixture::Vrm1Zero
            | LookRangeFixture::Vrm1Omitted
            | LookRangeFixture::Vrm1Leftover
    );
    let png = face_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let morph_look: [[f32; 3]; 4] = [
        [0.18, 0.0, 0.0],
        [0.18, 0.0, 0.0],
        [0.18, 0.0, 0.0],
        [0.18, 0.0, 0.0],
    ];
    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let morph_look_offset = push_f32s(&mut bin, morph_look.iter().flatten().copied());
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let mesh_name = if vrm1 { "lookRight" } else { "LookRight" };
    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-look-range" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": if vrm1 {
            json!([
                { "name": "Root", "children": [1] },
                { "mesh": 0, "name": "Face" }
            ])
        } else {
            json!([{ "mesh": 0, "name": "Head" }])
        },
        "meshes": [{
            "name": "Face",
            "weights": [0.0],
            "extras": { "targetNames": [mesh_name] },
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0,
                "targets": [{ "POSITION": 4 }]
            }]
        }],
        "materials": [{
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 5, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC3" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": morph_look_offset, "byteLength": 48 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm"]);
        let mut look_at = json!({ "type": "expression" });
        match kind {
            LookRangeFixture::Vrm1Mapped => {
                look_at["rangeMapHorizontalOuter"] =
                    json!({ "inputMaxValue": 90.0, "outputScale": 0.35 });
            }
            LookRangeFixture::Vrm1Zero => {
                look_at["rangeMapHorizontalOuter"] =
                    json!({ "inputMaxValue": 90.0, "outputScale": 0.0 });
            }
            LookRangeFixture::Vrm1Leftover => {
                json["extensionsUsed"] = json!(["VRMC_vrm"]);
            }
            _ => {}
        }
        let mut vrm = json!({
            "specVersion": "1.0",
            "meta": { "name": "Demo Textured VRM1 Look Range" },
            "expressions": {
                "preset": {
                    "lookRight": { "morphTargetBinds": [{ "node": 1, "index": 0, "weight": 1.0 }] }
                }
            },
            "lookAt": look_at
        });
        if matches!(kind, LookRangeFixture::Vrm1Leftover) {
            vrm["firstPerson"] = json!({
                "lookAtTypeName": "Bone",
                "lookAtHorizontalOuter": { "xRange": 90.0, "yRange": 0.0 }
            });
        }
        json["extensions"] = json!({ "VRMC_vrm": vrm });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        let mut first_person = json!({ "lookAtTypeName": "BlendShape" });
        match kind {
            LookRangeFixture::Vrm0Mapped => {
                first_person["lookAtHorizontalOuter"] = json!({
                    "curve": [0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 0.0],
                    "xRange": 90.0,
                    "yRange": 0.35
                });
            }
            LookRangeFixture::Vrm0Leftover => {
                first_person = json!({ "lookAtTypeName": "BlendShape" });
            }
            _ => {}
        }
        let mut vrm = json!({
            "meta": { "title": "Demo Textured VRM Look Range" },
            "blendShapeMaster": {
                "blendShapeGroups": [
                    { "name": "LookRight", "presetName": "lookright", "binds": [{ "mesh": 0, "index": 0, "weight": 100 }] }
                ]
            },
            "firstPerson": first_person
        });
        if matches!(kind, LookRangeFixture::Vrm0Leftover) {
            vrm["lookAt"] = json!({
                "type": "expression",
                "rangeMapHorizontalOuter": { "inputMaxValue": 90.0, "outputScale": 0.0 }
            });
        }
        json["extensions"] = json!({ "VRM": vrm });
    }
    pack_glb(&json.to_string(), &bin)
}

fn look_range_bone_glb(kind: LookRangeFixture) -> Vec<u8> {
    let face_png = face_png();
    let left_png = look_eye_png([48, 168, 232, 255]);
    let right_png = look_eye_png([232, 96, 48, 255]);
    let mut bin = Vec::new();
    let face_pos: [[f32; 3]; 4] = [
        [-0.55, 0.85, 0.0],
        [0.55, 0.85, 0.0],
        [-0.55, -0.85, 0.0],
        [0.55, -0.85, 0.0],
    ];
    let left_pos: [[f32; 3]; 4] = [
        [-0.18, 0.16, 0.04],
        [-0.02, 0.16, 0.04],
        [-0.18, -0.04, 0.04],
        [-0.02, -0.04, 0.04],
    ];
    let right_pos: [[f32; 3]; 4] = [
        [0.02, 0.16, 0.04],
        [0.18, 0.16, 0.04],
        [0.02, -0.04, 0.04],
        [0.18, -0.04, 0.04],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let face_pos_offset = push_f32s(&mut bin, face_pos.iter().flatten().copied());
    let left_pos_offset = push_f32s(&mut bin, left_pos.iter().flatten().copied());
    let right_pos_offset = push_f32s(&mut bin, right_pos.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    pad4(&mut bin);
    let face_png_offset = bin.len();
    bin.extend_from_slice(&face_png);
    pad4(&mut bin);
    let left_png_offset = bin.len();
    bin.extend_from_slice(&left_png);
    pad4(&mut bin);
    let right_png_offset = bin.len();
    bin.extend_from_slice(&right_png);
    pad4(&mut bin);

    let mut look_at = json!({ "type": "bone" });
    if matches!(kind, LookRangeFixture::Vrm1Bone) {
        look_at["rangeMapHorizontalInner"] = json!({ "inputMaxValue": 90.0, "outputScale": 0.0 });
        look_at["rangeMapHorizontalOuter"] = json!({ "inputMaxValue": 90.0, "outputScale": 28.0 });
    }
    let json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-look-range-bone" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [
            { "name": "Root", "children": [1, 2, 3, 4] },
            { "name": "Head" },
            { "mesh": 1, "name": "LeftEye", "translation": [-0.22, 0.18, 0.02] },
            { "mesh": 2, "name": "RightEye", "translation": [0.22, 0.18, 0.02] },
            { "mesh": 0, "name": "Face" }
        ],
        "meshes": [
            {
                "name": "Face",
                "primitives": [{
                    "attributes": { "POSITION": 0, "NORMAL": 3, "TEXCOORD_0": 4 },
                    "indices": 5,
                    "material": 0
                }]
            },
            {
                "name": "LeftEye",
                "primitives": [{
                    "attributes": { "POSITION": 1, "NORMAL": 3, "TEXCOORD_0": 4 },
                    "indices": 5,
                    "material": 1
                }]
            },
            {
                "name": "RightEye",
                "primitives": [{
                    "attributes": { "POSITION": 2, "NORMAL": 3, "TEXCOORD_0": 4 },
                    "indices": 5,
                    "material": 2
                }]
            }
        ],
        "materials": [
            {
                "pbrMetallicRoughness": {
                    "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                    "baseColorTexture": { "index": 0 },
                    "metallicFactor": 0.0,
                    "roughnessFactor": 1.0
                }
            },
            {
                "pbrMetallicRoughness": {
                    "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                    "baseColorTexture": { "index": 1 },
                    "metallicFactor": 0.0,
                    "roughnessFactor": 1.0
                }
            },
            {
                "pbrMetallicRoughness": {
                    "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                    "baseColorTexture": { "index": 2 },
                    "metallicFactor": 0.0,
                    "roughnessFactor": 1.0
                }
            }
        ],
        "textures": [{ "source": 0 }, { "source": 1 }, { "source": 2 }],
        "images": [
            { "bufferView": 6, "mimeType": "image/png" },
            { "bufferView": 7, "mimeType": "image/png" },
            { "bufferView": 8, "mimeType": "image/png" }
        ],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.55, -0.85, 0.0], "max": [0.55, 0.85, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.18, -0.04, 0.04], "max": [-0.02, 0.16, 0.04] },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC3", "min": [0.02, -0.04, 0.04], "max": [0.18, 0.16, 0.04] },
            { "bufferView": 3, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 5, "componentType": 5123, "count": 6, "type": "SCALAR" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": face_pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": left_pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": right_pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": face_png_offset, "byteLength": face_png.len() },
            { "buffer": 0, "byteOffset": left_png_offset, "byteLength": left_png.len() },
            { "buffer": 0, "byteOffset": right_png_offset, "byteLength": right_png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }],
        "extensionsUsed": ["VRMC_vrm"],
        "extensions": {
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Look Range Bone" },
                "humanoid": {
                    "humanBones": {
                        "head": { "node": 1 },
                        "leftEye": { "node": 2 },
                        "rightEye": { "node": 3 }
                    }
                },
                "lookAt": look_at
            }
        }
    });
    pack_glb(&json.to_string(), &bin)
}

fn look_eye_png(color: [u8; 4]) -> Vec<u8> {
    let image = RgbaImage::from_pixel(8, 8, Rgba(color));
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("encode look eye fixture png");
    png
}

pub fn demo_textured_vrm_sampler_omitted_glb() -> Vec<u8> {
    demo_textured_sampler_glb(false, None, true)
}

pub fn demo_textured_vrm_sampler_repeat_glb() -> Vec<u8> {
    demo_textured_sampler_glb(false, Some((10497, 9728)), true)
}

pub fn demo_textured_vrm_sampler_clamp_glb() -> Vec<u8> {
    demo_textured_sampler_glb(false, Some((33071, 9728)), true)
}

pub fn demo_textured_vrm_sampler_mirror_glb() -> Vec<u8> {
    demo_textured_sampler_glb(false, Some((33648, 9728)), true)
}

pub fn demo_textured_vrm_sampler_nearest_glb() -> Vec<u8> {
    demo_textured_sampler_glb(false, Some((10497, 9728)), false)
}

pub fn demo_textured_vrm_sampler_linear_glb() -> Vec<u8> {
    demo_textured_sampler_glb(false, Some((10497, 9729)), false)
}

pub fn demo_textured_vrm1_sampler_omitted_glb() -> Vec<u8> {
    demo_textured_sampler_glb(true, None, true)
}

pub fn demo_textured_vrm1_sampler_clamp_glb() -> Vec<u8> {
    demo_textured_sampler_glb(true, Some((33071, 9728)), true)
}

pub fn write_demo_textured_vrm_sampler_omitted(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_sampler_omitted_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_sampler_repeat(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_sampler_repeat_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_sampler_clamp(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_sampler_clamp_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_sampler_mirror(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_sampler_mirror_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_sampler_nearest(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_sampler_nearest_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_sampler_linear(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_sampler_linear_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_sampler_omitted(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_sampler_omitted_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_sampler_clamp(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_sampler_clamp_glb()).map_err(|err| err.to_string())
}

fn demo_textured_sampler_glb(vrm1: bool, sampler: Option<(u32, u32)>, tiled: bool) -> Vec<u8> {
    let png = if tiled {
        sampler_split_png()
    } else {
        sampler_checker_png()
    };
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = if tiled {
        [[0.0, 0.0], [2.0, 0.0], [0.0, 1.0], [2.0, 1.0]]
    } else {
        [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]]
    };
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [{ "mesh": 0, "name": "Head" }],
        "meshes": [{
            "name": "Face",
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0
            }]
        }],
        "materials": [{
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 4, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if let Some((wrap, filter)) = sampler {
        json["samplers"] = json!([{
            "wrapS": wrap,
            "wrapT": wrap,
            "magFilter": filter,
            "minFilter": filter
        }]);
        json["textures"] = json!([{ "source": 0, "sampler": 0 }]);
    }
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm"]);
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Sampler" }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        json["extensions"] = json!({
            "VRM": { "meta": { "title": "Demo Textured VRM Sampler" } }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn sampler_split_png() -> Vec<u8> {
    let mut image = RgbaImage::from_pixel(8, 8, Rgba([232, 72, 64, 255]));
    for y in 0..8 {
        for x in 4..8 {
            image.put_pixel(x, y, Rgba([64, 96, 232, 255]));
        }
    }
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("encode sampler split fixture png");
    png
}

fn sampler_checker_png() -> Vec<u8> {
    let mut image = RgbaImage::from_pixel(2, 2, Rgba([232, 72, 64, 255]));
    image.put_pixel(1, 0, Rgba([64, 96, 232, 255]));
    image.put_pixel(0, 1, Rgba([64, 196, 96, 255]));
    image.put_pixel(1, 1, Rgba([232, 196, 64, 255]));
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("encode sampler checker fixture png");
    png
}

#[derive(Clone, Copy)]
enum UnlitFixture {
    Omitted,
    Unlit,
    Leftover,
}

pub fn demo_textured_vrm_unlit_omitted_glb() -> Vec<u8> {
    demo_textured_unlit_glb(false, UnlitFixture::Omitted)
}

pub fn demo_textured_vrm_unlit_glb() -> Vec<u8> {
    demo_textured_unlit_glb(false, UnlitFixture::Unlit)
}

pub fn demo_textured_vrm_unlit_leftover_glb() -> Vec<u8> {
    demo_textured_unlit_glb(false, UnlitFixture::Leftover)
}

pub fn demo_textured_vrm1_unlit_omitted_glb() -> Vec<u8> {
    demo_textured_unlit_glb(true, UnlitFixture::Omitted)
}

pub fn demo_textured_vrm1_unlit_glb() -> Vec<u8> {
    demo_textured_unlit_glb(true, UnlitFixture::Unlit)
}

pub fn demo_textured_vrm1_unlit_leftover_glb() -> Vec<u8> {
    demo_textured_unlit_glb(true, UnlitFixture::Leftover)
}

pub fn write_demo_textured_vrm_unlit_omitted(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_unlit_omitted_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_unlit(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_unlit_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_unlit_leftover(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_unlit_leftover_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_unlit_omitted(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_unlit_omitted_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_unlit(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_unlit_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_unlit_leftover(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_unlit_leftover_glb()).map_err(|err| err.to_string())
}

#[derive(Clone, Copy)]
enum Color0Fixture {
    Omitted,
    White,
    Tint,
    Vec3,
    Leftover,
    Color1,
    Color1Vec3,
    Color0And1,
    Color2,
    Color2Vec3,
    Color1And2,
    Color3,
    Color3Vec3,
    Color2And3,
    Color4,
    Color4Vec3,
    Color3And4,
    Color5,
    Color5Vec3,
    Color4And5,
    Color6,
    Color6Vec3,
    Color5And6,
    Color7,
    Color7Vec3,
    Color6And7,
    Color8,
    Color8Vec3,
    Color7And8,
    Color9,
    Color9Vec3,
    Color8And9,
    Color10,
    Color10Vec3,
    Color9And10,
    Color11,
    Color11Vec3,
    Color10And11,
    Color12,
    Color12Vec3,
    Color11And12,
    Color13,
    Color13Vec3,
    Color12And13,
    Color14,
    Color14Vec3,
    Color13And14,
    Color15,
    Color15Vec3,
    Color14And15,
    Color16,
    Color16Vec3,
    Color15And16,
    Color17,
    Color17Vec3,
    Color16And17,
    Color18,
    Color18Vec3,
    Color17And18,
    Color19,
    Color19Vec3,
    Color18And19,
    Color20,
    Color20Vec3,
    Color19And20,
    Color21,
    Color21Vec3,
    Color20And21,
    Color22,
    Color22Vec3,
    Color21And22,
    Color23,
    Color23Vec3,
    Color22And23,
    Color24,
    Color24Vec3,
    Color23And24,
    Color25,
    Color25Vec3,
    Color24And25,
    Color26,
    Color26Vec3,
    Color25And26,
    Color27,
    Color27Vec3,
    Color26And27,
    Color28,
    Color28Vec3,
    Color27And28,
    Color29,
    Color29Vec3,
    Color28And29,
    Color30,
    Color30Vec3,
    Color29And30,
    Color31,
    Color31Vec3,
    Color30And31,
    Color32,
    Color32Vec3,
    Color31And32,
    Color33,
    Color33Vec3,
    Color32And33,
    Color34,
    Color34Vec3,
    Color33And34,
    Color35,
    Color35Vec3,
    Color34And35,
    Color36,
    Color36Vec3,
    Color35And36,
    Color37,
    Color37Vec3,
    Color36And37,
}

pub fn demo_textured_vrm_color0_omitted_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Omitted)
}

pub fn demo_textured_vrm_color0_white_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::White)
}

pub fn demo_textured_vrm_color0_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Tint)
}

pub fn demo_textured_vrm_color0_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Vec3)
}

pub fn demo_textured_vrm_color0_leftover_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Leftover)
}

pub fn demo_textured_vrm1_color0_omitted_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Omitted)
}

pub fn demo_textured_vrm1_color0_white_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::White)
}

pub fn demo_textured_vrm1_color0_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Tint)
}

pub fn demo_textured_vrm1_color0_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Vec3)
}

pub fn demo_textured_vrm1_color0_leftover_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Leftover)
}

pub fn demo_textured_vrm_color1_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color1)
}

pub fn demo_textured_vrm_color1_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color1Vec3)
}

pub fn demo_textured_vrm_color0_and_color1_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color0And1)
}

pub fn demo_textured_vrm1_color1_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color1)
}

pub fn demo_textured_vrm1_color1_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color1Vec3)
}

pub fn demo_textured_vrm1_color0_and_color1_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color0And1)
}

pub fn demo_textured_vrm_color2_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color2)
}

pub fn demo_textured_vrm_color2_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color2Vec3)
}

pub fn demo_textured_vrm_color1_and_color2_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color1And2)
}

pub fn demo_textured_vrm1_color2_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color2)
}

pub fn demo_textured_vrm1_color2_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color2Vec3)
}

pub fn demo_textured_vrm1_color1_and_color2_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color1And2)
}

pub fn demo_textured_vrm_color3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color3)
}

pub fn demo_textured_vrm_color3_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color3Vec3)
}

pub fn demo_textured_vrm_color2_and_color3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color2And3)
}

pub fn demo_textured_vrm1_color3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color3)
}

pub fn demo_textured_vrm1_color3_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color3Vec3)
}

pub fn demo_textured_vrm1_color2_and_color3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color2And3)
}

pub fn demo_textured_vrm_color4_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color4)
}

pub fn demo_textured_vrm_color4_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color4Vec3)
}

pub fn demo_textured_vrm_color3_and_color4_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color3And4)
}

pub fn demo_textured_vrm1_color4_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color4)
}

pub fn demo_textured_vrm1_color4_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color4Vec3)
}

pub fn demo_textured_vrm1_color3_and_color4_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color3And4)
}

pub fn demo_textured_vrm_color5_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color5)
}

pub fn demo_textured_vrm_color5_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color5Vec3)
}

pub fn demo_textured_vrm_color4_and_color5_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color4And5)
}

pub fn demo_textured_vrm1_color5_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color5)
}

pub fn demo_textured_vrm1_color5_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color5Vec3)
}

pub fn demo_textured_vrm1_color4_and_color5_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color4And5)
}

pub fn demo_textured_vrm_color6_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color6)
}

pub fn demo_textured_vrm_color6_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color6Vec3)
}

pub fn demo_textured_vrm_color5_and_color6_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color5And6)
}

pub fn demo_textured_vrm1_color6_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color6)
}

pub fn demo_textured_vrm1_color6_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color6Vec3)
}

pub fn demo_textured_vrm1_color5_and_color6_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color5And6)
}

pub fn demo_textured_vrm_color7_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color7)
}

pub fn demo_textured_vrm_color7_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color7Vec3)
}

pub fn demo_textured_vrm_color6_and_color7_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color6And7)
}

pub fn demo_textured_vrm1_color7_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color7)
}

pub fn demo_textured_vrm1_color7_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color7Vec3)
}

pub fn demo_textured_vrm1_color6_and_color7_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color6And7)
}

pub fn demo_textured_vrm_color8_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color8)
}

pub fn demo_textured_vrm_color8_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color8Vec3)
}

pub fn demo_textured_vrm_color7_and_color8_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color7And8)
}

pub fn demo_textured_vrm1_color8_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color8)
}

pub fn demo_textured_vrm1_color8_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color8Vec3)
}

pub fn demo_textured_vrm1_color7_and_color8_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color7And8)
}

pub fn demo_textured_vrm_color9_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color9)
}

pub fn demo_textured_vrm_color9_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color9Vec3)
}

pub fn demo_textured_vrm_color8_and_color9_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color8And9)
}

pub fn demo_textured_vrm1_color9_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color9)
}

pub fn demo_textured_vrm1_color9_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color9Vec3)
}

pub fn demo_textured_vrm1_color8_and_color9_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color8And9)
}

pub fn demo_textured_vrm_color10_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color10)
}

pub fn demo_textured_vrm_color10_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color10Vec3)
}

pub fn demo_textured_vrm_color9_and_color10_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color9And10)
}

pub fn demo_textured_vrm1_color10_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color10)
}

pub fn demo_textured_vrm1_color10_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color10Vec3)
}

pub fn demo_textured_vrm1_color9_and_color10_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color9And10)
}

pub fn demo_textured_vrm_color11_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color11)
}

pub fn demo_textured_vrm_color11_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color11Vec3)
}

pub fn demo_textured_vrm_color10_and_color11_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color10And11)
}

pub fn demo_textured_vrm1_color11_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color11)
}

pub fn demo_textured_vrm1_color11_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color11Vec3)
}

pub fn demo_textured_vrm1_color10_and_color11_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color10And11)
}

pub fn demo_textured_vrm_color12_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color12)
}

pub fn demo_textured_vrm_color12_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color12Vec3)
}

pub fn demo_textured_vrm_color11_and_color12_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color11And12)
}

pub fn demo_textured_vrm1_color12_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color12)
}

pub fn demo_textured_vrm1_color12_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color12Vec3)
}

pub fn demo_textured_vrm1_color11_and_color12_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color11And12)
}

pub fn demo_textured_vrm_color13_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color13)
}

pub fn demo_textured_vrm_color13_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color13Vec3)
}

pub fn demo_textured_vrm_color12_and_color13_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color12And13)
}

pub fn demo_textured_vrm1_color13_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color13)
}

pub fn demo_textured_vrm1_color13_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color13Vec3)
}

pub fn demo_textured_vrm1_color12_and_color13_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color12And13)
}

pub fn demo_textured_vrm_color14_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color14)
}

pub fn demo_textured_vrm_color14_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color14Vec3)
}

pub fn demo_textured_vrm_color13_and_color14_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color13And14)
}

pub fn demo_textured_vrm1_color14_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color14)
}

pub fn demo_textured_vrm1_color14_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color14Vec3)
}

pub fn demo_textured_vrm1_color13_and_color14_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color13And14)
}

pub fn demo_textured_vrm_color15_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color15)
}

pub fn demo_textured_vrm_color15_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color15Vec3)
}

pub fn demo_textured_vrm_color14_and_color15_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color14And15)
}

pub fn demo_textured_vrm1_color15_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color15)
}

pub fn demo_textured_vrm1_color15_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color15Vec3)
}

pub fn demo_textured_vrm1_color14_and_color15_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color14And15)
}

pub fn demo_textured_vrm_color16_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color16)
}

pub fn demo_textured_vrm_color16_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color16Vec3)
}

pub fn demo_textured_vrm_color15_and_color16_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color15And16)
}

pub fn demo_textured_vrm1_color16_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color16)
}

pub fn demo_textured_vrm1_color16_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color16Vec3)
}

pub fn demo_textured_vrm1_color15_and_color16_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color15And16)
}

pub fn demo_textured_vrm_color17_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color17)
}

pub fn demo_textured_vrm_color17_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color17Vec3)
}

pub fn demo_textured_vrm_color16_and_color17_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color16And17)
}

pub fn demo_textured_vrm1_color17_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color17)
}

pub fn demo_textured_vrm1_color17_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color17Vec3)
}

pub fn demo_textured_vrm1_color16_and_color17_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color16And17)
}

pub fn demo_textured_vrm_color18_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color18)
}

pub fn demo_textured_vrm_color18_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color18Vec3)
}

pub fn demo_textured_vrm_color17_and_color18_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color17And18)
}

pub fn demo_textured_vrm1_color18_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color18)
}

pub fn demo_textured_vrm1_color18_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color18Vec3)
}

pub fn demo_textured_vrm1_color17_and_color18_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color17And18)
}

pub fn demo_textured_vrm_color19_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color19)
}

pub fn demo_textured_vrm_color19_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color19Vec3)
}

pub fn demo_textured_vrm_color18_and_color19_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color18And19)
}

pub fn demo_textured_vrm1_color19_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color19)
}

pub fn demo_textured_vrm1_color19_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color19Vec3)
}

pub fn demo_textured_vrm1_color18_and_color19_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color18And19)
}

pub fn demo_textured_vrm_color20_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color20)
}

pub fn demo_textured_vrm_color20_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color20Vec3)
}

pub fn demo_textured_vrm_color19_and_color20_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color19And20)
}

pub fn demo_textured_vrm1_color20_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color20)
}

pub fn demo_textured_vrm1_color20_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color20Vec3)
}

pub fn demo_textured_vrm1_color19_and_color20_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color19And20)
}

pub fn demo_textured_vrm_color21_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color21)
}

pub fn demo_textured_vrm_color21_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color21Vec3)
}

pub fn demo_textured_vrm_color20_and_color21_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color20And21)
}

pub fn demo_textured_vrm1_color21_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color21)
}

pub fn demo_textured_vrm1_color21_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color21Vec3)
}

pub fn demo_textured_vrm1_color20_and_color21_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color20And21)
}

pub fn demo_textured_vrm_color22_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color22)
}

pub fn demo_textured_vrm_color22_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color22Vec3)
}

pub fn demo_textured_vrm_color21_and_color22_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color21And22)
}

pub fn demo_textured_vrm1_color22_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color22)
}

pub fn demo_textured_vrm1_color22_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color22Vec3)
}

pub fn demo_textured_vrm1_color21_and_color22_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color21And22)
}

pub fn demo_textured_vrm_color23_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color23)
}

pub fn demo_textured_vrm_color23_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color23Vec3)
}

pub fn demo_textured_vrm_color22_and_color23_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color22And23)
}

pub fn demo_textured_vrm1_color23_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color23)
}

pub fn demo_textured_vrm1_color23_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color23Vec3)
}

pub fn demo_textured_vrm1_color22_and_color23_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color22And23)
}

pub fn demo_textured_vrm_color24_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color24)
}

pub fn demo_textured_vrm_color24_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color24Vec3)
}

pub fn demo_textured_vrm_color23_and_color24_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color23And24)
}

pub fn demo_textured_vrm1_color24_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color24)
}

pub fn demo_textured_vrm1_color24_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color24Vec3)
}

pub fn demo_textured_vrm1_color23_and_color24_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color23And24)
}

pub fn demo_textured_vrm_color25_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color25)
}

pub fn demo_textured_vrm_color25_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color25Vec3)
}

pub fn demo_textured_vrm_color24_and_color25_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color24And25)
}

pub fn demo_textured_vrm1_color25_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color25)
}

pub fn demo_textured_vrm1_color25_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color25Vec3)
}

pub fn demo_textured_vrm1_color24_and_color25_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color24And25)
}

pub fn demo_textured_vrm_color26_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color26)
}

pub fn demo_textured_vrm_color26_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color26Vec3)
}

pub fn demo_textured_vrm_color25_and_color26_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color25And26)
}

pub fn demo_textured_vrm1_color26_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color26)
}

pub fn demo_textured_vrm1_color26_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color26Vec3)
}

pub fn demo_textured_vrm1_color25_and_color26_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color25And26)
}

pub fn demo_textured_vrm_color27_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color27)
}

pub fn demo_textured_vrm_color27_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color27Vec3)
}

pub fn demo_textured_vrm_color26_and_color27_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color26And27)
}

pub fn demo_textured_vrm1_color27_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color27)
}

pub fn demo_textured_vrm1_color27_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color27Vec3)
}

pub fn demo_textured_vrm1_color26_and_color27_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color26And27)
}

pub fn demo_textured_vrm_color28_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color28)
}

pub fn demo_textured_vrm_color28_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color28Vec3)
}

pub fn demo_textured_vrm_color27_and_color28_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color27And28)
}

pub fn demo_textured_vrm1_color28_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color28)
}

pub fn demo_textured_vrm1_color28_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color28Vec3)
}

pub fn demo_textured_vrm1_color27_and_color28_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color27And28)
}

pub fn demo_textured_vrm_color29_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color29)
}

pub fn demo_textured_vrm_color29_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color29Vec3)
}

pub fn demo_textured_vrm_color28_and_color29_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color28And29)
}

pub fn demo_textured_vrm1_color29_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color29)
}

pub fn demo_textured_vrm1_color29_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color29Vec3)
}

pub fn demo_textured_vrm1_color28_and_color29_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color28And29)
}

pub fn demo_textured_vrm_color30_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color30)
}

pub fn demo_textured_vrm_color30_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color30Vec3)
}

pub fn demo_textured_vrm_color29_and_color30_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color29And30)
}

pub fn demo_textured_vrm1_color30_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color30)
}

pub fn demo_textured_vrm1_color30_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color30Vec3)
}

pub fn demo_textured_vrm1_color29_and_color30_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color29And30)
}

pub fn demo_textured_vrm_color31_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color31)
}

pub fn demo_textured_vrm_color31_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color31Vec3)
}

pub fn demo_textured_vrm_color30_and_color31_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color30And31)
}

pub fn demo_textured_vrm1_color31_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color31)
}

pub fn demo_textured_vrm1_color31_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color31Vec3)
}

pub fn demo_textured_vrm1_color30_and_color31_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color30And31)
}

pub fn demo_textured_vrm_color32_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color32)
}

pub fn demo_textured_vrm_color32_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color32Vec3)
}

pub fn demo_textured_vrm_color31_and_color32_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color31And32)
}

pub fn demo_textured_vrm1_color32_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color32)
}

pub fn demo_textured_vrm1_color32_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color32Vec3)
}

pub fn demo_textured_vrm1_color31_and_color32_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color31And32)
}

pub fn demo_textured_vrm_color33_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color33)
}

pub fn demo_textured_vrm_color33_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color33Vec3)
}

pub fn demo_textured_vrm_color32_and_color33_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color32And33)
}

pub fn demo_textured_vrm1_color33_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color33)
}

pub fn demo_textured_vrm1_color33_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color33Vec3)
}

pub fn demo_textured_vrm1_color32_and_color33_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color32And33)
}

pub fn demo_textured_vrm_color34_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color34)
}

pub fn demo_textured_vrm_color34_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color34Vec3)
}

pub fn demo_textured_vrm_color33_and_color34_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color33And34)
}

pub fn demo_textured_vrm1_color34_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color34)
}

pub fn demo_textured_vrm1_color34_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color34Vec3)
}

pub fn demo_textured_vrm1_color33_and_color34_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color33And34)
}

pub fn demo_textured_vrm_color35_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color35)
}

pub fn demo_textured_vrm_color35_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color35Vec3)
}

pub fn demo_textured_vrm_color34_and_color35_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color34And35)
}

pub fn demo_textured_vrm1_color35_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color35)
}

pub fn demo_textured_vrm1_color35_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color35Vec3)
}

pub fn demo_textured_vrm1_color34_and_color35_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color34And35)
}

pub fn demo_textured_vrm_color36_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color36)
}

pub fn demo_textured_vrm_color36_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color36Vec3)
}

pub fn demo_textured_vrm_color35_and_color36_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color35And36)
}

pub fn demo_textured_vrm1_color36_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color36)
}

pub fn demo_textured_vrm1_color36_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color36Vec3)
}

pub fn demo_textured_vrm1_color35_and_color36_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color35And36)
}

pub fn demo_textured_vrm_color37_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color37)
}

pub fn demo_textured_vrm_color37_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color37Vec3)
}

pub fn demo_textured_vrm_color36_and_color37_glb() -> Vec<u8> {
    demo_textured_color0_glb(false, Color0Fixture::Color36And37)
}

pub fn demo_textured_vrm1_color37_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color37)
}

pub fn demo_textured_vrm1_color37_vec3_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color37Vec3)
}

pub fn demo_textured_vrm1_color36_and_color37_glb() -> Vec<u8> {
    demo_textured_color0_glb(true, Color0Fixture::Color36And37)
}

pub fn write_demo_textured_vrm_color0_omitted(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color0_omitted_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color0_white(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color0_white_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color0(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color0_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color0_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color0_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color0_leftover(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color0_leftover_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color0_omitted(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color0_omitted_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color0_white(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color0_white_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color0(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color0_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color0_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color0_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color0_leftover(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color0_leftover_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color1(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color1_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color1_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color1_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color0_and_color1(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color0_and_color1_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color1(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color1_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color1_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color1_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color0_and_color1(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color0_and_color1_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color2(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color2_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color2_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color2_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color1_and_color2(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color1_and_color2_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color2(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color2_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color2_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color2_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color1_and_color2(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color1_and_color2_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color3_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color3_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color2_and_color3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color2_and_color3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color3_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color3_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color2_and_color3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color2_and_color3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color4(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color4_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color4_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color4_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color3_and_color4(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color3_and_color4_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color4(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color4_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color4_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color4_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color3_and_color4(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color3_and_color4_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color5(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color5_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color5_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color5_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color4_and_color5(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color4_and_color5_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color5(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color5_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color5_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color5_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color4_and_color5(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color4_and_color5_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color6(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color6_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color6_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color6_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color5_and_color6(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color5_and_color6_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color6(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color6_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color6_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color6_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color5_and_color6(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color5_and_color6_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color7(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color7_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color7_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color7_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color6_and_color7(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color6_and_color7_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color7(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color7_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color7_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color7_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color6_and_color7(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color6_and_color7_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color8(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color8_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color8_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color8_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color7_and_color8(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color7_and_color8_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color8(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color8_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color8_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color8_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color7_and_color8(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color7_and_color8_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color9(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color9_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color9_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color9_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color8_and_color9(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color8_and_color9_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color9(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color9_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color9_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color9_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color8_and_color9(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color8_and_color9_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color10(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color10_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color10_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color10_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color9_and_color10(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color9_and_color10_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color10(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color10_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color10_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color10_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color9_and_color10(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color9_and_color10_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color11(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color11_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color11_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color11_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color10_and_color11(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color10_and_color11_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color11(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color11_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color11_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color11_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color10_and_color11(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color10_and_color11_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color12(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color12_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color12_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color12_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color11_and_color12(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color11_and_color12_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color12(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color12_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color12_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color12_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color11_and_color12(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color11_and_color12_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color13(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color13_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color13_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color13_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color12_and_color13(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color12_and_color13_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color13(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color13_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color13_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color13_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color12_and_color13(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color12_and_color13_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color14(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color14_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color14_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color14_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color13_and_color14(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color13_and_color14_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color14(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color14_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color14_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color14_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color13_and_color14(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color13_and_color14_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color15(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color15_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color15_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color15_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color14_and_color15(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color14_and_color15_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color15(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color15_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color15_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color15_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color14_and_color15(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color14_and_color15_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color16(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color16_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color16_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color16_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color15_and_color16(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color15_and_color16_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color16(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color16_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color16_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color16_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color15_and_color16(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color15_and_color16_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color17(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color17_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color17_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color17_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color16_and_color17(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color16_and_color17_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color17(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color17_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color17_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color17_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color16_and_color17(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color16_and_color17_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color18(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color18_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color18_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color18_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color17_and_color18(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color17_and_color18_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color18(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color18_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color18_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color18_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color17_and_color18(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color17_and_color18_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color19(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color19_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color19_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color19_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color18_and_color19(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color18_and_color19_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color19(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color19_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color19_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color19_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color18_and_color19(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color18_and_color19_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color20(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color20_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color20_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color20_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color19_and_color20(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color19_and_color20_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color20(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color20_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color20_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color20_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color19_and_color20(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color19_and_color20_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color21(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color21_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color21_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color21_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color20_and_color21(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color20_and_color21_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color21(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color21_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color21_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color21_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color20_and_color21(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color20_and_color21_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color22(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color22_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color22_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color22_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color21_and_color22(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color21_and_color22_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color22(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color22_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color22_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color22_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color21_and_color22(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color21_and_color22_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color23(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color23_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color23_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color23_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color22_and_color23(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color22_and_color23_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color23(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color23_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color23_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color23_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color22_and_color23(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color22_and_color23_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color24(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color24_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color24_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color24_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color23_and_color24(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color23_and_color24_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color24(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color24_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color24_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color24_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color23_and_color24(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color23_and_color24_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color25(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color25_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color25_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color25_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color24_and_color25(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color24_and_color25_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color25(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color25_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color25_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color25_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color24_and_color25(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color24_and_color25_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color26(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color26_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color26_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color26_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color25_and_color26(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color25_and_color26_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color26(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color26_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color26_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color26_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color25_and_color26(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color25_and_color26_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color27(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color27_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color27_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color27_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color26_and_color27(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color26_and_color27_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color27(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color27_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color27_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color27_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color26_and_color27(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color26_and_color27_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color28(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color28_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color28_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color28_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color27_and_color28(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color27_and_color28_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color28(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color28_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color28_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color28_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color27_and_color28(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color27_and_color28_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color29(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color29_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color29_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color29_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color28_and_color29(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color28_and_color29_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color29(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color29_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color29_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color29_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color28_and_color29(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color28_and_color29_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color30(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color30_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color30_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color30_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color29_and_color30(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color29_and_color30_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color30(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color30_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color30_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color30_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color29_and_color30(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color29_and_color30_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color31(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color31_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color31_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color31_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color30_and_color31(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color30_and_color31_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color31(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color31_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color31_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color31_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color30_and_color31(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color30_and_color31_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color32(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color32_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color32_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color32_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color31_and_color32(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color31_and_color32_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color32(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color32_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color32_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color32_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color31_and_color32(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color31_and_color32_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color33(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color33_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color33_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color33_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color32_and_color33(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color32_and_color33_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color33(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color33_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color33_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color33_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color32_and_color33(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color32_and_color33_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color34(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color34_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color34_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color34_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color33_and_color34(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color33_and_color34_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color34(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color34_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color34_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color34_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color33_and_color34(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color33_and_color34_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color35(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color35_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color35_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color35_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color34_and_color35(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color34_and_color35_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color35(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color35_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color35_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color35_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color34_and_color35(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color34_and_color35_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color36(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color36_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color36_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color36_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color35_and_color36(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color35_and_color36_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color36(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color36_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color36_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color36_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color35_and_color36(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color35_and_color36_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color37(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color37_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color37_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color37_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_color36_and_color37(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_color36_and_color37_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color37(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color37_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color37_vec3(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color37_vec3_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_color36_and_color37(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_color36_and_color37_glb())
        .map_err(|err| err.to_string())
}

fn demo_textured_color0_glb(vrm1: bool, kind: Color0Fixture) -> Vec<u8> {
    let png = unlit_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let white = [[1.0, 1.0, 1.0, 1.0]; 4];
    let tint = [[1.0, 0.18, 0.18, 1.0]; 4];
    let tint_rgb = [[1.0, 0.18, 0.18]; 4];
    let leftover = [[0.1, 0.9, 0.2, 1.0]; 4];
    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    let color_offset = match kind {
        Color0Fixture::Omitted
        | Color0Fixture::Leftover
        | Color0Fixture::Color1
        | Color0Fixture::Color1Vec3
        | Color0Fixture::Color2
        | Color0Fixture::Color2Vec3
        | Color0Fixture::Color1And2
        | Color0Fixture::Color3
        | Color0Fixture::Color3Vec3
        | Color0Fixture::Color2And3
        | Color0Fixture::Color4
        | Color0Fixture::Color4Vec3
        | Color0Fixture::Color3And4
        | Color0Fixture::Color5
        | Color0Fixture::Color5Vec3
        | Color0Fixture::Color4And5
        | Color0Fixture::Color6
        | Color0Fixture::Color6Vec3
        | Color0Fixture::Color5And6
        | Color0Fixture::Color7
        | Color0Fixture::Color7Vec3
        | Color0Fixture::Color6And7
        | Color0Fixture::Color8
        | Color0Fixture::Color8Vec3
        | Color0Fixture::Color7And8
        | Color0Fixture::Color9
        | Color0Fixture::Color9Vec3
        | Color0Fixture::Color8And9
        | Color0Fixture::Color10
        | Color0Fixture::Color10Vec3
        | Color0Fixture::Color9And10
        | Color0Fixture::Color11
        | Color0Fixture::Color11Vec3
        | Color0Fixture::Color10And11
        | Color0Fixture::Color12
        | Color0Fixture::Color12Vec3
        | Color0Fixture::Color11And12
        | Color0Fixture::Color13
        | Color0Fixture::Color13Vec3
        | Color0Fixture::Color12And13
        | Color0Fixture::Color14
        | Color0Fixture::Color14Vec3
        | Color0Fixture::Color13And14
        | Color0Fixture::Color15
        | Color0Fixture::Color15Vec3
        | Color0Fixture::Color14And15
        | Color0Fixture::Color16
        | Color0Fixture::Color16Vec3
        | Color0Fixture::Color15And16
        | Color0Fixture::Color17
        | Color0Fixture::Color17Vec3
        | Color0Fixture::Color16And17
        | Color0Fixture::Color18
        | Color0Fixture::Color18Vec3
        | Color0Fixture::Color17And18
        | Color0Fixture::Color19
        | Color0Fixture::Color19Vec3
        | Color0Fixture::Color18And19
        | Color0Fixture::Color20
        | Color0Fixture::Color20Vec3
        | Color0Fixture::Color19And20
        | Color0Fixture::Color21
        | Color0Fixture::Color21Vec3
        | Color0Fixture::Color20And21
        | Color0Fixture::Color22
        | Color0Fixture::Color22Vec3
        | Color0Fixture::Color21And22
        | Color0Fixture::Color23
        | Color0Fixture::Color23Vec3
        | Color0Fixture::Color22And23
        | Color0Fixture::Color24
        | Color0Fixture::Color24Vec3
        | Color0Fixture::Color23And24
        | Color0Fixture::Color25
        | Color0Fixture::Color25Vec3
        | Color0Fixture::Color24And25
        | Color0Fixture::Color26
        | Color0Fixture::Color26Vec3
        | Color0Fixture::Color25And26
        | Color0Fixture::Color27
        | Color0Fixture::Color27Vec3
        | Color0Fixture::Color26And27
        | Color0Fixture::Color28
        | Color0Fixture::Color28Vec3
        | Color0Fixture::Color27And28
        | Color0Fixture::Color29
        | Color0Fixture::Color29Vec3
        | Color0Fixture::Color28And29
        | Color0Fixture::Color30
        | Color0Fixture::Color30Vec3
        | Color0Fixture::Color29And30
        | Color0Fixture::Color31
        | Color0Fixture::Color31Vec3
        | Color0Fixture::Color30And31
        | Color0Fixture::Color32
        | Color0Fixture::Color32Vec3
        | Color0Fixture::Color31And32
        | Color0Fixture::Color33
        | Color0Fixture::Color33Vec3
        | Color0Fixture::Color32And33
        | Color0Fixture::Color34
        | Color0Fixture::Color34Vec3
        | Color0Fixture::Color33And34
        | Color0Fixture::Color35
        | Color0Fixture::Color35Vec3
        | Color0Fixture::Color34And35
        | Color0Fixture::Color36
        | Color0Fixture::Color36Vec3
        | Color0Fixture::Color35And36
        | Color0Fixture::Color37
        | Color0Fixture::Color37Vec3
        | Color0Fixture::Color36And37 => None,
        Color0Fixture::White => Some(push_f32s(&mut bin, white.iter().flatten().copied())),
        Color0Fixture::Tint | Color0Fixture::Color0And1 => {
            Some(push_f32s(&mut bin, tint.iter().flatten().copied()))
        }
        Color0Fixture::Vec3 => Some(push_f32s(&mut bin, tint_rgb.iter().flatten().copied())),
    };
    let leftover_offset = if matches!(kind, Color0Fixture::Leftover) {
        Some(push_f32s(&mut bin, leftover.iter().flatten().copied()))
    } else {
        None
    };
    let color1 = [[0.1, 0.9, 0.2, 1.0]; 4];
    let color1_rgb = [[0.1, 0.9, 0.2]; 4];
    let color1_offset = match kind {
        Color0Fixture::Color1 | Color0Fixture::Color0And1 | Color0Fixture::Color1And2 => {
            Some(push_f32s(&mut bin, color1.iter().flatten().copied()))
        }
        Color0Fixture::Color1Vec3 => {
            Some(push_f32s(&mut bin, color1_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color2 = [[0.25, 0.5, 0.8, 1.0]; 4];
    let color2_rgb = [[0.25, 0.5, 0.8]; 4];
    let color2_offset = match kind {
        Color0Fixture::Color2 | Color0Fixture::Color1And2 | Color0Fixture::Color2And3 => {
            Some(push_f32s(&mut bin, color2.iter().flatten().copied()))
        }
        Color0Fixture::Color2Vec3 => {
            Some(push_f32s(&mut bin, color2_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color3 = [[0.5, 0.4, 0.25, 1.0]; 4];
    let color3_rgb = [[0.5, 0.4, 0.25]; 4];
    let color3_offset = match kind {
        Color0Fixture::Color3 | Color0Fixture::Color2And3 | Color0Fixture::Color3And4 => {
            Some(push_f32s(&mut bin, color3.iter().flatten().copied()))
        }
        Color0Fixture::Color3Vec3 => {
            Some(push_f32s(&mut bin, color3_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color4 = [[0.8, 0.2, 0.5, 1.0]; 4];
    let color4_rgb = [[0.8, 0.2, 0.5]; 4];
    let color4_offset = match kind {
        Color0Fixture::Color4 | Color0Fixture::Color3And4 | Color0Fixture::Color4And5 => {
            Some(push_f32s(&mut bin, color4.iter().flatten().copied()))
        }
        Color0Fixture::Color4Vec3 => {
            Some(push_f32s(&mut bin, color4_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color5 = [[0.4, 0.6, 0.2, 1.0]; 4];
    let color5_rgb = [[0.4, 0.6, 0.2]; 4];
    let color5_offset = match kind {
        Color0Fixture::Color5 | Color0Fixture::Color4And5 | Color0Fixture::Color5And6 => {
            Some(push_f32s(&mut bin, color5.iter().flatten().copied()))
        }
        Color0Fixture::Color5Vec3 => {
            Some(push_f32s(&mut bin, color5_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color6 = [[0.5, 0.25, 0.8, 1.0]; 4];
    let color6_rgb = [[0.5, 0.25, 0.8]; 4];
    let color6_offset = match kind {
        Color0Fixture::Color6 | Color0Fixture::Color5And6 | Color0Fixture::Color6And7 => {
            Some(push_f32s(&mut bin, color6.iter().flatten().copied()))
        }
        Color0Fixture::Color6Vec3 => {
            Some(push_f32s(&mut bin, color6_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color7 = [[0.25, 0.8, 0.4, 1.0]; 4];
    let color7_rgb = [[0.25, 0.8, 0.4]; 4];
    let color7_offset = match kind {
        Color0Fixture::Color7 | Color0Fixture::Color6And7 | Color0Fixture::Color7And8 => {
            Some(push_f32s(&mut bin, color7.iter().flatten().copied()))
        }
        Color0Fixture::Color7Vec3 => {
            Some(push_f32s(&mut bin, color7_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color8 = [[0.8, 0.5, 0.25, 1.0]; 4];
    let color8_rgb = [[0.8, 0.5, 0.25]; 4];
    let color8_offset = match kind {
        Color0Fixture::Color8 | Color0Fixture::Color7And8 | Color0Fixture::Color8And9 => {
            Some(push_f32s(&mut bin, color8.iter().flatten().copied()))
        }
        Color0Fixture::Color8Vec3 => {
            Some(push_f32s(&mut bin, color8_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color9 = [[0.5, 0.4, 0.8, 1.0]; 4];
    let color9_rgb = [[0.5, 0.4, 0.8]; 4];
    let color9_offset = match kind {
        Color0Fixture::Color9 | Color0Fixture::Color8And9 | Color0Fixture::Color9And10 => {
            Some(push_f32s(&mut bin, color9.iter().flatten().copied()))
        }
        Color0Fixture::Color9Vec3 => {
            Some(push_f32s(&mut bin, color9_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color10 = [[0.4, 0.8, 0.5, 1.0]; 4];
    let color10_rgb = [[0.4, 0.8, 0.5]; 4];
    let color10_offset = match kind {
        Color0Fixture::Color10 | Color0Fixture::Color9And10 | Color0Fixture::Color10And11 => {
            Some(push_f32s(&mut bin, color10.iter().flatten().copied()))
        }
        Color0Fixture::Color10Vec3 => {
            Some(push_f32s(&mut bin, color10_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color11 = [[0.8, 0.4, 0.25, 1.0]; 4];
    let color11_rgb = [[0.8, 0.4, 0.25]; 4];
    let color11_offset = match kind {
        Color0Fixture::Color11 | Color0Fixture::Color10And11 | Color0Fixture::Color11And12 => {
            Some(push_f32s(&mut bin, color11.iter().flatten().copied()))
        }
        Color0Fixture::Color11Vec3 => {
            Some(push_f32s(&mut bin, color11_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color12 = [[0.5, 0.25, 0.4, 1.0]; 4];
    let color12_rgb = [[0.5, 0.25, 0.4]; 4];
    let color12_offset = match kind {
        Color0Fixture::Color12 | Color0Fixture::Color11And12 | Color0Fixture::Color12And13 => {
            Some(push_f32s(&mut bin, color12.iter().flatten().copied()))
        }
        Color0Fixture::Color12Vec3 => {
            Some(push_f32s(&mut bin, color12_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color13 = [[0.4, 0.5, 0.8, 1.0]; 4];
    let color13_rgb = [[0.4, 0.5, 0.8]; 4];
    let color13_offset = match kind {
        Color0Fixture::Color13 | Color0Fixture::Color12And13 | Color0Fixture::Color13And14 => {
            Some(push_f32s(&mut bin, color13.iter().flatten().copied()))
        }
        Color0Fixture::Color13Vec3 => {
            Some(push_f32s(&mut bin, color13_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color14 = [[0.8, 0.5, 0.4, 1.0]; 4];
    let color14_rgb = [[0.8, 0.5, 0.4]; 4];
    let color14_offset = match kind {
        Color0Fixture::Color14 | Color0Fixture::Color13And14 | Color0Fixture::Color14And15 => {
            Some(push_f32s(&mut bin, color14.iter().flatten().copied()))
        }
        Color0Fixture::Color14Vec3 => {
            Some(push_f32s(&mut bin, color14_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color15 = [[0.5, 0.8, 0.4, 1.0]; 4];
    let color15_rgb = [[0.5, 0.8, 0.4]; 4];
    let color15_offset = match kind {
        Color0Fixture::Color15 | Color0Fixture::Color14And15 | Color0Fixture::Color15And16 => {
            Some(push_f32s(&mut bin, color15.iter().flatten().copied()))
        }
        Color0Fixture::Color15Vec3 => {
            Some(push_f32s(&mut bin, color15_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color16 = [[0.4, 0.25, 0.8, 1.0]; 4];
    let color16_rgb = [[0.4, 0.25, 0.8]; 4];
    let color16_offset = match kind {
        Color0Fixture::Color16 | Color0Fixture::Color15And16 | Color0Fixture::Color16And17 => {
            Some(push_f32s(&mut bin, color16.iter().flatten().copied()))
        }
        Color0Fixture::Color16Vec3 => {
            Some(push_f32s(&mut bin, color16_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color17 = [[0.5, 0.8, 0.25, 1.0]; 4];
    let color17_rgb = [[0.5, 0.8, 0.25]; 4];
    let color17_offset = match kind {
        Color0Fixture::Color17 | Color0Fixture::Color16And17 | Color0Fixture::Color17And18 => {
            Some(push_f32s(&mut bin, color17.iter().flatten().copied()))
        }
        Color0Fixture::Color17Vec3 => {
            Some(push_f32s(&mut bin, color17_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color18 = [[0.4, 0.25, 0.8, 1.0]; 4];
    let color18_rgb = [[0.4, 0.25, 0.8]; 4];
    let color18_offset = match kind {
        Color0Fixture::Color18 | Color0Fixture::Color17And18 | Color0Fixture::Color18And19 => {
            Some(push_f32s(&mut bin, color18.iter().flatten().copied()))
        }
        Color0Fixture::Color18Vec3 => {
            Some(push_f32s(&mut bin, color18_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color19 = [[0.5, 0.8, 0.25, 1.0]; 4];
    let color19_rgb = [[0.5, 0.8, 0.25]; 4];
    let color19_offset = match kind {
        Color0Fixture::Color19 | Color0Fixture::Color18And19 | Color0Fixture::Color19And20 => {
            Some(push_f32s(&mut bin, color19.iter().flatten().copied()))
        }
        Color0Fixture::Color19Vec3 => {
            Some(push_f32s(&mut bin, color19_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color20 = [[0.4, 0.25, 0.8, 1.0]; 4];
    let color20_rgb = [[0.4, 0.25, 0.8]; 4];
    let color20_offset = match kind {
        Color0Fixture::Color20 | Color0Fixture::Color19And20 | Color0Fixture::Color20And21 => {
            Some(push_f32s(&mut bin, color20.iter().flatten().copied()))
        }
        Color0Fixture::Color20Vec3 => {
            Some(push_f32s(&mut bin, color20_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color21 = [[0.5, 0.8, 0.25, 1.0]; 4];
    let color21_rgb = [[0.5, 0.8, 0.25]; 4];
    let color21_offset = match kind {
        Color0Fixture::Color21 | Color0Fixture::Color20And21 | Color0Fixture::Color21And22 => {
            Some(push_f32s(&mut bin, color21.iter().flatten().copied()))
        }
        Color0Fixture::Color21Vec3 => {
            Some(push_f32s(&mut bin, color21_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color22 = [[0.4, 0.25, 0.8, 1.0]; 4];
    let color22_rgb = [[0.4, 0.25, 0.8]; 4];
    let color22_offset = match kind {
        Color0Fixture::Color22 | Color0Fixture::Color21And22 | Color0Fixture::Color22And23 => {
            Some(push_f32s(&mut bin, color22.iter().flatten().copied()))
        }
        Color0Fixture::Color22Vec3 => {
            Some(push_f32s(&mut bin, color22_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color23 = [[0.5, 0.8, 0.25, 1.0]; 4];
    let color23_rgb = [[0.5, 0.8, 0.25]; 4];
    let color23_offset = match kind {
        Color0Fixture::Color23 | Color0Fixture::Color22And23 | Color0Fixture::Color23And24 => {
            Some(push_f32s(&mut bin, color23.iter().flatten().copied()))
        }
        Color0Fixture::Color23Vec3 => {
            Some(push_f32s(&mut bin, color23_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color24 = [[0.4, 0.25, 0.8, 1.0]; 4];
    let color24_rgb = [[0.4, 0.25, 0.8]; 4];
    let color24_offset = match kind {
        Color0Fixture::Color24 | Color0Fixture::Color23And24 | Color0Fixture::Color24And25 => {
            Some(push_f32s(&mut bin, color24.iter().flatten().copied()))
        }
        Color0Fixture::Color24Vec3 => {
            Some(push_f32s(&mut bin, color24_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color25 = [[0.5, 0.8, 0.25, 1.0]; 4];
    let color25_rgb = [[0.5, 0.8, 0.25]; 4];
    let color25_offset = match kind {
        Color0Fixture::Color25 | Color0Fixture::Color24And25 | Color0Fixture::Color25And26 => {
            Some(push_f32s(&mut bin, color25.iter().flatten().copied()))
        }
        Color0Fixture::Color25Vec3 => {
            Some(push_f32s(&mut bin, color25_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color26 = [[0.4, 0.25, 0.8, 1.0]; 4];
    let color26_rgb = [[0.4, 0.25, 0.8]; 4];
    let color26_offset = match kind {
        Color0Fixture::Color26 | Color0Fixture::Color25And26 | Color0Fixture::Color26And27 => {
            Some(push_f32s(&mut bin, color26.iter().flatten().copied()))
        }
        Color0Fixture::Color26Vec3 => {
            Some(push_f32s(&mut bin, color26_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color27 = [[0.5, 0.8, 0.25, 1.0]; 4];
    let color27_rgb = [[0.5, 0.8, 0.25]; 4];
    let color27_offset = match kind {
        Color0Fixture::Color27 | Color0Fixture::Color26And27 | Color0Fixture::Color27And28 => {
            Some(push_f32s(&mut bin, color27.iter().flatten().copied()))
        }
        Color0Fixture::Color27Vec3 => {
            Some(push_f32s(&mut bin, color27_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color28 = [[0.4, 0.25, 0.8, 1.0]; 4];
    let color28_rgb = [[0.4, 0.25, 0.8]; 4];
    let color28_offset = match kind {
        Color0Fixture::Color28 | Color0Fixture::Color27And28 | Color0Fixture::Color28And29 => {
            Some(push_f32s(&mut bin, color28.iter().flatten().copied()))
        }
        Color0Fixture::Color28Vec3 => {
            Some(push_f32s(&mut bin, color28_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color29 = [[0.5, 0.8, 0.25, 1.0]; 4];
    let color29_rgb = [[0.5, 0.8, 0.25]; 4];
    let color29_offset = match kind {
        Color0Fixture::Color29 | Color0Fixture::Color28And29 | Color0Fixture::Color29And30 => {
            Some(push_f32s(&mut bin, color29.iter().flatten().copied()))
        }
        Color0Fixture::Color29Vec3 => {
            Some(push_f32s(&mut bin, color29_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color30 = [[0.4, 0.25, 0.8, 1.0]; 4];
    let color30_rgb = [[0.4, 0.25, 0.8]; 4];
    let color30_offset = match kind {
        Color0Fixture::Color30 | Color0Fixture::Color29And30 | Color0Fixture::Color30And31 => {
            Some(push_f32s(&mut bin, color30.iter().flatten().copied()))
        }
        Color0Fixture::Color30Vec3 => {
            Some(push_f32s(&mut bin, color30_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color31 = [[0.5, 0.8, 0.25, 1.0]; 4];
    let color31_rgb = [[0.5, 0.8, 0.25]; 4];
    let color31_offset = match kind {
        Color0Fixture::Color31 | Color0Fixture::Color30And31 | Color0Fixture::Color31And32 => {
            Some(push_f32s(&mut bin, color31.iter().flatten().copied()))
        }
        Color0Fixture::Color31Vec3 => {
            Some(push_f32s(&mut bin, color31_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color32 = [[0.4, 0.25, 0.8, 1.0]; 4];
    let color32_rgb = [[0.4, 0.25, 0.8]; 4];
    let color32_offset = match kind {
        Color0Fixture::Color32 | Color0Fixture::Color31And32 | Color0Fixture::Color32And33 => {
            Some(push_f32s(&mut bin, color32.iter().flatten().copied()))
        }
        Color0Fixture::Color32Vec3 => {
            Some(push_f32s(&mut bin, color32_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color33 = [[0.5, 0.8, 0.25, 1.0]; 4];
    let color33_rgb = [[0.5, 0.8, 0.25]; 4];
    let color33_offset = match kind {
        Color0Fixture::Color33 | Color0Fixture::Color32And33 | Color0Fixture::Color33And34 => {
            Some(push_f32s(&mut bin, color33.iter().flatten().copied()))
        }
        Color0Fixture::Color33Vec3 => {
            Some(push_f32s(&mut bin, color33_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color34 = [[0.4, 0.25, 0.8, 1.0]; 4];
    let color34_rgb = [[0.4, 0.25, 0.8]; 4];
    let color34_offset = match kind {
        Color0Fixture::Color34 | Color0Fixture::Color33And34 | Color0Fixture::Color34And35 => {
            Some(push_f32s(&mut bin, color34.iter().flatten().copied()))
        }
        Color0Fixture::Color34Vec3 => {
            Some(push_f32s(&mut bin, color34_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color35 = [[0.8, 0.5, 0.25, 1.0]; 4];
    let color35_rgb = [[0.8, 0.5, 0.25]; 4];
    let color35_offset = match kind {
        Color0Fixture::Color35 | Color0Fixture::Color34And35 | Color0Fixture::Color35And36 => {
            Some(push_f32s(&mut bin, color35.iter().flatten().copied()))
        }
        Color0Fixture::Color35Vec3 => {
            Some(push_f32s(&mut bin, color35_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color36 = [[0.5, 0.4, 0.8, 1.0]; 4];
    let color36_rgb = [[0.5, 0.4, 0.8]; 4];
    let color36_offset = match kind {
        Color0Fixture::Color36 | Color0Fixture::Color35And36 | Color0Fixture::Color36And37 => {
            Some(push_f32s(&mut bin, color36.iter().flatten().copied()))
        }
        Color0Fixture::Color36Vec3 => {
            Some(push_f32s(&mut bin, color36_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    let color37 = [[0.25, 0.8, 0.5, 1.0]; 4];
    let color37_rgb = [[0.25, 0.8, 0.5]; 4];
    let color37_offset = match kind {
        Color0Fixture::Color37 | Color0Fixture::Color36And37 => {
            Some(push_f32s(&mut bin, color37.iter().flatten().copied()))
        }
        Color0Fixture::Color37Vec3 => {
            Some(push_f32s(&mut bin, color37_rgb.iter().flatten().copied()))
        }
        _ => None,
    };
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let mut attributes = json!({ "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 });
    let mut accessors = vec![
        json!({ "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] }),
        json!({ "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" }),
        json!({ "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" }),
        json!({ "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" }),
    ];
    let mut buffer_views = vec![
        json!({ "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 }),
        json!({ "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 }),
        json!({ "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 }),
        json!({ "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 }),
    ];
    if let Some(offset) = color_offset {
        let accessor_index = accessors.len();
        attributes["COLOR_0"] = json!(accessor_index);
        if matches!(kind, Color0Fixture::Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color1_offset {
        attributes["COLOR_1"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color1Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color2_offset {
        attributes["COLOR_2"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color2Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color3_offset {
        attributes["COLOR_3"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color3Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color4_offset {
        attributes["COLOR_4"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color4Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color5_offset {
        attributes["COLOR_5"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color5Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color6_offset {
        attributes["COLOR_6"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color6Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color7_offset {
        attributes["COLOR_7"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color7Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color8_offset {
        attributes["COLOR_8"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color8Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color9_offset {
        attributes["COLOR_9"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color9Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color10_offset {
        attributes["COLOR_10"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color10Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color11_offset {
        attributes["COLOR_11"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color11Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color12_offset {
        attributes["COLOR_12"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color12Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color13_offset {
        attributes["COLOR_13"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color13Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color14_offset {
        attributes["COLOR_14"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color14Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color15_offset {
        attributes["COLOR_15"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color15Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color16_offset {
        attributes["COLOR_16"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color16Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color17_offset {
        attributes["COLOR_17"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color17Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color18_offset {
        attributes["COLOR_18"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color18Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color19_offset {
        attributes["COLOR_19"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color19Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color20_offset {
        attributes["COLOR_20"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color20Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color21_offset {
        attributes["COLOR_21"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color21Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color22_offset {
        attributes["COLOR_22"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color22Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color23_offset {
        attributes["COLOR_23"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color23Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color24_offset {
        attributes["COLOR_24"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color24Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color25_offset {
        attributes["COLOR_25"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color25Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color26_offset {
        attributes["COLOR_26"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color26Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color27_offset {
        attributes["COLOR_27"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color27Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color28_offset {
        attributes["COLOR_28"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color28Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color29_offset {
        attributes["COLOR_29"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color29Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color30_offset {
        attributes["COLOR_30"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color30Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color31_offset {
        attributes["COLOR_31"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color31Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color32_offset {
        attributes["COLOR_32"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color32Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color33_offset {
        attributes["COLOR_33"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color33Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color34_offset {
        attributes["COLOR_34"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color34Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color35_offset {
        attributes["COLOR_35"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color35Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color36_offset {
        attributes["COLOR_36"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color36Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = color37_offset {
        attributes["COLOR_37"] = json!(accessors.len());
        if matches!(kind, Color0Fixture::Color37Vec3) {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC3"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 48,
                "target": 34962
            }));
        } else {
            accessors.push(json!({
                "bufferView": buffer_views.len(),
                "componentType": 5126,
                "count": 4,
                "type": "VEC4"
            }));
            buffer_views.push(json!({
                "buffer": 0,
                "byteOffset": offset,
                "byteLength": 64,
                "target": 34962
            }));
        }
    }
    if let Some(offset) = leftover_offset {
        attributes["COLOR_38"] = json!(accessors.len());
        accessors.push(json!({
            "bufferView": buffer_views.len(),
            "componentType": 5126,
            "count": 4,
            "type": "VEC4"
        }));
        buffer_views.push(json!({
            "buffer": 0,
            "byteOffset": offset,
            "byteLength": 64,
            "target": 34962
        }));
    }
    let image_view = buffer_views.len();
    buffer_views.push(json!({
        "buffer": 0,
        "byteOffset": png_offset,
        "byteLength": png.len()
    }));

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-color0" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [{ "mesh": 0, "name": "Head" }],
        "meshes": [{
            "name": "Face",
            "primitives": [{
                "attributes": attributes,
                "indices": 3,
                "material": 0
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": image_view, "mimeType": "image/png" }],
        "accessors": accessors,
        "bufferViews": buffer_views,
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm"]);
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 COLOR_0" }
            }
        });
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM COLOR_0" },
                "materialProperties": [{
                    "name": "FaceMat",
                    "shader": "VRM/MToon"
                }]
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn demo_textured_unlit_glb(vrm1: bool, kind: UnlitFixture) -> Vec<u8> {
    let png = unlit_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    // Tilt normals away from the light so lit playback darkens the face.
    let normals = [[0.9, 0.0, 0.2]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-unlit" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [{ "mesh": 0, "name": "Head" }],
        "meshes": [{
            "name": "Face",
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 4, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm"]);
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Unlit" }
            }
        });
        match kind {
            UnlitFixture::Unlit => {
                json["extensionsUsed"] = json!(["VRMC_vrm", "KHR_materials_unlit"]);
                json["materials"][0]["extensions"] = json!({
                    "KHR_materials_unlit": {}
                });
            }
            UnlitFixture::Leftover => {
                json["extensionsUsed"] = json!(["VRMC_vrm", "VRM"]);
                json["extensions"]["VRM"] = json!({
                    "materialProperties": [{
                        "name": "FaceMat",
                        "shader": "VRM/UnlitTexture"
                    }]
                });
            }
            UnlitFixture::Omitted => {}
        }
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        let shader = match kind {
            UnlitFixture::Unlit => "VRM/UnlitTexture",
            UnlitFixture::Omitted | UnlitFixture::Leftover => "VRM/MToon",
        };
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Unlit" },
                "materialProperties": [{
                    "name": "FaceMat",
                    "shader": shader
                }]
            }
        });
        if matches!(kind, UnlitFixture::Leftover) {
            json["extensionsUsed"] = json!(["VRM", "KHR_materials_unlit"]);
            json["materials"][0]["extensions"] = json!({
                "KHR_materials_unlit": {}
            });
        }
    }
    pack_glb(&json.to_string(), &bin)
}

fn unlit_png() -> Vec<u8> {
    let image = RgbaImage::from_pixel(8, 8, Rgba([232, 196, 64, 255]));
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("encode unlit fixture png");
    png
}

#[derive(Clone, Copy)]
enum OcclusionFixture {
    Omitted,
    Dark,
    White,
    StrengthZero,
    Leftover,
}

pub fn demo_textured_vrm_occlusion_omitted_glb() -> Vec<u8> {
    demo_textured_occlusion_glb(false, OcclusionFixture::Omitted)
}

pub fn demo_textured_vrm_occlusion_glb() -> Vec<u8> {
    demo_textured_occlusion_glb(false, OcclusionFixture::Dark)
}

pub fn demo_textured_vrm_occlusion_white_glb() -> Vec<u8> {
    demo_textured_occlusion_glb(false, OcclusionFixture::White)
}

pub fn demo_textured_vrm_occlusion_zero_glb() -> Vec<u8> {
    demo_textured_occlusion_glb(false, OcclusionFixture::StrengthZero)
}

pub fn demo_textured_vrm_occlusion_leftover_glb() -> Vec<u8> {
    demo_textured_occlusion_glb(false, OcclusionFixture::Leftover)
}

pub fn demo_textured_vrm1_occlusion_omitted_glb() -> Vec<u8> {
    demo_textured_occlusion_glb(true, OcclusionFixture::Omitted)
}

pub fn demo_textured_vrm1_occlusion_glb() -> Vec<u8> {
    demo_textured_occlusion_glb(true, OcclusionFixture::Dark)
}

pub fn demo_textured_vrm1_occlusion_white_glb() -> Vec<u8> {
    demo_textured_occlusion_glb(true, OcclusionFixture::White)
}

pub fn demo_textured_vrm1_occlusion_zero_glb() -> Vec<u8> {
    demo_textured_occlusion_glb(true, OcclusionFixture::StrengthZero)
}

pub fn demo_textured_vrm1_occlusion_leftover_glb() -> Vec<u8> {
    demo_textured_occlusion_glb(true, OcclusionFixture::Leftover)
}

pub fn write_demo_textured_vrm_occlusion_omitted(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_occlusion_omitted_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_occlusion(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_occlusion_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_occlusion_white(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_occlusion_white_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_occlusion_zero(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_occlusion_zero_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_occlusion_leftover(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_occlusion_leftover_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_occlusion_omitted(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_occlusion_omitted_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_occlusion(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_occlusion_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_occlusion_white(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_occlusion_white_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_occlusion_zero(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_occlusion_zero_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_occlusion_leftover(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_occlusion_leftover_glb()).map_err(|err| err.to_string())
}

fn demo_textured_occlusion_glb(vrm1: bool, kind: OcclusionFixture) -> Vec<u8> {
    let png = unlit_png();
    let occlusion = occlusion_png(match kind {
        OcclusionFixture::White => 255,
        _ => 0,
    });
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);
    let occlusion_offset = bin.len();
    bin.extend_from_slice(&occlusion);
    pad4(&mut bin);

    let with_map = matches!(
        kind,
        OcclusionFixture::Dark | OcclusionFixture::White | OcclusionFixture::StrengthZero
    );
    let mut textures = vec![json!({ "source": 0 })];
    let mut images = vec![json!({ "bufferView": 4, "mimeType": "image/png" })];
    let mut buffer_views = vec![
        json!({ "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 }),
        json!({ "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 }),
        json!({ "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 }),
        json!({ "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 }),
        json!({ "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }),
    ];
    if with_map || matches!(kind, OcclusionFixture::Leftover) {
        textures.push(json!({ "source": 1 }));
        images.push(json!({ "bufferView": 5, "mimeType": "image/png" }));
        buffer_views.push(json!({
            "buffer": 0,
            "byteOffset": occlusion_offset,
            "byteLength": occlusion.len()
        }));
    }

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-occlusion" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [{ "mesh": 0, "name": "Head" }],
        "meshes": [{
            "name": "Face",
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": textures,
        "images": images,
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" }
        ],
        "bufferViews": buffer_views,
        "buffers": [{ "byteLength": bin.len() }]
    });
    if with_map {
        let mut occlusion_info = json!({ "index": 1 });
        if matches!(kind, OcclusionFixture::StrengthZero) {
            occlusion_info["strength"] = json!(0.0);
        }
        json["materials"][0]["occlusionTexture"] = occlusion_info;
    }
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm", "VRMC_materials_mtoon"]);
        json["materials"][0]["extensions"] = json!({
            "VRMC_materials_mtoon": { "specVersion": "1.0" }
        });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Occlusion" }
            }
        });
        if matches!(kind, OcclusionFixture::Leftover) {
            json["extensionsUsed"] = json!(["VRMC_vrm", "VRMC_materials_mtoon", "VRM"]);
            json["extensions"]["VRM"] = json!({
                "materialProperties": [{
                    "name": "FaceMat",
                    "shader": "VRM/MToon",
                    "textureProperties": { "_OcclusionMap": 1 },
                    "floatProperties": { "_IndirectLightIntensity": 0.0 }
                }]
            });
        }
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        let mut texture_properties = json!({});
        if matches!(kind, OcclusionFixture::Leftover) {
            texture_properties["_OcclusionMap"] = json!(1);
        }
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Occlusion" },
                "materialProperties": [{
                    "name": "FaceMat",
                    "shader": "VRM/MToon",
                    "floatProperties": { "_IndirectLightIntensity": 0.0 },
                    "textureProperties": texture_properties
                }]
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

#[derive(Clone, Copy)]
enum MetallicRoughnessFixture {
    Omitted,
    Shiny,
    Rough,
    Leftover,
    Factors,
    FactorsRough,
}

pub fn demo_textured_vrm_metallic_roughness_omitted_glb() -> Vec<u8> {
    demo_textured_metallic_roughness_glb(false, MetallicRoughnessFixture::Omitted)
}

pub fn demo_textured_vrm_metallic_roughness_glb() -> Vec<u8> {
    demo_textured_metallic_roughness_glb(false, MetallicRoughnessFixture::Shiny)
}

pub fn demo_textured_vrm_metallic_roughness_rough_glb() -> Vec<u8> {
    demo_textured_metallic_roughness_glb(false, MetallicRoughnessFixture::Rough)
}

pub fn demo_textured_vrm_metallic_roughness_leftover_glb() -> Vec<u8> {
    demo_textured_metallic_roughness_glb(false, MetallicRoughnessFixture::Leftover)
}

pub fn demo_textured_vrm_metallic_roughness_factors_glb() -> Vec<u8> {
    demo_textured_metallic_roughness_glb(false, MetallicRoughnessFixture::Factors)
}

pub fn demo_textured_vrm_metallic_roughness_factors_rough_glb() -> Vec<u8> {
    demo_textured_metallic_roughness_glb(false, MetallicRoughnessFixture::FactorsRough)
}

pub fn demo_textured_vrm1_metallic_roughness_omitted_glb() -> Vec<u8> {
    demo_textured_metallic_roughness_glb(true, MetallicRoughnessFixture::Omitted)
}

pub fn demo_textured_vrm1_metallic_roughness_glb() -> Vec<u8> {
    demo_textured_metallic_roughness_glb(true, MetallicRoughnessFixture::Shiny)
}

pub fn demo_textured_vrm1_metallic_roughness_rough_glb() -> Vec<u8> {
    demo_textured_metallic_roughness_glb(true, MetallicRoughnessFixture::Rough)
}

pub fn demo_textured_vrm1_metallic_roughness_leftover_glb() -> Vec<u8> {
    demo_textured_metallic_roughness_glb(true, MetallicRoughnessFixture::Leftover)
}

pub fn demo_textured_vrm1_metallic_roughness_factors_glb() -> Vec<u8> {
    demo_textured_metallic_roughness_glb(true, MetallicRoughnessFixture::Factors)
}

pub fn demo_textured_vrm1_metallic_roughness_factors_rough_glb() -> Vec<u8> {
    demo_textured_metallic_roughness_glb(true, MetallicRoughnessFixture::FactorsRough)
}

pub fn write_demo_textured_vrm_metallic_roughness_omitted(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_metallic_roughness_omitted_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_metallic_roughness(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_metallic_roughness_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_metallic_roughness_rough(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_metallic_roughness_rough_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_metallic_roughness_leftover(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_metallic_roughness_leftover_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_metallic_roughness_factors(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_metallic_roughness_factors_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_metallic_roughness_factors_rough(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(
        path,
        demo_textured_vrm_metallic_roughness_factors_rough_glb(),
    )
    .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_metallic_roughness_omitted(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_metallic_roughness_omitted_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_metallic_roughness(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_metallic_roughness_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_metallic_roughness_rough(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_metallic_roughness_rough_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_metallic_roughness_leftover(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_metallic_roughness_leftover_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_metallic_roughness_factors(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_metallic_roughness_factors_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_metallic_roughness_factors_rough(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(
        path,
        demo_textured_vrm1_metallic_roughness_factors_rough_glb(),
    )
    .map_err(|err| err.to_string())
}

fn demo_textured_metallic_roughness_glb(vrm1: bool, kind: MetallicRoughnessFixture) -> Vec<u8> {
    let png = unlit_png();
    let map = match kind {
        MetallicRoughnessFixture::Shiny => metallic_roughness_png(0, 255),
        _ => metallic_roughness_png(255, 0),
    };
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);
    let map_offset = bin.len();
    bin.extend_from_slice(&map);
    pad4(&mut bin);

    let with_map = matches!(
        kind,
        MetallicRoughnessFixture::Shiny | MetallicRoughnessFixture::Rough
    );
    let mut textures = vec![json!({ "source": 0 })];
    let mut images = vec![json!({ "bufferView": 4, "mimeType": "image/png" })];
    let mut buffer_views = vec![
        json!({ "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 }),
        json!({ "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 }),
        json!({ "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 }),
        json!({ "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 }),
        json!({ "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }),
    ];
    if with_map || matches!(kind, MetallicRoughnessFixture::Leftover) {
        textures.push(json!({ "source": 1 }));
        images.push(json!({ "bufferView": 5, "mimeType": "image/png" }));
        buffer_views.push(json!({
            "buffer": 0,
            "byteOffset": map_offset,
            "byteLength": map.len()
        }));
    }

    let declare_factors = matches!(
        kind,
        MetallicRoughnessFixture::Shiny
            | MetallicRoughnessFixture::Rough
            | MetallicRoughnessFixture::Factors
            | MetallicRoughnessFixture::FactorsRough
    );
    let (metallic, roughness) = match kind {
        MetallicRoughnessFixture::Shiny | MetallicRoughnessFixture::Factors => (1.0, 0.0),
        MetallicRoughnessFixture::FactorsRough => (1.0, 1.0),
        _ => (0.0, 1.0),
    };
    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-metallic-roughness" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [{ "mesh": 0, "name": "Head" }],
        "meshes": [{
            "name": "Face",
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 }
            }
        }],
        "textures": textures,
        "images": images,
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" }
        ],
        "bufferViews": buffer_views,
        "buffers": [{ "byteLength": bin.len() }]
    });
    if declare_factors {
        json["materials"][0]["pbrMetallicRoughness"]["metallicFactor"] = json!(metallic);
        json["materials"][0]["pbrMetallicRoughness"]["roughnessFactor"] = json!(roughness);
    }
    if with_map {
        json["materials"][0]["pbrMetallicRoughness"]["metallicRoughnessTexture"] =
            json!({ "index": 1 });
    }
    if vrm1 {
        json["extensionsUsed"] = json!(["VRMC_vrm", "VRMC_materials_mtoon"]);
        json["materials"][0]["extensions"] = json!({
            "VRMC_materials_mtoon": { "specVersion": "1.0" }
        });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Metallic Roughness" }
            }
        });
        if matches!(kind, MetallicRoughnessFixture::Leftover) {
            json["extensionsUsed"] = json!(["VRMC_vrm", "VRMC_materials_mtoon", "VRM"]);
            json["extensions"]["VRM"] = json!({
                "materialProperties": [{
                    "name": "FaceMat",
                    "shader": "VRM/MToon",
                    "textureProperties": { "_MetallicGlossMap": 1 }
                }]
            });
        }
    } else {
        json["extensionsUsed"] = json!(["VRM"]);
        let mut texture_properties = json!({});
        if matches!(kind, MetallicRoughnessFixture::Leftover) {
            texture_properties["_MetallicGlossMap"] = json!(1);
        }
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Metallic Roughness" },
                "materialProperties": [{
                    "name": "FaceMat",
                    "shader": "VRM/MToon",
                    "textureProperties": texture_properties
                }]
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

fn metallic_roughness_png(roughness: u8, metallic: u8) -> Vec<u8> {
    let image = RgbaImage::from_pixel(8, 8, Rgba([0, roughness, metallic, 255]));
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("encode metallic-roughness fixture png");
    png
}

fn occlusion_png(value: u8) -> Vec<u8> {
    let image = RgbaImage::from_pixel(8, 8, Rgba([value, value, value, 255]));
    let mut png = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
        .expect("encode occlusion fixture png");
    png
}

fn pad4(bin: &mut Vec<u8>) {
    while bin.len() % 4 != 0 {
        bin.push(0);
    }
}

#[derive(Clone, Copy)]
enum TextureTransformFixture {
    Omitted,
    Offset,
    Identity,
    Rotate,
    Leftover,
    Secondary,
}

pub fn demo_textured_vrm_texture_transform_omitted_glb() -> Vec<u8> {
    demo_textured_texture_transform_glb(false, TextureTransformFixture::Omitted)
}

pub fn demo_textured_vrm_texture_transform_glb() -> Vec<u8> {
    demo_textured_texture_transform_glb(false, TextureTransformFixture::Offset)
}

pub fn demo_textured_vrm_texture_transform_identity_glb() -> Vec<u8> {
    demo_textured_texture_transform_glb(false, TextureTransformFixture::Identity)
}

pub fn demo_textured_vrm_texture_transform_rotate_glb() -> Vec<u8> {
    demo_textured_texture_transform_glb(false, TextureTransformFixture::Rotate)
}

pub fn demo_textured_vrm_texture_transform_leftover_glb() -> Vec<u8> {
    demo_textured_texture_transform_glb(false, TextureTransformFixture::Leftover)
}

pub fn demo_textured_vrm_texture_transform_secondary_glb() -> Vec<u8> {
    demo_textured_texture_transform_glb(false, TextureTransformFixture::Secondary)
}

pub fn demo_textured_vrm1_texture_transform_omitted_glb() -> Vec<u8> {
    demo_textured_texture_transform_glb(true, TextureTransformFixture::Omitted)
}

pub fn demo_textured_vrm1_texture_transform_glb() -> Vec<u8> {
    demo_textured_texture_transform_glb(true, TextureTransformFixture::Offset)
}

pub fn demo_textured_vrm1_texture_transform_identity_glb() -> Vec<u8> {
    demo_textured_texture_transform_glb(true, TextureTransformFixture::Identity)
}

pub fn demo_textured_vrm1_texture_transform_rotate_glb() -> Vec<u8> {
    demo_textured_texture_transform_glb(true, TextureTransformFixture::Rotate)
}

pub fn demo_textured_vrm1_texture_transform_leftover_glb() -> Vec<u8> {
    demo_textured_texture_transform_glb(true, TextureTransformFixture::Leftover)
}

pub fn demo_textured_vrm1_texture_transform_secondary_glb() -> Vec<u8> {
    demo_textured_texture_transform_glb(true, TextureTransformFixture::Secondary)
}

pub fn write_demo_textured_vrm_texture_transform_omitted(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texture_transform_omitted_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texture_transform(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texture_transform_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texture_transform_identity(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texture_transform_identity_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texture_transform_rotate(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texture_transform_rotate_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texture_transform_leftover(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texture_transform_leftover_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texture_transform_secondary(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texture_transform_secondary_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texture_transform_omitted(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texture_transform_omitted_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texture_transform(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texture_transform_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texture_transform_identity(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texture_transform_identity_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texture_transform_rotate(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texture_transform_rotate_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texture_transform_leftover(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texture_transform_leftover_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texture_transform_secondary(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texture_transform_secondary_glb())
        .map_err(|err| err.to_string())
}

fn demo_textured_texture_transform_glb(vrm1: bool, kind: TextureTransformFixture) -> Vec<u8> {
    let png = sampler_split_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);
    let map = metallic_roughness_png(255, 0);
    let map_offset = bin.len();
    bin.extend_from_slice(&map);
    pad4(&mut bin);

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-texture-transform" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [{ "mesh": 0, "name": "Head" }],
        "meshes": [{
            "name": "Face",
            "primitives": [{
                "attributes": { "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 },
                "indices": 3,
                "material": 0
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 4, "mimeType": "image/png" }],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5123, "count": 6, "type": "SCALAR" }
        ],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 },
            { "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 },
            { "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 },
            { "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }
        ],
        "buffers": [{ "byteLength": bin.len() }]
    });
    match kind {
        TextureTransformFixture::Offset => {
            json["extensionsUsed"] = json!(["KHR_texture_transform"]);
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"]["extensions"] = json!({
                "KHR_texture_transform": { "offset": [0.5, 0.0] }
            });
        }
        TextureTransformFixture::Identity => {
            json["extensionsUsed"] = json!(["KHR_texture_transform"]);
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"]["extensions"] = json!({
                "KHR_texture_transform": {
                    "offset": [0.0, 0.0],
                    "rotation": 0.0,
                    "scale": [1.0, 1.0]
                }
            });
        }
        TextureTransformFixture::Rotate => {
            json["extensionsUsed"] = json!(["KHR_texture_transform"]);
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"]["extensions"] = json!({
                "KHR_texture_transform": { "rotation": 1.2 }
            });
        }
        TextureTransformFixture::Secondary => {
            json["extensionsUsed"] = json!(["KHR_texture_transform"]);
            json["textures"] = json!([{ "source": 0 }, { "source": 1 }]);
            json["images"] = json!([
                { "bufferView": 4, "mimeType": "image/png" },
                { "bufferView": 5, "mimeType": "image/png" }
            ]);
            json["bufferViews"].as_array_mut().unwrap().push(json!({
                "buffer": 0,
                "byteOffset": map_offset,
                "byteLength": map.len()
            }));
            json["materials"][0]["pbrMetallicRoughness"]["metallicRoughnessTexture"] = json!({
                "index": 1,
                "extensions": {
                    "KHR_texture_transform": { "offset": [0.5, 0.0] }
                }
            });
        }
        TextureTransformFixture::Omitted | TextureTransformFixture::Leftover => {}
    }
    if vrm1 {
        let mut used = json
            .get("extensionsUsed")
            .cloned()
            .unwrap_or_else(|| json!([]));
        if let Some(items) = used.as_array_mut() {
            items.push(json!("VRMC_vrm"));
            items.push(json!("KHR_materials_unlit"));
        }
        json["extensionsUsed"] = used;
        json["materials"][0]["extensions"] = json!({ "KHR_materials_unlit": {} });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 Texture Transform" }
            }
        });
        if matches!(kind, TextureTransformFixture::Leftover) {
            json["extensionsUsed"]
                .as_array_mut()
                .unwrap()
                .push(json!("VRM"));
            json["extensions"]["VRM"] = json!({
                "materialProperties": [{
                    "name": "FaceMat",
                    "shader": "VRM/MToon",
                    "vectorProperties": { "_MainTex_ST": [1.0, 1.0, 0.5, 0.0] }
                }]
            });
        }
    } else {
        let mut used = json
            .get("extensionsUsed")
            .cloned()
            .unwrap_or_else(|| json!([]));
        if let Some(items) = used.as_array_mut() {
            items.push(json!("VRM"));
        }
        json["extensionsUsed"] = used;
        let mut vector_properties = json!({});
        if matches!(kind, TextureTransformFixture::Leftover) {
            vector_properties["_MainTex_ST"] = json!([1.0, 1.0, 0.5, 0.0]);
        }
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM Texture Transform" },
                "materialProperties": [{
                    "name": "FaceMat",
                    "shader": "VRM/UnlitTexture",
                    "vectorProperties": vector_properties
                }]
            }
        });
    }
    pack_glb(&json.to_string(), &bin)
}

#[derive(Clone, Copy)]
enum TexCoordFixture {
    Omitted,
    Tex1,
    Tex0,
    Missing,
    Override,
    Secondary,
    TexCoord2,
    Missing2,
    TexCoord3,
    Missing3,
    TexCoord4,
    Missing4,
    TexCoord5,
    Missing5,
    TexCoord6,
    Missing6,
    TexCoord7,
    Missing7,
    TexCoord8,
    Missing8,
    TexCoord9,
    Missing9,
    TexCoord10,
    Missing10,
    TexCoord11,
    Missing11,
    TexCoord12,
    Missing12,
    TexCoord13,
    Missing13,
    TexCoord14,
    Missing14,
    TexCoord15,
    Missing15,
    TexCoord16,
    Override2,
    Override3,
    Override4,
    Override5,
    Override6,
    Override7,
    Override8,
    Override9,
    Override10,
    Secondary2,
    Secondary3,
    Secondary4,
    Secondary5,
    Secondary6,
    Secondary7,
    Secondary8,
    Secondary9,
    Secondary10,
    Override11,
    Secondary11,
    Override12,
    Secondary12,
    Override13,
    Secondary13,
    Override14,
    Secondary14,
    Override15,
    Secondary15,
    Leftover,
}

pub fn demo_textured_vrm_texcoord_omitted_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Omitted)
}

pub fn demo_textured_vrm_texcoord_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Tex1)
}

pub fn demo_textured_vrm_texcoord_zero_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Tex0)
}

pub fn demo_textured_vrm_texcoord_missing_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Missing)
}

pub fn demo_textured_vrm_texcoord_override_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Override)
}

pub fn demo_textured_vrm_texcoord_secondary_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Secondary)
}

pub fn demo_textured_vrm_texcoord_two_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::TexCoord2)
}

pub fn demo_textured_vrm_texcoord_missing_two_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Missing2)
}

pub fn demo_textured_vrm_texcoord_three_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::TexCoord3)
}

pub fn demo_textured_vrm_texcoord_missing_three_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Missing3)
}

pub fn demo_textured_vrm_texcoord_four_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::TexCoord4)
}

pub fn demo_textured_vrm_texcoord_missing_four_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Missing4)
}

pub fn demo_textured_vrm_texcoord_five_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::TexCoord5)
}

pub fn demo_textured_vrm_texcoord_missing_five_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Missing5)
}

pub fn demo_textured_vrm_texcoord_six_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::TexCoord6)
}

pub fn demo_textured_vrm_texcoord_missing_six_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Missing6)
}

pub fn demo_textured_vrm_texcoord_seven_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::TexCoord7)
}

pub fn demo_textured_vrm_texcoord_missing_seven_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Missing7)
}

pub fn demo_textured_vrm_texcoord_eight_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::TexCoord8)
}

pub fn demo_textured_vrm_texcoord_missing_eight_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Missing8)
}

pub fn demo_textured_vrm_texcoord_nine_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::TexCoord9)
}

pub fn demo_textured_vrm_texcoord_missing_nine_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Missing9)
}

pub fn demo_textured_vrm_texcoord_ten_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::TexCoord10)
}

pub fn demo_textured_vrm_texcoord_missing_ten_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Missing10)
}

pub fn demo_textured_vrm_texcoord_eleven_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::TexCoord11)
}

pub fn demo_textured_vrm_texcoord_missing_eleven_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Missing11)
}

pub fn demo_textured_vrm_texcoord_twelve_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::TexCoord12)
}

pub fn demo_textured_vrm_texcoord_missing_twelve_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Missing12)
}

pub fn demo_textured_vrm_texcoord_thirteen_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::TexCoord13)
}

pub fn demo_textured_vrm_texcoord_missing_thirteen_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Missing13)
}

pub fn demo_textured_vrm_texcoord_fourteen_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::TexCoord14)
}

pub fn demo_textured_vrm_texcoord_missing_fourteen_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Missing14)
}

pub fn demo_textured_vrm_texcoord_fifteen_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::TexCoord15)
}

pub fn demo_textured_vrm_texcoord_missing_fifteen_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Missing15)
}

pub fn demo_textured_vrm_texcoord_sixteen_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::TexCoord16)
}

pub fn demo_textured_vrm_texcoord_override_six_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Override6)
}

pub fn demo_textured_vrm_texcoord_secondary_six_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Secondary6)
}

pub fn demo_textured_vrm_texcoord_override_seven_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Override7)
}

pub fn demo_textured_vrm_texcoord_secondary_seven_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Secondary7)
}

pub fn demo_textured_vrm_texcoord_override_eight_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Override8)
}

pub fn demo_textured_vrm_texcoord_secondary_eight_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Secondary8)
}

pub fn demo_textured_vrm_texcoord_override_nine_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Override9)
}

pub fn demo_textured_vrm_texcoord_secondary_nine_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Secondary9)
}

pub fn demo_textured_vrm_texcoord_override_ten_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Override10)
}

pub fn demo_textured_vrm_texcoord_secondary_ten_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Secondary10)
}

pub fn demo_textured_vrm_texcoord_override_eleven_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Override11)
}

pub fn demo_textured_vrm_texcoord_secondary_eleven_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Secondary11)
}

pub fn demo_textured_vrm_texcoord_override_twelve_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Override12)
}

pub fn demo_textured_vrm_texcoord_secondary_twelve_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Secondary12)
}

pub fn demo_textured_vrm_texcoord_override_thirteen_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Override13)
}

pub fn demo_textured_vrm_texcoord_secondary_thirteen_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Secondary13)
}

pub fn demo_textured_vrm_texcoord_override_fourteen_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Override14)
}

pub fn demo_textured_vrm_texcoord_secondary_fourteen_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Secondary14)
}

pub fn demo_textured_vrm_texcoord_override_fifteen_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Override15)
}

pub fn demo_textured_vrm_texcoord_secondary_fifteen_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Secondary15)
}

pub fn demo_textured_vrm_texcoord_override_five_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Override5)
}

pub fn demo_textured_vrm_texcoord_secondary_five_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Secondary5)
}

pub fn demo_textured_vrm_texcoord_override_four_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Override4)
}

pub fn demo_textured_vrm_texcoord_secondary_four_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Secondary4)
}

pub fn demo_textured_vrm_texcoord_override_three_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Override3)
}

pub fn demo_textured_vrm_texcoord_secondary_three_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Secondary3)
}

pub fn demo_textured_vrm_texcoord_override_two_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Override2)
}

pub fn demo_textured_vrm_texcoord_secondary_two_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Secondary2)
}

pub fn demo_textured_vrm_texcoord_leftover_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(false, TexCoordFixture::Leftover)
}

pub fn demo_textured_vrm1_texcoord_omitted_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Omitted)
}

pub fn demo_textured_vrm1_texcoord_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Tex1)
}

pub fn demo_textured_vrm1_texcoord_zero_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Tex0)
}

pub fn demo_textured_vrm1_texcoord_missing_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Missing)
}

pub fn demo_textured_vrm1_texcoord_override_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Override)
}

pub fn demo_textured_vrm1_texcoord_secondary_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Secondary)
}

pub fn demo_textured_vrm1_texcoord_two_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::TexCoord2)
}

pub fn demo_textured_vrm1_texcoord_missing_two_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Missing2)
}

pub fn demo_textured_vrm1_texcoord_three_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::TexCoord3)
}

pub fn demo_textured_vrm1_texcoord_missing_three_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Missing3)
}

pub fn demo_textured_vrm1_texcoord_four_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::TexCoord4)
}

pub fn demo_textured_vrm1_texcoord_missing_four_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Missing4)
}

pub fn demo_textured_vrm1_texcoord_five_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::TexCoord5)
}

pub fn demo_textured_vrm1_texcoord_missing_five_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Missing5)
}

pub fn demo_textured_vrm1_texcoord_six_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::TexCoord6)
}

pub fn demo_textured_vrm1_texcoord_missing_six_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Missing6)
}

pub fn demo_textured_vrm1_texcoord_seven_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::TexCoord7)
}

pub fn demo_textured_vrm1_texcoord_missing_seven_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Missing7)
}

pub fn demo_textured_vrm1_texcoord_eight_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::TexCoord8)
}

pub fn demo_textured_vrm1_texcoord_missing_eight_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Missing8)
}

pub fn demo_textured_vrm1_texcoord_nine_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::TexCoord9)
}

pub fn demo_textured_vrm1_texcoord_missing_nine_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Missing9)
}

pub fn demo_textured_vrm1_texcoord_ten_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::TexCoord10)
}

pub fn demo_textured_vrm1_texcoord_missing_ten_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Missing10)
}

pub fn demo_textured_vrm1_texcoord_eleven_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::TexCoord11)
}

pub fn demo_textured_vrm1_texcoord_missing_eleven_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Missing11)
}

pub fn demo_textured_vrm1_texcoord_twelve_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::TexCoord12)
}

pub fn demo_textured_vrm1_texcoord_missing_twelve_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Missing12)
}

pub fn demo_textured_vrm1_texcoord_thirteen_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::TexCoord13)
}

pub fn demo_textured_vrm1_texcoord_missing_thirteen_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Missing13)
}

pub fn demo_textured_vrm1_texcoord_fourteen_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::TexCoord14)
}

pub fn demo_textured_vrm1_texcoord_missing_fourteen_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Missing14)
}

pub fn demo_textured_vrm1_texcoord_fifteen_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::TexCoord15)
}

pub fn demo_textured_vrm1_texcoord_missing_fifteen_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Missing15)
}

pub fn demo_textured_vrm1_texcoord_sixteen_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::TexCoord16)
}

pub fn demo_textured_vrm1_texcoord_override_six_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Override6)
}

pub fn demo_textured_vrm1_texcoord_secondary_six_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Secondary6)
}

pub fn demo_textured_vrm1_texcoord_override_seven_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Override7)
}

pub fn demo_textured_vrm1_texcoord_secondary_seven_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Secondary7)
}

pub fn demo_textured_vrm1_texcoord_override_eight_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Override8)
}

pub fn demo_textured_vrm1_texcoord_secondary_eight_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Secondary8)
}

pub fn demo_textured_vrm1_texcoord_override_nine_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Override9)
}

pub fn demo_textured_vrm1_texcoord_secondary_nine_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Secondary9)
}

pub fn demo_textured_vrm1_texcoord_override_ten_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Override10)
}

pub fn demo_textured_vrm1_texcoord_secondary_ten_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Secondary10)
}

pub fn demo_textured_vrm1_texcoord_override_eleven_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Override11)
}

pub fn demo_textured_vrm1_texcoord_secondary_eleven_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Secondary11)
}

pub fn demo_textured_vrm1_texcoord_override_twelve_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Override12)
}

pub fn demo_textured_vrm1_texcoord_secondary_twelve_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Secondary12)
}

pub fn demo_textured_vrm1_texcoord_override_thirteen_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Override13)
}

pub fn demo_textured_vrm1_texcoord_secondary_thirteen_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Secondary13)
}

pub fn demo_textured_vrm1_texcoord_override_fourteen_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Override14)
}

pub fn demo_textured_vrm1_texcoord_secondary_fourteen_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Secondary14)
}

pub fn demo_textured_vrm1_texcoord_override_fifteen_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Override15)
}

pub fn demo_textured_vrm1_texcoord_secondary_fifteen_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Secondary15)
}

pub fn demo_textured_vrm1_texcoord_override_five_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Override5)
}

pub fn demo_textured_vrm1_texcoord_secondary_five_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Secondary5)
}

pub fn demo_textured_vrm1_texcoord_override_four_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Override4)
}

pub fn demo_textured_vrm1_texcoord_secondary_four_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Secondary4)
}

pub fn demo_textured_vrm1_texcoord_override_three_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Override3)
}

pub fn demo_textured_vrm1_texcoord_secondary_three_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Secondary3)
}

pub fn demo_textured_vrm1_texcoord_override_two_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Override2)
}

pub fn demo_textured_vrm1_texcoord_secondary_two_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Secondary2)
}

pub fn demo_textured_vrm1_texcoord_leftover_glb() -> Vec<u8> {
    demo_textured_texcoord_glb(true, TexCoordFixture::Leftover)
}

pub fn write_demo_textured_vrm_texcoord_omitted(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_omitted_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_zero(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_zero_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_missing(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_missing_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_override(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_override_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_secondary(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_secondary_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_two(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_two_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_missing_two(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_missing_two_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_three(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_three_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_missing_three(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_missing_three_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_four(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_four_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_missing_four(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_missing_four_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_five(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_five_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_missing_five(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_missing_five_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_six(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_six_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_missing_six(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_missing_six_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_seven(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_seven_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_missing_seven(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_missing_seven_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_eight(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_eight_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_missing_eight(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_missing_eight_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_nine(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_nine_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_missing_nine(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_missing_nine_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_ten(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_ten_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_missing_ten(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_missing_ten_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_eleven(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_eleven_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_missing_eleven(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_missing_eleven_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_twelve(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_twelve_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_missing_twelve(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_missing_twelve_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_thirteen(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_thirteen_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_missing_thirteen(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_missing_thirteen_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_fourteen(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_fourteen_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_missing_fourteen(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_missing_fourteen_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_fifteen(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_fifteen_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_missing_fifteen(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_missing_fifteen_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_sixteen(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_sixteen_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_override_fifteen(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_override_fifteen_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_secondary_fifteen(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_secondary_fifteen_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_override_ten(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_override_ten_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_secondary_ten(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_secondary_ten_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_override_eleven(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_override_eleven_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_secondary_eleven(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_secondary_eleven_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_override_twelve(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_override_twelve_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_secondary_twelve(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_secondary_twelve_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_override_thirteen(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_override_thirteen_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_secondary_thirteen(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_secondary_thirteen_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_override_fourteen(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_override_fourteen_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_secondary_fourteen(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_secondary_fourteen_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_override_nine(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_override_nine_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_secondary_nine(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_secondary_nine_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_override_eight(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_override_eight_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_secondary_eight(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_secondary_eight_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_override_six(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_override_six_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_secondary_six(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_secondary_six_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_override_seven(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_override_seven_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_secondary_seven(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_secondary_seven_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_override_five(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_override_five_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_secondary_five(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_secondary_five_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_override_four(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_override_four_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_secondary_four(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_secondary_four_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_override_three(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_override_three_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_secondary_three(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_secondary_three_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_override_two(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_override_two_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_secondary_two(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_secondary_two_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm_texcoord_leftover(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm_texcoord_leftover_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_omitted(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_omitted_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_zero(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_zero_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_missing(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_missing_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_override(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_override_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_secondary(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_secondary_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_two(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_two_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_missing_two(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_missing_two_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_three(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_three_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_missing_three(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_missing_three_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_four(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_four_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_missing_four(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_missing_four_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_five(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_five_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_missing_five(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_missing_five_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_six(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_six_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_missing_six(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_missing_six_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_seven(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_seven_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_missing_seven(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_missing_seven_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_eight(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_eight_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_missing_eight(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_missing_eight_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_nine(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_nine_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_missing_nine(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_missing_nine_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_ten(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_ten_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_missing_ten(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_missing_ten_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_eleven(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_eleven_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_missing_eleven(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_missing_eleven_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_twelve(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_twelve_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_missing_twelve(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_missing_twelve_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_thirteen(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_thirteen_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_missing_thirteen(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_missing_thirteen_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_fourteen(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_fourteen_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_missing_fourteen(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_missing_fourteen_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_fifteen(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_fifteen_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_missing_fifteen(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_missing_fifteen_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_sixteen(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_sixteen_glb()).map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_override_fifteen(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_override_fifteen_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_secondary_fifteen(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_secondary_fifteen_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_override_ten(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_override_ten_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_secondary_ten(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_secondary_ten_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_override_eleven(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_override_eleven_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_secondary_eleven(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_secondary_eleven_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_override_twelve(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_override_twelve_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_secondary_twelve(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_secondary_twelve_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_override_thirteen(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_override_thirteen_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_secondary_thirteen(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_secondary_thirteen_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_override_fourteen(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_override_fourteen_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_secondary_fourteen(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_secondary_fourteen_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_override_nine(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_override_nine_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_secondary_nine(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_secondary_nine_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_override_eight(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_override_eight_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_secondary_eight(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_secondary_eight_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_override_six(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_override_six_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_secondary_six(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_secondary_six_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_override_seven(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_override_seven_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_secondary_seven(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_secondary_seven_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_override_five(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_override_five_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_secondary_five(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_secondary_five_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_override_four(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_override_four_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_secondary_four(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_secondary_four_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_override_three(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_override_three_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_secondary_three(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_secondary_three_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_override_two(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_override_two_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_secondary_two(
    path: impl AsRef<Path>,
) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_secondary_two_glb())
        .map_err(|err| err.to_string())
}

pub fn write_demo_textured_vrm1_texcoord_leftover(path: impl AsRef<Path>) -> Result<(), String> {
    std::fs::write(path, demo_textured_vrm1_texcoord_leftover_glb()).map_err(|err| err.to_string())
}

fn demo_textured_texcoord_glb(vrm1: bool, kind: TexCoordFixture) -> Vec<u8> {
    let png = sampler_split_png();
    let mut bin = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.7, 0.9, 0.0],
        [0.7, 0.9, 0.0],
        [-0.7, -0.9, 0.0],
        [0.7, -0.9, 0.0],
    ];
    let normals = [[0.0, 0.0, 1.0]; 4];
    let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let uvs1 = [[1.0, 0.0], [0.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    // TEXCOORD_2 samples only the right half so the frame differs from both
    // TEXCOORD_0 and TEXCOORD_1 on the left-right split map.
    let uvs2 = [[1.0, 0.0], [1.0, 0.0], [1.0, 1.0], [1.0, 1.0]];
    // TEXCOORD_3 samples the interior of the left half. Repeat wrapping maps
    // TEXCOORD_2's u=1 onto u=0, so the fourth set stays inside the left half
    // to keep the frame distinct from TEXCOORD_0, TEXCOORD_1, and TEXCOORD_2.
    let uvs3 = [[0.25, 0.0], [0.25, 0.0], [0.25, 1.0], [0.25, 1.0]];
    // TEXCOORD_4 samples the interior of the right half so the frame stays
    // distinct from TEXCOORD_0, TEXCOORD_1, TEXCOORD_2, and TEXCOORD_3.
    let uvs4 = [[0.75, 0.0], [0.75, 0.0], [0.75, 1.0], [0.75, 1.0]];
    // TEXCOORD_5 samples a second interior of the left half so the frame stays
    // distinct from TEXCOORD_0 and TEXCOORD_4 on the left-right split map.
    let uvs5 = [[0.125, 0.0], [0.125, 0.0], [0.125, 1.0], [0.125, 1.0]];
    // TEXCOORD_6 samples a second interior of the right half so the frame stays
    // distinct from TEXCOORD_4 and TEXCOORD_5 on the left-right split map.
    let uvs6 = [[0.875, 0.0], [0.875, 0.0], [0.875, 1.0], [0.875, 1.0]];
    // TEXCOORD_7 samples a third interior of the left half so the frame stays
    // distinct from TEXCOORD_3 and TEXCOORD_5 on the left-right split map.
    let uvs7 = [[0.375, 0.0], [0.375, 0.0], [0.375, 1.0], [0.375, 1.0]];
    // TEXCOORD_8 samples a third interior of the right half so the frame stays
    // distinct from TEXCOORD_4 and TEXCOORD_6 on the left-right split map.
    let uvs8 = [[0.625, 0.0], [0.625, 0.0], [0.625, 1.0], [0.625, 1.0]];
    // TEXCOORD_9 samples a fourth interior of the left half so the frame stays
    // distinct from TEXCOORD_3, TEXCOORD_5, and TEXCOORD_7 on the left-right split map.
    let uvs9 = [[0.4375, 0.0], [0.4375, 0.0], [0.4375, 1.0], [0.4375, 1.0]];
    // TEXCOORD_10 samples a fourth interior of the right half so the frame stays
    // distinct from TEXCOORD_4, TEXCOORD_6, and TEXCOORD_8 on the left-right split map.
    let uvs10 = [[0.5625, 0.0], [0.5625, 0.0], [0.5625, 1.0], [0.5625, 1.0]];
    // TEXCOORD_11 samples a fifth interior of the left half so the frame stays
    // distinct from TEXCOORD_3, TEXCOORD_5, TEXCOORD_7, and TEXCOORD_9.
    let uvs11 = [[0.3125, 0.0], [0.3125, 0.0], [0.3125, 1.0], [0.3125, 1.0]];
    // TEXCOORD_12 samples a fifth interior of the right half so the frame stays
    // distinct from TEXCOORD_4, TEXCOORD_6, TEXCOORD_8, and TEXCOORD_10.
    let uvs12 = [[0.6875, 0.0], [0.6875, 0.0], [0.6875, 1.0], [0.6875, 1.0]];
    // TEXCOORD_13 samples a sixth interior of the left half so the frame stays
    // distinct from TEXCOORD_3, TEXCOORD_5, TEXCOORD_7, TEXCOORD_9, and TEXCOORD_11.
    let uvs13 = [[0.1875, 0.0], [0.1875, 0.0], [0.1875, 1.0], [0.1875, 1.0]];
    // TEXCOORD_14 samples a sixth interior of the right half so the frame stays
    // distinct from TEXCOORD_4, TEXCOORD_6, TEXCOORD_8, TEXCOORD_10, and TEXCOORD_12.
    let uvs14 = [[0.8125, 0.0], [0.8125, 0.0], [0.8125, 1.0], [0.8125, 1.0]];
    // TEXCOORD_15 samples a seventh interior of the left half so the frame stays
    // distinct from TEXCOORD_3, TEXCOORD_5, TEXCOORD_7, TEXCOORD_9, TEXCOORD_11, and TEXCOORD_13.
    let uvs15 = [[0.0625, 0.0], [0.0625, 0.0], [0.0625, 1.0], [0.0625, 1.0]];
    // TEXCOORD_16 samples a seventh interior of the right half so the unread set
    // stays distinct if a later version starts reading it.
    let uvs16 = [[0.9375, 0.0], [0.9375, 0.0], [0.9375, 1.0], [0.9375, 1.0]];
    let indices: [u16; 6] = [0, 2, 1, 1, 2, 3];
    let pos_offset = push_f32s(&mut bin, positions.iter().flatten().copied());
    let nrm_offset = push_f32s(&mut bin, normals.iter().flatten().copied());
    let uv_offset = push_f32s(&mut bin, uvs.iter().flatten().copied());
    let uv1_offset = push_f32s(&mut bin, uvs1.iter().flatten().copied());
    let uv2_offset = push_f32s(&mut bin, uvs2.iter().flatten().copied());
    let uv3_offset = push_f32s(&mut bin, uvs3.iter().flatten().copied());
    let uv4_offset = push_f32s(&mut bin, uvs4.iter().flatten().copied());
    let uv5_offset = push_f32s(&mut bin, uvs5.iter().flatten().copied());
    let uv6_offset = push_f32s(&mut bin, uvs6.iter().flatten().copied());
    let uv7_offset = push_f32s(&mut bin, uvs7.iter().flatten().copied());
    let uv8_offset = push_f32s(&mut bin, uvs8.iter().flatten().copied());
    let uv9_offset = push_f32s(&mut bin, uvs9.iter().flatten().copied());
    let uv10_offset = push_f32s(&mut bin, uvs10.iter().flatten().copied());
    let uv11_offset = push_f32s(&mut bin, uvs11.iter().flatten().copied());
    let uv12_offset = push_f32s(&mut bin, uvs12.iter().flatten().copied());
    let uv13_offset = push_f32s(&mut bin, uvs13.iter().flatten().copied());
    let uv14_offset = push_f32s(&mut bin, uvs14.iter().flatten().copied());
    let uv15_offset = push_f32s(&mut bin, uvs15.iter().flatten().copied());
    let uv16_offset = push_f32s(&mut bin, uvs16.iter().flatten().copied());
    let idx_offset = push_u16s(&mut bin, indices);
    pad4(&mut bin);
    let png_offset = bin.len();
    bin.extend_from_slice(&png);
    pad4(&mut bin);
    let map = metallic_roughness_png(255, 0);
    let map_offset = bin.len();
    bin.extend_from_slice(&map);
    pad4(&mut bin);

    let include_uv1 = !matches!(
        kind,
        TexCoordFixture::Omitted | TexCoordFixture::Missing | TexCoordFixture::Leftover
    );
    let include_uv2 = matches!(
        kind,
        TexCoordFixture::TexCoord2
            | TexCoordFixture::TexCoord3
            | TexCoordFixture::Missing3
            | TexCoordFixture::TexCoord4
            | TexCoordFixture::Missing4
            | TexCoordFixture::TexCoord5
            | TexCoordFixture::Missing5
            | TexCoordFixture::TexCoord6
            | TexCoordFixture::Missing6
            | TexCoordFixture::TexCoord7
            | TexCoordFixture::Override2
            | TexCoordFixture::Override3
            | TexCoordFixture::Override4
            | TexCoordFixture::Override5
            | TexCoordFixture::Override6
            | TexCoordFixture::Secondary2
            | TexCoordFixture::Secondary3
            | TexCoordFixture::Secondary4
            | TexCoordFixture::Secondary5
            | TexCoordFixture::Secondary6
            | TexCoordFixture::Missing7
            | TexCoordFixture::TexCoord8
            | TexCoordFixture::Override7
            | TexCoordFixture::Secondary7
            | TexCoordFixture::Missing8
            | TexCoordFixture::TexCoord9
            | TexCoordFixture::Missing9
            | TexCoordFixture::TexCoord10
            | TexCoordFixture::Missing10
            | TexCoordFixture::Override10
            | TexCoordFixture::Secondary10
            | TexCoordFixture::TexCoord11
            | TexCoordFixture::Missing11
            | TexCoordFixture::Override11
            | TexCoordFixture::Secondary11
            | TexCoordFixture::TexCoord12
            | TexCoordFixture::Missing12
            | TexCoordFixture::Override12
            | TexCoordFixture::Secondary12
            | TexCoordFixture::TexCoord13
            | TexCoordFixture::Missing13
            | TexCoordFixture::Override13
            | TexCoordFixture::Secondary13
            | TexCoordFixture::TexCoord14
            | TexCoordFixture::Missing14
            | TexCoordFixture::Override14
            | TexCoordFixture::Secondary14
            | TexCoordFixture::TexCoord15
            | TexCoordFixture::Missing15
            | TexCoordFixture::Override15
            | TexCoordFixture::Secondary15
            | TexCoordFixture::TexCoord16
            | TexCoordFixture::Override9
            | TexCoordFixture::Secondary9
            | TexCoordFixture::Override8
            | TexCoordFixture::Secondary8
    );
    let include_uv3 = matches!(
        kind,
        TexCoordFixture::TexCoord3
            | TexCoordFixture::TexCoord4
            | TexCoordFixture::Missing4
            | TexCoordFixture::TexCoord5
            | TexCoordFixture::Missing5
            | TexCoordFixture::TexCoord6
            | TexCoordFixture::Missing6
            | TexCoordFixture::TexCoord7
            | TexCoordFixture::Override3
            | TexCoordFixture::Override4
            | TexCoordFixture::Override5
            | TexCoordFixture::Override6
            | TexCoordFixture::Secondary3
            | TexCoordFixture::Secondary4
            | TexCoordFixture::Secondary5
            | TexCoordFixture::Secondary6
            | TexCoordFixture::Missing7
            | TexCoordFixture::TexCoord8
            | TexCoordFixture::Override7
            | TexCoordFixture::Secondary7
            | TexCoordFixture::Missing8
            | TexCoordFixture::TexCoord9
            | TexCoordFixture::Missing9
            | TexCoordFixture::TexCoord10
            | TexCoordFixture::Missing10
            | TexCoordFixture::Override10
            | TexCoordFixture::Secondary10
            | TexCoordFixture::TexCoord11
            | TexCoordFixture::Missing11
            | TexCoordFixture::Override11
            | TexCoordFixture::Secondary11
            | TexCoordFixture::TexCoord12
            | TexCoordFixture::Missing12
            | TexCoordFixture::Override12
            | TexCoordFixture::Secondary12
            | TexCoordFixture::TexCoord13
            | TexCoordFixture::Missing13
            | TexCoordFixture::Override13
            | TexCoordFixture::Secondary13
            | TexCoordFixture::TexCoord14
            | TexCoordFixture::Missing14
            | TexCoordFixture::Override14
            | TexCoordFixture::Secondary14
            | TexCoordFixture::TexCoord15
            | TexCoordFixture::Missing15
            | TexCoordFixture::Override15
            | TexCoordFixture::Secondary15
            | TexCoordFixture::TexCoord16
            | TexCoordFixture::Override9
            | TexCoordFixture::Secondary9
            | TexCoordFixture::Override8
            | TexCoordFixture::Secondary8
    );
    let include_uv4 = matches!(
        kind,
        TexCoordFixture::TexCoord4
            | TexCoordFixture::TexCoord5
            | TexCoordFixture::Missing5
            | TexCoordFixture::TexCoord6
            | TexCoordFixture::Missing6
            | TexCoordFixture::TexCoord7
            | TexCoordFixture::Override4
            | TexCoordFixture::Override5
            | TexCoordFixture::Override6
            | TexCoordFixture::Secondary4
            | TexCoordFixture::Secondary5
            | TexCoordFixture::Secondary6
            | TexCoordFixture::Missing7
            | TexCoordFixture::TexCoord8
            | TexCoordFixture::Override7
            | TexCoordFixture::Secondary7
            | TexCoordFixture::Missing8
            | TexCoordFixture::TexCoord9
            | TexCoordFixture::Missing9
            | TexCoordFixture::TexCoord10
            | TexCoordFixture::Missing10
            | TexCoordFixture::Override10
            | TexCoordFixture::Secondary10
            | TexCoordFixture::TexCoord11
            | TexCoordFixture::Missing11
            | TexCoordFixture::Override11
            | TexCoordFixture::Secondary11
            | TexCoordFixture::TexCoord12
            | TexCoordFixture::Missing12
            | TexCoordFixture::Override12
            | TexCoordFixture::Secondary12
            | TexCoordFixture::TexCoord13
            | TexCoordFixture::Missing13
            | TexCoordFixture::Override13
            | TexCoordFixture::Secondary13
            | TexCoordFixture::TexCoord14
            | TexCoordFixture::Missing14
            | TexCoordFixture::Override14
            | TexCoordFixture::Secondary14
            | TexCoordFixture::TexCoord15
            | TexCoordFixture::Missing15
            | TexCoordFixture::Override15
            | TexCoordFixture::Secondary15
            | TexCoordFixture::TexCoord16
            | TexCoordFixture::Override9
            | TexCoordFixture::Secondary9
            | TexCoordFixture::Override8
            | TexCoordFixture::Secondary8
    );
    let include_uv5 = matches!(
        kind,
        TexCoordFixture::TexCoord5
            | TexCoordFixture::TexCoord6
            | TexCoordFixture::Missing6
            | TexCoordFixture::TexCoord7
            | TexCoordFixture::Override5
            | TexCoordFixture::Override6
            | TexCoordFixture::Secondary5
            | TexCoordFixture::Secondary6
            | TexCoordFixture::Missing7
            | TexCoordFixture::TexCoord8
            | TexCoordFixture::Override7
            | TexCoordFixture::Secondary7
            | TexCoordFixture::Missing8
            | TexCoordFixture::TexCoord9
            | TexCoordFixture::Missing9
            | TexCoordFixture::TexCoord10
            | TexCoordFixture::Missing10
            | TexCoordFixture::Override10
            | TexCoordFixture::Secondary10
            | TexCoordFixture::TexCoord11
            | TexCoordFixture::Missing11
            | TexCoordFixture::Override11
            | TexCoordFixture::Secondary11
            | TexCoordFixture::TexCoord12
            | TexCoordFixture::Missing12
            | TexCoordFixture::Override12
            | TexCoordFixture::Secondary12
            | TexCoordFixture::TexCoord13
            | TexCoordFixture::Missing13
            | TexCoordFixture::Override13
            | TexCoordFixture::Secondary13
            | TexCoordFixture::TexCoord14
            | TexCoordFixture::Missing14
            | TexCoordFixture::Override14
            | TexCoordFixture::Secondary14
            | TexCoordFixture::TexCoord15
            | TexCoordFixture::Missing15
            | TexCoordFixture::Override15
            | TexCoordFixture::Secondary15
            | TexCoordFixture::TexCoord16
            | TexCoordFixture::Override9
            | TexCoordFixture::Secondary9
            | TexCoordFixture::Override8
            | TexCoordFixture::Secondary8
    );
    let include_uv6 = matches!(
        kind,
        TexCoordFixture::TexCoord6
            | TexCoordFixture::TexCoord7
            | TexCoordFixture::Override6
            | TexCoordFixture::Secondary6
            | TexCoordFixture::Missing7
            | TexCoordFixture::TexCoord8
            | TexCoordFixture::Override7
            | TexCoordFixture::Secondary7
            | TexCoordFixture::Missing8
            | TexCoordFixture::TexCoord9
            | TexCoordFixture::Missing9
            | TexCoordFixture::TexCoord10
            | TexCoordFixture::Missing10
            | TexCoordFixture::Override10
            | TexCoordFixture::Secondary10
            | TexCoordFixture::TexCoord11
            | TexCoordFixture::Missing11
            | TexCoordFixture::Override11
            | TexCoordFixture::Secondary11
            | TexCoordFixture::TexCoord12
            | TexCoordFixture::Missing12
            | TexCoordFixture::Override12
            | TexCoordFixture::Secondary12
            | TexCoordFixture::TexCoord13
            | TexCoordFixture::Missing13
            | TexCoordFixture::Override13
            | TexCoordFixture::Secondary13
            | TexCoordFixture::TexCoord14
            | TexCoordFixture::Missing14
            | TexCoordFixture::Override14
            | TexCoordFixture::Secondary14
            | TexCoordFixture::TexCoord15
            | TexCoordFixture::Missing15
            | TexCoordFixture::Override15
            | TexCoordFixture::Secondary15
            | TexCoordFixture::TexCoord16
            | TexCoordFixture::Override9
            | TexCoordFixture::Secondary9
            | TexCoordFixture::Override8
            | TexCoordFixture::Secondary8
    );
    let include_uv7 = matches!(
        kind,
        TexCoordFixture::TexCoord7
            | TexCoordFixture::TexCoord8
            | TexCoordFixture::Override7
            | TexCoordFixture::Secondary7
            | TexCoordFixture::Missing8
            | TexCoordFixture::TexCoord9
            | TexCoordFixture::Missing9
            | TexCoordFixture::TexCoord10
            | TexCoordFixture::Missing10
            | TexCoordFixture::Override10
            | TexCoordFixture::Secondary10
            | TexCoordFixture::TexCoord11
            | TexCoordFixture::Missing11
            | TexCoordFixture::Override11
            | TexCoordFixture::Secondary11
            | TexCoordFixture::TexCoord12
            | TexCoordFixture::Missing12
            | TexCoordFixture::Override12
            | TexCoordFixture::Secondary12
            | TexCoordFixture::TexCoord13
            | TexCoordFixture::Missing13
            | TexCoordFixture::Override13
            | TexCoordFixture::Secondary13
            | TexCoordFixture::TexCoord14
            | TexCoordFixture::Missing14
            | TexCoordFixture::Override14
            | TexCoordFixture::Secondary14
            | TexCoordFixture::TexCoord15
            | TexCoordFixture::Missing15
            | TexCoordFixture::Override15
            | TexCoordFixture::Secondary15
            | TexCoordFixture::TexCoord16
            | TexCoordFixture::Override9
            | TexCoordFixture::Secondary9
            | TexCoordFixture::Override8
            | TexCoordFixture::Secondary8
    );
    let include_uv8 = matches!(
        kind,
        TexCoordFixture::TexCoord8
            | TexCoordFixture::TexCoord9
            | TexCoordFixture::Missing9
            | TexCoordFixture::TexCoord10
            | TexCoordFixture::Missing10
            | TexCoordFixture::Override10
            | TexCoordFixture::Secondary10
            | TexCoordFixture::TexCoord11
            | TexCoordFixture::Missing11
            | TexCoordFixture::Override11
            | TexCoordFixture::Secondary11
            | TexCoordFixture::TexCoord12
            | TexCoordFixture::Missing12
            | TexCoordFixture::Override12
            | TexCoordFixture::Secondary12
            | TexCoordFixture::TexCoord13
            | TexCoordFixture::Missing13
            | TexCoordFixture::Override13
            | TexCoordFixture::Secondary13
            | TexCoordFixture::TexCoord14
            | TexCoordFixture::Missing14
            | TexCoordFixture::Override14
            | TexCoordFixture::Secondary14
            | TexCoordFixture::TexCoord15
            | TexCoordFixture::Missing15
            | TexCoordFixture::Override15
            | TexCoordFixture::Secondary15
            | TexCoordFixture::TexCoord16
            | TexCoordFixture::Override8
            | TexCoordFixture::Secondary8
            | TexCoordFixture::Override9
            | TexCoordFixture::Secondary9
    );
    let include_uv9 = matches!(
        kind,
        TexCoordFixture::TexCoord9
            | TexCoordFixture::TexCoord10
            | TexCoordFixture::Missing10
            | TexCoordFixture::Override10
            | TexCoordFixture::Secondary10
            | TexCoordFixture::TexCoord11
            | TexCoordFixture::Missing11
            | TexCoordFixture::Override11
            | TexCoordFixture::Secondary11
            | TexCoordFixture::TexCoord12
            | TexCoordFixture::Missing12
            | TexCoordFixture::Override12
            | TexCoordFixture::Secondary12
            | TexCoordFixture::TexCoord13
            | TexCoordFixture::Missing13
            | TexCoordFixture::Override13
            | TexCoordFixture::Secondary13
            | TexCoordFixture::TexCoord14
            | TexCoordFixture::Missing14
            | TexCoordFixture::Override14
            | TexCoordFixture::Secondary14
            | TexCoordFixture::TexCoord15
            | TexCoordFixture::Missing15
            | TexCoordFixture::Override15
            | TexCoordFixture::Secondary15
            | TexCoordFixture::TexCoord16
            | TexCoordFixture::Override9
            | TexCoordFixture::Secondary9
    );
    let include_uv10 = matches!(
        kind,
        TexCoordFixture::TexCoord10
            | TexCoordFixture::Override10
            | TexCoordFixture::Secondary10
            | TexCoordFixture::TexCoord11
            | TexCoordFixture::Missing11
            | TexCoordFixture::Override11
            | TexCoordFixture::Secondary11
            | TexCoordFixture::TexCoord12
            | TexCoordFixture::Missing12
            | TexCoordFixture::Override12
            | TexCoordFixture::Secondary12
            | TexCoordFixture::TexCoord13
            | TexCoordFixture::Missing13
            | TexCoordFixture::Override13
            | TexCoordFixture::Secondary13
            | TexCoordFixture::TexCoord14
            | TexCoordFixture::Missing14
            | TexCoordFixture::Override14
            | TexCoordFixture::Secondary14
            | TexCoordFixture::TexCoord15
            | TexCoordFixture::Missing15
            | TexCoordFixture::Override15
            | TexCoordFixture::Secondary15
            | TexCoordFixture::TexCoord16
    );
    let include_uv11 = matches!(
        kind,
        TexCoordFixture::TexCoord11
            | TexCoordFixture::Override11
            | TexCoordFixture::Secondary11
            | TexCoordFixture::TexCoord12
            | TexCoordFixture::Missing12
            | TexCoordFixture::Override12
            | TexCoordFixture::Secondary12
            | TexCoordFixture::TexCoord13
            | TexCoordFixture::Missing13
            | TexCoordFixture::Override13
            | TexCoordFixture::Secondary13
            | TexCoordFixture::TexCoord14
            | TexCoordFixture::Missing14
            | TexCoordFixture::Override14
            | TexCoordFixture::Secondary14
            | TexCoordFixture::TexCoord15
            | TexCoordFixture::Missing15
            | TexCoordFixture::Override15
            | TexCoordFixture::Secondary15
            | TexCoordFixture::TexCoord16
    );
    let include_uv12 = matches!(
        kind,
        TexCoordFixture::TexCoord12
            | TexCoordFixture::Override12
            | TexCoordFixture::Secondary12
            | TexCoordFixture::TexCoord13
            | TexCoordFixture::Missing13
            | TexCoordFixture::Override13
            | TexCoordFixture::Secondary13
            | TexCoordFixture::TexCoord14
            | TexCoordFixture::Missing14
            | TexCoordFixture::Override14
            | TexCoordFixture::Secondary14
            | TexCoordFixture::TexCoord15
            | TexCoordFixture::Missing15
            | TexCoordFixture::Override15
            | TexCoordFixture::Secondary15
            | TexCoordFixture::TexCoord16
    );
    let include_uv13 = matches!(
        kind,
        TexCoordFixture::TexCoord13
            | TexCoordFixture::Override13
            | TexCoordFixture::Secondary13
            | TexCoordFixture::TexCoord14
            | TexCoordFixture::Missing14
            | TexCoordFixture::Override14
            | TexCoordFixture::Secondary14
            | TexCoordFixture::TexCoord15
            | TexCoordFixture::Missing15
            | TexCoordFixture::Override15
            | TexCoordFixture::Secondary15
            | TexCoordFixture::TexCoord16
    );
    let include_uv14 = matches!(
        kind,
        TexCoordFixture::TexCoord14
            | TexCoordFixture::Override14
            | TexCoordFixture::Secondary14
            | TexCoordFixture::TexCoord15
            | TexCoordFixture::Missing15
            | TexCoordFixture::Override15
            | TexCoordFixture::Secondary15
            | TexCoordFixture::TexCoord16
    );
    let include_uv15 = matches!(
        kind,
        TexCoordFixture::TexCoord15
            | TexCoordFixture::Override15
            | TexCoordFixture::Secondary15
            | TexCoordFixture::TexCoord16
    );
    let include_uv16 = matches!(kind, TexCoordFixture::TexCoord16);
    let mut attributes = json!({ "POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2 });
    let mut next_view = 3;
    if include_uv1 {
        attributes["TEXCOORD_1"] = json!(next_view);
        next_view += 1;
    }
    if include_uv2 {
        attributes["TEXCOORD_2"] = json!(next_view);
        next_view += 1;
    }
    if include_uv3 {
        attributes["TEXCOORD_3"] = json!(next_view);
        next_view += 1;
    }
    if include_uv4 {
        attributes["TEXCOORD_4"] = json!(next_view);
        next_view += 1;
    }
    if include_uv5 {
        attributes["TEXCOORD_5"] = json!(next_view);
        next_view += 1;
    }
    if include_uv6 {
        attributes["TEXCOORD_6"] = json!(next_view);
        next_view += 1;
    }
    if include_uv7 {
        attributes["TEXCOORD_7"] = json!(next_view);
        next_view += 1;
    }
    if include_uv8 {
        attributes["TEXCOORD_8"] = json!(next_view);
        next_view += 1;
    }
    if include_uv9 {
        attributes["TEXCOORD_9"] = json!(next_view);
        next_view += 1;
    }
    if include_uv10 {
        attributes["TEXCOORD_10"] = json!(next_view);
        next_view += 1;
    }
    if include_uv11 {
        attributes["TEXCOORD_11"] = json!(next_view);
        next_view += 1;
    }
    if include_uv12 {
        attributes["TEXCOORD_12"] = json!(next_view);
        next_view += 1;
    }
    if include_uv13 {
        attributes["TEXCOORD_13"] = json!(next_view);
        next_view += 1;
    }
    if include_uv14 {
        attributes["TEXCOORD_14"] = json!(next_view);
        next_view += 1;
    }
    if include_uv15 {
        attributes["TEXCOORD_15"] = json!(next_view);
        next_view += 1;
    }
    if include_uv16 {
        attributes["TEXCOORD_16"] = json!(next_view);
        next_view += 1;
    }
    let index_accessor = next_view;
    let image_view = index_accessor + 1;

    let mut accessors = vec![
        json!({ "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3", "min": [-0.7, -0.9, 0.0], "max": [0.7, 0.9, 0.0] }),
        json!({ "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" }),
        json!({ "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" }),
    ];
    let mut buffer_views = vec![
        json!({ "buffer": 0, "byteOffset": pos_offset, "byteLength": 48, "target": 34962 }),
        json!({ "buffer": 0, "byteOffset": nrm_offset, "byteLength": 48, "target": 34962 }),
        json!({ "buffer": 0, "byteOffset": uv_offset, "byteLength": 32, "target": 34962 }),
    ];
    if include_uv1 {
        accessors.push(json!({
            "bufferView": buffer_views.len(),
            "componentType": 5126,
            "count": 4,
            "type": "VEC2"
        }));
        buffer_views.push(
            json!({ "buffer": 0, "byteOffset": uv1_offset, "byteLength": 32, "target": 34962 }),
        );
    }
    if include_uv2 {
        accessors.push(json!({
            "bufferView": buffer_views.len(),
            "componentType": 5126,
            "count": 4,
            "type": "VEC2"
        }));
        buffer_views.push(
            json!({ "buffer": 0, "byteOffset": uv2_offset, "byteLength": 32, "target": 34962 }),
        );
    }
    if include_uv3 {
        accessors.push(json!({
            "bufferView": buffer_views.len(),
            "componentType": 5126,
            "count": 4,
            "type": "VEC2"
        }));
        buffer_views.push(
            json!({ "buffer": 0, "byteOffset": uv3_offset, "byteLength": 32, "target": 34962 }),
        );
    }
    if include_uv4 {
        accessors.push(json!({
            "bufferView": buffer_views.len(),
            "componentType": 5126,
            "count": 4,
            "type": "VEC2"
        }));
        buffer_views.push(
            json!({ "buffer": 0, "byteOffset": uv4_offset, "byteLength": 32, "target": 34962 }),
        );
    }
    if include_uv5 {
        accessors.push(json!({
            "bufferView": buffer_views.len(),
            "componentType": 5126,
            "count": 4,
            "type": "VEC2"
        }));
        buffer_views.push(
            json!({ "buffer": 0, "byteOffset": uv5_offset, "byteLength": 32, "target": 34962 }),
        );
    }
    if include_uv6 {
        accessors.push(json!({
            "bufferView": buffer_views.len(),
            "componentType": 5126,
            "count": 4,
            "type": "VEC2"
        }));
        buffer_views.push(
            json!({ "buffer": 0, "byteOffset": uv6_offset, "byteLength": 32, "target": 34962 }),
        );
    }
    if include_uv7 {
        accessors.push(json!({
            "bufferView": buffer_views.len(),
            "componentType": 5126,
            "count": 4,
            "type": "VEC2"
        }));
        buffer_views.push(
            json!({ "buffer": 0, "byteOffset": uv7_offset, "byteLength": 32, "target": 34962 }),
        );
    }
    if include_uv8 {
        accessors.push(json!({
            "bufferView": buffer_views.len(),
            "componentType": 5126,
            "count": 4,
            "type": "VEC2"
        }));
        buffer_views.push(
            json!({ "buffer": 0, "byteOffset": uv8_offset, "byteLength": 32, "target": 34962 }),
        );
    }
    if include_uv9 {
        accessors.push(json!({
            "bufferView": buffer_views.len(),
            "componentType": 5126,
            "count": 4,
            "type": "VEC2"
        }));
        buffer_views.push(
            json!({ "buffer": 0, "byteOffset": uv9_offset, "byteLength": 32, "target": 34962 }),
        );
    }
    if include_uv10 {
        accessors.push(json!({
            "bufferView": buffer_views.len(),
            "componentType": 5126,
            "count": 4,
            "type": "VEC2"
        }));
        buffer_views.push(
            json!({ "buffer": 0, "byteOffset": uv10_offset, "byteLength": 32, "target": 34962 }),
        );
    }
    if include_uv11 {
        accessors.push(json!({
            "bufferView": buffer_views.len(),
            "componentType": 5126,
            "count": 4,
            "type": "VEC2"
        }));
        buffer_views.push(
            json!({ "buffer": 0, "byteOffset": uv11_offset, "byteLength": 32, "target": 34962 }),
        );
    }
    if include_uv12 {
        accessors.push(json!({
            "bufferView": buffer_views.len(),
            "componentType": 5126,
            "count": 4,
            "type": "VEC2"
        }));
        buffer_views.push(
            json!({ "buffer": 0, "byteOffset": uv12_offset, "byteLength": 32, "target": 34962 }),
        );
    }
    if include_uv13 {
        accessors.push(json!({
            "bufferView": buffer_views.len(),
            "componentType": 5126,
            "count": 4,
            "type": "VEC2"
        }));
        buffer_views.push(
            json!({ "buffer": 0, "byteOffset": uv13_offset, "byteLength": 32, "target": 34962 }),
        );
    }
    if include_uv14 {
        accessors.push(json!({
            "bufferView": buffer_views.len(),
            "componentType": 5126,
            "count": 4,
            "type": "VEC2"
        }));
        buffer_views.push(
            json!({ "buffer": 0, "byteOffset": uv14_offset, "byteLength": 32, "target": 34962 }),
        );
    }
    if include_uv15 {
        accessors.push(json!({
            "bufferView": buffer_views.len(),
            "componentType": 5126,
            "count": 4,
            "type": "VEC2"
        }));
        buffer_views.push(
            json!({ "buffer": 0, "byteOffset": uv15_offset, "byteLength": 32, "target": 34962 }),
        );
    }
    if include_uv16 {
        accessors.push(json!({
            "bufferView": buffer_views.len(),
            "componentType": 5126,
            "count": 4,
            "type": "VEC2"
        }));
        buffer_views.push(
            json!({ "buffer": 0, "byteOffset": uv16_offset, "byteLength": 32, "target": 34962 }),
        );
    }
    accessors.push(json!({
        "bufferView": buffer_views.len(),
        "componentType": 5123,
        "count": 6,
        "type": "SCALAR"
    }));
    buffer_views
        .push(json!({ "buffer": 0, "byteOffset": idx_offset, "byteLength": 12, "target": 34963 }));
    buffer_views.push(json!({ "buffer": 0, "byteOffset": png_offset, "byteLength": png.len() }));

    let mut json = json!({
        "asset": { "version": "2.0", "generator": "upap-render-fixture-texcoord" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": [{ "mesh": 0, "name": "Head" }],
        "meshes": [{
            "name": "Face",
            "primitives": [{
                "attributes": attributes,
                "indices": index_accessor,
                "material": 0
            }]
        }],
        "materials": [{
            "name": "FaceMat",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "baseColorTexture": { "index": 0 },
                "metallicFactor": 0.0,
                "roughnessFactor": 1.0
            }
        }],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": image_view, "mimeType": "image/png" }],
        "accessors": accessors,
        "bufferViews": buffer_views,
        "buffers": [{ "byteLength": bin.len() }]
    });
    match kind {
        TexCoordFixture::Tex1 => {
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"]["texCoord"] = json!(1);
        }
        TexCoordFixture::Tex0 => {
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"]["texCoord"] = json!(0);
        }
        TexCoordFixture::Missing => {
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"]["texCoord"] = json!(1);
        }
        TexCoordFixture::Override => {
            json["extensionsUsed"] = json!(["KHR_texture_transform"]);
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"] = json!({
                "index": 0,
                "texCoord": 0,
                "extensions": { "KHR_texture_transform": { "texCoord": 1 } }
            });
        }
        TexCoordFixture::Secondary
        | TexCoordFixture::Secondary2
        | TexCoordFixture::Secondary3
        | TexCoordFixture::Secondary4
        | TexCoordFixture::Secondary5
        | TexCoordFixture::Secondary6
        | TexCoordFixture::Secondary7
        | TexCoordFixture::Secondary8
        | TexCoordFixture::Secondary9
        | TexCoordFixture::Secondary10
        | TexCoordFixture::Secondary11
        | TexCoordFixture::Secondary12
        | TexCoordFixture::Secondary13
        | TexCoordFixture::Secondary14
        | TexCoordFixture::Secondary15 => {
            json["textures"] = json!([{ "source": 0 }, { "source": 1 }]);
            json["images"] = json!([
                { "bufferView": image_view, "mimeType": "image/png" },
                { "bufferView": image_view + 1, "mimeType": "image/png" }
            ]);
            json["bufferViews"].as_array_mut().unwrap().push(json!({
                "buffer": 0,
                "byteOffset": map_offset,
                "byteLength": map.len()
            }));
            json["materials"][0]["pbrMetallicRoughness"]["metallicRoughnessTexture"] = json!({
                "index": 1,
                "texCoord": if matches!(kind, TexCoordFixture::Secondary15) {
                    15
                } else if matches!(kind, TexCoordFixture::Secondary14) {
                    14
                } else if matches!(kind, TexCoordFixture::Secondary13) {
                    13
                } else if matches!(kind, TexCoordFixture::Secondary12) {
                    12
                } else if matches!(kind, TexCoordFixture::Secondary11) {
                    11
                } else if matches!(kind, TexCoordFixture::Secondary10) {
                    10
                } else if matches!(kind, TexCoordFixture::Secondary9) {
                    9
                } else if matches!(kind, TexCoordFixture::Secondary8) {
                    8
                } else if matches!(kind, TexCoordFixture::Secondary7) {
                    7
                } else if matches!(kind, TexCoordFixture::Secondary6) {
                    6
                } else if matches!(kind, TexCoordFixture::Secondary5) {
                    5
                } else if matches!(kind, TexCoordFixture::Secondary4) {
                    4
                } else if matches!(kind, TexCoordFixture::Secondary3) {
                    3
                } else if matches!(kind, TexCoordFixture::Secondary2) {
                    2
                } else {
                    1
                }
            });
        }
        TexCoordFixture::TexCoord2 | TexCoordFixture::Missing2 => {
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"]["texCoord"] = json!(2);
        }
        TexCoordFixture::TexCoord3 | TexCoordFixture::Missing3 => {
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"]["texCoord"] = json!(3);
        }
        TexCoordFixture::TexCoord4 | TexCoordFixture::Missing4 => {
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"]["texCoord"] = json!(4);
        }
        TexCoordFixture::TexCoord5 | TexCoordFixture::Missing5 => {
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"]["texCoord"] = json!(5);
        }
        TexCoordFixture::TexCoord6 | TexCoordFixture::Missing6 => {
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"]["texCoord"] = json!(6);
        }
        TexCoordFixture::TexCoord7 | TexCoordFixture::Missing7 => {
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"]["texCoord"] = json!(7);
        }
        TexCoordFixture::TexCoord8 | TexCoordFixture::Missing8 => {
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"]["texCoord"] = json!(8);
        }
        TexCoordFixture::TexCoord9 | TexCoordFixture::Missing9 => {
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"]["texCoord"] = json!(9);
        }
        TexCoordFixture::TexCoord10 | TexCoordFixture::Missing10 => {
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"]["texCoord"] =
                json!(10);
        }
        TexCoordFixture::TexCoord11 | TexCoordFixture::Missing11 => {
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"]["texCoord"] =
                json!(11);
        }
        TexCoordFixture::TexCoord12 | TexCoordFixture::Missing12 => {
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"]["texCoord"] =
                json!(12);
        }
        TexCoordFixture::TexCoord13 | TexCoordFixture::Missing13 => {
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"]["texCoord"] =
                json!(13);
        }
        TexCoordFixture::TexCoord14 | TexCoordFixture::Missing14 => {
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"]["texCoord"] =
                json!(14);
        }
        TexCoordFixture::TexCoord15 | TexCoordFixture::Missing15 => {
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"]["texCoord"] =
                json!(15);
        }
        TexCoordFixture::TexCoord16 => {
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"]["texCoord"] =
                json!(16);
        }
        TexCoordFixture::Override2 => {
            json["extensionsUsed"] = json!(["KHR_texture_transform"]);
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"] = json!({
                "index": 0,
                "texCoord": 0,
                "extensions": { "KHR_texture_transform": { "texCoord": 2 } }
            });
        }
        TexCoordFixture::Override3 => {
            json["extensionsUsed"] = json!(["KHR_texture_transform"]);
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"] = json!({
                "index": 0,
                "texCoord": 0,
                "extensions": { "KHR_texture_transform": { "texCoord": 3 } }
            });
        }
        TexCoordFixture::Override4 => {
            json["extensionsUsed"] = json!(["KHR_texture_transform"]);
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"] = json!({
                "index": 0,
                "texCoord": 0,
                "extensions": { "KHR_texture_transform": { "texCoord": 4 } }
            });
        }
        TexCoordFixture::Override5 => {
            json["extensionsUsed"] = json!(["KHR_texture_transform"]);
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"] = json!({
                "index": 0,
                "texCoord": 0,
                "extensions": { "KHR_texture_transform": { "texCoord": 5 } }
            });
        }
        TexCoordFixture::Override6 => {
            json["extensionsUsed"] = json!(["KHR_texture_transform"]);
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"] = json!({
                "index": 0,
                "texCoord": 0,
                "extensions": { "KHR_texture_transform": { "texCoord": 6 } }
            });
        }
        TexCoordFixture::Override7 => {
            json["extensionsUsed"] = json!(["KHR_texture_transform"]);
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"] = json!({
                "index": 0,
                "texCoord": 0,
                "extensions": { "KHR_texture_transform": { "texCoord": 7 } }
            });
        }
        TexCoordFixture::Override8 => {
            json["extensionsUsed"] = json!(["KHR_texture_transform"]);
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"] = json!({
                "index": 0,
                "texCoord": 0,
                "extensions": { "KHR_texture_transform": { "texCoord": 8 } }
            });
        }
        TexCoordFixture::Override9 => {
            json["extensionsUsed"] = json!(["KHR_texture_transform"]);
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"] = json!({
                "index": 0,
                "texCoord": 0,
                "extensions": { "KHR_texture_transform": { "texCoord": 9 } }
            });
        }
        TexCoordFixture::Override10 => {
            json["extensionsUsed"] = json!(["KHR_texture_transform"]);
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"] = json!({
                "index": 0,
                "texCoord": 0,
                "extensions": { "KHR_texture_transform": { "texCoord": 10 } }
            });
        }
        TexCoordFixture::Override11 => {
            json["extensionsUsed"] = json!(["KHR_texture_transform"]);
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"] = json!({
                "index": 0,
                "texCoord": 0,
                "extensions": { "KHR_texture_transform": { "texCoord": 11 } }
            });
        }
        TexCoordFixture::Override12 => {
            json["extensionsUsed"] = json!(["KHR_texture_transform"]);
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"] = json!({
                "index": 0,
                "texCoord": 0,
                "extensions": { "KHR_texture_transform": { "texCoord": 12 } }
            });
        }
        TexCoordFixture::Override13 => {
            json["extensionsUsed"] = json!(["KHR_texture_transform"]);
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"] = json!({
                "index": 0,
                "texCoord": 0,
                "extensions": { "KHR_texture_transform": { "texCoord": 13 } }
            });
        }
        TexCoordFixture::Override14 => {
            json["extensionsUsed"] = json!(["KHR_texture_transform"]);
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"] = json!({
                "index": 0,
                "texCoord": 0,
                "extensions": { "KHR_texture_transform": { "texCoord": 14 } }
            });
        }
        TexCoordFixture::Override15 => {
            json["extensionsUsed"] = json!(["KHR_texture_transform"]);
            json["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"] = json!({
                "index": 0,
                "texCoord": 0,
                "extensions": { "KHR_texture_transform": { "texCoord": 15 } }
            });
        }
        TexCoordFixture::Omitted | TexCoordFixture::Leftover => {}
    }
    if vrm1 {
        let mut used = json
            .get("extensionsUsed")
            .cloned()
            .unwrap_or_else(|| json!([]));
        if let Some(items) = used.as_array_mut() {
            items.push(json!("VRMC_vrm"));
            items.push(json!("KHR_materials_unlit"));
        }
        json["extensionsUsed"] = used;
        json["materials"][0]["extensions"] = json!({ "KHR_materials_unlit": {} });
        json["extensions"] = json!({
            "VRMC_vrm": {
                "specVersion": "1.0",
                "meta": { "name": "Demo Textured VRM1 TexCoord" }
            }
        });
        if matches!(kind, TexCoordFixture::Leftover) {
            json["extensionsUsed"]
                .as_array_mut()
                .unwrap()
                .push(json!("VRM"));
            json["extensions"]["VRM"] = json!({
                "materialProperties": [{
                    "name": "FaceMat",
                    "shader": "VRM/MToon",
                    "textureProperties": { "_MainTex": 0 },
                    "floatProperties": { "_MainTex_ST": 1.0 }
                }]
            });
        }
    } else {
        let mut used = json
            .get("extensionsUsed")
            .cloned()
            .unwrap_or_else(|| json!([]));
        if let Some(items) = used.as_array_mut() {
            items.push(json!("VRM"));
        }
        json["extensionsUsed"] = used;
        json["extensions"] = json!({
            "VRM": {
                "meta": { "title": "Demo Textured VRM TexCoord" },
                "materialProperties": [{
                    "name": "FaceMat",
                    "shader": "VRM/UnlitTexture",
                    "textureProperties": { "_MainTex": 0 }
                }]
            }
        });
        if matches!(kind, TexCoordFixture::Leftover) {
            json["extensions"]["VRM"]["materialProperties"][0]["vectorProperties"] =
                json!({ "_MainTex_ST": [1.0, 1.0, 0.5, 0.0] });
        }
    }
    pack_glb(&json.to_string(), &bin)
}

fn pack_glb(json: &str, bin: &[u8]) -> Vec<u8> {
    let mut json_bytes = json.as_bytes().to_vec();
    while json_bytes.len() % 4 != 0 {
        json_bytes.push(b' ');
    }
    let mut bin_bytes = bin.to_vec();
    while bin_bytes.len() % 4 != 0 {
        bin_bytes.push(0);
    }
    let total = 12 + 8 + json_bytes.len() + 8 + bin_bytes.len();
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(b"glTF");
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&(total as u32).to_le_bytes());
    out.extend_from_slice(&(json_bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x4E4F534Au32.to_le_bytes());
    out.extend_from_slice(&json_bytes);
    out.extend_from_slice(&(bin_bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x004E4942u32.to_le_bytes());
    out.extend_from_slice(&bin_bytes);
    out
}
