/* Whether each method and each export the generator's table gives has the type the headers declare it with: its parameters in their order, what it
 * returns, and the system's calling convention.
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

void between_same_type(const char *name, int is_same);

#define SAME(name, declared, given) between_same_type(name, __builtin_types_compatible_p(__typeof__(declared), given));
#define METHOD_TYPE(of, name, returned, ...) SAME(#of "::" #name, ((of##Vtbl *)0)->name, returned (SYSTEM_CONVENTION *)(of *This, ##__VA_ARGS__))
#define EXPORT_TYPE(name, returned, ...) SAME(#name, &name, returned (SYSTEM_CONVENTION *)(__VA_ARGS__))

void between_signatures(void) {
    METHODS(METHOD_TYPE)
    EXPORTS(EXPORT_TYPE)
}

/* Two functions made up here, declared as the headers declare one and as a function of no system's convention, each compared with its own type or
 * with one that differs in one way: main.rs states which are the same. */
struct made_functions {
    HRESULT (STDMETHODCALLTYPE *system)(IUnknown *This, const UINT *values, UINT count);
    HRESULT (*other)(IUnknown *This, const UINT *values, UINT count);
};
#define MADE_TYPE(name, function, given) SAME("Made::" name, ((struct made_functions *)0)->function, given)
void between_made_up_types(void) {
    MADE_TYPE("Itself", system, HRESULT (SYSTEM_CONVENTION *)(IUnknown *This, UINT *values, UINT count))
    MADE_TYPE("OfAnotherParameter", system, HRESULT (SYSTEM_CONVENTION *)(IUnknown *This, UINT *values, INT count))
    MADE_TYPE("OfAnotherOrder", system, HRESULT (SYSTEM_CONVENTION *)(IUnknown *This, UINT count, UINT *values))
    MADE_TYPE("OfAParameterLess", system, HRESULT (SYSTEM_CONVENTION *)(IUnknown *This, UINT *values))
    MADE_TYPE("OfAnotherResult", system, UINT (SYSTEM_CONVENTION *)(IUnknown *This, UINT *values, UINT count))
    MADE_TYPE("OfAnotherConvention", other, HRESULT (SYSTEM_CONVENTION *)(IUnknown *This, UINT *values, UINT count))
}

#endif
