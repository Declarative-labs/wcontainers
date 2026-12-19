//! Compute programs on typed buffers read as storage buffers (`TexelBufferRoute::Storage`) and on
//! structured buffers, built on Linux (tests/linux/dxil.hlsl), run on a WebGPU device (lavapipe on
//! the build machines, decision D6 of the graphics brief): their atomic operations, their stores in
//! either branch of an if and their float to integer conversions give the values HLSL's and
//! Direct3D's rules give, worked out here apart from the conversion.

#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;
use wcontainers_gpu::{
    Gpu, MAX_BINDING_SETS, StandaloneGpu, draw::DispatchCall, draw::DispatchGroups, format::Format,
    reflect::HELPER_SET, reflect::HelperValue, reflect::ReflectedBinding, reflect::SLOT_KINDS,
    reflect::SlotKind, reflect::SourceStage, reflect::TEXEL_BUFFER_TEXTURE_WIDTH,
    reflect::TexelBufferRoute, reflect::VariantKey, resource::BindingEntry,
    resource::BindingResource, resource::BufferDesc, resource::BufferRange, resource::BufferUsage,
    resource::Extent, resource::MapIntent, resource::Origin, resource::ReadSource,
    resource::TextureDesc, resource::TextureDimension, resource::TextureRegion,
    resource::TextureUsage, resource::TextureViewDesc, resource::ViewDimension,
    resource::WriteMode, shader::Program, shader::ShaderStage, shader::StageSet,
};
use wcontainers_gpu_webgpu::{WebGpu, WebGpuConfig};
use wcontainers_shaders::typed::{self, TypedAtomic, TypedBuffer};
use wcontainers_shaders::{Converted, Source, convert};

mod forms;

/// A view's words before the dispatch, at its storage register; whether it is a typed buffer of a
/// 32-bit format (one word an element).
struct View {
    register: u32,
    words: Vec<u32>,
    typed: bool,
}

/// Runs `name` (tests/linux) with its typed buffers of `formats` read as storage buffers, one group
/// of invocations; gives each view's words after it.
fn run(name: &str, formats: &[(u32, Format)], views: &[View]) -> Vec<Vec<u32>> {
    let bytes = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/linux/{name}.dxil")),
    )
    .expect(name);
    let key = VariantKey {
        texel_buffers: TexelBufferRoute::Storage,
        storage_formats: formats.to_vec(),
        ..Default::default()
    };
    let c = convert(Source::Dxil(&bytes), &key, None).unwrap_or_else(|e| panic!("{name}: {e}"));
    run_converted(name, &c, views)
}

/// Runs the converted program `c` (named `name` in messages) as [`run`] does.
fn run_converted(name: &str, c: &Converted, views: &[View]) -> Vec<Vec<u32>> {
    run_with_constants(name, c, views, &[])
}

/// Runs `c` as [`run_converted`] does, with each constant buffer of `constants` (its register and
/// words) bound where the program reads it.
fn run_with_constants(
    name: &str,
    c: &Converted,
    views: &[View],
    constants: &[(u32, Vec<u32>)],
) -> Vec<Vec<u32>> {
    run_placed(name, c, views, constants, &[])
}

