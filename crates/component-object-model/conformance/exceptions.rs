//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! What the suites' drives and an implementation's answers leave out, each with the reason.
//!
//! A shortage no list here names is told, and one a list names that is not found (whole.rs `differences_from`).

use super::arguments::{NO_BREAK, NO_MODULE};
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
];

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
