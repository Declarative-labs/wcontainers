//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Whether every call of a suite's drive is whole: compared, each argument given and logged, each answer more than nothing.
//!
//! What a whole call holds is read from the interfaces' own text (interfaces.rs), never from the generator's lists, and
//! what a call leaves out is named here with its reason.

use std::collections::{BTreeMap, BTreeSet};

use super::arguments::{KEPT, LEFT_OUT, NO_BREAK, NO_MODULE};
use super::interfaces::{
    BOOL, DESCRIPTOR, GPU_ADDRESS, HELD_BYTES, Interfaces, LIST, Method, NUMBERS, OPTION, PATH,
    RESULT, Shape, TEXTS, Type, alias_of, export_key, export_of, interface_of, key, key_of,
    part_of,
};
use super::{RECEIVED, of_place, place_of};

/// What a call leaves out: its method's place, the part of its arguments or answer, and what is said of that part.
pub type Shortage<'a> = (&'a str, &'a str, &'a str);

/// The part of a call that is its answer.
pub const ANSWER: &str = "the answer";
/// The part of a call that is all its arguments.
const ARGUMENTS: &str = "the arguments";

/// What may be said of a part of a call.
pub const NOT_COMPARED: &str = "is not compared";
const NOT_LOGGED: &str = "is not logged";
pub const NOT_SHOWN: &str = "is not shown whole";
const NOT_WRITTEN: &str = "is not written with known bytes";
const ANOTHER_LENGTH: &str = "is not logged by the number of bytes lent";
const FAILURE: &str = "is a failure";
pub const NONE: &str = "is none";
const NEVER_NONE: &str = "is never none";
const EMPTY: &str = "is empty";
const ZERO: &str = "is zero";
const FALSE: &str = "is false";
const SAME: &str = "is the object of another part";
const ANOTHER_KIND: &str = "is an object of another kind";
const NEVER_LONG: &str = "is never as long as a limit";
const MADE_ONCE: &str = "is made once";
const NEVER_MADE: &str = "is never made";
const MADE_BY_ID: &str = "is made again only by its interface id, though a method creates one";

/// The suites a shortage is found in, by the name their API's code gives the interface.
const GRAPHICS: &[&str] = &["directx_graphics_infrastructure"];
const DEVICES: &[&str] = &["direct3d_11"];
const DEVICES_12: &[&str] = &["direct3d_12"];
const OF_GRAPHICS: &[&str] = &["directx_graphics_infrastructure", "direct3d_11"];
const OF_COMMON: &[&str] = &["direct3d_11", "direct3d_12"];

const NO_MAKER: &str = "no method of these APIs hands one out: the shader compiler and the root signature's serializer do";
const RECORDED: &str = "the serving glue answers what it recorded when it made the object, and never asks the implementation";
const BY_DESCRIPTION: &str = "its length follows from a description, not from a count: the glue takes that length and no other";
const WIDE_TEXT: &str =
    "it is a text: the C caller's limit sweep holds the serving glue's limit on its length";
const FLAT: &str = "a texture of two dimensions has no depth: any other front is refused";

/// The name of the list that follows, as a difference from it is told.
const LIST_OF_SHORTAGES: &str = "SHORT";

