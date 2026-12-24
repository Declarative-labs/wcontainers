//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! `exports`: "A module of a type already served is not replaced". The modules served are one table for the whole
//! program, so this test is a binary of its own: no other test serves a module of the type before it does.

#[cfg(test)]
mod modules_tests {
    use wcontainers_component_object_model::structures::HResult;
    use wcontainers_component_object_model_direct::Raw;
    use wcontainers_directx_graphics_infrastructure_direct::{
        Library, SystemDirectXGraphicsInfrastructure, exports,
    };

    /// What every export of the first module served answers: a failure no glue makes of its own.
    const FIRST: HResult = HResult(i32::MIN + 1);
    /// What every export of a second module of the same type answers.
    const SECOND: HResult = HResult(i32::MIN + 2);
    /// How many zeroed elements stand behind a pointer the test passes: more than any one parameter reads.
    const ROOM: usize = 4096;

    /// `CreateDXGIFactory` of the first module's library: answers `FIRST`, touching nothing.
    extern "system" fn first_create_dxgi_factory(_riid: *const u8, _factory: *mut Raw) -> i32 {
        FIRST.0
    }

    /// `CreateDXGIFactory1` of the first module's library: answers `FIRST`, touching nothing.
    extern "system" fn first_create_dxgi_factory1(_riid: *const u8, _factory: *mut Raw) -> i32 {
        FIRST.0
    }

    /// `CreateDXGIFactory2` of the first module's library: answers `FIRST`, touching nothing.
    extern "system" fn first_create_dxgi_factory2(
        _flags: u32,
        _riid: *const u8,
        _factory: *mut Raw,
    ) -> i32 {
        FIRST.0
    }

    /// `DXGIDeclareAdapterRemovalSupport` of the first module's library: answers `FIRST`, touching nothing.
    extern "system" fn first_dxgi_declare_adapter_removal_support() -> i32 {
        FIRST.0
    }

    /// `DXGIDisableVBlankVirtualization` of the first module's library: answers `FIRST`, touching nothing.
    extern "system" fn first_dxgi_disable_v_blank_virtualization() -> i32 {
        FIRST.0
    }

    /// `DXGIGetDebugInterface1` of the first module's library: answers `FIRST`, touching nothing.
    extern "system" fn first_dxgi_get_debug_interface1(
        _flags: u32,
        _riid: *const u8,
        _debug: *mut Raw,
    ) -> i32 {
        FIRST.0
    }

    /// `CreateDXGIFactory` of the second module's library: answers `SECOND`, touching nothing.
    extern "system" fn second_create_dxgi_factory(_riid: *const u8, _factory: *mut Raw) -> i32 {
        SECOND.0
    }

    /// `CreateDXGIFactory1` of the second module's library: answers `SECOND`, touching nothing.
    extern "system" fn second_create_dxgi_factory1(_riid: *const u8, _factory: *mut Raw) -> i32 {
        SECOND.0
    }

    /// `CreateDXGIFactory2` of the second module's library: answers `SECOND`, touching nothing.
    extern "system" fn second_create_dxgi_factory2(
        _flags: u32,
        _riid: *const u8,
        _factory: *mut Raw,
    ) -> i32 {
        SECOND.0
    }

    /// `DXGIDeclareAdapterRemovalSupport` of the second module's library: answers `SECOND`, touching nothing.
    extern "system" fn second_dxgi_declare_adapter_removal_support() -> i32 {
        SECOND.0
    }

    /// `DXGIDisableVBlankVirtualization` of the second module's library: answers `SECOND`, touching nothing.
    extern "system" fn second_dxgi_disable_v_blank_virtualization() -> i32 {
        SECOND.0
    }

