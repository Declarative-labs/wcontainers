//! The hand-written input: which part of the metadata each API crate is, and the mapping rule's exception lines.
//!
//! Everything else the generator writes follows MAPPING.md from the metadata alone.

use crate::undo::Reliance;

/// One outside API, one crate.
pub struct Api {
    /// The crate's folder under crates/, the API's name.
    pub folder: &'static str,
    /// The top-level trait, named for the folder: the library, its exports, and one associated type per object kind.
    pub top_trait: Option<&'static str>,
    pub summary: &'static str,
    /// Metadata namespaces whose every interface, record and constant belongs to this crate.
    pub namespaces: &'static [&'static str],
    /// Metadata namespaces of which this crate holds only what the other crates of the set name.
    pub referenced_namespaces: &'static [&'static str],
    /// The library whose exports are the top-level trait's methods.
    pub library: Option<&'static str>,
    pub function_prefixes: &'static [&'static str],
    pub type_prefixes: &'static [&'static str],
    pub interface_prefixes: &'static [&'static str],
    /// Interfaces of these namespaces that belong to another library (another API), with the reason.
    pub left_out: &'static [&'static str],
    /// What the names of the constants and structures of those interfaces' library start with, which are left out with them.
    pub left_out_data: &'static [&'static str],
    /// Interfaces only ever met as the base of other interfaces: no object is of exactly this kind.
    pub abstract_bases: &'static [&'static str],
    /// The other crates of the set this crate's interface names.
    pub depends_on: &'static [&'static str],
    /// The other APIs whose top-level traits are supertraits of this one's: its objects answer their interfaces.
    pub supertraits: &'static [&'static str],
    /// Other interfaces an object kind answers through QueryInterface, as (kind's root interface, interfaces).
    pub faces: &'static [(&'static str, &'static [&'static str])],
    /// Interfaces every object kind of the API answers through QueryInterface, beside its own faces.
    pub every_kind: &'static [&'static str],
    /// A slice of the API: only these methods (`Interface::Method`) and exports, with the interfaces they need; empty for the whole API.
    ///
    /// The C tables keep every entry, those left out null.
    pub only: &'static [&'static str],
    /// The mapping rule's exception lines: each a C form the metadata alone does not describe, with the fact the header's documentation gives.
    pub exceptions: &'static [Exception],
    /// The rows for exact methods (src/kinds.rs).
    ///
    /// A method whose effect could undo a fact a mark relies on, or one with a parameter of a kind the system trusts
    /// and acts on, and how the calling glue treats it.
    pub pins: &'static [Pin],
    /// How every value of each of the API's enumerations is judged; an enumeration no line judges fails the generator.
    pub judged: &'static [Judged],
    /// Values of the API's enumerations that the calling glue clears or refuses wherever a parameter passes them.
    pub specials: &'static [SpecialValue],
    /// The effects of every method of each of the API's interfaces and exports, judged an interface at a time.
    ///
    /// What none of its methods (but the pins) can do to a fact the marks rely on. An interface or export of the set no
    /// line judges fails the generator.
    pub effects: &'static [Effects],
}

impl Api {
    /// Returns the interfaces of other kinds an object of the kind rooted at `root` answers by QueryInterface.
    ///
    /// Its own faces, then those every kind of the API answers.
    pub fn faces_of(&self, root: &str) -> Vec<&'static str> {
        let own = self.faces.iter().filter(|(r, _)| *r == root).flat_map(|(_, faces)| faces.iter().copied());
        own.chain(self.every_kind.iter().copied().filter(|face| *face != root)).collect()
    }
}

/// One row for an exact method, and how the calling glue treats it.
#[derive(Clone, Copy, Debug)]
pub struct Pin {
    /// `Interface::Method`, or an export's name.
    pub method: &'static str,
    /// The facts the marks rely on that the row holds (none for a row about a parameter's kind alone).
    pub relies: &'static [Reliance],
    pub hold: Hold,
    /// The hostile test that tries the method through the calling glue.
    pub test: &'static str,
}

/// How the calling glue treats the method of a row.
#[derive(Clone, Copy, Debug)]
pub enum Hold {
    /// The glue answers `value` (a Rust expression of the method's result) and never calls the system.
    Answers { value: &'static str, why: &'static str },
    /// The glue clears the bits `mask` of the number `param` (one the metadata links to no enumeration) before the call.
    Clears { param: &'static str, mask: u32, why: &'static str },
    /// The glue refuses the call (E_INVALIDARG) when `when` holds, `{}` standing for the parameter `param`.
    Refuses { param: &'static str, when: &'static str, why: &'static str },
    /// The calling glue never calls the method: E_NOTIMPL, or nothing; a later milestone may hold it otherwise.
    NotCalled { why: &'static str },
    /// `param`, of a kind the system trusts and acts on, passes only as null (0); the glue refuses any other value.
    NullOnly { param: &'static str, why: &'static str },
}

const fn not_called(method: &'static str, relies: &'static [Reliance], why: &'static str, test: &'static str) -> Pin {
    Pin { method, relies, hold: Hold::NotCalled { why }, test }
}

/// Which values of an enumeration pass as plain numbers (src/kinds.rs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Values {
    /// Every value of the integer, declared or not, is plain: the system only compares it or checks it against the values it knows.
    Any,
    /// Only the declared values pass (for a flag set, only the declared bits); the calling glue refuses any other.
    Declared,
}

/// One judgment of every value of some enumerations, with its reason.
#[derive(Clone, Copy, Debug)]
pub struct Judged {
    pub enumerations: &'static [&'static str],
    pub values: Values,
    pub why: &'static str,
}

/// What the calling glue does with one value of an enumeration a parameter passes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Special {
    /// The value's bits are cleared before the call.
    Clear,
    /// The call is refused (E_INVALIDARG) when the value is passed (for a flag set, when any of its bits is set).
    Refuse,
}

/// One value of an enumeration the calling glue clears or refuses, with its reason and hostile test.
#[derive(Clone, Copy, Debug)]
pub struct SpecialValue {
    pub enumeration: &'static str,
    pub value: &'static str,
    pub rule: Special,
    pub why: &'static str,
    pub test: &'static str,
}

/// The effects of every method of some interfaces (or exports) judged together.
///
/// None of them, except a method a pin names, changes a fact a mark relies on.
#[derive(Clone, Copy, Debug)]
pub struct Effects {
    pub interfaces: &'static [&'static str],
    pub why: &'static str,
}

/// What a handle typedef of the metadata is (src/kinds.rs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleKind {
    /// A handle the system's kernel looks up in this process's tables and checks before acting on it.
    Kernel,
    /// A handle or address the system trusts and acts on as it is (a module, a pointer).
    Trusted,
    /// A plain number with a typedef of its own (a color, a status of another kind).
    Number,
}

/// Every typedef of one value the metadata declares that the set's methods or records name, and what it is; one no line names fails the generator.
pub const HANDLES: &[(&str, HandleKind, &str)] = &[
    ("HANDLE", HandleKind::Kernel, "an object handle the kernel looks up in this process's handle table, checking the object's type and the access granted"),
    ("HWND", HandleKind::Kernel, "a window handle win32k looks up and checks; the system only sends the window messages any program may send it"),
    ("HDC", HandleKind::Kernel, "a device context handle the kernel's GDI table looks up and checks"),
    ("HMONITOR", HandleKind::Kernel, "a monitor handle win32k looks up and checks"),
    ("HMODULE", HandleKind::Trusted, "the address of a loaded module, whose code the system would find and run"),
    ("HINSTANCE", HandleKind::Trusted, "the address of a loaded module, whose code the system would find and run"),
    ("LPARAM", HandleKind::Trusted, "a message's word, which a window procedure may read as an address"),
    ("WPARAM", HandleKind::Trusted, "a message's word, which a window procedure may read as an address"),
    ("PSID", HandleKind::Trusted, "the address of a security identifier, which the system reads"),
    ("PSECURITY_DESCRIPTOR", HandleKind::Trusted, "the address of a security descriptor, which the system reads"),
    ("NTSTATUS", HandleKind::Number, "a status code"),
    ("COLORREF", HandleKind::Number, "a color as a number"),
];

/// How many bytes a resource's subresource holds, from the resource's description.
///
/// Hand-written beside the glue (templates/direct3d-11-direct/lengths.rs), one rule per resource shape, each named by
/// its suffix.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape {
    Buffer,
    Texture1D,
    Texture2D,
    Texture3D,
}

impl Shape {
    /// Returns the suffix of the rule's functions in lengths.rs: its kind in snake case.
    pub fn suffix(self) -> String {
        crate::names::snake_case(&self.kind())
    }

    /// Returns the object kind of a resource of this shape, by its root interface's name without the API's prefix.
    ///
    /// Each shape's name is that name.
    pub fn kind(self) -> String {
        format!("{self:?}")
    }
}

