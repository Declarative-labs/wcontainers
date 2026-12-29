//! What the interface's shared helpers leave on a device whose calls are refused one after another, and what they keep
//! while a front changes sizes: a traced device counts the objects held on it.

use wcontainers_gpu::caps::{Caps, Features};
use wcontainers_gpu::draw::{DrawCall, DrawRange, Viewport};
use wcontainers_gpu::error::{DeviceStatus, GpuError};
use wcontainers_gpu::format::Format;
use wcontainers_gpu::helpers::Helpers;
use wcontainers_gpu::occlusion::{CountedDraw, OcclusionCounter, PooledTexture};
use wcontainers_gpu::passes::PooledKey;
use wcontainers_gpu::passes::{ColorTarget, PassTargets, PassTracker, Target};
use wcontainers_gpu::resource::{
    BufferDesc, BufferUsage, CompareFn, Extent, MapIntent, Origin, QueryKind, ReadSource,
    ReadState, TextureDesc, TextureDimension, TextureRegion, TextureUsage, TextureViewDesc,
    ViewDimension, WriteMode,
};
use wcontainers_gpu::shader::{Program, ShaderModule, ShaderStage};
use wcontainers_gpu::state::{
    BlendDesc, ColorWrites, CullMode, DepthStencilDesc, FillMode, FrontFace, ProvokingVertex,
    RasterDesc, RenderTargetBlend, Topology, VertexLayoutDesc,
};
use wcontainers_gpu::{Gpu, MAX_COLOR_TARGETS, MAX_VERTEX_STREAMS, RingKind, StandaloneGpu};
use wcontainers_gpu_recording::{Recorder, RecorderConfig};
use wcontainers_gpu_trace::{Traced, TracedConfig};

type Device = Traced<Recorder>;

/// A traced device with `change` made to what the recording back end declares.
fn device(change: impl FnOnce(&mut Caps)) -> Device {
    let make = |caps| {
        let inner = RecorderConfig { caps };
        <Device as StandaloneGpu>::new(TracedConfig { inner, file: None }).expect("a device")
    };
    let mut caps = make(None).caps().clone();
    change(&mut caps);
    make(Some(caps))
}

