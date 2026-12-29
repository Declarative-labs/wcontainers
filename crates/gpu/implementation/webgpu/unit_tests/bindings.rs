//! Bind groups are made only when they must be: constants rewritten before every draw make no bind group
//! per draw, sets differing only in a dynamic offset share one, and blending into float targets is
//! done or refused, never dropped. Every picture is checked.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::{draw, pool, renames, views};

use renames::{Kit, LOAD_WGSL, begin, draw_at, finish, kit};

use wcontainers_gpu::{
    Gpu, MAX_VERTEX_STREAMS, caps::Features, caps::FormatUse, draw::AspectOps,
    draw::ColorAttachment, draw::DepthAttachment, draw::DrawCall, draw::DrawRange, draw::LoadOp,
    draw::PassDesc, draw::StoreOp, draw::Viewport, error::DeviceStatus, error::GpuError,
    error::LossReason, format::Format, resource::AddressMode, resource::BindingEntry,
    resource::BindingResource, resource::BorderColor, resource::BufferDesc, resource::BufferRange,
    resource::BufferUsage, resource::CompareFn, resource::Extent, resource::Filter,
    resource::MapIntent, resource::Origin, resource::ReadSource, resource::SamplerDesc,
    resource::TextureDesc, resource::TextureDimension, resource::TextureRegion,
    resource::TextureUsage, resource::TextureViewDesc, resource::ViewDimension,
    resource::WriteMode, shader::Program, shader::ShaderModule, shader::ShaderStage,
    shader::StageSet, state::BlendComponent, state::BlendFactor, state::BlendOp,
    state::DepthStencilDesc, state::StepMode, state::Topology, state::VertexAttribute,
    state::VertexFormat, state::VertexLayoutDesc, state::VertexStream,
};
use wcontainers_gpu_webgpu::WebGpu;

/// The draws of the tests that rename a buffer before each draw.
const DRAWS: u32 = 3;

fn device() -> WebGpu {
    let backends = match std::env::var("WEBGPU_API").as_deref() {
        Ok("dx12") => wgpu::Backends::DX12,
        Ok("vulkan") => wgpu::Backends::VULKAN,
        Ok("metal") => wgpu::Backends::METAL,
        _ => wgpu::Backends::PRIMARY,
    };
    pollster::block_on(draw::device(backends))
        .expect("a GPU adapter")
        .0
}

fn constants(b: &mut WebGpu, size: u64, intent: MapIntent) -> <WebGpu as Gpu>::Buffer {
    b.create_buffer(&BufferDesc {
        size,
        usage: BufferUsage::UNIFORM,
        intent,
    })
    .unwrap()
}

fn set(
    b: &mut WebGpu,
    buffer: &<WebGpu as Gpu>::Buffer,
    offset: u64,
) -> <WebGpu as Gpu>::BindingSet {
    b.create_binding_set(&[BindingEntry {
        binding: 0,
        stages: StageSet::FRAGMENT,
        resource: BindingResource::UniformBuffer(BufferRange {
            buffer,
            offset,
            size: 16,
        }),
    }])
    .unwrap()
}

fn color_of(i: u32) -> [u8; 4] {
    [i as u8 * 10, 255 - i as u8 * 10, 0x40, 255]
}

fn unorm(c: [u8; 4]) -> Vec<u8> {
    c.iter()
        .flat_map(|v| (f32::from(*v) / 255.0).to_le_bytes())
        .collect()
}

/// Twenty draws, each after a `Discard` of the constant buffer they read (Direct3D 11's
/// `Map(WRITE_DISCARD)` per draw): one bind group, no renames, and each pixel its own draw's
/// colour. Each write moves the buffer to a new slice of the same arena buffer, read at a dynamic
/// offset, so no bind group is checked again (the bind epoch moves only for new storage, or for a
/// buffer bound at a static offset).
#[test]
fn constants_rewritten_per_draw_make_no_bind_group_per_draw() {
    const DRAWS: u32 = 20;
    let mut b = device();
    let k = kit(&mut b, Format::Rgba8Unorm, DRAWS, &draw::opaque());
    let ub = constants(&mut b, 16, MapIntent::Often);
    let s = set(&mut b, &ub, 0);
    let before = *b.counters();
    begin(&mut b, &k, [0.0; 4]);
    for i in 0..DRAWS {
        b.write_buffer(&ub, 0, &unorm(color_of(i)), WriteMode::Discard);
        draw_at(&mut b, &k, &s, Some(i));
    }
    let got = finish(&mut b, &k, 4);
    assert_eq!(b.status(), DeviceStatus::Ok);
    let c = *b.counters();
    eprintln!("before {before:?}, after {c:?}");
    let want: Vec<u8> = (0..DRAWS).flat_map(color_of).collect();
    assert_eq!(got, want, "a draw read another draw's constants");
    assert_eq!(c.bind_groups - before.bind_groups, 1, "one bind group");
    assert_eq!(
        c.group_rechecks - before.group_rechecks,
        0,
        "bind groups checked again"
    );
    assert_eq!(c.renames - before.renames, 0, "no renames");
    assert_eq!(
        c.slices - before.slices,
        u64::from(DRAWS - 1),
        "every write after the first draw moves to a new slice"
    );
}

/// A buffer given new storage moves the bind epoch: the next draw checks its set's bind group
/// again and makes one naming the new storage.
///
/// A constant buffer written rarely has storage of its own, which a `Discard` behind recorded work
/// renames. Two draws, the second after such a write: one rename, one bind group checked again, one
/// bind group more, and each pixel its own draw's colour.
#[test]
fn a_renamed_buffers_bind_group_is_checked_again_and_made_anew() {
    let mut b = device();
    let k = kit(&mut b, Format::Rgba8Unorm, 2, &draw::opaque());
    let ub = constants(&mut b, 16, MapIntent::Rarely);
    let s = set(&mut b, &ub, 0);
    b.write_buffer(&ub, 0, &unorm(color_of(0)), WriteMode::Discard);
    begin(&mut b, &k, [0.0; 4]);
    draw_at(&mut b, &k, &s, Some(0));
    let before = *b.counters();
    b.write_buffer(&ub, 0, &unorm(color_of(1)), WriteMode::Discard);
    draw_at(&mut b, &k, &s, Some(1));
    let got = finish(&mut b, &k, 4);
    assert_eq!(b.status(), DeviceStatus::Ok);
    let c = *b.counters();
    assert_eq!(got, [color_of(0), color_of(1)].concat());
    assert_eq!(c.renames - before.renames, 1, "renames");
    assert_eq!(c.group_rechecks - before.group_rechecks, 1, "checked again");
    assert_eq!(c.bind_groups - before.bind_groups, 1, "bind groups made");
}

/// Constants made as the Direct3D 11 front makes them, rewritten per draw, make no bind group per
/// draw.
///
/// The buffer is copied from and to, uniform and storage, written often
/// (crates/direct3d-11/src/device.rs `gpu_buffer`), and rewritten with `Discard` before each of
/// three draws, as the front's `Map(WRITE_DISCARD)` and its `UpdateSubresource` of a whole constant
/// buffer write it: no bind group after the first draw's. A known failure: the uniform arena takes
/// only buffers whose usage is uniform alone, so each rewrite gives the buffer new storage and its
/// bind group is made again. Moved here from crates/directx/tests/com.rs, which could count the
/// bind groups only through the back end's counters.
#[test]
#[ignore = "a known failure: the uniform arena takes only buffers whose usage is uniform alone"]
fn constants_as_the_direct3d_11_front_makes_them_rewritten_per_draw_make_no_bind_group_per_draw() {
    let mut b = device();
    let k = kit(&mut b, Format::Rgba8Unorm, DRAWS, &draw::opaque());
    let ub = b
        .create_buffer(&BufferDesc {
            size: 16,
            usage: BufferUsage::COPY_SRC
                | BufferUsage::COPY_DST
                | BufferUsage::UNIFORM
                | BufferUsage::STORAGE,
            intent: MapIntent::Often,
        })
        .unwrap();
    let s = set(&mut b, &ub, 0);
    begin(&mut b, &k, [0.0; 4]);
    let mut after_first = 0;
    for i in 0..DRAWS {
        b.write_buffer(&ub, 0, &unorm(color_of(i)), WriteMode::Discard);
        draw_at(&mut b, &k, &s, Some(i));
        if i == 0 {
            after_first = b.counters().bind_groups;
        }
    }
    let got = finish(&mut b, &k, 4);
    assert_eq!(b.status(), DeviceStatus::Ok);
    let want: Vec<u8> = (0..DRAWS).flat_map(color_of).collect();
    assert_eq!(got, want, "a draw read another draw's constants");
    assert_eq!(
        b.counters().bind_groups - after_first,
        0,
        "bind groups made after the first draw"
    );
}

