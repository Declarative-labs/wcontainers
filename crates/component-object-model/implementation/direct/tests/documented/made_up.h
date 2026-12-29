/* Every kind of value noted once, and what the objects of a table made up here are given: main.rs states each line. */
#ifndef MADE_UP_H
#define MADE_UP_H

struct made { const IUnknownVtbl *table; };

/* Answers with the object it is called on, or fails with none, as the id asked for is IUnknown's. */
static HRESULT STDMETHODCALLTYPE made_QueryInterface(IUnknown *This, REFIID riid, void **ppvObject) {
    int is_found = !memcmp(riid, &IID_IUnknown, sizeof *riid);
    *ppvObject = is_found ? This + 1 : NULL;
    return is_found ? S_OK : E_NOINTERFACE;
}

static ULONG STDMETHODCALLTYPE made_AddRef(IUnknown *This) { return 5; }
static ULONG STDMETHODCALLTYPE made_Release(IUnknown *This) { return 4; }

static const IUnknownVtbl made_table = {made_QueryInterface, made_AddRef, made_Release};
static const IUnknownVtbl other_table = {made_QueryInterface, made_Release, made_AddRef};

void between_made_up(void) {
    static const uint16_t units[] = {104, 105, 0};
    static const uint16_t *const texts[] = {units, NULL};
    static const uint32_t numbers[] = {7, 8}, *const none = NULL, two = 2;
    giving("Made::Itself");
    note_unsigned(9);
    giving("Made::Values");
    VALUE("Least", note_signed(INT64_MIN));
    VALUE("Less", note_signed(-20));
    VALUE("Zero", note_signed(0));
    VALUE("Signed", note_signed(105));
    VALUE("Most", note_unsigned(UINT64_MAX));
    VALUE("Half", note_float(0.5f));
    VALUE("Quarter", note_double(0.25));
    VALUE("Object", note_object((const void *)42));
    VALUE("Object", note_object(NULL));
    VALUE("Memory", note_memory(numbers));
    VALUE("Memory", note_memory(NULL));
    VALUE("Text", note_text("made up"));
    VALUE("Text", note_text(NULL));
    VALUE("Id", note_id(&IID_ID3D12Fence));
    ONE("One", numbers, note_unsigned(*numbers));
    ONE("One", none, note_unsigned(*none));
    EACH("Each", numbers, COUNT_AT(&two), note_unsigned(numbers[at]));
    EACH("Each", none, 2, note_unsigned(none[at]));
    ROOM("Room", numbers, 2);
    ROOM("Room", none, 2);
    EACH("Texts", texts, 2, note_units(texts[at]));
    VALUE("Outer", VALUE("Inner", note_unsigned(3)));

    GUID undeclared = IID_IUnknown;
    undeclared.Data4[7]++;
    struct made asked[2] = {{&made_table}, {&made_table}}, same = {&made_table}, other = {&other_table}, kept = {&made_table};
    void *objects[] = {&asked[0], NULL, &same};
    ADOPT(objects, 3, &IID_IUnknown);
    ADOPT((void **)NULL, 3, &IID_IUnknown);
    adopt(&asked[0], &IID_IUnknown);
    adopt(&other, &IID_IUnknown);
    handing_out("Made::Objects");
    adopt(&kept, &undeclared);
    VALUE("KeepsTheGlues", note_unsigned(kept.table == &made_table));
    VALUE("IsOfC", note_unsigned(asked[0].table != &made_table));
    VALUE("IsOneTable", note_unsigned(asked[0].table == same.table));
    VALUE("IsItsOwn", note_unsigned(asked[0].table != other.table));
    VALUE("CallsTheGlues", note_unsigned(of_the_glue(&asked[0]) == &made_table));
    VALUE("CallsItsOwn", note_unsigned(of_the_glue(&other) == &other_table));
    IUnknown *object = (IUnknown *)&asked[0];
    void *answered = NULL;
    VALUE("Answer", note_signed(object->lpVtbl->QueryInterface(object, &IID_IUnknown, &answered)));
    VALUE("IsAnswered", note_unsigned(answered == &asked[1] && asked[1].table == asked[0].table));
    VALUE("Failure", note_signed(object->lpVtbl->QueryInterface(object, &undeclared, &answered)));
    VALUE("IsNone", note_unsigned(!answered));
    VALUE("Counted", note_unsigned(object->lpVtbl->AddRef(object)));
    VALUE("Released", note_unsigned(object->lpVtbl->Release(object)));
    between_made_up_types();
}

#endif