fn healthy(mut b: Device) {
    assert_eq!(b.inner().violations(), [""; 0]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Runs `work` with each of its fallible calls refused in turn, as a device out of memory would, until it needs no more;
/// `left` is told after each run, with `state`, which both see. What a refused run made and kept the next one does not ask
/// for again, so the next refusal comes sooner by the two calls each such object takes at the most. Gives how many
/// refusals there were.
fn each_call_refused<S>(
    b: &mut Device,
    state: &mut S,
    work: impl Fn(&mut Device, &mut S) -> Result<(), GpuError>,
    left: impl Fn(&mut Device, &mut S, &str),
) -> u32 {
    let (mut calls, mut refused) = (0u32, 0);
    loop {
        let before = b.held();
        b.refuse_after(Some(calls));
        let done = work(b, state);
        b.refuse_after(None);
        left(b, state, &format!("call {calls} refused"));
        match done {
            Ok(()) => return refused,
            Err(e) => assert_eq!(e, GpuError::OutOfMemory, "call {calls}"),
        }
        refused += 1;
        assert!(refused < 300, "each refusal leaves an object more");
        let kept = b.held().saturating_sub(before) as u32;
        calls = (calls + 1).saturating_sub(2 * kept);
    }
}

/// Each of two reads back withheld, and the fence of their work, is pending however often it is asked for, and waited for or let
/// go is what it is.
#[test]
fn what_is_withheld_is_pending_until_it_is_let_go() {
    let mut b = device(|_| ());
    let words = [[1u8, 2, 3, 4], [5, 6, 7, 8]];
    let reads = words.map(|word| {
        let desc = BufferDesc {
            size: 4,
            usage: BufferUsage::COPY_SRC | BufferUsage::COPY_DST | BufferUsage::READ_BACK,
            intent: MapIntent::Rarely,
        };
        let buffer = b.create_buffer(&desc).expect("a buffer");
        b.write_buffer(&buffer, 0, &word, WriteMode::Ordered);
        let source = ReadSource::Buffer {
            buffer: &buffer,
            offset: 0,
            size: 4,
        };
        b.read_back(&source).expect("a read back")
    });
    // Both are there by then.
    let fence = b.submit();
    b.withhold(true);
    for _ in 0..3 {
        assert!(!b.fence_done(&fence));
        assert_eq!(
            reads.each_ref().map(|read| b.read_state(read)),
            [ReadState::Pending; 2]
        );
    }
    let [first, second] = reads;
    let mut got = [[0; 4]; 2];
    b.wait_read(&first);
    b.finish_read(first, &mut got[0]);
    b.withhold(false);
    b.wait_fence(&fence);
    assert!(b.fence_done(&fence));
    b.wait_read(&second);
    assert_eq!(b.read_state(&second), ReadState::Ready);
    b.finish_read(second, &mut got[1]);
    assert_eq!(got, words);
    healthy(b);
}

/// Filling mip levels by draws leaves nothing but the built-in blocks and programs the device keeps, whichever call is
/// refused: from a 2D array's levels, a 3D texture's slices, and a cube read through copies of its levels.
#[test]
fn mips_refused_at_any_call_leave_the_built_in_programs_alone() {
    let texture = |format, dimension, layers, cube| TextureDesc {
        dimension,
        format,
        width: 4,
        height: 4,
        depth_or_layers: layers,
        mip_levels: 3,
        samples: 1,
        usage: TextureUsage::RENDER
            | TextureUsage::SAMPLE
            | TextureUsage::COPY_SRC
            | TextureUsage::COPY_DST,
        cube,
        reinterpret: false,
    };
    for (desc, values) in [
        (
            texture(Format::Rgba8Unorm, TextureDimension::D2, 2, false),
            Format::Rgba8Unorm,
        ),
        (
            texture(Format::Rgba8Unorm, TextureDimension::D3, 4, false),
            Format::Rgba8Unorm,
        ),
        (
            texture(Format::Rgba16Uint, TextureDimension::D2, 6, true),
            Format::Rgba16Unorm,
        ),
    ] {
        let mut b = device(|caps| caps.features.remove(Features::TEXTURE_VIEWS));
        let t = b.create_texture(&desc).expect("a texture");
        let layers = 0..desc.depth_or_layers;
        let refused = each_call_refused(
            &mut b,
            &mut (),
            |b, ()| Helpers::generate_mips_by_draws(b, &t, &desc, values, 1..3, layers.clone()),
            |b, (), when| {
                // The blend, raster and vertex layout blocks, four of depth and stencil, and two samplers.
                let kept = b.helpers();
                let kept = 9 * usize::from(kept.builtins.is_some()) + kept.programs.len();
                assert_eq!(b.held(), 1 + kept, "{desc:?}: {when}");
            },
        );
        // The blocks, two shaders and their program, then two views and a set a level at the least.
        assert!(refused >= 9 + 3 + 6, "{desc:?}: {refused}");
        assert_eq!(b.held(), 1 + 9 + 1, "{desc:?}");
        healthy(b);
    }
}

fn target(b: &mut Device, size: (u32, u32), format: Format, samples: u32) -> Target<Device> {
    let (width, height) = size;
    let texture = b.create_texture(&TextureDesc {
        dimension: TextureDimension::D2,
        format,
        width,
        height,
        depth_or_layers: 1,
        mip_levels: 1,
        samples,
        usage: TextureUsage::RENDER
            | TextureUsage::COPY_SRC
            | TextureUsage::COPY_DST
            | TextureUsage::SAMPLE,
        cube: false,
        reinterpret: false,
    });
    let texture = texture.expect("a texture");
    let view = b.create_view(
        &texture,
        &TextureViewDesc {
            format,
            dimension: ViewDimension::D2,
            base_mip: 0,
            mip_count: 1,
            base_layer: 0,
            layer_count: 1,
            stencil: false,
        },
    );
    Target {
        view: view.expect("a view"),
        texture,
        format,
        mip: 0,
        layer: 0,
        depth_slice: 0,
        width,
        height,
        samples,
    }
}

fn released(b: &mut Device, t: Target<Device>) {
    b.destroy(wcontainers_gpu::Object::TextureView(t.view));
    b.destroy(wcontainers_gpu::Object::Texture(t.texture));
}

fn targets(colors: &[&Target<Device>], depth: Option<&Target<Device>>) -> PassTargets<Device> {
    PassTargets {
        colors: std::array::from_fn(|i| {
            colors.get(i).map(|t| ColorTarget {
                target: (*t).clone(),
                resolve: None,
            })
        }),
        depth: depth.cloned(),
        empty: None,
    }
}

fn read(b: &mut Device, t: &Target<Device>) -> Vec<u8> {
    let mut bytes = vec![0; (t.width * t.height * 4) as usize];
    let source = ReadSource::Texture {
        region: TextureRegion {
            texture: &t.texture,
            mip: t.mip,
            layer: t.layer,
            origin: Origin::default(),
            stencil: false,
        },
        extent: Extent {
            width: t.width,
            height: t.height,
            depth_or_layers: 1,
        },
    };
    b.read_back_now(&source, &mut bytes).expect("read back");
    bytes
}

/// Passes fitting a target into ever other sizes keep no more temporaries than one pass can need, eight colour targets and
/// what each resolves into, those last used; and each still clears the target through its own: one of a size kept long
/// ago as one of a size just used, and two of one pass where the pool is full.
#[test]
fn fitted_passes_of_many_sizes_keep_a_few_temporaries() {
    let mut b = device(|_| {});
    let mut passes = PassTracker::default();
    let small = target(&mut b, (2, 2), Format::Rgba8Unorm, 1);
    let own = b.held();
    let most = PassTracker::<Device>::MOST_POOLED;
    assert_eq!(most, 8 + 8);
    let sizes: Vec<u32> = (3..3 + 3 * most as u32).collect();
    for (n, &width) in sizes.iter().chain(&[sizes[sizes.len() - 1], 3]).enumerate() {
        let large = target(&mut b, (width, 3), Format::Rgba8Unorm, 1);
        passes
            .set_targets(&mut b, targets(&[&large, &small], None))
            .expect("the targets");
        let green = (n % 251) as f32 / 255.0;
        let colour = [0.0, green, 1.0, 1.0].map(f32::to_bits);
        passes.clear_color(&mut b, 1, colour).expect("a clear");
        passes.close(&mut b).expect("the pass");
        let want = [0, (n % 251) as u8, 255, 255].repeat(4);
        assert_eq!(read(&mut b, &small), want, "pass {n}, {width} wide");
        released(&mut b, large);
        assert_eq!(passes.pool.len(), (n + 1).min(most), "pass {n}");
        if n < sizes.len() {
            // Of ever other sizes, the ones just used.
            let mut kept: Vec<u32> = passes.pool.iter().map(|t| t.key.width).collect();
            kept.sort_unstable();
            assert_eq!(kept, sizes[(n + 1).saturating_sub(most)..=n], "pass {n}");
        }
        assert_eq!(b.held(), own + 2 * passes.pool.len(), "pass {n}");
    }
    let mut kept: Vec<u32> = passes.pool.iter().map(|t| t.key.width).collect();
    kept.sort_unstable();
    let last = &sizes[sizes.len() + 1 - most..];
    assert_eq!(kept, [&[3], last].concat());
    // One temporary of the pool, the one used longest ago, and a new one of another format: the one used longest ago
    // but that goes.
    let other = target(&mut b, (2, 2), Format::Bgra8Unorm, 1);
    let large = target(&mut b, (last[0], 3), Format::Rgba8Unorm, 1);
    let all = targets(&[&large, &small, &other], None);
    passes.set_targets(&mut b, all).expect("the targets");
    let red = [1.0, 0.0, 0.0, 1.0].map(f32::to_bits);
    for index in [1, 2] {
        passes.clear_color(&mut b, index, red).expect("a clear");
    }
    passes.close(&mut b).expect("the pass");
    assert_eq!(read(&mut b, &small), [255, 0, 0, 255].repeat(4));
    assert_eq!(read(&mut b, &other), [0, 0, 255, 255].repeat(4));
    let held = |passes: &PassTracker<Device>| {
        let mut kept: Vec<(u32, Format)> = passes
            .pool
            .iter()
            .map(|t| (t.key.width, t.key.format))
            .collect();
        kept.sort_unstable_by_key(|(width, format)| (*format as usize, *width));
        kept
    };
    let rgba = |widths: &[u32]| widths.iter().map(|&w| (w, Format::Rgba8Unorm)).collect();
    let both = |widths: &[u32]| {
        let mut kept: Vec<(u32, Format)> = rgba(widths);
        kept.push((last[0], Format::Bgra8Unorm));
        kept.sort_unstable_by_key(|(width, format)| (*format as usize, *width));
        kept
    };
    assert_eq!(held(&passes), both(&[&[3, last[0]], &last[2..]].concat()));
    // Each new size then takes the place of the one used longest ago, not of the one beside the last to go.
    for (n, width) in [(3, 100), (4, 101)] {
        let large = target(&mut b, (width, 3), Format::Rgba8Unorm, 1);
        let all = targets(&[&large, &small], None);
        passes.set_targets(&mut b, all).expect("the targets");
        passes.clear_color(&mut b, 1, red).expect("a clear");
        passes.close(&mut b).expect("the pass");
        let new: Vec<u32> = (100..=width).collect();
        let want = [&[3, last[0]], &last[n..], &new].concat();
        assert_eq!(held(&passes), both(&want), "{width} wide");
    }
    healthy(b);
}

/// A fitted pass refused at any call leaves only temporaries in the pool, none of them taken.
#[test]
fn a_fitted_pass_refused_at_any_call_leaves_its_temporaries_free() {
    let mut b = device(|_| {});
    let small = target(&mut b, (2, 2), Format::Rgba8Unorm, 1);
    let other = target(&mut b, (2, 4), Format::Rgba8Unorm, 1);
    let large = target(&mut b, (4, 4), Format::Rgba8Unorm, 1);
    let own = b.held();
    let refused = each_call_refused(
        &mut b,
        &mut PassTracker::default(),
        |b, passes| {
            let all = targets(&[&large, &small, &other], None);
            passes.set_targets(b, all)?;
            passes.clear_color(b, 1, [1.0f32.to_bits(); 4])?;
            passes.close(b)
        },
        |b, passes, when| {
            // A refused pass left its clear pending: the front gives the targets up.
            *passes = PassTracker {
                targets: None,
                ..core::mem::take(passes)
            };
            assert_eq!(b.held(), own + 2 * passes.pool.len(), "{when}");
            assert!(passes.pool.len() <= 2, "{when}");
        },
    );
    // A texture and a view of each temporary at the least.
    assert!(refused >= 4, "{refused}");
    assert_eq!(read(&mut b, &small), [255; 16]);
    healthy(b);
}

/// A program and state blocks drawing white over the whole target at a depth of a quarter, where that is less.
struct Pipeline {
    program: <Device as Gpu>::Program,
    blend: <Device as Gpu>::Blend,
    depth_stencil: <Device as Gpu>::DepthStencil,
    raster: <Device as Gpu>::Raster,
    vertex_layout: <Device as Gpu>::VertexLayout,
}

fn pipeline(b: &mut Device) -> Pipeline {
    let text = "@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
            return vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.25, 1.0);
        }
        @fragment fn fs() -> @location(0) vec4<f32> { return vec4<f32>(1.0); }";
    let mut shader = |entry, stage| {
        let module = ShaderModule::from_wgsl(text, entry, stage).expect("a module");
        b.create_shader(&module).expect("a shader")
    };
    let vertex = shader("vs", ShaderStage::Vertex);
    let fragment = shader("fs", ShaderStage::Fragment);
    let program = b.create_program(&Program::Render {
        vertex: &vertex,
        fragment: Some(&fragment),
    });
    let program = program.expect("a program");
    let blend = b.create_blend(&BlendDesc {
        targets: [RenderTargetBlend {
            blend: None,
            writes: ColorWrites::all(),
        }; MAX_COLOR_TARGETS],
        same_for_all: true,
        alpha_to_coverage: false,
        logic_op: None,
    });
    let blend = blend.expect("a blend");
    let depth_stencil = b.create_depth_stencil(&DepthStencilDesc {
        depth_compare: Some(CompareFn::Less),
        depth_write: true,
        stencil: None,
        stencil_read_mask: [0xff; 2],
        stencil_write_mask: [0xff; 2],
        depth_bounds: None,
    });
    let depth_stencil = depth_stencil.expect("a depth state");
    let raster = b.create_raster(&RasterDesc {
        fill: FillMode::Solid,
        cull: CullMode::None,
        front: FrontFace::CounterClockwise,
        depth_bias: 0,
        depth_bias_slope: 0,
        depth_bias_clamp: 0,
        depth_clip: true,
        scissor: false,
        line_width: 1.0f32.to_bits(),
        provoking: ProvokingVertex::First,
        depth_minus_one: false,
        sample_mask: !0,
    });
    let raster = raster.expect("a raster state");
    let vertex_layout = b.create_vertex_layout(&VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    });
    let vertex_layout = vertex_layout.expect("a layout");
    Pipeline {
        program,
        blend,
        depth_stencil,
        raster,
        vertex_layout,
    }
}

