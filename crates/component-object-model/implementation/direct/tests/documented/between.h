/* A caller and a callee of the header's own: C between the calling glue and the serving glue, which reads what crosses by its documented name.
 *
 * Each object the serving glue hands out gets a table of the header's own type, filled by the documented name of each entry. An entry notes
 * each argument and each field by the header's name for it, calls the serving glue's entry of the same documented name, and notes what it
 * handed out. Nothing here is of the generator's tables: where an entry or a field lies is the header's to say.
 *
 * A note is one line: `C`, the method, `in` or `out`, the documented path of the value, `=`, and the value. */
#ifndef BETWEEN_H
#define BETWEEN_H

#define WIDL_EXPLICIT_AGGREGATE_RETURNS
#include "windows_types.h"

#include <d3dcommon.h>
#include <dxgi1_6.h>
#include <dxgidebug.h>
#include <d3d11_4.h>
#include <d3d11sdklayers.h>
#include <d3d12.h>
#include <d3d12sdklayers.h>

/* The header's ID3DBlob is its ID3D10Blob by another name. */
typedef struct ID3D10BlobVtbl ID3DBlobVtbl;

#include "absent.h"

#define NOTES_SIZE ((size_t)1 << 26)
#define DEEPEST 16
#define TABLES 512
#define ENTRIES 256

/* The notes, whether one did not fit, and what is noted now. */
static char notes[NOTES_SIZE];
static size_t noted;
static int full;
static const char *method, *way;
static struct { const char *name; size_t at; int is_element; } path[DEEPEST];
static unsigned deep;

static void put(char character) {
    if (noted < NOTES_SIZE) notes[noted++] = character;
    else full = 1;
}

static void put_text(const char *text) {
    while (*text) put(*text++);
}

static void put_number(uint64_t value, unsigned base) {
    char digits[24];
    unsigned count = 0;
    do {
        digits[count++] = "0123456789abcdef"[value % base];
        value /= base;
    } while (value);
    while (count) put(digits[--count]);
}

static void enter(const char *name) {
    if (deep == DEEPEST) { full = 1; return; }
    path[deep].name = name;
    path[deep++].is_element = 0;
}

static void enter_element(const char *name, size_t at) {
    enter(name);
    path[deep - 1].at = at;
    path[deep - 1].is_element = 1;
}

static void leave(void) { deep--; }

static void begin_note(void) {
    put_text("C ");
    put_text(method);
    put(' ');
    put_text(way);
    put(' ');
    for (unsigned at = 0; at < deep; at++) {
        if (at) put('.');
        put_text(path[at].name);
        if (path[at].is_element) {
            put('[');
            put_number(path[at].at, 10);
            put(']');
        }
    }
    put('=');
}

static void end_note(void) { put('\n'); }

static void note_unsigned(uint64_t value) {
    begin_note();
    put_number(value, 10);
    end_note();
}

static void note_signed(int64_t value) {
    begin_note();
    if (value < 0) put('-');
    put_number(value < 0 ? (uint64_t)0 - (uint64_t)value : (uint64_t)value, 10);
    end_note();
}

/* A float, by its bits. */
static void note_float(float value) {
    union { float value; uint32_t bits; } of = {value};
    begin_note();
    put_text("float ");
    put_number(of.bits, 10);
    end_note();
}

/* An object, by its address. */
static void note_object(const void *object) {
    begin_note();
    if (object) {
        put('@');
        put_number((uintptr_t)object, 16);
    } else {
        put_text("null");
    }
    end_note();
}

/* What a pointer the header says no more of is: none, or memory. */
static void note_memory(const void *memory) {
    begin_note();
    put_text(memory ? "memory" : "null");
    end_note();
}

static void note_text(const char *text) {
    begin_note();
    if (text) {
        put_text("text ");
        put_text(text);
    } else {
        put_text("null");
    }
    end_note();
}

/* An interface's id, or another's: its fields, one after another. */
static void note_id(const GUID *id) {
    begin_note();
    if (id) {
        put_text("id ");
        put_number(id->Data1, 10); put(' ');
        put_number(id->Data2, 10); put(' ');
        put_number(id->Data3, 10);
        for (unsigned at = 0; at < 8; at++) { put(' '); put_number(id->Data4[at], 10); }
    } else {
        put_text("null");
    }
    end_note();
}

/* A list, by how many elements the header says it holds. */
static void note_list(const void *list, uint64_t count) {
    begin_note();
    if (list) {
        put_text("list ");
        put_number(count, 10);
    } else {
        put_text("null");
    }
    end_note();
}

/* How many elements a list the call is to write has room for. */
static void note_room(const void *list, uint64_t count) {
    begin_note();
    if (list) {
        put_text("room ");
        put_number(count, 10);
    } else {
        put_text("null");
    }
    end_note();
}

/* A text of 16-bit units, by its units. */
static void note_units(const uint16_t *text) {
    size_t count = 0;
    while (text && text[count]) count++;
    note_list(text, count);
    if (path[deep - 1].is_element) { full = 1; return; }
    path[deep - 1].is_element = 1;
    for (size_t at = 0; at < count; at++) {
        path[deep - 1].at = at;
        note_unsigned(text[at]);
    }
    path[deep - 1].is_element = 0;
}

/* Notes a value by its name; what a pointer leads to, one or each of `count`, whose place `noted` reads by `at`; and how many elements it has
 * room for. */
