//! Dynamic loader for a user-supplied Cubism Core library.
//!
//! Function names and layouts follow the public Cubism Core C API. This crate
//! does not ship Core headers, binaries, or moc3 parsers.

use libloading::Library;
use std::ffi::{c_char, c_void};
use std::path::{Path, PathBuf};

pub const ALIGN_MOC: usize = 64;
pub const ALIGN_MODEL: usize = 16;
const VISIBLE: u8 = 1;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct CsmVector2 {
    pub x: f32,
    pub y: f32,
}

type FnGetVersion = unsafe extern "C" fn() -> u32;
type FnReviveMoc = unsafe extern "C" fn(*mut c_void, u32) -> *mut c_void;
type FnSizeofModel = unsafe extern "C" fn(*const c_void) -> u32;
type FnInitModel = unsafe extern "C" fn(*const c_void, *mut c_void, u32) -> *mut c_void;
type FnUpdateModel = unsafe extern "C" fn(*mut c_void);
type FnCanvasInfo = unsafe extern "C" fn(*const c_void, *mut CsmVector2, *mut CsmVector2, *mut f32);
type FnParamCount = unsafe extern "C" fn(*const c_void) -> i32;
type FnParamIds = unsafe extern "C" fn(*const c_void) -> *const *const c_char;
type FnParamFloats = unsafe extern "C" fn(*const c_void) -> *const f32;
type FnParamValues = unsafe extern "C" fn(*mut c_void) -> *mut f32;
type FnDrawableCount = unsafe extern "C" fn(*const c_void) -> i32;
type FnDrawableIds = unsafe extern "C" fn(*const c_void) -> *const *const c_char;
type FnDrawableFlags = unsafe extern "C" fn(*const c_void) -> *const u8;
type FnDrawableInts = unsafe extern "C" fn(*const c_void) -> *const i32;
type FnDrawableFloats = unsafe extern "C" fn(*const c_void) -> *const f32;
type FnDrawableVecs = unsafe extern "C" fn(*const c_void) -> *const *const CsmVector2;
type FnDrawableIndices = unsafe extern "C" fn(*const c_void) -> *const *const u16;
type FnResetFlags = unsafe extern "C" fn(*mut c_void);

pub struct CubismCore {
    _library: Library,
    get_version: FnGetVersion,
    revive_moc: FnReviveMoc,
    sizeof_model: FnSizeofModel,
    init_model: FnInitModel,
    update_model: FnUpdateModel,
    canvas_info: FnCanvasInfo,
    parameter_count: FnParamCount,
    parameter_ids: FnParamIds,
    parameter_min: FnParamFloats,
    parameter_max: FnParamFloats,
    parameter_default: FnParamFloats,
    parameter_values: FnParamValues,
    drawable_count: FnDrawableCount,
    drawable_ids: FnDrawableIds,
    drawable_dynamic_flags: FnDrawableFlags,
    drawable_texture_indices: FnDrawableInts,
    drawable_render_orders: FnDrawableInts,
    drawable_opacities: FnDrawableFloats,
    drawable_vertex_counts: FnDrawableInts,
    drawable_vertex_positions: FnDrawableVecs,
    drawable_vertex_uvs: FnDrawableVecs,
    drawable_index_counts: FnDrawableInts,
    drawable_indices: FnDrawableIndices,
    reset_dynamic_flags: Option<FnResetFlags>,
}

