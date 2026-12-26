//! Test double for a subset of the Cubism Core C API.
//!
//! This crate is not Live2D Cubism Core. Tests load it to exercise the UPAP
//! loader without redistributing the proprietary SDK.

#![allow(clippy::missing_safety_doc)]

use std::collections::HashMap;
use std::ffi::{c_char, c_void, CString};
use std::sync::{Mutex, OnceLock};

const PARAM_IDS: [&str; 9] = [
    "ParamAngleX",
    "ParamAngleY",
    "ParamAngleZ",
    "ParamEyeLOpen",
    "ParamEyeROpen",
    "ParamEyeBallX",
    "ParamEyeBallY",
    "ParamMouthOpenY",
    "ParamMouthForm",
];

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CsmVector2 {
    x: f32,
    y: f32,
}

struct MockModel {
    param_ids: Vec<CString>,
    param_id_ptrs: Vec<*const c_char>,
    param_min: Vec<f32>,
    param_max: Vec<f32>,
    param_default: Vec<f32>,
    param_values: Vec<f32>,
    drawable_ids: Vec<CString>,
    drawable_id_ptrs: Vec<*const c_char>,
    constant_flags: Vec<u8>,
    dynamic_flags: Vec<u8>,
    texture_indices: Vec<i32>,
    draw_orders: Vec<i32>,
    render_orders: Vec<i32>,
    opacities: Vec<f32>,
    mask_counts: Vec<i32>,
    vertex_counts: Vec<i32>,
    index_counts: Vec<i32>,
    positions: Vec<Vec<CsmVector2>>,
    uvs: Vec<Vec<CsmVector2>>,
    indices: Vec<Vec<u16>>,
    position_ptrs: Vec<*const CsmVector2>,
    uv_ptrs: Vec<*const CsmVector2>,
    index_ptrs: Vec<*const u16>,
}

unsafe impl Send for MockModel {}

impl MockModel {
    fn new() -> Self {
        let param_ids: Vec<CString> = PARAM_IDS
            .iter()
            .map(|id| CString::new(*id).expect("param id"))
            .collect();
        let param_id_ptrs = param_ids.iter().map(|id| id.as_ptr()).collect();
        let mut model = Self {
            param_ids,
            param_id_ptrs,
            param_min: vec![-30.0, -30.0, -30.0, 0.0, 0.0, -1.0, -1.0, 0.0, -1.0],
            param_max: vec![30.0, 30.0, 30.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0],
            param_default: vec![0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0],
            param_values: vec![0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0],
            drawable_ids: vec![
                CString::new("ArtMeshFace").unwrap(),
                CString::new("ArtMeshMouth").unwrap(),
            ],
            drawable_id_ptrs: Vec::new(),
            constant_flags: vec![0, 0],
            dynamic_flags: vec![1, 1],
            texture_indices: vec![0, 0],
            draw_orders: vec![100, 200],
            render_orders: vec![0, 1],
            opacities: vec![1.0, 1.0],
            mask_counts: vec![0, 0],
            vertex_counts: vec![4, 4],
            index_counts: vec![6, 6],
            positions: vec![face_vertices(0.0, 0.0), mouth_vertices(0.0)],
            uvs: vec![quad_uvs(), quad_uvs()],
            indices: vec![quad_indices(), quad_indices()],
            position_ptrs: Vec::new(),
            uv_ptrs: Vec::new(),
            index_ptrs: Vec::new(),
        };
        model.drawable_id_ptrs = model.drawable_ids.iter().map(|id| id.as_ptr()).collect();
        model.refresh_mesh_ptrs();
        model
    }

    fn refresh_mesh_ptrs(&mut self) {
        self.position_ptrs = self.positions.iter().map(|item| item.as_ptr()).collect();
        self.uv_ptrs = self.uvs.iter().map(|item| item.as_ptr()).collect();
        self.index_ptrs = self.indices.iter().map(|item| item.as_ptr()).collect();
    }

    fn update(&mut self) {
        let yaw = self.param_values[0];
        let mouth = self.param_values[7];
        self.positions[0] = face_vertices(yaw, self.param_values[1]);
        self.positions[1] = mouth_vertices(mouth);
        self.refresh_mesh_ptrs();
    }
}