/// Two sets on one buffer at offsets 0 and 256 share one bind group; each draw reads its own range.
#[test]
fn sets_differing_only_in_a_dynamic_offset_share_a_bind_group() {
    let mut b = device();
    let k = kit(&mut b, Format::Rgba8Unorm, 2, &draw::opaque());
    let ub = constants(&mut b, 512, MapIntent::Rarely);
    b.write_buffer(&ub, 0, &unorm(color_of(3)), WriteMode::Ordered);
    b.write_buffer(&ub, 256, &unorm(color_of(7)), WriteMode::Ordered);
    let (s0, s1) = (set(&mut b, &ub, 0), set(&mut b, &ub, 256));
    assert!(s0.0 != s1.0);
    let before = *b.counters();
    begin(&mut b, &k, [0.0; 4]);
    draw_at(&mut b, &k, &s0, Some(0));
    draw_at(&mut b, &k, &s1, Some(1));
    let got = finish(&mut b, &k, 4);
    assert_eq!(b.status(), DeviceStatus::Ok);
    assert_eq!(got, [color_of(3), color_of(7)].concat());
    assert_eq!(b.counters().bind_groups - before.bind_groups, 1);
}

/// Blending into a 32-bit float target follows Direct3D's rule where the device can blend it, and
/// otherwise fails loudly; it is never left out.
#[test]
fn float_targets_blend_or_fail_loudly() {
    let mut b = device();
    let mut blend = draw::opaque();
    blend.targets[0].blend = Some((
        BlendComponent {
            src: BlendFactor::SrcAlpha,
            dst: BlendFactor::OneMinusSrcAlpha,
            op: BlendOp::Add,
        },
        BlendComponent {
            src: BlendFactor::One,
            dst: BlendFactor::Zero,
            op: BlendOp::Add,
        },
    ));
    let blendable = b.caps().formats.uses[Format::Rgba32Float as usize].contains(FormatUse::BLEND);
    eprintln!("rgba32float blendable on this device: {blendable}");
    let k = kit(&mut b, Format::Rgba32Float, 1, &blend);
    let ub = constants(&mut b, 16, MapIntent::Rarely);
    let src: Vec<u8> = [0.5f32, 0.25, 1.0, 0.5]
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect();
    b.write_buffer(&ub, 0, &src, WriteMode::Ordered);
    let s = set(&mut b, &ub, 0);
    begin(&mut b, &k, [1.0, 0.0, 0.0, 1.0]);
    draw_at(&mut b, &k, &s, None);
    if !blendable {
        b.end_pass();
        assert!(matches!(b.status(), DeviceStatus::Lost(_)));
        return;
    }
    let got: Vec<f32> = finish(&mut b, &k, 16)
        .chunks(4)
        .map(|c| f32::from_le_bytes(c.try_into().unwrap()))
        .collect();
    assert_eq!(b.status(), DeviceStatus::Ok);
    assert_eq!(got, [0.75, 0.125, 0.5, 0.5]);
}

/// A target the program has no output for keeps what it holds and is not blended, whatever its block says: its format need
/// not blend.
#[test]
fn a_target_without_an_output_is_not_blended() {
    const WITHOUT_OUTPUT_WGSL: &str = "
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(p * 2.0 - 1.0, 0.0, 1.0);
}
@fragment fn ps() {}
";
    let mut b = device();
    b.caps.formats.uses[Format::Rgba8Unorm as usize].remove(FormatUse::BLEND);
    let one = BlendComponent {
        src: BlendFactor::One,
        dst: BlendFactor::One,
        op: BlendOp::Add,
    };
    let mut blend = draw::opaque();
    blend.targets[0].blend = Some((one, one));
    let k = Kit {
        program: draw::program(&mut b, WITHOUT_OUTPUT_WGSL).unwrap(),
        ..kit(&mut b, Format::Rgba8Unorm, 1, &blend)
    };
    let ub = constants(&mut b, 16, MapIntent::Rarely);
    let s = set(&mut b, &ub, 0);
    begin(&mut b, &k, [1.0, 0.0, 0.0, 1.0]);
    draw_at(&mut b, &k, &s, None);
    let got = finish(&mut b, &k, 4);
    assert_eq!(b.status(), DeviceStatus::Ok);
    assert_eq!(got, [255, 0, 0, 255]);
}

/// A texture the program only loads from is unfilterable whatever is bound: drawing it
/// with a filterable view and then a depth view, which never filters, keeps one pipeline.
#[test]
fn load_only_textures_keep_one_pipeline_for_any_view() {
    let mut b = device();
    let k = Kit {
        program: draw::program(&mut b, LOAD_WGSL).unwrap(),
        ..kit(&mut b, Format::Rgba8Unorm, 2, &draw::opaque())
    };
    let (color, color_view) = draw::texture_2d(
        &mut b,
        Format::Rgba8Unorm,
        1,
        1,
        TextureUsage::SAMPLE | TextureUsage::COPY_DST,
    )
    .unwrap();
    b.write_texture(
        &TextureRegion {
            texture: &color,
            mip: 0,
            layer: 0,
            origin: Origin::default(),
            stencil: false,
        },
        Extent {
            width: 1,
            height: 1,
            depth_or_layers: 1,
        },
        &[200, 20, 30, 255],
        4,
        1,
        WriteMode::Ordered,
    );
    let (_, depth_view) =
        draw::texture_2d(&mut b, Format::Depth32Float, 1, 1, TextureUsage::SAMPLE).unwrap();
    let sets: Vec<_> = [&color_view, &depth_view]
        .into_iter()
        .map(|v| {
            b.create_binding_set(&[BindingEntry {
                binding: 32,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(v),
            }])
            .unwrap()
        })
        .collect();
    let keys: Vec<_> = sets.iter().map(|s| b.binding_layout_key(s)).collect();
    assert!(
        keys[0] != keys[1],
        "the depth view's key marks it unfilterable"
    );
    let before = *b.counters();
    begin(&mut b, &k, [0.0, 1.0, 0.0, 1.0]);
    draw_at(&mut b, &k, &sets[0], Some(0));
    draw_at(&mut b, &k, &sets[1], Some(1));
    let got = finish(&mut b, &k, 4);
    assert_eq!(b.status(), DeviceStatus::Ok);
    assert_eq!(got, [200, 0, 0, 255, 0, 0, 0, 255]);
    assert_eq!(b.counters().pipelines - before.pipelines, 1);
}

/// A scripted scene of four frames, each of four draws loading a texture that a `Discard` write
/// fills before every draw (tests/scenes/pool.rs; in Chrome too, through web/check, without its
/// counts).
#[test]
fn discarded_textures_are_renamed_from_the_pool() {
    pool::discarded_textures_are_renamed_from_the_pool(&mut device());
}

/// An sRGB view of a texture that also allows storage reads as an sRGB texture does, also after a
/// rename (tests/scenes/views.rs; in Chrome too, through web/check).
#[test]
fn srgb_views_of_storage_textures_read_as_srgb_textures() {
    eprintln!(
        "{}",
        views::srgb_views_of_storage_textures(&mut device()).unwrap()
    );
}

const ASPECTS_WGSL: &str = r#"
@group(1) @binding(32) var d: texture_2d<f32>;
@group(1) @binding(33) var s: texture_2d<u32>;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(p * 2.0 - 1.0, 0.0, 1.0);
}
@fragment fn ps() -> @location(0) vec4f {
    let stencil = f32(textureLoad(s, vec2i(0), 0).r) / 255.0;
    return vec4f(textureLoad(d, vec2i(0), 0).r, stencil, 0.0, 1.0);
}
"#;