impl CubismCore {
    pub fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let library = unsafe { Library::new(path) }
            .map_err(|err| format!("failed to load Cubism Core {}: {err}", path.display()))?;
        unsafe { Self::from_library(library) }
    }

    unsafe fn from_library(library: Library) -> Result<Self, String> {
        let render_orders = load_symbol::<FnDrawableInts>(&library, b"csmGetRenderOrders\0")
            .or_else(|_| load_symbol(&library, b"csmGetDrawableRenderOrders\0"))?;
        Ok(Self {
            get_version: load_symbol(&library, b"csmGetVersion\0")?,
            revive_moc: load_symbol(&library, b"csmReviveMocInPlace\0")?,
            sizeof_model: load_symbol(&library, b"csmGetSizeofModel\0")?,
            init_model: load_symbol(&library, b"csmInitializeModelInPlace\0")?,
            update_model: load_symbol(&library, b"csmUpdateModel\0")?,
            canvas_info: load_symbol(&library, b"csmReadCanvasInfo\0")?,
            parameter_count: load_symbol(&library, b"csmGetParameterCount\0")?,
            parameter_ids: load_symbol(&library, b"csmGetParameterIds\0")?,
            parameter_min: load_symbol(&library, b"csmGetParameterMinimumValues\0")?,
            parameter_max: load_symbol(&library, b"csmGetParameterMaximumValues\0")?,
            parameter_default: load_symbol(&library, b"csmGetParameterDefaultValues\0")?,
            parameter_values: load_symbol(&library, b"csmGetParameterValues\0")?,
            drawable_count: load_symbol(&library, b"csmGetDrawableCount\0")?,
            drawable_ids: load_symbol(&library, b"csmGetDrawableIds\0")?,
            drawable_dynamic_flags: load_symbol(&library, b"csmGetDrawableDynamicFlags\0")?,
            drawable_texture_indices: load_symbol(&library, b"csmGetDrawableTextureIndices\0")?,
            drawable_render_orders: render_orders,
            drawable_opacities: load_symbol(&library, b"csmGetDrawableOpacities\0")?,
            drawable_vertex_counts: load_symbol(&library, b"csmGetDrawableVertexCounts\0")?,
            drawable_vertex_positions: load_symbol(&library, b"csmGetDrawableVertexPositions\0")?,
            drawable_vertex_uvs: load_symbol(&library, b"csmGetDrawableVertexUvs\0")?,
            drawable_index_counts: load_symbol(&library, b"csmGetDrawableIndexCounts\0")?,
            drawable_indices: load_symbol(&library, b"csmGetDrawableIndices\0")?,
            reset_dynamic_flags: load_symbol(&library, b"csmResetDrawableDynamicFlags\0").ok(),
            _library: library,
        })
    }

    pub fn version(&self) -> u32 {
        unsafe { (self.get_version)() }
    }

    pub fn revive_moc(&self, bytes: &mut AlignedBuf) -> Result<*mut c_void, String> {
        let moc = unsafe { (self.revive_moc)(bytes.as_mut_ptr(), bytes.len() as u32) };
        if moc.is_null() {
            Err("Cubism Core rejected the .moc3 file".into())
        } else {
            Ok(moc)
        }
    }

    /// # Safety
    /// `moc` must be a live pointer returned by [`Self::revive_moc`].
    pub unsafe fn sizeof_model(&self, moc: *mut c_void) -> Result<u32, String> {
        let size = unsafe { (self.sizeof_model)(moc) };
        if size == 0 {
            Err("Cubism Core returned an empty model size".into())
        } else {
            Ok(size)
        }
    }

    /// # Safety
    /// `moc` must be live, and `memory` must stay allocated for the model lifetime.
    pub unsafe fn init_model(
        &self,
        moc: *mut c_void,
        memory: &mut AlignedBuf,
    ) -> Result<*mut c_void, String> {
        let model = unsafe { (self.init_model)(moc, memory.as_mut_ptr(), memory.len() as u32) };
        if model.is_null() {
            Err("Cubism Core failed to initialize the model".into())
        } else {
            Ok(model)
        }
    }

    /// # Safety
    /// `model` must be a live pointer returned by [`Self::init_model`].
    pub unsafe fn update_model(&self, model: *mut c_void) {
        unsafe { (self.update_model)(model) }
        if let Some(reset) = self.reset_dynamic_flags {
            unsafe { reset(model) }
        }
    }

    /// # Safety
    /// `model` must be a live pointer returned by [`Self::init_model`].
    pub unsafe fn canvas(&self, model: *mut c_void) -> (CsmVector2, CsmVector2, f32) {
        let mut size = CsmVector2::default();
        let mut origin = CsmVector2::default();
        let mut ppu = 1.0;
        unsafe { (self.canvas_info)(model, &mut size, &mut origin, &mut ppu) }
        (size, origin, ppu.max(1.0))
    }

    /// # Safety
    /// `model` must be a live pointer returned by [`Self::init_model`].
    pub unsafe fn parameter_ids(&self, model: *mut c_void) -> Result<Vec<String>, String> {
        let count = unsafe { (self.parameter_count)(model) };
        if count < 0 {
            return Err("Cubism Core returned no parameters".into());
        }
        let ids = unsafe { (self.parameter_ids)(model) };
        c_string_list(ids, count as usize)
    }

    /// # Safety
    /// `model` must be a live pointer returned by [`Self::init_model`].
    pub unsafe fn parameter_values_mut(
        &mut self,
        model: *mut c_void,
    ) -> Result<&mut [f32], String> {
        let count = unsafe { (self.parameter_count)(model) };
        let values = unsafe { (self.parameter_values)(model) };
        if count < 0 || values.is_null() {
            return Err("Cubism Core parameter buffer is unavailable".into());
        }
        Ok(unsafe { std::slice::from_raw_parts_mut(values, count as usize) })
    }

    /// # Safety
    /// `model` must be a live pointer returned by [`Self::init_model`].
    pub unsafe fn parameter_defaults(&self, model: *mut c_void) -> Result<Vec<f32>, String> {
        let count = unsafe { (self.parameter_count)(model) };
        if count < 0 {
            return Err("Cubism Core returned no parameters".into());
        }
        float_list(unsafe { (self.parameter_default)(model) }, count as usize)
    }

    /// # Safety
    /// `model` must be a live pointer returned by [`Self::init_model`].
    pub unsafe fn parameter_range(
        &self,
        model: *mut c_void,
    ) -> Result<(Vec<f32>, Vec<f32>), String> {
        let count = unsafe { (self.parameter_count)(model) };
        if count < 0 {
            return Err("Cubism Core returned no parameters".into());
        }
        Ok((
            float_list(unsafe { (self.parameter_min)(model) }, count as usize)?,
            float_list(unsafe { (self.parameter_max)(model) }, count as usize)?,
        ))
    }

    /// # Safety
    /// `model` must be a live pointer returned by [`Self::init_model`].
    pub unsafe fn drawables(&self, model: *mut c_void) -> Result<Vec<CoreDrawable>, String> {
        let count = unsafe { (self.drawable_count)(model) };
        if count < 0 {
            return Err("Cubism Core returned no drawables".into());
        }
        let count = count as usize;
        let ids = c_string_list(unsafe { (self.drawable_ids)(model) }, count)?;
        let flags = u8_list(unsafe { (self.drawable_dynamic_flags)(model) }, count)?;
        let textures = i32_list(unsafe { (self.drawable_texture_indices)(model) }, count)?;
        let orders = i32_list(unsafe { (self.drawable_render_orders)(model) }, count)?;
        let opacities = float_list(unsafe { (self.drawable_opacities)(model) }, count)?;
        let vertex_counts = i32_list(unsafe { (self.drawable_vertex_counts)(model) }, count)?;
        let index_counts = i32_list(unsafe { (self.drawable_index_counts)(model) }, count)?;
        let positions = unsafe { (self.drawable_vertex_positions)(model) };
        let uvs = unsafe { (self.drawable_vertex_uvs)(model) };
        let indices = unsafe { (self.drawable_indices)(model) };
        if positions.is_null() || uvs.is_null() || indices.is_null() {
            return Err("Cubism Core drawable mesh buffers are unavailable".into());
        }
        let mut drawables = Vec::with_capacity(count);
        for index in 0..count {
            let vertex_count = vertex_counts[index].max(0) as usize;
            let index_count = index_counts[index].max(0) as usize;
            let pos_ptr = unsafe { *positions.add(index) };
            let uv_ptr = unsafe { *uvs.add(index) };
            let idx_ptr = unsafe { *indices.add(index) };
            if vertex_count == 0 || index_count < 3 || pos_ptr.is_null() || uv_ptr.is_null() {
                continue;
            }
            if idx_ptr.is_null() {
                continue;
            }
            drawables.push(CoreDrawable {
                id: ids[index].clone(),
                visible: flags[index] & VISIBLE != 0,
                texture: textures[index],
                render_order: orders[index],
                opacity: opacities[index],
                positions: unsafe { std::slice::from_raw_parts(pos_ptr, vertex_count) }.to_vec(),
                uvs: unsafe { std::slice::from_raw_parts(uv_ptr, vertex_count) }.to_vec(),
                indices: unsafe { std::slice::from_raw_parts(idx_ptr, index_count) }.to_vec(),
            });
        }
        Ok(drawables)
    }
}