/// Runs `c` as [`run_with_constants`] does, each typed buffer of `places` (its register, the words
/// of its buffer before it and its element count) placed so in its buffer; the others from their
/// buffer's start, as many elements as its words.
fn run_placed(
    name: &str,
    c: &Converted,
    views: &[View],
    constants: &[(u32, Vec<u32>)],
    places: &[(u32, u32, u32)],
) -> Vec<Vec<u32>> {
    let mut b = <WebGpu as StandaloneGpu>::new(WebGpuConfig {
        backends: wgpu::Backends::PRIMARY,
        lavapipe: true,
        software: false,
        required: wgpu::Features::empty(),
        without: wgpu::Features::empty(),
    })
    .expect("a WebGPU device (lavapipe where VK_DRIVER_FILES names it)");
    let usage = BufferUsage::STORAGE | BufferUsage::COPY_SRC | BufferUsage::COPY_DST;
    let buffers: Vec<_> = views
        .iter()
        .map(|v| {
            let bytes: Vec<u8> = v.words.iter().flat_map(|w| w.to_le_bytes()).collect();
            let buffer = b
                .create_buffer(&BufferDesc {
                    size: bytes.len() as u64,
                    usage,
                    intent: MapIntent::Rarely,
                })
                .expect("create_buffer");
            b.write_buffer(&buffer, 0, &bytes, WriteMode::Ordered);
            buffer
        })
        .collect();
    let view_at = |set: u32, binding: u32| {
        let r = c
            .reflection
            .bindings
            .iter()
            .find(|r| (r.set, r.binding) == (set, binding))
            .unwrap_or_else(|| panic!("{name}: no binding {set} {binding}"));
        assert!(
            matches!(r.kind, SlotKind::Storage | SlotKind::Texture),
            "{name}: {r:?}"
        );
        views
            .iter()
            .position(|v| v.register == r.register)
            .unwrap_or_else(|| panic!("{name}: no view at register {}", r.register))
    };
    // Each typed buffer's place in its buffer (from its start) and its element count.
    let mut helper_bytes = vec![0u8; c.reflection.helper_size as usize];
    for h in &c.reflection.helpers {
        let HelperValue::TexelBufferView { set, binding } = h.value else {
            panic!("{name}: an unexpected helper value {:?}", h.value);
        };
        let v = &views[view_at(set, binding)];
        assert!(
            v.typed,
            "{name}: register {} is no typed buffer",
            v.register
        );
        let (first, length) = places
            .iter()
            .find(|p| p.0 == v.register)
            .map_or((0, v.words.len() as u32), |p| (4 * p.1, p.2));
        let at = h.offset as usize;
        helper_bytes[at..at + 4].copy_from_slice(&first.to_le_bytes());
        helper_bytes[at + 4..at + 8].copy_from_slice(&length.to_le_bytes());
    }
    let constant_buffers: Vec<_> = constants
        .iter()
        .map(|(register, words)| {
            let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
            let buffer = b
                .create_buffer(&BufferDesc {
                    size: bytes.len() as u64,
                    usage: BufferUsage::UNIFORM | BufferUsage::COPY_DST,
                    intent: MapIntent::Rarely,
                })
                .expect("create_buffer");
            b.write_buffer(&buffer, 0, &bytes, WriteMode::Ordered);
            (*register, buffer, bytes.len() as u64)
        })
        .collect();
    // The variable bound at `r`: whether it is an image, and whether the program writes it.
    let module = &c.modules[0].module;
    let bound = |r: &ReflectedBinding| {
        let (_, g) = module
            .global_variables
            .iter()
            .find(|(_, g)| {
                g.binding
                    .as_ref()
                    .is_some_and(|b| (b.group, b.binding) == (r.set, r.binding))
            })
            .unwrap_or_else(|| panic!("{name}: no variable bound as {r:?}"));
        match (&module.types[g.ty].inner, g.space) {
            (naga::TypeInner::Image { .. }, _) => (true, false),
            (_, naga::AddressSpace::Storage { access }) => {
                (false, access.contains(naga::StorageAccess::STORE))
            }
            (_, space) => panic!("{name}: {r:?} in {space:?}"),
        }
    };
    // A typed buffer read through a texture (`TexelBufferRoute::Texture`): an `R32Uint` texture of
    // its words, word e at texel (e % width, e / width), as a front copies it.
    let mut textures: Vec<_> = views.iter().map(|_| None).collect();
    for r in &c.reflection.bindings {
        if r.kind == SlotKind::Uniform || !bound(r).0 {
            continue;
        }
        let i = view_at(r.set, r.binding);
        let n = views[i].words.len() as u32;
        let (width, height) = (
            n.min(TEXEL_BUFFER_TEXTURE_WIDTH),
            n.div_ceil(TEXEL_BUFFER_TEXTURE_WIDTH),
        );
        let mut words = views[i].words.clone();
        words.resize((width * height) as usize, 0);
        let texels: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        let texture = b
            .create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format: Format::R32Uint,
                width,
                height,
                depth_or_layers: 1,
                mip_levels: 1,
                samples: 1,
                usage: TextureUsage::SAMPLE | TextureUsage::COPY_DST,
                cube: false,
                reinterpret: false,
            })
            .expect("create_texture");
        let view = b
            .create_view(
                &texture,
                &TextureViewDesc {
                    format: Format::R32Uint,
                    dimension: ViewDimension::D2,
                    base_mip: 0,
                    mip_count: 1,
                    base_layer: 0,
                    layer_count: 1,
                    stencil: false,
                },
            )
            .expect("create_view");
        b.write_texture(
            &TextureRegion {
                texture: &texture,
                mip: 0,
                layer: 0,
                origin: Origin::default(),
                stencil: false,
            },
            Extent {
                width,
                height,
                depth_or_layers: 1,
            },
            &texels,
            width * 4,
            height,
            WriteMode::Ordered,
        );
        textures[i] = Some((texture, view));
    }
    let mut sets: Vec<(u32, Vec<BindingEntry<'_, WebGpu>>)> = Vec::new();
    for r in &c.reflection.bindings {
        if r.kind == SlotKind::Uniform {
            let (_, buffer, size) = constant_buffers
                .iter()
                .find(|(register, ..)| *register == r.register)
                .unwrap_or_else(|| panic!("{name}: no constant buffer at register {}", r.register));
            let entry = BindingEntry {
                binding: r.binding,
                stages: StageSet::COMPUTE,
                resource: BindingResource::UniformBuffer(BufferRange {
                    buffer,
                    offset: 0,
                    size: *size,
                }),
            };
            match sets.iter_mut().find(|(s, _)| *s == r.set) {
                Some((_, entries)) => entries.push(entry),
                None => sets.push((r.set, vec![entry])),
            }
            continue;
        }
        let i = view_at(r.set, r.binding);
        let resource = match bound(r) {
            (true, _) => BindingResource::Texture(&textures[i].as_ref().expect("a texture").1),
            (false, writable) => BindingResource::StorageBuffer {
                range: BufferRange {
                    buffer: &buffers[i],
                    offset: 0,
                    size: 4 * views[i].words.len() as u64,
                },
                writable,
            },
        };
        let entry = BindingEntry {
            binding: r.binding,
            stages: StageSet::COMPUTE,
            resource,
        };
        match sets.iter_mut().find(|(s, _)| *s == r.set) {
            Some((_, entries)) => entries.push(entry),
            None => sets.push((r.set, vec![entry])),
        }
    }
    let helper_buffer = (!helper_bytes.is_empty()).then(|| {
        let h = b
            .create_buffer(&BufferDesc {
                size: helper_bytes.len() as u64,
                usage: BufferUsage::UNIFORM | BufferUsage::COPY_DST,
                intent: MapIntent::Rarely,
            })
            .expect("create_buffer");
        b.write_buffer(&h, 0, &helper_bytes, WriteMode::Ordered);
        h
    });
    if let Some(h) = &helper_buffer {
        sets.push((
            HELPER_SET,
            vec![BindingEntry {
                binding: ShaderStage::helper_binding(ShaderStage::Compute),
                stages: StageSet::COMPUTE,
                resource: BindingResource::UniformBuffer(BufferRange {
                    buffer: h,
                    offset: 0,
                    size: helper_bytes.len() as u64,
                }),
            }],
        ));
    }
    let made: Vec<_> = sets
        .iter()
        .map(|(set, entries)| {
            (
                *set,
                b.create_binding_set(entries).expect("create_binding_set"),
            )
        })
        .collect();
    let mut bindings = [None; MAX_BINDING_SETS];
    for (set, s) in &made {
        bindings[*set as usize] = Some(s);
    }
    let shader = b.create_shader(&c.modules[0]).expect("create_shader");
    let program = b
        .create_program(&Program::Compute(&shader))
        .expect("create_program");
    b.dispatch(&DispatchCall {
        program: &program,
        bindings,
        immediates: &[],
        groups: DispatchGroups::Direct([1, 1, 1]),
    })
    .expect("dispatch");
    buffers
        .iter()
        .zip(views)
        .map(|(buffer, v)| {
            let mut out = vec![0u8; 4 * v.words.len()];
            b.read_back_now(
                &ReadSource::Buffer {
                    buffer,
                    offset: 0,
                    size: out.len() as u64,
                },
                &mut out,
            )
            .expect("read_back_now");
            out.chunks(4)
                .map(|w| u32::from_le_bytes(w.try_into().unwrap()))
                .collect()
        })
        .collect()
}

