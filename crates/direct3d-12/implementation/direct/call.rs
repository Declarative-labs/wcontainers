//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The calling glue: the C side's objects as an implementation of the traits.

#![allow(
    unused_variables,
    unused_imports,
    non_snake_case,
    clippy::let_unit_value,
    clippy::unit_arg,
    clippy::needless_return,
    reason = "generated: every method has the same shape"
)]

use wcontainers_component_object_model as component_object_model;
use wcontainers_component_object_model_direct as component_object_model_direct;
use wcontainers_direct3d_12 as direct3d_12;
use wcontainers_direct3d_common as direct3d_common;
use wcontainers_direct3d_common_direct as direct3d_common_direct;

use core::hash::{Hash, Hasher};
use core::marker::PhantomData;
use core::ptr::{null, null_mut};

use wcontainers_component_object_model::constants::{
    E_FAIL, E_INVALIDARG, E_NOINTERFACE, E_NOTIMPL, E_OUTOFMEMORY,
};
use wcontainers_component_object_model::structures::{Guid, HResult};
use wcontainers_component_object_model_direct::{
    Adopt, Aligned, ForeignLent, ForeignObject, ForeignUnknown, Raw, UnknownTable, guid_bytes,
    succeeded,
};
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

use crate::abi::*;
use crate::data::*;
use crate::serve::*;

/// An object of the C side's of the kind `CommandAllocator`, held by one counted reference.
pub struct SystemCommandAllocator<A> {
    object: ForeignObject<CommandAllocatorTable>,
    api: PhantomData<fn() -> A>,
    device: Option<std::sync::Arc<ForeignObject<DeviceTable>>>,
}

impl<A> SystemCommandAllocator<A> {
    /// The object's pointer, live while this lives.
    pub fn raw(&self) -> Raw {
        self.object.raw()
    }

    /// Takes over a reference to an object of `ID3D12CommandAllocator`, or returns none for null.
    ///
    /// # Safety
    /// `raw` is null or a live object of `ID3D12CommandAllocator` whose reference the caller gives up, and which may be called from any
    /// thread as `Interface` states (a context only under the system's multithread protection, never a deferred one).
    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live object of an interface"
    )]
    pub unsafe fn from_owned(raw: Raw) -> Option<SystemCommandAllocator<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live object of ID3D12CommandAllocator"
            )]
            // SAFETY: the caller's promise.
            let object = unsafe { ForeignObject::<CommandAllocatorTable>::from_owned(raw) }?;
            Some(SystemCommandAllocator {
                object,
                api: PhantomData,
                device: None,
            })
        };
        body()
    }

    /// Takes over a reference to an object of an older interface of the kind, asking it for `ID3D12CommandAllocator`.
    ///
    /// # Safety
    /// `raw` is null or a live COM object whose reference the caller gives up, and which may be called from any thread
    /// as `Interface` states (a context only under the system's multithread protection, never a deferred one).
    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live COM object"
    )]
    pub unsafe fn from_owned_older(raw: Raw) -> Option<SystemCommandAllocator<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live COM object, which is an IUnknown"
            )]
            // SAFETY: the caller's promise: any COM object is an IUnknown.
            let unknown = unsafe { ForeignObject::<UnknownTable>::from_owned(raw) }?;
            #[expect(
                unsafe_code,
                reason = "QueryInterface for the newest interface of the kind"
            )]
            // SAFETY: `direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR` names the interface `CommandAllocatorTable` lays out.
            let object = unsafe {
                unknown.query::<CommandAllocatorTable>(
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                )
            }?;
            Some(SystemCommandAllocator {
                object,
                api: PhantomData,
                device: None,
            })
        };
        body()
    }
}

impl<A> Adopt for SystemCommandAllocator<A> {
    const INTERFACE: Guid = direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR;

    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live object of an interface"
    )]
    unsafe fn adopt(raw: Raw) -> Option<SystemCommandAllocator<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live object of ID3D12CommandAllocator, the newest interface of the kind"
            )]
            // SAFETY: the caller's promise, for `INTERFACE`'s interface, the newest of the kind.
            unsafe {
                SystemCommandAllocator::from_owned(raw)
            }
        };
        body()
    }
}

impl<A> Clone for SystemCommandAllocator<A> {
    fn clone(&self) -> SystemCommandAllocator<A> {
        SystemCommandAllocator {
            object: self.object.clone(),
            api: PhantomData,
            device: self.device.clone(),
        }
    }
}

impl<A> PartialEq for SystemCommandAllocator<A> {
    fn eq(&self, other: &SystemCommandAllocator<A>) -> bool {
        self.object == other.object
    }
}

impl<A> Eq for SystemCommandAllocator<A> {}

impl<A> Hash for SystemCommandAllocator<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.object.hash(state);
    }
}

/// An object of the C side's of the kind `CommandQueue`, held by one counted reference.
pub struct SystemCommandQueue<A> {
    object: ForeignObject<CommandQueueTable>,
    api: PhantomData<fn() -> A>,
    device: Option<std::sync::Arc<ForeignObject<DeviceTable>>>,
}

impl<A> SystemCommandQueue<A> {
    /// The object's pointer, live while this lives.
    pub fn raw(&self) -> Raw {
        self.object.raw()
    }

    /// Takes over a reference to an object of `ID3D12CommandQueue`, or returns none for null.
    ///
    /// # Safety
    /// `raw` is null or a live object of `ID3D12CommandQueue` whose reference the caller gives up, and which may be called from any
    /// thread as `Interface` states (a context only under the system's multithread protection, never a deferred one).
    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live object of an interface"
    )]
    pub unsafe fn from_owned(raw: Raw) -> Option<SystemCommandQueue<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live object of ID3D12CommandQueue"
            )]
            // SAFETY: the caller's promise.
            let object = unsafe { ForeignObject::<CommandQueueTable>::from_owned(raw) }?;
            Some(SystemCommandQueue {
                object,
                api: PhantomData,
                device: None,
            })
        };
        body()
    }

    /// Takes over a reference to an object of an older interface of the kind, asking it for `ID3D12CommandQueue`.
    ///
    /// # Safety
    /// `raw` is null or a live COM object whose reference the caller gives up, and which may be called from any thread
    /// as `Interface` states (a context only under the system's multithread protection, never a deferred one).
    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live COM object"
    )]
    pub unsafe fn from_owned_older(raw: Raw) -> Option<SystemCommandQueue<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live COM object, which is an IUnknown"
            )]
            // SAFETY: the caller's promise: any COM object is an IUnknown.
            let unknown = unsafe { ForeignObject::<UnknownTable>::from_owned(raw) }?;
            #[expect(
                unsafe_code,
                reason = "QueryInterface for the newest interface of the kind"
            )]
            // SAFETY: `direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE` names the interface `CommandQueueTable` lays out.
            let object = unsafe {
                unknown
                    .query::<CommandQueueTable>(&direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE)
            }?;
            Some(SystemCommandQueue {
                object,
                api: PhantomData,
                device: None,
            })
        };
        body()
    }
}

impl<A> Adopt for SystemCommandQueue<A> {
    const INTERFACE: Guid = direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE;

    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live object of an interface"
    )]
    unsafe fn adopt(raw: Raw) -> Option<SystemCommandQueue<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live object of ID3D12CommandQueue, the newest interface of the kind"
            )]
            // SAFETY: the caller's promise, for `INTERFACE`'s interface, the newest of the kind.
            unsafe {
                SystemCommandQueue::from_owned(raw)
            }
        };
        body()
    }
}

impl<A> Clone for SystemCommandQueue<A> {
    fn clone(&self) -> SystemCommandQueue<A> {
        SystemCommandQueue {
            object: self.object.clone(),
            api: PhantomData,
            device: self.device.clone(),
        }
    }
}

impl<A> PartialEq for SystemCommandQueue<A> {
    fn eq(&self, other: &SystemCommandQueue<A>) -> bool {
        self.object == other.object
    }
}

impl<A> Eq for SystemCommandQueue<A> {}

impl<A> Hash for SystemCommandQueue<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.object.hash(state);
    }
}

/// An object of the C side's of the kind `DescriptorHeap`, held by one counted reference.
pub struct SystemDescriptorHeap<A> {
    object: ForeignObject<DescriptorHeapTable>,
    api: PhantomData<fn() -> A>,
    device: Option<std::sync::Arc<ForeignObject<DeviceTable>>>,
    descriptors: Option<std::sync::Arc<crate::heaps::HeapRecord>>,
}

impl<A> SystemDescriptorHeap<A> {
    /// The object's pointer, live while this lives.
    pub fn raw(&self) -> Raw {
        self.object.raw()
    }

    /// Takes over a reference to an object of `ID3D12DescriptorHeap`, or returns none for null.
    ///
    /// # Safety
    /// `raw` is null or a live object of `ID3D12DescriptorHeap` whose reference the caller gives up, and which may be called from any
    /// thread as `Interface` states (a context only under the system's multithread protection, never a deferred one).
    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live object of an interface"
    )]
    pub unsafe fn from_owned(raw: Raw) -> Option<SystemDescriptorHeap<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live object of ID3D12DescriptorHeap"
            )]
            // SAFETY: the caller's promise.
            let object = unsafe { ForeignObject::<DescriptorHeapTable>::from_owned(raw) }?;
            Some(SystemDescriptorHeap {
                object,
                api: PhantomData,
                device: None,
                descriptors: None,
            })
        };
        body()
    }

    /// Takes over a reference to an object of an older interface of the kind, asking it for `ID3D12DescriptorHeap`.
    ///
    /// # Safety
    /// `raw` is null or a live COM object whose reference the caller gives up, and which may be called from any thread
    /// as `Interface` states (a context only under the system's multithread protection, never a deferred one).
    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live COM object"
    )]
    pub unsafe fn from_owned_older(raw: Raw) -> Option<SystemDescriptorHeap<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live COM object, which is an IUnknown"
            )]
            // SAFETY: the caller's promise: any COM object is an IUnknown.
            let unknown = unsafe { ForeignObject::<UnknownTable>::from_owned(raw) }?;
            #[expect(
                unsafe_code,
                reason = "QueryInterface for the newest interface of the kind"
            )]
            // SAFETY: `direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP` names the interface `DescriptorHeapTable` lays out.
            let object = unsafe {
                unknown.query::<DescriptorHeapTable>(
                    &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                )
            }?;
            Some(SystemDescriptorHeap {
                object,
                api: PhantomData,
                device: None,
                descriptors: None,
            })
        };
        body()
    }
}

impl<A> Adopt for SystemDescriptorHeap<A> {
    const INTERFACE: Guid = direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP;

    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live object of an interface"
    )]
    unsafe fn adopt(raw: Raw) -> Option<SystemDescriptorHeap<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live object of ID3D12DescriptorHeap, the newest interface of the kind"
            )]
            // SAFETY: the caller's promise, for `INTERFACE`'s interface, the newest of the kind.
            unsafe {
                SystemDescriptorHeap::from_owned(raw)
            }
        };
        body()
    }
}

impl<A> Clone for SystemDescriptorHeap<A> {
    fn clone(&self) -> SystemDescriptorHeap<A> {
        SystemDescriptorHeap {
            object: self.object.clone(),
            api: PhantomData,
            device: self.device.clone(),
            descriptors: self.descriptors.clone(),
        }
    }
}

impl<A> PartialEq for SystemDescriptorHeap<A> {
    fn eq(&self, other: &SystemDescriptorHeap<A>) -> bool {
        self.object == other.object
    }
}

impl<A> Eq for SystemDescriptorHeap<A> {}

impl<A> Hash for SystemDescriptorHeap<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.object.hash(state);
    }
}

/// An object of the C side's of the kind `Device`, held by one counted reference.
pub struct SystemDevice<A> {
    object: ForeignObject<DeviceTable>,
    api: PhantomData<fn() -> A>,
}

impl<A> SystemDevice<A> {
    /// The object's pointer, live while this lives.
    pub fn raw(&self) -> Raw {
        self.object.raw()
    }

    /// Takes over a reference to an object of `ID3D12Device`, or returns none for null.
    ///
    /// # Safety
    /// `raw` is null or a live object of `ID3D12Device` whose reference the caller gives up, and which may be called from any
    /// thread as `Interface` states (a context only under the system's multithread protection, never a deferred one).
    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live object of an interface"
    )]
    pub unsafe fn from_owned(raw: Raw) -> Option<SystemDevice<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live object of ID3D12Device"
            )]
            // SAFETY: the caller's promise.
            let object = unsafe { ForeignObject::<DeviceTable>::from_owned(raw) }?;
            Some(SystemDevice {
                object,
                api: PhantomData,
            })
        };
        body()
    }

    /// Takes over a reference to an object of an older interface of the kind, asking it for `ID3D12Device`.
    ///
    /// # Safety
    /// `raw` is null or a live COM object whose reference the caller gives up, and which may be called from any thread
    /// as `Interface` states (a context only under the system's multithread protection, never a deferred one).
    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live COM object"
    )]
    pub unsafe fn from_owned_older(raw: Raw) -> Option<SystemDevice<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live COM object, which is an IUnknown"
            )]
            // SAFETY: the caller's promise: any COM object is an IUnknown.
            let unknown = unsafe { ForeignObject::<UnknownTable>::from_owned(raw) }?;
            #[expect(
                unsafe_code,
                reason = "QueryInterface for the newest interface of the kind"
            )]
            // SAFETY: `direct3d_12::constants::IID_ID3D12_DEVICE` names the interface `DeviceTable` lays out.
            let object = unsafe {
                unknown.query::<DeviceTable>(&direct3d_12::constants::IID_ID3D12_DEVICE)
            }?;
            Some(SystemDevice {
                object,
                api: PhantomData,
            })
        };
        body()
    }
}

impl<A> Adopt for SystemDevice<A> {
    const INTERFACE: Guid = direct3d_12::constants::IID_ID3D12_DEVICE;

    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live object of an interface"
    )]
    unsafe fn adopt(raw: Raw) -> Option<SystemDevice<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live object of ID3D12Device, the newest interface of the kind"
            )]
            // SAFETY: the caller's promise, for `INTERFACE`'s interface, the newest of the kind.
            unsafe {
                SystemDevice::from_owned(raw)
            }
        };
        body()
    }
}

impl<A> Clone for SystemDevice<A> {
    fn clone(&self) -> SystemDevice<A> {
        SystemDevice {
            object: self.object.clone(),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for SystemDevice<A> {
    fn eq(&self, other: &SystemDevice<A>) -> bool {
        self.object == other.object
    }
}

impl<A> Eq for SystemDevice<A> {}

impl<A> Hash for SystemDevice<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.object.hash(state);
    }
}

/// An object of the C side's of the kind `Fence`, held by one counted reference.
pub struct SystemFence<A> {
    object: ForeignObject<FenceTable>,
    api: PhantomData<fn() -> A>,
    device: Option<std::sync::Arc<ForeignObject<DeviceTable>>>,
}

impl<A> SystemFence<A> {
    /// The object's pointer, live while this lives.
    pub fn raw(&self) -> Raw {
        self.object.raw()
    }

    /// Takes over a reference to an object of `ID3D12Fence`, or returns none for null.
    ///
    /// # Safety
    /// `raw` is null or a live object of `ID3D12Fence` whose reference the caller gives up, and which may be called from any
    /// thread as `Interface` states (a context only under the system's multithread protection, never a deferred one).
    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live object of an interface"
    )]
    pub unsafe fn from_owned(raw: Raw) -> Option<SystemFence<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live object of ID3D12Fence"
            )]
            // SAFETY: the caller's promise.
            let object = unsafe { ForeignObject::<FenceTable>::from_owned(raw) }?;
            Some(SystemFence {
                object,
                api: PhantomData,
                device: None,
            })
        };
        body()
    }

    /// Takes over a reference to an object of an older interface of the kind, asking it for `ID3D12Fence`.
    ///
    /// # Safety
    /// `raw` is null or a live COM object whose reference the caller gives up, and which may be called from any thread
    /// as `Interface` states (a context only under the system's multithread protection, never a deferred one).
    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live COM object"
    )]
    pub unsafe fn from_owned_older(raw: Raw) -> Option<SystemFence<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live COM object, which is an IUnknown"
            )]
            // SAFETY: the caller's promise: any COM object is an IUnknown.
            let unknown = unsafe { ForeignObject::<UnknownTable>::from_owned(raw) }?;
            #[expect(
                unsafe_code,
                reason = "QueryInterface for the newest interface of the kind"
            )]
            // SAFETY: `direct3d_12::constants::IID_ID3D12_FENCE` names the interface `FenceTable` lays out.
            let object =
                unsafe { unknown.query::<FenceTable>(&direct3d_12::constants::IID_ID3D12_FENCE) }?;
            Some(SystemFence {
                object,
                api: PhantomData,
                device: None,
            })
        };
        body()
    }
}

