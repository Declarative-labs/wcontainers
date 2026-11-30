//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Release's count, and the generation a reference the glue holds is tied to: a program that over-releases an object,
//! so that it dies while the glue still holds references to it, cannot make the glue give back a reference of the later
//! object its word holds once the quarantine is over, and a `Weak` of a dead object never finds a later one. An address
//! is one of our objects only at the start of a word inside a chunk: one 1 to 7 bytes inside a word, or one word past a
//! chunk, finds nothing at any entry.

use core::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use wcontainers_component_object_model::structures::Guid;

use super::{
    CHUNKS, Counted, Entry, FIRST_CHUNK, OBJECTS, ObjectTable, QUARANTINE, Record, Served, Table,
    add, add_reference, alive, counted, guarded, locate, lock, object, peek, query, release, serve,
};
use crate::IID_IUNKNOWN;
use crate::key::GlueKey;
use crate::unknown::{UnknownTable, unknown_table};
use wcontainers_component_object_model::constants::E_POINTER;

/// The value served, which tells the objects apart.
struct Probe(u32);

/// The value of the count test, of a table of its own, so that none of its words waits in the probe's quarantine.
struct Counting;

/// The value of the weak test, a device, of a table of its own: no other test's words wait in its quarantine.
struct Device(u32);

/// The value of the address tests, of a table of its own.
struct Edge(u32);

/// The value of the found-handle test, of a table of its own: its quarantine starts empty.
struct Kept(u32);

/// An implementation's value, or a part of a record, whose drop panics (counted first): the glue must catch it.
struct Exploding;

/// How many `Exploding` values have dropped.
static EXPLODED: AtomicU32 = AtomicU32::new(0);

impl Drop for Exploding {
    fn drop(&mut self) {
        EXPLODED.fetch_add(1, Ordering::SeqCst);
        panic!("an implementation's drop panics");
    }
}

/// The probe's table, the count test's, the weak test's and the address tests': each type's own.
static ENTRY_POINTS: [UnknownTable; 6] = [
    unknown_table::<Probe>(),
    unknown_table::<Counting>(),
    unknown_table::<Device>(),
    unknown_table::<Edge>(),
    unknown_table::<Kept>(),
    unknown_table::<Exploding>(),
];

/// Every test serves into the process's one table: each holds this while it runs, so that the chunk test knows that the
/// words it claims follow each other.
static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The bytes of one of our words.
const WORD: usize = size_of::<AtomicUsize>();

/// IUnknown's table of entry `which` of `ENTRY_POINTS`.
fn table(which: usize) -> Table {
    #[expect(
        unsafe_code,
        reason = "a table the C side calls through, IUnknown's, laid out by UnknownTable"
    )]
    // SAFETY: `UnknownTable` is `#[repr(C)]` and lays out IUnknown's table; each entry checks its object's type.
    unsafe {
        Table::new(&ENTRY_POINTS[which])
    }
}

fn interfaces(interface: &Guid) -> Option<Table> {
    (*interface == IID_IUNKNOWN).then(|| table(0))
}

fn counting_interfaces(interface: &Guid) -> Option<Table> {
    (*interface == IID_IUNKNOWN).then(|| table(1))
}

fn device_interfaces(interface: &Guid) -> Option<Table> {
    (*interface == IID_IUNKNOWN).then(|| table(2))
}

fn edge_interfaces(interface: &Guid) -> Option<Table> {
    (*interface == IID_IUNKNOWN).then(|| table(3))
}

fn kept_interfaces(interface: &Guid) -> Option<Table> {
    (*interface == IID_IUNKNOWN).then(|| table(4))
}

fn exploding_interfaces(interface: &Guid) -> Option<Table> {
    (*interface == IID_IUNKNOWN).then(|| table(5))
}

/// The first index of chunk `chunk`.
fn chunk_start(chunk: usize) -> usize {
    FIRST_CHUNK * ((1 << chunk) - 1)
}

