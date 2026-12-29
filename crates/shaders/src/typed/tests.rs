//! The functions written for a typed buffer another route hands over, run on the CPU ([`crate::evaluator`]).

use super::*;
use crate::evaluator::{Machine, parts, u};
use alloc::vec;
use wcontainers_gpu::format::Format;
use wcontainers_gpu::reflect::{HelperValue, ReflectedBinding, SourceStage, StageExtras};

/// Each stand-in becomes its own function: the element read, the element written, the view's length and the atomic
/// operation, all from the view's place on; one named that the module does not have is malformed.
#[test]
fn each_stand_in_becomes_its_own_function() {
    let first = SLOT_KINDS[SlotKind::Storage as usize].first_binding;
    let text = format!(
        "@group(0) @binding({}) var<storage, read_write> counts: array<u32>;
         fn read(index: u32) -> vec4<u32> {{ return vec4<u32>(); }}
         fn write(index: u32, value: vec4<u32>) {{}}
         fn long() -> u32 {{ return 0u; }}
         fn least(index: u32, value: u32) -> u32 {{ return 0u; }}
         fn more(index: u32, value: u32) -> u32 {{ return 0u; }}
         fn most(index: u32, value: u32) -> u32 {{ return 0u; }}
         @compute @workgroup_size(1) fn {ENTRY_POINT}() {{
             _ = read(0u); write(0u, vec4<u32>()); _ = long(); _ = least(0u, 0u);
         }}",
        first + 3
    );
    let given = naga::front::wgsl::parse_str(&text).expect("parses");
    let function = |name: &str| {
        let mut all = given.functions.iter();
        let found = all.find(|(_, f)| f.name.as_deref() == Some(name));
        found.expect("a function").0
    };
    let variant = VariantKey {
        texel_buffers: TexelBufferRoute::Storage,
        storage_formats: vec![(1, Format::Rgba8Unorm), (3, Format::R32Uint)],
        ..Default::default()
    };
    let bare = Reflection {
        stage: SourceStage::Compute,
        inputs: Vec::new(),
        outputs: Vec::new(),
        bindings: vec![ReflectedBinding {
            kind: SlotKind::Storage,
            space: 0,
            register: 3,
            count: 1,
            set: 0,
            binding: first + 3,
            added: None,
            stride: 0,
        }],
        helpers: Vec::new(),
        helper_size: 0,
        sampled_pairs: Vec::new(),
        extras: StageExtras::None,
        slow_paths: Vec::new(),
    };
    let counts = TypedBuffer {
        global: given.global_variables.iter().next().expect("the buffer").0,
        kind: ScalarKind::Uint,
        load: Some(function("read")),
        store: Some(function("write")),
        length: Some(function("long")),
        atomics: vec![(TypedAtomic::Min, function("least"))],
    };
    let (mut m, mut reflection) = (given.clone(), bare.clone());
    buffers(&mut m, &mut reflection, &variant, &[counts]).expect("written");
    crate::validate(&m).expect("validates");
    let values: Vec<_> = reflection.helpers.iter().map(|h| h.value).collect();
    let view = HelperValue::TexelBufferView {
        set: 0,
        binding: first + 3,
    };
    assert_eq!(values, [view]);

    // Two words before the view's four elements, and one after them.
    let name = |stand_in: &str| {
        m.functions[function(stand_in)]
            .name
            .clone()
            .expect("a name")
    };
    let mut machine = Machine::new(&m);
    let place = crate::evaluator::Value::Parts(vec![parts(u, &[8, 4])]);
    machine.set(crate::build::HELPERS, place);
    machine.set("counts", parts(u, &[90, 91, 10, 11, 12, 13, 92]));
    assert_eq!(machine.run(&name("long"), vec![]), Some(u(4)));
    assert_eq!(
        machine.run(&name("read"), vec![u(1)]),
        Some(parts(u, &[11, 0, 0, 1]))
    );
    let value = parts(u, &[55, 56, 57, 58]);
    assert_eq!(machine.run(&name("write"), vec![u(2), value.clone()]), None);
    machine.run(&name("write"), vec![u(4), value]);
    assert_eq!(machine.run(&name("least"), vec![u(3), u(7)]), Some(u(13)));
    assert_eq!(machine.run(&name("least"), vec![u(0), u(77)]), Some(u(10)));
    let left = machine.global("counts").words();
    assert_eq!(left, [90, 91, 10, 11, 55, 7, 92]);

    // With no binding listed for the buffer it has no elements, and the program needs no view of it.
    let (mut m, mut reflection) = (given.clone(), bare.clone());
    reflection.bindings.clear();
    let counts = TypedBuffer {
        global: given.global_variables.iter().next().expect("the buffer").0,
        kind: ScalarKind::Uint,
        load: Some(function("read")),
        store: Some(function("write")),
        length: Some(function("long")),
        atomics: vec![(TypedAtomic::Min, function("least"))],
    };
    buffers(&mut m, &mut reflection, &variant, &[counts]).expect("written");
    crate::validate(&m).expect("validates");
    assert_eq!(reflection.helpers.len(), 0);
    let mut machine = Machine::new(&m);
    machine.set("counts", parts(u, &[90, 91, 92, 93]));
    assert_eq!(machine.run("long", vec![]), Some(u(0)));
    assert_eq!(machine.run("read", vec![u(0)]), Some(parts(u, &[0; 4])));
    let value = parts(u, &[55, 56, 57, 58]);
    assert_eq!(machine.run("write", vec![u(0), value]), None);
    assert_eq!(machine.run("least", vec![u(0), u(7)]), Some(u(0)));
    assert_eq!(machine.global("counts").words(), [90, 91, 92, 93]);

    // A function past the module's last.
    let mut longer = given.clone();
    let past = longer
        .functions
        .append(Function::default(), Span::UNDEFINED);
    // Each of the others is one the module has.
    let of = |place: usize| {
        let at = |n: usize, name: &str| if n == place { past } else { function(name) };
        TypedBuffer {
            global: given.global_variables.iter().next().expect("the buffer").0,
            kind: ScalarKind::Uint,
            load: Some(at(0, "read")),
            store: Some(at(1, "write")),
            length: Some(at(2, "long")),
            atomics: vec![
                (TypedAtomic::Min, at(3, "least")),
                (TypedAtomic::Add, at(4, "more")),
                (TypedAtomic::Max, at(5, "most")),
            ],
        }
    };
    for place in 0..6 {
        let (mut m, mut reflection) = (given.clone(), bare.clone());
        let made = buffers(&mut m, &mut reflection, &variant, &[of(place)]);
        assert_eq!(
            made,
            Err(ConvertError::Malformed(MALFORMED.into())),
            "{place}"
        );
    }
}