/// `cs_buffer_atomics`, sixteen invocations each on its own elements: each operation is the one
/// HLSL names, on its own buffer, and gives the element's value before it.
#[test]
fn atomics_on_typed_buffers_each_take_their_own_operation_and_buffer() {
    let words: Vec<u32> = (0..96).map(|k| 7 * k).collect();
    let others: Vec<u32> = (0..32).map(|k| 2 * k).collect();
    let signs: Vec<i32> = (0..32).map(|k| 10 - k).collect();
    let views = [
        View {
            register: 0,
            words: words.clone(),
            typed: true,
        },
        View {
            register: 1,
            words: others.clone(),
            typed: true,
        },
        View {
            register: 2,
            words: signs.iter().map(|&s| s as u32).collect(),
            typed: true,
        },
        View {
            register: 3,
            words: vec![0; 64],
            typed: false,
        },
    ];
    let formats = [
        (0, Format::R32Uint),
        (1, Format::R32Uint),
        (2, Format::R32Sint),
    ];
    let got = run("cs_buffer_atomics", &formats, &views);
    let (mut w, mut o, mut s) = (words.clone(), others.clone(), signs.clone());
    let mut returned = vec![0u32; 64];
    for i in 0..16u32 {
        let u = i as usize;
        w[u] += 1;
        let a = w[u + 16];
        w[u + 16] += 2;
        let b = w[u + 32];
        w[u + 32] = i + 5;
        let c = w[u + 48];
        if c == if i & 1 == 1 { (i + 48) * 7 } else { 0 } {
            w[u + 48] = i + 9;
        }
        o[u] += 3;
        w[u + 64] = w[u + 64].max(460);
        let old = s[u];
        s[u] -= 2;
        s[u + 16] = s[u + 16].min(4);
        o[u + 16] = o[u + 16].max(i);
        let d = w[u + 80];
        w[u + 80] |= 1 << i;
        returned[4 * u..4 * u + 4].copy_from_slice(&[a, b, c, (old as u32).wrapping_add(d)]);
    }
    assert_eq!(got[0], w, "words");
    assert_eq!(got[1], o, "others");
    assert_eq!(
        got[2],
        s.iter().map(|&v| v as u32).collect::<Vec<_>>(),
        "signs"
    );
    assert_eq!(got[3], returned, "returned");
}