    /// `DXGIGetDebugInterface1` of the second module's library: answers `SECOND`, touching nothing.
    extern "system" fn second_dxgi_get_debug_interface1(
        _flags: u32,
        _riid: *const u8,
        _debug: *mut Raw,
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
            SystemDirectXGraphicsInfrastructure::new(Library {
                create_dxgi_factory: first_create_dxgi_factory,
                create_dxgi_factory1: first_create_dxgi_factory1,
                create_dxgi_factory2: first_create_dxgi_factory2,
                dxgi_declare_adapter_removal_support: first_dxgi_declare_adapter_removal_support,
                dxgi_disable_v_blank_virtualization: first_dxgi_disable_v_blank_virtualization,
                dxgi_get_debug_interface1: first_dxgi_get_debug_interface1,
            })
        };
        #[expect(
            unsafe_code,
            reason = "the test's functions standing for the library's exports"
        )]
        // SAFETY: each entry is a function of ours of the parameters the metadata gives, which touches none of them.
        let second = unsafe {
            SystemDirectXGraphicsInfrastructure::new(Library {
                create_dxgi_factory: second_create_dxgi_factory,
                create_dxgi_factory1: second_create_dxgi_factory1,
                create_dxgi_factory2: second_create_dxgi_factory2,
                dxgi_declare_adapter_removal_support: second_dxgi_declare_adapter_removal_support,
                dxgi_disable_v_blank_virtualization: second_dxgi_disable_v_blank_virtualization,
                dxgi_get_debug_interface1: second_dxgi_get_debug_interface1,
            })
        };
        let libraries = [exports(first), exports(second)];
        let mut answers = Vec::new();
        let mut wanted = Vec::new();
        for library in libraries {
            {
                let place_0 = [<u8>::default(); ROOM];
                let mut place_1 = [<Raw>::default(); ROOM];
                #[expect(
                    unsafe_code,
                    reason = "our own serving glue's exports: `CreateDXGIFactory`"
                )]
                // SAFETY: the serving glue's own export, given the metadata's parameters: null for an interface, else zeroed memory of ours
                // that outlives the call.
                let answer = unsafe {
                    (library.create_dxgi_factory)(place_0.as_ptr(), place_1.as_mut_ptr())
                };
                answers.push((
                    wcontainers_directx_graphics_infrastructure::names::CREATE_DXGI_FACTORY,
                    answer,
                ));
                wanted.push((
                    wcontainers_directx_graphics_infrastructure::names::CREATE_DXGI_FACTORY,
                    FIRST.0,
                ));
            }
            {
                let place_0 = [<u8>::default(); ROOM];
                let mut place_1 = [<Raw>::default(); ROOM];
                #[expect(
                    unsafe_code,
                    reason = "our own serving glue's exports: `CreateDXGIFactory1`"
                )]
                // SAFETY: the serving glue's own export, given the metadata's parameters: null for an interface, else zeroed memory of ours
                // that outlives the call.
                let answer = unsafe {
                    (library.create_dxgi_factory1)(place_0.as_ptr(), place_1.as_mut_ptr())
                };
                answers.push((
                    wcontainers_directx_graphics_infrastructure::names::CREATE_DXGI_FACTORY1,
                    answer,
                ));
                wanted.push((
                    wcontainers_directx_graphics_infrastructure::names::CREATE_DXGI_FACTORY1,
                    FIRST.0,
                ));
            }
            {
                let place_1 = [<u8>::default(); ROOM];
                let mut place_2 = [<Raw>::default(); ROOM];
                #[expect(
                    unsafe_code,
                    reason = "our own serving glue's exports: `CreateDXGIFactory2`"
                )]
                // SAFETY: the serving glue's own export, given the metadata's parameters: null for an interface, else zeroed memory of ours
                // that outlives the call.
                let answer = unsafe {
                    (library.create_dxgi_factory2)(
                        Default::default(),
                        place_1.as_ptr(),
                        place_2.as_mut_ptr(),
                    )
                };
                answers.push((
                    wcontainers_directx_graphics_infrastructure::names::CREATE_DXGI_FACTORY2,
                    answer,
                ));
                wanted.push((
                    wcontainers_directx_graphics_infrastructure::names::CREATE_DXGI_FACTORY2,
                    FIRST.0,
                ));
            }
            {
                #[expect(
                    unsafe_code,
                    reason = "our own serving glue's exports: `DXGIDeclareAdapterRemovalSupport`"
                )]
                // SAFETY: the serving glue's own export, given the metadata's parameters: null for an interface, else zeroed memory of ours
                // that outlives the call.
                let answer = unsafe { (library.dxgi_declare_adapter_removal_support)() };
                answers.push((wcontainers_directx_graphics_infrastructure::names::DXGI_DECLARE_ADAPTER_REMOVAL_SUPPORT, answer));
                wanted.push((wcontainers_directx_graphics_infrastructure::names::DXGI_DECLARE_ADAPTER_REMOVAL_SUPPORT, FIRST.0));
            }
            {
                #[expect(
                    unsafe_code,
                    reason = "our own serving glue's exports: `DXGIDisableVBlankVirtualization`"
                )]
                // SAFETY: the serving glue's own export, given the metadata's parameters: null for an interface, else zeroed memory of ours
                // that outlives the call.
                let answer = unsafe { (library.dxgi_disable_v_blank_virtualization)() };
                answers.push((wcontainers_directx_graphics_infrastructure::names::DXGI_DISABLE_V_BLANK_VIRTUALIZATION, answer));
                wanted.push((wcontainers_directx_graphics_infrastructure::names::DXGI_DISABLE_V_BLANK_VIRTUALIZATION, FIRST.0));
            }
            {
                let place_1 = [<u8>::default(); ROOM];
                let mut place_2 = [<Raw>::default(); ROOM];
                #[expect(
                    unsafe_code,
                    reason = "our own serving glue's exports: `DXGIGetDebugInterface1`"
                )]
                // SAFETY: the serving glue's own export, given the metadata's parameters: null for an interface, else zeroed memory of ours
                // that outlives the call.
                let answer = unsafe {
                    (library.dxgi_get_debug_interface1)(
                        Default::default(),
                        place_1.as_ptr(),
                        place_2.as_mut_ptr(),
                    )
                };
                answers.push((
                    wcontainers_directx_graphics_infrastructure::names::DXGI_GET_DEBUG_INTERFACE1,
                    answer,
                ));
                wanted.push((
                    wcontainers_directx_graphics_infrastructure::names::DXGI_GET_DEBUG_INTERFACE1,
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
