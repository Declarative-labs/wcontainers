//! Frames shown in the host's windows: each picture drawn texel for pixel into a texture of four
//! bytes a texel, read back, and copied into what the device context its frame names draws into,
//! in the call that names it. Nothing of a window or of a device context is kept between frames,
//! so that the program may close its windows at any time.

use wcontainers_gpu::{
    Gpu, MAX_COLOR_TARGETS, Object,
    caps::FormatUse,
    draw::{ColorAttachment, LoadOp, PassDesc, StoreOp},
    format::Format,
    passes::PassTracker,
    resource::{
        Extent, Origin, ReadSource, TextureDesc, TextureDimension, TextureRegion, TextureUsage,
        TextureViewDesc, ViewDimension,
    },
};

use crate::blit::Blits;
use crate::device::HostWindows;
use crate::passing::Passing;
use crate::resources::Resource;
use crate::states::Retired;

/// The formats of four bytes of colour a texel: blue first, as a device context takes them, and
/// red first.
const FOUR_BYTES: [Format; 4] = [
    Format::Bgra8Unorm,
    Format::Bgra8UnormSrgb,
    Format::Rgba8Unorm,
    Format::Rgba8UnormSrgb,
];

/// The format a picture of `format` is painted in: its own where that is of four bytes of colour,
/// so that its bytes are shown as they are, else the first of those with blue first and red first
/// that the device draws into.
fn painted_format<B: Gpu>(backend: &B, format: Format) -> Option<Format> {
    let own = FOUR_BYTES.contains(&format).then_some(format);
    let drawn = |f: &Format| backend.caps().formats.uses[*f as usize].contains(FormatUse::RENDER);
    own.into_iter()
        .chain([Format::Bgra8Unorm, Format::Rgba8Unorm])
        .find(drawn)
}

/// One level and layer of `resource` to be shown in the window that the device context the frontend names `handle` draws into.
pub struct Frame<'a, B: Gpu> {
    pub resource: &'a Resource<B>,
    pub level: u32,
    pub layer: u32,
    pub handle: u64,
}