/// What every entry that takes an address answers for `address`, for an object of type `Edge` whose record holds a
/// `u32`: the value found, counted, the count AddRef answers, the count Release answers, the part read, and queried for
/// IUnknown.
fn answers(address: usize) -> (Option<u32>, bool, u32, u32, Option<u32>, bool) {
    let key = GlueKey::OWN;
    // Each in a statement of its own, so that a reference one takes is given back before the next runs.
    let found = object::<Edge>(key, address).map(|found| found.value().0);
    let held = counted::<Edge>(key, address).is_some();
    let added = add_reference::<Edge>(key, address);
    let left = release::<Edge>(key, address);
    let part = peek::<Edge, u32, u32>(key, address, |part| Some(*part));
    let queried = query::<Edge>(key, address, &IID_IUNKNOWN).is_some();
    (found, held, added, left, part, queried)
}

/// What every entry answers for an address that is no object of ours.
const NONE: (Option<u32>, bool, u32, u32, Option<u32>, bool) = (None, false, 0, 0, None, false);

/// A table of objects of its own, empty.
fn own_table() -> ObjectTable {
    ObjectTable {
        chunks: core::array::from_fn(|_| OnceLock::new()),
        unused: AtomicUsize::new(0),
        released: Mutex::default(),
    }
}

/// An `Edge` served with a record holding `part`.
fn edge(part: u32) -> Counted {
    let record: Record = vec![Box::new(part)];
    serve(GlueKey::OWN, Edge(part), record, edge_interfaces).expect("served")
}

/// Release answers the references left: two held, one given back leaves 1, the next 0 (the object dies), and a stale
/// address 0.
#[test]
fn release_answers_the_references_left() {
    let _serial = serial();
    let key = GlueKey::OWN;
    let served = serve(key, Counting, Vec::new(), counting_interfaces)
        .expect("served")
        .into_address()
        .get();
    assert_eq!(add_reference::<Counting>(key, served), 2);
    assert_eq!(release::<Counting>(key, served), 1);
    assert_eq!(release::<Counting>(key, served), 0);
    assert!(
        object::<Counting>(key, served).is_none(),
        "the object died at 0"
    );
    assert_eq!(release::<Counting>(key, served), 0);
    assert_eq!(add_reference::<Counting>(key, served), 0);
}

/// The C side gives back two references, the glue's own among them, so the first object dies while the glue holds two
/// `Counted` of it. Once its word holds a later object, dropping those two gives back nothing of the later one: it
/// still has its one reference, and the value it was served with.
#[test]
fn a_stale_reference_of_the_glue_never_gives_back_a_later_objects() {
    let _serial = serial();
    let key = GlueKey::OWN;
    let first = serve(key, Probe(1), Vec::new(), interfaces).expect("served");
    let address = first.address();
    let held = counted::<Probe>(key, address).expect("a second reference");
    assert_eq!(release::<Probe>(key, address), 1);
    assert_eq!(release::<Probe>(key, address), 0);
    assert!(
        object::<Probe>(key, address).is_none(),
        "over-released, the first object died"
    );
    for at in 0..QUARANTINE {
        let passing = serve(key, Probe(2), Vec::new(), interfaces).expect("served");
        assert_ne!(
            passing.address(),
            address,
            "word reused at {at}, inside its quarantine"
        );
    }
    let later = serve(key, Probe(3), Vec::new(), interfaces).expect("served");
    assert_eq!(
        later.address(),
        address,
        "the word comes back after its quarantine"
    );
    drop(held);
    drop(first);
    assert!(
        object::<Probe>(key, address).is_some_and(|found| found.value().0 == 3),
        "the later object lives"
    );
    assert_eq!(
        add_reference::<Probe>(key, address),
        2,
        "and still holds its one reference"
    );
    assert_eq!(release::<Probe>(key, address), 1);
    drop(later);
    assert!(object::<Probe>(key, address).is_none());
}

