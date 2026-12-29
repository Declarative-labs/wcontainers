/* A caller and a callee of the header's own: C between the calling glue and the serving glue, which reads what crosses by its documented name.
 *
 * Each object the serving glue hands out gets a table of the header's own type, filled by the documented name of each entry. An entry notes
 * each argument and each field by the header's name for it, calls the serving glue's entry of the same documented name, and notes what it
 * handed out. Nothing here is of the generator's tables: where an entry or a field lies is the header's to say.
 *
 * A note is one line: `C`, what it is a note of, the name of that, the path of the value in it, `=`, and the value. */
#ifndef BETWEEN_H
#define BETWEEN_H

#include <stdlib.h>
#include <string.h>

#include "headers.h"

/* Every word a note holds beside names and numbers: what it is a note of, then the kinds of value. */
#define WORDS(word)                                                                                                                         \
    word(GIVEN, "in") word(HANDED_OUT, "out") word(ENTRY_AT, "entry") word(SAME_TYPE, "type")                                               \
    word(CONSTANT, "constant") word(LENGTH, "length") word(SIZE, "size") word(ALIGNMENT, "alignment") word(FIELD_AT, "field")               \
    word(WORD, "word")                                                                                                                      \
    word(NOTHING, "null") word(MEMORY, "memory") word(ADDRESS, "object") word(TEXT, "text") word(ID, "id") word(LIST, "list")               \
    word(ROOM, "room") word(FLOAT, "float") word(DOUBLE, "double")
#define WORD_NAMED(name, text) OF_##name,
#define WORD_ITSELF(name, text) text,
enum word { WORDS(WORD_NAMED) };
static const char *const words[] = {WORDS(WORD_ITSELF)};

/* Where a value lies in what it is of: a name or a place in a list, and what that is in. */
struct step {
    const char *name;
    size_t at;
    const struct step *in;
};

/* What C keeps of a test. Each runs on a thread of its own, and reads its own notes alone. */
static _Thread_local struct {
    /* The notes, which grow as they are written, and how many of their characters were read. */
    char *notes;
    size_t noted, room, handed;
    /* What is noted now: what it is a note of, the name of that, and where the value lies in it. */
    enum word of;
    const char *name_of;
    const struct step *path;
    /* How many references C was handed of each object, and the tables the objects got. */
    struct references *held;
    struct table *tables;
} own;

static void put(char character) {
    if (own.noted == own.room) own.notes = realloc(own.notes, own.room = 2 * own.room + 1);
    own.notes[own.noted++] = character;
}

static void put_text(const char *text) {
    while (*text) put(*text++);
}

static void put_word(enum word word) { put_text(words[word]); }

static void put_number(uint64_t value, unsigned base) {
    if (value >= base) put_number(value / base, base);
    put("0123456789abcdef"[value % base]);
}

/* An element of a list is named by its place in what it is in. */
static void put_path(const struct step *step) {
    if (step->in) put_path(step->in);
    if (!step->name) {
        put('[');
        put_number(step->at, 10);
        put(']');
    } else {
        if (step->in) put('.');
        put_text(step->name);
    }
}

static void begin_note(void) {
    put_text("C ");
    put_word(own.of);
    put(' ');
    put_text(own.name_of);
    if (own.path) {
        put(' ');
        put_path(own.path);
    }
    put('=');
}

static void end_note(void) { put('\n'); }

/* A value of one word, and one of a word and a number. */
static void note_word(enum word word) {
    begin_note();
    put_word(word);
    end_note();
}

static void note_counted(enum word word, uint64_t value) {
    begin_note();
    put_word(word);
    put(' ');
    put_number(value, 10);
    end_note();
}

static void note_unsigned(uint64_t value) {
    begin_note();
    put_number(value, 10);
    end_note();
}

static void note_signed(int64_t value) {
    begin_note();
    if (value < 0) put('-');
    put_number(value < 0 ? -(uint64_t)value : (uint64_t)value, 10);
    end_note();
}

/* A float and a double, by their bits. */
static void note_float(float value) {
    uint32_t bits;
    memcpy(&bits, &value, sizeof bits);
    note_counted(OF_FLOAT, bits);
}

static void note_double(double value) {
    uint64_t bits;
    memcpy(&bits, &value, sizeof bits);
    note_counted(OF_DOUBLE, bits);
}