impl<A> Adopt for SystemFence<A> {
    const INTERFACE: Guid = direct3d_12::constants::IID_ID3D12_FENCE;

    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live object of an interface"
    )]
    unsafe fn adopt(raw: Raw) -> Option<SystemFence<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live object of ID3D12Fence, the newest interface of the kind"
            )]
            // SAFETY: the caller's promise, for `INTERFACE`'s interface, the newest of the kind.
            unsafe {
                SystemFence::from_owned(raw)
            }
        };
        body()
    }
}

impl<A> Clone for SystemFence<A> {
    fn clone(&self) -> SystemFence<A> {
        SystemFence {
            object: self.object.clone(),
            api: PhantomData,
            device: self.device.clone(),
        }
    }
}

impl<A> PartialEq for SystemFence<A> {
    fn eq(&self, other: &SystemFence<A>) -> bool {
        self.object == other.object
    }
}

impl<A> Eq for SystemFence<A> {}

impl<A> Hash for SystemFence<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.object.hash(state);
    }
}

/// An object of the C side's of the kind `GraphicsCommandList`, held by one counted reference.
pub struct SystemGraphicsCommandList<A> {
    object: ForeignObject<GraphicsCommandListTable>,
    api: PhantomData<fn() -> A>,
    device: Option<std::sync::Arc<ForeignObject<DeviceTable>>>,
}

impl<A> SystemGraphicsCommandList<A> {
    /// The object's pointer, live while this lives.
    pub fn raw(&self) -> Raw {
        self.object.raw()
    }

    /// Takes over a reference to an object of `ID3D12GraphicsCommandList`, or returns none for null.
    ///
    /// # Safety
    /// `raw` is null or a live object of `ID3D12GraphicsCommandList` whose reference the caller gives up, and which may be called from any
    /// thread as `Interface` states (a context only under the system's multithread protection, never a deferred one).
    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live object of an interface"
    )]
    pub unsafe fn from_owned(raw: Raw) -> Option<SystemGraphicsCommandList<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live object of ID3D12GraphicsCommandList"
            )]
            // SAFETY: the caller's promise.
            let object = unsafe { ForeignObject::<GraphicsCommandListTable>::from_owned(raw) }?;
            Some(SystemGraphicsCommandList {
                object,
                api: PhantomData,
                device: None,
            })
        };
        body()
    }

    /// Takes over a reference to an object of an older interface of the kind, asking it for `ID3D12GraphicsCommandList`.
    ///
    /// # Safety
    /// `raw` is null or a live COM object whose reference the caller gives up, and which may be called from any thread
    /// as `Interface` states (a context only under the system's multithread protection, never a deferred one).
    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live COM object"
    )]
    pub unsafe fn from_owned_older(raw: Raw) -> Option<SystemGraphicsCommandList<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live COM object, which is an IUnknown"
            )]
            // SAFETY: the caller's promise: any COM object is an IUnknown.
            let unknown = unsafe { ForeignObject::<UnknownTable>::from_owned(raw) }?;
            #[expect(
                unsafe_code,
                reason = "QueryInterface for the newest interface of the kind"
            )]
            // SAFETY: `direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST` names the interface `GraphicsCommandListTable` lays out.
            let object = unsafe {
                unknown.query::<GraphicsCommandListTable>(
                    &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                )
            }?;
            Some(SystemGraphicsCommandList {
                object,
                api: PhantomData,
                device: None,
            })
        };
        body()
    }
}

impl<A> Adopt for SystemGraphicsCommandList<A> {
    const INTERFACE: Guid = direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST;

    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live object of an interface"
    )]
    unsafe fn adopt(raw: Raw) -> Option<SystemGraphicsCommandList<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live object of ID3D12GraphicsCommandList, the newest interface of the kind"
            )]
            // SAFETY: the caller's promise, for `INTERFACE`'s interface, the newest of the kind.
            unsafe {
                SystemGraphicsCommandList::from_owned(raw)
            }
        };
        body()
    }
}

impl<A> Clone for SystemGraphicsCommandList<A> {
    fn clone(&self) -> SystemGraphicsCommandList<A> {
        SystemGraphicsCommandList {
            object: self.object.clone(),
            api: PhantomData,
            device: self.device.clone(),
        }
    }
}

impl<A> PartialEq for SystemGraphicsCommandList<A> {
    fn eq(&self, other: &SystemGraphicsCommandList<A>) -> bool {
        self.object == other.object
    }
}

impl<A> Eq for SystemGraphicsCommandList<A> {}

impl<A> Hash for SystemGraphicsCommandList<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.object.hash(state);
    }
}

/// An object of the C side's of the kind `PipelineState`, held by one counted reference.
pub struct SystemPipelineState<A> {
    object: ForeignObject<PipelineStateTable>,
    api: PhantomData<fn() -> A>,
    device: Option<std::sync::Arc<ForeignObject<DeviceTable>>>,
}

impl<A> SystemPipelineState<A> {
    /// The object's pointer, live while this lives.
    pub fn raw(&self) -> Raw {
        self.object.raw()
    }

    /// Takes over a reference to an object of `ID3D12PipelineState`, or returns none for null.
    ///
    /// # Safety
    /// `raw` is null or a live object of `ID3D12PipelineState` whose reference the caller gives up, and which may be called from any
    /// thread as `Interface` states (a context only under the system's multithread protection, never a deferred one).
    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live object of an interface"
    )]
    pub unsafe fn from_owned(raw: Raw) -> Option<SystemPipelineState<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live object of ID3D12PipelineState"
            )]
            // SAFETY: the caller's promise.
            let object = unsafe { ForeignObject::<PipelineStateTable>::from_owned(raw) }?;
            Some(SystemPipelineState {
                object,
                api: PhantomData,
                device: None,
            })
        };
        body()
    }

    /// Takes over a reference to an object of an older interface of the kind, asking it for `ID3D12PipelineState`.
    ///
    /// # Safety
    /// `raw` is null or a live COM object whose reference the caller gives up, and which may be called from any thread
    /// as `Interface` states (a context only under the system's multithread protection, never a deferred one).
    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live COM object"
    )]
    pub unsafe fn from_owned_older(raw: Raw) -> Option<SystemPipelineState<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live COM object, which is an IUnknown"
            )]
            // SAFETY: the caller's promise: any COM object is an IUnknown.
            let unknown = unsafe { ForeignObject::<UnknownTable>::from_owned(raw) }?;
            #[expect(
                unsafe_code,
                reason = "QueryInterface for the newest interface of the kind"
            )]
            // SAFETY: `direct3d_12::constants::IID_ID3D12_PIPELINE_STATE` names the interface `PipelineStateTable` lays out.
            let object = unsafe {
                unknown
                    .query::<PipelineStateTable>(&direct3d_12::constants::IID_ID3D12_PIPELINE_STATE)
            }?;
            Some(SystemPipelineState {
                object,
                api: PhantomData,
                device: None,
            })
        };
        body()
    }
}

impl<A> Adopt for SystemPipelineState<A> {
    const INTERFACE: Guid = direct3d_12::constants::IID_ID3D12_PIPELINE_STATE;

    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live object of an interface"
    )]
    unsafe fn adopt(raw: Raw) -> Option<SystemPipelineState<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live object of ID3D12PipelineState, the newest interface of the kind"
            )]
            // SAFETY: the caller's promise, for `INTERFACE`'s interface, the newest of the kind.
            unsafe {
                SystemPipelineState::from_owned(raw)
            }
        };
        body()
    }
}

impl<A> Clone for SystemPipelineState<A> {
    fn clone(&self) -> SystemPipelineState<A> {
        SystemPipelineState {
            object: self.object.clone(),
            api: PhantomData,
            device: self.device.clone(),
        }
    }
}

impl<A> PartialEq for SystemPipelineState<A> {
    fn eq(&self, other: &SystemPipelineState<A>) -> bool {
        self.object == other.object
    }
}

impl<A> Eq for SystemPipelineState<A> {}

impl<A> Hash for SystemPipelineState<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.object.hash(state);
    }
}

/// An object of the C side's of the kind `QueryHeap`, held by one counted reference.
pub struct SystemQueryHeap<A> {
    object: ForeignObject<QueryHeapTable>,
    api: PhantomData<fn() -> A>,
    device: Option<std::sync::Arc<ForeignObject<DeviceTable>>>,
}

impl<A> SystemQueryHeap<A> {
    /// The object's pointer, live while this lives.
    pub fn raw(&self) -> Raw {
        self.object.raw()
    }

    /// Takes over a reference to an object of `ID3D12QueryHeap`, or returns none for null.
    ///
    /// # Safety
    /// `raw` is null or a live object of `ID3D12QueryHeap` whose reference the caller gives up, and which may be called from any
    /// thread as `Interface` states (a context only under the system's multithread protection, never a deferred one).
    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live object of an interface"
    )]
    pub unsafe fn from_owned(raw: Raw) -> Option<SystemQueryHeap<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live object of ID3D12QueryHeap"
            )]
            // SAFETY: the caller's promise.
            let object = unsafe { ForeignObject::<QueryHeapTable>::from_owned(raw) }?;
            Some(SystemQueryHeap {
                object,
                api: PhantomData,
                device: None,
            })
        };
        body()
    }

    /// Takes over a reference to an object of an older interface of the kind, asking it for `ID3D12QueryHeap`.
    ///
    /// # Safety
    /// `raw` is null or a live COM object whose reference the caller gives up, and which may be called from any thread
    /// as `Interface` states (a context only under the system's multithread protection, never a deferred one).
    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live COM object"
    )]
    pub unsafe fn from_owned_older(raw: Raw) -> Option<SystemQueryHeap<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live COM object, which is an IUnknown"
            )]
            // SAFETY: the caller's promise: any COM object is an IUnknown.
            let unknown = unsafe { ForeignObject::<UnknownTable>::from_owned(raw) }?;
            #[expect(
                unsafe_code,
                reason = "QueryInterface for the newest interface of the kind"
            )]
            // SAFETY: `direct3d_12::constants::IID_ID3D12_QUERY_HEAP` names the interface `QueryHeapTable` lays out.
            let object = unsafe {
                unknown.query::<QueryHeapTable>(&direct3d_12::constants::IID_ID3D12_QUERY_HEAP)
            }?;
            Some(SystemQueryHeap {
                object,
                api: PhantomData,
                device: None,
            })
        };
        body()
    }
}

impl<A> Adopt for SystemQueryHeap<A> {
    const INTERFACE: Guid = direct3d_12::constants::IID_ID3D12_QUERY_HEAP;

    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live object of an interface"
    )]
    unsafe fn adopt(raw: Raw) -> Option<SystemQueryHeap<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live object of ID3D12QueryHeap, the newest interface of the kind"
            )]
            // SAFETY: the caller's promise, for `INTERFACE`'s interface, the newest of the kind.
            unsafe {
                SystemQueryHeap::from_owned(raw)
            }
        };
        body()
    }
}

impl<A> Clone for SystemQueryHeap<A> {
    fn clone(&self) -> SystemQueryHeap<A> {
        SystemQueryHeap {
            object: self.object.clone(),
            api: PhantomData,
            device: self.device.clone(),
        }
    }
}

impl<A> PartialEq for SystemQueryHeap<A> {
    fn eq(&self, other: &SystemQueryHeap<A>) -> bool {
        self.object == other.object
    }
}

impl<A> Eq for SystemQueryHeap<A> {}

impl<A> Hash for SystemQueryHeap<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.object.hash(state);
    }
}

/// An object of the C side's of the kind `Resource`, held by one counted reference.
pub struct SystemResource<A> {
    object: ForeignObject<ResourceTable>,
    api: PhantomData<fn() -> A>,
    device: Option<std::sync::Arc<ForeignObject<DeviceTable>>>,
    buffer: Option<std::sync::Arc<crate::buffers::BufferRecord>>,
}

impl<A> SystemResource<A> {
    /// The object's pointer, live while this lives.
    pub fn raw(&self) -> Raw {
        self.object.raw()
    }

    /// Takes over a reference to an object of `ID3D12Resource`, or returns none for null.
    ///
    /// # Safety
    /// `raw` is null or a live object of `ID3D12Resource` whose reference the caller gives up, and which may be called from any
    /// thread as `Interface` states (a context only under the system's multithread protection, never a deferred one).
    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live object of an interface"
    )]
    pub unsafe fn from_owned(raw: Raw) -> Option<SystemResource<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live object of ID3D12Resource"
            )]
            // SAFETY: the caller's promise.
            let object = unsafe { ForeignObject::<ResourceTable>::from_owned(raw) }?;
            Some(SystemResource {
                object,
                api: PhantomData,
                device: None,
                buffer: None,
            })
        };
        body()
    }

    /// Takes over a reference to an object of an older interface of the kind, asking it for `ID3D12Resource`.
    ///
    /// # Safety
    /// `raw` is null or a live COM object whose reference the caller gives up, and which may be called from any thread
    /// as `Interface` states (a context only under the system's multithread protection, never a deferred one).
    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live COM object"
    )]
    pub unsafe fn from_owned_older(raw: Raw) -> Option<SystemResource<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live COM object, which is an IUnknown"
            )]
            // SAFETY: the caller's promise: any COM object is an IUnknown.
            let unknown = unsafe { ForeignObject::<UnknownTable>::from_owned(raw) }?;
            #[expect(
                unsafe_code,
                reason = "QueryInterface for the newest interface of the kind"
            )]
            // SAFETY: `direct3d_12::constants::IID_ID3D12_RESOURCE` names the interface `ResourceTable` lays out.
            let object = unsafe {
                unknown.query::<ResourceTable>(&direct3d_12::constants::IID_ID3D12_RESOURCE)
            }?;
            Some(SystemResource {
                object,
                api: PhantomData,
                device: None,
                buffer: None,
            })
        };
        body()
    }
}

impl<A> Adopt for SystemResource<A> {
    const INTERFACE: Guid = direct3d_12::constants::IID_ID3D12_RESOURCE;

    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live object of an interface"
    )]
    unsafe fn adopt(raw: Raw) -> Option<SystemResource<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live object of ID3D12Resource, the newest interface of the kind"
            )]
            // SAFETY: the caller's promise, for `INTERFACE`'s interface, the newest of the kind.
            unsafe {
                SystemResource::from_owned(raw)
            }
        };
        body()
    }
}

impl<A> Clone for SystemResource<A> {
    fn clone(&self) -> SystemResource<A> {
        SystemResource {
            object: self.object.clone(),
            api: PhantomData,
            device: self.device.clone(),
            buffer: self.buffer.clone(),
        }
    }
}

impl<A> PartialEq for SystemResource<A> {
    fn eq(&self, other: &SystemResource<A>) -> bool {
        self.object == other.object
    }
}

impl<A> Eq for SystemResource<A> {}

impl<A> Hash for SystemResource<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.object.hash(state);
    }
}

/// An object of the C side's of the kind `RootSignature`, held by one counted reference.
pub struct SystemRootSignature<A> {
    object: ForeignObject<RootSignatureTable>,
    api: PhantomData<fn() -> A>,
    device: Option<std::sync::Arc<ForeignObject<DeviceTable>>>,
}

impl<A> SystemRootSignature<A> {
    /// The object's pointer, live while this lives.
    pub fn raw(&self) -> Raw {
        self.object.raw()
    }

    /// Takes over a reference to an object of `ID3D12RootSignature`, or returns none for null.
    ///
    /// # Safety
    /// `raw` is null or a live object of `ID3D12RootSignature` whose reference the caller gives up, and which may be called from any
    /// thread as `Interface` states (a context only under the system's multithread protection, never a deferred one).
    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live object of an interface"
    )]
    pub unsafe fn from_owned(raw: Raw) -> Option<SystemRootSignature<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live object of ID3D12RootSignature"
            )]
            // SAFETY: the caller's promise.
            let object = unsafe { ForeignObject::<RootSignatureTable>::from_owned(raw) }?;
            Some(SystemRootSignature {
                object,
                api: PhantomData,
                device: None,
            })
        };
        body()
    }

    /// Takes over a reference to an object of an older interface of the kind, asking it for `ID3D12RootSignature`.
    ///
    /// # Safety
    /// `raw` is null or a live COM object whose reference the caller gives up, and which may be called from any thread
    /// as `Interface` states (a context only under the system's multithread protection, never a deferred one).
    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live COM object"
    )]
    pub unsafe fn from_owned_older(raw: Raw) -> Option<SystemRootSignature<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live COM object, which is an IUnknown"
            )]
            // SAFETY: the caller's promise: any COM object is an IUnknown.
            let unknown = unsafe { ForeignObject::<UnknownTable>::from_owned(raw) }?;
            #[expect(
                unsafe_code,
                reason = "QueryInterface for the newest interface of the kind"
            )]
            // SAFETY: `direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE` names the interface `RootSignatureTable` lays out.
            let object = unsafe {
                unknown
                    .query::<RootSignatureTable>(&direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE)
            }?;
            Some(SystemRootSignature {
                object,
                api: PhantomData,
                device: None,
            })
        };
        body()
    }
}

impl<A> Adopt for SystemRootSignature<A> {
    const INTERFACE: Guid = direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE;