/// A child holds its device as a `Weak` (the record's related and maker parts), and GetDevice answers by `upgrade`. The
/// C side over-releases the device, which dies while the child's `Weak` lives; once the device's word holds a later
/// device of the same type, the child's `Weak` still finds nothing: GetDevice answers no device, never the later one. A
/// `Weak` of an object that lives finds it, and stops finding it at its death, before any reuse.
#[test]
fn a_dead_devices_weak_never_finds_the_later_device_in_its_word() {
    let _serial = serial();
    let key = GlueKey::OWN;
    let device = serve(key, Device(4), Vec::new(), device_interfaces).expect("served");
    let address = device.address();
    let found = object::<Device>(key, address).expect("the device");
    let weak = found.weak().expect("the word holds this very object");
    drop(found);
    let upgraded = weak.upgrade().expect("a living device is found");
    assert_eq!(
        object::<Device>(key, upgraded.address()).map(|found| found.value().0),
        Some(4)
    );
    drop(upgraded);
    let address = device.into_address().get();
    assert_eq!(
        release::<Device>(key, address),
        0,
        "the C side gives back the one reference: the device dies"
    );
    assert!(weak.upgrade().is_none(), "a dead device is not found");
    for at in 0..QUARANTINE {
        let passing = serve(key, Device(5), Vec::new(), device_interfaces).expect("served");
        assert_ne!(
            passing.address(),
            address,
            "word reused at {at}, inside its quarantine"
        );
    }
    let later = serve(key, Device(6), Vec::new(), device_interfaces).expect("served");
    assert_eq!(
        later.address(),
        address,
        "the word holds a later device of the same type"
    );
    assert!(
        weak.upgrade().is_none(),
        "the dead device's weak handle finds nothing, never the later device"
    );
    assert_eq!(
        add_reference::<Device>(key, address),
        2,
        "and the later device holds only its own reference and this one"
    );
    assert_eq!(release::<Device>(key, address), 1);
    drop(later);
}

/// An index's chunk and place in it: the first and last index of each chunk in it, the first index past the last chunk
/// in none.
#[test]
fn each_index_is_located_in_its_chunk() {
    assert_eq!(locate(0), Some((0, 0)));
    for chunk in 1..CHUNKS {
        assert_eq!(
            locate(chunk_start(chunk)),
            Some((chunk, 0)),
            "the first index of chunk {chunk}"
        );
        assert_eq!(
            locate(chunk_start(chunk) - 1),
            Some((chunk - 1, (FIRST_CHUNK << (chunk - 1)) - 1)),
            "the last index of chunk {}",
            chunk - 1
        );
    }
    assert_eq!(
        locate(chunk_start(CHUNKS) - 1),
        Some((CHUNKS - 1, (FIRST_CHUNK << (CHUNKS - 1)) - 1)),
        "the last index of the last chunk"
    );
    assert_eq!(locate(chunk_start(CHUNKS)), None, "past the last chunk");
}

/// A table of its own, its words claimed from the first into its third chunk (its second in the small table): each
/// word's address gives back its index, at the first and last word of each chunk too; an address 1 to 7 bytes inside a
/// word, one word past each chunk and one word before the first give none.
#[test]
fn an_address_is_a_word_only_at_its_start_and_inside_its_chunk() {
    let own = own_table();
    let last = CHUNKS.min(3) - 1;
    let claimed = chunk_start(last) + 1;
    for expected in 0..claimed {
        assert_eq!(
            own.claim(table(3)),
            Some(expected),
            "words are claimed in order"
        );
    }
    let address = |index: usize| own.address(index).expect("a claimed word").get();
    let ours = |at: usize| (0..claimed).any(|index| address(index) == at);
    let mut words = vec![0, 1];
    for chunk in 1..=last {
        words.extend([chunk_start(chunk) - 1, chunk_start(chunk)]);
    }
    words.push(chunk_start(1) + 1);
    for index in words {
        assert_eq!(
            own.index(address(index)),
            Some(index),
            "word {index}'s own address"
        );
        for inside in 1..WORD {
            assert_eq!(
                own.index(address(index) + inside),
                None,
                "{inside} bytes inside word {index}"
            );
        }
    }
    for chunk in 0..last {
        let past = address(chunk_start(chunk + 1) - 1) + WORD;
        if !ours(past) {
            assert_eq!(own.index(past), None, "one word past chunk {chunk}");
        }
    }
    let end = address(chunk_start(last)) + (FIRST_CHUNK << last) * WORD;
    if !ours(end) {
        assert_eq!(
            own.index(end),
            None,
            "one word past chunk {last}, the last made"
        );
    }
    let before = address(0) - WORD;
    if !ours(before) {
        assert_eq!(own.index(before), None, "one word before the first chunk");
    }
}

