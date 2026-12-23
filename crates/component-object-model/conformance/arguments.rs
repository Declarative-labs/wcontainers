//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! What the arguments of every method may be, read from the interfaces' own text.
//!
//! The reference `CHOICES` of each hostile crate is held to: it shares no code with the generator's list
//! (src/glue_choices.rs, src/glue_record.rs), and each method or choice that list leaves out is named here with its reason.

use std::collections::{BTreeMap, BTreeSet};

/// A choice of an argument, by its method's place and the part of the arguments chosen.
pub type Choice<'a> = (&'a str, &'a str, &'a str);

/// The text of each API's interface and data files, by the name its code gives the crate.
const SOURCES: [(&str, [&str; 3]); 5] = [
    (
        "component_object_model",
        ["", include_str!("../structures.rs"), ""],
    ),
    (
        "direct3d_common",
        [
            include_str!("../../direct3d-common/interface.rs"),
            include_str!("../../direct3d-common/structures.rs"),
            include_str!("../../direct3d-common/enumerations.rs"),
        ],
    ),
    (
        "directx_graphics_infrastructure",
        [
            include_str!("../../directx-graphics-infrastructure/interface.rs"),
            include_str!("../../directx-graphics-infrastructure/structures.rs"),
            include_str!("../../directx-graphics-infrastructure/enumerations.rs"),
        ],
    ),
    (
        "direct3d_11",
        [
            include_str!("../../direct3d-11/interface.rs"),
            include_str!("../../direct3d-11/structures.rs"),
            include_str!("../../direct3d-11/enumerations.rs"),
        ],
    ),
    (
        "direct3d_12",
        [
            include_str!("../../direct3d-12/interface.rs"),
            include_str!("../../direct3d-12/structures.rs"),
            include_str!("../../direct3d-12/enumerations.rs"),
        ],
    ),
];

/// The start of the names an API's headers give its interfaces, before the trait's name.
const INTERFACE_PREFIXES: [(&str, &str); 4] = [
    ("direct3d_common", "ID3D"),
    ("directx_graphics_infrastructure", "IDXGI"),
    ("direct3d_11", "ID3D11"),
    ("direct3d_12", "ID3D12"),
];

/// The interfaces whose names start otherwise, as Microsoft documents them.
const INTERFACES_NAMED_OTHERWISE: [(&str, &str); 2] = [
    (
        "directx_graphics_infrastructure::GraphicsAnalysis",
        "IDXGraphicsAnalysis",
    ),
    (
        "direct3d_11::UserDefinedAnnotation",
        "ID3DUserDefinedAnnotation",
    ),
];

/// The functions each library exports, as Microsoft documents them, by the method of its API's trait.
const EXPORTS: [(&str, &str); 9] = [
    (
        "directx_graphics_infrastructure::create_dxgi_factory",
        "CreateDXGIFactory",
    ),
    (
        "directx_graphics_infrastructure::create_dxgi_factory1",
        "CreateDXGIFactory1",
    ),
    (
        "directx_graphics_infrastructure::create_dxgi_factory2",
        "CreateDXGIFactory2",
    ),
    (
        "directx_graphics_infrastructure::dxgi_declare_adapter_removal_support",
        "DXGIDeclareAdapterRemovalSupport",
    ),
    (
        "directx_graphics_infrastructure::dxgi_disable_v_blank_virtualization",
        "DXGIDisableVBlankVirtualization",
    ),
    (
        "directx_graphics_infrastructure::dxgi_get_debug_interface1",
        "DXGIGetDebugInterface1",
    ),
    ("direct3d_11::create_device", "D3D11CreateDevice"),
    (
        "direct3d_11::create_device_and_swap_chain",
        "D3D11CreateDeviceAndSwapChain",
    ),
    ("direct3d_12::create_device", "D3D12CreateDevice"),
];

/// The numbers of Rust an argument may be.
const NUMBERS: [&str; 12] = [
    "u8", "u16", "u32", "u64", "usize", "i8", "i16", "i32", "i64", "isize", "f32", "f64",
];

const TEXT_OUT: &str =
    "both glues refuse it: it writes a text whose room the metadata does not name";
const COUNTED_IN_PLACE: &str =
    "both glues refuse it: one pointer is both the count it is given and the count it writes";
const POINTS_ON: &str =
    "both glues refuse it: its structure points at memory or objects no line of the glue follows";
const NO_LENGTH: &str = "both glues refuse it: it passes a pointer to bytes no parameter counts";
const LENDS: &str =
    "both glues refuse it: it lends memory, and no line of the glue says until when";
const STRUCTURE_BY_VALUE: &str =
    "both glues refuse it: it takes a structure by value, which no form of the glue passes";
const INSTANCES_OUT: &str =
    "both glues refuse it: it writes a list of class instances counted by pointer";
const ANY_OBJECTS: &str = "both glues refuse it: it takes a list of objects of any kind";
const KEPT: &str = "the serving glue answers the context it holds since the device was made";
const NEVER_DEFERRED: &str =
    "both glues refuse it: a deferred context may not cross threads, as its trait says it may";