impl Pipeline {
    /// A draw of it into a target of `size`.
    fn call<'a>(&'a self, viewports: &'a [Viewport; 1]) -> DrawCall<'a, Device> {
        DrawCall {
            program: &self.program,
            blend: &self.blend,
            depth_stencil: &self.depth_stencil,
            raster: &self.raster,
            vertex_layout: &self.vertex_layout,
            bindings: [None; 4],
            vertex_buffers: &[],
            index: None,
            topology: Topology::TriangleList,
            restart: false,
            viewports,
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
}

/// A clear asked while a pass is open covers what that pass drew, colour and depth, and is made once.
#[test]
fn a_clear_after_a_draw_covers_it() {
    let mut b = device(|_| {});
    let mut passes = PassTracker::default();
    let color = target(&mut b, (2, 2), Format::Rgba8Unorm, 1);
    let depth = target(&mut b, (2, 2), Format::Depth32Float, 1);
    let red = [1.0f32, 0.0, 0.0, 1.0].map(f32::to_bits);
    let green = [0.0f32, 1.0, 0.0, 1.0].map(f32::to_bits);
    let own = targets(&[&color], Some(&depth));
    passes.set_targets(&mut b, own).expect("the targets");
    for (first, then) in [(0.25f32, 0.75f32), (0.5, 0.125)] {
        passes.clear_color(&mut b, 0, red).expect("a clear");
        passes
            .clear_depth_stencil(&mut b, Some(first.to_bits()), None)
            .expect("a clear");
        passes.before_draw(&mut b, &[]).expect("a pass");
        assert!(passes.is_open());
        passes.clear_color(&mut b, 0, green).expect("a clear");
        assert!(!passes.is_open());
        passes.before_draw(&mut b, &[]).expect("a pass");
        passes
            .clear_depth_stencil(&mut b, Some(then.to_bits()), None)
            .expect("a clear");
        assert!(!passes.is_open());
        passes.close(&mut b).expect("the pass");
        assert_eq!(read(&mut b, &color), [0, 255, 0, 255].repeat(4));
        assert_eq!(read(&mut b, &depth), then.to_le_bytes().repeat(4));
    }
    healthy(b);
}

/// A target of a level and layer of its own is drawn there, by itself and through the temporary of a fitted pass.
#[test]
fn a_target_is_its_own_level_and_layer() {
    let mut b = device(|_| {});
    let mut passes = PassTracker::default();
    let texture = b.create_texture(&TextureDesc {
        dimension: TextureDimension::D2,
        format: Format::Rgba8Unorm,
        width: 8,
        height: 8,
        depth_or_layers: 4,
        mip_levels: 3,
        samples: 1,
        usage: TextureUsage::RENDER | TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
        cube: false,
        reinterpret: false,
    });
    let texture = texture.expect("a texture");
    let at = |b: &mut Device, mip: u32, layer: u32| {
        let view = b.create_view(
            &texture,
            &TextureViewDesc {
                format: Format::Rgba8Unorm,
                dimension: ViewDimension::D2,
                base_mip: mip,
                mip_count: 1,
                base_layer: layer,
                layer_count: 1,
                stencil: false,
            },
        );
        Target {
            view: view.expect("a view"),
            texture,
            format: Format::Rgba8Unorm,
            mip,
            layer,
            depth_slice: 0,
            width: 8 >> mip,
            height: 8 >> mip,
            samples: 1,
        }
    };
    let large = target(&mut b, (8, 8), Format::Rgba8Unorm, 1);
    let [own, other] = [at(&mut b, 1, 2), at(&mut b, 2, 1)];
    let green = [0.0f32, 1.0, 0.0, 1.0].map(f32::to_bits);
    for (first, fitted) in [(&own, false), (&large, true)] {
        let all = match fitted {
            false => targets(&[first], None),
            true => targets(&[first, &other], None),
        };
        passes.set_targets(&mut b, all).expect("the targets");
        let index = usize::from(fitted);
        passes.clear_color(&mut b, index, green).expect("a clear");
        passes.close(&mut b).expect("the pass");
    }
    for t in [&own, &other] {
        let texels = (t.width * t.height) as usize;
        assert_eq!(read(&mut b, t), [0, 255, 0, 255].repeat(texels));
    }
    // Where a level and a layer are taken for each other nothing was drawn.
    for (mip, layer) in [(2, 2), (1, 1)] {
        let t = at(&mut b, mip, layer);
        assert!(read(&mut b, &t).iter().all(|&v| v == 0), "{mip} {layer}");
    }
    healthy(b);
}

/// The tracker's occlusion queries run in the open pass and the next, one at a time, each telling its own indices; a
/// count of the counter's runs alone too, and keeps no draw outside one.
#[test]
fn queries_run_one_at_a_time_in_the_open_pass_and_the_next() {
    let mut b = device(|_| {});
    let made = pipeline(&mut b);
    let color = target(&mut b, (2, 2), Format::Rgba8Unorm, 1);
    let depth = target(&mut b, (2, 2), Format::Depth32Float, 1);
    let mut passes = PassTracker::default();
    let set = b.create_query_set(QueryKind::OcclusionAny, 4);
    let set = set.expect("a set");
    let own = targets(&[&color], Some(&depth));
    let invalid = |why| Err(GpuError::Invalid(why));
    let begun = passes.begin_query(&mut b);
    assert_eq!(begun, invalid("begin_query without an occlusion set"));
    passes.set_targets(&mut b, own).expect("the targets");
    passes.set_occlusion(&mut b, set, 4).expect("a set");
    passes
        .clear_depth_stencil(&mut b, Some(0.5f32.to_bits()), None)
        .expect("a clear");
    let whole = [Viewport {
        x: 0,
        y: 0,
        width: 2.0f32.to_bits(),
        height: 2.0f32.to_bits(),
        min_depth: 0,
        max_depth: 1.0f32.to_bits(),
    }];
    let mut ranges = Vec::new();
    // The first draw passes; the second, behind it, does not; the third runs after a clear, begun before its pass.
    passes.before_draw(&mut b, &[]).expect("a pass");
    for turn in 0..3 {
        if turn == 2 {
            passes
                .clear_depth_stencil(&mut b, Some(0.5f32.to_bits()), None)
                .expect("a clear");
        }
        passes.begin_query(&mut b).expect("a query");
        let again = passes.begin_query(&mut b);
        assert_eq!(again, invalid("begin_query while a query runs"));
        passes.before_draw(&mut b, &[]).expect("a pass");
        b.draw(&made.call(&whole));
        ranges.push(passes.end_query(&mut b).expect("its end"));
        let again = passes.end_query(&mut b).map(|_| ());
        assert_eq!(again, invalid("end_query without a running query"));
    }
    passes.close(&mut b).expect("the pass");
    assert_eq!(ranges, [0..1, 1..2, 2..3]);
    let read = b.read_queries(&set, 0, 3).expect("a read back");
    b.wait_read(&read);
    let mut words = [0; 24];
    b.finish_read(read, &mut words);
    let passed = words.as_chunks::<8>().0;
    let passed: Vec<bool> = passed.iter().map(|w| u64::from_le_bytes(*w) != 0).collect();
    assert_eq!(passed, [true, false, true]);

    let mut counter = OcclusionCounter::default();
    let counted = CountedDraw {
        counting: &made.program,
        alpha_to_coverage: false,
        writes_depth_stencil: true,
        instances_step_by_one: true,
    };
    let call = made.call(&whole);
    let kept = counter.draw(&mut b, &mut passes, &call, &counted);
    assert_eq!((kept, counter.draws.len()), (Ok(()), 0));
    let ended = counter.end(&mut b, &mut passes);
    assert_eq!(
        ended,
        invalid("a counted query ended that was not begun").map(|()| 0)
    );
    counter.begin(&mut b, &mut passes).expect("a count");
    let again = counter.begin(&mut b, &mut passes);
    assert_eq!(again, invalid("a counted query begun while one runs"));
    healthy(b);
}

/// Counted queries over targets of ever other sizes and sample counts keep no more counting targets than their pool
/// holds and one copy of a depth target, and count each sample drawn.
#[test]
fn counted_queries_of_many_sizes_keep_a_few_counting_targets() {
    let mut b = device(|_| {});
    let Pipeline {
        program,
        blend,
        depth_stencil,
        raster,
        vertex_layout,
    } = pipeline(&mut b);
    let own = b.held();
    let mut passes = PassTracker::default();
    let mut counter = OcclusionCounter::default();
    let most = OcclusionCounter::<Device>::MOST_TARGETS as u32;
    // Each size once, by turns of one sample and of four, the last again and the first; then a size of one sample and of
    // four, six more, the first of those again, two more, and one of four samples.
    let each = (1..=3 * most)
        .chain([3 * most, 1])
        .zip([1, 4].into_iter().cycle());
    let after = [
        (90, 1),
        (90, 4),
        (91, 1),
        (92, 1),
        (93, 1),
        (94, 1),
        (95, 1),
        (96, 1),
        (91, 1),
        (97, 1),
        (98, 1),
        (99, 4),
    ];
    let each = each.chain(after);
    for (n, (width, samples)) in each.enumerate() {
        let color = target(&mut b, (width, 2), Format::Rgba8Unorm, samples);
        let depth = target(&mut b, (width, 2), Format::Depth32Float, samples);
        passes
            .set_targets(&mut b, targets(&[&color], Some(&depth)))
            .expect("the targets");
        passes
            .clear_depth_stencil(&mut b, Some(0.5f32.to_bits()), None)
            .expect("a clear");
        counter.begin(&mut b, &mut passes).expect("a query");
        let viewports = [Viewport {
            x: 0,
            y: 0,
            width: (width as f32).to_bits(),
            height: 2.0f32.to_bits(),
            min_depth: 0,
            max_depth: 1.0f32.to_bits(),
        }];
        let call = DrawCall {
            program: &program,
            blend: &blend,
            depth_stencil: &depth_stencil,
            raster: &raster,
            vertex_layout: &vertex_layout,
            bindings: [None; 4],
            vertex_buffers: &[],
            index: None,
            topology: Topology::TriangleList,
            restart: false,
            viewports: &viewports,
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
        };
        let counted = CountedDraw {
            counting: &program,
            alpha_to_coverage: false,
            writes_depth_stencil: true,
            instances_step_by_one: true,
        };
        // The second of two alike is behind what the first wrote.
        for _ in 0..2 {
            let kept = counter.draw(&mut b, &mut passes, &call, &counted);
            kept.expect("a kept draw");
            passes.before_draw(&mut b, &[]).expect("a pass");
            b.draw(&call);
        }
        let count = counter.end(&mut b, &mut passes).expect("a count");
        let what = format!("query {n}, {width} wide, {samples} samples");
        assert_eq!(count, u64::from(width * 2 * samples), "{what}");
        for t in [color, depth] {
            released(&mut b, t);
        }
        assert!(counter.targets.len() <= most as usize, "{what}");
        // A texture and a view of each, and of the depth copy, and the two blends.
        assert_eq!(
            b.held(),
            own + 2 * (counter.targets.len() + 1) + 2,
            "{what}"
        );
    }
    let mut kept: Vec<(u32, u32)> = counter
        .targets
        .iter()
        .map(|t| (t.key.width, t.key.samples))
        .collect();
    kept.sort_unstable();
    // Those used last: the size of 91 was used again since those of 92 and 93 were.
    let singles = [91, 94, 95, 96, 97, 98, 99].map(|width| (width, 1));
    assert_eq!(kept, [&singles[..], &[(99, 4)]].concat());
    healthy(b);
}

/// A counter released gives back every object it holds, each of its kinds and each of several, and starts as new.
#[test]
fn a_released_counter_gives_back_every_object() {
    let mut b = device(|_| {});
    let made = [pipeline(&mut b), pipeline(&mut b)];
    let mut counter = OcclusionCounter::default();
    let mut pooled = |width| {
        let t = target(&mut b, (width, 2), Format::R16Float, 1);
        PooledTexture {
            key: PooledKey {
                width,
                height: 2,
                format: t.format,
                samples: 1,
            },
            texture: t.texture,
            view: t.view,
        }
    };
    counter.targets = vec![pooled(3), pooled(4)];
    (counter.depth_copy, counter.saved) = (Some(pooled(5)), Some(pooled(6)));
    for (n, made) in made.into_iter().enumerate() {
        counter.blends[n] = Some(made.blend);
        counter.summing[n] = Some(made.program);
    }
    let sum = b.create_buffer(&BufferDesc {
        size: 8,
        usage: BufferUsage::COPY_DST,
        intent: MapIntent::Rarely,
    });
    counter.sum_buffer = Some(sum.expect("a buffer"));
    (counter.running, counter.sum, counter.on_gpu) = (true, 7, true);
    let before = b.held();
    counter.release(&mut b);
    // Four textures and their views, two blends, two programs and a buffer.
    assert_eq!(before - b.held(), 13);
    // The next count is one of its own.
    let held = b.held();
    let mut passes = PassTracker::default();
    let color = target(&mut b, (4, 4), Format::Rgba8Unorm, 1);
    passes
        .set_targets(&mut b, targets(&[&color], None))
        .expect("the targets");
    counter.begin(&mut b, &mut passes).expect("a count");
    assert_eq!(counter.end(&mut b, &mut passes), Ok(0));
    counter.release(&mut b);
    passes.release(&mut b).expect("no pass");
    released(&mut b, color);
    assert_eq!(b.held(), held);
    healthy(b);
}

/// The targets put back are the front's, the clears asked of the others forgotten, whether or not the pass into those could be
/// closed: what is drawn after goes into its own.
#[test]
fn targets_put_back_are_the_fronts_though_the_pass_was_refused() {
    let one = [1.0f32.to_bits(); 4];
    for refused in [false, true] {
        let mut b = device(|_| {});
        // Two of unlike sizes, drawn through temporaries, which closing copies back.
        let sizes = [(4, 4), (2, 2)];
        let others = sizes.map(|size| target(&mut b, size, Format::Rgba8Unorm, 1));
        let own = target(&mut b, (4, 4), Format::Rgba8Unorm, 1);
        let mut passes = PassTracker::default();
        let into = targets(&[&others[0], &others[1]], None);
        passes.set_targets(&mut b, into).expect("the targets");
        passes.clear_color(&mut b, 0, one).expect("a clear");
        b.refuse_after(refused.then_some(0));
        let closed = passes.put_back(&mut b, Some(targets(&[&own], None)));
        b.refuse_after(None);
        let said = if refused {
            Err(GpuError::OutOfMemory)
        } else {
            Ok(())
        };
        assert_eq!(closed, said);
        passes.before_draw(&mut b, &[]).expect("a pass");
        passes.close(&mut b).expect("a pass");
        assert_eq!(read(&mut b, &own), [0; 64], "no clear of the others");
        passes.clear_color(&mut b, 0, one).expect("a clear");
        passes.close(&mut b).expect("a pass");
        assert_eq!(read(&mut b, &own), [255; 64], "refused {refused}");
        let first = if refused { [0; 64] } else { [255; 64] };
        assert_eq!(read(&mut b, &others[0]), first, "refused {refused}");
        assert_eq!(read(&mut b, &others[1]), [0; 16]);
        healthy(b);
    }
}

type Asked<'a> = (
    &'a str,
    Box<dyn Fn(&mut Device) -> Result<(), GpuError> + 'a>,
);

/// Each call a device out of memory may refuse is refused past those let through, by the one count, and does nothing: no object is
/// made, no texel changed and no workgroup run. One let through does what it does.
#[test]
fn each_fallible_call_past_those_let_through_is_refused() {
    let mut b = device(|_| {});
    let own = target(&mut b, (2, 2), Format::Rgba8Unorm, 1);
    let made = pipeline(&mut b);
    let text = "@compute @workgroup_size(1) fn main() {}";
    let module = ShaderModule::from_wgsl(text, "main", ShaderStage::Compute).expect("a module");
    let shader = b.create_shader(&module).expect("a shader");
    let program = b.create_program(&Program::Compute(&shader));
    let program = program.expect("a program");
    let desc = BufferDesc {
        size: 64,
        usage: BufferUsage::UNIFORM | BufferUsage::COPY_SRC | BufferUsage::READ_BACK,
        intent: MapIntent::Rarely,
    };
    let buffer = b.create_buffer(&desc).expect("a buffer");
    let queries = b.create_query_set(QueryKind::OcclusionAny, 2);
    let queries = queries.expect("a query set");
    let surface = b.create_surface(1).expect("a surface");
    b.configure_surface(&surface, Format::Rgba8Unorm, 2, 2, false)
        .expect("a surface");
    let source = || ReadSource::Buffer {
        buffer: &buffer,
        offset: 0,
        size: 16,
    };
    let sampler = wcontainers_gpu::resource::SamplerDesc {
        min: wcontainers_gpu::resource::Filter::Nearest,
        mag: wcontainers_gpu::resource::Filter::Nearest,
        mip: wcontainers_gpu::resource::Filter::Nearest,
        address: [wcontainers_gpu::resource::AddressMode::Clamp; 3],
        lod_range: [0; 2],
        anisotropy: 1,
        compare: None,
        border: wcontainers_gpu::resource::BorderColor::TransparentBlack,
    };
    let entry = wcontainers_gpu::resource::BindingEntry {
        binding: 0,
        stages: wcontainers_gpu::shader::StageSet::FRAGMENT,
        resource: wcontainers_gpu::resource::BindingResource::UniformBuffer(
            wcontainers_gpu::resource::BufferRange {
                buffer: &buffer,
                offset: 0,
                size: 16,
            },
        ),
    };
    let whole = [wcontainers_gpu::draw::ScissorRect {
        x: 0,
        y: 0,
        width: 2,
        height: 2,
    }];
    let white = wcontainers_gpu::ClearValue::Color([1.0f32.to_bits(); 4]);
    let texture = TextureDesc {
        dimension: TextureDimension::D2,
        format: Format::Rgba8Unorm,
        width: 2,
        height: 2,
        depth_or_layers: 1,
        mip_levels: 1,
        samples: 1,
        usage: TextureUsage::RENDER,
        cube: false,
        reinterpret: false,
    };
    let view = TextureViewDesc {
        format: Format::Rgba8Unorm,
        dimension: ViewDimension::D2,
        base_mip: 0,
        mip_count: 1,
        base_layer: 0,
        layer_count: 1,
        stencil: false,
    };
    let done = |r: Result<_, GpuError>| r.map(|_: <Device as Gpu>::Buffer| ());
    let blend = BlendDesc {
        targets: [RenderTargetBlend {
            blend: None,
            writes: ColorWrites::all(),
        }; MAX_COLOR_TARGETS],
        same_for_all: true,
        alpha_to_coverage: false,
        logic_op: None,
    };
    let depth = DepthStencilDesc {
        depth_compare: None,
        depth_write: false,
        stencil: None,
        stencil_read_mask: [0xff; 2],
        stencil_write_mask: [0xff; 2],
        depth_bounds: None,
    };
    let raster = RasterDesc {
        fill: FillMode::Solid,
        cull: CullMode::None,
        front: FrontFace::CounterClockwise,
        depth_bias: 0,
        depth_bias_slope: 0,
        depth_bias_clamp: 0,
        depth_clip: true,
        scissor: false,
        line_width: 1.0f32.to_bits(),
        provoking: ProvokingVertex::First,
        depth_minus_one: false,
        sample_mask: !0,
    };
    let layout = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    let bindings = [None; 4];
    let dispatch = wcontainers_gpu::draw::DispatchCall {
        program: &program,
        bindings,
        immediates: &[],
        groups: wcontainers_gpu::draw::DispatchGroups::Direct([2, 1, 1]),
    };
    let viewport = [Viewport {
        x: 0,
        y: 0,
        width: 2.0f32.to_bits(),
        height: 2.0f32.to_bits(),
        min_depth: 0,
        max_depth: 1.0f32.to_bits(),
    }];
    let call = made.call(&viewport);
    let calls: [Asked<'_>; 21] = [
        ("a buffer", Box::new(|b| done(b.create_buffer(&desc)))),
        ("a texture", Box::new(|b| done(b.create_texture(&texture)))),
        (
            "a view",
            Box::new(|b| done(b.create_view(&own.texture, &view))),
        ),
        ("a sampler", Box::new(|b| done(b.create_sampler(&sampler)))),
        ("a shader", Box::new(|b| done(b.create_shader(&module)))),
        (
            "a program",
            Box::new(|b| done(b.create_program(&Program::Compute(&shader)))),
        ),
        ("a blend", Box::new(|b| done(b.create_blend(&blend)))),
        (
            "a depth state",
            Box::new(|b| done(b.create_depth_stencil(&depth))),
        ),
        (
            "a raster state",
            Box::new(|b| done(b.create_raster(&raster))),
        ),
        (
            "a layout",
            Box::new(|b| done(b.create_vertex_layout(&layout))),
        ),
        (
            "a binding set",
            Box::new(|b| done(b.create_binding_set(std::slice::from_ref(&entry)))),
        ),
        (
            "a query set",
            Box::new(|b| done(b.create_query_set(QueryKind::OcclusionAny, 1))),
        ),
        ("a surface", Box::new(|b| done(b.create_surface(2)))),
        ("a frame", Box::new(|b| done(b.current_texture(&surface)))),
        ("a read back", Box::new(|b| done(b.read_back(&source())))),
        (
            "a read of queries",
            Box::new(|b| done(b.read_queries(&queries, 0, 1))),
        ),
        (
            "a read back now",
            Box::new(|b| b.read_back_now(&source(), &mut [0; 16])),
        ),
        (
            "a clear of boxes",
            Box::new(|b| b.clear_rects(&own.view, Format::Rgba8Unorm, white, &whole)),
        ),
        (
            "a ring write",
            Box::new(|b| {
                let mut at = [0];
                done(b.write_buffer_ring(RingKind::Data, &[&[1; 16]], 16, &mut at))
            }),
        ),
        ("a dispatch", Box::new(|b| b.dispatch(&dispatch))),
        (
            "a capture",
            Box::new(|b| b.capture_vertices(&call, &[], false)),
        ),
    ];
    for (what, call) in &calls {
        let (held, ran) = (b.held(), b.workgroups());
        b.refuse_after(Some(0));
        assert_eq!(call(&mut b), Err(GpuError::OutOfMemory), "{what}");
        assert_eq!((b.held(), b.workgroups()), (held, ran), "{what}");
        assert_eq!(b.refuse_after(None), Some(0), "{what}");
        assert_eq!(read(&mut b, &own), [0; 16], "{what}");
    }
    for (what, call) in &calls {
        b.refuse_after(Some(1));
        let _ = call(&mut b);
        assert_eq!(b.refuse_after(None), Some(0), "{what} is one call");
    }
    assert_eq!((read(&mut b, &own), b.workgroups()), (vec![255; 16], 2));
}