/// A texture with depth and stencil is drawn into through a view, and then that view and a stencil
/// view of it are read by a program: each binding sees its own aspect.
#[test]
fn combined_depth_stencil_views_draw_and_read_each_aspect() {
    let mut b = device();
    let mut ran = 0;
    for format in [Format::Depth24PlusStencil8, Format::Depth32FloatStencil8] {
        if !b.caps().formats.uses[format as usize]
            .contains(FormatUse::DEPTH_STENCIL | FormatUse::SAMPLE)
        {
            eprintln!("{format:?}: not held by this device");
            continue;
        }
        let (texture, depth_view) = draw::texture_2d(
            &mut b,
            format,
            1,
            1,
            TextureUsage::RENDER | TextureUsage::SAMPLE,
        )
        .unwrap();
        let stencil_view = b
            .create_view(
                &texture,
                &TextureViewDesc {
                    format,
                    dimension: ViewDimension::D2,
                    base_mip: 0,
                    mip_count: 1,
                    base_layer: 0,
                    layer_count: 1,
                    stencil: true,
                },
            )
            .unwrap();
        b.begin_pass(&PassDesc {
            colors: Default::default(),
            depth: Some(DepthAttachment {
                view: &depth_view,
                depth: Some(AspectOps {
                    load: LoadOp::Clear(0.25f32.to_bits()),
                    store: StoreOp::Store,
                    read_only: false,
                }),
                stencil: Some(AspectOps {
                    load: LoadOp::Clear(7),
                    store: StoreOp::Store,
                    read_only: false,
                }),
            }),
            empty: None,
            occlusion: None,
        });
        b.end_pass();
        let k = Kit {
            program: draw::program(&mut b, ASPECTS_WGSL).unwrap(),
            ..kit(&mut b, Format::Rgba8Unorm, 1, &draw::opaque())
        };
        let set = b
            .create_binding_set(&[
                BindingEntry {
                    binding: 32,
                    stages: StageSet::FRAGMENT,
                    resource: BindingResource::Texture(&depth_view),
                },
                BindingEntry {
                    binding: 33,
                    stages: StageSet::FRAGMENT,
                    resource: BindingResource::Texture(&stencil_view),
                },
            ])
            .unwrap();
        begin(&mut b, &k, [0.0; 4]);
        draw_at(&mut b, &k, &set, None);
        let got = finish(&mut b, &k, 4);
        assert_eq!(b.status(), DeviceStatus::Ok, "{format:?}");
        // Depth 0.25 is 63.75 of 255, stored as 64.
        assert_eq!(got, [64, 7, 0, 255], "{format:?}");
        // The stencil alone cleared, as Direct3D's `D3D11_CLEAR_STENCIL` does: the depth is kept
        // and the stencil view reads the new value in its first component.
        b.begin_pass(&PassDesc {
            colors: Default::default(),
            depth: Some(DepthAttachment {
                view: &depth_view,
                depth: Some(AspectOps {
                    load: LoadOp::Load,
                    store: StoreOp::Store,
                    read_only: false,
                }),
                stencil: Some(AspectOps {
                    load: LoadOp::Clear(100),
                    store: StoreOp::Store,
                    read_only: false,
                }),
            }),
            empty: None,
            occlusion: None,
        });
        b.end_pass();
        begin(&mut b, &k, [0.0; 4]);
        draw_at(&mut b, &k, &set, None);
        let got = finish(&mut b, &k, 4);
        assert_eq!(b.status(), DeviceStatus::Ok, "{format:?}");
        assert_eq!(
            got,
            [64, 100, 0, 255],
            "{format:?}, the stencil alone cleared"
        );
        ran += 1;
    }
    assert!(ran > 0, "every device holds depth24plus-stencil8");
}

/// A pass that writes one aspect of its texture and only reads the other has the whole texture copied once, before the first
/// draw that reads it, whichever level and layer that draw reads, and again after a write into the texture, not into another.
/// One that only reads both, that writes both, or whose draws read another texture, copies nothing: WebGPU lets a draw read
/// what a pass does not write. After the pass the texture is read itself, and the copy serves the next pass.
#[test]
fn what_a_pass_half_reads_is_copied_once_where_a_draw_reads_it() {
    use wcontainers_gpu::slow::SlowPath;
    #[derive(Clone, Copy, Debug)]
    enum Step {
        /// Loads the depth, or the stencil, of a view.
        Depth(usize),
        Stencil(usize),
        /// Depth 0.75 into the attached level, or into the other texture.
        Write(usize),
    }
    use Step::{Depth, Stencil, Write};
    // The attached level 1 of layer 1 of a texture, level 0 of layer 0 of it, and another texture.
    const NEAR: usize = 0;
    const FAR: usize = 1;
    const OTHER: usize = 2;
    let mut b = device();
    let k = kit(&mut b, Format::Rgba8Unorm, 2, &draw::opaque());
    let head = &ASPECTS_WGSL[..ASPECTS_WGSL
        .find("    let stencil")
        .expect("the program's body")];
    let [depth, stencil] = [
        "textureLoad(d, vec2i(0), 0).r, 0.0",
        "0.0, f32(textureLoad(s, vec2i(0), 0).r) / 255.0",
    ]
    .map(|value| Kit {
        program: draw::program(
            &mut b,
            &format!("{head} return vec4f({value}, 0.0, 1.0); }}"),
        )
        .unwrap(),
        ..kit(&mut b, Format::Rgba8Unorm, 2, &draw::opaque())
    });
    let format = Format::Depth24PlusStencil8;
    let made = |b: &mut WebGpu, width, height, levels, layers| {
        b.create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format,
            width,
            height,
            depth_or_layers: layers,
            mip_levels: levels,
            samples: 1,
            usage: TextureUsage::RENDER | TextureUsage::SAMPLE | TextureUsage::COPY_DST,
            cube: false,
            reinterpret: false,
        })
        .unwrap()
    };
    let textures = [made(&mut b, 4, 2, 2, 2), made(&mut b, 2, 1, 1, 1)];
    let places = [(0, 1), (0, 0), (1, 0)];
    let views = places.map(|(texture, level)| {
        [false, true].map(|stencil| {
            let desc = TextureViewDesc {
                format,
                dimension: ViewDimension::D2,
                base_mip: level,
                mip_count: 1,
                base_layer: level,
                layer_count: 1,
                stencil,
            };
            b.create_view(&textures[texture], &desc).unwrap()
        })
    });
    let sets = views.each_ref().map(|views| {
        [0, 1].map(|aspect| {
            b.create_binding_set(&[BindingEntry {
                binding: 32 + aspect as u32,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(&views[aspect]),
            }])
            .unwrap()
        })
    });
    // Both aspects of a view, each cleared where it has a value; one without is only read.
    fn attached(
        view: &<WebGpu as Gpu>::TextureView,
        depth: Option<f32>,
        stencil: Option<u8>,
    ) -> DepthAttachment<'_, WebGpu> {
        fn ops<V>(value: Option<V>) -> AspectOps<V> {
            AspectOps {
                read_only: value.is_none(),
                load: value.map_or(LoadOp::Load, LoadOp::Clear),
                store: StoreOp::Store,
            }
        }
        DepthAttachment {
            view,
            depth: Some(ops(depth.map(f32::to_bits))),
            stencil: Some(ops(stencil)),
        }
    }
    let clear = |b: &mut WebGpu, of: usize, depth, stencil| {
        b.begin_pass(&PassDesc {
            colors: Default::default(),
            depth: Some(attached(&views[of][0], Some(depth), Some(stencil))),
            empty: None,
            occlusion: None,
        });
        b.end_pass();
    };
    clear(&mut b, FAR, 0.5, 3);
    // What the pass clears the depth and the stencil to, or None where it only reads it; its draws; the copies made; the
    // last draw's colour; then the depth and the stencil the attached level holds.
    type Case<'a> = (Option<f32>, Option<u8>, &'a [Step], u64, [u8; 2], [u8; 2]);
    let cases: [Case<'_>; 11] = [
        (
            None,
            Some(100),
            &[Depth(NEAR), Depth(NEAR)],
            1,
            [64, 0],
            [64, 100],
        ),
        (
            Some(1.0),
            None,
            &[Stencil(NEAR), Stencil(NEAR)],
            1,
            [0, 7],
            [255, 7],
        ),
        (None, Some(100), &[Depth(FAR)], 1, [128, 0], [64, 100]),
        (
            Some(1.0),
            None,
            &[Stencil(FAR), Stencil(NEAR)],
            1,
            [0, 7],
            [255, 7],
        ),
        (
            None,
            None,
            &[Stencil(NEAR), Depth(NEAR)],
            0,
            [64, 0],
            [64, 7],
        ),
        (
            Some(1.0),
            Some(100),
            &[Depth(OTHER)],
            0,
            [191, 0],
            [255, 100],
        ),
        (None, Some(100), &[Depth(OTHER)], 0, [191, 0], [64, 100]),
        (
            None,
            Some(100),
            &[Depth(OTHER), Depth(NEAR)],
            1,
            [64, 0],
            [64, 100],
        ),
        (
            None,
            Some(100),
            &[Depth(NEAR), Depth(OTHER)],
            1,
            [191, 0],
            [64, 100],
        ),
        (
            None,
            Some(100),
            &[Depth(NEAR), Write(OTHER), Depth(NEAR)],
            1,
            [64, 0],
            [64, 100],
        ),
        (
            None,
            Some(100),
            &[Depth(NEAR), Write(NEAR), Depth(NEAR)],
            2,
            [191, 0],
            [191, 100],
        ),
    ];
    let copied = SlowPath::UsageScopeCopied as usize;
    for (clears_depth, clears_stencil, steps, copies, color, after) in cases {
        let what = format!("clears {clears_depth:?} and {clears_stencil:?}, {steps:?}");
        clear(&mut b, NEAR, 0.25, 7);
        clear(&mut b, OTHER, 0.75, 9);
        let before = b.slow_paths().counts[copied];
        let mut pass = PassDesc {
            colors: Default::default(),
            depth: Some(attached(&views[NEAR][0], clears_depth, clears_stencil)),
            empty: None,
            occlusion: None,
        };
        pass.colors[0] = Some(ColorAttachment {
            view: &k.view,
            depth_slice: 0,
            resolve: None,
            load: LoadOp::Clear([0; 4]),
            store: StoreOp::Store,
        });
        b.begin_pass(&pass);
        for step in steps {
            match *step {
                Depth(of) => draw_at(&mut b, &depth, &sets[of][0], None),
                Stencil(of) => draw_at(&mut b, &stencil, &sets[of][1], None),
                Write(of) => b.write_texture(
                    &TextureRegion {
                        texture: &textures[places[of].0],
                        mip: places[of].1,
                        layer: places[of].1,
                        origin: Origin::default(),
                        stencil: false,
                    },
                    Extent {
                        width: 2,
                        height: 1,
                        depth_or_layers: 1,
                    },
                    &0xc0_0000u32.to_le_bytes().repeat(2),
                    8,
                    1,
                    WriteMode::Ordered,
                ),
            }
        }
        let got = finish(&mut b, &k, 4);
        assert_eq!(b.status(), DeviceStatus::Ok, "{what}");
        assert_eq!(got, [color[0], color[1], 0, 255].repeat(2), "{what}");
        assert_eq!(b.slow_paths().counts[copied] - before, copies, "{what}");
        let left = [(&depth, 0), (&stencil, 1)].map(|(k, aspect)| {
            begin(&mut b, k, [0.0; 4]);
            draw_at(&mut b, k, &sets[NEAR][aspect], None);
            finish(&mut b, k, 4)[aspect]
        });
        assert_eq!(left, after, "{what}: what the pass leaves");
    }
    // The pass written into took two copies; every other took one of those from the pool.
    let t = crate::texture_of(&b, &textures[0]).expect("not destroyed");
    assert_eq!(t.spares.get(), 2);
}