/// `cs_buffer_atomics` as above, its `words` view placed 4 words into a buffer of 100 and 95 elements
/// long: each operation takes the element of the view's place plus its index, and the one at index 95
/// (invocation 15's or into `words[i + 80]`) is past the view's length, so it changes nothing and
/// gives zero. The buffer's first 4 words and its last stay as they were; the odd invocations'
/// compare-exchanges find what they expect, as above.
#[test]
fn atomics_on_a_typed_buffer_keep_to_the_views_place_and_length() {
    let (first, length) = (4usize, 95usize);
    // The view's element e holds 7 e, as in the test above; the words before it are apart.
    let buffer: Vec<u32> = (0..100u32)
        .map(|k| match k.checked_sub(first as u32) {
            Some(e) => 7 * e,
            None => 0xdead_0000 + k,
        })
        .collect();
    let others: Vec<u32> = (0..32).map(|k| 2 * k).collect();
    let signs: Vec<i32> = (0..32).map(|k| 10 - k).collect();
    let views = [
        View {
            register: 0,
            words: buffer.clone(),
            typed: true,
        },
        View {
            register: 1,
            words: others.clone(),
            typed: true,
        },
        View {
            register: 2,
            words: signs.iter().map(|&s| s as u32).collect(),
            typed: true,
        },
        View {
            register: 3,
            words: vec![0; 64],
            typed: false,
        },
    ];
    let formats = [
        (0, Format::R32Uint),
        (1, Format::R32Uint),
        (2, Format::R32Sint),
    ];
    let bytes = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/linux/cs_buffer_atomics.dxil"),
    )
    .expect("cs_buffer_atomics");
    let key = VariantKey {
        texel_buffers: TexelBufferRoute::Storage,
        storage_formats: formats.to_vec(),
        ..Default::default()
    };
    let c = convert(Source::Dxil(&bytes), &key, None).expect("converts");
    let got = run_placed(
        "cs_buffer_atomics",
        &c,
        &views,
        &[],
        &[(0, first as u32, length as u32)],
    );
    // The view's elements; an operation past its length does nothing and gives zero.
    let mut w = buffer.clone();
    let mut op = |e: usize, f: &dyn Fn(u32) -> u32| -> u32 {
        if e >= length {
            return 0;
        }
        let old = w[first + e];
        w[first + e] = f(old);
        old
    };
    let (mut o, mut s) = (others.clone(), signs.clone());
    let mut returned = vec![0u32; 64];
    for i in 0..16u32 {
        let u = i as usize;
        op(u, &|v| v + 1);
        let a = op(u + 16, &|v| v + 2);
        let b = op(u + 32, &|_| i + 5);
        let expected = if i & 1 == 1 { (i + 48) * 7 } else { 0 };
        let c = op(u + 48, &|v| if v == expected { i + 9 } else { v });
        o[u] += 3;
        op(u + 64, &|v| v.max(460));
        let old = s[u];
        s[u] -= 2;
        s[u + 16] = s[u + 16].min(4);
        o[u + 16] = o[u + 16].max(i);
        let d = op(u + 80, &|v| v | (1 << i));
        returned[4 * u..4 * u + 4].copy_from_slice(&[a, b, c, (old as u32).wrapping_add(d)]);
    }
    assert_eq!(w[..first], buffer[..first], "worked out");
    assert_eq!(w[first + length..], buffer[first + length..], "worked out");
    assert_eq!(got[0], w, "words");
    assert_eq!(got[1], o, "others");
    assert_eq!(
        got[2],
        s.iter().map(|&v| v as u32).collect::<Vec<_>>(),
        "signs"
    );
    assert_eq!(got[3], returned, "returned");
}

