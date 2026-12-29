//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! What the suites' drives and an implementation's answers leave out, each with the reason.
//!
//! A shortage no list here names is told, and one a list names that is not found (whole.rs `differences_from`).

use super::arguments::{NO_BREAK, NO_MODULE};
use super::declared::{ID, ListOf};
use super::interfaces::key_of;
use super::said::Said;

/// What a call leaves out: its method's place, the part of its arguments or answer, and what is said of that part.
pub(crate) type Shortage<'a> = (&'a str, &'a str, Said);

/// The part of a call that is its answer.
pub(crate) const ANSWER: &str = "the answer";

/// The suites a shortage is found in, by the name their API's code gives the interface.
const GRAPHICS: &[&str] = &["directx_graphics_infrastructure"];
const DEVICES: &[&str] = &["direct3d_11"];
const OF_GRAPHICS: &[&str] = &["directx_graphics_infrastructure", "direct3d_11"];
const OF_COMMON: &[&str] = &["direct3d_11", "direct3d_12"];

const NO_MAKER: &str = "no method of these APIs hands one out: the shader compiler and the root signature's serializer do";
const RECORDED: &str = "the serving glue answers what it recorded when it made the object, and never asks the implementation";
const BY_DESCRIPTION: &str = "its length follows from a description, not from a count: the glue takes that length and no other";
const WIDE_TEXT: &str =
    "it is a text: the C caller's limit sweep holds the serving glue's limit on its length";
const FLAT: &str = "a texture of two dimensions has no depth: any other front is refused";