/// Everything a call of a suite's drives leaves out, each with the suites it is left out of and why.
pub const SHORT: &[(&[&str], Shortage<'static>, &str)] = &[
    (
        OF_COMMON,
        ("direct3d_common::Blob", "", NEVER_MADE),
        NO_MAKER,
    ),
    (
        OF_COMMON,
        ("direct3d_common::DestructionNotifier", "", NEVER_MADE),
        "no method of these APIs hands one out: it is only answered, by the other kinds",
    ),
    (
        OF_GRAPHICS,
        ("directx_graphics_infrastructure::Buffer", "", NEVER_MADE),
        "it is the kind an API built on this one binds, whose own kinds the suite makes",
    ),
    (
        OF_GRAPHICS,
        ("IDXGIInfoQueue::SetBreakOnCategory", "b_enable", FALSE),
        NO_BREAK,
    ),
    (
        OF_GRAPHICS,
        ("IDXGIInfoQueue::SetBreakOnID", "b_enable", FALSE),
        NO_BREAK,
    ),
    (
        OF_GRAPHICS,
        ("IDXGIInfoQueue::SetBreakOnSeverity", "b_enable", FALSE),
        NO_BREAK,
    ),
    (
        OF_GRAPHICS,
        ("IDXGISurface::GetDesc", "", NOT_COMPARED),
        RECORDED,
    ),
    (
        OF_GRAPHICS,
        ("IDXGISwapChain::GetDesc", "", NOT_COMPARED),
        RECORDED,
    ),
    (
        GRAPHICS,
        ("CreateDXGIFactory2", "flags", ZERO),
        "the calling glue refuses the one flag there is, which asks for the debug layer",
    ),
    (
        GRAPHICS,
        ("IDXGISwapChain::GetBuffer", ANSWER, FAILURE),
        "no API that binds a buffer is there: Direct3D 11's suite gets one",
    ),
    (
        DEVICES,
        ("D3D11CreateDevice", "adapter", NONE),
        "the hardware driver takes no adapter: D3D11CreateDeviceAndSwapChain is given one",
    ),
    (DEVICES, ("D3D11CreateDevice", "software", ZERO), NO_MODULE),
    (
        DEVICES,
        ("D3D11CreateDeviceAndSwapChain", "software", ZERO),
        NO_MODULE,
    ),
    (
        DEVICES,
        ("ID3D11InfoQueue::SetBreakOnCategory", "b_enable", FALSE),
        NO_BREAK,
    ),
    (
        DEVICES,
        ("ID3D11InfoQueue::SetBreakOnID", "b_enable", FALSE),
        NO_BREAK,
    ),
    (
        DEVICES,
        ("ID3D11InfoQueue::SetBreakOnSeverity", "b_enable", FALSE),
        NO_BREAK,
    ),
    (
        DEVICES,
        ("ID3D11Asynchronous::GetDataSize", "", NOT_COMPARED),
        RECORDED,
    ),
    (
        DEVICES,
        ("ID3D11Buffer::GetDesc", "", NOT_COMPARED),
        RECORDED,
    ),
    (
        DEVICES,
        ("ID3D11Query::GetDesc", "", NOT_COMPARED),
        RECORDED,
    ),
    (
        DEVICES,
        ("ID3D11Resource::GetType", "", NOT_COMPARED),
        RECORDED,
    ),
    (
        DEVICES,
        ("ID3D11Texture1D::GetDesc", "", NOT_COMPARED),
        RECORDED,
    ),
    (
        DEVICES,
        ("ID3D11Texture2D::GetDesc", "", NOT_COMPARED),
        RECORDED,
    ),
    (
        DEVICES,
        ("ID3D11Texture3D::GetDesc", "", NOT_COMPARED),
        RECORDED,
    ),
    (
        DEVICES,
        (
            "ID3D11Device1::OpenSharedResourceByName",
            "lp_name",
            NEVER_LONG,
        ),
        WIDE_TEXT,
    ),
    (
        DEVICES,
        ("ID3D11DeviceContext2::BeginEventInt", "label", NEVER_LONG),
        WIDE_TEXT,
    ),
    (
        DEVICES,
        ("ID3D11DeviceContext2::SetMarkerInt", "label", NEVER_LONG),
        WIDE_TEXT,
    ),
    (
        DEVICES,
        ("ID3DUserDefinedAnnotation::BeginEvent", "name", NEVER_LONG),
        WIDE_TEXT,
    ),
    (
        DEVICES,
        ("ID3DUserDefinedAnnotation::SetMarker", "name", NEVER_LONG),
        WIDE_TEXT,
    ),
    (
        DEVICES,
        (
            "ID3D11Device::CreateBuffer",
            "initial_data.sys_mem",
            NEVER_LONG,
        ),
        BY_DESCRIPTION,
    ),
    (
        DEVICES,
        ("ID3D11Device::CreateTexture1D", "initial_data", NEVER_LONG),
        BY_DESCRIPTION,
    ),
    (
        DEVICES,
        (
            "ID3D11Device::CreateTexture1D",
            "initial_data[].sys_mem",
            NEVER_LONG,
        ),
        BY_DESCRIPTION,
    ),
    (
        DEVICES,
        ("ID3D11Device::CreateTexture2D", "initial_data", NEVER_LONG),
        BY_DESCRIPTION,
    ),
    (
        DEVICES,
        (
            "ID3D11Device::CreateTexture2D",
            "initial_data[].sys_mem",
            NEVER_LONG,
        ),
        BY_DESCRIPTION,
    ),
    (
        DEVICES,
        ("ID3D11Device::CreateTexture3D", "initial_data", NEVER_LONG),
        BY_DESCRIPTION,
    ),
    (
        DEVICES,
        (
            "ID3D11Device::CreateTexture3D",
            "initial_data[].sys_mem",
            NEVER_LONG,
        ),
        BY_DESCRIPTION,
    ),
    (
        DEVICES,
        (
            "ID3D11DeviceContext::UpdateSubresource",
            "src_data",
            NEVER_LONG,
        ),
        BY_DESCRIPTION,
    ),
    (
        DEVICES,
        (
            "ID3D11DeviceContext1::UpdateSubresource1",
            "src_data",
            NEVER_LONG,
        ),
        BY_DESCRIPTION,
    ),
    (
        DEVICES,
        (
            "ID3D11Device::CreateTexture2D",
            "desc.sample_desc.quality",
            ZERO,
        ),
        "one sample has quality 0 alone",
    ),
    (
        DEVICES,
        ("ID3D11Device::SetExceptionMode", "raise_flags", ZERO),
        "the calling glue refuses any flag, which would raise an exception through our frames",
    ),
    (
        DEVICES,
        (
            "ID3D11DeviceContext::UpdateSubresource",
            "dst_box.front",
            ZERO,
        ),
        FLAT,
    ),
    (
        DEVICES,
        (
            "ID3D11DeviceContext1::UpdateSubresource1",
            "dst_box.front",
            ZERO,
        ),
        FLAT,
    ),
    (
        DEVICES,
        ("ID3D11DeviceContext::Map", "the answer.data", NOT_SHOWN),
        "the memory lent is compared by what the program reads and writes of it (the recorder's tests/lending.rs)",
    ),
    (
        DEVICES_12,
        (
            "ID3D12GraphicsCommandList::SOSetTargets",
            "views[].buffer_filled_size_location",
            SAME,
        ),
        "the suite holds one buffer: the two addresses of it are told apart by their offsets",
    ),
];

/// The marks of a line the drive notes.
pub const ANSWERED: &str = " -> ";
const WROTE: &str = " wrote ";
/// What the label of a call of the null-element drive ends with.
const NULLED: &str = " with every object element and optional list none";
/// The marks a text is shown in, left out before a line is read: no known text holds one.
const QUOTES: [char; 2] = ['"', '\\'];

/// How the log and the answers show a value.
const NOTHING: &str = "nothing";
const AN_OBJECT: &str = "an object";
const NO_VALUES: [&str; 2] = ["None", "none"];
const SOME: &str = "Some(";
const SUCCESS: &str = "Ok(";
pub const FAILED: &str = "Err(";
const TRUE_TEXT: &str = "true";
const FALSE_TEXT: &str = "false";
const IDENTITY: char = '#';
const AT_BYTE: &str = " at byte ";
const AT_INDEX: &str = " at ";
const BYTES: &str = " bytes";
const SEPARATOR: &str = ", ";
/// What a parameter's name ends with before its value, and an object's kind before its number.
const GIVEN: &str = "=";
const AFTER_A_KIND: char = '@';
/// The characters after a value, and those of a number that are no letter and no digit.
const AFTER_A_VALUE: [char; 4] = [',', ')', ']', ' '];
const IN_A_NUMBER: [char; 3] = ['.', '-', '+'];
/// What the name of a list's elements ends with.
pub const ELEMENTS_OF: &str = "[]";
const FIELD: &str = ": ";
const FIELDS: [&str; 2] = [" { ", " }"];
const VALUES: [&str; 2] = ["(", ")"];
const ELEMENTS: [&str; 2] = ["[", "]"];
/// What a line past the recorder's longest ends with, after its length (recorder.rs `shortened`).
const DIGEST: &str = " bytes of digest ";

/// The most elements a list of the suite's or the recorder's own holds; one driven at a limit holds more.
const ORDINARY: usize = 2;

/// One call the drive noted: the method's place, the kind it was called on, and its lines.
#[derive(Debug, Default, PartialEq)]
struct Call<'a> {
    place: &'a str,
    /// The kind, none of an export.
    kind: Option<&'a str>,
    /// Whether every object element and optional list was passed none.
    nulled: bool,
    answer: Option<&'a str>,
    wrote: Vec<&'a str>,
    received: &'a str,
}