fn face_vertices(yaw: f32, pitch: f32) -> Vec<CsmVector2> {
    let dx = yaw / 60.0;
    let dy = pitch / 60.0;
    vec![
        CsmVector2 {
            x: -0.7 + dx,
            y: 0.85 + dy,
        },
        CsmVector2 {
            x: 0.7 + dx,
            y: 0.85 + dy,
        },
        CsmVector2 {
            x: 0.7 + dx,
            y: -0.85 + dy,
        },
        CsmVector2 {
            x: -0.7 + dx,
            y: -0.85 + dy,
        },
    ]
}

fn mouth_vertices(open: f32) -> Vec<CsmVector2> {
    let height = 0.06 + open * 0.22;
    vec![
        CsmVector2 {
            x: -0.22,
            y: -0.18 + height,
        },
        CsmVector2 {
            x: 0.22,
            y: -0.18 + height,
        },
        CsmVector2 {
            x: 0.22,
            y: -0.18 - height,
        },
        CsmVector2 {
            x: -0.22,
            y: -0.18 - height,
        },
    ]
}

fn quad_uvs() -> Vec<CsmVector2> {
    vec![
        CsmVector2 { x: 0.0, y: 1.0 },
        CsmVector2 { x: 1.0, y: 1.0 },
        CsmVector2 { x: 1.0, y: 0.0 },
        CsmVector2 { x: 0.0, y: 0.0 },
    ]
}

fn quad_indices() -> Vec<u16> {
    vec![0, 1, 2, 0, 2, 3]
}

fn models() -> &'static Mutex<HashMap<usize, MockModel>> {
    static MODELS: OnceLock<Mutex<HashMap<usize, MockModel>>> = OnceLock::new();
    MODELS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn with_model<T>(model: *mut c_void, f: impl FnOnce(&mut MockModel) -> T) -> Option<T> {
    if model.is_null() {
        return None;
    }
    let mut guard = models().lock().ok()?;
    guard.get_mut(&(model as usize)).map(f)
}

fn with_model_ref<T>(model: *const c_void, f: impl FnOnce(&MockModel) -> T) -> Option<T> {
    if model.is_null() {
        return None;
    }
    let guard = models().lock().ok()?;
    guard.get(&(model as usize)).map(f)
}

#[no_mangle]
pub extern "C" fn csmGetVersion() -> u32 {
    0x0500_0000
}

#[no_mangle]
pub unsafe extern "C" fn csmReviveMocInPlace(address: *mut c_void, size: u32) -> *mut c_void {
    if address.is_null() || size < 4 {
        return std::ptr::null_mut();
    }
    address
}

#[no_mangle]
pub unsafe extern "C" fn csmGetSizeofModel(moc: *const c_void) -> u32 {
    if moc.is_null() {
        0
    } else {
        4096
    }
}

#[no_mangle]
pub unsafe extern "C" fn csmInitializeModelInPlace(
    moc: *const c_void,
    address: *mut c_void,
    size: u32,
) -> *mut c_void {
    if moc.is_null() || address.is_null() || size < 64 {
        return std::ptr::null_mut();
    }
    if let Ok(mut guard) = models().lock() {
        guard.insert(address as usize, MockModel::new());
    }
    address
}

#[no_mangle]
pub unsafe extern "C" fn csmUpdateModel(model: *mut c_void) {
    let _ = with_model(model, MockModel::update);
}

#[no_mangle]
pub unsafe extern "C" fn csmReadCanvasInfo(
    model: *const c_void,
    out_size: *mut CsmVector2,
    out_origin: *mut CsmVector2,
    out_ppu: *mut f32,
) {
    if with_model_ref(model, |_| ()).is_none() {
        return;
    }
    if !out_size.is_null() {
        *out_size = CsmVector2 {
            x: 1024.0,
            y: 1024.0,
        };
    }
    if !out_origin.is_null() {
        *out_origin = CsmVector2 { x: 512.0, y: 512.0 };
    }
    if !out_ppu.is_null() {
        *out_ppu = 512.0;
    }
}

#[no_mangle]
pub unsafe extern "C" fn csmGetParameterCount(model: *const c_void) -> i32 {
    with_model_ref(model, |item| item.param_ids.len() as i32).unwrap_or(-1)
}

#[no_mangle]
pub unsafe extern "C" fn csmGetParameterIds(model: *const c_void) -> *const *const c_char {
    with_model_ref(model, |item| item.param_id_ptrs.as_ptr()).unwrap_or(std::ptr::null())
}

#[no_mangle]
pub unsafe extern "C" fn csmGetParameterMinimumValues(model: *const c_void) -> *const f32 {
    with_model_ref(model, |item| item.param_min.as_ptr()).unwrap_or(std::ptr::null())
}