const NEVER_LOCKED: &str = "both glues refuse it: the device's lock is taken and left on one thread, which a trait cannot promise";
const NEVER_DISCARDED: &str = "both glues refuse it: it lets go of memory a view may still hold";
const NEVER_LENT: &str = "both glues refuse it: it ends or takes a lending the glue never makes";

/// The methods no call of which hands an implementation its arguments, each with why.
pub const LEFT_OUT: &[(&str, &str)] = &[
    (
        "ID3DBlob::GetBufferPointer",
        "both glues refuse it: it answers a pointer to bytes of a length another method tells",
    ),
    (
        "ID3DDestructionNotifier::RegisterDestructionCallback",
        "both glues refuse it: it takes the address of a function",
    ),
    ("IDXGIObject::GetPrivateData", COUNTED_IN_PLACE),
    ("IDXGIDevice::QueryResourceResidency", ANY_OBJECTS),
    ("IDXGIDevice2::OfferResources", NEVER_DISCARDED),
    ("IDXGIDevice2::ReclaimResources", NEVER_DISCARDED),
    ("IDXGIDevice4::OfferResources1", NEVER_DISCARDED),
    ("IDXGIDevice4::ReclaimResources1", NEVER_DISCARDED),
    (
        "IDXGIFactory::CreateSoftwareAdapter",
        "both glues refuse it: it takes a loaded module, whose code the system would run",
    ),
    ("IDXGIFactory4::EnumAdapterByLuid", STRUCTURE_BY_VALUE),
    ("IDXGIInfoQueue::GetMessage", COUNTED_IN_PLACE),
    ("IDXGIInfoQueue::AddStorageFilterEntries", POINTS_ON),
    ("IDXGIInfoQueue::GetStorageFilter", COUNTED_IN_PLACE),
    ("IDXGIInfoQueue::PushStorageFilter", POINTS_ON),
    ("IDXGIInfoQueue::AddRetrievalFilterEntries", POINTS_ON),
    ("IDXGIInfoQueue::GetRetrievalFilter", COUNTED_IN_PLACE),
    ("IDXGIInfoQueue::PushRetrievalFilter", POINTS_ON),
    ("IDXGIOutputDuplication::MapDesktopSurface", LENDS),
    ("IDXGIOutputDuplication::UnMapDesktopSurface", NEVER_LENT),
    ("IDXGIResource1::CreateSharedHandle", POINTS_ON),
    ("IDXGISurface::Map", LENDS),
    ("IDXGISurface::Unmap", NEVER_LENT),
    ("IDXGISurface1::GetDC", LENDS),
    ("IDXGISurface1::ReleaseDC", NEVER_LENT),
    ("IDXGISwapChain1::Present1", POINTS_ON),
    ("IDXGISwapChain3::ResizeBuffers1", ANY_OBJECTS),
    ("ID3D11ClassInstance::GetInstanceName", TEXT_OUT),
    ("ID3D11ClassInstance::GetTypeName", TEXT_OUT),
    ("ID3D11Device::CheckCounter", TEXT_OUT),
    ("ID3D11Device::CreateDeferredContext", NEVER_DEFERRED),
    ("ID3D11Device::GetImmediateContext", KEPT),
    ("ID3D11Device::GetPrivateData", COUNTED_IN_PLACE),
    ("ID3D11Device1::CreateDeferredContext1", NEVER_DEFERRED),
    ("ID3D11Device1::GetImmediateContext1", KEPT),
    ("ID3D11Device2::CreateDeferredContext2", NEVER_DEFERRED),
    ("ID3D11Device2::GetImmediateContext2", KEPT),
    (
        "ID3D11Device2::GetResourceTiling",
        "both glues refuse it: it writes a list counted by pointer beside its other answers",
    ),
    ("ID3D11Device3::CreateDeferredContext3", NEVER_DEFERRED),
    ("ID3D11Device3::CreateTexture2D1", POINTS_ON),
    ("ID3D11Device3::CreateTexture3D1", POINTS_ON),
    ("ID3D11Device3::GetImmediateContext3", KEPT),
    ("ID3D11Device3::ReadFromSubresource", NO_LENGTH),
    ("ID3D11Device3::WriteToSubresource", NO_LENGTH),
    ("ID3D11DeviceChild::GetPrivateData", COUNTED_IN_PLACE),
    ("ID3D11DeviceContext::CSGetShader", INSTANCES_OUT),
    ("ID3D11DeviceContext::DSGetShader", INSTANCES_OUT),
    ("ID3D11DeviceContext::GSGetShader", INSTANCES_OUT),
    ("ID3D11DeviceContext::HSGetShader", INSTANCES_OUT),
    ("ID3D11DeviceContext::PSGetShader", INSTANCES_OUT),
    ("ID3D11DeviceContext::VSGetShader", INSTANCES_OUT),
    ("ID3D11DeviceContext1::DiscardResource", NEVER_DISCARDED),
    ("ID3D11DeviceContext1::DiscardView", NEVER_DISCARDED),
    ("ID3D11DeviceContext1::DiscardView1", NEVER_DISCARDED),
    ("ID3D11DeviceContext2::UpdateTiles", NO_LENGTH),
    ("ID3D11Fence::CreateSharedHandle", POINTS_ON),
    ("ID3D11InfoQueue::GetMessage", COUNTED_IN_PLACE),
    ("ID3D11InfoQueue::AddStorageFilterEntries", POINTS_ON),
    ("ID3D11InfoQueue::GetStorageFilter", COUNTED_IN_PLACE),
    ("ID3D11InfoQueue::PushStorageFilter", POINTS_ON),
    ("ID3D11InfoQueue::AddRetrievalFilterEntries", POINTS_ON),
    ("ID3D11InfoQueue::GetRetrievalFilter", COUNTED_IN_PLACE),
    ("ID3D11InfoQueue::PushRetrievalFilter", POINTS_ON),
    ("ID3D11Multithread::Enter", NEVER_LOCKED),
    ("ID3D11Multithread::Leave", NEVER_LOCKED),
    (
        CALLED_BY_THE_GLUE,
        "the calling glue answers a program's call itself, and alone calls the method, with true, for each device made",
    ),
    (
        "ID3D11SwitchToRef::SetUseRef",
        "both glues refuse it: it changes the device under every object made of it",
    ),
    ("ID3D11VideoContext::DecoderExtension", POINTS_ON),
    ("ID3D11VideoContext::GetDecoderBuffer", LENDS),
    ("ID3D11VideoContext::ReleaseDecoderBuffer", NEVER_LENT),
    ("ID3D11VideoContext::SubmitDecoderBuffers", POINTS_ON),
    ("ID3D11VideoContext::VideoProcessorBlt", POINTS_ON),
    (
        "ID3D11VideoContext::VideoProcessorSetOutputConstriction",
        STRUCTURE_BY_VALUE,
    ),
    (
        "ID3D11VideoContext::VideoProcessorSetOutputExtension",
        NO_LENGTH,
    ),
    (
        "ID3D11VideoContext::VideoProcessorSetStreamExtension",
        NO_LENGTH,
    ),
    ("ID3D11VideoContext1::SubmitDecoderBuffers1", POINTS_ON),
    ("ID3D11VideoContext3::SubmitDecoderBuffers2", POINTS_ON),
    (
        "ID3D11View::GetResource",
        "both glues refuse it: it answers an object of one of several kinds",
    ),
    (
        "ID3D12Resource::Map",
        "the serving glue refuses it: the memory it could lend is a copy, which a program can tell from the resource's",
    ),
    (
        "ID3D12Resource::Unmap",
        "the serving glue refuses it, as Map",
    ),
];