/// Returns the calls the lines tell, each ending with the line of what the implementation received.
fn calls(lines: &[String]) -> Vec<Call<'_>> {
    let mut calls = Vec::new();
    let mut call = Call::default();
    for line in lines {
        if let Some((label, received)) = line.split_once(RECEIVED) {
            let (label, nulled) = label
                .strip_suffix(NULLED)
                .map_or((label, false), |label| (label, true));
            let place = place_of(label);
            let kind = label
                .strip_prefix(place)
                .and_then(|rest| rest.split_whitespace().last());
            calls.push(Call {
                place,
                kind,
                nulled,
                received,
                ..std::mem::take(&mut call)
            });
        } else if let Some((_, wrote)) = line.split_once(WROTE) {
            call.wrote.push(wrote);
        } else if let Some((_, answer)) = line.split_once(ANSWERED) {
            call.answer = Some(answer);
        }
    }
    calls
}

/// A reader of the text a value is shown as, by the value's type.
pub struct Shown<'a> {
    interfaces: &'a Interfaces,
    rest: &'a str,
    /// Whether each object is named, as the log of arguments names it; an answer says only that it is one.
    named: bool,
    /// Each part that is short of a value, with what is said of it.
    pub short: Vec<(String, &'static str)>,
    /// Each part that holds more than nothing: a number, true, a text, or an optional value given.
    pub given: Vec<String>,
    /// Each object, as it is named, with the part it is.
    objects: Vec<(String, &'a str)>,
    /// How many elements each list held.
    pub lists: Vec<(String, usize)>,
}

impl<'a> Shown<'a> {
    fn new(interfaces: &'a Interfaces, rest: &'a str) -> Shown<'a> {
        Shown {
            interfaces,
            rest,
            named: false,
            short: Vec::new(),
            given: Vec::new(),
            objects: Vec::new(),
            lists: Vec::new(),
        }
    }

    fn say(&mut self, part: &str, what: &'static str) {
        self.short.push((part.to_string(), what));
    }

    /// Notes the value at `part`: one that is nothing is short of a value, as `what` says.
    fn told(&mut self, part: &str, nothing: bool, what: &'static str) {
        if nothing {
            self.say(part, what)
        } else {
            self.given.push(part.to_string())
        }
    }

    /// Passes `mark` where it comes next; none where it does not.
    fn pass(&mut self, mark: &str) -> Option<()> {
        self.rest = self.rest.strip_prefix(mark)?;
        Some(())
    }

    /// Passes the text up to the first character `ends` names, and returns it.
    fn pass_until(&mut self, ends: impl Fn(char) -> bool) -> &'a str {
        let (before, rest) = self
            .rest
            .split_at(self.rest.find(ends).unwrap_or(self.rest.len()));
        self.rest = rest;
        before
    }

    /// Reads a number; none where none comes next.
    fn read_number(&mut self, part: &str) -> Option<()> {
        let number: f64 = self
            .pass_until(|character| {
                !(character.is_ascii_alphanumeric() || IN_A_NUMBER.contains(&character))
            })
            .parse()
            .ok()?;
        self.told(part, number == 0.0, ZERO);
        Some(())
    }

    /// Reads an object of one of `kinds`: its name in the log, or that it is one in an answer.
    fn read_object(&mut self, part: &str, kinds: &[&str]) -> Option<()> {
        if !self.named && self.pass(AN_OBJECT).is_some() {
            return Some(());
        }
        if !self.rest.starts_with(IDENTITY) {
            return None;
        }
        let name = self.pass_until(|character| AFTER_A_VALUE.contains(&character));
        let kind = name
            .trim_start_matches(IDENTITY)
            .split(AFTER_A_KIND)
            .next()
            .unwrap_or_default();
        if !kinds.contains(&kind) {
            self.say(part, ANOTHER_KIND);
        }
        self.objects.push((part.to_string(), name));
        Some(())
    }

    /// Reads the elements of a list at `part`, to the list's end; none where one is not shown whole.
    fn read_elements(&mut self, part: &str, element: &Type, address: Option<&Type>) -> Option<()> {
        self.pass(ELEMENTS[0])?;
        let mut count = usize::default();
        let read = loop {
            if self.pass(ELEMENTS[1]).is_some() {
                break Some(());
            }
            if count > 0 && self.pass(SEPARATOR).is_none()
                || self
                    .read(&format!("{part}{ELEMENTS_OF}"), element, address)
                    .is_none()
            {
                break None;
            }
            count += 1;
        };
        self.lists.push((part.to_string(), count));
        if count == 0 {
            self.say(part, EMPTY);
        }
        read
    }

    /// Reads the fields of a structure at `part`, each not there told apart from those that are.
    fn read_fields(
        &mut self,
        part: &str,
        fields: &[(String, Type)],
        address: Option<&Type>,
    ) -> Option<()> {
        self.pass_until(|character| !character.is_alphanumeric());
        self.pass(FIELDS[0])?;
        for (field, ty) in fields {
            let part = part_of(part, field);
            if self.pass(&format!("{field}{FIELD}")).is_none() {
                self.say(&part, NOT_SHOWN);
                continue;
            }
            self.read(&part, ty, address)?;
            let _ = self.pass(SEPARATOR);
        }
        self.pass(FIELDS[1])
    }

    /// Reads the member shown of the several `members` at `part`: an object by its kind, any other by its name.
    fn read_members(&mut self, part: &str, members: &[(String, Type)]) -> Option<()> {
        let kinds: Vec<&str> = members
            .iter()
            .filter_map(|(_, ty)| {
                if let Type::Object(kind) = ty {
                    Some(kind.as_str())
                } else {
                    None
                }
            })
            .collect();
        if !kinds.is_empty() {
            return self.read_object(part, &kinds);
        }
        let name = self.pass_until(|character| !character.is_alphanumeric());
        let (member, ty) = members.iter().find(|(member, _)| member == name)?;
        self.pass(VALUES[0])?;
        self.read(&part_of(part, member), ty, None)?;
        self.pass(VALUES[1])
    }

    /// Reads the value at `part` of type `ty`; none where the text shows no value of the type.
    ///
    /// `address` is what a structure's `Address` stands for.
    fn read(&mut self, part: &str, ty: &Type, address: Option<&Type>) -> Option<()> {
        let (name, arguments) = match ty {
            Type::Object(kind) => return self.read_object(part, &[kind]),
            Type::List(element) | Type::Array(element) => {
                return self.read_elements(part, element, address);
            }
            Type::Tuple(parts) => {
                self.pass(VALUES[0])?;
                for (at, ty) in parts.iter().enumerate() {
                    self.read(&part_of(part, at), ty, address)?;
                    let _ = self.pass(SEPARATOR);
                }
                return self.pass(VALUES[1]);
            }
            Type::Named(name, arguments) => (name.as_str(), arguments),
        };
        let given = arguments.first();
        match (name, given) {
            (OPTION, Some(ty)) => {
                if NO_VALUES.iter().any(|none| self.pass(none).is_some()) {
                    self.say(part, NONE);
                    return Some(());
                }
                self.given.push(part.to_string());
                // (An object or a structure holding one is shown as itself, any other value given as one given.)
                let marked = self.pass(SOME).is_some();
                self.read(part, ty, address)?;
                if marked {
                    self.pass(VALUES[1])
                } else {
                    Some(())
                }
            }
            (RESULT, Some(ty)) => {
                if self.rest.starts_with(FAILED) {
                    self.say(part, FAILURE);
                    self.rest = "";
                    return Some(());
                }
                self.pass(SUCCESS)?;
                self.read(part, ty, address)?;
                self.pass(VALUES[1])
            }
            (LIST, Some(element)) => self.read_elements(part, element, address),
            (BOOL, _) => {
                let is_false = self.pass(FALSE_TEXT).is_some();
                self.told(part, is_false, FALSE);
                if is_false {
                    Some(())
                } else {
                    self.pass(TRUE_TEXT)
                }
            }
            (HELD_BYTES, _) => {
                self.read_number(part)?;
                self.pass(BYTES)
            }
            (GPU_ADDRESS | DESCRIPTOR, _) => {
                let fields = self.interfaces.shapes.get(name);
                let Some(Shape::Fields(fields)) = fields else {
                    return None;
                };
                let [(_, Type::Object(kind)), (of, _)] = fields.as_slice() else {
                    return None;
                };
                self.read_object(part, &[kind])?;
                self.pass(if name == GPU_ADDRESS {
                    AT_BYTE
                } else {
                    AT_INDEX
                })?;
                self.read_number(&part_of(part, of))
            }
            _ if TEXTS.contains(&name) => {
                let text = self.pass_until(|character| AFTER_A_VALUE.contains(&character));
                self.told(part, text.is_empty(), EMPTY);
                Some(())
            }
            _ if NUMBERS.contains(&name) => self.read_number(part),
            _ => match (self.interfaces.shapes.get(name), address) {
                (Some(Shape::Number), _) => {
                    self.pass_until(|character| !character.is_alphanumeric());
                    self.pass(VALUES[0])?;
                    self.read_number(part)?;
                    self.pass(VALUES[1])
                }
                (Some(Shape::Fields(fields)), _) => {
                    self.read_fields(part, fields, given.or(address))
                }
                (Some(Shape::Members(members)), _) => self.read_members(part, members),
                // (The one name no API declares is the structure's own: what its addresses are.)
                (None, Some(address)) => self.read(part, address, None),
                (None, _) => None,
            },
        }
    }
}