#define VALUE(name, noted) do { enter(name); noted; leave(); } while (0)
#define ONE(name, pointer, noted) do { enter(name); if (pointer) { noted; } else { note_memory(NULL); } leave(); } while (0)
#define EACH(name, list, count, noted) do { \
    VALUE(name, note_list(list, count)); \
    if (list) for (size_t at = 0; at < (size_t)(count); at++) { enter_element(name, at); noted; leave(); } \
} while (0)
#define ROOM(name, list, count) VALUE(name, note_room(list, count))
/* How many elements a parameter that points at the number says. */
#define COUNT_AT(pointer) ((pointer) ? *(const uint32_t *)(pointer) : 0)

/* The calls of `name`: what it is given, and what it hands out. */
static void giving(const char *name) { method = name; way = "in"; deep = 0; }
static void handing_out(const char *name) { method = name; way = "out"; deep = 0; }

/* The table each object of one of the serving glue's tables gets: the serving glue's own, and the header's entries. */
struct table {
    const void *of_the_glue;
    void *entries[ENTRIES];
};
static struct table tables[TABLES];
static unsigned tables_made;

/* What fills a table with the entries of an interface by their documented names. */
typedef void fill(void *table);

/* Returns what fills the table of the interface `id`; none for one the headers do not declare (`KNOWN`). */
static fill *filled_by(const GUID *id);

static const void *of_the_glue(void *object) {
    const char *entries = *(const char **)object;
    return ((const struct table *)(entries - offsetof(struct table, entries)))->of_the_glue;
}

static int same_id(const GUID *one, const GUID *other) {
    int same = one->Data1 == other->Data1 && one->Data2 == other->Data2 && one->Data3 == other->Data3;
    for (unsigned at = 0; at < 8; at++) same = same && one->Data4[at] == other->Data4[at];
    return same;
}

/* Gives `object`, of the interface `id`, the header's table in place of the serving glue's. An interface the headers do not declare keeps the
 * glue's, and is noted. */
static void adopt(void *object, const GUID *id) {
    if (!object) return;
    const void **word = object;
    fill *fill = filled_by(id);
    struct table *table = NULL;
    for (unsigned at = 0; at < tables_made; at++)
        if (*word == (const void *)tables[at].entries || *word == tables[at].of_the_glue) table = &tables[at];
    if (!fill) {
        put_text("C an interface of no header\n");
        return;
    }
    if (!table) {
        if (tables_made == TABLES) { full = 1; return; }
        table = &tables[tables_made++];
        table->of_the_glue = *word;
    }
    fill(table->entries);
    *word = table->entries;
}

/* Each of the `count` objects at `list`, of the interface `id`. */
#define ADOPT(list, count, id) do { if (list) for (size_t at = 0; at < (size_t)(count); at++) adopt(((void **)(list))[at], id); } while (0)

static HRESULT STDMETHODCALLTYPE between_IUnknown_QueryInterface(IUnknown *This, REFIID riid, void **ppvObject) {
    HRESULT answer = ((const IUnknownVtbl *)of_the_glue(This))->QueryInterface(This, riid, ppvObject);
    if (answer >= 0 && riid && ppvObject) adopt(*ppvObject, riid);
    return answer;
}

static ULONG STDMETHODCALLTYPE between_IUnknown_AddRef(IUnknown *This) { return ((const IUnknownVtbl *)of_the_glue(This))->AddRef(This); }

static ULONG STDMETHODCALLTYPE between_IUnknown_Release(IUnknown *This) { return ((const IUnknownVtbl *)of_the_glue(This))->Release(This); }

/* An entry of a table, by its documented name. */
#define ENTRY(table, name, function) (*(void **)&(table)->name = (void *)(function))

static void fill_IUnknown(void *table) {
    IUnknownVtbl *entries = table;
    ENTRY(entries, QueryInterface, between_IUnknown_QueryInterface);
    ENTRY(entries, AddRef, between_IUnknown_AddRef);
    ENTRY(entries, Release, between_IUnknown_Release);
}

/* `filled_by`, of the interfaces `rows` holds: each its id, and what fills its table. */
#define KNOWN(rows)                                                                          \
    static fill *filled_by(const GUID *id) {                                                 \
        static const struct { const GUID *id; fill *fill; } known[] = {{&IID_IUnknown, fill_IUnknown}, rows}; \
        for (unsigned at = 0; at < sizeof known / sizeof *known; at++)                       \
            if (same_id(known[at].id, id)) return known[at].fill;                            \
        return NULL;                                                                         \
    }

/* `between_tables`, which notes where the header puts each entry `rows` names: a line `C entry`, its method, `at`, and how many bytes into the
 * table of the interface that declares it. */
#define HEADER_TABLES(rows)                                                                  \
    void between_tables(void) {                                                              \
        static const struct { const char *name; size_t at; } entries[] = {rows};             \
        for (size_t entry = 0; entry < sizeof entries / sizeof *entries; entry++) {          \
            put_text("C entry ");                                                            \
            put_text(entries[entry].name);                                                   \
            put_text(" at ");                                                                \
            put_number(entries[entry].at, 10);                                               \
            put('\n');                                                                       \
        }                                                                                    \
    }

/* What the Rust test reads: how many characters are noted, each, and whether all fitted; and forgets. */
size_t between_noted(void) { return noted; }
uint8_t between_character(size_t at) { return at < noted ? (uint8_t)notes[at] : 0; }
int32_t between_full(void) { return full; }
void between_forget(void) { noted = 0; }

#endif
