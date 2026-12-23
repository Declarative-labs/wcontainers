//! The Direct3D family as one library: on Windows, `wcontainers_directx.dll`, whose exports are
//! Direct3D's entry points and whose COM objects wrap our fronts. Built for other targets it is empty.

#[cfg(windows)]
pub mod com;