/// Pixels of the row the stencil alone is read into.
const STENCIL_ROW: u32 = 8;

/// The stencil alone, read as Wine's test_depth_stencil_sampling reads it: its size asked of the
/// view and each pixel loading the texel its position scales to; red is the stencil.
fn stencil_alone_wgsl() -> String {
    format!(
        r#"
@group(1) @binding(32) var s: texture_2d<u32>;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {{
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(p * 2.0 - 1.0, 0.0, 1.0);
}}
@fragment fn ps(@builtin(position) p: vec4f) -> @location(0) vec4f {{
    let size = vec2f(textureDimensions(s));
    let at = vec2i(size * p.xy / vec2f({STENCIL_ROW}.0, 1.0));
    return vec4f(f32(textureLoad(s, at, 0).r) / {}.0, 0.0, 0.0, 1.0);
}}
"#,
        u8::MAX
    )
}

/// A stencil view bound alone, after clears of the stencil alone, read at the texel each pixel's
/// position scales to through the view's size: every pixel reads each cleared value.
#[test]
fn stencil_views_bound_alone_read_each_stencil_clear() {
    let mut b = device();
    let mut ran = 0;
    for format in [Format::Depth24PlusStencil8, Format::Depth32FloatStencil8] {
        if !b.caps().formats.uses[format as usize]
            .contains(FormatUse::DEPTH_STENCIL | FormatUse::SAMPLE)
        {
            eprintln!("{format:?}: not held by this device");
            continue;
        }
        let (texture, depth_view) = draw::texture_2d(
            &mut b,
            format,
            STENCIL_ROW,
            1,
            TextureUsage::RENDER | TextureUsage::SAMPLE,
        )
        .unwrap();
        let stencil_view = b
            .create_view(
                &texture,
                &TextureViewDesc {
                    format,
                    dimension: ViewDimension::D2,
                    base_mip: 0,
                    mip_count: 1,
                    base_layer: 0,
                    layer_count: 1,
                    stencil: true,
                },
            )
            .unwrap();
        let k = Kit {
            program: draw::program(&mut b, &stencil_alone_wgsl()).unwrap(),
            ..kit(&mut b, Format::Rgba8Unorm, STENCIL_ROW, &draw::opaque())
        };
        let set = b
            .create_binding_set(&[BindingEntry {
                binding: 32,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(&stencil_view),
            }])
            .unwrap();
        for stencil in [0, 100, u8::MAX] {
            b.begin_pass(&PassDesc {
                colors: Default::default(),
                depth: Some(DepthAttachment {
                    view: &depth_view,
                    depth: Some(AspectOps {
                        load: LoadOp::Load,
                        store: StoreOp::Store,
                        read_only: false,
                    }),
                    stencil: Some(AspectOps {
                        load: LoadOp::Clear(stencil),
                        store: StoreOp::Store,
                        read_only: false,
                    }),
                }),
                empty: None,
                occlusion: None,
            });
            b.end_pass();
            begin(&mut b, &k, [0.0; 4]);
            draw_at(&mut b, &k, &set, None);
            let got = finish(&mut b, &k, 4);
            assert_eq!(b.status(), DeviceStatus::Ok, "{format:?}");
            assert_eq!(
                got,
                [stencil, 0, 0, u8::MAX].repeat(STENCIL_ROW as usize),
                "{format:?}, stencil {stencil}"
            );
        }
        ran += 1;
    }
    assert!(ran > 0, "every device holds depth24plus-stencil8");
}

/// A vertex stage alone, moving the triangle by its constants: depth 0.5 with no fragment stage.
const VERTEX_ONLY_WGSL: &str = r#"
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(p * 2.0 - 1.0, 0.5, 1.0);
}
"#;

/// Each stage's helper constants in set 3 (binding 0 the vertex stage's, 12 the
/// fragment stage's): the vertex block moves the triangle onto the right pixel, the fragment
/// block colours it.
const HELPERS_WGSL: &str = r#"
struct V { shift: vec4f }
struct F { color: vec4f }
@group(3) @binding(0) var<uniform> v: V;
@group(3) @binding(12) var<uniform> f: F;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(p * 2.0 - 1.0 + v.shift.xy, 0.0, 1.0);
}
@fragment fn ps() -> @location(0) vec4f { return f.color; }
"#;

fn draw_call<'a>(
    k: &'a Kit,
    bindings: [Option<&'a <WebGpu as Gpu>::BindingSet>; 4],
    viewport: &'a [Viewport],
) -> DrawCall<'a, WebGpu> {
    DrawCall {
        program: &k.program,
        blend: &k.blend,
        depth_stencil: &k.depth_stencil,
        raster: &k.raster,
        vertex_layout: &k.vertex_layout,
        bindings,
        vertex_buffers: &[],
        index: None,
        topology: Topology::TriangleList,
        restart: false,
        viewports: viewport,
        scissors: &[],
        blend_constant: [0; 4],
        stencil_reference: [0; 2],
        immediates: &[],
        range: DrawRange::Vertices {
            first: 0,
            count: 3,
            first_instance: 0,
            instances: 1,
        },
    }
}

fn whole(width: u32) -> [Viewport; 1] {
    [Viewport {
        x: 0,
        y: 0,
        width: (width as f32).to_bits(),
        height: 1.0f32.to_bits(),
        min_depth: 0,
        max_depth: 1.0f32.to_bits(),
    }]
}

/// A program with no fragment stage drawn into a colour and a depth target: the colour keeps its
/// clear and the depth test and write happen.
#[test]
fn programs_without_a_fragment_stage_write_only_depth() {
    let mut b = device();
    let vs = draw::shader(&mut b, VERTEX_ONLY_WGSL, "vs", ShaderStage::Vertex).unwrap();
    let program = b
        .create_program(&Program::Render {
            vertex: &vs,
            fragment: None,
        })
        .unwrap();
    let depth_stencil = b
        .create_depth_stencil(&DepthStencilDesc {
            depth_compare: Some(CompareFn::Less),
            depth_write: true,
            ..draw::no_depth()
        })
        .unwrap();
    let k = Kit {
        program,
        depth_stencil,
        ..kit(&mut b, Format::Rgba8Unorm, 1, &draw::opaque())
    };
    let (depth, depth_view) = draw::texture_2d(
        &mut b,
        Format::Depth32Float,
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    )
    .unwrap();
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: Some(DepthAttachment {
            view: &depth_view,
            depth: Some(AspectOps {
                load: LoadOp::Clear(1.0f32.to_bits()),
                store: StoreOp::Store,
                read_only: false,
            }),
            stencil: None,
        }),
        empty: None,
        occlusion: None,
    };
    pass.colors[0] = Some(ColorAttachment {
        view: &k.view,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Clear([0.2f32, 0.4, 0.6, 1.0].map(f32::to_bits)),
        store: StoreOp::Store,
    });
    b.begin_pass(&pass);
    b.draw(&draw_call(&k, [None; 4], &whole(1)));
    let color = finish(&mut b, &k, 4);
    let rb = b
        .read_back(&ReadSource::Texture {
            region: TextureRegion {
                texture: &depth,
                mip: 0,
                layer: 0,
                origin: Origin::default(),
                stencil: false,
            },
            extent: Extent {
                width: 1,
                height: 1,
                depth_or_layers: 1,
            },
        })
        .unwrap();
    b.submit();
    b.wait_read(&rb);
    let mut got = [0u8; 4];
    b.finish_read(rb, &mut got);
    assert_eq!(b.status(), DeviceStatus::Ok);
    assert_eq!(color, [51, 102, 153, 255]);
    assert_eq!(f32::from_le_bytes(got), 0.5);
}