/// Through every entry that takes an address: one 1 to 7 bytes inside one of our objects is no object, and changes no
/// count; the object's own address finds it, its record and its one reference.
#[test]
fn an_address_inside_one_of_our_objects_is_none_at_every_entry() {
    let _serial = serial();
    let served = edge(7);
    let address = served.address();
    for inside in 1..WORD {
        assert_eq!(
            answers(address + inside),
            NONE,
            "{inside} bytes inside the object"
        );
    }
    assert_eq!(
        answers(address),
        (Some(7), true, 2, 1, Some(7), true),
        "the object's own address, holding one reference"
    );
    let unknown =
        query::<Edge>(GlueKey::OWN, address, &IID_IUNKNOWN).map(|queried| queried.address());
    assert_eq!(
        unknown,
        Some(address),
        "IUnknown is answered by the object's own address (COM's identity)"
    );
    drop(served);
    assert_eq!(answers(address), NONE, "the dead object");
}

/// With objects alive in two chunks (served until one is the first of a chunk after the first): the address one word
/// past the chunk before is no object at any entry, never the first object of the next chunk, which keeps its one
/// reference; that object's own address finds it.
#[test]
fn the_address_past_a_chunk_is_none_at_every_entry() {
    let _serial = serial();
    let mut held = Vec::new();
    let (start, first) = loop {
        let served = edge(9);
        let index = served.index;
        let at_start = (1..CHUNKS).find(|&chunk| index == chunk_start(chunk));
        held.push(served);
        if let Some(chunk) = at_start {
            break (
                chunk_start(chunk),
                held.last().expect("just served").address(),
            );
        }
        assert!(
            held.len() <= chunk_start(CHUNKS),
            "the table filled before an object was the first of a chunk"
        );
    };
    let past = OBJECTS.address(start - 1).expect("the chunk before").get() + WORD;
    if past != first {
        assert_eq!(
            answers(past),
            NONE,
            "one word past the chunk before index {start}"
        );
    }
    assert_eq!(
        answers(first),
        (Some(9), true, 2, 1, Some(9), true),
        "the first object of the next chunk, holding one reference"
    );
    drop(held);
}

/// A word holding an object takes no other: `install` gives the second entry back, and the word keeps the first and its
/// generation.
#[test]
fn a_taken_word_takes_no_other_object() {
    let own = own_table();
    let index = own.claim(table(3)).expect("a word");
    let first: Entry = Arc::new(1_u32);
    let generation = own.install(index, first).expect("a free word");
    let second: Entry = Arc::new(2_u32);
    let given_back = own.install(index, second).expect_err("a taken word");
    assert_eq!(
        given_back.downcast_ref::<u32>(),
        Some(&2),
        "the second entry is given back"
    );
    let slot = lock(own.slot(index).expect("its slot"));
    assert_eq!(
        slot.generation, generation,
        "the generation is the first object's"
    );
    assert_eq!(
        slot.entry
            .as_ref()
            .and_then(|entry| entry.downcast_ref::<u32>()),
        Some(&1),
        "the word holds the first"
    );
}

