//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Release's count, and the generation a reference the glue holds is tied to: a program that over-releases an object,
//! so that it dies while the glue still holds references to it, cannot make the glue give back a reference of the later
//! object its word holds once the quarantine is over, and a `Weak` of a dead object never finds a later one. An address
//! is one of our objects only at the start of a word inside a chunk: one 1 to 7 bytes inside a word, or one word past a
//! chunk, finds nothing at any entry.

use core::cell::Cell;
use core::hash::{Hash, Hasher};
use core::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use wcontainers_component_object_model::structures::Guid;

use super::{
    CHUNKS, Counted, Entry, FIRST_CHUNK, MOST_ALIKE, OBJECTS, ObjectTable, Record, Served, Table,
    add, add_reference, alive, counted, guarded, known, locate, lock, object, query, release,
    serve,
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

/// Each value of the types above is an object of its own: equal to no other value, hashed by its number.
fn distinct<T>(_: &T, _: &T) -> bool {
    false
}

impl PartialEq for Probe {
    fn eq(&self, other: &Probe) -> bool {
        distinct(self, other)
    }
}
impl Eq for Probe {}
impl Hash for Probe {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}
impl PartialEq for Counting {
    fn eq(&self, other: &Counting) -> bool {
        distinct(self, other)
    }
}
impl Eq for Counting {}
impl Hash for Counting {
    fn hash<H: Hasher>(&self, _: &mut H) {}
}
impl PartialEq for Device {
    fn eq(&self, other: &Device) -> bool {
        distinct(self, other)
    }
}
impl Eq for Device {}
impl Hash for Device {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}
impl PartialEq for Edge {
    fn eq(&self, other: &Edge) -> bool {
        distinct(self, other)
    }
}
impl Eq for Edge {}
impl Hash for Edge {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}
impl PartialEq for Kept {
    fn eq(&self, other: &Kept) -> bool {
        distinct(self, other)
    }
}
impl Eq for Kept {}
impl Hash for Kept {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}
impl PartialEq for Exploding {
    fn eq(&self, other: &Exploding) -> bool {
        distinct(self, other)
    }
}
impl Eq for Exploding {}
impl Hash for Exploding {
    fn hash<H: Hasher>(&self, _: &mut H) {}
}

/// The value of the two-faced test, of two tables of its own: IUnknown's, and `SECOND_FACE`'s.
struct Faced(u32);

impl PartialEq for Faced {
    fn eq(&self, other: &Faced) -> bool {
        distinct(self, other)
    }
}
impl Eq for Faced {}
impl Hash for Faced {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

/// An implementation's object as the identity tests see it: the object it is (`object`), and the hash it answers
/// (`bucket`), so that two objects may hash alike. Its `Hash` panics for `bucket` `PANICS`, its `PartialEq` panics when
/// either side's object is `PANICS`, and its `PartialEq` runs this thread's `ON_EQ` once first (taking it out).
struct Same {
    object: u32,
    bucket: u32,
}

/// The `bucket` or `object` of a `Same` whose `Hash` or `PartialEq` panics.
const PANICS: u32 = u32::MAX;

thread_local! {
    /// What the next `PartialEq` of a `Same` on this thread runs first.
    static ON_EQ: Cell<Option<fn()>> = const { Cell::new(None) };
}

/// How many times a `Same`'s `PartialEq` and `Hash` were asked.
static SAME_EQ: AtomicU32 = AtomicU32::new(0);
static SAME_HASH: AtomicU32 = AtomicU32::new(0);

impl PartialEq for Same {
    fn eq(&self, other: &Same) -> bool {
        SAME_EQ.fetch_add(1, Ordering::SeqCst);
        if let Some(first) = ON_EQ.with(Cell::take) {
            first();
        }
        assert!(
            self.object != PANICS && other.object != PANICS,
            "an implementation's PartialEq panics"
        );
        self.object == other.object
    }
}
impl Eq for Same {}
impl Hash for Same {
    fn hash<H: Hasher>(&self, state: &mut H) {
        SAME_HASH.fetch_add(1, Ordering::SeqCst);
        assert!(self.bucket != PANICS, "an implementation's Hash panics");
        self.bucket.hash(state);
    }
}

/// How many `Exploding` values have dropped.
static EXPLODED: AtomicU32 = AtomicU32::new(0);

impl Drop for Exploding {
    fn drop(&mut self) {
        EXPLODED.fetch_add(1, Ordering::SeqCst);
        panic!("an implementation's drop panics");
    }
}

/// The probe's table, the count test's, the weak test's and the address tests': each type's own.
static ENTRY_POINTS: [UnknownTable; 10] = [
    unknown_table::<Probe>(),
    unknown_table::<Counting>(),
    unknown_table::<Device>(),
    unknown_table::<Edge>(),
    unknown_table::<Kept>(),
    unknown_table::<Exploding>(),
    unknown_table::<Same>(),
    unknown_table::<Same>(),
    unknown_table::<Faced>(),
    unknown_table::<Faced>(),
];

/// Every test serves into the process's one table: each holds this while it runs, so that the chunk test knows that the
/// words it claims follow each other.
static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(PoisonError::into_inner)
}

/// How many later words of a table are given back before a word given back is used again, as the table is built to
/// hold them: 2^16, or 2^10 in the small-table build (a reference apart from `QUARANTINE`).
#[cfg(not(feature = "small-table"))]
const DOCUMENTED_QUARANTINE: usize = 65_536;
#[cfg(feature = "small-table")]
const DOCUMENTED_QUARANTINE: usize = 1_024;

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

/// The identity tests' kind, and a second kind of the same type (another table).
fn same_interfaces(interface: &Guid) -> Option<Table> {
    (*interface == IID_IUNKNOWN).then(|| table(6))
}

fn other_kind_interfaces(interface: &Guid) -> Option<Table> {
    (*interface == IID_IUNKNOWN).then(|| table(7))
}

/// The id of the two-faced test's second interface, which is of no header.
const SECOND_FACE: Guid = Guid {
    data1: 2,
    data2: 0,
    data3: 0,
    data4: [0; 8],
};

/// The two-faced test's kind: IUnknown's table, and another for `SECOND_FACE`.
fn faced_interfaces(interface: &Guid) -> Option<Table> {
    [(IID_IUNKNOWN, 8), (SECOND_FACE, 9)]
        .into_iter()
        .find(|(id, _)| id == interface)
        .map(|(_, which)| table(which))
}

/// A `Same` served as the identity tests' kind, handed to the C side: its address.
fn same(object: u32, bucket: u32) -> usize {
    serve(
        GlueKey::OWN,
        Same { object, bucket },
        Vec::new(),
        same_interfaces,
    )
    .expect("served")
    .into_address()
    .get()
}

/// The object a `Same` was served as: its number, and the references the C side holds (read by an AddRef given back).
fn same_state(address: usize) -> (Option<u32>, u32) {
    let key = GlueKey::OWN;
    let object = object::<Same>(key, address).map(|found| found.value().object);
    let references = add_reference::<Same>(key, address);
    release::<Same>(key, address);
    (object, references.saturating_sub(1))
}

fn chunk_start(chunk: usize) -> usize {
    FIRST_CHUNK * ((1 << chunk) - 1)
}

/// What every entry that takes an address answers for `address`, for an object of type `Edge` whose record holds a
/// `u32`: the value found, counted, the count AddRef answers, the count Release answers, and queried for
/// IUnknown.
fn answers(address: usize) -> (Option<u32>, bool, u32, u32, bool) {
    let key = GlueKey::OWN;
    // Each in a statement of its own, so that a reference one takes is given back before the next runs.
    let found = object::<Edge>(key, address).map(|found| found.value().0);
    let held = counted::<Edge>(key, address).is_some();
    let added = add_reference::<Edge>(key, address);
    let left = release::<Edge>(key, address);
    let queried = query::<Edge>(key, address, &IID_IUNKNOWN).is_some();
    (found, held, added, left, queried)
}

/// What every entry answers for an address that is no object of ours.
const NONE: (Option<u32>, bool, u32, u32, bool) = (None, false, 0, 0, false);

fn own_table() -> ObjectTable {
    ObjectTable {
        chunks: core::array::from_fn(|_| OnceLock::new()),
        unused: AtomicUsize::new(0),
        released: Mutex::default(),
    }
}

fn edge(part: u32) -> Counted {
    let record: Record = vec![Box::new(part)];
    serve(GlueKey::OWN, Edge(part), record, edge_interfaces).expect("served")
}

#[test]
fn release_answers_the_references_left() {
    // Release answers the references left: two held, one given back leaves 1, the next 0 (the object dies), and a stale
    // address 0.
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

#[test]
fn a_stale_reference_of_the_glue_never_gives_back_a_later_objects() {
    // The C side gives back two references, the glue's own among them, so the first object dies while the glue holds two
    // `Counted` of it. Once its word holds a later object, dropping those two gives back nothing of the later one: it
    // still has its one reference, and the value it was served with.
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
    for at in 0..DOCUMENTED_QUARANTINE {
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

#[test]
fn a_dead_devices_weak_never_finds_the_later_device_in_its_word() {
    // A child holds its device as a `Weak` (the record's related and maker parts), and GetDevice answers by `upgrade`. The
    // C side over-releases the device, which dies while the child's `Weak` lives; once the device's word holds a later
    // device of the same type, the child's `Weak` still finds nothing: GetDevice answers no device, never the later one. A
    // `Weak` of an object that lives finds it, and stops finding it at its death, before any reuse.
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
    for at in 0..DOCUMENTED_QUARANTINE {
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

#[test]
fn each_index_is_located_in_its_chunk() {
    // An index's chunk and place in it: the first and last index of each chunk in it, the first index past the last chunk
    // in none.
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

#[test]
fn an_address_is_a_word_only_at_its_start_and_inside_its_chunk() {
    // A table of its own, its words claimed from the first into its third chunk (its second in the small table): each
    // word's address gives back its index, at the first and last word of each chunk too; an address 1 to 7 bytes inside a
    // word, one word past each chunk and one word before the first give none.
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

#[test]
fn an_address_inside_one_of_our_objects_is_none_at_every_entry() {
    // Through every entry that takes an address: one 1 to 7 bytes inside one of our objects is no object, and changes no
    // count; the object's own address finds it, its record and its one reference.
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
        (Some(7), true, 2, 1, true),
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

#[test]
fn iunknown_asked_through_any_face_is_the_objects_first_word() {
    // COM's identity: QueryInterface for IUnknown answers one pointer for an object, through whichever of its interfaces
    // it is asked (https://learn.microsoft.com/windows/win32/api/unknwn/nf-unknwn-iunknown-queryinterface(refiid_void)).
    // The second face is a word of its own, found again through either.
    let _serial = serial();
    let key = GlueKey::OWN;
    let served = serve(key, Faced(3), Vec::new(), faced_interfaces).expect("served");
    let first = served.address();
    let asked = |through: usize, interface: &Guid| {
        query::<Faced>(key, through, interface).map(|queried| queried.address())
    };
    let second = asked(first, &SECOND_FACE).expect("the second face");
    let value = |through: usize| object::<Faced>(key, through).map(|found| found.value().0);
    assert_eq!(
        (
            [
                asked(second, &IID_IUNKNOWN),
                asked(first, &IID_IUNKNOWN),
                asked(second, &SECOND_FACE)
            ],
            value(second)
        ),
        ([Some(first), Some(first), Some(second)], Some(3)),
    );
}

#[test]
fn the_address_past_a_chunk_is_none_at_every_entry() {
    // With objects alive in two chunks (served until one is the first of a chunk after the first): the address one word
    // past the chunk before is no object at any entry, never the first object of the next chunk, which keeps its one
    // reference; that object's own address finds it.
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
        (Some(9), true, 2, 1, true),
        "the first object of the next chunk, holding one reference"
    );
    drop(held);
}

#[test]
fn a_taken_word_takes_no_other_object() {
    // A word holding an object takes no other: `install` gives the second entry back, and the word keeps the first and its
    // generation.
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

#[test]
fn an_object_whose_count_reached_zero_takes_no_reference() {
    // AddRef of an object whose count reached zero (its last Release under way, its other words not yet emptied) adds no
    // reference and answers 0; of one holding a reference, it adds one and answers the new count.
    let served = Served {
        value: Some(Edge(1)),
        references: AtomicU32::new(0),
        record: Vec::new(),
        interfaces: edge_interfaces,
        first: (0, table(3)),
        others: Mutex::default(),
        known: None,
    };
    assert_eq!(add(&served), 0);
    assert_eq!(served.references.load(Ordering::Relaxed), 0, "still none");
    served.references.store(1, Ordering::Relaxed);
    assert_eq!(add(&served), 2);
    assert_eq!(served.references.load(Ordering::Relaxed), 2);
}

#[test]
fn an_object_whose_count_is_zero_takes_and_gives_no_reference() {
    // An object whose count is zero while its word still holds it (its last Release under way on another thread, as when
    // one of its other words is found before they are emptied) takes and gives back no reference at any entry: counted and
    // queried none, AddRef and Release 0, a `Weak` of it none, and its word keeps it. Its count given back, it answers again.
    let _serial = serial();
    let served = edge(11);
    let address = served.address();
    let weak = served.weak();
    let found = object::<Edge>(GlueKey::OWN, address).expect("the object");
    found.references.store(0, Ordering::Relaxed);
    assert_eq!(
        answers(address),
        (Some(11), false, 0, 0, false),
        "no reference taken or given back"
    );
    assert!(weak.upgrade().is_none(), "its `Weak` finds none");
    assert_eq!(found.references.load(Ordering::Relaxed), 0, "still none");
    found.references.store(1, Ordering::Relaxed);
    drop(found);
    assert_eq!(
        answers(address),
        (Some(11), true, 2, 1, true),
        "its count given back, it answers again"
    );
    drop(served);
    assert_eq!(answers(address), NONE, "and dies at its last Release");
}

#[test]
fn a_dead_objects_found_never_makes_a_weak_of_the_later_object_in_its_word() {
    // A `Found` of an object that died while it was held makes no `Weak`, and once the object's word holds a later object
    // of the same type, still none: never a handle of the later object.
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
    for at in 0..DOCUMENTED_QUARANTINE {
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

#[test]
fn query_interface_through_a_null_result_answers_e_pointer_and_makes_no_reference() {
    // QueryInterface with a null result pointer answers E_POINTER and makes no reference: the object's one reference is
    // still its only one, so that one Release ends it.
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

#[test]
fn a_panicking_drop_at_the_last_release_leaves_the_counts_right() {
    // At the last Release, the value's drop and both of the record's parts' drops panic: each is caught alone, Release
    // answers 0, the object is counted dead and its words are free, and each dropped once.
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

#[test]
fn a_value_refused_a_word_drops_and_its_panic_is_caught() {
    // A value no word is found for (its kind answers no IUnknown) is dropped with its record's two parts, each alone and
    // each panic caught.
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

#[test]
fn a_panic_payload_whose_drop_panics_does_not_escape_the_guard() {
    // A panic whose payload's own drop panics: `guarded` answers its failure and never drops the payload (a drop that
    // panicked there would escape the guard into C).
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

#[test]
fn lendings_left_at_the_objects_death_drop_one_by_one() {
    // Lendings still recorded when their object dies (two subresources mapped, never unmapped) each hold an implementation's
    // value whose drop panics: each drops alone and caught.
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

#[test]
fn a_value_equal_to_a_living_objects_is_served_as_that_object() {
    // COM's identity (a getter hands back the pointer that was set, with a reference added): a value equal to one already
    // served, while that one lives, is served as that very object, one more reference on it; a value equal to none (another
    // object of the same hash, or an equal one of another kind) is a new object. Each serve asks the value's `Hash` once and
    // its `PartialEq` once per object of the same hash, type and kind. Once every reference is given back, an equal value is a
    // new object again, and nothing is left entered.
    let _serial = serial();
    let key = GlueKey::OWN;
    let (living, entered) = (alive(), known());
    let first = same(1, 10);
    assert_eq!(
        (alive(), known()),
        (living + 1, entered + 1),
        "one object, entered"
    );
    let (hashes, eqs) = (
        SAME_HASH.load(Ordering::SeqCst),
        SAME_EQ.load(Ordering::SeqCst),
    );
    let again = same(1, 10);
    assert_eq!(again, first, "an equal value is the object already served");
    assert_eq!(same_state(first), (Some(1), 2), "with a second reference");
    assert_eq!(
        (
            SAME_HASH.load(Ordering::SeqCst),
            SAME_EQ.load(Ordering::SeqCst)
        ),
        (hashes + 1, eqs + 1),
        "one Hash, one PartialEq"
    );
    let neighbor = same(2, 10);
    assert_eq!(
        same_state(neighbor),
        (Some(2), 1),
        "a value of the same hash, equal to none, is a new object"
    );
    assert_eq!(
        same(2, 10),
        neighbor,
        "and is found in turn among the two of its hash"
    );
    let other_kind = serve(
        key,
        Same {
            object: 1,
            bucket: 10,
        },
        Vec::new(),
        other_kind_interfaces,
    )
    .expect("served")
    .into_address()
    .get();
    assert_eq!(
        object::<Same>(key, other_kind).map(|found| found.value().object),
        Some(1)
    );
    assert_eq!(
        add_reference::<Same>(key, other_kind),
        2,
        "an equal value of another kind is a new object of its own"
    );
    assert_eq!(
        (
            release::<Same>(key, other_kind),
            release::<Same>(key, other_kind)
        ),
        (1, 0)
    );
    assert_eq!(
        (release::<Same>(key, first), release::<Same>(key, first)),
        (1, 0),
        "two references, two Releases"
    );
    assert_eq!(
        (
            release::<Same>(key, neighbor),
            release::<Same>(key, neighbor)
        ),
        (1, 0)
    );
    assert_eq!(
        (alive(), known()),
        (living, entered),
        "every object died and left"
    );
    let later = same(1, 10);
    assert_eq!(
        same_state(later),
        (Some(1), 1),
        "after its death an equal value is a new object, one reference"
    );
    assert_eq!(release::<Same>(key, later), 0);
}

#[test]
fn a_panicking_hash_or_eq_serves_a_new_object() {
    // An implementation's `Hash` that panics: the value is served as a new object, never entered (so never found again), and
    // the panic goes no further. A `PartialEq` that panics is an answer of not equal: a new object.
    let _serial = serial();
    let key = GlueKey::OWN;
    let (living, entered) = (alive(), known());
    let unhashed = same(1, PANICS);
    assert_eq!(
        (alive(), known()),
        (living + 1, entered),
        "served, never entered"
    );
    let second = same(1, PANICS);
    assert_eq!(
        same_state(second),
        (Some(1), 1),
        "an equal value whose Hash panics is a new object"
    );
    let refusing = same(PANICS, 11);
    let compared = same(PANICS, 11);
    assert_eq!(
        same_state(compared),
        (Some(PANICS), 1),
        "a PartialEq that panics is not equal: a new object"
    );
    for address in [unhashed, second, refusing, compared] {
        assert_eq!(release::<Same>(key, address), 0);
    }
    assert_eq!((alive(), known()), (living, entered));
}

#[test]
fn values_hashing_alike_are_compared_with_the_newest_few_only() {
    // Values whose `Hash` answers alike (legal, however slow): each is compared with the newest `MOST_ALIKE` objects of its
    // hash only, so that serving asks at most that many `PartialEq`s; the newest are found again, an older one is not.
    let _serial = serial();
    let key = GlueKey::OWN;
    let (living, entered) = (alive(), known());
    let served_count = 3 * MOST_ALIKE;
    let eqs = SAME_EQ.load(Ordering::SeqCst);
    let served: Vec<usize> = (0..served_count)
        .map(|object| same(u32::try_from(object).expect("small"), 20))
        .collect();
    // The i-th value (from 0) is compared with min(i, MOST_ALIKE) objects before it, none equal.
    let compared: usize = (0..served_count).map(|at| at.min(MOST_ALIKE)).sum();
    assert_eq!(
        compared, 632,
        "the sum worked out by hand: 0 + 1 + ... + 15 = 120, then 32 x 16 = 512 more"
    );
    assert_eq!(
        usize::try_from(SAME_EQ.load(Ordering::SeqCst) - eqs).expect("small"),
        compared,
        "each value asked against the newest objects of its hash only"
    );
    assert_eq!(
        (alive(), known()),
        (living + served_count, entered + MOST_ALIKE),
        "every value a new object, the newest entered"
    );
    let newest = u32::try_from(served_count - 1).expect("small");
    assert_eq!(
        same(newest, 20),
        served[served_count - 1],
        "the newest is found again"
    );
    let oldest = same(0, 20);
    assert_eq!(
        alive(),
        living + served_count + 1,
        "the oldest left the index: an equal value is a new object"
    );
    assert_eq!(
        same_state(oldest),
        (Some(0), 1),
        "of one reference, the first served keeping its own"
    );
    assert_eq!(same_state(served[0]), (Some(0), 1));
    for address in served
        .iter()
        .copied()
        .chain([served[served_count - 1], oldest])
    {
        release::<Same>(key, address);
    }
    assert_eq!((alive(), known()), (living, entered));
}

/// Values of distinct hashes are each found again however many are served: the cap is per hash.
#[test]
fn values_of_distinct_hashes_are_each_found_again() {
    let _serial = serial();
    let key = GlueKey::OWN;
    let (living, entered) = (alive(), known());
    let served_count = 3 * MOST_ALIKE;
    let served: Vec<usize> = (0..served_count)
        .map(|object| {
            let number = u32::try_from(object).expect("small");
            same(number, 100 + number)
        })
        .collect();
    assert_eq!(
        (alive(), known()),
        (living + served_count, entered + served_count),
        "every value entered under its own hash"
    );
    assert_eq!(
        same(0, 100),
        served[0],
        "the first served is found again after all the others"
    );
    assert_eq!(same_state(served[0]), (Some(0), 2));
    for address in served.iter().copied().chain([served[0]]) {
        release::<Same>(key, address);
    }
    assert_eq!((alive(), known()), (living, entered));
}

#[test]
fn of_two_equal_values_served_at_once_the_one_entered_first_is_the_object() {
    // Two servers of equal values at once serve one object, the one entered first. The implementation's `PartialEq`, asked
    // against an object of the same hash while one server looks, serves an equal value first (a re-entrant call: no lock
    // of the glue is held while it runs). That server, which looked before the other entered, finds the other's object
    // when it comes to enter its own: it hands that one out, a second reference on it, and its own new object dies.
    let _serial = serial();
    let key = GlueKey::OWN;
    let (living, entered) = (alive(), known());
    let neighbor = same(7, 12);
    static INNER: AtomicUsize = AtomicUsize::new(0);
    ON_EQ.with(|first| first.set(Some(|| INNER.store(same(8, 12), Ordering::SeqCst))));
    let eqs = SAME_EQ.load(Ordering::SeqCst);
    let outer = same(8, 12);
    let inner = INNER.load(Ordering::SeqCst);
    assert_ne!(inner, 0, "the re-entrant server ran");
    assert_eq!(
        outer, inner,
        "the object entered first is the one both hand out"
    );
    assert_eq!(same_state(outer), (Some(8), 2), "with both references");
    // The outer server asks its value against the neighbor (whose PartialEq serves the inner one, which asks the
    // neighbor too), then, entering, only against the object entered since its look: three asks in all.
    assert_eq!(
        SAME_EQ.load(Ordering::SeqCst) - eqs,
        3,
        "each object compared once by each server, the newer ones only after the look"
    );
    assert_eq!(
        (alive(), known()),
        (living + 2, entered + 2),
        "the later server's own object died, never entered"
    );
    for address in [outer, outer, neighbor] {
        release::<Same>(key, address);
    }
    assert_eq!((alive(), known()), (living, entered));
}
