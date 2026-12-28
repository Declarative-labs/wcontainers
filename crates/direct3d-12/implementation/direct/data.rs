//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Every structure this crate passes, as the bytes C lays it out in.

#![allow(
    dead_code,
    unused_imports,
    reason = "each structure's both forms are written; a method may use one"
)]

use wcontainers_component_object_model as component_object_model;
use wcontainers_component_object_model_direct as component_object_model_direct;
use wcontainers_direct3d_12 as direct3d_12;
use wcontainers_directx_graphics_infrastructure as directx_graphics_infrastructure;

use core::mem::offset_of;

macro_rules! primitive_bytes {
    ($($get:ident $put:ident $type:ty;)*) => {$(
        /// Reads the value at this offset, as C lays it out (little-endian).
        pub(crate) fn $get(bytes: &[u8], at: usize) -> $type {
            let mut value = [u8::MIN; size_of::<$type>()];
            value.copy_from_slice(&bytes[at..at + size_of::<$type>()]);
            <$type>::from_le_bytes(value)
        }

        /// Writes the value at this offset, as C lays it out (little-endian).
        pub(crate) fn $put(bytes: &mut [u8], at: usize, value: $type) {
            bytes[at..at + size_of::<$type>()].copy_from_slice(&value.to_le_bytes());
        }
    )*};
}

primitive_bytes! {
    get_u8 put_u8 u8;
    get_i8 put_i8 i8;
    get_u16 put_u16 u16;
    get_i16 put_i16 i16;
    get_u32 put_u32 u32;
    get_i32 put_i32 i32;
    get_u64 put_u64 u64;
    get_i64 put_i64 i64;
    get_f32 put_f32 f32;
    get_f64 put_f64 f64;
    get_usize put_usize usize;
    get_isize put_isize isize;
}

/// Reads a GUID at this offset.
pub(crate) fn get_guid(
    bytes: &[u8],
    at: usize,
) -> wcontainers_component_object_model::structures::Guid {
    let mut value = [u8::MIN; wcontainers_component_object_model_direct::GUID_SIZE];
    value.copy_from_slice(&bytes[at..at + wcontainers_component_object_model_direct::GUID_SIZE]);
    wcontainers_component_object_model_direct::guid_from(&value)
}

/// Writes a GUID at this offset.
pub(crate) fn put_guid(
    bytes: &mut [u8],
    at: usize,
    value: &wcontainers_component_object_model::structures::Guid,
) {
    let value = wcontainers_component_object_model_direct::guid_bytes(value);
    bytes[at..at + value.len()].copy_from_slice(&value);
}

/// Reads a GUID from its 16 bytes.
pub(crate) fn decode_guid(bytes: &[u8]) -> wcontainers_component_object_model::structures::Guid {
    get_guid(bytes, usize::MIN)
}

/// Writes a GUID as its 16 bytes.
pub(crate) fn encode_guid(
    value: &wcontainers_component_object_model::structures::Guid,
    bytes: &mut [u8],
) {
    put_guid(bytes, usize::MIN, value);
}

/// A GUID as C lays it out: its 16 bytes, aligned as its first field (a 32-bit word).
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct GuidLayout(
    [u32; wcontainers_component_object_model_direct::GUID_SIZE / size_of::<u32>()],
);

/// `D3D12_DESCRIPTOR_HEAP_DESC` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12DescriptorHeapDescLayout {
    type_: i32,
    num_descriptors: u32,
    flags: i32,
    node_mask: u32,
}

/// Reads `D3D12_DESCRIPTOR_HEAP_DESC` from the 16 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_descriptor_heap_desc(
    bytes: &[u8],
) -> direct3d_12::structures::DescriptorHeapDesc {
    direct3d_12::structures::DescriptorHeapDesc {
        type_: direct3d_12::enumerations::DescriptorHeapType(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12DescriptorHeapDescLayout,
                type_
            ),
        )),
        num_descriptors: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12DescriptorHeapDescLayout,
                num_descriptors
            ),
        ),
        flags: direct3d_12::enumerations::DescriptorHeapFlags(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12DescriptorHeapDescLayout,
                flags
            ),
        )),
        node_mask: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12DescriptorHeapDescLayout,
                node_mask
            ),
        ),
    }
}

/// Writes `D3D12_DESCRIPTOR_HEAP_DESC` as the 16 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_descriptor_heap_desc(
    value: &direct3d_12::structures::DescriptorHeapDesc,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12DescriptorHeapDescLayout>()].fill(u8::MIN);
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12DescriptorHeapDescLayout,
            type_
        ),
        value.type_.0,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12DescriptorHeapDescLayout,
            num_descriptors
        ),
        value.num_descriptors,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12DescriptorHeapDescLayout,
            flags
        ),
        value.flags.0,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12DescriptorHeapDescLayout,
            node_mask
        ),
        value.node_mask,
    );
}

/// `D3D12_COMMAND_QUEUE_DESC` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12CommandQueueDescLayout {
    type_: i32,
    priority: i32,
    flags: i32,
    node_mask: u32,
}

/// Reads `D3D12_COMMAND_QUEUE_DESC` from the 16 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_command_queue_desc(
    bytes: &[u8],
) -> direct3d_12::structures::CommandQueueDesc {
    direct3d_12::structures::CommandQueueDesc {
        type_: direct3d_12::enumerations::CommandListType(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12CommandQueueDescLayout,
                type_
            ),
        )),
        priority: get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12CommandQueueDescLayout,
                priority
            ),
        ),
        flags: direct3d_12::enumerations::CommandQueueFlags(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12CommandQueueDescLayout,
                flags
            ),
        )),
        node_mask: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12CommandQueueDescLayout,
                node_mask
            ),
        ),
    }
}

/// Writes `D3D12_COMMAND_QUEUE_DESC` as the 16 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_command_queue_desc(
    value: &direct3d_12::structures::CommandQueueDesc,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12CommandQueueDescLayout>()].fill(u8::MIN);
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12CommandQueueDescLayout,
            type_
        ),
        value.type_.0,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12CommandQueueDescLayout,
            priority
        ),
        value.priority,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12CommandQueueDescLayout,
            flags
        ),
        value.flags.0,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12CommandQueueDescLayout,
            node_mask
        ),
        value.node_mask,
    );
}

/// `D3D12_SHADER_BYTECODE` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout {
    shader_bytecode: usize,
    bytecode_length: usize,
}

/// Reads `D3D12_SHADER_BYTECODE` from the 16 bytes C lays it out in; each field pointing at memory of its own, or an object, read as empty (the serving glue follows it).
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_shader_bytecode(
    bytes: &[u8],
) -> direct3d_12::structures::ShaderBytecode {
    let _ = bytes;
    direct3d_12::structures::ShaderBytecode {
        shader_bytecode: Vec::new(),
    }
}

/// Writes `D3D12_SHADER_BYTECODE` as the 16 bytes C lays it out in; each field pointing at memory of its own, or an object, and its count left zero (the calling glue writes them).
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_shader_bytecode(
    value: &direct3d_12::structures::ShaderBytecode,
    bytes: &mut [u8],
) {
    let _ = value;
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout>()].fill(u8::MIN);
}

/// `D3D12_SO_DECLARATION_ENTRY` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12SoDeclarationEntryLayout {
    stream: u32,
    semantic_name: usize,
    semantic_index: u32,
    start_component: u8,
    component_count: u8,
    output_slot: u8,
}

/// The offsets of `D3D12_SO_DECLARATION_ENTRY`'s texts, in the order of its fields.
pub(crate) const TEXTS_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_SO_DECLARATION_ENTRY: [usize; 1] =
    [offset_of!(
        WindowsWin32GraphicsDirect3d12D3d12SoDeclarationEntryLayout,
        semantic_name
    )];

/// Reads `D3D12_SO_DECLARATION_ENTRY` from the 24 bytes C lays it out in, its texts the ones given, in the order of its fields (none for a null one that may be).
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_so_declaration_entry_with(
    bytes: &[u8],
    texts: Vec<Option<std::ffi::CString>>,
) -> direct3d_12::structures::SoDeclarationEntry {
    let mut texts = texts.into_iter();
    direct3d_12::structures::SoDeclarationEntry {
        stream: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12SoDeclarationEntryLayout,
                stream
            ),
        ),
        semantic_name: texts.next().flatten(),
        semantic_index: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12SoDeclarationEntryLayout,
                semantic_index
            ),
        ),
        start_component: get_u8(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12SoDeclarationEntryLayout,
                start_component
            ),
        ),
        component_count: get_u8(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12SoDeclarationEntryLayout,
                component_count
            ),
        ),
        output_slot: get_u8(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12SoDeclarationEntryLayout,
                output_slot
            ),
        ),
    }
}

/// Writes `D3D12_SO_DECLARATION_ENTRY` as the 24 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_so_declaration_entry(
    value: &direct3d_12::structures::SoDeclarationEntry,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12SoDeclarationEntryLayout>()].fill(u8::MIN);
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12SoDeclarationEntryLayout,
            stream
        ),
        value.stream,
    );
    put_usize(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12SoDeclarationEntryLayout,
            semantic_name
        ),
        value
            .semantic_name
            .as_ref()
            .map_or(usize::MIN, |text| text.as_ptr().expose_provenance()),
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12SoDeclarationEntryLayout,
            semantic_index
        ),
        value.semantic_index,
    );
    put_u8(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12SoDeclarationEntryLayout,
            start_component
        ),
        value.start_component,
    );
    put_u8(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12SoDeclarationEntryLayout,
            component_count
        ),
        value.component_count,
    );
    put_u8(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12SoDeclarationEntryLayout,
            output_slot
        ),
        value.output_slot,
    );
}

/// `D3D12_STREAM_OUTPUT_DESC` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12StreamOutputDescLayout {
    so_declaration: usize,
    num_entries: u32,
    buffer_strides: usize,
    num_strides: u32,
    rasterized_stream: u32,
}

/// Reads `D3D12_STREAM_OUTPUT_DESC` from the 32 bytes C lays it out in; each field pointing at memory of its own, or an object, read as empty (the serving glue follows it).
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_stream_output_desc(
    bytes: &[u8],
) -> direct3d_12::structures::StreamOutputDesc {
    direct3d_12::structures::StreamOutputDesc {
        so_declaration: Vec::new(),
        buffer_strides: Vec::new(),
        rasterized_stream: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12StreamOutputDescLayout,
                rasterized_stream
            ),
        ),
    }
}

/// Writes `D3D12_STREAM_OUTPUT_DESC` as the 32 bytes C lays it out in; each field pointing at memory of its own, or an object, and its count left zero (the calling glue writes them).
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_stream_output_desc(
    value: &direct3d_12::structures::StreamOutputDesc,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12StreamOutputDescLayout>()].fill(u8::MIN);
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12StreamOutputDescLayout,
            rasterized_stream
        ),
        value.rasterized_stream,
    );
}

/// `D3D12_RENDER_TARGET_BLEND_DESC` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout {
    blend_enable: i32,
    logic_op_enable: i32,
    src_blend: i32,
    dest_blend: i32,
    blend_op: i32,
    src_blend_alpha: i32,
    dest_blend_alpha: i32,
    blend_op_alpha: i32,
    logic_op: i32,
    render_target_write_mask: u8,
}

/// Reads `D3D12_RENDER_TARGET_BLEND_DESC` from the 40 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_render_target_blend_desc(
    bytes: &[u8],
) -> direct3d_12::structures::RenderTargetBlendDesc {
    direct3d_12::structures::RenderTargetBlendDesc {
        blend_enable: get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout,
                blend_enable
            ),
        ) != 0,
        logic_op_enable: get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout,
                logic_op_enable
            ),
        ) != 0,
        src_blend: direct3d_12::enumerations::Blend(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout,
                src_blend
            ),
        )),
        dest_blend: direct3d_12::enumerations::Blend(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout,
                dest_blend
            ),
        )),
        blend_op: direct3d_12::enumerations::BlendOp(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout,
                blend_op
            ),
        )),
        src_blend_alpha: direct3d_12::enumerations::Blend(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout,
                src_blend_alpha
            ),
        )),
        dest_blend_alpha: direct3d_12::enumerations::Blend(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout,
                dest_blend_alpha
            ),
        )),
        blend_op_alpha: direct3d_12::enumerations::BlendOp(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout,
                blend_op_alpha
            ),
        )),
        logic_op: direct3d_12::enumerations::LogicOp(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout,
                logic_op
            ),
        )),
        render_target_write_mask: get_u8(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout,
                render_target_write_mask
            ),
        ),
    }
}

/// Writes `D3D12_RENDER_TARGET_BLEND_DESC` as the 40 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_render_target_blend_desc(
    value: &direct3d_12::structures::RenderTargetBlendDesc,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout>()]
        .fill(u8::MIN);
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout,
            blend_enable
        ),
        i32::from(value.blend_enable),
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout,
            logic_op_enable
        ),
        i32::from(value.logic_op_enable),
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout,
            src_blend
        ),
        value.src_blend.0,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout,
            dest_blend
        ),
        value.dest_blend.0,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout,
            blend_op
        ),
        value.blend_op.0,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout,
            src_blend_alpha
        ),
        value.src_blend_alpha.0,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout,
            dest_blend_alpha
        ),
        value.dest_blend_alpha.0,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout,
            blend_op_alpha
        ),
        value.blend_op_alpha.0,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout,
            logic_op
        ),
        value.logic_op.0,
    );
    put_u8(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout,
            render_target_write_mask
        ),
        value.render_target_write_mask,
    );
}

/// `D3D12_BLEND_DESC` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12BlendDescLayout {
    alpha_to_coverage_enable: i32,
    independent_blend_enable: i32,
    render_target: [WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout; 8],
}

/// Reads `D3D12_BLEND_DESC` from the 328 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_blend_desc(
    bytes: &[u8],
) -> direct3d_12::structures::BlendDesc {
    direct3d_12::structures::BlendDesc {
        alpha_to_coverage_enable: get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12BlendDescLayout,
                alpha_to_coverage_enable
            ),
        ) != 0,
        independent_blend_enable: get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12BlendDescLayout,
                independent_blend_enable
            ),
        ) != 0,
        render_target: core::array::from_fn(|index| {
            decode_windows_win32_graphics_direct_3d12_d_3d12_render_target_blend_desc(
                &bytes[offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12BlendDescLayout,
                    render_target
                ) + index
                    * size_of::<WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout>()
                    ..offset_of!(
                        WindowsWin32GraphicsDirect3d12D3d12BlendDescLayout,
                        render_target
                    ) + index
                        * size_of::<WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout>(
                        )
                        + size_of::<WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout>(
                        )],
            )
        }),
    }
}

/// Writes `D3D12_BLEND_DESC` as the 328 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_blend_desc(
    value: &direct3d_12::structures::BlendDesc,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12BlendDescLayout>()].fill(u8::MIN);
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12BlendDescLayout,
            alpha_to_coverage_enable
        ),
        i32::from(value.alpha_to_coverage_enable),
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12BlendDescLayout,
            independent_blend_enable
        ),
        i32::from(value.independent_blend_enable),
    );
    for (index, item) in value.render_target.iter().enumerate() {
        encode_windows_win32_graphics_direct_3d12_d_3d12_render_target_blend_desc(
            item,
            &mut bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12BlendDescLayout,
                render_target
            ) + index
                * size_of::<WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout>()
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12BlendDescLayout,
                    render_target
                ) + index
                    * size_of::<WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout>()
                    + size_of::<WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout>()],
        );
    }
}

/// `D3D12_RASTERIZER_DESC` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout {
    fill_mode: i32,
    cull_mode: i32,
    front_counter_clockwise: i32,
    depth_bias: i32,
    depth_bias_clamp: f32,
    slope_scaled_depth_bias: f32,
    depth_clip_enable: i32,
    multisample_enable: i32,
    antialiased_line_enable: i32,
    forced_sample_count: u32,
    conservative_raster: i32,
}

/// Reads `D3D12_RASTERIZER_DESC` from the 44 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_rasterizer_desc(
    bytes: &[u8],
) -> direct3d_12::structures::RasterizerDesc {
    direct3d_12::structures::RasterizerDesc {
        fill_mode: direct3d_12::enumerations::FillMode(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout,
                fill_mode
            ),
        )),
        cull_mode: direct3d_12::enumerations::CullMode(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout,
                cull_mode
            ),
        )),
        front_counter_clockwise: get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout,
                front_counter_clockwise
            ),
        ) != 0,
        depth_bias: get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout,
                depth_bias
            ),
        ),
        depth_bias_clamp: get_f32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout,
                depth_bias_clamp
            ),
        ),
        slope_scaled_depth_bias: get_f32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout,
                slope_scaled_depth_bias
            ),
        ),
        depth_clip_enable: get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout,
                depth_clip_enable
            ),
        ) != 0,
        multisample_enable: get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout,
                multisample_enable
            ),
        ) != 0,
        antialiased_line_enable: get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout,
                antialiased_line_enable
            ),
        ) != 0,
        forced_sample_count: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout,
                forced_sample_count
            ),
        ),
        conservative_raster: direct3d_12::enumerations::ConservativeRasterizationMode(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout,
                conservative_raster
            ),
        )),
    }
}

/// Writes `D3D12_RASTERIZER_DESC` as the 44 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_rasterizer_desc(
    value: &direct3d_12::structures::RasterizerDesc,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout>()].fill(u8::MIN);
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout,
            fill_mode
        ),
        value.fill_mode.0,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout,
            cull_mode
        ),
        value.cull_mode.0,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout,
            front_counter_clockwise
        ),
        i32::from(value.front_counter_clockwise),
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout,
            depth_bias
        ),
        value.depth_bias,
    );
    put_f32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout,
            depth_bias_clamp
        ),
        value.depth_bias_clamp,
    );
    put_f32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout,
            slope_scaled_depth_bias
        ),
        value.slope_scaled_depth_bias,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout,
            depth_clip_enable
        ),
        i32::from(value.depth_clip_enable),
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout,
            multisample_enable
        ),
        i32::from(value.multisample_enable),
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout,
            antialiased_line_enable
        ),
        i32::from(value.antialiased_line_enable),
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout,
            forced_sample_count
        ),
        value.forced_sample_count,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout,
            conservative_raster
        ),
        value.conservative_raster.0,
    );
}

/// `D3D12_DEPTH_STENCILOP_DESC` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12DepthStencilopDescLayout {
    stencil_fail_op: i32,
    stencil_depth_fail_op: i32,
    stencil_pass_op: i32,
    stencil_func: i32,
}

/// Reads `D3D12_DEPTH_STENCILOP_DESC` from the 16 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_depth_stencilop_desc(
    bytes: &[u8],
) -> direct3d_12::structures::DepthStencilopDesc {
    direct3d_12::structures::DepthStencilopDesc {
        stencil_fail_op: direct3d_12::enumerations::StencilOp(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12DepthStencilopDescLayout,
                stencil_fail_op
            ),
        )),
        stencil_depth_fail_op: direct3d_12::enumerations::StencilOp(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12DepthStencilopDescLayout,
                stencil_depth_fail_op
            ),
        )),
        stencil_pass_op: direct3d_12::enumerations::StencilOp(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12DepthStencilopDescLayout,
                stencil_pass_op
            ),
        )),
        stencil_func: direct3d_12::enumerations::ComparisonFunc(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12DepthStencilopDescLayout,
                stencil_func
            ),
        )),
    }
}

/// Writes `D3D12_DEPTH_STENCILOP_DESC` as the 16 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_depth_stencilop_desc(
    value: &direct3d_12::structures::DepthStencilopDesc,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12DepthStencilopDescLayout>()].fill(u8::MIN);
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12DepthStencilopDescLayout,
            stencil_fail_op
        ),
        value.stencil_fail_op.0,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12DepthStencilopDescLayout,
            stencil_depth_fail_op
        ),
        value.stencil_depth_fail_op.0,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12DepthStencilopDescLayout,
            stencil_pass_op
        ),
        value.stencil_pass_op.0,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12DepthStencilopDescLayout,
            stencil_func
        ),
        value.stencil_func.0,
    );
}

/// `D3D12_DEPTH_STENCIL_DESC` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout {
    depth_enable: i32,
    depth_write_mask: i32,
    depth_func: i32,
    stencil_enable: i32,
    stencil_read_mask: u8,
    stencil_write_mask: u8,
    front_face: WindowsWin32GraphicsDirect3d12D3d12DepthStencilopDescLayout,
    back_face: WindowsWin32GraphicsDirect3d12D3d12DepthStencilopDescLayout,
}

/// Reads `D3D12_DEPTH_STENCIL_DESC` from the 52 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_depth_stencil_desc(
    bytes: &[u8],
) -> direct3d_12::structures::DepthStencilDesc {
    direct3d_12::structures::DepthStencilDesc {
        depth_enable: get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout,
                depth_enable
            ),
        ) != 0,
        depth_write_mask: direct3d_12::enumerations::DepthWriteMask(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout,
                depth_write_mask
            ),
        )),
        depth_func: direct3d_12::enumerations::ComparisonFunc(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout,
                depth_func
            ),
        )),
        stencil_enable: get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout,
                stencil_enable
            ),
        ) != 0,
        stencil_read_mask: get_u8(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout,
                stencil_read_mask
            ),
        ),
        stencil_write_mask: get_u8(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout,
                stencil_write_mask
            ),
        ),
        front_face: decode_windows_win32_graphics_direct_3d12_d_3d12_depth_stencilop_desc(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout,
                front_face
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout,
                    front_face
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12DepthStencilopDescLayout>()],
        ),
        back_face: decode_windows_win32_graphics_direct_3d12_d_3d12_depth_stencilop_desc(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout,
                back_face
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout,
                    back_face
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12DepthStencilopDescLayout>()],
        ),
    }
}

/// Writes `D3D12_DEPTH_STENCIL_DESC` as the 52 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_depth_stencil_desc(
    value: &direct3d_12::structures::DepthStencilDesc,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout>()].fill(u8::MIN);
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout,
            depth_enable
        ),
        i32::from(value.depth_enable),
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout,
            depth_write_mask
        ),
        value.depth_write_mask.0,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout,
            depth_func
        ),
        value.depth_func.0,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout,
            stencil_enable
        ),
        i32::from(value.stencil_enable),
    );
    put_u8(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout,
            stencil_read_mask
        ),
        value.stencil_read_mask,
    );
    put_u8(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout,
            stencil_write_mask
        ),
        value.stencil_write_mask,
    );
    encode_windows_win32_graphics_direct_3d12_d_3d12_depth_stencilop_desc(
        &value.front_face,
        &mut bytes[offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout,
            front_face
        )
            ..offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout,
                front_face
            ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12DepthStencilopDescLayout>()],
    );
    encode_windows_win32_graphics_direct_3d12_d_3d12_depth_stencilop_desc(
        &value.back_face,
        &mut bytes[offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout,
            back_face
        )
            ..offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout,
                back_face
            ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12DepthStencilopDescLayout>()],
    );
}

/// `D3D12_INPUT_ELEMENT_DESC` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12InputElementDescLayout {
    semantic_name: usize,
    semantic_index: u32,
    format: i32,
    input_slot: u32,
    aligned_byte_offset: u32,
    input_slot_class: i32,
    instance_data_step_rate: u32,
}

/// The offsets of `D3D12_INPUT_ELEMENT_DESC`'s texts, in the order of its fields.
pub(crate) const TEXTS_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_INPUT_ELEMENT_DESC: [usize; 1] =
    [offset_of!(
        WindowsWin32GraphicsDirect3d12D3d12InputElementDescLayout,
        semantic_name
    )];