/// `cs_placed_views`, eight invocations: invocation i stores element i of `placed_read` plus 100 into
/// element i of `placed_written`. `placed_read` lies 3 words into a buffer of 12 and is 6 elements
/// long, so elements 6 and 7 read zero; `placed_written` lies 2 words into a buffer of 12 and is 7
/// elements long, so the store into element 7 is dropped. Every other word stays.
#[test]
fn loads_and_stores_of_a_typed_buffer_keep_to_the_views_place_and_length() {
    let read: Vec<u32> = (0..12).map(|k| 10 * k).collect();
    let written = vec![0xdead_beef; 12];
    let views = [
        View {
            register: 0,
            words: read.clone(),
            typed: true,
        },
        View {
            register: 1,
            words: written.clone(),
            typed: true,
        },
    ];
    let formats = [(0, Format::R32Uint), (1, Format::R32Uint)];
    let bytes = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/linux/cs_placed_views.dxil"),
    )
    .expect("cs_placed_views");
    let key = VariantKey {
        texel_buffers: TexelBufferRoute::Storage,
        storage_formats: formats.to_vec(),
        ..Default::default()
    };
    let c = convert(Source::Dxil(&bytes), &key, None).expect("converts");
    let (read_at, read_length, written_at, written_length) = (3, 6, 2, 7);
    let got = run_placed(
        "cs_placed_views",
        &c,
        &views,
        &[],
        &[
            (0, read_at as u32, read_length as u32),
            (1, written_at as u32, written_length as u32),
        ],
    );
    let mut want = written;
    for i in 0..8 {
        let value = if i < read_length {
            read[read_at + i]
        } else {
            0
        };
        if i < written_length {
            want[written_at + i] = value + 100;
        }
    }
    assert_eq!(
        want,
        [
            0xdead_beef,
            0xdead_beef,
            130,
            140,
            150,
            160,
            170,
            180,
            100,
            0xdead_beef,
            0xdead_beef,
            0xdead_beef
        ],
        "worked out"
    );
    assert_eq!(got[0], read, "read");
    assert_eq!(got[1], want, "written");
}

/// `cs_placed_texels`, eight invocations: invocation i stores element i of the shader resource view
/// `placed_texels` plus 100 into word i of `placed_out`. The view lies 3 elements into a buffer of 12
/// and is 6 elements long, so elements 6 and 7 read zero; read through a storage buffer and through a
/// texture of its texels alike.
#[test]
fn a_typed_buffer_read_by_either_route_keeps_to_the_views_place_and_length() {
    let texels: Vec<u32> = (0..12).map(|k| 10 * k).collect();
    let views = [
        View {
            register: 0,
            words: texels.clone(),
            typed: true,
        },
        View {
            register: 1,
            words: vec![0xdead_beef; 8],
            typed: false,
        },
    ];
    let bytes = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/linux/cs_placed_texels.dxil"),
    )
    .expect("cs_placed_texels");
    let (at, length) = (3, 6);
    let want: Vec<u32> = (0..8)
        .map(|i| {
            let read = if i < length { texels[at + i] } else { 0 };
            read + 100
        })
        .collect();
    assert_eq!(want, [130, 140, 150, 160, 170, 180, 100, 100], "worked out");
    for route in [TexelBufferRoute::Storage, TexelBufferRoute::Texture] {
        let key = VariantKey {
            texel_buffers: route,
            texel_formats: vec![(0, Format::R32Uint)],
            ..Default::default()
        };
        let c = convert(Source::Dxil(&bytes), &key, None).expect("converts");
        let got = run_placed(
            "cs_placed_texels",
            &c,
            &views,
            &[],
            &[(0, at as u32, length as u32)],
        );
        assert_eq!(got[1], want, "{route:?}");
    }
}

