wcontainers_byte_sink_conformance::tests!(wcontainers_slice::Slice(
    &mut [u8::MIN; size_of::<u64>()][..],
    u64::MIN..size_of::<u64>() as u64,
));