/// Reads `D3D12_INPUT_ELEMENT_DESC` from the 32 bytes C lays it out in, its texts the ones given, in the order of its fields.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_input_element_desc_with(
    bytes: &[u8],
    texts: Vec<Option<std::ffi::CString>>,
) -> direct3d_12::structures::InputElementDesc {
    let mut texts = texts.into_iter();
    direct3d_12::structures::InputElementDesc {
        semantic_name: texts.next().flatten().unwrap_or_default(),
        semantic_index: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12InputElementDescLayout,
                semantic_index
            ),
        ),
        format: directx_graphics_infrastructure::enumerations::Format(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12InputElementDescLayout,
                format
            ),
        )),
        input_slot: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12InputElementDescLayout,
                input_slot
            ),
        ),
        aligned_byte_offset: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12InputElementDescLayout,
                aligned_byte_offset
            ),
        ),
        input_slot_class: direct3d_12::enumerations::InputClassification(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12InputElementDescLayout,
                input_slot_class
            ),
        )),
        instance_data_step_rate: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12InputElementDescLayout,
                instance_data_step_rate
            ),
        ),
    }
}

/// Writes `D3D12_INPUT_ELEMENT_DESC` as the 32 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_input_element_desc(
    value: &direct3d_12::structures::InputElementDesc,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12InputElementDescLayout>()].fill(u8::MIN);
    put_usize(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12InputElementDescLayout,
            semantic_name
        ),
        value.semantic_name.as_ptr().expose_provenance(),
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12InputElementDescLayout,
            semantic_index
        ),
        value.semantic_index,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12InputElementDescLayout,
            format
        ),
        value.format.0,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12InputElementDescLayout,
            input_slot
        ),
        value.input_slot,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12InputElementDescLayout,
            aligned_byte_offset
        ),
        value.aligned_byte_offset,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12InputElementDescLayout,
            input_slot_class
        ),
        value.input_slot_class.0,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12InputElementDescLayout,
            instance_data_step_rate
        ),
        value.instance_data_step_rate,
    );
}

/// `D3D12_INPUT_LAYOUT_DESC` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12InputLayoutDescLayout {
    input_element_descs: usize,
    num_elements: u32,
}

/// Reads `D3D12_INPUT_LAYOUT_DESC` from the 16 bytes C lays it out in; each field pointing at memory of its own, or an object, read as empty (the serving glue follows it).
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_input_layout_desc(
    bytes: &[u8],
) -> direct3d_12::structures::InputLayoutDesc {
    let _ = bytes;
    direct3d_12::structures::InputLayoutDesc {
        input_element_descs: Vec::new(),
    }
}

/// Writes `D3D12_INPUT_LAYOUT_DESC` as the 16 bytes C lays it out in; each field pointing at memory of its own, or an object, and its count left zero (the calling glue writes them).
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_input_layout_desc(
    value: &direct3d_12::structures::InputLayoutDesc,
    bytes: &mut [u8],
) {
    let _ = value;
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12InputLayoutDescLayout>()].fill(u8::MIN);
}

/// `DXGI_SAMPLE_DESC` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDxgiCommonDxgiSampleDescLayout {
    count: u32,
    quality: u32,
}

/// Reads `DXGI_SAMPLE_DESC` from the 8 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_dxgi_common_dxgi_sample_desc(
    bytes: &[u8],
) -> directx_graphics_infrastructure::structures::SampleDesc {
    directx_graphics_infrastructure::structures::SampleDesc {
        count: get_u32(
            bytes,
            offset_of!(WindowsWin32GraphicsDxgiCommonDxgiSampleDescLayout, count),
        ),
        quality: get_u32(
            bytes,
            offset_of!(WindowsWin32GraphicsDxgiCommonDxgiSampleDescLayout, quality),
        ),
    }
}

/// Writes `DXGI_SAMPLE_DESC` as the 8 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_dxgi_common_dxgi_sample_desc(
    value: &directx_graphics_infrastructure::structures::SampleDesc,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDxgiCommonDxgiSampleDescLayout>()].fill(u8::MIN);
    put_u32(
        bytes,
        offset_of!(WindowsWin32GraphicsDxgiCommonDxgiSampleDescLayout, count),
        value.count,
    );
    put_u32(
        bytes,
        offset_of!(WindowsWin32GraphicsDxgiCommonDxgiSampleDescLayout, quality),
        value.quality,
    );
}

/// `D3D12_CACHED_PIPELINE_STATE` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12CachedPipelineStateLayout {
    cached_blob: usize,
    cached_blob_size_in_bytes: usize,
}

/// Reads `D3D12_CACHED_PIPELINE_STATE` from the 16 bytes C lays it out in; each field pointing at memory of its own, or an object, read as empty (the serving glue follows it).
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_cached_pipeline_state(
    bytes: &[u8],
) -> direct3d_12::structures::CachedPipelineState {
    let _ = bytes;
    direct3d_12::structures::CachedPipelineState {
        cached_blob: Vec::new(),
    }
}

/// Writes `D3D12_CACHED_PIPELINE_STATE` as the 16 bytes C lays it out in; each field pointing at memory of its own, or an object, and its count left zero (the calling glue writes them).
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_cached_pipeline_state(
    value: &direct3d_12::structures::CachedPipelineState,
    bytes: &mut [u8],
) {
    let _ = value;
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12CachedPipelineStateLayout>()]
        .fill(u8::MIN);
}

/// `D3D12_GRAPHICS_PIPELINE_STATE_DESC` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout {
    root_signature: usize,
    vs: WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout,
    ps: WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout,
    ds: WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout,
    hs: WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout,
    gs: WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout,
    stream_output: WindowsWin32GraphicsDirect3d12D3d12StreamOutputDescLayout,
    blend_state: WindowsWin32GraphicsDirect3d12D3d12BlendDescLayout,
    sample_mask: u32,
    rasterizer_state: WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout,
    depth_stencil_state: WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout,
    input_layout: WindowsWin32GraphicsDirect3d12D3d12InputLayoutDescLayout,
    ib_strip_cut_value: i32,
    primitive_topology_type: i32,
    num_render_targets: u32,
    rtv_formats: [i32; 8],
    dsv_format: i32,
    sample_desc: WindowsWin32GraphicsDxgiCommonDxgiSampleDescLayout,
    node_mask: u32,
    cached_pso: WindowsWin32GraphicsDirect3d12D3d12CachedPipelineStateLayout,
    flags: i32,
}

/// Reads `D3D12_GRAPHICS_PIPELINE_STATE_DESC` from the 656 bytes C lays it out in; each field pointing at memory of its own, or an object, read as empty (the serving glue follows it).
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_graphics_pipeline_state_desc<
    'a,
    A: direct3d_12::Direct3D12,
>(
    bytes: &[u8],
) -> direct3d_12::structures::GraphicsPipelineStateDesc<'a, A> {
    direct3d_12::structures::GraphicsPipelineStateDesc {
        root_signature: None,
        vs: decode_windows_win32_graphics_direct_3d12_d_3d12_shader_bytecode(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                vs
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                    vs
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout>()],
        ),
        ps: decode_windows_win32_graphics_direct_3d12_d_3d12_shader_bytecode(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                ps
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                    ps
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout>()],
        ),
        ds: decode_windows_win32_graphics_direct_3d12_d_3d12_shader_bytecode(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                ds
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                    ds
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout>()],
        ),
        hs: decode_windows_win32_graphics_direct_3d12_d_3d12_shader_bytecode(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                hs
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                    hs
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout>()],
        ),
        gs: decode_windows_win32_graphics_direct_3d12_d_3d12_shader_bytecode(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                gs
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                    gs
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout>()],
        ),
        stream_output: decode_windows_win32_graphics_direct_3d12_d_3d12_stream_output_desc(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                stream_output
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                    stream_output
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12StreamOutputDescLayout>()],
        ),
        blend_state: decode_windows_win32_graphics_direct_3d12_d_3d12_blend_desc(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                blend_state
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                    blend_state
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12BlendDescLayout>()],
        ),
        sample_mask: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                sample_mask
            ),
        ),
        rasterizer_state: decode_windows_win32_graphics_direct_3d12_d_3d12_rasterizer_desc(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                rasterizer_state
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                    rasterizer_state
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout>()],
        ),
        depth_stencil_state: decode_windows_win32_graphics_direct_3d12_d_3d12_depth_stencil_desc(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                depth_stencil_state
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                    depth_stencil_state
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout>()],
        ),
        input_layout: decode_windows_win32_graphics_direct_3d12_d_3d12_input_layout_desc(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                input_layout
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                    input_layout
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12InputLayoutDescLayout>()],
        ),
        ib_strip_cut_value: direct3d_12::enumerations::IndexBufferStripCutValue(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                ib_strip_cut_value
            ),
        )),
        primitive_topology_type: direct3d_12::enumerations::PrimitiveTopologyType(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                primitive_topology_type
            ),
        )),
        num_render_targets: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                num_render_targets
            ),
        ),
        rtv_formats: core::array::from_fn(|index| {
            directx_graphics_infrastructure::enumerations::Format(get_i32(
                bytes,
                offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                    rtv_formats
                ) + index * size_of::<i32>(),
            ))
        }),
        dsv_format: directx_graphics_infrastructure::enumerations::Format(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                dsv_format
            ),
        )),
        sample_desc: decode_windows_win32_graphics_dxgi_common_dxgi_sample_desc(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                sample_desc
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                    sample_desc
                ) + size_of::<WindowsWin32GraphicsDxgiCommonDxgiSampleDescLayout>()],
        ),
        node_mask: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                node_mask
            ),
        ),
        cached_pso: decode_windows_win32_graphics_direct_3d12_d_3d12_cached_pipeline_state(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                cached_pso
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                    cached_pso
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12CachedPipelineStateLayout>()],
        ),
        flags: direct3d_12::enumerations::PipelineStateFlags(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                flags
            ),
        )),
    }
}

/// Writes `D3D12_GRAPHICS_PIPELINE_STATE_DESC` as the 656 bytes C lays it out in; each field pointing at memory of its own, or an object, and its count left zero (the calling glue writes them).
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_graphics_pipeline_state_desc<
    A: direct3d_12::Direct3D12,
>(
    value: &direct3d_12::structures::GraphicsPipelineStateDesc<'_, A>,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout>()]
        .fill(u8::MIN);
    encode_windows_win32_graphics_direct_3d12_d_3d12_shader_bytecode(
        &value.vs,
        &mut bytes[offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            vs
        )
            ..offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                vs
            ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout>()],
    );
    encode_windows_win32_graphics_direct_3d12_d_3d12_shader_bytecode(
        &value.ps,
        &mut bytes[offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            ps
        )
            ..offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                ps
            ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout>()],
    );
    encode_windows_win32_graphics_direct_3d12_d_3d12_shader_bytecode(
        &value.ds,
        &mut bytes[offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            ds
        )
            ..offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                ds
            ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout>()],
    );
    encode_windows_win32_graphics_direct_3d12_d_3d12_shader_bytecode(
        &value.hs,
        &mut bytes[offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            hs
        )
            ..offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                hs
            ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout>()],
    );
    encode_windows_win32_graphics_direct_3d12_d_3d12_shader_bytecode(
        &value.gs,
        &mut bytes[offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            gs
        )
            ..offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                gs
            ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout>()],
    );
    encode_windows_win32_graphics_direct_3d12_d_3d12_stream_output_desc(
        &value.stream_output,
        &mut bytes[offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            stream_output
        )
            ..offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                stream_output
            ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12StreamOutputDescLayout>()],
    );
    encode_windows_win32_graphics_direct_3d12_d_3d12_blend_desc(
        &value.blend_state,
        &mut bytes[offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            blend_state
        )
            ..offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                blend_state
            ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12BlendDescLayout>()],
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            sample_mask
        ),
        value.sample_mask,
    );
    encode_windows_win32_graphics_direct_3d12_d_3d12_rasterizer_desc(
        &value.rasterizer_state,
        &mut bytes[offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            rasterizer_state
        )
            ..offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                rasterizer_state
            ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout>()],
    );
    encode_windows_win32_graphics_direct_3d12_d_3d12_depth_stencil_desc(
        &value.depth_stencil_state,
        &mut bytes[offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            depth_stencil_state
        )
            ..offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                depth_stencil_state
            ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout>()],
    );
    encode_windows_win32_graphics_direct_3d12_d_3d12_input_layout_desc(
        &value.input_layout,
        &mut bytes[offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            input_layout
        )
            ..offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                input_layout
            ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12InputLayoutDescLayout>()],
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            ib_strip_cut_value
        ),
        value.ib_strip_cut_value.0,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            primitive_topology_type
        ),
        value.primitive_topology_type.0,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            num_render_targets
        ),
        value.num_render_targets,
    );
    for (index, item) in value.rtv_formats.iter().enumerate() {
        put_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                rtv_formats
            ) + index * size_of::<i32>(),
            item.0,
        );
    }
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            dsv_format
        ),
        value.dsv_format.0,
    );
    encode_windows_win32_graphics_dxgi_common_dxgi_sample_desc(
        &value.sample_desc,
        &mut bytes[offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            sample_desc
        )
            ..offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                sample_desc
            ) + size_of::<WindowsWin32GraphicsDxgiCommonDxgiSampleDescLayout>()],
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            node_mask
        ),
        value.node_mask,
    );
    encode_windows_win32_graphics_direct_3d12_d_3d12_cached_pipeline_state(
        &value.cached_pso,
        &mut bytes[offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            cached_pso
        )
            ..offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
                cached_pso
            ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12CachedPipelineStateLayout>()],
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            flags
        ),
        value.flags.0,
    );
}

/// The offsets in `WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout` of pRootSignature, VS.pShaderBytecode, PS.pShaderBytecode, DS.pShaderBytecode, HS.pShaderBytecode, GS.pShaderBytecode, StreamOutput.pSODeclaration, StreamOutput.pBufferStrides, InputLayout.pInputElementDescs, CachedPSO.pCachedBlob, each with its count's or length's (zero for an object).
pub(crate) const POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_GRAPHICS_PIPELINE_STATE_DESC: [(
    usize,
    usize,
);
    10] = [
    (
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            root_signature
        ),
        0,
    ),
    (
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            vs
        ) + offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout,
            shader_bytecode
        ),
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            vs
        ) + offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout,
            bytecode_length
        ),
    ),
    (
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            ps
        ) + offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout,
            shader_bytecode
        ),
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            ps
        ) + offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout,
            bytecode_length
        ),
    ),
    (
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            ds
        ) + offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout,
            shader_bytecode
        ),
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            ds
        ) + offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout,
            bytecode_length
        ),
    ),
    (
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            hs
        ) + offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout,
            shader_bytecode
        ),
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            hs
        ) + offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout,
            bytecode_length
        ),
    ),
    (
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            gs
        ) + offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout,
            shader_bytecode
        ),
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            gs
        ) + offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout,
            bytecode_length
        ),
    ),
    (
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            stream_output
        ) + offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12StreamOutputDescLayout,
            so_declaration
        ),
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            stream_output
        ) + offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12StreamOutputDescLayout,
            num_entries
        ),
    ),
    (
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            stream_output
        ) + offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12StreamOutputDescLayout,
            buffer_strides
        ),
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            stream_output
        ) + offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12StreamOutputDescLayout,
            num_strides
        ),
    ),
    (
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            input_layout
        ) + offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12InputLayoutDescLayout,
            input_element_descs
        ),
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            input_layout
        ) + offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12InputLayoutDescLayout,
            num_elements
        ),
    ),
    (
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            cached_pso
        ) + offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12CachedPipelineStateLayout,
            cached_blob
        ),
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout,
            cached_pso
        ) + offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12CachedPipelineStateLayout,
            cached_blob_size_in_bytes
        ),
    ),
];

/// `D3D12_COMPUTE_PIPELINE_STATE_DESC` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12ComputePipelineStateDescLayout {
    root_signature: usize,
    cs: WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout,
    node_mask: u32,
    cached_pso: WindowsWin32GraphicsDirect3d12D3d12CachedPipelineStateLayout,
    flags: i32,
}

/// Reads `D3D12_COMPUTE_PIPELINE_STATE_DESC` from the 56 bytes C lays it out in; each field pointing at memory of its own, or an object, read as empty (the serving glue follows it).
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_compute_pipeline_state_desc<
    'a,
    A: direct3d_12::Direct3D12,
>(
    bytes: &[u8],
) -> direct3d_12::structures::ComputePipelineStateDesc<'a, A> {
    direct3d_12::structures::ComputePipelineStateDesc {
        root_signature: None,
        cs: decode_windows_win32_graphics_direct_3d12_d_3d12_shader_bytecode(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ComputePipelineStateDescLayout,
                cs
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12ComputePipelineStateDescLayout,
                    cs
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout>()],
        ),
        node_mask: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ComputePipelineStateDescLayout,
                node_mask
            ),
        ),
        cached_pso: decode_windows_win32_graphics_direct_3d12_d_3d12_cached_pipeline_state(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ComputePipelineStateDescLayout,
                cached_pso
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12ComputePipelineStateDescLayout,
                    cached_pso
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12CachedPipelineStateLayout>()],
        ),
        flags: direct3d_12::enumerations::PipelineStateFlags(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ComputePipelineStateDescLayout,
                flags
            ),
        )),
    }
}

/// Writes `D3D12_COMPUTE_PIPELINE_STATE_DESC` as the 56 bytes C lays it out in; each field pointing at memory of its own, or an object, and its count left zero (the calling glue writes them).
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_compute_pipeline_state_desc<
    A: direct3d_12::Direct3D12,
>(
    value: &direct3d_12::structures::ComputePipelineStateDesc<'_, A>,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12ComputePipelineStateDescLayout>()]
        .fill(u8::MIN);
    encode_windows_win32_graphics_direct_3d12_d_3d12_shader_bytecode(
        &value.cs,
        &mut bytes[offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ComputePipelineStateDescLayout,
            cs
        )
            ..offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ComputePipelineStateDescLayout,
                cs
            ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout>()],
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ComputePipelineStateDescLayout,
            node_mask
        ),
        value.node_mask,
    );
    encode_windows_win32_graphics_direct_3d12_d_3d12_cached_pipeline_state(
        &value.cached_pso,
        &mut bytes[offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ComputePipelineStateDescLayout,
            cached_pso
        )
            ..offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ComputePipelineStateDescLayout,
                cached_pso
            ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12CachedPipelineStateLayout>()],
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ComputePipelineStateDescLayout,
            flags
        ),
        value.flags.0,
    );
}

/// The offsets in `WindowsWin32GraphicsDirect3d12D3d12ComputePipelineStateDescLayout` of pRootSignature, CS.pShaderBytecode, CachedPSO.pCachedBlob, each with its count's or length's (zero for an object).
pub(crate) const POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_COMPUTE_PIPELINE_STATE_DESC: [(
    usize,
    usize,
);
    3] = [
    (
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ComputePipelineStateDescLayout,
            root_signature
        ),
        0,
    ),
    (
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ComputePipelineStateDescLayout,
            cs
        ) + offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout,
            shader_bytecode
        ),
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ComputePipelineStateDescLayout,
            cs
        ) + offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout,
            bytecode_length
        ),
    ),
    (
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ComputePipelineStateDescLayout,
            cached_pso
        ) + offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12CachedPipelineStateLayout,
            cached_blob
        ),
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ComputePipelineStateDescLayout,
            cached_pso
        ) + offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12CachedPipelineStateLayout,
            cached_blob_size_in_bytes
        ),
    ),
];

/// `D3D12_BUFFER_SRV` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12BufferSrvLayout {
    first_element: u64,
    num_elements: u32,
    structure_byte_stride: u32,
    flags: i32,
}

/// Reads `D3D12_BUFFER_SRV` from the 24 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_buffer_srv(
    bytes: &[u8],
) -> direct3d_12::structures::BufferSrv {
    direct3d_12::structures::BufferSrv {
        first_element: get_u64(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12BufferSrvLayout,
                first_element
            ),
        ),
        num_elements: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12BufferSrvLayout,
                num_elements
            ),
        ),
        structure_byte_stride: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12BufferSrvLayout,
                structure_byte_stride
            ),
        ),
        flags: direct3d_12::enumerations::BufferSrvFlags(get_i32(
            bytes,
            offset_of!(WindowsWin32GraphicsDirect3d12D3d12BufferSrvLayout, flags),
        )),
    }
}

/// Writes `D3D12_BUFFER_SRV` as the 24 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_buffer_srv(
    value: &direct3d_12::structures::BufferSrv,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12BufferSrvLayout>()].fill(u8::MIN);
    put_u64(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12BufferSrvLayout,
            first_element
        ),
        value.first_element,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12BufferSrvLayout,
            num_elements
        ),
        value.num_elements,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12BufferSrvLayout,
            structure_byte_stride
        ),
        value.structure_byte_stride,
    );
    put_i32(
        bytes,
        offset_of!(WindowsWin32GraphicsDirect3d12D3d12BufferSrvLayout, flags),
        value.flags.0,
    );
}

/// `D3D12_TEX1D_SRV` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12Tex1dSrvLayout {
    most_detailed_mip: u32,
    mip_levels: u32,
    resource_min_lod_clamp: f32,
}

/// Reads `D3D12_TEX1D_SRV` from the 12 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_tex_1d_srv(
    bytes: &[u8],
) -> direct3d_12::structures::Tex1DSrv {
    direct3d_12::structures::Tex1DSrv {
        most_detailed_mip: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex1dSrvLayout,
                most_detailed_mip
            ),
        ),
        mip_levels: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex1dSrvLayout,
                mip_levels
            ),
        ),
        resource_min_lod_clamp: get_f32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex1dSrvLayout,
                resource_min_lod_clamp
            ),
        ),
    }
}

/// Writes `D3D12_TEX1D_SRV` as the 12 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_tex_1d_srv(
    value: &direct3d_12::structures::Tex1DSrv,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex1dSrvLayout>()].fill(u8::MIN);
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex1dSrvLayout,
            most_detailed_mip
        ),
        value.most_detailed_mip,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex1dSrvLayout,
            mip_levels
        ),
        value.mip_levels,
    );
    put_f32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex1dSrvLayout,
            resource_min_lod_clamp
        ),
        value.resource_min_lod_clamp,
    );
}

/// `D3D12_TEX1D_ARRAY_SRV` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12Tex1dArraySrvLayout {
    most_detailed_mip: u32,
    mip_levels: u32,
    first_array_slice: u32,
    array_size: u32,
    resource_min_lod_clamp: f32,
}

/// Reads `D3D12_TEX1D_ARRAY_SRV` from the 20 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_tex_1d_array_srv(
    bytes: &[u8],
) -> direct3d_12::structures::Tex1DArraySrv {
    direct3d_12::structures::Tex1DArraySrv {
        most_detailed_mip: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex1dArraySrvLayout,
                most_detailed_mip
            ),
        ),
        mip_levels: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex1dArraySrvLayout,
                mip_levels
            ),
        ),
        first_array_slice: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex1dArraySrvLayout,
                first_array_slice
            ),
        ),
        array_size: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex1dArraySrvLayout,
                array_size
            ),
        ),
        resource_min_lod_clamp: get_f32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex1dArraySrvLayout,
                resource_min_lod_clamp
            ),
        ),
    }
}

/// Writes `D3D12_TEX1D_ARRAY_SRV` as the 20 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_tex_1d_array_srv(
    value: &direct3d_12::structures::Tex1DArraySrv,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex1dArraySrvLayout>()].fill(u8::MIN);
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex1dArraySrvLayout,
            most_detailed_mip
        ),
        value.most_detailed_mip,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex1dArraySrvLayout,
            mip_levels
        ),
        value.mip_levels,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex1dArraySrvLayout,
            first_array_slice
        ),
        value.first_array_slice,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex1dArraySrvLayout,
            array_size
        ),
        value.array_size,
    );
    put_f32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex1dArraySrvLayout,
            resource_min_lod_clamp
        ),
        value.resource_min_lod_clamp,
    );
}

