use crate::cpu_mesh::render_model_cpu;
use crate::model::{deform_model, load_model, DrawMesh, ModelAsset, TextureImage};
use crate::pose::pose_from_native;
use crate::raster::{render_face, Frame};
use crate::wgpu_mesh::WgpuRenderer;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RenderKind {
    SoftwareFace,
    CpuMesh,
    Wgpu,
}

impl RenderKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SoftwareFace => "software-face",
            Self::CpuMesh => "cpu-mesh",
            Self::Wgpu => "wgpu",
        }
    }
}

pub struct PuppetRenderer {
    model: Option<ModelAsset>,
    textures: Vec<TextureImage>,
    wgpu: Option<WgpuRenderer>,
    kind: RenderKind,
}

impl PuppetRenderer {
    pub fn software() -> Self {
        Self {
            model: None,
            textures: Vec::new(),
            wgpu: None,
            kind: RenderKind::SoftwareFace,
        }
    }

    pub fn from_textures(textures: Vec<TextureImage>) -> Self {
        let wgpu = WgpuRenderer::new(&textures).ok();
        let kind = if wgpu.is_some() {
            RenderKind::Wgpu
        } else {
            RenderKind::CpuMesh
        };
        Self {
            model: None,
            textures,
            wgpu,
            kind,
        }
    }

    pub fn from_model_path(path: impl AsRef<Path>) -> Result<Self, String> {
        let model = load_model(path)?;
        let wgpu = WgpuRenderer::new(&model.textures).ok();
        let kind = if wgpu.is_some() {
            RenderKind::Wgpu
        } else {
            RenderKind::CpuMesh
        };
        Ok(Self {
            textures: model.textures.clone(),
            model: Some(model),
            wgpu,
            kind,
        })
    }

    pub fn kind(&self) -> RenderKind {
        self.kind
    }

    pub fn model_name(&self) -> Option<&str> {
        self.model.as_ref().map(|model| model.name.as_str())
    }

    pub fn render(
        &mut self,
        backend: &str,
        native: &BTreeMap<String, f32>,
        width: u32,
        height: u32,
    ) -> Frame {
        let pose = pose_from_native(backend, native);
        let Some(model) = &self.model else {
            return render_face(&pose, width, height);
        };
        let meshes = deform_model(model, native, pose.yaw, pose.pitch, pose.roll);
        if let Some(wgpu) = &self.wgpu {
            if let Ok(frame) = wgpu.render(&meshes, width, height) {
                return frame;
            }
        }
        render_model_cpu(model, &meshes, width, height)
    }

    pub fn render_meshes(&mut self, meshes: &[DrawMesh], width: u32, height: u32) -> Frame {
        if let Some(wgpu) = &self.wgpu {
            if let Ok(frame) = wgpu.render(meshes, width, height) {
                return frame;
            }
        }
        crate::cpu_mesh::render_meshes(meshes, &self.textures, width, height)
    }
}
