//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Release's count, and the generation a reference the glue holds is tied to: a program that over-releases an object,
//! so that it dies while the glue still holds references to it, cannot make the glue give back a reference of the later
//! object its word holds once the quarantine is over.

use wcontainers_component_object_model::structures::Guid;

use super::{QUARANTINE, Table, add_reference, counted, object, release, serve};
use crate::IID_IUNKNOWN;
use crate::key::GlueKey;
use crate::unknown::{UnknownTable, unknown_table};

/// The value served, which tells the objects apart.
struct Probe(u32);

/// The value of the count test, of a table of its own, so that none of its words waits in the probe's quarantine.
struct Counting;

/// The probe's table and the count test's: each type's own.
static ENTRY_POINTS: [UnknownTable; 2] = [unknown_table::<Probe>(), unknown_table::<Counting>()];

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

/// Release answers the references left: two held, one given back leaves 1, the next 0 (the object dies), and a stale
/// address 0.
#[test]
fn release_answers_the_references_left() {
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
