//! A Gallium driver for Mesa's OpenGL state tracker, drawing through `wcontainers-gpu`. Mesa's WGL
//! target links it as a static library (`mesa/patches/wcontainers-gallium-driver.patch` of
//! wcontainers-nir); it is written against bindings of the pinned Mesa's Gallium headers, made with the
//! feature `mesa` when `WCONTAINERS_MESA` names its build.

#[cfg(mesa)]
mod blit;
#[cfg(mesa)]
mod bound;
#[cfg(mesa)]
mod caps;
#[cfg(mesa)]
mod compute;
#[cfg(mesa)]
mod device;
#[cfg(mesa)]
mod draw;
#[cfg(mesa)]
pub mod driver;
#[cfg(mesa)]
mod format;
#[cfg(mesa)]
mod framebuffer;
#[cfg(mesa)]
mod guest;
#[cfg(mesa)]
mod images;
#[cfg(mesa)]
mod indices;
#[cfg(all(mesa, test))]
mod keys;
#[cfg(mesa)]
mod outputs;
#[cfg(mesa)]
mod packed;
#[cfg(mesa)]
mod passing;
#[cfg(mesa)]
mod pipe;
#[cfg(mesa)]
mod position;
#[cfg(mesa)]
mod queries;
#[cfg(mesa)]
mod resources;
#[cfg(mesa)]
mod screen;
#[cfg(mesa)]
mod shaders;
#[cfg(mesa)]
mod stage;
#[cfg(mesa)]
mod states;
#[cfg(mesa)]
mod stream;
#[cfg(mesa)]
mod streams;
#[cfg(mesa)]
mod views;
#[cfg(mesa)]
mod windows;
