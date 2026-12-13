//! What a front call answers when it does not succeed, in the API's own terms.

/// Why a call failed. The shell turns each into the HRESULT the API documents.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// The description or arguments break a rule of the API (`E_INVALIDARG`).
    #[error("the description or arguments break a rule of Direct3D 11: {0}")]
    InvalidArg(&'static str),
    /// A valid request this front does not serve yet (`E_NOTIMPL`), warned when returned.
    #[error("this front does not serve the request yet: {0}")]
    NotImplemented(&'static str),
    /// None of the feature levels asked for is offered (`DXGI_ERROR_UNSUPPORTED`).
    #[error("none of the feature levels asked for is offered")]
    Unsupported,
    /// The resource cannot be mapped now without waiting (`DXGI_ERROR_WAS_STILL_DRAWING`).
    #[error("the resource cannot be mapped now without waiting")]
    StillDrawing,
    /// The back end has no memory for the object (`E_OUTOFMEMORY`).
    #[error("the back end has no memory for the object")]
    OutOfMemory,
    /// The device is lost (`DXGI_ERROR_DEVICE_REMOVED`).
    #[error("the device is removed")]
    DeviceRemoved,
    /// A call DXGI refuses in the object's present state (`DXGI_ERROR_INVALID_CALL`).
    #[error("DXGI refuses the call in the object's present state: {0}")]
    InvalidCall(&'static str),
}

pub type Result<T> = core::result::Result<T, Error>;

/// What this front's warnings on standard error start with.
pub const WARNING_PREFIX: &str = "wcontainers direct3d 11";

/// Returns `NotImplemented` after warning once on standard error.
pub fn not_implemented<T>(what: &'static str) -> Result<T> {
    eprintln!("{WARNING_PREFIX}: not implemented: {what}");
    Err(Error::NotImplemented(what))
}