/// The one method of `LEFT_OUT` the calling glue calls of its own.
pub const CALLED_BY_THE_GLUE: &str = "ID3D11Multithread::SetMultithreadProtected";

const NO_BREAK: &str = "the calling glue refuses true, which would stop the process in a debugger";
const NO_MODULE: &str = "the calling glue passes no module, whose code the system would run";
const ENDS_AT_ZERO: &str = "a text ends at its first zero, which it does not hold";
const NOT_OF_NOTHING: &str = "the calling glue refuses a description of nothing, as its page does";
const NO_FORMAT: &str = "the calling glue refuses a texture of no known format";
const SOME_BYTES: &str = "the serving glue lends the bytes the description names, at least one";

/// The choices of an argument no call hands an implementation, each with why.
pub const NEVER_CROSSING: &[(Choice<'static>, &str)] = &[
    (
        ("CreateDXGIFactory2", "flags", "other"),
        "the calling glue refuses the one flag there is, which asks for the debug layer",
    ),
    (
        ("IDXGIInfoQueue::SetBreakOnCategory", "b_enable", "true"),
        NO_BREAK,
    ),
    (
        ("IDXGIInfoQueue::SetBreakOnID", "b_enable", "true"),
        NO_BREAK,
    ),
    (
        ("IDXGIInfoQueue::SetBreakOnSeverity", "b_enable", "true"),
        NO_BREAK,
    ),
    (
        ("ID3D11InfoQueue::SetBreakOnCategory", "b_enable", "true"),
        NO_BREAK,
    ),
    (
        ("ID3D11InfoQueue::SetBreakOnID", "b_enable", "true"),
        NO_BREAK,
    ),
    (
        ("ID3D11InfoQueue::SetBreakOnSeverity", "b_enable", "true"),
        NO_BREAK,
    ),
    (("D3D11CreateDevice", "software", "other"), NO_MODULE),
    (
        ("D3D11CreateDeviceAndSwapChain", "software", "other"),
        NO_MODULE,
    ),
    (
        (
            "D3D11CreateDeviceAndSwapChain",
            "swap_chain_desc.buffer_count",
            "0",
        ),
        NOT_OF_NOTHING,
    ),
    (
        (
            "D3D11CreateDeviceAndSwapChain",
            "swap_chain_desc.sample_desc.count",
            "0",
        ),
        NOT_OF_NOTHING,
    ),
    (
        ("ID3D11Device::SetExceptionMode", "raise_flags", "other"),
        "the calling glue refuses any flag, which would raise an exception through our frames",
    ),
    (
        ("ID3D11Device::CreateBuffer", "desc.byte_width", "0"),
        NOT_OF_NOTHING,
    ),
    (
        (
            "ID3D11Device::CreateBuffer",
            "initial_data.sys_mem.len()",
            "0",
        ),
        SOME_BYTES,
    ),
    (
        ("ID3D11Device::CreateTexture1D", "desc.width", "0"),
        NOT_OF_NOTHING,
    ),
    (
        ("ID3D11Device::CreateTexture1D", "desc.array_size", "0"),
        NOT_OF_NOTHING,
    ),
    (
        ("ID3D11Device::CreateTexture1D", "desc.format", "0"),
        NO_FORMAT,
    ),
    (
        (
            "ID3D11Device::CreateTexture1D",
            "initial_data[].sys_mem.len()",
            "0",
        ),
        SOME_BYTES,
    ),
    (
        ("ID3D11Device::CreateTexture2D", "desc.width", "0"),
        NOT_OF_NOTHING,
    ),
    (
        ("ID3D11Device::CreateTexture2D", "desc.height", "0"),
        NOT_OF_NOTHING,
    ),
    (
        ("ID3D11Device::CreateTexture2D", "desc.array_size", "0"),
        NOT_OF_NOTHING,
    ),
    (
        ("ID3D11Device::CreateTexture2D", "desc.format", "0"),
        NO_FORMAT,
    ),
    (
        (
            "ID3D11Device::CreateTexture2D",
            "desc.sample_desc.count",
            "0",
        ),
        NOT_OF_NOTHING,
    ),
    (
        (
            "ID3D11Device::CreateTexture2D",
            "initial_data[].sys_mem.len()",
            "0",
        ),
        SOME_BYTES,
    ),
    (
        ("ID3D11Device::CreateTexture3D", "desc.width", "0"),
        NOT_OF_NOTHING,
    ),
    (
        ("ID3D11Device::CreateTexture3D", "desc.height", "0"),
        NOT_OF_NOTHING,
    ),
    (
        ("ID3D11Device::CreateTexture3D", "desc.depth", "0"),
        NOT_OF_NOTHING,
    ),
    (
        ("ID3D11Device::CreateTexture3D", "desc.format", "0"),
        NO_FORMAT,
    ),
    (
        (
            "ID3D11Device::CreateTexture3D",
            "initial_data[].sys_mem.len()",
            "0",
        ),
        SOME_BYTES,
    ),
    (
        ("ID3D11Device1::OpenSharedResourceByName", "lp_name[]", "0"),
        ENDS_AT_ZERO,
    ),
    (
        ("ID3D11DeviceContext::Map", "map_type", "0"),
        "the calling glue passes only the header's values, of which none is zero",
    ),
    (
        (
            "ID3D11DeviceContext::OMSetRenderTargetsAndUnorderedAccessViews",
            "uav_initial_counts.len()",
            "0",
        ),
        "no counts are a null pointer in C, which reads as none given",
    ),
    (
        ("ID3D11DeviceContext2::BeginEventInt", "label[]", "0"),
        ENDS_AT_ZERO,
    ),
    (
        ("ID3D11DeviceContext2::SetMarkerInt", "label[]", "0"),
        ENDS_AT_ZERO,
    ),
    (
        ("ID3DUserDefinedAnnotation::BeginEvent", "name[]", "0"),
        ENDS_AT_ZERO,
    ),
    (
        ("ID3DUserDefinedAnnotation::SetMarker", "name[]", "0"),
        ENDS_AT_ZERO,
    ),
];

/// A type as an interface writes it, references and lifetimes aside.
#[derive(Clone, Debug, PartialEq)]
enum Type {
    /// A type by its path, `alias::Name` where an API declares it, with its generic arguments.
    Named(String, Vec<Type>),
    /// A list, by its elements' type.
    List(Box<Type>),
    /// An array of a fixed length, by its elements' type.
    Array(Box<Type>),
    /// An object of one kind (`<A as Api>::Kind`), as `alias::Kind`.
    Object(String),
}

/// What a type an API declares holds.
#[derive(Clone, Debug, PartialEq)]
enum Shape {
    /// One number: an enumeration or a handle.
    Number,
    /// Fields, all there at once.
    Fields(Vec<(String, Type)>),
    /// One of several members, by name.
    Members(Vec<(String, Type)>),
}

/// One trait of an API.
#[derive(Clone, Debug, Default, PartialEq)]
struct Trait {
    /// The traits it extends.
    bases: Vec<String>,
    /// The traits each of its kinds of object answers; none for a trait that is no whole API's.
    answered: Vec<String>,
    methods: Vec<(String, Vec<(String, Type)>)>,
}

/// Every trait and type the APIs declare, by `alias::Name`.
#[derive(Debug, Default)]
struct Interfaces {
    traits: BTreeMap<String, Trait>,
    shapes: BTreeMap<String, Shape>,
}

/// Returns the words and marks of Rust text, its comments, texts and lifetimes left out.
fn words(text: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for line in text.lines() {
        let mut rest = line.trim_start();
        while let Some(first) = rest.chars().next().filter(|_| !rest.starts_with("//")) {
            let named = rest.trim_start_matches('\'');
            let end = named
                .find(|character: char| !character.is_alphanumeric() && character != '_')
                .unwrap_or(named.len());
            let (word, after) = match first {
                '\'' => ("", &named[end..]),
                '"' => ("", rest[1..].split_once('"').map_or("", |(_, after)| after)),
                _ if end > 0 => rest.split_at(end),
                _ if ["::", "->"].iter().any(|mark| rest.starts_with(mark)) => rest.split_at(2),
                _ => rest.split_at(first.len_utf8()),
            };
            if !word.is_empty() {
                words.push(word.to_string());
            }
            rest = after.trim_start();
        }
    }
    words
}

/// A reader of one file's declarations.
struct Reader<'a> {
    /// The name the file's crate is given.
    alias: &'a str,
    words: Vec<String>,
    at: usize,
}

