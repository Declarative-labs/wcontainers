/* What the headers say of every name both glues take from the generator's table, each noted under its documented name.
 *
 * documented.c lists the names (names.h of each API), and here is what the header has under each. */
#ifndef FACTS_H
#define FACTS_H

/* The interfaces the headers declare, by their ids. */
#define KNOWN(name) {&IID_##name, fill_##name},
static fill *filled_by(const GUID *id) {
    static const struct { const GUID *id; fill *fill; } known[] = {KNOWN(IUnknown) INTERFACES(KNOWN)};
    for (size_t at = 0; at < sizeof known / sizeof *known; at++)
        if (!memcmp(known[at].id, id, sizeof *id)) return known[at].fill;
    return NULL;
}

#define FACT(word, name, noted) do { start(OF_##word, name); noted; } while (0);
/* Where an entry lies in the table of the interface that declares it. */
#define ENTRY_FACT(of, name, ...) FACT(ENTRY_AT, #of "::" #name, note_unsigned(offsetof(of##Vtbl, name)))
/* A constant's value: a number, or a text. */
#define CONSTANT_FACT(name) FACT(CONSTANT, #name, _Generic((name), float: note_float, double: note_double, char *: note_text, default: note_signed)(name))
#define ID_FACT(name) FACT(CONSTANT, #name, note_id(&name))
/* How many elements an array of a structure has, in all its dimensions. */
#define LENGTH_FACT(text, of, name, element) FACT(LENGTH, text, note_unsigned(sizeof ((of *)0)->name / sizeof(element)))
#define SIZE_FACT(of) FACT(SIZE, #of, note_unsigned(sizeof(of))) FACT(ALIGNMENT, #of, note_unsigned(_Alignof(of)))
#define FIELD_FACT(of, name) FACT(FIELD_AT, #of "." #name, note_unsigned(offsetof(of, name)))

/* (signatures.h, whose C is compiled by itself, notes by this.) */
void between_same_type(const char *name, int is_same) { FACT(SAME_TYPE, name, note_signed(is_same)) }
void between_signatures(void);
void between_made_up_types(void);

/* Notes every fact, a line each. */
void between_facts(void) {
    METHODS(ENTRY_FACT)
    STRUCTURES(SIZE_FACT, FIELD_FACT)
    LENGTHS(LENGTH_FACT)
    IDS(ID_FACT)
    CONSTANTS(CONSTANT_FACT)
    between_signatures();
}

/* Notes every word a note may hold (`WORDS`), a line each. */
void between_words(void) {
    for (size_t at = 0; at < sizeof words / sizeof *words; at++) FACT(WORD, words[at], note_signed(at))
}

#endif
