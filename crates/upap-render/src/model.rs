use crate::constraint::{constraint_rig, ConstraintRig};
use crate::spring::{expand_vrm0_chains, spring_rig, SpringRig, SpringSim};
use glam::{Mat4, Vec2, Vec3};
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct NodePose {
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub local: Mat4,
}

#[derive(Debug, Clone)]
pub struct SkinAsset {
    pub joints: Vec<usize>,
    pub inverse_bind: Vec<Mat4>,
}

#[derive(Debug, Clone)]
pub struct SkinWeights {
    pub skin_index: usize,
    pub joints: Vec<[u16; 4]>,
    pub weights: Vec<[f32; 4]>,
}

#[derive(Debug, Clone, Default)]
pub struct HeadRig {
    pub head: Option<usize>,
    pub neck: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextureWrap {
    #[default]
    Repeat,
    ClampToEdge,
    MirroredRepeat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextureFilter {
    #[default]
    Nearest,
    Linear,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextureSampler {
    pub wrap_s: TextureWrap,
    pub wrap_t: TextureWrap,
    pub mag_filter: TextureFilter,
    pub min_filter: TextureFilter,
    pub declared: bool,
}

impl Default for TextureSampler {
    fn default() -> Self {
        Self {
            wrap_s: TextureWrap::Repeat,
            wrap_t: TextureWrap::Repeat,
            mag_filter: TextureFilter::Nearest,
            min_filter: TextureFilter::Nearest,
            declared: false,
        }
    }
}

impl TextureSampler {
    pub fn cpu_filter(self) -> TextureFilter {
        if self.declared {
            self.mag_filter
        } else {
            TextureFilter::Nearest
        }
    }

    pub fn wgpu_filter(self) -> TextureFilter {
        if self.declared {
            self.mag_filter
        } else {
            TextureFilter::Linear
        }
    }
}

#[derive(Debug, Clone)]
pub struct TextureImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub sampler: TextureSampler,
}

#[derive(Debug, Clone)]
pub struct MorphTarget {
    pub name: String,
    pub position_deltas: Vec<[f32; 3]>,
    pub normal_deltas: Vec<[f32; 3]>,
}

#[derive(Debug, Clone)]
pub struct MeshPrimitive {
    pub mesh_index: usize,
    pub node_index: usize,
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub tangents: Vec<[f32; 4]>,
    pub uvs: Vec<[f32; 2]>,
    pub uvs1: Vec<[f32; 2]>,
    pub uvs2: Vec<[f32; 2]>,
    pub uvs3: Vec<[f32; 2]>,
    pub uvs4: Vec<[f32; 2]>,
    pub uvs5: Vec<[f32; 2]>,
    pub uvs6: Vec<[f32; 2]>,
    pub uvs7: Vec<[f32; 2]>,
    pub uvs8: Vec<[f32; 2]>,
    pub uvs9: Vec<[f32; 2]>,
    pub uvs10: Vec<[f32; 2]>,
    pub uvs11: Vec<[f32; 2]>,
    pub uvs12: Vec<[f32; 2]>,
    pub uvs13: Vec<[f32; 2]>,
    pub uvs14: Vec<[f32; 2]>,
    pub uvs15: Vec<[f32; 2]>,
    pub colors: Vec<[f32; 4]>,
    pub indices: Vec<u32>,
    pub morphs: Vec<MorphTarget>,
    pub texture: Option<usize>,
    pub material_index: Option<usize>,
    pub base_color: [f32; 4],
    pub skin: Option<SkinWeights>,
}

#[derive(Debug, Clone)]
pub struct BlendBind {
    pub mesh_index: usize,
    pub morph_index: usize,
    pub weight: f32,
}

#[derive(Debug, Clone)]
pub struct MaterialColorBind {
    pub material_index: usize,
    pub target: [f32; 4],
}

#[derive(Debug, Clone)]
pub struct MaterialEmissionBind {
    pub material_index: usize,
    pub target: [f32; 3],
}

#[derive(Debug, Clone)]
pub struct MaterialShadeBind {
    pub material_index: usize,
    pub target: [f32; 3],
}

#[derive(Debug, Clone)]
pub struct MaterialRimBind {
    pub material_index: usize,
    pub target: [f32; 3],
}

#[derive(Debug, Clone)]
pub struct MaterialMatcapBind {
    pub material_index: usize,
    pub target: [f32; 3],
}

#[derive(Debug, Clone)]
pub struct MaterialOutlineBind {
    pub material_index: usize,
    pub target: [f32; 3],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutlineWidthMode {
    #[default]
    Unspecified,
    None,
    World,
    Screen,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialOutlineWidth {
    pub mode: OutlineWidthMode,
    pub factor: f32,
}

impl Default for MaterialOutlineWidth {
    fn default() -> Self {
        Self {
            mode: OutlineWidthMode::Unspecified,
            factor: 0.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct MaterialOutlineWidthBind {
    pub material_index: usize,
    pub target: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialOutlineScaledMaxDistance {
    pub distance: f32,
    pub enabled: bool,
    pub vrm1: bool,
}

impl Default for MaterialOutlineScaledMaxDistance {
    fn default() -> Self {
        Self {
            distance: 0.0,
            enabled: false,
            vrm1: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct MaterialOutlineScaledMaxDistanceBind {
    pub material_index: usize,
    pub target: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutlineColorMode {
    #[default]
    Unspecified,
    Fixed,
    Mixed,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialOutlineColorMode {
    pub mode: OutlineColorMode,
    pub value: f32,
    pub enabled: bool,
    pub vrm1: bool,
}

impl Default for MaterialOutlineColorMode {
    fn default() -> Self {
        Self {
            mode: OutlineColorMode::Unspecified,
            value: 0.0,
            enabled: false,
            vrm1: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct MaterialOutlineColorModeBind {
    pub material_index: usize,
    pub target: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CullMode {
    #[default]
    Unspecified,
    Off,
    Front,
    Back,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialCull {
    pub mode: CullMode,
    pub outline_mode: CullMode,
    pub value: f32,
    pub enabled: bool,
    pub vrm1: bool,
}

impl Default for MaterialCull {
    fn default() -> Self {
        Self {
            mode: CullMode::Unspecified,
            outline_mode: CullMode::Unspecified,
            value: 0.0,
            enabled: false,
            vrm1: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MaterialUnlit {
    pub enabled: bool,
    pub vrm1: bool,
}

pub fn shader_is_unlit(shader: &str) -> bool {
    shader.to_ascii_lowercase().contains("unlit")
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialOcclusion {
    pub texture: Option<usize>,
    pub strength: f32,
}

impl Default for MaterialOcclusion {
    fn default() -> Self {
        Self {
            texture: None,
            strength: 1.0,
        }
    }
}

impl MaterialOcclusion {
    pub fn enabled(self) -> bool {
        self.texture.is_some()
    }
}

/// glTF occlusion: `1 + strength * (sampled.r - 1)`. Strength defaults to 1.
pub fn occlusion_factor(sampled: f32, strength: f32) -> f32 {
    let sampled = sampled.clamp(0.0, 1.0);
    let strength = strength.clamp(0.0, 1.0);
    1.0 + strength * (sampled - 1.0)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialMetallicRoughness {
    pub texture: Option<usize>,
    pub metallic_factor: f32,
    pub roughness_factor: f32,
    pub factors_declared: bool,
}

impl Default for MaterialMetallicRoughness {
    fn default() -> Self {
        Self {
            texture: None,
            metallic_factor: 1.0,
            roughness_factor: 1.0,
            factors_declared: false,
        }
    }
}

impl MaterialMetallicRoughness {
    pub fn enabled(self) -> bool {
        self.texture.is_some() || self.factors_declared
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialTextureTransform {
    pub offset: [f32; 2],
    pub rotation: f32,
    pub scale: [f32; 2],
    pub enabled: bool,
    pub tex_coord: u8,
}

impl Default for MaterialTextureTransform {
    fn default() -> Self {
        Self {
            offset: [0.0, 0.0],
            rotation: 0.0,
            scale: [1.0, 1.0],
            enabled: false,
            tex_coord: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct MaterialTextureTransforms {
    pub albedo: MaterialTextureTransform,
    pub shade: MaterialTextureTransform,
    pub rim: MaterialTextureTransform,
    pub matcap: MaterialTextureTransform,
    pub emission: MaterialTextureTransform,
    pub uv_mask: MaterialTextureTransform,
    pub shading: MaterialTextureTransform,
    pub normal: MaterialTextureTransform,
    pub receive_shadow: MaterialTextureTransform,
    pub occlusion: MaterialTextureTransform,
    pub metallic_roughness: MaterialTextureTransform,
    pub outline_width: MaterialTextureTransform,
}

/// glTF `texCoord` 0 uses `TEXCOORD_0`. `texCoord` 1 uses `TEXCOORD_1`.
/// `texCoord` 2 uses `TEXCOORD_2`. `texCoord` 3 uses `TEXCOORD_3`.
/// `texCoord` 4 uses `TEXCOORD_4`. `texCoord` 5 uses `TEXCOORD_5`.
/// `texCoord` 6 uses `TEXCOORD_6`. `texCoord` 7 uses `TEXCOORD_7`.
/// `texCoord` 8 uses `TEXCOORD_8`. `texCoord` 9 uses `TEXCOORD_9`.
/// `texCoord` 10 uses `TEXCOORD_10`. `texCoord` 11 uses `TEXCOORD_11`.
/// `texCoord` 12 uses `TEXCOORD_12`. `texCoord` 13 uses `TEXCOORD_13`.
/// `texCoord` 14 uses `TEXCOORD_14`. `texCoord` 15 uses `TEXCOORD_15`. Later
/// sets stay unread and fall back to `TEXCOORD_0`.
pub fn select_tex_coord(uvs: [[f32; 2]; 16], tex_coord: u8) -> [f32; 2] {
    match tex_coord {
        1..=15 => uvs[tex_coord as usize],
        _ => uvs[0],
    }
}

/// Picks the declared UV set, then applies `KHR_texture_transform`.
pub fn texture_sample_uv(uvs: [[f32; 2]; 16], transform: MaterialTextureTransform) -> [f32; 2] {
    apply_texture_transform(select_tex_coord(uvs, transform.tex_coord), transform)
}

fn normalize_tex_coord(tex_coord: u32) -> u8 {
    match tex_coord {
        1 => 1,
        2 => 2,
        3 => 3,
        4 => 4,
        5 => 5,
        6 => 6,
        7 => 7,
        8 => 8,
        9 => 9,
        10 => 10,
        11 => 11,
        12 => 12,
        13 => 13,
        14 => 14,
        15 => 15,
        _ => 0,
    }
}

/// glTF `KHR_texture_transform`: scale, then rotate counter-clockwise around the
/// origin, then translate. Identity values leave the UV unchanged.
pub fn apply_texture_transform(uv: [f32; 2], transform: MaterialTextureTransform) -> [f32; 2] {
    if !transform.enabled {
        return uv;
    }
    let scaled = [uv[0] * transform.scale[0], uv[1] * transform.scale[1]];
    let (sin, cos) = transform.rotation.sin_cos();
    [
        cos * scaled[0] - sin * scaled[1] + transform.offset[0],
        sin * scaled[0] + cos * scaled[1] + transform.offset[1],
    ]
}

/// glTF metallic-roughness: `metallic = metallicFactor * B`, `roughness = roughnessFactor * G`.
pub fn metallic_roughness_values(
    sampled_g: f32,
    sampled_b: f32,
    metallic_factor: f32,
    roughness_factor: f32,
) -> (f32, f32) {
    (
        (metallic_factor * sampled_b).clamp(0.0, 1.0),
        (roughness_factor * sampled_g).clamp(0.0, 1.0),
    )
}

/// Adds a Blinn-Phong highlight from the resolved metallic and roughness.
/// Roughness 1 produces no highlight, so a fully rough map matches omitted playback.
pub fn metallic_roughness_specular(
    albedo: [f32; 3],
    normal: [f32; 3],
    light: [f32; 3],
    view: [f32; 3],
    metallic: f32,
    roughness: f32,
    received: f32,
) -> [f32; 3] {
    let n = Vec3::from_array(normal).normalize_or_zero();
    let l = Vec3::from_array(light).normalize_or_zero();
    let v = Vec3::from_array(view).normalize_or_zero();
    let ndotl = n.dot(l).max(0.0);
    if ndotl <= 0.0 {
        return [0.0, 0.0, 0.0];
    }
    let h = (l + v).normalize_or_zero();
    let ndoth = n.dot(h).max(0.0);
    let smoothness = 1.0 - roughness.clamp(0.0, 1.0);
    if smoothness <= 0.0 {
        return [0.0, 0.0, 0.0];
    }
    let shininess = 8.0 + smoothness * 24.0;
    let spec = ndoth.powf(shininess) * ndotl * received.clamp(0.0, 1.0) * smoothness;
    let metal = metallic.clamp(0.0, 1.0);
    [
        (0.04 + (albedo[0] - 0.04) * metal) * spec,
        (0.04 + (albedo[1] - 0.04) * metal) * spec,
        (0.04 + (albedo[2] - 0.04) * metal) * spec,
    ]
}

#[derive(Debug, Clone)]
pub struct MaterialCullBind {
    pub material_index: usize,
    pub target: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialCutoff {
    pub cutoff: f32,
    pub enabled: bool,
    pub vrm1: bool,
}

impl Default for MaterialCutoff {
    fn default() -> Self {
        Self {
            cutoff: 0.5,
            enabled: false,
            vrm1: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct MaterialCutoffBind {
    pub material_index: usize,
    pub target: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BlendMode {
    #[default]
    Unspecified,
    Opaque,
    Cutout,
    Transparent,
    TransparentWithZWrite,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialBlend {
    pub mode: BlendMode,
    pub value: f32,
    pub enabled: bool,
    pub zwrite: bool,
    pub vrm1: bool,
}

impl Default for MaterialBlend {
    fn default() -> Self {
        Self {
            mode: BlendMode::Unspecified,
            value: 0.0,
            enabled: false,
            zwrite: true,
            vrm1: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct MaterialBlendBind {
    pub material_index: usize,
    pub target: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialRenderQueue {
    pub queue: i32,
    pub offset: i32,
    pub enabled: bool,
    pub vrm1: bool,
}

impl Default for MaterialRenderQueue {
    fn default() -> Self {
        Self {
            queue: 2000,
            offset: 0,
            enabled: false,
            vrm1: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FirstPersonFlag {
    #[default]
    Auto,
    Both,
    ThirdPersonOnly,
    FirstPersonOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ViewMode {
    #[default]
    ThirdPerson,
    FirstPerson,
}

#[derive(Debug, Clone)]
pub struct FirstPersonRig {
    pub bone: Option<usize>,
    pub flags_by_mesh: BTreeMap<usize, FirstPersonFlag>,
    pub flags_by_node: BTreeMap<usize, FirstPersonFlag>,
    pub vrm1: bool,
    pub declared: bool,
    pub offset: [f32; 3],
    pub offset_declared: bool,
}

impl Default for FirstPersonRig {
    fn default() -> Self {
        Self {
            bone: None,
            flags_by_mesh: BTreeMap::new(),
            flags_by_node: BTreeMap::new(),
            vrm1: false,
            declared: false,
            offset: DEFAULT_FIRST_PERSON_OFFSET,
            offset_declared: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewCamera {
    pub eye: [f32; 3],
    pub target: [f32; 3],
    pub up: [f32; 3],
}

impl ViewCamera {
    pub fn third_person() -> Self {
        Self {
            eye: CAMERA_POS,
            target: [0.0, 0.0, 0.0],
            up: [0.0, 1.0, 0.0],
        }
    }

    pub fn is_third_person(self) -> bool {
        self == Self::third_person()
    }
}

impl Default for ViewCamera {
    fn default() -> Self {
        Self::third_person()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialOutlineLightingMix {
    pub mix: f32,
    pub enabled: bool,
    pub vrm1: bool,
}

impl Default for MaterialOutlineLightingMix {
    fn default() -> Self {
        Self {
            mix: 0.0,
            enabled: false,
            vrm1: false,
        }
    }
}

impl MaterialOutlineLightingMix {
    pub fn factor(self) -> f32 {
        if self.enabled {
            self.mix.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

#[derive(Debug, Clone)]
pub struct MaterialOutlineLightingMixBind {
    pub material_index: usize,
    pub target: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialGi {
    pub equalization: f32,
    pub enabled: bool,
    pub vrm1: bool,
}

impl Default for MaterialGi {
    fn default() -> Self {
        Self {
            equalization: 0.0,
            enabled: false,
            vrm1: false,
        }
    }
}

impl MaterialGi {
    pub fn factor(self) -> f32 {
        if self.enabled {
            self.equalization.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

#[derive(Debug, Clone)]
pub struct MaterialGiBind {
    pub material_index: usize,
    pub target: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialReceiveShadow {
    pub rate: f32,
    pub enabled: bool,
    pub vrm1: bool,
    pub texture: Option<usize>,
}

impl Default for MaterialReceiveShadow {
    fn default() -> Self {
        Self {
            rate: 0.0,
            enabled: false,
            vrm1: false,
            texture: None,
        }
    }
}

impl MaterialReceiveShadow {
    pub fn factor(self) -> f32 {
        if self.enabled {
            self.rate.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

#[derive(Debug, Clone)]
pub struct MaterialReceiveShadowBind {
    pub material_index: usize,
    pub target: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialLightColorAttenuation {
    pub attenuation: f32,
    pub enabled: bool,
    pub vrm1: bool,
}

impl Default for MaterialLightColorAttenuation {
    fn default() -> Self {
        Self {
            attenuation: 0.0,
            enabled: false,
            vrm1: false,
        }
    }
}

impl MaterialLightColorAttenuation {
    pub fn factor(self) -> f32 {
        if self.enabled {
            self.attenuation.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

#[derive(Debug, Clone)]
pub struct MaterialLightColorAttenuationBind {
    pub material_index: usize,
    pub target: f32,
}

#[derive(Debug, Clone)]
pub struct MaterialNormalScaleBind {
    pub material_index: usize,
    pub target: f32,
}

#[derive(Debug, Clone)]
pub struct MaterialUvBind {
    pub material_index: usize,
    pub scale: [f32; 2],
    pub offset: [f32; 2],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialUvAnimation {
    pub scroll: [f32; 2],
    pub rotation: f32,
    pub mask_texture: Option<usize>,
    pub mask_blue: bool,
    pub scroll_first: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialShading {
    pub enabled: bool,
    pub vrm0: bool,
    pub shift: f32,
    pub toony: f32,
    pub shift_texture: Option<usize>,
    pub shift_scale: f32,
    pub grade_texture: Option<usize>,
    pub grade_rate: f32,
}

impl Default for MaterialShading {
    fn default() -> Self {
        Self {
            enabled: false,
            vrm0: false,
            shift: 0.0,
            toony: 0.9,
            shift_texture: None,
            shift_scale: 1.0,
            grade_texture: None,
            grade_rate: 1.0,
        }
    }
}

impl MaterialShading {
    pub fn factors(self) -> (f32, f32) {
        if !self.enabled {
            return (0.0, 0.9);
        }
        if self.vrm0 {
            convert_vrm0_shading(self.toony, self.shift)
        } else {
            (self.shift, self.toony.clamp(0.0, 1.0))
        }
    }
}

#[derive(Debug, Clone)]
pub struct MaterialShadingBind {
    pub material_index: usize,
    pub shift: Option<f32>,
    pub toony: Option<f32>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialRimShape {
    pub enabled: bool,
    pub fresnel: f32,
    pub lift: f32,
    pub lighting_mix: f32,
    pub lighting_mix_enabled: bool,
    pub vrm1: bool,
}

impl Default for MaterialRimShape {
    fn default() -> Self {
        Self {
            enabled: false,
            fresnel: 2.0,
            lift: 0.0,
            lighting_mix: 0.0,
            lighting_mix_enabled: false,
            vrm1: false,
        }
    }
}

impl MaterialRimShape {
    pub fn factors(self) -> (f32, f32) {
        if self.enabled {
            (self.fresnel.max(1e-5), self.lift)
        } else {
            (2.0, 0.0)
        }
    }

    pub fn lighting_mix_factor(self) -> f32 {
        if self.lighting_mix_enabled {
            self.lighting_mix.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

#[derive(Debug, Clone)]
pub struct MaterialRimShapeBind {
    pub material_index: usize,
    pub fresnel: Option<f32>,
    pub lift: Option<f32>,
    pub lighting_mix: Option<f32>,
}

impl Default for MaterialUvAnimation {
    fn default() -> Self {
        Self {
            scroll: [0.0, 0.0],
            rotation: 0.0,
            mask_texture: None,
            mask_blue: true,
            scroll_first: false,
        }
    }
}

impl MaterialUvAnimation {
    pub fn is_active(self) -> bool {
        self.scroll[0].abs() > 1e-6 || self.scroll[1].abs() > 1e-6 || self.rotation.abs() > 1e-6
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ExpressionOverride {
    #[default]
    None,
    Block,
    Blend,
}

#[derive(Debug, Clone)]
pub struct BlendGroup {
    pub names: Vec<String>,
    pub binds: Vec<BlendBind>,
    pub material_binds: Vec<MaterialColorBind>,
    pub emission_binds: Vec<MaterialEmissionBind>,
    pub shade_binds: Vec<MaterialShadeBind>,
    pub rim_binds: Vec<MaterialRimBind>,
    pub matcap_binds: Vec<MaterialMatcapBind>,
    pub outline_binds: Vec<MaterialOutlineBind>,
    pub outline_width_binds: Vec<MaterialOutlineWidthBind>,
    pub outline_scaled_max_distance_binds: Vec<MaterialOutlineScaledMaxDistanceBind>,
    pub outline_color_mode_binds: Vec<MaterialOutlineColorModeBind>,
    pub cull_binds: Vec<MaterialCullBind>,
    pub cutoff_binds: Vec<MaterialCutoffBind>,
    pub blend_binds: Vec<MaterialBlendBind>,
    pub outline_lighting_mix_binds: Vec<MaterialOutlineLightingMixBind>,
    pub gi_binds: Vec<MaterialGiBind>,
    pub receive_shadow_binds: Vec<MaterialReceiveShadowBind>,
    pub light_color_attenuation_binds: Vec<MaterialLightColorAttenuationBind>,
    pub normal_scale_binds: Vec<MaterialNormalScaleBind>,
    pub shading_binds: Vec<MaterialShadingBind>,
    pub rim_shape_binds: Vec<MaterialRimShapeBind>,
    pub uv_binds: Vec<MaterialUvBind>,
    pub is_binary: bool,
    pub override_blink: ExpressionOverride,
    pub override_look_at: ExpressionOverride,
    pub override_mouth: ExpressionOverride,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LookAtType {
    #[default]
    Unspecified,
    Bone,
    Expression,
}

const LINEAR_LOOK_CURVE: [f32; 8] = [0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 0.0];
const LOOK_INPUT_MAX_DEGREES: f32 = 90.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LookAtRangeMap {
    pub input_max: f32,
    pub output_scale: f32,
    pub curve: [f32; 8],
}

impl LookAtRangeMap {
    pub fn bone_default() -> Self {
        Self {
            input_max: LOOK_INPUT_MAX_DEGREES,
            output_scale: 10.0,
            curve: LINEAR_LOOK_CURVE,
        }
    }

    pub fn expression_default() -> Self {
        Self {
            input_max: LOOK_INPUT_MAX_DEGREES,
            output_scale: 1.0,
            curve: LINEAR_LOOK_CURVE,
        }
    }
}

impl Default for LookAtRangeMap {
    fn default() -> Self {
        Self::bone_default()
    }
}

#[derive(Debug, Clone)]
pub struct LookAtRig {
    pub left_eye_nodes: Vec<usize>,
    pub right_eye_nodes: Vec<usize>,
    pub origins: BTreeMap<usize, [f32; 3]>,
    pub kind: LookAtType,
    pub maps_declared: bool,
    pub vrm1: bool,
    pub horizontal_inner: LookAtRangeMap,
    pub horizontal_outer: LookAtRangeMap,
    pub vertical_down: LookAtRangeMap,
    pub vertical_up: LookAtRangeMap,
    pub offset_from_head: [f32; 3],
    pub offset_declared: bool,
}

impl Default for LookAtRig {
    fn default() -> Self {
        Self {
            left_eye_nodes: Vec::new(),
            right_eye_nodes: Vec::new(),
            origins: BTreeMap::new(),
            kind: LookAtType::Unspecified,
            maps_declared: false,
            vrm1: false,
            horizontal_inner: LookAtRangeMap::bone_default(),
            horizontal_outer: LookAtRangeMap::bone_default(),
            vertical_down: LookAtRangeMap::bone_default(),
            vertical_up: LookAtRangeMap::bone_default(),
            offset_from_head: DEFAULT_FIRST_PERSON_OFFSET,
            offset_declared: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ModelAsset {
    pub name: String,
    pub primitives: Vec<MeshPrimitive>,
    pub textures: Vec<TextureImage>,
    pub groups: Vec<BlendGroup>,
    pub look_at: LookAtRig,
    pub nodes: Vec<NodePose>,
    pub skins: Vec<SkinAsset>,
    pub head: HeadRig,
    pub material_colors: Vec<[f32; 4]>,
    pub material_emissions: Vec<[f32; 3]>,
    pub material_shades: Vec<[f32; 3]>,
    pub material_rims: Vec<[f32; 3]>,
    pub material_matcaps: Vec<[f32; 3]>,
    pub material_outlines: Vec<[f32; 3]>,
    pub material_outline_widths: Vec<MaterialOutlineWidth>,
    pub material_outline_width_textures: Vec<Option<usize>>,
    pub material_outline_scaled_max_distances: Vec<MaterialOutlineScaledMaxDistance>,
    pub material_outline_color_modes: Vec<MaterialOutlineColorMode>,
    pub material_culls: Vec<MaterialCull>,
    pub material_unlits: Vec<MaterialUnlit>,
    pub material_occlusions: Vec<MaterialOcclusion>,
    pub material_metallic_roughnesses: Vec<MaterialMetallicRoughness>,
    pub material_texture_transforms: Vec<MaterialTextureTransforms>,
    pub material_cutoffs: Vec<MaterialCutoff>,
    pub material_blends: Vec<MaterialBlend>,
    pub material_render_queues: Vec<MaterialRenderQueue>,
    pub material_outline_lighting_mixes: Vec<MaterialOutlineLightingMix>,
    pub material_gis: Vec<MaterialGi>,
    pub material_receive_shadows: Vec<MaterialReceiveShadow>,
    pub material_light_color_attenuations: Vec<MaterialLightColorAttenuation>,
    pub material_normal_textures: Vec<Option<usize>>,
    pub material_normal_scales: Vec<f32>,
    pub material_shade_textures: Vec<Option<usize>>,
    pub material_rim_textures: Vec<Option<usize>>,
    pub material_matcap_textures: Vec<Option<usize>>,
    pub material_emission_textures: Vec<Option<usize>>,
    pub material_uv_animations: Vec<MaterialUvAnimation>,
    pub material_shadings: Vec<MaterialShading>,
    pub material_rim_shapes: Vec<MaterialRimShape>,
    pub first_person: FirstPersonRig,
    pub springs: SpringRig,
    pub constraints: ConstraintRig,
}

#[derive(Debug, Clone)]
pub struct DrawVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub tangent: [f32; 4],
    pub uv: [f32; 2],
    pub uv1: [f32; 2],
    pub uv2: [f32; 2],
    pub uv3: [f32; 2],
    pub uv4: [f32; 2],
    pub uv5: [f32; 2],
    pub uv6: [f32; 2],
    pub uv7: [f32; 2],
    pub uv8: [f32; 2],
    pub uv9: [f32; 2],
    pub uv10: [f32; 2],
    pub uv11: [f32; 2],
    pub uv12: [f32; 2],
    pub uv13: [f32; 2],
    pub uv14: [f32; 2],
    pub uv15: [f32; 2],
    pub color: [f32; 4],
    pub emission: [f32; 3],
    pub shade: [f32; 3],
    pub rim: [f32; 3],
    pub matcap: [f32; 3],
    pub outline: [f32; 3],
    pub outline_width: f32,
}

pub const OUTLINE_WIDTH: f32 = 0.04;

pub fn outline_visible(color: [f32; 3]) -> bool {
    color.iter().any(|channel| *channel > 0.001)
}

pub fn outline_meshes(meshes: &[DrawMesh]) -> Vec<DrawMesh> {
    meshes
        .iter()
        .filter_map(|mesh| {
            if mesh.unlit.enabled
                || !mesh
                    .vertices
                    .iter()
                    .any(|vertex| outline_visible(vertex.outline) && vertex.outline_width > 0.001)
            {
                return None;
            }
            let vertices = mesh
                .vertices
                .iter()
                .map(|vertex| {
                    let mut expanded = vertex.clone();
                    let position = Vec3::from_array(vertex.position);
                    let radial = Vec3::new(position.x, position.y, 0.0);
                    let direction = if radial.length_squared() > 1e-8 {
                        radial.normalize()
                    } else {
                        Vec3::from_array(vertex.normal).normalize_or_zero()
                    };
                    // Push the hull slightly behind the camera so the original
                    // mesh still wins the depth test on the interior.
                    expanded.position = (position + direction * vertex.outline_width.max(0.0)
                        - Vec3::Z * 0.002)
                        .to_array();
                    expanded
                })
                .collect();
            Some(DrawMesh {
                vertices,
                indices: mesh.indices.clone(),
                texture: mesh.texture,
                shade_texture: mesh.shade_texture,
                rim_texture: mesh.rim_texture,
                matcap_texture: mesh.matcap_texture,
                emission_texture: mesh.emission_texture,
                uv_animation: mesh.uv_animation,
                shading: mesh.shading,
                rim_shape: mesh.rim_shape,
                outline_lighting_mix: mesh.outline_lighting_mix,
                gi: mesh.gi,
                receive_shadow: mesh.receive_shadow,
                light_color_attenuation: mesh.light_color_attenuation,
                normal_texture: mesh.normal_texture,
                normal_scale: mesh.normal_scale,
                cull: mesh.cull,
                unlit: mesh.unlit,
                occlusion: mesh.occlusion,
                metallic_roughness: mesh.metallic_roughness,
                cutoff: mesh.cutoff,
                blend: mesh.blend,
                render_queue: mesh.render_queue,
                texture_transforms: mesh.texture_transforms,
            })
        })
        .collect()
}

#[derive(Debug, Clone)]
pub struct DrawMesh {
    pub vertices: Vec<DrawVertex>,
    pub indices: Vec<u32>,
    pub texture: Option<usize>,
    pub shade_texture: Option<usize>,
    pub rim_texture: Option<usize>,
    pub matcap_texture: Option<usize>,
    pub emission_texture: Option<usize>,
    pub uv_animation: MaterialUvAnimation,
    pub shading: MaterialShading,
    pub rim_shape: MaterialRimShape,
    pub outline_lighting_mix: MaterialOutlineLightingMix,
    pub gi: MaterialGi,
    pub receive_shadow: MaterialReceiveShadow,
    pub light_color_attenuation: MaterialLightColorAttenuation,
    pub normal_texture: Option<usize>,
    pub normal_scale: f32,
    pub cull: MaterialCull,
    pub unlit: MaterialUnlit,
    pub occlusion: MaterialOcclusion,
    pub metallic_roughness: MaterialMetallicRoughness,
    pub cutoff: MaterialCutoff,
    pub blend: MaterialBlend,
    pub render_queue: MaterialRenderQueue,
    pub texture_transforms: MaterialTextureTransforms,
}

pub fn load_model(path: impl AsRef<Path>) -> Result<ModelAsset, String> {
    let path = path.as_ref();
    let (document, buffers, images) = gltf::import(path).map_err(|err| err.to_string())?;
    let mut textures = images.iter().map(image_to_rgba).collect::<Vec<_>>();
    apply_texture_samplers(&document, &mut textures);
    let mut primitives = Vec::new();
    let scene = document
        .default_scene()
        .or_else(|| document.scenes().next())
        .ok_or_else(|| "glTF has no scene".to_string())?;
    let nodes = collect_nodes(&document);
    let skins = load_skins(&document, &buffers);
    let rest_globals = posed_globals(&nodes, &HeadRig::default(), [0.0, 0.0, 0.0]);
    let mut look_at = look_at_rig(&document);
    look_at.origins = node_origins(&rest_globals);
    let head = head_rig(&document);
    let first_person = first_person_rig(&document, &head, &look_at);
    let mut springs = spring_rig(&document);
    expand_vrm0_chains(&mut springs, &nodes);
    let constraints = constraint_rig(&document);
    for node in scene.nodes() {
        visit_node(node, &buffers, &skins, &mut primitives)?;
    }
    if primitives.is_empty() {
        return Err("glTF has no triangle meshes".into());
    }
    let name = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("vrm")
        .to_string();
    Ok(ModelAsset {
        name,
        primitives,
        textures,
        groups: blend_groups(&document),
        look_at,
        nodes,
        skins,
        head,
        material_colors: material_colors(&document),
        material_emissions: material_emissions(&document),
        material_shades: material_shades(&document),
        material_rims: material_rims(&document),
        material_matcaps: material_matcaps(&document),
        material_outlines: material_outlines(&document),
        material_outline_widths: material_outline_widths(&document),
        material_outline_width_textures: material_outline_width_textures(&document),
        material_outline_scaled_max_distances: material_outline_scaled_max_distances(&document),
        material_outline_color_modes: material_outline_color_modes(&document),
        material_culls: material_culls(&document),
        material_unlits: material_unlits(&document),
        material_occlusions: material_occlusions(&document),
        material_metallic_roughnesses: material_metallic_roughnesses(&document, path),
        material_texture_transforms: material_texture_transforms(&document),
        material_cutoffs: material_cutoffs(&document),
        material_blends: material_blends(&document),
        material_render_queues: material_render_queues(&document),
        material_outline_lighting_mixes: material_outline_lighting_mixes(&document),
        material_gis: material_gis(&document),
        material_receive_shadows: material_receive_shadows(&document),
        material_light_color_attenuations: material_light_color_attenuations(&document),
        material_normal_textures: material_normal_textures(&document),
        material_normal_scales: material_normal_scales(&document),
        material_shade_textures: material_shade_textures(&document),
        material_rim_textures: material_rim_textures(&document),
        material_matcap_textures: material_matcap_textures(&document),
        material_emission_textures: material_emission_textures(&document),
        material_uv_animations: material_uv_animations(&document),
        material_shadings: material_shadings(&document),
        material_rim_shapes: material_rim_shapes(&document),
        first_person,
        springs,
        constraints,
    })
    .map(|mut model| {
        enable_textured_matcaps(&mut model);
        model
    })
}

#[allow(clippy::too_many_arguments)]
pub fn deform_model(
    model: &ModelAsset,
    native: &BTreeMap<String, f32>,
    yaw: f32,
    pitch: f32,
    roll: f32,
    time: f32,
    view: ViewMode,
    springs: &mut SpringSim,
) -> (Vec<DrawMesh>, ViewCamera) {
    let native = expand_look_native(native, model);
    let native = apply_expression_controls(model, &native);
    let weights = morph_weights(model, &native);
    let colors = posed_material_colors(model, &native);
    let emissions = posed_material_emissions(model, &native);
    let shades = posed_material_shades(model, &native);
    let rims = posed_material_rims(model, &native);
    let matcaps = posed_material_matcaps(model, &native);
    let outlines = posed_material_outlines(model, &native);
    let outline_widths = posed_material_outline_widths(model, &native);
    let outline_scaled_max_distances = posed_material_outline_scaled_max_distances(model, &native);
    let outline_color_modes = posed_material_outline_color_modes(model, &native);
    let culls = posed_material_culls(model, &native);
    let blends = posed_material_blends(model, &native);
    let render_queues = posed_material_render_queues(model, &blends);
    let cutoffs = posed_material_cutoffs(model, &native, &blends);
    let outline_lighting_mixes = posed_material_outline_lighting_mixes(model, &native);
    let gis = posed_material_gis(model, &native);
    let receive_shadows = posed_material_receive_shadows(model, &native);
    let light_color_attenuations = posed_material_light_color_attenuations(model, &native);
    let normal_scales = posed_material_normal_scales(model, &native);
    let shadings = posed_material_shadings(model, &native);
    let rim_shapes = posed_material_rim_shapes(model, &native);
    let uv_xforms = posed_material_uvs(model, &native);
    let posed = springs.posed_globals(
        &model.nodes,
        &model.head,
        [yaw, pitch, roll],
        &model.springs,
        &model.constraints,
        time,
    );
    let rotation = if model.head.head.is_some() || model.head.neck.is_some() {
        Mat4::IDENTITY
    } else {
        Mat4::from_rotation_z(roll.to_radians())
            * Mat4::from_rotation_x(pitch.to_radians() * 0.7)
            * Mat4::from_rotation_y(yaw.to_radians() * 0.7)
    };
    let (center, scale) = fit_transform(model);
    let use_bone_look = matches!(resolved_look_at_type(model), LookAtType::Bone);
    let gaze_x = lookup_native(&native, "LookX").unwrap_or(0.0);
    let gaze_y = lookup_native(&native, "LookY").unwrap_or(0.0);
    let posed_origins = node_origins(&posed);
    let look_maps = resolved_look_range_maps(model);
    let camera = view_camera(model, view, &posed, center, scale, rotation);
    let meshes = model
        .primitives
        .iter()
        .enumerate()
        .filter_map(|(prim_index, primitive)| {
            let flag = first_person_flag(model, primitive);
            if !first_person_mesh_drawn(flag, view) {
                return None;
            }
            let mut vertices = Vec::with_capacity(primitive.positions.len());
            let eye_side = if use_bone_look {
                eye_side(&model.look_at, primitive.node_index)
            } else {
                None
            };
            let eye_origin = eye_side
                .and_then(|_| eye_origin(&model.look_at, primitive.node_index, &posed_origins));
            let eye_rotation =
                eye_side.map(|left| eye_look_rotation(left, gaze_x, gaze_y, look_maps));
            let color = primitive
                .material_index
                .and_then(|index| colors.get(index).copied())
                .unwrap_or(primitive.base_color);
            let emission = primitive
                .material_index
                .and_then(|index| emissions.get(index).copied())
                .unwrap_or([0.0, 0.0, 0.0]);
            let shade = primitive
                .material_index
                .and_then(|index| shades.get(index).copied())
                .unwrap_or([1.0, 1.0, 1.0]);
            let rim = primitive
                .material_index
                .and_then(|index| rims.get(index).copied())
                .unwrap_or([0.0, 0.0, 0.0]);
            let matcap = primitive
                .material_index
                .and_then(|index| matcaps.get(index).copied())
                .unwrap_or([0.0, 0.0, 0.0]);
            let outline = primitive
                .material_index
                .and_then(|index| outlines.get(index).copied())
                .unwrap_or([0.0, 0.0, 0.0]);
            let outline_width_spec = primitive
                .material_index
                .and_then(|index| outline_widths.get(index).copied())
                .unwrap_or_default();
            let outline_width = primitive
                .material_index
                .and_then(|index| outline_widths.get(index).copied())
                .map(|width| fitted_outline_width(width, scale))
                .unwrap_or(OUTLINE_WIDTH);
            let outline_scaled_max_distance = primitive
                .material_index
                .and_then(|index| outline_scaled_max_distances.get(index).copied())
                .unwrap_or_default();
            let outline_width_texture = primitive.material_index.and_then(|index| {
                model
                    .material_outline_width_textures
                    .get(index)
                    .copied()
                    .flatten()
            });
            let shade_texture = primitive
                .material_index
                .and_then(|index| model.material_shade_textures.get(index).copied().flatten());
            let rim_texture = primitive
                .material_index
                .and_then(|index| model.material_rim_textures.get(index).copied().flatten());
            let matcap_texture = primitive
                .material_index
                .and_then(|index| model.material_matcap_textures.get(index).copied().flatten());
            let emission_texture = primitive.material_index.and_then(|index| {
                model
                    .material_emission_textures
                    .get(index)
                    .copied()
                    .flatten()
            });
            let uv_animation = primitive
                .material_index
                .and_then(|index| model.material_uv_animations.get(index).copied())
                .unwrap_or_default();
            let shading = primitive
                .material_index
                .and_then(|index| shadings.get(index).copied())
                .unwrap_or_default();
            let rim_shape = primitive
                .material_index
                .and_then(|index| rim_shapes.get(index).copied())
                .unwrap_or_default();
            let outline_color_mode = primitive
                .material_index
                .and_then(|index| outline_color_modes.get(index).copied())
                .unwrap_or_default();
            let outline_lighting_mix = effective_outline_lighting_mix(
                outline_color_mode,
                primitive
                    .material_index
                    .and_then(|index| outline_lighting_mixes.get(index).copied())
                    .unwrap_or_default(),
            );
            let gi = primitive
                .material_index
                .and_then(|index| gis.get(index).copied())
                .unwrap_or_default();
            let receive_shadow = primitive
                .material_index
                .and_then(|index| receive_shadows.get(index).copied())
                .unwrap_or_default();
            let light_color_attenuation = primitive
                .material_index
                .and_then(|index| light_color_attenuations.get(index).copied())
                .unwrap_or_default();
            let normal_texture = primitive
                .material_index
                .and_then(|index| model.material_normal_textures.get(index).copied().flatten());
            let normal_scale = primitive
                .material_index
                .and_then(|index| normal_scales.get(index).copied())
                .unwrap_or(1.0);
            let cull = primitive
                .material_index
                .and_then(|index| culls.get(index).copied())
                .unwrap_or_default();
            let unlit = primitive
                .material_index
                .and_then(|index| model.material_unlits.get(index).copied())
                .unwrap_or_default();
            let occlusion = primitive
                .material_index
                .and_then(|index| model.material_occlusions.get(index).copied())
                .unwrap_or_default();
            let metallic_roughness = primitive
                .material_index
                .and_then(|index| model.material_metallic_roughnesses.get(index).copied())
                .unwrap_or_default();
            let texture_transforms = primitive
                .material_index
                .and_then(|index| model.material_texture_transforms.get(index).copied())
                .unwrap_or_default();
            let cutoff = primitive
                .material_index
                .and_then(|index| cutoffs.get(index).copied())
                .unwrap_or_default();
            let blend = primitive
                .material_index
                .and_then(|index| blends.get(index).copied())
                .unwrap_or_default();
            let render_queue = primitive
                .material_index
                .and_then(|index| render_queues.get(index).copied())
                .unwrap_or_default();
            let (uv_scale, uv_offset) = primitive
                .material_index
                .and_then(|index| uv_xforms.get(index).copied())
                .unwrap_or(([1.0, 1.0], [0.0, 0.0]));
            for (index, position) in primitive.positions.iter().enumerate() {
                let mut pos = Vec3::from_array(*position);
                let mut normal = Vec3::from_array(primitive.normals[index]);
                let mut tangent = primitive
                    .tangents
                    .get(index)
                    .copied()
                    .unwrap_or([1.0, 0.0, 0.0, 1.0]);
                if let Some(morph_weights) = weights.get(&prim_index) {
                    for (morph_index, weight) in morph_weights {
                        if let Some(morph) = primitive.morphs.get(*morph_index) {
                            if let Some(delta) = morph.position_deltas.get(index) {
                                pos += Vec3::from_array(*delta) * *weight;
                            }
                            if let Some(delta) = morph.normal_deltas.get(index) {
                                normal += Vec3::from_array(*delta) * *weight;
                            }
                        }
                    }
                }
                let (world_pos, world_normal, world_tangent) =
                    pose_vertex(model, primitive, index, pos, normal, tangent, &posed);
                pos = world_pos;
                normal = world_normal;
                tangent = world_tangent;
                if let (Some(origin), Some(eye_rotation)) = (eye_origin, eye_rotation) {
                    pos = origin + eye_rotation.transform_vector3(pos - origin);
                    normal = eye_rotation.transform_vector3(normal).normalize_or_zero();
                    tangent = transform_tangent(eye_rotation, tangent);
                }
                pos = (pos - center) * scale;
                pos = rotation.transform_point3(pos);
                normal = rotation.transform_vector3(normal).normalize_or_zero();
                tangent = transform_tangent(rotation, tangent);
                let uv = [
                    primitive.uvs[index][0] * uv_scale[0] + uv_offset[0],
                    primitive.uvs[index][1] * uv_scale[1] + uv_offset[1],
                ];
                let uv1_src = primitive
                    .uvs1
                    .get(index)
                    .copied()
                    .unwrap_or(primitive.uvs[index]);
                let uv1 = [
                    uv1_src[0] * uv_scale[0] + uv_offset[0],
                    uv1_src[1] * uv_scale[1] + uv_offset[1],
                ];
                let uv2_src = primitive
                    .uvs2
                    .get(index)
                    .copied()
                    .unwrap_or(primitive.uvs[index]);
                let uv2 = [
                    uv2_src[0] * uv_scale[0] + uv_offset[0],
                    uv2_src[1] * uv_scale[1] + uv_offset[1],
                ];
                let uv3_src = primitive
                    .uvs3
                    .get(index)
                    .copied()
                    .unwrap_or(primitive.uvs[index]);
                let uv3 = [
                    uv3_src[0] * uv_scale[0] + uv_offset[0],
                    uv3_src[1] * uv_scale[1] + uv_offset[1],
                ];
                let uv4_src = primitive
                    .uvs4
                    .get(index)
                    .copied()
                    .unwrap_or(primitive.uvs[index]);
                let uv4 = [
                    uv4_src[0] * uv_scale[0] + uv_offset[0],
                    uv4_src[1] * uv_scale[1] + uv_offset[1],
                ];
                let uv5_src = primitive
                    .uvs5
                    .get(index)
                    .copied()
                    .unwrap_or(primitive.uvs[index]);
                let uv5 = [
                    uv5_src[0] * uv_scale[0] + uv_offset[0],
                    uv5_src[1] * uv_scale[1] + uv_offset[1],
                ];
                let uv6_src = primitive
                    .uvs6
                    .get(index)
                    .copied()
                    .unwrap_or(primitive.uvs[index]);
                let uv6 = [
                    uv6_src[0] * uv_scale[0] + uv_offset[0],
                    uv6_src[1] * uv_scale[1] + uv_offset[1],
                ];
                let uv7_src = primitive
                    .uvs7
                    .get(index)
                    .copied()
                    .unwrap_or(primitive.uvs[index]);
                let uv7 = [
                    uv7_src[0] * uv_scale[0] + uv_offset[0],
                    uv7_src[1] * uv_scale[1] + uv_offset[1],
                ];
                let uv8_src = primitive
                    .uvs8
                    .get(index)
                    .copied()
                    .unwrap_or(primitive.uvs[index]);
                let uv8 = [
                    uv8_src[0] * uv_scale[0] + uv_offset[0],
                    uv8_src[1] * uv_scale[1] + uv_offset[1],
                ];
                let uv9_src = primitive
                    .uvs9
                    .get(index)
                    .copied()
                    .unwrap_or(primitive.uvs[index]);
                let uv9 = [
                    uv9_src[0] * uv_scale[0] + uv_offset[0],
                    uv9_src[1] * uv_scale[1] + uv_offset[1],
                ];
                let uv10_src = primitive
                    .uvs10
                    .get(index)
                    .copied()
                    .unwrap_or(primitive.uvs[index]);
                let uv10 = [
                    uv10_src[0] * uv_scale[0] + uv_offset[0],
                    uv10_src[1] * uv_scale[1] + uv_offset[1],
                ];
                let uv11_src = primitive
                    .uvs11
                    .get(index)
                    .copied()
                    .unwrap_or(primitive.uvs[index]);
                let uv11 = [
                    uv11_src[0] * uv_scale[0] + uv_offset[0],
                    uv11_src[1] * uv_scale[1] + uv_offset[1],
                ];
                let uv12_src = primitive
                    .uvs12
                    .get(index)
                    .copied()
                    .unwrap_or(primitive.uvs[index]);
                let uv12 = [
                    uv12_src[0] * uv_scale[0] + uv_offset[0],
                    uv12_src[1] * uv_scale[1] + uv_offset[1],
                ];
                let uv13_src = primitive
                    .uvs13
                    .get(index)
                    .copied()
                    .unwrap_or(primitive.uvs[index]);
                let uv13 = [
                    uv13_src[0] * uv_scale[0] + uv_offset[0],
                    uv13_src[1] * uv_scale[1] + uv_offset[1],
                ];
                let uv14_src = primitive
                    .uvs14
                    .get(index)
                    .copied()
                    .unwrap_or(primitive.uvs[index]);
                let uv14 = [
                    uv14_src[0] * uv_scale[0] + uv_offset[0],
                    uv14_src[1] * uv_scale[1] + uv_offset[1],
                ];
                let uv15_src = primitive
                    .uvs15
                    .get(index)
                    .copied()
                    .unwrap_or(primitive.uvs[index]);
                let uv15 = [
                    uv15_src[0] * uv_scale[0] + uv_offset[0],
                    uv15_src[1] * uv_scale[1] + uv_offset[1],
                ];
                let uvs = [
                    uv, uv1, uv2, uv3, uv4, uv5, uv6, uv7, uv8, uv9, uv10, uv11, uv12, uv13, uv14,
                    uv15,
                ];
                let mask_uv = texture_sample_uv(uvs, texture_transforms.uv_mask);
                let outline_base =
                    select_tex_coord(uvs, texture_transforms.outline_width.tex_coord);
                let animated_uv = animate_uv(
                    outline_base,
                    uv_animation,
                    time,
                    sample_uv_animation_mask(&model.textures, uv_animation, mask_uv),
                );
                let outline_uv =
                    apply_texture_transform(animated_uv, texture_transforms.outline_width);
                let vertex_color = primitive
                    .colors
                    .get(index)
                    .copied()
                    .unwrap_or([1.0, 1.0, 1.0, 1.0]);
                vertices.push(DrawVertex {
                    position: pos.to_array(),
                    normal: normal.to_array(),
                    tangent,
                    uv,
                    uv1,
                    uv2,
                    uv3,
                    uv4,
                    uv5,
                    uv6,
                    uv7,
                    uv8,
                    uv9,
                    uv10,
                    uv11,
                    uv12,
                    uv13,
                    uv14,
                    uv15,
                    color: multiply_rgba(color, vertex_color),
                    emission,
                    shade,
                    rim,
                    matcap,
                    outline,
                    outline_width: scaled_outline_width(
                        outline_width
                            * sample_outline_width_multiply(
                                &model.textures,
                                outline_width_texture,
                                outline_uv,
                            ),
                        outline_width_spec.mode,
                        outline_scaled_max_distance,
                        pos,
                        camera,
                    ),
                });
            }
            let indices = first_person_indices(model, primitive, flag, view);
            if indices.is_empty() {
                return None;
            }
            Some(DrawMesh {
                vertices,
                indices,
                texture: primitive.texture,
                shade_texture,
                rim_texture,
                matcap_texture,
                emission_texture,
                uv_animation,
                shading,
                rim_shape,
                outline_lighting_mix,
                gi,
                receive_shadow,
                light_color_attenuation,
                normal_texture,
                normal_scale,
                cull,
                unlit,
                occlusion,
                metallic_roughness,
                cutoff,
                blend,
                render_queue,
                texture_transforms,
            })
        })
        .collect();
    (meshes, camera)
}

fn visit_node(
    node: gltf::Node<'_>,
    buffers: &[gltf::buffer::Data],
    skins: &[SkinAsset],
    out: &mut Vec<MeshPrimitive>,
) -> Result<(), String> {
    if let Some(mesh) = node.mesh() {
        let names = morph_names(&mesh);
        let skin_index = node.skin().map(|skin| skin.index());
        for primitive in mesh.primitives() {
            if primitive.mode() != gltf::mesh::Mode::Triangles {
                continue;
            }
            out.push(load_primitive(
                node.index(),
                mesh.index(),
                &primitive,
                &names,
                skin_index.filter(|index| skins.get(*index).is_some()),
                buffers,
            )?);
        }
    }
    for child in node.children() {
        visit_node(child, buffers, skins, out)?;
    }
    Ok(())
}

fn load_primitive(
    node_index: usize,
    mesh_index: usize,
    primitive: &gltf::Primitive<'_>,
    morph_names: &[String],
    skin_index: Option<usize>,
    buffers: &[gltf::buffer::Data],
) -> Result<MeshPrimitive, String> {
    let reader = primitive.reader(|buffer| Some(&buffers[buffer.index()]));
    let positions = reader
        .read_positions()
        .ok_or_else(|| "mesh primitive is missing POSITION".to_string())?
        .collect::<Vec<_>>();
    if positions.is_empty() {
        return Err("mesh primitive has no vertices".into());
    }
    let normals = if let Some(iter) = reader.read_normals() {
        iter.collect::<Vec<_>>()
    } else {
        vec![[0.0, 0.0, 1.0]; positions.len()]
    };
    let uvs = if let Some(iter) = reader.read_tex_coords(0) {
        iter.into_f32().collect::<Vec<_>>()
    } else {
        vec![[0.0, 0.0]; positions.len()]
    };
    // glTF TEXCOORD_1 is the second UV set. Meshes that omit it reuse TEXCOORD_0
    // so a missing set keeps the previous sampling.
    let uvs1 = load_tex_coord_set(&reader, 1, &uvs, positions.len());
    // glTF TEXCOORD_2 is the third UV set. Meshes that omit it reuse TEXCOORD_0.
    let uvs2 = load_tex_coord_set(&reader, 2, &uvs, positions.len());
    // glTF TEXCOORD_3 is the fourth UV set. Meshes that omit it reuse TEXCOORD_0.
    let uvs3 = load_tex_coord_set(&reader, 3, &uvs, positions.len());
    // glTF TEXCOORD_4 is the fifth UV set. Meshes that omit it reuse TEXCOORD_0.
    let uvs4 = load_tex_coord_set(&reader, 4, &uvs, positions.len());
    // glTF TEXCOORD_5 is the sixth UV set. Meshes that omit it reuse TEXCOORD_0.
    let uvs5 = load_tex_coord_set(&reader, 5, &uvs, positions.len());
    // glTF TEXCOORD_6 is the seventh UV set. Meshes that omit it reuse TEXCOORD_0.
    let uvs6 = load_tex_coord_set(&reader, 6, &uvs, positions.len());
    // glTF TEXCOORD_7 is the eighth UV set. Meshes that omit it reuse TEXCOORD_0.
    let uvs7 = load_tex_coord_set(&reader, 7, &uvs, positions.len());
    // glTF TEXCOORD_8 is the ninth UV set. Meshes that omit it reuse TEXCOORD_0.
    let uvs8 = load_tex_coord_set(&reader, 8, &uvs, positions.len());
    // glTF TEXCOORD_9 is the tenth UV set. Meshes that omit it reuse TEXCOORD_0.
    let uvs9 = load_tex_coord_set(&reader, 9, &uvs, positions.len());
    // glTF TEXCOORD_10 is the eleventh UV set. Meshes that omit it reuse TEXCOORD_0.
    let uvs10 = load_tex_coord_set(&reader, 10, &uvs, positions.len());
    // glTF TEXCOORD_11 is the twelfth UV set. Meshes that omit it reuse TEXCOORD_0.
    let uvs11 = load_tex_coord_set(&reader, 11, &uvs, positions.len());
    // glTF TEXCOORD_12 is the thirteenth UV set. Meshes that omit it reuse TEXCOORD_0.
    let uvs12 = load_tex_coord_set(&reader, 12, &uvs, positions.len());
    // glTF TEXCOORD_13 is the fourteenth UV set. Meshes that omit it reuse TEXCOORD_0.
    let uvs13 = load_tex_coord_set(&reader, 13, &uvs, positions.len());
    // glTF TEXCOORD_14 is the fifteenth UV set. Meshes that omit it reuse TEXCOORD_0.
    let uvs14 = load_tex_coord_set(&reader, 14, &uvs, positions.len());
    // glTF TEXCOORD_15 is the sixteenth UV set. Meshes that omit it reuse TEXCOORD_0.
    // TEXCOORD_16 and later stay unread.
    let uvs15 = load_tex_coord_set(&reader, 15, &uvs, positions.len());
    let colors = load_vertex_colors(&reader, positions.len());
    let indices = if let Some(iter) = reader.read_indices() {
        iter.into_u32().collect::<Vec<_>>()
    } else {
        (0..positions.len() as u32).collect()
    };
    let tangents = if let Some(iter) = reader.read_tangents() {
        iter.collect::<Vec<_>>()
    } else {
        compute_tangents(&positions, &normals, &uvs, &indices)
    };
    let mut morphs = Vec::new();
    for (index, target) in reader.read_morph_targets().enumerate() {
        let deltas = if let Some(positions) = target.0 {
            positions.collect()
        } else {
            vec![[0.0, 0.0, 0.0]; positions.len()]
        };
        let normal_deltas = if let Some(normals) = target.1 {
            normals.collect()
        } else {
            vec![[0.0, 0.0, 0.0]; positions.len()]
        };
        morphs.push(MorphTarget {
            name: morph_names
                .get(index)
                .cloned()
                .unwrap_or_else(|| format!("morph{index}")),
            position_deltas: deltas,
            normal_deltas,
        });
    }
    let skin =
        skin_index.and_then(|skin_index| load_skin_weights(&reader, skin_index, positions.len()));
    let material = primitive.material();
    let pbr = material.pbr_metallic_roughness();
    let texture = pbr
        .base_color_texture()
        .map(|info| info.texture().source().index());
    Ok(MeshPrimitive {
        mesh_index,
        node_index,
        positions,
        normals,
        tangents,
        uvs,
        uvs1,
        uvs2,
        uvs3,
        uvs4,
        uvs5,
        uvs6,
        uvs7,
        uvs8,
        uvs9,
        uvs10,
        uvs11,
        uvs12,
        uvs13,
        uvs14,
        uvs15,
        colors,
        indices,
        morphs,
        texture,
        material_index: material.index(),
        base_color: pbr.base_color_factor(),
        skin,
    })
}

fn load_tex_coord_set<'a, 's, F>(
    reader: &gltf::mesh::Reader<'a, 's, F>,
    set: u32,
    fallback: &[[f32; 2]],
    vertex_count: usize,
) -> Vec<[f32; 2]>
where
    F: Clone + Fn(gltf::Buffer<'a>) -> Option<&'s [u8]>,
{
    let Some(iter) = reader.read_tex_coords(set) else {
        return fallback.to_vec();
    };
    let loaded = iter.into_f32().collect::<Vec<_>>();
    if loaded.len() == vertex_count {
        loaded
    } else {
        fallback.to_vec()
    }
}

fn load_vertex_colors<'a, 's, F>(
    reader: &gltf::mesh::Reader<'a, 's, F>,
    vertex_count: usize,
) -> Vec<[f32; 4]>
where
    F: Clone + Fn(gltf::Buffer<'a>) -> Option<&'s [u8]>,
{
    // glTF COLOR_0 multiplies the material base color. COLOR_1 multiplies that
    // result. COLOR_2 multiplies the COLOR_0 * COLOR_1 product. COLOR_3
    // multiplies the COLOR_0 * COLOR_1 * COLOR_2 product. COLOR_4 multiplies
    // the COLOR_0 * COLOR_1 * COLOR_2 * COLOR_3 product. COLOR_5 multiplies
    // the COLOR_0 * COLOR_1 * COLOR_2 * COLOR_3 * COLOR_4 product. COLOR_6
    // multiplies the COLOR_0 * COLOR_1 * COLOR_2 * COLOR_3 * COLOR_4 * COLOR_5
    // product. COLOR_7 multiplies the COLOR_0 * COLOR_1 * COLOR_2 * COLOR_3 *
    // COLOR_4 * COLOR_5 * COLOR_6 product. COLOR_8 multiplies the COLOR_0 *
    // COLOR_1 * COLOR_2 * COLOR_3 * COLOR_4 * COLOR_5 * COLOR_6 * COLOR_7
    // product. COLOR_9 multiplies the COLOR_0 * COLOR_1 * COLOR_2 * COLOR_3 *
    // COLOR_4 * COLOR_5 * COLOR_6 * COLOR_7 * COLOR_8 product. COLOR_10
    // multiplies the COLOR_0 * COLOR_1 * COLOR_2 * COLOR_3 * COLOR_4 * COLOR_5
    // * COLOR_6 * COLOR_7 * COLOR_8 * COLOR_9 product. COLOR_11
    // multiplies the COLOR_0 * COLOR_1 * COLOR_2 * COLOR_3 * COLOR_4 * COLOR_5
    // * COLOR_6 * COLOR_7 * COLOR_8 * COLOR_9 * COLOR_10 product. COLOR_12
    // multiplies the COLOR_0 * COLOR_1 * COLOR_2 * COLOR_3 * COLOR_4 * COLOR_5
    // * COLOR_6 * COLOR_7 * COLOR_8 * COLOR_9 * COLOR_10 * COLOR_11 product.
    // COLOR_13 multiplies the COLOR_0 * COLOR_1 * COLOR_2 * COLOR_3 * COLOR_4
    // * COLOR_5 * COLOR_6 * COLOR_7 * COLOR_8 * COLOR_9 * COLOR_10 * COLOR_11
    // * COLOR_12 product. COLOR_14 multiplies the COLOR_0 * COLOR_1 * COLOR_2
    // * COLOR_3 * COLOR_4 * COLOR_5 * COLOR_6 * COLOR_7 * COLOR_8 * COLOR_9 *
    // COLOR_10 * COLOR_11 * COLOR_12 * COLOR_13 product. COLOR_15 multiplies
    // the COLOR_0 * COLOR_1 * COLOR_2 * COLOR_3 * COLOR_4 * COLOR_5 * COLOR_6
    // * COLOR_7 * COLOR_8 * COLOR_9 * COLOR_10 * COLOR_11 * COLOR_12 *
    // COLOR_13 * COLOR_14 product. COLOR_16 multiplies the COLOR_0 * COLOR_1
    // * COLOR_2 * COLOR_3 * COLOR_4 * COLOR_5 * COLOR_6 * COLOR_7 * COLOR_8
    // * COLOR_9 * COLOR_10 * COLOR_11 * COLOR_12 * COLOR_13 * COLOR_14 *
    // COLOR_15 product. COLOR_17 multiplies the COLOR_0 * COLOR_1 * COLOR_2
    // * COLOR_3 * COLOR_4 * COLOR_5 * COLOR_6 * COLOR_7 * COLOR_8 * COLOR_9
    // * COLOR_10 * COLOR_11 * COLOR_12 * COLOR_13 * COLOR_14 * COLOR_15 *
    // COLOR_16 product. COLOR_18 multiplies the COLOR_0 * COLOR_1 * COLOR_2
    // * COLOR_3 * COLOR_4 * COLOR_5 * COLOR_6 * COLOR_7 * COLOR_8 * COLOR_9
    // * COLOR_10 * COLOR_11 * COLOR_12 * COLOR_13 * COLOR_14 * COLOR_15 *
    // COLOR_16 * COLOR_17 product. COLOR_19 multiplies the COLOR_0 * COLOR_1
    // * COLOR_2 * COLOR_3 * COLOR_4 * COLOR_5 * COLOR_6 * COLOR_7 * COLOR_8
    // * COLOR_9 * COLOR_10 * COLOR_11 * COLOR_12 * COLOR_13 * COLOR_14 *
    // COLOR_15 * COLOR_16 * COLOR_17 * COLOR_18 product. COLOR_20 multiplies
    // the COLOR_0 * COLOR_1 * COLOR_2 * COLOR_3 * COLOR_4 * COLOR_5 * COLOR_6
    // * COLOR_7 * COLOR_8 * COLOR_9 * COLOR_10 * COLOR_11 * COLOR_12 *
    // COLOR_13 * COLOR_14 * COLOR_15 * COLOR_16 * COLOR_17 * COLOR_18 *
    // COLOR_19 product. COLOR_21 multiplies the COLOR_0 * COLOR_1 * COLOR_2
    // * COLOR_3 * COLOR_4 * COLOR_5 * COLOR_6 * COLOR_7 * COLOR_8 * COLOR_9
    // * COLOR_10 * COLOR_11 * COLOR_12 * COLOR_13 * COLOR_14 * COLOR_15 *
    // COLOR_16 * COLOR_17 * COLOR_18 * COLOR_19 * COLOR_20 product. COLOR_22
    // multiplies the COLOR_0 * COLOR_1 * COLOR_2 * COLOR_3 * COLOR_4 * COLOR_5
    // * COLOR_6 * COLOR_7 * COLOR_8 * COLOR_9 * COLOR_10 * COLOR_11 * COLOR_12
    // * COLOR_13 * COLOR_14 * COLOR_15 * COLOR_16 * COLOR_17 * COLOR_18 *
    // COLOR_19 * COLOR_20 * COLOR_21 product. COLOR_23 multiplies the COLOR_0
    // * COLOR_1 * COLOR_2 * COLOR_3 * COLOR_4 * COLOR_5 * COLOR_6 * COLOR_7 *
    // COLOR_8 * COLOR_9 * COLOR_10 * COLOR_11 * COLOR_12 * COLOR_13 *
    // COLOR_14 * COLOR_15 * COLOR_16 * COLOR_17 * COLOR_18 * COLOR_19 *
    // COLOR_20 * COLOR_21 * COLOR_22 product. COLOR_24 multiplies the COLOR_0
    // * COLOR_1 * COLOR_2 * COLOR_3 * COLOR_4 * COLOR_5 * COLOR_6 * COLOR_7 *
    // COLOR_8 * COLOR_9 * COLOR_10 * COLOR_11 * COLOR_12 * COLOR_13 *
    // COLOR_14 * COLOR_15 * COLOR_16 * COLOR_17 * COLOR_18 * COLOR_19 *
    // COLOR_20 * COLOR_21 * COLOR_22 * COLOR_23 product. COLOR_25 multiplies
    // the COLOR_0 * COLOR_1 * COLOR_2 * COLOR_3 * COLOR_4 * COLOR_5 * COLOR_6
    // * COLOR_7 * COLOR_8 * COLOR_9 * COLOR_10 * COLOR_11 * COLOR_12 *
    // COLOR_13 * COLOR_14 * COLOR_15 * COLOR_16 * COLOR_17 * COLOR_18 *
    // COLOR_19 * COLOR_20 * COLOR_21 * COLOR_22 * COLOR_23 * COLOR_24
    // product. COLOR_26 multiplies the COLOR_0 * COLOR_1 * COLOR_2 * COLOR_3
    // * COLOR_4 * COLOR_5 * COLOR_6 * COLOR_7 * COLOR_8 * COLOR_9 * COLOR_10
    // * COLOR_11 * COLOR_12 * COLOR_13 * COLOR_14 * COLOR_15 * COLOR_16 *
    // COLOR_17 * COLOR_18 * COLOR_19 * COLOR_20 * COLOR_21 * COLOR_22 *
    // COLOR_23 * COLOR_24 * COLOR_25 product. COLOR_27 multiplies the COLOR_0
    // * COLOR_1 * COLOR_2 * COLOR_3 * COLOR_4 * COLOR_5 * COLOR_6 * COLOR_7 *
    // COLOR_8 * COLOR_9 * COLOR_10 * COLOR_11 * COLOR_12 * COLOR_13 *
    // COLOR_14 * COLOR_15 * COLOR_16 * COLOR_17 * COLOR_18 * COLOR_19 *
    // COLOR_20 * COLOR_21 * COLOR_22 * COLOR_23 * COLOR_24 * COLOR_25 *
    // COLOR_26 product. COLOR_28 multiplies the COLOR_0 * COLOR_1 * COLOR_2
    // * COLOR_3 * COLOR_4 * COLOR_5 * COLOR_6 * COLOR_7 * COLOR_8 * COLOR_9
    // * COLOR_10 * COLOR_11 * COLOR_12 * COLOR_13 * COLOR_14 * COLOR_15 *
    // COLOR_16 * COLOR_17 * COLOR_18 * COLOR_19 * COLOR_20 * COLOR_21 *
    // COLOR_22 * COLOR_23 * COLOR_24 * COLOR_25 * COLOR_26 * COLOR_27
    // product. COLOR_29 multiplies the COLOR_0 * COLOR_1 * COLOR_2
    // * COLOR_3 * COLOR_4 * COLOR_5 * COLOR_6 * COLOR_7 * COLOR_8 * COLOR_9
    // * COLOR_10 * COLOR_11 * COLOR_12 * COLOR_13 * COLOR_14 * COLOR_15 *
    // COLOR_16 * COLOR_17 * COLOR_18 * COLOR_19 * COLOR_20 * COLOR_21 *
    // COLOR_22 * COLOR_23 * COLOR_24 * COLOR_25 * COLOR_26 * COLOR_27 *
    // COLOR_28 product. COLOR_30 multiplies the COLOR_0 * COLOR_1 * COLOR_2
    // * COLOR_3 * COLOR_4 * COLOR_5 * COLOR_6 * COLOR_7 * COLOR_8 * COLOR_9
    // * COLOR_10 * COLOR_11 * COLOR_12 * COLOR_13 * COLOR_14 * COLOR_15 *
    // COLOR_16 * COLOR_17 * COLOR_18 * COLOR_19 * COLOR_20 * COLOR_21 *
    // COLOR_22 * COLOR_23 * COLOR_24 * COLOR_25 * COLOR_26 * COLOR_27 *
    // COLOR_28 * COLOR_29 product. COLOR_31 multiplies the COLOR_0 * COLOR_1
    // * COLOR_2 * COLOR_3 * COLOR_4 * COLOR_5 * COLOR_6 * COLOR_7 * COLOR_8
    // * COLOR_9 * COLOR_10 * COLOR_11 * COLOR_12 * COLOR_13 * COLOR_14 *
    // COLOR_15 * COLOR_16 * COLOR_17 * COLOR_18 * COLOR_19 * COLOR_20 *
    // COLOR_21 * COLOR_22 * COLOR_23 * COLOR_24 * COLOR_25 * COLOR_26 *
    // COLOR_27 * COLOR_28 * COLOR_29 * COLOR_30 product. COLOR_32 multiplies
    // the COLOR_0 * COLOR_1 * COLOR_2 * COLOR_3 * COLOR_4 * COLOR_5 * COLOR_6
    // * COLOR_7 * COLOR_8 * COLOR_9 * COLOR_10 * COLOR_11 * COLOR_12 *
    // COLOR_13 * COLOR_14 * COLOR_15 * COLOR_16 * COLOR_17 * COLOR_18 *
    // COLOR_19 * COLOR_20 * COLOR_21 * COLOR_22 * COLOR_23 * COLOR_24 *
    // COLOR_25 * COLOR_26 * COLOR_27 * COLOR_28 * COLOR_29 * COLOR_30 *
    // COLOR_31 product. COLOR_33 multiplies
    // the COLOR_0 * COLOR_1 * COLOR_2 * COLOR_3 * COLOR_4 * COLOR_5 * COLOR_6
    // * COLOR_7 * COLOR_8 * COLOR_9 * COLOR_10 * COLOR_11 * COLOR_12 *
    // COLOR_13 * COLOR_14 * COLOR_15 * COLOR_16 * COLOR_17 * COLOR_18 *
    // COLOR_19 * COLOR_20 * COLOR_21 * COLOR_22 * COLOR_23 * COLOR_24 *
    // COLOR_25 * COLOR_26 * COLOR_27 * COLOR_28 * COLOR_29 * COLOR_30 *
    // COLOR_31 * COLOR_32 product. COLOR_34 multiplies
    // the COLOR_0 * COLOR_1 * COLOR_2 * COLOR_3 * COLOR_4 * COLOR_5 * COLOR_6
    // * COLOR_7 * COLOR_8 * COLOR_9 * COLOR_10 * COLOR_11 * COLOR_12 *
    // COLOR_13 * COLOR_14 * COLOR_15 * COLOR_16 * COLOR_17 * COLOR_18 *
    // COLOR_19 * COLOR_20 * COLOR_21 * COLOR_22 * COLOR_23 * COLOR_24 *
    // COLOR_25 * COLOR_26 * COLOR_27 * COLOR_28 * COLOR_29 * COLOR_30 *
    // COLOR_31 * COLOR_32 * COLOR_33 product. COLOR_35 multiplies
    // the COLOR_0 * COLOR_1 * COLOR_2 * COLOR_3 * COLOR_4 * COLOR_5 * COLOR_6
    // * COLOR_7 * COLOR_8 * COLOR_9 * COLOR_10 * COLOR_11 * COLOR_12 *
    // COLOR_13 * COLOR_14 * COLOR_15 * COLOR_16 * COLOR_17 * COLOR_18 *
    // COLOR_19 * COLOR_20 * COLOR_21 * COLOR_22 * COLOR_23 * COLOR_24 *
    // COLOR_25 * COLOR_26 * COLOR_27 * COLOR_28 * COLOR_29 * COLOR_30 *
    // COLOR_31 * COLOR_32 * COLOR_33 * COLOR_34 product. COLOR_36 multiplies
    // the COLOR_0 * COLOR_1 * COLOR_2 * COLOR_3 * COLOR_4 * COLOR_5 * COLOR_6
    // * COLOR_7 * COLOR_8 * COLOR_9 * COLOR_10 * COLOR_11 * COLOR_12 *
    // COLOR_13 * COLOR_14 * COLOR_15 * COLOR_16 * COLOR_17 * COLOR_18 *
    // COLOR_19 * COLOR_20 * COLOR_21 * COLOR_22 * COLOR_23 * COLOR_24 *
    // COLOR_25 * COLOR_26 * COLOR_27 * COLOR_28 * COLOR_29 * COLOR_30 *
    // COLOR_31 * COLOR_32 * COLOR_33 * COLOR_34 * COLOR_35 product. COLOR_37 multiplies
    // the COLOR_0 * COLOR_1 * COLOR_2 * COLOR_3 * COLOR_4 * COLOR_5 * COLOR_6
    // * COLOR_7 * COLOR_8 * COLOR_9 * COLOR_10 * COLOR_11 * COLOR_12 *
    // COLOR_13 * COLOR_14 * COLOR_15 * COLOR_16 * COLOR_17 * COLOR_18 *
    // COLOR_19 * COLOR_20 * COLOR_21 * COLOR_22 * COLOR_23 * COLOR_24 *
    // COLOR_25 * COLOR_26 * COLOR_27 * COLOR_28 * COLOR_29 * COLOR_30 *
    // COLOR_31 * COLOR_32 * COLOR_33 * COLOR_34 * COLOR_35 * COLOR_36 product. COLOR_38 and later sets stay unread.
    // Meshes that omit COLOR_0 start from white. Meshes that omit COLOR_1 keep
    // the COLOR_0 or white vertex color. Meshes that omit COLOR_2 keep the
    // COLOR_0, COLOR_1, COLOR_0 * COLOR_1, or white vertex color. Meshes that
    // omit COLOR_3 keep the COLOR_0, COLOR_1, COLOR_2, their products, or
    // white vertex color. Meshes that omit COLOR_4 keep the COLOR_0, COLOR_1,
    // COLOR_2, COLOR_3, their products, or white vertex color. Meshes that
    // omit COLOR_5 keep the COLOR_0, COLOR_1, COLOR_2, COLOR_3, COLOR_4, their
    // products, or white vertex color. Meshes that omit COLOR_6 keep the
    // COLOR_0, COLOR_1, COLOR_2, COLOR_3, COLOR_4, COLOR_5, their products, or
    // white vertex color. Meshes that omit COLOR_7 keep the COLOR_0, COLOR_1,
    // COLOR_2, COLOR_3, COLOR_4, COLOR_5, COLOR_6, their products, or white
    // vertex color. Meshes that omit COLOR_8 keep the COLOR_0, COLOR_1,
    // COLOR_2, COLOR_3, COLOR_4, COLOR_5, COLOR_6, COLOR_7, their products, or
    // white vertex color. Meshes that omit COLOR_9 keep the COLOR_0, COLOR_1,
    // COLOR_2, COLOR_3, COLOR_4, COLOR_5, COLOR_6, COLOR_7, COLOR_8, their
    // products, or white vertex color. Meshes that omit COLOR_10 keep the
    // COLOR_0, COLOR_1, COLOR_2, COLOR_3, COLOR_4, COLOR_5, COLOR_6, COLOR_7,
    // COLOR_8, COLOR_9, their products, or white vertex color. Meshes that
    // omit COLOR_11 keep the COLOR_0, COLOR_1, COLOR_2, COLOR_3, COLOR_4,
    // COLOR_5, COLOR_6, COLOR_7, COLOR_8, COLOR_9, COLOR_10, their products, or
    // white vertex color. Meshes that omit COLOR_12 keep the COLOR_0, COLOR_1,
    // COLOR_2, COLOR_3, COLOR_4, COLOR_5, COLOR_6, COLOR_7, COLOR_8, COLOR_9,
    // COLOR_10, COLOR_11, their products, or white vertex color. Meshes that
    // omit COLOR_13 keep the COLOR_0, COLOR_1, COLOR_2, COLOR_3, COLOR_4,
    // COLOR_5, COLOR_6, COLOR_7, COLOR_8, COLOR_9, COLOR_10, COLOR_11,
    // COLOR_12, their products, or white vertex color. Meshes that omit
    // COLOR_14 keep the COLOR_0, COLOR_1, COLOR_2, COLOR_3, COLOR_4,
    // COLOR_5, COLOR_6, COLOR_7, COLOR_8, COLOR_9, COLOR_10, COLOR_11,
    // COLOR_12, COLOR_13, their products, or white vertex color. Meshes that
    // omit COLOR_15 keep the COLOR_0, COLOR_1, COLOR_2, COLOR_3, COLOR_4,
    // COLOR_5, COLOR_6, COLOR_7, COLOR_8, COLOR_9, COLOR_10, COLOR_11,
    // COLOR_12, COLOR_13, COLOR_14, their products, or white vertex color.
    // Meshes that omit COLOR_16 keep the COLOR_0, COLOR_1, COLOR_2, COLOR_3,
    // COLOR_4, COLOR_5, COLOR_6, COLOR_7, COLOR_8, COLOR_9, COLOR_10,
    // COLOR_11, COLOR_12, COLOR_13, COLOR_14, COLOR_15, their products, or
    // white vertex color. Meshes that omit COLOR_17 keep the COLOR_0,
    // COLOR_1, COLOR_2, COLOR_3, COLOR_4, COLOR_5, COLOR_6, COLOR_7,
    // COLOR_8, COLOR_9, COLOR_10, COLOR_11, COLOR_12, COLOR_13, COLOR_14,
    // COLOR_15, COLOR_16, their products, or white vertex color. Meshes that
    // omit COLOR_18 keep the COLOR_0, COLOR_1, COLOR_2, COLOR_3, COLOR_4,
    // COLOR_5, COLOR_6, COLOR_7, COLOR_8, COLOR_9, COLOR_10, COLOR_11,
    // COLOR_12, COLOR_13, COLOR_14, COLOR_15, COLOR_16, COLOR_17, their
    // products, or white vertex color. Meshes that omit COLOR_19 keep the
    // COLOR_0, COLOR_1, COLOR_2, COLOR_3, COLOR_4, COLOR_5, COLOR_6, COLOR_7,
    // COLOR_8, COLOR_9, COLOR_10, COLOR_11, COLOR_12, COLOR_13, COLOR_14,
    // COLOR_15, COLOR_16, COLOR_17, COLOR_18, their products, or white vertex
    // color. Meshes that omit COLOR_20 keep the COLOR_0, COLOR_1, COLOR_2,
    // COLOR_3, COLOR_4, COLOR_5, COLOR_6, COLOR_7, COLOR_8, COLOR_9,
    // COLOR_10, COLOR_11, COLOR_12, COLOR_13, COLOR_14, COLOR_15, COLOR_16,
    // COLOR_17, COLOR_18, COLOR_19, their products, or white vertex color.
    // Meshes that omit COLOR_21 keep the COLOR_0, COLOR_1, COLOR_2,
    // COLOR_3, COLOR_4, COLOR_5, COLOR_6, COLOR_7, COLOR_8, COLOR_9,
    // COLOR_10, COLOR_11, COLOR_12, COLOR_13, COLOR_14, COLOR_15, COLOR_16,
    // COLOR_17, COLOR_18, COLOR_19, COLOR_20, their products, or white vertex
    // color. Meshes that omit COLOR_22 keep the COLOR_0, COLOR_1, COLOR_2,
    // COLOR_3, COLOR_4, COLOR_5, COLOR_6, COLOR_7, COLOR_8, COLOR_9,
    // COLOR_10, COLOR_11, COLOR_12, COLOR_13, COLOR_14, COLOR_15, COLOR_16,
    // COLOR_17, COLOR_18, COLOR_19, COLOR_20, COLOR_21, their products, or
    // white vertex color. Meshes that omit COLOR_23 keep the COLOR_0, COLOR_1,
    // COLOR_2, COLOR_3, COLOR_4, COLOR_5, COLOR_6, COLOR_7, COLOR_8, COLOR_9,
    // COLOR_10, COLOR_11, COLOR_12, COLOR_13, COLOR_14, COLOR_15, COLOR_16,
    // COLOR_17, COLOR_18, COLOR_19, COLOR_20, COLOR_21, COLOR_22, their
    // products, or white vertex color. Meshes that omit COLOR_24 keep the
    // COLOR_0, COLOR_1, COLOR_2, COLOR_3, COLOR_4, COLOR_5, COLOR_6, COLOR_7,
    // COLOR_8, COLOR_9, COLOR_10, COLOR_11, COLOR_12, COLOR_13, COLOR_14,
    // COLOR_15, COLOR_16, COLOR_17, COLOR_18, COLOR_19, COLOR_20, COLOR_21,
    // COLOR_22, COLOR_23, their products, or white vertex color. Meshes that
    // omit COLOR_25 keep the COLOR_0, COLOR_1, COLOR_2, COLOR_3, COLOR_4,
    // COLOR_5, COLOR_6, COLOR_7, COLOR_8, COLOR_9, COLOR_10, COLOR_11,
    // COLOR_12, COLOR_13, COLOR_14, COLOR_15, COLOR_16, COLOR_17, COLOR_18,
    // COLOR_19, COLOR_20, COLOR_21, COLOR_22, COLOR_23, COLOR_24, their
    // products, or white vertex color. Meshes that omit COLOR_26 keep the
    // COLOR_0, COLOR_1, COLOR_2, COLOR_3, COLOR_4, COLOR_5, COLOR_6, COLOR_7,
    // COLOR_8, COLOR_9, COLOR_10, COLOR_11, COLOR_12, COLOR_13, COLOR_14,
    // COLOR_15, COLOR_16, COLOR_17, COLOR_18, COLOR_19, COLOR_20, COLOR_21,
    // COLOR_22, COLOR_23, COLOR_24, COLOR_25, their products, or white
    // vertex color. Meshes that omit COLOR_27 keep the COLOR_0, COLOR_1,
    // COLOR_2, COLOR_3, COLOR_4, COLOR_5, COLOR_6, COLOR_7, COLOR_8,
    // COLOR_9, COLOR_10, COLOR_11, COLOR_12, COLOR_13, COLOR_14, COLOR_15,
    // COLOR_16, COLOR_17, COLOR_18, COLOR_19, COLOR_20, COLOR_21, COLOR_22,
    // COLOR_23, COLOR_24, COLOR_25, COLOR_26, their products, or white
    // vertex color. Meshes that omit COLOR_28 keep the COLOR_0, COLOR_1,
    // COLOR_2, COLOR_3, COLOR_4, COLOR_5, COLOR_6, COLOR_7, COLOR_8,
    // COLOR_9, COLOR_10, COLOR_11, COLOR_12, COLOR_13, COLOR_14, COLOR_15,
    // COLOR_16, COLOR_17, COLOR_18, COLOR_19, COLOR_20, COLOR_21, COLOR_22,
    // COLOR_23, COLOR_24, COLOR_25, COLOR_26, COLOR_27, their products, or
    // white vertex color. Meshes that omit COLOR_29 keep the COLOR_0, COLOR_1,
    // COLOR_2, COLOR_3, COLOR_4, COLOR_5, COLOR_6, COLOR_7, COLOR_8,
    // COLOR_9, COLOR_10, COLOR_11, COLOR_12, COLOR_13, COLOR_14, COLOR_15,
    // COLOR_16, COLOR_17, COLOR_18, COLOR_19, COLOR_20, COLOR_21, COLOR_22,
    // COLOR_23, COLOR_24, COLOR_25, COLOR_26, COLOR_27, COLOR_28, their
    // products, or white vertex color. Meshes that omit COLOR_30 keep the
    // COLOR_0, COLOR_1, COLOR_2, COLOR_3, COLOR_4, COLOR_5, COLOR_6, COLOR_7,
    // COLOR_8, COLOR_9, COLOR_10, COLOR_11, COLOR_12, COLOR_13, COLOR_14,
    // COLOR_15, COLOR_16, COLOR_17, COLOR_18, COLOR_19, COLOR_20, COLOR_21,
    // COLOR_22, COLOR_23, COLOR_24, COLOR_25, COLOR_26, COLOR_27, COLOR_28,
    // COLOR_29, their products, or white vertex color. Meshes that omit COLOR_31
    // keep the COLOR_0, COLOR_1, COLOR_2, COLOR_3, COLOR_4, COLOR_5, COLOR_6,
    // COLOR_7, COLOR_8, COLOR_9, COLOR_10, COLOR_11, COLOR_12, COLOR_13,
    // COLOR_14, COLOR_15, COLOR_16, COLOR_17, COLOR_18, COLOR_19, COLOR_20,
    // COLOR_21, COLOR_22, COLOR_23, COLOR_24, COLOR_25, COLOR_26, COLOR_27,
    // COLOR_28, COLOR_29, COLOR_30, their products, or white vertex color.
    // Meshes that omit COLOR_32 keep the COLOR_0, COLOR_1, COLOR_2, COLOR_3,
    // COLOR_4, COLOR_5, COLOR_6, COLOR_7, COLOR_8, COLOR_9, COLOR_10,
    // COLOR_11, COLOR_12, COLOR_13, COLOR_14, COLOR_15, COLOR_16, COLOR_17,
    // COLOR_18, COLOR_19, COLOR_20, COLOR_21, COLOR_22, COLOR_23, COLOR_24,
    // COLOR_25, COLOR_26, COLOR_27, COLOR_28, COLOR_29, COLOR_30, COLOR_31,
    // their products, or white vertex color.
    // Meshes that omit COLOR_33 keep the COLOR_0, COLOR_1, COLOR_2, COLOR_3,
    // COLOR_4, COLOR_5, COLOR_6, COLOR_7, COLOR_8, COLOR_9, COLOR_10,
    // COLOR_11, COLOR_12, COLOR_13, COLOR_14, COLOR_15, COLOR_16, COLOR_17,
    // COLOR_18, COLOR_19, COLOR_20, COLOR_21, COLOR_22, COLOR_23, COLOR_24,
    // COLOR_25, COLOR_26, COLOR_27, COLOR_28, COLOR_29, COLOR_30, COLOR_31,
    // COLOR_32, their products, or white vertex color.
    // Meshes that omit COLOR_34 keep the COLOR_0, COLOR_1, COLOR_2, COLOR_3,
    // COLOR_4, COLOR_5, COLOR_6, COLOR_7, COLOR_8, COLOR_9, COLOR_10,
    // COLOR_11, COLOR_12, COLOR_13, COLOR_14, COLOR_15, COLOR_16, COLOR_17,
    // COLOR_18, COLOR_19, COLOR_20, COLOR_21, COLOR_22, COLOR_23, COLOR_24,
    // COLOR_25, COLOR_26, COLOR_27, COLOR_28, COLOR_29, COLOR_30, COLOR_31,
    // COLOR_32, COLOR_33, their products, or white vertex color.
    // Meshes that omit COLOR_35 keep the COLOR_0, COLOR_1, COLOR_2, COLOR_3,
    // COLOR_4, COLOR_5, COLOR_6, COLOR_7, COLOR_8, COLOR_9, COLOR_10,
    // COLOR_11, COLOR_12, COLOR_13, COLOR_14, COLOR_15, COLOR_16, COLOR_17,
    // COLOR_18, COLOR_19, COLOR_20, COLOR_21, COLOR_22, COLOR_23, COLOR_24,
    // COLOR_25, COLOR_26, COLOR_27, COLOR_28, COLOR_29, COLOR_30, COLOR_31,
    // COLOR_32, COLOR_33, COLOR_34, their products, or white vertex color.
    // Meshes that omit COLOR_36 keep the COLOR_0, COLOR_1, COLOR_2, COLOR_3,
    // COLOR_4, COLOR_5, COLOR_6, COLOR_7, COLOR_8, COLOR_9, COLOR_10,
    // COLOR_11, COLOR_12, COLOR_13, COLOR_14, COLOR_15, COLOR_16, COLOR_17,
    // COLOR_18, COLOR_19, COLOR_20, COLOR_21, COLOR_22, COLOR_23, COLOR_24,
    // COLOR_25, COLOR_26, COLOR_27, COLOR_28, COLOR_29, COLOR_30, COLOR_31,
    // COLOR_32, COLOR_33, COLOR_34, COLOR_35, their products, or white vertex color.
    // Meshes that omit COLOR_37 keep the COLOR_0, COLOR_1, COLOR_2, COLOR_3,
    // COLOR_4, COLOR_5, COLOR_6, COLOR_7, COLOR_8, COLOR_9, COLOR_10,
    // COLOR_11, COLOR_12, COLOR_13, COLOR_14, COLOR_15, COLOR_16, COLOR_17,
    // COLOR_18, COLOR_19, COLOR_20, COLOR_21, COLOR_22, COLOR_23, COLOR_24,
    // COLOR_25, COLOR_26, COLOR_27, COLOR_28, COLOR_29, COLOR_30, COLOR_31,
    // COLOR_32, COLOR_33, COLOR_34, COLOR_35, COLOR_36, their products, or white vertex color.
    // VEC3 colors use alpha 1.
    let mut colors = read_color_set(reader, 0, vertex_count)
        .unwrap_or_else(|| vec![[1.0, 1.0, 1.0, 1.0]; vertex_count]);
    if let Some(color1) = read_color_set(reader, 1, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color1) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color2) = read_color_set(reader, 2, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color2) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color3) = read_color_set(reader, 3, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color3) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color4) = read_color_set(reader, 4, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color4) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color5) = read_color_set(reader, 5, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color5) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color6) = read_color_set(reader, 6, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color6) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color7) = read_color_set(reader, 7, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color7) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color8) = read_color_set(reader, 8, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color8) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color9) = read_color_set(reader, 9, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color9) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color10) = read_color_set(reader, 10, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color10) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color11) = read_color_set(reader, 11, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color11) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color12) = read_color_set(reader, 12, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color12) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color13) = read_color_set(reader, 13, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color13) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color14) = read_color_set(reader, 14, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color14) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color15) = read_color_set(reader, 15, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color15) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color16) = read_color_set(reader, 16, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color16) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color17) = read_color_set(reader, 17, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color17) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color18) = read_color_set(reader, 18, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color18) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color19) = read_color_set(reader, 19, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color19) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color20) = read_color_set(reader, 20, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color20) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color21) = read_color_set(reader, 21, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color21) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color22) = read_color_set(reader, 22, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color22) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color23) = read_color_set(reader, 23, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color23) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color24) = read_color_set(reader, 24, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color24) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color25) = read_color_set(reader, 25, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color25) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color26) = read_color_set(reader, 26, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color26) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color27) = read_color_set(reader, 27, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color27) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color28) = read_color_set(reader, 28, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color28) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color29) = read_color_set(reader, 29, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color29) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color30) = read_color_set(reader, 30, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color30) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color31) = read_color_set(reader, 31, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color31) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color32) = read_color_set(reader, 32, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color32) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color33) = read_color_set(reader, 33, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color33) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color34) = read_color_set(reader, 34, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color34) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color35) = read_color_set(reader, 35, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color35) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color36) = read_color_set(reader, 36, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color36) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    if let Some(color37) = read_color_set(reader, 37, vertex_count) {
        for (dst, src) in colors.iter_mut().zip(color37) {
            *dst = multiply_rgba(*dst, src);
        }
    }
    colors
}

fn read_color_set<'a, 's, F>(
    reader: &gltf::mesh::Reader<'a, 's, F>,
    set: u32,
    vertex_count: usize,
) -> Option<Vec<[f32; 4]>>
where
    F: Clone + Fn(gltf::Buffer<'a>) -> Option<&'s [u8]>,
{
    let colors = reader.read_colors(set)?.into_rgba_f32().collect::<Vec<_>>();
    if colors.len() != vertex_count {
        return None;
    }
    Some(colors)
}

pub fn multiply_rgba(left: [f32; 4], right: [f32; 4]) -> [f32; 4] {
    [
        left[0] * right[0],
        left[1] * right[1],
        left[2] * right[2],
        left[3] * right[3],
    ]
}

fn load_skin_weights<'a, 's, F>(
    reader: &gltf::mesh::Reader<'a, 's, F>,
    skin_index: usize,
    vertex_count: usize,
) -> Option<SkinWeights>
where
    F: Clone + Fn(gltf::Buffer<'a>) -> Option<&'s [u8]>,
{
    let joints = reader.read_joints(0)?.into_u16().collect::<Vec<_>>();
    let weights = reader.read_weights(0)?.into_f32().collect::<Vec<_>>();
    if joints.len() != vertex_count || weights.len() != vertex_count {
        return None;
    }
    Some(SkinWeights {
        skin_index,
        joints,
        weights,
    })
}

fn morph_names(mesh: &gltf::Mesh<'_>) -> Vec<String> {
    if let Some(extras) = mesh.extras() {
        if let Ok(value) = serde_json::from_str::<Value>(extras.get()) {
            if let Some(names) = value.get("targetNames").and_then(Value::as_array) {
                return names
                    .iter()
                    .filter_map(Value::as_str)
                    .map(ToOwned::to_owned)
                    .collect();
            }
        }
    }
    Vec::new()
}

fn blend_groups(document: &gltf::Document) -> Vec<BlendGroup> {
    let Some(extensions) = document.extensions() else {
        return Vec::new();
    };
    let mut groups = Vec::new();
    if let Some(vrm) = extensions.get("VRM") {
        collect_vrm0_groups(document, vrm, &mut groups);
    }
    if let Some(vrm) = extensions.get("VRMC_vrm") {
        collect_vrm1_groups(document, vrm, &mut groups);
    }
    groups
}

fn collect_vrm0_groups(document: &gltf::Document, vrm: &Value, out: &mut Vec<BlendGroup>) {
    let Some(groups) = vrm
        .pointer("/blendShapeMaster/blendShapeGroups")
        .and_then(Value::as_array)
    else {
        return;
    };
    for group in groups {
        let mut names = Vec::new();
        if let Some(name) = group.get("name").and_then(Value::as_str) {
            names.push(name.to_string());
            names.extend(vrm_aliases(name).iter().map(|alias| (*alias).to_string()));
        }
        if let Some(preset) = group.get("presetName").and_then(Value::as_str) {
            names.push(preset.to_string());
            names.extend(vrm_aliases(preset).iter().map(|alias| (*alias).to_string()));
        }
        names.sort();
        names.dedup();
        let mut binds = Vec::new();
        if let Some(items) = group.get("binds").and_then(Value::as_array) {
            for bind in items {
                let mesh_index = bind.get("mesh").and_then(Value::as_u64).unwrap_or(0) as usize;
                let morph_index = bind.get("index").and_then(Value::as_u64).unwrap_or(0) as usize;
                let weight =
                    bind.get("weight").and_then(Value::as_f64).unwrap_or(100.0) as f32 / 100.0;
                binds.push(BlendBind {
                    mesh_index,
                    morph_index,
                    weight,
                });
            }
        }
        let material_binds = vrm0_material_binds(document, group);
        let emission_binds = vrm0_emission_binds(document, group);
        let shade_binds = vrm0_shade_binds(document, group);
        let rim_binds = vrm0_rim_binds(document, group);
        let matcap_binds = vrm0_matcap_binds(document, group);
        let outline_binds = vrm0_outline_binds(document, group);
        let outline_width_binds = vrm0_outline_width_binds(document, group);
        let outline_scaled_max_distance_binds =
            vrm0_outline_scaled_max_distance_binds(document, group);
        let outline_color_mode_binds = vrm0_outline_color_mode_binds(document, group);
        let cull_binds = vrm0_cull_binds(document, group);
        let cutoff_binds = vrm0_cutoff_binds(document, group);
        let blend_binds = vrm0_blend_binds(document, group);
        let outline_lighting_mix_binds = vrm0_outline_lighting_mix_binds(document, group);
        let gi_binds = vrm0_gi_binds(document, group);
        let receive_shadow_binds = vrm0_receive_shadow_binds(document, group);
        let light_color_attenuation_binds = vrm0_light_color_attenuation_binds(document, group);
        let normal_scale_binds = vrm0_normal_scale_binds(document, group);
        let shading_binds = vrm0_shading_binds(document, group);
        let rim_shape_binds = vrm0_rim_shape_binds(document, group);
        let uv_binds = vrm0_uv_binds(document, group);
        if !names.is_empty() {
            out.push(BlendGroup {
                names,
                binds,
                material_binds,
                emission_binds,
                shade_binds,
                rim_binds,
                matcap_binds,
                outline_binds,
                outline_width_binds,
                outline_scaled_max_distance_binds,
                outline_color_mode_binds,
                cull_binds,
                cutoff_binds,
                blend_binds,
                outline_lighting_mix_binds,
                gi_binds,
                receive_shadow_binds,
                light_color_attenuation_binds,
                normal_scale_binds,
                shading_binds,
                rim_shape_binds,
                uv_binds,
                is_binary: group
                    .get("isBinary")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                override_blink: parse_override(group.get("overrideBlink")),
                override_look_at: parse_override(group.get("overrideLookAt")),
                override_mouth: parse_override(group.get("overrideMouth")),
            });
        }
    }
}

fn collect_vrm1_groups(document: &gltf::Document, vrm: &Value, out: &mut Vec<BlendGroup>) {
    for key in ["preset", "custom"] {
        let Some(map) = vrm
            .pointer(&format!("/expressions/{key}"))
            .and_then(Value::as_object)
        else {
            continue;
        };
        for (name, expression) in map {
            let mut names = vec![name.clone()];
            names.extend(vrm_aliases(name).iter().map(|alias| (*alias).to_string()));
            names.sort();
            names.dedup();
            let mut binds = Vec::new();
            if let Some(items) = expression.get("morphTargetBinds").and_then(Value::as_array) {
                for bind in items {
                    let Some(node_index) = bind.get("node").and_then(Value::as_u64) else {
                        continue;
                    };
                    let Some(mesh_index) = mesh_index_for_node(document, node_index as usize)
                    else {
                        continue;
                    };
                    binds.push(BlendBind {
                        mesh_index,
                        morph_index: bind.get("index").and_then(Value::as_u64).unwrap_or(0)
                            as usize,
                        weight: bind.get("weight").and_then(Value::as_f64).unwrap_or(1.0) as f32,
                    });
                }
            }
            out.push(BlendGroup {
                names,
                binds,
                material_binds: vrm1_material_binds(expression),
                emission_binds: vrm1_emission_binds(expression),
                shade_binds: vrm1_shade_binds(expression),
                rim_binds: vrm1_rim_binds(expression),
                matcap_binds: vrm1_matcap_binds(expression),
                outline_binds: vrm1_outline_binds(expression),
                outline_width_binds: Vec::new(),
                outline_scaled_max_distance_binds: Vec::new(),
                outline_color_mode_binds: Vec::new(),
                cull_binds: Vec::new(),
                cutoff_binds: Vec::new(),
                blend_binds: Vec::new(),
                outline_lighting_mix_binds: Vec::new(),
                gi_binds: Vec::new(),
                receive_shadow_binds: Vec::new(),
                light_color_attenuation_binds: Vec::new(),
                normal_scale_binds: Vec::new(),
                shading_binds: Vec::new(),
                rim_shape_binds: Vec::new(),
                uv_binds: vrm1_uv_binds(expression),
                is_binary: expression
                    .get("isBinary")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                override_blink: parse_override(expression.get("overrideBlink")),
                override_look_at: parse_override(expression.get("overrideLookAt")),
                override_mouth: parse_override(expression.get("overrideMouth")),
            });
        }
    }
}

fn mesh_index_for_node(document: &gltf::Document, node_index: usize) -> Option<usize> {
    document
        .nodes()
        .find(|node| node.index() == node_index)
        .and_then(|node| node.mesh())
        .map(|mesh| mesh.index())
}

fn material_colors(document: &gltf::Document) -> Vec<[f32; 4]> {
    document
        .materials()
        .map(|material| material.pbr_metallic_roughness().base_color_factor())
        .collect()
}

fn material_emissions(document: &gltf::Document) -> Vec<[f32; 3]> {
    document
        .materials()
        .map(|material| material.emissive_factor())
        .collect()
}

fn material_shades(document: &gltf::Document) -> Vec<[f32; 3]> {
    let vrm0_props = document
        .extensions()
        .and_then(|extensions| extensions.get("VRM"))
        .and_then(|vrm| vrm.get("materialProperties"))
        .and_then(Value::as_array);
    document
        .materials()
        .map(|material| {
            if let Some(shade) = material
                .extensions()
                .and_then(|extensions| extensions.get("VRMC_materials_mtoon"))
                .and_then(|mtoon| emission_from_value(mtoon.get("shadeColorFactor")))
            {
                return shade;
            }
            if let (Some(props), Some(name)) = (vrm0_props, material.name()) {
                for item in props {
                    let Some(item_name) = item.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    if !item_name.eq_ignore_ascii_case(name) {
                        continue;
                    }
                    if let Some(shade) = item
                        .pointer("/vectorProperties/_ShadeColor")
                        .and_then(|value| emission_from_value(Some(value)))
                    {
                        return shade;
                    }
                }
            }
            [1.0, 1.0, 1.0]
        })
        .collect()
}

fn material_rims(document: &gltf::Document) -> Vec<[f32; 3]> {
    let vrm0_props = document
        .extensions()
        .and_then(|extensions| extensions.get("VRM"))
        .and_then(|vrm| vrm.get("materialProperties"))
        .and_then(Value::as_array);
    document
        .materials()
        .map(|material| {
            if let Some(rim) = material
                .extensions()
                .and_then(|extensions| extensions.get("VRMC_materials_mtoon"))
                .and_then(|mtoon| emission_from_value(mtoon.get("parametricRimColorFactor")))
            {
                return rim;
            }
            if let (Some(props), Some(name)) = (vrm0_props, material.name()) {
                for item in props {
                    let Some(item_name) = item.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    if !item_name.eq_ignore_ascii_case(name) {
                        continue;
                    }
                    if let Some(rim) = item
                        .pointer("/vectorProperties/_RimColor")
                        .and_then(|value| emission_from_value(Some(value)))
                    {
                        return rim;
                    }
                }
            }
            [0.0, 0.0, 0.0]
        })
        .collect()
}

fn material_matcaps(document: &gltf::Document) -> Vec<[f32; 3]> {
    let vrm0_props = document
        .extensions()
        .and_then(|extensions| extensions.get("VRM"))
        .and_then(|vrm| vrm.get("materialProperties"))
        .and_then(Value::as_array);
    document
        .materials()
        .map(|material| {
            if let Some(matcap) = material
                .extensions()
                .and_then(|extensions| extensions.get("VRMC_materials_mtoon"))
                .and_then(|mtoon| emission_from_value(mtoon.get("matcapFactor")))
            {
                // Spec default is white, but MToon only adds matcap when a
                // texture is assigned. Keep idle lighting unchanged unless an
                // expression bind or a non-default factor is present.
                if matcap != [1.0, 1.0, 1.0] {
                    return matcap;
                }
            }
            if let (Some(props), Some(name)) = (vrm0_props, material.name()) {
                for item in props {
                    let Some(item_name) = item.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    if !item_name.eq_ignore_ascii_case(name) {
                        continue;
                    }
                    if let Some(matcap) = item
                        .pointer("/vectorProperties/_MatCapColor")
                        .and_then(|value| emission_from_value(Some(value)))
                    {
                        return matcap;
                    }
                }
            }
            [0.0, 0.0, 0.0]
        })
        .collect()
}

fn enable_textured_matcaps(model: &mut ModelAsset) {
    for (matcap, texture) in model
        .material_matcaps
        .iter_mut()
        .zip(model.material_matcap_textures.iter())
    {
        if texture.is_some() && matcap.iter().all(|channel| *channel <= 0.0) {
            *matcap = [1.0, 1.0, 1.0];
        }
    }
}

fn material_matcap_textures(document: &gltf::Document) -> Vec<Option<usize>> {
    let vrm0_props = document
        .extensions()
        .and_then(|extensions| extensions.get("VRM"))
        .and_then(|vrm| vrm.get("materialProperties"))
        .and_then(Value::as_array);
    document
        .materials()
        .map(|material| {
            if let Some(mtoon) = material
                .extensions()
                .and_then(|extensions| extensions.get("VRMC_materials_mtoon"))
            {
                if let Some(index) = vrm1_matcap_texture(document, mtoon) {
                    return Some(index);
                }
            }
            if let (Some(props), Some(name)) = (vrm0_props, material.name()) {
                for item in props {
                    let Some(item_name) = item.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    if !item_name.eq_ignore_ascii_case(name) {
                        continue;
                    }
                    if let Some(index) = vrm0_matcap_texture(document, item) {
                        return Some(index);
                    }
                }
            }
            None
        })
        .collect()
}

fn vrm1_matcap_texture(document: &gltf::Document, mtoon: &Value) -> Option<usize> {
    let texture_index = mtoon
        .get("matcapTexture")
        .and_then(|texture| texture.get("index"))
        .and_then(Value::as_u64)? as usize;
    texture_source_index(document, texture_index)
}

fn vrm0_matcap_texture(document: &gltf::Document, item: &Value) -> Option<usize> {
    let texture_index = item
        .pointer("/textureProperties/_SphereAdd")
        .or_else(|| item.pointer("/textureProperties/SphereAdd"))
        .and_then(Value::as_u64)? as usize;
    texture_source_index(document, texture_index)
}

fn material_outlines(document: &gltf::Document) -> Vec<[f32; 3]> {
    let vrm0_props = document
        .extensions()
        .and_then(|extensions| extensions.get("VRM"))
        .and_then(|vrm| vrm.get("materialProperties"))
        .and_then(Value::as_array);
    document
        .materials()
        .map(|material| {
            if let Some(outline) = material
                .extensions()
                .and_then(|extensions| extensions.get("VRMC_materials_mtoon"))
                .and_then(|mtoon| emission_from_value(mtoon.get("outlineColorFactor")))
            {
                return outline;
            }
            if let (Some(props), Some(name)) = (vrm0_props, material.name()) {
                for item in props {
                    let Some(item_name) = item.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    if !item_name.eq_ignore_ascii_case(name) {
                        continue;
                    }
                    if let Some(outline) = item
                        .pointer("/vectorProperties/_OutlineColor")
                        .and_then(|value| emission_from_value(Some(value)))
                    {
                        return outline;
                    }
                }
            }
            [0.0, 0.0, 0.0]
        })
        .collect()
}

fn material_emission_textures(document: &gltf::Document) -> Vec<Option<usize>> {
    let vrm0_props = document
        .extensions()
        .and_then(|extensions| extensions.get("VRM"))
        .and_then(|vrm| vrm.get("materialProperties"))
        .and_then(Value::as_array);
    document
        .materials()
        .map(|material| {
            if let (Some(props), Some(name)) = (vrm0_props, material.name()) {
                for item in props {
                    let Some(item_name) = item.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    if !item_name.eq_ignore_ascii_case(name) {
                        continue;
                    }
                    if let Some(index) = vrm0_emission_texture(document, item) {
                        return Some(index);
                    }
                }
            }
            material
                .emissive_texture()
                .map(|info| info.texture().source().index())
        })
        .collect()
}

fn vrm0_emission_texture(document: &gltf::Document, item: &Value) -> Option<usize> {
    let texture_index = item
        .pointer("/textureProperties/_EmissionMap")
        .or_else(|| item.pointer("/textureProperties/EmissionMap"))
        .and_then(Value::as_u64)? as usize;
    texture_source_index(document, texture_index)
}

fn material_uv_animations(document: &gltf::Document) -> Vec<MaterialUvAnimation> {
    let vrm0_props = document
        .extensions()
        .and_then(|extensions| extensions.get("VRM"))
        .and_then(|vrm| vrm.get("materialProperties"))
        .and_then(Value::as_array);
    document
        .materials()
        .map(|material| {
            if let Some(mtoon) = material
                .extensions()
                .and_then(|extensions| extensions.get("VRMC_materials_mtoon"))
            {
                if let Some(animation) = vrm1_uv_animation(document, mtoon) {
                    return animation;
                }
            }
            if let (Some(props), Some(name)) = (vrm0_props, material.name()) {
                for item in props {
                    let Some(item_name) = item.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    if !item_name.eq_ignore_ascii_case(name) {
                        continue;
                    }
                    if let Some(animation) = vrm0_uv_animation(document, item) {
                        return animation;
                    }
                }
            }
            MaterialUvAnimation::default()
        })
        .collect()
}

fn vrm1_uv_animation(document: &gltf::Document, mtoon: &Value) -> Option<MaterialUvAnimation> {
    let scroll = [
        mtoon
            .get("uvAnimationScrollXSpeedFactor")
            .and_then(Value::as_f64)
            .unwrap_or(0.0) as f32,
        mtoon
            .get("uvAnimationScrollYSpeedFactor")
            .and_then(Value::as_f64)
            .unwrap_or(0.0) as f32,
    ];
    let rotation = mtoon
        .get("uvAnimationRotationSpeedFactor")
        .and_then(Value::as_f64)
        .unwrap_or(0.0) as f32;
    let mask_texture = mtoon
        .get("uvAnimationMaskTexture")
        .and_then(|texture| texture.get("index"))
        .and_then(Value::as_u64)
        .and_then(|index| texture_source_index(document, index as usize));
    let animation = MaterialUvAnimation {
        scroll,
        rotation,
        mask_texture,
        mask_blue: true,
        scroll_first: false,
    };
    animation
        .is_active()
        .then_some(animation)
        .or_else(|| mask_texture.map(|_| animation))
}

fn vrm0_uv_animation(document: &gltf::Document, item: &Value) -> Option<MaterialUvAnimation> {
    let scroll_x = item
        .pointer("/floatProperties/_UvAnimScrollX")
        .or_else(|| item.pointer("/floatProperties/UvAnimScrollX"))
        .and_then(Value::as_f64)
        .unwrap_or(0.0) as f32;
    let scroll_y = item
        .pointer("/floatProperties/_UvAnimScrollY")
        .or_else(|| item.pointer("/floatProperties/UvAnimScrollY"))
        .and_then(Value::as_f64)
        .unwrap_or(0.0) as f32;
    let rotation_turns = item
        .pointer("/floatProperties/_UvAnimRotation")
        .or_else(|| item.pointer("/floatProperties/UvAnimRotation"))
        .and_then(Value::as_f64)
        .unwrap_or(0.0) as f32;
    let mask_texture = item
        .pointer("/textureProperties/_UvAnimMaskTexture")
        .or_else(|| item.pointer("/textureProperties/UvAnimMaskTexture"))
        .and_then(Value::as_u64)
        .and_then(|index| texture_source_index(document, index as usize));
    let animation = MaterialUvAnimation {
        scroll: [scroll_x, -scroll_y],
        // VRM 0.x rotation is CCW in Unity V-up. glTF V-down uses the same
        // matrix as VRM 1.0 after that axis flip, so the stored angle stays
        // positive and `animate_uv` applies the spec rotation.
        rotation: rotation_turns * std::f32::consts::TAU,
        mask_texture,
        mask_blue: false,
        scroll_first: true,
    };
    animation
        .is_active()
        .then_some(animation)
        .or_else(|| mask_texture.map(|_| animation))
}

pub fn animate_uv(uv: [f32; 2], animation: MaterialUvAnimation, time: f32, mask: f32) -> [f32; 2] {
    if !animation.is_active() || time == 0.0 || mask == 0.0 {
        return uv;
    }
    let phase = time * mask;
    let angle = animation.rotation * phase;
    let (sin, cos) = angle.sin_cos();
    let rotate = |uv: [f32; 2]| {
        let x = uv[0] - 0.5;
        let y = uv[1] - 0.5;
        // VRM 1.0 / KHR_texture_transform, U-right V-down:
        // x' = cos*x + sin*y, y' = -sin*x + cos*y
        [cos * x + sin * y + 0.5, -sin * x + cos * y + 0.5]
    };
    if animation.scroll_first {
        rotate([
            uv[0] + animation.scroll[0] * phase,
            uv[1] + animation.scroll[1] * phase,
        ])
    } else {
        let rotated = rotate(uv);
        [
            rotated[0] + animation.scroll[0] * phase,
            rotated[1] + animation.scroll[1] * phase,
        ]
    }
}

pub fn sample_uv_animation_mask(
    textures: &[TextureImage],
    animation: MaterialUvAnimation,
    uv: [f32; 2],
) -> f32 {
    let Some(index) = animation.mask_texture else {
        return 1.0;
    };
    let Some(image) = textures.get(index) else {
        return 1.0;
    };
    if image.rgba.len() < 4 || image.width == 0 || image.height == 0 {
        return 1.0;
    }
    let sampled = sample_texture_rgba(image, uv);
    let channel = if animation.mask_blue { 2 } else { 0 };
    sampled[channel]
}

fn material_shadings(document: &gltf::Document) -> Vec<MaterialShading> {
    let vrm0_props = document
        .extensions()
        .and_then(|extensions| extensions.get("VRM"))
        .and_then(|vrm| vrm.get("materialProperties"))
        .and_then(Value::as_array);
    document
        .materials()
        .map(|material| {
            if let Some(mtoon) = material
                .extensions()
                .and_then(|extensions| extensions.get("VRMC_materials_mtoon"))
            {
                let mut shading = vrm1_shading(mtoon);
                if let Some((index, scale)) = vrm1_shading_shift_texture(document, mtoon) {
                    let slot = shading.get_or_insert(MaterialShading {
                        enabled: true,
                        vrm0: false,
                        ..MaterialShading::default()
                    });
                    slot.enabled = true;
                    slot.vrm0 = false;
                    slot.shift_texture = Some(index);
                    slot.shift_scale = scale;
                }
                if let Some(shading) = shading {
                    return shading;
                }
            }
            if let (Some(props), Some(name)) = (vrm0_props, material.name()) {
                for item in props {
                    let Some(item_name) = item.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    if !item_name.eq_ignore_ascii_case(name) {
                        continue;
                    }
                    let mut shading = vrm0_shading(item);
                    if let Some((index, rate)) = vrm0_shading_grade(document, item) {
                        let slot = shading.get_or_insert(MaterialShading {
                            enabled: true,
                            vrm0: true,
                            ..MaterialShading::default()
                        });
                        slot.enabled = true;
                        slot.vrm0 = true;
                        slot.grade_texture = index;
                        slot.grade_rate = rate;
                    }
                    if let Some(shading) = shading {
                        return shading;
                    }
                }
            }
            MaterialShading::default()
        })
        .collect()
}

fn material_rim_shapes(document: &gltf::Document) -> Vec<MaterialRimShape> {
    let vrm1 = document
        .extensions()
        .and_then(|extensions| extensions.get("VRMC_vrm"))
        .is_some();
    let vrm0_props = document
        .extensions()
        .and_then(|extensions| extensions.get("VRM"))
        .and_then(|vrm| vrm.get("materialProperties"))
        .and_then(Value::as_array);
    document
        .materials()
        .map(|material| {
            if let Some(mtoon) = material
                .extensions()
                .and_then(|extensions| extensions.get("VRMC_materials_mtoon"))
            {
                return vrm1_rim_shape(mtoon);
            }
            if let (Some(props), Some(name)) = (vrm0_props, material.name()) {
                for item in props {
                    let Some(item_name) = item.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    if !item_name.eq_ignore_ascii_case(name) {
                        continue;
                    }
                    if let Some(shape) = vrm0_rim_shape(item) {
                        return shape;
                    }
                }
            }
            MaterialRimShape {
                vrm1,
                ..MaterialRimShape::default()
            }
        })
        .collect()
}

fn vrm1_rim_shape(mtoon: &Value) -> MaterialRimShape {
    let fresnel = mtoon
        .get("parametricRimFresnelPowerFactor")
        .and_then(Value::as_f64);
    let lift = mtoon.get("parametricRimLiftFactor").and_then(Value::as_f64);
    let lighting_mix = mtoon.get("rimLightingMixFactor").and_then(Value::as_f64);
    MaterialRimShape {
        enabled: fresnel.is_some() || lift.is_some(),
        fresnel: fresnel.unwrap_or(5.0) as f32,
        lift: lift.unwrap_or(0.0) as f32,
        lighting_mix: lighting_mix.unwrap_or(1.0) as f32,
        lighting_mix_enabled: true,
        vrm1: true,
    }
}

fn vrm0_rim_shape(item: &Value) -> Option<MaterialRimShape> {
    let fresnel = item
        .pointer("/floatProperties/_RimFresnelPower")
        .or_else(|| item.pointer("/floatProperties/RimFresnelPower"))
        .and_then(Value::as_f64);
    let lift = item
        .pointer("/floatProperties/_RimLift")
        .or_else(|| item.pointer("/floatProperties/RimLift"))
        .and_then(Value::as_f64);
    let lighting_mix = item
        .pointer("/floatProperties/_RimLightingMix")
        .or_else(|| item.pointer("/floatProperties/RimLightingMix"))
        .and_then(Value::as_f64);
    match (fresnel, lift, lighting_mix) {
        (None, None, None) => None,
        (fresnel, lift, lighting_mix) => Some(MaterialRimShape {
            enabled: fresnel.is_some() || lift.is_some(),
            fresnel: fresnel.unwrap_or(1.0) as f32,
            lift: lift.unwrap_or(0.0) as f32,
            lighting_mix: lighting_mix.unwrap_or(0.0) as f32,
            lighting_mix_enabled: lighting_mix.is_some(),
            vrm1: false,
        }),
    }
}

fn vrm1_shading(mtoon: &Value) -> Option<MaterialShading> {
    let shift = mtoon.get("shadingShiftFactor").and_then(Value::as_f64);
    let toony = mtoon.get("shadingToonyFactor").and_then(Value::as_f64);
    match (shift, toony) {
        (None, None) => None,
        (shift, toony) => Some(MaterialShading {
            enabled: true,
            vrm0: false,
            shift: shift.unwrap_or(0.0) as f32,
            toony: toony.unwrap_or(0.9) as f32,
            ..MaterialShading::default()
        }),
    }
}

fn vrm0_shading(item: &Value) -> Option<MaterialShading> {
    let shift = item
        .pointer("/floatProperties/_ShadeShift")
        .or_else(|| item.pointer("/floatProperties/ShadeShift"))
        .and_then(Value::as_f64);
    let toony = item
        .pointer("/floatProperties/_ShadeToony")
        .or_else(|| item.pointer("/floatProperties/ShadeToony"))
        .and_then(Value::as_f64);
    match (shift, toony) {
        (None, None) => None,
        (shift, toony) => Some(MaterialShading {
            enabled: true,
            vrm0: true,
            shift: shift.unwrap_or(0.0) as f32,
            toony: toony.unwrap_or(0.9) as f32,
            ..MaterialShading::default()
        }),
    }
}

fn vrm1_shading_shift_texture(document: &gltf::Document, mtoon: &Value) -> Option<(usize, f32)> {
    let texture = mtoon.get("shadingShiftTexture")?;
    let texture_index = texture.get("index").and_then(Value::as_u64)? as usize;
    let scale = texture.get("scale").and_then(Value::as_f64).unwrap_or(1.0) as f32;
    Some((texture_source_index(document, texture_index)?, scale))
}

fn vrm0_shading_grade(document: &gltf::Document, item: &Value) -> Option<(Option<usize>, f32)> {
    let texture = item
        .pointer("/textureProperties/_ShadingGradeTexture")
        .or_else(|| item.pointer("/textureProperties/ShadingGradeTexture"))
        .and_then(Value::as_u64)
        .and_then(|index| texture_source_index(document, index as usize));
    let rate = item
        .pointer("/floatProperties/_ShadingGradeRate")
        .or_else(|| item.pointer("/floatProperties/ShadingGradeRate"))
        .and_then(Value::as_f64)
        .map(|value| value as f32);
    match (texture, rate) {
        (None, None) => None,
        (texture, rate) => Some((texture, rate.unwrap_or(1.0))),
    }
}

pub fn vrm0_shading_grade_factor(texture_r: f32, rate: f32) -> f32 {
    1.0 - rate * (1.0 - texture_r)
}

pub fn parametric_rim(dot_nv: f32, fresnel: f32, lift: f32) -> f32 {
    let rim = (1.0 - dot_nv.max(0.0) + lift).clamp(0.0, 1.0);
    rim.powf(fresnel.max(1e-5))
}

pub fn rim_lighting_mix(lighting: [f32; 3], mix: f32) -> [f32; 3] {
    lighting_mix(lighting, mix)
}

pub fn outline_lighting_mix(surface_shading: [f32; 3], mix: f32) -> [f32; 3] {
    lighting_mix(surface_shading, mix)
}

pub fn parse_outline_color_mode(value: f32) -> OutlineColorMode {
    if value >= 0.5 {
        OutlineColorMode::Mixed
    } else {
        OutlineColorMode::Fixed
    }
}

pub fn parse_cull_mode(value: f32) -> CullMode {
    if value < 0.5 {
        CullMode::Off
    } else if value < 1.5 {
        CullMode::Front
    } else {
        CullMode::Back
    }
}

pub fn outline_cull_from_body(mode: CullMode) -> CullMode {
    // This renderer expands the outline hull without reversing winding, so the
    // visible silhouette keeps the same facing as the body. UniVRM's inverted
    // Front outline cull would drop those camera-facing outline triangles.
    mode
}

pub fn outline_cull_from_univrm(mode: CullMode) -> CullMode {
    match mode {
        CullMode::Front => CullMode::Back,
        CullMode::Back => CullMode::Front,
        CullMode::Off | CullMode::Unspecified => mode,
    }
}

pub fn cutoff_discards(cutoff: MaterialCutoff, alpha: f32) -> bool {
    cutoff.enabled && alpha < cutoff.cutoff.clamp(0.0, 1.0)
}

pub fn triangle_culled(cull: MaterialCull, outline: bool, front_facing: bool) -> bool {
    if !cull.enabled {
        return false;
    }
    let mode = if outline {
        cull.outline_mode
    } else {
        cull.mode
    };
    match mode {
        CullMode::Unspecified | CullMode::Off => false,
        CullMode::Front => front_facing,
        CullMode::Back => !front_facing,
    }
}

pub fn triangle_front_facing(a: [f32; 3], b: [f32; 3], c: [f32; 3], camera: [f32; 3]) -> bool {
    let pa = Vec3::from_array(a);
    let pb = Vec3::from_array(b);
    let pc = Vec3::from_array(c);
    let normal = (pb - pa).cross(pc - pa);
    normal.dot(Vec3::from_array(camera) - pa) > 0.0
}

pub fn effective_outline_lighting_mix(
    color_mode: MaterialOutlineColorMode,
    mix: MaterialOutlineLightingMix,
) -> MaterialOutlineLightingMix {
    if color_mode.vrm1 || !color_mode.enabled {
        return mix;
    }
    match color_mode.mode {
        OutlineColorMode::Unspecified => mix,
        OutlineColorMode::Fixed => MaterialOutlineLightingMix {
            mix: 0.0,
            enabled: false,
            vrm1: mix.vrm1,
        },
        OutlineColorMode::Mixed => {
            if mix.enabled {
                mix
            } else {
                MaterialOutlineLightingMix {
                    mix: 1.0,
                    enabled: true,
                    vrm1: false,
                }
            }
        }
    }
}

pub fn convert_vrm0_gi_equalization(indirect_light_intensity: f32) -> f32 {
    (1.0 - indirect_light_intensity).clamp(0.0, 1.0)
}

pub const LIGHT_DIR: [f32; 3] = [-0.35, 0.55, 0.75];
pub const LIGHT_COLOR: [f32; 3] = [1.0, 1.0, 1.0];
const LIGHT_COLOR_EPSILON: f32 = 0.0009765625;
pub const SHADOW_MAP_SIZE: u32 = 512;
pub const SHADOW_BIAS: f32 = 0.0025;

pub fn light_direction() -> Vec3 {
    Vec3::from_array(LIGHT_DIR).normalize()
}

pub fn light_view_proj(meshes: &[DrawMesh]) -> Mat4 {
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    let mut any = false;
    for mesh in meshes {
        for vertex in &mesh.vertices {
            let position = Vec3::from_array(vertex.position);
            min = min.min(position);
            max = max.max(position);
            any = true;
        }
    }
    if !any {
        min = Vec3::splat(-1.0);
        max = Vec3::splat(1.0);
    }
    let center = (min + max) * 0.5;
    let radius = ((max - min).length() * 0.5).max(0.5);
    let light = light_direction();
    let eye = center + light * (radius * 2.5);
    let up = if light.y.abs() > 0.95 {
        Vec3::Z
    } else {
        Vec3::Y
    };
    let view = Mat4::look_at_rh(eye, center, up);
    let extent = radius * 1.35;
    let proj = Mat4::orthographic_rh(-extent, extent, -extent, extent, 0.05, radius * 6.0);
    proj * view
}

pub fn vrm0_receive_shadow_rate(rate: f32, texture_r: f32) -> f32 {
    rate.clamp(0.0, 1.0) * texture_r.clamp(0.0, 1.0)
}

pub fn receive_shadow_factor(rate: f32, enabled: bool, attenuation: f32, vrm1: bool) -> f32 {
    if !enabled {
        return 1.0;
    }
    let attenuation = attenuation.clamp(0.0, 1.0);
    if vrm1 {
        // VRMC_materials_mtoon 1.0 has no receive-shadow material field.
        // Playback still receives cast shadows as renderer behavior.
        return attenuation;
    }
    let rate = rate.clamp(0.0, 1.0);
    let mixed = 1.0 - rate * (1.0 - attenuation);
    attenuation * mixed
}

pub fn perturb_normal(
    normal: [f32; 3],
    tangent: [f32; 4],
    sampled: [f32; 3],
    scale: f32,
) -> [f32; 3] {
    let n = Vec3::from_array(normal).normalize_or_zero();
    let mut mapped = Vec3::new(
        sampled[0] * 2.0 - 1.0,
        sampled[1] * 2.0 - 1.0,
        sampled[2] * 2.0 - 1.0,
    );
    mapped.x *= scale;
    mapped.y *= scale;
    mapped = mapped.normalize_or_zero();
    let mut t = Vec3::new(tangent[0], tangent[1], tangent[2]);
    t = (t - n * n.dot(t)).normalize_or_zero();
    if t.length_squared() < 1e-8 {
        t = n.any_orthonormal_vector();
    }
    let handedness = if tangent[3] < 0.0 { -1.0 } else { 1.0 };
    let b = n.cross(t) * handedness;
    (t * mapped.x + b * mapped.y + n * mapped.z)
        .normalize_or_zero()
        .to_array()
}

pub fn raw_gi(normal: [f32; 3]) -> [f32; 3] {
    let length = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
    let ny = if length > 1e-8 {
        normal[1] / length
    } else {
        0.0
    };
    let up = (ny * 0.5 + 0.5).clamp(0.0, 1.0);
    let sky = [0.42, 0.46, 0.52];
    let ground = [0.10, 0.09, 0.08];
    [
        ground[0] + (sky[0] - ground[0]) * up,
        ground[1] + (sky[1] - ground[1]) * up,
        ground[2] + (sky[2] - ground[2]) * up,
    ]
}

pub fn light_color_attenuation(color: [f32; 3], attenuation: f32) -> [f32; 3] {
    let max_channel = color[0]
        .max(color[1])
        .max(color[2])
        .max(LIGHT_COLOR_EPSILON);
    let attenuation = attenuation.clamp(0.0, 1.0);
    [
        color[0] + (max_channel - color[0]) * attenuation,
        color[1] + (max_channel - color[1]) * attenuation,
        color[2] + (max_channel - color[2]) * attenuation,
    ]
}

pub fn apply_direct_light_color(
    lit: [f32; 3],
    attenuation: MaterialLightColorAttenuation,
) -> [f32; 3] {
    if !attenuation.enabled {
        return lit;
    }
    let lighting = light_color_attenuation(LIGHT_COLOR, attenuation.factor());
    [
        lit[0] * lighting[0],
        lit[1] * lighting[1],
        lit[2] * lighting[2],
    ]
}

pub fn gi_lighting(normal: [f32; 3], equalization: f32) -> [f32; 3] {
    let passthrough = raw_gi(normal);
    let up = raw_gi([0.0, 1.0, 0.0]);
    let down = raw_gi([0.0, -1.0, 0.0]);
    let uniformed = [
        (up[0] + down[0]) * 0.5,
        (up[1] + down[1]) * 0.5,
        (up[2] + down[2]) * 0.5,
    ];
    let mix = equalization.clamp(0.0, 1.0);
    [
        passthrough[0] + (uniformed[0] - passthrough[0]) * mix,
        passthrough[1] + (uniformed[1] - passthrough[1]) * mix,
        passthrough[2] + (uniformed[2] - passthrough[2]) * mix,
    ]
}

fn lighting_mix(lighting: [f32; 3], mix: f32) -> [f32; 3] {
    let mix = mix.clamp(0.0, 1.0);
    [
        1.0 + (lighting[0] - 1.0) * mix,
        1.0 + (lighting[1] - 1.0) * mix,
        1.0 + (lighting[2] - 1.0) * mix,
    ]
}

pub fn vrm0_mtoon_shading(
    dot_nl: f32,
    shift: f32,
    toony: f32,
    grade: f32,
    light_attenuation: f32,
) -> f32 {
    let mut light = dot_nl * 0.5 + 0.5;
    light *= light_attenuation.clamp(0.0, 1.0);
    light *= grade;
    light = light * 2.0 - 1.0;
    let min_threshold = shift;
    let max_threshold = (1.0 - toony) + toony * shift;
    let width = max_threshold - min_threshold;
    if width.abs() < 1e-5 {
        if light >= min_threshold {
            1.0
        } else {
            0.0
        }
    } else {
        ((light - min_threshold) / width).clamp(0.0, 1.0)
    }
}

pub fn sample_shading_shift_texture(
    textures: &[TextureImage],
    texture: Option<usize>,
    uv: [f32; 2],
) -> f32 {
    let Some(index) = texture else {
        return 0.0;
    };
    let Some(image) = textures.get(index) else {
        return 0.0;
    };
    if image.rgba.len() < 4 || image.width == 0 || image.height == 0 {
        return 0.0;
    }
    sample_texture_rgba(image, uv)[0]
}

pub fn convert_vrm0_shading(toony_0x: f32, shift_0x: f32) -> (f32, f32) {
    let range_min = shift_0x;
    let range_max = (1.0 - toony_0x) + toony_0x * shift_0x;
    let toony = ((2.0 - (range_max - range_min)) * 0.5).clamp(0.0, 1.0);
    let shift = (-((range_max + range_min) * 0.5)).clamp(-1.0, 1.0);
    (shift, toony)
}

pub fn mtoon_shading(dot_nl: f32, shift: f32, toony: f32) -> f32 {
    let toony = toony.clamp(0.0, 1.0);
    let shading = dot_nl + shift;
    let low = -1.0 + toony;
    let high = 1.0 - toony;
    let width = high - low;
    if width.abs() < 1e-5 {
        if shading >= 0.0 {
            1.0
        } else {
            0.0
        }
    } else {
        ((shading - low) / width).clamp(0.0, 1.0)
    }
}

fn material_shade_textures(document: &gltf::Document) -> Vec<Option<usize>> {
    let vrm0_props = document
        .extensions()
        .and_then(|extensions| extensions.get("VRM"))
        .and_then(|vrm| vrm.get("materialProperties"))
        .and_then(Value::as_array);
    document
        .materials()
        .map(|material| {
            if let Some(mtoon) = material
                .extensions()
                .and_then(|extensions| extensions.get("VRMC_materials_mtoon"))
            {
                if let Some(index) = vrm1_shade_texture(document, mtoon) {
                    return Some(index);
                }
            }
            if let (Some(props), Some(name)) = (vrm0_props, material.name()) {
                for item in props {
                    let Some(item_name) = item.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    if !item_name.eq_ignore_ascii_case(name) {
                        continue;
                    }
                    if let Some(index) = vrm0_shade_texture(document, item) {
                        return Some(index);
                    }
                }
            }
            None
        })
        .collect()
}

fn vrm1_shade_texture(document: &gltf::Document, mtoon: &Value) -> Option<usize> {
    let texture_index = mtoon
        .get("shadeMultiplyTexture")
        .and_then(|texture| texture.get("index"))
        .and_then(Value::as_u64)? as usize;
    texture_source_index(document, texture_index)
}

fn vrm0_shade_texture(document: &gltf::Document, item: &Value) -> Option<usize> {
    let texture_index = item
        .pointer("/textureProperties/_ShadeTexture")
        .or_else(|| item.pointer("/textureProperties/ShadeTexture"))
        .and_then(Value::as_u64)? as usize;
    texture_source_index(document, texture_index)
}

fn material_rim_textures(document: &gltf::Document) -> Vec<Option<usize>> {
    let vrm0_props = document
        .extensions()
        .and_then(|extensions| extensions.get("VRM"))
        .and_then(|vrm| vrm.get("materialProperties"))
        .and_then(Value::as_array);
    document
        .materials()
        .map(|material| {
            if let Some(mtoon) = material
                .extensions()
                .and_then(|extensions| extensions.get("VRMC_materials_mtoon"))
            {
                if let Some(index) = vrm1_rim_texture(document, mtoon) {
                    return Some(index);
                }
            }
            if let (Some(props), Some(name)) = (vrm0_props, material.name()) {
                for item in props {
                    let Some(item_name) = item.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    if !item_name.eq_ignore_ascii_case(name) {
                        continue;
                    }
                    if let Some(index) = vrm0_rim_texture(document, item) {
                        return Some(index);
                    }
                }
            }
            None
        })
        .collect()
}

fn vrm1_rim_texture(document: &gltf::Document, mtoon: &Value) -> Option<usize> {
    let texture_index = mtoon
        .get("rimMultiplyTexture")
        .and_then(|texture| texture.get("index"))
        .and_then(Value::as_u64)? as usize;
    texture_source_index(document, texture_index)
}

fn vrm0_rim_texture(document: &gltf::Document, item: &Value) -> Option<usize> {
    let texture_index = item
        .pointer("/textureProperties/_RimTexture")
        .or_else(|| item.pointer("/textureProperties/RimTexture"))
        .and_then(Value::as_u64)? as usize;
    texture_source_index(document, texture_index)
}

fn material_outline_width_textures(document: &gltf::Document) -> Vec<Option<usize>> {
    let vrm0_props = document
        .extensions()
        .and_then(|extensions| extensions.get("VRM"))
        .and_then(|vrm| vrm.get("materialProperties"))
        .and_then(Value::as_array);
    document
        .materials()
        .map(|material| {
            if let Some(mtoon) = material
                .extensions()
                .and_then(|extensions| extensions.get("VRMC_materials_mtoon"))
            {
                if let Some(index) = vrm1_outline_width_texture(document, mtoon) {
                    return Some(index);
                }
            }
            if let (Some(props), Some(name)) = (vrm0_props, material.name()) {
                for item in props {
                    let Some(item_name) = item.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    if !item_name.eq_ignore_ascii_case(name) {
                        continue;
                    }
                    if let Some(index) = vrm0_outline_width_texture(document, item) {
                        return Some(index);
                    }
                }
            }
            None
        })
        .collect()
}

fn vrm1_outline_width_texture(document: &gltf::Document, mtoon: &Value) -> Option<usize> {
    let texture_index = mtoon
        .get("outlineWidthMultiplyTexture")
        .and_then(|texture| texture.get("index"))
        .and_then(Value::as_u64)? as usize;
    texture_source_index(document, texture_index)
}

fn vrm0_outline_width_texture(document: &gltf::Document, item: &Value) -> Option<usize> {
    let texture_index = item
        .pointer("/textureProperties/_OutlineWidthTexture")
        .or_else(|| item.pointer("/textureProperties/OutlineWidthTexture"))
        .and_then(Value::as_u64)? as usize;
    texture_source_index(document, texture_index)
}

fn texture_source_index(document: &gltf::Document, texture_index: usize) -> Option<usize> {
    document
        .textures()
        .nth(texture_index)
        .map(|texture| texture.source().index())
}

fn sample_outline_width_multiply(
    textures: &[TextureImage],
    texture: Option<usize>,
    uv: [f32; 2],
) -> f32 {
    let Some(index) = texture else {
        return 1.0;
    };
    let Some(image) = textures.get(index) else {
        return 1.0;
    };
    if image.rgba.len() < 4 || image.width == 0 || image.height == 0 {
        return 1.0;
    }
    sample_texture_rgba(image, uv)[1]
}

fn material_outline_widths(document: &gltf::Document) -> Vec<MaterialOutlineWidth> {
    let vrm0_props = document
        .extensions()
        .and_then(|extensions| extensions.get("VRM"))
        .and_then(|vrm| vrm.get("materialProperties"))
        .and_then(Value::as_array);
    document
        .materials()
        .map(|material| {
            if let Some(mtoon) = material
                .extensions()
                .and_then(|extensions| extensions.get("VRMC_materials_mtoon"))
            {
                if let Some(width) = vrm1_outline_width(mtoon) {
                    return width;
                }
            }
            if let (Some(props), Some(name)) = (vrm0_props, material.name()) {
                for item in props {
                    let Some(item_name) = item.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    if !item_name.eq_ignore_ascii_case(name) {
                        continue;
                    }
                    if let Some(width) = vrm0_outline_width(item) {
                        return width;
                    }
                }
            }
            MaterialOutlineWidth::default()
        })
        .collect()
}

fn vrm1_outline_width(mtoon: &Value) -> Option<MaterialOutlineWidth> {
    let mode = mtoon.get("outlineWidthMode").and_then(Value::as_str);
    let factor = mtoon.get("outlineWidthFactor").and_then(Value::as_f64);
    match (mode, factor) {
        (None, None) => None,
        (Some(mode), factor) => Some(MaterialOutlineWidth {
            mode: parse_outline_width_mode(mode),
            factor: factor.unwrap_or(0.0) as f32,
        }),
        (None, Some(factor)) => Some(MaterialOutlineWidth {
            mode: OutlineWidthMode::World,
            factor: factor as f32,
        }),
    }
}

fn vrm0_outline_width(item: &Value) -> Option<MaterialOutlineWidth> {
    let mode = item
        .pointer("/floatProperties/_OutlineWidthMode")
        .or_else(|| item.pointer("/floatProperties/OutlineWidthMode"))
        .and_then(Value::as_f64)
        .map(|value| value as f32);
    let width = item
        .pointer("/floatProperties/_OutlineWidth")
        .or_else(|| item.pointer("/floatProperties/OutlineWidth"))
        .and_then(Value::as_f64)
        .map(|value| value as f32);
    match (mode, width) {
        (None, None) => None,
        (Some(mode), _) if mode < 0.5 => Some(MaterialOutlineWidth {
            mode: OutlineWidthMode::None,
            factor: 0.0,
        }),
        (mode, width) => {
            let mode = mode.unwrap_or(1.0);
            let width = width.unwrap_or(0.0);
            if mode >= 1.5 {
                Some(MaterialOutlineWidth {
                    mode: OutlineWidthMode::Screen,
                    factor: width,
                })
            } else {
                Some(MaterialOutlineWidth {
                    mode: OutlineWidthMode::World,
                    // UniVRM world outlines treat `_OutlineWidth` as centimetres.
                    factor: width * 0.01,
                })
            }
        }
    }
}

fn parse_outline_width_mode(mode: &str) -> OutlineWidthMode {
    if mode.eq_ignore_ascii_case("none") {
        OutlineWidthMode::None
    } else if mode.eq_ignore_ascii_case("screenCoordinates") {
        OutlineWidthMode::Screen
    } else {
        OutlineWidthMode::World
    }
}

fn material_outline_scaled_max_distances(
    document: &gltf::Document,
) -> Vec<MaterialOutlineScaledMaxDistance> {
    let vrm1 = document
        .extensions()
        .and_then(|extensions| extensions.get("VRMC_vrm"))
        .is_some();
    let vrm0_props = document
        .extensions()
        .and_then(|extensions| extensions.get("VRM"))
        .and_then(|vrm| vrm.get("materialProperties"))
        .and_then(Value::as_array);
    document
        .materials()
        .map(|material| {
            if material
                .extensions()
                .and_then(|extensions| extensions.get("VRMC_materials_mtoon"))
                .is_some()
            {
                // VRMC_materials_mtoon 1.0 dropped outlineScaledMaxDistance.
                return MaterialOutlineScaledMaxDistance {
                    vrm1: true,
                    ..MaterialOutlineScaledMaxDistance::default()
                };
            }
            if let (Some(props), Some(name)) = (vrm0_props, material.name()) {
                for item in props {
                    let Some(item_name) = item.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    if !item_name.eq_ignore_ascii_case(name) {
                        continue;
                    }
                    if let Some(distance) = vrm0_outline_scaled_max_distance(item) {
                        return distance;
                    }
                }
            }
            MaterialOutlineScaledMaxDistance {
                vrm1,
                ..MaterialOutlineScaledMaxDistance::default()
            }
        })
        .collect()
}

fn vrm0_outline_scaled_max_distance(item: &Value) -> Option<MaterialOutlineScaledMaxDistance> {
    let distance = item
        .pointer("/floatProperties/_OutlineScaledMaxDistance")
        .or_else(|| item.pointer("/floatProperties/OutlineScaledMaxDistance"))
        .and_then(Value::as_f64)?;
    Some(MaterialOutlineScaledMaxDistance {
        distance: distance as f32,
        enabled: true,
        vrm1: false,
    })
}

fn material_outline_color_modes(document: &gltf::Document) -> Vec<MaterialOutlineColorMode> {
    let vrm1 = document
        .extensions()
        .and_then(|extensions| extensions.get("VRMC_vrm"))
        .is_some();
    let vrm0_props = document
        .extensions()
        .and_then(|extensions| extensions.get("VRM"))
        .and_then(|vrm| vrm.get("materialProperties"))
        .and_then(Value::as_array);
    document
        .materials()
        .map(|material| {
            if material
                .extensions()
                .and_then(|extensions| extensions.get("VRMC_materials_mtoon"))
                .is_some()
            {
                // VRMC_materials_mtoon 1.0 dropped outlineColorMode.
                return MaterialOutlineColorMode {
                    vrm1: true,
                    ..MaterialOutlineColorMode::default()
                };
            }
            if let (Some(props), Some(name)) = (vrm0_props, material.name()) {
                for item in props {
                    let Some(item_name) = item.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    if !item_name.eq_ignore_ascii_case(name) {
                        continue;
                    }
                    if let Some(mode) = vrm0_outline_color_mode(item) {
                        return mode;
                    }
                }
            }
            MaterialOutlineColorMode {
                vrm1,
                ..MaterialOutlineColorMode::default()
            }
        })
        .collect()
}

fn vrm0_outline_color_mode(item: &Value) -> Option<MaterialOutlineColorMode> {
    let value = item
        .pointer("/floatProperties/_OutlineColorMode")
        .or_else(|| item.pointer("/floatProperties/OutlineColorMode"))
        .and_then(Value::as_f64)
        .map(|value| value as f32)
        .or_else(|| vrm0_outline_color_mode_keyword(item))?;
    Some(MaterialOutlineColorMode {
        mode: parse_outline_color_mode(value),
        value,
        enabled: true,
        vrm1: false,
    })
}

fn vrm0_outline_color_mode_keyword(item: &Value) -> Option<f32> {
    let mixed = item
        .pointer("/keywordMap/MTOON_OUTLINE_COLOR_MIXED")
        .and_then(Value::as_bool);
    let fixed = item
        .pointer("/keywordMap/MTOON_OUTLINE_COLOR_FIXED")
        .and_then(Value::as_bool);
    match (mixed, fixed) {
        (Some(true), _) => Some(1.0),
        (_, Some(true)) => Some(0.0),
        _ => None,
    }
}

fn material_culls(document: &gltf::Document) -> Vec<MaterialCull> {
    let vrm1 = document
        .extensions()
        .and_then(|extensions| extensions.get("VRMC_vrm"))
        .is_some();
    let vrm0_props = document
        .extensions()
        .and_then(|extensions| extensions.get("VRM"))
        .and_then(|vrm| vrm.get("materialProperties"))
        .and_then(Value::as_array);
    document
        .materials()
        .map(|material| {
            if vrm1
                || material
                    .extensions()
                    .and_then(|extensions| extensions.get("VRMC_materials_mtoon"))
                    .is_some()
            {
                // VRMC_materials_mtoon 1.0 dropped _CullMode. glTF doubleSided
                // maps onto Cull Off; omitted doubleSided keeps previous drawing.
                if material.double_sided() {
                    return MaterialCull {
                        mode: CullMode::Off,
                        outline_mode: CullMode::Off,
                        value: 0.0,
                        enabled: true,
                        vrm1: true,
                    };
                }
                return MaterialCull {
                    vrm1: true,
                    ..MaterialCull::default()
                };
            }
            if let (Some(props), Some(name)) = (vrm0_props, material.name()) {
                for item in props {
                    let Some(item_name) = item.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    if !item_name.eq_ignore_ascii_case(name) {
                        continue;
                    }
                    if let Some(cull) = vrm0_cull(item) {
                        return cull;
                    }
                }
            }
            MaterialCull {
                vrm1,
                ..MaterialCull::default()
            }
        })
        .collect()
}

fn vrm0_cull(item: &Value) -> Option<MaterialCull> {
    let value = item
        .pointer("/floatProperties/_CullMode")
        .or_else(|| item.pointer("/floatProperties/CullMode"))
        .and_then(Value::as_f64)
        .map(|value| value as f32)?;
    let mode = parse_cull_mode(value);
    let outline_mode = item
        .pointer("/floatProperties/_OutlineCullMode")
        .or_else(|| item.pointer("/floatProperties/OutlineCullMode"))
        .and_then(Value::as_f64)
        .map(|value| outline_cull_from_univrm(parse_cull_mode(value as f32)))
        .unwrap_or_else(|| outline_cull_from_body(mode));
    Some(MaterialCull {
        mode,
        outline_mode,
        value,
        enabled: true,
        vrm1: false,
    })
}

fn material_unlits(document: &gltf::Document) -> Vec<MaterialUnlit> {
    let vrm1 = document
        .extensions()
        .and_then(|extensions| extensions.get("VRMC_vrm"))
        .is_some();
    let vrm0 = document
        .extensions()
        .and_then(|extensions| extensions.get("VRM"))
        .is_some();
    let vrm0_props = document
        .extensions()
        .and_then(|extensions| extensions.get("VRM"))
        .and_then(|vrm| vrm.get("materialProperties"))
        .and_then(Value::as_array);
    document
        .materials()
        .map(|material| {
            if vrm1 || !vrm0 {
                // VRM 1.0 and plain glTF use KHR_materials_unlit. Leftover
                // VRM 0.x Unlit shader names are ignored.
                return MaterialUnlit {
                    enabled: material
                        .extensions()
                        .and_then(|extensions| extensions.get("KHR_materials_unlit"))
                        .is_some(),
                    vrm1,
                };
            }
            if let (Some(props), Some(name)) = (vrm0_props, material.name()) {
                for item in props {
                    let Some(item_name) = item.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    if !item_name.eq_ignore_ascii_case(name) {
                        continue;
                    }
                    if let Some(shader) = item.get("shader").and_then(Value::as_str) {
                        return MaterialUnlit {
                            enabled: shader_is_unlit(shader),
                            vrm1: false,
                        };
                    }
                }
            }
            MaterialUnlit {
                enabled: false,
                vrm1: false,
            }
        })
        .collect()
}

fn material_occlusions(document: &gltf::Document) -> Vec<MaterialOcclusion> {
    // glTF occlusionTexture is a material field. VRM 0.x leftover _OcclusionMap
    // keys and VRM 1.0 leftover MToon occlusion keys are ignored.
    document
        .materials()
        .map(|material| {
            if let Some(info) = material.occlusion_texture() {
                MaterialOcclusion {
                    texture: Some(info.texture().source().index()),
                    strength: info.strength(),
                }
            } else {
                MaterialOcclusion::default()
            }
        })
        .collect()
}

fn material_metallic_roughnesses(
    document: &gltf::Document,
    path: &Path,
) -> Vec<MaterialMetallicRoughness> {
    // glTF metallicRoughnessTexture, metallicFactor, and roughnessFactor are
    // material fields. Missing maps sample as 1. VRM 0.x leftover
    // _MetallicGlossMap keys and VRM 1.0 leftover MToon metallic keys are ignored.
    let declared = declared_metallic_roughness_factors(path);
    document
        .materials()
        .map(|material| {
            let pbr = material.pbr_metallic_roughness();
            let texture = pbr
                .metallic_roughness_texture()
                .map(|info| info.texture().source().index());
            let factors_declared = material
                .index()
                .and_then(|index| declared.get(index).copied())
                .unwrap_or(false);
            if texture.is_some() || factors_declared {
                MaterialMetallicRoughness {
                    texture,
                    metallic_factor: pbr.metallic_factor(),
                    roughness_factor: pbr.roughness_factor(),
                    factors_declared,
                }
            } else {
                MaterialMetallicRoughness::default()
            }
        })
        .collect()
}

fn material_texture_transforms(document: &gltf::Document) -> Vec<MaterialTextureTransforms> {
    // glTF textureInfo.texCoord selects TEXCOORD_0, TEXCOORD_1, TEXCOORD_2,
    // TEXCOORD_3, TEXCOORD_4, TEXCOORD_5, TEXCOORD_6, TEXCOORD_7, TEXCOORD_8,
    // TEXCOORD_9, TEXCOORD_10, TEXCOORD_11, TEXCOORD_12, TEXCOORD_13, TEXCOORD_14, or TEXCOORD_15. Each map keeps its own set and KHR_texture_transform,
    // applied when that map is sampled. KHR_texture_transform.texCoord overrides
    // textureInfo.texCoord. TEXCOORD_16 and later stay unread. VRM 0.x leftover
    // _MainTex_ST rest keys
    // and VRM 1.0 leftover MToon UV keys are ignored.
    document
        .materials()
        .map(|material| material_texture_transform(&material))
        .collect()
}

fn material_texture_transform(material: &gltf::Material<'_>) -> MaterialTextureTransforms {
    let pbr = material.pbr_metallic_roughness();
    let mtoon = material
        .extensions()
        .and_then(|extensions| extensions.get("VRMC_materials_mtoon"));
    MaterialTextureTransforms {
        albedo: pbr
            .base_color_texture()
            .as_ref()
            .map(texture_transform_from_info)
            .unwrap_or_default(),
        shade: texture_transform_from_json_info(
            mtoon.and_then(|value| value.get("shadeMultiplyTexture")),
        ),
        rim: texture_transform_from_json_info(
            mtoon.and_then(|value| value.get("rimMultiplyTexture")),
        ),
        matcap: texture_transform_from_json_info(
            mtoon.and_then(|value| value.get("matcapTexture")),
        ),
        emission: material
            .emissive_texture()
            .as_ref()
            .map(texture_transform_from_info)
            .unwrap_or_default(),
        uv_mask: texture_transform_from_json_info(
            mtoon.and_then(|value| value.get("uvAnimationMaskTexture")),
        ),
        shading: texture_transform_from_json_info(
            mtoon.and_then(|value| value.get("shadingShiftTexture")),
        ),
        normal: material
            .normal_texture()
            .as_ref()
            .map(|info| texture_transform_from_extensions(info.tex_coord(), info.extensions()))
            .unwrap_or_default(),
        receive_shadow: MaterialTextureTransform::default(),
        occlusion: material
            .occlusion_texture()
            .as_ref()
            .map(|info| texture_transform_from_extensions(info.tex_coord(), info.extensions()))
            .unwrap_or_default(),
        metallic_roughness: pbr
            .metallic_roughness_texture()
            .as_ref()
            .map(texture_transform_from_info)
            .unwrap_or_default(),
        outline_width: texture_transform_from_json_info(
            mtoon.and_then(|value| value.get("outlineWidthMultiplyTexture")),
        ),
    }
}

fn json_tex_coord(value: Option<&Value>) -> u8 {
    normalize_tex_coord(value.and_then(Value::as_u64).unwrap_or(0) as u32)
}

fn texture_transform_from_json_info(info: Option<&Value>) -> MaterialTextureTransform {
    let Some(info) = info else {
        return MaterialTextureTransform::default();
    };
    let mut tex_coord = json_tex_coord(info.get("texCoord"));
    let Some(transform) = info
        .get("extensions")
        .and_then(|extensions| extensions.get("KHR_texture_transform"))
    else {
        return MaterialTextureTransform {
            tex_coord,
            ..MaterialTextureTransform::default()
        };
    };
    if transform.get("texCoord").is_some() {
        tex_coord = json_tex_coord(transform.get("texCoord"));
    }
    MaterialTextureTransform {
        offset: vec2_from_value(transform.get("offset")).unwrap_or([0.0, 0.0]),
        rotation: transform
            .get("rotation")
            .and_then(Value::as_f64)
            .unwrap_or(0.0) as f32,
        scale: vec2_from_value(transform.get("scale")).unwrap_or([1.0, 1.0]),
        enabled: true,
        tex_coord,
    }
}

fn texture_transform_from_info(info: &gltf::texture::Info<'_>) -> MaterialTextureTransform {
    let mut tex_coord = normalize_tex_coord(info.tex_coord());
    let Some(transform) = info.texture_transform() else {
        return MaterialTextureTransform {
            tex_coord,
            ..MaterialTextureTransform::default()
        };
    };
    if let Some(override_coord) = transform.tex_coord() {
        tex_coord = normalize_tex_coord(override_coord);
    }
    MaterialTextureTransform {
        offset: transform.offset(),
        rotation: transform.rotation(),
        scale: transform.scale(),
        enabled: true,
        tex_coord,
    }
}

fn texture_transform_from_extensions(
    tex_coord: u32,
    extensions: Option<&serde_json::Map<String, Value>>,
) -> MaterialTextureTransform {
    let mut resolved = normalize_tex_coord(tex_coord);
    let Some(transform) = extensions.and_then(|extensions| extensions.get("KHR_texture_transform"))
    else {
        return MaterialTextureTransform {
            tex_coord: resolved,
            ..MaterialTextureTransform::default()
        };
    };
    if transform.get("texCoord").is_some() {
        resolved = json_tex_coord(transform.get("texCoord"));
    }
    MaterialTextureTransform {
        offset: vec2_from_value(transform.get("offset")).unwrap_or([0.0, 0.0]),
        rotation: transform
            .get("rotation")
            .and_then(Value::as_f64)
            .unwrap_or(0.0) as f32,
        scale: vec2_from_value(transform.get("scale")).unwrap_or([1.0, 1.0]),
        enabled: true,
        tex_coord: resolved,
    }
}

fn declared_metallic_roughness_factors(path: &Path) -> Vec<bool> {
    let Ok(bytes) = std::fs::read(path) else {
        return Vec::new();
    };
    let Some(json) = gltf_root_json(&bytes) else {
        return Vec::new();
    };
    json.get("materials")
        .and_then(Value::as_array)
        .map(|materials| {
            materials
                .iter()
                .map(|material| {
                    material.get("pbrMetallicRoughness").is_some_and(|pbr| {
                        pbr.get("metallicFactor").is_some() || pbr.get("roughnessFactor").is_some()
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn gltf_root_json(bytes: &[u8]) -> Option<Value> {
    if bytes.starts_with(b"glTF") {
        if bytes.len() < 20 {
            return None;
        }
        let json_len = u32::from_le_bytes(bytes.get(12..16)?.try_into().ok()?) as usize;
        let json_type = u32::from_le_bytes(bytes.get(16..20)?.try_into().ok()?);
        if json_type != 0x4E4F_534A {
            return None;
        }
        let json = bytes.get(20..20 + json_len)?;
        serde_json::from_slice(json).ok()
    } else {
        serde_json::from_slice(bytes).ok()
    }
}

fn material_cutoffs(document: &gltf::Document) -> Vec<MaterialCutoff> {
    let vrm1 = document
        .extensions()
        .and_then(|extensions| extensions.get("VRMC_vrm"))
        .is_some();
    let vrm0_props = document
        .extensions()
        .and_then(|extensions| extensions.get("VRM"))
        .and_then(|vrm| vrm.get("materialProperties"))
        .and_then(Value::as_array);
    document
        .materials()
        .map(|material| {
            if vrm1
                || material
                    .extensions()
                    .and_then(|extensions| extensions.get("VRMC_materials_mtoon"))
                    .is_some()
            {
                // VRMC_materials_mtoon 1.0 uses glTF alphaMode / alphaCutoff.
                if material.alpha_mode() == gltf::material::AlphaMode::Mask {
                    return MaterialCutoff {
                        cutoff: material.alpha_cutoff().unwrap_or(0.5),
                        enabled: true,
                        vrm1: true,
                    };
                }
                return MaterialCutoff {
                    vrm1: true,
                    ..MaterialCutoff::default()
                };
            }
            if let (Some(props), Some(name)) = (vrm0_props, material.name()) {
                for item in props {
                    let Some(item_name) = item.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    if !item_name.eq_ignore_ascii_case(name) {
                        continue;
                    }
                    if let Some(cutoff) = vrm0_cutoff(item) {
                        return cutoff;
                    }
                }
            }
            MaterialCutoff {
                vrm1,
                ..MaterialCutoff::default()
            }
        })
        .collect()
}

fn vrm0_cutoff(item: &Value) -> Option<MaterialCutoff> {
    let blend = item
        .pointer("/floatProperties/_BlendMode")
        .or_else(|| item.pointer("/floatProperties/BlendMode"))
        .and_then(Value::as_f64)
        .map(|value| value as f32)?;
    let cutoff = item
        .pointer("/floatProperties/_Cutoff")
        .or_else(|| item.pointer("/floatProperties/Cutoff"))
        .and_then(Value::as_f64)
        .map(|value| value as f32)
        .unwrap_or(0.5);
    Some(MaterialCutoff {
        cutoff,
        enabled: blend.round() as i32 == 1,
        vrm1: false,
    })
}

fn material_blends(document: &gltf::Document) -> Vec<MaterialBlend> {
    let vrm1 = document
        .extensions()
        .and_then(|extensions| extensions.get("VRMC_vrm"))
        .is_some();
    let vrm0_props = document
        .extensions()
        .and_then(|extensions| extensions.get("VRM"))
        .and_then(|vrm| vrm.get("materialProperties"))
        .and_then(Value::as_array);
    document
        .materials()
        .map(|material| {
            if vrm1
                || material
                    .extensions()
                    .and_then(|extensions| extensions.get("VRMC_materials_mtoon"))
                    .is_some()
            {
                // VRMC_materials_mtoon 1.0 uses glTF alphaMode. Leftover blendMode keys are ignored.
                if material.alpha_mode() == gltf::material::AlphaMode::Blend {
                    let zwrite = material
                        .extensions()
                        .and_then(|extensions| extensions.get("VRMC_materials_mtoon"))
                        .and_then(|mtoon| mtoon.get("transparentWithZWrite"))
                        .and_then(Value::as_bool)
                        .unwrap_or(false);
                    return MaterialBlend {
                        mode: if zwrite {
                            BlendMode::TransparentWithZWrite
                        } else {
                            BlendMode::Transparent
                        },
                        value: if zwrite { 3.0 } else { 2.0 },
                        enabled: true,
                        zwrite,
                        vrm1: true,
                    };
                }
                if material.alpha_mode() == gltf::material::AlphaMode::Mask {
                    return MaterialBlend {
                        mode: BlendMode::Cutout,
                        value: 1.0,
                        enabled: false,
                        zwrite: true,
                        vrm1: true,
                    };
                }
                return MaterialBlend {
                    mode: BlendMode::Opaque,
                    vrm1: true,
                    ..MaterialBlend::default()
                };
            }
            if let (Some(props), Some(name)) = (vrm0_props, material.name()) {
                for item in props {
                    let Some(item_name) = item.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    if !item_name.eq_ignore_ascii_case(name) {
                        continue;
                    }
                    if let Some(blend) = vrm0_blend(item) {
                        return blend;
                    }
                }
            }
            MaterialBlend {
                vrm1,
                ..MaterialBlend::default()
            }
        })
        .collect()
}

fn vrm0_blend(item: &Value) -> Option<MaterialBlend> {
    let value = item
        .pointer("/floatProperties/_BlendMode")
        .or_else(|| item.pointer("/floatProperties/BlendMode"))
        .and_then(Value::as_f64)
        .map(|value| value as f32)?;
    Some(material_blend_from_value(value, false))
}

fn material_blend_from_value(value: f32, vrm1: bool) -> MaterialBlend {
    let mode = parse_blend_mode(value);
    let enabled = matches!(
        mode,
        BlendMode::Transparent | BlendMode::TransparentWithZWrite
    );
    MaterialBlend {
        mode,
        value,
        enabled,
        zwrite: !matches!(mode, BlendMode::Transparent),
        vrm1,
    }
}

pub fn parse_blend_mode(value: f32) -> BlendMode {
    match value.round() as i32 {
        1 => BlendMode::Cutout,
        2 => BlendMode::Transparent,
        3 => BlendMode::TransparentWithZWrite,
        0 => BlendMode::Opaque,
        _ => BlendMode::Opaque,
    }
}

pub fn blend_is_transparent(blend: MaterialBlend) -> bool {
    blend.enabled
        && matches!(
            blend.mode,
            BlendMode::Transparent | BlendMode::TransparentWithZWrite
        )
}

pub(crate) fn blend_in_pass(blend: MaterialBlend, pass: u8) -> bool {
    match pass {
        0 => !blend_is_transparent(blend),
        1 => blend_is_transparent(blend) && blend.zwrite,
        _ => blend_is_transparent(blend) && !blend.zwrite,
    }
}

pub fn default_render_queue(blend: MaterialBlend) -> i32 {
    match blend.mode {
        BlendMode::Cutout => 2450,
        BlendMode::TransparentWithZWrite => 2501,
        BlendMode::Transparent => 3000,
        BlendMode::Opaque | BlendMode::Unspecified => 2000,
    }
}

pub fn clamp_render_queue_offset(value: i32, blend: MaterialBlend) -> i32 {
    match blend.mode {
        BlendMode::TransparentWithZWrite => value.clamp(0, 9),
        BlendMode::Transparent => value.clamp(-9, 0),
        BlendMode::Opaque | BlendMode::Cutout | BlendMode::Unspecified => 0,
    }
}

pub fn ordered_pass_meshes(meshes: &[DrawMesh], pass: u8) -> Vec<&DrawMesh> {
    let mut items: Vec<(usize, &DrawMesh)> = meshes
        .iter()
        .enumerate()
        .filter(|(_, mesh)| blend_in_pass(mesh.blend, pass))
        .collect();
    if items.iter().any(|(_, mesh)| mesh.render_queue.enabled) {
        items.sort_by_key(|(index, mesh)| (mesh.render_queue.queue, *index));
    }
    items.into_iter().map(|(_, mesh)| mesh).collect()
}

fn material_render_queues(document: &gltf::Document) -> Vec<MaterialRenderQueue> {
    let vrm1 = document
        .extensions()
        .and_then(|extensions| extensions.get("VRMC_vrm"))
        .is_some();
    let vrm0_props = document
        .extensions()
        .and_then(|extensions| extensions.get("VRM"))
        .and_then(|vrm| vrm.get("materialProperties"))
        .and_then(Value::as_array);
    let blends = material_blends(document);
    document
        .materials()
        .enumerate()
        .map(|(index, material)| {
            let blend = blends.get(index).copied().unwrap_or_default();
            if vrm1
                || material
                    .extensions()
                    .and_then(|extensions| extensions.get("VRMC_materials_mtoon"))
                    .is_some()
            {
                // VRMC_materials_mtoon 1.0 uses renderQueueOffsetNumber. Leftover renderQueue keys are ignored.
                if let Some(offset) = material
                    .extensions()
                    .and_then(|extensions| extensions.get("VRMC_materials_mtoon"))
                    .and_then(|mtoon| mtoon.get("renderQueueOffsetNumber"))
                    .and_then(Value::as_i64)
                {
                    let offset = clamp_render_queue_offset(offset as i32, blend);
                    return MaterialRenderQueue {
                        queue: default_render_queue(blend) + offset,
                        offset,
                        enabled: blend_is_transparent(blend),
                        vrm1: true,
                    };
                }
                return MaterialRenderQueue {
                    queue: default_render_queue(blend),
                    vrm1: true,
                    ..MaterialRenderQueue::default()
                };
            }
            if let (Some(props), Some(name)) = (vrm0_props, material.name()) {
                for item in props {
                    let Some(item_name) = item.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    if !item_name.eq_ignore_ascii_case(name) {
                        continue;
                    }
                    if let Some(queue) = vrm0_render_queue(item) {
                        return queue;
                    }
                }
            }
            MaterialRenderQueue {
                queue: default_render_queue(blend),
                vrm1,
                ..MaterialRenderQueue::default()
            }
        })
        .collect()
}

fn vrm0_render_queue(item: &Value) -> Option<MaterialRenderQueue> {
    let queue = item.get("renderQueue").and_then(Value::as_i64)? as i32;
    // Unity uses -1 for "from shader".
    if queue < 0 {
        return None;
    }
    Some(MaterialRenderQueue {
        queue,
        offset: 0,
        enabled: true,
        vrm1: false,
    })
}

fn posed_material_render_queues(
    model: &ModelAsset,
    blends: &[MaterialBlend],
) -> Vec<MaterialRenderQueue> {
    model
        .material_render_queues
        .iter()
        .enumerate()
        .map(|(index, stored)| {
            let blend = blends.get(index).copied().unwrap_or_default();
            if stored.vrm1 {
                let offset = if stored.enabled && blend_is_transparent(blend) {
                    clamp_render_queue_offset(stored.offset, blend)
                } else {
                    0
                };
                MaterialRenderQueue {
                    queue: default_render_queue(blend) + offset,
                    offset,
                    enabled: stored.enabled && blend_is_transparent(blend),
                    vrm1: true,
                }
            } else if stored.enabled {
                *stored
            } else {
                MaterialRenderQueue {
                    queue: default_render_queue(blend),
                    offset: 0,
                    enabled: false,
                    vrm1: false,
                }
            }
        })
        .collect()
}

fn material_outline_lighting_mixes(document: &gltf::Document) -> Vec<MaterialOutlineLightingMix> {
    let vrm1 = document
        .extensions()
        .and_then(|extensions| extensions.get("VRMC_vrm"))
        .is_some();
    let vrm0_props = document
        .extensions()
        .and_then(|extensions| extensions.get("VRM"))
        .and_then(|vrm| vrm.get("materialProperties"))
        .and_then(Value::as_array);
    document
        .materials()
        .map(|material| {
            if let Some(mtoon) = material
                .extensions()
                .and_then(|extensions| extensions.get("VRMC_materials_mtoon"))
            {
                return vrm1_outline_lighting_mix(mtoon);
            }
            if let (Some(props), Some(name)) = (vrm0_props, material.name()) {
                for item in props {
                    let Some(item_name) = item.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    if !item_name.eq_ignore_ascii_case(name) {
                        continue;
                    }
                    if let Some(mix) = vrm0_outline_lighting_mix(item) {
                        return mix;
                    }
                }
            }
            MaterialOutlineLightingMix {
                vrm1,
                ..MaterialOutlineLightingMix::default()
            }
        })
        .collect()
}

fn vrm1_outline_lighting_mix(mtoon: &Value) -> MaterialOutlineLightingMix {
    let mix = mtoon
        .get("outlineLightingMixFactor")
        .and_then(Value::as_f64);
    MaterialOutlineLightingMix {
        mix: mix.unwrap_or(1.0) as f32,
        enabled: true,
        vrm1: true,
    }
}

fn vrm0_outline_lighting_mix(item: &Value) -> Option<MaterialOutlineLightingMix> {
    let mix = item
        .pointer("/floatProperties/_OutlineLightingMix")
        .or_else(|| item.pointer("/floatProperties/OutlineLightingMix"))
        .and_then(Value::as_f64)?;
    Some(MaterialOutlineLightingMix {
        mix: mix as f32,
        enabled: true,
        vrm1: false,
    })
}

fn material_gis(document: &gltf::Document) -> Vec<MaterialGi> {
    let vrm0_props = document
        .extensions()
        .and_then(|extensions| extensions.get("VRM"))
        .and_then(|vrm| vrm.get("materialProperties"))
        .and_then(Value::as_array);
    document
        .materials()
        .map(|material| {
            if let Some(mtoon) = material
                .extensions()
                .and_then(|extensions| extensions.get("VRMC_materials_mtoon"))
            {
                return vrm1_gi(mtoon);
            }
            if let (Some(props), Some(name)) = (vrm0_props, material.name()) {
                for item in props {
                    let Some(item_name) = item.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    if !item_name.eq_ignore_ascii_case(name) {
                        continue;
                    }
                    if let Some(gi) = vrm0_gi(item) {
                        return gi;
                    }
                }
            }
            MaterialGi::default()
        })
        .collect()
}

fn vrm1_gi(mtoon: &Value) -> MaterialGi {
    let equalization = mtoon.get("giEqualizationFactor").and_then(Value::as_f64);
    MaterialGi {
        equalization: equalization.unwrap_or(0.9) as f32,
        enabled: true,
        vrm1: true,
    }
}

fn vrm0_gi(item: &Value) -> Option<MaterialGi> {
    let intensity = item
        .pointer("/floatProperties/_IndirectLightIntensity")
        .or_else(|| item.pointer("/floatProperties/IndirectLightIntensity"))
        .and_then(Value::as_f64)?;
    Some(MaterialGi {
        equalization: convert_vrm0_gi_equalization(intensity as f32),
        enabled: true,
        vrm1: false,
    })
}

fn material_receive_shadows(document: &gltf::Document) -> Vec<MaterialReceiveShadow> {
    let vrm1 = document
        .extensions()
        .and_then(|extensions| extensions.get("VRMC_vrm"))
        .is_some();
    let vrm0_props = document
        .extensions()
        .and_then(|extensions| extensions.get("VRM"))
        .and_then(|vrm| vrm.get("materialProperties"))
        .and_then(Value::as_array);
    document
        .materials()
        .map(|material| {
            if material
                .extensions()
                .and_then(|extensions| extensions.get("VRMC_materials_mtoon"))
                .is_some()
            {
                return vrm1_receive_shadow();
            }
            if let (Some(props), Some(name)) = (vrm0_props, material.name()) {
                for item in props {
                    let Some(item_name) = item.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    if !item_name.eq_ignore_ascii_case(name) {
                        continue;
                    }
                    if let Some(receive) = vrm0_receive_shadow(document, item) {
                        return receive;
                    }
                }
            }
            MaterialReceiveShadow {
                vrm1,
                ..MaterialReceiveShadow::default()
            }
        })
        .collect()
}

fn vrm1_receive_shadow() -> MaterialReceiveShadow {
    MaterialReceiveShadow {
        rate: 1.0,
        enabled: true,
        vrm1: true,
        texture: None,
    }
}

fn material_light_color_attenuations(
    document: &gltf::Document,
) -> Vec<MaterialLightColorAttenuation> {
    let vrm1 = document
        .extensions()
        .and_then(|extensions| extensions.get("VRMC_vrm"))
        .is_some();
    let vrm0_props = document
        .extensions()
        .and_then(|extensions| extensions.get("VRM"))
        .and_then(|vrm| vrm.get("materialProperties"))
        .and_then(Value::as_array);
    document
        .materials()
        .map(|material| {
            if material
                .extensions()
                .and_then(|extensions| extensions.get("VRMC_materials_mtoon"))
                .is_some()
            {
                // VRMC_materials_mtoon 1.0 dropped `_LightColorAttenuation`.
                return MaterialLightColorAttenuation {
                    vrm1: true,
                    ..MaterialLightColorAttenuation::default()
                };
            }
            if let (Some(props), Some(name)) = (vrm0_props, material.name()) {
                for item in props {
                    let Some(item_name) = item.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    if !item_name.eq_ignore_ascii_case(name) {
                        continue;
                    }
                    if let Some(attenuation) = vrm0_light_color_attenuation(item) {
                        return attenuation;
                    }
                }
            }
            MaterialLightColorAttenuation {
                vrm1,
                ..MaterialLightColorAttenuation::default()
            }
        })
        .collect()
}

fn vrm0_light_color_attenuation(item: &Value) -> Option<MaterialLightColorAttenuation> {
    let attenuation = item
        .pointer("/floatProperties/_LightColorAttenuation")
        .or_else(|| item.pointer("/floatProperties/LightColorAttenuation"))
        .and_then(Value::as_f64)?;
    Some(MaterialLightColorAttenuation {
        attenuation: attenuation as f32,
        enabled: true,
        vrm1: false,
    })
}

fn vrm0_receive_shadow(document: &gltf::Document, item: &Value) -> Option<MaterialReceiveShadow> {
    let rate = item
        .pointer("/floatProperties/_ReceiveShadowRate")
        .or_else(|| item.pointer("/floatProperties/ReceiveShadowRate"))
        .and_then(Value::as_f64)?;
    let texture = item
        .pointer("/textureProperties/_ReceiveShadowTexture")
        .or_else(|| item.pointer("/textureProperties/ReceiveShadowTexture"))
        .and_then(Value::as_u64)
        .and_then(|index| texture_source_index(document, index as usize));
    Some(MaterialReceiveShadow {
        rate: rate as f32,
        enabled: true,
        vrm1: false,
        texture,
    })
}

fn material_normal_textures(document: &gltf::Document) -> Vec<Option<usize>> {
    let vrm0_props = document
        .extensions()
        .and_then(|extensions| extensions.get("VRM"))
        .and_then(|vrm| vrm.get("materialProperties"))
        .and_then(Value::as_array);
    document
        .materials()
        .map(|material| {
            if let Some(info) = material.normal_texture() {
                return Some(info.texture().source().index());
            }
            if let (Some(props), Some(name)) = (vrm0_props, material.name()) {
                for item in props {
                    let Some(item_name) = item.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    if !item_name.eq_ignore_ascii_case(name) {
                        continue;
                    }
                    if let Some(index) = vrm0_normal_texture(document, item) {
                        return Some(index);
                    }
                }
            }
            None
        })
        .collect()
}

fn vrm0_normal_texture(document: &gltf::Document, item: &Value) -> Option<usize> {
    let texture_index = item
        .pointer("/textureProperties/_BumpMap")
        .or_else(|| item.pointer("/textureProperties/BumpMap"))
        .and_then(Value::as_u64)? as usize;
    texture_source_index(document, texture_index)
}

fn material_normal_scales(document: &gltf::Document) -> Vec<f32> {
    let vrm0_props = document
        .extensions()
        .and_then(|extensions| extensions.get("VRM"))
        .and_then(|vrm| vrm.get("materialProperties"))
        .and_then(Value::as_array);
    document
        .materials()
        .map(|material| {
            if let Some(info) = material.normal_texture() {
                return info.scale();
            }
            if let (Some(props), Some(name)) = (vrm0_props, material.name()) {
                for item in props {
                    let Some(item_name) = item.get("name").and_then(Value::as_str) else {
                        continue;
                    };
                    if !item_name.eq_ignore_ascii_case(name) {
                        continue;
                    }
                    if vrm0_normal_texture(document, item).is_some() {
                        return vrm0_normal_scale(item).unwrap_or(1.0);
                    }
                }
            }
            1.0
        })
        .collect()
}

fn vrm0_normal_scale(item: &Value) -> Option<f32> {
    item.pointer("/floatProperties/_BumpScale")
        .or_else(|| item.pointer("/floatProperties/BumpScale"))
        .and_then(Value::as_f64)
        .map(|value| value as f32)
}

fn fitted_outline_width(width: MaterialOutlineWidth, fit_scale: f32) -> f32 {
    match width.mode {
        OutlineWidthMode::Unspecified => OUTLINE_WIDTH,
        OutlineWidthMode::None => 0.0,
        OutlineWidthMode::World => (width.factor * fit_scale).max(0.0),
        OutlineWidthMode::Screen => (width.factor * 0.08).max(0.0),
    }
}

pub const CAMERA_POS: [f32; 3] = [0.0, 0.12, 2.6];
pub const DEFAULT_FIRST_PERSON_OFFSET: [f32; 3] = [0.0, 0.06, 0.0];

pub fn camera_view_depth(position: Vec3) -> f32 {
    camera_view_depth_from(position, ViewCamera::third_person())
}

pub fn camera_view_depth_from(position: Vec3, camera: ViewCamera) -> f32 {
    let eye = Vec3::from_array(camera.eye);
    let target = Vec3::from_array(camera.target);
    let up = Vec3::from_array(camera.up);
    let view = Mat4::look_at_rh(eye, target, up);
    (-view.transform_point3(position).z).max(1e-5)
}

pub fn view_proj_matrix(width: u32, height: u32, camera: ViewCamera) -> Mat4 {
    let aspect = width as f32 / height.max(1) as f32;
    let near = if camera.is_third_person() { 0.1 } else { 0.01 };
    let fov: f32 = if camera.is_third_person() { 45.0 } else { 70.0 };
    let proj = Mat4::perspective_rh(fov.to_radians(), aspect, near, 20.0);
    let view = Mat4::look_at_rh(
        Vec3::from_array(camera.eye),
        Vec3::from_array(camera.target),
        Vec3::from_array(camera.up),
    );
    proj * view
}

pub fn view_camera(
    model: &ModelAsset,
    view: ViewMode,
    posed: &[Mat4],
    center: Vec3,
    scale: f32,
    rotation: Mat4,
) -> ViewCamera {
    if view != ViewMode::FirstPerson {
        return ViewCamera::third_person();
    }
    let Some(bone) = model.first_person.bone.or(model.head.head) else {
        return ViewCamera::third_person();
    };
    let Some(global) = posed.get(bone).copied() else {
        return ViewCamera::third_person();
    };
    let offset = Vec3::from_array(resolved_first_person_offset(model));
    let mut eye = global.transform_point3(offset);
    // VRM 0.x faces -Z in glTF. VRM 1.0 faces +Z.
    let local_forward = if model.first_person.vrm1 {
        Vec3::Z
    } else {
        Vec3::NEG_Z
    };
    let mut forward = global.transform_vector3(local_forward);
    let mut up = global.transform_vector3(Vec3::Y);
    eye = (eye - center) * scale;
    eye = rotation.transform_point3(eye);
    forward = rotation.transform_vector3(forward).normalize_or_zero();
    up = rotation.transform_vector3(up).normalize_or_zero();
    if forward.length_squared() < 1e-8 {
        forward = local_forward;
    }
    if up.length_squared() < 1e-8 || forward.dot(up).abs() > 0.999 {
        up = Vec3::Y;
    }
    // Look slightly downward so the remaining body stays inside the first-person view
    // after Auto hides the head.
    let target = eye + forward - up * 0.55;
    ViewCamera {
        eye: eye.to_array(),
        target: target.to_array(),
        up: up.to_array(),
    }
}

fn resolved_first_person_offset(model: &ModelAsset) -> [f32; 3] {
    if model.first_person.vrm1 {
        model.look_at.offset_from_head
    } else {
        model.first_person.offset
    }
}

fn vrm0_offset_to_gltf(offset: [f32; 3]) -> [f32; 3] {
    [offset[0], offset[1], -offset[2]]
}

pub fn outline_scaled_max_distance_scale(depth: f32, max_distance: f32, enabled: bool) -> f32 {
    if !enabled {
        return 1.0;
    }
    let depth = depth.max(1e-5);
    depth.min(max_distance.max(0.0)) / depth
}

fn scaled_outline_width(
    width: f32,
    mode: OutlineWidthMode,
    max_distance: MaterialOutlineScaledMaxDistance,
    position: Vec3,
    camera: ViewCamera,
) -> f32 {
    if mode != OutlineWidthMode::Screen {
        return width;
    }
    width
        * outline_scaled_max_distance_scale(
            camera_view_depth_from(position, camera),
            max_distance.distance,
            max_distance.enabled,
        )
}

fn posed_material_colors(model: &ModelAsset, native: &BTreeMap<String, f32>) -> Vec<[f32; 4]> {
    let mut colors = model.material_colors.clone();
    for group in &model.groups {
        let Some(weight) = group
            .names
            .iter()
            .find_map(|name| lookup_native(native, name))
        else {
            continue;
        };
        let weight = weight.clamp(0.0, 1.0);
        if weight <= 0.0 {
            continue;
        }
        for bind in &group.material_binds {
            let Some(slot) = colors.get_mut(bind.material_index) else {
                continue;
            };
            *slot = lerp_color(*slot, bind.target, weight);
        }
    }
    colors
}

fn posed_material_emissions(model: &ModelAsset, native: &BTreeMap<String, f32>) -> Vec<[f32; 3]> {
    let mut emissions = model.material_emissions.clone();
    for group in &model.groups {
        let Some(weight) = group
            .names
            .iter()
            .find_map(|name| lookup_native(native, name))
        else {
            continue;
        };
        let weight = weight.clamp(0.0, 1.0);
        if weight <= 0.0 {
            continue;
        }
        for bind in &group.emission_binds {
            let Some(slot) = emissions.get_mut(bind.material_index) else {
                continue;
            };
            *slot = lerp_emission(*slot, bind.target, weight);
        }
    }
    emissions
}

fn posed_material_shades(model: &ModelAsset, native: &BTreeMap<String, f32>) -> Vec<[f32; 3]> {
    let mut shades = model.material_shades.clone();
    for group in &model.groups {
        let Some(weight) = group
            .names
            .iter()
            .find_map(|name| lookup_native(native, name))
        else {
            continue;
        };
        let weight = weight.clamp(0.0, 1.0);
        if weight <= 0.0 {
            continue;
        }
        for bind in &group.shade_binds {
            let Some(slot) = shades.get_mut(bind.material_index) else {
                continue;
            };
            *slot = lerp_emission(*slot, bind.target, weight);
        }
    }
    shades
}

fn posed_material_rims(model: &ModelAsset, native: &BTreeMap<String, f32>) -> Vec<[f32; 3]> {
    let mut rims = model.material_rims.clone();
    for group in &model.groups {
        let Some(weight) = group
            .names
            .iter()
            .find_map(|name| lookup_native(native, name))
        else {
            continue;
        };
        let weight = weight.clamp(0.0, 1.0);
        if weight <= 0.0 {
            continue;
        }
        for bind in &group.rim_binds {
            let Some(slot) = rims.get_mut(bind.material_index) else {
                continue;
            };
            *slot = lerp_emission(*slot, bind.target, weight);
        }
    }
    rims
}

fn posed_material_matcaps(model: &ModelAsset, native: &BTreeMap<String, f32>) -> Vec<[f32; 3]> {
    let mut matcaps = model.material_matcaps.clone();
    for group in &model.groups {
        let Some(weight) = group
            .names
            .iter()
            .find_map(|name| lookup_native(native, name))
        else {
            continue;
        };
        let weight = weight.clamp(0.0, 1.0);
        if weight <= 0.0 {
            continue;
        }
        for bind in &group.matcap_binds {
            let Some(slot) = matcaps.get_mut(bind.material_index) else {
                continue;
            };
            *slot = lerp_emission(*slot, bind.target, weight);
        }
    }
    matcaps
}

fn posed_material_outlines(model: &ModelAsset, native: &BTreeMap<String, f32>) -> Vec<[f32; 3]> {
    let mut outlines = model.material_outlines.clone();
    for group in &model.groups {
        let Some(weight) = group
            .names
            .iter()
            .find_map(|name| lookup_native(native, name))
        else {
            continue;
        };
        let weight = weight.clamp(0.0, 1.0);
        if weight <= 0.0 {
            continue;
        }
        for bind in &group.outline_binds {
            let Some(slot) = outlines.get_mut(bind.material_index) else {
                continue;
            };
            *slot = lerp_emission(*slot, bind.target, weight);
        }
    }
    outlines
}

fn posed_material_outline_widths(
    model: &ModelAsset,
    native: &BTreeMap<String, f32>,
) -> Vec<MaterialOutlineWidth> {
    let mut widths = model.material_outline_widths.clone();
    for group in &model.groups {
        let Some(weight) = group
            .names
            .iter()
            .find_map(|name| lookup_native(native, name))
        else {
            continue;
        };
        let weight = weight.clamp(0.0, 1.0);
        if weight <= 0.0 {
            continue;
        }
        for bind in &group.outline_width_binds {
            let Some(slot) = widths.get_mut(bind.material_index) else {
                continue;
            };
            if slot.mode == OutlineWidthMode::Unspecified {
                slot.mode = OutlineWidthMode::World;
            }
            if slot.mode == OutlineWidthMode::None {
                continue;
            }
            let target = if slot.mode == OutlineWidthMode::Screen {
                bind.target
            } else {
                bind.target * 0.01
            };
            slot.factor += (target - slot.factor) * weight;
        }
    }
    widths
}

fn posed_material_outline_scaled_max_distances(
    model: &ModelAsset,
    native: &BTreeMap<String, f32>,
) -> Vec<MaterialOutlineScaledMaxDistance> {
    let mut distances = model.material_outline_scaled_max_distances.clone();
    for group in &model.groups {
        let Some(weight) = group
            .names
            .iter()
            .find_map(|name| lookup_native(native, name))
        else {
            continue;
        };
        let weight = weight.clamp(0.0, 1.0);
        if weight <= 0.0 {
            continue;
        }
        for bind in &group.outline_scaled_max_distance_binds {
            let Some(slot) = distances.get_mut(bind.material_index) else {
                continue;
            };
            if slot.vrm1 {
                continue;
            }
            if !slot.enabled {
                slot.enabled = true;
            }
            slot.distance += (bind.target - slot.distance) * weight;
        }
    }
    distances
}

fn posed_material_outline_color_modes(
    model: &ModelAsset,
    native: &BTreeMap<String, f32>,
) -> Vec<MaterialOutlineColorMode> {
    let mut modes = model.material_outline_color_modes.clone();
    for group in &model.groups {
        let Some(weight) = group
            .names
            .iter()
            .find_map(|name| lookup_native(native, name))
        else {
            continue;
        };
        let weight = weight.clamp(0.0, 1.0);
        if weight <= 0.0 {
            continue;
        }
        for bind in &group.outline_color_mode_binds {
            let Some(slot) = modes.get_mut(bind.material_index) else {
                continue;
            };
            if slot.vrm1 {
                continue;
            }
            if !slot.enabled {
                slot.enabled = true;
            }
            slot.value += (bind.target - slot.value) * weight;
            slot.mode = parse_outline_color_mode(slot.value);
        }
    }
    modes
}

fn posed_material_culls(model: &ModelAsset, native: &BTreeMap<String, f32>) -> Vec<MaterialCull> {
    let mut culls = model.material_culls.clone();
    for group in &model.groups {
        let Some(weight) = group
            .names
            .iter()
            .find_map(|name| lookup_native(native, name))
        else {
            continue;
        };
        let weight = weight.clamp(0.0, 1.0);
        if weight <= 0.0 {
            continue;
        }
        for bind in &group.cull_binds {
            let Some(slot) = culls.get_mut(bind.material_index) else {
                continue;
            };
            if slot.vrm1 {
                continue;
            }
            if !slot.enabled {
                slot.enabled = true;
            }
            slot.value += (bind.target - slot.value) * weight;
            slot.mode = parse_cull_mode(slot.value);
            slot.outline_mode = outline_cull_from_body(slot.mode);
        }
    }
    culls
}

fn posed_material_cutoffs(
    model: &ModelAsset,
    native: &BTreeMap<String, f32>,
    blends: &[MaterialBlend],
) -> Vec<MaterialCutoff> {
    let mut cutoffs = model.material_cutoffs.clone();
    for (index, cutoff) in cutoffs.iter_mut().enumerate() {
        let Some(blend) = blends.get(index) else {
            continue;
        };
        if cutoff.vrm1 || blend.vrm1 {
            continue;
        }
        cutoff.enabled = matches!(blend.mode, BlendMode::Cutout);
    }
    for group in &model.groups {
        let Some(weight) = group
            .names
            .iter()
            .find_map(|name| lookup_native(native, name))
        else {
            continue;
        };
        let weight = weight.clamp(0.0, 1.0);
        if weight <= 0.0 {
            continue;
        }
        for bind in &group.cutoff_binds {
            let Some(slot) = cutoffs.get_mut(bind.material_index) else {
                continue;
            };
            if slot.vrm1 {
                continue;
            }
            // UniVRM only clips Cutout / _ALPHATEST_ON materials.
            if !slot.enabled {
                continue;
            }
            slot.cutoff += (bind.target - slot.cutoff) * weight;
        }
    }
    cutoffs
}

fn posed_material_blends(model: &ModelAsset, native: &BTreeMap<String, f32>) -> Vec<MaterialBlend> {
    let mut blends = model.material_blends.clone();
    for group in &model.groups {
        let Some(weight) = group
            .names
            .iter()
            .find_map(|name| lookup_native(native, name))
        else {
            continue;
        };
        let weight = weight.clamp(0.0, 1.0);
        if weight <= 0.0 {
            continue;
        }
        for bind in &group.blend_binds {
            let Some(slot) = blends.get_mut(bind.material_index) else {
                continue;
            };
            if slot.vrm1 {
                continue;
            }
            slot.value += (bind.target - slot.value) * weight;
            *slot = material_blend_from_value(slot.value, false);
        }
    }
    blends
}

fn posed_material_outline_lighting_mixes(
    model: &ModelAsset,
    native: &BTreeMap<String, f32>,
) -> Vec<MaterialOutlineLightingMix> {
    let mut mixes = model.material_outline_lighting_mixes.clone();
    for group in &model.groups {
        let Some(weight) = group
            .names
            .iter()
            .find_map(|name| lookup_native(native, name))
        else {
            continue;
        };
        let weight = weight.clamp(0.0, 1.0);
        if weight <= 0.0 {
            continue;
        }
        for bind in &group.outline_lighting_mix_binds {
            let Some(slot) = mixes.get_mut(bind.material_index) else {
                continue;
            };
            if !slot.enabled {
                slot.enabled = true;
            }
            slot.mix += (bind.target - slot.mix) * weight;
        }
    }
    mixes
}

fn posed_material_gis(model: &ModelAsset, native: &BTreeMap<String, f32>) -> Vec<MaterialGi> {
    let mut gis = model.material_gis.clone();
    for group in &model.groups {
        let Some(weight) = group
            .names
            .iter()
            .find_map(|name| lookup_native(native, name))
        else {
            continue;
        };
        let weight = weight.clamp(0.0, 1.0);
        if weight <= 0.0 {
            continue;
        }
        for bind in &group.gi_binds {
            let Some(slot) = gis.get_mut(bind.material_index) else {
                continue;
            };
            if !slot.enabled {
                slot.enabled = true;
            }
            slot.equalization += (bind.target - slot.equalization) * weight;
        }
    }
    gis
}

fn posed_material_receive_shadows(
    model: &ModelAsset,
    native: &BTreeMap<String, f32>,
) -> Vec<MaterialReceiveShadow> {
    let mut shadows = model.material_receive_shadows.clone();
    for group in &model.groups {
        let Some(weight) = group
            .names
            .iter()
            .find_map(|name| lookup_native(native, name))
        else {
            continue;
        };
        let weight = weight.clamp(0.0, 1.0);
        if weight <= 0.0 {
            continue;
        }
        for bind in &group.receive_shadow_binds {
            let Some(slot) = shadows.get_mut(bind.material_index) else {
                continue;
            };
            if !slot.enabled {
                slot.enabled = true;
            }
            slot.rate += (bind.target - slot.rate) * weight;
        }
    }
    shadows
}

fn posed_material_light_color_attenuations(
    model: &ModelAsset,
    native: &BTreeMap<String, f32>,
) -> Vec<MaterialLightColorAttenuation> {
    let mut attenuations = model.material_light_color_attenuations.clone();
    for group in &model.groups {
        let Some(weight) = group
            .names
            .iter()
            .find_map(|name| lookup_native(native, name))
        else {
            continue;
        };
        let weight = weight.clamp(0.0, 1.0);
        if weight <= 0.0 {
            continue;
        }
        for bind in &group.light_color_attenuation_binds {
            let Some(slot) = attenuations.get_mut(bind.material_index) else {
                continue;
            };
            if slot.vrm1 {
                continue;
            }
            if !slot.enabled {
                slot.enabled = true;
            }
            slot.attenuation += (bind.target - slot.attenuation) * weight;
        }
    }
    attenuations
}

fn posed_material_normal_scales(model: &ModelAsset, native: &BTreeMap<String, f32>) -> Vec<f32> {
    let mut scales = model.material_normal_scales.clone();
    for group in &model.groups {
        let Some(weight) = group
            .names
            .iter()
            .find_map(|name| lookup_native(native, name))
        else {
            continue;
        };
        let weight = weight.clamp(0.0, 1.0);
        if weight <= 0.0 {
            continue;
        }
        for bind in &group.normal_scale_binds {
            let Some(slot) = scales.get_mut(bind.material_index) else {
                continue;
            };
            *slot += (bind.target - *slot) * weight;
        }
    }
    scales
}

fn posed_material_shadings(
    model: &ModelAsset,
    native: &BTreeMap<String, f32>,
) -> Vec<MaterialShading> {
    let mut shadings = model.material_shadings.clone();
    for group in &model.groups {
        let Some(weight) = group
            .names
            .iter()
            .find_map(|name| lookup_native(native, name))
        else {
            continue;
        };
        let weight = weight.clamp(0.0, 1.0);
        if weight <= 0.0 {
            continue;
        }
        for bind in &group.shading_binds {
            let Some(slot) = shadings.get_mut(bind.material_index) else {
                continue;
            };
            if !slot.enabled {
                slot.enabled = true;
                slot.vrm0 = true;
            }
            if let Some(shift) = bind.shift {
                slot.shift += (shift - slot.shift) * weight;
            }
            if let Some(toony) = bind.toony {
                slot.toony += (toony - slot.toony) * weight;
            }
        }
    }
    shadings
}

fn posed_material_rim_shapes(
    model: &ModelAsset,
    native: &BTreeMap<String, f32>,
) -> Vec<MaterialRimShape> {
    let mut shapes = model.material_rim_shapes.clone();
    for group in &model.groups {
        let Some(weight) = group
            .names
            .iter()
            .find_map(|name| lookup_native(native, name))
        else {
            continue;
        };
        let weight = weight.clamp(0.0, 1.0);
        if weight <= 0.0 {
            continue;
        }
        for bind in &group.rim_shape_binds {
            let Some(slot) = shapes.get_mut(bind.material_index) else {
                continue;
            };
            if (bind.fresnel.is_some() || bind.lift.is_some()) && !slot.enabled {
                slot.enabled = true;
            }
            if let Some(fresnel) = bind.fresnel {
                slot.fresnel += (fresnel - slot.fresnel) * weight;
            }
            if let Some(lift) = bind.lift {
                slot.lift += (lift - slot.lift) * weight;
            }
            if let Some(lighting_mix) = bind.lighting_mix {
                if !slot.lighting_mix_enabled {
                    slot.lighting_mix_enabled = true;
                }
                slot.lighting_mix += (lighting_mix - slot.lighting_mix) * weight;
            }
        }
    }
    shapes
}

fn lerp_color(from: [f32; 4], to: [f32; 4], weight: f32) -> [f32; 4] {
    [
        from[0] + (to[0] - from[0]) * weight,
        from[1] + (to[1] - from[1]) * weight,
        from[2] + (to[2] - from[2]) * weight,
        from[3] + (to[3] - from[3]) * weight,
    ]
}

fn lerp_emission(from: [f32; 3], to: [f32; 3], weight: f32) -> [f32; 3] {
    [
        from[0] + (to[0] - from[0]) * weight,
        from[1] + (to[1] - from[1]) * weight,
        from[2] + (to[2] - from[2]) * weight,
    ]
}

fn posed_material_uvs(
    model: &ModelAsset,
    native: &BTreeMap<String, f32>,
) -> Vec<([f32; 2], [f32; 2])> {
    let mut xforms = vec![([1.0, 1.0], [0.0, 0.0]); model.material_colors.len()];
    for group in &model.groups {
        let Some(weight) = group
            .names
            .iter()
            .find_map(|name| lookup_native(native, name))
        else {
            continue;
        };
        let weight = weight.clamp(0.0, 1.0);
        if weight <= 0.0 {
            continue;
        }
        for bind in &group.uv_binds {
            let Some(slot) = xforms.get_mut(bind.material_index) else {
                continue;
            };
            let scale = [
                1.0 + (bind.scale[0] - 1.0) * weight,
                1.0 + (bind.scale[1] - 1.0) * weight,
            ];
            let offset = [bind.offset[0] * weight, bind.offset[1] * weight];
            slot.0 = [slot.0[0] * scale[0], slot.0[1] * scale[1]];
            slot.1 = [
                slot.1[0] * scale[0] + offset[0],
                slot.1[1] * scale[1] + offset[1],
            ];
        }
    }
    xforms
}

fn vrm0_material_binds(document: &gltf::Document, group: &Value) -> Vec<MaterialColorBind> {
    let Some(items) = group.get("materialValues").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut binds = Vec::new();
    for item in items {
        let Some(property) = item.get("propertyName").and_then(Value::as_str) else {
            continue;
        };
        if !is_base_color_property(property) {
            continue;
        }
        let Some(name) = item.get("materialName").and_then(Value::as_str) else {
            continue;
        };
        let Some(material_index) = material_index_by_name(document, name) else {
            continue;
        };
        let Some(target) = color_from_value(item.get("targetValue")) else {
            continue;
        };
        binds.push(MaterialColorBind {
            material_index,
            target,
        });
    }
    binds
}

fn vrm0_emission_binds(document: &gltf::Document, group: &Value) -> Vec<MaterialEmissionBind> {
    let Some(items) = group.get("materialValues").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut binds = Vec::new();
    for item in items {
        let Some(property) = item.get("propertyName").and_then(Value::as_str) else {
            continue;
        };
        if !is_emission_property(property) {
            continue;
        }
        let Some(name) = item.get("materialName").and_then(Value::as_str) else {
            continue;
        };
        let Some(material_index) = material_index_by_name(document, name) else {
            continue;
        };
        let Some(target) = emission_from_value(item.get("targetValue")) else {
            continue;
        };
        binds.push(MaterialEmissionBind {
            material_index,
            target,
        });
    }
    binds
}

fn vrm1_material_binds(expression: &Value) -> Vec<MaterialColorBind> {
    let Some(items) = expression
        .get("materialColorBinds")
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };
    let mut binds = Vec::new();
    for item in items {
        let kind = item.get("type").and_then(Value::as_str).unwrap_or("color");
        if !kind.eq_ignore_ascii_case("color") {
            continue;
        }
        let Some(material_index) = item.get("material").and_then(Value::as_u64) else {
            continue;
        };
        let Some(target) = color_from_value(item.get("targetValue")) else {
            continue;
        };
        binds.push(MaterialColorBind {
            material_index: material_index as usize,
            target,
        });
    }
    binds
}

fn vrm1_emission_binds(expression: &Value) -> Vec<MaterialEmissionBind> {
    let Some(items) = expression
        .get("materialColorBinds")
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };
    let mut binds = Vec::new();
    for item in items {
        let kind = item.get("type").and_then(Value::as_str).unwrap_or("color");
        if !kind.eq_ignore_ascii_case("emissionColor") {
            continue;
        }
        let Some(material_index) = item.get("material").and_then(Value::as_u64) else {
            continue;
        };
        let Some(target) = emission_from_value(item.get("targetValue")) else {
            continue;
        };
        binds.push(MaterialEmissionBind {
            material_index: material_index as usize,
            target,
        });
    }
    binds
}

fn vrm0_shade_binds(document: &gltf::Document, group: &Value) -> Vec<MaterialShadeBind> {
    let Some(items) = group.get("materialValues").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut binds = Vec::new();
    for item in items {
        let Some(property) = item.get("propertyName").and_then(Value::as_str) else {
            continue;
        };
        if !is_shade_property(property) {
            continue;
        }
        let Some(name) = item.get("materialName").and_then(Value::as_str) else {
            continue;
        };
        let Some(material_index) = material_index_by_name(document, name) else {
            continue;
        };
        let Some(target) = emission_from_value(item.get("targetValue")) else {
            continue;
        };
        binds.push(MaterialShadeBind {
            material_index,
            target,
        });
    }
    binds
}

fn vrm1_shade_binds(expression: &Value) -> Vec<MaterialShadeBind> {
    let Some(items) = expression
        .get("materialColorBinds")
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };
    let mut binds = Vec::new();
    for item in items {
        let kind = item.get("type").and_then(Value::as_str).unwrap_or("color");
        if !kind.eq_ignore_ascii_case("shadeColor") {
            continue;
        }
        let Some(material_index) = item.get("material").and_then(Value::as_u64) else {
            continue;
        };
        let Some(target) = emission_from_value(item.get("targetValue")) else {
            continue;
        };
        binds.push(MaterialShadeBind {
            material_index: material_index as usize,
            target,
        });
    }
    binds
}

fn vrm0_rim_binds(document: &gltf::Document, group: &Value) -> Vec<MaterialRimBind> {
    let Some(items) = group.get("materialValues").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut binds = Vec::new();
    for item in items {
        let Some(property) = item.get("propertyName").and_then(Value::as_str) else {
            continue;
        };
        if !is_rim_property(property) {
            continue;
        }
        let Some(name) = item.get("materialName").and_then(Value::as_str) else {
            continue;
        };
        let Some(material_index) = material_index_by_name(document, name) else {
            continue;
        };
        let Some(target) = emission_from_value(item.get("targetValue")) else {
            continue;
        };
        binds.push(MaterialRimBind {
            material_index,
            target,
        });
    }
    binds
}

fn vrm1_rim_binds(expression: &Value) -> Vec<MaterialRimBind> {
    let Some(items) = expression
        .get("materialColorBinds")
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };
    let mut binds = Vec::new();
    for item in items {
        let kind = item.get("type").and_then(Value::as_str).unwrap_or("color");
        if !kind.eq_ignore_ascii_case("rimColor") {
            continue;
        }
        let Some(material_index) = item.get("material").and_then(Value::as_u64) else {
            continue;
        };
        let Some(target) = emission_from_value(item.get("targetValue")) else {
            continue;
        };
        binds.push(MaterialRimBind {
            material_index: material_index as usize,
            target,
        });
    }
    binds
}

fn vrm0_matcap_binds(document: &gltf::Document, group: &Value) -> Vec<MaterialMatcapBind> {
    let Some(items) = group.get("materialValues").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut binds = Vec::new();
    for item in items {
        let Some(property) = item.get("propertyName").and_then(Value::as_str) else {
            continue;
        };
        if !is_matcap_property(property) {
            continue;
        }
        let Some(name) = item.get("materialName").and_then(Value::as_str) else {
            continue;
        };
        let Some(material_index) = material_index_by_name(document, name) else {
            continue;
        };
        let Some(target) = emission_from_value(item.get("targetValue")) else {
            continue;
        };
        binds.push(MaterialMatcapBind {
            material_index,
            target,
        });
    }
    binds
}

fn vrm1_matcap_binds(expression: &Value) -> Vec<MaterialMatcapBind> {
    let Some(items) = expression
        .get("materialColorBinds")
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };
    let mut binds = Vec::new();
    for item in items {
        let kind = item.get("type").and_then(Value::as_str).unwrap_or("color");
        if !kind.eq_ignore_ascii_case("matcapColor") {
            continue;
        }
        let Some(material_index) = item.get("material").and_then(Value::as_u64) else {
            continue;
        };
        let Some(target) = emission_from_value(item.get("targetValue")) else {
            continue;
        };
        binds.push(MaterialMatcapBind {
            material_index: material_index as usize,
            target,
        });
    }
    binds
}

fn vrm0_outline_binds(document: &gltf::Document, group: &Value) -> Vec<MaterialOutlineBind> {
    let Some(items) = group.get("materialValues").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut binds = Vec::new();
    for item in items {
        let Some(property) = item.get("propertyName").and_then(Value::as_str) else {
            continue;
        };
        if !is_outline_property(property) {
            continue;
        }
        let Some(name) = item.get("materialName").and_then(Value::as_str) else {
            continue;
        };
        let Some(material_index) = material_index_by_name(document, name) else {
            continue;
        };
        let Some(target) = emission_from_value(item.get("targetValue")) else {
            continue;
        };
        binds.push(MaterialOutlineBind {
            material_index,
            target,
        });
    }
    binds
}

fn vrm0_outline_width_binds(
    document: &gltf::Document,
    group: &Value,
) -> Vec<MaterialOutlineWidthBind> {
    let Some(items) = group.get("materialValues").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut binds = Vec::new();
    for item in items {
        let Some(property) = item.get("propertyName").and_then(Value::as_str) else {
            continue;
        };
        if !is_outline_width_property(property) {
            continue;
        }
        let Some(name) = item.get("materialName").and_then(Value::as_str) else {
            continue;
        };
        let Some(material_index) = material_index_by_name(document, name) else {
            continue;
        };
        let Some(raw) = scalar_from_value(item.get("targetValue")) else {
            continue;
        };
        binds.push(MaterialOutlineWidthBind {
            material_index,
            target: raw,
        });
    }
    binds
}

fn vrm0_outline_scaled_max_distance_binds(
    document: &gltf::Document,
    group: &Value,
) -> Vec<MaterialOutlineScaledMaxDistanceBind> {
    let Some(items) = group.get("materialValues").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut binds = Vec::new();
    for item in items {
        let Some(property) = item.get("propertyName").and_then(Value::as_str) else {
            continue;
        };
        if !is_outline_scaled_max_distance_property(property) {
            continue;
        }
        let Some(name) = item.get("materialName").and_then(Value::as_str) else {
            continue;
        };
        let Some(material_index) = material_index_by_name(document, name) else {
            continue;
        };
        let Some(raw) = scalar_from_value(item.get("targetValue")) else {
            continue;
        };
        binds.push(MaterialOutlineScaledMaxDistanceBind {
            material_index,
            target: raw.max(0.0),
        });
    }
    binds
}

fn is_outline_scaled_max_distance_property(name: &str) -> bool {
    matches!(
        name,
        "_OutlineScaledMaxDistance"
            | "OutlineScaledMaxDistance"
            | "outlineScaledMaxDistance"
            | "outlineScaledMaxDistanceFactor"
    )
}

fn vrm0_outline_color_mode_binds(
    document: &gltf::Document,
    group: &Value,
) -> Vec<MaterialOutlineColorModeBind> {
    let Some(items) = group.get("materialValues").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut binds = Vec::new();
    for item in items {
        let Some(property) = item.get("propertyName").and_then(Value::as_str) else {
            continue;
        };
        if !is_outline_color_mode_property(property) {
            continue;
        }
        let Some(name) = item.get("materialName").and_then(Value::as_str) else {
            continue;
        };
        let Some(material_index) = material_index_by_name(document, name) else {
            continue;
        };
        let Some(raw) = scalar_from_value(item.get("targetValue")) else {
            continue;
        };
        binds.push(MaterialOutlineColorModeBind {
            material_index,
            target: raw,
        });
    }
    binds
}

fn is_outline_color_mode_property(name: &str) -> bool {
    matches!(
        name,
        "_OutlineColorMode" | "OutlineColorMode" | "outlineColorMode" | "_OutlineColorModeFactor"
    )
}

fn vrm0_cull_binds(document: &gltf::Document, group: &Value) -> Vec<MaterialCullBind> {
    let Some(items) = group.get("materialValues").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut binds = Vec::new();
    for item in items {
        let Some(property) = item.get("propertyName").and_then(Value::as_str) else {
            continue;
        };
        if !is_cull_property(property) {
            continue;
        }
        let Some(name) = item.get("materialName").and_then(Value::as_str) else {
            continue;
        };
        let Some(material_index) = material_index_by_name(document, name) else {
            continue;
        };
        let Some(raw) = scalar_from_value(item.get("targetValue")) else {
            continue;
        };
        binds.push(MaterialCullBind {
            material_index,
            target: raw,
        });
    }
    binds
}

fn is_cull_property(name: &str) -> bool {
    matches!(
        name,
        "_CullMode" | "CullMode" | "cullMode" | "_CullModeFactor"
    )
}

fn vrm0_cutoff_binds(document: &gltf::Document, group: &Value) -> Vec<MaterialCutoffBind> {
    let Some(items) = group.get("materialValues").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut binds = Vec::new();
    for item in items {
        let Some(property) = item.get("propertyName").and_then(Value::as_str) else {
            continue;
        };
        if !is_cutoff_property(property) {
            continue;
        }
        let Some(name) = item.get("materialName").and_then(Value::as_str) else {
            continue;
        };
        let Some(material_index) = material_index_by_name(document, name) else {
            continue;
        };
        let Some(raw) = scalar_from_value(item.get("targetValue")) else {
            continue;
        };
        binds.push(MaterialCutoffBind {
            material_index,
            target: raw,
        });
    }
    binds
}

fn is_cutoff_property(name: &str) -> bool {
    matches!(name, "_Cutoff" | "Cutoff" | "cutoff" | "_CutoffFactor")
}

fn vrm0_blend_binds(document: &gltf::Document, group: &Value) -> Vec<MaterialBlendBind> {
    let Some(items) = group.get("materialValues").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut binds = Vec::new();
    for item in items {
        let Some(property) = item.get("propertyName").and_then(Value::as_str) else {
            continue;
        };
        if !is_blend_property(property) {
            continue;
        }
        let Some(name) = item.get("materialName").and_then(Value::as_str) else {
            continue;
        };
        let Some(material_index) = material_index_by_name(document, name) else {
            continue;
        };
        let Some(raw) = scalar_from_value(item.get("targetValue")) else {
            continue;
        };
        binds.push(MaterialBlendBind {
            material_index,
            target: raw,
        });
    }
    binds
}

fn is_blend_property(name: &str) -> bool {
    matches!(
        name,
        "_BlendMode" | "BlendMode" | "blendMode" | "_BlendModeFactor"
    )
}

fn vrm0_outline_lighting_mix_binds(
    document: &gltf::Document,
    group: &Value,
) -> Vec<MaterialOutlineLightingMixBind> {
    let Some(items) = group.get("materialValues").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut binds = Vec::new();
    for item in items {
        let Some(property) = item.get("propertyName").and_then(Value::as_str) else {
            continue;
        };
        if !is_outline_lighting_mix_property(property) {
            continue;
        }
        let Some(name) = item.get("materialName").and_then(Value::as_str) else {
            continue;
        };
        let Some(material_index) = material_index_by_name(document, name) else {
            continue;
        };
        let Some(raw) = scalar_from_value(item.get("targetValue")) else {
            continue;
        };
        binds.push(MaterialOutlineLightingMixBind {
            material_index,
            target: raw,
        });
    }
    binds
}

fn is_outline_lighting_mix_property(name: &str) -> bool {
    matches!(
        name,
        "_OutlineLightingMix"
            | "OutlineLightingMix"
            | "outlineLightingMixFactor"
            | "_OutlineLightingMixFactor"
    )
}

fn vrm0_gi_binds(document: &gltf::Document, group: &Value) -> Vec<MaterialGiBind> {
    let Some(items) = group.get("materialValues").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut binds = Vec::new();
    for item in items {
        let Some(property) = item.get("propertyName").and_then(Value::as_str) else {
            continue;
        };
        if !is_gi_property(property) {
            continue;
        }
        let Some(name) = item.get("materialName").and_then(Value::as_str) else {
            continue;
        };
        let Some(material_index) = material_index_by_name(document, name) else {
            continue;
        };
        let Some(raw) = scalar_from_value(item.get("targetValue")) else {
            continue;
        };
        let target = if is_vrm0_gi_intensity_property(property) {
            convert_vrm0_gi_equalization(raw)
        } else {
            raw.clamp(0.0, 1.0)
        };
        binds.push(MaterialGiBind {
            material_index,
            target,
        });
    }
    binds
}

fn is_gi_property(name: &str) -> bool {
    is_vrm0_gi_intensity_property(name)
        || matches!(
            name,
            "giEqualizationFactor" | "_GiEqualization" | "GiEqualization"
        )
}

fn is_vrm0_gi_intensity_property(name: &str) -> bool {
    matches!(name, "_IndirectLightIntensity" | "IndirectLightIntensity")
}

fn vrm0_light_color_attenuation_binds(
    document: &gltf::Document,
    group: &Value,
) -> Vec<MaterialLightColorAttenuationBind> {
    let Some(items) = group.get("materialValues").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut binds = Vec::new();
    for item in items {
        let Some(property) = item.get("propertyName").and_then(Value::as_str) else {
            continue;
        };
        if !matches!(
            property,
            "_LightColorAttenuation" | "LightColorAttenuation" | "lightColorAttenuation"
        ) {
            continue;
        }
        let Some(name) = item.get("materialName").and_then(Value::as_str) else {
            continue;
        };
        let Some(material_index) = material_index_by_name(document, name) else {
            continue;
        };
        let Some(raw) = scalar_from_value(item.get("targetValue")) else {
            continue;
        };
        binds.push(MaterialLightColorAttenuationBind {
            material_index,
            target: raw.clamp(0.0, 1.0),
        });
    }
    binds
}

fn vrm0_receive_shadow_binds(
    document: &gltf::Document,
    group: &Value,
) -> Vec<MaterialReceiveShadowBind> {
    let Some(items) = group.get("materialValues").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut binds = Vec::new();
    for item in items {
        let Some(property) = item.get("propertyName").and_then(Value::as_str) else {
            continue;
        };
        if !matches!(
            property,
            "_ReceiveShadowRate" | "ReceiveShadowRate" | "receiveShadowRate"
        ) {
            continue;
        }
        let Some(name) = item.get("materialName").and_then(Value::as_str) else {
            continue;
        };
        let Some(material_index) = material_index_by_name(document, name) else {
            continue;
        };
        let Some(raw) = scalar_from_value(item.get("targetValue")) else {
            continue;
        };
        binds.push(MaterialReceiveShadowBind {
            material_index,
            target: raw.clamp(0.0, 1.0),
        });
    }
    binds
}

fn vrm0_normal_scale_binds(
    document: &gltf::Document,
    group: &Value,
) -> Vec<MaterialNormalScaleBind> {
    let Some(items) = group.get("materialValues").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut binds = Vec::new();
    for item in items {
        let Some(property) = item.get("propertyName").and_then(Value::as_str) else {
            continue;
        };
        if !matches!(property, "_BumpScale" | "BumpScale") {
            continue;
        }
        let Some(name) = item.get("materialName").and_then(Value::as_str) else {
            continue;
        };
        let Some(material_index) = material_index_by_name(document, name) else {
            continue;
        };
        let Some(raw) = scalar_from_value(item.get("targetValue")) else {
            continue;
        };
        binds.push(MaterialNormalScaleBind {
            material_index,
            target: raw,
        });
    }
    binds
}

fn vrm0_shading_binds(document: &gltf::Document, group: &Value) -> Vec<MaterialShadingBind> {
    let Some(items) = group.get("materialValues").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut binds: Vec<MaterialShadingBind> = Vec::new();
    for item in items {
        let Some(property) = item.get("propertyName").and_then(Value::as_str) else {
            continue;
        };
        let is_shift = is_shade_shift_property(property);
        let is_toony = is_shade_toony_property(property);
        if !is_shift && !is_toony {
            continue;
        }
        let Some(name) = item.get("materialName").and_then(Value::as_str) else {
            continue;
        };
        let Some(material_index) = material_index_by_name(document, name) else {
            continue;
        };
        let Some(raw) = scalar_from_value(item.get("targetValue")) else {
            continue;
        };
        if let Some(existing) = binds
            .iter_mut()
            .find(|bind| bind.material_index == material_index)
        {
            if is_shift {
                existing.shift = Some(raw);
            } else {
                existing.toony = Some(raw);
            }
            continue;
        }
        binds.push(MaterialShadingBind {
            material_index,
            shift: is_shift.then_some(raw),
            toony: is_toony.then_some(raw),
        });
    }
    binds
}

fn vrm0_rim_shape_binds(document: &gltf::Document, group: &Value) -> Vec<MaterialRimShapeBind> {
    let Some(items) = group.get("materialValues").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut binds: Vec<MaterialRimShapeBind> = Vec::new();
    for item in items {
        let Some(property) = item.get("propertyName").and_then(Value::as_str) else {
            continue;
        };
        let is_fresnel = is_rim_fresnel_property(property);
        let is_lift = is_rim_lift_property(property);
        let is_lighting_mix = is_rim_lighting_mix_property(property);
        if !is_fresnel && !is_lift && !is_lighting_mix {
            continue;
        }
        let Some(name) = item.get("materialName").and_then(Value::as_str) else {
            continue;
        };
        let Some(material_index) = material_index_by_name(document, name) else {
            continue;
        };
        let Some(raw) = scalar_from_value(item.get("targetValue")) else {
            continue;
        };
        if let Some(existing) = binds
            .iter_mut()
            .find(|bind| bind.material_index == material_index)
        {
            if is_fresnel {
                existing.fresnel = Some(raw);
            } else if is_lift {
                existing.lift = Some(raw);
            } else {
                existing.lighting_mix = Some(raw);
            }
            continue;
        }
        binds.push(MaterialRimShapeBind {
            material_index,
            fresnel: is_fresnel.then_some(raw),
            lift: is_lift.then_some(raw),
            lighting_mix: is_lighting_mix.then_some(raw),
        });
    }
    binds
}

fn is_rim_fresnel_property(name: &str) -> bool {
    matches!(
        name,
        "_RimFresnelPower"
            | "RimFresnelPower"
            | "parametricRimFresnelPowerFactor"
            | "_RimFresnelPowerFactor"
    )
}

fn is_rim_lift_property(name: &str) -> bool {
    matches!(
        name,
        "_RimLift" | "RimLift" | "parametricRimLiftFactor" | "_RimLiftFactor"
    )
}

fn is_rim_lighting_mix_property(name: &str) -> bool {
    matches!(
        name,
        "_RimLightingMix" | "RimLightingMix" | "rimLightingMixFactor" | "_RimLightingMixFactor"
    )
}

fn is_shade_shift_property(name: &str) -> bool {
    matches!(
        name,
        "_ShadeShift" | "ShadeShift" | "shadingShiftFactor" | "_ShadingShiftFactor"
    )
}

fn is_shade_toony_property(name: &str) -> bool {
    matches!(
        name,
        "_ShadeToony" | "ShadeToony" | "shadingToonyFactor" | "_ShadingToonyFactor"
    )
}

fn vrm1_outline_binds(expression: &Value) -> Vec<MaterialOutlineBind> {
    let Some(items) = expression
        .get("materialColorBinds")
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };
    let mut binds = Vec::new();
    for item in items {
        let kind = item.get("type").and_then(Value::as_str).unwrap_or("color");
        if !kind.eq_ignore_ascii_case("outlineColor") {
            continue;
        }
        let Some(material_index) = item.get("material").and_then(Value::as_u64) else {
            continue;
        };
        let Some(target) = emission_from_value(item.get("targetValue")) else {
            continue;
        };
        binds.push(MaterialOutlineBind {
            material_index: material_index as usize,
            target,
        });
    }
    binds
}

fn vrm0_uv_binds(document: &gltf::Document, group: &Value) -> Vec<MaterialUvBind> {
    let Some(items) = group.get("materialValues").and_then(Value::as_array) else {
        return Vec::new();
    };
    let mut binds = Vec::new();
    for item in items {
        let Some(property) = item.get("propertyName").and_then(Value::as_str) else {
            continue;
        };
        if !is_uv_transform_property(property) {
            continue;
        }
        let Some(name) = item.get("materialName").and_then(Value::as_str) else {
            continue;
        };
        let Some(material_index) = material_index_by_name(document, name) else {
            continue;
        };
        let Some((scale, offset)) = uv_from_st(item.get("targetValue")) else {
            continue;
        };
        binds.push(MaterialUvBind {
            material_index,
            scale,
            offset,
        });
    }
    binds
}

fn vrm1_uv_binds(expression: &Value) -> Vec<MaterialUvBind> {
    let Some(items) = expression
        .get("textureTransformBinds")
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };
    let mut binds = Vec::new();
    for item in items {
        let Some(material_index) = item.get("material").and_then(Value::as_u64) else {
            continue;
        };
        let scale = vec2_from_value(item.get("scale")).unwrap_or([1.0, 1.0]);
        let offset = vec2_from_value(item.get("offset")).unwrap_or([0.0, 0.0]);
        binds.push(MaterialUvBind {
            material_index: material_index as usize,
            scale,
            offset,
        });
    }
    binds
}

fn is_base_color_property(name: &str) -> bool {
    matches!(
        name,
        "_Color" | "Color" | "_BaseColor" | "baseColor" | "_BaseColorFactor"
    )
}

fn is_emission_property(name: &str) -> bool {
    matches!(
        name,
        "_EmissionColor" | "EmissionColor" | "_Emission" | "emissiveFactor" | "_EmissiveColor"
    )
}

fn is_shade_property(name: &str) -> bool {
    matches!(
        name,
        "_ShadeColor" | "ShadeColor" | "shadeColorFactor" | "_ShadeColorFactor"
    )
}

fn is_rim_property(name: &str) -> bool {
    matches!(
        name,
        "_RimColor" | "RimColor" | "parametricRimColorFactor" | "_RimColorFactor"
    )
}

fn is_matcap_property(name: &str) -> bool {
    matches!(
        name,
        "_MatCapColor" | "MatCapColor" | "matcapFactor" | "_MatCapFactor" | "_SphereAdd"
    )
}

fn is_outline_property(name: &str) -> bool {
    matches!(
        name,
        "_OutlineColor" | "OutlineColor" | "outlineColorFactor" | "_OutlineColorFactor"
    )
}

fn is_outline_width_property(name: &str) -> bool {
    matches!(
        name,
        "_OutlineWidth" | "OutlineWidth" | "outlineWidthFactor" | "_OutlineWidthFactor"
    )
}

fn scalar_from_value(value: Option<&Value>) -> Option<f32> {
    let value = value?;
    if let Some(number) = value.as_f64() {
        return Some(number as f32);
    }
    value
        .as_array()
        .and_then(|items| items.first())
        .and_then(Value::as_f64)
        .map(|number| number as f32)
}

fn is_uv_transform_property(name: &str) -> bool {
    matches!(
        name,
        "_MainTex_ST" | "MainTex_ST" | "_BaseMap_ST" | "_BaseColorMap_ST"
    )
}

fn uv_from_st(value: Option<&Value>) -> Option<([f32; 2], [f32; 2])> {
    let items = value?.as_array()?;
    if items.len() < 4 {
        return None;
    }
    let scale = [
        items[0].as_f64().unwrap_or(1.0) as f32,
        items[1].as_f64().unwrap_or(1.0) as f32,
    ];
    let offset = [
        items[2].as_f64().unwrap_or(0.0) as f32,
        items[3].as_f64().unwrap_or(0.0) as f32,
    ];
    // VRM 0.x `_MainTex_ST` is Unity UV space (origin at the bottom-left).
    // This renderer samples glTF TEXCOORD_0, whose origin is the top-left.
    Some((scale, [offset[0], 1.0 - scale[1] - offset[1]]))
}

fn vec2_from_value(value: Option<&Value>) -> Option<[f32; 2]> {
    let items = value?.as_array()?;
    if items.len() < 2 {
        return None;
    }
    Some([
        items[0].as_f64().unwrap_or(0.0) as f32,
        items[1].as_f64().unwrap_or(0.0) as f32,
    ])
}

fn material_index_by_name(document: &gltf::Document, name: &str) -> Option<usize> {
    document.materials().find_map(|material| {
        material
            .name()
            .filter(|item| item.eq_ignore_ascii_case(name))
            .and_then(|_| material.index())
    })
}

fn emission_from_value(value: Option<&Value>) -> Option<[f32; 3]> {
    let color = color_from_value(value)?;
    Some([color[0], color[1], color[2]])
}

fn color_from_value(value: Option<&Value>) -> Option<[f32; 4]> {
    let items = value?.as_array()?;
    if items.len() < 3 {
        return None;
    }
    Some([
        items[0].as_f64().unwrap_or(1.0) as f32,
        items[1].as_f64().unwrap_or(1.0) as f32,
        items[2].as_f64().unwrap_or(1.0) as f32,
        items.get(3).and_then(Value::as_f64).unwrap_or(1.0) as f32,
    ])
}

fn parse_override(value: Option<&Value>) -> ExpressionOverride {
    match value.and_then(Value::as_str).unwrap_or("none") {
        name if name.eq_ignore_ascii_case("block") => ExpressionOverride::Block,
        name if name.eq_ignore_ascii_case("blend") => ExpressionOverride::Blend,
        _ => ExpressionOverride::None,
    }
}

fn apply_expression_controls(
    model: &ModelAsset,
    native: &BTreeMap<String, f32>,
) -> BTreeMap<String, f32> {
    let mut controlled = native.clone();
    let outputs = model
        .groups
        .iter()
        .map(|group| group_output(group, native))
        .collect::<Vec<_>>();
    for (index, group) in model.groups.iter().enumerate() {
        let output = outputs[index];
        let keys = controlled.keys().cloned().collect::<Vec<_>>();
        for key in keys {
            if group_matches_name(group, &key) {
                controlled.insert(key, output);
            }
        }
    }
    apply_override_target(model, &outputs, &mut controlled, ExpressionTarget::Blink);
    apply_override_target(model, &outputs, &mut controlled, ExpressionTarget::LookAt);
    apply_override_target(model, &outputs, &mut controlled, ExpressionTarget::Mouth);
    controlled
}

fn group_output(group: &BlendGroup, native: &BTreeMap<String, f32>) -> f32 {
    let value = group
        .names
        .iter()
        .find_map(|name| lookup_native(native, name))
        .unwrap_or(0.0)
        .clamp(0.0, 1.0);
    if group.is_binary {
        if value > 0.5 {
            1.0
        } else {
            0.0
        }
    } else {
        value
    }
}

fn group_matches_name(group: &BlendGroup, name: &str) -> bool {
    group
        .names
        .iter()
        .any(|item| item.eq_ignore_ascii_case(name))
        || vrm_aliases(name).iter().any(|alias| {
            group
                .names
                .iter()
                .any(|item| item.eq_ignore_ascii_case(alias))
        })
}

#[derive(Clone, Copy)]
enum ExpressionTarget {
    Blink,
    LookAt,
    Mouth,
}

fn apply_override_target(
    model: &ModelAsset,
    outputs: &[f32],
    native: &mut BTreeMap<String, f32>,
    target: ExpressionTarget,
) {
    let factor = override_factor(model, outputs, target);
    if factor >= 1.0 {
        return;
    }
    let keys = native.keys().cloned().collect::<Vec<_>>();
    for key in keys {
        if !is_target_name(&key, target) {
            continue;
        }
        let binary = model
            .groups
            .iter()
            .any(|group| group.is_binary && group_matches_name(group, &key));
        let value = native.get(&key).copied().unwrap_or(0.0);
        let next = if binary { 0.0 } else { value * factor };
        native.insert(key, next);
    }
}

fn override_factor(model: &ModelAsset, outputs: &[f32], target: ExpressionTarget) -> f32 {
    let mut blocked = false;
    let mut blend = 0.0;
    for (index, group) in model.groups.iter().enumerate() {
        if group_is_target(group, target) {
            continue;
        }
        let output = outputs.get(index).copied().unwrap_or(0.0);
        if output <= 0.0 {
            continue;
        }
        match group_override(group, target) {
            ExpressionOverride::Block => blocked = true,
            ExpressionOverride::Blend => blend += output,
            ExpressionOverride::None => {}
        }
    }
    if blocked {
        0.0
    } else {
        (1.0 - blend).clamp(0.0, 1.0)
    }
}

fn group_override(group: &BlendGroup, target: ExpressionTarget) -> ExpressionOverride {
    match target {
        ExpressionTarget::Blink => group.override_blink,
        ExpressionTarget::LookAt => group.override_look_at,
        ExpressionTarget::Mouth => group.override_mouth,
    }
}

fn group_is_target(group: &BlendGroup, target: ExpressionTarget) -> bool {
    group.names.iter().any(|name| is_target_name(name, target))
}

fn is_target_name(name: &str, target: ExpressionTarget) -> bool {
    let lower = name.to_ascii_lowercase();
    match target {
        ExpressionTarget::Blink => matches!(
            lower.as_str(),
            "blink" | "blink_l" | "blink_r" | "blinkleft" | "blinkright"
        ),
        ExpressionTarget::LookAt => matches!(
            lower.as_str(),
            "lookleft"
                | "lookright"
                | "lookup"
                | "lookdown"
                | "look_left"
                | "look_right"
                | "look_up"
                | "look_down"
                | "lookx"
                | "looky"
        ),
        ExpressionTarget::Mouth => matches!(
            lower.as_str(),
            "a" | "i" | "u" | "e" | "o" | "aa" | "ih" | "ou" | "ee" | "oh"
        ),
    }
}

fn morph_weights(
    model: &ModelAsset,
    native: &BTreeMap<String, f32>,
) -> BTreeMap<usize, Vec<(usize, f32)>> {
    let mut weights: BTreeMap<usize, Vec<(usize, f32)>> = BTreeMap::new();
    for (prim_index, primitive) in model.primitives.iter().enumerate() {
        for (morph_index, morph) in primitive.morphs.iter().enumerate() {
            if let Some(value) = lookup_native(native, &morph.name) {
                weights
                    .entry(prim_index)
                    .or_default()
                    .push((morph_index, value));
            }
        }
    }
    for group in &model.groups {
        let Some(value) = group
            .names
            .iter()
            .find_map(|name| lookup_native(native, name))
        else {
            continue;
        };
        for bind in &group.binds {
            for (prim_index, primitive) in model.primitives.iter().enumerate() {
                if primitive.mesh_index != bind.mesh_index {
                    continue;
                }
                if primitive
                    .morphs
                    .get(bind.morph_index)
                    .is_some_and(|morph| lookup_native(native, &morph.name).is_some())
                {
                    continue;
                }
                weights
                    .entry(prim_index)
                    .or_default()
                    .push((bind.morph_index, value * bind.weight));
            }
        }
    }
    weights
}

fn lookup_native(native: &BTreeMap<String, f32>, name: &str) -> Option<f32> {
    lookup_exact(native, name).or_else(|| {
        vrm_aliases(name)
            .iter()
            .find_map(|alias| lookup_exact(native, alias))
    })
}

fn lookup_exact(native: &BTreeMap<String, f32>, name: &str) -> Option<f32> {
    native.get(name).copied().or_else(|| {
        native
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| *value)
    })
}

fn vrm_aliases(name: &str) -> &'static [&'static str] {
    const GROUPS: &[&[&str]] = &[
        &["A", "aa", "a"],
        &["I", "ih", "i"],
        &["U", "ou", "u"],
        &["E", "ee", "e"],
        &["O", "oh", "o"],
        &["Blink", "blink"],
        &["Blink_L", "blinkLeft", "blink_l"],
        &["Blink_R", "blinkRight", "blink_r"],
        &["happy", "joy", "Joy"],
        &["sad", "sorrow", "Sorrow"],
        &["angry", "Angry"],
        &["surprised", "Surprised"],
        &["relaxed", "fun", "Fun"],
        &["neutral", "Neutral"],
        &["LookLeft", "lookLeft", "LOOKLEFT", "look_left", "lookleft"],
        &[
            "LookRight",
            "lookRight",
            "LOOKRIGHT",
            "look_right",
            "lookright",
        ],
        &["LookUp", "lookUp", "LOOKUP", "look_up", "lookup"],
        &["LookDown", "lookDown", "LOOKDOWN", "look_down", "lookdown"],
        &["LookX"],
        &["LookY"],
    ];
    GROUPS
        .iter()
        .find(|group| group.iter().any(|alias| alias.eq_ignore_ascii_case(name)))
        .copied()
        .unwrap_or(&[])
}

fn expand_look_native(native: &BTreeMap<String, f32>, model: &ModelAsset) -> BTreeMap<String, f32> {
    let mut expanded = native.clone();
    let gaze_x = lookup_native(native, "LookX")
        .unwrap_or_else(|| {
            lookup_native(native, "LookRight").unwrap_or(0.0)
                - lookup_native(native, "LookLeft").unwrap_or(0.0)
        })
        .clamp(-1.0, 1.0);
    let gaze_y = lookup_native(native, "LookY")
        .unwrap_or_else(|| {
            lookup_native(native, "LookDown").unwrap_or(0.0)
                - lookup_native(native, "LookUp").unwrap_or(0.0)
        })
        .clamp(-1.0, 1.0);
    expanded.entry("LookX".into()).or_insert(gaze_x);
    expanded.entry("LookY".into()).or_insert(gaze_y);
    if matches!(resolved_look_at_type(model), LookAtType::Bone) {
        return expanded;
    }
    let maps = resolved_look_range_maps(model);
    let overwrite_x = lookup_native(native, "LookX").is_some();
    let overwrite_y = lookup_native(native, "LookY").is_some();
    write_look_weight(
        &mut expanded,
        "LookLeft",
        if gaze_x < 0.0 {
            map_look_range(gaze_x * LOOK_INPUT_MAX_DEGREES, maps.1)
        } else {
            0.0
        },
        overwrite_x,
    );
    write_look_weight(
        &mut expanded,
        "LookRight",
        if gaze_x > 0.0 {
            map_look_range(gaze_x * LOOK_INPUT_MAX_DEGREES, maps.1)
        } else {
            0.0
        },
        overwrite_x,
    );
    write_look_weight(
        &mut expanded,
        "LookUp",
        if gaze_y < 0.0 {
            map_look_range(gaze_y * LOOK_INPUT_MAX_DEGREES, maps.3)
        } else {
            0.0
        },
        overwrite_y,
    );
    write_look_weight(
        &mut expanded,
        "LookDown",
        if gaze_y > 0.0 {
            map_look_range(gaze_y * LOOK_INPUT_MAX_DEGREES, maps.2)
        } else {
            0.0
        },
        overwrite_y,
    );
    expanded
}

fn write_look_weight(native: &mut BTreeMap<String, f32>, name: &str, weight: f32, overwrite: bool) {
    if overwrite {
        let aliases = vrm_aliases(name);
        let keys: Vec<String> = native
            .keys()
            .filter(|key| {
                key.eq_ignore_ascii_case(name)
                    || aliases.iter().any(|alias| key.eq_ignore_ascii_case(alias))
            })
            .cloned()
            .collect();
        if keys.is_empty() {
            native.insert(name.to_string(), weight);
        } else {
            for key in keys {
                native.insert(key, weight);
            }
        }
        return;
    }
    if lookup_native(native, name).is_none() {
        native.insert(name.to_string(), weight);
    }
}

fn has_look_groups(model: &ModelAsset) -> bool {
    model.groups.iter().any(|group| {
        group.names.iter().any(|name| {
            matches!(
                name.to_ascii_lowercase().as_str(),
                "lookleft"
                    | "lookright"
                    | "lookup"
                    | "lookdown"
                    | "look_left"
                    | "look_right"
                    | "look_up"
                    | "look_down"
            )
        })
    })
}

fn eye_origin(
    rig: &LookAtRig,
    node_index: usize,
    origins: &BTreeMap<usize, [f32; 3]>,
) -> Option<Vec3> {
    let eye = if rig.left_eye_nodes.contains(&node_index) {
        rig.left_eye_nodes.first().copied()
    } else if rig.right_eye_nodes.contains(&node_index) {
        rig.right_eye_nodes.first().copied()
    } else {
        None
    }?;
    origins
        .get(&eye)
        .copied()
        .or_else(|| rig.origins.get(&eye).copied())
        .map(Vec3::from_array)
}

fn look_at_rig(document: &gltf::Document) -> LookAtRig {
    let mut rig = LookAtRig::default();
    let Some(extensions) = document.extensions() else {
        return rig;
    };
    if let Some(vrm) = extensions.get("VRM") {
        collect_vrm0_eyes(document, vrm, &mut rig);
        collect_vrm0_look_at(vrm, &mut rig);
    }
    if let Some(vrm) = extensions.get("VRMC_vrm") {
        collect_vrm1_eyes(document, vrm, &mut rig);
        collect_vrm1_look_at(vrm, &mut rig);
    }
    rig
}

pub fn parse_look_at_type(value: &str) -> LookAtType {
    match value {
        "bone" | "Bone" => LookAtType::Bone,
        "expression" | "Expression" | "BlendShape" | "blendShape" => LookAtType::Expression,
        _ => LookAtType::Unspecified,
    }
}

pub fn map_look_range(value_deg: f32, map: LookAtRangeMap) -> f32 {
    let abs = value_deg.abs();
    if abs <= f32::EPSILON {
        return 0.0;
    }
    if map.input_max <= 0.0 {
        return sample_look_curve(map.curve, 1.0) * map.output_scale;
    }
    let t = (abs.min(map.input_max) / map.input_max).clamp(0.0, 1.0);
    sample_look_curve(map.curve, t) * map.output_scale
}

fn sample_look_curve(curve: [f32; 8], t: f32) -> f32 {
    let t0 = curve[0];
    let v0 = curve[1];
    let out0 = curve[3];
    let t1 = curve[4];
    let v1 = curve[5];
    let in1 = curve[6];
    if (t1 - t0).abs() <= f32::EPSILON {
        return v0;
    }
    if t <= t0 {
        return v0;
    }
    if t >= t1 {
        return v1;
    }
    let dt = t1 - t0;
    let u = ((t - t0) / dt).clamp(0.0, 1.0);
    let m0 = out0 * dt;
    let m1 = in1 * dt;
    let u2 = u * u;
    let u3 = u2 * u;
    (2.0 * u3 - 3.0 * u2 + 1.0) * v0
        + (u3 - 2.0 * u2 + u) * m0
        + (-2.0 * u3 + 3.0 * u2) * v1
        + (u3 - u2) * m1
}

fn resolved_look_at_type(model: &ModelAsset) -> LookAtType {
    match model.look_at.kind {
        LookAtType::Unspecified => {
            if has_look_groups(model) {
                LookAtType::Expression
            } else {
                LookAtType::Bone
            }
        }
        declared => declared,
    }
}

fn resolved_look_range_maps(
    model: &ModelAsset,
) -> (
    LookAtRangeMap,
    LookAtRangeMap,
    LookAtRangeMap,
    LookAtRangeMap,
) {
    if model.look_at.maps_declared {
        return (
            model.look_at.horizontal_inner,
            model.look_at.horizontal_outer,
            model.look_at.vertical_down,
            model.look_at.vertical_up,
        );
    }
    let default = if matches!(resolved_look_at_type(model), LookAtType::Expression) {
        LookAtRangeMap::expression_default()
    } else {
        LookAtRangeMap::bone_default()
    };
    (default, default, default, default)
}

fn eye_side(rig: &LookAtRig, node_index: usize) -> Option<bool> {
    if rig.left_eye_nodes.contains(&node_index) {
        Some(true)
    } else if rig.right_eye_nodes.contains(&node_index) {
        Some(false)
    } else {
        None
    }
}

fn eye_look_rotation(
    left: bool,
    gaze_x: f32,
    gaze_y: f32,
    maps: (
        LookAtRangeMap,
        LookAtRangeMap,
        LookAtRangeMap,
        LookAtRangeMap,
    ),
) -> Mat4 {
    let yaw_deg = gaze_x * LOOK_INPUT_MAX_DEGREES;
    let pitch_deg = gaze_y * LOOK_INPUT_MAX_DEGREES;
    let horizontal = if gaze_x >= 0.0 {
        if left {
            maps.0
        } else {
            maps.1
        }
    } else if left {
        maps.1
    } else {
        maps.0
    };
    let yaw = gaze_x.signum() * map_look_range(yaw_deg, horizontal);
    let vertical = if gaze_y >= 0.0 { maps.2 } else { maps.3 };
    let pitch = gaze_y.signum() * map_look_range(pitch_deg, vertical);
    Mat4::from_rotation_y(yaw.to_radians()) * Mat4::from_rotation_x(pitch.to_radians())
}

fn collect_vrm0_look_at(vrm: &Value, rig: &mut LookAtRig) {
    // VRM 1.0 leftover firstPerson look-at keys are ignored by collect_vrm1_look_at.
    let Some(first_person) = vrm.get("firstPerson") else {
        return;
    };
    if let Some(kind) = first_person.get("lookAtTypeName").and_then(Value::as_str) {
        rig.kind = parse_look_at_type(kind);
    }
    let defaults = match rig.kind {
        LookAtType::Expression => LookAtRangeMap::expression_default(),
        _ => LookAtRangeMap::bone_default(),
    };
    let inner = parse_vrm0_degree_map(first_person.get("lookAtHorizontalInner"), defaults);
    let outer = parse_vrm0_degree_map(first_person.get("lookAtHorizontalOuter"), defaults);
    let down = parse_vrm0_degree_map(first_person.get("lookAtVerticalDown"), defaults);
    let up = parse_vrm0_degree_map(first_person.get("lookAtVerticalUp"), defaults);
    if first_person.get("lookAtHorizontalInner").is_some()
        || first_person.get("lookAtHorizontalOuter").is_some()
        || first_person.get("lookAtVerticalDown").is_some()
        || first_person.get("lookAtVerticalUp").is_some()
    {
        rig.maps_declared = true;
        rig.horizontal_inner = inner;
        rig.horizontal_outer = outer;
        rig.vertical_down = down;
        rig.vertical_up = up;
    }
    if let Some(offset) = first_person.get("firstPersonBoneOffset") {
        rig.offset_from_head =
            vrm0_offset_to_gltf(vec3_from_value(offset).unwrap_or(rig.offset_from_head));
        rig.offset_declared = true;
    }
}

fn collect_vrm1_look_at(vrm: &Value, rig: &mut LookAtRig) {
    rig.vrm1 = true;
    let Some(look_at) = vrm.get("lookAt") else {
        return;
    };
    if let Some(kind) = look_at.get("type").and_then(Value::as_str) {
        rig.kind = parse_look_at_type(kind);
    }
    let defaults = match rig.kind {
        LookAtType::Expression => LookAtRangeMap::expression_default(),
        _ => LookAtRangeMap::bone_default(),
    };
    let inner = parse_vrm1_range_map(look_at.get("rangeMapHorizontalInner"), defaults);
    let outer = parse_vrm1_range_map(look_at.get("rangeMapHorizontalOuter"), defaults);
    let down = parse_vrm1_range_map(look_at.get("rangeMapVerticalDown"), defaults);
    let up = parse_vrm1_range_map(look_at.get("rangeMapVerticalUp"), defaults);
    if look_at.get("rangeMapHorizontalInner").is_some()
        || look_at.get("rangeMapHorizontalOuter").is_some()
        || look_at.get("rangeMapVerticalDown").is_some()
        || look_at.get("rangeMapVerticalUp").is_some()
    {
        rig.maps_declared = true;
        rig.horizontal_inner = inner;
        rig.horizontal_outer = outer;
        rig.vertical_down = down;
        rig.vertical_up = up;
    }
    if let Some(offset) = look_at.get("offsetFromHeadBone") {
        rig.offset_from_head = vec3_from_value(offset).unwrap_or(rig.offset_from_head);
        rig.offset_declared = true;
    }
}

fn parse_vrm0_degree_map(value: Option<&Value>, default: LookAtRangeMap) -> LookAtRangeMap {
    let Some(value) = value else {
        return default;
    };
    let mut map = default;
    if let Some(input) = value.get("xRange").and_then(Value::as_f64) {
        map.input_max = input as f32;
    }
    if let Some(output) = value.get("yRange").and_then(Value::as_f64) {
        map.output_scale = output as f32;
    }
    if let Some(curve) = value.get("curve").and_then(Value::as_array) {
        map.curve = curve_from_value(curve);
    }
    map
}

fn parse_vrm1_range_map(value: Option<&Value>, default: LookAtRangeMap) -> LookAtRangeMap {
    let Some(value) = value else {
        return default;
    };
    let mut map = default;
    if let Some(input) = value.get("inputMaxValue").and_then(Value::as_f64) {
        map.input_max = input as f32;
    }
    if let Some(output) = value.get("outputScale").and_then(Value::as_f64) {
        map.output_scale = output as f32;
    }
    map
}

fn curve_from_value(items: &[Value]) -> [f32; 8] {
    let mut curve = LINEAR_LOOK_CURVE;
    if items.len() >= 8 {
        for (index, item) in items.iter().take(8).enumerate() {
            curve[index] = item.as_f64().unwrap_or(curve[index] as f64) as f32;
        }
    }
    curve
}

fn vec3_from_value(value: &Value) -> Option<[f32; 3]> {
    if let Some(items) = value.as_array() {
        if items.len() >= 3 {
            return Some([
                items[0].as_f64().unwrap_or(0.0) as f32,
                items[1].as_f64().unwrap_or(0.0) as f32,
                items[2].as_f64().unwrap_or(0.0) as f32,
            ]);
        }
    }
    Some([
        value.get("x").and_then(Value::as_f64).unwrap_or(0.0) as f32,
        value.get("y").and_then(Value::as_f64).unwrap_or(0.0) as f32,
        value.get("z").and_then(Value::as_f64).unwrap_or(0.0) as f32,
    ])
}

fn collect_vrm0_eyes(document: &gltf::Document, vrm: &Value, rig: &mut LookAtRig) {
    let Some(bones) = vrm
        .pointer("/humanoid/humanBones")
        .and_then(Value::as_array)
    else {
        return;
    };
    for bone in bones {
        let Some(name) = bone.get("bone").and_then(Value::as_str) else {
            continue;
        };
        let Some(node) = bone.get("node").and_then(Value::as_u64) else {
            continue;
        };
        assign_eye_nodes(document, rig, name, node as usize);
    }
}

fn collect_vrm1_eyes(document: &gltf::Document, vrm: &Value, rig: &mut LookAtRig) {
    for (name, key) in [("leftEye", "leftEye"), ("rightEye", "rightEye")] {
        if let Some(node) = vrm
            .pointer(&format!("/humanoid/humanBones/{key}/node"))
            .and_then(Value::as_u64)
        {
            assign_eye_nodes(document, rig, name, node as usize);
        }
    }
}

fn assign_eye_nodes(document: &gltf::Document, rig: &mut LookAtRig, name: &str, node: usize) {
    let nodes = descendant_nodes(document, node);
    if name.eq_ignore_ascii_case("leftEye") {
        rig.left_eye_nodes = nodes;
    } else if name.eq_ignore_ascii_case("rightEye") {
        rig.right_eye_nodes = nodes;
    }
}

fn descendant_nodes(document: &gltf::Document, root: usize) -> Vec<usize> {
    let mut nodes = vec![root];
    let mut index = 0;
    while index < nodes.len() {
        let current = nodes[index];
        if let Some(node) = document.nodes().find(|item| item.index() == current) {
            for child in node.children() {
                nodes.push(child.index());
            }
        }
        index += 1;
    }
    nodes
}

fn fit_transform(model: &ModelAsset) -> (Vec3, f32) {
    let rest = posed_globals(&model.nodes, &HeadRig::default(), [0.0, 0.0, 0.0]);
    let mut min = Vec3::splat(f32::MAX);
    let mut max = Vec3::splat(f32::MIN);
    for primitive in &model.primitives {
        for (index, position) in primitive.positions.iter().enumerate() {
            let (point, _, _) = pose_vertex(
                model,
                primitive,
                index,
                Vec3::from_array(*position),
                Vec3::Z,
                [1.0, 0.0, 0.0, 1.0],
                &rest,
            );
            min = min.min(point);
            max = max.max(point);
        }
    }
    let center = (min + max) * 0.5;
    let extent = (max - min).max_element().max(0.001);
    (center, 1.6 / extent)
}

fn collect_nodes(document: &gltf::Document) -> Vec<NodePose> {
    let mut nodes = document
        .nodes()
        .map(|node| NodePose {
            parent: None,
            children: Vec::new(),
            local: Mat4::from_cols_array_2d(&node.transform().matrix()),
        })
        .collect::<Vec<_>>();
    for node in document.nodes() {
        for child in node.children() {
            if let Some(slot) = nodes.get_mut(child.index()) {
                slot.parent = Some(node.index());
            }
            if let Some(slot) = nodes.get_mut(node.index()) {
                slot.children.push(child.index());
            }
        }
    }
    nodes
}

fn load_skins(document: &gltf::Document, buffers: &[gltf::buffer::Data]) -> Vec<SkinAsset> {
    document
        .skins()
        .map(|skin| {
            let joints = skin.joints().map(|node| node.index()).collect::<Vec<_>>();
            let reader = skin.reader(|buffer| Some(&buffers[buffer.index()]));
            let inverse_bind = reader
                .read_inverse_bind_matrices()
                .map(|iter| {
                    iter.map(|matrix| Mat4::from_cols_array_2d(&matrix))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_else(|| vec![Mat4::IDENTITY; joints.len()]);
            SkinAsset {
                joints,
                inverse_bind,
            }
        })
        .collect()
}

fn posed_globals(nodes: &[NodePose], head: &HeadRig, angles: [f32; 3]) -> Vec<Mat4> {
    let mut globals = vec![Mat4::IDENTITY; nodes.len()];
    let mut roots = nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| node.parent.is_none())
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    if roots.is_empty() {
        roots = (0..nodes.len()).collect();
    }
    for root in roots {
        pose_node(nodes, head, angles, root, Mat4::IDENTITY, &mut globals);
    }
    globals
}

fn pose_node(
    nodes: &[NodePose],
    head: &HeadRig,
    angles: [f32; 3],
    index: usize,
    parent: Mat4,
    globals: &mut [Mat4],
) {
    let Some(node) = nodes.get(index) else {
        return;
    };
    let local = node.local * head_local_rotation(head, index, angles);
    let world = parent * local;
    if let Some(slot) = globals.get_mut(index) {
        *slot = world;
    }
    for child in &node.children {
        pose_node(nodes, head, angles, *child, world, globals);
    }
}

fn head_local_rotation(head: &HeadRig, index: usize, angles: [f32; 3]) -> Mat4 {
    let [yaw, pitch, roll] = angles;
    let (share_yaw, share_pitch, share_roll) =
        if head.head == Some(index) && head.neck == Some(index) {
            (yaw, pitch, roll)
        } else if head.head == Some(index) {
            if head.neck.is_some() {
                (yaw * 0.65, pitch * 0.65, roll * 0.65)
            } else {
                (yaw, pitch, roll)
            }
        } else if head.neck == Some(index) {
            if head.head.is_some() {
                (yaw * 0.35, pitch * 0.35, roll * 0.35)
            } else {
                (yaw, pitch, roll)
            }
        } else {
            return Mat4::IDENTITY;
        };
    Mat4::from_rotation_z(share_roll.to_radians())
        * Mat4::from_rotation_x(share_pitch.to_radians() * 0.7)
        * Mat4::from_rotation_y(share_yaw.to_radians() * 0.7)
}

fn node_origins(globals: &[Mat4]) -> BTreeMap<usize, [f32; 3]> {
    globals
        .iter()
        .enumerate()
        .map(|(index, matrix)| (index, matrix.transform_point3(Vec3::ZERO).to_array()))
        .collect()
}

fn pose_vertex(
    model: &ModelAsset,
    primitive: &MeshPrimitive,
    index: usize,
    position: Vec3,
    normal: Vec3,
    tangent: [f32; 4],
    globals: &[Mat4],
) -> (Vec3, Vec3, [f32; 4]) {
    if let Some(skin_weights) = &primitive.skin {
        if let Some(skin) = model.skins.get(skin_weights.skin_index) {
            if let (Some(joints), Some(weights)) = (
                skin_weights.joints.get(index),
                skin_weights.weights.get(index),
            ) {
                return skin_vertex(skin, joints, weights, position, normal, tangent, globals);
            }
        }
    }
    let world = globals
        .get(primitive.node_index)
        .copied()
        .unwrap_or(Mat4::IDENTITY);
    (
        world.transform_point3(position),
        world.transform_vector3(normal).normalize_or_zero(),
        transform_tangent(world, tangent),
    )
}

fn skin_vertex(
    skin: &SkinAsset,
    joints: &[u16; 4],
    weights: &[f32; 4],
    position: Vec3,
    normal: Vec3,
    tangent: [f32; 4],
    globals: &[Mat4],
) -> (Vec3, Vec3, [f32; 4]) {
    let mut skinned_pos = Vec3::ZERO;
    let mut skinned_normal = Vec3::ZERO;
    let mut skinned_tangent = Vec3::ZERO;
    let mut total = 0.0;
    for slot in 0..4 {
        let weight = weights[slot];
        if weight <= 0.0 {
            continue;
        }
        let joint = joints[slot] as usize;
        let Some(node) = skin.joints.get(joint).copied() else {
            continue;
        };
        let inverse = skin
            .inverse_bind
            .get(joint)
            .copied()
            .unwrap_or(Mat4::IDENTITY);
        let matrix = globals.get(node).copied().unwrap_or(Mat4::IDENTITY) * inverse;
        skinned_pos += matrix.transform_point3(position) * weight;
        skinned_normal += matrix.transform_vector3(normal) * weight;
        skinned_tangent +=
            matrix.transform_vector3(Vec3::new(tangent[0], tangent[1], tangent[2])) * weight;
        total += weight;
    }
    if total <= 0.0 {
        return (position, normal.normalize_or_zero(), tangent);
    }
    (
        skinned_pos,
        skinned_normal.normalize_or_zero(),
        [
            skinned_tangent.normalize_or_zero().x,
            skinned_tangent.normalize_or_zero().y,
            skinned_tangent.normalize_or_zero().z,
            tangent[3],
        ],
    )
}

fn transform_tangent(matrix: Mat4, tangent: [f32; 4]) -> [f32; 4] {
    let xyz = matrix
        .transform_vector3(Vec3::new(tangent[0], tangent[1], tangent[2]))
        .normalize_or_zero();
    [xyz.x, xyz.y, xyz.z, tangent[3]]
}

fn compute_tangents(
    positions: &[[f32; 3]],
    normals: &[[f32; 3]],
    uvs: &[[f32; 2]],
    indices: &[u32],
) -> Vec<[f32; 4]> {
    let mut tan1 = vec![Vec3::ZERO; positions.len()];
    let mut tan2 = vec![Vec3::ZERO; positions.len()];
    for triangle in indices.chunks_exact(3) {
        let i0 = triangle[0] as usize;
        let i1 = triangle[1] as usize;
        let i2 = triangle[2] as usize;
        if i0 >= positions.len() || i1 >= positions.len() || i2 >= positions.len() {
            continue;
        }
        let p0 = Vec3::from_array(positions[i0]);
        let p1 = Vec3::from_array(positions[i1]);
        let p2 = Vec3::from_array(positions[i2]);
        let w0 = Vec2::from_array(*uvs.get(i0).unwrap_or(&[0.0, 0.0]));
        let w1 = Vec2::from_array(*uvs.get(i1).unwrap_or(&[0.0, 0.0]));
        let w2 = Vec2::from_array(*uvs.get(i2).unwrap_or(&[0.0, 0.0]));
        let edge1 = p1 - p0;
        let edge2 = p2 - p0;
        let duv1 = w1 - w0;
        let duv2 = w2 - w0;
        let denom = duv1.x * duv2.y - duv2.x * duv1.y;
        if denom.abs() < 1e-8 {
            continue;
        }
        let r = 1.0 / denom;
        let sdir = (edge1 * duv2.y - edge2 * duv1.y) * r;
        let tdir = (edge2 * duv1.x - edge1 * duv2.x) * r;
        tan1[i0] += sdir;
        tan1[i1] += sdir;
        tan1[i2] += sdir;
        tan2[i0] += tdir;
        tan2[i1] += tdir;
        tan2[i2] += tdir;
    }
    (0..positions.len())
        .map(|index| {
            let normal = Vec3::from_array(*normals.get(index).unwrap_or(&[0.0, 0.0, 1.0]))
                .normalize_or_zero();
            let mut tangent = tan1[index];
            tangent = (tangent - normal * normal.dot(tangent)).normalize_or_zero();
            if tangent.length_squared() < 1e-8 {
                tangent = normal.any_orthonormal_vector();
            }
            let handedness = if normal.cross(tangent).dot(tan2[index]) < 0.0 {
                -1.0
            } else {
                1.0
            };
            [tangent.x, tangent.y, tangent.z, handedness]
        })
        .collect()
}

fn head_rig(document: &gltf::Document) -> HeadRig {
    let mut rig = HeadRig::default();
    let Some(extensions) = document.extensions() else {
        return rig;
    };
    if let Some(vrm) = extensions.get("VRM") {
        collect_vrm0_head(vrm, &mut rig);
    }
    if let Some(vrm) = extensions.get("VRMC_vrm") {
        collect_vrm1_head(vrm, &mut rig);
    }
    rig
}

fn collect_vrm0_head(vrm: &Value, rig: &mut HeadRig) {
    let Some(bones) = vrm
        .pointer("/humanoid/humanBones")
        .and_then(Value::as_array)
    else {
        return;
    };
    for bone in bones {
        let Some(name) = bone.get("bone").and_then(Value::as_str) else {
            continue;
        };
        let Some(node) = bone.get("node").and_then(Value::as_u64) else {
            continue;
        };
        assign_head_node(rig, name, node as usize);
    }
}

fn collect_vrm1_head(vrm: &Value, rig: &mut HeadRig) {
    for key in ["head", "neck"] {
        if let Some(node) = vrm
            .pointer(&format!("/humanoid/humanBones/{key}/node"))
            .and_then(Value::as_u64)
        {
            assign_head_node(rig, key, node as usize);
        }
    }
}

fn assign_head_node(rig: &mut HeadRig, name: &str, node: usize) {
    if name.eq_ignore_ascii_case("head") {
        rig.head = Some(node);
    } else if name.eq_ignore_ascii_case("neck") {
        rig.neck = Some(node);
    }
}

pub fn parse_first_person_flag(value: &str) -> FirstPersonFlag {
    match value {
        "Both" | "both" => FirstPersonFlag::Both,
        "ThirdPersonOnly" | "thirdPersonOnly" => FirstPersonFlag::ThirdPersonOnly,
        "FirstPersonOnly" | "firstPersonOnly" => FirstPersonFlag::FirstPersonOnly,
        _ => FirstPersonFlag::Auto,
    }
}

pub fn first_person_mesh_drawn(flag: FirstPersonFlag, view: ViewMode) -> bool {
    match view {
        ViewMode::ThirdPerson => flag != FirstPersonFlag::FirstPersonOnly,
        ViewMode::FirstPerson => flag != FirstPersonFlag::ThirdPersonOnly,
    }
}

pub fn first_person_flag(model: &ModelAsset, primitive: &MeshPrimitive) -> FirstPersonFlag {
    if model.first_person.vrm1 {
        model
            .first_person
            .flags_by_node
            .get(&primitive.node_index)
            .copied()
            .unwrap_or(FirstPersonFlag::Auto)
    } else {
        model
            .first_person
            .flags_by_mesh
            .get(&primitive.mesh_index)
            .copied()
            .unwrap_or(FirstPersonFlag::Auto)
    }
}

fn first_person_rig(
    document: &gltf::Document,
    head: &HeadRig,
    look_at: &LookAtRig,
) -> FirstPersonRig {
    let mut rig = FirstPersonRig {
        bone: head.head,
        ..FirstPersonRig::default()
    };
    let Some(extensions) = document.extensions() else {
        return rig;
    };
    if let Some(vrm) = extensions.get("VRMC_vrm") {
        rig.vrm1 = true;
        // VRM 1.0 stores the first-person / look-at origin on lookAt.offsetFromHeadBone.
        // Leftover VRM 0.x firstPersonBoneOffset keys are ignored.
        rig.offset = look_at.offset_from_head;
        rig.offset_declared = look_at.offset_declared;
        if let Some(first_person) = vrm.get("firstPerson") {
            rig.declared = true;
            collect_vrm1_first_person(first_person, &mut rig);
        }
        return rig;
    }
    if let Some(vrm) = extensions.get("VRM") {
        if let Some(first_person) = vrm.get("firstPerson") {
            if first_person.get("meshAnnotations").is_some()
                || first_person.get("firstPersonBone").is_some()
                || first_person.get("firstPersonBoneOffset").is_some()
            {
                rig.declared = true;
            }
            if let Some(bone) = first_person.get("firstPersonBone").and_then(Value::as_i64) {
                if bone >= 0 {
                    rig.bone = Some(bone as usize);
                }
            }
            if let Some(offset) = first_person.get("firstPersonBoneOffset") {
                rig.offset = vrm0_offset_to_gltf(vec3_from_value(offset).unwrap_or(rig.offset));
                rig.offset_declared = true;
            }
            collect_vrm0_first_person(first_person, &mut rig);
        }
    }
    rig
}

fn collect_vrm0_first_person(first_person: &Value, rig: &mut FirstPersonRig) {
    let Some(annotations) = first_person
        .get("meshAnnotations")
        .and_then(Value::as_array)
    else {
        return;
    };
    for item in annotations {
        let Some(mesh) = item.get("mesh").and_then(Value::as_i64) else {
            continue;
        };
        if mesh < 0 {
            continue;
        }
        let flag = item
            .get("firstPersonFlag")
            .and_then(Value::as_str)
            .map(parse_first_person_flag)
            .unwrap_or(FirstPersonFlag::Auto);
        rig.flags_by_mesh.insert(mesh as usize, flag);
    }
}

fn collect_vrm1_first_person(first_person: &Value, rig: &mut FirstPersonRig) {
    let Some(annotations) = first_person
        .get("meshAnnotations")
        .and_then(Value::as_array)
    else {
        return;
    };
    for item in annotations {
        let Some(node) = item.get("node").and_then(Value::as_u64) else {
            continue;
        };
        // VRM 1.0 uses `type`. Leftover VRM 0.x `firstPersonFlag` keys are ignored.
        let flag = item
            .get("type")
            .and_then(Value::as_str)
            .map(parse_first_person_flag)
            .unwrap_or(FirstPersonFlag::Auto);
        rig.flags_by_node.insert(node as usize, flag);
    }
}

fn first_person_indices(
    model: &ModelAsset,
    primitive: &MeshPrimitive,
    flag: FirstPersonFlag,
    view: ViewMode,
) -> Vec<u32> {
    if view != ViewMode::FirstPerson || flag != FirstPersonFlag::Auto {
        return primitive.indices.clone();
    }
    let Some(bone) = model.first_person.bone.or(model.head.head) else {
        return primitive.indices.clone();
    };
    let head_nodes = descendant_pose_nodes(&model.nodes, bone);
    primitive
        .indices
        .chunks_exact(3)
        .filter(|triangle| {
            !triangle.iter().any(|index| {
                vertex_weighted_to_nodes(model, primitive, *index as usize, &head_nodes)
            })
        })
        .flatten()
        .copied()
        .collect()
}

fn descendant_pose_nodes(nodes: &[NodePose], root: usize) -> HashSet<usize> {
    let mut out = HashSet::new();
    let mut stack = vec![root];
    while let Some(current) = stack.pop() {
        if !out.insert(current) {
            continue;
        }
        if let Some(node) = nodes.get(current) {
            stack.extend(node.children.iter().copied());
        }
    }
    out
}

fn vertex_weighted_to_nodes(
    model: &ModelAsset,
    primitive: &MeshPrimitive,
    vertex: usize,
    nodes: &HashSet<usize>,
) -> bool {
    let Some(skin_weights) = primitive.skin.as_ref() else {
        return false;
    };
    let Some(skin) = model.skins.get(skin_weights.skin_index) else {
        return false;
    };
    let Some(joints) = skin_weights.joints.get(vertex) else {
        return false;
    };
    let Some(weights) = skin_weights.weights.get(vertex) else {
        return false;
    };
    joints.iter().zip(weights.iter()).any(|(joint, weight)| {
        *weight > 0.0
            && skin
                .joints
                .get(*joint as usize)
                .is_some_and(|node| nodes.contains(node))
    })
}

fn image_to_rgba(image: &gltf::image::Data) -> TextureImage {
    let rgba = match image.format {
        gltf::image::Format::R8G8B8A8 => image.pixels.clone(),
        gltf::image::Format::R8G8B8 => image
            .pixels
            .chunks_exact(3)
            .flat_map(|px| [px[0], px[1], px[2], 255])
            .collect(),
        gltf::image::Format::R8 => image
            .pixels
            .iter()
            .flat_map(|value| [*value, *value, *value, 255])
            .collect(),
        gltf::image::Format::R8G8 => image
            .pixels
            .chunks_exact(2)
            .flat_map(|px| [px[0], px[0], px[0], px[1]])
            .collect(),
        _ => image
            .pixels
            .chunks(image.pixels.len().max(1) / (image.width * image.height).max(1) as usize)
            .flat_map(|px| {
                [
                    *px.first().unwrap_or(&255),
                    *px.get(1).unwrap_or(px.first().unwrap_or(&255)),
                    *px.get(2).unwrap_or(px.first().unwrap_or(&255)),
                    *px.get(3).unwrap_or(&255),
                ]
            })
            .collect(),
    };
    TextureImage {
        width: image.width.max(1),
        height: image.height.max(1),
        rgba,
        sampler: TextureSampler::default(),
    }
}

fn apply_texture_samplers(document: &gltf::Document, textures: &mut [TextureImage]) {
    let json_textures = &document.as_json().textures;
    for (index, texture) in document.textures().enumerate() {
        let declared = json_textures
            .get(index)
            .and_then(|item| item.sampler)
            .is_some();
        if !declared {
            continue;
        }
        let source = texture.source().index();
        if let Some(image) = textures.get_mut(source) {
            image.sampler = texture_sampler_from_gltf(texture.sampler());
        }
    }
}

fn texture_sampler_from_gltf(sampler: gltf::texture::Sampler<'_>) -> TextureSampler {
    TextureSampler {
        wrap_s: texture_wrap_from_gltf(sampler.wrap_s()),
        wrap_t: texture_wrap_from_gltf(sampler.wrap_t()),
        mag_filter: sampler
            .mag_filter()
            .map(texture_mag_filter_from_gltf)
            .unwrap_or(TextureFilter::Linear),
        min_filter: sampler
            .min_filter()
            .map(texture_min_filter_from_gltf)
            .unwrap_or(TextureFilter::Linear),
        declared: true,
    }
}

fn texture_wrap_from_gltf(wrap: gltf::texture::WrappingMode) -> TextureWrap {
    match wrap {
        gltf::texture::WrappingMode::ClampToEdge => TextureWrap::ClampToEdge,
        gltf::texture::WrappingMode::MirroredRepeat => TextureWrap::MirroredRepeat,
        gltf::texture::WrappingMode::Repeat => TextureWrap::Repeat,
    }
}

fn texture_mag_filter_from_gltf(filter: gltf::texture::MagFilter) -> TextureFilter {
    match filter {
        gltf::texture::MagFilter::Nearest => TextureFilter::Nearest,
        gltf::texture::MagFilter::Linear => TextureFilter::Linear,
    }
}

fn texture_min_filter_from_gltf(filter: gltf::texture::MinFilter) -> TextureFilter {
    match filter {
        gltf::texture::MinFilter::Nearest
        | gltf::texture::MinFilter::NearestMipmapNearest
        | gltf::texture::MinFilter::NearestMipmapLinear => TextureFilter::Nearest,
        gltf::texture::MinFilter::Linear
        | gltf::texture::MinFilter::LinearMipmapNearest
        | gltf::texture::MinFilter::LinearMipmapLinear => TextureFilter::Linear,
    }
}

pub fn wrap_tex_coord(value: f32, wrap: TextureWrap) -> f32 {
    match wrap {
        TextureWrap::Repeat => value.rem_euclid(1.0),
        TextureWrap::ClampToEdge => value.clamp(0.0, 1.0),
        TextureWrap::MirroredRepeat => {
            let mirrored = value.rem_euclid(2.0);
            if mirrored > 1.0 {
                2.0 - mirrored
            } else {
                mirrored
            }
        }
    }
}

fn wrap_texel_index(index: i32, size: u32, wrap: TextureWrap) -> u32 {
    let size = size.max(1) as i32;
    match wrap {
        TextureWrap::ClampToEdge => index.clamp(0, size - 1) as u32,
        TextureWrap::Repeat => index.rem_euclid(size) as u32,
        TextureWrap::MirroredRepeat => {
            let period = size * 2;
            let mut wrapped = index.rem_euclid(period);
            if wrapped >= size {
                wrapped = period - 1 - wrapped;
            }
            wrapped as u32
        }
    }
}

fn texel_rgba(image: &TextureImage, x: u32, y: u32) -> [f32; 4] {
    if image.rgba.len() < 4 || image.width == 0 || image.height == 0 {
        return [1.0, 1.0, 1.0, 1.0];
    }
    let x = x.min(image.width - 1);
    let y = y.min(image.height - 1);
    let offset = ((y * image.width + x) * 4) as usize;
    [
        image.rgba.get(offset).copied().unwrap_or(255) as f32 / 255.0,
        image.rgba.get(offset + 1).copied().unwrap_or(255) as f32 / 255.0,
        image.rgba.get(offset + 2).copied().unwrap_or(255) as f32 / 255.0,
        image.rgba.get(offset + 3).copied().unwrap_or(255) as f32 / 255.0,
    ]
}

pub fn sample_texture_rgba(image: &TextureImage, uv: [f32; 2]) -> [f32; 4] {
    if image.rgba.len() < 4 || image.width == 0 || image.height == 0 {
        return [1.0, 1.0, 1.0, 1.0];
    }
    let sampler = image.sampler;
    if sampler.cpu_filter() == TextureFilter::Linear {
        sample_texture_linear(image, uv, sampler)
    } else {
        sample_texture_nearest(image, uv, sampler)
    }
}

fn sample_texture_nearest(image: &TextureImage, uv: [f32; 2], sampler: TextureSampler) -> [f32; 4] {
    let wrap_s = if sampler.declared {
        sampler.wrap_s
    } else {
        TextureWrap::Repeat
    };
    let wrap_t = if sampler.declared {
        sampler.wrap_t
    } else {
        TextureWrap::Repeat
    };
    let u = wrap_tex_coord(uv[0], wrap_s);
    let v = wrap_tex_coord(uv[1], wrap_t);
    let x = ((u * image.width as f32) as u32).min(image.width - 1);
    let y = ((v * image.height as f32) as u32).min(image.height - 1);
    texel_rgba(image, x, y)
}

fn sample_texture_linear(image: &TextureImage, uv: [f32; 2], sampler: TextureSampler) -> [f32; 4] {
    let x = uv[0] * image.width as f32 - 0.5;
    let y = uv[1] * image.height as f32 - 0.5;
    let x0 = x.floor() as i32;
    let y0 = y.floor() as i32;
    let fx = x - x.floor();
    let fy = y - y.floor();
    let x1 = x0 + 1;
    let y1 = y0 + 1;
    let c00 = texel_rgba(
        image,
        wrap_texel_index(x0, image.width, sampler.wrap_s),
        wrap_texel_index(y0, image.height, sampler.wrap_t),
    );
    let c10 = texel_rgba(
        image,
        wrap_texel_index(x1, image.width, sampler.wrap_s),
        wrap_texel_index(y0, image.height, sampler.wrap_t),
    );
    let c01 = texel_rgba(
        image,
        wrap_texel_index(x0, image.width, sampler.wrap_s),
        wrap_texel_index(y1, image.height, sampler.wrap_t),
    );
    let c11 = texel_rgba(
        image,
        wrap_texel_index(x1, image.width, sampler.wrap_s),
        wrap_texel_index(y1, image.height, sampler.wrap_t),
    );
    let mut out = [0.0; 4];
    for index in 0..4 {
        let top = c00[index] + (c10[index] - c00[index]) * fx;
        let bottom = c01[index] + (c11[index] - c01[index]) * fx;
        out[index] = top + (bottom - top) * fy;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{animate_uv, MaterialUvAnimation};

    fn vrm1_rotation(rotation: f32) -> MaterialUvAnimation {
        MaterialUvAnimation {
            rotation,
            scroll_first: false,
            ..MaterialUvAnimation::default()
        }
    }

    fn vrm0_scroll_rotate(scroll: [f32; 2], rotation: f32) -> MaterialUvAnimation {
        MaterialUvAnimation {
            scroll,
            rotation,
            scroll_first: true,
            mask_blue: false,
            ..MaterialUvAnimation::default()
        }
    }

    #[test]
    fn vrm1_rotation_matches_spec_matrix() {
        let animated = animate_uv(
            [1.0, 0.5],
            vrm1_rotation(std::f32::consts::FRAC_PI_2),
            1.0,
            1.0,
        );
        assert!((animated[0] - 0.5).abs() < 1e-5);
        assert!((animated[1] - 0.0).abs() < 1e-5);
    }

    #[test]
    fn vrm1_scroll_y_increases_v() {
        let animated = animate_uv(
            [0.25, 0.25],
            MaterialUvAnimation {
                scroll: [0.0, 1.0],
                scroll_first: false,
                ..MaterialUvAnimation::default()
            },
            0.5,
            1.0,
        );
        assert!((animated[0] - 0.25).abs() < 1e-5);
        assert!((animated[1] - 0.75).abs() < 1e-5);
    }

    #[test]
    fn vrm0_scrolls_before_rotating() {
        let animation = vrm0_scroll_rotate([0.0, -1.0], std::f32::consts::FRAC_PI_2);
        let animated = animate_uv([0.5, 0.5], animation, 1.0, 1.0);
        // Scroll first: (0.5, -0.5) then quarter-turn with the spec matrix -> (-0.5, 0.5)
        assert!((animated[0] + 0.5).abs() < 1e-5);
        assert!((animated[1] - 0.5).abs() < 1e-5);

        let rotated_then_scrolled = animate_uv(
            [0.5, 0.5],
            MaterialUvAnimation {
                scroll_first: false,
                ..animation
            },
            1.0,
            1.0,
        );
        assert!((rotated_then_scrolled[0] - 0.5).abs() < 1e-5);
        assert!((rotated_then_scrolled[1] + 0.5).abs() < 1e-5);
        assert_ne!(animated, rotated_then_scrolled);
    }
}