/// Shows `frame` in its window, after the open pass, drawn with the context's own `blits`.
pub fn show<B: HostWindows>(
    backend: &mut B,
    tracker: &mut PassTracker<B>,
    blits: &mut Blits<B>,
    frame: &Frame<'_, B>,
    retired: &Retired<B>,
) -> Result<(), String> {
    let &Frame {
        resource,
        level,
        layer,
        handle,
    } = frame;
    let mut passing = Passing::new(retired);
    tracker.close(backend).map_err(|e| format!("{e:?}"))?;
    let (texture, desc) = resource.texture().ok_or("a buffer shown as a frame")?;
    let format = resource
        .format()
        .ok_or("a frame of a format the device lacks")?;
    let painted =
        painted_format(backend, format).ok_or("no format of four bytes the device draws")?;
    let (width, height) = ((desc.width >> level).max(1), (desc.height >> level).max(1));
    let view = |format, dimension, base_mip, base_layer| TextureViewDesc {
        format,
        dimension,
        base_mip,
        mip_count: 1,
        base_layer,
        layer_count: 1,
        stencil: false,
    };
    let picture = backend
        .create_view(texture, &view(format, ViewDimension::D2Array, level, layer))
        .map_err(|e| format!("{e:?}"))?;
    let picture = passing.keep(picture, Object::TextureView);
    let target = backend
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: painted,
            width,
            height,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::RENDER | TextureUsage::COPY_SRC,
            cube: false,
            reinterpret: false,
        })
        .map_err(|e| format!("{e:?}"))?;
    let target = passing.keep(target, Object::Texture);
    let drawn = backend
        .create_view(&target, &view(painted, ViewDimension::D2, 0, 0))
        .map_err(|e| format!("{e:?}"))?;
    let drawn = passing.keep(drawn, Object::TextureView);
    let mut colors = [const { None }; MAX_COLOR_TARGETS];
    colors[0] = Some(ColorAttachment {
        view: &drawn,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::DontCare,
        store: StoreOp::Store,
    });
    backend.begin_pass(&PassDesc {
        colors,
        depth: None,
        empty: None,
        occlusion: None,
    });
    let blitted = blits.show(backend, &mut passing, &picture, (width, height));
    backend.end_pass();
    blitted?;
    let mut rows = vec![0; 4 * width as usize * height as usize];
    let source = ReadSource::Texture {
        region: TextureRegion {
            texture: &target,
            mip: 0,
            layer: 0,
            origin: Origin { x: 0, y: 0, z: 0 },
            stencil: false,
        },
        extent: Extent {
            width,
            height,
            depth_or_layers: 1,
        },
    };
    backend
        .read_back_now(&source, &mut rows)
        .map_err(|e| format!("the frame's read back: {e:?}"))?;
    if matches!(painted, Format::Rgba8Unorm | Format::Rgba8UnormSrgb) {
        for texel in rows.as_chunks_mut::<4>().0 {
            texel.swap(0, 2);
        }
    }
    if !backend.paint(handle, width, height, &rows) {
        return Err("a frame for a device context that draws into nothing".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::ffi::CString;
    use std::sync::Arc;

    use wcontainers_gallium::{Gallium, GalliumContext, values};
    use wcontainers_gpu::StandaloneGpu;
    use wcontainers_gpu::error::DeviceStatus;
    use wcontainers_gpu_recording::{Recorder, RecorderConfig};
    use wcontainers_gpu_trace::{Traced, TracedConfig};

    use super::*;
    use crate::driver::tests::{HOST, context as driven};
    use crate::driver::{Driver, DriverContext};
    use crate::pipe::*;
    use crate::resources::tests::{Device, pipe_box, template_of};

    type Held<B> = Arc<Resource<B>>;
    /// A picture painted: its device context, width, height and rows.
    type Painted = (u64, u32, u32, Vec<u8>);

    /// A device that draws into those of the formats of four bytes a texel that `drawn` names, and
    /// into no other of them.
    fn drawing(drawn: &[Format]) -> Device {
        let mut device = Device::new();
        let mut caps = device.backend.caps().clone();
        for format in FOUR_BYTES {
            let uses = &mut caps.formats.uses[format as usize];
            uses.set(FormatUse::RENDER, drawn.contains(&format));
        }
        let Ok(backend) = StandaloneGpu::new(RecorderConfig { caps: Some(caps) });
        device.backend = backend;
        device
    }

    /// The bytes of texel `n` of `level` and `layer` as a picture red first holds them, told apart
    /// from every other.
    fn texel(level: u32, layer: u32, n: u32) -> [u8; 4] {
        [20 * level + 1, 30 * layer + 2, 10 * n + 3, 255].map(|v| v as u8)
    }

    fn part(level: u32, layer: u32, texels: u32) -> Vec<u8> {
        (0..texels).flat_map(|n| texel(level, layer, n)).collect()
    }

    /// The same texels as a device context takes them: blue first.
    fn painted(level: u32, layer: u32, texels: u32) -> Vec<u8> {
        let texels = (0..texels).map(|n| texel(level, layer, n));
        texels.flat_map(|[r, g, b, a]| [b, g, r, a]).collect()
    }

    /// A picture of `width` by `height` texels of `format`, three levels and three layers, each
    /// texel of [`part`], which is only sampled.
    fn of<B: HostWindows>(
        driver: &Driver<B>,
        context: &DriverContext<B>,
        [width, height]: [u32; 2],
        format: u32,
    ) -> Held<B> {
        let mut template = template_of(PIPE_TEXTURE_2D_ARRAY, [width, height, 3], 3, format);
        template.bind = PIPE_BIND_SAMPLER_VIEW;
        let made = Arc::new(driver.resource_create(&template).expect("a texture"));
        let usage = values::MapFlags(PIPE_MAP_WRITE);
        for level in 0..3 {
            let [w, h] = [width, height].map(|n| (n >> level).max(1));
            for layer in 0..3 {
                let texels = part(level, layer, w * h);
                let area = pipe_box([0, 0, layer, w, h, 1]);
                context.texture_subdata(&made, level, usage, &area, &texels, 4 * w, 0);
            }
        }
        made
    }

    /// What was painted since the last look, of the test's host.
    fn taken() -> Vec<Painted> {
        HOST.with_borrow_mut(|host| std::mem::take(&mut host.painted))
    }

    /// Each frame is the level and layer named, painted into the device context its handle names, at the size of that level: three
    /// device contexts, whichever is shown first and last.
    #[test]
    fn a_frame_is_painted_into_its_own_device_context() {
        let (driver, context) = driven(drawing(&FOUR_BYTES));
        taken();
        let sizes = [[4u32, 2], [2, 4], [5, 2], [4, 3]];
        let held = sizes.map(|size| of(&driver, &context, size, PIPE_FORMAT_R8G8B8A8_UNORM));
        let mut want = Vec::new();
        for (of, level, layer, handle) in [
            (0, 0, 2, 7),
            (0, 1, 1, 9),
            (0, 0, 0, 7),
            (0, 1, 2, 7),
            (0, 0, 1, 9),
            (0, 2, 1, 9),
            (1, 0, 1, 7),
            (1, 2, 2, 9),
            (1, 1, 0, 9),
            (0, 1, 0, 11),
            (0, 0, 1, 9),
            (0, 0, 0, 11),
            // Of another width alone than the one before, and of another height.
            (0, 0, 0, 7),
            (2, 0, 0, 7),
            (0, 0, 0, 7),
            (3, 0, 0, 7),
            (0, 0, 0, 7),
        ] {
            driver.flush_frontbuffer(Some(&context), &held[of], level, layer, handle, &[]);
            let [width, height] = sizes[of].map(|n| (n >> level).max(1));
            want.push((handle, width, height, painted(level, layer, width * height)));
        }
        assert_eq!(taken(), want);
        assert_eq!(driver.backend().status(), DeviceStatus::Ok);
        assert_eq!(driver.backend().violations(), [""; 0]);
    }

    /// A picture is painted blue first whichever order its own bytes are in and whichever of the formats of four bytes it is drawn
    /// in: its own where the device draws into it, so that the bytes of one of sRGB are shown as they are, else one with blue first
    /// or one with red first; one of another kind is drawn into four bytes. None is painted where the device draws into none of
    /// four bytes.
    #[test]
    fn a_frame_is_painted_blue_first_whatever_it_is_drawn_in() {
        use Format as F;
        let (red_first, blue_first) = (PIPE_FORMAT_R8G8B8A8_UNORM, PIPE_FORMAT_B8G8R8A8_UNORM);
        let turned = |rows: Vec<u8>| -> Vec<u8> {
            let texels = rows.as_chunks::<4>().0.iter();
            texels.flat_map(|&[r, g, b, a]| [b, g, r, a]).collect()
        };
        // Each: the picture's format, those of four bytes drawn into, and whether its bytes are as they are painted or turned.
        for (picture, drawn, as_they_are) in [
            (red_first, &FOUR_BYTES[..], false),
            (red_first, &[F::Bgra8Unorm], false),
            (red_first, &[F::Rgba8Unorm], false),
            (blue_first, &FOUR_BYTES[..], true),
            (blue_first, &[F::Rgba8Unorm], true),
            (blue_first, &[F::Bgra8Unorm], true),
            (PIPE_FORMAT_R8G8B8A8_SRGB, &FOUR_BYTES[..], false),
            (PIPE_FORMAT_B8G8R8A8_SRGB, &FOUR_BYTES[..], true),
        ] {
            let (driver, context) = driven(drawing(drawn));
            taken();
            let held = of(&driver, &context, [4, 2], picture);
            driver.flush_frontbuffer(Some(&context), &held, 0, 1, 3, &[]);
            let own = part(0, 1, 8);
            let rows = if as_they_are { own } else { turned(own) };
            assert_eq!(taken(), [(3, 4, 2, rows)], "{picture} drawn in {drawn:?}");
            assert_eq!(driver.backend().status(), DeviceStatus::Ok);
        }
        // A picture of half floats, drawn into four bytes a texel.
        let (driver, context) = driven(drawing(&FOUR_BYTES));
        taken();
        let mut template = template_of(
            PIPE_TEXTURE_2D,
            [2, 1, 1],
            1,
            PIPE_FORMAT_R16G16B16A16_FLOAT,
        );
        template.bind = PIPE_BIND_SAMPLER_VIEW;
        let held = Arc::new(driver.resource_create(&template).expect("a texture"));
        // 0.2, 0.4, 0.6 and 1 as half floats, then 1, 0, 0.5 and 0.
        let halves: [u16; 8] = [0x3266, 0x3666, 0x38cd, 0x3c00, 0x3c00, 0, 0x3800, 0];
        let bytes: Vec<u8> = halves.iter().flat_map(|h| h.to_le_bytes()).collect();
        let (usage, area) = (
            values::MapFlags(PIPE_MAP_WRITE),
            pipe_box([0, 0, 0, 2, 1, 1]),
        );
        context.texture_subdata(&held, 0, usage, &area, &bytes, 16, 0);
        driver.flush_frontbuffer(Some(&context), &held, 0, 0, 4, &[]);
        let rows = vec![153, 102, 51, 255, 128, 0, 255, 0];
        assert_eq!(taken(), [(4, 2, 1, rows)]);
        // None of four bytes drawn into.
        let (driver, context) = driven(drawing(&[]));
        let held = of(&driver, &context, [4, 2], red_first);
        driver.flush_frontbuffer(Some(&context), &held, 0, 0, 3, &[]);
        assert_eq!(taken(), []);
    }

    /// A frame of no context, of a buffer or for a device context that draws into nothing is not painted, and the next is.
    #[test]
    fn a_frame_that_cannot_be_shown_leaves_the_next() {
        let mut device = drawing(&FOUR_BYTES);
        let buffer = Arc::new(device.buffer(&[1; 64]));
        let (driver, context) = driven(device);
        taken();
        let held = of(&driver, &context, [4, 2], PIPE_FORMAT_R8G8B8A8_UNORM);
        driver.flush_frontbuffer(None, &held, 0, 0, 7, &[]);
        driver.flush_frontbuffer(Some(&context), &buffer, 0, 0, 7, &[]);
        driver.flush_frontbuffer(Some(&context), &held, 0, 0, 0, &[]);
        HOST.with_borrow_mut(|host| _ = host.unpainted.insert(8));
        driver.flush_frontbuffer(Some(&context), &held, 0, 0, 8, &[]);
        assert_eq!(taken(), []);
        driver.flush_frontbuffer(Some(&context), &held, 1, 1, 7, &[]);
        assert_eq!(taken(), [(7, 2, 1, painted(1, 1, 2))]);
        assert_eq!(driver.backend().status(), DeviceStatus::Ok);
    }

    /// What a frame makes on the device is given back after it, into whichever device context and of whichever size it is
    /// painted: as much is held after each later frame as after the first of its picture's size.
    #[test]
    fn a_frame_keeps_nothing_of_its_own() {
        let caps = drawing(&FOUR_BYTES).backend.caps().clone();
        let config = TracedConfig {
            inner: RecorderConfig { caps: Some(caps) },
            file: None,
        };
        let Ok(device) = <Traced<Recorder> as StandaloneGpu>::new(config) else {
            panic!("no device");
        };
        let driver = Driver::new(device, CString::new("traced").expect("a name"));
        let context = driver.context_create(0, 0).expect("a context");
        taken();
        let held = of(&driver, &context, [4, 2], PIPE_FORMAT_R8G8B8A8_UNORM);
        let show = |level, handle| {
            driver.flush_frontbuffer(Some(&context), &held, level, 0, handle, &[]);
            driver.shared().backend().held()
        };
        let first = [show(0, 5), show(1, 5)];
        for (level, handle) in [(0, 5), (1, 6), (0, 6), (1, 5), (0, 9), (0, 9)] {
            assert_eq!(
                show(level, handle),
                first[level as usize],
                "level {level} into {handle}"
            );
        }
        assert_eq!(taken().len(), 8);
        let mut backend = driver.shared().backend();
        assert_eq!(backend.status(), DeviceStatus::Ok);
        assert_eq!(backend.inner().violations(), [""; 0]);
    }
}