/// AddRef of an object whose count reached zero (its last Release under way, its other words not yet emptied) adds no
/// reference and answers 0; of one holding a reference, it adds one and answers the new count.
#[test]
fn an_object_whose_count_reached_zero_takes_no_reference() {
    let served = Served {
        value: Some(Edge(1)),
        references: AtomicU32::new(0),
        record: Vec::new(),
        interfaces: edge_interfaces,
        first: (0, table(3)),
        others: Mutex::default(),
    };
    assert_eq!(add(&served), 0);
    assert_eq!(served.references.load(Ordering::Relaxed), 0, "still none");
    served.references.store(1, Ordering::Relaxed);
    assert_eq!(add(&served), 2);
    assert_eq!(served.references.load(Ordering::Relaxed), 2);
}

/// An object whose count is zero while its word still holds it (its last Release under way on another thread, as when
/// one of its other words is found before they are emptied) takes and gives back no reference at any entry: counted and
/// queried none, AddRef and Release 0, a `Weak` of it none, and its word keeps it. Its count given back, it answers again.
#[test]
fn an_object_whose_count_is_zero_takes_and_gives_no_reference() {
    let _serial = serial();
    let served = edge(11);
    let address = served.address();
    let weak = served.weak();
    let found = object::<Edge>(GlueKey::OWN, address).expect("the object");
    found.references.store(0, Ordering::Relaxed);
    assert_eq!(
        answers(address),
        (Some(11), false, 0, 0, Some(11), false),
        "no reference taken or given back"
    );
    assert!(weak.upgrade().is_none(), "its `Weak` finds none");
    assert_eq!(found.references.load(Ordering::Relaxed), 0, "still none");
    found.references.store(1, Ordering::Relaxed);
    drop(found);
    assert_eq!(
        answers(address),
        (Some(11), true, 2, 1, Some(11), true),
        "its count given back, it answers again"
    );
    drop(served);
    assert_eq!(answers(address), NONE, "and dies at its last Release");
}

/// A `Found` of an object that died while it was held makes no `Weak`, and once the object's word holds a later object
/// of the same type, still none: never a handle of the later object.
#[test]
fn a_dead_objects_found_never_makes_a_weak_of_the_later_object_in_its_word() {
    let _serial = serial();
    let key = GlueKey::OWN;
    let kept = serve(key, Kept(1), Vec::new(), kept_interfaces).expect("served");
    let found = object::<Kept>(key, kept.address()).expect("the object");
    let address = kept.into_address().get();
    assert_eq!(
        release::<Kept>(key, address),
        0,
        "the C side gives back the one reference: the object dies"
    );
    assert!(
        found.weak().is_none(),
        "a dead object's word holds it no more"
    );
    for at in 0..QUARANTINE {
        let passing = serve(key, Kept(2), Vec::new(), kept_interfaces).expect("served");
        assert_ne!(
            passing.address(),
            address,
            "word reused at {at}, inside its quarantine"
        );
    }
    let later = serve(key, Kept(3), Vec::new(), kept_interfaces).expect("served");
    assert_eq!(
        later.address(),
        address,
        "the word holds a later object of the same type"
    );
    assert!(
        found.weak().is_none(),
        "the dead object's found handle makes no handle of the later object"
    );
    assert_eq!(
        found.value().0,
        1,
        "and still holds the dead object's value"
    );
    drop(found);
    drop(later);
}