impl Reader<'_> {
    fn peek(&self) -> &str {
        self.words.get(self.at).map_or("", String::as_str)
    }

    fn next(&mut self) -> String {
        self.at += 1;
        self.words.get(self.at - 1).cloned().unwrap_or_default()
    }

    /// Passes `word` where it comes next, and returns whether it did.
    fn passed(&mut self, word: &str) -> bool {
        let comes = self.peek() == word;
        self.at += usize::from(comes);
        comes
    }

    /// Passes a group whose opening mark comes next, to the mark that closes it.
    fn pass_group(&mut self) {
        let mut open = 0;
        while self.at < self.words.len() {
            match self.next().as_str() {
                "(" | "[" | "{" | "<" => open += 1,
                ")" | "]" | "}" | ">" => open -= 1,
                _ => {}
            }
            if open == 0 {
                return;
            }
        }
    }

    /// Passes the attributes before a declaration.
    fn pass_attributes(&mut self) {
        while self.passed("#") {
            self.passed("!");
            self.pass_group();
        }
    }

    /// Returns the name a path has here: `alias::Name` where an API declares it, else its last name.
    fn resolved(&self, path: &[String]) -> String {
        let name = path.last().cloned().unwrap_or_default();
        let first = path.first().map(String::as_str).unwrap_or_default();
        if SOURCES.iter().any(|(alias, _)| *alias == first) {
            return format!("{first}::{name}");
        }
        let standard = NUMBERS.contains(&first)
            || [
                "Option",
                "Vec",
                "bool",
                "std",
                "core",
                "wcontainers_volatile_bytes",
            ]
            .contains(&first);
        if standard {
            name
        } else {
            format!("{}::{name}", self.alias)
        }
    }

    /// Reads a type.
    fn read_type(&mut self) -> Type {
        while ["&", "mut", "dyn", "impl"].contains(&self.peek()) {
            self.at += 1;
        }
        if self.passed("[") {
            let element = Box::new(self.read_type());
            let counted = self.passed(";");
            while !self.passed("]") && self.at < self.words.len() {
                self.at += 1;
            }
            return if counted {
                Type::Array(element)
            } else {
                Type::List(element)
            };
        }
        if self.passed("<") {
            // `<A as Api>::Kind`.
            self.read_type();
            self.passed("as");
            let api = self.read_type();
            self.passed(">");
            self.passed("::");
            let kind = self.next();
            let Type::Named(api, _) = api else {
                return Type::Object(kind);
            };
            return Type::Object(
                [api.split("::").next().unwrap_or_default(), kind.as_str()].join("::"),
            );
        }
        let mut path = vec![self.next()];
        while self.passed("::") {
            path.push(self.next());
        }
        let mut arguments = Vec::new();
        if self.passed("<") {
            while !self.passed(">") && self.at < self.words.len() {
                if !self.passed(",") {
                    arguments.push(self.read_type());
                }
            }
        }
        Type::Named(self.resolved(&path), arguments)
    }

    /// Reads the names of traits joined by `+`, to `end`.
    fn read_bounds(&mut self, end: &str) -> Vec<String> {
        let mut bounds = Vec::new();
        while !self.passed(end) && self.at < self.words.len() {
            if !self.passed("+")
                && let Type::Named(name, _) = self.read_type_with_bindings()
            {
                bounds.push(name);
            }
        }
        bounds
    }

    /// Reads a trait's name, its bindings (`<Api = Self>`) passed.
    fn read_type_with_bindings(&mut self) -> Type {
        let mut path = vec![self.next()];
        while self.passed("::") {
            path.push(self.next());
        }
        if self.peek() == "<" {
            self.pass_group();
        }
        Type::Named(self.resolved(&path), Vec::new())
    }

    /// Reads names with their types (`name: Type`), to `end`: a structure's fields or a method's parameters.
    fn read_named_types(&mut self, end: &str) -> Vec<(String, Type)> {
        let mut named = Vec::new();
        while !self.passed(end) && self.at < self.words.len() {
            self.pass_attributes();
            if ["pub", ",", "&", "self"].contains(&self.peek()) {
                self.at += 1;
                continue;
            }
            let name = self.next();
            self.passed(":");
            named.push((name, self.read_type()));
        }
        named
    }

    /// Reads an enumeration's members (`Name(Type)`), to its end.
    fn read_members(&mut self) -> Vec<(String, Type)> {
        let mut members = Vec::new();
        while !self.passed("}") && self.at < self.words.len() {
            self.pass_attributes();
            if self.passed(",") {
                continue;
            }
            let name = self.next();
            self.passed("(");
            members.push((name, self.read_type()));
            self.passed(")");
        }
        members
    }

    /// Reads a trait from after its name.
    fn read_trait(&mut self) -> Trait {
        self.passed(":");
        let mut read = Trait {
            bases: self.read_bounds("{"),
            ..Trait::default()
        };
        while !self.passed("}") && self.at < self.words.len() {
            self.pass_attributes();
            let what = self.next();
            let name = self.next();
            if what == "type" {
                self.passed(":");
                let bounds = self.read_bounds(";");
                // An interface's own `Api` is the API its objects are of, no kind of object.
                if name != "Api" {
                    read.answered.extend(bounds);
                }
                continue;
            }
            self.passed("(");
            read.methods.push((name, self.read_named_types(")")));
            while !self.passed(";") && self.at < self.words.len() {
                if self.peek() == "[" {
                    self.pass_group()
                } else {
                    self.at += 1
                }
            }
        }
        read
    }

    /// Reads every trait and type the file declares into `interfaces`.
    fn read_into(mut self, interfaces: &mut Interfaces) {
        while self.at < self.words.len() {
            let what = self.next();
            if ["(", "[", "{"].contains(&what.as_str()) {
                self.at -= 1;
                self.pass_group();
                continue;
            }
            if what != "struct" && what != "enum" && what != "trait" {
                continue;
            }
            let name = [self.alias.to_string(), self.next()].join("::");
            if self.peek() == "<" {
                self.pass_group();
            }
            if what == "trait" {
                let read = self.read_trait();
                interfaces.traits.insert(name, read);
                continue;
            }
            let shape = if !self.passed("{") {
                Shape::Number
            } else if what == "struct" {
                Shape::Fields(self.read_named_types("}"))
            } else {
                Shape::Members(self.read_members())
            };
            interfaces.shapes.insert(name, shape);
        }
    }
}