/// `D3D12_TEX2D_SRV` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12Tex2dSrvLayout {
    most_detailed_mip: u32,
    mip_levels: u32,
    plane_slice: u32,
    resource_min_lod_clamp: f32,
}

/// Reads `D3D12_TEX2D_SRV` from the 16 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_tex_2d_srv(
    bytes: &[u8],
) -> direct3d_12::structures::Tex2DSrv {
    direct3d_12::structures::Tex2DSrv {
        most_detailed_mip: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex2dSrvLayout,
                most_detailed_mip
            ),
        ),
        mip_levels: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex2dSrvLayout,
                mip_levels
            ),
        ),
        plane_slice: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex2dSrvLayout,
                plane_slice
            ),
        ),
        resource_min_lod_clamp: get_f32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex2dSrvLayout,
                resource_min_lod_clamp
            ),
        ),
    }
}

/// Writes `D3D12_TEX2D_SRV` as the 16 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2d_srv(
    value: &direct3d_12::structures::Tex2DSrv,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dSrvLayout>()].fill(u8::MIN);
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex2dSrvLayout,
            most_detailed_mip
        ),
        value.most_detailed_mip,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex2dSrvLayout,
            mip_levels
        ),
        value.mip_levels,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex2dSrvLayout,
            plane_slice
        ),
        value.plane_slice,
    );
    put_f32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex2dSrvLayout,
            resource_min_lod_clamp
        ),
        value.resource_min_lod_clamp,
    );
}

/// `D3D12_TEX2D_ARRAY_SRV` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12Tex2dArraySrvLayout {
    most_detailed_mip: u32,
    mip_levels: u32,
    first_array_slice: u32,
    array_size: u32,
    plane_slice: u32,
    resource_min_lod_clamp: f32,
}

/// Reads `D3D12_TEX2D_ARRAY_SRV` from the 24 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_tex_2d_array_srv(
    bytes: &[u8],
) -> direct3d_12::structures::Tex2DArraySrv {
    direct3d_12::structures::Tex2DArraySrv {
        most_detailed_mip: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex2dArraySrvLayout,
                most_detailed_mip
            ),
        ),
        mip_levels: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex2dArraySrvLayout,
                mip_levels
            ),
        ),
        first_array_slice: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex2dArraySrvLayout,
                first_array_slice
            ),
        ),
        array_size: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex2dArraySrvLayout,
                array_size
            ),
        ),
        plane_slice: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex2dArraySrvLayout,
                plane_slice
            ),
        ),
        resource_min_lod_clamp: get_f32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex2dArraySrvLayout,
                resource_min_lod_clamp
            ),
        ),
    }
}

/// Writes `D3D12_TEX2D_ARRAY_SRV` as the 24 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2d_array_srv(
    value: &direct3d_12::structures::Tex2DArraySrv,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dArraySrvLayout>()].fill(u8::MIN);
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex2dArraySrvLayout,
            most_detailed_mip
        ),
        value.most_detailed_mip,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex2dArraySrvLayout,
            mip_levels
        ),
        value.mip_levels,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex2dArraySrvLayout,
            first_array_slice
        ),
        value.first_array_slice,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex2dArraySrvLayout,
            array_size
        ),
        value.array_size,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex2dArraySrvLayout,
            plane_slice
        ),
        value.plane_slice,
    );
    put_f32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex2dArraySrvLayout,
            resource_min_lod_clamp
        ),
        value.resource_min_lod_clamp,
    );
}

/// `D3D12_TEX2DMS_SRV` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12Tex2dmsSrvLayout {
    unused_field_nothing_to_define: u32,
}

/// Reads `D3D12_TEX2DMS_SRV` from the 4 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_srv(
    bytes: &[u8],
) -> direct3d_12::structures::Tex2DmsSrv {
    direct3d_12::structures::Tex2DmsSrv {
        unused_field_nothing_to_define: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex2dmsSrvLayout,
                unused_field_nothing_to_define
            ),
        ),
    }
}

/// Writes `D3D12_TEX2DMS_SRV` as the 4 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_srv(
    value: &direct3d_12::structures::Tex2DmsSrv,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dmsSrvLayout>()].fill(u8::MIN);
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex2dmsSrvLayout,
            unused_field_nothing_to_define
        ),
        value.unused_field_nothing_to_define,
    );
}

/// `D3D12_TEX2DMS_ARRAY_SRV` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12Tex2dmsArraySrvLayout {
    first_array_slice: u32,
    array_size: u32,
}

/// Reads `D3D12_TEX2DMS_ARRAY_SRV` from the 8 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_array_srv(
    bytes: &[u8],
) -> direct3d_12::structures::Tex2DmsArraySrv {
    direct3d_12::structures::Tex2DmsArraySrv {
        first_array_slice: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex2dmsArraySrvLayout,
                first_array_slice
            ),
        ),
        array_size: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex2dmsArraySrvLayout,
                array_size
            ),
        ),
    }
}

/// Writes `D3D12_TEX2DMS_ARRAY_SRV` as the 8 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_array_srv(
    value: &direct3d_12::structures::Tex2DmsArraySrv,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dmsArraySrvLayout>()].fill(u8::MIN);
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex2dmsArraySrvLayout,
            first_array_slice
        ),
        value.first_array_slice,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex2dmsArraySrvLayout,
            array_size
        ),
        value.array_size,
    );
}

/// `D3D12_TEX3D_SRV` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12Tex3dSrvLayout {
    most_detailed_mip: u32,
    mip_levels: u32,
    resource_min_lod_clamp: f32,
}

/// Reads `D3D12_TEX3D_SRV` from the 12 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_tex_3d_srv(
    bytes: &[u8],
) -> direct3d_12::structures::Tex3DSrv {
    direct3d_12::structures::Tex3DSrv {
        most_detailed_mip: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex3dSrvLayout,
                most_detailed_mip
            ),
        ),
        mip_levels: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex3dSrvLayout,
                mip_levels
            ),
        ),
        resource_min_lod_clamp: get_f32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex3dSrvLayout,
                resource_min_lod_clamp
            ),
        ),
    }
}

/// Writes `D3D12_TEX3D_SRV` as the 12 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_tex_3d_srv(
    value: &direct3d_12::structures::Tex3DSrv,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex3dSrvLayout>()].fill(u8::MIN);
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex3dSrvLayout,
            most_detailed_mip
        ),
        value.most_detailed_mip,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex3dSrvLayout,
            mip_levels
        ),
        value.mip_levels,
    );
    put_f32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex3dSrvLayout,
            resource_min_lod_clamp
        ),
        value.resource_min_lod_clamp,
    );
}

/// `D3D12_TEXCUBE_SRV` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12TexcubeSrvLayout {
    most_detailed_mip: u32,
    mip_levels: u32,
    resource_min_lod_clamp: f32,
}

/// Reads `D3D12_TEXCUBE_SRV` from the 12 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_texcube_srv(
    bytes: &[u8],
) -> direct3d_12::structures::TexcubeSrv {
    direct3d_12::structures::TexcubeSrv {
        most_detailed_mip: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12TexcubeSrvLayout,
                most_detailed_mip
            ),
        ),
        mip_levels: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12TexcubeSrvLayout,
                mip_levels
            ),
        ),
        resource_min_lod_clamp: get_f32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12TexcubeSrvLayout,
                resource_min_lod_clamp
            ),
        ),
    }
}

/// Writes `D3D12_TEXCUBE_SRV` as the 12 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_texcube_srv(
    value: &direct3d_12::structures::TexcubeSrv,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12TexcubeSrvLayout>()].fill(u8::MIN);
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12TexcubeSrvLayout,
            most_detailed_mip
        ),
        value.most_detailed_mip,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12TexcubeSrvLayout,
            mip_levels
        ),
        value.mip_levels,
    );
    put_f32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12TexcubeSrvLayout,
            resource_min_lod_clamp
        ),
        value.resource_min_lod_clamp,
    );
}

/// `D3D12_TEXCUBE_ARRAY_SRV` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12TexcubeArraySrvLayout {
    most_detailed_mip: u32,
    mip_levels: u32,
    first_2d_array_face: u32,
    num_cubes: u32,
    resource_min_lod_clamp: f32,
}

/// Reads `D3D12_TEXCUBE_ARRAY_SRV` from the 20 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_texcube_array_srv(
    bytes: &[u8],
) -> direct3d_12::structures::TexcubeArraySrv {
    direct3d_12::structures::TexcubeArraySrv {
        most_detailed_mip: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12TexcubeArraySrvLayout,
                most_detailed_mip
            ),
        ),
        mip_levels: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12TexcubeArraySrvLayout,
                mip_levels
            ),
        ),
        first_2d_array_face: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12TexcubeArraySrvLayout,
                first_2d_array_face
            ),
        ),
        num_cubes: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12TexcubeArraySrvLayout,
                num_cubes
            ),
        ),
        resource_min_lod_clamp: get_f32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12TexcubeArraySrvLayout,
                resource_min_lod_clamp
            ),
        ),
    }
}

/// Writes `D3D12_TEXCUBE_ARRAY_SRV` as the 20 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_texcube_array_srv(
    value: &direct3d_12::structures::TexcubeArraySrv,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12TexcubeArraySrvLayout>()].fill(u8::MIN);
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12TexcubeArraySrvLayout,
            most_detailed_mip
        ),
        value.most_detailed_mip,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12TexcubeArraySrvLayout,
            mip_levels
        ),
        value.mip_levels,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12TexcubeArraySrvLayout,
            first_2d_array_face
        ),
        value.first_2d_array_face,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12TexcubeArraySrvLayout,
            num_cubes
        ),
        value.num_cubes,
    );
    put_f32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12TexcubeArraySrvLayout,
            resource_min_lod_clamp
        ),
        value.resource_min_lod_clamp,
    );
}

/// `D3D12_RAYTRACING_ACCELERATION_STRUCTURE_SRV` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12RaytracingAccelerationStructureSrvLayout {
    location: u64,
}

/// Reads `D3D12_RAYTRACING_ACCELERATION_STRUCTURE_SRV` from the 8 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_raytracing_acceleration_structure_srv(
    bytes: &[u8],
) -> direct3d_12::structures::RaytracingAccelerationStructureSrv {
    direct3d_12::structures::RaytracingAccelerationStructureSrv {
        location: get_u64(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12RaytracingAccelerationStructureSrvLayout,
                location
            ),
        ),
    }
}

/// Writes `D3D12_RAYTRACING_ACCELERATION_STRUCTURE_SRV` as the 8 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_raytracing_acceleration_structure_srv(
    value: &direct3d_12::structures::RaytracingAccelerationStructureSrv,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12RaytracingAccelerationStructureSrvLayout>(
    )]
        .fill(u8::MIN);
    put_u64(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12RaytracingAccelerationStructureSrvLayout,
            location
        ),
        value.location,
    );
}

/// `_Anonymous_e__Union` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) union WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout {
    buffer: WindowsWin32GraphicsDirect3d12D3d12BufferSrvLayout,
    texture_1d: WindowsWin32GraphicsDirect3d12D3d12Tex1dSrvLayout,
    texture_1d_array: WindowsWin32GraphicsDirect3d12D3d12Tex1dArraySrvLayout,
    texture_2d: WindowsWin32GraphicsDirect3d12D3d12Tex2dSrvLayout,
    texture_2d_array: WindowsWin32GraphicsDirect3d12D3d12Tex2dArraySrvLayout,
    texture_2dms: WindowsWin32GraphicsDirect3d12D3d12Tex2dmsSrvLayout,
    texture_2dms_array: WindowsWin32GraphicsDirect3d12D3d12Tex2dmsArraySrvLayout,
    texture_3d: WindowsWin32GraphicsDirect3d12D3d12Tex3dSrvLayout,
    texture_cube: WindowsWin32GraphicsDirect3d12D3d12TexcubeSrvLayout,
    texture_cube_array: WindowsWin32GraphicsDirect3d12D3d12TexcubeArraySrvLayout,
    raytracing_acceleration_structure:
        WindowsWin32GraphicsDirect3d12D3d12RaytracingAccelerationStructureSrvLayout,
}

/// Reads `_Anonymous_e__Union` from the 24 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_shader_resource_view_desc_anonymous(
    bytes: &[u8],
) -> direct3d_12::structures::ShaderResourceViewDescAnonymous {
    direct3d_12::structures::ShaderResourceViewDescAnonymous {
        buffer: decode_windows_win32_graphics_direct_3d12_d_3d12_buffer_srv(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                buffer
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                    buffer
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12BufferSrvLayout>()],
        ),
        texture_1d: decode_windows_win32_graphics_direct_3d12_d_3d12_tex_1d_srv(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                texture_1d
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                    texture_1d
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex1dSrvLayout>()],
        ),
        texture_1d_array: decode_windows_win32_graphics_direct_3d12_d_3d12_tex_1d_array_srv(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                texture_1d_array
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                    texture_1d_array
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex1dArraySrvLayout>()],
        ),
        texture_2d: decode_windows_win32_graphics_direct_3d12_d_3d12_tex_2d_srv(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                texture_2d
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                    texture_2d
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dSrvLayout>()],
        ),
        texture_2d_array: decode_windows_win32_graphics_direct_3d12_d_3d12_tex_2d_array_srv(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                texture_2d_array
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                    texture_2d_array
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dArraySrvLayout>()],
        ),
        texture_2dms: decode_windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_srv(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                texture_2dms
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                    texture_2dms
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dmsSrvLayout>()],
        ),
        texture_2dms_array: decode_windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_array_srv(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                texture_2dms_array
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                    texture_2dms_array
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dmsArraySrvLayout>()],
        ),
        texture_3d: decode_windows_win32_graphics_direct_3d12_d_3d12_tex_3d_srv(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                texture_3d
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                    texture_3d
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex3dSrvLayout>()],
        ),
        texture_cube: decode_windows_win32_graphics_direct_3d12_d_3d12_texcube_srv(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                texture_cube
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                    texture_cube
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12TexcubeSrvLayout>()],
        ),
        texture_cube_array: decode_windows_win32_graphics_direct_3d12_d_3d12_texcube_array_srv(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                texture_cube_array
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                    texture_cube_array
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12TexcubeArraySrvLayout>()],
        ),
        raytracing_acceleration_structure:
            decode_windows_win32_graphics_direct_3d12_d_3d12_raytracing_acceleration_structure_srv(
                &bytes[offset_of!(
                    WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                    raytracing_acceleration_structure
                )
                    ..offset_of!(
                        WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                        raytracing_acceleration_structure
                    ) + size_of::<
                        WindowsWin32GraphicsDirect3d12D3d12RaytracingAccelerationStructureSrvLayout,
                    >()],
            ),
    }
}

/// Writes `_Anonymous_e__Union` as the 24 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_shader_resource_view_desc_anonymous(
    value: &direct3d_12::structures::ShaderResourceViewDescAnonymous,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>()]
        .fill(u8::MIN);
    if bytes[..size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>()]
        == [u8::MIN;
            size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>()]
    {
        encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2d_array_srv(
            &value.texture_2d_array,
            &mut bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                texture_2d_array
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                    texture_2d_array
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dArraySrvLayout>()],
        );
    }
    if bytes[..size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>()]
        == [u8::MIN;
            size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>()]
    {
        encode_windows_win32_graphics_direct_3d12_d_3d12_buffer_srv(
            &value.buffer,
            &mut bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                buffer
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                    buffer
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12BufferSrvLayout>()],
        );
    }
    if bytes[..size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>()]
        == [u8::MIN;
            size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>()]
    {
        encode_windows_win32_graphics_direct_3d12_d_3d12_tex_1d_array_srv(
            &value.texture_1d_array,
            &mut bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                texture_1d_array
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                    texture_1d_array
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex1dArraySrvLayout>()],
        );
    }
    if bytes[..size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>()]
        == [u8::MIN;
            size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>()]
    {
        encode_windows_win32_graphics_direct_3d12_d_3d12_texcube_array_srv(
            &value.texture_cube_array,
            &mut bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                texture_cube_array
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                    texture_cube_array
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12TexcubeArraySrvLayout>()],
        );
    }
    if bytes[..size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>()]
        == [u8::MIN;
            size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>()]
    {
        encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2d_srv(
            &value.texture_2d,
            &mut bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                texture_2d
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                    texture_2d
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dSrvLayout>()],
        );
    }
    if bytes[..size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>()]
        == [u8::MIN;
            size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>()]
    {
        encode_windows_win32_graphics_direct_3d12_d_3d12_tex_1d_srv(
            &value.texture_1d,
            &mut bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                texture_1d
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                    texture_1d
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex1dSrvLayout>()],
        );
    }
    if bytes[..size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>()]
        == [u8::MIN;
            size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>()]
    {
        encode_windows_win32_graphics_direct_3d12_d_3d12_tex_3d_srv(
            &value.texture_3d,
            &mut bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                texture_3d
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                    texture_3d
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex3dSrvLayout>()],
        );
    }
    if bytes[..size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>()]
        == [u8::MIN;
            size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>()]
    {
        encode_windows_win32_graphics_direct_3d12_d_3d12_texcube_srv(
            &value.texture_cube,
            &mut bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                texture_cube
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                    texture_cube
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12TexcubeSrvLayout>()],
        );
    }
    if bytes[..size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>()]
        == [u8::MIN;
            size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>()]
    {
        encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_array_srv(
            &value.texture_2dms_array,
            &mut bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                texture_2dms_array
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                    texture_2dms_array
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dmsArraySrvLayout>()],
        );
    }
    if bytes[..size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>()]
        == [u8::MIN;
            size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>()]
    {
        encode_windows_win32_graphics_direct_3d12_d_3d12_raytracing_acceleration_structure_srv(
            &value.raytracing_acceleration_structure,
            &mut bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                raytracing_acceleration_structure
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                    raytracing_acceleration_structure
                ) + size_of::<
                    WindowsWin32GraphicsDirect3d12D3d12RaytracingAccelerationStructureSrvLayout,
                >()],
        );
    }
    if bytes[..size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>()]
        == [u8::MIN;
            size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>()]
    {
        encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_srv(
            &value.texture_2dms,
            &mut bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                texture_2dms
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
                    texture_2dms
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dmsSrvLayout>()],
        );
    }
}

/// `D3D12_SHADER_RESOURCE_VIEW_DESC` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12ShaderResourceViewDescLayout {
    format: i32,
    view_dimension: i32,
    shader4_component_mapping: u32,
    anonymous: WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout,
}

/// Reads `D3D12_SHADER_RESOURCE_VIEW_DESC` from the 40 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_shader_resource_view_desc(
    bytes: &[u8],
) -> direct3d_12::structures::ShaderResourceViewDesc {
    direct3d_12::structures::ShaderResourceViewDesc {
        format: directx_graphics_infrastructure::enumerations::Format(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ShaderResourceViewDescLayout,
                format
            ),
        )),
        view_dimension: direct3d_12::enumerations::SrvDimension(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ShaderResourceViewDescLayout,
                view_dimension
            ),
        )),
        shader4_component_mapping: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ShaderResourceViewDescLayout,
                shader4_component_mapping
            ),
        ),
        anonymous: decode_windows_win32_graphics_direct_3d12_shader_resource_view_desc_anonymous(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ShaderResourceViewDescLayout,
                anonymous
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12ShaderResourceViewDescLayout,
                    anonymous
                ) + size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>(
                )],
        ),
    }
}

/// Writes `D3D12_SHADER_RESOURCE_VIEW_DESC` as the 40 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_shader_resource_view_desc(
    value: &direct3d_12::structures::ShaderResourceViewDesc,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12ShaderResourceViewDescLayout>()]
        .fill(u8::MIN);
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ShaderResourceViewDescLayout,
            format
        ),
        value.format.0,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ShaderResourceViewDescLayout,
            view_dimension
        ),
        value.view_dimension.0,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ShaderResourceViewDescLayout,
            shader4_component_mapping
        ),
        value.shader4_component_mapping,
    );
    encode_windows_win32_graphics_direct_3d12_shader_resource_view_desc_anonymous(
        &value.anonymous,
        &mut bytes[offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ShaderResourceViewDescLayout,
            anonymous
        )
            ..offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ShaderResourceViewDescLayout,
                anonymous
            ) + size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>()],
    );
}

/// `D3D12_BUFFER_RTV` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12BufferRtvLayout {
    first_element: u64,
    num_elements: u32,
}

/// Reads `D3D12_BUFFER_RTV` from the 16 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_buffer_rtv(
    bytes: &[u8],
) -> direct3d_12::structures::BufferRtv {
    direct3d_12::structures::BufferRtv {
        first_element: get_u64(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12BufferRtvLayout,
                first_element
            ),
        ),
        num_elements: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12BufferRtvLayout,
                num_elements
            ),
        ),
    }
}

/// Writes `D3D12_BUFFER_RTV` as the 16 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_buffer_rtv(
    value: &direct3d_12::structures::BufferRtv,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12BufferRtvLayout>()].fill(u8::MIN);
    put_u64(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12BufferRtvLayout,
            first_element
        ),
        value.first_element,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12BufferRtvLayout,
            num_elements
        ),
        value.num_elements,
    );
}

/// `D3D12_TEX1D_RTV` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12Tex1dRtvLayout {
    mip_slice: u32,
}

/// Reads `D3D12_TEX1D_RTV` from the 4 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_tex_1d_rtv(
    bytes: &[u8],
) -> direct3d_12::structures::Tex1DRtv {
    direct3d_12::structures::Tex1DRtv {
        mip_slice: get_u32(
            bytes,
            offset_of!(WindowsWin32GraphicsDirect3d12D3d12Tex1dRtvLayout, mip_slice),
        ),
    }
}

/// Writes `D3D12_TEX1D_RTV` as the 4 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_tex_1d_rtv(
    value: &direct3d_12::structures::Tex1DRtv,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex1dRtvLayout>()].fill(u8::MIN);
    put_u32(
        bytes,
        offset_of!(WindowsWin32GraphicsDirect3d12D3d12Tex1dRtvLayout, mip_slice),
        value.mip_slice,
    );
}

/// `D3D12_TEX1D_ARRAY_RTV` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12Tex1dArrayRtvLayout {
    mip_slice: u32,
    first_array_slice: u32,
    array_size: u32,
}

/// Reads `D3D12_TEX1D_ARRAY_RTV` from the 12 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_tex_1d_array_rtv(
    bytes: &[u8],
) -> direct3d_12::structures::Tex1DArrayRtv {
    direct3d_12::structures::Tex1DArrayRtv {
        mip_slice: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex1dArrayRtvLayout,
                mip_slice
            ),
        ),
        first_array_slice: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex1dArrayRtvLayout,
                first_array_slice
            ),
        ),
        array_size: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex1dArrayRtvLayout,
                array_size
            ),
        ),
    }
}

/// Writes `D3D12_TEX1D_ARRAY_RTV` as the 12 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_tex_1d_array_rtv(
    value: &direct3d_12::structures::Tex1DArrayRtv,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex1dArrayRtvLayout>()].fill(u8::MIN);
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex1dArrayRtvLayout,
            mip_slice
        ),
        value.mip_slice,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex1dArrayRtvLayout,
            first_array_slice
        ),
        value.first_array_slice,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex1dArrayRtvLayout,
            array_size
        ),
        value.array_size,
    );
}

/// `D3D12_TEX2D_RTV` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12Tex2dRtvLayout {
    mip_slice: u32,
    plane_slice: u32,
}

/// Reads `D3D12_TEX2D_RTV` from the 8 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_tex_2d_rtv(
    bytes: &[u8],
) -> direct3d_12::structures::Tex2DRtv {
    direct3d_12::structures::Tex2DRtv {
        mip_slice: get_u32(
            bytes,
            offset_of!(WindowsWin32GraphicsDirect3d12D3d12Tex2dRtvLayout, mip_slice),
        ),
        plane_slice: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex2dRtvLayout,
                plane_slice
            ),
        ),
    }
}

