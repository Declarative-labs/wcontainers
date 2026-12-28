//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! What the arguments of every method may be, read from the interfaces' own text.
//!
//! The reference `CHOICES` of each hostile crate is held to: it shares no code with the generator's list
//! (src/glue_choices.rs, src/glue_record.rs), and each method or choice that list leaves out is named here with its reason.

use std::collections::{BTreeMap, BTreeSet};

use super::interfaces::{
    ADDRESS_PARAMETER, BOOL, DESCRIPTOR, FOREIGN, GPU_ADDRESS, HELD_BYTES, Interfaces, LIST,
    NUMBERS, OPTION, PATH, Shape, TEXTS, Type, alias_of, ends_a_word, export_key, interface_of,
    key, key_of, letters, part_of,
};
use super::said::{Finding, Said, told};

/// A choice of an argument, by its method's place and the part of the arguments chosen.
pub type Choice<'a> = (&'a str, &'a str, &'a str);

/// A part of the arguments with every element of a list, and with its length.
const ELEMENTS: &str = "[]";
const LENGTH: &str = ".len()";

/// What each form of argument may be.
const CALLED: &[&str] = &["called"];
const LENGTHS: &[&str] = &["0", "1", "more"];
const UNLIKE_THE_FIRST: &[&str] = &["unlike the first"];
const UNLIKE_THE_LAST: &[&str] = &["unlike the last"];
const PRESENCES: &[&str] = &["none", "given"];
const TEXT_CHOICES: &[&str] = &["empty", "text"];
const NO_TEXT: &[&str] = &["none"];
const TRUTHS: &[&str] = &["false", "true"];
const NUMBER_CHOICES: &[&str] = &["0", "other"];

/// The parts of a GPU address and of a descriptor that vary.
const RESOURCE: &str = ".resource";
const OFFSET: &str = ".offset";
const INDEX: &str = ".index";

const TEXT_OUT: &str =
    "both glues refuse it: it writes a text whose room the metadata does not name";
const COUNTED_IN_PLACE: &str =
    "both glues refuse it: one pointer is both the count it is given and the count it writes";
const POINTS_ON: &str =
    "both glues refuse it: its structure points at memory or objects no line of the glue follows";
const NO_LENGTH: &str = "both glues refuse it: it passes a pointer to bytes no parameter counts";
const LENGTH_NOT_LINKED: &str = "both glues refuse it: the metadata does not say which parameter counts the bytes its pointer is to";
const LENDS: &str =
    "both glues refuse it: it lends memory, and no line of the glue says until when";
const STRUCTURE_BY_VALUE: &str =
    "both glues refuse it: it takes a structure by value, which no form of the glue passes";
const INSTANCES_OUT: &str =
    "both glues refuse it: it writes a list of class instances counted by pointer";