/// What one method's arguments may be, by the part of the arguments and the choice, and every type of no form.
#[derive(Debug, Default, PartialEq)]
struct Allowed {
    choices: BTreeSet<(String, String)>,
    unknown: Vec<String>,
}

impl Allowed {
    fn add(&mut self, part: &str, choices: &[&str]) {
        self.choices.extend(
            choices
                .iter()
                .map(|choice| (part.to_string(), (*choice).to_string())),
        );
    }
}

impl Interfaces {
    /// Reads the declarations of each source, by its crate's name.
    fn read<'a>(sources: impl IntoIterator<Item = (&'a str, &'a str)>) -> Interfaces {
        let mut interfaces = Interfaces::default();
        for (alias, text) in sources {
            Reader {
                alias,
                words: words(text),
                at: 0,
            }
            .read_into(&mut interfaces);
        }
        interfaces
    }

    /// Adds each choice of an argument of type `ty` at `part`; `address` is what a structure's `Address` stands for.
    fn allow(&self, part: &str, ty: &Type, address: Option<&Type>, allowed: &mut Allowed) {
        let (name, arguments) = match ty {
            // One object of the kind each side holds.
            Type::Object(_) => return,
            Type::List(element) => {
                allowed.add(&format!("{part}.len()"), &["0", "1", "more"]);
                return self.allow_elements(part, element, address, allowed);
            }
            Type::Array(element) => return self.allow_elements(part, element, address, allowed),
            Type::Named(name, arguments) => (name.as_str(), arguments),
        };
        let one = arguments.first();
        match (name, one) {
            ("Option", Some(Type::Named(text, _))) if text == "CStr" || text == "CString" => {
                allowed.add(part, &["none", "empty", "text"])
            }
            ("Option", Some(given)) => {
                allowed.add(part, &["none", "given"]);
                self.allow(part, given, address, allowed);
            }
            ("Vec", Some(element)) => self.allow(
                part,
                &Type::List(Box::new(element.clone())),
                address,
                allowed,
            ),
            ("CStr" | "CString", _) => allowed.add(part, &["empty", "text"]),
            ("bool", _) => allowed.add(part, &["false", "true"]),
            ("component_object_model::HeldBytesMut", _) => {
                allowed.add(&format!("{part}.len()"), &["0", "other"])
            }
            ("direct3d_12::GpuAddress", _) => {
                allowed.add(&format!("{part}.resource"), &["unlike the last"]);
                allowed.add(&format!("{part}.offset"), &["0", "other"]);
            }
            ("direct3d_12::Descriptor", _) => {
                allowed.add(&format!("{part}.index"), &["0", "other"])
            }
            _ if NUMBERS.contains(&name) => allowed.add(part, &["0", "other"]),
            _ => match (self.shapes.get(name), address) {
                (Some(Shape::Number), _) => allowed.add(part, &["0", "other"]),
                (Some(Shape::Fields(fields)), _) => {
                    fields.iter().for_each(|(field, field_type)| {
                        self.allow(
                            &format!("{part}.{field}"),
                            field_type,
                            one.or(address),
                            allowed,
                        )
                    })
                }
                (Some(Shape::Members(members)), _) => {
                    members.iter().for_each(|(member, member_type)| {
                        self.allow_member(part, member, member_type, allowed)
                    })
                }
                (None, Some(address)) if name.ends_with("::Address") => {
                    self.allow(part, address, None, allowed)
                }
                (None, _) => allowed.unknown.push(format!("{part}: {name}")),
            },
        }
    }

    /// Adds each choice of the elements of a list or an array at `part`.
    fn allow_elements(
        &self,
        part: &str,
        element: &Type,
        address: Option<&Type>,
        allowed: &mut Allowed,
    ) {
        let part = format!("{part}[]");
        allowed.add(&part, &["unlike the first"]);
        self.allow(&part, element, address, allowed);
    }

    /// Adds the choice of one member of several: an object by its kind, anything else by the member's name and what it holds.
    ///
    /// An object of no kind of these APIs is held by neither side.
    fn allow_member(&self, part: &str, member: &str, member_type: &Type, allowed: &mut Allowed) {
        match member_type {
            Type::Object(kind) => allowed.add(part, &[kind]),
            Type::Named(name, _) if name == "component_object_model::Foreign" => {}
            _ => {
                allowed.add(part, &[member]);
                self.allow(&format!("{part}.{member}"), member_type, None, allowed);
            }
        }
    }

    /// Returns every trait whose methods the objects of the API `alias` answer: its own and those its kinds extend.
    fn answered(&self, alias: &str) -> BTreeSet<&str> {
        let own = format!("{alias}::");
        let mut found = BTreeSet::new();
        let mut pending: Vec<&str> = self
            .traits
            .keys()
            .map(String::as_str)
            .filter(|name| name.starts_with(&own))
            .collect();
        while let Some(name) = pending.pop() {
            if let Some((name, read)) = self.traits.get_key_value(name)
                && found.insert(name.as_str())
            {
                // The APIs one is built on have crates of their own: of theirs, only what its kinds answer.
                let bases = if read.answered.is_empty() {
                    read.bases.as_slice()
                } else {
                    &[]
                };
                pending.extend(bases.iter().chain(&read.answered).map(String::as_str));
            }
        }
        found
    }

    /// Returns what each method the objects and the library of the API `alias` answer allows, by the method's key (`key_of`).
    fn allowed(&self, alias: &str) -> BTreeMap<String, Allowed> {
        let mut methods = BTreeMap::new();
        for name in self.answered(alias) {
            let read = &self.traits[name];
            for (method, parameters) in &read.methods {
                let mut allowed = Allowed::default();
                allowed.add("", &["called"]);
                parameters
                    .iter()
                    .for_each(|(parameter, ty)| self.allow(parameter, ty, None, &mut allowed));
                let method = if read.answered.is_empty() {
                    key(&interface_of(name), method)
                } else {
                    export_key(alias, method)
                };
                methods.insert(method, allowed);
            }
        }
        methods
    }
}

