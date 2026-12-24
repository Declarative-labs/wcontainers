//! The mapping rule: each C form of the metadata and the one safe Rust form it becomes (MAPPING.md, row by row).
//!
//! The generator counts every use of each row and lists every parameter or field no row maps.

/// The statement of [`Row::Scalar`] in MAPPING.md.
const SCALAR_STATEMENT: &str = "integer or float by value -> the same Rust primitive";
/// The statement of [`Row::Bool`] in MAPPING.md.
const BOOL_STATEMENT: &str = "BOOL -> bool (any nonzero is true)";
/// The statement of [`Row::Enumeration`] in MAPPING.md.
const ENUMERATION_STATEMENT: &str = "C enum or flags -> a newtype over its integer, its values as constants";
/// The statement of [`Row::Handle`] in MAPPING.md.
const HANDLE_STATEMENT: &str = "handle typedef (HWND, HMODULE, HANDLE, ...) -> a newtype over usize";
/// The statement of [`Row::Guid`] in MAPPING.md.
const GUID_STATEMENT: &str = "GUID, REFGUID, REFIID -> Guid, &Guid";
/// The statement of [`Row::StructureByValue`] in MAPPING.md.
const STRUCTURE_BY_VALUE_STATEMENT: &str = "struct by value -> the struct";
/// The statement of [`Row::StructureIn`] in MAPPING.md.
const STRUCTURE_IN_STATEMENT: &str = "const struct pointer (_In_, _In_opt_) -> &T, Option<&T>";
/// The statement of [`Row::StructureInOut`] in MAPPING.md.
const STRUCTURE_IN_OUT_STATEMENT: &str = "struct pointer _Inout_ -> &mut T";
/// The statement of [`Row::ValueOut`] in MAPPING.md.
const VALUE_OUT_STATEMENT: &str = "_Out_ pointer to a value -> the value, returned";
/// The statement of [`Row::ObjectIn`] in MAPPING.md.
const OBJECT_IN_STATEMENT: &str = "interface pointer in -> &the object kind's associated type (Option for _opt_)";
/// The statement of [`Row::BaseObjectIn`] in MAPPING.md.
const BASE_OBJECT_IN_STATEMENT: &str = "pointer to an interface several kinds derive from -> <Interface>Ref enum of those kinds";
/// The statement of [`Row::UnknownIn`] in MAPPING.md.
const UNKNOWN_IN_STATEMENT: &str = "IUnknown pointer in -> UnknownRef enum: the API's kinds, or a Foreign (any other COM object)";
/// The statement of [`Row::ObjectOut`] in MAPPING.md.
const OBJECT_OUT_STATEMENT: &str = "_COM_Outptr_ -> the owned object kind, returned; an _Out_ of an object not made -> Option";
/// The statement of [`Row::BaseObjectOut`] in MAPPING.md.
const BASE_OBJECT_OUT_STATEMENT: &str = "out pointer to a base interface -> <Interface>Object enum of the kinds, returned";
/// The statement of [`Row::InterfaceById`] in MAPPING.md.
const INTERFACE_BY_ID_STATEMENT: &str = "REFIID riid + void** ppv -> &Guid in, the API's Object enum returned";
/// The statement of [`Row::ArrayIn`] in MAPPING.md.
const ARRAY_IN_STATEMENT: &str = "_In_reads_(n) array + its count -> &[T], the count dropped";
/// The statement of [`Row::ArrayFixedIn`] in MAPPING.md.
const ARRAY_FIXED_IN_STATEMENT: &str = "array of a fixed count -> &[T; N]";
/// The statement of [`Row::ArrayOut`] in MAPPING.md.
const ARRAY_OUT_STATEMENT: &str = "_Out_writes_(n) array, n given in -> n kept, Vec<T> returned";
/// The statement of [`Row::ArrayOutCounted`] in MAPPING.md.
const ARRAY_OUT_COUNTED_STATEMENT: &str = "_Out_writes_ array whose count is an _Inout_ pointer -> Vec<T> returned, count dropped";
/// The statement of [`Row::BytesIn`] in MAPPING.md.
const BYTES_IN_STATEMENT: &str = "const void* + byte count -> &[u8], copied once by the serving glue";
/// The statement of [`Row::BytesOut`] in MAPPING.md.
const BYTES_OUT_STATEMENT: &str = "void* _Out_writes_bytes_(n) -> &mut impl VolatileBytesMut, n dropped (its len)";
/// The statement of [`Row::BytesOutCounted`] in MAPPING.md.
const BYTES_OUT_COUNTED_STATEMENT: &str = "void* out + _Inout_ size -> Option<&mut impl VolatileBytesMut>, the size returned";
/// The statement of [`Row::StringIn`] in MAPPING.md.
const STRING_IN_STATEMENT: &str = "PCSTR in -> &CStr";
/// The statement of [`Row::WideStringIn`] in MAPPING.md.
const WIDE_STRING_IN_STATEMENT: &str = "PCWSTR in -> &[u16] (no terminator)";
/// The statement of [`Row::CountDropped`] in MAPPING.md.
const COUNT_DROPPED_STATEMENT: &str = "a count another parameter's or field's annotation names, or a length a bytes field's exception line names -> dropped (the slice's or the Vec's len)";
/// The statement of [`Row::StatusResult`] in MAPPING.md.
const STATUS_RESULT_STATEMENT: &str = "HRESULT return -> Result<outs, HResult>";
/// The statement of [`Row::FixedArrayField`] in MAPPING.md.
const FIXED_ARRAY_FIELD_STATEMENT: &str = "fixed array field -> [T; N]";
/// The statement of [`Row::BytesField`] in MAPPING.md.
const BYTES_FIELD_STATEMENT: &str = "void pointer field -> Vec<u8>, its length the field an exception line names, dropped; at most 1 << 24 bytes in either glue";
/// The statement of [`Row::ArrayField`] in MAPPING.md.
const ARRAY_FIELD_STATEMENT: &str = "pointer field (one level) whose NativeArrayInfo names a count field -> Vec<T>, the count dropped where it counts that field alone; at most 1 << 16 elements in either glue";
/// The statement of [`Row::StringField`] in MAPPING.md.
const STRING_FIELD_STATEMENT: &str = "PCSTR field -> CString; Option<CString> where an exception line says null is documented (a gap)";
/// The statement of [`Row::ObjectField`] in MAPPING.md.
const OBJECT_FIELD_STATEMENT: &str = "interface pointer field -> Option<&'a object kind>, borrowed as an object passed in is, the struct generic over the lifetime and the API";
/// The statement of [`Row::UnionField`] in MAPPING.md.
const UNION_FIELD_STATEMENT: &str = "C union -> a struct of every member, each read from the same bytes";
/// The statement of [`Row::SelectedUnion`] in MAPPING.md.
const SELECTED_UNION_STATEMENT: &str = "C union whose member a field of its structure picks (an exception line names that field and each value's member) -> an enum of the members, one variant each, the picking field dropped; any other value of it refused by the serving glue";
/// The statement of [`Row::Descriptor`] in MAPPING.md.
const DESCRIPTOR_STATEMENT: &str = "CPU or GPU descriptor handle (D3D12_CPU_DESCRIPTOR_HANDLE, D3D12_GPU_DESCRIPTOR_HANDLE) -> Descriptor { heap, index }: a heap the call holds and an index into it (a GPU one: shader visible); a list of them -> &[Descriptor], its count and range flag dropped (the descriptor line of src/api.rs)";
/// The statement of [`Row::GpuAddress`] in MAPPING.md.
const GPU_ADDRESS_STATEMENT: &str = "GPU virtual address (D3D12_GPU_VIRTUAL_ADDRESS, a UINT64 the metadata does not name) -> GpuAddress { resource, offset }: a buffer the call holds and an offset into it; a structure holding them is generic over its addresses, Option where a size of zero leaves them unused (the GPU address line of src/api.rs)";
/// The statement of [`Row::ExceptionLine`] in MAPPING.md.
const EXCEPTION_LINE_STATEMENT: &str = "a form the metadata alone does not describe -> as its exception line in src/api.rs says";
/// The statement of [`Row::Unmapped`] in MAPPING.md.
const UNMAPPED_STATEMENT: &str = "no row: written as &mut impl VolatileBytesMut (caller bytes) or Vec<u8>, and listed";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Row {
    Scalar,
    Bool,
    Enumeration,
    Handle,
    Guid,
    StructureByValue,
    StructureIn,
    StructureInOut,
    ValueOut,
    ObjectIn,
    BaseObjectIn,
    UnknownIn,
    ObjectOut,
    BaseObjectOut,
    InterfaceById,
    ArrayIn,
    ArrayFixedIn,
    ArrayOut,
    ArrayOutCounted,
    BytesIn,
    BytesOut,
    BytesOutCounted,
    StringIn,
    WideStringIn,
    CountDropped,
    StatusResult,
    FixedArrayField,
    BytesField,
    ArrayField,
    StringField,
    ObjectField,
    UnionField,
    SelectedUnion,
    Descriptor,
    GpuAddress,
    ExceptionLine,
    Unmapped,
}