/// Returns whether a parameter of type `ty` is passed none by the null-element drive: a list that may be none, or whose elements may be.
fn may_be_nulled(ty: &Type) -> bool {
    let optional = |ty: &Type| {
        if let Type::Named(name, given) = ty {
            (name == OPTION).then(|| given.first()).flatten().cloned()
        } else {
            None
        }
    };
    match ty {
        Type::List(element) => optional(element).is_some(),
        _ => matches!(optional(ty), Some(Type::List(_))),
    }
}

/// What the calls of one API's drive leave out, by place, part and what is said of it.
#[derive(Default)]
pub struct Found(BTreeSet<(String, String, &'static str)>);

impl Found {
    pub fn say(&mut self, place: &str, part: &str, what: &'static str) {
        self.0.insert((place.to_string(), part.to_string(), what));
    }

    fn say_all(&mut self, place: &str, short: Vec<(String, &'static str)>) {
        short
            .into_iter()
            .for_each(|(part, what)| self.say(place, &part, what));
    }
}

/// Reads the answer `text` of a call of `place`, which its method declares as `ty`.
pub fn read_answer<'a>(interfaces: &'a Interfaces, text: &'a str, ty: &Type) -> Shown<'a> {
    let mut shown = Shown::new(interfaces, text);
    if *ty == Type::Tuple(Vec::new()) {
        if text != NOTHING {
            shown.say(ANSWER, NOT_SHOWN);
        }
        return shown;
    }
    if shown.read(ANSWER, ty, None).is_none() || !shown.rest.is_empty() {
        shown.say(ANSWER, NOT_SHOWN);
    }
    shown
}

/// Reads the arguments a line of the implementation's log shows, `text` from after the place's bracket.
fn read_arguments<'a>(interfaces: &'a Interfaces, text: &'a str, method: &Method) -> Shown<'a> {
    let mut shown = Shown {
        named: true,
        ..Shown::new(interfaces, text)
    };
    for (parameter, ty) in &method.parameters {
        if shown.pass(&[parameter, GIVEN].concat()).is_none()
            || shown.read(parameter, ty, None).is_none()
        {
            shown.say(parameter, NOT_SHOWN);
            // The next parameter is looked for from its name on.
            let next = method
                .parameters
                .iter()
                .skip_while(|(name, _)| name != parameter)
                .nth(1)
                .map(|(name, _)| [SEPARATOR, name, GIVEN].concat());
            shown.rest = next
                .and_then(|next| shown.rest.find(&next))
                .map_or("", |at| &shown.rest[at..]);
        }
        let _ = shown.pass(SEPARATOR);
    }
    // Nothing follows the last one but the bracket's end (a line read to no parameter's name has no rest).
    if !shown.rest.is_empty() && shown.pass(VALUES[1]).is_none() {
        shown.say(ARGUMENTS, NOT_SHOWN);
    }
    shown
}

/// Returns `line` without the marks its texts are shown in.
fn bare(line: &str) -> String {
    line.replace(QUOTES, "")
}

/// Returns the text of the implementation's own line of a call of `place` among all it `received`, from after its bracket.
fn own_line<'a>(received: &'a str, place: &str) -> Option<&'a str> {
    let inside = received.trim_start_matches(ELEMENTS[0]);
    let at = inside.match_indices(place).map(|(at, _)| at).find(|at| {
        of_place(&inside[*at..], place) && (*at == 0 || inside[..*at].ends_with(SEPARATOR))
    })?;
    Some(&inside[at + place.len() + VALUES[0].len()..])
}

/// Holds one call of `method` to what a whole call is, and says in `found` what it leaves out.
fn hold(interfaces: &Interfaces, call: &Call<'_>, method: &Method, found: &mut Found) {
    let place = call.place;
    match call.answer {
        None => found.say(place, ANSWER, NOT_COMPARED),
        Some(answer) => found.say_all(
            place,
            read_answer(interfaces, &bare(answer), &method.answer).short,
        ),
    }
    // The suite reads its bytes back after the call: what they are, and how many it lent.
    let mut lent = Vec::new();
    for (at, (parameter, _)) in method
        .parameters
        .iter()
        .filter(|(_, ty)| holds_bytes(ty))
        .enumerate()
    {
        let known = call.wrote.get(at).and_then(|wrote| {
            let mut shown = Shown::new(interfaces, wrote);
            shown.read(
                parameter,
                &Type::List(Box::new(Type::Named(NUMBERS[0].to_string(), Vec::new()))),
                None,
            )?;
            shown.short.is_empty().then_some(shown.lists)
        });
        match known {
            Some(lists) => lent.extend(lists),
            None => found.say(place, parameter, NOT_WRITTEN),
        }
    }
    let received = bare(call.received);
    let Some(line) = own_line(&received, place) else {
        return found.say(place, "", NOT_LOGGED);
    };
    for (parameter, count) in &lent {
        let logged = |mark: &str| line.contains(&format!("{parameter}{GIVEN}{mark}{count}{BYTES}"));
        if !logged("") && !logged(SOME) {
            found.say(place, parameter, ANOTHER_LENGTH);
        }
    }
    let shown = read_arguments(interfaces, line, method);
    if call.nulled {
        for (parameter, _) in method.parameters.iter().filter(|(_, ty)| may_be_nulled(ty)) {
            let nulled = shown.short.iter().any(|(part, what)| {
                part.trim_end_matches(ELEMENTS_OF) == parameter && *what == NONE
            });
            if !nulled {
                found.say(place, parameter, NEVER_NONE);
            }
        }
        return;
    }
    let mut seen = BTreeSet::new();
    for (part, object) in &shown.objects {
        if !seen.insert(*object) {
            found.say(place, part, SAME);
        }
    }
    found.say_all(place, shown.short);
}

/// Returns whether a parameter of type `ty` is bytes of the caller's, given or not.
pub fn holds_bytes(ty: &Type) -> bool {
    matches!(ty, Type::Named(name, given) if name == HELD_BYTES || name == OPTION && given.iter().any(holds_bytes))
}

/// Returns each method of the API `alias`'s library and kinds, by its key, with each kind whose objects answer it (none: an export).
pub fn methods_of<'a>(
    interfaces: &'a Interfaces,
    alias: &str,
) -> BTreeMap<String, (&'a Method, Vec<Option<String>>)> {
    let mut methods: BTreeMap<String, (&Method, Vec<Option<String>>)> = BTreeMap::new();
    let Some((library, read)) = interfaces.library(alias) else {
        return methods;
    };
    for method in &read.methods {
        methods.insert(export_key(alias, &method.name), (method, vec![None]));
    }
    for (name, library) in interfaces.extended([library]) {
        for (kind, bounds) in &library.kinds {
            for (name, answered) in interfaces
                .extended(bounds.iter().map(String::as_str))
                .into_iter()
                .map(|(of, answered)| ((alias_of(name), of), answered))
            {
                for method in &answered.methods {
                    methods
                        .entry(key(&interface_of(name.1), &method.name))
                        .or_insert((method, Vec::new()))
                        .1
                        .push(Some([name.0, kind.as_str()].join(PATH)));
                }
            }
        }
    }
    methods
}