#[derive(Debug, Clone)]
pub struct CoreDrawable {
    pub id: String,
    pub visible: bool,
    pub texture: i32,
    pub render_order: i32,
    pub opacity: f32,
    pub positions: Vec<CsmVector2>,
    pub uvs: Vec<CsmVector2>,
    pub indices: Vec<u16>,
}

pub struct AlignedBuf {
    data: Vec<u8>,
    offset: usize,
    len: usize,
}

impl AlignedBuf {
    pub fn from_bytes(bytes: &[u8], align: usize) -> Self {
        let mut data = vec![0u8; bytes.len() + align];
        let addr = data.as_ptr() as usize;
        let offset = (align - (addr % align)) % align;
        data[offset..offset + bytes.len()].copy_from_slice(bytes);
        Self {
            data,
            offset,
            len: bytes.len(),
        }
    }

    pub fn zeroed(len: usize, align: usize) -> Self {
        Self::from_bytes(&vec![0u8; len], align)
    }

    pub fn as_mut_ptr(&mut self) -> *mut c_void {
        unsafe { self.data.as_mut_ptr().add(self.offset) as *mut c_void }
    }

    pub fn len(&self) -> usize {
        self.len
    }
}

pub fn default_core_names() -> &'static [&'static str] {
    if cfg!(target_os = "windows") {
        &["Live2DCubismCore.dll"]
    } else if cfg!(target_os = "macos") {
        &["libLive2DCubismCore.dylib"]
    } else {
        &["libLive2DCubismCore.so"]
    }
}

