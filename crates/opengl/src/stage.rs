//! The stages of a draw or dispatch, and what each has bound for its program, lent from the context.

use std::rc::Rc;
use std::sync::Arc;

use wcontainers_gpu::Gpu;

use crate::bound::{Bound, Constants, Image, Range};
use crate::shaders::Shader;
use crate::states::Sampler;
use crate::views::SamplerView;

/// A stage of the pipeline, in the order the context holds what each binds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stage {
    Vertex,
    Fragment,
    Compute,
    Geometry,
    TessControl,
    TessEvaluation,
}

impl Stage {
    pub const ALL: [Stage; 6] = [
        Stage::Vertex,
        Stage::Fragment,
        Stage::Compute,
        Stage::Geometry,
        Stage::TessControl,
        Stage::TessEvaluation,
    ];

    /// The stage the common form binds and runs it as: the stage helper runs geometry and control
    /// programs as compute work and draws tessellated points by the evaluation program.
    pub fn nir(self) -> wcontainers_nir::mesa::Stage {
        match self {
            Stage::Vertex | Stage::TessEvaluation => wcontainers_nir::mesa::Stage::Vertex,
            Stage::Fragment => wcontainers_nir::mesa::Stage::Fragment,
            Stage::Compute | Stage::Geometry | Stage::TessControl => {
                wcontainers_nir::mesa::Stage::Compute
            }
        }
    }
}

/// The samplers each stage has bound, by slot.
pub type Samplers<B> = [Vec<Option<Arc<Sampler<B>>>>; Stage::ALL.len()];
/// The sampler views each stage has bound, by slot.
pub type Views<B> = [Vec<Option<Arc<SamplerView<B>>>>; Stage::ALL.len()];
/// The program each stage has bound.
pub type Shaders = [Option<Rc<Shader>>; Stage::ALL.len()];

/// What one stage has bound.
pub struct StageState<'s, B: Gpu> {
    constants: &'s [Option<Constants<B>>],
    /// Bytes read in place of what a uniform buffer slot holds.
    in_place: Option<(u32, &'s [u8])>,
    pub views: &'s [Option<Arc<SamplerView<B>>>],
    pub samplers: &'s [Option<Arc<Sampler<B>>>],
    pub buffers: &'s [Option<Range<B>>],
    pub images: &'s [Option<Image<B>>],
    /// The units given no image though the program has one there, a bit each.
    pub without_image: u64,
    pub shader: Option<&'s Rc<Shader>>,
}

/// A uniform buffer a program reads.
pub enum Constant<'s, B: Gpu> {
    Bytes(&'s [u8]),
    Range(&'s crate::resources::Resource<B>, u32, u32),
}

impl<'s, B: Gpu> StageState<'s, B> {
    /// The uniform buffer at `slot`; no bytes where none is bound.
    pub fn constant(&self, slot: u32) -> Constant<'s, B> {
        if let Some((_, bytes)) = self.in_place.filter(|(at, _)| *at == slot) {
            return Constant::Bytes(bytes);
        }
        match self.constants.get(slot as usize) {
            Some(Some(Constants::Bytes(bytes))) => Constant::Bytes(bytes),
            Some(Some(Constants::Resource {
                resource,
                offset,
                size,
            })) => Constant::Range(resource, *offset, *size),
            _ => Constant::Bytes(&[]),
        }
    }

    /// The view at `unit`, none where none is bound.
    pub fn view(&self, unit: u32) -> Option<&'s SamplerView<B>> {
        self.views.get(unit as usize)?.as_deref()
    }

    /// The sampler at `unit`, none where none is bound.
    pub fn sampler(&self, unit: u32) -> Option<&'s Sampler<B>> {
        self.samplers.get(unit as usize)?.as_deref()
    }

    /// The units with a view, with it and the sampler beside it.
    pub fn viewed(
        &self,
    ) -> impl Iterator<Item = (u32, &'s SamplerView<B>, Option<&'s Sampler<B>>)> {
        let samplers = self.samplers;
        (0u32..).zip(self.views).filter_map(move |(unit, view)| {
            let sampler = samplers.get(unit as usize).and_then(Option::as_deref);
            Some((unit, view.as_deref()?, sampler))
        })
    }
}

/// What every stage has bound.
pub struct Stages<'s, B: Gpu> {
    pub bound: &'s Bound<B>,
    pub samplers: &'s Samplers<B>,
    pub views: &'s Views<B>,
    pub shaders: &'s Shaders,
    /// The uniform block of points drawn as squares, which the geometry program making them reads at
    /// this slot in place of the API's.
    pub square: Option<(u32, Vec<u8>)>,
}

impl<B: Gpu> Stages<'_, B> {
    pub fn get(&self, stage: Stage) -> StageState<'_, B> {
        let at = stage as usize;
        let square = self.square.as_ref().filter(|_| stage == Stage::Geometry);
        StageState {
            constants: &self.bound.constants[at],
            in_place: square.map(|(slot, bytes)| (*slot, bytes.as_slice())),
            views: &self.views[at],
            samplers: &self.samplers[at],
            buffers: &self.bound.buffers[at],
            images: &self.bound.images[at],
            without_image: self.bound.without_image[at],
            shader: self.shaders[at].as_ref(),
        }
    }
}