/// The DXBC program `cs_narrow_stores` (tests/linux/dxbc.hlsl), eight invocations at once: invocation
/// i stores i + 100 into element i of a view of 16-bit elements, which packs two to a word, so the two
/// invocations of each word write it together and both values stay; the word past the view's eight
/// elements stays as it was.
#[test]
fn stores_into_sixteen_bit_elements_keep_their_neighbours() {
    let bytes = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/linux/cs_narrow_stores.dxbc"),
    )
    .expect("cs_narrow_stores");
    let key = VariantKey {
        texel_buffers: TexelBufferRoute::Storage,
        storage_formats: vec![(0, Format::R16Uint)],
        ..Default::default()
    };
    let c = convert(Source::Dxbc(&bytes), &key, None).expect("converts");
    let views = [View {
        register: 0,
        words: vec![0xdead_beef; 5],
        typed: true,
    }];
    let got = run_placed("cs_narrow_stores", &c, &views, &[], &[(0, 0, 8)]);
    let elements: Vec<u32> = (0..8).map(|i| i + 100).collect();
    let mut want: Vec<u32> = elements
        .chunks(2)
        .map(|pair| pair[0] | (pair[1] << 16))
        .collect();
    want.push(0xdead_beef);
    assert_eq!(
        want[..2],
        [(101 << 16) | 100, (103 << 16) | 102],
        "worked out"
    );
    assert_eq!(got[0], want);
}

/// The DXBC program `cs_read_narrow` (tests/linux/dxbc.hlsl), four invocations: a storage view of
/// 16-bit elements only read (u0) is a buffer of plain words, which only a written view of elements
/// narrower than a word needs atomic, and invocation i copies its element i into word i of u1.
#[test]
fn a_storage_view_of_narrow_elements_only_read_takes_plain_words() {
    let bytes = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/linux/cs_read_narrow.dxbc"),
    )
    .expect("cs_read_narrow");
    let key = VariantKey {
        texel_buffers: TexelBufferRoute::Storage,
        storage_formats: vec![(0, Format::R16Uint)],
        ..Default::default()
    };
    let c = convert(Source::Dxbc(&bytes), &key, None).expect("converts");
    let r = c
        .reflection
        .bindings
        .iter()
        .find(|b| b.kind == SlotKind::Storage && b.register == 0)
        .unwrap_or_else(|| panic!("u0: {:?}", c.reflection.bindings));
    let m = &c.modules[0].module;
    let (_, g) = m
        .global_variables
        .iter()
        .find(|(_, g)| {
            g.binding
                .as_ref()
                .is_some_and(|b| (b.group, b.binding) == (r.set, r.binding))
        })
        .expect("u0's variable");
    let naga::TypeInner::Array { base, .. } = m.types[g.ty].inner else {
        panic!("u0: {:?}", m.types[g.ty].inner);
    };
    assert_eq!(
        m.types[base].inner,
        naga::TypeInner::Scalar(naga::Scalar::U32),
        "u0's words"
    );
    let views = [
        View {
            register: 0,
            words: vec![(101 << 16) | 100, (103 << 16) | 102],
            typed: true,
        },
        View {
            register: 1,
            words: vec![0; 4],
            typed: false,
        },
    ];
    let got = run_placed("cs_read_narrow", &c, &views, &[], &[(0, 0, 4)]);
    assert_eq!(got[1], [100, 101, 102, 103]);
}

/// `cs_branch_stores`, sixteen invocations: the store each branch of an if names, at its own place and
/// of its own value, and no other.
#[test]
fn stores_in_either_branch_of_an_if_take_their_own_place_and_value() {
    let views = [View {
        register: 0,
        words: vec![0; 48],
        typed: true,
    }];
    let got = run("cs_branch_stores", &[(0, Format::R32Uint)], &views);
    let mut want = vec![0u32; 48];
    for i in 0..16u32 {
        let (u, v, w) = (i as usize, i * 3 + 1, i * 5 + 2);
        match i & 1 {
            1 => want[u] = v,
            _ => want[u + 16] = v,
        }
        want[u + 32] = if i & 2 != 0 { v } else { w };
    }
    assert_eq!(got[0], want);
}