/* What a pointer the header says no more of is: none, or memory. */
static void note_memory(const void *memory) { note_word(memory ? OF_MEMORY : OF_NOTHING); }

/* A value of `word` and `count`, or none where the pointer `at` is null: an object by its address, a list by how many elements the header says
 * it holds, and one the call is to write by how many it has room for. */
static void note_at(enum word word, const void *at, uint64_t count) {
    if (at) note_counted(word, count);
    else note_word(OF_NOTHING);
}

static void note_object(const void *object) { note_at(OF_ADDRESS, object, (uintptr_t)object); }
static void note_list(const void *list, uint64_t count) { note_at(OF_LIST, list, count); }
static void note_room(const void *list, uint64_t count) { note_at(OF_ROOM, list, count); }

static void note_text(const char *text) {
    if (!text) {
        note_word(OF_NOTHING);
        return;
    }
    begin_note();
    put_word(OF_TEXT);
    put(' ');
    put_text(text);
    end_note();
}

/* An interface's id, or another's: its fields, one after another. */
static void note_id(const GUID *id) {
    const uint64_t fields[] = {id->Data1, id->Data2, id->Data3, id->Data4[0], id->Data4[1], id->Data4[2], id->Data4[3], id->Data4[4], id->Data4[5], id->Data4[6], id->Data4[7]};
    begin_note();
    put_word(OF_ID);
    for (size_t at = 0; at < sizeof fields / sizeof *fields; at++) {
        put(' ');
        put_number(fields[at], 10);
    }
    end_note();
}

/* Notes a value by its name; what a pointer leads to, one or each of `count`, whose place `noted` reads by `at`; and how many elements it has
 * room for. */
#define WITHIN(step_name, step_at, ...) do { const struct step here = {step_name, step_at, own.path}; own.path = &here; __VA_ARGS__; own.path = here.in; } while (0)
#define VALUE(name, ...) WITHIN(name, 0, __VA_ARGS__)
#define ONE(name, pointer, noted) VALUE(name, if (pointer) { noted; } else note_word(OF_NOTHING))
#define EACH_OF(list, count, noted) do { note_list(list, count); if (list) for (size_t at = 0; at < (size_t)(count); at++) WITHIN(NULL, at, noted); } while (0)
#define EACH(name, list, count, noted) VALUE(name, EACH_OF(list, count, noted))
#define ROOM(name, list, count) VALUE(name, note_room(list, count))
/* The number a parameter points at: how many elements there are, or bytes of them. */
#define COUNT_AT(pointer) (*(const uint32_t *)(pointer))

/* A text of 16-bit units, by its units. */
static void note_units(const uint16_t *text) {
    size_t count = 0;
    if (text) while (text[count]) count++;
    EACH_OF(text, count, note_unsigned(text[at]));
}

/* Starts the notes of `name`: what the call of a method is given, what it hands out, or what the headers say of a name. */
static void start(enum word word, const char *name) {
    own.of = word;
    own.name_of = name;
    own.path = NULL;
}
#define giving(name) start(OF_GIVEN, name)
#define handing_out(name) start(OF_HANDED_OUT, name)

/* How many references C was handed of an object and has not given back, by the address of each of its interfaces: one count for all of them. */
struct references {
    void *object;
    uint32_t *count;
    struct references *next;
};

/* Returns the count of `object`, which is one with that of `of` where it is another interface of the same. */
static uint32_t *references_of(void *object, void *of) {
    for (const struct references *each = own.held; each; each = each->next)
        if (each->object == object) return each->count;
    struct references *more = malloc(sizeof *more);
    *more = (struct references){object, of ? references_of(of, NULL) : calloc(1, sizeof(uint32_t)), own.held};
    own.held = more;
    return more->count;
}

/* Forgets the object of `count`, whose last reference is given back: another may be made at its address. (A test ends soon: nothing is freed.) */
static void forget_references(const uint32_t *count) {
    for (struct references **each = &own.held; *each;)
        if ((*each)->count == count) *each = (*each)->next;
        else each = &(*each)->next;
}

/* The table each object of one of the serving glue's tables gets: the serving glue's own, and the header's entries, as many as any interface has. */
#define ROOM_FOR(name) name##Vtbl of_##name;
struct table {
    const void *of_the_glue;
    struct table *next;
    union { IUnknownVtbl unknown; INTERFACES(ROOM_FOR) } entries;
};