/// Writes `D3D12_TEX2D_RTV` as the 8 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2d_rtv(
    value: &direct3d_12::structures::Tex2DRtv,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dRtvLayout>()].fill(u8::MIN);
    put_u32(
        bytes,
        offset_of!(WindowsWin32GraphicsDirect3d12D3d12Tex2dRtvLayout, mip_slice),
        value.mip_slice,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex2dRtvLayout,
            plane_slice
        ),
        value.plane_slice,
    );
}

/// `D3D12_TEX2D_ARRAY_RTV` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12Tex2dArrayRtvLayout {
    mip_slice: u32,
    first_array_slice: u32,
    array_size: u32,
    plane_slice: u32,
}

/// Reads `D3D12_TEX2D_ARRAY_RTV` from the 16 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_tex_2d_array_rtv(
    bytes: &[u8],
) -> direct3d_12::structures::Tex2DArrayRtv {
    direct3d_12::structures::Tex2DArrayRtv {
        mip_slice: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex2dArrayRtvLayout,
                mip_slice
            ),
        ),
        first_array_slice: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex2dArrayRtvLayout,
                first_array_slice
            ),
        ),
        array_size: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex2dArrayRtvLayout,
                array_size
            ),
        ),
        plane_slice: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex2dArrayRtvLayout,
                plane_slice
            ),
        ),
    }
}

/// Writes `D3D12_TEX2D_ARRAY_RTV` as the 16 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2d_array_rtv(
    value: &direct3d_12::structures::Tex2DArrayRtv,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dArrayRtvLayout>()].fill(u8::MIN);
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex2dArrayRtvLayout,
            mip_slice
        ),
        value.mip_slice,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex2dArrayRtvLayout,
            first_array_slice
        ),
        value.first_array_slice,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex2dArrayRtvLayout,
            array_size
        ),
        value.array_size,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex2dArrayRtvLayout,
            plane_slice
        ),
        value.plane_slice,
    );
}

/// `D3D12_TEX2DMS_RTV` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12Tex2dmsRtvLayout {
    unused_field_nothing_to_define: u32,
}

/// Reads `D3D12_TEX2DMS_RTV` from the 4 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_rtv(
    bytes: &[u8],
) -> direct3d_12::structures::Tex2DmsRtv {
    direct3d_12::structures::Tex2DmsRtv {
        unused_field_nothing_to_define: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex2dmsRtvLayout,
                unused_field_nothing_to_define
            ),
        ),
    }
}

/// Writes `D3D12_TEX2DMS_RTV` as the 4 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_rtv(
    value: &direct3d_12::structures::Tex2DmsRtv,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dmsRtvLayout>()].fill(u8::MIN);
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex2dmsRtvLayout,
            unused_field_nothing_to_define
        ),
        value.unused_field_nothing_to_define,
    );
}

/// `D3D12_TEX2DMS_ARRAY_RTV` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12Tex2dmsArrayRtvLayout {
    first_array_slice: u32,
    array_size: u32,
}

/// Reads `D3D12_TEX2DMS_ARRAY_RTV` from the 8 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_array_rtv(
    bytes: &[u8],
) -> direct3d_12::structures::Tex2DmsArrayRtv {
    direct3d_12::structures::Tex2DmsArrayRtv {
        first_array_slice: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex2dmsArrayRtvLayout,
                first_array_slice
            ),
        ),
        array_size: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex2dmsArrayRtvLayout,
                array_size
            ),
        ),
    }
}

/// Writes `D3D12_TEX2DMS_ARRAY_RTV` as the 8 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_array_rtv(
    value: &direct3d_12::structures::Tex2DmsArrayRtv,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dmsArrayRtvLayout>()].fill(u8::MIN);
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex2dmsArrayRtvLayout,
            first_array_slice
        ),
        value.first_array_slice,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex2dmsArrayRtvLayout,
            array_size
        ),
        value.array_size,
    );
}

/// `D3D12_TEX3D_RTV` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12Tex3dRtvLayout {
    mip_slice: u32,
    first_w_slice: u32,
    w_size: u32,
}

/// Reads `D3D12_TEX3D_RTV` from the 12 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_tex_3d_rtv(
    bytes: &[u8],
) -> direct3d_12::structures::Tex3DRtv {
    direct3d_12::structures::Tex3DRtv {
        mip_slice: get_u32(
            bytes,
            offset_of!(WindowsWin32GraphicsDirect3d12D3d12Tex3dRtvLayout, mip_slice),
        ),
        first_w_slice: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12Tex3dRtvLayout,
                first_w_slice
            ),
        ),
        w_size: get_u32(
            bytes,
            offset_of!(WindowsWin32GraphicsDirect3d12D3d12Tex3dRtvLayout, w_size),
        ),
    }
}

/// Writes `D3D12_TEX3D_RTV` as the 12 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_tex_3d_rtv(
    value: &direct3d_12::structures::Tex3DRtv,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex3dRtvLayout>()].fill(u8::MIN);
    put_u32(
        bytes,
        offset_of!(WindowsWin32GraphicsDirect3d12D3d12Tex3dRtvLayout, mip_slice),
        value.mip_slice,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12Tex3dRtvLayout,
            first_w_slice
        ),
        value.first_w_slice,
    );
    put_u32(
        bytes,
        offset_of!(WindowsWin32GraphicsDirect3d12D3d12Tex3dRtvLayout, w_size),
        value.w_size,
    );
}

/// `_Anonymous_e__Union` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) union WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout {
    buffer: WindowsWin32GraphicsDirect3d12D3d12BufferRtvLayout,
    texture_1d: WindowsWin32GraphicsDirect3d12D3d12Tex1dRtvLayout,
    texture_1d_array: WindowsWin32GraphicsDirect3d12D3d12Tex1dArrayRtvLayout,
    texture_2d: WindowsWin32GraphicsDirect3d12D3d12Tex2dRtvLayout,
    texture_2d_array: WindowsWin32GraphicsDirect3d12D3d12Tex2dArrayRtvLayout,
    texture_2dms: WindowsWin32GraphicsDirect3d12D3d12Tex2dmsRtvLayout,
    texture_2dms_array: WindowsWin32GraphicsDirect3d12D3d12Tex2dmsArrayRtvLayout,
    texture_3d: WindowsWin32GraphicsDirect3d12D3d12Tex3dRtvLayout,
}

/// Reads `_Anonymous_e__Union` from the 16 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_render_target_view_desc_anonymous(
    bytes: &[u8],
) -> direct3d_12::structures::RenderTargetViewDescAnonymous {
    direct3d_12::structures::RenderTargetViewDescAnonymous {
        buffer: decode_windows_win32_graphics_direct_3d12_d_3d12_buffer_rtv(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                buffer
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                    buffer
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12BufferRtvLayout>()],
        ),
        texture_1d: decode_windows_win32_graphics_direct_3d12_d_3d12_tex_1d_rtv(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                texture_1d
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                    texture_1d
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex1dRtvLayout>()],
        ),
        texture_1d_array: decode_windows_win32_graphics_direct_3d12_d_3d12_tex_1d_array_rtv(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                texture_1d_array
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                    texture_1d_array
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex1dArrayRtvLayout>()],
        ),
        texture_2d: decode_windows_win32_graphics_direct_3d12_d_3d12_tex_2d_rtv(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                texture_2d
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                    texture_2d
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dRtvLayout>()],
        ),
        texture_2d_array: decode_windows_win32_graphics_direct_3d12_d_3d12_tex_2d_array_rtv(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                texture_2d_array
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                    texture_2d_array
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dArrayRtvLayout>()],
        ),
        texture_2dms: decode_windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_rtv(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                texture_2dms
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                    texture_2dms
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dmsRtvLayout>()],
        ),
        texture_2dms_array: decode_windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_array_rtv(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                texture_2dms_array
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                    texture_2dms_array
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dmsArrayRtvLayout>()],
        ),
        texture_3d: decode_windows_win32_graphics_direct_3d12_d_3d12_tex_3d_rtv(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                texture_3d
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                    texture_3d
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex3dRtvLayout>()],
        ),
    }
}

/// Writes `_Anonymous_e__Union` as the 16 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_render_target_view_desc_anonymous(
    value: &direct3d_12::structures::RenderTargetViewDescAnonymous,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout>()]
        .fill(u8::MIN);
    if bytes[..size_of::<WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout>()]
        == [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout>()]
    {
        encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2d_array_rtv(
            &value.texture_2d_array,
            &mut bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                texture_2d_array
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                    texture_2d_array
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dArrayRtvLayout>()],
        );
    }
    if bytes[..size_of::<WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout>()]
        == [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout>()]
    {
        encode_windows_win32_graphics_direct_3d12_d_3d12_buffer_rtv(
            &value.buffer,
            &mut bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                buffer
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                    buffer
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12BufferRtvLayout>()],
        );
    }
    if bytes[..size_of::<WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout>()]
        == [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout>()]
    {
        encode_windows_win32_graphics_direct_3d12_d_3d12_tex_1d_array_rtv(
            &value.texture_1d_array,
            &mut bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                texture_1d_array
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                    texture_1d_array
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex1dArrayRtvLayout>()],
        );
    }
    if bytes[..size_of::<WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout>()]
        == [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout>()]
    {
        encode_windows_win32_graphics_direct_3d12_d_3d12_tex_3d_rtv(
            &value.texture_3d,
            &mut bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                texture_3d
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                    texture_3d
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex3dRtvLayout>()],
        );
    }
    if bytes[..size_of::<WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout>()]
        == [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout>()]
    {
        encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2d_rtv(
            &value.texture_2d,
            &mut bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                texture_2d
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                    texture_2d
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dRtvLayout>()],
        );
    }
    if bytes[..size_of::<WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout>()]
        == [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout>()]
    {
        encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_array_rtv(
            &value.texture_2dms_array,
            &mut bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                texture_2dms_array
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                    texture_2dms_array
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dmsArrayRtvLayout>()],
        );
    }
    if bytes[..size_of::<WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout>()]
        == [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout>()]
    {
        encode_windows_win32_graphics_direct_3d12_d_3d12_tex_1d_rtv(
            &value.texture_1d,
            &mut bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                texture_1d
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                    texture_1d
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex1dRtvLayout>()],
        );
    }
    if bytes[..size_of::<WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout>()]
        == [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout>()]
    {
        encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_rtv(
            &value.texture_2dms,
            &mut bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                texture_2dms
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
                    texture_2dms
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dmsRtvLayout>()],
        );
    }
}

/// `D3D12_RENDER_TARGET_VIEW_DESC` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12RenderTargetViewDescLayout {
    format: i32,
    view_dimension: i32,
    anonymous: WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout,
}

/// Reads `D3D12_RENDER_TARGET_VIEW_DESC` from the 24 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_render_target_view_desc(
    bytes: &[u8],
) -> direct3d_12::structures::RenderTargetViewDesc {
    direct3d_12::structures::RenderTargetViewDesc {
        format: directx_graphics_infrastructure::enumerations::Format(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12RenderTargetViewDescLayout,
                format
            ),
        )),
        view_dimension: direct3d_12::enumerations::RtvDimension(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12RenderTargetViewDescLayout,
                view_dimension
            ),
        )),
        anonymous: decode_windows_win32_graphics_direct_3d12_render_target_view_desc_anonymous(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12RenderTargetViewDescLayout,
                anonymous
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12RenderTargetViewDescLayout,
                    anonymous
                ) + size_of::<WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout>(
                )],
        ),
    }
}

/// Writes `D3D12_RENDER_TARGET_VIEW_DESC` as the 24 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_render_target_view_desc(
    value: &direct3d_12::structures::RenderTargetViewDesc,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12RenderTargetViewDescLayout>()]
        .fill(u8::MIN);
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12RenderTargetViewDescLayout,
            format
        ),
        value.format.0,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12RenderTargetViewDescLayout,
            view_dimension
        ),
        value.view_dimension.0,
    );
    encode_windows_win32_graphics_direct_3d12_render_target_view_desc_anonymous(
        &value.anonymous,
        &mut bytes[offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12RenderTargetViewDescLayout,
            anonymous
        )
            ..offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12RenderTargetViewDescLayout,
                anonymous
            ) + size_of::<WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout>()],
    );
}

/// `D3D12_HEAP_PROPERTIES` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12HeapPropertiesLayout {
    type_: i32,
    cpu_page_property: i32,
    memory_pool_preference: i32,
    creation_node_mask: u32,
    visible_node_mask: u32,
}

/// Reads `D3D12_HEAP_PROPERTIES` from the 20 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_heap_properties(
    bytes: &[u8],
) -> direct3d_12::structures::HeapProperties {
    direct3d_12::structures::HeapProperties {
        type_: direct3d_12::enumerations::HeapType(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12HeapPropertiesLayout,
                type_
            ),
        )),
        cpu_page_property: direct3d_12::enumerations::CpuPageProperty(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12HeapPropertiesLayout,
                cpu_page_property
            ),
        )),
        memory_pool_preference: direct3d_12::enumerations::MemoryPool(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12HeapPropertiesLayout,
                memory_pool_preference
            ),
        )),
        creation_node_mask: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12HeapPropertiesLayout,
                creation_node_mask
            ),
        ),
        visible_node_mask: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12HeapPropertiesLayout,
                visible_node_mask
            ),
        ),
    }
}

/// Writes `D3D12_HEAP_PROPERTIES` as the 20 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_heap_properties(
    value: &direct3d_12::structures::HeapProperties,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12HeapPropertiesLayout>()].fill(u8::MIN);
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12HeapPropertiesLayout,
            type_
        ),
        value.type_.0,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12HeapPropertiesLayout,
            cpu_page_property
        ),
        value.cpu_page_property.0,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12HeapPropertiesLayout,
            memory_pool_preference
        ),
        value.memory_pool_preference.0,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12HeapPropertiesLayout,
            creation_node_mask
        ),
        value.creation_node_mask,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12HeapPropertiesLayout,
            visible_node_mask
        ),
        value.visible_node_mask,
    );
}

/// `D3D12_RESOURCE_DESC` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout {
    dimension: i32,
    alignment: u64,
    width: u64,
    height: u32,
    depth_or_array_size: u16,
    mip_levels: u16,
    format: i32,
    sample_desc: WindowsWin32GraphicsDxgiCommonDxgiSampleDescLayout,
    layout: i32,
    flags: i32,
}

/// Reads `D3D12_RESOURCE_DESC` from the 56 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_resource_desc(
    bytes: &[u8],
) -> direct3d_12::structures::ResourceDesc {
    direct3d_12::structures::ResourceDesc {
        dimension: direct3d_12::enumerations::ResourceDimension(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout,
                dimension
            ),
        )),
        alignment: get_u64(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout,
                alignment
            ),
        ),
        width: get_u64(
            bytes,
            offset_of!(WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout, width),
        ),
        height: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout,
                height
            ),
        ),
        depth_or_array_size: get_u16(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout,
                depth_or_array_size
            ),
        ),
        mip_levels: get_u16(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout,
                mip_levels
            ),
        ),
        format: directx_graphics_infrastructure::enumerations::Format(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout,
                format
            ),
        )),
        sample_desc: decode_windows_win32_graphics_dxgi_common_dxgi_sample_desc(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout,
                sample_desc
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout,
                    sample_desc
                ) + size_of::<WindowsWin32GraphicsDxgiCommonDxgiSampleDescLayout>()],
        ),
        layout: direct3d_12::enumerations::TextureLayout(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout,
                layout
            ),
        )),
        flags: direct3d_12::enumerations::ResourceFlags(get_i32(
            bytes,
            offset_of!(WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout, flags),
        )),
    }
}

/// Writes `D3D12_RESOURCE_DESC` as the 56 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_resource_desc(
    value: &direct3d_12::structures::ResourceDesc,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout>()].fill(u8::MIN);
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout,
            dimension
        ),
        value.dimension.0,
    );
    put_u64(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout,
            alignment
        ),
        value.alignment,
    );
    put_u64(
        bytes,
        offset_of!(WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout, width),
        value.width,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout,
            height
        ),
        value.height,
    );
    put_u16(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout,
            depth_or_array_size
        ),
        value.depth_or_array_size,
    );
    put_u16(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout,
            mip_levels
        ),
        value.mip_levels,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout,
            format
        ),
        value.format.0,
    );
    encode_windows_win32_graphics_dxgi_common_dxgi_sample_desc(
        &value.sample_desc,
        &mut bytes[offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout,
            sample_desc
        )
            ..offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout,
                sample_desc
            ) + size_of::<WindowsWin32GraphicsDxgiCommonDxgiSampleDescLayout>()],
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout,
            layout
        ),
        value.layout.0,
    );
    put_i32(
        bytes,
        offset_of!(WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout, flags),
        value.flags.0,
    );
}

/// `D3D12_DEPTH_STENCIL_VALUE` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12DepthStencilValueLayout {
    depth: f32,
    stencil: u8,
}

/// Reads `D3D12_DEPTH_STENCIL_VALUE` from the 8 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_depth_stencil_value(
    bytes: &[u8],
) -> direct3d_12::structures::DepthStencilValue {
    direct3d_12::structures::DepthStencilValue {
        depth: get_f32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12DepthStencilValueLayout,
                depth
            ),
        ),
        stencil: get_u8(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12DepthStencilValueLayout,
                stencil
            ),
        ),
    }
}

/// Writes `D3D12_DEPTH_STENCIL_VALUE` as the 8 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_depth_stencil_value(
    value: &direct3d_12::structures::DepthStencilValue,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12DepthStencilValueLayout>()].fill(u8::MIN);
    put_f32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12DepthStencilValueLayout,
            depth
        ),
        value.depth,
    );
    put_u8(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12DepthStencilValueLayout,
            stencil
        ),
        value.stencil,
    );
}

/// `_Anonymous_e__Union` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) union WindowsWin32GraphicsDirect3d12ClearValueAnonymousLayout {
    color: [f32; 4],
    depth_stencil: WindowsWin32GraphicsDirect3d12D3d12DepthStencilValueLayout,
}

/// Reads `_Anonymous_e__Union` from the 16 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_clear_value_anonymous(
    bytes: &[u8],
) -> direct3d_12::structures::ClearValueAnonymous {
    direct3d_12::structures::ClearValueAnonymous {
        color: core::array::from_fn(|index| {
            get_f32(
                bytes,
                offset_of!(
                    WindowsWin32GraphicsDirect3d12ClearValueAnonymousLayout,
                    color
                ) + index * size_of::<f32>(),
            )
        }),
        depth_stencil: decode_windows_win32_graphics_direct_3d12_d_3d12_depth_stencil_value(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12ClearValueAnonymousLayout,
                depth_stencil
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12ClearValueAnonymousLayout,
                    depth_stencil
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12DepthStencilValueLayout>()],
        ),
    }
}

/// Writes `_Anonymous_e__Union` as the 16 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_clear_value_anonymous(
    value: &direct3d_12::structures::ClearValueAnonymous,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12ClearValueAnonymousLayout>()].fill(u8::MIN);
    if bytes[..size_of::<WindowsWin32GraphicsDirect3d12ClearValueAnonymousLayout>()]
        == [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12ClearValueAnonymousLayout>()]
    {
        for (index, item) in value.color.iter().enumerate() {
            put_f32(
                bytes,
                offset_of!(
                    WindowsWin32GraphicsDirect3d12ClearValueAnonymousLayout,
                    color
                ) + index * size_of::<f32>(),
                *item,
            );
        }
    }
    if bytes[..size_of::<WindowsWin32GraphicsDirect3d12ClearValueAnonymousLayout>()]
        == [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12ClearValueAnonymousLayout>()]
    {
        encode_windows_win32_graphics_direct_3d12_d_3d12_depth_stencil_value(
            &value.depth_stencil,
            &mut bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12ClearValueAnonymousLayout,
                depth_stencil
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12ClearValueAnonymousLayout,
                    depth_stencil
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12DepthStencilValueLayout>()],
        );
    }
}

/// `D3D12_CLEAR_VALUE` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12ClearValueLayout {
    format: i32,
    anonymous: WindowsWin32GraphicsDirect3d12ClearValueAnonymousLayout,
}

/// Reads `D3D12_CLEAR_VALUE` from the 20 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_clear_value(
    bytes: &[u8],
) -> direct3d_12::structures::ClearValue {
    direct3d_12::structures::ClearValue {
        format: directx_graphics_infrastructure::enumerations::Format(get_i32(
            bytes,
            offset_of!(WindowsWin32GraphicsDirect3d12D3d12ClearValueLayout, format),
        )),
        anonymous: decode_windows_win32_graphics_direct_3d12_clear_value_anonymous(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ClearValueLayout,
                anonymous
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12ClearValueLayout,
                    anonymous
                ) + size_of::<WindowsWin32GraphicsDirect3d12ClearValueAnonymousLayout>()],
        ),
    }
}

/// Writes `D3D12_CLEAR_VALUE` as the 20 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_clear_value(
    value: &direct3d_12::structures::ClearValue,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12ClearValueLayout>()].fill(u8::MIN);
    put_i32(
        bytes,
        offset_of!(WindowsWin32GraphicsDirect3d12D3d12ClearValueLayout, format),
        value.format.0,
    );
    encode_windows_win32_graphics_direct_3d12_clear_value_anonymous(
        &value.anonymous,
        &mut bytes[offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ClearValueLayout,
            anonymous
        )
            ..offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ClearValueLayout,
                anonymous
            ) + size_of::<WindowsWin32GraphicsDirect3d12ClearValueAnonymousLayout>()],
    );
}

/// `D3D12_SUBRESOURCE_FOOTPRINT` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12SubresourceFootprintLayout {
    format: i32,
    width: u32,
    height: u32,
    depth: u32,
    row_pitch: u32,
}

/// Reads `D3D12_SUBRESOURCE_FOOTPRINT` from the 20 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_subresource_footprint(
    bytes: &[u8],
) -> direct3d_12::structures::SubresourceFootprint {
    direct3d_12::structures::SubresourceFootprint {
        format: directx_graphics_infrastructure::enumerations::Format(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12SubresourceFootprintLayout,
                format
            ),
        )),
        width: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12SubresourceFootprintLayout,
                width
            ),
        ),
        height: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12SubresourceFootprintLayout,
                height
            ),
        ),
        depth: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12SubresourceFootprintLayout,
                depth
            ),
        ),
        row_pitch: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12SubresourceFootprintLayout,
                row_pitch
            ),
        ),
    }
}

/// Writes `D3D12_SUBRESOURCE_FOOTPRINT` as the 20 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_subresource_footprint(
    value: &direct3d_12::structures::SubresourceFootprint,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12SubresourceFootprintLayout>()]
        .fill(u8::MIN);
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12SubresourceFootprintLayout,
            format
        ),
        value.format.0,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12SubresourceFootprintLayout,
            width
        ),
        value.width,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12SubresourceFootprintLayout,
            height
        ),
        value.height,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12SubresourceFootprintLayout,
            depth
        ),
        value.depth,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12SubresourceFootprintLayout,
            row_pitch
        ),
        value.row_pitch,
    );
}

/// `D3D12_PLACED_SUBRESOURCE_FOOTPRINT` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12PlacedSubresourceFootprintLayout {
    offset: u64,
    footprint: WindowsWin32GraphicsDirect3d12D3d12SubresourceFootprintLayout,
}

