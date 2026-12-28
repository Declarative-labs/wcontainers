//! What a front call answers when it does not succeed, in the API's own terms.

/// Why a call failed. The shell turns each into the HRESULT the API documents.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// The description or arguments break a rule of the API (`E_INVALIDARG`).
    #[error("the description or arguments break a rule of the API: {0}")]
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
    #[error("the device is lost")]
    DeviceRemoved,
    /// A call DXGI refuses in the object's present state (`DXGI_ERROR_INVALID_CALL`).
    #[error("DXGI refuses the call in the object's present state: {0}")]
    InvalidCall(&'static str),
}

pub type Result<T> = core::result::Result<T, Error>;

/// What this front's warnings on standard error start with.
pub const WARNING_PREFIX: &str = "wcontainers direct3d 11";

/// What has been warned of by [`warn_once`].
static WARNED: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());

/// Warns on standard error that `what` is not implemented, the first time only for each `what`; whether it warned now.
pub fn warn_once(what: &'static str) -> bool {
    let mut warned = WARNED.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if warned.contains(&what) {
        return false;
    }
    warned.push(what);
    eprintln!("{WARNING_PREFIX}: not implemented: {what}");
    true
}

/// Whether [`warn_once`] has warned of `what`.
pub fn warned(what: &str) -> bool {
    WARNED.lock().unwrap_or_else(std::sync::PoisonError::into_inner).contains(&what)
}

/// Returns `NotImplemented` after warning once on standard error.
pub(crate) fn not_implemented<T>(what: &'static str) -> Result<T> {
    eprintln!("{WARNING_PREFIX}: not implemented: {what}");
    Err(Error::NotImplemented(what))
}