/* What fills a table with the entries of an interface by their documented names. */
typedef void fill(void *table);

/* Returns what fills the table of the interface `id`; none for one the headers do not declare (facts.h). */
static fill *filled_by(const GUID *id);

static const void *of_the_glue(void *object) {
    const char *entries = *(const char **)object;
    return ((const struct table *)(entries - offsetof(struct table, entries)))->of_the_glue;
}

/* Gives `object`, of the interface `id`, the header's table in place of the serving glue's, the one table of C's for each of the glue's, and counts the
 * reference handed out: of an object of its own, or of another interface of `of`. An interface the headers do not declare is noted with what the call
 * hands out, and keeps the glue's. */
static void adopt(void *object, const GUID *id, void *of) {
    if (!object) return;
    const void **word = object;
    fill *fill = filled_by(id);
    if (!fill) {
        VALUE("undeclared", note_id(id));
        return;
    }
    ++*references_of(object, of);
    struct table *table = own.tables;
    while (table && *word != &table->entries && *word != table->of_the_glue) table = table->next;
    if (!table) {
        table = malloc(sizeof *table);
        table->of_the_glue = *word;
        table->next = own.tables;
        own.tables = table;
    }
    fill(&table->entries);
    *word = &table->entries;
}

/* What stands in each of the `count` places for an object at `list` before the call that writes them: an address no object is at, so that a place left
 * as it was is noted. */
static char left_as_it_was;
#define LEAVE(list, count) do { if (list) for (size_t at = 0; at < (size_t)(count); at++) ((void **)(list))[at] = &left_as_it_was; } while (0)

/* Each of the `count` objects at `list`, of the interface `id`. */
#define ADOPT(list, count, id) do { if (list) for (size_t at = 0; at < (size_t)(count); at++) adopt(((void **)(list))[at], id, NULL); } while (0)

static HRESULT STDMETHODCALLTYPE between_IUnknown_QueryInterface(IUnknown *This, REFIID riid, void **ppvObject) {
    giving("IUnknown::QueryInterface");
    VALUE("This", note_object(This));
    ONE("riid", riid, note_id(riid));
    ROOM("ppvObject", ppvObject, 1);
    LEAVE(ppvObject, 1);
    HRESULT answer = ((const IUnknownVtbl *)of_the_glue(This))->QueryInterface(This, riid, ppvObject);
    handing_out("IUnknown::QueryInterface");
    VALUE("return", note_signed(answer));
    ONE("ppvObject", ppvObject, note_object(*ppvObject));
    if (answer >= 0) adopt(*ppvObject, riid, This);
    return answer;
}

static ULONG STDMETHODCALLTYPE between_IUnknown_AddRef(IUnknown *This) {
    giving("IUnknown::AddRef");
    VALUE("This", note_object(This));
    ULONG answer = ((const IUnknownVtbl *)of_the_glue(This))->AddRef(This);
    handing_out("IUnknown::AddRef");
    VALUE("return", note_unsigned(answer));
    VALUE("references", note_unsigned(++*references_of(This, NULL)));
    return answer;
}

static ULONG STDMETHODCALLTYPE between_IUnknown_Release(IUnknown *This) {
    giving("IUnknown::Release");
    VALUE("This", note_object(This));
    ULONG answer = ((const IUnknownVtbl *)of_the_glue(This))->Release(This);
    handing_out("IUnknown::Release");
    VALUE("return", note_unsigned(answer));
    uint32_t *references = references_of(This, NULL);
    VALUE("references", note_unsigned(--*references));
    if (!*references) forget_references(references);
    return answer;
}

/* An entry of a table, by its documented name. */
#define ENTRY(table, name, function) (*(void **)&(table)->name = (void *)(function))

static void fill_IUnknown(void *table) {
    IUnknownVtbl *entries = table;
    ENTRY(entries, QueryInterface, between_IUnknown_QueryInterface);
    ENTRY(entries, AddRef, between_IUnknown_AddRef);
    ENTRY(entries, Release, between_IUnknown_Release);
}

/* What the Rust test reads: the next character noted of it, or -1 after the last. */
int32_t between_next(void) { return own.handed < own.noted ? (uint8_t)own.notes[own.handed++] : -1; }

#endif
