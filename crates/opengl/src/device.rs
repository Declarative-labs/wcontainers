//! The device the screen stands for: the WebGPU back end on the host's GPU, and the host's windows.

use std::ffi::CString;

use wcontainers_gpu::Gpu;
use wcontainers_gpu_webgpu::WebGpu;

/// What the driver needs of a back end beside the interface: the host's windows, which OpenGL
/// names by their device contexts.
pub trait HostWindows: Gpu {
    /// A window of the host's, told from every other.
    type Window: Clone + PartialEq;

    /// The window the device context the frontend names `device_context` draws into now, or none.
    fn window_of(&self, device_context: u64) -> Option<Self::Window>;

    /// Whether the program that made `window` has not closed it.
    fn is_open(&self, window: &Self::Window) -> bool;

    /// Registers `window` as host window `id`; false when the back end cannot present to it.
    fn register(&mut self, id: u32, window: Self::Window) -> bool;
}

/// The `wgpu` back ends a native build draws through: Direct3D 12 on Windows, as browsers'
/// WebGPU does there, and Vulkan elsewhere.
#[cfg(windows)]
const HOST_BACKENDS: wgpu::Backends = wgpu::Backends::DX12;
#[cfg(not(windows))]
const HOST_BACKENDS: wgpu::Backends = wgpu::Backends::VULKAN;

/// The `wgpu` instance the device and the windows' surfaces come from.
static INSTANCE: std::sync::OnceLock<wgpu::Instance> = std::sync::OnceLock::new();

/// The back end on the most capable GPU `wgpu` finds, with the GPU's name; or none.
pub fn webgpu() -> Option<(WebGpu, CString)> {
    #[cfg(windows)]
    stay_loaded()?;
    let instance = INSTANCE.get_or_init(|| {
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = HOST_BACKENDS;
        desc.flags |= WebGpu::INSTANCE_FLAGS;
        wgpu::Instance::new(desc)
    });
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        ..Default::default()
    }))
    .ok()?;
    let descriptor = WebGpu::device_descriptor(&adapter);
    let (device, queue) = pollster::block_on(adapter.request_device(&descriptor)).ok()?;
    let backend = WebGpu::new(&adapter, device, queue).ok()?;
    let name = backend.caps().adapter.name.bytes().filter(|&b| b != 0);
    let name = CString::new(name.collect::<Vec<u8>>()).ok()?;
    Some((backend, name))
}

#[cfg(windows)]
impl HostWindows for WebGpu {
    type Window = <wcontainers_win32_windows::WindowsWin32 as wcontainers_win32::Win32>::Window;

    fn window_of(&self, device_context: u64) -> Option<Self::Window> {
        use wcontainers_win32::{StandaloneWin32, Win32};
        let windows = wcontainers_win32_windows::WindowsWin32::new(());
        windows.window_of_device_context(device_context as isize)
    }

    fn is_open(&self, window: &Self::Window) -> bool {
        use wgpu::rwh::HasWindowHandle;
        window.window_handle().is_ok()
    }

    fn register(&mut self, id: u32, window: Self::Window) -> bool {
        let surface = INSTANCE.get().map(|i| i.create_surface(window));
        let Some(Ok(surface)) = surface else {
            return false;
        };
        self.add_window(id, surface);
        true
    }
}

/// A host other than Windows has no device contexts, and so none that draws into a window.
#[cfg(not(windows))]
impl HostWindows for WebGpu {
    type Window = std::convert::Infallible;

    fn window_of(&self, _: u64) -> Option<Self::Window> {
        None
    }

    fn is_open(&self, window: &Self::Window) -> bool {
        match *window {}
    }

    fn register(&mut self, _: u32, window: Self::Window) -> bool {
        match window {}
    }
}

/// Keeps the module holding the driver loaded until the process ends. Mesa's WGL target destroys
/// its screen when the module is unloaded, inside `DllMain` where Windows holds the loader lock,
/// and releasing the `wgpu` device there never returns (seen under glcts, which unloads
/// `opengl32.dll` before it exits); a module that stays loaded is only detached at the process's
/// end, where Mesa releases nothing.
#[cfg(windows)]
fn stay_loaded() -> Option<()> {
    libloading::os::windows::Library::open_already_loaded(DRIVER_MODULE)
        .and_then(|module| module.pin())
        .map_err(|e| {
            eprintln!(
                "{}: no back end: the module {DRIVER_MODULE} could not be kept loaded: {e}",
                crate::screen::DRIVER_NAME.to_string_lossy()
            );
        })
        .ok()
}

/// The module Mesa's WGL target links the driver into (`libgallium_wgl`, `name_prefix : ''`, in
/// `src/gallium/targets/wgl/meson.build`).
#[cfg(windows)]
const DRIVER_MODULE: &str = "libgallium_wgl.dll";

#[cfg(all(test, not(windows)))]
mod tests {
    use super::*;

    /// The host's GPU is named, and where the host has no device contexts none of them names a window.
    #[test]
    fn a_host_without_device_contexts_has_a_gpu_and_no_window() {
        let (backend, name) = webgpu().expect("a GPU");
        assert_eq!(name.to_str(), Ok(backend.caps().adapter.name.as_str()));
        assert_eq!(backend.window_of(1), None);
    }
}