/// `cs_vector_views`, four invocations, on two structured buffers of float4 that dxil-spirv declares
/// twice each: the program declares each buffer once and lists each binding once, and invocation `i`
/// writes element `i` of the first as twice element `i` of the second, and the third component of
/// element `i + 4` as the fourth of element `i + 1`; every other word is as it was.
#[test]
fn a_buffer_declared_in_two_views_is_one_variable_and_reads_and_writes_as_hlsl_says() {
    let bytes = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/linux/cs_vector_views.dxil"),
    )
    .expect("cs_vector_views");
    let c = convert(Source::Dxil(&bytes), &VariantKey::default(), None).expect("converts");
    let mut bound: Vec<(u32, u32)> = c.modules[0]
        .module
        .global_variables
        .iter()
        .filter_map(|(_, g)| g.binding.map(|b| (b.group, b.binding)))
        .collect();
    let listed: Vec<(u32, u32, u32)> = c
        .reflection
        .bindings
        .iter()
        .map(|r| (r.set, r.binding, r.register))
        .collect();
    bound.sort_unstable();
    // One variable for each binding the reflection lists, one listed for each register.
    let mut listed_bindings: Vec<(u32, u32)> = listed.iter().map(|l| (l.0, l.1)).collect();
    listed_bindings.sort_unstable();
    assert_eq!(bound, listed_bindings, "{listed:?}");
    let mut registers: Vec<u32> = listed.iter().map(|l| l.2).collect();
    registers.sort_unstable();
    assert_eq!(registers, [0, 1], "{listed:?}");
    let halves: Vec<f32> = (0..32).map(|k| k as f32 * 0.5 + 1.0).collect();
    let before: Vec<u32> = (0..32).map(|k| 0xcdcd_0000 + k).collect();
    let views = [
        View {
            register: 0,
            words: before.clone(),
            typed: false,
        },
        View {
            register: 1,
            words: halves.iter().map(|h| h.to_bits()).collect(),
            typed: false,
        },
    ];
    let after = run("cs_vector_views", &[], &views);
    let mut expected = before;
    for i in 0..4 {
        for k in 0..4 {
            expected[4 * i + k] = (halves[4 * i + k] * 2.0).to_bits();
        }
        expected[4 * (i + 4) + 2] = halves[4 * (i + 1) + 3].to_bits();
    }
    assert_eq!(after[0], expected);
    assert_eq!(after[1], views[1].words);
}

/// `tests/own/typed_atomics.wgsl`, every operation `wcontainers_shaders::typed` makes for a typed
/// buffer of another route, run once: each changes its element as HLSL's Interlocked operation of the
/// same name does and gives the element's value before it. On `counts` (r32uint, twelve elements of
/// 10, 10, 12, 12, 12, then 10): add 5, subtract 3, and 10, exclusive or 10, or 10, min 3, max 30,
/// exchange 99, compare-exchange 77 where 10 is held (it is) and 55 where 4 is (it is not), an
/// unsigned min with 2^32 - 16 (10 stays), and an add past the length (zero, nothing written). On
/// `signs` (r32sint, both -5): a signed min with 3 (-5 stays) and max with 3 (3).
#[test]
fn every_atomic_of_a_typed_buffer_of_another_route_takes_its_own_operation() {
    let (mut m, key) = forms::module("typed_atomics");
    let names = [
        (TypedAtomic::Add, "add"),
        (TypedAtomic::Subtract, "subtract"),
        (TypedAtomic::And, "and"),
        (TypedAtomic::ExclusiveOr, "xor"),
        (TypedAtomic::InclusiveOr, "or"),
        (TypedAtomic::Min, "min"),
        (TypedAtomic::Max, "max"),
        (TypedAtomic::Exchange, "exchange"),
        (TypedAtomic::CompareExchange, "compare_exchange"),
    ];
    let buffer = |m: &naga::Module, name: &str, kind| TypedBuffer {
        global: forms::variable(m, name),
        kind,
        load: None,
        store: None,
        length: None,
        atomics: names
            .iter()
            .filter_map(|&(op, suffix)| {
                let full = format!("{name}_{suffix}");
                m.functions
                    .iter()
                    .find(|(_, f)| f.name.as_deref() == Some(full.as_str()))
                    .map(|(h, _)| (op, h))
            })
            .collect(),
    };
    let buffers = [
        buffer(&m, "counts", naga::ScalarKind::Uint),
        buffer(&m, "signs", naga::ScalarKind::Sint),
    ];
    assert_eq!(
        buffers.iter().map(|b| b.atomics.len()).collect::<Vec<_>>(),
        [9, 2]
    );
    let slot = |register: u32| ReflectedBinding {
        kind: SlotKind::Storage,
        space: 0,
        register,
        count: 1,
        set: 0,
        binding: SLOT_KINDS[SlotKind::Storage as usize].first_binding + register,
        added: None,
        stride: 0,
    };
    let mut reflection = forms::bare(SourceStage::Compute, vec![slot(0), slot(1), slot(2)]);
    let variant = VariantKey {
        texel_buffers: TexelBufferRoute::Storage,
        storage_formats: vec![(0, Format::R32Uint), (1, Format::R32Sint)],
        ..Default::default()
    };
    typed::buffers(&mut m, &mut reflection, &variant, &buffers).expect("the typed buffers");
    let c = wcontainers_shaders::rewrite(m, reflection, &variant, &key).expect("the rewrite");
    let counts = vec![10, 10, 12, 12, 12, 10, 10, 10, 10, 10, 10, 10];
    let views = [
        View {
            register: 0,
            words: counts,
            typed: true,
        },
        View {
            register: 1,
            words: vec![(-5i32) as u32; 2],
            typed: true,
        },
        View {
            register: 2,
            words: vec![u32::MAX; 14],
            typed: false,
        },
    ];
    let got = run_converted("typed_atomics", &c, &views);
    assert_eq!(
        got[0],
        [15, 7, 8, 6, 14, 3, 30, 99, 77, 10, 10, 10],
        "counts after"
    );
    assert_eq!(got[1], [(-5i32) as u32, 3], "signs after");
    assert_eq!(
        got[2],
        [
            10,
            10,
            12,
            12,
            12,
            10,
            10,
            10,
            10,
            10,
            10,
            0,
            (-5i32) as u32,
            (-5i32) as u32
        ],
        "values before"
    );
}

