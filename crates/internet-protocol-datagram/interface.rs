#![no_std]

use thiserror::Error;
use vstd::prelude::*;
use wcontainers_internet_protocol_address::IpAddress;
// VERUS: a build without Verus has no spec functions, so no import can name one: the crate is imported whole.
use wcontainers_internet_protocol_address::*;

verus! {

// https://www.rfc-editor.org/rfc/rfc791#:~:text=indicates%20the%20next%20level%20protocol
/// The number that an IP header names the upper-layer protocol of its datagram by.
#[derive(Clone, Copy)]
pub struct ProtocolNumber(pub u8);

/// A datagram with the fields that an upper-layer protocol fixes; the host fills in the rest of its IP header.
pub ghost struct InternetProtocolDatagram {
    pub source: IpAddress,
    pub destination: IpAddress,
    pub protocol: ProtocolNumber,
    pub payload: Seq<u8>,
}

#[derive(Debug, Error, PartialEq)]
#[verifier::external_derive]
#[error("the bytes are malformed datagrams")]
pub struct MalformedDatagramError;

/// The datagrams, in order, that the bytes are one after another, if they are such datagrams.
pub open spec fn datagrams_of(bytes: Seq<u8>) -> Option<Seq<InternetProtocolDatagram>> {
    if exists|datagrams: Seq<InternetProtocolDatagram>| #[trigger] are_bytes_of(datagrams, bytes) {
        Some(
            choose|datagrams: Seq<InternetProtocolDatagram>| #[trigger]
                are_bytes_of(datagrams, bytes),
        )
    } else {
        None
    }
}

/// Whether the bytes are those of the datagrams one after another, each with a payload that the length field of its version can count.
pub open spec fn are_bytes_of(datagrams: Seq<InternetProtocolDatagram>, bytes: Seq<u8>) -> bool {
    &&& forall|index: int|
        0 <= index < datagrams.len() ==> #[trigger] datagrams[index].payload.len()
            <= maximum_payload_length(datagrams[index].source)
    &&& datagrams.fold_left(
        Seq::empty(),
        |before: Seq<u8>, datagram: InternetProtocolDatagram| before + datagram_bytes(datagram),
    ) == bytes
}

// https://www.rfc-editor.org/rfc/rfc791#section-3.1
pub const HEADER_LENGTH_V4: u16 = 20;

/// The most bytes that the payload of a datagram from the source can have: what the length field of its version counts.
// https://www.rfc-editor.org/rfc/rfc791#section-3.1
// https://www.rfc-editor.org/rfc/rfc8200#section-3
pub open spec fn maximum_payload_length(source: IpAddress) -> nat {
    match source {
        IpAddress::V4(_) => (u16::MAX - HEADER_LENGTH_V4) as nat,
        IpAddress::V6 { .. } => u16::MAX as nat,
    }
}

pub open spec fn datagram_bytes(datagram: InternetProtocolDatagram) -> Seq<u8> {
    ip_address_bytes(datagram.source) + ip_address_bytes(datagram.destination) + seq![
        datagram.protocol.0,
    ] + u16_network_order_bytes(datagram.payload.len() as u16) + datagram.payload
}

/// The bytes of the address as an IP header carries them.
pub open spec fn header_address_bytes(address: IpAddress) -> Seq<u8> {
    match address {
        IpAddress::V4(bytes) => bytes@,
        IpAddress::V6 { bytes, .. } => bytes@,
    }
}

/// The bytes that a checksum above IP covers first (https://www.rfc-editor.org/rfc/rfc768, https://www.rfc-editor.org/rfc/rfc8200#section-8.1).
pub open spec fn pseudo_header(
    source: IpAddress,
    destination: IpAddress,
    protocol: ProtocolNumber,
    length: nat,
) -> Seq<u8> {
    match source {
        IpAddress::V4(_) => header_address_bytes(source) + header_address_bytes(destination)
            + u16_network_order_bytes(protocol.0 as u16) + u16_network_order_bytes(length as u16),
        IpAddress::V6 { .. } => header_address_bytes(source) + header_address_bytes(destination)
            + u32_network_order_bytes(length as u32) + u32_network_order_bytes(protocol.0 as u32),
    }
}

/// The 16-bit words of the bytes, the last padded with a zero byte.
pub open spec fn words(bytes: Seq<u8>) -> Seq<u16> {
    let word_length = (u16::BITS / u8::BITS) as int;
    Seq::new(
        ((bytes.len() + word_length - 1) / word_length) as nat,
        |index: int|
            {
                let high = bytes[word_length * index];
                let low = if word_length * index + 1 < bytes.len() {
                    bytes[word_length * index + 1]
                } else {
                    u8::MIN
                };
                (high as u16 * (u8::MAX as u16 + 1) + low as u16) as u16
            },
    )
}

/// The sum of the two in one's complement, with the carry added back.
pub open spec fn ones_complement_add(sum: u16, word: u16) -> u16 {
    if sum as nat + word as nat > u16::MAX as nat {
        (sum as nat + word as nat - u16::MAX as nat) as u16
    } else {
        (sum as nat + word as nat) as u16
    }
}

/// The checksum of https://www.rfc-editor.org/rfc/rfc1071 over the bytes.
pub open spec fn internet_checksum(bytes: Seq<u8>) -> u16 {
    (u16::MAX - ones_complement_sum(bytes)) as u16
}

/// The sum in one's complement of the 16-bit words of the bytes.
pub open spec fn ones_complement_sum(bytes: Seq<u8>) -> u16 {
    words(bytes).fold_left(u16::MIN, |sum: u16, word: u16| ones_complement_add(sum, word))
}

} // verus!
