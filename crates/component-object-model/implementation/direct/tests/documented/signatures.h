/* Whether each method, each export and each field the generator's table gives has the type the headers declare it with: a function's is its
 * parameters in their order, what it returns, and the system's calling convention.
 *
 * This is compiled by itself, and calls nothing of what it compares: the convention is one no other function has here, so that a function the
 * headers give another is of another type. Nothing is constant here: how a value is passed does not turn on it, and MinGW-w64 leaves it out of
 * some parameters. */
#ifndef SIGNATURES_H
#define SIGNATURES_H

#if defined(__aarch64__)
#define SYSTEM_CONVENTION __attribute__((aarch64_vector_pcs))
#elif defined(__x86_64__)
#define SYSTEM_CONVENTION __attribute__((ms_abi))
#endif
#include <stddef.h>
#include <stdint.h>
#define const
#include "headers.h"

void between_same_type(const char *name, int is_same, const char *given);

#define SAME(name, declared, given, written) between_same_type(name, __builtin_types_compatible_p(__typeof__(declared), given), written);
#define METHOD_TYPE(of, name, returned, ...) SAME(#of "::" #name, ((of##Vtbl *)0)->name, returned (SYSTEM_CONVENTION *)(of *This, ##__VA_ARGS__), #returned "," #__VA_ARGS__)
#define EXPORT_TYPE(name, returned, ...) SAME(#name, &name, returned (SYSTEM_CONVENTION *)(__VA_ARGS__), #returned "," #__VA_ARGS__)
#define FIELD_TYPE(of, name, given) SAME(#of "." #name, ((of *)0)->name, given, #given)

void between_signatures(void) {
    METHODS(METHOD_TYPE)
    EXPORTS(EXPORT_TYPE)
    FIELDS(FIELD_TYPE)
}

/* Two functions and three fields made up here, declared as the headers declare one and as a function of no system's convention, each compared with
 * its own type or with one that differs in one way: main.rs states which are the same. */
struct made_types {
    HRESULT (STDMETHODCALLTYPE *system)(IUnknown *This, const UINT *values, UINT count);
    HRESULT (*other)(IUnknown *This, const UINT *values, UINT count);
    D3D11_BLEND_OP operation;
    const void *memory;
    HWND window;
};
#define MADE_TYPE(name, member, given) SAME("Made::" name, ((struct made_types *)0)->member, given, #given)
void between_made_up_types(void) {
    MADE_TYPE("Itself", system, HRESULT (SYSTEM_CONVENTION *)(IUnknown *This, UINT *values, UINT count))
    MADE_TYPE("OfAnotherParameter", system, HRESULT (SYSTEM_CONVENTION *)(IUnknown *This, UINT *values, INT count))
    MADE_TYPE("OfAnotherOrder", system, HRESULT (SYSTEM_CONVENTION *)(IUnknown *This, UINT count, UINT *values))
    MADE_TYPE("OfAParameterLess", system, HRESULT (SYSTEM_CONVENTION *)(IUnknown *This, UINT *values))
    MADE_TYPE("OfAnotherResult", system, UINT (SYSTEM_CONVENTION *)(IUnknown *This, UINT *values, UINT count))
    MADE_TYPE("OfAnotherConvention", other, HRESULT (SYSTEM_CONVENTION *)(IUnknown *This, UINT *values, UINT count))
    MADE_TYPE("OfItsEnumeration", operation, D3D11_BLEND_OP)
    MADE_TYPE("OfAnotherEnumeration", operation, D3D11_BLEND)
    MADE_TYPE("OfASignedNumber", operation, INT)
    MADE_TYPE("OfAnyMemory", memory, void *)
    MADE_TYPE("OfAHandle", window, HWND)
    MADE_TYPE("OfAnotherHandle", window, HMONITOR)
}

#endif