/// `cs_float_to_int`, ten invocations each on its own value read at run time: Direct3D's float to
/// integer conversion truncates, gives 0 for NaN, and the integer's limits at and past them (an
/// unsigned conversion of a negative value is 0), 2^31 itself included; the infinite constant of its comparison is made at
/// run time, so the program also holds a function before its entry point.
#[test]
fn float_to_integer_conversions_take_direct3ds_rule() {
    let inputs: [f32; 10] = [
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        2_147_483_648.0,
        -3e9,
        2_147_483_520.0,
        -2_147_483_648.0,
        4_294_967_040.0,
        1.5,
        -1.5,
    ];
    let view = |register, words: Vec<u32>| View {
        register,
        words,
        typed: false,
    };
    let views = [
        view(0, vec![0xdead_beef; 10]),
        view(1, vec![0xdead_beef; 10]),
        view(2, inputs.iter().map(|x| x.to_bits()).collect()),
        view(3, vec![0xdead_beef; 10]),
    ];
    let got = run("cs_float_to_int", &[], &views);
    let signed: [i32; 10] = [
        0,
        i32::MAX,
        i32::MIN,
        i32::MAX,
        i32::MIN,
        2_147_483_520,
        i32::MIN,
        i32::MAX,
        1,
        -1,
    ];
    let unsigned: [u32; 10] = [
        0,
        u32::MAX,
        0,
        2_147_483_648,
        0,
        2_147_483_520,
        0,
        4_294_967_040,
        1,
        0,
    ];
    assert_eq!(got[0], signed.map(|v| v as u32), "int(x)");
    assert_eq!(got[1], unsigned, "uint(x)");
    assert_eq!(got[3], [0, 0, 0, 1, 1, 1, 1, 1, 1, 1], "|x| < infinity");
}

/// `cs_constant_component`, eight invocations: invocation i reads component i % 4 of row i / 4 of
/// a constant buffer of two rows, a component picked at run time, so it writes the buffer's i-th
/// float (the rows hold 1.0 to 8.0).
#[test]
fn a_constant_buffers_component_picked_at_run_time_reads_its_own_value() {
    let bytes = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/linux/cs_constant_component.dxil"),
    )
    .expect("cs_constant_component");
    let c = convert(Source::Dxil(&bytes), &VariantKey::default(), None)
        .unwrap_or_else(|e| panic!("cs_constant_component: {e}"));
    let rows: Vec<u32> = (1..=8u8).map(|x| f32::from(x).to_bits()).collect();
    let views = [View {
        register: 0,
        words: vec![0xdead_beef; 8],
        typed: false,
    }];
    let got = run_with_constants("cs_constant_component", &c, &views, &[(0, rows.clone())]);
    assert_eq!(got[0], rows, "picked_out");
}