/// Returns every kind of object of the API `alias`'s library and of those it extends.
fn kinds_of(interfaces: &Interfaces, alias: &str) -> Vec<String> {
    let library = interfaces.library(alias).map(|(name, _)| name);
    let kinds = |(name, read): (&str, &super::interfaces::Trait)| {
        read.kinds
            .iter()
            .filter(|(_, bounds)| {
                bounds
                    .iter()
                    .any(|bound| interfaces.traits.contains_key(bound))
            })
            .map(|(kind, _)| [alias_of(name), kind.as_str()].join(PATH))
            .collect::<Vec<_>>()
    };
    interfaces
        .extended(library)
        .into_iter()
        .flat_map(kinds)
        .collect()
}

/// Adds the part of each list a value of type `ty` at `part` holds.
pub fn lists_of(interfaces: &Interfaces, part: &str, ty: &Type, lists: &mut Vec<String>) {
    match ty {
        Type::List(element) => {
            lists.push(part.to_string());
            lists_of(interfaces, &format!("{part}{ELEMENTS_OF}"), element, lists);
        }
        Type::Array(element) => {
            lists_of(interfaces, &format!("{part}{ELEMENTS_OF}"), element, lists)
        }
        Type::Tuple(parts) => parts
            .iter()
            .enumerate()
            .for_each(|(at, ty)| lists_of(interfaces, &part_of(part, at), ty, lists)),
        Type::Object(_) => {}
        Type::Named(name, given) => match (name.as_str(), interfaces.shapes.get(name)) {
            (LIST, _) => given.iter().for_each(|element| {
                lists_of(
                    interfaces,
                    part,
                    &Type::List(Box::new(element.clone())),
                    lists,
                )
            }),
            (OPTION, _) => given
                .iter()
                .for_each(|ty| lists_of(interfaces, part, ty, lists)),
            (RESULT, _) => given
                .iter()
                .take(1)
                .for_each(|ty| lists_of(interfaces, part, ty, lists)),
            (_, Some(Shape::Fields(fields))) => fields
                .iter()
                .for_each(|(field, ty)| lists_of(interfaces, &part_of(part, field), ty, lists)),
            (_, Some(Shape::Members(members))) => members
                .iter()
                .for_each(|(member, ty)| lists_of(interfaces, &part_of(part, member), ty, lists)),
            _ => {}
        },
    }
}