/// One draw's vertex and fragment helper blocks, two entries of set 3, each read by its own stage.
#[test]
fn helper_blocks_of_each_stage_read_their_own_values() {
    let mut b = device();
    let k = Kit {
        program: draw::program(&mut b, HELPERS_WGSL).unwrap(),
        ..kit(&mut b, Format::Rgba8Unorm, 2, &draw::opaque())
    };
    let vertex = constants(&mut b, 16, MapIntent::Often);
    let fragment = constants(&mut b, 16, MapIntent::Often);
    // Clip space moves right by one: only the right pixel is covered.
    b.write_buffer(&vertex, 0, &unorm([255, 0, 0, 0]), WriteMode::Discard);
    b.write_buffer(&fragment, 0, &unorm([10, 20, 30, 255]), WriteMode::Discard);
    let block = |buffer| BufferRange {
        buffer,
        offset: 0,
        size: 16,
    };
    let helpers = b
        .create_binding_set(&[
            BindingEntry {
                binding: 0,
                stages: StageSet::VERTEX,
                resource: BindingResource::UniformBuffer(block(&vertex)),
            },
            BindingEntry {
                binding: 12,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::UniformBuffer(block(&fragment)),
            },
        ])
        .unwrap();
    begin(&mut b, &k, [0.0; 4]);
    b.draw(&draw_call(
        &k,
        [None, None, None, Some(&helpers)],
        &whole(2),
    ));
    let got = finish(&mut b, &k, 4);
    assert_eq!(b.status(), DeviceStatus::Ok);
    assert_eq!(got, [0, 0, 0, 0, 10, 20, 30, 255]);
}

/// Samples a 2 by 1 texture between its two texels: 0.5 filtered linearly, the right texel's value
/// at a point, written to an `r32float` target.
const SAMPLE_MIDDLE_WGSL: &str = r#"
@group(1) @binding(16) var s: sampler;
@group(1) @binding(32) var t: texture_2d<f32>;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(p * 2.0 - 1.0, 0.0, 1.0);
}
@fragment fn ps() -> @location(0) vec4f {
    return vec4f(textureSampleLevel(t, s, vec2f(0.5, 0.5), 0.0).x, 0.0, 0.0, 1.0);
}
"#;

fn sampler(b: &mut WebGpu, filter: Filter) -> <WebGpu as Gpu>::Sampler {
    b.create_sampler(&SamplerDesc {
        min: filter,
        mag: filter,
        mip: Filter::Nearest,
        address: [AddressMode::Clamp; 3],
        lod_range: [0, f32::MAX.to_bits()],
        anisotropy: 1,
        compare: None,
        border: BorderColor::TransparentBlack,
    })
    .unwrap()
}

/// A 2 by 1 texture of `format` holding 0 and 1 (`depth32float` written through the depth draw).
fn zero_one(b: &mut WebGpu, format: Format) -> <WebGpu as Gpu>::TextureView {
    let (texture, view) = draw::texture_2d(
        b,
        format,
        2,
        1,
        TextureUsage::SAMPLE | TextureUsage::COPY_DST,
    )
    .unwrap();
    let bytes: Vec<u8> = match format {
        Format::Rgba8Unorm => vec![0, 0, 0, 0, 255, 255, 255, 255],
        _ => [0.0f32, 1.0].iter().flat_map(|v| v.to_le_bytes()).collect(),
    };
    b.write_texture(
        &TextureRegion {
            texture: &texture,
            mip: 0,
            layer: 0,
            origin: Origin::default(),
            stencil: false,
        },
        Extent {
            width: 2,
            height: 1,
            depth_or_layers: 1,
        },
        &bytes,
        bytes.len() as u32,
        1,
        WriteMode::Ordered,
    );
    view
}

/// Draws the middle sample of `view` through `sampler` and returns it.
fn sample_middle(
    b: &mut WebGpu,
    k: &Kit,
    view: &<WebGpu as Gpu>::TextureView,
    sampler: &<WebGpu as Gpu>::Sampler,
) -> f32 {
    let set = b
        .create_binding_set(&[
            BindingEntry {
                binding: 16,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Sampler(sampler),
            },
            BindingEntry {
                binding: 32,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(view),
            },
        ])
        .unwrap();
    begin(b, k, [0.0; 4]);
    b.draw(&draw_call(k, [None, Some(&set), None, None], &whole(1)));
    f32::from_le_bytes(finish(b, k, 4).try_into().unwrap())
}

/// Linear filtering halfway between 0 and 1, within the filter weights' precision (Direct3D asks
/// for at least 8 fractional bits; the RTX 3080 gives 0.5000076).
fn halfway(v: f32) -> bool {
    (v - 0.5).abs() < 1.0 / 256.0
}

/// Layouts follow the views bound: a filterable view takes a filtering sampler slot, which also takes a
/// point sampler, so one program bound with a point and then a linear sampler is one pipeline; a
/// depth view and an `r32float` view on a device made without `float32-filterable` take
/// unfilterable slots and are sampled at points, and refuse a linear sampler loudly; with
/// `float32-filterable`, `r32float` filters.
#[test]
pub(super) fn layouts_follow_each_views_filterability() {
    for float32_filterable in [true, false] {
        let without = if float32_filterable {
            wgpu::Features::empty()
        } else {
            // As in a browser: natively the adapter's own format features would filter anyway.
            wgpu::Features::FLOAT32_FILTERABLE
                | wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES
        };
        let backends = match std::env::var("WEBGPU_API").as_deref() {
            Ok("dx12") => wgpu::Backends::DX12,
            Ok("vulkan") => wgpu::Backends::VULKAN,
            Ok("metal") => wgpu::Backends::METAL,
            _ => wgpu::Backends::PRIMARY,
        };
        let mut b = pollster::block_on(draw::device_without(&draw::instance(backends), without))
            .unwrap()
            .0;
        let filters = b.caps().formats.uses[Format::R32Float as usize].contains(FormatUse::FILTER);
        if float32_filterable && !filters {
            eprintln!("this adapter has no float32-filterable");
            continue;
        }
        assert_eq!(filters, float32_filterable);
        let k = Kit {
            program: draw::program(&mut b, SAMPLE_MIDDLE_WGSL).unwrap(),
            ..kit(&mut b, Format::R32Float, 1, &draw::opaque())
        };
        let (point, linear) = (
            sampler(&mut b, Filter::Nearest),
            sampler(&mut b, Filter::Linear),
        );
        let rgba8 = zero_one(&mut b, Format::Rgba8Unorm);
        let before = b.counters().pipelines;
        assert_eq!(sample_middle(&mut b, &k, &rgba8, &point), 1.0);
        assert!(halfway(sample_middle(&mut b, &k, &rgba8, &linear)));
        assert_eq!(
            b.counters().pipelines - before,
            1,
            "point then linear: one pipeline"
        );
        for format in [Format::R32Float, Format::Depth32Float] {
            let view = zero_one(&mut b, format);
            assert_eq!(sample_middle(&mut b, &k, &view, &point), 1.0, "{format:?}");
            assert_eq!(b.status(), DeviceStatus::Ok, "{format:?}");
        }
        let r32 = zero_one(&mut b, Format::R32Float);
        if filters {
            assert!(halfway(sample_middle(&mut b, &k, &r32, &linear)));
            assert_eq!(b.status(), DeviceStatus::Ok);
        } else {
            sample_middle(&mut b, &k, &r32, &linear);
            assert_eq!(
                b.status(),
                DeviceStatus::Lost(LossReason::Error),
                "a linear sampler on an unfilterable view"
            );
        }
    }
}

