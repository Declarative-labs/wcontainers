//! Turns NIR, the shader form Mesa's OpenGL and Vulkan drivers receive, into the common form of
//! `wcontainers-gpu` (a validated naga module): NIR read straight into naga (`direct`, route B of
//! plan 15.3). The parts that read NIR link the pinned Mesa and are built when `WCONTAINERS_MESA`
//! names its build (`mesa/build`).

pub mod bind;
#[cfg(mesa)]
pub mod direct;
#[cfg(mesa)]
pub mod mesa;
pub mod spirv;

/// Why a shader did not reach the common form.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ConvertError {
    /// Mesa refused the input, at the named step.
    #[error("Mesa refused the input at {0}")]
    Mesa(&'static str),
    /// Mesa's GLSL compiler or linker refused the program, with its messages.
    #[error("Mesa's GLSL compiler or linker refused the program: {0}")]
    Glsl(String),
    /// The module failed naga's validation.
    #[error("the module failed naga's validation: {0}")]
    Invalid(String),
    /// The program's resources do not fit the common form's binding rule (plan 6.4), for the named
    /// reason.
    #[error("the program's resources do not fit the common form's binding rule: {0}")]
    Bindings(&'static str),
    /// Candidate B does not take this part of NIR.
    #[error("route B does not take this part of NIR: {0}")]
    Unsupported(String),
    /// The shaders crate's rewrites (plan 15.4) refused route B's module, with their reason.
    #[error("the shaders crate's rewrites refused the module: {0}")]
    Rewrite(String),
    /// Mesa's compiler gave a number outside the named enumeration of its bridge.
    #[error("Mesa's compiler gave {1}, no value of {0}")]
    Unknown(&'static str, u32),
}

/// The variant of `T` (an enumeration of the bridge's, in its order) the compiler gave as `raw`,
/// refused by the enumeration's name where it is none of them.
#[cfg(mesa)]
pub(crate) fn checked<T: zerocopy::TryFromBytes>(
    raw: u32,
    enumeration: &'static str,
) -> Result<T, ConvertError> {
    T::try_read_from_bytes(&raw.to_ne_bytes()).map_err(|_| ConvertError::Unknown(enumeration, raw))
}