/// Returns the name the headers give the interface of the trait `name` (`alias::Trait`).
fn interface_of(name: &str) -> String {
    if let Some((_, interface)) = INTERFACES_NAMED_OTHERWISE
        .iter()
        .find(|(named, _)| *named == name)
    {
        return (*interface).to_string();
    }
    let (alias, short) = name.split_once("::").unwrap_or_default();
    let prefix = INTERFACE_PREFIXES
        .iter()
        .find(|(named, _)| *named == alias)
        .map_or("", |(_, prefix)| prefix);
    format!("{prefix}{short}")
}

/// Returns the key of a library's export, by the method of the trait of the API `alias`; the method's own path for one not known.
fn export_key(alias: &str, method: &str) -> String {
    let path = format!("{alias}::{method}");
    EXPORTS
        .iter()
        .find(|(known, _)| *known == path)
        .map_or(path, |(_, export)| key_of(export))
}

/// Returns the key of a method, which its Rust name and the headers' share: their letters and digits, in lower case.
fn key(interface: &str, method: &str) -> String {
    format!("{interface}::{method}")
        .replace('_', "")
        .to_lowercase()
}

/// Returns the key of the method at `place` (`Interface::Method`, or an export's name).
fn key_of(place: &str) -> String {
    match place.split_once("::") {
        Some((interface, method)) => key(interface, method),
        None => place.to_lowercase(),
    }
}

