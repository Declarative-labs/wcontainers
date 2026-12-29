//! What st/mesa binds for the next draws and dispatches besides states and views, on the Gallium
//! trait: each stage's uniform buffers (`set_constant_buffer`), storage buffers
//! (`set_shader_buffers`) and images (`set_shader_images`), and the vertex buffers
//! (`set_vertex_buffers`). Each slot holds its resource's handle, so a resource bound stays until
//! the slot is bound again or emptied.

use std::sync::Arc;

use wcontainers_gallium::{
    ConstantBuffer, ImageView, ImageViewU, ShaderBuffer, VertexBuffer, values,
};
use wcontainers_gpu::Gpu;

use crate::pipe::*;
use crate::resources::Resource;
use crate::stage::Stage;

/// A uniform buffer bound: a range of a buffer resource, or constants st/mesa passed in its own
/// memory, copied.
pub enum Constants<B: Gpu> {
    Resource {
        resource: Arc<Resource<B>>,
        offset: u32,
        size: u32,
    },
    Bytes(Vec<u8>),
}

/// A range of a buffer resource, as a storage buffer is bound.
pub struct Range<B: Gpu> {
    pub resource: Arc<Resource<B>>,
    pub offset: u32,
    pub size: u32,
}

/// An image bound: its resource and how programs see it.
pub struct Image<B: Gpu> {
    pub resource: Arc<Resource<B>>,
    pub format: values::Format,
    pub shader_access: u16,
    pub u: ImageViewU,
}

/// A vertex buffer bound: its resource from a byte offset.
pub struct Vertex<B: Gpu> {
    pub resource: Arc<Resource<B>>,
    pub offset: u32,
}

/// Every stage's slots and the vertex buffers (none in a slot given no resource).
pub struct Bound<B: Gpu> {
    pub constants: [Vec<Option<Constants<B>>>; Stage::ALL.len()],
    pub buffers: [Vec<Option<Range<B>>>; Stage::ALL.len()],
    pub images: [Vec<Option<Image<B>>>; Stage::ALL.len()],
    /// The units of each stage given no image though its program has one there, a bit each: st/mesa gives
    /// as many units as the program has images.
    pub without_image: [u64; Stage::ALL.len()],
    pub vertex: Vec<Option<Vertex<B>>>,
}

/// The bit of an image unit among a stage's.
pub fn unit(unit: u32) -> u64 {
    1 << unit
}
// A stage's units have a bit each.
const _: () = assert!(PIPE_MAX_SHADER_IMAGES <= u64::BITS);

/// `n` empty slots.
fn slots<T>(n: u32) -> Vec<Option<T>> {
    (0..n).map(|_| None).collect()
}

impl<B: Gpu> Default for Bound<B> {
    fn default() -> Self {
        Bound {
            constants: std::array::from_fn(|_| slots(PIPE_MAX_CONSTANT_BUFFERS)),
            buffers: std::array::from_fn(|_| slots(PIPE_MAX_SHADER_BUFFERS)),
            images: std::array::from_fn(|_| slots(PIPE_MAX_SHADER_IMAGES)),
            without_image: [0; Stage::ALL.len()],
            vertex: Vec::new(),
        }
    }
}

/// `count` slots from `start` of `slots`, or why there are not that many.
fn taken<'s, T>(
    slots: &'s mut [Option<T>],
    start: u32,
    count: u32,
    what: &str,
) -> Result<&'s mut [Option<T>], String> {
    let (start, count, reported) = (start as usize, count as usize, slots.len());
    slots
        .get_mut(start..start + count)
        .ok_or_else(|| format!("{what} past the {reported} the screen reports"))
}