/// Reads `D3D12_PLACED_SUBRESOURCE_FOOTPRINT` from the 32 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_placed_subresource_footprint(
    bytes: &[u8],
) -> direct3d_12::structures::PlacedSubresourceFootprint {
    direct3d_12::structures::PlacedSubresourceFootprint {
        offset: get_u64(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12PlacedSubresourceFootprintLayout,
                offset
            ),
        ),
        footprint: decode_windows_win32_graphics_direct_3d12_d_3d12_subresource_footprint(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12PlacedSubresourceFootprintLayout,
                footprint
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12PlacedSubresourceFootprintLayout,
                    footprint
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12SubresourceFootprintLayout>()],
        ),
    }
}

/// Writes `D3D12_PLACED_SUBRESOURCE_FOOTPRINT` as the 32 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_placed_subresource_footprint(
    value: &direct3d_12::structures::PlacedSubresourceFootprint,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12PlacedSubresourceFootprintLayout>()]
        .fill(u8::MIN);
    put_u64(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12PlacedSubresourceFootprintLayout,
            offset
        ),
        value.offset,
    );
    encode_windows_win32_graphics_direct_3d12_d_3d12_subresource_footprint(
        &value.footprint,
        &mut bytes[offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12PlacedSubresourceFootprintLayout,
            footprint
        )
            ..offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12PlacedSubresourceFootprintLayout,
                footprint
            ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12SubresourceFootprintLayout>()],
    );
}

/// `D3D12_QUERY_HEAP_DESC` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12QueryHeapDescLayout {
    type_: i32,
    count: u32,
    node_mask: u32,
}

/// Reads `D3D12_QUERY_HEAP_DESC` from the 12 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_query_heap_desc(
    bytes: &[u8],
) -> direct3d_12::structures::QueryHeapDesc {
    direct3d_12::structures::QueryHeapDesc {
        type_: direct3d_12::enumerations::QueryHeapType(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12QueryHeapDescLayout,
                type_
            ),
        )),
        count: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12QueryHeapDescLayout,
                count
            ),
        ),
        node_mask: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12QueryHeapDescLayout,
                node_mask
            ),
        ),
    }
}

/// Writes `D3D12_QUERY_HEAP_DESC` as the 12 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_query_heap_desc(
    value: &direct3d_12::structures::QueryHeapDesc,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12QueryHeapDescLayout>()].fill(u8::MIN);
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12QueryHeapDescLayout,
            type_
        ),
        value.type_.0,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12QueryHeapDescLayout,
            count
        ),
        value.count,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12QueryHeapDescLayout,
            node_mask
        ),
        value.node_mask,
    );
}

/// `_Anonymous_e__Union` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) union WindowsWin32GraphicsDirect3d12TextureCopyLocationAnonymousLayout {
    placed_footprint: WindowsWin32GraphicsDirect3d12D3d12PlacedSubresourceFootprintLayout,
    subresource_index: u32,
}

/// Reads `_Anonymous_e__Union` from the 32 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_texture_copy_location_anonymous(
    bytes: &[u8],
) -> direct3d_12::structures::TextureCopyLocationAnonymous {
    direct3d_12::structures::TextureCopyLocationAnonymous {
        placed_footprint:
            decode_windows_win32_graphics_direct_3d12_d_3d12_placed_subresource_footprint(
                &bytes[offset_of!(
                    WindowsWin32GraphicsDirect3d12TextureCopyLocationAnonymousLayout,
                    placed_footprint
                )
                    ..offset_of!(
                        WindowsWin32GraphicsDirect3d12TextureCopyLocationAnonymousLayout,
                        placed_footprint
                    ) + size_of::<
                        WindowsWin32GraphicsDirect3d12D3d12PlacedSubresourceFootprintLayout,
                    >()],
            ),
        subresource_index: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12TextureCopyLocationAnonymousLayout,
                subresource_index
            ),
        ),
    }
}

/// Writes `_Anonymous_e__Union` as the 32 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_texture_copy_location_anonymous(
    value: &direct3d_12::structures::TextureCopyLocationAnonymous,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12TextureCopyLocationAnonymousLayout>()]
        .fill(u8::MIN);
    if bytes[..size_of::<WindowsWin32GraphicsDirect3d12TextureCopyLocationAnonymousLayout>()]
        == [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12TextureCopyLocationAnonymousLayout>()]
    {
        encode_windows_win32_graphics_direct_3d12_d_3d12_placed_subresource_footprint(
            &value.placed_footprint,
            &mut bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12TextureCopyLocationAnonymousLayout,
                placed_footprint
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12TextureCopyLocationAnonymousLayout,
                    placed_footprint
                ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12PlacedSubresourceFootprintLayout>(
                )],
        );
    }
    if bytes[..size_of::<WindowsWin32GraphicsDirect3d12TextureCopyLocationAnonymousLayout>()]
        == [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12TextureCopyLocationAnonymousLayout>()]
    {
        put_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12TextureCopyLocationAnonymousLayout,
                subresource_index
            ),
            value.subresource_index,
        );
    }
}

/// `D3D12_TEXTURE_COPY_LOCATION` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12TextureCopyLocationLayout {
    resource: usize,
    type_: i32,
    anonymous: WindowsWin32GraphicsDirect3d12TextureCopyLocationAnonymousLayout,
}

/// Reads `D3D12_TEXTURE_COPY_LOCATION` from the 48 bytes C lays it out in; each field pointing at memory of its own, or an object, read as empty (the serving glue follows it).
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_texture_copy_location<
    'a,
    A: direct3d_12::Direct3D12,
>(
    bytes: &[u8],
) -> direct3d_12::structures::TextureCopyLocation<'a, A> {
    direct3d_12::structures::TextureCopyLocation {
        resource: None,
        type_: direct3d_12::enumerations::TextureCopyType(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12TextureCopyLocationLayout,
                type_
            ),
        )),
        anonymous: decode_windows_win32_graphics_direct_3d12_texture_copy_location_anonymous(
            &bytes[offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12TextureCopyLocationLayout,
                anonymous
            )
                ..offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12TextureCopyLocationLayout,
                    anonymous
                ) + size_of::<WindowsWin32GraphicsDirect3d12TextureCopyLocationAnonymousLayout>(
                )],
        ),
    }
}

/// Writes `D3D12_TEXTURE_COPY_LOCATION` as the 48 bytes C lays it out in; each field pointing at memory of its own, or an object, and its count left zero (the calling glue writes them).
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_texture_copy_location<
    A: direct3d_12::Direct3D12,
>(
    value: &direct3d_12::structures::TextureCopyLocation<'_, A>,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12TextureCopyLocationLayout>()]
        .fill(u8::MIN);
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12TextureCopyLocationLayout,
            type_
        ),
        value.type_.0,
    );
    encode_windows_win32_graphics_direct_3d12_texture_copy_location_anonymous(
        &value.anonymous,
        &mut bytes[offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12TextureCopyLocationLayout,
            anonymous
        )
            ..offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12TextureCopyLocationLayout,
                anonymous
            ) + size_of::<WindowsWin32GraphicsDirect3d12TextureCopyLocationAnonymousLayout>()],
    );
}

/// The offsets in `WindowsWin32GraphicsDirect3d12D3d12TextureCopyLocationLayout` of pResource, each with its count's or length's (zero for an object).
pub(crate) const POINTED_WINDOWS_WIN32_GRAPHICS_DIRECT_3D12_D_3D12_TEXTURE_COPY_LOCATION: [(
    usize,
    usize,
); 1] = [(
    offset_of!(
        WindowsWin32GraphicsDirect3d12D3d12TextureCopyLocationLayout,
        resource
    ),
    0,
)];

/// `D3D12_BOX` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12BoxLayout {
    left: u32,
    top: u32,
    front: u32,
    right: u32,
    bottom: u32,
    back: u32,
}

/// Reads `D3D12_BOX` from the 24 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_box(
    bytes: &[u8],
) -> direct3d_12::structures::Box {
    direct3d_12::structures::Box {
        left: get_u32(
            bytes,
            offset_of!(WindowsWin32GraphicsDirect3d12D3d12BoxLayout, left),
        ),
        top: get_u32(
            bytes,
            offset_of!(WindowsWin32GraphicsDirect3d12D3d12BoxLayout, top),
        ),
        front: get_u32(
            bytes,
            offset_of!(WindowsWin32GraphicsDirect3d12D3d12BoxLayout, front),
        ),
        right: get_u32(
            bytes,
            offset_of!(WindowsWin32GraphicsDirect3d12D3d12BoxLayout, right),
        ),
        bottom: get_u32(
            bytes,
            offset_of!(WindowsWin32GraphicsDirect3d12D3d12BoxLayout, bottom),
        ),
        back: get_u32(
            bytes,
            offset_of!(WindowsWin32GraphicsDirect3d12D3d12BoxLayout, back),
        ),
    }
}

/// Writes `D3D12_BOX` as the 24 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_box(
    value: &direct3d_12::structures::Box,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12BoxLayout>()].fill(u8::MIN);
    put_u32(
        bytes,
        offset_of!(WindowsWin32GraphicsDirect3d12D3d12BoxLayout, left),
        value.left,
    );
    put_u32(
        bytes,
        offset_of!(WindowsWin32GraphicsDirect3d12D3d12BoxLayout, top),
        value.top,
    );
    put_u32(
        bytes,
        offset_of!(WindowsWin32GraphicsDirect3d12D3d12BoxLayout, front),
        value.front,
    );
    put_u32(
        bytes,
        offset_of!(WindowsWin32GraphicsDirect3d12D3d12BoxLayout, right),
        value.right,
    );
    put_u32(
        bytes,
        offset_of!(WindowsWin32GraphicsDirect3d12D3d12BoxLayout, bottom),
        value.bottom,
    );
    put_u32(
        bytes,
        offset_of!(WindowsWin32GraphicsDirect3d12D3d12BoxLayout, back),
        value.back,
    );
}

/// `D3D12_RESOURCE_TRANSITION_BARRIER` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12ResourceTransitionBarrierLayout {
    resource: usize,
    subresource: u32,
    state_before: i32,
    state_after: i32,
}

/// Reads `D3D12_RESOURCE_TRANSITION_BARRIER` from the 24 bytes C lays it out in; each field pointing at memory of its own, or an object, read as empty (the serving glue follows it).
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_resource_transition_barrier<
    'a,
    A: direct3d_12::Direct3D12,
>(
    bytes: &[u8],
) -> direct3d_12::structures::ResourceTransitionBarrier<'a, A> {
    direct3d_12::structures::ResourceTransitionBarrier {
        resource: None,
        subresource: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ResourceTransitionBarrierLayout,
                subresource
            ),
        ),
        state_before: direct3d_12::enumerations::ResourceStates(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ResourceTransitionBarrierLayout,
                state_before
            ),
        )),
        state_after: direct3d_12::enumerations::ResourceStates(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ResourceTransitionBarrierLayout,
                state_after
            ),
        )),
    }
}

/// Writes `D3D12_RESOURCE_TRANSITION_BARRIER` as the 24 bytes C lays it out in; each field pointing at memory of its own, or an object, and its count left zero (the calling glue writes them).
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_resource_transition_barrier<
    A: direct3d_12::Direct3D12,
>(
    value: &direct3d_12::structures::ResourceTransitionBarrier<'_, A>,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12ResourceTransitionBarrierLayout>()]
        .fill(u8::MIN);
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ResourceTransitionBarrierLayout,
            subresource
        ),
        value.subresource,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ResourceTransitionBarrierLayout,
            state_before
        ),
        value.state_before.0,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ResourceTransitionBarrierLayout,
            state_after
        ),
        value.state_after.0,
    );
}

/// `D3D12_RESOURCE_ALIASING_BARRIER` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12ResourceAliasingBarrierLayout {
    resource_before: usize,
    resource_after: usize,
}

/// Reads `D3D12_RESOURCE_ALIASING_BARRIER` from the 16 bytes C lays it out in; each field pointing at memory of its own, or an object, read as empty (the serving glue follows it).
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_resource_aliasing_barrier<
    'a,
    A: direct3d_12::Direct3D12,
>(
    bytes: &[u8],
) -> direct3d_12::structures::ResourceAliasingBarrier<'a, A> {
    let _ = bytes;
    direct3d_12::structures::ResourceAliasingBarrier {
        resource_before: None,
        resource_after: None,
    }
}

/// Writes `D3D12_RESOURCE_ALIASING_BARRIER` as the 16 bytes C lays it out in; each field pointing at memory of its own, or an object, and its count left zero (the calling glue writes them).
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_resource_aliasing_barrier<
    A: direct3d_12::Direct3D12,
>(
    value: &direct3d_12::structures::ResourceAliasingBarrier<'_, A>,
    bytes: &mut [u8],
) {
    let _ = value;
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12ResourceAliasingBarrierLayout>()]
        .fill(u8::MIN);
}

/// `D3D12_RESOURCE_UAV_BARRIER` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12ResourceUavBarrierLayout {
    resource: usize,
}

/// Reads `D3D12_RESOURCE_UAV_BARRIER` from the 8 bytes C lays it out in; each field pointing at memory of its own, or an object, read as empty (the serving glue follows it).
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_resource_uav_barrier<
    'a,
    A: direct3d_12::Direct3D12,
>(
    bytes: &[u8],
) -> direct3d_12::structures::ResourceUavBarrier<'a, A> {
    let _ = bytes;
    direct3d_12::structures::ResourceUavBarrier { resource: None }
}

/// Writes `D3D12_RESOURCE_UAV_BARRIER` as the 8 bytes C lays it out in; each field pointing at memory of its own, or an object, and its count left zero (the calling glue writes them).
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_resource_uav_barrier<
    A: direct3d_12::Direct3D12,
>(
    value: &direct3d_12::structures::ResourceUavBarrier<'_, A>,
    bytes: &mut [u8],
) {
    let _ = value;
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12ResourceUavBarrierLayout>()].fill(u8::MIN);
}

/// `D3D12_RESOURCE_BARRIER` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12ResourceBarrierLayout {
    type_: i32,
    flags: i32,
    anonymous: [u64; 3],
}

/// Reads `D3D12_RESOURCE_BARRIER` from the 32 bytes C lays it out in, the member its `Type` picks with each object of it none; none for a `Type` that picks no member.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_resource_barrier<
    'a,
    A: direct3d_12::Direct3D12,
>(
    bytes: &[u8],
) -> Option<direct3d_12::structures::ResourceBarrier<'a, A>> {
    Some(direct3d_12::structures::ResourceBarrier {
        flags: direct3d_12::enumerations::ResourceBarrierFlags(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ResourceBarrierLayout,
                flags
            ),
        )),
        anonymous: match get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ResourceBarrierLayout,
                type_
            ),
        ) {
            0 => direct3d_12::structures::ResourceBarrierAnonymous::Transition(
                decode_windows_win32_graphics_direct_3d12_d_3d12_resource_transition_barrier(
                    &bytes[offset_of!(
                        WindowsWin32GraphicsDirect3d12D3d12ResourceBarrierLayout,
                        anonymous
                    )
                        ..offset_of!(
                            WindowsWin32GraphicsDirect3d12D3d12ResourceBarrierLayout,
                            anonymous
                        ) + size_of::<
                            WindowsWin32GraphicsDirect3d12D3d12ResourceTransitionBarrierLayout,
                        >()],
                ),
            ),
            1 => direct3d_12::structures::ResourceBarrierAnonymous::Aliasing(
                decode_windows_win32_graphics_direct_3d12_d_3d12_resource_aliasing_barrier(
                    &bytes[offset_of!(
                        WindowsWin32GraphicsDirect3d12D3d12ResourceBarrierLayout,
                        anonymous
                    )
                        ..offset_of!(
                            WindowsWin32GraphicsDirect3d12D3d12ResourceBarrierLayout,
                            anonymous
                        ) + size_of::<
                            WindowsWin32GraphicsDirect3d12D3d12ResourceAliasingBarrierLayout,
                        >()],
                ),
            ),
            2 => direct3d_12::structures::ResourceBarrierAnonymous::Uav(
                decode_windows_win32_graphics_direct_3d12_d_3d12_resource_uav_barrier(
                    &bytes[offset_of!(
                        WindowsWin32GraphicsDirect3d12D3d12ResourceBarrierLayout,
                        anonymous
                    )
                        ..offset_of!(
                            WindowsWin32GraphicsDirect3d12D3d12ResourceBarrierLayout,
                            anonymous
                        ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12ResourceUavBarrierLayout>(
                        )],
                ),
            ),
            _ => return None,
        },
    })
}

/// The objects of `value`'s member, each with its offset in the bytes C lays `D3D12_RESOURCE_BARRIER` out in.
pub(crate) fn objects_of_windows_win32_graphics_direct_3d12_d_3d12_resource_barrier<
    'a,
    A: direct3d_12::Direct3D12,
>(
    value: &direct3d_12::structures::ResourceBarrier<'a, A>,
) -> Vec<(usize, Option<&'a <A as direct3d_12::Direct3D12>::Resource>)> {
    match &value.anonymous {
        direct3d_12::structures::ResourceBarrierAnonymous::Transition(member) => vec![(
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ResourceBarrierLayout,
                anonymous
            ) + offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ResourceTransitionBarrierLayout,
                resource
            ),
            member.resource,
        )],
        direct3d_12::structures::ResourceBarrierAnonymous::Aliasing(member) => vec![
            (
                offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12ResourceBarrierLayout,
                    anonymous
                ) + offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12ResourceAliasingBarrierLayout,
                    resource_before
                ),
                member.resource_before,
            ),
            (
                offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12ResourceBarrierLayout,
                    anonymous
                ) + offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12ResourceAliasingBarrierLayout,
                    resource_after
                ),
                member.resource_after,
            ),
        ],
        direct3d_12::structures::ResourceBarrierAnonymous::Uav(member) => vec![(
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ResourceBarrierLayout,
                anonymous
            ) + offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12ResourceUavBarrierLayout,
                resource
            ),
            member.resource,
        )],
    }
}

/// Sets each object of `value`'s member to the next of `objects`, in the order `objects_of_windows_win32_graphics_direct_3d12_d_3d12_resource_barrier` gives them.
pub(crate) fn fill_windows_win32_graphics_direct_3d12_d_3d12_resource_barrier<
    'a,
    A: direct3d_12::Direct3D12,
>(
    value: &mut direct3d_12::structures::ResourceBarrier<'a, A>,
    objects: &mut impl Iterator<Item = Option<&'a <A as direct3d_12::Direct3D12>::Resource>>,
) {
    match &mut value.anonymous {
        direct3d_12::structures::ResourceBarrierAnonymous::Transition(member) => {
            member.resource = objects.next().flatten();
        }
        direct3d_12::structures::ResourceBarrierAnonymous::Aliasing(member) => {
            member.resource_before = objects.next().flatten();
            member.resource_after = objects.next().flatten();
        }
        direct3d_12::structures::ResourceBarrierAnonymous::Uav(member) => {
            member.resource = objects.next().flatten();
        }
    }
}

/// Writes `D3D12_RESOURCE_BARRIER` as the 32 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_resource_barrier<
    A: direct3d_12::Direct3D12,
>(
    value: &direct3d_12::structures::ResourceBarrier<'_, A>,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12ResourceBarrierLayout>()].fill(u8::MIN);
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12ResourceBarrierLayout,
            flags
        ),
        value.flags.0,
    );
    match &value.anonymous {
        direct3d_12::structures::ResourceBarrierAnonymous::Transition(member) => {
            put_i32(
                bytes,
                offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12ResourceBarrierLayout,
                    type_
                ),
                0,
            );
            encode_windows_win32_graphics_direct_3d12_d_3d12_resource_transition_barrier(
                member,
                &mut bytes[offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12ResourceBarrierLayout,
                    anonymous
                )
                    ..offset_of!(
                        WindowsWin32GraphicsDirect3d12D3d12ResourceBarrierLayout,
                        anonymous
                    ) + size_of::<
                        WindowsWin32GraphicsDirect3d12D3d12ResourceTransitionBarrierLayout,
                    >()],
            );
        }
        direct3d_12::structures::ResourceBarrierAnonymous::Aliasing(member) => {
            put_i32(
                bytes,
                offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12ResourceBarrierLayout,
                    type_
                ),
                1,
            );
            encode_windows_win32_graphics_direct_3d12_d_3d12_resource_aliasing_barrier(
                member,
                &mut bytes[offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12ResourceBarrierLayout,
                    anonymous
                )
                    ..offset_of!(
                        WindowsWin32GraphicsDirect3d12D3d12ResourceBarrierLayout,
                        anonymous
                    ) + size_of::<
                        WindowsWin32GraphicsDirect3d12D3d12ResourceAliasingBarrierLayout,
                    >()],
            );
        }
        direct3d_12::structures::ResourceBarrierAnonymous::Uav(member) => {
            put_i32(
                bytes,
                offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12ResourceBarrierLayout,
                    type_
                ),
                2,
            );
            encode_windows_win32_graphics_direct_3d12_d_3d12_resource_uav_barrier(
                member,
                &mut bytes[offset_of!(
                    WindowsWin32GraphicsDirect3d12D3d12ResourceBarrierLayout,
                    anonymous
                )
                    ..offset_of!(
                        WindowsWin32GraphicsDirect3d12D3d12ResourceBarrierLayout,
                        anonymous
                    ) + size_of::<WindowsWin32GraphicsDirect3d12D3d12ResourceUavBarrierLayout>()],
            );
        }
    }
}

/// `D3D12_INDEX_BUFFER_VIEW` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12IndexBufferViewLayout {
    buffer_location: u64,
    size_in_bytes: u32,
    format: i32,
}

/// Reads `D3D12_INDEX_BUFFER_VIEW` from the 16 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_index_buffer_view(
    bytes: &[u8],
) -> direct3d_12::structures::IndexBufferView<u64> {
    direct3d_12::structures::IndexBufferView::<u64> {
        buffer_location: get_u64(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12IndexBufferViewLayout,
                buffer_location
            ),
        ),
        size_in_bytes: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12IndexBufferViewLayout,
                size_in_bytes
            ),
        ),
        format: directx_graphics_infrastructure::enumerations::Format(get_i32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12IndexBufferViewLayout,
                format
            ),
        )),
    }
}

/// Writes `D3D12_INDEX_BUFFER_VIEW` as the 16 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_index_buffer_view(
    value: &direct3d_12::structures::IndexBufferView<u64>,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12IndexBufferViewLayout>()].fill(u8::MIN);
    put_u64(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12IndexBufferViewLayout,
            buffer_location
        ),
        value.buffer_location,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12IndexBufferViewLayout,
            size_in_bytes
        ),
        value.size_in_bytes,
    );
    put_i32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12IndexBufferViewLayout,
            format
        ),
        value.format.0,
    );
}

/// `D3D12_VERTEX_BUFFER_VIEW` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12VertexBufferViewLayout {
    buffer_location: u64,
    size_in_bytes: u32,
    stride_in_bytes: u32,
}

/// Reads `D3D12_VERTEX_BUFFER_VIEW` from the 16 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_vertex_buffer_view(
    bytes: &[u8],
) -> direct3d_12::structures::VertexBufferView<u64> {
    direct3d_12::structures::VertexBufferView::<u64> {
        buffer_location: get_u64(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12VertexBufferViewLayout,
                buffer_location
            ),
        ),
        size_in_bytes: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12VertexBufferViewLayout,
                size_in_bytes
            ),
        ),
        stride_in_bytes: get_u32(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12VertexBufferViewLayout,
                stride_in_bytes
            ),
        ),
    }
}

/// Writes `D3D12_VERTEX_BUFFER_VIEW` as the 16 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_vertex_buffer_view(
    value: &direct3d_12::structures::VertexBufferView<u64>,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12VertexBufferViewLayout>()].fill(u8::MIN);
    put_u64(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12VertexBufferViewLayout,
            buffer_location
        ),
        value.buffer_location,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12VertexBufferViewLayout,
            size_in_bytes
        ),
        value.size_in_bytes,
    );
    put_u32(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12VertexBufferViewLayout,
            stride_in_bytes
        ),
        value.stride_in_bytes,
    );
}