/// Returns each list a line of the limit drive shows past the ordinary, of an answer or of the arguments received.
fn long_lists<'a>(
    line: &'a str,
    methods: &BTreeMap<String, (&'a Method, Vec<Option<String>>)>,
    interfaces: &'a Interfaces,
) -> Vec<(String, String)> {
    let (place, shown) = if let Some((label, received)) = line.split_once(RECEIVED) {
        let place = label.split_whitespace().next().unwrap_or_default();
        let (Some((method, _)), received) = (methods.get(&key_of(place)), bare(received)) else {
            return Vec::new();
        };
        let cut = received
            .rfind(DIGEST)
            .and_then(|at| received[..at].rfind(SEPARATOR))
            .map_or(received.as_str(), |at| &received[..at]);
        (
            place,
            own_line(cut, place)
                .map(|line| read_arguments(interfaces, line, method).lists)
                .unwrap_or_default(),
        )
    } else if let Some((place, answer)) = line.split_once(ANSWERED) {
        let Some((method, _)) = methods.get(&key_of(place)) else {
            return Vec::new();
        };
        (
            place,
            read_answer(interfaces, &bare(answer), &method.answer).lists,
        )
    } else {
        return Vec::new();
    };
    shown
        .into_iter()
        .filter(|(_, count)| *count > ORDINARY)
        .map(|(part, _)| (key_of(place), part))
        .collect()
}

