//! Frames shown in the host's windows: each window's surface on the back end, made at its first
//! frame, and the picture drawn over it texel for pixel.

use wcontainers_gpu::{
    Gpu, MAX_COLOR_TARGETS, Object, caps::FormatUse, draw::ColorAttachment, draw::LoadOp,
    draw::PassDesc, draw::StoreOp, format::Format, passes::PassTracker, resource::TextureViewDesc,
    resource::ViewDimension,
};

use crate::blit::Blits;
use crate::device::HostWindows;
use crate::passing::Passing;
use crate::resources::Resource;
use crate::states::Retired;

/// The host windows frames were shown in and that were open at the last one's making.
pub struct Windows<B: HostWindows> {
    shown: Vec<Window<B>>,
    /// How many windows were ever registered, which numbers the next.
    registered: u32,
}

impl<B: HostWindows> Default for Windows<B> {
    fn default() -> Self {
        Windows {
            shown: Vec::new(),
            registered: 0,
        }
    }
}

/// A host window the driver presents to.
struct Window<B: HostWindows> {
    host: B::Window,
    surface: B::Surface,
    /// Width, height and format the surface is configured for.
    configured: Option<(u32, u32, Format)>,
}

/// The format a window shows a picture of `format` in.
fn window_format<B: Gpu>(backend: &B, format: Format) -> Option<Format> {
    [format, Format::Bgra8Unorm, Format::Rgba8Unorm]
        .into_iter()
        .find(|f| backend.caps().formats.uses[*f as usize].contains(FormatUse::PRESENT))
}