/// Everything a call of a suite's drives leaves out, each with the suites it is left out of and why.
pub(crate) const SHORT: &[(&[&str], Shortage<'static>, &str)] = &[
    (
        OF_COMMON,
        ("direct3d_common::Blob", "", Said::NeverMade),
        NO_MAKER,
    ),
    (
        OF_COMMON,
        ("direct3d_common::DestructionNotifier", "", Said::NeverMade),
        "no method of these APIs hands one out: it is only answered, by the other kinds",
    ),
    (
        OF_GRAPHICS,
        (
            "directx_graphics_infrastructure::Buffer",
            "",
            Said::NeverMade,
        ),
        "it is the kind an API built on this one binds, whose own kinds the suite makes",
    ),
    (
        OF_GRAPHICS,
        (
            "IDXGIInfoQueue::SetBreakOnCategory",
            "b_enable",
            Said::IsFalse,
        ),
        NO_BREAK,
    ),
    (
        OF_GRAPHICS,
        ("IDXGIInfoQueue::SetBreakOnID", "b_enable", Said::IsFalse),
        NO_BREAK,
    ),
    (
        OF_GRAPHICS,
        (
            "IDXGIInfoQueue::SetBreakOnSeverity",
            "b_enable",
            Said::IsFalse,
        ),
        NO_BREAK,
    ),
    (
        OF_GRAPHICS,
        ("IDXGISurface::GetDesc", "", Said::NotCompared),
        RECORDED,
    ),
    (
        OF_GRAPHICS,
        ("IDXGISwapChain::GetDesc", "", Said::NotCompared),
        RECORDED,
    ),
    (
        GRAPHICS,
        ("CreateDXGIFactory2", "flags", Said::IsZero),
        "the calling glue refuses the one flag there is, which asks for the debug layer",
    ),
    (
        GRAPHICS,
        ("IDXGISwapChain::GetBuffer", ANSWER, Said::IsAFailure),
        "no API that binds a buffer is there: Direct3D 11's suite gets one",
    ),
    (
        DEVICES,
        ("IDXGISwapChain::GetBuffer", ANSWER, Said::NotAsked),
        "a bound buffer is of a type DXGI gives no method to ask: the recorder's tests/hostile.rs tells which it is",
    ),
    (
        DEVICES,
        ("D3D11CreateDevice", "adapter", Said::IsNone),
        "the hardware driver takes no adapter: D3D11CreateDeviceAndSwapChain is given one",
    ),
    (
        DEVICES,
        ("D3D11CreateDevice", "software", Said::IsZero),
        NO_MODULE,
    ),
    (
        DEVICES,
        ("D3D11CreateDeviceAndSwapChain", "software", Said::IsZero),
        NO_MODULE,
    ),
    (
        DEVICES,
        (
            "ID3D11InfoQueue::SetBreakOnCategory",
            "b_enable",
            Said::IsFalse,
        ),
        NO_BREAK,
    ),
    (
        DEVICES,
        ("ID3D11InfoQueue::SetBreakOnID", "b_enable", Said::IsFalse),
        NO_BREAK,
    ),
    (
        DEVICES,
        (
            "ID3D11InfoQueue::SetBreakOnSeverity",
            "b_enable",
            Said::IsFalse,
        ),
        NO_BREAK,
    ),
    (
        DEVICES,
        ("ID3D11Asynchronous::GetDataSize", "", Said::NotCompared),
        RECORDED,
    ),
    (
        DEVICES,
        ("ID3D11Buffer::GetDesc", "", Said::NotCompared),
        RECORDED,
    ),
    (
        DEVICES,
        ("ID3D11Query::GetDesc", "", Said::NotCompared),
        RECORDED,
    ),
    (
        DEVICES,
        ("ID3D11Resource::GetType", "", Said::NotCompared),
        RECORDED,
    ),
    (
        DEVICES,
        ("ID3D11Texture1D::GetDesc", "", Said::NotCompared),
        RECORDED,
    ),
    (
        DEVICES,
        ("ID3D11Texture2D::GetDesc", "", Said::NotCompared),
        RECORDED,
    ),
    (
        DEVICES,
        ("ID3D11Texture3D::GetDesc", "", Said::NotCompared),
        RECORDED,
    ),
    (
        DEVICES,
        (
            "ID3D11Device1::OpenSharedResourceByName",
            "lp_name",
            Said::NeverLong,
        ),
        WIDE_TEXT,
    ),
    (
        DEVICES,
        (
            "ID3D11DeviceContext2::BeginEventInt",
            "label",
            Said::NeverLong,
        ),
        WIDE_TEXT,
    ),
    (
        DEVICES,
        (
            "ID3D11DeviceContext2::SetMarkerInt",
            "label",
            Said::NeverLong,
        ),
        WIDE_TEXT,
    ),
    (
        DEVICES,
        (
            "ID3DUserDefinedAnnotation::BeginEvent",
            "name",
            Said::NeverLong,
        ),
        WIDE_TEXT,
    ),
    (
        DEVICES,
        (
            "ID3DUserDefinedAnnotation::SetMarker",
            "name",
            Said::NeverLong,
        ),
        WIDE_TEXT,
    ),
    (
        DEVICES,
        (
            "ID3D11Device::CreateBuffer",
            "initial_data.sys_mem",
            Said::NeverLong,
        ),
        BY_DESCRIPTION,
    ),
    (
        DEVICES,
        (
            "ID3D11Device::CreateTexture1D",
            "initial_data",
            Said::NeverLong,
        ),
        BY_DESCRIPTION,
    ),
    (
        DEVICES,
        (
            "ID3D11Device::CreateTexture1D",
            "initial_data[].sys_mem",
            Said::NeverLong,
        ),
        BY_DESCRIPTION,
    ),
    (
        DEVICES,
        (
            "ID3D11Device::CreateTexture2D",
            "initial_data",
            Said::NeverLong,
        ),
        BY_DESCRIPTION,
    ),
    (
        DEVICES,
        (
            "ID3D11Device::CreateTexture2D",
            "initial_data[].sys_mem",
            Said::NeverLong,
        ),
        BY_DESCRIPTION,
    ),
    (
        DEVICES,
        (
            "ID3D11Device::CreateTexture3D",
            "initial_data",
            Said::NeverLong,
        ),
        BY_DESCRIPTION,
    ),
    (
        DEVICES,
        (
            "ID3D11Device::CreateTexture3D",
            "initial_data[].sys_mem",
            Said::NeverLong,
        ),
        BY_DESCRIPTION,
    ),
    (
        DEVICES,
        (
            "ID3D11DeviceContext::UpdateSubresource",
            "src_data",
            Said::NeverLong,
        ),
        BY_DESCRIPTION,
    ),
    (
        DEVICES,
        (
            "ID3D11DeviceContext1::UpdateSubresource1",
            "src_data",
            Said::NeverLong,
        ),
        BY_DESCRIPTION,
    ),
    (
        DEVICES,
        (
            "ID3D11Device::CreateTexture2D",
            "desc.sample_desc.quality",
            Said::IsZero,
        ),
        "one sample has quality 0 alone",
    ),
    (
        DEVICES,
        (
            "ID3D11Device::SetExceptionMode",
            "raise_flags",
            Said::IsZero,
        ),
        "the calling glue refuses any flag, which would raise an exception through our frames",
    ),
    (
        DEVICES,
        (
            "ID3D11DeviceContext::UpdateSubresource",
            "dst_box.front",
            Said::IsZero,
        ),
        FLAT,
    ),
    (
        DEVICES,
        (
            "ID3D11DeviceContext1::UpdateSubresource1",
            "dst_box.front",
            Said::IsZero,
        ),
        FLAT,
    ),
    (
        DEVICES,
        (
            "ID3D11Device::CreateDepthStencilView",
            "resource",
            Said::NotHeld,
        ),
        "a texture of a format a depth stencil view may have is made for the call",
    ),
    (
        DEVICES,
        (
            "ID3D11DeviceContext::Map",
            "the answer.data",
            Said::FieldNotShown,
        ),
        "the memory lent is compared by what the program reads and writes of it (the recorder's tests/lending.rs)",
    ),
];

/// The lists one parameter of the header counts, so that they are of one length: the places of the methods, and their parts.
pub(crate) const COUNTED_TOGETHER: &[(&[&str], &[&str])] = &[
    (
        &[
            "ID3D12Device::GetCopyableFootprints",
            "ID3D11DeviceContext::IAGetVertexBuffers",
        ],
        &THREE_ANSWERS,
    ),
    (
        &[
            "ID3D11DeviceContext1::VSGetConstantBuffers1",
            "ID3D11DeviceContext1::HSGetConstantBuffers1",
            "ID3D11DeviceContext1::DSGetConstantBuffers1",
            "ID3D11DeviceContext1::GSGetConstantBuffers1",
            "ID3D11DeviceContext1::PSGetConstantBuffers1",
            "ID3D11DeviceContext1::CSGetConstantBuffers1",
        ],
        &THREE_ANSWERS,
    ),
    (
        &[
            "ID3D11DeviceContext1::VSSetConstantBuffers1",
            "ID3D11DeviceContext1::HSSetConstantBuffers1",
            "ID3D11DeviceContext1::DSSetConstantBuffers1",
            "ID3D11DeviceContext1::GSSetConstantBuffers1",
            "ID3D11DeviceContext1::PSSetConstantBuffers1",
            "ID3D11DeviceContext1::CSSetConstantBuffers1",
        ],
        &["constant_buffers", "first_constant", "num_constants"],
    ),
    (
        &["ID3D11DeviceContext::IASetVertexBuffers"],
        &["vertex_buffers", "strides", "offsets"],
    ),
    (
        &["ID3D11DeviceContext::SOSetTargets"],
        &["so_targets", "offsets"],
    ),
    (
        &[
            "ID3D11DeviceContext::CSSetUnorderedAccessViews",
            "ID3D11DeviceContext::OMSetRenderTargetsAndUnorderedAccessViews",
        ],
        &["unordered_access_views", "uav_initial_counts"],
    ),
    (
        &["ID3D11DeviceContext2::UpdateTileMappings"],
        &[
            "tiled_resource_region_start_coordinates",
            "tiled_resource_region_sizes",
        ],
    ),
    (
        &["ID3D11DeviceContext2::UpdateTileMappings"],
        &[
            "range_flags",
            "tile_pool_start_offsets",
            "range_tile_counts",
        ],
    ),
    (
        &["ID3D11VideoContext3::DecoderBeginFrame1"],
        &["histogram_offsets", "histogram_buffers"],
    ),
];

/// The parts of an answer of three lists of one count.
const THREE_ANSWERS: &[&str] = &["the answer.0", "the answer.1", "the answer.2"];

/// Returns whether the lists `one` and `other` of the method at `place` are counted by one parameter (`COUNTED_TOGETHER`).
pub(crate) fn counted_together(place: &str, one: &str, other: &str) -> bool {
    COUNTED_TOGETHER.iter().any(|(of, lists)| {
        of.iter().any(|of| key_of(of) == key_of(place))
            && lists.contains(&one)
            && lists.contains(&other)
    })
}

/// Everything an implementation asked to answer otherwise answers all the same, each with the suites it does so in and why.
pub(crate) const STEADFAST: &[(&[&str], Shortage<'static>, &str)] = &[
    (
        DEVICES,
        ("D3D11CreateDevice", "the answer.1", Said::IsSomething),
        ONE_ASKED,
    ),
    (
        DEVICES,
        (
            "D3D11CreateDeviceAndSwapChain",
            "the answer.2",
            Said::IsSomething,
        ),
        ONE_ASKED,
    ),
    (
        DEVICES,
        (
            "ID3D11DeviceContext::Map",
            "the answer.data",
            Said::FieldNotShown,
        ),
        LENT,
    ),
    (
        DEVICES,
        (
            "ID3D11DeviceContext::Map",
            "the answer.row_pitch",
            Said::IsSomething,
        ),
        LENT,
    ),
    (
        DEVICES,
        (
            "ID3D11DeviceContext::Map",
            "the answer.depth_pitch",
            Said::IsSomething,
        ),
        LENT,
    ),
];

const ONE_ASKED: &str =
    "the feature level made is one of those asked for: the glue refuses any other";
const LENT: &str = "the memory lent has the pitches of its texture: the serving glue refuses shorter ones (the recorder's tests/lending.rs)";

const COMMANDS: &[&str] = &["direct3d_12"];
const OF_ONE_TYPE: &str =
    "D3D12_RESOURCE_BARRIER_TYPE_TRANSITION, which is of the member the drive passes";
const OF_THE_KIND_BOUND: &str =
    "the interface of the one kind a back buffer is of, which the trait answers without its id";

/// Everything C reads of a call by its documented name that the trait has no part for, or has otherwise, each with the suites and why.
pub(crate) const READ_BY_C_ALONE: &[(&[&str], Shortage<'static>, &str)] = &[
    (
        COMMANDS,
        (
            "ID3D12GraphicsCommandList::OMSetRenderTargets",
            "rtssinglehandletodescriptorrange=0",
            Said::ReadByCAlone,
        ),
        "the calling glue passes a list of descriptors, never a range",
    ),
    (
        COMMANDS,
        (
            "ID3D12GraphicsCommandList::ResourceBarrier",
            "barriers[0].type=0",
            Said::ReadByCAlone,
        ),
        OF_ONE_TYPE,
    ),
    (
        COMMANDS,
        (
            "ID3D12GraphicsCommandList::ResourceBarrier",
            "barriers[1].type=0",
            Said::ReadByCAlone,
        ),
        OF_ONE_TYPE,
    ),
    (
        GRAPHICS,
        (
            "IDXGISwapChain::GetBuffer",
            "riid=id 2879690461 46615 19640 168 102 188 68 215 235 31 162",
            Said::ReadByCAlone,
        ),
        OF_THE_KIND_BOUND,
    ),
    (
        DEVICES,
        (
            "IDXGISwapChain::GetBuffer",
            "riid=id 1361150545 7731 17943 156 203 77 58 67 103 231 187",
            Said::ReadByCAlone,
        ),
        OF_THE_KIND_BOUND,
    ),
    (
        DEVICES,
        (
            "ID3D11DeviceContext::Map",
            "mappedresource.data=memory",
            Said::HandedOutAlone,
        ),
        "the memory lent is compared by what the program reads and writes of it (the recorder's tests/lending.rs)",
    ),
    (
        DEVICES,
        (
            "ID3D11DeviceContext::Unmap",
            "subresource=1",
            Said::ReadByCAlone,
        ),
        "it ends the mapping the drive made of that subresource, which the serving glue does itself",
    ),
];

/// The methods that answer by their status alone whether what they are asked for was ready: S_OK, or S_FALSE where it was not.
///
/// "A return value of S_OK indicates that the data at pData is available for the calling application to access. A return value of S_FALSE indicates
/// that the data is not yet available."
/// (<https://learn.microsoft.com/windows/win32/api/d3d11/nf-d3d11-id3d11devicecontext-getdata>)
pub(crate) const READY_OR_NOT: &[&str] = &["ID3D11DeviceContext::GetData"];

/// How many elements an array that a parameter points at holds, which C's own type of the parameter does not say, by the page of its method.
///
/// Each is of the method's page at <https://learn.microsoft.com/windows/win32/api>.
pub(crate) const LENGTHS_OF_PARAMETERS: &[(&str, &str, &str)] = &[
    (
        "direct3d_11",
        "ID3D11DeviceContext::OMSetBlendState(BlendFactor)",
        "4",
    ),
    (
        "direct3d_11",
        "ID3D11DeviceContext::OMGetBlendState(BlendFactor)",
        "4",
    ),
    (
        "direct3d_11",
        "ID3D11DeviceContext::ClearRenderTargetView(ColorRGBA)",
        "4",
    ),
    (
        "direct3d_11",
        "ID3D11DeviceContext::ClearUnorderedAccessViewUint(Values)",
        "4",
    ),
    (
        "direct3d_11",
        "ID3D11DeviceContext::ClearUnorderedAccessViewFloat(Values)",
        "4",
    ),
    ("direct3d_11", "ID3D11DeviceContext1::ClearView(Color)", "4"),
    (
        "direct3d_12",
        "ID3D12GraphicsCommandList::ClearRenderTargetView(ColorRGBA)",
        "4",
    ),
];

const GROWS: &str = "it ends the list, and the list grows with each version of the SDK: the headers' is of another than the metadata's";
const NAMES_A_VERSION: &str =
    "it names a version of the SDK, and the headers are of another than the metadata's";

/// Everything a crate has otherwise than the headers it is held to, each with the suites, both values, and why the crate's is right.
pub(crate) const OTHER_THAN_THE_HEADERS: &[(&[&str], Shortage<'static>, &str)] = &[
    (
        DEVICES,
        ("D3D11_FENCE_FLAG_NONE", "0 and 1", Said::OtherThanTheHeader),
        "Microsoft's page has 0 (https://learn.microsoft.com/windows/win32/api/d3d11_3/ne-d3d11_3-d3d11_fence_flag), and so has its SDK",
    ),
    (
        DEVICES,
        (
            "D3D11_MESSAGE_ID_D3D11_MESSAGES_END",
            "2097424 and 2097423",
            Said::OtherThanTheHeader,
        ),
        GROWS,
    ),
    (
        DEVICES,
        (
            "D3D11_MESSAGE_ID_D3D11_1_MESSAGES_END",
            "3146118 and 3146084",
            Said::OtherThanTheHeader,
        ),
        GROWS,
    ),
    (
        DEVICES,
        (
            "D3D11_MESSAGE_ID_D3D11_5_MESSAGES_END",
            "3146284 and 3146285",
            Said::OtherThanTheHeader,
        ),
        GROWS,
    ),
    (
        COMMANDS,
        ("D3D12_SDK_VERSION", "614 and 602", Said::OtherThanTheHeader),
        NAMES_A_VERSION,
    ),
    (
        COMMANDS,
        (
            "D3D12_PREVIEW_SDK_VERSION",
            "714 and 702",
            Said::OtherThanTheHeader,
        ),
        NAMES_A_VERSION,
    ),
    (
        COMMANDS,
        (
            "D3D12_MESSAGE_ID_D3D12_MESSAGES_END",
            "1421 and 1280",
            Said::OtherThanTheHeader,
        ),
        GROWS,
    ),
    (
        COMMANDS,
        (
            "D3D12_PIPELINE_STATE_SUBOBJECT_TYPE_MAX_VALID",
            "29 and 26",
            Said::OtherThanTheHeader,
        ),
        GROWS,
    ),
    (
        COMMANDS,
        (
            "D3D12_STATE_SUBOBJECT_TYPE_MAX_VALID",
            "31 and 13",
            Said::OtherThanTheHeader,
        ),
        GROWS,
    ),
    (
        COMMANDS,
        (
            "D3D_HIGHEST_SHADER_MODEL",
            "105 and 103",
            Said::OtherThanTheHeader,
        ),
        GROWS,
    ),
    (
        COMMANDS,
        (
            "D3D12_RAYTRACING_ACCELERATION_STRUCTURE_SRV.Location",
            "0 and 1",
            Said::AddressOtherwise,
        ),
        "both glues refuse the one view that has it: no method served makes an acceleration structure",
    ),
    (
        COMMANDS,
        (
            "ID3D12Device::CreateCommandSignature",
            "1 and 0",
            Said::OtherThanTheHeader,
        ),
        OLDER,
    ),
    (
        COMMANDS,
        (
            "ID3D12Device::CreateUnorderedAccessView",
            "1 and 0",
            Said::OtherThanTheHeader,
        ),
        OLDER,
    ),
    (
        EVERY,
        ("DXGI_SHARED_RESOURCE_RW", "u32", Said::OfAnotherInteger),
        "the two access rights a shared resource has are among those of a DWORD (its page: IDXGIResource1::CreateSharedHandle)",
    ),
    (
        DEVICES,
        ("D3D11_CLEAR_FLAG", "u32", Said::OfAnotherInteger),
        "the one method that takes a set of it takes a UINT (ID3D11DeviceContext::ClearDepthStencilView)",
    ),
];

const EVERY: &[&str] = &[
    "directx_graphics_infrastructure",
    "direct3d_11",
    "direct3d_12",
];
const WIDE: &str = "it makes its enumeration 32 bits wide, and stands for nothing";
const OF_THE_SYSTEM: &str = "winerror.h declares it among the system's own codes, and the metadata does so too: no API's crate has those";
const OF_THE_COMPILER: &str = "d3dcompiler_47.dll's, another library";
const REFUSED: &str = "only methods that both glues refuse take it";
const OF_THE_SUBSET: &str = "Direct3D 12 is served by the interfaces of its first version alone, and this is of no object of those";
const OF_NO_METHOD: &str =
    "Direct3D 12 is served by some of its methods, and none of those takes it";

/// Everything the headers declare that no list here has, by the list, each with the suites and why.
pub(crate) const LEFT_OUT: &[(&[&str], ListOf, &[&str], &str)] = &[
    (
        EVERY,
        ListOf::Constant,
        &[
            "DXGI_ADAPTER_FLAG_FORCE_DWORD",
            "DXGI_ADAPTER_FLAG3_FORCE_DWORD",
            "DXGI_ALPHA_MODE_FORCE_DWORD",
            "DXGI_FORMAT_FORCE_UINT",
        ],
        WIDE,
    ),
    (
        OF_COMMON,
        ListOf::Constant,
        &[
            "D3D_CBF_FORCE_DWORD",
            "D3D_INCLUDE_FORCE_DWORD",
            "D3D_PF_FORCE_DWORD",
            "D3D_SIF_FORCE_DWORD",
            "D3D_SVC_FORCE_DWORD",
            "D3D_SVF_FORCE_DWORD",
            "D3D_SVT_FORCE_DWORD",
        ],
        WIDE,
    ),
    (
        EVERY,
        ListOf::Constant,
        &[
            "DXGI_DDI_ERR_NONEXCLUSIVE",
            "DXGI_DDI_ERR_UNSUPPORTED",
            "DXGI_DDI_ERR_WASSTILLDRAWING",
            "DXGI_STATUS_CLIPPED",
            "DXGI_STATUS_DDA_WAS_STILL_DRAWING",
            "DXGI_STATUS_GRAPHICS_VIDPN_SOURCE_IN_USE",
            "DXGI_STATUS_MODE_CHANGED",
            "DXGI_STATUS_MODE_CHANGE_IN_PROGRESS",
            "DXGI_STATUS_NO_DESKTOP_ACCESS",
            "DXGI_STATUS_NO_REDIRECTION",
            "DXGI_STATUS_OCCLUDED",
            "DXGI_STATUS_PRESENT_REQUIRED",
            "DXGI_STATUS_UNOCCLUDED",
        ],
        OF_THE_SYSTEM,
    ),
    (
        DEVICES,
        ListOf::Constant,
        &[
            "D3D11_ERROR_DEFERRED_CONTEXT_MAP_WITHOUT_INITIAL_DISCARD",
            "D3D11_ERROR_FILE_NOT_FOUND",
            "D3D11_ERROR_TOO_MANY_UNIQUE_STATE_OBJECTS",
            "D3D11_ERROR_TOO_MANY_UNIQUE_VIEW_OBJECTS",
        ],
        OF_THE_SYSTEM,
    ),
    (
        COMMANDS,
        ListOf::Constant,
        &[
            "D3D12_ERROR_ADAPTER_NOT_FOUND",
            "D3D12_ERROR_DRIVER_VERSION_MISMATCH",
        ],
        OF_THE_SYSTEM,
    ),
    (
        OF_COMMON,
        ListOf::Constant,
        &["D3D_COMPILER_VERSION"],
        OF_THE_COMPILER,
    ),
    (
        DEVICES,
        ListOf::Constant,
        &["D3D11_OMAC_SIZE"],
        "MinGW-w64's own name for the length of D3D11_OMAC's one array",
    ),
    (
        COMMANDS,
        ListOf::Constant,
        &[
            "D3D12_BARRIER_SYNC_INPUT_ASSEMBLER",
            "D3D12_PIPELINE_STATE_FLAG_DEBUG",
        ],
        "Microsoft's headers have it by a newer name since (D3D12_BARRIER_SYNC_INDEX_INPUT, D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG)",
    ),
    (
        EVERY,
        ListOf::Export,
        &["DXGIGetDebugInterface"],
        "dxgidebug.dll's, another library",
    ),
    (
        COMMANDS,
        ListOf::Export,
        &[
            "D3D12CreateRootSignatureDeserializer",
            "D3D12CreateVersionedRootSignatureDeserializer",
            "D3D12EnableExperimentalFeatures",
            "D3D12GetDebugInterface",
            "D3D12GetInterface",
            "D3D12SerializeRootSignature",
            "D3D12SerializeVersionedRootSignature",
        ],
        OF_THE_SUBSET,
    ),
    (
        OF_COMMON,
        ListOf::Interface,
        &["ID3DInclude"],
        "it is no interface of COM's, but the shader compiler's callback",
    ),
    (
        DEVICES,
        ListOf::Interface,
        &[
            "ID3D11Linker",
            "ID3D11Module",
            "ID3D11ModuleInstance",
            "ID3D11ShaderReflection",
            "ID3D11ShaderReflectionConstantBuffer",
            "ID3D11ShaderReflectionType",
            "ID3D11ShaderReflectionVariable",
        ],
        OF_THE_COMPILER,
    ),
    (
        COMMANDS,
        ListOf::Interface,
        &["ID3DDeviceContextState", "ID3DUserDefinedAnnotation"],
        "Direct3D 11's own, whose crate has it",
    ),
    (
        COMMANDS,
        ListOf::Interface,
        &[
            "ID3D12FunctionParameterReflection",
            "ID3D12FunctionReflection",
            "ID3D12LibraryReflection",
            "ID3D12ShaderReflection",
            "ID3D12ShaderReflectionConstantBuffer",
            "ID3D12ShaderReflectionType",
            "ID3D12ShaderReflectionVariable",
        ],
        OF_THE_COMPILER,
    ),
    (
        COMMANDS,
        ListOf::Interface,
        &[
            "ID3D12RootSignatureDeserializer",
            "ID3D12VersionedRootSignatureDeserializer",
        ],
        OF_THE_SUBSET,
    ),
    (
        COMMANDS,
        ListOf::Interface,
        &[
            "ID3D12CommandSignature",
            "ID3D12Debug",
            "ID3D12Debug1",
            "ID3D12Debug2",
            "ID3D12Debug3",
            "ID3D12Debug4",
            "ID3D12Debug5",
            "ID3D12DebugDevice",
            "ID3D12DebugDevice1",
            "ID3D12DebugDevice2",
            "ID3D12Device1",
            "ID3D12Device10",
            "ID3D12Device2",
            "ID3D12Device3",
            "ID3D12Device4",
            "ID3D12Device5",
            "ID3D12Device6",
            "ID3D12Device7",
            "ID3D12Device8",
            "ID3D12Device9",
            "ID3D12DeviceRemovedExtendedData",
            "ID3D12DeviceRemovedExtendedData1",
            "ID3D12DeviceRemovedExtendedData2",
            "ID3D12DeviceRemovedExtendedDataSettings",
            "ID3D12DeviceRemovedExtendedDataSettings1",
            "ID3D12Fence1",
            "ID3D12GraphicsCommandList1",
            "ID3D12GraphicsCommandList2",
            "ID3D12GraphicsCommandList3",
            "ID3D12GraphicsCommandList4",
            "ID3D12GraphicsCommandList5",
            "ID3D12GraphicsCommandList6",
            "ID3D12GraphicsCommandList7",
            "ID3D12Heap",
            "ID3D12Heap1",
            "ID3D12InfoQueue",
            "ID3D12InfoQueue1",
            "ID3D12LifetimeOwner",
            "ID3D12LifetimeTracker",
            "ID3D12MetaCommand",
            "ID3D12PipelineLibrary",
            "ID3D12PipelineLibrary1",
            "ID3D12ProtectedResourceSession",
            "ID3D12ProtectedResourceSession1",
            "ID3D12ProtectedSession",
            "ID3D12Resource1",
            "ID3D12Resource2",
            "ID3D12SDKConfiguration",
            "ID3D12ShaderCacheSession",
            "ID3D12SharingContract",
            "ID3D12StateObject",
            "ID3D12StateObjectProperties",
            "ID3D12SwapChainAssistant",
            "ID3D12Tools",
            "ID3D12VirtualizationGuestDevice",
        ],
        OF_THE_SUBSET,
    ),
    (
        EVERY,
        ListOf::Layout,
        &[ID],
        "it is passed as its sixteen bytes, and each id C reads is held",
    ),
    (
        DEVICES,
        ListOf::Layout,
        &[
            "D3D11_INFO_QUEUE_FILTER",
            "D3D11_INFO_QUEUE_FILTER_DESC",
            "D3D11_MESSAGE",
            "D3D11_VIDEO_DECODER_BUFFER_DESC",
            "D3D11_VIDEO_DECODER_BUFFER_DESC1",
            "D3D11_VIDEO_DECODER_BUFFER_DESC2",
            "D3D11_VIDEO_DECODER_EXTENSION",
            "D3D11_VIDEO_DECODER_SUB_SAMPLE_MAPPING_BLOCK",
            "D3D11_VIDEO_PROCESSOR_STREAM",
        ],
        REFUSED,
    ),
    (
        COMMANDS,
        ListOf::Layout,
        &["D3D12_CPU_DESCRIPTOR_HANDLE", "D3D12_GPU_DESCRIPTOR_HANDLE"],
        "it is passed as the one number it holds, which C reads",
    ),
    (
        COMMANDS,
        ListOf::Layout,
        &[
            "D3D12_BUFFER_UAV",
            "D3D12_CONSTANT_BUFFER_VIEW_DESC",
            "D3D12_DEPTH_STENCIL_VIEW_DESC",
            "D3D12_DISCARD_REGION",
            "D3D12_HEAP_DESC",
            "D3D12_PACKED_MIP_INFO",
            "D3D12_RESOURCE_ALLOCATION_INFO",
            "D3D12_SAMPLER_DESC",
            "D3D12_SUBRESOURCE_TILING",
            "D3D12_TEX1D_ARRAY_DSV",
            "D3D12_TEX1D_ARRAY_UAV",
            "D3D12_TEX1D_DSV",
            "D3D12_TEX1D_UAV",
            "D3D12_TEX2D_ARRAY_DSV",
            "D3D12_TEX2D_ARRAY_UAV",
            "D3D12_TEX2D_DSV",
            "D3D12_TEX2DMS_ARRAY_DSV",
            "D3D12_TEX2DMS_DSV",
            "D3D12_TEX2D_UAV",
            "D3D12_TEX3D_UAV",
            "D3D12_TILED_RESOURCE_COORDINATE",
            "D3D12_TILE_REGION_SIZE",
            "D3D12_TILE_SHAPE",
            "D3D12_VIEWPORT",
            "OLDER_COMMAND_SIGNATURE_DESC",
            "OLDER_INDIRECT_ARGUMENT_DESC",
            "OLDER_UNORDERED_ACCESS_VIEW_DESC",
        ],
        OF_NO_METHOD,
    ),
    (
        EVERY,
        ListOf::Layout,
        &[
            "DXGI_INFO_QUEUE_FILTER",
            "DXGI_INFO_QUEUE_FILTER_DESC",
            "DXGI_INFO_QUEUE_MESSAGE",
            "DXGI_MAPPED_RECT",
            "DXGI_PRESENT_PARAMETERS",
            "SECURITY_ATTRIBUTES",
        ],
        REFUSED,
    ),
];

/// The types the crates give what the headers have by another, as both, each with the suites, every place that has it, and why the crate's is right.
pub(crate) const OF_ANOTHER_TYPE: &[(&[&str], &str, &[&str], &str)] = &[
    (
        EVERY,
        "DXGI_CREATE_FACTORY_FLAGS and UINT",
        &[
            "CreateDXGIFactory2.flags",
            "IDXGIFactory3::GetCreationFlags.return",
        ],
        A_SET,
    ),
    (
        EVERY,
        "DXGI_ENUM_MODES and UINT",
        &[
            "IDXGIOutput::GetDisplayModeList.flags",
            "IDXGIOutput1::GetDisplayModeList1.flags",
        ],
        A_SET,
    ),
    (
        EVERY,
        "DXGI_MAP_FLAGS and UINT",
        &["IDXGISurface::Map.flags"],
        A_SET,
    ),
    (
        EVERY,
        "DXGI_MWA_FLAGS and UINT",
        &["IDXGIFactory::MakeWindowAssociation.flags"],
        A_SET,
    ),
    (
        EVERY,
        "DXGI_PRESENT and UINT",
        &[
            "IDXGIDecodeSwapChain::PresentBuffer.flags",
            "IDXGISwapChain::Present.flags",
            "IDXGISwapChain1::Present1.present_flags",
        ],
        A_SET,
    ),
    (
        EVERY,
        "DXGI_RESOURCE_PRIORITY and UINT",
        &["IDXGIResource::SetEvictionPriority.eviction_priority"],
        A_SET,
    ),
    (
        EVERY,
        "DXGI_RESOURCE_PRIORITY * and UINT *",
        &["IDXGIResource::GetEvictionPriority.pEvictionPriority"],
        A_SET,
    ),
    (
        DEVICES,
        "D3D11_CREATE_DEVICE_FLAG and UINT",
        &["D3D11CreateDevice.4", "D3D11CreateDeviceAndSwapChain.flags"],
        A_SET,
    ),
    (
        EVERY,
        OF_BYTES,
        &["DXGI_INFO_QUEUE_MESSAGE.pDescription"],
        BYTES,
    ),
    (DEVICES, OF_BYTES, &["D3D11_MESSAGE.pDescription"], BYTES),
    (COMMANDS, OF_BYTES, OF_TWELVE_IN_BYTES, BYTES),
    (
        COMMANDS,
        "D3D12_COMMAND_SIGNATURE_DESC * and OLDER_COMMAND_SIGNATURE_DESC *",
        &["ID3D12Device::CreateCommandSignature.desc"],
        OLDER,
    ),
    (
        COMMANDS,
        "D3D12_UNORDERED_ACCESS_VIEW_DESC * and OLDER_UNORDERED_ACCESS_VIEW_DESC *",
        &["ID3D12Device::CreateUnorderedAccessView.desc"],
        OLDER,
    ),
];

const A_SET: &str = "its page says of which constants it is a set, whatever number the headers pass it as (https://learn.microsoft.com/windows/win32/api, the page of the method)";
const OF_BYTES: &str = "uint8_t * and char *";
const BYTES: &str = "the metadata has it as bytes, as the text of a message the runtime writes may be of any code page";
const OLDER: &str = "MinGW-w64's header has the structure without a member of a newer SDK (tests/documented/newer.h)";
const OF_TWELVE_IN_BYTES: &[&str] = &[
    "D3D12_AUTO_BREADCRUMB_NODE.pCommandListDebugNameA",
    "D3D12_AUTO_BREADCRUMB_NODE.pCommandQueueDebugNameA",
    "D3D12_AUTO_BREADCRUMB_NODE1.pCommandListDebugNameA",
    "D3D12_AUTO_BREADCRUMB_NODE1.pCommandQueueDebugNameA",
    "D3D12_DRED_ALLOCATION_NODE.ObjectNameA",
    "D3D12_DRED_ALLOCATION_NODE1.ObjectNameA",
    "D3D12_MESSAGE.pDescription",
];

/// Returns what `LEFT_OUT` and `OF_ANOTHER_TYPE` name of the test of the API `alias`.
pub(crate) fn declared_otherwise(alias: &str) -> Vec<Shortage<'static>> {
    let left_out = LEFT_OUT
        .iter()
        .filter(|(suites, ..)| suites.contains(&alias))
        .flat_map(|(_, list, names, _)| {
            names.iter().map(|name| (*name, list.word(), Said::LeftOut))
        });
    let of_another_type = OF_ANOTHER_TYPE
        .iter()
        .filter(|(suites, ..)| suites.contains(&alias))
        .flat_map(|(_, both, places, _)| {
            places
                .iter()
                .map(|place| (*place, *both, Said::TypeOtherwise))
        });
    left_out.chain(of_another_type).collect()
}

/// Returns whether the field at `place` is of another type than the headers', as `OF_ANOTHER_TYPE` says.
pub(crate) fn is_of_another_type(place: &str) -> bool {
    OF_ANOTHER_TYPE
        .iter()
        .any(|(_, _, places, _)| places.contains(&place))
}

/// Returns the shortages of `table` that are found in the suite of the API `alias`.
pub(crate) fn named_of<'t>(
    table: &'t [(&[&str], Shortage<'static>, &str)],
    alias: &str,
) -> Vec<Shortage<'t>> {
    table
        .iter()
        .filter(|(suites, ..)| suites.contains(&alias))
        .map(|(_, shortage, _)| *shortage)
        .collect()
}

/// Returns the methods of the API `alias`'s suite whose answer it compares with no other, as `SHORT` says: a glue gives it.
pub(crate) fn answered_by_a_glue(alias: &str) -> Vec<&'static str> {
    SHORT
        .iter()
        .filter(|(suites, (.., said), _)| suites.contains(&alias) && *said == Said::NotCompared)
        .map(|(_, (place, ..), _)| *place)
        .collect()
}

/// Returns whether the list `part` of the method of key `place` is never driven at a limit, as `SHORT` says.
pub(crate) fn is_long_elsewhere(place: &str, part: &str) -> bool {
    SHORT.iter().any(|(_, (of, list, said), _)| {
        *said == Said::NeverLong && *list == part && key_of(of) == place
    })
}

/// Returns whether a suite of the API `alias` makes an object of `kind`: each but those `SHORT` names as never made.
pub(crate) fn is_made(alias: &str, kind: &str) -> bool {
    !named_of(SHORT, alias)
        .iter()
        .any(|(of, _, said)| *of == kind && *said == Said::NeverMade)
}