/// Returns whether the list `part` of the method of key `place` is never driven at a limit, as `SHORT` says.
pub fn is_long_elsewhere(place: &str, part: &str) -> bool {
    SHORT
        .iter()
        .any(|(_, (of, list, what), _)| *what == NEVER_LONG && *list == part && key_of(of) == place)
}

/// Returns the name of every interface and export of the API `alias`: its kinds' and its library's, and those of the APIs it extends.
///
/// An interface of no method of its own is left out.
pub fn interfaces_answered(alias: &str) -> BTreeSet<String> {
    let interfaces = Interfaces::of_every_api();
    let libraries = interfaces.extended(interfaces.library(alias).map(|(name, _)| name));
    let kinds = libraries
        .iter()
        .flat_map(|(_, library)| library.kinds.iter().flat_map(|(_, bounds)| bounds));
    let answered = interfaces
        .extended(kinds.map(String::as_str))
        .into_iter()
        .filter(|(_, read)| !read.methods.is_empty())
        .map(|(name, _)| interface_of(name));
    answered
        .chain(libraries.iter().flat_map(|(name, library)| {
            library
                .methods
                .iter()
                .filter_map(|method| export_of(alias_of(name), &method.name))
        }))
        .collect()
}

/// Returns every method of the API `alias` whose answer the suite compares with no other, by its key.
///
/// No call of it reaches an implementation through both glues, or the glue answers it: `LEFT_OUT` and `SHORT` say why. (The
/// immediate context the glue holds is compared all the same, as an object or none.)
pub fn not_compared(alias: &str) -> BTreeSet<String> {
    let interfaces = Interfaces::of_every_api();
    let methods = methods_of(&interfaces, alias);
    let short = SHORT
        .iter()
        .filter(|(suites, (.., what), _)| suites.contains(&alias) && *what == NOT_COMPARED)
        .map(|(_, (place, ..), _)| *place);
    LEFT_OUT
        .iter()
        .filter(|(_, why)| *why != KEPT)
        .map(|(place, _)| *place)
        .chain(short)
        .map(key_of)
        .filter(|place| methods.contains_key(place))
        .collect()
}