    #[expect(
        unsafe_code,
        reason = "the promise that a pointer is a live object of an interface"
    )]
    unsafe fn adopt(raw: Raw) -> Option<SystemRootSignature<A>> {
        #[deny(unsafe_code)]
        let body = move || {
            #[expect(
                unsafe_code,
                reason = "the promise of the caller: a live object of ID3D12RootSignature, the newest interface of the kind"
            )]
            // SAFETY: the caller's promise, for `INTERFACE`'s interface, the newest of the kind.
            unsafe {
                SystemRootSignature::from_owned(raw)
            }
        };
        body()
    }
}

impl<A> Clone for SystemRootSignature<A> {
    fn clone(&self) -> SystemRootSignature<A> {
        SystemRootSignature {
            object: self.object.clone(),
            api: PhantomData,
            device: self.device.clone(),
        }
    }
}

impl<A> PartialEq for SystemRootSignature<A> {
    fn eq(&self, other: &SystemRootSignature<A>) -> bool {
        self.object == other.object
    }
}

impl<A> Eq for SystemRootSignature<A> {}

impl<A> Hash for SystemRootSignature<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.object.hash(state);
    }
}

/// Takes over a reference to an object of the interface `riid` names: as the kind of this API that answers it (each
/// candidate asked by QueryInterface), else as a foreign object; none for null.
///
/// # Safety
/// `raw` is null or a live COM object of the interface `riid` names, whose reference the caller gives up, and which may be
/// called from any thread as `Interface` states (a context only under the system's multithread protection).
#[expect(
    unsafe_code,
    reason = "the promise that a pointer is a live COM object"
)]
pub(crate) unsafe fn unknown_object_of<A: System>(
    riid: &Guid,
    raw: Raw,
) -> Option<direct3d_12::UnknownObject<A>> {
    #[deny(unsafe_code)]
    let body = move || {
        #[expect(
            unsafe_code,
            reason = "the promise of the caller: a live COM object, which is an IUnknown"
        )]
        // SAFETY: the caller's promise: any COM object is an IUnknown; the reference it gave up is released when this drops.
        let unknown = unsafe { ForeignObject::<UnknownTable>::from_owned(raw) }?;
        if [
            direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
            direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
            direct3d_12::constants::IID_ID3D12_OBJECT,
            direct3d_12::constants::IID_ID3D12_PAGEABLE,
        ]
        .contains(riid)
        {
            #[expect(
                unsafe_code,
                reason = "QueryInterface for the newest interface of the kind"
            )]
            // SAFETY: `direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR` names the interface `CommandAllocatorTable` lays out.
            if let Some(object) = unsafe {
                unknown.query::<CommandAllocatorTable>(
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                )
            } {
                let object = SystemCommandAllocator {
                    object,
                    api: PhantomData,
                    device: None,
                };
                return Some(direct3d_12::UnknownObject::CommandAllocator(object));
            }
        }
        if [
            direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
            direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
            direct3d_12::constants::IID_ID3D12_OBJECT,
            direct3d_12::constants::IID_ID3D12_PAGEABLE,
        ]
        .contains(riid)
        {
            #[expect(
                unsafe_code,
                reason = "QueryInterface for the newest interface of the kind"
            )]
            // SAFETY: `direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE` names the interface `CommandQueueTable` lays out.
            if let Some(object) = unsafe {
                unknown
                    .query::<CommandQueueTable>(&direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE)
            } {
                let object = SystemCommandQueue {
                    object,
                    api: PhantomData,
                    device: None,
                };
                return Some(direct3d_12::UnknownObject::CommandQueue(object));
            }
        }
        if [
            direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
            direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
            direct3d_12::constants::IID_ID3D12_OBJECT,
            direct3d_12::constants::IID_ID3D12_PAGEABLE,
        ]
        .contains(riid)
        {
            #[expect(
                unsafe_code,
                reason = "QueryInterface for the newest interface of the kind"
            )]
            // SAFETY: `direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP` names the interface `DescriptorHeapTable` lays out.
            if let Some(object) = unsafe {
                unknown.query::<DescriptorHeapTable>(
                    &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                )
            } {
                let object = SystemDescriptorHeap {
                    object,
                    api: PhantomData,
                    device: None,
                    descriptors: None,
                };
                return Some(direct3d_12::UnknownObject::DescriptorHeap(object));
            }
        }
        if [
            direct3d_12::constants::IID_ID3D12_DEVICE,
            direct3d_12::constants::IID_ID3D12_OBJECT,
        ]
        .contains(riid)
        {
            #[expect(
                unsafe_code,
                reason = "QueryInterface for the newest interface of the kind"
            )]
            // SAFETY: `direct3d_12::constants::IID_ID3D12_DEVICE` names the interface `DeviceTable` lays out.
            if let Some(object) =
                unsafe { unknown.query::<DeviceTable>(&direct3d_12::constants::IID_ID3D12_DEVICE) }
            {
                let object = SystemDevice {
                    object,
                    api: PhantomData,
                };
                return Some(direct3d_12::UnknownObject::Device(object));
            }
        }
        if [
            direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
            direct3d_12::constants::IID_ID3D12_FENCE,
            direct3d_12::constants::IID_ID3D12_OBJECT,
            direct3d_12::constants::IID_ID3D12_PAGEABLE,
        ]
        .contains(riid)
        {
            #[expect(
                unsafe_code,
                reason = "QueryInterface for the newest interface of the kind"
            )]
            // SAFETY: `direct3d_12::constants::IID_ID3D12_FENCE` names the interface `FenceTable` lays out.
            if let Some(object) =
                unsafe { unknown.query::<FenceTable>(&direct3d_12::constants::IID_ID3D12_FENCE) }
            {
                let object = SystemFence {
                    object,
                    api: PhantomData,
                    device: None,
                };
                return Some(direct3d_12::UnknownObject::Fence(object));
            }
        }
        if [
            direct3d_12::constants::IID_ID3D12_COMMAND_LIST,
            direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
            direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
            direct3d_12::constants::IID_ID3D12_OBJECT,
        ]
        .contains(riid)
        {
            #[expect(
                unsafe_code,
                reason = "QueryInterface for the newest interface of the kind"
            )]
            // SAFETY: `direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST` names the interface `GraphicsCommandListTable` lays out.
            if let Some(object) = unsafe {
                unknown.query::<GraphicsCommandListTable>(
                    &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                )
            } {
                let object = SystemGraphicsCommandList {
                    object,
                    api: PhantomData,
                    device: None,
                };
                return Some(direct3d_12::UnknownObject::GraphicsCommandList(object));
            }
        }
        if [
            direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
            direct3d_12::constants::IID_ID3D12_OBJECT,
            direct3d_12::constants::IID_ID3D12_PAGEABLE,
            direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
        ]
        .contains(riid)
        {
            #[expect(
                unsafe_code,
                reason = "QueryInterface for the newest interface of the kind"
            )]
            // SAFETY: `direct3d_12::constants::IID_ID3D12_PIPELINE_STATE` names the interface `PipelineStateTable` lays out.
            if let Some(object) = unsafe {
                unknown
                    .query::<PipelineStateTable>(&direct3d_12::constants::IID_ID3D12_PIPELINE_STATE)
            } {
                let object = SystemPipelineState {
                    object,
                    api: PhantomData,
                    device: None,
                };
                return Some(direct3d_12::UnknownObject::PipelineState(object));
            }
        }
        if [
            direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
            direct3d_12::constants::IID_ID3D12_OBJECT,
            direct3d_12::constants::IID_ID3D12_PAGEABLE,
            direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
        ]
        .contains(riid)
        {
            #[expect(
                unsafe_code,
                reason = "QueryInterface for the newest interface of the kind"
            )]
            // SAFETY: `direct3d_12::constants::IID_ID3D12_QUERY_HEAP` names the interface `QueryHeapTable` lays out.
            if let Some(object) = unsafe {
                unknown.query::<QueryHeapTable>(&direct3d_12::constants::IID_ID3D12_QUERY_HEAP)
            } {
                let object = SystemQueryHeap {
                    object,
                    api: PhantomData,
                    device: None,
                };
                return Some(direct3d_12::UnknownObject::QueryHeap(object));
            }
        }
        if [
            direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
            direct3d_12::constants::IID_ID3D12_OBJECT,
            direct3d_12::constants::IID_ID3D12_PAGEABLE,
            direct3d_12::constants::IID_ID3D12_RESOURCE,
        ]
        .contains(riid)
        {
            #[expect(
                unsafe_code,
                reason = "QueryInterface for the newest interface of the kind"
            )]
            // SAFETY: `direct3d_12::constants::IID_ID3D12_RESOURCE` names the interface `ResourceTable` lays out.
            if let Some(object) = unsafe {
                unknown.query::<ResourceTable>(&direct3d_12::constants::IID_ID3D12_RESOURCE)
            } {
                let object = SystemResource {
                    object,
                    api: PhantomData,
                    device: None,
                    buffer: None,
                };
                return Some(direct3d_12::UnknownObject::Resource(object));
            }
        }
        if [
            direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
            direct3d_12::constants::IID_ID3D12_OBJECT,
            direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
        ]
        .contains(riid)
        {
            #[expect(
                unsafe_code,
                reason = "QueryInterface for the newest interface of the kind"
            )]
            // SAFETY: `direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE` names the interface `RootSignatureTable` lays out.
            if let Some(object) = unsafe {
                unknown
                    .query::<RootSignatureTable>(&direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE)
            } {
                let object = SystemRootSignature {
                    object,
                    api: PhantomData,
                    device: None,
                };
                return Some(direct3d_12::UnknownObject::RootSignature(object));
            }
        }
        #[expect(
            unsafe_code,
            reason = "the promise of the caller: a live COM object, which is an IUnknown"
        )]
        // SAFETY: the caller's promise; a reference of our own is taken.
        let foreign = unsafe { ForeignUnknown::from_borrowed(unknown.raw()) }?;
        Some(direct3d_12::UnknownObject::Unknown(
            wcontainers_component_object_model::structures::Foreign::new(
                unknown.raw().addr(),
                std::sync::Arc::new(foreign),
            ),
        ))
    };
    body()
}

/// Records the device in a heap, or an object whose methods take descriptors, that one of its methods made (the
/// descriptor line, src/api.rs): a descriptor is passed to the system only for a call of its heap's own device.
fn made_by_device<A: System>(
    made: direct3d_12::UnknownObject<A>,
    device: &ForeignObject<DeviceTable>,
) -> direct3d_12::UnknownObject<A> {
    match made {
        direct3d_12::UnknownObject::CommandAllocator(mut object) => {
            object.device = Some(std::sync::Arc::new(device.clone()));
            direct3d_12::UnknownObject::CommandAllocator(object)
        }
        direct3d_12::UnknownObject::CommandQueue(mut object) => {
            object.device = Some(std::sync::Arc::new(device.clone()));
            direct3d_12::UnknownObject::CommandQueue(object)
        }
        direct3d_12::UnknownObject::DescriptorHeap(mut object) => {
            object.device = Some(std::sync::Arc::new(device.clone()));
            direct3d_12::UnknownObject::DescriptorHeap(object)
        }
        direct3d_12::UnknownObject::Fence(mut object) => {
            object.device = Some(std::sync::Arc::new(device.clone()));
            direct3d_12::UnknownObject::Fence(object)
        }
        direct3d_12::UnknownObject::GraphicsCommandList(mut object) => {
            object.device = Some(std::sync::Arc::new(device.clone()));
            direct3d_12::UnknownObject::GraphicsCommandList(object)
        }
        direct3d_12::UnknownObject::PipelineState(mut object) => {
            object.device = Some(std::sync::Arc::new(device.clone()));
            direct3d_12::UnknownObject::PipelineState(object)
        }
        direct3d_12::UnknownObject::QueryHeap(mut object) => {
            object.device = Some(std::sync::Arc::new(device.clone()));
            direct3d_12::UnknownObject::QueryHeap(object)
        }
        direct3d_12::UnknownObject::Resource(mut object) => {
            object.device = Some(std::sync::Arc::new(device.clone()));
            direct3d_12::UnknownObject::Resource(object)
        }
        direct3d_12::UnknownObject::RootSignature(mut object) => {
            object.device = Some(std::sync::Arc::new(device.clone()));
            direct3d_12::UnknownObject::RootSignature(object)
        }
        other => other,
    }
}

/// Records in a heap made with `desc` where the system's descriptors start (and, shader visible, its GPU descriptors) and
/// the device's increment for its type (the descriptor line, src/api.rs); a heap whose start the system answers as zero
/// gets no record, and no descriptor of it passes.
fn record_heap<A: System>(
    made: direct3d_12::UnknownObject<A>,
    device: &ForeignObject<DeviceTable>,
    desc: &direct3d_12::structures::DescriptorHeapDesc,
) -> direct3d_12::UnknownObject<A> {
    let direct3d_12::UnknownObject::DescriptorHeap(mut heap) = made else {
        return made;
    };
    let mut start = Aligned::<{ size_of::<usize>() }>::default();
    #[expect(
        unsafe_code,
        reason = "ID3D12DescriptorHeap::GetCPUDescriptorHandleForHeapStart, called out"
    )]
    // SAFETY: a live object whose table holds `ID3D12DescriptorHeap::GetCPUDescriptorHandleForHeapStart` where the metadata orders it; the structure it returns by value (one SIZE_T) is written to our buffer, which it is passed.
    let _ = unsafe {
        (heap
            .object
            .entry_points()
            .descriptor_heap_get_cpu_descriptor_handle_for_heap_start)(
            heap.object.raw(),
            start.0.as_mut_ptr(),
        )
    };
    #[expect(
        unsafe_code,
        reason = "ID3D12Device::GetDescriptorHandleIncrementSize, called out"
    )]
    // SAFETY: a live object whose table holds `ID3D12Device::GetDescriptorHandleIncrementSize` where the metadata orders it; a heap type by value.
    let increment = unsafe {
        (device
            .entry_points()
            .device_get_descriptor_handle_increment_size)(device.raw(), desc.type_.0)
    };
    let mut gpu_start = Aligned::<{ size_of::<u64>() }>::default();
    if crate::heaps::shader_visible(desc) {
        #[expect(
            unsafe_code,
            reason = "ID3D12DescriptorHeap::GetGPUDescriptorHandleForHeapStart, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12DescriptorHeap::GetGPUDescriptorHandleForHeapStart` where the metadata orders it; the structure it returns by value (one UINT64) is written to our buffer, which it is passed.
        let _ = unsafe {
            (heap
                .object
                .entry_points()
                .descriptor_heap_get_gpu_descriptor_handle_for_heap_start)(
                heap.object.raw(),
                gpu_start.0.as_mut_ptr(),
            )
        };
    }
    heap.descriptors = crate::heaps::HeapRecord::new(
        desc,
        get_usize(&start.0, usize::MIN),
        get_u64(&gpu_start.0, usize::MIN),
        increment,
    )
    .map(std::sync::Arc::new);
    direct3d_12::UnknownObject::DescriptorHeap(heap)
}

/// Records in a resource made with `desc` the system's GPU address of a buffer and its width (the GPU address line,
/// src/api.rs); a resource that is no buffer (whose address d3d12.h answers as zero), or whose address the system
/// answers as zero, gets no record, and no address of it passes.
fn record_buffer<A: System>(
    made: direct3d_12::UnknownObject<A>,
    desc: &direct3d_12::structures::ResourceDesc,
) -> direct3d_12::UnknownObject<A> {
    let direct3d_12::UnknownObject::Resource(mut resource) = made else {
        return made;
    };
    #[expect(
        unsafe_code,
        reason = "ID3D12Resource::GetGPUVirtualAddress, called out"
    )]
    // SAFETY: a live object whose table holds `ID3D12Resource::GetGPUVirtualAddress` where the metadata orders it; it takes nothing and returns a UINT64.
    let start = unsafe {
        (resource
            .object
            .entry_points()
            .resource_get_gpu_virtual_address)(resource.object.raw())
    };
    resource.buffer = crate::buffers::BufferRecord::new(desc, start).map(std::sync::Arc::new);
    direct3d_12::UnknownObject::Resource(resource)
}

/// An API value whose objects are the C side's: every kind is this crate's object type.
pub trait System:
    direct3d_12::Direct3D12<
        CommandAllocator = SystemCommandAllocator<Self>,
        CommandQueue = SystemCommandQueue<Self>,
        DescriptorHeap = SystemDescriptorHeap<Self>,
        Device = SystemDevice<Self>,
        Fence = SystemFence<Self>,
        GraphicsCommandList = SystemGraphicsCommandList<Self>,
        PipelineState = SystemPipelineState<Self>,
        QueryHeap = SystemQueryHeap<Self>,
        Resource = SystemResource<Self>,
        RootSignature = SystemRootSignature<Self>,
        Mapped = ForeignLent,
    > + direct3d_common_direct::System
{
}

