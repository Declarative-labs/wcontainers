//! Stream output (transform feedback) targets as the Gallium trait's `StreamOutputTarget` kind: a
//! range of a buffer resource and the word that keeps how much of it is filled while it is not
//! bound (`create_stream_output_target`), and the targets a context binds
//! (`set_stream_output_targets`), which the shaders crate's stage helper writes a draw's outputs
//! to as compute work before the draw (`StreamOutAsCompute`). Given back to the back end when the
//! last handle goes.

use std::sync::Arc;

use wcontainers_gpu::{
    Gpu, Object, STORAGE_WORD, resource::BufferDesc, resource::BufferRange, resource::BufferUsage,
    resource::MapIntent, resource::WriteMode,
};
use wcontainers_shaders::stage::{STREAM_BUFFERS, STREAM_FILLED_WORDS, StreamTargets};

use crate::resources::Resource;
use crate::states::{Retired, retire};

/// Gallium's offset asking a target to go on from where it was filled to.
const APPEND: u32 = u32::MAX;

/// What the filled sizes' words are made for: written by the stage helper, copied between a
/// target's word and the context's block, and read back for the queries that count them.
const COUNTER_USAGE: BufferUsage = BufferUsage::STORAGE
    .union(BufferUsage::COPY_SRC)
    .union(BufferUsage::COPY_DST)
    .union(BufferUsage::READ_BACK);

/// One stream output target: `size` bytes of a buffer resource from `offset`.
pub struct StreamTarget<B: Gpu> {
    resource: Arc<Resource<B>>,
    retired: Retired<B>,
    offset: u32,
    size: u32,
    /// The bytes written from the bound range's start while the target is not bound, one word.
    filled: B::Buffer,
    /// Bytes from the bound range's start (the target's offset down to the storage alignment) to
    /// the target's offset.
    lead: u64,
}

impl<B: Gpu> Drop for StreamTarget<B> {
    /// Its word goes when the device is next used; its resource goes with its last handle.
    fn drop(&mut self) {
        retire(&self.retired, Object::Buffer(self.filled.clone()));
    }
}

impl<B: Gpu> StreamTarget<B> {
    /// The range the stage helper writes: from the target's offset down to the storage
    /// alignment, to its end.
    fn range(&self) -> Result<BufferRange<&B::Buffer>, &'static str> {
        Ok(BufferRange {
            buffer: self
                .resource
                .buffer()
                .ok_or("stream output into a texture")?,
            offset: u64::from(self.offset) - self.lead,
            size: self.lead + u64::from(self.size),
        })
    }
}

/// `create_stream_output_target`: `size` bytes of the buffer `resource` from `offset`, filled to
/// nothing yet (its word holds the lead, where the stage helper starts writing).
pub fn create<B: Gpu>(
    backend: &mut B,
    retired: &Retired<B>,
    resource: &Arc<Resource<B>>,
    offset: u32,
    size: u32,
) -> Result<StreamTarget<B>, String> {
    if resource.buffer().is_none() {
        return Err("a stream output target in a texture".into());
    }
    let align = u64::from(backend.caps().limits.min_storage_offset_alignment);
    let lead = u64::from(offset) % align;
    let filled = backend
        .create_buffer(&BufferDesc {
            size: STORAGE_WORD,
            usage: COUNTER_USAGE,
            intent: MapIntent::Rarely,
        })
        .map_err(|e| format!("a stream output target: {e:?}"))?;
    let bytes = u32::try_from(lead).map_err(|_| "a stream output target's lead")?;
    backend.write_buffer(&filled, 0, &bytes.to_le_bytes(), WriteMode::Ordered);
    Ok(StreamTarget {
        resource: resource.clone(),
        retired: retired.clone(),
        offset,
        size,
        filled,
        lead,
    })
}

/// The targets a context binds, and the stage helper's block of filled sizes and statistics,
/// which holds theirs while they are bound.
pub struct Streams<B: Gpu> {
    targets: [Option<Arc<StreamTarget<B>>>; STREAM_BUFFERS],
    filled: Option<B::Buffer>,
}

impl<B: Gpu> Default for Streams<B> {
    fn default() -> Self {
        Streams {
            targets: Default::default(),
            filled: None,
        }
    }
}