impl<B: Gpu> Bound<B> {
    /// `set_constant_buffer`: slot `index` of `stage` takes `buffer`'s range or bytes, or is
    /// emptied. Emptying a slot past those the screen reports leaves nothing to drop.
    pub fn set_constants(
        &mut self,
        stage: Stage,
        index: u32,
        buffer: Option<&ConstantBuffer<'_, Resource<B>>>,
    ) -> Result<(), String> {
        let slots = &mut self.constants[stage as usize];
        let Some(slot) = slots.get_mut(index as usize) else {
            return match buffer {
                None => Ok(()),
                Some(_) => Err("a uniform buffer past those the screen reports".into()),
            };
        };
        *slot = match buffer {
            None => None,
            Some(ConstantBuffer {
                user_buffer: Some(bytes),
                buffer_size,
                ..
            }) => {
                if bytes.len() != *buffer_size as usize {
                    return Err(format!(
                        "uniform constants of {} bytes, said to be {buffer_size}",
                        bytes.len()
                    ));
                }
                Some(Constants::Bytes(bytes.to_vec()))
            }
            Some(ConstantBuffer {
                buffer: Some(resource),
                buffer_offset,
                buffer_size,
                user_buffer: None,
            }) => Some(Constants::Resource {
                resource: Arc::clone(resource),
                offset: *buffer_offset,
                size: *buffer_size,
            }),
            Some(ConstantBuffer {
                buffer: None,
                user_buffer: None,
                ..
            }) => None,
        };
        Ok(())
    }

    /// `set_shader_buffers`: `count` slots of `stage` from `start` take the buffers given (none
    /// for each where none are). Which of them the programs write the programs themselves say.
    pub fn set_buffers(
        &mut self,
        stage: Stage,
        start: u32,
        count: u32,
        buffers: Option<&[ShaderBuffer<'_, Resource<B>>]>,
    ) -> Result<(), String> {
        let slots = taken(
            &mut self.buffers[stage as usize],
            start,
            count,
            "storage buffers",
        )?;
        for (at, slot) in slots.iter_mut().enumerate() {
            let given = buffers.and_then(|b| b.get(at));
            *slot = given.and_then(|b| {
                Some(Range {
                    resource: Arc::clone(b.buffer?),
                    offset: b.buffer_offset,
                    size: b.buffer_size,
                })
            });
        }
        Ok(())
    }

    /// `set_shader_images`: `count` slots of `stage` from `start` take the images given (none for
    /// each where none are), then the `trailing` slots after them are emptied.
    pub fn set_images(
        &mut self,
        stage: Stage,
        start: u32,
        count: u32,
        trailing: u32,
        images: Option<&[ImageView<'_, Resource<B>>]>,
    ) -> Result<(), String> {
        let all = count
            .checked_add(trailing)
            .ok_or("images past 32 bits of slots")?;
        let slots = taken(&mut self.images[stage as usize], start, all, "images")?;
        // As many are given as `count` says.
        let without = &mut self.without_image[stage as usize];
        for (at, slot) in slots.iter_mut().enumerate() {
            let given = images.and_then(|i| i.get(at));
            *slot = given.and_then(|i| {
                Some(Image {
                    resource: Arc::clone(i.resource?),
                    format: i.format,
                    shader_access: i.shader_access,
                    u: i.u,
                })
            });
            let bit = unit(start + at as u32);
            match at < count as usize && slot.is_none() {
                true => *without |= bit,
                false => *without &= !bit,
            }
        }
        Ok(())
    }

    /// `set_vertex_buffers`: the buffers given, in order, and no others.
    pub fn set_vertex(&mut self, buffers: &[VertexBuffer<'_, Resource<B>>]) -> Result<(), String> {
        if buffers.iter().any(|b| b.is_user_buffer) {
            return Err("a vertex stream in client memory (the screen reports none)".into());
        }
        self.vertex = buffers
            .iter()
            .map(|b| {
                Some(Vertex {
                    resource: Arc::clone(b.buffer.resource?),
                    offset: b.buffer_offset,
                })
            })
            .collect();
        Ok(())
    }
}