impl<A: System> direct3d_12::CommandAllocator for SystemCommandAllocator<A> {
    fn reset(&self) -> Result<(), component_object_model::structures::HResult> {
        #[expect(unsafe_code, reason = "ID3D12CommandAllocator::Reset, called out")]
        // SAFETY: a live object whose table holds `ID3D12CommandAllocator::Reset` where the metadata orders it; every pointer passed is ours for the call.
        let returned =
            unsafe { (self.object.entry_points().command_allocator_reset)(self.object.raw()) };
        succeeded(returned)?;
        Ok(())
    }
}

impl<A: System> direct3d_12::Pageable for SystemCommandAllocator<A> {}

impl<A: System> direct3d_12::DeviceChild for SystemCommandAllocator<A> {}

impl<A: System> direct3d_12::Object for SystemCommandAllocator<A> {
    type Api = A;
}

impl<A: System> direct3d_12::CommandQueue for SystemCommandQueue<A> {
    fn execute_command_lists(
        &self,
        command_lists: &[Option<direct3d_12::CommandListRef<'_, Self::Api>>],
    ) {
        let Ok(num_command_lists) = u32::try_from(command_lists.len()) else {
            return;
        };
        let mut command_lists_raw: Vec<Raw> = Vec::with_capacity(command_lists.len());
        for held in command_lists {
            command_lists_raw.push(match held {
                None => null_mut(),
                Some(held) => match held {
                    direct3d_12::CommandListRef::GraphicsCommandList(object) => {
                        if !crate::heaps::same_owner(
                            object.device.as_ref().map(|device| device.raw()),
                            self.device.as_ref().map(|device| device.raw()),
                        ) {
                            return;
                        }
                        object.raw()
                    }
                },
            });
        }
        #[expect(
            unsafe_code,
            reason = "ID3D12CommandQueue::ExecuteCommandLists, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12CommandQueue::ExecuteCommandLists` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self
                .object
                .entry_points()
                .command_queue_execute_command_lists)(
                self.object.raw(),
                num_command_lists,
                command_lists_raw.as_ptr(),
            )
        };
        let () = returned;
    }
    fn signal(
        &self,
        fence: &<Self::Api as direct3d_12::Direct3D12>::Fence,
        value: u64,
    ) -> Result<(), component_object_model::structures::HResult> {
        let fence_raw: Raw = {
            let held = fence;
            {
                if !crate::heaps::same_owner(
                    held.device.as_ref().map(|device| device.raw()),
                    self.device.as_ref().map(|device| device.raw()),
                ) {
                    return Err(E_INVALIDARG);
                }
                held.raw()
            }
        };
        #[expect(unsafe_code, reason = "ID3D12CommandQueue::Signal, called out")]
        // SAFETY: a live object whose table holds `ID3D12CommandQueue::Signal` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self.object.entry_points().command_queue_signal)(self.object.raw(), fence_raw, value)
        };
        succeeded(returned)?;
        Ok(())
    }
}

impl<A: System> direct3d_12::Pageable for SystemCommandQueue<A> {}

impl<A: System> direct3d_12::DeviceChild for SystemCommandQueue<A> {}

impl<A: System> direct3d_12::Object for SystemCommandQueue<A> {
    type Api = A;
}

impl<A: System> direct3d_12::DescriptorHeap for SystemDescriptorHeap<A> {
    fn get_desc(&self) -> direct3d_12::structures::DescriptorHeapDesc {
        let mut ret_val = Aligned::<
            { size_of::<WindowsWin32GraphicsDirect3d12D3d12DescriptorHeapDescLayout>() },
        >::default();
        #[expect(unsafe_code, reason = "ID3D12DescriptorHeap::GetDesc, called out")]
        // SAFETY: a live object whose table holds `ID3D12DescriptorHeap::GetDesc` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self.object.entry_points().descriptor_heap_get_desc)(
                self.object.raw(),
                ret_val.0.as_mut_ptr(),
            )
        };
        let ret_val =
            decode_windows_win32_graphics_direct_3d12_d_3d12_descriptor_heap_desc(&ret_val.0);
        let _ = returned;
        ret_val
    }
}

impl<A: System> direct3d_12::Pageable for SystemDescriptorHeap<A> {}

impl<A: System> direct3d_12::DeviceChild for SystemDescriptorHeap<A> {}

impl<A: System> direct3d_12::Object for SystemDescriptorHeap<A> {
    type Api = A;
}