/// The block of filled sizes and statistics.
fn block<B: Gpu>(backend: &mut B) -> Result<B::Buffer, String> {
    backend
        .create_buffer(&BufferDesc {
            size: STREAM_FILLED_WORDS as u64 * STORAGE_WORD,
            usage: COUNTER_USAGE,
            intent: MapIntent::Rarely,
        })
        .map_err(|e| format!("stream output's block: {e:?}"))
}

/// The whole of the block `filled`, as the stage helper takes it.
fn whole<B: Gpu>(filled: &B::Buffer) -> BufferRange<&B::Buffer> {
    BufferRange {
        buffer: filled,
        offset: 0,
        size: STREAM_FILLED_WORDS as u64 * STORAGE_WORD,
    }
}

impl<B: Gpu> Streams<B> {
    /// The stage helper's block, which holds the statistics of the draw it ran last.
    pub fn statistics(&self) -> Result<&B::Buffer, String> {
        Ok(self.filled.as_ref().ok_or("stream output's block")?)
    }

    /// Whether any target is bound.
    pub fn active(&self) -> bool {
        self.targets.iter().any(Option::is_some)
    }

    /// Where the stage helper writes one draw's outputs.
    pub fn targets(&self) -> Result<StreamTargets<'_, B>, String> {
        let filled = self
            .filled
            .as_ref()
            .ok_or("stream output without its block")?;
        let mut buffers = [const { None }; STREAM_BUFFERS];
        for (slot, target) in buffers.iter_mut().zip(&self.targets) {
            if let Some(target) = target {
                *slot = Some(target.range()?);
            }
        }
        Ok(StreamTargets {
            buffers,
            filled: whole::<B>(filled),
        })
    }

    /// Where the stage helper counts one draw's primitives while no target is bound: no buffer,
    /// and the block (made at the first such draw).
    pub fn counted(&mut self, backend: &mut B) -> Result<StreamTargets<'_, B>, String> {
        if self.filled.is_none() {
            self.filled = Some(block(backend)?);
        }
        let filled = self.filled.as_ref().ok_or("stream output's block")?;
        Ok(StreamTargets {
            buffers: [const { None }; STREAM_BUFFERS],
            filled: whole::<B>(filled),
        })
    }

    /// `set_stream_output_targets`, after the open pass is closed: each target unbound keeps its
    /// filled size in its own word; each bound goes on from it (`APPEND`) or starts at the offset
    /// given, slot by slot; the slots past `new` are unbound.
    pub fn set(
        &mut self,
        backend: &mut B,
        new: &[Option<&Arc<StreamTarget<B>>>],
        offsets: &[u32],
    ) -> Result<(), String> {
        if new.len() > STREAM_BUFFERS {
            return Err(format!("{} stream output targets", new.len()));
        }
        if self.filled.is_none() && new.iter().any(Option::is_some) {
            self.filled = Some(block(backend)?);
        }
        let word = |slot: usize| slot as u64 * STORAGE_WORD;
        // Every one is kept before any goes on: a target may change its slot.
        for (slot, old) in self.targets.iter().enumerate() {
            if let (Some(filled), Some(old)) = (&self.filled, old) {
                backend.copy_buffer(filled, word(slot), &old.filled, 0, STORAGE_WORD);
            }
        }
        for (slot, bound) in self.targets.iter_mut().enumerate() {
            *bound = new.get(slot).copied().flatten().cloned();
            let (Some(target), Some(filled)) = (bound.as_ref(), &self.filled) else {
                continue;
            };
            match *offsets.get(slot).ok_or("a target without its offset")? {
                APPEND => {
                    backend.copy_buffer(&target.filled, 0, filled, word(slot), STORAGE_WORD);
                }
                start => {
                    let bytes = u32::try_from(target.lead + u64::from(start))
                        .map_err(|_| "a stream output offset past 32 bits")?;
                    let bytes = bytes.to_le_bytes();
                    backend.write_buffer(filled, word(slot), &bytes, WriteMode::Ordered);
                }
            }
        }
        Ok(())
    }

    /// Gives the block back, with the context, whose targets go with it.
    pub fn release(&mut self, retired: &Retired<B>) {
        if let Some(filled) = self.filled.take() {
            retire(retired, Object::Buffer(filled));
        }
    }
}