/// Returns how the lists of the API `alias`'s hostile crate, `listed` and `never` crossing, differ from the interfaces.
///
/// Each method of the API's objects and library is listed with exactly the choices its types allow, or is in `LEFT_OUT`;
/// the choices that never cross are exactly those of `NEVER_CROSSING`.
pub fn differences(alias: &str, listed: &[Choice<'_>], never: &[Choice<'_>]) -> Vec<String> {
    let interfaces = Interfaces::read(
        SOURCES
            .iter()
            .flat_map(|(alias, texts)| texts.iter().map(move |text| (*alias, *text))),
    );
    differences_from(&interfaces.allowed(alias), LEFT_OUT, listed, never)
}

/// Returns how `listed` and `never` differ from what `methods` allow, less the methods `left_out`.
fn differences_from(
    methods: &BTreeMap<String, Allowed>,
    left_out: &[(&str, &str)],
    listed: &[Choice<'_>],
    never: &[Choice<'_>],
) -> Vec<String> {
    let mut differences = Vec::new();
    let mut held: BTreeMap<String, BTreeSet<(String, String)>> = BTreeMap::new();
    for (place, part, choice) in listed.iter().chain(never) {
        held.entry(key_of(place))
            .or_default()
            .insert(((*part).to_string(), (*choice).to_string()));
    }
    let left_out: BTreeSet<String> = left_out.iter().map(|(place, _)| key_of(place)).collect();
    for (method, allowed) in methods {
        let listed = held.remove(method);
        match (&listed, left_out.contains(method)) {
            (None, false) => {
                differences.push(format!("{method} is not listed, and nothing says why"))
            }
            (Some(_), true) => differences.push(format!("{method} is listed, and left out")),
            (None, true) => {}
            (Some(listed), false) => {
                differences.extend(
                    allowed
                        .unknown
                        .iter()
                        .map(|unknown| format!("{method} {unknown} is of no form known here")),
                );
                differences.extend(allowed.choices.difference(listed).map(|(part, choice)| {
                    format!("{method} {part} may be {choice}, which is not listed")
                }));
                differences.extend(listed.difference(&allowed.choices).map(|(part, choice)| {
                    format!("{method} {part} is listed as {choice}, which it may not be")
                }));
            }
        }
    }
    differences.extend(
        held.keys()
            .map(|method| format!("{method} is listed, and is no method")),
    );
    let stated: BTreeSet<Choice<'_>> = NEVER_CROSSING
        .iter()
        .map(|(choice, _)| *choice)
        .filter(|(place, ..)| methods.contains_key(&key_of(place)))
        .collect();
    let never: BTreeSet<Choice<'_>> = never.iter().copied().collect();
    differences.extend(
        never
            .symmetric_difference(&stated)
            .map(|choice| format!("{choice:?} is said never to cross in one list alone")),
    );
    differences
}

/// What an object of no kind of these APIs is matched as, and noted as.
const FOREIGN_ARM: (&str, &str) = ("Unknown", "FOREIGN");

/// Returns how many arms a hostile crate's notes have, and each that notes another kind or member than it matches.
///
/// `notes` is the crate's text; an arm is what it matches with what it notes, by name.
pub fn arms_misnamed(notes: &str) -> (usize, Vec<(&str, &str)>) {
    let arms = arms_noted(notes);
    let letters = |name: &str| name.replace('_', "").to_lowercase();
    (
        arms.len(),
        arms.into_iter()
            .filter(|arm| letters(arm.0) != letters(arm.1) && *arm != FOREIGN_ARM)
            .collect(),
    )
}

/// Returns what each arm of a hostile crate's notes matches with what it notes, both by the name of the kind or member.
fn arms_noted(notes: &str) -> Vec<(&str, &str)> {
    let matched = |before: &'static str| {
        notes.match_indices(before).map(move |(at, _)| {
            (
                notes[..at].rsplit("::").next().unwrap_or_default(),
                &notes[at + before.len()..],
            )
        })
    };
    let mut arms = Vec::new();
    for (kind, after) in matched("(_) =>") {
        // (rustfmt puts a long arm in braces of its own.) A kind is noted by its text's constant, `alias::names::KIND_KIND`.
        let noted = after
            .trim_start_matches(|character: char| character.is_whitespace() || character == '{');
        let path = &noted[..noted
            .find(|character: char| {
                !character.is_alphanumeric() && character != '_' && character != ':'
            })
            .unwrap_or(noted.len())];
        let constant = path.rsplit("::").next().unwrap_or_default();
        if constant == FOREIGN_ARM.1 || path.contains("::names::") {
            arms.push((kind, constant.strip_suffix("_KIND").unwrap_or(constant)));
        }
    }
    for (member, after) in matched("(member) =>") {
        let noted = after
            .trim_start_matches(|character: char| character.is_whitespace() || character == '{');
        if let Some(call) = noted.strip_prefix("chose(") {
            // `chose(place, "part", "member")`.
            arms.push((member, call.split('"').nth(3).unwrap_or_default()));
        }
    }
    arms
}

#[cfg(test)]
#[path = "arguments_tests.rs"]
mod arguments_tests;
