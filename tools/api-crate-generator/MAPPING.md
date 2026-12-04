# The mapping rule

Written by tools/api-crate-generator from src/mapping.rs; do not edit. Uses: how many parameters, fields
and returns of the set it was written for each row maps.

| Row | C form -> Rust form | Uses |
|---|---|---|
| Scalar | integer or float by value -> the same Rust primitive | 1728 |
| Bool | BOOL -> bool (any nonzero is true) | 281 |
| Enumeration | C enum or flags -> a newtype over its integer, its values as constants | 531 |
| Handle | handle typedef (HWND, HMODULE, HANDLE, ...) -> a newtype over usize | 61 |
| Guid | GUID, REFGUID, REFIID -> Guid, &Guid | 206 |
| StructureByValue | struct by value -> the struct | 566 |
| StructureIn | const struct pointer (_In_, _In_opt_) -> &T, Option<&T> | 120 |
| StructureInOut | struct pointer _Inout_ -> &mut T | 0 |
| ValueOut | _Out_ pointer to a value -> the value, returned | 204 |
| ObjectIn | interface pointer in -> &the object kind's associated type (Option for _opt_) | 160 |
| BaseObjectIn | pointer to an interface several kinds derive from -> <Interface>Ref enum of those kinds | 41 |
| UnknownIn | IUnknown pointer in -> UnknownRef enum: the API's kinds, or a Foreign (any other COM object) | 22 |
| ObjectOut | _COM_Outptr_ -> the owned object kind, returned; an _Out_ of an object not made -> Option | 99 |
| BaseObjectOut | out pointer to a base interface -> <Interface>Object enum of the kinds, returned | 2 |
| InterfaceById | REFIID riid + void** ppv -> &Guid in, the API's Object enum returned | 32 |
| ArrayIn | _In_reads_(n) array + its count -> &[T], the count dropped | 89 |
| ArrayFixedIn | array of a fixed count -> &[T; N] | 6 |
| ArrayOut | _Out_writes_(n) array, n given in -> n kept, Vec<T> returned | 52 |
| ArrayOutCounted | _Out_writes_ array whose count is an _Inout_ pointer -> Vec<T> returned, count dropped | 11 |
| BytesIn | const void* + byte count -> &[u8], copied once by the serving glue | 22 |
| BytesOut | void* _Out_writes_bytes_(n) -> &mut impl VolatileBytesMut, n dropped (its len) | 21 |
| BytesOutCounted | void* out + _Inout_ size -> Option<&mut impl VolatileBytesMut>, the size returned | 9 |
| StringIn | PCSTR in -> &CStr | 11 |
| WideStringIn | PCWSTR in -> &[u16] (no terminator) | 7 |
| CountDropped | a count another parameter's or field's annotation names, or a length a bytes field's exception line names -> dropped (the slice's or the Vec's len) | 152 |
| StatusResult | HRESULT return -> Result<outs, HResult> | 352 |
| FixedArrayField | fixed array field -> [T; N] | 60 |
| BytesField | void pointer field -> Vec<u8>, its length the field an exception line names, dropped; at most 1 << 24 bytes in either glue | 19 |
| ArrayField | pointer field (one level) whose NativeArrayInfo names a count field -> Vec<T>, the count dropped where it counts that field alone; at most 1 << 16 elements in either glue | 12 |
| StringField | PCSTR field -> CString; Option<CString> where an exception line says null is documented (a gap) | 51 |
| ObjectField | interface pointer field -> Option<&'a object kind>, borrowed as an object passed in is, the struct generic over the lifetime and the API | 26 |
| UnionField | C union -> a struct of every member, each read from the same bytes | 39 |
| SelectedUnion | C union whose member a field of its structure picks (an exception line names that field and each value's member) -> an enum of the members, one variant each, the picking field dropped; any other value of it refused by the serving glue | 1 |
| LargeInteger | LARGE_INTEGER -> i64 | 0 |
| Descriptor | CPU or GPU descriptor handle (D3D12_CPU_DESCRIPTOR_HANDLE, D3D12_GPU_DESCRIPTOR_HANDLE) -> Descriptor { heap, index }: a heap the call holds and an index into it (a GPU one: shader visible); a list of them -> &[Descriptor], its count and range flag dropped (the descriptor line of src/api.rs) | 6 |
| GpuAddress | GPU virtual address (D3D12_GPU_VIRTUAL_ADDRESS, a UINT64 the metadata does not name) -> GpuAddress { resource, offset }: a buffer the call holds and an offset into it; a structure holding them is generic over its addresses, Option where a size of zero leaves them unused (the GPU address line of src/api.rs) | 7 |
| ExceptionLine | a form the metadata alone does not describe -> as its exception line in src/api.rs says | 16 |
| Unmapped | no row: written as &mut impl VolatileBytesMut (caller bytes) or Vec<u8>, and listed | 107 |
