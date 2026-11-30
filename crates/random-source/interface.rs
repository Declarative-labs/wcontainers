#![no_std]

use wcontainers_abi::HostError;
use wcontainers_volatile_bytes::VolatileBytesMut;

#[allow(reviewable::trait_not_verified, reason = "the contract is not written yet")]
pub trait RandomSource {
    fn fill_random_bytes(&self, into: &mut impl VolatileBytesMut) -> Result<(), HostError>;
}

#[allow(reviewable::trait_not_verified, reason = "the contract is not written yet")]
pub trait StandaloneRandomSource: RandomSource {
    type Config;

    fn new(config: Self::Config) -> Self;
}
