/* Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
 *
 * What stands between the glues for each method of direct3d-common: every argument and every field by its documented name (src/glue_between.rs). */
#ifndef CALLS_DIRECT3D_COMMON
#define CALLS_DIRECT3D_COMMON

static void * STDMETHODCALLTYPE between_ID3DBlob_GetBufferPointer(void *This) {
    giving("ID3DBlob::GetBufferPointer");
    VALUE("This", note_object(This));
    void * answer = ((const ID3DBlobVtbl *)of_the_glue(This))->GetBufferPointer(This);
    handing_out("ID3DBlob::GetBufferPointer");
    VALUE("return", note_memory(answer));
    return answer;
}

static uintptr_t STDMETHODCALLTYPE between_ID3DBlob_GetBufferSize(void *This) {
    giving("ID3DBlob::GetBufferSize");
    VALUE("This", note_object(This));
    uintptr_t answer = ((const ID3DBlobVtbl *)of_the_glue(This))->GetBufferSize(This);
    handing_out("ID3DBlob::GetBufferSize");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3DDestructionNotifier_RegisterDestructionCallback(void *This, void * callbackFn, void * pData, void * pCallbackID) {
    giving("ID3DDestructionNotifier::RegisterDestructionCallback");
    VALUE("This", note_object(This));
    VALUE("callbackFn", note_memory(callbackFn));
    VALUE("pData", note_memory(pData));
    int32_t answer = ((const ID3DDestructionNotifierVtbl *)of_the_glue(This))->RegisterDestructionCallback(This, callbackFn, pData, pCallbackID);
    handing_out("ID3DDestructionNotifier::RegisterDestructionCallback");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pCallbackID", pCallbackID, note_unsigned(((const uint32_t *)pCallbackID)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3DDestructionNotifier_UnregisterDestructionCallback(void *This, uint32_t callbackID) {
    giving("ID3DDestructionNotifier::UnregisterDestructionCallback");
    VALUE("This", note_object(This));
    VALUE("callbackID", note_unsigned(callbackID));
    int32_t answer = ((const ID3DDestructionNotifierVtbl *)of_the_glue(This))->UnregisterDestructionCallback(This, callbackID);
    handing_out("ID3DDestructionNotifier::UnregisterDestructionCallback");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static void fill_ID3DBlob(void *table) {
    fill_IUnknown(table);
    ID3DBlobVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetBufferPointer, between_ID3DBlob_GetBufferPointer);
    ENTRY(entries, GetBufferSize, between_ID3DBlob_GetBufferSize);
}

static void fill_ID3DDestructionNotifier(void *table) {
    fill_IUnknown(table);
    ID3DDestructionNotifierVtbl *entries = table;
    (void)entries;
    ENTRY(entries, RegisterDestructionCallback, between_ID3DDestructionNotifier_RegisterDestructionCallback);
    ENTRY(entries, UnregisterDestructionCallback, between_ID3DDestructionNotifier_UnregisterDestructionCallback);
}

#define KNOWN_CALLS_DIRECT3D_COMMON \
    {&IID_ID3DBlob, fill_ID3DBlob}, \
    {&IID_ID3DDestructionNotifier, fill_ID3DDestructionNotifier}, \

#define ENTRIES_CALLS_DIRECT3D_COMMON \
    {"ID3DBlob::GetBufferPointer", offsetof(ID3DBlobVtbl, GetBufferPointer)}, \
    {"ID3DBlob::GetBufferSize", offsetof(ID3DBlobVtbl, GetBufferSize)}, \
    {"ID3DDestructionNotifier::RegisterDestructionCallback", offsetof(ID3DDestructionNotifierVtbl, RegisterDestructionCallback)}, \
    {"ID3DDestructionNotifier::UnregisterDestructionCallback", offsetof(ID3DDestructionNotifierVtbl, UnregisterDestructionCallback)}, \

#endif
