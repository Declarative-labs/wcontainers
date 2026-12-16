wcontainers_byte_source_conformance::tests!(wcontainers_chain::Chain(
    &[u8::MAX; size_of::<u8>()][..],
    &[u8::MAX; size_of::<u64>()][..]
));