const ANY_OBJECTS: &str = "both glues refuse it: it takes a list of objects of any kind";
/// Why no call of a device's getter of its immediate context reaches the implementation, whose first answer is compared.
pub(crate) const KEPT: &str =
    "the serving glue answers the context it holds since the device was made";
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
        LENGTH_NOT_LINKED,
    ),
    (
        "ID3D11VideoContext::VideoProcessorSetStreamExtension",
        LENGTH_NOT_LINKED,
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

pub(crate) const NO_BREAK: &str =
    "the calling glue refuses true, which would stop the process in a debugger";
pub(crate) const NO_MODULE: &str =
    "the calling glue passes no module, whose code the system would run";
const ENDS_AT_ZERO: &str = "a text ends at its first zero, which it does not hold";
/// Why the calling glue refuses a description that names no element or byte.
pub const NOT_OF_NOTHING: &str =
    "the calling glue refuses a description of nothing, as its page does";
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
    /// Adds each choice of an argument of type `ty` at `part`; `address` is what a structure's `Address` stands for.
    fn allow(&self, part: &str, ty: &Type, address: Option<&Type>, allowed: &mut Allowed) {
        let at = |of: &str| format!("{part}{of}");
        let (name, arguments) = match ty {
            // One object of the kind each side holds.
            Type::Object(_) => return,
            Type::List(element) => {
                allowed.add(&at(LENGTH), LENGTHS);
                return self.allow_elements(part, element, address, allowed);
            }
            Type::Array(element) => return self.allow_elements(part, element, address, allowed),
            Type::Tuple(parts) => {
                return allowed
                    .unknown
                    .push(format!("{part}: {} values at once", parts.len()));
            }
            Type::Named(name, arguments) => (name.as_str(), arguments),
        };
        let given = arguments.first();
        match (name, given) {
            (OPTION, Some(given)) => {
                let of_text =
                    matches!(given, Type::Named(text, _) if TEXTS.contains(&text.as_str()));
                allowed.add(part, if of_text { NO_TEXT } else { PRESENCES });
                self.allow(part, given, address, allowed);
            }
            (LIST, Some(element)) => self.allow(
                part,
                &Type::List(Box::new(element.clone())),
                address,
                allowed,
            ),
            (BOOL, _) => allowed.add(part, TRUTHS),
            (HELD_BYTES, _) => allowed.add(&at(LENGTH), NUMBER_CHOICES),
            (GPU_ADDRESS, _) => {
                allowed.add(&at(RESOURCE), UNLIKE_THE_LAST);
                allowed.add(&at(OFFSET), NUMBER_CHOICES);
            }
            (DESCRIPTOR, _) => allowed.add(&at(INDEX), NUMBER_CHOICES),
            _ if TEXTS.contains(&name) => allowed.add(part, TEXT_CHOICES),
            _ if NUMBERS.contains(&name) => allowed.add(part, NUMBER_CHOICES),
            _ => match (self.shapes.get(name), address) {
                (Some(Shape::Number(_)), _) => allowed.add(part, NUMBER_CHOICES),
                (Some(Shape::Fields(fields)), _) => {
                    fields.iter().for_each(|(field, field_type)| {
                        self.allow(
                            &part_of(part, field),
                            field_type,
                            given.or(address),
                            allowed,
                        )
                    })
                }
                (Some(Shape::Members(members)), _) => {
                    members.iter().for_each(|(member, member_type)| {
                        self.allow_member(part, member, member_type, allowed)
                    })
                }
                (None, Some(address)) if name.ends_with(ADDRESS_PARAMETER) => {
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
        let part = format!("{part}{ELEMENTS}");
        allowed.add(&part, UNLIKE_THE_FIRST);
        self.allow(&part, element, address, allowed);
    }

    /// Adds the choice of one member of several: an object by its kind, anything else by the member's name and what it holds.
    ///
    /// An object of no kind of these APIs is held by neither side.
    fn allow_member(&self, part: &str, member: &str, member_type: &Type, allowed: &mut Allowed) {
        match member_type {
            Type::Object(kind) => allowed.add(part, &[kind]),
            Type::Named(name, _) if name == FOREIGN => {}
            _ => {
                allowed.add(part, &[member]);
                self.allow(&part_of(part, member), member_type, None, allowed);
            }
        }
    }

    /// Returns every trait whose methods the objects of the API `alias` answer: its own and those its kinds extend.
    ///
    /// The APIs a library is built on have crates of their own: of theirs, only what its kinds answer.
    fn answered(&self, alias: &str) -> BTreeSet<&str> {
        let (libraries, own): (Vec<_>, Vec<_>) = self
            .traits
            .iter()
            .filter(|(name, _)| alias_of(name) == alias)
            .partition(|(_, read)| !read.kinds.is_empty());
        let answered = libraries
            .iter()
            .flat_map(|(_, read)| read.kinds.iter().flat_map(|(_, bounds)| bounds))
            .chain(own.iter().map(|(name, _)| *name));
        self.extended(answered.map(String::as_str))
            .into_iter()
            .map(|(name, _)| name)
            .chain(libraries.iter().map(|(name, _)| name.as_str()))
            .collect()
    }

    /// Returns what each method the objects and the library of the API `alias` answer allows, by the method's key (`key_of`).
    fn allowed(&self, alias: &str) -> BTreeMap<String, Allowed> {
        let mut methods = BTreeMap::new();
        for name in self.answered(alias) {
            let read = &self.traits[name];
            for method in &read.methods {
                let mut allowed = Allowed::default();
                allowed.add("", CALLED);
                method
                    .parameters
                    .iter()
                    .for_each(|(parameter, ty)| self.allow(parameter, ty, None, &mut allowed));
                let key = if read.kinds.is_empty() {
                    key(&interface_of(name), &method.name)
                } else {
                    export_key(alias, &method.name)
                };
                methods.insert(key, allowed);
            }
        }
        methods
    }
}

/// Returns how the lists of the API `alias`'s hostile crate, `listed` and `never` crossing, differ from the interfaces.
///
/// Each method of the API's objects and library is listed with exactly the choices its types allow, or is in `LEFT_OUT`;
/// the choices that never cross are exactly those of `NEVER_CROSSING`.
pub fn differences(alias: &str, listed: &[Choice<'_>], never: &[Choice<'_>]) -> Vec<String> {
    told(differences_in(
        &Interfaces::of_every_api(),
        alias,
        LEFT_OUT,
        listed,
        never,
    ))
}

/// Returns `differences`' of the API `alias` as `interfaces` declare it, less the methods `left_out`.
pub(crate) fn differences_in(
    interfaces: &Interfaces,
    alias: &str,
    left_out: &[(&str, &str)],
    listed: &[Choice<'_>],
    never: &[Choice<'_>],
) -> Vec<Finding> {
    differences_from(&interfaces.allowed(alias), left_out, listed, never)
}

/// Returns how `listed` and `never` differ from what `methods` allow, less the methods `left_out`.
fn differences_from(
    methods: &BTreeMap<String, Allowed>,
    left_out: &[(&str, &str)],
    listed: &[Choice<'_>],
    never: &[Choice<'_>],
) -> Vec<Finding> {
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
            (None, false) => differences.push(Said::NotListed.of(method, "")),
            (Some(_), true) => differences.push(Said::ListedAndLeftOut.of(method, "")),
            (None, true) => {}
            (Some(listed), false) => {
                differences.extend(
                    allowed
                        .unknown
                        .iter()
                        .map(|unknown| Said::OfNoForm.of(method, unknown)),
                );
                differences.extend(allowed.choices.difference(listed).map(|(part, choice)| {
                    Said::ChoiceNotListed.of(method, format!("{part}: {choice}"))
                }));
                differences.extend(listed.difference(&allowed.choices).map(|(part, choice)| {
                    Said::ChoiceNotAllowed.of(method, format!("{part}: {choice}"))
                }));
            }
        }
    }
    differences.extend(
        held.keys()
            .map(|method| Said::ListedAsNoMethod.of(method, "")),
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
            .map(|(place, part, choice)| {
                Said::NeverCrossesInOneList.of(place, format!("{part}: {choice}"))
            }),
    );
    differences
}

/// What an object of no kind of these APIs is matched as, and the constant it is noted by.
const FOREIGN_ARM: (&str, &str) = ("Unknown", "FOREIGN");

/// What stands between what an arm of a hostile crate's notes matches and what it notes: of an object, and of a member.
const OBJECT_ARM: &str = "(_) =>";
const ARM_BLOCK: char = '{';
const MEMBER_ARM: &str = "(member) =>";
/// The start of a member's note (`chose(place, "part", "member")`), what holds its texts, and which of them the member is.
const CHOSE: &str = "chose(";
const QUOTE: char = '"';
const MEMBER_TEXT: usize = 3;
/// The module of the constants the kinds are noted by, and the end of each constant's name.
const NAMES: &str = "::names::";
const KIND: &str = "_KIND";

/// Returns each arm of a hostile crate's notes that notes another kind or member than it matches, and whether there is none.
///
/// `notes` is the crate's text; an arm is what it matches with what it notes, by name.
pub fn arms_misnamed(notes: &str) -> Vec<String> {
    told(arms_misnamed_in(notes))
}

fn arms_misnamed_in(notes: &str) -> Vec<Finding> {
    let arms = arms_noted(notes);
    if arms.is_empty() {
        return vec![Said::NotesNoArm.of("the notes", "")];
    }
    let misnamed = arms.into_iter().filter(|(matched, noted)| {
        if *matched == FOREIGN_ARM.0 {
            *noted != FOREIGN_ARM.1
        } else {
            letters(matched) != letters(noted)
        }
    });
    misnamed
        .map(|(matched, noted)| Said::NotedAsAnother.of(noted, matched))
        .collect()
}

/// Returns what each arm of a hostile crate's notes matches with what it notes, both by the name of the kind or member.
fn arms_noted(notes: &str) -> Vec<(&str, &str)> {
    // (rustfmt puts a long arm in braces of its own.)
    let begun = |text: &'_ str| -> usize {
        text.find(|character: char| !character.is_whitespace() && character != ARM_BLOCK)
            .unwrap_or(text.len())
    };
    let matched = |before: &'static str| {
        notes.match_indices(before).map(move |(at, _)| {
            (
                notes[..at].rsplit(PATH).next().unwrap_or_default(),
                &notes[at + before.len()..],
            )
        })
    };
    let mut arms = Vec::new();
    for (kind, after) in matched(OBJECT_ARM) {
        // A kind is noted by its text's constant, `alias::names::KIND_KIND`.
        let noted = &after[begun(after)..];
        let path = &noted[..noted
            .find(|character: char| ends_a_word(character) && !PATH.contains(character))
            .unwrap_or(noted.len())];
        let constant = path.rsplit(PATH).next().unwrap_or_default();
        // (An arm that notes nothing of its own ends in no constant: a `Result`'s of the driver.)
        if kind == FOREIGN_ARM.0 || path.contains(NAMES) {
            arms.push((kind, constant.strip_suffix(KIND).unwrap_or(constant)));
        }
    }
    for (member, after) in matched(MEMBER_ARM) {
        if let Some(call) = after[begun(after)..].strip_prefix(CHOSE) {
            arms.push((
                member,
                call.split(QUOTE).nth(MEMBER_TEXT).unwrap_or_default(),
            ));
        }
    }
    arms
}

#[cfg(test)]
#[path = "arguments_tests.rs"]
mod arguments_tests;
