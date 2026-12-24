//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! `exports`: "A module of a type already served is not replaced". The modules served are one table for the whole
//! program, so this test is a binary of its own: no other test serves a module of the type before it does.

#[cfg(test)]
mod modules_tests {
    use wcontainers_component_object_model::structures::HResult;
    use wcontainers_component_object_model_direct::Raw;
    use wcontainers_direct3d_11_direct::{Library, SystemDirect3D11, exports};

    /// What every export of the first module served answers: a failure no glue makes of its own.
    const FIRST: HResult = HResult(i32::MIN + 1);
    /// What every export of a second module of the same type answers.
    const SECOND: HResult = HResult(i32::MIN + 2);
    /// How many zeroed elements stand behind a pointer the test passes: more than any one parameter reads.
    const ROOM: usize = 4096;

    /// `D3D11CreateDevice` of the first module's library: answers `FIRST`, touching nothing.
    extern "system" fn first_d_3d11_create_device(
        _adapter: Raw,
        _driver_type: i32,
        _software: usize,
        _flags: u32,
        _feature_levels: *const u8,
        _feature_levels_: u32,
        _sdk_version: u32,
        _device: *mut Raw,
        _feature_level: *mut u8,
        _immediate_context: *mut Raw,
    ) -> i32 {
        FIRST.0
    }

    /// `D3D11CreateDeviceAndSwapChain` of the first module's library: answers `FIRST`, touching nothing.
    extern "system" fn first_d_3d11_create_device_and_swap_chain(
        _adapter: Raw,
        _driver_type: i32,
        _software: usize,
        _flags: u32,
        _feature_levels: *const u8,
        _feature_levels_: u32,
        _sdk_version: u32,
        _swap_chain_desc: *const u8,
        _swap_chain: *mut Raw,
        _device: *mut Raw,
        _feature_level: *mut u8,
        _immediate_context: *mut Raw,
    ) -> i32 {
        FIRST.0
    }

    /// `D3D11CreateDevice` of the second module's library: answers `SECOND`, touching nothing.
    extern "system" fn second_d_3d11_create_device(
        _adapter: Raw,
        _driver_type: i32,
        _software: usize,
        _flags: u32,
        _feature_levels: *const u8,
        _feature_levels_: u32,
        _sdk_version: u32,
        _device: *mut Raw,
        _feature_level: *mut u8,
        _immediate_context: *mut Raw,
    ) -> i32 {
        SECOND.0
    }

    /// `D3D11CreateDeviceAndSwapChain` of the second module's library: answers `SECOND`, touching nothing.
    extern "system" fn second_d_3d11_create_device_and_swap_chain(
        _adapter: Raw,
        _driver_type: i32,
        _software: usize,
        _flags: u32,
        _feature_levels: *const u8,
        _feature_levels_: u32,
        _sdk_version: u32,
        _swap_chain_desc: *const u8,
        _swap_chain: *mut Raw,
        _device: *mut Raw,
        _feature_level: *mut u8,
        _immediate_context: *mut Raw,
    ) -> i32 {
        SECOND.0
    }

    /// `exports`: "A module of a type already served is not replaced": with a second module of the type served after
    /// the first, every export of either library still reaches the first, which answers `FIRST`.
    #[test]
    fn a_module_of_a_type_already_served_is_not_replaced() {
        #[expect(
            unsafe_code,
            reason = "the test's functions standing for the library's exports"
        )]
        // SAFETY: each entry is a function of ours of the parameters the metadata gives, which touches none of them.
        let first = unsafe {
            SystemDirect3D11::new(Library {
                d_3d11_create_device: first_d_3d11_create_device,
                d_3d11_create_device_and_swap_chain: first_d_3d11_create_device_and_swap_chain,
            })
        };
        #[expect(
            unsafe_code,
            reason = "the test's functions standing for the library's exports"
        )]
        // SAFETY: each entry is a function of ours of the parameters the metadata gives, which touches none of them.
        let second = unsafe {
            SystemDirect3D11::new(Library {
                d_3d11_create_device: second_d_3d11_create_device,
                d_3d11_create_device_and_swap_chain: second_d_3d11_create_device_and_swap_chain,
            })
        };
        let libraries = [exports(first), exports(second)];
        let mut answers = Vec::new();
        let mut wanted = Vec::new();
        for library in libraries {
            {
                let mut place_7 = [<Raw>::default(); ROOM];
                let mut place_8 = [<u8>::default(); ROOM];
                let mut place_9 = [<Raw>::default(); ROOM];
                #[expect(
                    unsafe_code,
                    reason = "our own serving glue's exports: `D3D11CreateDevice`"
                )]
                // SAFETY: the serving glue's own export, given the metadata's parameters: null for an interface, else zeroed memory of ours
                // that outlives the call.
                let answer = unsafe {
                    (library.d_3d11_create_device)(
                        core::ptr::null_mut(),
                        Default::default(),
                        Default::default(),
                        Default::default(),
                        core::ptr::null(),
                        Default::default(),
                        Default::default(),
                        place_7.as_mut_ptr(),
                        place_8.as_mut_ptr(),
                        place_9.as_mut_ptr(),
                    )
                };
                answers.push((wcontainers_direct3d_11::names::D3D11_CREATE_DEVICE, answer));
                wanted.push((wcontainers_direct3d_11::names::D3D11_CREATE_DEVICE, FIRST.0));
            }
            {
                let mut place_8 = [<Raw>::default(); ROOM];
                let mut place_9 = [<Raw>::default(); ROOM];
                let mut place_10 = [<u8>::default(); ROOM];
                let mut place_11 = [<Raw>::default(); ROOM];
                #[expect(
                    unsafe_code,
                    reason = "our own serving glue's exports: `D3D11CreateDeviceAndSwapChain`"
                )]
                // SAFETY: the serving glue's own export, given the metadata's parameters: null for an interface, else zeroed memory of ours
                // that outlives the call.
                let answer = unsafe {
                    (library.d_3d11_create_device_and_swap_chain)(
                        core::ptr::null_mut(),
                        Default::default(),
                        Default::default(),
                        Default::default(),
                        core::ptr::null(),
                        Default::default(),
                        Default::default(),
                        core::ptr::null(),
                        place_8.as_mut_ptr(),
                        place_9.as_mut_ptr(),
                        place_10.as_mut_ptr(),
                        place_11.as_mut_ptr(),
                    )
                };
                answers.push((
                    wcontainers_direct3d_11::names::D3D11_CREATE_DEVICE_AND_SWAP_CHAIN,
                    answer,
                ));
                wanted.push((
                    wcontainers_direct3d_11::names::D3D11_CREATE_DEVICE_AND_SWAP_CHAIN,
                    FIRST.0,
                ));
            }
        }
        assert_eq!(
            answers, wanted,
            "every export reaches the first module served"
        );
    }
}