/// One exception line of the mapping rule.
#[derive(Clone, Copy, Debug)]
pub enum Exception {
    /// `method`'s `param` points at `record`s of initial data for the resource `desc` describes.
    ///
    /// One (`per_subresource` false) or one per subresource (true, `&[record]`, empty for null). Each record's `void*`
    /// field `bytes` is read-only, of the length the shape's rule gives from the description, the record's `pitch` and
    /// `slice_pitch` fields; the serving glue copies it once, the calling glue checks the caller's bytes are that long.
    InitialData {
        method: &'static str,
        param: &'static str,
        desc: &'static str,
        shape: Shape,
        per_subresource: bool,
        record: &'static str,
        bytes: &'static str,
        pitch: &'static str,
        slice_pitch: &'static str,
    },
    /// `method` (Map) lends memory in `record`'s `void*` field `field` until `until` (Unmap) is called with the same `resource` and `subresource`.
    ///
    /// The record is generic over the bytes, and the method returns it holding the top trait's `Mapped` type. The
    /// serving glue lends the C side a copy of ours, written back before `until`; the calling glue holds the system's
    /// memory as revocable bytes, revoked before `until`. The length is the resource's shape's rule from its
    /// description and the record's `row_pitch` and `depth_pitch` fields.
    Lent {
        method: &'static str,
        until: &'static str,
        resource: &'static str,
        subresource: &'static str,
        record: &'static str,
        field: &'static str,
        row_pitch: &'static str,
        depth_pitch: &'static str,
        /// The parameter that says how the memory is lent.
        ///
        /// Its value `read_only` lends it for reading alone, so nothing is written back at the end; its value `discard`
        /// leaves the contents undefined, so the shadow is cleared, not filled.
        how: &'static str,
        read_only: i32,
        discard: i32,
    },
    /// `method` (Map) lends the system's memory through its `void**` `data` until `until` (Unmap) of the same object and `subresource`.
    ///
    /// The method returns the top trait's `Mapped` type. The calling glue lends only a buffer's one subresource (0),
    /// its length the width it recorded at the buffer's making (the GPU address line's record): any other is refused
    /// (E_INVALIDARG) before the system is called. It holds the system's memory as revocable bytes, one view per
    /// subresource that every nested Map shares (each Map and Unmap still the system's, d3d12.h counting them); the
    /// view is revoked before the system's Unmap that ends the last Map through the glue, an Unmap with none is
    /// refused, and a nested Map the system answers another address for is ended again and refused (E_FAIL). The
    /// serving glue refuses both: it could lend C only a copy of its own, and a program can tell a copy from the mapped
    /// memory (d3d12.h lets a resource stay mapped while the GPU reads or writes it), so Map answers E_NOTIMPL, writing
    /// null through `data`, and Unmap does nothing; neither asks the implementation (and neither counts as a refusal by
    /// form).
    Mapped { method: &'static str, until: &'static str, subresource: &'static str, data: &'static str },
    /// `method`'s `riid` and `void**` return an object of the top trait's associated type `name`.
    ///
    /// An API built on this one binds that type to a kind of its own (the swap chain's buffer, a Direct3D texture): the
    /// glue asks that object for `riid` itself.
    BoundObject { method: &'static str, name: &'static str, kind: &'static str },
    /// `api`'s top trait's associated type `name` is bound by this API to its own kind `kind`.
    Binds { api: &'static str, name: &'static str, kind: &'static str },
    /// `getter` (a description) is answered from what the caller passed to the method that made the object.
    ///
    /// `made_by` is that method and its parameter; the glue records it when the object crosses and never asks the
    /// implementation. The length of memory Map lends is computed from the same record. `resolve` names the rule in
    /// lengths.rs that fills in what the documentation says the description reads back as (a texture's mip levels, 0
    /// for the full chain).
    Recorded { getter: &'static str, made_by: &'static [(&'static str, &'static str)], resolve: Option<&'static str> },
    /// `getter` is answered by `rule` (lengths.rs) from the first record of these C types the object holds.
    ///
    /// A resource's kind comes from its description, a query's data size from its kind. The implementation is asked
    /// only for an object with no such record.
    Derived { getter: &'static str, sources: &'static [(&'static str, &'static str)] },
    /// `method`'s index `index` is below the `field` of the record of C type `record` the object holds (a swap chain's buffer count).
    ///
    /// Past it the call fails with E_INVALIDARG, never asking the implementation.
    IndexRange { method: &'static str, index: &'static str, record: &'static str, field: &'static str },
    /// The value `value` that `method` returns is one of `list`, or of `default` when the caller passed none (a feature level).
    ///
    /// Anything else is refused as E_FAIL and what was made is given back.
    OneOf { method: &'static str, value: &'static str, list: &'static str, default: &'static [i32] },
    /// `method`'s description `param` meets `rule`, a function of the direct crate by its path (lengths.rs: the ranges the header states for it).
    ///
    /// Both glues refuse any other, with E_INVALIDARG where the method has a status, before either side sees it.
    Checked { method: &'static str, param: &'static str, rule: &'static str },
    /// `method`'s count `count` is at most `most`, or is the header's `keep` value, which keeps what is bound.
    ///
    /// With `start`, `start + count` is at most `most`, as the header's `_In_range_` states. At `keep`, the arrays it
    /// counts reach the trait as `None` and are not read, nor are the parameters in `keeps`. Out of range, the glue
    /// refuses the call (E_INVALIDARG, or nothing for a method returning nothing), so that no count past the header's
    /// reads an array.
    CountRange { method: &'static str, count: &'static str, most: u32, start: Option<&'static str>, keep: Option<u32>, keeps: &'static [&'static str] },
    /// The system's objects of `kind` and the context made with them are free threaded only under the system's multithread protection.
    ///
    /// The calling glue asks a new `kind` for `interface` and calls `method` with TRUE before handing it out, and
    /// refuses the object if it cannot.
    ProtectThreads { kind: &'static str, interface: &'static str, method: &'static str },
    /// `method` answers a status of success other than S_OK, `not_yet` (S_FALSE), while what it is asked for is not ready, and then writes nothing.
    ///
    /// The trait answers `true` for S_OK (ready, written) and `false` for `not_yet`. The serving glue answers `not_yet`
    /// for `false`; the calling glue answers `false` for it and writes nothing to the caller's bytes. Only on a method
    /// with a status and no out-parameter but bytes.
    NotYet { method: &'static str, not_yet: i32 },
    /// `method`'s `bytes` (`const void*`, read for the call) are uploaded into `subresource` of `resource`.
    ///
    /// They go within the box `region` (the whole subresource when null), rows `row_pitch` and slices `depth_pitch`
    /// apart. Their length is the rule of the resource's shape (lengths.rs `upload_length_*`), from its description,
    /// the box and the pitches. The trait takes `&[u8]`: the calling glue refuses fewer bytes than that; the serving
    /// glue copies that many once, and only for a resource whose description it recorded when the resource crossed.
    Upload { method: &'static str, resource: &'static str, subresource: &'static str, region: &'static str, bytes: &'static str, row_pitch: &'static str, depth_pitch: &'static str },
    /// `getter` hands out an object that stays the same for the life of the object it is asked of.
    ///
    /// It is the device that made it, a device's immediate context, or the class linkage that made a class instance.
    /// The serving glue answers the one it recorded or served first while that one lives, and asks the implementation
    /// only when it holds none. Every other method that hands out an object asks at each call, because what it hands
    /// out may change (a context's bound state, the state a swap hands back).
    ///
    /// `held_from_the_start`: the glue holds the object from the call that made the receiver, so it never asks the
    /// implementation; of any other, it asks once for a receiver no creation made.
    Kept { getter: &'static str, held_from_the_start: bool },
    /// Direct3D 12's (heap, index) descriptor line.
    ///
    /// A CPU descriptor handle (`handle`, whose one field is the address the system writes or reads descriptors at)
    /// crosses only as the trait's `Descriptor { heap, index }`: a heap of the kind `heap` that the call holds, and an
    /// index into it. The heap's description is what `made_by`'s `desc` passed; the device a heap or any other object
    /// belongs to is the object of the kind `device` whose method made it.
    ///
    /// - The calling glue records, in each heap `made_by` makes, the system's start (`start`), the description's count and
    ///   type, the device's increment for that type (`increment`) and the device; a descriptor becomes start + index x
    ///   increment only for a heap so recorded, of the call's device and of the type the parameter's line names, and an
    ///   index below the count. Every object a method of `device` makes records that device.
    /// - The serving glue numbers each heap `made_by` serves and answers `start` and `increment` itself, never asking the
    ///   implementation (both are left out of the trait): its own addresses, decoded back to (heap, index) and refused for
    ///   an address that is no descriptor, a heap no longer alive, of another device or type, or an index past its count.
    ///   A device not recorded or no longer alive, the heap's or the call's, is no device, and refused. A list or a heap
    ///   `made_by` makes is served only with its device recorded: where the call has none (an export), it is refused.
    /// - A GPU descriptor handle (`gpu_handle`, whose one field the system reads descriptors at on the GPU) crosses the same
    ///   way, of a shader-visible heap only (D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE in its description, on a CBV_SRV_UAV
    ///   or SAMPLER heap, the only types the flag is valid on): the calling glue records the system's GPU start
    ///   (`gpu_start`) of such a heap and passes its start + index x increment; the serving glue answers `gpu_start`
    ///   itself, its CPU start plus `SERVED_GPU_OFFSET` (between two of its CPU descriptors, so that neither kind of handle
    ///   passes as the other), and zero for a heap not shader-visible.
    Descriptors { handle: &'static str, gpu_handle: &'static str, heap: &'static str, device: &'static str, made_by: &'static str, desc: &'static str, start: &'static str, gpu_start: &'static str, increment: &'static str },
    /// `method`'s `param` is a descriptor of a heap of type `heap_type`, or the first of a `list` of them.
    ///
    /// The type is a D3D12_DESCRIPTOR_HEAP_TYPE, as the method's documentation states. With `list` = (count, range,
    /// most), the list's length is the parameter `count`, at most the API's constant named `most`; the BOOL `range`
    /// says the list is that many descriptors from the one given, else an array of that many. The trait takes
    /// `&[Descriptor]`, and the calling glue always passes an array.
    ///
    /// With `gpu`, the parameter is a GPU descriptor handle: the glues take a descriptor of a shader-visible heap of
    /// either type that may be. The system only reads it, and the implementation, which holds the heap, judges its type
    /// against the root signature; `heap_type` is the type the conformance suite and the hostile driver pass.
    DescriptorOf { method: &'static str, param: &'static str, heap_type: i32, list: Option<(&'static str, &'static str, &'static str)>, gpu: bool },
    /// Direct3D 12's (resource, offset) GPU address line.
    ///
    /// A GPU virtual address (a UINT64 the header names `D3D12_GPU_VIRTUAL_ADDRESS`) crosses only as the trait's
    /// `GpuAddress { resource, offset }`: a resource of the kind `resource` that the call holds, and an offset into it.
    /// A resource has addresses only when `made_by`'s description `desc` made it a buffer (templates buffers.rs
    /// `is_buffer`: D3D12_RESOURCE_DIMENSION_BUFFER, of some bytes), and then as many as its width; the device a
    /// resource belongs to is the one whose method made it (the descriptor line's rule).
    ///
    /// - The calling glue records, in each resource `made_by` makes, the system's answer to `address` and the width of a
    ///   buffer; an address becomes that answer + offset only for a resource so recorded, of the call's device, with the
    ///   offset and what the line's `AddressOf` says is read from it within the width.
    /// - The serving glue gives each buffer `made_by` serves a range of addresses of its own (never given twice, 64 KiB
    ///   aligned, as d3d12.h aligns a buffer) and answers `address` itself, never asking the implementation (it is left out
    ///   of the trait): an address is decoded back to (resource, offset) and refused for an address in no live resource's
    ///   range, a resource of another device, or what is read past its width. A device not recorded or no longer alive, the
    ///   resource's or the call's, is no device, and refused. A resource `made_by` makes is served only with its device
    ///   recorded.
    Addresses { resource: &'static str, address: &'static str, made_by: &'static str, desc: &'static str },
    /// `owner`'s `field` is a GPU address of the line above.
    ///
    /// `owner` is a method (its parameter `field`) or a structure (its field `field`), as the method's or the
    /// structure's documentation states. `need` is what the system reads from it, and with `unused_when`, the field of
    /// the same structure whose zero says the address is unused (any value): the trait's field is then an `Option`,
    /// none for an unused one.
    AddressOf { owner: &'static str, field: &'static str, need: Need, unused_when: Option<&'static str> },
    /// The structure `record`'s `void*` field `field` points at as many bytes as its field `length` says.
    ///
    /// The system only reads them, as the structure's documentation states. The trait holds a `Vec<u8>`, whose length
    /// stands for the field dropped: the serving glue copies that many once, the calling glue passes a copy of its own
    /// and its length.
    BytesField { record: &'static str, field: &'static str, length: &'static str },
    /// The structure `record`'s text field `field` (a `PSTR`) may be null, as the structure's documentation states, and null says something of its own.
    ///
    /// The trait's `Option<CString>`: the serving glue reads none for null (and copies any other text as every text is
    /// copied), the calling glue passes null for none.
    TextOrNull { record: &'static str, field: &'static str },
    /// The structure `record`'s union field `union` holds the member its field `selector` picks, as the structure's documentation states.
    ///
    /// Each of the union's fields `members` is picked by the constant of its name in `selector`'s enumeration. The trait
    /// drops `selector` and holds the union as an enum of those members, one variant each; the serving glue refuses any
    /// other value before anything of the member is read, and the calling glue writes each variant's value.
    Selected { record: &'static str, selector: &'static str, union: &'static str, members: &'static [&'static str] },
}

/// What the system reads from a GPU address (the line's `AddressOf`): the glues refuse an address from which it would read past the resource's width.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Need {
    /// One byte at least: the address is within the resource (a root view, whose size the root signature and shader give).
    Within,
    /// As many bytes as the structure's field of this name says (a view's size in bytes).
    Field(&'static str),
    /// This many bytes (a stream output's filled-size counter).
    Bytes(u64),
}

pub const COMPONENT_OBJECT_MODEL: Api = Api {
    folder: "component-object-model",
    top_trait: None,
    summary: "The identifiers and status codes of COM, and the Win32 plain data the COM graphics APIs pass.",
    namespaces: &[],
    referenced_namespaces: &[
        crate::emit::FOUNDATION,
        "Windows.Win32.Graphics.Gdi",
        "Windows.Win32.Security",
        "Windows.Win32.System.Com",
    ],
    library: None,
    function_prefixes: &[],
    type_prefixes: &[],
    interface_prefixes: &["I"],
    left_out: &[],
    left_out_data: &[],
    abstract_bases: &[],
    depends_on: &[],
    supertraits: &[],
    faces: &[],
    every_kind: &[],
    only: &[],
    exceptions: &[],
    pins: &[],
    judged: &[],
    specials: &[],
    effects: &[],
};

pub const DIRECT3D_COMMON: Api = Api {
    folder: "direct3d-common",
    top_trait: Some("Direct3DCommon"),
    summary: "The part of Direct3D that versions 10, 11 and 12 share, from d3dcommon.h.",
    namespaces: &["Windows.Win32.Graphics.Direct3D"],
    referenced_namespaces: &[],
    library: None,
    function_prefixes: &[],
    type_prefixes: &["D3D_", "D3D10_", "D3D11_", "D3D12_"],
    interface_prefixes: &["ID3D"],
    // ID3DInclude is the shader compiler's callback (d3dcompiler_47.dll), and not a COM interface.
    left_out: &["ID3DInclude"],
    left_out_data: &[],
    abstract_bases: &[],
    depends_on: &["component-object-model"],
    supertraits: &[],
    faces: &[],
    every_kind: &[],
    only: &[],
    exceptions: &[],
    pins: DIRECT3D_COMMON_PINS,
    judged: DIRECT3D_COMMON_JUDGED,
    specials: &[],
    effects: DIRECT3D_COMMON_EFFECTS,
};

pub const DIRECTX_GRAPHICS_INFRASTRUCTURE: Api = Api {
    folder: "directx-graphics-infrastructure",
    top_trait: Some("DirectXGraphicsInfrastructure"),
    summary: "The library dxgi.dll: adapters, outputs, formats and swap chains.",
    namespaces: &["Windows.Win32.Graphics.Dxgi", "Windows.Win32.Graphics.Dxgi.Common"],
    referenced_namespaces: &[],
    library: Some("dxgi.dll"),
    function_prefixes: &[],
    type_prefixes: &["DXGI_"],
    interface_prefixes: &["IDXGI", "IDX"],
    left_out: &[],
    left_out_data: &[],
    abstract_bases: &["IDXGIObject", "IDXGIDeviceSubObject"],
    depends_on: &["component-object-model"],
    supertraits: &[],
    faces: &[],
    every_kind: &[],
    only: &[],
    exceptions: &[
        // IDXGISwapChain::GetBuffer: "the interface type used to manipulate the buffer" is the API's that made the
        // swap chain; DXGI's own binding is its surface.
        Exception::BoundObject { method: "IDXGISwapChain::GetBuffer", name: "Buffer", kind: "IDXGISurface" },
        // https://learn.microsoft.com/windows/win32/api/dxgi/nf-dxgi-idxgiswapchain-getbuffer: Buffer is below the
        // swap chain's BufferCount.
        Exception::IndexRange { method: "IDXGISwapChain::GetBuffer", index: "Buffer", record: "DXGI_SWAP_CHAIN_DESC", field: "BufferCount" },
    ],
    pins: DIRECTX_GRAPHICS_INFRASTRUCTURE_PINS,
    judged: DIRECTX_GRAPHICS_INFRASTRUCTURE_JUDGED,
    specials: DIRECTX_GRAPHICS_INFRASTRUCTURE_SPECIALS,
    effects: DIRECTX_GRAPHICS_INFRASTRUCTURE_EFFECTS,
};

pub const DIRECT3D_11: Api = Api {
    folder: "direct3d-11",
    top_trait: Some("Direct3D11"),
    summary: "The library d3d11.dll, and the debug layer's interfaces its objects answer.",
    namespaces: &["Windows.Win32.Graphics.Direct3D11"],
    referenced_namespaces: &[],
    library: Some("d3d11.dll"),
    function_prefixes: &["D3D11"],
    type_prefixes: &["D3D11_", "D3D_"],
    interface_prefixes: &["ID3D11", "ID3D"],
    // The shader compiler's reflection and linking (d3dcompiler_47.dll) and D3DCSX's compute helpers (d3dcsx.dll).
    left_out: &[
        "ID3D11FunctionLinkingGraph",
        "ID3D11FunctionParameterReflection",
        "ID3D11FunctionReflection",
        "ID3D11LibraryReflection",
        "ID3D11Linker",
        "ID3D11LinkingNode",
        "ID3D11Module",
        "ID3D11ModuleInstance",
        "ID3D11ShaderReflection",
        "ID3D11ShaderReflectionConstantBuffer",
        "ID3D11ShaderReflectionType",
        "ID3D11ShaderReflectionVariable",
        "ID3DX11FFT",
        "ID3DX11Scan",
        "ID3DX11SegmentedScan",
    ],
    left_out_data: &["D3DX11_", "D3DCSX_"],
    abstract_bases: &["ID3D11DeviceChild", "ID3D11Resource", "ID3D11View", "ID3D11Asynchronous"],
    depends_on: &["component-object-model", "direct3d-common", "directx-graphics-infrastructure"],
    supertraits: &["direct3d-common", "directx-graphics-infrastructure"],
    faces: &[
        ("ID3D11Device", &["IDXGIDevice4", "ID3D11Multithread"]),
        ("ID3D11DeviceContext", &["ID3D11Multithread", "ID3DUserDefinedAnnotation"]),
        ("ID3D11Buffer", &["IDXGIResource1"]),
        ("ID3D11Texture1D", &["IDXGIResource1"]),
        ("ID3D11Texture2D", &["IDXGIResource1", "IDXGISurface2"]),
        ("ID3D11Texture3D", &["IDXGIResource1"]),
    ],
    // Every Direct3D object answers d3dcommon's ID3DDestructionNotifier: "To acquire an instance of this interface,
    // call QueryInterface on a Direct3D object with the IID of ID3DDestructionNotifier"
    // (https://learn.microsoft.com/windows/win32/api/d3dcommon/nn-d3dcommon-id3ddestructionotifier, READ 2026-11-27).
    every_kind: &["ID3DDestructionNotifier"],
    only: &[],
    exceptions: DIRECT3D_11_EXCEPTIONS,
    pins: DIRECT3D_11_PINS,
    judged: DIRECT3D_11_JUDGED,
    specials: DIRECT3D_11_SPECIALS,
    effects: DIRECT3D_11_EFFECTS,
};

/// Direct3D 11's exception lines, each with the page of Microsoft's documentation that states the fact.
const DIRECT3D_11_EXCEPTIONS: &[Exception] = &[
    // https://learn.microsoft.com/windows/win32/api/d3d11/ns-d3d11-d3d11_so_declaration_entry: "If SemanticName is NULL
    // then ComponentCount can be greater than 4 and the described entry will be a gap in the stream out where no data
    // will be written."
    Exception::TextOrNull { record: "D3D11_SO_DECLARATION_ENTRY", field: "SemanticName" },
    // https://learn.microsoft.com/windows/win32/api/d3d11/ns-d3d11-d3d11_subresource_data: pSysMem holds the
    // initial data, its length from the description; one per subresource for a texture, in subresource order.
    Exception::InitialData { method: "ID3D11Device::CreateBuffer", param: "pInitialData", desc: "pDesc", shape: Shape::Buffer, per_subresource: false, record: "D3D11_SUBRESOURCE_DATA", bytes: "pSysMem", pitch: "SysMemPitch", slice_pitch: "SysMemSlicePitch" },
    Exception::InitialData { method: "ID3D11Device::CreateTexture1D", param: "pInitialData", desc: "pDesc", shape: Shape::Texture1D, per_subresource: true, record: "D3D11_SUBRESOURCE_DATA", bytes: "pSysMem", pitch: "SysMemPitch", slice_pitch: "SysMemSlicePitch" },
    Exception::InitialData { method: "ID3D11Device::CreateTexture2D", param: "pInitialData", desc: "pDesc", shape: Shape::Texture2D, per_subresource: true, record: "D3D11_SUBRESOURCE_DATA", bytes: "pSysMem", pitch: "SysMemPitch", slice_pitch: "SysMemSlicePitch" },
    Exception::InitialData { method: "ID3D11Device::CreateTexture3D", param: "pInitialData", desc: "pDesc", shape: Shape::Texture3D, per_subresource: true, record: "D3D11_SUBRESOURCE_DATA", bytes: "pSysMem", pitch: "SysMemPitch", slice_pitch: "SysMemSlicePitch" },
    // https://learn.microsoft.com/windows/win32/api/d3d11/nf-d3d11-id3d11devicecontext-map: pData is valid until
    // Unmap of the same resource and subresource; https://learn.microsoft.com/windows/win32/api/d3d11/ne-d3d11-d3d11_map:
    // D3D11_MAP_READ (1) lends for reading only, D3D11_MAP_WRITE_DISCARD (4) leaves the previous contents undefined.
    Exception::Lent { method: "ID3D11DeviceContext::Map", until: "ID3D11DeviceContext::Unmap", resource: "pResource", subresource: "Subresource", record: "D3D11_MAPPED_SUBRESOURCE", field: "pData", row_pitch: "RowPitch", depth_pitch: "DepthPitch", how: "MapType", read_only: 1, discard: 4 },
    // https://learn.microsoft.com/windows/win32/api/dxgi/nf-dxgi-idxgiswapchain-getbuffer: a Direct3D 11 swap
    // chain's buffers are its textures.
    Exception::Binds { api: "directx-graphics-infrastructure", name: "Buffer", kind: "ID3D11Texture2D" },
    // https://learn.microsoft.com/windows/win32/api/d3d11/nf-d3d11-id3d11devicecontext-omsetrendertargetsandunorderedaccessviews:
    // NumRTVs at most D3D11_SIMULTANEOUS_RENDER_TARGET_COUNT or D3D11_KEEP_RENDER_TARGETS_AND_DEPTH_STENCIL (which
    // keeps the depth stencil view too); UAVStartSlot + NumUAVs at most D3D11_1_UAV_SLOT_COUNT, or NumUAVs
    // D3D11_KEEP_UNORDERED_ACCESS_VIEWS.
    Exception::CountRange { method: "ID3D11DeviceContext::OMSetRenderTargetsAndUnorderedAccessViews", count: "NumRTVs", most: 8, start: None, keep: Some(0xffff_ffff), keeps: &["pDepthStencilView"] },
    Exception::CountRange { method: "ID3D11DeviceContext::OMSetRenderTargetsAndUnorderedAccessViews", count: "NumUAVs", most: 64, start: Some("UAVStartSlot"), keep: Some(0xffff_ffff), keeps: &[] },
    // https://learn.microsoft.com/windows/win32/api/d3d11/nf-d3d11-id3d11devicecontext-iasetvertexbuffers:
    // StartSlot + NumBuffers at most D3D11_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT.
    Exception::CountRange { method: "ID3D11DeviceContext::IASetVertexBuffers", count: "NumBuffers", most: 32, start: Some("StartSlot"), keep: None, keeps: &[] },
    // A resource's and a query's description are what the caller created it with (SPIKE.md, records instead of
    // answers).
    Exception::Recorded { getter: "ID3D11Buffer::GetDesc", made_by: &[("ID3D11Device::CreateBuffer", "pDesc")], resolve: None },
    Exception::Recorded { getter: "ID3D11Texture1D::GetDesc", made_by: &[("ID3D11Device::CreateTexture1D", "pDesc")], resolve: Some("resolved_texture_1d") },
    Exception::Recorded { getter: "ID3D11Texture2D::GetDesc", made_by: &[("ID3D11Device::CreateTexture2D", "pDesc")], resolve: Some("resolved_texture_2d") },
    Exception::Recorded { getter: "ID3D11Texture3D::GetDesc", made_by: &[("ID3D11Device::CreateTexture3D", "pDesc")], resolve: Some("resolved_texture_3d") },
    Exception::Recorded { getter: "ID3D11Query::GetDesc", made_by: &[("ID3D11Device::CreateQuery", "pQueryDesc"), ("ID3D11Device::CreatePredicate", "pPredicateDesc")], resolve: None },
    // A swap chain's description is what it was made with.
    Exception::Recorded { getter: "IDXGISwapChain::GetDesc", made_by: &[("D3D11CreateDeviceAndSwapChain", "pSwapChainDesc")], resolve: None },
    // https://learn.microsoft.com/windows/win32/api/dxgi/nf-dxgi-idxgisurface-getdesc: a texture's surface describes
    // the texture it was made as.
    Exception::Recorded { getter: "IDXGISurface::GetDesc", made_by: &[("ID3D11Device::CreateTexture2D", "pDesc")], resolve: Some("surface_of_texture_2d") },
    // https://learn.microsoft.com/windows/win32/api/d3d11/nf-d3d11-id3d11resource-gettype: the kind of resource;
    // https://learn.microsoft.com/windows/win32/api/d3d11/ne-d3d11-d3d11_query: each query kind's data size.
    Exception::Derived { getter: "ID3D11Resource::GetType", sources: &[("D3D11_BUFFER_DESC", "type_of_buffer"), ("D3D11_TEXTURE1D_DESC", "type_of_texture_1d"), ("D3D11_TEXTURE2D_DESC", "type_of_texture_2d"), ("D3D11_TEXTURE3D_DESC", "type_of_texture_3d")] },
    Exception::Derived { getter: "ID3D11Asynchronous::GetDataSize", sources: &[("D3D11_QUERY_DESC", "data_size_of_query")] },
    // https://learn.microsoft.com/windows/win32/api/d3d11/nf-d3d11-d3d11createdevice: the feature level made is one of
    // those asked, or of the default list (11_0 down to 9_1) when none is.
    Exception::OneOf { method: "D3D11CreateDevice", value: "pFeatureLevel", list: "pFeatureLevels", default: &[0xb000, 0xa100, 0xa000, 0x9300, 0x9200, 0x9100] },
    Exception::OneOf { method: "D3D11CreateDeviceAndSwapChain", value: "pFeatureLevel", list: "pFeatureLevels", default: &[0xb000, 0xa100, 0xa000, 0x9300, 0x9200, 0x9100] },
    // The ranges d3d11.h states for a description: a resource of at most the largest resource's bytes, sides and
    // slices within D3D11_REQ_TEXTURE*_DIMENSION, mips within the full chain, declared usages and flags; a swap
    // chain's buffers within the same sides (SPIKE.md: the defect the fuzzing found).
    Exception::Checked { method: "ID3D11Device::CreateBuffer", param: "pDesc", rule: "lengths::checked_buffer" },
    Exception::Checked { method: "ID3D11Device::CreateTexture1D", param: "pDesc", rule: "lengths::checked_texture_1d" },
    Exception::Checked { method: "ID3D11Device::CreateTexture2D", param: "pDesc", rule: "lengths::checked_texture_2d" },
    Exception::Checked { method: "ID3D11Device::CreateTexture3D", param: "pDesc", rule: "lengths::checked_texture_3d" },
    Exception::Checked { method: "D3D11CreateDeviceAndSwapChain", param: "pSwapChainDesc", rule: "lengths::checked_swap_chain" },
    // https://learn.microsoft.com/windows/win32/api/d3d11/nf-d3d11-id3d11devicechild-getdevice: the device that made
    // the object; https://learn.microsoft.com/windows/win32/api/d3d11/nf-d3d11-id3d11device-getimmediatecontext: the
    // device's one immediate context; a class instance's class linkage is the one that made it. Each stays the same for
    // the object's life; every other object a method hands out is asked of the implementation at each call.
    Exception::Kept { getter: "ID3D11DeviceChild::GetDevice", held_from_the_start: false },
    Exception::Kept { getter: "ID3D11Device::GetImmediateContext", held_from_the_start: true },
    Exception::Kept { getter: "ID3D11Device1::GetImmediateContext1", held_from_the_start: true },
    Exception::Kept { getter: "ID3D11Device2::GetImmediateContext2", held_from_the_start: true },
    Exception::Kept { getter: "ID3D11Device3::GetImmediateContext3", held_from_the_start: true },
    Exception::Kept { getter: "ID3D11ClassInstance::GetClassLinkage", held_from_the_start: false },
    // https://learn.microsoft.com/windows/win32/api/d3dcommon/ne-d3dcommon-d3d_feature_level: a list of feature levels
    // names each at most once, and d3dcommon.h declares fewer than 16 (the spike's bound, LEVELS).
    Exception::CountRange { method: "D3D11CreateDevice", count: "FeatureLevels", most: 16, start: None, keep: None, keeps: &[] },
    Exception::CountRange { method: "D3D11CreateDeviceAndSwapChain", count: "FeatureLevels", most: 16, start: None, keep: None, keeps: &[] },
    // https://learn.microsoft.com/windows/win32/api/d3d11_4/nn-d3d11_4-id3d11multithread: the immediate context is
    // free threaded only under its multithread protection, which the context answers by QueryInterface.
    Exception::ProtectThreads { kind: "ID3D11DeviceContext", interface: "ID3D11Multithread", method: "SetMultithreadProtected" },
    // https://learn.microsoft.com/windows/win32/api/d3d11/nf-d3d11-id3d11devicecontext-getdata: S_OK when the data
    // is ready and written, S_FALSE while it is not yet available; programs poll on it.
    Exception::NotYet { method: "ID3D11DeviceContext::GetData", not_yet: 1 },
    // https://learn.microsoft.com/windows/win32/api/d3d11/nf-d3d11-id3d11devicecontext-updatesubresource: pSrcData holds
    // the box's texels (the whole subresource for a null box), rows SrcRowPitch and slices SrcDepthPitch apart; a
    // buffer's box is in bytes. UpdateSubresource1 takes the same and its copy flags.
    Exception::Upload { method: "ID3D11DeviceContext::UpdateSubresource", resource: "pDstResource", subresource: "DstSubresource", region: "pDstBox", bytes: "pSrcData", row_pitch: "SrcRowPitch", depth_pitch: "SrcDepthPitch" },
    Exception::Upload { method: "ID3D11DeviceContext1::UpdateSubresource1", resource: "pDstResource", subresource: "DstSubresource", region: "pDstBox", bytes: "pSrcData", row_pitch: "SrcRowPitch", depth_pitch: "SrcDepthPitch" },
];

use Reliance::{FreeThreaded, LentUntilEnd, LiveObject, ReturnsNormally};

const BREAK: &str = "a break raises a breakpoint exception inside the call, through our frames";

/// The rows of d3dcommon.h: none.
///
/// Its one callback (RegisterDestructionCallback's function pointer) is a kind the system trusts, refused by default.
const DIRECT3D_COMMON_PINS: &[Pin] = &[];

/// DXGI's rows.
const DIRECTX_GRAPHICS_INFRASTRUCTURE_PINS: &[Pin] = &[
    not_called("IDXGIDevice2::OfferResources", &[LiveObject, LentUntilEnd], "an offered resource's memory may be discarded, under memory a view may hold", "offered_resources_are_never_offered"),
    not_called("IDXGIDevice2::ReclaimResources", &[LentUntilEnd], "pairs with OfferResources, which is never called", "offered_resources_are_never_offered"),
    not_called("IDXGIDevice4::OfferResources1", &[LiveObject, LentUntilEnd], "as OfferResources", "offered_resources_are_never_offered"),
    not_called("IDXGIDevice4::ReclaimResources1", &[LentUntilEnd], "as ReclaimResources", "offered_resources_are_never_offered"),
    Pin { method: "IDXGIInfoQueue::SetBreakOnCategory", relies: &[ReturnsNormally], hold: Hold::Refuses { param: "bEnable", when: "{}", why: BREAK }, test: "breaks_are_never_turned_on" },
    Pin { method: "IDXGIInfoQueue::SetBreakOnSeverity", relies: &[ReturnsNormally], hold: Hold::Refuses { param: "bEnable", when: "{}", why: BREAK }, test: "breaks_are_never_turned_on" },
    Pin { method: "IDXGIInfoQueue::SetBreakOnID", relies: &[ReturnsNormally], hold: Hold::Refuses { param: "bEnable", when: "{}", why: BREAK }, test: "breaks_are_never_turned_on" },
    not_called("IDXGIOutputDuplication::MapDesktopSurface", &[LentUntilEnd], "lends the desktop's memory, for which no exception line says until when", "desktop_surfaces_are_never_mapped"),
    not_called("IDXGIOutputDuplication::UnMapDesktopSurface", &[LentUntilEnd], "pairs with MapDesktopSurface, which is never called", "desktop_surfaces_are_never_mapped"),
    not_called("IDXGISurface::Map", &[LentUntilEnd], "would map a texture's memory beside the context's Map, and its Unmap end memory a view holds", "surfaces_are_never_mapped_through_dxgi"),
    not_called("IDXGISurface::Unmap", &[LentUntilEnd], "could unmap a subresource the context lent, behind its view", "surfaces_are_never_mapped_through_dxgi"),
    not_called("IDXGISurface1::GetDC", &[LentUntilEnd], "locks a surface for GDI, beside memory a view may hold", "surfaces_are_never_mapped_through_dxgi"),
    not_called("IDXGISurface1::ReleaseDC", &[LiveObject, LentUntilEnd], "pairs with GetDC, which is never called", "surfaces_are_never_mapped_through_dxgi"),
];

/// Direct3D 11's rows.
const DIRECT3D_11_PINS: &[Pin] = &[
    // https://learn.microsoft.com/windows/win32/api/d3d11/nf-d3d11-d3d11createdevice: Software is the module of a
    // software rasterizer, which the system would load and run.
    Pin { method: "D3D11CreateDevice", relies: &[], hold: Hold::NullOnly { param: "Software", why: "a module of a software rasterizer, which the system would load and run; null asks for none" }, test: "a_module_is_never_handed_to_the_system" },
    Pin { method: "D3D11CreateDeviceAndSwapChain", relies: &[], hold: Hold::NullOnly { param: "Software", why: "as D3D11CreateDevice" }, test: "a_module_is_never_handed_to_the_system" },
    // https://learn.microsoft.com/windows/win32/api/d3d11_4/nn-d3d11_4-id3d11multithread: the immediate context is
    // free threaded only while protected.
    Pin { method: "ID3D11Multithread::SetMultithreadProtected", relies: &[FreeThreaded], hold: Hold::Answers { value: "true", why: "the glue turned protection on when the context crossed and keeps it on: it was on before the call, which is what the method returns" }, test: "protection_stays_on_through_the_context_and_the_multithread_object" },
    not_called("ID3D11Multithread::Enter", &[FreeThreaded], "a Leave without its Enter on the same thread breaks the system's lock; glued with a per-thread count later", "the_device_lock_is_never_taken_or_left"),
    not_called("ID3D11Multithread::Leave", &[FreeThreaded], "as Enter", "the_device_lock_is_never_taken_or_left"),
    not_called("ID3D11Device::CreateDeferredContext", &[FreeThreaded], "a deferred context is not free threaded, and its kind's type is Sync", "deferred_contexts_are_never_made"),
    not_called("ID3D11Device1::CreateDeferredContext1", &[FreeThreaded], "as CreateDeferredContext", "deferred_contexts_are_never_made"),
    not_called("ID3D11Device2::CreateDeferredContext2", &[FreeThreaded], "as CreateDeferredContext", "deferred_contexts_are_never_made"),
    not_called("ID3D11Device3::CreateDeferredContext3", &[FreeThreaded], "as CreateDeferredContext", "deferred_contexts_are_never_made"),
    // https://learn.microsoft.com/windows/win32/api/d3d11_1/ne-d3d11_1-d3d11_1_create_device_context_state_flag.
    Pin { method: "ID3D11Device1::CreateDeviceContextState", relies: &[FreeThreaded], hold: Hold::Clears { param: "Flags", mask: 0x1, why: "D3D11_1_CREATE_DEVICE_CONTEXT_STATE_SINGLETHREADED would make the context it is swapped into single threaded" }, test: "a_context_state_is_asked_free_threaded" },
    // https://learn.microsoft.com/windows/win32/api/d3d11_1/ne-d3d11_1-d3d11_copy_flags.
    Pin { method: "ID3D11DeviceContext1::CopySubresourceRegion1", relies: &[LentUntilEnd], hold: Hold::Refuses { param: "CopyFlags", when: "{} & 0x2 != 0", why: "D3D11_COPY_DISCARD lets the system drop the destination's memory, under memory a view may hold, as DiscardResource (never called)" }, test: "a_discarding_copy_is_refused" },
    // https://learn.microsoft.com/windows/win32/api/d3d11/nf-d3d11-id3d11device-setexceptionmode.
    Pin { method: "ID3D11Device::SetExceptionMode", relies: &[ReturnsNormally], hold: Hold::Refuses { param: "RaiseFlags", when: "{} != 0", why: "D3D11_RAISE_FLAG_DRIVER_INTERNAL_ERROR raises an exception inside a call, through our frames" }, test: "exceptions_are_never_turned_on" },
    Pin { method: "ID3D11InfoQueue::SetBreakOnCategory", relies: &[ReturnsNormally], hold: Hold::Refuses { param: "bEnable", when: "{}", why: BREAK }, test: "breaks_are_never_turned_on" },
    Pin { method: "ID3D11InfoQueue::SetBreakOnSeverity", relies: &[ReturnsNormally], hold: Hold::Refuses { param: "bEnable", when: "{}", why: BREAK }, test: "breaks_are_never_turned_on" },
    Pin { method: "ID3D11InfoQueue::SetBreakOnID", relies: &[ReturnsNormally], hold: Hold::Refuses { param: "bEnable", when: "{}", why: BREAK }, test: "breaks_are_never_turned_on" },
    not_called("ID3D11DeviceContext1::DiscardResource", &[LiveObject, LentUntilEnd], "discards a resource's contents, under memory a view may hold; glued refused while lent later", "resources_are_never_discarded"),
    not_called("ID3D11DeviceContext1::DiscardView", &[LiveObject, LentUntilEnd], "as DiscardResource", "resources_are_never_discarded"),
    not_called("ID3D11DeviceContext1::DiscardView1", &[LiveObject, LentUntilEnd], "as DiscardResource", "resources_are_never_discarded"),
    not_called("ID3D11SwitchToRef::SetUseRef", &[LentUntilEnd], "swaps the device's rasterizer under every object and mapping", "the_reference_rasterizer_is_never_switched_to"),
    not_called("ID3D11VideoContext::GetDecoderBuffer", &[LentUntilEnd], "lends memory until ReleaseDecoderBuffer, for which no exception line is written yet", "decoder_buffers_are_never_lent"),
    not_called("ID3D11VideoContext::ReleaseDecoderBuffer", &[LiveObject, LentUntilEnd], "pairs with GetDecoderBuffer, which is never called", "decoder_buffers_are_never_lent"),
];

/// A selector or flag set the system compares with the values it knows, refusing any other with an error.
const CHECKED_BY_SYSTEM: &str = "a selector or flag set the system compares with the values it knows and refuses any other with an error; no value names memory, code, a thread or an exception";
/// An identifier of a message or a category, only compared and stored.
const MESSAGE_KEYS: &str = "an identifier of a debug message, its category or severity: the system only compares and stores it (a break on one is a row of its own)";

/// The judgments of d3dcommon's enumerations.
const DIRECT3D_COMMON_JUDGED: &[Judged] = &[
    Judged { enumerations: &["D3D_DRIVER_TYPE", "D3D_FEATURE_LEVEL", "D3D_PRIMITIVE_TOPOLOGY", "D3D_SRV_DIMENSION"], values: Values::Any, why: CHECKED_BY_SYSTEM },
];

/// The judgments of DXGI's enumerations, and of its numbers named as flags that the metadata links to none.
const DIRECTX_GRAPHICS_INFRASTRUCTURE_JUDGED: &[Judged] = &[
    Judged {
        enumerations: &[
            "DXGI_ADAPTER_FLAG", "DXGI_ADAPTER_FLAG3", "DXGI_ALPHA_MODE", "DXGI_COLOR_SPACE_TYPE", "DXGI_COMPUTE_PREEMPTION_GRANULARITY", "DXGI_DEBUG_RLO_FLAGS",
            "DXGI_ENUM_MODES", "DXGI_FEATURE", "DXGI_FORMAT", "DXGI_FRAME_PRESENTATION_MODE", "DXGI_GPU_PREFERENCE", "DXGI_GRAPHICS_PREEMPTION_GRANULARITY",
            "DXGI_HDR_METADATA_TYPE", "DXGI_MEMORY_SEGMENT_GROUP", "DXGI_MODE_ROTATION", "DXGI_MODE_SCALING", "DXGI_MODE_SCANLINE_ORDER",
            "DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS", "DXGI_OFFER_RESOURCE_FLAGS", "DXGI_OFFER_RESOURCE_PRIORITY", "DXGI_RECLAIM_RESOURCE_RESULTS", "DXGI_RESIDENCY",
            "DXGI_RESOURCE_PRIORITY", "DXGI_SCALING", "DXGI_SWAP_EFFECT", "DXGI_USAGE",
        ],
        values: Values::Any,
        why: CHECKED_BY_SYSTEM,
    },
    // https://learn.microsoft.com/windows/win32/direct3ddxgi/dxgi-present: test, sequencing, waiting, stereo and tearing.
    Judged { enumerations: &["DXGI_PRESENT"], values: Values::Any, why: "how a frame is shown: testing, sequencing, waiting, stereo and tearing; the system refuses a combination it does not know" },
    // https://learn.microsoft.com/windows/win32/api/dxgi/ne-dxgi-dxgi_swap_chain_flag: GDI_COMPATIBLE allows GetDC, which is
    // never called; FRAME_LATENCY_WAITABLE_OBJECT hands out an event handle the kernel checks.
    Judged { enumerations: &["DXGI_SWAP_CHAIN_FLAG"], values: Values::Any, why: "a swap chain's options; GDI_COMPATIBLE allows only GetDC, which the glue never calls, and the waitable object is an event handle the kernel checks" },
    // https://learn.microsoft.com/windows/win32/api/dxgi/nf-dxgi-idxgifactory-makewindowassociation.
    Judged { enumerations: &["DXGI_MWA_FLAGS"], values: Values::Any, why: "which window messages DXGI watches (Alt+Enter, print screen, window changes): its own handling, no memory or code of ours" },
    Judged { enumerations: &["DXGI_MAP_FLAGS"], values: Values::Any, why: "how a surface is mapped through DXGI, which the glue never calls (a row)" },
    Judged { enumerations: &["DXGI_INFO_QUEUE_MESSAGE_CATEGORY", "DXGI_INFO_QUEUE_MESSAGE_SEVERITY"], values: Values::Any, why: MESSAGE_KEYS },
    // https://learn.microsoft.com/windows/win32/api/dxgi1_3/nf-dxgi1_3-createdxgifactory2: DXGI_CREATE_FACTORY_DEBUG loads the
    // debug layer, a special value refused.
    Judged { enumerations: &["DXGI_CREATE_FACTORY_FLAGS"], values: Values::Declared, why: "the one declared value loads the debug layer (refused below); an undeclared bit is no option the glue can judge" },
    Judged { enumerations: &["IDXGIOutput5::DuplicateOutput1(Flags)"], values: Values::Any, why: "reserved, zero (dxgi1_5.h); the system refuses any other value" },
    Judged { enumerations: &["DXGIGetDebugInterface1(Flags)"], values: Values::Any, why: "reserved, zero (dxgi1_3.h); the system refuses any other value" },
];

/// The judgments of Direct3D 11's enumerations, and of its numbers named as flags that the metadata links to none.
const DIRECT3D_11_JUDGED: &[Judged] = &[
    Judged {
        enumerations: &[
            "D3D11_AUTHENTICATED_CHANNEL_TYPE", "D3D11_BLEND", "D3D11_BLEND_OP", "D3D11_COMPARISON_FUNC", "D3D11_CONSERVATIVE_RASTERIZATION_MODE",
            "D3D11_CONTEXT_TYPE", "D3D11_COUNTER", "D3D11_COUNTER_TYPE", "D3D11_CRYPTO_SESSION_STATUS", "D3D11_CULL_MODE", "D3D11_DEPTH_WRITE_MASK",
            "D3D11_DEVICE_CONTEXT_TYPE", "D3D11_DSV_DIMENSION", "D3D11_FEATURE", "D3D11_FEATURE_VIDEO", "D3D11_FILL_MODE", "D3D11_FILTER",
            "D3D11_INPUT_CLASSIFICATION", "D3D11_LOGIC_OP", "D3D11_QUERY", "D3D11_RESOURCE_DIMENSION", "D3D11_RTV_DIMENSION", "D3D11_SHADER_TYPE",
            "D3D11_STENCIL_OP", "D3D11_TEXTURE_ADDRESS_MODE", "D3D11_TEXTURE_LAYOUT", "D3D11_TRACE_GS_INPUT_PRIMITIVE", "D3D11_TRACE_REGISTER_TYPE",
            "D3D11_UAV_DIMENSION", "D3D11_USAGE", "D3D11_VDOV_DIMENSION", "D3D11_VIDEO_DECODER_BUFFER_TYPE", "D3D11_VIDEO_FRAME_FORMAT",
            "D3D11_VIDEO_PROCESSOR_ALPHA_FILL_MODE", "D3D11_VIDEO_PROCESSOR_FILTER", "D3D11_VIDEO_PROCESSOR_OUTPUT_RATE", "D3D11_VIDEO_PROCESSOR_ROTATION",
            "D3D11_VIDEO_PROCESSOR_STEREO_FLIP_MODE", "D3D11_VIDEO_PROCESSOR_STEREO_FORMAT", "D3D11_VIDEO_USAGE", "D3D11_VPIV_DIMENSION", "D3D11_VPOV_DIMENSION",
            "D3D11_CPU_ACCESS_FLAG", "D3D11_CRYPTO_SESSION_KEY_EXCHANGE_FLAGS", "D3D11_RLDO_FLAGS",
        ],
        values: Values::Any,
        why: CHECKED_BY_SYSTEM,
    },
    // https://learn.microsoft.com/windows/win32/api/d3d11/ne-d3d11-d3d11_bind_flag.
    Judged { enumerations: &["D3D11_BIND_FLAG"], values: Values::Any, why: "the pipeline stages a resource may be bound to; the system checks them against the description and the format" },
    // https://learn.microsoft.com/windows/win32/api/d3d11/ne-d3d11-d3d11_resource_misc_flag: sharing makes handles the kernel
    // checks; GDI_COMPATIBLE allows only GetDC, which the glue never calls.
    Judged { enumerations: &["D3D11_RESOURCE_MISC_FLAG"], values: Values::Any, why: "a resource's options: sharing makes handles the kernel checks, GDI_COMPATIBLE allows only GetDC (never called), tiling binds GPU memory only" },
    Judged { enumerations: &["D3D11_FENCE_FLAG"], values: Values::Any, why: "a fence's sharing (handles the kernel checks) and monitoring; no memory of ours" },
    // https://learn.microsoft.com/windows/win32/api/d3d11/ne-d3d11-d3d11_map: the exception line's lending depends on the value.
    Judged { enumerations: &["D3D11_MAP"], values: Values::Declared, why: "Map's exception line lends for reading only, writing, or a cleared shadow by the value: only the five declared values pass" },
    Judged { enumerations: &["D3D11_MESSAGE_CATEGORY", "D3D11_MESSAGE_ID", "D3D11_MESSAGE_SEVERITY"], values: Values::Any, why: MESSAGE_KEYS },
    // https://learn.microsoft.com/windows/win32/api/d3d11/ne-d3d11-d3d11_create_device_flag.
    Judged { enumerations: &["D3D11_CREATE_DEVICE_FLAG"], values: Values::Declared, why: "the device's options, two of them special (below); an undeclared bit is no option the glue can judge" },
    // The numbers named as flags, masks or options that the metadata links to no enumeration (d3d11.h names each's enumeration).
    Judged { enumerations: &["ID3D11Debug::SetFeatureMask(Mask)"], values: Values::Any, why: "D3D11_DEBUG_FEATURE: flushing, finishing or presenting after each operation, and how offered resources are discarded (none is ever offered: a row)" },
    Judged {
        enumerations: &[
            "ID3D11Device::CreateDeferredContext(ContextFlags)", "ID3D11Device1::CreateDeferredContext1(ContextFlags)", "ID3D11Device2::CreateDeferredContext2(ContextFlags)",
            "ID3D11Device3::CreateDeferredContext3(ContextFlags)",
        ],
        values: Values::Any,
        why: "reserved, zero; the method is never called (a row)",
    },
    Judged { enumerations: &["ID3D11Device::SetExceptionMode(RaiseFlags)"], values: Values::Any, why: "D3D11_RAISE_FLAG: every nonzero value is refused by its row" },
    Judged { enumerations: &["ID3D11Device1::CreateDeviceContextState(Flags)"], values: Values::Any, why: "D3D11_1_CREATE_DEVICE_CONTEXT_STATE_FLAG: SINGLETHREADED is cleared by its row; the system refuses an undeclared bit" },
    Judged { enumerations: &["ID3D11Device2::CheckMultisampleQualityLevels1(Flags)"], values: Values::Any, why: "D3D11_CHECK_MULTISAMPLE_QUALITY_LEVELS_FLAG: whether to ask for tiled resources; a question only" },
    Judged { enumerations: &["ID3D11DeviceContext::Map(MapFlags)"], values: Values::Any, why: "D3D11_MAP_FLAG_DO_NOT_WAIT: whether Map waits for the GPU; the lending is the same" },
    Judged { enumerations: &["ID3D11DeviceContext::GetData(GetDataFlags)"], values: Values::Any, why: "D3D11_ASYNC_GETDATA_DONOTFLUSH: whether GetData flushes; the bytes are the glue's own buffer either way" },
    Judged { enumerations: &["ID3D11DeviceContext::OMSetBlendState(SampleMask)"], values: Values::Any, why: "a mask of the samples written, a number" },
    Judged { enumerations: &["ID3D11DeviceContext::ClearDepthStencilView(ClearFlags)"], values: Values::Any, why: "D3D11_CLEAR_FLAG: depth, stencil or both" },
    Judged { enumerations: &["ID3D11DeviceContext1::CopySubresourceRegion1(CopyFlags)", "ID3D11DeviceContext1::UpdateSubresource1(CopyFlags)"], values: Values::Any, why: "D3D11_COPY_FLAGS: DISCARD is refused by its row (it may drop memory a view holds); NO_OVERWRITE only promises the GPU" },
    Judged {
        enumerations: &[
            "ID3D11DeviceContext2::UpdateTileMappings(Flags)", "ID3D11DeviceContext2::CopyTileMappings(Flags)", "ID3D11DeviceContext2::CopyTiles(Flags)",
            "ID3D11DeviceContext2::UpdateTiles(Flags)",
        ],
        values: Values::Any,
        why: "D3D11_TILE_MAPPING_FLAG and D3D11_TILE_COPY_FLAG: the GPU's tile pool, never mapped for the CPU",
    },
    Judged {
        enumerations: &[
            "ID3D11RefDefaultTrackingOptions::SetTrackingOptions(ResourceTypeFlags)", "ID3D11RefDefaultTrackingOptions::SetTrackingOptions(Options)",
            "ID3D11RefTrackingOptions::SetTrackingOptions(uOptions)", "ID3D11TracingDevice::SetShaderTrackingOptionsByType(ResourceTypeFlags)",
            "ID3D11TracingDevice::SetShaderTrackingOptionsByType(Options)", "ID3D11TracingDevice::SetShaderTrackingOptions(Options)",
        ],
        values: Values::Any,
        why: "D3D11_SHADER_TRACKING_OPTIONS and resource types: what the reference rasterizer's tracing records, its own bookkeeping",
    },
];

/// Values the calling glue clears or refuses.
const DIRECTX_GRAPHICS_INFRASTRUCTURE_SPECIALS: &[SpecialValue] = &[
    SpecialValue { enumeration: "DXGI_CREATE_FACTORY_FLAGS", value: "DXGI_CREATE_FACTORY_DEBUG", rule: Special::Refuse, why: "the debug layer breaks (a breakpoint exception through our frames) when the DirectX control panel's settings in the registry tell it to: a setting outside the program", test: "the_debug_layer_is_refused" },
];

/// Values the calling glue clears or refuses.
const DIRECT3D_11_SPECIALS: &[SpecialValue] = &[
    // https://learn.microsoft.com/windows/win32/api/d3d11/ne-d3d11-d3d11_create_device_flag.
    SpecialValue { enumeration: "D3D11_CREATE_DEVICE_FLAG", value: "D3D11_CREATE_DEVICE_SINGLETHREADED", rule: Special::Clear, why: "makes the device and its context single threaded; a free-threaded device serves a single-threaded caller the same", test: "a_single_threaded_device_is_asked_free_threaded" },
    SpecialValue { enumeration: "D3D11_CREATE_DEVICE_FLAG", value: "D3D11_CREATE_DEVICE_DEBUG", rule: Special::Refuse, why: "the debug layer breaks (a breakpoint exception through our frames) when the DirectX control panel's settings in the registry tell it to: a setting outside the program", test: "the_debug_layer_is_refused" },
];

/// What objects of these interfaces do: describe, name and hold themselves.
const OBJECTS_ONLY: &str = "each method describes, names, compares or holds its own object, or stores private data the system copies (an interface stored is held by the system's own reference): none ends memory lent, changes how threads may call, raises an exception or runs code of ours";

/// The effects of d3dcommon.h's interfaces.
const DIRECT3D_COMMON_EFFECTS: &[Effects] = &[
    Effects { interfaces: &["ID3DBlob"], why: "a block of bytes: its address (a kind lent until Release, refused) and its size" },
    Effects { interfaces: &["ID3DDestructionNotifier"], why: "registers callbacks, whose function pointer is a kind the system trusts (refused by default), and unregisters them by a number" },
];

/// DXGI's effects.
const DIRECTX_GRAPHICS_INFRASTRUCTURE_EFFECTS: &[Effects] = &[
    Effects { interfaces: &["IDXGIObject", "IDXGIDeviceSubObject", "IDXGIResource", "IDXGIResource1", "IDXGIKeyedMutex"], why: OBJECTS_ONLY },
    Effects { interfaces: &["IDXGISurface", "IDXGISurface1", "IDXGISurface2"], why: "a texture's surface: its description and its resource; Map, Unmap, GetDC and ReleaseDC are never called (rows)" },
    Effects { interfaces: &["IDXGIAdapter", "IDXGIAdapter1", "IDXGIAdapter2", "IDXGIAdapter3", "IDXGIAdapter4"], why: "an adapter's description, outputs, memory budget and events (handles the kernel checks)" },
    Effects { interfaces: &["IDXGIOutput", "IDXGIOutput1", "IDXGIOutput2", "IDXGIOutput3", "IDXGIOutput4", "IDXGIOutput5", "IDXGIOutput6"], why: "a monitor's modes, gamma, ownership for full screen and duplication: state of the display, no memory or code of ours" },
    Effects { interfaces: &["IDXGIOutputDuplication"], why: "the desktop's frames, as objects; mapping the desktop's memory is never called (rows)" },
    Effects { interfaces: &["IDXGIDevice", "IDXGIDevice1", "IDXGIDevice2", "IDXGIDevice3", "IDXGIDevice4"], why: "a device's adapter, priorities, frame latency and residency; offering and reclaiming are never called (rows); Trim frees only the driver's own allocations" },
    Effects { interfaces: &["IDXGIFactory", "IDXGIFactory1", "IDXGIFactory2", "IDXGIFactory3", "IDXGIFactory4", "IDXGIFactory5", "IDXGIFactory6", "IDXGIFactory7", "IDXGIFactoryMedia"], why: "makes adapters and swap chains and watches windows and events (handles the kernel checks); a software adapter's module is a kind the system trusts (refused by default)" },
    Effects { interfaces: &["IDXGISwapChain", "IDXGISwapChain1", "IDXGISwapChain2", "IDXGISwapChain3", "IDXGISwapChain4", "IDXGISwapChainMedia", "IDXGIDecodeSwapChain"], why: "presents and resizes: ResizeBuffers fails while any reference to a buffer is held, and lent memory holds its resource; the waitable object is an event handle the kernel checks" },
    Effects { interfaces: &["IDXGIDisplayControl", "IDXGraphicsAnalysis"], why: "whether stereo is on, and a tool's capture: state outside our memory" },
    Effects { interfaces: &["IDXGIDebug", "IDXGIDebug1"], why: "reports live objects and tracks leaks: it changes no count and runs nothing of ours" },
    Effects { interfaces: &["IDXGIInfoQueue"], why: "stores, filters and reports messages; turning a break on is refused (rows)" },
    Effects { interfaces: &["CreateDXGIFactory", "CreateDXGIFactory1", "CreateDXGIFactory2", "DXGIDeclareAdapterRemovalSupport", "DXGIDisableVBlankVirtualization", "DXGIGetDebugInterface1"], why: "make a factory or a debug interface, or set a process-wide option of display behavior; the debug layer is refused (a special value)" },
];

/// Direct3D 11's effects.
const DIRECT3D_11_EFFECTS: &[Effects] = &[
    Effects {
        interfaces: &[
            "ID3D11DeviceChild", "ID3D11Asynchronous", "ID3D11Query", "ID3D11Query1", "ID3D11Counter", "ID3D11BlendState", "ID3D11BlendState1",
            "ID3D11DepthStencilState", "ID3D11RasterizerState", "ID3D11RasterizerState1", "ID3D11RasterizerState2", "ID3D11SamplerState", "ID3D11Resource",
            "ID3D11Buffer", "ID3D11Texture1D", "ID3D11Texture2D", "ID3D11Texture2D1", "ID3D11Texture3D", "ID3D11Texture3D1", "ID3D11View",
            "ID3D11DepthStencilView", "ID3D11RenderTargetView", "ID3D11RenderTargetView1", "ID3D11ShaderResourceView", "ID3D11ShaderResourceView1",
            "ID3D11UnorderedAccessView", "ID3D11UnorderedAccessView1", "ID3D11ClassInstance", "ID3D11ClassLinkage", "ID3D11CommandList",
            "ID3D11VideoDecoder", "ID3D11VideoDecoderOutputView", "ID3D11VideoProcessor", "ID3D11VideoProcessorEnumerator", "ID3D11VideoProcessorEnumerator1",
            "ID3D11VideoProcessorInputView", "ID3D11VideoProcessorOutputView", "ID3D11AuthenticatedChannel", "ID3D11CryptoSession", "ID3DUserDefinedAnnotation",
        ],
        why: OBJECTS_ONLY,
    },
    Effects { interfaces: &["ID3D11Fence"], why: "a fence's value, its shared handle and an event it signals (a handle the kernel checks)" },
    Effects { interfaces: &["ID3D11Device", "ID3D11Device1", "ID3D11Device2", "ID3D11Device3", "ID3D11Device4", "ID3D11Device5"], why: "makes objects, answers questions of support, opens shared objects by handles the kernel checks; deferred contexts are never made and exceptions never turned on (rows), a context state is asked free threaded (a row), and CPU access to a mapped default resource takes raw pointers (refused by default)" },
    Effects { interfaces: &["ID3D11DeviceContext", "ID3D11DeviceContext1", "ID3D11DeviceContext2", "ID3D11DeviceContext3", "ID3D11DeviceContext4"], why: "binds, draws, copies and signals; Map and Unmap are the exception line's, Discard is never called and a discarding copy refused (rows); a context state made through the glue is never single threaded; command lists come only from deferred contexts, which are never made" },
    Effects { interfaces: &["ID3D11Multithread"], why: "the device's lock: protection is answered on, Enter and Leave are never called (rows)" },
    Effects { interfaces: &["ID3D11Debug", "ID3D11RefDefaultTrackingOptions", "ID3D11RefTrackingOptions", "ID3D11TracingDevice", "ID3D11ShaderTrace", "ID3D11ShaderTraceFactory"], why: "the debug and tracing layers' reports and options: flushing after each operation and tracing records change no object, memory or thread we rely on" },
    Effects { interfaces: &["ID3D11InfoQueue"], why: "stores, filters and reports messages; turning a break on is refused (rows)" },
    Effects { interfaces: &["ID3D11SwitchToRef"], why: "switching to the reference rasterizer is never called (a row); reading the switch is a question" },
    Effects { interfaces: &["ID3D11VideoContext", "ID3D11VideoContext1", "ID3D11VideoContext2", "ID3D11VideoContext3", "ID3D11VideoDevice", "ID3D11VideoDevice1", "ID3D11VideoDevice2"], why: "decodes and processes video on objects of the API; the decoder's buffers are never lent (rows) and its extensions take raw pointers (refused by default)" },
    Effects { interfaces: &["D3D11CreateDevice", "D3D11CreateDeviceAndSwapChain"], why: "make a device (and a swap chain); a module is refused (rows), single threading cleared and the debug layer refused (special values)" },
];

/// The library d3d12.dll (AC6): its trait layer first.
///
/// The shader compiler's reflection (d3dcompiler_47.dll) left out as for Direct3D 11.
pub const DIRECT3D_12: Api = Api {
    folder: "direct3d-12",
    top_trait: Some("Direct3D12"),
    summary: "The library d3d12.dll, and the debug layer's interfaces its objects answer.",
    namespaces: &["Windows.Win32.Graphics.Direct3D12"],
    referenced_namespaces: &[],
    library: Some("d3d12.dll"),
    function_prefixes: &["D3D12"],
    type_prefixes: &["D3D12_", "D3D_"],
    interface_prefixes: &["ID3D12", "ID3D"],
    left_out: &[
        "ID3D12FunctionParameterReflection",
        "ID3D12FunctionReflection",
        "ID3D12LibraryReflection",
        "ID3D12ShaderReflection",
        "ID3D12ShaderReflectionConstantBuffer",
        "ID3D12ShaderReflectionType",
        "ID3D12ShaderReflectionVariable",
    ],
    left_out_data: &[],
    abstract_bases: &["ID3D12Object", "ID3D12DeviceChild", "ID3D12Pageable", "ID3D12CommandList"],
    depends_on: &["component-object-model", "direct3d-common", "directx-graphics-infrastructure"],
    supertraits: &["direct3d-common"],
    faces: &[],
    every_kind: &[],
    only: DIRECT3D_12_SUBSET,
    exceptions: DIRECT3D_12_EXCEPTIONS,
    pins: &[],
    judged: DIRECT3D_12_JUDGED,
    specials: &[],
    effects: DIRECT3D_12_EFFECTS,
};

/// Direct3D 12's exception lines.
///
/// The (heap, index) descriptor line, and the heap type each descriptor parameter writes or reads (d3d12.h's
/// documentation of each method).
const DIRECT3D_12_EXCEPTIONS: &[Exception] = &[
    Exception::Descriptors {
        handle: "D3D12_CPU_DESCRIPTOR_HANDLE",
        gpu_handle: "D3D12_GPU_DESCRIPTOR_HANDLE",
        heap: "ID3D12DescriptorHeap",
        device: "ID3D12Device",
        made_by: "ID3D12Device::CreateDescriptorHeap",
        desc: "pDescriptorHeapDesc",
        start: "ID3D12DescriptorHeap::GetCPUDescriptorHandleForHeapStart",
        gpu_start: "ID3D12DescriptorHeap::GetGPUDescriptorHandleForHeapStart",
        increment: "ID3D12Device::GetDescriptorHandleIncrementSize",
    },
    // https://learn.microsoft.com/windows/win32/api/d3d12/nf-d3d12-id3d12device-createshaderresourceview: a descriptor of a
    // CBV_SRV_UAV heap (D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, 0).
    Exception::DescriptorOf { method: "ID3D12Device::CreateShaderResourceView", param: "DestDescriptor", heap_type: 0, list: None, gpu: false },
    // ...-createrendertargetview: a descriptor of an RTV heap (D3D12_DESCRIPTOR_HEAP_TYPE_RTV, 2).
    Exception::DescriptorOf { method: "ID3D12Device::CreateRenderTargetView", param: "DestDescriptor", heap_type: 2, list: None, gpu: false },
    // ...-id3d12graphicscommandlist-clearrendertargetview: the render target view's descriptor, of an RTV heap.
    Exception::DescriptorOf { method: "ID3D12GraphicsCommandList::ClearRenderTargetView", param: "RenderTargetView", heap_type: 2, list: None, gpu: false },
    // ...-id3d12graphicscommandlist-omsetrendertargets: NumRenderTargetDescriptors (at most
    // D3D12_SIMULTANEOUS_RENDER_TARGET_COUNT, 8) descriptors of an RTV heap, an array or (RTsSingleHandleToDescriptorRange)
    // that many from the one given; the depth stencil view's descriptor of a DSV heap (D3D12_DESCRIPTOR_HEAP_TYPE_DSV, 3),
    // or none.
    Exception::DescriptorOf { method: "ID3D12GraphicsCommandList::OMSetRenderTargets", param: "pRenderTargetDescriptors", heap_type: 2, list: Some(("NumRenderTargetDescriptors", "RTsSingleHandleToDescriptorRange", "D3D12_SIMULTANEOUS_RENDER_TARGET_COUNT")), gpu: false },
    Exception::DescriptorOf { method: "ID3D12GraphicsCommandList::OMSetRenderTargets", param: "pDepthStencilDescriptor", heap_type: 3, list: None, gpu: false },
    // ...-id3d12graphicscommandlist-setgraphicsrootdescriptortable: "A GPU_descriptor_handle object for the base descriptor
    // to set", in a shader-visible heap (CBV_SRV_UAV or SAMPLER, by the root signature's table); the suite passes one of a
    // CBV_SRV_UAV heap.
    Exception::DescriptorOf { method: "ID3D12GraphicsCommandList::SetGraphicsRootDescriptorTable", param: "BaseDescriptor", heap_type: 0, list: None, gpu: true },
    // https://learn.microsoft.com/windows/win32/api/d3d12/nf-d3d12-id3d12resource-getgpuvirtualaddress: "only useful for
    // buffer resources, it will return zero for all texture resources" (D3D12_RESOURCE_DIMENSION_BUFFER, 1; the buffer's
    // size is the description's Width).
    Exception::Addresses {
        resource: "ID3D12Resource",
        address: "ID3D12Resource::GetGPUVirtualAddress",
        made_by: "ID3D12Device::CreateCommittedResource",
        desc: "pDesc",
    },
    // https://learn.microsoft.com/windows/win32/api/d3d12/ns-d3d12-d3d12_raytracing_acceleration_structure_srv: Location is
    // "The GPU virtual address of the acceleration structure", which no method of this version makes.
    Exception::Checked { method: "ID3D12Device::CreateShaderResourceView", param: "pDesc", rule: "addresses::checked_view" },
    // https://learn.microsoft.com/windows/win32/api/d3d12/nf-d3d12-id3d12resource-map: "ppData: A pointer to a memory block
    // that receives a pointer to the resource data"; "Nested Map calls are supported and are ref-counted. The first call to
    // Map allocates a CPU virtual address range for the resource. The last call to Unmap deallocates" it; a buffer's data is
    // its Width bytes (a buffer has one subresource, 0).
    Exception::Mapped { method: "ID3D12Resource::Map", until: "ID3D12Resource::Unmap", subresource: "Subresource", data: "ppData" },
    // ...-setgraphicsrootconstantbufferview, ...-setcomputerootconstantbufferview,
    // ...-setcomputerootunorderedaccessview: "The GPU virtual address of the constant buffer" (of the buffer); how much is
    // read is the root signature's and the shader's, so the address is only held within the resource.
    Exception::AddressOf { owner: "ID3D12GraphicsCommandList::SetGraphicsRootConstantBufferView", field: "BufferLocation", need: Need::Within, unused_when: None },
    Exception::AddressOf { owner: "ID3D12GraphicsCommandList::SetComputeRootConstantBufferView", field: "BufferLocation", need: Need::Within, unused_when: None },
    Exception::AddressOf { owner: "ID3D12GraphicsCommandList::SetComputeRootUnorderedAccessView", field: "BufferLocation", need: Need::Within, unused_when: None },
    // ns-d3d12-d3d12_vertex_buffer_view, ns-d3d12-d3d12_index_buffer_view: the buffer's address and its size in bytes.
    Exception::AddressOf { owner: "D3D12_VERTEX_BUFFER_VIEW", field: "BufferLocation", need: Need::Field("SizeInBytes"), unused_when: None },
    Exception::AddressOf { owner: "D3D12_INDEX_BUFFER_VIEW", field: "BufferLocation", need: Need::Field("SizeInBytes"), unused_when: None },
    // ns-d3d12-d3d12_stream_output_buffer_view: "If SizeInBytes is 0, this member isn't used and can be any value", for both
    // addresses; the filled size is "a 32-bit quantity" (direct3d12/stream-output-counters), 4 bytes.
    Exception::AddressOf { owner: "D3D12_STREAM_OUTPUT_BUFFER_VIEW", field: "BufferLocation", need: Need::Field("SizeInBytes"), unused_when: Some("SizeInBytes") },
    Exception::AddressOf { owner: "D3D12_STREAM_OUTPUT_BUFFER_VIEW", field: "BufferFilledSizeLocation", need: Need::Bytes(4), unused_when: Some("SizeInBytes") },
    // https://learn.microsoft.com/windows/win32/api/d3d12/ns-d3d12-d3d12_shader_bytecode: "pShaderBytecode: A pointer to a
    // memory block that contains the shader data. BytecodeLength: The size, in bytes, of the shader data that the
    // pShaderBytecode member points to."
    Exception::BytesField { record: "D3D12_SHADER_BYTECODE", field: "pShaderBytecode", length: "BytecodeLength" },
    // ns-d3d12-d3d12_cached_pipeline_state: "pCachedBlob: Specifies pointer that references the memory location of the
    // cache. CachedBlobSizeInBytes: Specifies the size of the cache in bytes."
    Exception::BytesField { record: "D3D12_CACHED_PIPELINE_STATE", field: "pCachedBlob", length: "CachedBlobSizeInBytes" },
    // ns-d3d12-d3d12_so_declaration_entry: "If SemanticName is NULL then ComponentCount can be greater than 4 and the
    // described entry will be a gap in the stream out where no data will be written."
    Exception::TextOrNull { record: "D3D12_SO_DECLARATION_ENTRY", field: "SemanticName" },
    // https://learn.microsoft.com/windows/win32/api/d3d12/ns-d3d12-d3d12_resource_barrier: "Type: A
    // D3D12_RESOURCE_BARRIER_TYPE-typed value that specifies the type of resource barrier. This member determines which
    // type to use in the union below".
    Exception::Selected { record: "D3D12_RESOURCE_BARRIER", selector: "Type", union: "Anonymous", members: &["Transition", "Aliasing", "UAV"] },
];

/// The judgments of the enumerations Direct3D 12's subset meets, and of its numbers named as masks that the metadata links to none.
const DIRECT3D_12_JUDGED: &[Judged] = &[
    Judged {
        enumerations: &[
            "D3D12_BLEND", "D3D12_BLEND_OP", "D3D12_COMMAND_LIST_TYPE", "D3D12_COMPARISON_FUNC", "D3D12_CONSERVATIVE_RASTERIZATION_MODE",
            "D3D12_CPU_PAGE_PROPERTY", "D3D12_CULL_MODE", "D3D12_DEPTH_WRITE_MASK", "D3D12_DESCRIPTOR_HEAP_TYPE", "D3D12_FILL_MODE", "D3D12_HEAP_TYPE",
            "D3D12_INDEX_BUFFER_STRIP_CUT_VALUE", "D3D12_INPUT_CLASSIFICATION", "D3D12_LOGIC_OP", "D3D12_MEMORY_POOL", "D3D12_PRIMITIVE_TOPOLOGY_TYPE",
            "D3D12_QUERY_HEAP_TYPE", "D3D12_QUERY_TYPE", "D3D12_RESOURCE_BARRIER_TYPE", "D3D12_RESOURCE_DIMENSION", "D3D12_RTV_DIMENSION",
            "D3D12_SRV_DIMENSION", "D3D12_STENCIL_OP", "D3D12_TEXTURE_COPY_TYPE", "D3D12_TEXTURE_LAYOUT", "D3D12_BUFFER_SRV_FLAGS",
            "D3D12_DESCRIPTOR_HEAP_FLAGS", "D3D12_RESOURCE_BARRIER_FLAGS", "D3D12_RESOURCE_STATES", "D3D12_RESOURCE_FLAGS", "D3D12_PIPELINE_STATE_FLAGS",
        ],
        values: Values::Any,
        why: CHECKED_BY_SYSTEM,
    },
    // https://learn.microsoft.com/windows/win32/api/d3d12/ne-d3d12-d3d12_command_queue_flags: DISABLE_GPU_TIMEOUT.
    Judged { enumerations: &["D3D12_COMMAND_QUEUE_FLAGS"], values: Values::Any, why: "whether the GPU's watchdog may end the queue's work: the GPU's scheduling, no memory or code of ours" },
    // https://learn.microsoft.com/windows/win32/api/d3d12/ne-d3d12-d3d12_fence_flags: sharing makes handles the kernel checks.
    Judged { enumerations: &["D3D12_FENCE_FLAGS"], values: Values::Any, why: "a fence's sharing (handles the kernel checks) and monitoring; no memory of ours" },
    // https://learn.microsoft.com/windows/win32/api/d3d12/ne-d3d12-d3d12_heap_flags: sharing, what a heap may hold, write
    // watching and zeroing of the GPU's memory.
    Judged { enumerations: &["D3D12_HEAP_FLAGS"], values: Values::Any, why: "a heap's sharing (handles the kernel checks), what it may hold, and whether the GPU's memory is zeroed or watched for writes: memory the GPU owns, reached by the CPU only through Map" },
    Judged { enumerations: &["ID3D12Device::CreateCommandList(nodeMask)", "ID3D12Device::CreateRootSignature(nodeMask)"], values: Values::Any, why: "which GPU node of the adapter: the system refuses a node it does not have" },
];

/// What objects of Direct3D 12's subset do.
const DIRECT3D_12_EFFECTS: &[Effects] = &[
    Effects { interfaces: &["D3D12CreateDevice"], why: "makes a device on an adapter, or answers whether it could; the adapter is an object, never a module" },
    Effects { interfaces: &["ID3D12Device"], why: "makes objects, writes descriptors and answers questions of layout; a descriptor handle and a GPU address are the kinds the glue judges by their own rows" },
    Effects { interfaces: &["ID3D12CommandAllocator"], why: "resets the memory of the lists it backs, which the GPU owns" },
    Effects { interfaces: &["ID3D12CommandQueue"], why: "runs closed lists on the GPU and signals fences: work of the GPU on its own memory" },
    Effects { interfaces: &["ID3D12DescriptorHeap"], why: "describes itself and answers its handles' starts" },
    Effects { interfaces: &["ID3D12Fence"], why: "a fence's value and an event it signals (a handle the kernel checks)" },
    Effects { interfaces: &["ID3D12GraphicsCommandList"], why: "records work for the GPU, run only when a queue executes the list: binds, draws, copies and barriers on the GPU's memory" },
    Effects { interfaces: &["ID3D12Resource"], why: "describes itself and answers its GPU address; Map lends memory until Unmap, the Mapped line's (the calling glue a buffer's own memory, the serving glue refusing both)" },
];

/// What the shader tests call of Direct3D 12, and what makes and runs the objects they call it on.
///
/// The tests call 30 methods; graphics-test's d3d12 helpers, which move with them, call
/// the rest.
const DIRECT3D_12_SUBSET: &[&str] = &[
    // D3's methods.
    "ID3D12GraphicsCommandList::BeginQuery",
    "ID3D12GraphicsCommandList::ClearRenderTargetView",
    "ID3D12GraphicsCommandList::CopyBufferRegion",
    "ID3D12GraphicsCommandList::CopyTextureRegion",
    "ID3D12GraphicsCommandList::Dispatch",
    "ID3D12GraphicsCommandList::DrawIndexedInstanced",
    "ID3D12GraphicsCommandList::DrawInstanced",
    "ID3D12GraphicsCommandList::EndQuery",
    "ID3D12GraphicsCommandList::IASetIndexBuffer",
    "ID3D12GraphicsCommandList::IASetPrimitiveTopology",
    "ID3D12GraphicsCommandList::IASetVertexBuffers",
    "ID3D12GraphicsCommandList::OMSetRenderTargets",
    "ID3D12GraphicsCommandList::ResolveQueryData",
    "ID3D12GraphicsCommandList::ResourceBarrier",
    "ID3D12GraphicsCommandList::SOSetTargets",
    "ID3D12GraphicsCommandList::SetComputeRootConstantBufferView",
    "ID3D12GraphicsCommandList::SetComputeRootSignature",
    "ID3D12GraphicsCommandList::SetComputeRootUnorderedAccessView",
    "ID3D12GraphicsCommandList::SetDescriptorHeaps",
    "ID3D12GraphicsCommandList::SetGraphicsRootConstantBufferView",
    "ID3D12GraphicsCommandList::SetGraphicsRootDescriptorTable",
    "ID3D12GraphicsCommandList::SetGraphicsRootSignature",
    "ID3D12GraphicsCommandList::SetPipelineState",
    "ID3D12Device::CreateComputePipelineState",
    "ID3D12Device::CreateGraphicsPipelineState",
    "ID3D12Device::CreateQueryHeap",
    "ID3D12Device::CreateRenderTargetView",
    "ID3D12Device::CreateShaderResourceView",
    "ID3D12Device::GetCopyableFootprints",
    "ID3D12Resource::GetDesc",
    // (GetGPUVirtualAddress is the GPU address line's: the serving glue answers it itself, and the calling glue asks it only
    // to record a resource it made; it is no trait method.)
    "ID3D12Resource::Map",
    "ID3D12Resource::Unmap",
    // What makes the device, its queue, lists, heaps, resources, root signatures and fences, and runs the lists.
    "D3D12CreateDevice",
    "ID3D12Device::CreateCommandQueue",
    "ID3D12Device::CreateCommandAllocator",
    "ID3D12Device::CreateCommandList",
    "ID3D12Device::CreateDescriptorHeap",
    // (GetDescriptorHandleIncrementSize, GetCPUDescriptorHandleForHeapStart and GetGPUDescriptorHandleForHeapStart are the
    // descriptor line's: the serving glue answers them itself, and the calling glue asks them only to record a heap it made;
    // none is a trait method.)
    "ID3D12Device::CreateRootSignature",
    "ID3D12Device::CreateCommittedResource",
    "ID3D12Device::CreateFence",
    "ID3D12DescriptorHeap::GetDesc",
    "ID3D12CommandAllocator::Reset",
    "ID3D12GraphicsCommandList::Close",
    "ID3D12GraphicsCommandList::Reset",
    "ID3D12CommandQueue::ExecuteCommandLists",
    "ID3D12CommandQueue::Signal",
    "ID3D12Fence::GetCompletedValue",
    "ID3D12Fence::SetEventOnCompletion",
];

/// A set of APIs written in one generation, by the name the generator is given.
pub struct Set {
    pub name: &'static str,
    pub apis: &'static [&'static Api],
    /// Whether its direct crates are written: the whole APIs' glue sets.
    pub writes_glue: bool,
}

/// The crates written together: each API with the ones it names, lowest first.
pub const SETS: &[Set] = &[
    Set { name: "direct3d-11", apis: &[&COMPONENT_OBJECT_MODEL, &DIRECT3D_COMMON, &DIRECTX_GRAPHICS_INFRASTRUCTURE, &DIRECT3D_11], writes_glue: false },
    // The same APIs with both glues for every method (AC3), kept apart from the trait layer until they build.
    Set { name: "direct3d-11-glue", apis: &[&COMPONENT_OBJECT_MODEL, &DIRECT3D_COMMON, &DIRECTX_GRAPHICS_INFRASTRUCTURE, &DIRECT3D_11], writes_glue: true },
    // Direct3D 12's trait layer (AC6's first step), beside the APIs it names.
    Set { name: "direct3d-12", apis: &[&COMPONENT_OBJECT_MODEL, &DIRECT3D_COMMON, &DIRECTX_GRAPHICS_INFRASTRUCTURE, &DIRECT3D_12], writes_glue: false },
    // Every Direct3D API with both glues, one generation (one COM crate holds the plain data all of them name).
    Set { name: "direct3d-glue", apis: &[&COMPONENT_OBJECT_MODEL, &DIRECT3D_COMMON, &DIRECTX_GRAPHICS_INFRASTRUCTURE, &DIRECT3D_11, &DIRECT3D_12], writes_glue: true },
];

/// The interfaces whose entries the hostile C caller of the whole APIs' glue set can never reach, each with why.
///
/// No entry or export of the set hands out an object that answers them. The generator works the set out from what each
/// glued entry hands out and fails when it differs from this list; the C caller's test excludes exactly these cases by
/// name and fails when any other case or export is never reached.
pub const UNREACHABLE_IN_WHOLE: &[(&str, &str)] = &[(
    "ID3DBlob",
    "a program gets a blob from the shader compiler (d3dcompiler_47.dll: D3DCompile, D3DCreateBlob) or Direct3D 12's serializers, other APIs left out of this set; no method or export of Direct3D 11, DXGI or d3dcommon hands one out, and no object of theirs answers it",
)];

/// Returns whether a set's direct crates are written, as its line in `SETS` says; a name of no set writes none.
pub fn writes_glue(name: &str) -> bool {
    SETS.iter().any(|set| set.name == name && set.writes_glue)
}

pub fn by_name(name: &str) -> Option<&'static [&'static Api]> {
    SETS.iter().find(|set| set.name == name).map(|set| set.apis)
}

pub fn names() -> Vec<&'static str> {
    SETS.iter().map(|set| set.name).collect()
}

/// What a UINT64 of Direct3D 12 is.
///
/// D3d12.h names its GPU virtual addresses `D3D12_GPU_VIRTUAL_ADDRESS`, a type the metadata drops, so each UINT64 a
/// carried method reaches is judged here by the header's declaration (the glue refuses one not judged).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Uint64 {
    /// A number: a size, an offset into a resource the method names, a fence value, a mask.
    Number,
    /// A `D3D12_GPU_VIRTUAL_ADDRESS`: an address in the GPU's memory, carried only as (resource, offset) checked against the resource's recorded size.
    ///
    /// Until that line is written, the method is refused.
    GpuAddress,
    /// A descriptor handle's address (`D3D12_CPU_DESCRIPTOR_HANDLE.ptr`, a SIZE_T, or `D3D12_GPU_DESCRIPTOR_HANDLE.ptr`, a UINT64).
    ///
    /// Where the system writes or reads descriptors, carried only as (heap, index) checked against the heap's recorded
    /// description; until then, refused.
    DescriptorAddress,
    /// A `D3D12_GPU_VIRTUAL_ADDRESS` in a description both glues refuse (a line `Exception::Checked`), so that none crosses.
    InARefusedDescription,
}

/// Each UINT64 and SIZE_T of the Direct3D 12 subset's methods and structures, as d3d12.h declares it.
///
/// A row is the method or structure, the parameter, field or `return`, and what the number is.
pub const UINT64_JUDGED: &[(&str, &str, Uint64)] = &[
    ("D3D12_CPU_DESCRIPTOR_HANDLE", "ptr", Uint64::DescriptorAddress),
    ("D3D12_CACHED_PIPELINE_STATE", "CachedBlobSizeInBytes", Uint64::Number),
    ("D3D12_SHADER_BYTECODE", "BytecodeLength", Uint64::Number),
    ("D3D12_RANGE", "Begin", Uint64::Number),
    ("D3D12_RANGE", "End", Uint64::Number),
    ("ID3D12Device::CreateRootSignature", "blobLengthInBytes", Uint64::Number),
    ("ID3D12GraphicsCommandList::SetGraphicsRootConstantBufferView", "BufferLocation", Uint64::GpuAddress),
    ("ID3D12GraphicsCommandList::SetComputeRootConstantBufferView", "BufferLocation", Uint64::GpuAddress),
    ("ID3D12GraphicsCommandList::SetGraphicsRootShaderResourceView", "BufferLocation", Uint64::GpuAddress),
    ("ID3D12GraphicsCommandList::SetComputeRootShaderResourceView", "BufferLocation", Uint64::GpuAddress),
    ("ID3D12GraphicsCommandList::SetGraphicsRootUnorderedAccessView", "BufferLocation", Uint64::GpuAddress),
    ("ID3D12GraphicsCommandList::SetComputeRootUnorderedAccessView", "BufferLocation", Uint64::GpuAddress),
    ("ID3D12Resource::GetGPUVirtualAddress", crate::cheader::RETURN, Uint64::GpuAddress),
    ("D3D12_VERTEX_BUFFER_VIEW", "BufferLocation", Uint64::GpuAddress),
    ("D3D12_INDEX_BUFFER_VIEW", "BufferLocation", Uint64::GpuAddress),
    ("D3D12_STREAM_OUTPUT_BUFFER_VIEW", "BufferLocation", Uint64::GpuAddress),
    ("D3D12_STREAM_OUTPUT_BUFFER_VIEW", "BufferFilledSizeLocation", Uint64::GpuAddress),
    ("D3D12_STREAM_OUTPUT_BUFFER_VIEW", "SizeInBytes", Uint64::Number),
    ("ID3D12GraphicsCommandList::ResolveQueryData", "AlignedDestinationBufferOffset", Uint64::Number),
    ("D3D12_CONSTANT_BUFFER_VIEW_DESC", "BufferLocation", Uint64::GpuAddress),
    ("D3D12_GPU_DESCRIPTOR_HANDLE", "ptr", Uint64::DescriptorAddress),
    ("D3D12_RESOURCE_DESC", "Width", Uint64::Number),
    ("D3D12_RESOURCE_DESC", "Alignment", Uint64::Number),
    ("D3D12_HEAP_DESC", "SizeInBytes", Uint64::Number),
    ("D3D12_HEAP_DESC", "Alignment", Uint64::Number),
    ("D3D12_PLACED_SUBRESOURCE_FOOTPRINT", "Offset", Uint64::Number),
    ("D3D12_BUFFER_SRV", "FirstElement", Uint64::Number),
    ("D3D12_BUFFER_RTV", "FirstElement", Uint64::Number),
    ("D3D12_RAYTRACING_ACCELERATION_STRUCTURE_SRV", "Location", Uint64::InARefusedDescription),
    ("D3D12_BUFFER_UAV", "FirstElement", Uint64::Number),
    ("D3D12_BUFFER_UAV", "CounterOffsetInBytes", Uint64::Number),
    ("ID3D12Fence::GetCompletedValue", crate::cheader::RETURN, Uint64::Number),
    ("ID3D12Fence::SetEventOnCompletion", "Value", Uint64::Number),
    ("ID3D12Fence::Signal", "Value", Uint64::Number),
    ("ID3D12CommandQueue::Signal", "Value", Uint64::Number),
    ("ID3D12CommandQueue::Wait", "Value", Uint64::Number),
    ("ID3D12Device::CreateFence", "InitialValue", Uint64::Number),
    ("ID3D12GraphicsCommandList::CopyBufferRegion", "DstOffset", Uint64::Number),
    ("ID3D12GraphicsCommandList::CopyBufferRegion", "SrcOffset", Uint64::Number),
    ("ID3D12GraphicsCommandList::CopyBufferRegion", "NumBytes", Uint64::Number),
    ("ID3D12Device::GetCopyableFootprints", "BaseOffset", Uint64::Number),
    ("ID3D12Device::GetCopyableFootprints", "pRowSizeInBytes", Uint64::Number),
    ("ID3D12Device::GetCopyableFootprints", "pTotalBytes", Uint64::Number),
];

/// The methods whose call in the conformance suite differs through both glues by design, each with the reason.
///
/// Every other one equals the same call made on the recorder directly (src/glue_hostile.rs
/// `every_answer_and_argument_equals_the_reference`): any other difference fails the comparison.
pub const SUITE_DIFFERENT: &[(&str, &str)] = &[
    ("ID3D11Device::GetImmediateContext", "the serving glue answers the immediate context it holds, never asking the implementation again"),
    ("ID3D11Device1::GetImmediateContext1", "the serving glue answers the immediate context it holds, never asking the implementation again"),
    ("ID3D11Device2::GetImmediateContext2", "the serving glue answers the immediate context it holds, never asking the implementation again"),
    ("ID3D11Device3::GetImmediateContext3", "the serving glue answers the immediate context it holds, never asking the implementation again"),
    ("ID3D11DeviceChild::GetDevice", "the serving glue answers the device it made the object with (every object the suite's creations made, and the immediate context), never asking the implementation; the method takes no argument"),
    ("ID3D11ClassInstance::GetClassLinkage", "the serving glue answers the class linkage it made the class instance with, never asking the implementation; the method takes no argument"),
];

/// One way the conformance suite has the recorder answer otherwise than known values (src/glue_record.rs `RECORDER_BASE`).
pub struct SuiteAnswers {
    /// What is said of it.
    pub what: &'static str,
    /// The recorder's function that sets it for the drive through both glues, and the one for the drive made directly.
    pub through: &'static str,
    pub directly: &'static str,
    /// The methods whose call differs through both glues by design while it is set, beside `SUITE_DIFFERENT`, each with the
    /// reason.
    pub different: &'static [(&'static str, &'static str)],
}

/// Every way the conformance suite has the recorder answer otherwise than known values.
pub const SUITE_ANSWERS: [SuiteAnswers; 3] = [
    SuiteAnswers {
        what: "each method failing",
        through: "answer_failures",
        directly: "answer_failures",
        different: &[("ID3D11DeviceContext::Unmap", "a Map that failed lent nothing: the calling glue passes no Unmap of it")],
    },
    SuiteAnswers { what: "each method answering nothing", through: "answer_none", directly: "answer_none", different: &[] },
    // (C has no shorter list: the place past the last object holds null.)
    SuiteAnswers { what: "each list of objects one short", through: "answer_one_short", directly: "answer_last_none", different: &[] },
];

/// The choices of an argument (src/glue_choices.rs) no call through both glues hands the implementation.
///
/// The method, the part of its arguments, the choice.
pub const NEVER_CROSSES: &[(&str, &str, &str)] = &[
    // C has one form of no counts, a null pointer, which reads as none given.
    ("ID3D11DeviceContext::OMSetRenderTargetsAndUnorderedAccessViews", "uav_initial_counts.len()", "0"),
    // The serving glue hands the bytes the resource's description names, at least one.
    ("ID3D11Device::CreateBuffer", "initial_data.sys_mem.len()", "0"),
    ("ID3D11Device::CreateTexture1D", "initial_data[].sys_mem.len()", "0"),
    ("ID3D11Device::CreateTexture2D", "initial_data[].sys_mem.len()", "0"),
    ("ID3D11Device::CreateTexture3D", "initial_data[].sys_mem.len()", "0"),
    // No resource is of no byte, side, slice or sample, and no swap chain of no buffer (d3d11.h's and dxgi.h's ranges).
    ("ID3D11Device::CreateBuffer", "desc.byte_width", "0"),
    ("ID3D11Device::CreateTexture1D", "desc.width", "0"),
    ("ID3D11Device::CreateTexture1D", "desc.array_size", "0"),
    ("ID3D11Device::CreateTexture2D", "desc.width", "0"),
    ("ID3D11Device::CreateTexture2D", "desc.height", "0"),
    ("ID3D11Device::CreateTexture2D", "desc.array_size", "0"),
    ("ID3D11Device::CreateTexture2D", "desc.sample_desc.count", "0"),
    ("ID3D11Device::CreateTexture3D", "desc.width", "0"),
    ("ID3D11Device::CreateTexture3D", "desc.height", "0"),
    ("ID3D11Device::CreateTexture3D", "desc.depth", "0"),
    ("D3D11CreateDeviceAndSwapChain", "swap_chain_desc.buffer_count", "0"),
    ("D3D11CreateDeviceAndSwapChain", "swap_chain_desc.sample_desc.count", "0"),
    // A texture is of a known format (DXGI_FORMAT_UNKNOWN is none).
    ("ID3D11Device::CreateTexture1D", "desc.format", "0"),
    ("ID3D11Device::CreateTexture2D", "desc.format", "0"),
    ("ID3D11Device::CreateTexture3D", "desc.format", "0"),
    // Only D3D11_MAP's declared values pass, of which none is zero; of DXGI_CREATE_FACTORY_FLAGS' the one is refused.
    ("ID3D11DeviceContext::Map", "map_type", "0"),
    ("CreateDXGIFactory2", "flags", "other"),
    // A text ends at its first zero, which no text the other side reads holds.
    ("ID3D11Device1::OpenSharedResourceByName", "lp_name[]", "0"),
    ("ID3D11DeviceContext2::BeginEventInt", "label[]", "0"),
    ("ID3D11DeviceContext2::SetMarkerInt", "label[]", "0"),
    ("ID3DUserDefinedAnnotation::BeginEvent", "name[]", "0"),
    ("ID3DUserDefinedAnnotation::SetMarker", "name[]", "0"),
];

/// Arguments the hostile crates' fuzz passes beside the suite's (`SUITE_ARGUMENTS`).
///
/// Of each texture, a description whose initial data's every choice is made.
///
/// They are the smallest texture of each dimension, of one byte (two for three dimensions), with every level (0) and none
/// bound.
pub const FUZZED_ARGUMENTS: &[(&str, &str, &str)] = &[
    ("ID3D11Device::CreateTexture1D", "desc", "&direct3d_11::structures::Texture1DDesc { width: 1_u32, mip_levels: 0_u32, array_size: 1_u32, format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R8_UNORM, usage: direct3d_11::enumerations::D3D11_USAGE_STAGING, bind_flags: 0_u32, cpu_access_flags: 131072_u32, misc_flags: 0_u32 }"),
    ("ID3D11Device::CreateTexture2D", "desc", "&direct3d_11::structures::Texture2DDesc { width: 1_u32, height: 1_u32, mip_levels: 0_u32, array_size: 1_u32, format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R8_UNORM, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: 1_u32, quality: 0_u32 }, usage: direct3d_11::enumerations::D3D11_USAGE_STAGING, bind_flags: 0_u32, cpu_access_flags: 131072_u32, misc_flags: 0_u32 }"),
    ("ID3D11Device::CreateTexture3D", "desc", "&direct3d_11::structures::Texture3DDesc { width: 2_u32, height: 1_u32, depth: 1_u32, mip_levels: 0_u32, format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R8_UNORM, usage: direct3d_11::enumerations::D3D11_USAGE_STAGING, bind_flags: 0_u32, cpu_access_flags: 131072_u32, misc_flags: 0_u32 }"),
];

/// Arguments the calls that make the drives' objects pass in place of the suite's (`SUITE_ARGUMENTS`).
///
/// A library makes no view of a description of known values, nor a render target view of a dynamic texture.
pub const MAKER_ARGUMENTS: &[(&str, &str, &str)] = &[
    // One level asked: of two the hostile implementation answers neither, and no device would be made.
    ("D3D11CreateDevice", "feature_levels", "&[direct3d_common::enumerations::D3D_FEATURE_LEVEL_11_0]"),
    ("D3D11CreateDeviceAndSwapChain", "feature_levels", "&[direct3d_common::enumerations::D3D_FEATURE_LEVEL_11_0]"),
    // The texture `SUITE_ARGUMENTS` describes, of default usage, bound for shader resources and render targets (0x8 | 0x20).
    ("ID3D11Device::CreateTexture2D", "desc", "&direct3d_11::structures::Texture2DDesc { width: 4_u32, height: 3_u32, mip_levels: 1_u32, array_size: 2_u32, format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R8G8B8A8_UNORM, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: 1_u32, quality: 0_u32 }, usage: direct3d_11::enumerations::D3D11_USAGE_DEFAULT, bind_flags: 40_u32, cpu_access_flags: 0_u32, misc_flags: 128_u32 }"),
    // A view of the whole of its first level (CreateRenderTargetView's and CreateDepthStencilView's pages: no description views
    // the resource's whole first level).
    ("ID3D11Device::CreateRenderTargetView", "desc", crate::rust_types::NONE_TEXT),
    ("ID3D11Device::CreateDepthStencilView", "desc", crate::rust_types::NONE_TEXT),
];

/// Arguments the conformance suite passes in place of its known values (method, argument, Rust expressions in the suite's names, one for each round of the call).
///
/// Each valid by the method's documented rules and the length rules of lengths.rs, every field or value not the type's
/// default where the glue lets another pass, so that the call reaches the implementation through both glues and every
/// value is compared. Initial and uploaded bytes are exactly the length the rule gives: the serving glue copies that
/// many, so a longer slice would differ by design.
pub const SUITE_ARGUMENTS: &[(&str, &str, &[&str])] = &[
    // D3D11CreateDevice's arguments as its page allows them, so that a library makes its device and immediate context and
    // the suite drives them: no adapter and the hardware driver, no software module, BGRA support (a flag every level
    // takes), 11_0 asked before 10_1, and the SDK version the header names.
    ("D3D11CreateDevice", "adapter", &[crate::rust_types::NONE_TEXT]),
    ("D3D11CreateDevice", "driver_type", &["direct3d_common::enumerations::D3D_DRIVER_TYPE_HARDWARE"]),
    ("D3D11CreateDevice", "software", &["component_object_model::structures::Hmodule::default()"]),
    ("D3D11CreateDevice", "flags", &["direct3d_11::enumerations::D3D11_CREATE_DEVICE_BGRA_SUPPORT"]),
    ("D3D11CreateDevice", "feature_levels", &["&[direct3d_common::enumerations::D3D_FEATURE_LEVEL_11_0, direct3d_common::enumerations::D3D_FEATURE_LEVEL_10_1]"]),
    ("D3D11CreateDevice", "sdk_version", &["direct3d_11::constants::D3D11_SDK_VERSION"]),
    // D3D11_BUFFER_DESC of a 12-byte structured buffer of three 4-byte elements for shader resource views the CPU writes
    // (D3D11_USAGE_DYNAMIC, BIND_SHADER_RESOURCE 0x8, CPU_ACCESS_WRITE 0x10000, MISC_BUFFER_STRUCTURED 0x40, stride 4:
    // CreateBuffer's page lets a structured buffer be no vertex or index buffer), and its 12 initial bytes.
    ("ID3D11Device::CreateBuffer", "desc", &["&direct3d_11::structures::BufferDesc { byte_width: 12_u32, usage: direct3d_11::enumerations::D3D11_USAGE_DYNAMIC, bind_flags: 8_u32, cpu_access_flags: 65536_u32, misc_flags: 64_u32, structure_byte_stride: 4_u32 }"]),
    ("ID3D11Device::CreateBuffer", "initial_data", &["Some(&direct3d_11::structures::SubresourceData { sys_mem: (1_u8..=12_u8).collect(), sys_mem_pitch: 13_u32, sys_mem_slice_pitch: 14_u32 })"]),
    // Each texture below is clamped to a level (D3D11_RESOURCE_MISC_RESOURCE_CLAMP, 0x80), a flag a dynamic texture may
    // carry; 0x800 is D3D11_RESOURCE_MISC_SHARED_NTHANDLE, which CreateTexture's page refuses without a kind of sharing.
    // Each is made in two rounds: dynamic, of one level (all a dynamic texture may have) and two slices, then of default usage, two
    // levels and one slice, so that no two numbers of a description, and no two of its initial data, are one in both.
    // 6 texels of R8G8B8A8_UNORM: a slice is one row of 24 bytes, and its second level one of 12.
    ("ID3D11Device::CreateTexture1D", "desc", &["&direct3d_11::structures::Texture1DDesc { width: 6_u32, mip_levels: 1_u32, array_size: 2_u32, format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R8G8B8A8_UNORM, usage: direct3d_11::enumerations::D3D11_USAGE_DYNAMIC, bind_flags: 8_u32, cpu_access_flags: 65536_u32, misc_flags: 128_u32 }", "&direct3d_11::structures::Texture1DDesc { width: 6_u32, mip_levels: 2_u32, array_size: 1_u32, format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R8G8B8A8_UNORM, usage: direct3d_11::enumerations::D3D11_USAGE_DEFAULT, bind_flags: 8_u32, cpu_access_flags: 0_u32, misc_flags: 128_u32 }"]),
    ("ID3D11Device::CreateTexture1D", "initial_data", &["&[direct3d_11::structures::SubresourceData { sys_mem: (1_u8..=24_u8).collect(), sys_mem_pitch: 24_u32, sys_mem_slice_pitch: 25_u32 }, direct3d_11::structures::SubresourceData { sys_mem: (25_u8..=48_u8).collect(), sys_mem_pitch: 24_u32, sys_mem_slice_pitch: 26_u32 }]", "&[direct3d_11::structures::SubresourceData { sys_mem: (1_u8..=24_u8).collect(), sys_mem_pitch: 24_u32, sys_mem_slice_pitch: 25_u32 }, direct3d_11::structures::SubresourceData { sys_mem: (25_u8..=36_u8).collect(), sys_mem_pitch: 12_u32, sys_mem_slice_pitch: 26_u32 }]"]),
    // Every number of a description here is its own, so that one field read for another is seen.
    // 4 x 3 texels of R8G8B8A8_UNORM at a row pitch of 16: three rows, 48 bytes; the second level is one row of 2 texels, 8 bytes. One
    // sample, of quality 0: a single sample has that quality alone (DXGI_SAMPLE_DESC's page).
    ("ID3D11Device::CreateTexture2D", "desc", &["&direct3d_11::structures::Texture2DDesc { width: 4_u32, height: 3_u32, mip_levels: 1_u32, array_size: 2_u32, format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R8G8B8A8_UNORM, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: 1_u32, quality: 0_u32 }, usage: direct3d_11::enumerations::D3D11_USAGE_DYNAMIC, bind_flags: 8_u32, cpu_access_flags: 65536_u32, misc_flags: 128_u32 }", "&direct3d_11::structures::Texture2DDesc { width: 4_u32, height: 3_u32, mip_levels: 2_u32, array_size: 1_u32, format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R8G8B8A8_UNORM, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: 1_u32, quality: 0_u32 }, usage: direct3d_11::enumerations::D3D11_USAGE_DEFAULT, bind_flags: 8_u32, cpu_access_flags: 0_u32, misc_flags: 128_u32 }"]),
    ("ID3D11Device::CreateTexture2D", "initial_data", &["&[direct3d_11::structures::SubresourceData { sys_mem: (1_u8..=48_u8).collect(), sys_mem_pitch: 16_u32, sys_mem_slice_pitch: 49_u32 }, direct3d_11::structures::SubresourceData { sys_mem: (49_u8..=96_u8).collect(), sys_mem_pitch: 16_u32, sys_mem_slice_pitch: 50_u32 }]", "&[direct3d_11::structures::SubresourceData { sys_mem: (1_u8..=48_u8).collect(), sys_mem_pitch: 16_u32, sys_mem_slice_pitch: 49_u32 }, direct3d_11::structures::SubresourceData { sys_mem: (49_u8..=56_u8).collect(), sys_mem_pitch: 12_u32, sys_mem_slice_pitch: 50_u32 }]"]),
    // 4 x 3 x 2 texels of R8G8B8A8_UNORM at a row pitch of 16 and a slice pitch of 48: 96 bytes; the second level is 2 texels, 8 bytes.
    ("ID3D11Device::CreateTexture3D", "desc", &["&direct3d_11::structures::Texture3DDesc { width: 4_u32, height: 3_u32, depth: 2_u32, mip_levels: 1_u32, format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R8G8B8A8_UNORM, usage: direct3d_11::enumerations::D3D11_USAGE_DYNAMIC, bind_flags: 8_u32, cpu_access_flags: 65536_u32, misc_flags: 128_u32 }", "&direct3d_11::structures::Texture3DDesc { width: 4_u32, height: 3_u32, depth: 2_u32, mip_levels: 2_u32, format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R8G8B8A8_UNORM, usage: direct3d_11::enumerations::D3D11_USAGE_DEFAULT, bind_flags: 8_u32, cpu_access_flags: 0_u32, misc_flags: 128_u32 }"]),
    ("ID3D11Device::CreateTexture3D", "initial_data", &["&[direct3d_11::structures::SubresourceData { sys_mem: (1_u8..=96_u8).collect(), sys_mem_pitch: 16_u32, sys_mem_slice_pitch: 48_u32 }]", "&[direct3d_11::structures::SubresourceData { sys_mem: (1_u8..=96_u8).collect(), sys_mem_pitch: 16_u32, sys_mem_slice_pitch: 48_u32 }, direct3d_11::structures::SubresourceData { sys_mem: (97_u8..=104_u8).collect(), sys_mem_pitch: 12_u32, sys_mem_slice_pitch: 13_u32 }]"]),
    // The views' resources: the 2D texture held, and one of D24_UNORM_S8_UINT the device makes in the same call (5 x 3 texels,
    // one level, two slices, of default usage, bound for depth stencil (0x40) alone; each number its own), or the texture
    // held where the device makes none. With no texture, no call (each closure's own nothing).
    ("ID3D11Device::CreateRenderTargetView", "resource", &["match o.k36.as_ref() { Some(texture) => direct3d_11::ResourceRef::Texture2D(texture), None => return Default::default() }"]),
    ("ID3D11Device::CreateDepthStencilView", "resource", &["match direct3d_11::Device::create_texture_2d(this, &direct3d_11::structures::Texture2DDesc { width: 5_u32, height: 3_u32, mip_levels: 1_u32, array_size: 2_u32, format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_D24_UNORM_S8_UINT, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: 1_u32, quality: 0_u32 }, usage: direct3d_11::enumerations::D3D11_USAGE_DEFAULT, bind_flags: 64_u32, cpu_access_flags: 0_u32, misc_flags: 0_u32 }, &[]).ok().as_ref().or(o.k36.as_ref()) { Some(texture) => direct3d_11::ResourceRef::Texture2D(texture), None => return Default::default() }"]),
    // The 2D texture's second subresource (its second slice), so that a subresource passed as 0 is seen, and the box of
    // its texel (2, 1): one texel of R8G8B8A8_UNORM, 4 bytes, uploaded; then its first, and three texels of its last row.
    ("ID3D11DeviceContext::UpdateSubresource", "dst_resource", &["match o.k36.as_ref() { Some(texture) => direct3d_11::ResourceRef::Texture2D(texture), None => return false }"]),
    ("ID3D11DeviceContext::UpdateSubresource", "dst_subresource", &["1_u32", "0_u32"]),
    ("ID3D11DeviceContext::UpdateSubresource", "dst_box", &["Some(&direct3d_11::structures::Box { left: 2_u32, top: 1_u32, front: 0_u32, right: 3_u32, bottom: 2_u32, back: 1_u32 })", "Some(&direct3d_11::structures::Box { left: 1_u32, top: 2_u32, front: 0_u32, right: 4_u32, bottom: 3_u32, back: 1_u32 })"]),
    ("ID3D11DeviceContext::UpdateSubresource", "src_data", &["&[9_u8, 8_u8, 7_u8, 6_u8]", "&[21_u8, 22_u8, 23_u8, 24_u8, 25_u8, 26_u8, 27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8]"]),
    ("ID3D11DeviceContext::UpdateSubresource", "src_row_pitch", &["12_u32"]),
    ("ID3D11DeviceContext::UpdateSubresource", "src_depth_pitch", &["13_u32"]),
    ("ID3D11DeviceContext1::UpdateSubresource1", "dst_resource", &["match o.k36.as_ref() { Some(texture) => direct3d_11::ResourceRef::Texture2D(texture), None => return false }"]),
    ("ID3D11DeviceContext1::UpdateSubresource1", "dst_subresource", &["1_u32", "0_u32"]),
    ("ID3D11DeviceContext1::UpdateSubresource1", "dst_box", &["Some(&direct3d_11::structures::Box { left: 2_u32, top: 1_u32, front: 0_u32, right: 3_u32, bottom: 2_u32, back: 1_u32 })", "Some(&direct3d_11::structures::Box { left: 1_u32, top: 2_u32, front: 0_u32, right: 4_u32, bottom: 3_u32, back: 1_u32 })"]),
    ("ID3D11DeviceContext1::UpdateSubresource1", "src_data", &["&[9_u8, 8_u8, 7_u8, 6_u8]", "&[21_u8, 22_u8, 23_u8, 24_u8, 25_u8, 26_u8, 27_u8, 28_u8, 29_u8, 30_u8, 31_u8, 32_u8]"]),
    // D3D11_COPY_DISCARD (0x2).
    ("ID3D11DeviceContext1::UpdateSubresource1", "copy_flags", &["2_u32"]),
    ("ID3D11DeviceContext1::UpdateSubresource1", "src_row_pitch", &["12_u32"]),
    ("ID3D11DeviceContext1::UpdateSubresource1", "src_depth_pitch", &["13_u32"]),
    // DXGI_SWAP_CHAIN_DESC within its documented ranges (checked_swap_chain): six 64 x 48 buffers of R8G8B8A8_UNORM at 24 Hz, for render
    // target output (DXGI_USAGE_RENDER_TARGET_OUTPUT, 0x20), allowed to switch mode (DXGI_SWAP_CHAIN_FLAG_ALLOW_MODE_SWITCH, 0x2). In a
    // window, stretched (DXGI_MODE_SCALING_STRETCHED, 2), of one sample, flipped and discarded (DXGI_SWAP_EFFECT_FLIP_DISCARD, 4); then on
    // the whole output, centered (1), of two samples, in sequence (DXGI_SWAP_EFFECT_SEQUENTIAL, 1). No two of its numbers, nor one and the
    // driver's or the device's flags, are one in both rounds.
    ("D3D11CreateDeviceAndSwapChain", "swap_chain_desc", &["Some(&directx_graphics_infrastructure::structures::SwapChainDesc { buffer_desc: directx_graphics_infrastructure::structures::ModeDesc { width: 64_u32, height: 48_u32, refresh_rate: directx_graphics_infrastructure::structures::Rational { numerator: 120_u32, denominator: 5_u32 }, format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R8G8B8A8_UNORM, scanline_ordering: directx_graphics_infrastructure::enumerations::ModeScanlineOrder(3), scaling: directx_graphics_infrastructure::enumerations::ModeScaling(2) }, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: 1_u32, quality: 9_u32 }, buffer_usage: directx_graphics_infrastructure::enumerations::Usage(32), buffer_count: 6_u32, output_window: component_object_model::structures::Hwnd(29), windowed: true, swap_effect: directx_graphics_infrastructure::enumerations::SwapEffect(4), flags: 2_u32 })", "Some(&directx_graphics_infrastructure::structures::SwapChainDesc { buffer_desc: directx_graphics_infrastructure::structures::ModeDesc { width: 64_u32, height: 48_u32, refresh_rate: directx_graphics_infrastructure::structures::Rational { numerator: 120_u32, denominator: 5_u32 }, format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R8G8B8A8_UNORM, scanline_ordering: directx_graphics_infrastructure::enumerations::ModeScanlineOrder(3), scaling: directx_graphics_infrastructure::enumerations::ModeScaling(1) }, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: 2_u32, quality: 9_u32 }, buffer_usage: directx_graphics_infrastructure::enumerations::Usage(32), buffer_count: 6_u32, output_window: component_object_model::structures::Hwnd(29), windowed: false, swap_effect: directx_graphics_infrastructure::enumerations::SwapEffect(1), flags: 2_u32 })"]),
    ("D3D11CreateDeviceAndSwapChain", "sdk_version", &["direct3d_11::constants::D3D11_SDK_VERSION"]),
    // A feature value past DXGI_FEATURE_PRESENT_ALLOW_TEARING (0, the only one declared), which the glue passes on (no
    // row judges it): what reaches the implementation is then the value given.
    ("IDXGIFactory5::CheckFeatureSupport", "feature", &["directx_graphics_infrastructure::enumerations::Feature(1)"]),
    // The same of the video device's: D3D11_FEATURE_VIDEO_DECODER_HISTOGRAM and D3D11_CRYPTO_SESSION_KEY_EXCHANGE_FLAG_NONE are 0,
    // the only ones declared.
    ("ID3D11VideoDevice2::CheckFeatureSupport", "feature", &["direct3d_11::enumerations::FeatureVideo(1)"]),
    ("ID3D11VideoDevice2::NegotiateCryptoSessionKeyExchangeMT", "flags", &["direct3d_11::enumerations::CryptoSessionKeyExchangeFlags(1)"]),
    // The swap chain's second buffer: within the two its description made.
    ("IDXGISwapChain::GetBuffer", "buffer", &["1_u32"]),
    // A break is never turned on (its row refuses TRUE), an exception never raised (its row refuses any flag): the one
    // value each row passes.
    ("IDXGIInfoQueue::SetBreakOnCategory", "b_enable", &["false"]),
    ("IDXGIInfoQueue::SetBreakOnSeverity", "b_enable", &["false"]),
    ("IDXGIInfoQueue::SetBreakOnID", "b_enable", &["false"]),
    ("ID3D11InfoQueue::SetBreakOnCategory", "b_enable", &["false"]),
    ("ID3D11InfoQueue::SetBreakOnSeverity", "b_enable", &["false"]),
    ("ID3D11InfoQueue::SetBreakOnID", "b_enable", &["false"]),
    ("ID3D11Device::SetExceptionMode", "raise_flags", &["0_u32"]),
    // Bit 1, which the row passes (it clears only D3D11_1_CREATE_DEVICE_CONTEXT_STATE_SINGLETHREADED, bit 0): what
    // reaches the implementation is then the bit given.
    ("ID3D11Device1::CreateDeviceContextState", "flags", &["2_u32"]),
    ("ID3D11Device1::CreateDeviceContextState", "sdk_version", &["direct3d_11::constants::D3D11_SDK_VERSION"]),
    // Vertex input slot 1 of 32, one buffer.
    ("ID3D11DeviceContext::IASetVertexBuffers", "start_slot", &["1_u32"]),
    // Unordered access views from slot 5 of 8, past the render targets.
    ("ID3D11DeviceContext::OMSetRenderTargetsAndUnorderedAccessViews", "uav_start_slot", &["5_u32"]),
    // The 2D texture's second subresource, read and written (D3D11_MAP_READ_WRITE, 3) without waiting (D3D11_MAP_FLAG_DO_NOT_WAIT,
    // 0x100000), then that subresource unmapped.
    ("ID3D11DeviceContext::Map", "resource", &["match o.k36.as_ref() { Some(texture) => direct3d_11::ResourceRef::Texture2D(texture), None => return false }"]),
    ("ID3D11DeviceContext::Map", "subresource", &["1_u32"]),
    ("ID3D11DeviceContext::Map", "map_type", &["direct3d_11::enumerations::D3D11_MAP_READ_WRITE"]),
    ("ID3D11DeviceContext::Map", "map_flags", &["1048576_u32"]),
    ("ID3D11DeviceContext::Unmap", "resource", &["match o.k36.as_ref() { Some(texture) => direct3d_11::ResourceRef::Texture2D(texture), None => return false }"]),
    ("ID3D11DeviceContext::Unmap", "subresource", &["1_u32"]),
];

/// The description of the heap the conformance suite and the hostile driver make of each descriptor heap type.
///
/// `{}` is the type, as its enumeration's constant. It holds eight descriptors, so that each a call names has an index of its
/// own from 1, none the first; is not shader visible; and has node mask 1, a value other than zero, so that a glue zeroing
/// it is seen.
pub const SUITE_HEAP: &str = "&direct3d_12::structures::DescriptorHeapDesc { type_: {}, num_descriptors: 8_u32, flags: direct3d_12::enumerations::DescriptorHeapFlags(0), node_mask: 1_u32 }";

/// The arguments with which the conformance suite and the hostile driver make the buffer whose addresses they pass.
///
/// They stand between the device and the clear value of the GPU address line's making method (CreateCommittedResource):
/// an upload heap (D3D12_HEAP_TYPE_UPLOAD, 2) of node 1, no heap flags, a buffer (D3D12_RESOURCE_DIMENSION_BUFFER) of
/// `{}` bytes laid out by rows (D3D12_TEXTURE_LAYOUT_ROW_MAJOR, as d3d12.h requires of a buffer), one
/// sample, readable (D3D12_RESOURCE_STATE_GENERIC_READ, an upload heap's state).
pub const SUITE_BUFFER: &str = "&direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_UPLOAD, cpu_page_property: direct3d_12::enumerations::CpuPageProperty(0), memory_pool_preference: direct3d_12::enumerations::MemoryPool(0), creation_node_mask: 1_u32, visible_node_mask: 1_u32 }, direct3d_12::enumerations::HeapFlags(0), &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: 0_u64, width: {}_u64, height: 1_u32, depth_or_array_size: 1_u16, mip_levels: 1_u16, format: directx_graphics_infrastructure::enumerations::Format(0), sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: 1_u32, quality: 0_u32 }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::ResourceFlags(0) }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_GENERIC_READ";

/// The width of the buffers of the hostile driver, whose fuzz passes addresses up to past their end.
pub const DRIVER_BUFFER_WIDTH: u64 = 256;

/// The width of the suite's buffers: past every address and size its calls pass, those of a list at a limit too.
pub const SUITE_BUFFER_WIDTH: u64 = 1 << 20;

/// The same, shader visible, for the GPU descriptors the line's methods take (`DescriptorOf`'s `gpu`).
pub const SUITE_VISIBLE_HEAP: &str = "&direct3d_12::structures::DescriptorHeapDesc { type_: {}, num_descriptors: 8_u32, flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE, node_mask: 1_u32 }";

/// The calls the calling glue makes of its own during a method, which the implementation receives only through it.
///
/// A row is the method, the line the recorder logs and the reason. The line is taken out before the conformance suite
/// compares what the implementation received, and nothing else of the method's is.
pub const SUITE_EXTRA_CALLS: &[(&str, &str, &str)] = &[
    ("D3D11CreateDevice", "ID3D11Multithread::SetMultithreadProtected(b_mt_protect=true)", "the calling glue turns on the device's multithread protection before handing the device out"),
    ("D3D11CreateDeviceAndSwapChain", "ID3D11Multithread::SetMultithreadProtected(b_mt_protect=true)", "the calling glue turns on the device's multithread protection before handing the device out"),
];

#[cfg(test)]
mod shape_tests {
    use super::Shape;

    /// Checks that a shape is named by its interface's name (`ID3D11Texture2D`), and its rule as lengths.rs names it (`type_of_texture_2d`).
    #[test]
    fn a_shape_is_named_as_its_interface() {
        assert_eq!([Shape::Buffer, Shape::Texture1D, Shape::Texture2D, Shape::Texture3D].map(|shape| [shape.kind(), shape.suffix()]), [["Buffer", "buffer"], ["Texture1D", "texture_1d"], ["Texture2D", "texture_2d"], ["Texture3D", "texture_3d"]]);
    }
}

#[cfg(test)]
mod sets {
    use super::{names, writes_glue};

    #[test]
    fn only_the_glue_sets_write_glue() {
        let written: Vec<(&str, bool)> = names().into_iter().map(|name| (name, writes_glue(name))).collect();
        assert_eq!(written, [("direct3d-11", false), ("direct3d-11-glue", true), ("direct3d-12", false), ("direct3d-glue", true)]);
        assert!(!writes_glue("made-up"));
    }
}
