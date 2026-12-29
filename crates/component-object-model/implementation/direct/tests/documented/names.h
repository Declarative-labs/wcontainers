/* Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
 *
 * The documented names of what both glues of component-object-model take from the generator's table (src/glue_between.rs). */
#ifndef NAMES_COMPONENT_OBJECT_MODEL
#define NAMES_COMPONENT_OBJECT_MODEL

#define INTERFACES_COMPONENT_OBJECT_MODEL(row) \

#define METHODS_COMPONENT_OBJECT_MODEL(row) \

#define EXPORTS_COMPONENT_OBJECT_MODEL(row) \

#define STRUCTURES_COMPONENT_OBJECT_MODEL(size, field) \

#define FIELDS_COMPONENT_OBJECT_MODEL(row) \
    row(GUID, Data1, uint32_t) row(GUID, Data2, uint16_t) row(GUID, Data3, uint16_t) row(GUID, Data4, uint8_t [8]) row(LUID, LowPart, uint32_t) \
    row(LUID, HighPart, int32_t) row(RECT, left, int32_t) row(RECT, top, int32_t) row(RECT, right, int32_t) row(RECT, bottom, int32_t) \
    row(SIZE, cx, int32_t) row(SIZE, cy, int32_t) row(SECURITY_ATTRIBUTES, nLength, uint32_t) row(SECURITY_ATTRIBUTES, lpSecurityDescriptor, void *) \
    row(SECURITY_ATTRIBUTES, bInheritHandle, BOOL) row(POINT, x, int32_t) row(POINT, y, int32_t) \

#define LENGTHS_COMPONENT_OBJECT_MODEL(row) \
    row("GUID::Data4", GUID, Data4, uint8_t) \

#define IDS_COMPONENT_OBJECT_MODEL(row) \

#define CONSTANTS_COMPONENT_OBJECT_MODEL(row) \
    row(E_FAIL) row(E_INVALIDARG) row(E_NOINTERFACE) row(E_NOTIMPL) row(E_OUTOFMEMORY) row(E_POINTER) row(S_FALSE) row(S_OK) \

#endif
