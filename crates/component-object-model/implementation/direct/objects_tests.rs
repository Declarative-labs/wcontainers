//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Release's count, and the generation a reference the glue holds is tied to: a program that over-releases an object,
//! so that it dies while the glue still holds references to it, cannot make the glue give back a reference of the later
//! object its word holds once the quarantine is over, and a `Weak` of a dead object never finds a later one.

use wcontainers_component_object_model::structures::Guid;

use super::{QUARANTINE, Table, add_reference, counted, object, release, serve};
use crate::IID_IUNKNOWN;
use crate::key::GlueKey;
use crate::unknown::{UnknownTable, unknown_table};

/// The value served, which tells the objects apart.
struct Probe(u32);

/// The value of the count test, of a table of its own, so that none of its words waits in the probe's quarantine.
struct Counting;

/// The value of the weak test, a device, of a table of its own: no other test's words wait in its quarantine.
struct Device(u32);

/// The probe's table, the count test's and the weak test's: each type's own.
static ENTRY_POINTS: [UnknownTable; 3] = [
    unknown_table::<Probe>(),
    unknown_table::<Counting>(),
    unknown_table::<Device>(),
];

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

/// A child holds its device as a `Weak` (the record's related and maker parts), and GetDevice answers by `upgrade`. The
/// C side over-releases the device, which dies while the child's `Weak` lives; once the device's word holds a later
/// device of the same type, the child's `Weak` still finds nothing: GetDevice answers no device, never the later one. A
/// `Weak` of an object that lives finds it, and stops finding it at its death, before any reuse.
#[test]
fn a_dead_devices_weak_never_finds_the_later_device_in_its_word() {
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
