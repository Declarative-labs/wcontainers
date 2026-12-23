#![no_std]

use thiserror::Error;
use wcontainers_volatile_bytes::VolatileBytesMut;

#[allow(reviewable::trait_not_verified, reason = "the contract is not written yet")]
pub trait RandomSource {
    /// Fills the bytes with random bytes, and leaves them unspecified after an error.
    fn fill_random_bytes<Bytes: VolatileBytesMut>(
        &self,
        into: &mut Bytes,
        memory_writer: &mut Bytes::MemoryWriter,
    ) -> Result<(), FillRandomBytesError>;
}

#[allow(reviewable::trait_not_verified, reason = "the contract is not written yet")]
pub trait StandaloneRandomSource: RandomSource {
    type Config;

    fn new(config: Self::Config) -> Self;
}

#[derive(Debug, Error, PartialEq)]
pub enum FillRandomBytesError {
    #[error("the machine has no source of random bytes")]
    NoSource,
    #[error("the source has not gathered enough randomness yet")]
    NotReady,
    #[error("the source failed before it had filled the bytes")]
    SourceFailed,
}