impl<A: System> direct3d_12::Device for SystemDevice<A> {
    fn create_command_queue(
        &self,
        desc: &direct3d_12::structures::CommandQueueDesc,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        let mut desc_bytes = Aligned::<
            { size_of::<WindowsWin32GraphicsDirect3d12D3d12CommandQueueDescLayout>() },
        >::default();
        encode_windows_win32_graphics_direct_3d12_d_3d12_command_queue_desc(
            desc,
            &mut desc_bytes.0,
        );
        let mut riid_bytes = Aligned::<{ size_of::<GuidLayout>() }>::default();
        encode_guid(riid, &mut riid_bytes.0);
        let mut command_queue: Raw = null_mut();
        #[expect(unsafe_code, reason = "ID3D12Device::CreateCommandQueue, called out")]
        // SAFETY: a live object whose table holds `ID3D12Device::CreateCommandQueue` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self.object.entry_points().device_create_command_queue)(
                self.object.raw(),
                desc_bytes.0.as_ptr(),
                riid_bytes.0.as_ptr(),
                &raw mut command_queue,
            )
        };
        succeeded(returned)?;
        #[expect(
            unsafe_code,
            reason = "ID3D12Device::CreateCommandQueue: ppCommandQueue, Out and ComOutPtr"
        )]
        // SAFETY: the metadata's `ppCommandQueue` is `Out` and `ComOutPtr`: after a success, null or one reference to an object of the interface `riid` names.
        let Some(command_queue) = (unsafe { unknown_object_of::<A>(riid, command_queue) }) else {
            return Err(E_FAIL);
        };
        let command_queue = made_by_device(command_queue, &self.object);
        Ok(command_queue)
    }
    fn create_command_allocator(
        &self,
        type_: direct3d_12::enumerations::CommandListType,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        let mut riid_bytes = Aligned::<{ size_of::<GuidLayout>() }>::default();
        encode_guid(riid, &mut riid_bytes.0);
        let mut command_allocator: Raw = null_mut();
        #[expect(
            unsafe_code,
            reason = "ID3D12Device::CreateCommandAllocator, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12Device::CreateCommandAllocator` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self.object.entry_points().device_create_command_allocator)(
                self.object.raw(),
                type_.0,
                riid_bytes.0.as_ptr(),
                &raw mut command_allocator,
            )
        };
        succeeded(returned)?;
        #[expect(
            unsafe_code,
            reason = "ID3D12Device::CreateCommandAllocator: ppCommandAllocator, Out and ComOutPtr"
        )]
        // SAFETY: the metadata's `ppCommandAllocator` is `Out` and `ComOutPtr`: after a success, null or one reference to an object of the interface `riid` names.
        let Some(command_allocator) = (unsafe { unknown_object_of::<A>(riid, command_allocator) })
        else {
            return Err(E_FAIL);
        };
        let command_allocator = made_by_device(command_allocator, &self.object);
        Ok(command_allocator)
    }
    fn create_graphics_pipeline_state(
        &self,
        desc: &direct3d_12::structures::GraphicsPipelineStateDesc<'_, Self::Api>,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        let mut desc_bytes = Aligned::<
            { size_of::<WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout>() },
        >::default();
        encode_windows_win32_graphics_direct_3d12_d_3d12_graphics_pipeline_state_desc(
            desc,
            &mut desc_bytes.0,
        );
        // `pRootSignature`.
        let desc_0: usize = match desc.root_signature.as_ref() {
            None => usize::MIN,
            Some(held) => {
                if !crate::heaps::same_owner(
                    held.device.as_ref().map(|device| device.raw()),
                    Some(self.object.raw()),
                ) {
                    return Err(E_INVALIDARG);
                }
                held.raw().addr()
            }
        };
        put_usize(
            &mut desc_bytes.0,
            POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_GRAPHICS_PIPELINE_STATE_DESC[0].0,
            desc_0,
        );
        // `VS.pShaderBytecode`.
        let Some(desc_1_count) = Some(desc.vs.shader_bytecode.len())
            .filter(|count| *count <= wcontainers_component_object_model_direct::MOST_BYTES)
        else {
            return Err(E_INVALIDARG);
        };
        let desc_1 = desc.vs.shader_bytecode.clone();
        put_usize(
            &mut desc_bytes.0,
            POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_GRAPHICS_PIPELINE_STATE_DESC[1].0,
            if desc.vs.shader_bytecode.is_empty() {
                usize::MIN
            } else {
                desc_1.as_ptr().expose_provenance()
            },
        );
        put_usize(
            &mut desc_bytes.0,
            POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_GRAPHICS_PIPELINE_STATE_DESC[1].1,
            desc_1_count,
        );
        // `PS.pShaderBytecode`.
        let Some(desc_2_count) = Some(desc.ps.shader_bytecode.len())
            .filter(|count| *count <= wcontainers_component_object_model_direct::MOST_BYTES)
        else {
            return Err(E_INVALIDARG);
        };
        let desc_2 = desc.ps.shader_bytecode.clone();
        put_usize(
            &mut desc_bytes.0,
            POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_GRAPHICS_PIPELINE_STATE_DESC[2].0,
            if desc.ps.shader_bytecode.is_empty() {
                usize::MIN
            } else {
                desc_2.as_ptr().expose_provenance()
            },
        );
        put_usize(
            &mut desc_bytes.0,
            POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_GRAPHICS_PIPELINE_STATE_DESC[2].1,
            desc_2_count,
        );
        // `DS.pShaderBytecode`.
        let Some(desc_3_count) = Some(desc.ds.shader_bytecode.len())
            .filter(|count| *count <= wcontainers_component_object_model_direct::MOST_BYTES)
        else {
            return Err(E_INVALIDARG);
        };
        let desc_3 = desc.ds.shader_bytecode.clone();
        put_usize(
            &mut desc_bytes.0,
            POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_GRAPHICS_PIPELINE_STATE_DESC[3].0,
            if desc.ds.shader_bytecode.is_empty() {
                usize::MIN
            } else {
                desc_3.as_ptr().expose_provenance()
            },
        );
        put_usize(
            &mut desc_bytes.0,
            POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_GRAPHICS_PIPELINE_STATE_DESC[3].1,
            desc_3_count,
        );
        // `HS.pShaderBytecode`.
        let Some(desc_4_count) = Some(desc.hs.shader_bytecode.len())
            .filter(|count| *count <= wcontainers_component_object_model_direct::MOST_BYTES)
        else {
            return Err(E_INVALIDARG);
        };
        let desc_4 = desc.hs.shader_bytecode.clone();
        put_usize(
            &mut desc_bytes.0,
            POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_GRAPHICS_PIPELINE_STATE_DESC[4].0,
            if desc.hs.shader_bytecode.is_empty() {
                usize::MIN
            } else {
                desc_4.as_ptr().expose_provenance()
            },
        );
        put_usize(
            &mut desc_bytes.0,
            POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_GRAPHICS_PIPELINE_STATE_DESC[4].1,
            desc_4_count,
        );
        // `GS.pShaderBytecode`.
        let Some(desc_5_count) = Some(desc.gs.shader_bytecode.len())
            .filter(|count| *count <= wcontainers_component_object_model_direct::MOST_BYTES)
        else {
            return Err(E_INVALIDARG);
        };
        let desc_5 = desc.gs.shader_bytecode.clone();
        put_usize(
            &mut desc_bytes.0,
            POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_GRAPHICS_PIPELINE_STATE_DESC[5].0,
            if desc.gs.shader_bytecode.is_empty() {
                usize::MIN
            } else {
                desc_5.as_ptr().expose_provenance()
            },
        );
        put_usize(
            &mut desc_bytes.0,
            POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_GRAPHICS_PIPELINE_STATE_DESC[5].1,
            desc_5_count,
        );
        // `StreamOutput.pSODeclaration`.
        let Some(desc_6_count) = Some(desc.stream_output.so_declaration.len())
            .filter(|count| *count <= wcontainers_component_object_model_direct::MOST_ELEMENTS)
            .and_then(|count| u32::try_from(count).ok())
        else {
            return Err(E_INVALIDARG);
        };
        let mut desc_6_bytes =
            vec![
                u8::MIN;
                (desc.stream_output.so_declaration.len()
                    * size_of::<WindowsWin32GraphicsDirect3d12D3d12SoDeclarationEntryLayout>())
                .next_multiple_of(size_of::<u64>())
            ];
        for (value, bytes) in desc.stream_output.so_declaration.iter().zip(desc_6_bytes.as_chunks_mut::<{ size_of::<WindowsWin32GraphicsDirect3d12D3d12SoDeclarationEntryLayout>() }>().0.iter_mut()) { encode_windows_win32_graphics_direct_3d12_d_3d12_so_declaration_entry(value, bytes); }
        let desc_6: Vec<u64> = desc_6_bytes
            .as_chunks::<{ size_of::<u64>() }>()
            .0
            .iter()
            .map(|word| u64::from_ne_bytes(*word))
            .collect();
        put_usize(
            &mut desc_bytes.0,
            POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_GRAPHICS_PIPELINE_STATE_DESC[6].0,
            if desc.stream_output.so_declaration.is_empty() {
                usize::MIN
            } else {
                desc_6.as_ptr().expose_provenance()
            },
        );
        put_u32(
            &mut desc_bytes.0,
            POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_GRAPHICS_PIPELINE_STATE_DESC[6].1,
            desc_6_count,
        );
        // `StreamOutput.pBufferStrides`.
        let Some(desc_7_count) = Some(desc.stream_output.buffer_strides.len())
            .filter(|count| *count <= wcontainers_component_object_model_direct::MOST_ELEMENTS)
            .and_then(|count| u32::try_from(count).ok())
        else {
            return Err(E_INVALIDARG);
        };
        let desc_7 = desc.stream_output.buffer_strides.clone();
        put_usize(
            &mut desc_bytes.0,
            POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_GRAPHICS_PIPELINE_STATE_DESC[7].0,
            if desc.stream_output.buffer_strides.is_empty() {
                usize::MIN
            } else {
                desc_7.as_ptr().expose_provenance()
            },
        );
        put_u32(
            &mut desc_bytes.0,
            POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_GRAPHICS_PIPELINE_STATE_DESC[7].1,
            desc_7_count,
        );
        // `InputLayout.pInputElementDescs`.
        let Some(desc_8_count) = Some(desc.input_layout.input_element_descs.len())
            .filter(|count| *count <= wcontainers_component_object_model_direct::MOST_ELEMENTS)
            .and_then(|count| u32::try_from(count).ok())
        else {
            return Err(E_INVALIDARG);
        };
        let mut desc_8_bytes =
            vec![
                u8::MIN;
                (desc.input_layout.input_element_descs.len()
                    * size_of::<WindowsWin32GraphicsDirect3d12D3d12InputElementDescLayout>())
                .next_multiple_of(size_of::<u64>())
            ];
        for (value, bytes) in desc.input_layout.input_element_descs.iter().zip(desc_8_bytes.as_chunks_mut::<{ size_of::<WindowsWin32GraphicsDirect3d12D3d12InputElementDescLayout>() }>().0.iter_mut()) { encode_windows_win32_graphics_direct_3d12_d_3d12_input_element_desc(value, bytes); }
        let desc_8: Vec<u64> = desc_8_bytes
            .as_chunks::<{ size_of::<u64>() }>()
            .0
            .iter()
            .map(|word| u64::from_ne_bytes(*word))
            .collect();
        put_usize(
            &mut desc_bytes.0,
            POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_GRAPHICS_PIPELINE_STATE_DESC[8].0,
            if desc.input_layout.input_element_descs.is_empty() {
                usize::MIN
            } else {
                desc_8.as_ptr().expose_provenance()
            },
        );
        put_u32(
            &mut desc_bytes.0,
            POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_GRAPHICS_PIPELINE_STATE_DESC[8].1,
            desc_8_count,
        );
        // `CachedPSO.pCachedBlob`.
        let Some(desc_9_count) = Some(desc.cached_pso.cached_blob.len())
            .filter(|count| *count <= wcontainers_component_object_model_direct::MOST_BYTES)
        else {
            return Err(E_INVALIDARG);
        };
        let desc_9 = desc.cached_pso.cached_blob.clone();
        put_usize(
            &mut desc_bytes.0,
            POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_GRAPHICS_PIPELINE_STATE_DESC[9].0,
            if desc.cached_pso.cached_blob.is_empty() {
                usize::MIN
            } else {
                desc_9.as_ptr().expose_provenance()
            },
        );
        put_usize(
            &mut desc_bytes.0,
            POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_GRAPHICS_PIPELINE_STATE_DESC[9].1,
            desc_9_count,
        );
        let mut riid_bytes = Aligned::<{ size_of::<GuidLayout>() }>::default();
        encode_guid(riid, &mut riid_bytes.0);
        let mut pipeline_state: Raw = null_mut();
        #[expect(
            unsafe_code,
            reason = "ID3D12Device::CreateGraphicsPipelineState, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12Device::CreateGraphicsPipelineState` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self
                .object
                .entry_points()
                .device_create_graphics_pipeline_state)(
                self.object.raw(),
                desc_bytes.0.as_ptr(),
                riid_bytes.0.as_ptr(),
                &raw mut pipeline_state,
            )
        };
        succeeded(returned)?;
        #[expect(
            unsafe_code,
            reason = "ID3D12Device::CreateGraphicsPipelineState: ppPipelineState, Out and ComOutPtr"
        )]
        // SAFETY: the metadata's `ppPipelineState` is `Out` and `ComOutPtr`: after a success, null or one reference to an object of the interface `riid` names.
        let Some(pipeline_state) = (unsafe { unknown_object_of::<A>(riid, pipeline_state) }) else {
            return Err(E_FAIL);
        };
        let pipeline_state = made_by_device(pipeline_state, &self.object);
        Ok(pipeline_state)
    }
    fn create_compute_pipeline_state(
        &self,
        desc: &direct3d_12::structures::ComputePipelineStateDesc<'_, Self::Api>,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        let mut desc_bytes = Aligned::<
            { size_of::<WindowsWin32GraphicsDirect3d12D3d12ComputePipelineStateDescLayout>() },
        >::default();
        encode_windows_win32_graphics_direct_3d12_d_3d12_compute_pipeline_state_desc(
            desc,
            &mut desc_bytes.0,
        );
        // `pRootSignature`.
        let desc_0: usize = match desc.root_signature.as_ref() {
            None => usize::MIN,
            Some(held) => {
                if !crate::heaps::same_owner(
                    held.device.as_ref().map(|device| device.raw()),
                    Some(self.object.raw()),
                ) {
                    return Err(E_INVALIDARG);
                }
                held.raw().addr()
            }
        };
        put_usize(
            &mut desc_bytes.0,
            POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_COMPUTE_PIPELINE_STATE_DESC[0].0,
            desc_0,
        );
        // `CS.pShaderBytecode`.
        let Some(desc_1_count) = Some(desc.cs.shader_bytecode.len())
            .filter(|count| *count <= wcontainers_component_object_model_direct::MOST_BYTES)
        else {
            return Err(E_INVALIDARG);
        };
        let desc_1 = desc.cs.shader_bytecode.clone();
        put_usize(
            &mut desc_bytes.0,
            POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_COMPUTE_PIPELINE_STATE_DESC[1].0,
            if desc.cs.shader_bytecode.is_empty() {
                usize::MIN
            } else {
                desc_1.as_ptr().expose_provenance()
            },
        );
        put_usize(
            &mut desc_bytes.0,
            POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_COMPUTE_PIPELINE_STATE_DESC[1].1,
            desc_1_count,
        );
        // `CachedPSO.pCachedBlob`.
        let Some(desc_2_count) = Some(desc.cached_pso.cached_blob.len())
            .filter(|count| *count <= wcontainers_component_object_model_direct::MOST_BYTES)
        else {
            return Err(E_INVALIDARG);
        };
        let desc_2 = desc.cached_pso.cached_blob.clone();
        put_usize(
            &mut desc_bytes.0,
            POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_COMPUTE_PIPELINE_STATE_DESC[2].0,
            if desc.cached_pso.cached_blob.is_empty() {
                usize::MIN
            } else {
                desc_2.as_ptr().expose_provenance()
            },
        );
        put_usize(
            &mut desc_bytes.0,
            POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_COMPUTE_PIPELINE_STATE_DESC[2].1,
            desc_2_count,
        );
        let mut riid_bytes = Aligned::<{ size_of::<GuidLayout>() }>::default();
        encode_guid(riid, &mut riid_bytes.0);
        let mut pipeline_state: Raw = null_mut();
        #[expect(
            unsafe_code,
            reason = "ID3D12Device::CreateComputePipelineState, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12Device::CreateComputePipelineState` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self
                .object
                .entry_points()
                .device_create_compute_pipeline_state)(
                self.object.raw(),
                desc_bytes.0.as_ptr(),
                riid_bytes.0.as_ptr(),
                &raw mut pipeline_state,
            )
        };
        succeeded(returned)?;
        #[expect(
            unsafe_code,
            reason = "ID3D12Device::CreateComputePipelineState: ppPipelineState, Out and ComOutPtr"
        )]
        // SAFETY: the metadata's `ppPipelineState` is `Out` and `ComOutPtr`: after a success, null or one reference to an object of the interface `riid` names.
        let Some(pipeline_state) = (unsafe { unknown_object_of::<A>(riid, pipeline_state) }) else {
            return Err(E_FAIL);
        };
        let pipeline_state = made_by_device(pipeline_state, &self.object);
        Ok(pipeline_state)
    }
    fn create_command_list(
        &self,
        node_mask: u32,
        type_: direct3d_12::enumerations::CommandListType,
        command_allocator: &<Self::Api as direct3d_12::Direct3D12>::CommandAllocator,
        initial_state: Option<&<Self::Api as direct3d_12::Direct3D12>::PipelineState>,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        let command_allocator_raw: Raw = {
            let held = command_allocator;
            {
                if !crate::heaps::same_owner(
                    held.device.as_ref().map(|device| device.raw()),
                    Some(self.object.raw()),
                ) {
                    return Err(E_INVALIDARG);
                }
                held.raw()
            }
        };
        let initial_state_raw: Raw = match initial_state {
            None => null_mut(),
            Some(held) => {
                if !crate::heaps::same_owner(
                    held.device.as_ref().map(|device| device.raw()),
                    Some(self.object.raw()),
                ) {
                    return Err(E_INVALIDARG);
                }
                held.raw()
            }
        };
        let mut riid_bytes = Aligned::<{ size_of::<GuidLayout>() }>::default();
        encode_guid(riid, &mut riid_bytes.0);
        let mut command_list: Raw = null_mut();
        #[expect(unsafe_code, reason = "ID3D12Device::CreateCommandList, called out")]
        // SAFETY: a live object whose table holds `ID3D12Device::CreateCommandList` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self.object.entry_points().device_create_command_list)(
                self.object.raw(),
                node_mask,
                type_.0,
                command_allocator_raw,
                initial_state_raw,
                riid_bytes.0.as_ptr(),
                &raw mut command_list,
            )
        };
        succeeded(returned)?;
        #[expect(
            unsafe_code,
            reason = "ID3D12Device::CreateCommandList: ppCommandList, Out and ComOutPtr"
        )]
        // SAFETY: the metadata's `ppCommandList` is `Out` and `ComOutPtr`: after a success, null or one reference to an object of the interface `riid` names.
        let Some(command_list) = (unsafe { unknown_object_of::<A>(riid, command_list) }) else {
            return Err(E_FAIL);
        };
        let command_list = made_by_device(command_list, &self.object);
        Ok(command_list)
    }
    fn create_descriptor_heap(
        &self,
        descriptor_heap_desc: &direct3d_12::structures::DescriptorHeapDesc,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        let mut descriptor_heap_desc_bytes = Aligned::<
            { size_of::<WindowsWin32GraphicsDirect3d12D3d12DescriptorHeapDescLayout>() },
        >::default();
        encode_windows_win32_graphics_direct_3d12_d_3d12_descriptor_heap_desc(
            descriptor_heap_desc,
            &mut descriptor_heap_desc_bytes.0,
        );
        let mut riid_bytes = Aligned::<{ size_of::<GuidLayout>() }>::default();
        encode_guid(riid, &mut riid_bytes.0);
        let mut ppv_heap: Raw = null_mut();
        #[expect(unsafe_code, reason = "ID3D12Device::CreateDescriptorHeap, called out")]
        // SAFETY: a live object whose table holds `ID3D12Device::CreateDescriptorHeap` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self.object.entry_points().device_create_descriptor_heap)(
                self.object.raw(),
                descriptor_heap_desc_bytes.0.as_ptr(),
                riid_bytes.0.as_ptr(),
                &raw mut ppv_heap,
            )
        };
        succeeded(returned)?;
        #[expect(
            unsafe_code,
            reason = "ID3D12Device::CreateDescriptorHeap: ppvHeap, Out and ComOutPtr"
        )]
        // SAFETY: the metadata's `ppvHeap` is `Out` and `ComOutPtr`: after a success, null or one reference to an object of the interface `riid` names.
        let Some(ppv_heap) = (unsafe { unknown_object_of::<A>(riid, ppv_heap) }) else {
            return Err(E_FAIL);
        };
        let ppv_heap = made_by_device(ppv_heap, &self.object);
        let ppv_heap = record_heap(ppv_heap, &self.object, descriptor_heap_desc);
        Ok(ppv_heap)
    }
    fn create_root_signature(
        &self,
        node_mask: u32,
        blob_with_root_signature: &[u8],
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        let blob_with_root_signature_c: Vec<u8> = blob_with_root_signature.to_vec();
        let blob_length_in_bytes: usize = blob_with_root_signature.len();
        let mut riid_bytes = Aligned::<{ size_of::<GuidLayout>() }>::default();
        encode_guid(riid, &mut riid_bytes.0);
        let mut ppv_root_signature: Raw = null_mut();
        #[expect(unsafe_code, reason = "ID3D12Device::CreateRootSignature, called out")]
        // SAFETY: a live object whose table holds `ID3D12Device::CreateRootSignature` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self.object.entry_points().device_create_root_signature)(
                self.object.raw(),
                node_mask,
                blob_with_root_signature_c.as_ptr().cast::<u8>(),
                blob_length_in_bytes,
                riid_bytes.0.as_ptr(),
                &raw mut ppv_root_signature,
            )
        };
        succeeded(returned)?;
        #[expect(
            unsafe_code,
            reason = "ID3D12Device::CreateRootSignature: ppvRootSignature, Out and ComOutPtr"
        )]
        // SAFETY: the metadata's `ppvRootSignature` is `Out` and `ComOutPtr`: after a success, null or one reference to an object of the interface `riid` names.
        let Some(ppv_root_signature) =
            (unsafe { unknown_object_of::<A>(riid, ppv_root_signature) })
        else {
            return Err(E_FAIL);
        };
        let ppv_root_signature = made_by_device(ppv_root_signature, &self.object);
        Ok(ppv_root_signature)
    }
    fn create_shader_resource_view(
        &self,
        resource: Option<&<Self::Api as direct3d_12::Direct3D12>::Resource>,
        desc: Option<&direct3d_12::structures::ShaderResourceViewDesc>,
        dest_descriptor: direct3d_12::Descriptor<'_, Self::Api>,
    ) {
        // The ranges the header states (an exception line of src/api.rs): refused before the system sees them.
        if desc.is_some_and(|value| !crate::addresses::checked_view(value)) {
            return;
        }
        let resource_raw: Raw = match resource {
            None => null_mut(),
            Some(held) => {
                if !crate::heaps::same_owner(
                    held.device.as_ref().map(|device| device.raw()),
                    Some(self.object.raw()),
                ) {
                    return;
                }
                held.raw()
            }
        };
        let desc_bytes = desc.map(|value| {
            let mut bytes = Aligned::<
                { size_of::<WindowsWin32GraphicsDirect3d12D3d12ShaderResourceViewDescLayout>() },
            >::default();
            encode_windows_win32_graphics_direct_3d12_d_3d12_shader_resource_view_desc(
                value,
                &mut bytes.0,
            );
            bytes
        });
        let Some(dest_descriptor_address) = crate::heaps::system_descriptor(
            dest_descriptor.heap.descriptors.as_deref(),
            dest_descriptor
                .heap
                .device
                .as_ref()
                .map(|device| device.raw()),
            Some(self.object.raw()),
            direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV.0,
            dest_descriptor.index,
        ) else {
            return;
        };
        let Ok(dest_descriptor_address) = u64::try_from(dest_descriptor_address) else {
            return;
        };
        #[expect(
            unsafe_code,
            reason = "ID3D12Device::CreateShaderResourceView, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12Device::CreateShaderResourceView` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self
                .object
                .entry_points()
                .device_create_shader_resource_view)(
                self.object.raw(),
                resource_raw,
                desc_bytes.as_ref().map_or(null(), |bytes| bytes.0.as_ptr()),
                dest_descriptor_address,
            )
        };
        let () = returned;
    }
    fn create_render_target_view(
        &self,
        resource: Option<&<Self::Api as direct3d_12::Direct3D12>::Resource>,
        desc: Option<&direct3d_12::structures::RenderTargetViewDesc>,
        dest_descriptor: direct3d_12::Descriptor<'_, Self::Api>,
    ) {
        let resource_raw: Raw = match resource {
            None => null_mut(),
            Some(held) => {
                if !crate::heaps::same_owner(
                    held.device.as_ref().map(|device| device.raw()),
                    Some(self.object.raw()),
                ) {
                    return;
                }
                held.raw()
            }
        };
        let desc_bytes = desc.map(|value| {
            let mut bytes = Aligned::<
                { size_of::<WindowsWin32GraphicsDirect3d12D3d12RenderTargetViewDescLayout>() },
            >::default();
            encode_windows_win32_graphics_direct_3d12_d_3d12_render_target_view_desc(
                value,
                &mut bytes.0,
            );
            bytes
        });
        let Some(dest_descriptor_address) = crate::heaps::system_descriptor(
            dest_descriptor.heap.descriptors.as_deref(),
            dest_descriptor
                .heap
                .device
                .as_ref()
                .map(|device| device.raw()),
            Some(self.object.raw()),
            direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_RTV.0,
            dest_descriptor.index,
        ) else {
            return;
        };
        let Ok(dest_descriptor_address) = u64::try_from(dest_descriptor_address) else {
            return;
        };
        #[expect(
            unsafe_code,
            reason = "ID3D12Device::CreateRenderTargetView, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12Device::CreateRenderTargetView` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self.object.entry_points().device_create_render_target_view)(
                self.object.raw(),
                resource_raw,
                desc_bytes.as_ref().map_or(null(), |bytes| bytes.0.as_ptr()),
                dest_descriptor_address,
            )
        };
        let () = returned;
    }
    fn create_committed_resource(
        &self,
        heap_properties: &direct3d_12::structures::HeapProperties,
        heap_flags: direct3d_12::enumerations::HeapFlags,
        desc: &direct3d_12::structures::ResourceDesc,
        initial_resource_state: direct3d_12::enumerations::ResourceStates,
        optimized_clear_value: Option<&direct3d_12::structures::ClearValue>,
        riid_resource: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        let mut heap_properties_bytes = Aligned::<
            { size_of::<WindowsWin32GraphicsDirect3d12D3d12HeapPropertiesLayout>() },
        >::default();
        encode_windows_win32_graphics_direct_3d12_d_3d12_heap_properties(
            heap_properties,
            &mut heap_properties_bytes.0,
        );
        let mut desc_bytes = Aligned::<
            { size_of::<WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout>() },
        >::default();
        encode_windows_win32_graphics_direct_3d12_d_3d12_resource_desc(desc, &mut desc_bytes.0);
        let optimized_clear_value_bytes = optimized_clear_value.map(|value| {
            let mut bytes = Aligned::<
                { size_of::<WindowsWin32GraphicsDirect3d12D3d12ClearValueLayout>() },
            >::default();
            encode_windows_win32_graphics_direct_3d12_d_3d12_clear_value(value, &mut bytes.0);
            bytes
        });
        let mut riid_resource_bytes = Aligned::<{ size_of::<GuidLayout>() }>::default();
        encode_guid(riid_resource, &mut riid_resource_bytes.0);
        let mut ppv_resource: Raw = null_mut();
        #[expect(
            unsafe_code,
            reason = "ID3D12Device::CreateCommittedResource, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12Device::CreateCommittedResource` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self.object.entry_points().device_create_committed_resource)(
                self.object.raw(),
                heap_properties_bytes.0.as_ptr(),
                heap_flags.0,
                desc_bytes.0.as_ptr(),
                initial_resource_state.0,
                optimized_clear_value_bytes
                    .as_ref()
                    .map_or(null(), |bytes| bytes.0.as_ptr()),
                riid_resource_bytes.0.as_ptr(),
                &raw mut ppv_resource,
            )
        };
        succeeded(returned)?;
        #[expect(
            unsafe_code,
            reason = "ID3D12Device::CreateCommittedResource: ppvResource, Out and ComOutPtr"
        )]
        // SAFETY: the metadata's `ppvResource` is `Out` and `ComOutPtr`: after a success, null or one reference to an object of the interface `riid_resource` names.
        let Some(ppv_resource) = (unsafe { unknown_object_of::<A>(riid_resource, ppv_resource) })
        else {
            return Err(E_FAIL);
        };
        let ppv_resource = made_by_device(ppv_resource, &self.object);
        let ppv_resource = record_buffer(ppv_resource, desc);
        Ok(ppv_resource)
    }
    fn create_fence(
        &self,
        initial_value: u64,
        flags: direct3d_12::enumerations::FenceFlags,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        let mut riid_bytes = Aligned::<{ size_of::<GuidLayout>() }>::default();
        encode_guid(riid, &mut riid_bytes.0);
        let mut fence: Raw = null_mut();
        #[expect(unsafe_code, reason = "ID3D12Device::CreateFence, called out")]
        // SAFETY: a live object whose table holds `ID3D12Device::CreateFence` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self.object.entry_points().device_create_fence)(
                self.object.raw(),
                initial_value,
                flags.0,
                riid_bytes.0.as_ptr(),
                &raw mut fence,
            )
        };
        succeeded(returned)?;
        #[expect(
            unsafe_code,
            reason = "ID3D12Device::CreateFence: ppFence, Out and ComOutPtr"
        )]
        // SAFETY: the metadata's `ppFence` is `Out` and `ComOutPtr`: after a success, null or one reference to an object of the interface `riid` names.
        let Some(fence) = (unsafe { unknown_object_of::<A>(riid, fence) }) else {
            return Err(E_FAIL);
        };
        let fence = made_by_device(fence, &self.object);
        Ok(fence)
    }
    fn get_copyable_footprints(
        &self,
        resource_desc: &direct3d_12::structures::ResourceDesc,
        first_subresource: u32,
        num_subresources: u32,
        base_offset: u64,
    ) -> (
        Vec<direct3d_12::structures::PlacedSubresourceFootprint>,
        Vec<u32>,
        Vec<u64>,
        u64,
    ) {
        let mut resource_desc_bytes = Aligned::<
            { size_of::<WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout>() },
        >::default();
        encode_windows_win32_graphics_direct_3d12_d_3d12_resource_desc(
            resource_desc,
            &mut resource_desc_bytes.0,
        );
        let Some(num_subresources_most) = usize::try_from(num_subresources)
            .ok()
            .filter(|count| *count <= wcontainers_component_object_model_direct::MOST_ELEMENTS)
        else {
            return (Vec::new(), Vec::new(), Vec::new(), Default::default());
        };
        let layouts_length = num_subresources_most
            * size_of::<WindowsWin32GraphicsDirect3d12D3d12PlacedSubresourceFootprintLayout>();
        let mut layouts_words = vec![u64::MIN; layouts_length.div_ceil(size_of::<u64>())];
        let num_rows_length = num_subresources_most * size_of::<u32>();
        let mut num_rows_words = vec![u64::MIN; num_rows_length.div_ceil(size_of::<u64>())];
        let row_size_in_bytes_length = num_subresources_most * size_of::<u64>();
        let mut row_size_in_bytes_words =
            vec![u64::MIN; row_size_in_bytes_length.div_ceil(size_of::<u64>())];
        let mut total_bytes = Aligned::<{ size_of::<u64>() }>::default();
        #[expect(
            unsafe_code,
            reason = "ID3D12Device::GetCopyableFootprints, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12Device::GetCopyableFootprints` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self.object.entry_points().device_get_copyable_footprints)(
                self.object.raw(),
                resource_desc_bytes.0.as_ptr(),
                first_subresource,
                num_subresources,
                base_offset,
                layouts_words.as_mut_ptr().cast::<u8>(),
                num_rows_words.as_mut_ptr().cast::<u8>(),
                row_size_in_bytes_words.as_mut_ptr().cast::<u8>(),
                total_bytes.0.as_mut_ptr(),
            )
        };
        let layouts_bytes: Vec<u8> = layouts_words
            .iter()
            .flat_map(|word| word.to_ne_bytes())
            .collect();
        let layouts: Vec<_> = layouts_bytes.get(..layouts_length).unwrap_or_default().as_chunks::<{ size_of::<WindowsWin32GraphicsDirect3d12D3d12PlacedSubresourceFootprintLayout>() }>().0.iter().map(|element| decode_windows_win32_graphics_direct_3d12_d_3d12_placed_subresource_footprint(element)).collect();
        let num_rows_bytes: Vec<u8> = num_rows_words
            .iter()
            .flat_map(|word| word.to_ne_bytes())
            .collect();
        let num_rows: Vec<_> = num_rows_bytes
            .get(..num_rows_length)
            .unwrap_or_default()
            .as_chunks::<{ size_of::<u32>() }>()
            .0
            .iter()
            .map(|element| get_u32(element, usize::MIN))
            .collect();
        let row_size_in_bytes_bytes: Vec<u8> = row_size_in_bytes_words
            .iter()
            .flat_map(|word| word.to_ne_bytes())
            .collect();
        let row_size_in_bytes: Vec<_> = row_size_in_bytes_bytes
            .get(..row_size_in_bytes_length)
            .unwrap_or_default()
            .as_chunks::<{ size_of::<u64>() }>()
            .0
            .iter()
            .map(|element| get_u64(element, usize::MIN))
            .collect();
        let total_bytes = get_u64(&total_bytes.0, usize::MIN);
        let () = returned;
        (layouts, num_rows, row_size_in_bytes, total_bytes)
    }
    fn create_query_heap(
        &self,
        desc: &direct3d_12::structures::QueryHeapDesc,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self::Api>, component_object_model::structures::HResult>
    {
        let mut desc_bytes = Aligned::<
            { size_of::<WindowsWin32GraphicsDirect3d12D3d12QueryHeapDescLayout>() },
        >::default();
        encode_windows_win32_graphics_direct_3d12_d_3d12_query_heap_desc(desc, &mut desc_bytes.0);
        let mut riid_bytes = Aligned::<{ size_of::<GuidLayout>() }>::default();
        encode_guid(riid, &mut riid_bytes.0);
        let mut ppv_heap: Raw = null_mut();
        #[expect(unsafe_code, reason = "ID3D12Device::CreateQueryHeap, called out")]
        // SAFETY: a live object whose table holds `ID3D12Device::CreateQueryHeap` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self.object.entry_points().device_create_query_heap)(
                self.object.raw(),
                desc_bytes.0.as_ptr(),
                riid_bytes.0.as_ptr(),
                &raw mut ppv_heap,
            )
        };
        succeeded(returned)?;
        #[expect(
            unsafe_code,
            reason = "ID3D12Device::CreateQueryHeap: ppvHeap, Out and ComOutPtr"
        )]
        // SAFETY: the metadata's `ppvHeap` is `Out` and `ComOutPtr`: after a success, null or one reference to an object of the interface `riid` names.
        let Some(ppv_heap) = (unsafe { unknown_object_of::<A>(riid, ppv_heap) }) else {
            return Err(E_FAIL);
        };
        let ppv_heap = made_by_device(ppv_heap, &self.object);
        Ok(ppv_heap)
    }
}

