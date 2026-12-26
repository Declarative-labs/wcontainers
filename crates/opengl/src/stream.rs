//! Stream output (transform feedback) in the stage helper's terms: what a program streams and how its
//! outputs are named, which the helper writes to the bound buffers as compute work before the draw
//! (`StreamOutAsCompute`).

use wcontainers_gpu::{
    STORAGE_WORD, reflect::Interpolation, reflect::ScalarKind, reflect::StageValue,
    reflect::SystemValue,
};
use wcontainers_nir::mesa::StreamedOutput;
use wcontainers_shaders::stage::{STREAM_BUFFERS, StreamOutput, StreamOutputEntry};

/// The semantics the driver names a vertex program's outputs by in the stage helper's terms: a
/// value at a location (its index the location), and the position.
const LOCATION_SEMANTIC: &str = "LOCATION";
const POSITION_SEMANTIC: &str = "POSITION";
/// Components of one location.
const LOCATION_COMPONENTS: u32 = naga::VectorSize::Quad as u32;

/// The stage helper's declaration of the outputs st/mesa streams, each buffer's elements in
/// offset order with the gaps between them named as gaps.
pub fn declaration(outputs: &[StreamedOutput], strides: [u32; STREAM_BUFFERS]) -> StreamOutput {
    let mut sorted = outputs.to_vec();
    sorted.sort_unstable_by_key(|o| (o.buffer, o.offset));
    let mut entries = Vec::new();
    let mut ends = [0u32; STREAM_BUFFERS];
    let word = STORAGE_WORD as u32;
    for o in sorted {
        let slot = o.buffer as usize;
        let mut gap = o.offset.saturating_sub(ends[slot]) / word;
        while gap > 0 {
            let count = gap.min(LOCATION_COMPONENTS);
            entries.push(StreamOutputEntry {
                stream: 0,
                semantic: None,
                semantic_index: 0,
                start_component: 0,
                component_count: count as u8,
                slot: o.buffer as u8,
            });
            gap -= count;
        }
        let (semantic, index) = if o.position {
            (POSITION_SEMANTIC, 0)
        } else {
            (LOCATION_SEMANTIC, o.location)
        };
        entries.push(StreamOutputEntry {
            stream: 0,
            semantic: Some(semantic.into()),
            semantic_index: index,
            start_component: o.first_component,
            component_count: o.components,
            slot: o.buffer as u8,
        });
        ends[slot] = o.offset + u32::from(o.components) * word;
    }
    StreamOutput { entries, strides }
}

/// A geometry program's outputs, as the shaders crate reflects them, named as [`declaration`]
/// names streamed values: the position, and every other value by its location.
pub fn name_outputs(outputs: &mut [StageValue]) {
    for value in outputs {
        let (semantic, index) = match value.system {
            Some(SystemValue::Position) => (POSITION_SEMANTIC, 0),
            _ => (LOCATION_SEMANTIC, value.location),
        };
        value.semantic = semantic.into();
        value.semantic_index = index;
    }
}

/// A converted vertex program's outputs in the stage helper's terms (`declaration`'s names).
pub fn outputs(module: &naga::Module) -> Vec<StageValue> {
    let mut values = Vec::new();
    let Some(result) = module
        .entry_points
        .first()
        .and_then(|e| e.function.result.as_ref())
    else {
        return values;
    };
    let mut note = |binding: &Option<naga::Binding>, ty: naga::Handle<naga::Type>| {
        let (components, scalar) = match module.types[ty].inner {
            naga::TypeInner::Vector { size, scalar } => (size as u32, scalar.kind),
            naga::TypeInner::Scalar(scalar) => (1, scalar.kind),
            _ => (LOCATION_COMPONENTS, naga::ScalarKind::Float),
        };
        let scalar = match scalar {
            naga::ScalarKind::Sint => ScalarKind::Sint,
            naga::ScalarKind::Uint => ScalarKind::Uint,
            _ => ScalarKind::Float,
        };
        let (semantic, index, system) = match binding {
            Some(naga::Binding::BuiltIn(naga::BuiltIn::Position { .. })) => {
                (POSITION_SEMANTIC, 0, Some(SystemValue::Position))
            }
            Some(naga::Binding::Location { location, .. }) => (LOCATION_SEMANTIC, *location, None),
            _ => return,
        };
        values.push(StageValue {
            semantic: semantic.into(),
            semantic_index: index,
            register: index,
            mask: ((1u32 << components) - 1) as u8,
            scalar,
            interpolation: Interpolation::Perspective,
            system,
            location: index,
            component: 0,
            stream: 0,
        });
    };
    match &module.types[result.ty].inner {
        naga::TypeInner::Struct { members, .. } => {
            members.iter().for_each(|m| note(&m.binding, m.ty));
        }
        _ => note(&result.binding, result.ty),
    }
    values
}
