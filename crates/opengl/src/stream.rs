//! Stream output (transform feedback) in the stage helper's terms: what a program streams and how its
//! outputs are named, which the helper writes to the bound buffers as compute work before the draw
//! (`StreamOutAsCompute`).

use wcontainers_gpu::{
    STORAGE_WORD, reflect::Interpolation, reflect::ScalarKind, reflect::StageValue,
    reflect::SystemValue,
};
use wcontainers_nir::mesa::StreamedOutputs;
use wcontainers_shaders::stage::{STREAM_BUFFERS, StreamOutput, StreamOutputEntry};

/// The semantics the driver names a vertex program's outputs by in the stage helper's terms: a
/// value at a location (its index the location), and the position.
const LOCATION_SEMANTIC: &str = "LOCATION";
const POSITION_SEMANTIC: &str = "POSITION";
/// Components of one location.
const LOCATION_COMPONENTS: u32 = naga::VectorSize::Quad as u32;

/// The stage helper's declaration of the outputs st/mesa streams, each buffer's elements in
/// offset order with the gaps between them named as gaps.
pub fn declaration(streamed: &StreamedOutputs) -> StreamOutput {
    let mut sorted = streamed.outputs.clone();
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
    StreamOutput {
        entries,
        strides: streamed.strides,
    }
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
    if let naga::TypeInner::Struct { members, .. } = &module.types[result.ty].inner {
        members.iter().for_each(|m| note(&m.binding, m.ty));
    }
    values
}

#[cfg(test)]
mod tests {
    use super::*;
    use wcontainers_nir::mesa::StreamedOutput;

    /// What is streamed is declared buffer by buffer in the order of its place there, whatever order it is given in, each gap
    /// before it four components at most at a time.
    #[test]
    fn a_declaration_goes_through_each_buffer_in_order() {
        let of =
            |buffer, offset, location: Option<u32>, first_component, components| StreamedOutput {
                buffer,
                offset,
                location: location.unwrap_or(9),
                position: location.is_none(),
                first_component,
                components,
            };
        let outputs = vec![
            of(1, 40, Some(3), 1, 2),
            of(0, 28, Some(5), 0, 4),
            of(1, 4, None, 0, 3),
            of(0, 0, Some(2), 2, 1),
        ];
        let strides = [44, 48, 0, 0];
        let made = declaration(&StreamedOutputs { outputs, strides });
        assert_eq!(made.strides, [44, 48, 0, 0]);
        let entry = |e: &StreamOutputEntry| {
            let named = e.semantic.as_ref().map(ToString::to_string);
            let place = (e.semantic_index, e.start_component, e.component_count);
            (e.stream, e.slot, named, place)
        };
        let gap = |slot, count| (0, slot, None, (0, 0, count));
        let place = |slot, name: &str, index, first, count| {
            (0, slot, Some(name.to_string()), (index, first, count))
        };
        let want = [
            place(0, LOCATION_SEMANTIC, 2, 2, 1),
            gap(0, 4),
            gap(0, 2),
            place(0, LOCATION_SEMANTIC, 5, 0, 4),
            gap(1, 1),
            place(1, POSITION_SEMANTIC, 0, 0, 3),
            gap(1, 4),
            gap(1, 2),
            place(1, LOCATION_SEMANTIC, 3, 1, 2),
        ];
        assert_eq!(made.entries.iter().map(entry).collect::<Vec<_>>(), want);
    }

    /// Each of four buffers has its own gaps, as many as four of them have values in.
    #[test]
    fn each_buffer_of_four_has_its_own_gaps() {
        let of = |buffer: u32, offset| StreamedOutput {
            buffer,
            offset,
            location: buffer,
            position: false,
            first_component: 0,
            components: 1,
        };
        // Of buffer n, one value after n words and one after two more.
        let outputs = (0..4).flat_map(|n| [of(n, 4 * n), of(n, 4 * n + 12)]);
        let made = declaration(&StreamedOutputs {
            outputs: outputs.collect(),
            strides: [32; 4],
        });
        for slot in 0..4u8 {
            let own = made.entries.iter().filter(|e| e.slot == slot);
            let own = own.map(|e| (e.semantic.is_some(), e.component_count));
            let mut want = vec![(true, 1), (false, 2), (true, 1)];
            if slot != 0 {
                want.insert(0, (false, slot));
            }
            assert_eq!(own.collect::<Vec<_>>(), want, "buffer {slot}");
        }
    }

    /// A program's outputs are named by their locations, but the position, with the components and the kind of each; a geometry
    /// program's, named otherwise, are given the same names.
    #[test]
    fn outputs_are_named_by_where_they_are() {
        let source = "struct Out {
    @location(3) @interpolate(flat) whole: vec2<u32>,
    @builtin(position) place: vec4<f32>,
    @location(1) one: f32,
    @location(6) @interpolate(flat) signed: vec3<i32>,
}
@vertex fn main() -> Out {
    return Out(vec2<u32>(1u), vec4<f32>(0.0), 1.0, vec3<i32>(2));
}";
        let module = naga::front::wgsl::parse_str(source).expect("a program");
        let mut values = outputs(&module);
        let named = |values: &[StageValue]| -> Vec<_> {
            let of = |v: &StageValue| (v.semantic.to_string(), v.semantic_index);
            values.iter().map(of).collect()
        };
        let place = |name: &str, index| (name.to_string(), index);
        let want = [
            place(LOCATION_SEMANTIC, 3),
            place(POSITION_SEMANTIC, 0),
            place(LOCATION_SEMANTIC, 1),
            place(LOCATION_SEMANTIC, 6),
        ];
        assert_eq!(named(&values), want);
        let places: Vec<_> = values.iter().map(|v| (v.register, v.location)).collect();
        assert_eq!(places, [(3, 3), (0, 0), (1, 1), (6, 6)]);
        let shapes: Vec<_> = values.iter().map(|v| (v.mask, v.scalar)).collect();
        let shape = |mask, scalar| (mask, scalar);
        assert_eq!(
            shapes,
            [
                shape(0b11, ScalarKind::Uint),
                shape(0b1111, ScalarKind::Float),
                shape(0b1, ScalarKind::Float),
                shape(0b111, ScalarKind::Sint),
            ]
        );
        for value in &mut values {
            (value.semantic, value.semantic_index) = ("OTHER".into(), 77);
        }
        name_outputs(&mut values);
        assert_eq!(named(&values), want);
    }
}