impl<A: System> direct3d_12::Object for SystemDevice<A> {
    type Api = A;
}

impl<A: System> direct3d_12::Fence for SystemFence<A> {
    fn get_completed_value(&self) -> u64 {
        #[expect(unsafe_code, reason = "ID3D12Fence::GetCompletedValue, called out")]
        // SAFETY: a live object whose table holds `ID3D12Fence::GetCompletedValue` where the metadata orders it; every pointer passed is ours for the call.
        let returned =
            unsafe { (self.object.entry_points().fence_get_completed_value)(self.object.raw()) };
        returned
    }
    fn set_event_on_completion(
        &self,
        value: u64,
        h_event: component_object_model::structures::Handle,
    ) -> Result<(), component_object_model::structures::HResult> {
        #[expect(unsafe_code, reason = "ID3D12Fence::SetEventOnCompletion, called out")]
        // SAFETY: a live object whose table holds `ID3D12Fence::SetEventOnCompletion` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self.object.entry_points().fence_set_event_on_completion)(
                self.object.raw(),
                value,
                h_event.0,
            )
        };
        succeeded(returned)?;
        Ok(())
    }
}

impl<A: System> direct3d_12::Pageable for SystemFence<A> {}

impl<A: System> direct3d_12::DeviceChild for SystemFence<A> {}

impl<A: System> direct3d_12::Object for SystemFence<A> {
    type Api = A;
}

