use wcontainers_volatile_bytes::{ExtendableVolatileBytesMut, StandaloneVolatileBytes};
use wcontainers_volatile_bytes_reservation::ReservedBytes;
use wcontainers_volatile_bytes_shared_mapping::{Mapped, SharedMapping};

/// Returns all of a fresh anonymous reservation of the length.
fn reserved(length: usize) -> ReservedBytes<SharedMapping> {
    let mut bytes = ReservedBytes::new(SharedMapping::new(Mapped::anonymous(length).expect("the host maps memory")));
    assert!(bytes.set_length(length as u64).is_ok());
    bytes
}

wcontainers_volatile_bytes_conformance::tests!(reserved(u16::MAX as usize));
wcontainers_volatile_bytes_conformance::shared_tests!(reserved(u16::MAX as usize));
wcontainers_volatile_bytes_conformance::extendable_tests!(reserved(u16::MAX as usize), Some(u8::MIN));