/// A stand-in takes what the function written for it takes: one with any argument of another type is malformed.
#[test]
fn a_stand_in_of_another_signature_is_malformed() {
    let first = SLOT_KINDS[SlotKind::Storage as usize].first_binding;
    let made = |takes: &str| {
        let text = format!(
            "@group(0) @binding({first}) var<storage, read_write> counts: array<u32>;
             fn write({takes}) {{}}
             @compute @workgroup_size(1) fn {ENTRY_POINT}() {{}}"
        );
        let mut m = naga::front::wgsl::parse_str(&text).expect("parses");
        let store = m.functions.iter().next().expect("a function").0;
        let typed = TypedBuffer {
            global: m.global_variables.iter().next().expect("the buffer").0,
            kind: ScalarKind::Uint,
            load: None,
            store: Some(store),
            length: None,
            atomics: Vec::new(),
        };
        let variant = VariantKey {
            texel_buffers: TexelBufferRoute::Storage,
            storage_formats: vec![(0, Format::R32Uint)],
            ..Default::default()
        };
        let mut reflection = Reflection {
            stage: SourceStage::Compute,
            inputs: Vec::new(),
            outputs: Vec::new(),
            bindings: vec![ReflectedBinding {
                kind: SlotKind::Storage,
                space: 0,
                register: 0,
                count: 1,
                set: 0,
                binding: first,
                added: None,
                stride: 0,
            }],
            helpers: Vec::new(),
            helper_size: 0,
            sampled_pairs: Vec::new(),
            extras: StageExtras::None,
            slow_paths: Vec::new(),
        };
        buffers(&mut m, &mut reflection, &variant, &[typed])
    };
    assert_eq!(made("index: u32, value: vec4<u32>"), Ok(()));
    let malformed = Err(ConvertError::Malformed(MALFORMED.into()));
    for takes in [
        "index: i32, value: vec4<u32>",
        "index: u32, value: vec4<i32>",
        "index: u32",
    ] {
        assert_eq!(made(takes), malformed, "{takes}");
    }
}