/// `D3D12_STREAM_OUTPUT_BUFFER_VIEW` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12StreamOutputBufferViewLayout {
    buffer_location: u64,
    size_in_bytes: u64,
    buffer_filled_size_location: u64,
}

/// Reads `D3D12_STREAM_OUTPUT_BUFFER_VIEW` from the 24 bytes C lays it out in.
pub(crate) fn decode_windows_win32_graphics_direct_3d12_d_3d12_stream_output_buffer_view(
    bytes: &[u8],
) -> direct3d_12::structures::StreamOutputBufferView<u64> {
    direct3d_12::structures::StreamOutputBufferView::<u64> {
        buffer_location: get_u64(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12StreamOutputBufferViewLayout,
                buffer_location
            ),
        ),
        size_in_bytes: get_u64(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12StreamOutputBufferViewLayout,
                size_in_bytes
            ),
        ),
        buffer_filled_size_location: get_u64(
            bytes,
            offset_of!(
                WindowsWin32GraphicsDirect3d12D3d12StreamOutputBufferViewLayout,
                buffer_filled_size_location
            ),
        ),
    }
}

/// Writes `D3D12_STREAM_OUTPUT_BUFFER_VIEW` as the 24 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_stream_output_buffer_view(
    value: &direct3d_12::structures::StreamOutputBufferView<u64>,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12StreamOutputBufferViewLayout>()]
        .fill(u8::MIN);
    put_u64(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12StreamOutputBufferViewLayout,
            buffer_location
        ),
        value.buffer_location,
    );
    put_u64(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12StreamOutputBufferViewLayout,
            size_in_bytes
        ),
        value.size_in_bytes,
    );
    put_u64(
        bytes,
        offset_of!(
            WindowsWin32GraphicsDirect3d12D3d12StreamOutputBufferViewLayout,
            buffer_filled_size_location
        ),
        value.buffer_filled_size_location,
    );
}

/// `RECT` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32FoundationRectLayout {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

/// Reads `RECT` from the 16 bytes C lays it out in.
pub(crate) fn decode_windows_win32_foundation_rect(
    bytes: &[u8],
) -> component_object_model::structures::Rect {
    component_object_model::structures::Rect {
        left: get_i32(bytes, offset_of!(WindowsWin32FoundationRectLayout, left)),
        top: get_i32(bytes, offset_of!(WindowsWin32FoundationRectLayout, top)),
        right: get_i32(bytes, offset_of!(WindowsWin32FoundationRectLayout, right)),
        bottom: get_i32(bytes, offset_of!(WindowsWin32FoundationRectLayout, bottom)),
    }
}

/// Writes `RECT` as the 16 bytes C lays it out in.
pub(crate) fn encode_windows_win32_foundation_rect(
    value: &component_object_model::structures::Rect,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32FoundationRectLayout>()].fill(u8::MIN);
    put_i32(
        bytes,
        offset_of!(WindowsWin32FoundationRectLayout, left),
        value.left,
    );
    put_i32(
        bytes,
        offset_of!(WindowsWin32FoundationRectLayout, top),
        value.top,
    );
    put_i32(
        bytes,
        offset_of!(WindowsWin32FoundationRectLayout, right),
        value.right,
    );
    put_i32(
        bytes,
        offset_of!(WindowsWin32FoundationRectLayout, bottom),
        value.bottom,
    );
}

/// `D3D12_RANGE` as C lays it out: its offsets and size are this type's.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WindowsWin32GraphicsDirect3d12D3d12RangeLayout {
    begin: usize,
    end: usize,
}

/// Writes `D3D12_RANGE` as the 16 bytes C lays it out in.
pub(crate) fn encode_windows_win32_graphics_direct_3d12_d_3d12_range(
    value: &direct3d_12::structures::Range,
    bytes: &mut [u8],
) {
    bytes[..size_of::<WindowsWin32GraphicsDirect3d12D3d12RangeLayout>()].fill(u8::MIN);
    put_usize(
        bytes,
        offset_of!(WindowsWin32GraphicsDirect3d12D3d12RangeLayout, begin),
        value.begin,
    );
    put_usize(
        bytes,
        offset_of!(WindowsWin32GraphicsDirect3d12D3d12RangeLayout, end),
        value.end,
    );
}

/// Writes down how each structure is laid out.
macro_rules! layouts {
    ($($mirror:ident of $structure:ident { $($field:ident at $($path:ident).+,)* })*) => {
        &[$((stringify!($structure), [size_of::<$mirror>(), align_of::<$mirror>()], &[$((stringify!($field), offset_of!($mirror, $($path).+)),)*]),)*]
    };
}

/// How each structure this crate passes is laid out: its documented name, its size and alignment, and where each of its fields lies.
///
/// The C between the glues (tests/documented) says how the header lays out each.
pub const LAYOUTS: &[(&str, [usize; 2], &[(&str, usize)])] = layouts! {
    WindowsWin32GraphicsDirect3d12D3d12DescriptorHeapDescLayout of D3D12_DESCRIPTOR_HEAP_DESC { Type at type_, NumDescriptors at num_descriptors, Flags at flags, NodeMask at node_mask, }
    WindowsWin32GraphicsDirect3d12D3d12CommandQueueDescLayout of D3D12_COMMAND_QUEUE_DESC { Type at type_, Priority at priority, Flags at flags, NodeMask at node_mask, }
    WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout of D3D12_SHADER_BYTECODE { pShaderBytecode at shader_bytecode, BytecodeLength at bytecode_length, }
    WindowsWin32GraphicsDirect3d12D3d12SoDeclarationEntryLayout of D3D12_SO_DECLARATION_ENTRY { Stream at stream, SemanticName at semantic_name, SemanticIndex at semantic_index, StartComponent at start_component, ComponentCount at component_count, OutputSlot at output_slot, }
    WindowsWin32GraphicsDirect3d12D3d12StreamOutputDescLayout of D3D12_STREAM_OUTPUT_DESC { pSODeclaration at so_declaration, NumEntries at num_entries, pBufferStrides at buffer_strides, NumStrides at num_strides, RasterizedStream at rasterized_stream, }
    WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout of D3D12_RENDER_TARGET_BLEND_DESC { BlendEnable at blend_enable, LogicOpEnable at logic_op_enable, SrcBlend at src_blend, DestBlend at dest_blend, BlendOp at blend_op, SrcBlendAlpha at src_blend_alpha, DestBlendAlpha at dest_blend_alpha, BlendOpAlpha at blend_op_alpha, LogicOp at logic_op, RenderTargetWriteMask at render_target_write_mask, }
    WindowsWin32GraphicsDirect3d12D3d12BlendDescLayout of D3D12_BLEND_DESC { AlphaToCoverageEnable at alpha_to_coverage_enable, IndependentBlendEnable at independent_blend_enable, RenderTarget at render_target, }
    WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout of D3D12_RASTERIZER_DESC { FillMode at fill_mode, CullMode at cull_mode, FrontCounterClockwise at front_counter_clockwise, DepthBias at depth_bias, DepthBiasClamp at depth_bias_clamp, SlopeScaledDepthBias at slope_scaled_depth_bias, DepthClipEnable at depth_clip_enable, MultisampleEnable at multisample_enable, AntialiasedLineEnable at antialiased_line_enable, ForcedSampleCount at forced_sample_count, ConservativeRaster at conservative_raster, }
    WindowsWin32GraphicsDirect3d12D3d12DepthStencilopDescLayout of D3D12_DEPTH_STENCILOP_DESC { StencilFailOp at stencil_fail_op, StencilDepthFailOp at stencil_depth_fail_op, StencilPassOp at stencil_pass_op, StencilFunc at stencil_func, }
    WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout of D3D12_DEPTH_STENCIL_DESC { DepthEnable at depth_enable, DepthWriteMask at depth_write_mask, DepthFunc at depth_func, StencilEnable at stencil_enable, StencilReadMask at stencil_read_mask, StencilWriteMask at stencil_write_mask, FrontFace at front_face, BackFace at back_face, }
    WindowsWin32GraphicsDirect3d12D3d12InputElementDescLayout of D3D12_INPUT_ELEMENT_DESC { SemanticName at semantic_name, SemanticIndex at semantic_index, Format at format, InputSlot at input_slot, AlignedByteOffset at aligned_byte_offset, InputSlotClass at input_slot_class, InstanceDataStepRate at instance_data_step_rate, }
    WindowsWin32GraphicsDirect3d12D3d12InputLayoutDescLayout of D3D12_INPUT_LAYOUT_DESC { pInputElementDescs at input_element_descs, NumElements at num_elements, }
    WindowsWin32GraphicsDxgiCommonDxgiSampleDescLayout of DXGI_SAMPLE_DESC { Count at count, Quality at quality, }
    WindowsWin32GraphicsDirect3d12D3d12CachedPipelineStateLayout of D3D12_CACHED_PIPELINE_STATE { pCachedBlob at cached_blob, CachedBlobSizeInBytes at cached_blob_size_in_bytes, }
    WindowsWin32GraphicsDirect3d12D3d12GraphicsPipelineStateDescLayout of D3D12_GRAPHICS_PIPELINE_STATE_DESC { pRootSignature at root_signature, VS at vs, PS at ps, DS at ds, HS at hs, GS at gs, StreamOutput at stream_output, BlendState at blend_state, SampleMask at sample_mask, RasterizerState at rasterizer_state, DepthStencilState at depth_stencil_state, InputLayout at input_layout, IBStripCutValue at ib_strip_cut_value, PrimitiveTopologyType at primitive_topology_type, NumRenderTargets at num_render_targets, RTVFormats at rtv_formats, DSVFormat at dsv_format, SampleDesc at sample_desc, NodeMask at node_mask, CachedPSO at cached_pso, Flags at flags, }
    WindowsWin32GraphicsDirect3d12D3d12ComputePipelineStateDescLayout of D3D12_COMPUTE_PIPELINE_STATE_DESC { pRootSignature at root_signature, CS at cs, NodeMask at node_mask, CachedPSO at cached_pso, Flags at flags, }
    WindowsWin32GraphicsDirect3d12D3d12BufferSrvLayout of D3D12_BUFFER_SRV { FirstElement at first_element, NumElements at num_elements, StructureByteStride at structure_byte_stride, Flags at flags, }
    WindowsWin32GraphicsDirect3d12D3d12Tex1dSrvLayout of D3D12_TEX1D_SRV { MostDetailedMip at most_detailed_mip, MipLevels at mip_levels, ResourceMinLODClamp at resource_min_lod_clamp, }
    WindowsWin32GraphicsDirect3d12D3d12Tex1dArraySrvLayout of D3D12_TEX1D_ARRAY_SRV { MostDetailedMip at most_detailed_mip, MipLevels at mip_levels, FirstArraySlice at first_array_slice, ArraySize at array_size, ResourceMinLODClamp at resource_min_lod_clamp, }
    WindowsWin32GraphicsDirect3d12D3d12Tex2dSrvLayout of D3D12_TEX2D_SRV { MostDetailedMip at most_detailed_mip, MipLevels at mip_levels, PlaneSlice at plane_slice, ResourceMinLODClamp at resource_min_lod_clamp, }
    WindowsWin32GraphicsDirect3d12D3d12Tex2dArraySrvLayout of D3D12_TEX2D_ARRAY_SRV { MostDetailedMip at most_detailed_mip, MipLevels at mip_levels, FirstArraySlice at first_array_slice, ArraySize at array_size, PlaneSlice at plane_slice, ResourceMinLODClamp at resource_min_lod_clamp, }
    WindowsWin32GraphicsDirect3d12D3d12Tex2dmsSrvLayout of D3D12_TEX2DMS_SRV { UnusedField_NothingToDefine at unused_field_nothing_to_define, }
    WindowsWin32GraphicsDirect3d12D3d12Tex2dmsArraySrvLayout of D3D12_TEX2DMS_ARRAY_SRV { FirstArraySlice at first_array_slice, ArraySize at array_size, }
    WindowsWin32GraphicsDirect3d12D3d12Tex3dSrvLayout of D3D12_TEX3D_SRV { MostDetailedMip at most_detailed_mip, MipLevels at mip_levels, ResourceMinLODClamp at resource_min_lod_clamp, }
    WindowsWin32GraphicsDirect3d12D3d12TexcubeSrvLayout of D3D12_TEXCUBE_SRV { MostDetailedMip at most_detailed_mip, MipLevels at mip_levels, ResourceMinLODClamp at resource_min_lod_clamp, }
    WindowsWin32GraphicsDirect3d12D3d12TexcubeArraySrvLayout of D3D12_TEXCUBE_ARRAY_SRV { MostDetailedMip at most_detailed_mip, MipLevels at mip_levels, First2DArrayFace at first_2d_array_face, NumCubes at num_cubes, ResourceMinLODClamp at resource_min_lod_clamp, }
    WindowsWin32GraphicsDirect3d12D3d12RaytracingAccelerationStructureSrvLayout of D3D12_RAYTRACING_ACCELERATION_STRUCTURE_SRV { Location at location, }
    WindowsWin32GraphicsDirect3d12D3d12ShaderResourceViewDescLayout of D3D12_SHADER_RESOURCE_VIEW_DESC { Format at format, ViewDimension at view_dimension, Shader4ComponentMapping at shader4_component_mapping, Buffer at anonymous.buffer, Texture1D at anonymous.texture_1d, Texture1DArray at anonymous.texture_1d_array, Texture2D at anonymous.texture_2d, Texture2DArray at anonymous.texture_2d_array, Texture2DMS at anonymous.texture_2dms, Texture2DMSArray at anonymous.texture_2dms_array, Texture3D at anonymous.texture_3d, TextureCube at anonymous.texture_cube, TextureCubeArray at anonymous.texture_cube_array, RaytracingAccelerationStructure at anonymous.raytracing_acceleration_structure, }
    WindowsWin32GraphicsDirect3d12D3d12BufferRtvLayout of D3D12_BUFFER_RTV { FirstElement at first_element, NumElements at num_elements, }
    WindowsWin32GraphicsDirect3d12D3d12Tex1dRtvLayout of D3D12_TEX1D_RTV { MipSlice at mip_slice, }
    WindowsWin32GraphicsDirect3d12D3d12Tex1dArrayRtvLayout of D3D12_TEX1D_ARRAY_RTV { MipSlice at mip_slice, FirstArraySlice at first_array_slice, ArraySize at array_size, }
    WindowsWin32GraphicsDirect3d12D3d12Tex2dRtvLayout of D3D12_TEX2D_RTV { MipSlice at mip_slice, PlaneSlice at plane_slice, }
    WindowsWin32GraphicsDirect3d12D3d12Tex2dArrayRtvLayout of D3D12_TEX2D_ARRAY_RTV { MipSlice at mip_slice, FirstArraySlice at first_array_slice, ArraySize at array_size, PlaneSlice at plane_slice, }
    WindowsWin32GraphicsDirect3d12D3d12Tex2dmsRtvLayout of D3D12_TEX2DMS_RTV { UnusedField_NothingToDefine at unused_field_nothing_to_define, }
    WindowsWin32GraphicsDirect3d12D3d12Tex2dmsArrayRtvLayout of D3D12_TEX2DMS_ARRAY_RTV { FirstArraySlice at first_array_slice, ArraySize at array_size, }
    WindowsWin32GraphicsDirect3d12D3d12Tex3dRtvLayout of D3D12_TEX3D_RTV { MipSlice at mip_slice, FirstWSlice at first_w_slice, WSize at w_size, }
    WindowsWin32GraphicsDirect3d12D3d12RenderTargetViewDescLayout of D3D12_RENDER_TARGET_VIEW_DESC { Format at format, ViewDimension at view_dimension, Buffer at anonymous.buffer, Texture1D at anonymous.texture_1d, Texture1DArray at anonymous.texture_1d_array, Texture2D at anonymous.texture_2d, Texture2DArray at anonymous.texture_2d_array, Texture2DMS at anonymous.texture_2dms, Texture2DMSArray at anonymous.texture_2dms_array, Texture3D at anonymous.texture_3d, }
    WindowsWin32GraphicsDirect3d12D3d12HeapPropertiesLayout of D3D12_HEAP_PROPERTIES { Type at type_, CPUPageProperty at cpu_page_property, MemoryPoolPreference at memory_pool_preference, CreationNodeMask at creation_node_mask, VisibleNodeMask at visible_node_mask, }
    WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout of D3D12_RESOURCE_DESC { Dimension at dimension, Alignment at alignment, Width at width, Height at height, DepthOrArraySize at depth_or_array_size, MipLevels at mip_levels, Format at format, SampleDesc at sample_desc, Layout at layout, Flags at flags, }
    WindowsWin32GraphicsDirect3d12D3d12DepthStencilValueLayout of D3D12_DEPTH_STENCIL_VALUE { Depth at depth, Stencil at stencil, }
    WindowsWin32GraphicsDirect3d12D3d12ClearValueLayout of D3D12_CLEAR_VALUE { Format at format, Color at anonymous.color, DepthStencil at anonymous.depth_stencil, }
    WindowsWin32GraphicsDirect3d12D3d12SubresourceFootprintLayout of D3D12_SUBRESOURCE_FOOTPRINT { Format at format, Width at width, Height at height, Depth at depth, RowPitch at row_pitch, }
    WindowsWin32GraphicsDirect3d12D3d12PlacedSubresourceFootprintLayout of D3D12_PLACED_SUBRESOURCE_FOOTPRINT { Offset at offset, Footprint at footprint, }
    WindowsWin32GraphicsDirect3d12D3d12QueryHeapDescLayout of D3D12_QUERY_HEAP_DESC { Type at type_, Count at count, NodeMask at node_mask, }
    WindowsWin32GraphicsDirect3d12D3d12TextureCopyLocationLayout of D3D12_TEXTURE_COPY_LOCATION { pResource at resource, Type at type_, PlacedFootprint at anonymous.placed_footprint, SubresourceIndex at anonymous.subresource_index, }
    WindowsWin32GraphicsDirect3d12D3d12BoxLayout of D3D12_BOX { left at left, top at top, front at front, right at right, bottom at bottom, back at back, }
    WindowsWin32GraphicsDirect3d12D3d12ResourceTransitionBarrierLayout of D3D12_RESOURCE_TRANSITION_BARRIER { pResource at resource, Subresource at subresource, StateBefore at state_before, StateAfter at state_after, }
    WindowsWin32GraphicsDirect3d12D3d12ResourceAliasingBarrierLayout of D3D12_RESOURCE_ALIASING_BARRIER { pResourceBefore at resource_before, pResourceAfter at resource_after, }
    WindowsWin32GraphicsDirect3d12D3d12ResourceUavBarrierLayout of D3D12_RESOURCE_UAV_BARRIER { pResource at resource, }
    WindowsWin32GraphicsDirect3d12D3d12ResourceBarrierLayout of D3D12_RESOURCE_BARRIER { Type at type_, Flags at flags, Transition at anonymous, Aliasing at anonymous, UAV at anonymous, }
    WindowsWin32GraphicsDirect3d12D3d12IndexBufferViewLayout of D3D12_INDEX_BUFFER_VIEW { BufferLocation at buffer_location, SizeInBytes at size_in_bytes, Format at format, }
    WindowsWin32GraphicsDirect3d12D3d12VertexBufferViewLayout of D3D12_VERTEX_BUFFER_VIEW { BufferLocation at buffer_location, SizeInBytes at size_in_bytes, StrideInBytes at stride_in_bytes, }
    WindowsWin32GraphicsDirect3d12D3d12StreamOutputBufferViewLayout of D3D12_STREAM_OUTPUT_BUFFER_VIEW { BufferLocation at buffer_location, SizeInBytes at size_in_bytes, BufferFilledSizeLocation at buffer_filled_size_location, }
    WindowsWin32FoundationRectLayout of RECT { left at left, top at top, right at right, bottom at bottom, }
    WindowsWin32GraphicsDirect3d12D3d12RangeLayout of D3D12_RANGE { Begin at begin, End at end, }
};