impl<A: System> direct3d_12::GraphicsCommandList for SystemGraphicsCommandList<A> {
    fn close(&self) -> Result<(), component_object_model::structures::HResult> {
        #[expect(unsafe_code, reason = "ID3D12GraphicsCommandList::Close, called out")]
        // SAFETY: a live object whose table holds `ID3D12GraphicsCommandList::Close` where the metadata orders it; every pointer passed is ours for the call.
        let returned =
            unsafe { (self.object.entry_points().graphics_command_list_close)(self.object.raw()) };
        succeeded(returned)?;
        Ok(())
    }
    fn reset(
        &self,
        allocator: &<Self::Api as direct3d_12::Direct3D12>::CommandAllocator,
        initial_state: Option<&<Self::Api as direct3d_12::Direct3D12>::PipelineState>,
    ) -> Result<(), component_object_model::structures::HResult> {
        let allocator_raw: Raw = {
            let held = allocator;
            {
                if !crate::heaps::same_owner(
                    held.device.as_ref().map(|device| device.raw()),
                    self.device.as_ref().map(|device| device.raw()),
                ) {
                    return Err(E_INVALIDARG);
                }
                held.raw()
            }
        };
        let initial_state_raw: Raw = match initial_state {
            None => null_mut(),
            Some(held) => {
                if !crate::heaps::same_owner(
                    held.device.as_ref().map(|device| device.raw()),
                    self.device.as_ref().map(|device| device.raw()),
                ) {
                    return Err(E_INVALIDARG);
                }
                held.raw()
            }
        };
        #[expect(unsafe_code, reason = "ID3D12GraphicsCommandList::Reset, called out")]
        // SAFETY: a live object whose table holds `ID3D12GraphicsCommandList::Reset` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self.object.entry_points().graphics_command_list_reset)(
                self.object.raw(),
                allocator_raw,
                initial_state_raw,
            )
        };
        succeeded(returned)?;
        Ok(())
    }
    fn draw_instanced(
        &self,
        vertex_count_per_instance: u32,
        instance_count: u32,
        start_vertex_location: u32,
        start_instance_location: u32,
    ) {
        #[expect(
            unsafe_code,
            reason = "ID3D12GraphicsCommandList::DrawInstanced, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12GraphicsCommandList::DrawInstanced` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self
                .object
                .entry_points()
                .graphics_command_list_draw_instanced)(
                self.object.raw(),
                vertex_count_per_instance,
                instance_count,
                start_vertex_location,
                start_instance_location,
            )
        };
        let () = returned;
    }
    fn draw_indexed_instanced(
        &self,
        index_count_per_instance: u32,
        instance_count: u32,
        start_index_location: u32,
        base_vertex_location: i32,
        start_instance_location: u32,
    ) {
        #[expect(
            unsafe_code,
            reason = "ID3D12GraphicsCommandList::DrawIndexedInstanced, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12GraphicsCommandList::DrawIndexedInstanced` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self
                .object
                .entry_points()
                .graphics_command_list_draw_indexed_instanced)(
                self.object.raw(),
                index_count_per_instance,
                instance_count,
                start_index_location,
                base_vertex_location,
                start_instance_location,
            )
        };
        let () = returned;
    }
    fn dispatch(
        &self,
        thread_group_count_x: u32,
        thread_group_count_y: u32,
        thread_group_count_z: u32,
    ) {
        #[expect(
            unsafe_code,
            reason = "ID3D12GraphicsCommandList::Dispatch, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12GraphicsCommandList::Dispatch` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self.object.entry_points().graphics_command_list_dispatch)(
                self.object.raw(),
                thread_group_count_x,
                thread_group_count_y,
                thread_group_count_z,
            )
        };
        let () = returned;
    }
    fn copy_buffer_region(
        &self,
        dst_buffer: &<Self::Api as direct3d_12::Direct3D12>::Resource,
        dst_offset: u64,
        src_buffer: &<Self::Api as direct3d_12::Direct3D12>::Resource,
        src_offset: u64,
        num_bytes: u64,
    ) {
        let dst_buffer_raw: Raw = {
            let held = dst_buffer;
            {
                if !crate::heaps::same_owner(
                    held.device.as_ref().map(|device| device.raw()),
                    self.device.as_ref().map(|device| device.raw()),
                ) {
                    return;
                }
                held.raw()
            }
        };
        let src_buffer_raw: Raw = {
            let held = src_buffer;
            {
                if !crate::heaps::same_owner(
                    held.device.as_ref().map(|device| device.raw()),
                    self.device.as_ref().map(|device| device.raw()),
                ) {
                    return;
                }
                held.raw()
            }
        };
        #[expect(
            unsafe_code,
            reason = "ID3D12GraphicsCommandList::CopyBufferRegion, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12GraphicsCommandList::CopyBufferRegion` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self
                .object
                .entry_points()
                .graphics_command_list_copy_buffer_region)(
                self.object.raw(),
                dst_buffer_raw,
                dst_offset,
                src_buffer_raw,
                src_offset,
                num_bytes,
            )
        };
        let () = returned;
    }
    fn copy_texture_region(
        &self,
        dst: &direct3d_12::structures::TextureCopyLocation<'_, Self::Api>,
        dst_x: u32,
        dst_y: u32,
        dst_z: u32,
        src: &direct3d_12::structures::TextureCopyLocation<'_, Self::Api>,
        src_box: Option<&direct3d_12::structures::Box>,
    ) {
        let mut dst_bytes = Aligned::<
            { size_of::<WindowsWin32GraphicsDirect3d12D3d12TextureCopyLocationLayout>() },
        >::default();
        encode_windows_win32_graphics_direct_3d12_d_3d12_texture_copy_location(
            dst,
            &mut dst_bytes.0,
        );
        // `pResource`.
        let dst_0: usize = match dst.resource.as_ref() {
            None => usize::MIN,
            Some(held) => {
                if !crate::heaps::same_owner(
                    held.device.as_ref().map(|device| device.raw()),
                    self.device.as_ref().map(|device| device.raw()),
                ) {
                    return;
                }
                held.raw().addr()
            }
        };
        put_usize(
            &mut dst_bytes.0,
            POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_TEXTURE_COPY_LOCATION[0].0,
            dst_0,
        );
        let mut src_bytes = Aligned::<
            { size_of::<WindowsWin32GraphicsDirect3d12D3d12TextureCopyLocationLayout>() },
        >::default();
        encode_windows_win32_graphics_direct_3d12_d_3d12_texture_copy_location(
            src,
            &mut src_bytes.0,
        );
        // `pResource`.
        let src_0: usize = match src.resource.as_ref() {
            None => usize::MIN,
            Some(held) => {
                if !crate::heaps::same_owner(
                    held.device.as_ref().map(|device| device.raw()),
                    self.device.as_ref().map(|device| device.raw()),
                ) {
                    return;
                }
                held.raw().addr()
            }
        };
        put_usize(
            &mut src_bytes.0,
            POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_TEXTURE_COPY_LOCATION[0].0,
            src_0,
        );
        let src_box_bytes = src_box.map(|value| {
            let mut bytes =
                Aligned::<{ size_of::<WindowsWin32GraphicsDirect3d12D3d12BoxLayout>() }>::default();
            encode_windows_win32_graphics_direct_3d12_d_3d12_box(value, &mut bytes.0);
            bytes
        });
        #[expect(
            unsafe_code,
            reason = "ID3D12GraphicsCommandList::CopyTextureRegion, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12GraphicsCommandList::CopyTextureRegion` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self
                .object
                .entry_points()
                .graphics_command_list_copy_texture_region)(
                self.object.raw(),
                dst_bytes.0.as_ptr(),
                dst_x,
                dst_y,
                dst_z,
                src_bytes.0.as_ptr(),
                src_box_bytes
                    .as_ref()
                    .map_or(null(), |bytes| bytes.0.as_ptr()),
            )
        };
        let () = returned;
    }
    fn ia_set_primitive_topology(
        &self,
        primitive_topology: direct3d_common::enumerations::PrimitiveTopology,
    ) {
        #[expect(
            unsafe_code,
            reason = "ID3D12GraphicsCommandList::IASetPrimitiveTopology, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12GraphicsCommandList::IASetPrimitiveTopology` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self
                .object
                .entry_points()
                .graphics_command_list_ia_set_primitive_topology)(
                self.object.raw(),
                primitive_topology.0,
            )
        };
        let () = returned;
    }
    fn set_pipeline_state(
        &self,
        pipeline_state: &<Self::Api as direct3d_12::Direct3D12>::PipelineState,
    ) {
        let pipeline_state_raw: Raw = {
            let held = pipeline_state;
            {
                if !crate::heaps::same_owner(
                    held.device.as_ref().map(|device| device.raw()),
                    self.device.as_ref().map(|device| device.raw()),
                ) {
                    return;
                }
                held.raw()
            }
        };
        #[expect(
            unsafe_code,
            reason = "ID3D12GraphicsCommandList::SetPipelineState, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12GraphicsCommandList::SetPipelineState` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self
                .object
                .entry_points()
                .graphics_command_list_set_pipeline_state)(
                self.object.raw(), pipeline_state_raw
            )
        };
        let () = returned;
    }
    fn resource_barrier(
        &self,
        barriers: &[direct3d_12::structures::ResourceBarrier<'_, Self::Api>],
    ) {
        let Ok(num_barriers) = u32::try_from(barriers.len()) else {
            return;
        };
        let Some(barriers_length) = barriers.len().checked_mul(size_of::<
            WindowsWin32GraphicsDirect3d12D3d12ResourceBarrierLayout,
        >()) else {
            return;
        };
        let mut barriers_bytes = vec![u8::MIN; barriers_length.next_multiple_of(size_of::<u64>())];
        for (value, bytes) in barriers.iter().zip(barriers_bytes.as_chunks_mut::<{ size_of::<WindowsWin32GraphicsDirect3d12D3d12ResourceBarrierLayout>() }>().0.iter_mut()) { encode_windows_win32_graphics_direct_3d12_d_3d12_resource_barrier(value, bytes); for (at, object) in objects_of_windows_win32_graphics_direct_3d12_d_3d12_resource_barrier(value) { let address: usize = match object { None => usize::MIN, Some(held) => { if !crate::heaps::same_owner(held.device.as_ref().map(|device| device.raw()), self.device.as_ref().map(|device| device.raw())) { return; } held.raw().addr() } }; put_usize(bytes, at, address); } }
        let barriers_c: Vec<u64> = barriers_bytes
            .as_chunks::<{ size_of::<u64>() }>()
            .0
            .iter()
            .map(|word| u64::from_ne_bytes(*word))
            .collect();
        #[expect(
            unsafe_code,
            reason = "ID3D12GraphicsCommandList::ResourceBarrier, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12GraphicsCommandList::ResourceBarrier` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self
                .object
                .entry_points()
                .graphics_command_list_resource_barrier)(
                self.object.raw(),
                num_barriers,
                barriers_c.as_ptr().cast::<u8>(),
            )
        };
        let () = returned;
    }
    fn set_descriptor_heaps(
        &self,
        descriptor_heaps: &[Option<&<Self::Api as direct3d_12::Direct3D12>::DescriptorHeap>],
    ) {
        let Ok(num_descriptor_heaps) = u32::try_from(descriptor_heaps.len()) else {
            return;
        };
        let mut descriptor_heaps_raw: Vec<Raw> = Vec::with_capacity(descriptor_heaps.len());
        for held in descriptor_heaps {
            descriptor_heaps_raw.push(match held {
                None => null_mut(),
                Some(held) => {
                    if !crate::heaps::same_owner(
                        held.device.as_ref().map(|device| device.raw()),
                        self.device.as_ref().map(|device| device.raw()),
                    ) {
                        return;
                    }
                    held.raw()
                }
            });
        }
        #[expect(
            unsafe_code,
            reason = "ID3D12GraphicsCommandList::SetDescriptorHeaps, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12GraphicsCommandList::SetDescriptorHeaps` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self
                .object
                .entry_points()
                .graphics_command_list_set_descriptor_heaps)(
                self.object.raw(),
                num_descriptor_heaps,
                descriptor_heaps_raw.as_ptr(),
            )
        };
        let () = returned;
    }
    fn set_compute_root_signature(
        &self,
        root_signature: Option<&<Self::Api as direct3d_12::Direct3D12>::RootSignature>,
    ) {
        let root_signature_raw: Raw = match root_signature {
            None => null_mut(),
            Some(held) => {
                if !crate::heaps::same_owner(
                    held.device.as_ref().map(|device| device.raw()),
                    self.device.as_ref().map(|device| device.raw()),
                ) {
                    return;
                }
                held.raw()
            }
        };
        #[expect(
            unsafe_code,
            reason = "ID3D12GraphicsCommandList::SetComputeRootSignature, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12GraphicsCommandList::SetComputeRootSignature` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self
                .object
                .entry_points()
                .graphics_command_list_set_compute_root_signature)(
                self.object.raw(),
                root_signature_raw,
            )
        };
        let () = returned;
    }
    fn set_graphics_root_signature(
        &self,
        root_signature: Option<&<Self::Api as direct3d_12::Direct3D12>::RootSignature>,
    ) {
        let root_signature_raw: Raw = match root_signature {
            None => null_mut(),
            Some(held) => {
                if !crate::heaps::same_owner(
                    held.device.as_ref().map(|device| device.raw()),
                    self.device.as_ref().map(|device| device.raw()),
                ) {
                    return;
                }
                held.raw()
            }
        };
        #[expect(
            unsafe_code,
            reason = "ID3D12GraphicsCommandList::SetGraphicsRootSignature, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12GraphicsCommandList::SetGraphicsRootSignature` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self
                .object
                .entry_points()
                .graphics_command_list_set_graphics_root_signature)(
                self.object.raw(),
                root_signature_raw,
            )
        };
        let () = returned;
    }
    fn set_graphics_root_descriptor_table(
        &self,
        root_parameter_index: u32,
        base_descriptor: direct3d_12::Descriptor<'_, Self::Api>,
    ) {
        let Some(base_descriptor_address) = crate::heaps::system_gpu_descriptor(
            base_descriptor.heap.descriptors.as_deref(),
            base_descriptor
                .heap
                .device
                .as_ref()
                .map(|device| device.raw()),
            self.device.as_ref().map(|device| device.raw()),
            base_descriptor.index,
        ) else {
            return;
        };
        #[expect(
            unsafe_code,
            reason = "ID3D12GraphicsCommandList::SetGraphicsRootDescriptorTable, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12GraphicsCommandList::SetGraphicsRootDescriptorTable` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self
                .object
                .entry_points()
                .graphics_command_list_set_graphics_root_descriptor_table)(
                self.object.raw(),
                root_parameter_index,
                base_descriptor_address,
            )
        };
        let () = returned;
    }
    fn set_compute_root_constant_buffer_view(
        &self,
        root_parameter_index: u32,
        buffer_location: direct3d_12::GpuAddress<'_, Self::Api>,
    ) {
        let Some(buffer_location_address) = crate::buffers::system_buffer_address(
            buffer_location.resource.buffer.as_deref(),
            buffer_location
                .resource
                .device
                .as_ref()
                .map(|device| device.raw()),
            self.device.as_ref().map(|device| device.raw()),
            buffer_location.offset,
            1_u64,
        ) else {
            return;
        };
        #[expect(
            unsafe_code,
            reason = "ID3D12GraphicsCommandList::SetComputeRootConstantBufferView, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12GraphicsCommandList::SetComputeRootConstantBufferView` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self
                .object
                .entry_points()
                .graphics_command_list_set_compute_root_constant_buffer_view)(
                self.object.raw(),
                root_parameter_index,
                buffer_location_address,
            )
        };
        let () = returned;
    }
    fn set_graphics_root_constant_buffer_view(
        &self,
        root_parameter_index: u32,
        buffer_location: direct3d_12::GpuAddress<'_, Self::Api>,
    ) {
        let Some(buffer_location_address) = crate::buffers::system_buffer_address(
            buffer_location.resource.buffer.as_deref(),
            buffer_location
                .resource
                .device
                .as_ref()
                .map(|device| device.raw()),
            self.device.as_ref().map(|device| device.raw()),
            buffer_location.offset,
            1_u64,
        ) else {
            return;
        };
        #[expect(
            unsafe_code,
            reason = "ID3D12GraphicsCommandList::SetGraphicsRootConstantBufferView, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12GraphicsCommandList::SetGraphicsRootConstantBufferView` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self
                .object
                .entry_points()
                .graphics_command_list_set_graphics_root_constant_buffer_view)(
                self.object.raw(),
                root_parameter_index,
                buffer_location_address,
            )
        };
        let () = returned;
    }
    fn set_compute_root_unordered_access_view(
        &self,
        root_parameter_index: u32,
        buffer_location: direct3d_12::GpuAddress<'_, Self::Api>,
    ) {
        let Some(buffer_location_address) = crate::buffers::system_buffer_address(
            buffer_location.resource.buffer.as_deref(),
            buffer_location
                .resource
                .device
                .as_ref()
                .map(|device| device.raw()),
            self.device.as_ref().map(|device| device.raw()),
            buffer_location.offset,
            1_u64,
        ) else {
            return;
        };
        #[expect(
            unsafe_code,
            reason = "ID3D12GraphicsCommandList::SetComputeRootUnorderedAccessView, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12GraphicsCommandList::SetComputeRootUnorderedAccessView` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self
                .object
                .entry_points()
                .graphics_command_list_set_compute_root_unordered_access_view)(
                self.object.raw(),
                root_parameter_index,
                buffer_location_address,
            )
        };
        let () = returned;
    }
    fn ia_set_index_buffer(
        &self,
        view: Option<
            &direct3d_12::structures::IndexBufferView<direct3d_12::GpuAddress<'_, Self::Api>>,
        >,
    ) {
        let view: Option<direct3d_12::structures::IndexBufferView<u64>> = match view {
            None => None,
            Some(value) => {
                let Some(converted) = (crate::buffers::system_buffer_address(
                    value.buffer_location.resource.buffer.as_deref(),
                    value
                        .buffer_location
                        .resource
                        .device
                        .as_ref()
                        .map(|device| device.raw()),
                    self.device.as_ref().map(|device| device.raw()),
                    value.buffer_location.offset,
                    u64::from(value.size_in_bytes),
                ))
                .map(|a0| direct3d_12::structures::IndexBufferView::<u64> {
                    buffer_location: a0,
                    size_in_bytes: value.size_in_bytes,
                    format: value.format,
                }) else {
                    return;
                };
                Some(converted)
            }
        };
        let view = view.as_ref();
        let view_bytes = view.map(|value| {
            let mut bytes = Aligned::<
                { size_of::<WindowsWin32GraphicsDirect3d12D3d12IndexBufferViewLayout>() },
            >::default();
            encode_windows_win32_graphics_direct_3d12_d_3d12_index_buffer_view(value, &mut bytes.0);
            bytes
        });
        #[expect(
            unsafe_code,
            reason = "ID3D12GraphicsCommandList::IASetIndexBuffer, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12GraphicsCommandList::IASetIndexBuffer` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self
                .object
                .entry_points()
                .graphics_command_list_ia_set_index_buffer)(
                self.object.raw(),
                view_bytes.as_ref().map_or(null(), |bytes| bytes.0.as_ptr()),
            )
        };
        let () = returned;
    }
    fn ia_set_vertex_buffers(
        &self,
        start_slot: u32,
        views: &[direct3d_12::structures::VertexBufferView<
            direct3d_12::GpuAddress<'_, Self::Api>,
        >],
    ) {
        let Ok(num_views) = u32::try_from(views.len()) else {
            return;
        };
        let Some(views_converted) = views
            .iter()
            .map(|value| {
                (crate::buffers::system_buffer_address(
                    value.buffer_location.resource.buffer.as_deref(),
                    value
                        .buffer_location
                        .resource
                        .device
                        .as_ref()
                        .map(|device| device.raw()),
                    self.device.as_ref().map(|device| device.raw()),
                    value.buffer_location.offset,
                    u64::from(value.size_in_bytes),
                ))
                .map(|a0| direct3d_12::structures::VertexBufferView::<u64> {
                    buffer_location: a0,
                    size_in_bytes: value.size_in_bytes,
                    stride_in_bytes: value.stride_in_bytes,
                })
            })
            .collect::<Option<Vec<_>>>()
        else {
            return;
        };
        let Some(views_length) = views_converted.len().checked_mul(size_of::<
            WindowsWin32GraphicsDirect3d12D3d12VertexBufferViewLayout,
        >()) else {
            return;
        };
        let mut views_bytes = vec![u8::MIN; views_length.next_multiple_of(size_of::<u64>())];
        for (value, bytes) in views_converted.iter().zip(views_bytes.as_chunks_mut::<{ size_of::<WindowsWin32GraphicsDirect3d12D3d12VertexBufferViewLayout>() }>().0.iter_mut()) { encode_windows_win32_graphics_direct_3d12_d_3d12_vertex_buffer_view(value, bytes); }
        let views_c: Vec<u64> = views_bytes
            .as_chunks::<{ size_of::<u64>() }>()
            .0
            .iter()
            .map(|word| u64::from_ne_bytes(*word))
            .collect();
        #[expect(
            unsafe_code,
            reason = "ID3D12GraphicsCommandList::IASetVertexBuffers, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12GraphicsCommandList::IASetVertexBuffers` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self
                .object
                .entry_points()
                .graphics_command_list_ia_set_vertex_buffers)(
                self.object.raw(),
                start_slot,
                num_views,
                if views_c.is_empty() {
                    null()
                } else {
                    views_c.as_ptr().cast::<u8>()
                },
            )
        };
        let () = returned;
    }
    fn so_set_targets(
        &self,
        start_slot: u32,
        views: &[direct3d_12::structures::StreamOutputBufferView<
            Option<direct3d_12::GpuAddress<'_, Self::Api>>,
        >],
    ) {
        let Ok(num_views) = u32::try_from(views.len()) else {
            return;
        };
        let Some(views_converted) = views
            .iter()
            .map(|value| {
                match (
                    if value.size_in_bytes == 0 {
                        Some(0)
                    } else {
                        value.buffer_location.as_ref().and_then(|address| {
                            crate::buffers::system_buffer_address(
                                address.resource.buffer.as_deref(),
                                address.resource.device.as_ref().map(|device| device.raw()),
                                self.device.as_ref().map(|device| device.raw()),
                                address.offset,
                                value.size_in_bytes,
                            )
                        })
                    },
                    if value.size_in_bytes == 0 {
                        Some(0)
                    } else {
                        value
                            .buffer_filled_size_location
                            .as_ref()
                            .and_then(|address| {
                                crate::buffers::system_buffer_address(
                                    address.resource.buffer.as_deref(),
                                    address.resource.device.as_ref().map(|device| device.raw()),
                                    self.device.as_ref().map(|device| device.raw()),
                                    address.offset,
                                    4_u64,
                                )
                            })
                    },
                ) {
                    (Some(a0), Some(a1)) => {
                        Some(direct3d_12::structures::StreamOutputBufferView::<u64> {
                            buffer_location: a0,
                            size_in_bytes: value.size_in_bytes,
                            buffer_filled_size_location: a1,
                        })
                    }
                    _ => None,
                }
            })
            .collect::<Option<Vec<_>>>()
        else {
            return;
        };
        let Some(views_length) = views_converted.len().checked_mul(size_of::<
            WindowsWin32GraphicsDirect3d12D3d12StreamOutputBufferViewLayout,
        >()) else {
            return;
        };
        let mut views_bytes = vec![u8::MIN; views_length.next_multiple_of(size_of::<u64>())];
        for (value, bytes) in views_converted.iter().zip(views_bytes.as_chunks_mut::<{ size_of::<WindowsWin32GraphicsDirect3d12D3d12StreamOutputBufferViewLayout>() }>().0.iter_mut()) { encode_windows_win32_graphics_direct_3d12_d_3d12_stream_output_buffer_view(value, bytes); }
        let views_c: Vec<u64> = views_bytes
            .as_chunks::<{ size_of::<u64>() }>()
            .0
            .iter()
            .map(|word| u64::from_ne_bytes(*word))
            .collect();
        #[expect(
            unsafe_code,
            reason = "ID3D12GraphicsCommandList::SOSetTargets, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12GraphicsCommandList::SOSetTargets` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self
                .object
                .entry_points()
                .graphics_command_list_so_set_targets)(
                self.object.raw(),
                start_slot,
                num_views,
                if views_c.is_empty() {
                    null()
                } else {
                    views_c.as_ptr().cast::<u8>()
                },
            )
        };
        let () = returned;
    }
    fn om_set_render_targets(
        &self,
        render_target_descriptors: &[direct3d_12::Descriptor<'_, Self::Api>],
        depth_stencil_descriptor: Option<direct3d_12::Descriptor<'_, Self::Api>>,
    ) {
        let Ok(num_render_target_descriptors) = u32::try_from(render_target_descriptors.len())
        else {
            return;
        };
        if u32::try_from(render_target_descriptors.len()).is_ok_and(|length| {
            length > direct3d_12::constants::D3D12_SIMULTANEOUS_RENDER_TARGET_COUNT
        }) {
            return;
        }
        let mut render_target_descriptors_c: Vec<usize> = Vec::new();
        for descriptor in render_target_descriptors {
            let Some(address) = crate::heaps::system_descriptor(
                descriptor.heap.descriptors.as_deref(),
                descriptor.heap.device.as_ref().map(|device| device.raw()),
                self.device.as_ref().map(|device| device.raw()),
                direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_RTV.0,
                descriptor.index,
            ) else {
                return;
            };
            render_target_descriptors_c.push(address);
        }
        let depth_stencil_descriptor_address: Option<usize> = match &depth_stencil_descriptor {
            None => None,
            Some(descriptor) => {
                let Some(address) = crate::heaps::system_descriptor(
                    descriptor.heap.descriptors.as_deref(),
                    descriptor.heap.device.as_ref().map(|device| device.raw()),
                    self.device.as_ref().map(|device| device.raw()),
                    direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_DSV.0,
                    descriptor.index,
                ) else {
                    return;
                };
                Some(address)
            }
        };
        let depth_stencil_descriptor_bytes = depth_stencil_descriptor_address.map(|address| {
            let mut bytes = Aligned::<{ size_of::<usize>() }>::default();
            put_usize(&mut bytes.0, usize::MIN, address);
            bytes
        });
        #[expect(
            unsafe_code,
            reason = "ID3D12GraphicsCommandList::OMSetRenderTargets, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12GraphicsCommandList::OMSetRenderTargets` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self
                .object
                .entry_points()
                .graphics_command_list_om_set_render_targets)(
                self.object.raw(),
                num_render_target_descriptors,
                if render_target_descriptors_c.is_empty() {
                    null()
                } else {
                    render_target_descriptors_c.as_ptr().cast::<u8>()
                },
                i32::from(false),
                depth_stencil_descriptor_bytes
                    .as_ref()
                    .map_or(null(), |bytes| bytes.0.as_ptr()),
            )
        };
        let () = returned;
    }
    fn clear_render_target_view(
        &self,
        render_target_view: direct3d_12::Descriptor<'_, Self::Api>,
        color_rgba: &[f32; direct3d_12::constants::GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW_COLOR_RGBA_LENGTH],
        rects: &[component_object_model::structures::Rect],
    ) {
        let Some(render_target_view_address) = crate::heaps::system_descriptor(
            render_target_view.heap.descriptors.as_deref(),
            render_target_view
                .heap
                .device
                .as_ref()
                .map(|device| device.raw()),
            self.device.as_ref().map(|device| device.raw()),
            direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_RTV.0,
            render_target_view.index,
        ) else {
            return;
        };
        let Ok(render_target_view_address) = u64::try_from(render_target_view_address) else {
            return;
        };
        let mut color_rgba_bytes = Aligned::<16>::default();
        for (value, bytes) in color_rgba.iter().zip(
            color_rgba_bytes
                .0
                .as_chunks_mut::<{ size_of::<f32>() }>()
                .0
                .iter_mut(),
        ) {
            put_f32(bytes, usize::MIN, *value);
        }
        let Ok(num_rects) = u32::try_from(rects.len()) else {
            return;
        };
        let Some(rects_length) = rects
            .len()
            .checked_mul(size_of::<WindowsWin32FoundationRectLayout>())
        else {
            return;
        };
        let mut rects_bytes = vec![u8::MIN; rects_length.next_multiple_of(size_of::<u64>())];
        for (value, bytes) in rects.iter().zip(
            rects_bytes
                .as_chunks_mut::<{ size_of::<WindowsWin32FoundationRectLayout>() }>()
                .0
                .iter_mut(),
        ) {
            encode_windows_win32_foundation_rect(value, bytes);
        }
        let rects_c: Vec<u64> = rects_bytes
            .as_chunks::<{ size_of::<u64>() }>()
            .0
            .iter()
            .map(|word| u64::from_ne_bytes(*word))
            .collect();
        #[expect(
            unsafe_code,
            reason = "ID3D12GraphicsCommandList::ClearRenderTargetView, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12GraphicsCommandList::ClearRenderTargetView` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self
                .object
                .entry_points()
                .graphics_command_list_clear_render_target_view)(
                self.object.raw(),
                render_target_view_address,
                color_rgba_bytes.0.as_ptr(),
                num_rects,
                if rects_c.is_empty() {
                    null()
                } else {
                    rects_c.as_ptr().cast::<u8>()
                },
            )
        };
        let () = returned;
    }
    fn begin_query(
        &self,
        query_heap: &<Self::Api as direct3d_12::Direct3D12>::QueryHeap,
        type_: direct3d_12::enumerations::QueryType,
        index: u32,
    ) {
        let query_heap_raw: Raw = {
            let held = query_heap;
            {
                if !crate::heaps::same_owner(
                    held.device.as_ref().map(|device| device.raw()),
                    self.device.as_ref().map(|device| device.raw()),
                ) {
                    return;
                }
                held.raw()
            }
        };
        #[expect(
            unsafe_code,
            reason = "ID3D12GraphicsCommandList::BeginQuery, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12GraphicsCommandList::BeginQuery` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self.object.entry_points().graphics_command_list_begin_query)(
                self.object.raw(),
                query_heap_raw,
                type_.0,
                index,
            )
        };
        let () = returned;
    }
    fn end_query(
        &self,
        query_heap: &<Self::Api as direct3d_12::Direct3D12>::QueryHeap,
        type_: direct3d_12::enumerations::QueryType,
        index: u32,
    ) {
        let query_heap_raw: Raw = {
            let held = query_heap;
            {
                if !crate::heaps::same_owner(
                    held.device.as_ref().map(|device| device.raw()),
                    self.device.as_ref().map(|device| device.raw()),
                ) {
                    return;
                }
                held.raw()
            }
        };
        #[expect(
            unsafe_code,
            reason = "ID3D12GraphicsCommandList::EndQuery, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12GraphicsCommandList::EndQuery` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self.object.entry_points().graphics_command_list_end_query)(
                self.object.raw(),
                query_heap_raw,
                type_.0,
                index,
            )
        };
        let () = returned;
    }
    fn resolve_query_data(
        &self,
        query_heap: &<Self::Api as direct3d_12::Direct3D12>::QueryHeap,
        type_: direct3d_12::enumerations::QueryType,
        start_index: u32,
        num_queries: u32,
        destination_buffer: &<Self::Api as direct3d_12::Direct3D12>::Resource,
        aligned_destination_buffer_offset: u64,
    ) {
        let query_heap_raw: Raw = {
            let held = query_heap;
            {
                if !crate::heaps::same_owner(
                    held.device.as_ref().map(|device| device.raw()),
                    self.device.as_ref().map(|device| device.raw()),
                ) {
                    return;
                }
                held.raw()
            }
        };
        let destination_buffer_raw: Raw = {
            let held = destination_buffer;
            {
                if !crate::heaps::same_owner(
                    held.device.as_ref().map(|device| device.raw()),
                    self.device.as_ref().map(|device| device.raw()),
                ) {
                    return;
                }
                held.raw()
            }
        };
        #[expect(
            unsafe_code,
            reason = "ID3D12GraphicsCommandList::ResolveQueryData, called out"
        )]
        // SAFETY: a live object whose table holds `ID3D12GraphicsCommandList::ResolveQueryData` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self
                .object
                .entry_points()
                .graphics_command_list_resolve_query_data)(
                self.object.raw(),
                query_heap_raw,
                type_.0,
                start_index,
                num_queries,
                destination_buffer_raw,
                aligned_destination_buffer_offset,
            )
        };
        let () = returned;
    }
}