impl Row {
    /// Every row, in the order MAPPING.md lists them, which is the order of the enum.
    pub const ALL: &[Row] = &[
        Row::Scalar,
        Row::Bool,
        Row::Enumeration,
        Row::Handle,
        Row::Guid,
        Row::StructureByValue,
        Row::StructureIn,
        Row::StructureInOut,
        Row::ValueOut,
        Row::ObjectIn,
        Row::BaseObjectIn,
        Row::UnknownIn,
        Row::ObjectOut,
        Row::BaseObjectOut,
        Row::InterfaceById,
        Row::ArrayIn,
        Row::ArrayFixedIn,
        Row::ArrayOut,
        Row::ArrayOutCounted,
        Row::BytesIn,
        Row::BytesOut,
        Row::BytesOutCounted,
        Row::StringIn,
        Row::WideStringIn,
        Row::CountDropped,
        Row::StatusResult,
        Row::FixedArrayField,
        Row::BytesField,
        Row::ArrayField,
        Row::StringField,
        Row::ObjectField,
        Row::UnionField,
        Row::SelectedUnion,
        Row::Descriptor,
        Row::GpuAddress,
        Row::ExceptionLine,
        Row::Unmapped,
    ];

    /// Returns the C form and the Rust form, as MAPPING.md states the row.
    pub fn statement(self) -> &'static str {
        match self {
            Row::Scalar => SCALAR_STATEMENT,
            Row::Bool => BOOL_STATEMENT,
            Row::Enumeration => ENUMERATION_STATEMENT,
            Row::Handle => HANDLE_STATEMENT,
            Row::Guid => GUID_STATEMENT,
            Row::StructureByValue => STRUCTURE_BY_VALUE_STATEMENT,
            Row::StructureIn => STRUCTURE_IN_STATEMENT,
            Row::StructureInOut => STRUCTURE_IN_OUT_STATEMENT,
            Row::ValueOut => VALUE_OUT_STATEMENT,
            Row::ObjectIn => OBJECT_IN_STATEMENT,
            Row::BaseObjectIn => BASE_OBJECT_IN_STATEMENT,
            Row::UnknownIn => UNKNOWN_IN_STATEMENT,
            Row::ObjectOut => OBJECT_OUT_STATEMENT,
            Row::BaseObjectOut => BASE_OBJECT_OUT_STATEMENT,
            Row::InterfaceById => INTERFACE_BY_ID_STATEMENT,
            Row::ArrayIn => ARRAY_IN_STATEMENT,
            Row::ArrayFixedIn => ARRAY_FIXED_IN_STATEMENT,
            Row::ArrayOut => ARRAY_OUT_STATEMENT,
            Row::ArrayOutCounted => ARRAY_OUT_COUNTED_STATEMENT,
            Row::BytesIn => BYTES_IN_STATEMENT,
            Row::BytesOut => BYTES_OUT_STATEMENT,
            Row::BytesOutCounted => BYTES_OUT_COUNTED_STATEMENT,
            Row::StringIn => STRING_IN_STATEMENT,
            Row::WideStringIn => WIDE_STRING_IN_STATEMENT,
            Row::CountDropped => COUNT_DROPPED_STATEMENT,
            Row::StatusResult => STATUS_RESULT_STATEMENT,
            Row::FixedArrayField => FIXED_ARRAY_FIELD_STATEMENT,
            Row::BytesField => BYTES_FIELD_STATEMENT,
            Row::ArrayField => ARRAY_FIELD_STATEMENT,
            Row::StringField => STRING_FIELD_STATEMENT,
            Row::ObjectField => OBJECT_FIELD_STATEMENT,
            Row::UnionField => UNION_FIELD_STATEMENT,
            Row::SelectedUnion => SELECTED_UNION_STATEMENT,
            Row::Descriptor => DESCRIPTOR_STATEMENT,
            Row::GpuAddress => GPU_ADDRESS_STATEMENT,
            Row::ExceptionLine => EXCEPTION_LINE_STATEMENT,
            Row::Unmapped => UNMAPPED_STATEMENT,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Row;

    /// Checks that the list of every row holds each row once, in the order of the enum, through its last.
    #[test]
    fn every_row_is_listed_once_in_order() {
        assert!(Row::ALL.iter().enumerate().all(|(at, row)| *row as usize == at));
        assert_eq!(Row::ALL.last(), Some(&Row::Unmapped));
        // Each states a form of its own.
        let stated: std::collections::BTreeSet<&str> = Row::ALL.iter().map(|row| row.statement()).collect();
        assert_eq!(stated.len(), Row::ALL.len());
        assert_eq!(Row::Guid.statement(), "GUID, REFGUID, REFIID -> Guid, &Guid");
    }
}
