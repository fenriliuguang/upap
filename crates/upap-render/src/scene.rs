use crate::cpu_mesh::render_model_cpu;
use crate::model::{
    deform_model, load_model, DrawMesh, ModelAsset, TextureImage, ViewCamera, ViewMode,
};
use crate::pose::pose_from_native;
use crate::raster::{render_face, Frame};
use crate::spring::SpringSim;
use crate::wgpu_mesh::WgpuRenderer;
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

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
    started_at: Instant,
    view: ViewMode,
    springs: SpringSim,
}

impl PuppetRenderer {
    pub fn software() -> Self {
        Self {
            model: None,
            textures: Vec::new(),
            wgpu: None,
            kind: RenderKind::SoftwareFace,
            started_at: Instant::now(),
            view: ViewMode::ThirdPerson,
            springs: SpringSim::new(&Default::default()),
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
            started_at: Instant::now(),
            view: ViewMode::ThirdPerson,
            springs: SpringSim::new(&Default::default()),
        }
    }

    pub fn from_model_path(path: impl AsRef<Path>) -> Result<Self, String> {
        let model = load_model(path)?;
        let springs = SpringSim::new(&model.springs);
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
            started_at: Instant::now(),
            view: ViewMode::ThirdPerson,
            springs,
        })
    }

    pub fn set_view(&mut self, view: ViewMode) {
        self.view = view;
    }

    pub fn view(&self) -> ViewMode {
        self.view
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
        self.render_at(
            backend,
            native,
            width,
            height,
            self.started_at.elapsed().as_secs_f32(),
        )
    }

    pub fn render_at(
        &mut self,
        backend: &str,
        native: &BTreeMap<String, f32>,
        width: u32,
        height: u32,
        time: f32,
    ) -> Frame {
        let pose = pose_from_native(backend, native);
        let Some(model) = &self.model else {
            return render_face(&pose, width, height);
        };
        let (meshes, camera) = deform_model(
            model,
            native,
            pose.yaw,
            pose.pitch,
            pose.roll,
            time,
            self.view,
            &mut self.springs,
        );
        if let Some(wgpu) = &self.wgpu {
            if let Ok(frame) = wgpu.render(&meshes, width, height, time, camera) {
                return frame;
            }
        }
        render_model_cpu(model, &meshes, width, height, time, camera)
    }

    pub fn render_meshes(&mut self, meshes: &[DrawMesh], width: u32, height: u32) -> Frame {
        self.render_meshes_at(
            meshes,
            width,
            height,
            self.started_at.elapsed().as_secs_f32(),
        )
    }

    pub fn render_meshes_at(
        &mut self,
        meshes: &[DrawMesh],
        width: u32,
        height: u32,
        time: f32,
    ) -> Frame {
        if let Some(wgpu) = &self.wgpu {
            if let Ok(frame) = wgpu.render(meshes, width, height, time, ViewCamera::third_person())
            {
                return frame;
            }
        }
        crate::cpu_mesh::render_meshes(
            meshes,
            &self.textures,
            width,
            height,
            time,
            ViewCamera::third_person(),
        )
    }
}
