//! The names of slow paths that the runners and the tests use without the [`crate::Reason`] they belong to.

/// A floating point operation, or a read of the float flags while they are not kept, done exactly in software.
pub const EXACT_FLOATING_POINT_REQUESTED: &str = "exact floating point requested";

/// An access the page permissions do not allow.
pub const MEMORY_FAULT: &str = "memory fault";
