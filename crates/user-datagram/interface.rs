#![no_std]

use vstd::prelude::*;
use wcontainers_internet_protocol_address::SocketAddress;
// VERUS: a build without Verus has no spec functions, so no import can name one: the crate is imported whole.
use wcontainers_internet_protocol_address::*;
use wcontainers_internet_protocol_datagram::*;

verus! {

pub ghost struct UserDatagram {
    pub remote: SocketAddress,
    /// The source address to send from, none for the protocol to choose; as read, the specific-destination address.
    // https://www.rfc-editor.org/rfc/rfc1122#section-4.1.3.5
    pub local: Option<IpAddress>,
    pub payload: Seq<u8>,
}

pub open spec fn datagram_bytes(datagram: UserDatagram) -> Seq<u8> {
    socket_address_bytes(datagram.remote) + local_bytes(datagram.local) + u16_network_order_bytes(
        datagram.payload.len() as u16,
    ) + datagram.payload
}

pub open spec fn local_bytes(local: Option<IpAddress>) -> Seq<u8> {
    match local {
        Some(local) => ip_address_bytes(local),
        None => seq![u8::MIN],
    }
}

// https://www.rfc-editor.org/rfc/rfc768
pub const PROTOCOL_NUMBER: ProtocolNumber = ProtocolNumber(17);

// https://www.rfc-editor.org/rfc/rfc768
pub const DATAGRAM_HEADER_LENGTH: u16 = 8;

// https://www.rfc-editor.org/rfc/rfc768
pub const NO_CHECKSUM: u16 = 0;

/// The internet datagram that carries a datagram from the source to the destination, with the checksum in its field.
pub open spec fn user_datagram_internet_datagram(
    source: SocketAddress,
    destination: SocketAddress,
    payload: Seq<u8>,
    checksum: u16,
) -> InternetProtocolDatagram {
    InternetProtocolDatagram {
        source: source.ip,
        destination: destination.ip,
        protocol: PROTOCOL_NUMBER,
        payload: u16_network_order_bytes(source.port) + u16_network_order_bytes(destination.port)
            + u16_network_order_bytes((DATAGRAM_HEADER_LENGTH + payload.len()) as u16)
            + u16_network_order_bytes(checksum) + payload,
    }
}

/// The checksum that a sender puts in the field, where a computed zero goes as all ones.
pub open spec fn user_datagram_checksum(
    source: SocketAddress,
    destination: SocketAddress,
    payload: Seq<u8>,
) -> u16 {
    let computed = internet_checksum(
        pseudo_header(
            source.ip,
            destination.ip,
            PROTOCOL_NUMBER,
            (DATAGRAM_HEADER_LENGTH + payload.len()) as nat,
        ) + user_datagram_internet_datagram(source, destination, payload, NO_CHECKSUM).payload,
    );
    if computed == NO_CHECKSUM {
        u16::MAX
    } else {
        computed
    }
}

/// Whether the internet datagram carries the datagram with a checksum that a receiver accepts.
pub open spec fn carries_datagram(
    internet_datagram: InternetProtocolDatagram,
    source: SocketAddress,
    destination: SocketAddress,
    payload: Seq<u8>,
) -> bool {
    ||| internet_datagram == user_datagram_internet_datagram(
        source,
        destination,
        payload,
        user_datagram_checksum(source, destination, payload),
    )
    ||| destination.ip is V4 && internet_datagram == user_datagram_internet_datagram(
        source,
        destination,
        payload,
        NO_CHECKSUM,
    )
}

} // verus!