impl<A: System> direct3d_12::CommandList for SystemGraphicsCommandList<A> {}

impl<A: System> direct3d_12::DeviceChild for SystemGraphicsCommandList<A> {}

impl<A: System> direct3d_12::Object for SystemGraphicsCommandList<A> {
    type Api = A;
}

impl<A: System> direct3d_12::PipelineState for SystemPipelineState<A> {}

impl<A: System> direct3d_12::Pageable for SystemPipelineState<A> {}

impl<A: System> direct3d_12::DeviceChild for SystemPipelineState<A> {}

impl<A: System> direct3d_12::Object for SystemPipelineState<A> {
    type Api = A;
}

impl<A: System> direct3d_12::QueryHeap for SystemQueryHeap<A> {}

impl<A: System> direct3d_12::Pageable for SystemQueryHeap<A> {}

impl<A: System> direct3d_12::DeviceChild for SystemQueryHeap<A> {}

impl<A: System> direct3d_12::Object for SystemQueryHeap<A> {
    type Api = A;
}

impl<A: System> direct3d_12::Resource for SystemResource<A> {
    fn map(
        &self,
        subresource: u32,
        read_range: Option<&direct3d_12::structures::Range>,
    ) -> Result<
        <Self::Api as direct3d_12::Direct3D12>::Mapped,
        component_object_model::structures::HResult,
    > {
        let read_range_bytes = read_range.map(|value| {
            let mut bytes = Aligned::<
                { size_of::<WindowsWin32GraphicsDirect3d12D3d12RangeLayout>() },
            >::default();
            encode_windows_win32_graphics_direct_3d12_d_3d12_range(value, &mut bytes.0);
            bytes
        });
        let Some(mapped_length) = crate::mapped::mapped_length(self.buffer.as_deref(), subresource)
        else {
            return Err(E_INVALIDARG);
        };
        let mut data: usize = 0;
        #[expect(unsafe_code, reason = "ID3D12Resource::Map, called out")]
        // SAFETY: a live object whose table holds `ID3D12Resource::Map` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self.object.entry_points().resource_map)(
                self.object.raw(),
                subresource,
                read_range_bytes
                    .as_ref()
                    .map_or(null(), |bytes| bytes.0.as_ptr()),
                (&raw mut data).cast::<u8>(),
            )
        };
        succeeded(returned)?;
        let fresh = if data == 0 {
            None
        } else {
            #[expect(
                unsafe_code,
                reason = "ID3D12Resource::Map: ppData, memory the system lends until its Unmap"
            )]
            // SAFETY: the Mapped line (src/api.rs): after a success the system lends the buffer's data, `mapped_length` bytes (its width, recorded at its making), at `data` until its Unmap of this subresource ends the last Map; this glue records the view only now, after the system's Map, and revokes it before the system's Unmap of the last Map through it (crate::mapped), so the system's count is never below the glue's; the view holds the resource.
            Some(unsafe { ForeignLent::new(data, mapped_length, vec![Box::new(self.clone())]) })
        };
        let (view, unused) = match fresh {
            Some(fresh) => crate::mapped::VIEWS.shared(self.object.raw().addr(), data, fresh),
            None => (None, None),
        };
        drop(unused);
        let Some(data) = view else {
            #[expect(
                unsafe_code,
                reason = "ID3D12Resource::Map: the system's Unmap of memory no view holds, a Map this glue refuses"
            )]
            // SAFETY: a live object whose table holds `resource_unmap` where the metadata orders it; no view holds the memory of this Map (it lent none, or another address than the view's), and a null range is the header's "the CPU might have modified any data".
            unsafe {
                (self.object.entry_points().resource_unmap)(self.object.raw(), subresource, null())
            };
            return Err(E_FAIL);
        };
        Ok(data)
    }
    fn unmap(&self, subresource: u32, written_range: Option<&direct3d_12::structures::Range>) {
        // The Mapped line (src/api.rs): an Unmap passes only after a Map of this subresource through this glue; the last
        // one's view is revoked before the system's Unmap (crate::mapped).
        let Some(last) = crate::mapped::lent_key(self.object.raw().addr(), subresource)
            .and_then(|key| crate::mapped::VIEWS.ended(key))
        else {
            return;
        };
        if let Some(view) = last {
            view.revoke(crate::KEY);
        }
        let written_range_bytes = written_range.map(|value| {
            let mut bytes = Aligned::<
                { size_of::<WindowsWin32GraphicsDirect3d12D3d12RangeLayout>() },
            >::default();
            encode_windows_win32_graphics_direct_3d12_d_3d12_range(value, &mut bytes.0);
            bytes
        });
        #[expect(unsafe_code, reason = "ID3D12Resource::Unmap, called out")]
        // SAFETY: a live object whose table holds `ID3D12Resource::Unmap` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self.object.entry_points().resource_unmap)(
                self.object.raw(),
                subresource,
                written_range_bytes
                    .as_ref()
                    .map_or(null(), |bytes| bytes.0.as_ptr()),
            )
        };
        let () = returned;
    }
    fn get_desc(&self) -> direct3d_12::structures::ResourceDesc {
        let mut ret_val = Aligned::<
            { size_of::<WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout>() },
        >::default();
        #[expect(unsafe_code, reason = "ID3D12Resource::GetDesc, called out")]
        // SAFETY: a live object whose table holds `ID3D12Resource::GetDesc` where the metadata orders it; every pointer passed is ours for the call.
        let returned = unsafe {
            (self.object.entry_points().resource_get_desc)(
                self.object.raw(),
                ret_val.0.as_mut_ptr(),
            )
        };
        let ret_val = decode_windows_win32_graphics_direct_3d12_d_3d12_resource_desc(&ret_val.0);
        let _ = returned;
        ret_val
    }
}

impl<A: System> direct3d_12::Pageable for SystemResource<A> {}

impl<A: System> direct3d_12::DeviceChild for SystemResource<A> {}

impl<A: System> direct3d_12::Object for SystemResource<A> {
    type Api = A;
}

impl<A: System> direct3d_12::RootSignature for SystemRootSignature<A> {}

impl<A: System> direct3d_12::DeviceChild for SystemRootSignature<A> {}

impl<A: System> direct3d_12::Object for SystemRootSignature<A> {
    type Api = A;
}

/// The C side's library, as an implementation of the API's top-level trait and of those it extends.
pub struct SystemDirect3D12 {
    library: Library,
}

impl SystemDirect3D12 {
    /// Returns the API over the C side's library.
    ///
    /// # Safety
    /// Each entry is the library's own export of that name, which takes the parameters its metadata gives.
    #[expect(
        unsafe_code,
        reason = "the promise that each entry is the library's export"
    )]
    pub unsafe fn new(library: Library) -> SystemDirect3D12 {
        SystemDirect3D12 { library }
    }
}

impl direct3d_12::Direct3D12 for SystemDirect3D12 {
    type CommandAllocator = SystemCommandAllocator<Self>;
    type CommandQueue = SystemCommandQueue<Self>;
    type DescriptorHeap = SystemDescriptorHeap<Self>;
    type Device = SystemDevice<Self>;
    type Fence = SystemFence<Self>;
    type GraphicsCommandList = SystemGraphicsCommandList<Self>;
    type PipelineState = SystemPipelineState<Self>;
    type QueryHeap = SystemQueryHeap<Self>;
    type Resource = SystemResource<Self>;
    type RootSignature = SystemRootSignature<Self>;
    type Mapped = ForeignLent;

    fn create_device(
        &self,
        adapter: Option<direct3d_12::UnknownRef<'_, Self>>,
        minimum_feature_level: direct3d_common::enumerations::FeatureLevel,
        riid: &component_object_model::structures::Guid,
    ) -> Result<direct3d_12::UnknownObject<Self>, component_object_model::structures::HResult> {
        let adapter_raw: Raw = match adapter {
            Some(direct3d_12::UnknownRef::CommandAllocator(object)) => object.raw(),
            Some(direct3d_12::UnknownRef::CommandQueue(object)) => object.raw(),
            Some(direct3d_12::UnknownRef::DescriptorHeap(object)) => object.raw(),
            Some(direct3d_12::UnknownRef::Device(object)) => object.raw(),
            Some(direct3d_12::UnknownRef::Fence(object)) => object.raw(),
            Some(direct3d_12::UnknownRef::GraphicsCommandList(object)) => object.raw(),
            Some(direct3d_12::UnknownRef::PipelineState(object)) => object.raw(),
            Some(direct3d_12::UnknownRef::QueryHeap(object)) => object.raw(),
            Some(direct3d_12::UnknownRef::Resource(object)) => object.raw(),
            Some(direct3d_12::UnknownRef::RootSignature(object)) => object.raw(),
            Some(direct3d_12::UnknownRef::Unknown(foreign)) => {
                match foreign.object().downcast_ref::<ForeignUnknown>() {
                    Some(held) => held.raw(),
                    None => {
                        return Err(E_INVALIDARG);
                    }
                }
            }
            None => null_mut(),
        };
        let mut riid_bytes = Aligned::<{ size_of::<GuidLayout>() }>::default();
        encode_guid(riid, &mut riid_bytes.0);
        let mut device: Raw = null_mut();
        #[expect(
            unsafe_code,
            reason = "D3D12CreateDevice, the library's export, called out"
        )]
        // SAFETY: the library's export `D3D12CreateDevice`, as `new`'s caller promised; every pointer passed is ours for the call.
        let returned = unsafe {
            (self.library.d_3d12_create_device)(
                adapter_raw,
                minimum_feature_level.0,
                riid_bytes.0.as_ptr(),
                &raw mut device,
            )
        };
        succeeded(returned)?;
        #[expect(unsafe_code, reason = "D3D12CreateDevice: ppDevice, Out and ComOutPtr")]
        // SAFETY: the metadata's `ppDevice` is `Out` and `ComOutPtr`: after a success, null or one reference to an object of the interface `riid` names.
        let Some(device) = (unsafe { unknown_object_of::<Self>(riid, device) }) else {
            return Err(E_FAIL);
        };
        Ok(device)
    }
}

impl System for SystemDirect3D12 {}

impl direct3d_common::Direct3DCommon for SystemDirect3D12 {
    type Blob = direct3d_common_direct::SystemBlob<Self>;
    type DestructionNotifier = direct3d_common_direct::SystemDestructionNotifier<Self>;
}

impl direct3d_common_direct::System for SystemDirect3D12 {}
