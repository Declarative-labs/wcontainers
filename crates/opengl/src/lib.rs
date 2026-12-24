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
mod context;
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
mod gallium;
#[cfg(mesa)]
mod guest;
#[cfg(mesa)]
mod indices;
#[cfg(mesa)]
mod outputs;
#[cfg(mesa)]
mod packed;
#[cfg(mesa)]
mod pipe;
#[cfg(mesa)]
mod position;
#[cfg(mesa)]
mod present;
#[cfg(mesa)]
mod queries;
#[cfg(mesa)]
mod query;
#[cfg(mesa)]
mod resource;
#[cfg(mesa)]
mod resources;
#[cfg(mesa)]
mod screen;
#[cfg(mesa)]
mod shaders;
#[cfg(mesa)]
mod state;
#[cfg(mesa)]
mod states;
#[cfg(mesa)]
mod stream;
#[cfg(mesa)]
mod streams;
#[cfg(mesa)]
mod view;
#[cfg(mesa)]
mod views;
#[cfg(mesa)]
mod windows;