pub fn resolve_core_path(explicit: Option<&Path>, model_dir: Option<&Path>) -> Option<PathBuf> {
    if let Some(path) = explicit {
        if path.is_file() {
            return Some(path.to_path_buf());
        }
    }
    if let Ok(value) = std::env::var("UPAP_CUBISM_CORE") {
        let path = PathBuf::from(value);
        if path.is_file() {
            return Some(path);
        }
    }
    if let Some(dir) = model_dir {
        for name in default_core_names() {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

unsafe fn load_symbol<T: Copy>(library: &Library, name: &[u8]) -> Result<T, String> {
    library.get::<T>(name).map(|symbol| *symbol).map_err(|err| {
        format!(
            "Cubism Core is missing {}: {err}",
            String::from_utf8_lossy(&name[..name.len().saturating_sub(1)])
        )
    })
}

fn c_string_list(ids: *const *const c_char, count: usize) -> Result<Vec<String>, String> {
    if ids.is_null() {
        return Err("Cubism Core string list is unavailable".into());
    }
    let mut out = Vec::with_capacity(count);
    for index in 0..count {
        let ptr = unsafe { *ids.add(index) };
        if ptr.is_null() {
            out.push(String::new());
            continue;
        }
        let text = unsafe { std::ffi::CStr::from_ptr(ptr) }
            .to_string_lossy()
            .into_owned();
        out.push(text);
    }
    Ok(out)
}

fn float_list(ptr: *const f32, count: usize) -> Result<Vec<f32>, String> {
    if ptr.is_null() {
        return Err("Cubism Core float list is unavailable".into());
    }
    Ok(unsafe { std::slice::from_raw_parts(ptr, count) }.to_vec())
}

fn i32_list(ptr: *const i32, count: usize) -> Result<Vec<i32>, String> {
    if ptr.is_null() {
        return Err("Cubism Core integer list is unavailable".into());
    }
    Ok(unsafe { std::slice::from_raw_parts(ptr, count) }.to_vec())
}

fn u8_list(ptr: *const u8, count: usize) -> Result<Vec<u8>, String> {
    if ptr.is_null() {
        return Err("Cubism Core flag list is unavailable".into());
    }
    Ok(unsafe { std::slice::from_raw_parts(ptr, count) }.to_vec())
}
