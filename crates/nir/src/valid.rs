//! Validates a module with what the common form allows it.

use crate::ConvertError;
use naga::valid::{Capabilities, ModuleInfo, ValidationFlags, Validator};

/// Between the errors of a chain.
const CHAIN_SEPARATOR: &str = ": ";

/// What the common form allows the module: the shaders crate's capabilities, and immediates where the
/// module reads them (the back ends size them from its `Immediate` globals).
fn capabilities(module: &naga::Module) -> Capabilities {
    let immediates = module
        .global_variables
        .iter()
        .any(|(_, g)| g.space == naga::AddressSpace::Immediate);
    let mut capabilities = wcontainers_shaders::capabilities(module);
    capabilities.set(Capabilities::IMMEDIATES, immediates);
    capabilities
}

/// Validates a module with what the common form allows it.
pub fn validate(module: &naga::Module) -> Result<ModuleInfo, ConvertError> {
    Validator::new(ValidationFlags::all(), capabilities(module))
        .validate(module)
        .map_err(|e| ConvertError::Invalid(chain(e.as_inner())))
}

/// An error with every error beneath it, outermost first.
pub fn chain(error: &dyn std::error::Error) -> String {
    let mut text = error.to_string();
    let mut next = error.source();
    while let Some(e) = next {
        text.push_str(CHAIN_SEPARATOR);
        text.push_str(&e.to_string());
        next = e.source();
    }
    text
}