#[no_mangle]
pub unsafe extern "C" fn csmGetParameterMaximumValues(model: *const c_void) -> *const f32 {
    with_model_ref(model, |item| item.param_max.as_ptr()).unwrap_or(std::ptr::null())
}

#[no_mangle]
pub unsafe extern "C" fn csmGetParameterDefaultValues(model: *const c_void) -> *const f32 {
    with_model_ref(model, |item| item.param_default.as_ptr()).unwrap_or(std::ptr::null())
}

#[no_mangle]
pub unsafe extern "C" fn csmGetParameterValues(model: *mut c_void) -> *mut f32 {
    with_model(model, |item| item.param_values.as_mut_ptr()).unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn csmGetDrawableCount(model: *const c_void) -> i32 {
    with_model_ref(model, |item| item.drawable_ids.len() as i32).unwrap_or(-1)
}

#[no_mangle]
pub unsafe extern "C" fn csmGetDrawableIds(model: *const c_void) -> *const *const c_char {
    with_model_ref(model, |item| item.drawable_id_ptrs.as_ptr()).unwrap_or(std::ptr::null())
}

#[no_mangle]
pub unsafe extern "C" fn csmGetDrawableConstantFlags(model: *const c_void) -> *const u8 {
    with_model_ref(model, |item| item.constant_flags.as_ptr()).unwrap_or(std::ptr::null())
}

#[no_mangle]
pub unsafe extern "C" fn csmGetDrawableDynamicFlags(model: *const c_void) -> *const u8 {
    with_model_ref(model, |item| item.dynamic_flags.as_ptr()).unwrap_or(std::ptr::null())
}

#[no_mangle]
pub unsafe extern "C" fn csmGetDrawableTextureIndices(model: *const c_void) -> *const i32 {
    with_model_ref(model, |item| item.texture_indices.as_ptr()).unwrap_or(std::ptr::null())
}

#[no_mangle]
pub unsafe extern "C" fn csmGetDrawableDrawOrders(model: *const c_void) -> *const i32 {
    with_model_ref(model, |item| item.draw_orders.as_ptr()).unwrap_or(std::ptr::null())
}

#[no_mangle]
pub unsafe extern "C" fn csmGetDrawableRenderOrders(model: *const c_void) -> *const i32 {
    with_model_ref(model, |item| item.render_orders.as_ptr()).unwrap_or(std::ptr::null())
}

#[no_mangle]
pub unsafe extern "C" fn csmGetRenderOrders(model: *const c_void) -> *const i32 {
    csmGetDrawableRenderOrders(model)
}

#[no_mangle]
pub unsafe extern "C" fn csmGetDrawableOpacities(model: *const c_void) -> *const f32 {
    with_model_ref(model, |item| item.opacities.as_ptr()).unwrap_or(std::ptr::null())
}

#[no_mangle]
pub unsafe extern "C" fn csmGetDrawableMaskCounts(model: *const c_void) -> *const i32 {
    with_model_ref(model, |item| item.mask_counts.as_ptr()).unwrap_or(std::ptr::null())
}

#[no_mangle]
pub unsafe extern "C" fn csmGetDrawableVertexCounts(model: *const c_void) -> *const i32 {
    with_model_ref(model, |item| item.vertex_counts.as_ptr()).unwrap_or(std::ptr::null())
}

#[no_mangle]
pub unsafe extern "C" fn csmGetDrawableVertexPositions(
    model: *const c_void,
) -> *const *const CsmVector2 {
    with_model_ref(model, |item| item.position_ptrs.as_ptr()).unwrap_or(std::ptr::null())
}

#[no_mangle]
pub unsafe extern "C" fn csmGetDrawableVertexUvs(model: *const c_void) -> *const *const CsmVector2 {
    with_model_ref(model, |item| item.uv_ptrs.as_ptr()).unwrap_or(std::ptr::null())
}

#[no_mangle]
pub unsafe extern "C" fn csmGetDrawableIndexCounts(model: *const c_void) -> *const i32 {
    with_model_ref(model, |item| item.index_counts.as_ptr()).unwrap_or(std::ptr::null())
}

#[no_mangle]
pub unsafe extern "C" fn csmGetDrawableIndices(model: *const c_void) -> *const *const u16 {
    with_model_ref(model, |item| item.index_ptrs.as_ptr()).unwrap_or(std::ptr::null())
}

#[no_mangle]
pub unsafe extern "C" fn csmResetDrawableDynamicFlags(_model: *mut c_void) {}