/// QueryInterface with a null result pointer answers E_POINTER and makes no reference: the object's one reference is
/// still its only one, so that one Release ends it.
#[test]
fn query_interface_through_a_null_result_answers_e_pointer_and_makes_no_reference() {
    let _serial = serial();
    let key = GlueKey::OWN;
    let address = serve(key, Kept(9), Vec::new(), kept_interfaces)
        .expect("served")
        .into_address()
        .get();
    let iid = crate::guid_bytes(&IID_IUNKNOWN);
    let entry = ENTRY_POINTS[4].query_interface;
    #[expect(
        unsafe_code,
        reason = "a test standing for the C side's call of IUnknown::QueryInterface"
    )]
    // SAFETY: the address of one of our objects, a GUID of ours readable for the call, and a null result pointer, which
    // the entry refuses before writing through it.
    let status = unsafe {
        entry(
            core::ptr::with_exposed_provenance_mut(address),
            iid.as_ptr(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(status, E_POINTER.0, "a null result pointer");
    assert_eq!(
        release::<Kept>(key, address),
        0,
        "no reference was made: the one Release ends the object"
    );
    assert!(object::<Kept>(key, address).is_none());
}

/// At the last Release, the value's drop and both of the record's parts' drops panic: each is caught alone, Release
/// answers 0, the object is counted dead and its words are free, and each dropped once.
#[test]
fn a_panicking_drop_at_the_last_release_leaves_the_counts_right() {
    let _serial = serial();
    let key = GlueKey::OWN;
    let (living, exploded) = (alive(), EXPLODED.load(Ordering::SeqCst));
    let record: Record = vec![Box::new(Exploding), Box::new(Exploding)];
    let address = serve(key, Exploding, record, exploding_interfaces)
        .expect("served")
        .into_address()
        .get();
    assert_eq!(alive(), living + 1);
    assert_eq!(
        release::<Exploding>(key, address),
        0,
        "the last Release answers 0"
    );
    assert_eq!(alive(), living, "the object is counted dead");
    assert_eq!(
        EXPLODED.load(Ordering::SeqCst),
        exploded + 3,
        "the value and the record's two parts each dropped once"
    );
    assert!(
        object::<Exploding>(key, address).is_none(),
        "its word holds it no more"
    );
    assert_eq!(add_reference::<Exploding>(key, address), 0);
}

/// A value no word is found for (its kind answers no IUnknown) is dropped with its record's two parts, each alone and
/// each panic caught.
#[test]
fn a_value_refused_a_word_drops_and_its_panic_is_caught() {
    let _serial = serial();
    let (living, exploded) = (alive(), EXPLODED.load(Ordering::SeqCst));
    let record: Record = vec![Box::new(Exploding), Box::new(Exploding)];
    assert!(
        serve(GlueKey::OWN, Exploding, record, |_| None).is_none(),
        "no IUnknown, no object"
    );
    assert_eq!(
        EXPLODED.load(Ordering::SeqCst),
        exploded + 3,
        "the value and the record's two parts each dropped once"
    );
    assert_eq!(alive(), living, "nothing was served");
}

/// A panic whose payload's own drop panics: `guarded` answers its failure and never drops the payload (a drop that
/// panicked there would escape the guard into C).
#[test]
fn a_panic_payload_whose_drop_panics_does_not_escape_the_guard() {
    let _serial = serial();
    let exploded = EXPLODED.load(Ordering::SeqCst);
    let answer = guarded(7_u32, || std::panic::panic_any(Exploding));
    assert_eq!(answer, 7, "the failure answer");
    assert_eq!(
        EXPLODED.load(Ordering::SeqCst),
        exploded,
        "the payload was never dropped"
    );
}

/// Lendings still recorded when their object dies (two subresources mapped, never unmapped) each hold an implementation's
/// value whose drop panics: each drops alone and caught.
#[test]
fn lendings_left_at_the_objects_death_drop_one_by_one() {
    let _serial = serial();
    let exploded = EXPLODED.load(Ordering::SeqCst);
    let lendings = crate::Lendings::default();
    for subresource in [0, 1] {
        lendings
            .reserve(subresource)
            .expect("free")
            .settle(Box::new(Exploding));
    }
    drop(lendings);
    assert_eq!(
        EXPLODED.load(Ordering::SeqCst),
        exploded + 2,
        "both lent values dropped once"
    );
}
