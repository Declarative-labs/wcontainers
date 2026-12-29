/* Every kind of value noted once, and what the objects of a table made up here are given: main.rs states each line. */
#ifndef MADE_UP_H
#define MADE_UP_H

struct made {
    const IUnknownVtbl *table;
    struct made *other;
};

/* Answers with the other interface of the object it is called on where the id asked for is IUnknown's, or fails and leaves the place as it was. */
static HRESULT STDMETHODCALLTYPE made_QueryInterface(IUnknown *This, REFIID riid, void **ppvObject) {
    int is_found = !memcmp(riid, &IID_IUnknown, sizeof *riid);
    if (is_found) *ppvObject = ((struct made *)This)->other;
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
    struct made asked[2] = {{&made_table, &asked[1]}, {&made_table, &asked[0]}}, same = {&made_table}, other = {&other_table}, kept = {&made_table};
    void *objects[] = {&asked[0], NULL, &same};
    ADOPT(objects, 3, &IID_IUnknown);
    ADOPT((void **)NULL, 3, &IID_IUnknown);
    adopt(&asked[0], &IID_IUnknown, NULL);
    adopt(&other, &IID_IUnknown, NULL);
    handing_out("Made::Objects");
    adopt(&kept, &undeclared, NULL);
    VALUE("KeepsTheGlues", note_unsigned(kept.table == &made_table));
    VALUE("IsOfC", note_unsigned(asked[0].table != &made_table));
    VALUE("IsOneTable", note_unsigned(asked[0].table == same.table));
    VALUE("IsItsOwn", note_unsigned(asked[0].table != other.table));
    VALUE("CallsTheGlues", note_unsigned(of_the_glue(&asked[0]) == &made_table));
    VALUE("CallsItsOwn", note_unsigned(of_the_glue(&other) == &other_table));
    IUnknown *object = (IUnknown *)&asked[0], *another = (IUnknown *)&asked[1];
    void *answered = NULL;
    object->lpVtbl->QueryInterface(object, &IID_IUnknown, &answered);
    handing_out("Made::Objects");
    VALUE("IsAnswered", note_unsigned(answered == another && asked[1].table == asked[0].table));
    object->lpVtbl->QueryInterface(object, &undeclared, &answered);
    /* Two references handed out, one answered and one added, all of one object; then all given back, by either interface. */
    object->lpVtbl->AddRef(object);
    another->lpVtbl->Release(another);
    for (int left = 3; left; left--) object->lpVtbl->Release(object);
    /* What is made next at the two addresses is two objects. */
    object->lpVtbl->AddRef(object);
    another->lpVtbl->AddRef(another);
    void *left[] = {object, another, &same, &other};
    for (size_t at = 0; at < 4; at++) between_IUnknown_Release(left[at]);
    handing_out("Made::Objects");
    VALUE("AreHeld", note_unsigned(own.held != NULL));
    between_made_up_types();
}

#endif