/// `D3D12_DESCRIPTOR_HEAP_DESC`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_descriptor_heap_desc_writes_every_byte_of_its_layout()
{
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_descriptor_heap_desc(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12DescriptorHeapDescLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12DescriptorHeapDescLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12DescriptorHeapDescLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_descriptor_heap_desc(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_descriptor_heap_desc(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_COMMAND_QUEUE_DESC`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_command_queue_desc_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_command_queue_desc(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12CommandQueueDescLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12CommandQueueDescLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12CommandQueueDescLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_command_queue_desc(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_command_queue_desc(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_SHADER_BYTECODE`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_shader_bytecode_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_shader_bytecode(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12ShaderBytecodeLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_shader_bytecode(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_shader_bytecode(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_STREAM_OUTPUT_DESC`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_stream_output_desc_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_stream_output_desc(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12StreamOutputDescLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12StreamOutputDescLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12StreamOutputDescLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_stream_output_desc(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_stream_output_desc(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_RENDER_TARGET_BLEND_DESC`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_render_target_blend_desc_writes_every_byte_of_its_layout()
 {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_render_target_blend_desc(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12RenderTargetBlendDescLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_render_target_blend_desc(
        &value,
        &mut over_zeros,
    );
    encode_windows_win32_graphics_direct_3d12_d_3d12_render_target_blend_desc(
        &value,
        &mut over_ones,
    );
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_BLEND_DESC`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_blend_desc_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_blend_desc(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12BlendDescLayout>()],
    );
    let mut over_zeros = [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12BlendDescLayout>()];
    let mut over_ones = [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12BlendDescLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_blend_desc(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_blend_desc(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_RASTERIZER_DESC`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_rasterizer_desc_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_rasterizer_desc(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12RasterizerDescLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_rasterizer_desc(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_rasterizer_desc(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_DEPTH_STENCILOP_DESC`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_depth_stencilop_desc_writes_every_byte_of_its_layout()
{
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_depth_stencilop_desc(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12DepthStencilopDescLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12DepthStencilopDescLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12DepthStencilopDescLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_depth_stencilop_desc(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_depth_stencilop_desc(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_DEPTH_STENCIL_DESC`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_depth_stencil_desc_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_depth_stencil_desc(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12DepthStencilDescLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_depth_stencil_desc(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_depth_stencil_desc(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_INPUT_LAYOUT_DESC`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_input_layout_desc_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_input_layout_desc(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12InputLayoutDescLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12InputLayoutDescLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12InputLayoutDescLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_input_layout_desc(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_input_layout_desc(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `DXGI_SAMPLE_DESC`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_dxgi_common_dxgi_sample_desc_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_dxgi_common_dxgi_sample_desc(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDxgiCommonDxgiSampleDescLayout>()],
    );
    let mut over_zeros = [u8::MIN; size_of::<WindowsWin32GraphicsDxgiCommonDxgiSampleDescLayout>()];
    let mut over_ones = [u8::MAX; size_of::<WindowsWin32GraphicsDxgiCommonDxgiSampleDescLayout>()];
    encode_windows_win32_graphics_dxgi_common_dxgi_sample_desc(&value, &mut over_zeros);
    encode_windows_win32_graphics_dxgi_common_dxgi_sample_desc(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_CACHED_PIPELINE_STATE`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_cached_pipeline_state_writes_every_byte_of_its_layout()
{
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_cached_pipeline_state(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12CachedPipelineStateLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12CachedPipelineStateLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12CachedPipelineStateLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_cached_pipeline_state(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_cached_pipeline_state(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_BUFFER_SRV`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_buffer_srv_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_buffer_srv(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12BufferSrvLayout>()],
    );
    let mut over_zeros = [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12BufferSrvLayout>()];
    let mut over_ones = [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12BufferSrvLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_buffer_srv(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_buffer_srv(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_TEX1D_SRV`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_tex_1d_srv_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_tex_1d_srv(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex1dSrvLayout>()],
    );
    let mut over_zeros = [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex1dSrvLayout>()];
    let mut over_ones = [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex1dSrvLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_tex_1d_srv(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_tex_1d_srv(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_TEX1D_ARRAY_SRV`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_tex_1d_array_srv_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_tex_1d_array_srv(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex1dArraySrvLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex1dArraySrvLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex1dArraySrvLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_tex_1d_array_srv(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_tex_1d_array_srv(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_TEX2D_SRV`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_tex_2d_srv_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_tex_2d_srv(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dSrvLayout>()],
    );
    let mut over_zeros = [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dSrvLayout>()];
    let mut over_ones = [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dSrvLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2d_srv(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2d_srv(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_TEX2D_ARRAY_SRV`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_tex_2d_array_srv_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_tex_2d_array_srv(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dArraySrvLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dArraySrvLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dArraySrvLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2d_array_srv(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2d_array_srv(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_TEX2DMS_SRV`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_srv_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_srv(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dmsSrvLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dmsSrvLayout>()];
    let mut over_ones = [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dmsSrvLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_srv(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_srv(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_TEX2DMS_ARRAY_SRV`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_array_srv_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_array_srv(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dmsArraySrvLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dmsArraySrvLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dmsArraySrvLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_array_srv(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_array_srv(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_TEX3D_SRV`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_tex_3d_srv_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_tex_3d_srv(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex3dSrvLayout>()],
    );
    let mut over_zeros = [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex3dSrvLayout>()];
    let mut over_ones = [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex3dSrvLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_tex_3d_srv(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_tex_3d_srv(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_TEXCUBE_SRV`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_texcube_srv_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_texcube_srv(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12TexcubeSrvLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12TexcubeSrvLayout>()];
    let mut over_ones = [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12TexcubeSrvLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_texcube_srv(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_texcube_srv(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_TEXCUBE_ARRAY_SRV`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_texcube_array_srv_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_texcube_array_srv(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12TexcubeArraySrvLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12TexcubeArraySrvLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12TexcubeArraySrvLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_texcube_array_srv(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_texcube_array_srv(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_RAYTRACING_ACCELERATION_STRUCTURE_SRV`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_raytracing_acceleration_structure_srv_writes_every_byte_of_its_layout()
 {
    let value =
        decode_windows_win32_graphics_direct_3d12_d_3d12_raytracing_acceleration_structure_srv(
            &[u8::MAX;
                size_of::<
                    WindowsWin32GraphicsDirect3d12D3d12RaytracingAccelerationStructureSrvLayout,
                >()],
        );
    let mut over_zeros = [u8::MIN;
        size_of::<WindowsWin32GraphicsDirect3d12D3d12RaytracingAccelerationStructureSrvLayout>()];
    let mut over_ones = [u8::MAX;
        size_of::<WindowsWin32GraphicsDirect3d12D3d12RaytracingAccelerationStructureSrvLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_raytracing_acceleration_structure_srv(
        &value,
        &mut over_zeros,
    );
    encode_windows_win32_graphics_direct_3d12_d_3d12_raytracing_acceleration_structure_srv(
        &value,
        &mut over_ones,
    );
    assert_eq!(over_zeros, over_ones);
}

/// `_Anonymous_e__Union`: each member alone, the others zero, is the member written, whichever of its bytes is not zero; of two, the one
/// that covers the more bytes, or the one declared first.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_shader_resource_view_desc_anonymous_writes_each_member_alone()
{
    const SIZE: usize =
        size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>();
    let written = |value| {
        let mut bytes = [u8::MIN; SIZE];
        encode_windows_win32_graphics_direct_3d12_shader_resource_view_desc_anonymous(
            &value, &mut bytes,
        );
        decode_windows_win32_graphics_direct_3d12_shader_resource_view_desc_anonymous(&bytes)
    };
    let pattern: [u8; SIZE] = core::array::from_fn(|at| u8::try_from(at % 126 + 1).unwrap_or(1));
    let one_byte = |place| core::array::from_fn(|at| u8::from(at == place));
    let zero = decode_windows_win32_graphics_direct_3d12_shader_resource_view_desc_anonymous(
        &[u8::MIN; SIZE],
    );
    for bytes in core::iter::once(pattern).chain((0..SIZE).map(one_byte)) {
        let full =
            decode_windows_win32_graphics_direct_3d12_shader_resource_view_desc_anonymous(&bytes);
        assert_eq!(
            written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
                buffer: full.buffer,
                ..zero
            })
            .buffer,
            full.buffer,
            "_Anonymous_e__Union member buffer alone, of {bytes:?}"
        );
        assert_eq!(
            written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
                texture_1d: full.texture_1d,
                ..zero
            })
            .texture_1d,
            full.texture_1d,
            "_Anonymous_e__Union member texture_1d alone, of {bytes:?}"
        );
        assert_eq!(
            written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
                texture_1d_array: full.texture_1d_array,
                ..zero
            })
            .texture_1d_array,
            full.texture_1d_array,
            "_Anonymous_e__Union member texture_1d_array alone, of {bytes:?}"
        );
        assert_eq!(
            written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
                texture_2d: full.texture_2d,
                ..zero
            })
            .texture_2d,
            full.texture_2d,
            "_Anonymous_e__Union member texture_2d alone, of {bytes:?}"
        );
        assert_eq!(
            written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
                texture_2d_array: full.texture_2d_array,
                ..zero
            })
            .texture_2d_array,
            full.texture_2d_array,
            "_Anonymous_e__Union member texture_2d_array alone, of {bytes:?}"
        );
        assert_eq!(
            written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
                texture_2dms: full.texture_2dms,
                ..zero
            })
            .texture_2dms,
            full.texture_2dms,
            "_Anonymous_e__Union member texture_2dms alone, of {bytes:?}"
        );
        assert_eq!(
            written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
                texture_2dms_array: full.texture_2dms_array,
                ..zero
            })
            .texture_2dms_array,
            full.texture_2dms_array,
            "_Anonymous_e__Union member texture_2dms_array alone, of {bytes:?}"
        );
        assert_eq!(
            written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
                texture_3d: full.texture_3d,
                ..zero
            })
            .texture_3d,
            full.texture_3d,
            "_Anonymous_e__Union member texture_3d alone, of {bytes:?}"
        );
        assert_eq!(
            written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
                texture_cube: full.texture_cube,
                ..zero
            })
            .texture_cube,
            full.texture_cube,
            "_Anonymous_e__Union member texture_cube alone, of {bytes:?}"
        );
        assert_eq!(
            written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
                texture_cube_array: full.texture_cube_array,
                ..zero
            })
            .texture_cube_array,
            full.texture_cube_array,
            "_Anonymous_e__Union member texture_cube_array alone, of {bytes:?}"
        );
        assert_eq!(
            written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
                raytracing_acceleration_structure: full.raytracing_acceleration_structure,
                ..zero
            })
            .raytracing_acceleration_structure,
            full.raytracing_acceleration_structure,
            "_Anonymous_e__Union member raytracing_acceleration_structure alone, of {bytes:?}"
        );
        assert_eq!(
            written(full),
            full,
            "_Anonymous_e__Union every member, of {bytes:?}"
        );
    }
    let full =
        decode_windows_win32_graphics_direct_3d12_shader_resource_view_desc_anonymous(&pattern);
    let ones = decode_windows_win32_graphics_direct_3d12_shader_resource_view_desc_anonymous(
        &[u8::MAX; SIZE],
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            buffer: full.buffer,
            texture_1d: ones.texture_1d,
            ..zero
        })
        .buffer,
        full.buffer,
        "_Anonymous_e__Union buffer before texture_1d"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            buffer: full.buffer,
            texture_1d_array: ones.texture_1d_array,
            ..zero
        })
        .buffer,
        full.buffer,
        "_Anonymous_e__Union buffer before texture_1d_array"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            buffer: full.buffer,
            texture_2d: ones.texture_2d,
            ..zero
        })
        .buffer,
        full.buffer,
        "_Anonymous_e__Union buffer before texture_2d"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_2d_array: full.texture_2d_array,
            buffer: ones.buffer,
            ..zero
        })
        .texture_2d_array,
        full.texture_2d_array,
        "_Anonymous_e__Union texture_2d_array before buffer"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            buffer: full.buffer,
            texture_2dms: ones.texture_2dms,
            ..zero
        })
        .buffer,
        full.buffer,
        "_Anonymous_e__Union buffer before texture_2dms"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            buffer: full.buffer,
            texture_2dms_array: ones.texture_2dms_array,
            ..zero
        })
        .buffer,
        full.buffer,
        "_Anonymous_e__Union buffer before texture_2dms_array"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            buffer: full.buffer,
            texture_3d: ones.texture_3d,
            ..zero
        })
        .buffer,
        full.buffer,
        "_Anonymous_e__Union buffer before texture_3d"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            buffer: full.buffer,
            texture_cube: ones.texture_cube,
            ..zero
        })
        .buffer,
        full.buffer,
        "_Anonymous_e__Union buffer before texture_cube"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            buffer: full.buffer,
            texture_cube_array: ones.texture_cube_array,
            ..zero
        })
        .buffer,
        full.buffer,
        "_Anonymous_e__Union buffer before texture_cube_array"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            buffer: full.buffer,
            raytracing_acceleration_structure: ones.raytracing_acceleration_structure,
            ..zero
        })
        .buffer,
        full.buffer,
        "_Anonymous_e__Union buffer before raytracing_acceleration_structure"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_1d_array: full.texture_1d_array,
            texture_1d: ones.texture_1d,
            ..zero
        })
        .texture_1d_array,
        full.texture_1d_array,
        "_Anonymous_e__Union texture_1d_array before texture_1d"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_2d: full.texture_2d,
            texture_1d: ones.texture_1d,
            ..zero
        })
        .texture_2d,
        full.texture_2d,
        "_Anonymous_e__Union texture_2d before texture_1d"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_2d_array: full.texture_2d_array,
            texture_1d: ones.texture_1d,
            ..zero
        })
        .texture_2d_array,
        full.texture_2d_array,
        "_Anonymous_e__Union texture_2d_array before texture_1d"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_1d: full.texture_1d,
            texture_2dms: ones.texture_2dms,
            ..zero
        })
        .texture_1d,
        full.texture_1d,
        "_Anonymous_e__Union texture_1d before texture_2dms"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_1d: full.texture_1d,
            texture_2dms_array: ones.texture_2dms_array,
            ..zero
        })
        .texture_1d,
        full.texture_1d,
        "_Anonymous_e__Union texture_1d before texture_2dms_array"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_1d: full.texture_1d,
            texture_3d: ones.texture_3d,
            ..zero
        })
        .texture_1d,
        full.texture_1d,
        "_Anonymous_e__Union texture_1d before texture_3d"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_1d: full.texture_1d,
            texture_cube: ones.texture_cube,
            ..zero
        })
        .texture_1d,
        full.texture_1d,
        "_Anonymous_e__Union texture_1d before texture_cube"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_cube_array: full.texture_cube_array,
            texture_1d: ones.texture_1d,
            ..zero
        })
        .texture_cube_array,
        full.texture_cube_array,
        "_Anonymous_e__Union texture_cube_array before texture_1d"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_1d: full.texture_1d,
            raytracing_acceleration_structure: ones.raytracing_acceleration_structure,
            ..zero
        })
        .texture_1d,
        full.texture_1d,
        "_Anonymous_e__Union texture_1d before raytracing_acceleration_structure"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_1d_array: full.texture_1d_array,
            texture_2d: ones.texture_2d,
            ..zero
        })
        .texture_1d_array,
        full.texture_1d_array,
        "_Anonymous_e__Union texture_1d_array before texture_2d"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_2d_array: full.texture_2d_array,
            texture_1d_array: ones.texture_1d_array,
            ..zero
        })
        .texture_2d_array,
        full.texture_2d_array,
        "_Anonymous_e__Union texture_2d_array before texture_1d_array"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_1d_array: full.texture_1d_array,
            texture_2dms: ones.texture_2dms,
            ..zero
        })
        .texture_1d_array,
        full.texture_1d_array,
        "_Anonymous_e__Union texture_1d_array before texture_2dms"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_1d_array: full.texture_1d_array,
            texture_2dms_array: ones.texture_2dms_array,
            ..zero
        })
        .texture_1d_array,
        full.texture_1d_array,
        "_Anonymous_e__Union texture_1d_array before texture_2dms_array"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_1d_array: full.texture_1d_array,
            texture_3d: ones.texture_3d,
            ..zero
        })
        .texture_1d_array,
        full.texture_1d_array,
        "_Anonymous_e__Union texture_1d_array before texture_3d"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_1d_array: full.texture_1d_array,
            texture_cube: ones.texture_cube,
            ..zero
        })
        .texture_1d_array,
        full.texture_1d_array,
        "_Anonymous_e__Union texture_1d_array before texture_cube"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_1d_array: full.texture_1d_array,
            texture_cube_array: ones.texture_cube_array,
            ..zero
        })
        .texture_1d_array,
        full.texture_1d_array,
        "_Anonymous_e__Union texture_1d_array before texture_cube_array"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_1d_array: full.texture_1d_array,
            raytracing_acceleration_structure: ones.raytracing_acceleration_structure,
            ..zero
        })
        .texture_1d_array,
        full.texture_1d_array,
        "_Anonymous_e__Union texture_1d_array before raytracing_acceleration_structure"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_2d_array: full.texture_2d_array,
            texture_2d: ones.texture_2d,
            ..zero
        })
        .texture_2d_array,
        full.texture_2d_array,
        "_Anonymous_e__Union texture_2d_array before texture_2d"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_2d: full.texture_2d,
            texture_2dms: ones.texture_2dms,
            ..zero
        })
        .texture_2d,
        full.texture_2d,
        "_Anonymous_e__Union texture_2d before texture_2dms"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_2d: full.texture_2d,
            texture_2dms_array: ones.texture_2dms_array,
            ..zero
        })
        .texture_2d,
        full.texture_2d,
        "_Anonymous_e__Union texture_2d before texture_2dms_array"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_2d: full.texture_2d,
            texture_3d: ones.texture_3d,
            ..zero
        })
        .texture_2d,
        full.texture_2d,
        "_Anonymous_e__Union texture_2d before texture_3d"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_2d: full.texture_2d,
            texture_cube: ones.texture_cube,
            ..zero
        })
        .texture_2d,
        full.texture_2d,
        "_Anonymous_e__Union texture_2d before texture_cube"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_cube_array: full.texture_cube_array,
            texture_2d: ones.texture_2d,
            ..zero
        })
        .texture_cube_array,
        full.texture_cube_array,
        "_Anonymous_e__Union texture_cube_array before texture_2d"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_2d: full.texture_2d,
            raytracing_acceleration_structure: ones.raytracing_acceleration_structure,
            ..zero
        })
        .texture_2d,
        full.texture_2d,
        "_Anonymous_e__Union texture_2d before raytracing_acceleration_structure"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_2d_array: full.texture_2d_array,
            texture_2dms: ones.texture_2dms,
            ..zero
        })
        .texture_2d_array,
        full.texture_2d_array,
        "_Anonymous_e__Union texture_2d_array before texture_2dms"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_2d_array: full.texture_2d_array,
            texture_2dms_array: ones.texture_2dms_array,
            ..zero
        })
        .texture_2d_array,
        full.texture_2d_array,
        "_Anonymous_e__Union texture_2d_array before texture_2dms_array"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_2d_array: full.texture_2d_array,
            texture_3d: ones.texture_3d,
            ..zero
        })
        .texture_2d_array,
        full.texture_2d_array,
        "_Anonymous_e__Union texture_2d_array before texture_3d"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_2d_array: full.texture_2d_array,
            texture_cube: ones.texture_cube,
            ..zero
        })
        .texture_2d_array,
        full.texture_2d_array,
        "_Anonymous_e__Union texture_2d_array before texture_cube"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_2d_array: full.texture_2d_array,
            texture_cube_array: ones.texture_cube_array,
            ..zero
        })
        .texture_2d_array,
        full.texture_2d_array,
        "_Anonymous_e__Union texture_2d_array before texture_cube_array"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_2d_array: full.texture_2d_array,
            raytracing_acceleration_structure: ones.raytracing_acceleration_structure,
            ..zero
        })
        .texture_2d_array,
        full.texture_2d_array,
        "_Anonymous_e__Union texture_2d_array before raytracing_acceleration_structure"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_2dms_array: full.texture_2dms_array,
            texture_2dms: ones.texture_2dms,
            ..zero
        })
        .texture_2dms_array,
        full.texture_2dms_array,
        "_Anonymous_e__Union texture_2dms_array before texture_2dms"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_3d: full.texture_3d,
            texture_2dms: ones.texture_2dms,
            ..zero
        })
        .texture_3d,
        full.texture_3d,
        "_Anonymous_e__Union texture_3d before texture_2dms"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_cube: full.texture_cube,
            texture_2dms: ones.texture_2dms,
            ..zero
        })
        .texture_cube,
        full.texture_cube,
        "_Anonymous_e__Union texture_cube before texture_2dms"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_cube_array: full.texture_cube_array,
            texture_2dms: ones.texture_2dms,
            ..zero
        })
        .texture_cube_array,
        full.texture_cube_array,
        "_Anonymous_e__Union texture_cube_array before texture_2dms"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            raytracing_acceleration_structure: full.raytracing_acceleration_structure,
            texture_2dms: ones.texture_2dms,
            ..zero
        })
        .raytracing_acceleration_structure,
        full.raytracing_acceleration_structure,
        "_Anonymous_e__Union raytracing_acceleration_structure before texture_2dms"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_3d: full.texture_3d,
            texture_2dms_array: ones.texture_2dms_array,
            ..zero
        })
        .texture_3d,
        full.texture_3d,
        "_Anonymous_e__Union texture_3d before texture_2dms_array"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_cube: full.texture_cube,
            texture_2dms_array: ones.texture_2dms_array,
            ..zero
        })
        .texture_cube,
        full.texture_cube,
        "_Anonymous_e__Union texture_cube before texture_2dms_array"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_cube_array: full.texture_cube_array,
            texture_2dms_array: ones.texture_2dms_array,
            ..zero
        })
        .texture_cube_array,
        full.texture_cube_array,
        "_Anonymous_e__Union texture_cube_array before texture_2dms_array"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_2dms_array: full.texture_2dms_array,
            raytracing_acceleration_structure: ones.raytracing_acceleration_structure,
            ..zero
        })
        .texture_2dms_array,
        full.texture_2dms_array,
        "_Anonymous_e__Union texture_2dms_array before raytracing_acceleration_structure"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_3d: full.texture_3d,
            texture_cube: ones.texture_cube,
            ..zero
        })
        .texture_3d,
        full.texture_3d,
        "_Anonymous_e__Union texture_3d before texture_cube"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_cube_array: full.texture_cube_array,
            texture_3d: ones.texture_3d,
            ..zero
        })
        .texture_cube_array,
        full.texture_cube_array,
        "_Anonymous_e__Union texture_cube_array before texture_3d"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_3d: full.texture_3d,
            raytracing_acceleration_structure: ones.raytracing_acceleration_structure,
            ..zero
        })
        .texture_3d,
        full.texture_3d,
        "_Anonymous_e__Union texture_3d before raytracing_acceleration_structure"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_cube_array: full.texture_cube_array,
            texture_cube: ones.texture_cube,
            ..zero
        })
        .texture_cube_array,
        full.texture_cube_array,
        "_Anonymous_e__Union texture_cube_array before texture_cube"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_cube: full.texture_cube,
            raytracing_acceleration_structure: ones.raytracing_acceleration_structure,
            ..zero
        })
        .texture_cube,
        full.texture_cube,
        "_Anonymous_e__Union texture_cube before raytracing_acceleration_structure"
    );
    assert_eq!(
        written(direct3d_12::structures::ShaderResourceViewDescAnonymous {
            texture_cube_array: full.texture_cube_array,
            raytracing_acceleration_structure: ones.raytracing_acceleration_structure,
            ..zero
        })
        .texture_cube_array,
        full.texture_cube_array,
        "_Anonymous_e__Union texture_cube_array before raytracing_acceleration_structure"
    );
}

/// `_Anonymous_e__Union`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_shader_resource_view_desc_anonymous_writes_every_byte_of_its_layout()
 {
    let value = decode_windows_win32_graphics_direct_3d12_shader_resource_view_desc_anonymous(
        &[u8::MAX;
            size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12ShaderResourceViewDescAnonymousLayout>()];
    encode_windows_win32_graphics_direct_3d12_shader_resource_view_desc_anonymous(
        &value,
        &mut over_zeros,
    );
    encode_windows_win32_graphics_direct_3d12_shader_resource_view_desc_anonymous(
        &value,
        &mut over_ones,
    );
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_SHADER_RESOURCE_VIEW_DESC`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_shader_resource_view_desc_writes_every_byte_of_its_layout()
 {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_shader_resource_view_desc(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12ShaderResourceViewDescLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12ShaderResourceViewDescLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12ShaderResourceViewDescLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_shader_resource_view_desc(
        &value,
        &mut over_zeros,
    );
    encode_windows_win32_graphics_direct_3d12_d_3d12_shader_resource_view_desc(
        &value,
        &mut over_ones,
    );
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_BUFFER_RTV`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_buffer_rtv_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_buffer_rtv(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12BufferRtvLayout>()],
    );
    let mut over_zeros = [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12BufferRtvLayout>()];
    let mut over_ones = [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12BufferRtvLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_buffer_rtv(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_buffer_rtv(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_TEX1D_RTV`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_tex_1d_rtv_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_tex_1d_rtv(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex1dRtvLayout>()],
    );
    let mut over_zeros = [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex1dRtvLayout>()];
    let mut over_ones = [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex1dRtvLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_tex_1d_rtv(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_tex_1d_rtv(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_TEX1D_ARRAY_RTV`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_tex_1d_array_rtv_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_tex_1d_array_rtv(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex1dArrayRtvLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex1dArrayRtvLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex1dArrayRtvLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_tex_1d_array_rtv(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_tex_1d_array_rtv(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_TEX2D_RTV`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_tex_2d_rtv_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_tex_2d_rtv(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dRtvLayout>()],
    );
    let mut over_zeros = [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dRtvLayout>()];
    let mut over_ones = [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dRtvLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2d_rtv(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2d_rtv(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_TEX2D_ARRAY_RTV`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_tex_2d_array_rtv_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_tex_2d_array_rtv(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dArrayRtvLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dArrayRtvLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dArrayRtvLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2d_array_rtv(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2d_array_rtv(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_TEX2DMS_RTV`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_rtv_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_rtv(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dmsRtvLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dmsRtvLayout>()];
    let mut over_ones = [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dmsRtvLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_rtv(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_rtv(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_TEX2DMS_ARRAY_RTV`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_array_rtv_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_array_rtv(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dmsArrayRtvLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dmsArrayRtvLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex2dmsArrayRtvLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_array_rtv(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_tex_2dms_array_rtv(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_TEX3D_RTV`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_tex_3d_rtv_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_tex_3d_rtv(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex3dRtvLayout>()],
    );
    let mut over_zeros = [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex3dRtvLayout>()];
    let mut over_ones = [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12Tex3dRtvLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_tex_3d_rtv(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_tex_3d_rtv(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `_Anonymous_e__Union`: each member alone, the others zero, is the member written, whichever of its bytes is not zero; of two, the one
/// that covers the more bytes, or the one declared first.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_render_target_view_desc_anonymous_writes_each_member_alone() {
    const SIZE: usize =
        size_of::<WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout>();
    let written = |value| {
        let mut bytes = [u8::MIN; SIZE];
        encode_windows_win32_graphics_direct_3d12_render_target_view_desc_anonymous(
            &value, &mut bytes,
        );
        decode_windows_win32_graphics_direct_3d12_render_target_view_desc_anonymous(&bytes)
    };
    let pattern: [u8; SIZE] = core::array::from_fn(|at| u8::try_from(at % 126 + 1).unwrap_or(1));
    let one_byte = |place| core::array::from_fn(|at| u8::from(at == place));
    let zero = decode_windows_win32_graphics_direct_3d12_render_target_view_desc_anonymous(
        &[u8::MIN; SIZE],
    );
    for bytes in core::iter::once(pattern).chain((0..SIZE).map(one_byte)) {
        let full =
            decode_windows_win32_graphics_direct_3d12_render_target_view_desc_anonymous(&bytes);
        assert_eq!(
            written(direct3d_12::structures::RenderTargetViewDescAnonymous {
                buffer: full.buffer,
                ..zero
            })
            .buffer,
            full.buffer,
            "_Anonymous_e__Union member buffer alone, of {bytes:?}"
        );
        assert_eq!(
            written(direct3d_12::structures::RenderTargetViewDescAnonymous {
                texture_1d: full.texture_1d,
                ..zero
            })
            .texture_1d,
            full.texture_1d,
            "_Anonymous_e__Union member texture_1d alone, of {bytes:?}"
        );
        assert_eq!(
            written(direct3d_12::structures::RenderTargetViewDescAnonymous {
                texture_1d_array: full.texture_1d_array,
                ..zero
            })
            .texture_1d_array,
            full.texture_1d_array,
            "_Anonymous_e__Union member texture_1d_array alone, of {bytes:?}"
        );
        assert_eq!(
            written(direct3d_12::structures::RenderTargetViewDescAnonymous {
                texture_2d: full.texture_2d,
                ..zero
            })
            .texture_2d,
            full.texture_2d,
            "_Anonymous_e__Union member texture_2d alone, of {bytes:?}"
        );
        assert_eq!(
            written(direct3d_12::structures::RenderTargetViewDescAnonymous {
                texture_2d_array: full.texture_2d_array,
                ..zero
            })
            .texture_2d_array,
            full.texture_2d_array,
            "_Anonymous_e__Union member texture_2d_array alone, of {bytes:?}"
        );
        assert_eq!(
            written(direct3d_12::structures::RenderTargetViewDescAnonymous {
                texture_2dms: full.texture_2dms,
                ..zero
            })
            .texture_2dms,
            full.texture_2dms,
            "_Anonymous_e__Union member texture_2dms alone, of {bytes:?}"
        );
        assert_eq!(
            written(direct3d_12::structures::RenderTargetViewDescAnonymous {
                texture_2dms_array: full.texture_2dms_array,
                ..zero
            })
            .texture_2dms_array,
            full.texture_2dms_array,
            "_Anonymous_e__Union member texture_2dms_array alone, of {bytes:?}"
        );
        assert_eq!(
            written(direct3d_12::structures::RenderTargetViewDescAnonymous {
                texture_3d: full.texture_3d,
                ..zero
            })
            .texture_3d,
            full.texture_3d,
            "_Anonymous_e__Union member texture_3d alone, of {bytes:?}"
        );
        assert_eq!(
            written(full),
            full,
            "_Anonymous_e__Union every member, of {bytes:?}"
        );
    }
    let full =
        decode_windows_win32_graphics_direct_3d12_render_target_view_desc_anonymous(&pattern);
    let ones = decode_windows_win32_graphics_direct_3d12_render_target_view_desc_anonymous(
        &[u8::MAX; SIZE],
    );
    assert_eq!(
        written(direct3d_12::structures::RenderTargetViewDescAnonymous {
            buffer: full.buffer,
            texture_1d: ones.texture_1d,
            ..zero
        })
        .buffer,
        full.buffer,
        "_Anonymous_e__Union buffer before texture_1d"
    );
    assert_eq!(
        written(direct3d_12::structures::RenderTargetViewDescAnonymous {
            buffer: full.buffer,
            texture_1d_array: ones.texture_1d_array,
            ..zero
        })
        .buffer,
        full.buffer,
        "_Anonymous_e__Union buffer before texture_1d_array"
    );
    assert_eq!(
        written(direct3d_12::structures::RenderTargetViewDescAnonymous {
            buffer: full.buffer,
            texture_2d: ones.texture_2d,
            ..zero
        })
        .buffer,
        full.buffer,
        "_Anonymous_e__Union buffer before texture_2d"
    );
    assert_eq!(
        written(direct3d_12::structures::RenderTargetViewDescAnonymous {
            texture_2d_array: full.texture_2d_array,
            buffer: ones.buffer,
            ..zero
        })
        .texture_2d_array,
        full.texture_2d_array,
        "_Anonymous_e__Union texture_2d_array before buffer"
    );
    assert_eq!(
        written(direct3d_12::structures::RenderTargetViewDescAnonymous {
            buffer: full.buffer,
            texture_2dms: ones.texture_2dms,
            ..zero
        })
        .buffer,
        full.buffer,
        "_Anonymous_e__Union buffer before texture_2dms"
    );
    assert_eq!(
        written(direct3d_12::structures::RenderTargetViewDescAnonymous {
            buffer: full.buffer,
            texture_2dms_array: ones.texture_2dms_array,
            ..zero
        })
        .buffer,
        full.buffer,
        "_Anonymous_e__Union buffer before texture_2dms_array"
    );
    assert_eq!(
        written(direct3d_12::structures::RenderTargetViewDescAnonymous {
            buffer: full.buffer,
            texture_3d: ones.texture_3d,
            ..zero
        })
        .buffer,
        full.buffer,
        "_Anonymous_e__Union buffer before texture_3d"
    );
    assert_eq!(
        written(direct3d_12::structures::RenderTargetViewDescAnonymous {
            texture_1d_array: full.texture_1d_array,
            texture_1d: ones.texture_1d,
            ..zero
        })
        .texture_1d_array,
        full.texture_1d_array,
        "_Anonymous_e__Union texture_1d_array before texture_1d"
    );
    assert_eq!(
        written(direct3d_12::structures::RenderTargetViewDescAnonymous {
            texture_2d: full.texture_2d,
            texture_1d: ones.texture_1d,
            ..zero
        })
        .texture_2d,
        full.texture_2d,
        "_Anonymous_e__Union texture_2d before texture_1d"
    );
    assert_eq!(
        written(direct3d_12::structures::RenderTargetViewDescAnonymous {
            texture_2d_array: full.texture_2d_array,
            texture_1d: ones.texture_1d,
            ..zero
        })
        .texture_2d_array,
        full.texture_2d_array,
        "_Anonymous_e__Union texture_2d_array before texture_1d"
    );
    assert_eq!(
        written(direct3d_12::structures::RenderTargetViewDescAnonymous {
            texture_1d: full.texture_1d,
            texture_2dms: ones.texture_2dms,
            ..zero
        })
        .texture_1d,
        full.texture_1d,
        "_Anonymous_e__Union texture_1d before texture_2dms"
    );
    assert_eq!(
        written(direct3d_12::structures::RenderTargetViewDescAnonymous {
            texture_2dms_array: full.texture_2dms_array,
            texture_1d: ones.texture_1d,
            ..zero
        })
        .texture_2dms_array,
        full.texture_2dms_array,
        "_Anonymous_e__Union texture_2dms_array before texture_1d"
    );
    assert_eq!(
        written(direct3d_12::structures::RenderTargetViewDescAnonymous {
            texture_3d: full.texture_3d,
            texture_1d: ones.texture_1d,
            ..zero
        })
        .texture_3d,
        full.texture_3d,
        "_Anonymous_e__Union texture_3d before texture_1d"
    );
    assert_eq!(
        written(direct3d_12::structures::RenderTargetViewDescAnonymous {
            texture_1d_array: full.texture_1d_array,
            texture_2d: ones.texture_2d,
            ..zero
        })
        .texture_1d_array,
        full.texture_1d_array,
        "_Anonymous_e__Union texture_1d_array before texture_2d"
    );
    assert_eq!(
        written(direct3d_12::structures::RenderTargetViewDescAnonymous {
            texture_2d_array: full.texture_2d_array,
            texture_1d_array: ones.texture_1d_array,
            ..zero
        })
        .texture_2d_array,
        full.texture_2d_array,
        "_Anonymous_e__Union texture_2d_array before texture_1d_array"
    );
    assert_eq!(
        written(direct3d_12::structures::RenderTargetViewDescAnonymous {
            texture_1d_array: full.texture_1d_array,
            texture_2dms: ones.texture_2dms,
            ..zero
        })
        .texture_1d_array,
        full.texture_1d_array,
        "_Anonymous_e__Union texture_1d_array before texture_2dms"
    );
    assert_eq!(
        written(direct3d_12::structures::RenderTargetViewDescAnonymous {
            texture_1d_array: full.texture_1d_array,
            texture_2dms_array: ones.texture_2dms_array,
            ..zero
        })
        .texture_1d_array,
        full.texture_1d_array,
        "_Anonymous_e__Union texture_1d_array before texture_2dms_array"
    );
    assert_eq!(
        written(direct3d_12::structures::RenderTargetViewDescAnonymous {
            texture_1d_array: full.texture_1d_array,
            texture_3d: ones.texture_3d,
            ..zero
        })
        .texture_1d_array,
        full.texture_1d_array,
        "_Anonymous_e__Union texture_1d_array before texture_3d"
    );
    assert_eq!(
        written(direct3d_12::structures::RenderTargetViewDescAnonymous {
            texture_2d_array: full.texture_2d_array,
            texture_2d: ones.texture_2d,
            ..zero
        })
        .texture_2d_array,
        full.texture_2d_array,
        "_Anonymous_e__Union texture_2d_array before texture_2d"
    );
    assert_eq!(
        written(direct3d_12::structures::RenderTargetViewDescAnonymous {
            texture_2d: full.texture_2d,
            texture_2dms: ones.texture_2dms,
            ..zero
        })
        .texture_2d,
        full.texture_2d,
        "_Anonymous_e__Union texture_2d before texture_2dms"
    );
    assert_eq!(
        written(direct3d_12::structures::RenderTargetViewDescAnonymous {
            texture_2d: full.texture_2d,
            texture_2dms_array: ones.texture_2dms_array,
            ..zero
        })
        .texture_2d,
        full.texture_2d,
        "_Anonymous_e__Union texture_2d before texture_2dms_array"
    );
    assert_eq!(
        written(direct3d_12::structures::RenderTargetViewDescAnonymous {
            texture_3d: full.texture_3d,
            texture_2d: ones.texture_2d,
            ..zero
        })
        .texture_3d,
        full.texture_3d,
        "_Anonymous_e__Union texture_3d before texture_2d"
    );
    assert_eq!(
        written(direct3d_12::structures::RenderTargetViewDescAnonymous {
            texture_2d_array: full.texture_2d_array,
            texture_2dms: ones.texture_2dms,
            ..zero
        })
        .texture_2d_array,
        full.texture_2d_array,
        "_Anonymous_e__Union texture_2d_array before texture_2dms"
    );
    assert_eq!(
        written(direct3d_12::structures::RenderTargetViewDescAnonymous {
            texture_2d_array: full.texture_2d_array,
            texture_2dms_array: ones.texture_2dms_array,
            ..zero
        })
        .texture_2d_array,
        full.texture_2d_array,
        "_Anonymous_e__Union texture_2d_array before texture_2dms_array"
    );
    assert_eq!(
        written(direct3d_12::structures::RenderTargetViewDescAnonymous {
            texture_2d_array: full.texture_2d_array,
            texture_3d: ones.texture_3d,
            ..zero
        })
        .texture_2d_array,
        full.texture_2d_array,
        "_Anonymous_e__Union texture_2d_array before texture_3d"
    );
    assert_eq!(
        written(direct3d_12::structures::RenderTargetViewDescAnonymous {
            texture_2dms_array: full.texture_2dms_array,
            texture_2dms: ones.texture_2dms,
            ..zero
        })
        .texture_2dms_array,
        full.texture_2dms_array,
        "_Anonymous_e__Union texture_2dms_array before texture_2dms"
    );
    assert_eq!(
        written(direct3d_12::structures::RenderTargetViewDescAnonymous {
            texture_3d: full.texture_3d,
            texture_2dms: ones.texture_2dms,
            ..zero
        })
        .texture_3d,
        full.texture_3d,
        "_Anonymous_e__Union texture_3d before texture_2dms"
    );
    assert_eq!(
        written(direct3d_12::structures::RenderTargetViewDescAnonymous {
            texture_3d: full.texture_3d,
            texture_2dms_array: ones.texture_2dms_array,
            ..zero
        })
        .texture_3d,
        full.texture_3d,
        "_Anonymous_e__Union texture_3d before texture_2dms_array"
    );
}

/// `_Anonymous_e__Union`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_render_target_view_desc_anonymous_writes_every_byte_of_its_layout()
 {
    let value = decode_windows_win32_graphics_direct_3d12_render_target_view_desc_anonymous(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12RenderTargetViewDescAnonymousLayout>()];
    encode_windows_win32_graphics_direct_3d12_render_target_view_desc_anonymous(
        &value,
        &mut over_zeros,
    );
    encode_windows_win32_graphics_direct_3d12_render_target_view_desc_anonymous(
        &value,
        &mut over_ones,
    );
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_RENDER_TARGET_VIEW_DESC`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_render_target_view_desc_writes_every_byte_of_its_layout()
 {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_render_target_view_desc(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12RenderTargetViewDescLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12RenderTargetViewDescLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12RenderTargetViewDescLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_render_target_view_desc(
        &value,
        &mut over_zeros,
    );
    encode_windows_win32_graphics_direct_3d12_d_3d12_render_target_view_desc(
        &value,
        &mut over_ones,
    );
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_HEAP_PROPERTIES`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_heap_properties_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_heap_properties(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12HeapPropertiesLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12HeapPropertiesLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12HeapPropertiesLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_heap_properties(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_heap_properties(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_RESOURCE_DESC`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_resource_desc_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_resource_desc(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12ResourceDescLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_resource_desc(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_resource_desc(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_DEPTH_STENCIL_VALUE`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_depth_stencil_value_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_depth_stencil_value(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12DepthStencilValueLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12DepthStencilValueLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12DepthStencilValueLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_depth_stencil_value(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_depth_stencil_value(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `_Anonymous_e__Union`: each member alone, the others zero, is the member written, whichever of its bytes is not zero; of two, the one
/// that covers the more bytes, or the one declared first.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_clear_value_anonymous_writes_each_member_alone() {
    const SIZE: usize = size_of::<WindowsWin32GraphicsDirect3d12ClearValueAnonymousLayout>();
    let written = |value| {
        let mut bytes = [u8::MIN; SIZE];
        encode_windows_win32_graphics_direct_3d12_clear_value_anonymous(&value, &mut bytes);
        decode_windows_win32_graphics_direct_3d12_clear_value_anonymous(&bytes)
    };
    let pattern: [u8; SIZE] = core::array::from_fn(|at| u8::try_from(at % 126 + 1).unwrap_or(1));
    let one_byte = |place| core::array::from_fn(|at| u8::from(at == place));
    let zero = decode_windows_win32_graphics_direct_3d12_clear_value_anonymous(&[u8::MIN; SIZE]);
    for bytes in core::iter::once(pattern).chain((0..SIZE).map(one_byte)) {
        let full = decode_windows_win32_graphics_direct_3d12_clear_value_anonymous(&bytes);
        assert_eq!(
            written(direct3d_12::structures::ClearValueAnonymous {
                color: full.color,
                ..zero
            })
            .color,
            full.color,
            "_Anonymous_e__Union member color alone, of {bytes:?}"
        );
        assert_eq!(
            written(direct3d_12::structures::ClearValueAnonymous {
                depth_stencil: full.depth_stencil,
                ..zero
            })
            .depth_stencil,
            full.depth_stencil,
            "_Anonymous_e__Union member depth_stencil alone, of {bytes:?}"
        );
        assert_eq!(
            written(full),
            full,
            "_Anonymous_e__Union every member, of {bytes:?}"
        );
    }
    let full = decode_windows_win32_graphics_direct_3d12_clear_value_anonymous(&pattern);
    let ones = decode_windows_win32_graphics_direct_3d12_clear_value_anonymous(&[u8::MAX; SIZE]);
    assert_eq!(
        written(direct3d_12::structures::ClearValueAnonymous {
            color: full.color,
            depth_stencil: ones.depth_stencil
        })
        .color,
        full.color,
        "_Anonymous_e__Union color before depth_stencil"
    );
}

/// `_Anonymous_e__Union`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_clear_value_anonymous_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_clear_value_anonymous(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12ClearValueAnonymousLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12ClearValueAnonymousLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12ClearValueAnonymousLayout>()];
    encode_windows_win32_graphics_direct_3d12_clear_value_anonymous(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_clear_value_anonymous(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_CLEAR_VALUE`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_clear_value_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_clear_value(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12ClearValueLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12ClearValueLayout>()];
    let mut over_ones = [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12ClearValueLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_clear_value(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_clear_value(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_SUBRESOURCE_FOOTPRINT`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_subresource_footprint_writes_every_byte_of_its_layout()
{
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_subresource_footprint(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12SubresourceFootprintLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12SubresourceFootprintLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12SubresourceFootprintLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_subresource_footprint(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_subresource_footprint(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_PLACED_SUBRESOURCE_FOOTPRINT`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_placed_subresource_footprint_writes_every_byte_of_its_layout()
 {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_placed_subresource_footprint(
        &[u8::MAX;
            size_of::<WindowsWin32GraphicsDirect3d12D3d12PlacedSubresourceFootprintLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12PlacedSubresourceFootprintLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12PlacedSubresourceFootprintLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_placed_subresource_footprint(
        &value,
        &mut over_zeros,
    );
    encode_windows_win32_graphics_direct_3d12_d_3d12_placed_subresource_footprint(
        &value,
        &mut over_ones,
    );
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_QUERY_HEAP_DESC`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_query_heap_desc_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_query_heap_desc(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12QueryHeapDescLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12QueryHeapDescLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12QueryHeapDescLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_query_heap_desc(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_query_heap_desc(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `_Anonymous_e__Union`: each member alone, the others zero, is the member written, whichever of its bytes is not zero; of two, the one
/// that covers the more bytes, or the one declared first.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_texture_copy_location_anonymous_writes_each_member_alone() {
    const SIZE: usize =
        size_of::<WindowsWin32GraphicsDirect3d12TextureCopyLocationAnonymousLayout>();
    let written = |value| {
        let mut bytes = [u8::MIN; SIZE];
        encode_windows_win32_graphics_direct_3d12_texture_copy_location_anonymous(
            &value, &mut bytes,
        );
        decode_windows_win32_graphics_direct_3d12_texture_copy_location_anonymous(&bytes)
    };
    let pattern: [u8; SIZE] = core::array::from_fn(|at| u8::try_from(at % 126 + 1).unwrap_or(1));
    let one_byte = |place| core::array::from_fn(|at| u8::from(at == place));
    let zero =
        decode_windows_win32_graphics_direct_3d12_texture_copy_location_anonymous(&[u8::MIN; SIZE]);
    for bytes in core::iter::once(pattern).chain((0..SIZE).map(one_byte)) {
        let full =
            decode_windows_win32_graphics_direct_3d12_texture_copy_location_anonymous(&bytes);
        assert_eq!(
            written(direct3d_12::structures::TextureCopyLocationAnonymous {
                placed_footprint: full.placed_footprint,
                ..zero
            })
            .placed_footprint,
            full.placed_footprint,
            "_Anonymous_e__Union member placed_footprint alone, of {bytes:?}"
        );
        assert_eq!(
            written(direct3d_12::structures::TextureCopyLocationAnonymous {
                subresource_index: full.subresource_index,
                ..zero
            })
            .subresource_index,
            full.subresource_index,
            "_Anonymous_e__Union member subresource_index alone, of {bytes:?}"
        );
        assert_eq!(
            written(full),
            full,
            "_Anonymous_e__Union every member, of {bytes:?}"
        );
    }
    let full = decode_windows_win32_graphics_direct_3d12_texture_copy_location_anonymous(&pattern);
    let ones =
        decode_windows_win32_graphics_direct_3d12_texture_copy_location_anonymous(&[u8::MAX; SIZE]);
    assert_eq!(
        written(direct3d_12::structures::TextureCopyLocationAnonymous {
            placed_footprint: full.placed_footprint,
            subresource_index: ones.subresource_index
        })
        .placed_footprint,
        full.placed_footprint,
        "_Anonymous_e__Union placed_footprint before subresource_index"
    );
}

/// `_Anonymous_e__Union`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_texture_copy_location_anonymous_writes_every_byte_of_its_layout()
 {
    let value = decode_windows_win32_graphics_direct_3d12_texture_copy_location_anonymous(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12TextureCopyLocationAnonymousLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12TextureCopyLocationAnonymousLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12TextureCopyLocationAnonymousLayout>()];
    encode_windows_win32_graphics_direct_3d12_texture_copy_location_anonymous(
        &value,
        &mut over_zeros,
    );
    encode_windows_win32_graphics_direct_3d12_texture_copy_location_anonymous(
        &value,
        &mut over_ones,
    );
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_BOX`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_box_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_box(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12BoxLayout>()],
    );
    let mut over_zeros = [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12BoxLayout>()];
    let mut over_ones = [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12BoxLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_box(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_box(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_INDEX_BUFFER_VIEW`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_index_buffer_view_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_index_buffer_view(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12IndexBufferViewLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12IndexBufferViewLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12IndexBufferViewLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_index_buffer_view(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_index_buffer_view(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_VERTEX_BUFFER_VIEW`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_vertex_buffer_view_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_vertex_buffer_view(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12VertexBufferViewLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12VertexBufferViewLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12VertexBufferViewLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_vertex_buffer_view(&value, &mut over_zeros);
    encode_windows_win32_graphics_direct_3d12_d_3d12_vertex_buffer_view(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}

/// `D3D12_STREAM_OUTPUT_BUFFER_VIEW`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_graphics_direct_3d12_d_3d12_stream_output_buffer_view_writes_every_byte_of_its_layout()
 {
    let value = decode_windows_win32_graphics_direct_3d12_d_3d12_stream_output_buffer_view(
        &[u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12StreamOutputBufferViewLayout>()],
    );
    let mut over_zeros =
        [u8::MIN; size_of::<WindowsWin32GraphicsDirect3d12D3d12StreamOutputBufferViewLayout>()];
    let mut over_ones =
        [u8::MAX; size_of::<WindowsWin32GraphicsDirect3d12D3d12StreamOutputBufferViewLayout>()];
    encode_windows_win32_graphics_direct_3d12_d_3d12_stream_output_buffer_view(
        &value,
        &mut over_zeros,
    );
    encode_windows_win32_graphics_direct_3d12_d_3d12_stream_output_buffer_view(
        &value,
        &mut over_ones,
    );
    assert_eq!(over_zeros, over_ones);
}

/// `RECT`: every byte of its layout is written, whatever the buffer held.
#[cfg(test)]
#[test]
fn windows_win32_foundation_rect_writes_every_byte_of_its_layout() {
    let value = decode_windows_win32_foundation_rect(
        &[u8::MAX; size_of::<WindowsWin32FoundationRectLayout>()],
    );
    let mut over_zeros = [u8::MIN; size_of::<WindowsWin32FoundationRectLayout>()];
    let mut over_ones = [u8::MAX; size_of::<WindowsWin32FoundationRectLayout>()];
    encode_windows_win32_foundation_rect(&value, &mut over_zeros);
    encode_windows_win32_foundation_rect(&value, &mut over_ones);
    assert_eq!(over_zeros, over_ones);
}