impl<B: HostWindows> Windows<B> {
    /// Where `host` is among the windows, a surface made for it now where it has none; those the program has closed give theirs back.
    fn at(&mut self, backend: &mut B, host: B::Window) -> Result<usize, String> {
        if let Some(at) = self.shown.iter().position(|w| w.host == host) {
            return Ok(at);
        }
        let closed = self
            .shown
            .extract_if(.., |w| !backend.is_open(&w.host))
            .collect::<Vec<_>>();
        for closed in closed {
            backend.destroy(Object::Surface(closed.surface));
        }
        let id = self.registered;
        if !backend.register(id, host.clone()) {
            return Err("a window the back end cannot present to".into());
        }
        self.registered += 1;
        let surface = backend.create_surface(id).map_err(|e| format!("{e:?}"))?;
        self.shown.push(Window {
            host,
            surface,
            configured: None,
        });
        Ok(self.shown.len() - 1)
    }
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
    windows: &mut Windows<B>,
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
    let shown = window_format(backend, format).ok_or("no format the window shows")?;
    let (width, height) = ((desc.width >> level).max(1), (desc.height >> level).max(1));
    // Asked at each frame: a device context may draw into another window than it did, and its number may be used again.
    let host = backend.window_of(handle);
    let host = host.ok_or("a frame for a device context that draws into no window")?;
    let at = windows.at(backend, host)?;
    let window = &mut windows.shown[at];
    if window.configured != Some((width, height, shown)) {
        backend
            .configure_surface(&window.surface, shown, width, height, false)
            .map_err(|e| format!("{e:?}"))?;
        window.configured = Some((width, height, shown));
    }
    let target = backend
        .current_texture(&window.surface)
        .map_err(|e| format!("{e:?}"))?;
    let picture = backend
        .create_view(
            texture,
            &TextureViewDesc {
                format,
                dimension: ViewDimension::D2Array,
                base_mip: level,
                mip_count: 1,
                base_layer: layer,
                layer_count: 1,
                stencil: false,
            },
        )
        .map_err(|e| format!("{e:?}"))?;
    let picture = passing.keep(picture, Object::TextureView);
    let mut colors = [const { None }; MAX_COLOR_TARGETS];
    colors[0] = Some(ColorAttachment {
        view: &target,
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
    let painted = blits.show(backend, &mut passing, &picture, (width, height));
    backend.end_pass();
    painted?;
    let shown = backend.present(&window.surface);
    shown.map_err(|e| format!("{e:?}"))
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
    use crate::driver::tests::{HOST, Host, context};
    use crate::driver::{Driver, DriverContext};
    use crate::pipe::*;
    use crate::resources::tests::{Device, pipe_box, template_of};

    type Held = Arc<Resource<Recorder>>;
    type Shown = (u32, Format, [u32; 2], Vec<u8>);

    /// A device whose windows show the formats `presents` alone.
    fn presenting(presents: &[Format]) -> Device {
        let mut device = Device::new();
        let mut caps = device.backend.caps().clone();
        for (at, uses) in caps.formats.uses.iter_mut().enumerate() {
            let shown = presents.iter().any(|f| *f as usize == at);
            uses.set(FormatUse::PRESENT, shown);
        }
        let Ok(backend) = StandaloneGpu::new(RecorderConfig { caps: Some(caps) });
        device.backend = backend;
        device
    }

    /// The bytes of texel `n` of `level` and `layer`, told apart from every other.
    fn texel(level: u32, layer: u32, n: u32) -> [u8; 4] {
        [20 * level + 1, 30 * layer + 2, 10 * n + 3, 255].map(|v| v as u8)
    }

    fn part(level: u32, layer: u32, texels: u32) -> Vec<u8> {
        (0..texels).flat_map(|n| texel(level, layer, n)).collect()
    }

    /// A picture of 4 by 2 texels, three levels and three layers.
    fn picture(driver: &Driver<Recorder>, context: &DriverContext<Recorder>) -> Held {
        sized(driver, context, [4, 2])
    }

    fn sized(driver: &Driver<Recorder>, context: &DriverContext<Recorder>, size: [u32; 2]) -> Held {
        of(driver, context, size, PIPE_FORMAT_R8G8B8A8_UNORM)
    }

    fn of(
        driver: &Driver<Recorder>,
        context: &DriverContext<Recorder>,
        [width, height]: [u32; 2],
        format: u32,
    ) -> Held {
        let mut template = template_of(PIPE_TEXTURE_2D_ARRAY, [width, height, 3], 3, format);
        template.bind = PIPE_BIND_RENDER_TARGET | PIPE_BIND_SAMPLER_VIEW;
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

    /// The frames shown, none of which waits for its window's refresh: Gallium's window system paces them.
    fn shown(driver: &Driver<Recorder>) -> Vec<Shown> {
        let backend = driver.backend();
        let frames = backend.shown();
        frames
            .map(|(window, format, size, paced, texels)| {
                assert!(!paced, "window {window}");
                (window, format, size, texels.to_vec())
            })
            .collect()
    }

    /// Each frame is the level and layer named, in the window its handle names, one window a handle whichever is shown first
    /// and last, at the size of that level.
    #[test]
    fn a_frame_is_shown_in_its_own_window() {
        let own = Format::Rgba8Unorm;
        let (driver, context) = context(presenting(&[own]));
        let mut want = Vec::new();
        let sizes = [[4u32, 2], [2, 4], [5, 2], [4, 3]];
        let held = sizes.map(|size| sized(&driver, &context, size));
        for (of, level, layer, handle, window) in [
            (0, 0, 2, 7, 0),
            (0, 1, 1, 9, 1),
            (0, 0, 0, 7, 0),
            (0, 1, 2, 7, 0),
            (0, 1, 2, 7, 0),
            (0, 0, 1, 9, 1),
            (0, 2, 1, 9, 1),
            (1, 0, 1, 7, 0),
            (1, 2, 2, 9, 1),
            (1, 1, 0, 9, 1),
            // A third window is none of the first two, and neither is it.
            (0, 1, 0, 11, 2),
            (0, 0, 1, 9, 1),
            (0, 0, 0, 11, 2),
            // Of another width alone than the one before, and of another height.
            (0, 0, 0, 7, 0),
            (2, 0, 0, 7, 0),
            (0, 0, 0, 7, 0),
            (3, 0, 0, 7, 0),
            (0, 0, 0, 7, 0),
        ] {
            driver.flush_frontbuffer(Some(&context), &held[of], level, layer, handle, &[]);
            let size = sizes[of].map(|n| (n >> level).max(1));
            let texels = part(level, layer, size[0] * size[1]);
            want.push((window, own, size, texels));
        }
        assert_eq!(shown(&driver), want);
        // Each window once, by the number its surface is made with.
        HOST.with_borrow(|host| assert_eq!(host.registered, [(0, 7), (1, 9), (2, 11)]));
        assert_eq!(driver.backend().status(), DeviceStatus::Ok);
        assert_eq!(driver.backend().violations(), [""; 0]);
    }

    /// A picture is shown in its own format where its window shows that, else in the first of two that it does, each channel where it
    /// was; in none where the window shows neither. What was drawn before the frame is in it.
    #[test]
    fn a_frame_is_shown_in_a_format_of_its_window() {
        let [own, turned] = [Format::Rgba8Unorm, Format::Bgra8Unorm];
        let (plain, blue_first) = (PIPE_FORMAT_R8G8B8A8_UNORM, PIPE_FORMAT_B8G8R8A8_UNORM);
        for (picture, presents, format) in [
            (plain, vec![own, turned], Some(own)),
            (plain, vec![turned], Some(turned)),
            (plain, vec![Format::Rgba16Float], None),
            (blue_first, vec![own, turned], Some(turned)),
            (blue_first, vec![own], Some(own)),
        ] {
            let (driver, context) = context(presenting(&presents));
            let held = of(&driver, &context, [4, 2], picture);
            crate::driver::tests::cleared(&context, &held, [0.2, 0.4, 0.6, 1.0]);
            driver.flush_frontbuffer(Some(&context), &held, 0, 0, 3, &[]);
            let texel = if format == Some(turned) {
                [153, 102, 51, 255]
            } else {
                [51, 102, 153, 255]
            };
            let want: Vec<Shown> = format
                .map(|format| (0, format, [4, 2], texel.repeat(8)))
                .into_iter()
                .collect();
            assert_eq!(shown(&driver), want, "{presents:?}");
            assert_eq!(driver.backend().status(), DeviceStatus::Ok);
        }
    }

    /// A frame goes to the window its device context draws into then: one that two device contexts draw into is one window, a device
    /// context may come to draw into another, and the surface of one the program closed is given back when the next is made.
    #[test]
    fn a_frame_goes_to_the_window_drawn_into_then() {
        let own = Format::Rgba8Unorm;
        let caps = presenting(&[own]).backend.caps().clone();
        let config = TracedConfig {
            inner: RecorderConfig { caps: Some(caps) },
            file: None,
        };
        let Ok(device) = <Traced<Recorder> as StandaloneGpu>::new(config) else {
            panic!("no device");
        };
        let driver = Driver::new(device, CString::new("traced").expect("a name"));
        let context = driver.context_create(0, 0).expect("a context");
        let mut template = template_of(PIPE_TEXTURE_2D, [4, 2, 1], 1, PIPE_FORMAT_R8G8B8A8_UNORM);
        template.bind = PIPE_BIND_RENDER_TARGET | PIPE_BIND_SAMPLER_VIEW;
        let held = Arc::new(driver.resource_create(&template).expect("a texture"));
        // Each frame of a number of its own, and the windows they went to.
        let mut frames: Vec<(u32, u8)> = Vec::new();
        let mut show = |handle, window: Option<u32>| {
            let number = 20 * frames.len() as u8 + 9;
            let (usage, area) = (
                values::MapFlags(PIPE_MAP_WRITE),
                pipe_box([0, 0, 0, 4, 2, 1]),
            );
            context.texture_subdata(&held, 0, usage, &area, &[number; 32], 16, 0);
            driver.flush_frontbuffer(Some(&context), &held, 0, 0, handle, &[]);
            frames.extend(window.map(|w| (w, number)));
            let backend = driver.shared().backend();
            let shown = backend.inner().shown().map(|(window, .., texels)| {
                assert!(texels.iter().all(|t| *t == texels[0]));
                (window, texels[0])
            });
            assert_eq!(shown.collect::<Vec<_>>(), frames, "device context {handle}");
            backend.held()
        };
        let host = |change: fn(&mut Host)| HOST.with_borrow_mut(change);
        let one = show(5, Some(0));
        host(|host| _ = host.drawn_into.insert(6, 5));
        assert_eq!(show(6, Some(0)), one, "two device contexts of one window");
        assert_eq!(show(5, Some(0)), one);
        host(|host| _ = host.drawn_into.insert(5, 8));
        assert_eq!(show(5, Some(1)), one + 1, "a window more");
        assert_eq!(show(6, Some(0)), one + 1);
        host(|host| _ = host.closed.insert(5));
        assert_eq!(show(6, None), one + 1, "a closed window");
        host(|host| _ = host.drawn_into.insert(6, 9));
        assert_eq!(show(6, Some(2)), one + 1, "another for the closed one");
        assert_eq!(show(5, Some(1)), one + 1);
        HOST.with_borrow(|host| assert_eq!(host.registered, [(0, 5), (1, 8), (2, 9)]));
        let mut backend = driver.shared().backend();
        assert_eq!(backend.status(), DeviceStatus::Ok);
        assert_eq!(backend.inner().violations(), [""; 0]);
    }

    /// Of five windows three are closed, whichever they are: their surfaces are given back together when the next is made, and the
    /// other two go on.
    #[test]
    fn every_closed_window_gives_its_surface_back() {
        let caps = presenting(&[Format::Rgba8Unorm]).backend.caps().clone();
        for closed in [[1u64, 2, 3], [3, 4, 5], [1, 3, 5]] {
            HOST.with_borrow_mut(|host| *host = Host::default());
            let caps = Some(caps.clone());
            let inner = RecorderConfig { caps };
            let config = TracedConfig { inner, file: None };
            let Ok(device) = <Traced<Recorder> as StandaloneGpu>::new(config) else {
                panic!("no device");
            };
            let driver = Driver::new(device, CString::new("traced").expect("a name"));
            let context = driver.context_create(0, 0).expect("a context");
            let mut template =
                template_of(PIPE_TEXTURE_2D, [4, 2, 1], 1, PIPE_FORMAT_R8G8B8A8_UNORM);
            template.bind = PIPE_BIND_RENDER_TARGET | PIPE_BIND_SAMPLER_VIEW;
            let held = Arc::new(driver.resource_create(&template).expect("a texture"));
            let show = |handle| {
                driver.flush_frontbuffer(Some(&context), &held, 0, 0, handle, &[]);
                driver.shared().backend().held()
            };
            // What is held once a window of its own is shown; each of four more adds its surface.
            let one = show(1);
            for handle in 2..=5 {
                assert_eq!(show(handle), one + handle as usize - 1);
            }
            HOST.with_borrow_mut(|host| host.closed.extend(closed));
            assert_eq!(show(6), one + 5 - 3, "{closed:?} closed");
            let open: Vec<_> = (1..=5).filter(|n| !closed.contains(n)).collect();
            for handle in open {
                assert_eq!(show(handle), one + 2, "{handle} of {closed:?} closed");
            }
            let shown = driver.shared().backend().inner().shown().count();
            assert_eq!(shown, 8);
            HOST.with_borrow(|host| assert_eq!(host.registered.len(), 6));
        }
    }

    /// A window shows each frame in the picture's format, one after another of its size.
    #[test]
    fn a_window_takes_the_format_of_each_frame() {
        let formats = [Format::Rgba8Unorm, Format::Bgra8Unorm];
        let (driver, context) = context(presenting(&formats));
        let held = [PIPE_FORMAT_R8G8B8A8_UNORM, PIPE_FORMAT_B8G8R8A8_UNORM]
            .map(|format| of(&driver, &context, [4, 2], format));
        let mut want = Vec::new();
        for picture in [0, 1, 0] {
            driver.flush_frontbuffer(Some(&context), &held[picture], 0, 0, 3, &[]);
            want.push((0, formats[picture], [4, 2], part(0, 0, 8)));
        }
        assert_eq!(shown(&driver), want);
        assert_eq!(driver.backend().status(), DeviceStatus::Ok);
    }

    /// A frame of no context, of a buffer or for a window there is none of is not shown, and takes no window's number.
    #[test]
    fn a_frame_that_cannot_be_shown_leaves_the_next() {
        let mut device = presenting(&[Format::Rgba8Unorm]);
        let buffer = Arc::new(device.buffer(&[1; 64]));
        let (driver, context) = context(device);
        let held = picture(&driver, &context);
        driver.flush_frontbuffer(None, &held, 0, 0, 7, &[]);
        driver.flush_frontbuffer(Some(&context), &buffer, 0, 0, 7, &[]);
        driver.flush_frontbuffer(Some(&context), &held, 0, 0, 0, &[]);
        HOST.with_borrow_mut(|host| _ = host.unpresentable.insert(8));
        driver.flush_frontbuffer(Some(&context), &held, 0, 0, 8, &[]);
        assert_eq!(shown(&driver), []);
        driver.flush_frontbuffer(Some(&context), &held, 1, 1, 7, &[]);
        let texels = part(1, 1, 2);
        assert_eq!(shown(&driver), [(0, Format::Rgba8Unorm, [2, 1], texels)]);
        assert_eq!(driver.backend().status(), DeviceStatus::Ok);
    }
}