/// Returns how the drive of the API `alias`'s suite differs from one whose every call is whole but for what `SHORT` names.
///
/// `lines` is what the drive noted of a recorder called directly, `limits` what the limit drive noted, and `made` how many
/// objects of each kind the suite made, with the method that made the second. A shortage `SHORT` does not name is told, and one it names that is not found.
pub fn differences(
    alias: &str,
    lines: &[String],
    limits: &[String],
    made: &[(&str, usize, &str)],
) -> Vec<String> {
    let interfaces = Interfaces::of_every_api();
    let methods = methods_of(&interfaces, alias);
    let left_out: BTreeSet<String> = LEFT_OUT.iter().map(|(place, _)| key_of(place)).collect();
    let mut found = Found::default();
    let calls = calls(lines);
    let mut called: BTreeSet<(String, Option<String>, bool)> = BTreeSet::new();
    let count = |kind: &str| {
        made.iter()
            .filter(|(of, ..)| *of == kind)
            .map(|(_, count, _)| count)
            .sum::<usize>()
    };
    for call in calls
        .iter()
        .filter(|call| call.kind.is_none_or(|kind| count(kind) > 0))
    {
        let place = key_of(call.place);
        called.insert((place.clone(), call.kind.map(str::to_string), call.nulled));
        match methods.get(&place) {
            Some((method, _)) => hold(&interfaces, call, method, &mut found),
            None => found.say(call.place, "", NOT_SHOWN),
        }
    }
    let long: BTreeSet<(String, String)> = limits
        .iter()
        .flat_map(|line| long_lists(line, &methods, &interfaces))
        .collect();
    for (place, (method, kinds)) in methods
        .iter()
        .filter(|(place, _)| !left_out.contains(*place))
    {
        let nulled = method.parameters.iter().any(|(_, ty)| may_be_nulled(ty));
        // (A kind never made is a shortage of its own.)
        let kinds: Vec<&Option<String>> = kinds
            .iter()
            .filter(|kind| kind.as_deref().is_none_or(|kind| count(kind) > 0))
            .collect();
        for (drive, what) in [(false, NOT_COMPARED), (true, NEVER_NONE)]
            .into_iter()
            .filter(|(drive, _)| !drive || nulled)
        {
            let missing: Vec<&Option<String>> = kinds
                .iter()
                .copied()
                .filter(|kind| !called.contains(&(place.clone(), (*kind).clone(), drive)))
                .collect();
            if !missing.is_empty() && missing.len() == kinds.len() {
                found.say(place, "", what);
                continue;
            }
            missing
                .into_iter()
                .for_each(|kind| found.say(place, kind.as_deref().unwrap_or_default(), what));
        }
        if called.iter().all(|(of, ..)| of != place) {
            continue;
        }
        let mut lists = Vec::new();
        method
            .parameters
            .iter()
            .for_each(|(parameter, ty)| lists_of(&interfaces, parameter, ty, &mut lists));
        lists_of(&interfaces, ANSWER, &method.answer, &mut lists);
        lists
            .into_iter()
            .filter(|part| !long.contains(&(place.clone(), part.clone())))
            .for_each(|part| found.say(place, &part, NEVER_LONG));
    }
    for kind in kinds_of(&interfaces, alias) {
        match count(&kind) {
            0 => found.say(&kind, "", NEVER_MADE),
            1 => found.say(&kind, "", MADE_ONCE),
            _ => {
                let by_id = made
                    .iter()
                    .any(|(of, _, method)| *of == kind && method.contains(BY_ID));
                if by_id
                    && methods.iter().any(|(place, (method, _))| {
                        !left_out.contains(place) && creates(method, &kind)
                    })
                {
                    found.say(&kind, "", MADE_BY_ID);
                }
            }
        }
    }
    differences_from(
        found,
        &SHORT
            .iter()
            .filter(|(suites, ..)| suites.contains(&alias))
            .map(|(_, shortage, _)| *shortage)
            .collect::<Vec<_>>(),
        LIST_OF_SHORTAGES,
    )
}

/// Returns whether a suite of the API `alias` makes an object of `kind`: each but those `SHORT` names as never made.
pub fn is_made(alias: &str, kind: &str) -> bool {
    !SHORT.iter().any(|(suites, (of, _, what), _)| {
        suites.contains(&alias) && *of == kind && *what == NEVER_MADE
    })
}

/// The mark between the method that made an object and the kind its interface id asked for.
const BY_ID: &str = " for ";
/// What the name of a method that creates an object starts with.
const CREATIONS: [&str; 2] = ["create", "enum"];

/// Returns whether `method` creates an object of `kind` and hands out that alone.
fn creates(method: &Method, kind: &str) -> bool {
    let handed_out = |ty: &Type| matches!(ty, Type::Object(of) if of == kind);
    let answers = match &method.answer {
        Type::Named(_, given) => given.first().is_some_and(handed_out),
        ty => handed_out(ty),
    };
    answers && CREATIONS.iter().any(|start| method.name.starts_with(start))
}

/// Returns each shortage found that `named` does not name, and each it names that is not found.
///
/// `list` is what the named are listed as.
pub fn differences_from(found: Found, named: &[Shortage<'_>], list: &str) -> Vec<String> {
    let found: BTreeSet<(String, String, &str)> = found
        .0
        .into_iter()
        .map(|(place, part, what)| (key_of(&place), part, what))
        .collect();
    let named: BTreeSet<(String, String, &str)> = named
        .iter()
        .map(|(place, part, what)| (key_of(place), (*part).to_string(), *what))
        .collect();
    let tell = |(place, part, what): &(String, String, &str)| format!("{place} {part} {what}");
    let untold = found
        .difference(&named)
        .map(|shortage| format!("{}, and nothing says why", tell(shortage)));
    untold
        .chain(
            named
                .difference(&found)
                .map(|shortage| format!("{}, as {list} says, and it is not so", tell(shortage))),
        )
        .collect()
}

#[cfg(test)]
#[path = "whole_tests.rs"]
mod whole_tests;
