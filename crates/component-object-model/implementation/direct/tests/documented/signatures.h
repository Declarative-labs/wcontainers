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

#endif