/// The formats `texture-formats-tier1` adds or makes renderable: the 16-bit normalised ones exist,
/// and the 8-bit signed normalised ones render, blend and multisample, only on a device that has
/// them (natively wgpu's 16-bit-norm and adapter-specific format features; a browser device without
/// tier 1 is made the same way here), and a format without bits cannot be made.
#[test]
fn tier1_formats_are_declared_only_with_it() {
    let backends = match std::env::var("WEBGPU_API").as_deref() {
        Ok("dx12") => wgpu::Backends::DX12,
        Ok("vulkan") => wgpu::Backends::VULKAN,
        Ok("metal") => wgpu::Backends::METAL,
        _ => wgpu::Backends::PRIMARY,
    };
    let instance = draw::instance(backends);
    let sixteen = [
        Format::R16Unorm,
        Format::R16Snorm,
        Format::Rg16Unorm,
        Format::Rg16Snorm,
        Format::Rgba16Unorm,
        Format::Rgba16Snorm,
    ];
    let snorm8 = [Format::R8Snorm, Format::Rg8Snorm, Format::Rgba8Snorm];
    let tier1 = FormatUse::RENDER | FormatUse::BLEND;
    let mut b = pollster::block_on(draw::device_without(
        &instance,
        wgpu::Features::TEXTURE_FORMAT_16BIT_NORM
            | wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES,
    ))
    .unwrap()
    .0;
    for f in sixteen {
        assert!(
            b.caps().formats.uses[f as usize].is_empty(),
            "{f:?} without tier 1"
        );
        let made = draw::texture_2d(&mut b, f, 1, 1, TextureUsage::SAMPLE);
        assert!(made.is_err(), "{f:?} made without tier 1");
    }
    for f in snorm8 {
        let uses = b.caps().formats.uses[f as usize];
        assert!(
            uses.contains(FormatUse::SAMPLE | FormatUse::FILTER),
            "{f:?}: {uses:?}"
        );
        assert!(!uses.intersects(tier1), "{f:?} without tier 1: {uses:?}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
    let b = pollster::block_on(draw::device_on(&instance)).unwrap().0;
    let adapter_has = |f: Format| !b.caps().formats.uses[f as usize].is_empty();
    if !sixteen.into_iter().all(adapter_has) {
        eprintln!("this adapter has no 16-bit normalised formats");
        return;
    }
    for f in sixteen.into_iter().chain(snorm8) {
        let uses = b.caps().formats.uses[f as usize];
        assert!(uses.contains(FormatUse::SAMPLE), "{f:?}: {uses:?}");
        if f != Format::R16Snorm && f != Format::Rg16Snorm && f != Format::Rgba16Snorm {
            assert!(
                uses.contains(FormatUse::RENDER),
                "{f:?} with tier 1: {uses:?}"
            );
        }
    }
}

/// Programs are validated with what WebGPU's core language gives, never with nothing: a
/// fragment program reading its sample index is taken, one using 64-bit floats is refused, even
/// where the front validated it with every capability.
#[test]
fn programs_are_validated_with_webgpus_core_language() {
    let mut b = device();
    let module = |source: &str, entry: &str, stage| {
        let module = naga::front::wgsl::parse_str(source).unwrap();
        let info = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&module)
        .unwrap();
        ShaderModule {
            module,
            info,
            entry_point: entry.into(),
            stage,
            key: [0; 32],
        }
    };
    let sample = module(
        "@fragment fn ps(@builtin(sample_index) i: u32) -> @location(0) vec4f { return vec4f(f32(i)); }",
        "ps",
        ShaderStage::Fragment,
    );
    assert!(b.create_shader(&sample).is_ok());
    let wide = module(
        "@fragment fn ps() -> @location(0) vec4f { let x: f64 = 1.0lf; return vec4f(f32(x)); }",
        "ps",
        ShaderStage::Fragment,
    );
    assert!(matches!(b.create_shader(&wide), Err(GpuError::Invalid(_))));
    // An entry point is named with its stage: a vertex entry point asked for as a fragment one is
    // not in the module.
    let vertex = module(
        "@vertex fn vs() -> @builtin(position) vec4f { return vec4f(0.0); }",
        "vs",
        ShaderStage::Fragment,
    );
    assert_eq!(
        b.create_shader(&vertex).err(),
        Some(GpuError::Invalid("the module has no such entry point"))
    );
    assert_eq!(b.status(), DeviceStatus::Ok);
}

#[test]
fn step_rates_and_texel_buffers_are_reported_absent() {
    let mut b = device();
    assert!(!b.caps().features.contains(Features::INSTANCE_STEP_RATE));
    assert!(!b.caps().features.contains(Features::TEXEL_BUFFERS));
    let layout = |step| {
        let mut desc = VertexLayoutDesc {
            streams: [None; MAX_VERTEX_STREAMS],
            attributes: [None; MAX_VERTEX_STREAMS],
        };
        desc.streams[0] = Some(VertexStream { stride: 16, step });
        desc.attributes[0] = Some(VertexAttribute {
            location: 0,
            stream: 0,
            offset: 0,
            format: VertexFormat::Float32x4,
        });
        desc
    };
    assert!(
        b.create_vertex_layout(&layout(StepMode::Instance(1)))
            .is_ok()
    );
    for rate in [0, 2] {
        assert_eq!(
            b.create_vertex_layout(&layout(StepMode::Instance(rate)))
                .err(),
            Some(GpuError::Absent(Features::INSTANCE_STEP_RATE))
        );
    }
    let buffer = b
        .create_buffer(&BufferDesc {
            size: 256,
            usage: BufferUsage::STORAGE,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    let typed = b.create_binding_set(&[BindingEntry {
        binding: 32,
        stages: StageSet::FRAGMENT,
        resource: BindingResource::TexelBuffer {
            range: BufferRange {
                buffer: &buffer,
                offset: 0,
                size: 256,
            },
            format: Format::Rgba8Unorm,
            writable: false,
        },
    }]);
    assert_eq!(typed.err(), Some(GpuError::Absent(Features::TEXEL_BUFFERS)));
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A uniform buffer bound in a set and moved into a newer arena by a discard is read from there.
///
/// Its set named the older arena's API buffer; after the move the next draw takes a bind group of
/// the newer one, and never reads the older arena at the buffer's new offset, where other buffers
/// may live.
#[test]
fn a_bound_uniform_moved_into_a_newer_arena_is_read_from_there() {
    let mut b = device();
    let k = Kit {
        program: draw::program(&mut b, HELPERS_WGSL).unwrap(),
        ..kit(&mut b, Format::Rgba8Unorm, 2, &draw::opaque())
    };
    let vertex = constants(&mut b, 16, MapIntent::Often);
    let fragment = constants(&mut b, 16, MapIntent::Often);
    b.write_buffer(&vertex, 0, &unorm([0; 4]), WriteMode::Discard);
    b.write_buffer(&fragment, 0, &unorm([10, 20, 30, 255]), WriteMode::Discard);
    let block = |buffer| BufferRange {
        buffer,
        offset: 0,
        size: 16,
    };
    let helpers = b
        .create_binding_set(&[
            BindingEntry {
                binding: 0,
                stages: StageSet::VERTEX,
                resource: BindingResource::UniformBuffer(block(&vertex)),
            },
            BindingEntry {
                binding: 12,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::UniformBuffer(block(&fragment)),
            },
        ])
        .unwrap();
    let storage = |b: &WebGpu, buffer: &<WebGpu as Gpu>::Buffer| {
        crate::buffer_of(b, buffer).unwrap().storage.get()
    };
    let first = storage(&b, &fragment);
    // Uniform buffers made until the arena fills and a newer one takes them, each holding a
    // colour the draw must never show.
    let mut others = Vec::new();
    loop {
        let other = constants(&mut b, 16, MapIntent::Often);
        b.write_buffer(&other, 0, &unorm([1, 2, 3, 4]), WriteMode::Ordered);
        let newer = storage(&b, &other) != first;
        others.push(other);
        if newer {
            break;
        }
    }
    begin(&mut b, &k, [0.0; 4]);
    b.draw(&draw_call(
        &k,
        [None, None, None, Some(&helpers)],
        &whole(2),
    ));
    // Recorded work reads it, so the discard moves it, into the newer arena.
    b.write_buffer(
        &fragment,
        0,
        &unorm([200, 100, 50, 255]),
        WriteMode::Discard,
    );
    let newest = storage(&b, others.last().unwrap());
    assert_eq!(
        storage(&b, &fragment),
        newest,
        "the buffer moved into the newer arena"
    );
    b.draw(&draw_call(
        &k,
        [None, None, None, Some(&helpers)],
        &whole(2),
    ));
    let got = finish(&mut b, &k, 4);
    assert_eq!(b.status(), DeviceStatus::Ok);
    assert_eq!(got, [200, 100, 50, 255, 200, 100, 50, 255]);
}

/// A triangle whose corners come from a vertex buffer and colour from the constant buffer.
const VERTEX_COLOR_WGSL: &str = r#"
struct C { color: vec4f }
@group(1) @binding(0) var<uniform> c: C;
@vertex fn vs(@location(0) p: vec2f) -> @builtin(position) vec4f { return vec4f(p, 0.0, 1.0); }
@fragment fn ps() -> @location(0) vec4f { return c.color; }
"#;

/// A vertex buffer renamed between two draws of one pass is read from its new storage.
///
/// The `Discard` gives it new storage: the second draw reads it, so the triangle the first draw
/// could not draw (its corners all one point) is drawn; and no set is checked again (the bind
/// epoch stays) nor made again, as the buffer is in no set.
#[test]
fn a_vertex_buffer_renamed_between_draws_is_read_from_its_new_storage() {
    use wcontainers_gpu::draw::VertexBinding;
    let mut b = device();
    let k = Kit {
        program: draw::program(&mut b, VERTEX_COLOR_WGSL).unwrap(),
        vertex_layout: b
            .create_vertex_layout(&draw::layout(
                &[(8, StepMode::Vertex)],
                &[(0, 0, VertexFormat::Float32x2)],
            ))
            .unwrap(),
        ..kit(&mut b, Format::Rgba8Unorm, 1, &draw::opaque())
    };
    let corners = |c: [f32; 6]| -> Vec<u8> { c.iter().flat_map(|v| v.to_le_bytes()).collect() };
    let vertices = b
        .create_buffer(&BufferDesc {
            size: 24,
            usage: BufferUsage::VERTEX | BufferUsage::COPY_DST,
            intent: MapIntent::Often,
        })
        .unwrap();
    b.write_buffer(&vertices, 0, &corners([0.0; 6]), WriteMode::Ordered);
    let ub = constants(&mut b, 16, MapIntent::Rarely);
    b.write_buffer(&ub, 0, &unorm([30, 60, 90, 255]), WriteMode::Ordered);
    let s = set(&mut b, &ub, 0);
    let call = |b: &mut WebGpu| {
        let streams = [Some(VertexBinding {
            buffer: &vertices,
            offset: 0,
        })];
        b.draw(&DrawCall {
            vertex_buffers: &streams,
            ..draw_call(&k, [None, Some(&s), None, None], &whole(1))
        });
    };
    let before = *b.counters();
    begin(&mut b, &k, [0.0; 4]);
    call(&mut b);
    let epoch = b.bind_epoch;
    b.write_buffer(
        &vertices,
        0,
        &corners([-1.0, -1.0, 3.0, -1.0, -1.0, 3.0]),
        WriteMode::Discard,
    );
    assert_eq!(
        b.bind_epoch, epoch,
        "a buffer in no set had sets checked again"
    );
    call(&mut b);
    let got = finish(&mut b, &k, 4);
    assert_eq!(b.status(), DeviceStatus::Ok);
    let c = *b.counters();
    assert_eq!(c.renames - before.renames, 1, "{c:?}");
    assert_eq!(
        got,
        [30, 60, 90, 255],
        "the second draw read the old storage"
    );
    assert_eq!(c.bind_groups - before.bind_groups, 1, "{c:?}");
}

/// A uniform buffer no arena takes: each `Discard` behind a recorded draw gives it new storage.
fn own_constants(b: &mut WebGpu) -> <WebGpu as Gpu>::Buffer {
    b.create_buffer(&BufferDesc {
        size: 16,
        usage: BufferUsage::UNIFORM | BufferUsage::COPY_SRC,
        intent: MapIntent::Often,
    })
    .unwrap()
}

/// Every pixel shows the colour written just before its draw.
///
/// The uniform buffer is in a set and is renamed before each of the three draws, and each rename
/// checks the sets again (the bind epoch moves once a rename).
#[test]
fn a_uniform_renamed_before_each_of_three_draws_is_read_from_its_newest_storage() {
    let mut b = device();
    let k = kit(&mut b, Format::Rgba8Unorm, DRAWS, &draw::opaque());
    let ub = own_constants(&mut b);
    let s = set(&mut b, &ub, 0);
    let before = *b.counters();
    let epoch = b.bind_epoch;
    begin(&mut b, &k, [0.0; 4]);
    for i in 0..DRAWS {
        b.write_buffer(&ub, 0, &unorm(color_of(i)), WriteMode::Discard);
        assert_eq!(b.bind_epoch - epoch, u64::from(i), "after write {i}");
        draw_at(&mut b, &k, &s, Some(i));
    }
    let got = finish(&mut b, &k, 4);
    assert_eq!(b.status(), DeviceStatus::Ok);
    let want: Vec<u8> = (0..DRAWS).flat_map(color_of).collect();
    assert_eq!(got, want, "a draw read an older storage");
    assert_eq!(b.counters().renames - before.renames, u64::from(DRAWS - 1));
    // The set keeps the group of the newest storage alone.
    assert_eq!(b.objects.sets[&s.0].0.group_count(), 1);
}

/// Each draw reads the triangle written just before it.
///
/// The vertex buffer is renamed before each of three draws; draw `i` covers pixel `i` alone, so
/// one reading an older storage leaves its pixel clear.
#[test]
fn a_vertex_buffer_renamed_before_each_of_three_draws_is_read_from_its_newest_storage() {
    use wcontainers_gpu::draw::VertexBinding;
    let mut b = device();
    let k = Kit {
        program: draw::program(&mut b, VERTEX_COLOR_WGSL).unwrap(),
        vertex_layout: b
            .create_vertex_layout(&draw::layout(
                &[(8, StepMode::Vertex)],
                &[(0, 0, VertexFormat::Float32x2)],
            ))
            .unwrap(),
        ..kit(&mut b, Format::Rgba8Unorm, DRAWS, &draw::opaque())
    };
    // Pixel `i`'s left edge, in clip space: its centre is a third further.
    let covering = |i: u32| -> Vec<u8> {
        let x = -1.0 + 2.0 * i as f32 / DRAWS as f32;
        [x, -1.0, x + 0.9, -1.0, x, 3.0]
            .iter()
            .flat_map(|v: &f32| v.to_le_bytes())
            .collect()
    };
    let vertices = b
        .create_buffer(&BufferDesc {
            size: 24,
            usage: BufferUsage::VERTEX | BufferUsage::COPY_DST,
            intent: MapIntent::Often,
        })
        .unwrap();
    let ub = constants(&mut b, 16, MapIntent::Rarely);
    b.write_buffer(&ub, 0, &unorm([30, 60, 90, 255]), WriteMode::Ordered);
    let s = set(&mut b, &ub, 0);
    let before = *b.counters();
    begin(&mut b, &k, [0.0; 4]);
    for i in 0..DRAWS {
        b.write_buffer(&vertices, 0, &covering(i), WriteMode::Discard);
        let streams = [Some(VertexBinding {
            buffer: &vertices,
            offset: 0,
        })];
        b.draw(&DrawCall {
            vertex_buffers: &streams,
            ..draw_call(&k, [None, Some(&s), None, None], &whole(DRAWS))
        });
    }
    let got = finish(&mut b, &k, 4);
    assert_eq!(b.status(), DeviceStatus::Ok);
    assert_eq!(got, [30, 60, 90, 255].repeat(DRAWS as usize));
    assert_eq!(b.counters().renames - before.renames, u64::from(DRAWS - 1));
}

/// Three creations of one binding set need three destroys.
///
/// A set made again equal to a live one is that set, held until every creation is destroyed.
#[test]
fn an_equal_binding_set_lives_until_every_creation_is_destroyed() {
    use wcontainers_gpu::Object;
    let mut b = device();
    let ub = constants(&mut b, 16, MapIntent::Rarely);
    let sets: Vec<_> = (0..3).map(|_| set(&mut b, &ub, 0)).collect();
    let alive = b.objects.sets.len();
    for (k, s) in sets.into_iter().enumerate() {
        b.destroy(Object::BindingSet(s));
        let want = if k < 2 { alive } else { alive - 1 };
        assert_eq!(b.objects.sets.len(), want, "after destroy {k}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Three creations of one block need three destroys, as of one binding set.
#[test]
fn an_equal_block_lives_until_every_creation_is_destroyed() {
    let mut table = crate::draw::BlockTable::default();
    let desc = draw::solid();
    let made = [7, 8, 9].map(|id| table.get(&desc, id));
    assert_eq!(made.each_ref().map(|(b, _)| b.id), [7; 3]);
    assert_eq!(made.each_ref().map(|(_, new)| *new), [true, false, false]);
    assert_eq!(table.release(&made[0].0), None);
    let (again, new) = table.get(&desc, 10);
    assert_eq!((again.id, new), (7, false));
    let released = [&made[1].0, &made[2].0, &again].map(|b| table.release(b));
    assert_eq!(released, [None, None, Some(7)]);
    assert!(table.get(&desc, 11).1);
}

/// A set destroyed after its last creation and made again while a recorded draw still holds it is given out again, and draws.
#[test]
fn a_binding_set_made_again_while_recorded_work_holds_it_draws() {
    use wcontainers_gpu::Object;
    let mut b = device();
    let k = kit(&mut b, Format::Rgba8Unorm, 2, &draw::opaque());
    let ub = constants(&mut b, 16, MapIntent::Rarely);
    b.write_buffer(&ub, 0, &unorm(color_of(1)), WriteMode::Ordered);
    let first = set(&mut b, &ub, 0);
    let number = first.0;
    begin(&mut b, &k, [0.0; 4]);
    draw_at(&mut b, &k, &first, Some(0));
    b.destroy(Object::BindingSet(first));
    let again = set(&mut b, &ub, 0);
    assert_eq!(again.0, number);
    draw_at(&mut b, &k, &again, Some(1));
    let got = finish(&mut b, &k, 4);
    assert_eq!(b.status(), DeviceStatus::Ok);
    assert_eq!(got, color_of(1).repeat(2));
}

/// Programs binding different slots make one bind group layout each.
///
/// Programs whose bind groups differ make a bind group layout each, made once: one, two and
/// three of them count one, two and three.
#[test]
pub(super) fn each_distinct_bind_group_layout_is_made_once() {
    let mut b = device();
    let ub = constants(&mut b, 16, MapIntent::Rarely);
    let before = b.counters().group_layouts;
    for (n, binding) in [0u32, 1, 2].into_iter().enumerate() {
        let wgsl =
            renames::CONSTANT_COLOR_WGSL.replace("@binding(0)", &format!("@binding({binding})"));
        let k = Kit {
            program: draw::program(&mut b, &wgsl).unwrap(),
            ..kit(&mut b, Format::Rgba8Unorm, 1, &draw::opaque())
        };
        let s = b
            .create_binding_set(&[BindingEntry {
                binding,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::UniformBuffer(BufferRange {
                    buffer: &ub,
                    offset: 0,
                    size: 16,
                }),
            }])
            .unwrap();
        for _ in 0..2 {
            begin(&mut b, &k, [0.0; 4]);
            draw_at(&mut b, &k, &s, None);
            finish(&mut b, &k, 4);
        }
        assert_eq!(
            b.counters().group_layouts - before,
            n as u64 + 1,
            "binding {binding}"
        );
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Groups not bound since the last pruning go at the next, over three prunings.
///
/// Only groups no set holds go. A pruning comes at a submit once the table holds more than twice what the last one kept (and
/// more than 128): each round binds `n` new groups, then their sets and buffers are destroyed.
/// Round one's 129 are all bound since no pruning, so all stay; round two's 130 make 259, above
/// 258, and only they stay; round three's 131 make 261, above 260, and only they stay.
#[test]
fn bind_groups_not_bound_since_the_last_pruning_go_at_the_next() {
    use wcontainers_gpu::Object;
    let mut b = device();
    let k = kit(&mut b, Format::Rgba8Unorm, 1, &draw::opaque());
    assert_eq!(b.caches.groups(), 0);
    for (round, n) in [129usize, 130, 131].into_iter().enumerate() {
        let made: Vec<_> = (0..n)
            .map(|_| {
                let ub = own_constants(&mut b);
                let s = set(&mut b, &ub, 0);
                (ub, s)
            })
            .collect();
        begin(&mut b, &k, [0.0; 4]);
        for (_, s) in &made {
            draw_at(&mut b, &k, s, None);
        }
        b.end_pass();
        for (ub, s) in made {
            b.destroy(Object::BindingSet(s));
            b.destroy(Object::Buffer(ub));
        }
        b.submit();
        assert_eq!(b.caches.groups(), n, "after round {round}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Bind groups are pruned past twice the last kept; live ones stay.
///
/// The bind group table is pruned only once it holds more than twice what the last pruning kept,
/// and a pruning keeps the groups a live set holds.
///
/// One set made in round one stays alive and is never bound again; every other set and its
/// buffer is destroyed after its round. Round one's 129 groups are more than 128: a pruning, and
/// all were bound since none, so 129 stay. Round two's 129 make 258, not more than twice 129: no
/// pruning, 258. Round three's 1 makes 259: a pruning keeps rounds two and three (bound since the
/// last) and the live set's group, 131. Round four's 132 make 263, more than 262: 132 and the
/// live set's, 133.
#[test]
fn bind_groups_are_pruned_past_twice_the_last_kept_and_live_ones_stay() {
    use wcontainers_gpu::Object;
    let mut b = device();
    let k = kit(&mut b, Format::Rgba8Unorm, 1, &draw::opaque());
    let mut live = None;
    for (round, (n, want)) in [(129usize, 129usize), (129, 258), (1, 131), (132, 133)]
        .into_iter()
        .enumerate()
    {
        let mut made: Vec<_> = (0..n)
            .map(|_| {
                let ub = own_constants(&mut b);
                let s = set(&mut b, &ub, 0);
                (ub, s)
            })
            .collect();
        begin(&mut b, &k, [0.0; 4]);
        for (_, s) in &made {
            draw_at(&mut b, &k, s, None);
        }
        b.end_pass();
        if round == 0 {
            live = made.pop();
        }
        for (ub, s) in made {
            b.destroy(Object::BindingSet(s));
            b.destroy(Object::Buffer(ub));
        }
        b.submit();
        assert_eq!(b.caches.groups(), want, "after round {round}");
    }
    assert!(live.is_some(), "the live set");
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A compute pipeline is made once a program and goes with it.
///
/// Each compute program's pipeline is made once: one, two and three programs dispatched twice
/// each count one, two and three pipelines; each destroyed takes its pipeline and layout along.
#[test]
pub(super) fn each_compute_pipeline_is_made_once() {
    use wcontainers_gpu::{
        MAX_BINDING_SETS, draw::DispatchCall, draw::DispatchGroups, shader::ShaderStage,
    };
    let mut b = device();
    let before = b.counters().pipelines;
    let mut programs = Vec::new();
    for n in 1..=3u64 {
        let source = format!("@compute @workgroup_size({n}) fn go() {{}}");
        let s = draw::shader(&mut b, &source, "go", ShaderStage::Compute).unwrap();
        let p = b.create_program(&Program::Compute(&s)).unwrap();
        for _ in 0..2 {
            b.dispatch(&DispatchCall {
                program: &p,
                bindings: [None; MAX_BINDING_SETS],
                immediates: &[],
                groups: DispatchGroups::Direct([1, 1, 1]),
            })
            .unwrap();
        }
        assert_eq!(b.counters().pipelines - before, n, "program {n}");
        programs.push(p);
    }
    // Each program destroyed takes its pipeline and its layout with it.
    let made = b.held();
    for (k, p) in programs.into_iter().enumerate() {
        b.destroy(wcontainers_gpu::Object::Program(p));
        assert_eq!(
            b.held(),
            (made.0 - (k + 1), made.1 - (k + 1)),
            "after destroying program {k}"
        );
    }
    b.submit();
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Destroyed binding sets leave the table once it has doubled.
///
/// Binding sets destroyed leave the table at the first submit that finds it holding more than
/// twice what the last pruning kept (and more than 128); live ones stay.
///
/// 129 made and destroyed: all go. 64 kept and 65 destroyed: the 64 stay. 65 more destroyed: 129,
/// above 128, so the 64 stay. 64 more destroyed: 128, not above, so all 128 wait.
#[test]
fn destroyed_binding_sets_leave_the_table_when_it_has_doubled() {
    use wcontainers_gpu::Object;
    let mut b = device();
    let make = |b: &mut WebGpu, n: usize| -> Vec<_> {
        (0..n)
            .map(|_| {
                let ub = constants(b, 16, MapIntent::Rarely);
                let s = set(b, &ub, 0);
                (ub, s)
            })
            .collect()
    };
    let destroy = |b: &mut WebGpu, made: Vec<_>| {
        for (ub, s) in made {
            b.destroy(Object::BindingSet(s));
            b.destroy(Object::Buffer(ub));
        }
    };
    assert_eq!(b.caches.sets(), 0);
    let all = make(&mut b, 129);
    destroy(&mut b, all);
    b.submit();
    assert_eq!(b.caches.sets(), 0, "129 destroyed");
    let kept = make(&mut b, 64);
    let gone = make(&mut b, 65);
    destroy(&mut b, gone);
    b.submit();
    assert_eq!(b.caches.sets(), 64, "64 kept, 65 destroyed");
    let gone = make(&mut b, 65);
    destroy(&mut b, gone);
    b.submit();
    assert_eq!(b.caches.sets(), 64, "65 more destroyed");
    let gone = make(&mut b, 64);
    destroy(&mut b, gone);
    b.submit();
    assert_eq!(b.caches.sets(), 128, "64 more destroyed");
    destroy(&mut b, kept);
    assert_eq!(b.status(), DeviceStatus::Ok);
}
