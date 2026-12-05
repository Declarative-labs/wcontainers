//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The served form of direct3d-common's traits: an implementation implements `Serve`, a type per object kind (`Never` for a
//! kind it never makes) and a function per method it serves; `Served<S>` implements every trait of the API by calling
//! them. A function left out refuses: E_NOTIMPL, no result, no object, or a value that holds nothing.

#![allow(
    unused_variables,
    clippy::too_many_arguments,
    clippy::let_unit_value,
    clippy::unit_arg,
    reason = "generated: every method has the same shape"
)]

use wcontainers_component_object_model as component_object_model;
use wcontainers_direct3d_common as direct3d_common;

use core::hash::{Hash, Hasher};

use wcontainers_component_object_model::constants::E_NOTIMPL;

/// The type of a kind an implementation never makes: no value of it exists, so no method of it is ever called.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Never {}

/// The API value of an implementation `S`: every trait of the API, each method calling `S`'s function for it.
#[derive(Clone, Debug, Default)]
pub struct Served<S>(pub S);

/// What an implementation serves: a type per object kind, a function per method it serves (each one left out
/// refuses).
pub trait Serve: Sized + Send + Sync + 'static {
    /// The implementation's object of the kind `Blob` (`Never` if it makes none).
    type Blob: Clone + Eq + Hash + Send + Sync + 'static;
    /// The implementation's object of the kind `DestructionNotifier` (`Never` if it makes none).
    type DestructionNotifier: Clone + Eq + Hash + Send + Sync + 'static;

    /// `ID3DBlob::GetBufferPointer`: left out, it refuses.
    fn blob_blob_get_buffer_pointer(object: &Self::Blob) -> u8 {
        Default::default()
    }
    /// `ID3DBlob::GetBufferSize`: left out, it refuses.
    fn blob_blob_get_buffer_size(object: &Self::Blob) -> usize {
        Default::default()
    }
    /// `ID3DDestructionNotifier::RegisterDestructionCallback`: left out, it refuses.
    fn destruction_notifier_destruction_notifier_register_destruction_callback(
        object: &Self::DestructionNotifier,
        callback_fn: usize,
        data: &mut impl wcontainers_volatile_bytes::VolatileBytesMut,
    ) -> Result<u32, component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
    /// `ID3DDestructionNotifier::UnregisterDestructionCallback`: left out, it refuses.
    fn destruction_notifier_destruction_notifier_unregister_destruction_callback(
        object: &Self::DestructionNotifier,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        Err(E_NOTIMPL)
    }
}

/// An object of the kind `Blob`, as the implementation made it.
pub struct ServedBlob<S: Serve>(pub S::Blob);

impl<S: Serve> Clone for ServedBlob<S> {
    fn clone(&self) -> ServedBlob<S> {
        ServedBlob(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedBlob<S> {
    fn eq(&self, other: &ServedBlob<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedBlob<S> {}

impl<S: Serve> Hash for ServedBlob<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_common::Blob for ServedBlob<S> {
    fn get_buffer_pointer(&self) -> u8 {
        S::blob_blob_get_buffer_pointer(&self.0)
    }
    fn get_buffer_size(&self) -> usize {
        S::blob_blob_get_buffer_size(&self.0)
    }
}

/// An object of the kind `DestructionNotifier`, as the implementation made it.
pub struct ServedDestructionNotifier<S: Serve>(pub S::DestructionNotifier);

impl<S: Serve> Clone for ServedDestructionNotifier<S> {
    fn clone(&self) -> ServedDestructionNotifier<S> {
        ServedDestructionNotifier(self.0.clone())
    }
}

impl<S: Serve> PartialEq for ServedDestructionNotifier<S> {
    fn eq(&self, other: &ServedDestructionNotifier<S>) -> bool {
        self.0 == other.0
    }
}

impl<S: Serve> Eq for ServedDestructionNotifier<S> {}

impl<S: Serve> Hash for ServedDestructionNotifier<S> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<S: Serve> direct3d_common::DestructionNotifier for ServedDestructionNotifier<S> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: &mut impl wcontainers_volatile_bytes::VolatileBytesMut,
    ) -> Result<u32, component_object_model::structures::HResult> {
        S::destruction_notifier_destruction_notifier_register_destruction_callback(
            &self.0,
            callback_fn,
            data,
        )
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        S::destruction_notifier_destruction_notifier_unregister_destruction_callback(
            &self.0,
            callback_id,
        )
    }
}

impl<S: Serve> direct3d_common::Direct3DCommon for Served<S> {
    type Blob = ServedBlob<S>;
    type DestructionNotifier = ServedDestructionNotifier<S>;
}
