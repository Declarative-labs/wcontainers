#![no_std]

use vstd::prelude::*;
use wcontainers_internet_protocol_address::IpAddress;
// VERUS: a build without Verus has no spec functions, so no import can name one: the crate is imported whole.
use wcontainers_internet_protocol_address::*;
use wcontainers_internet_protocol_datagram::*;

verus! {

/// An echo request or echo reply of the Internet Control Message Protocol, with the address of the other host.
pub ghost struct InternetControlMessageEcho {
    pub remote: IpAddress,
    pub sequence_number: u16,
    pub data: Seq<u8>,
}

pub open spec fn echo_bytes(echo: InternetControlMessageEcho) -> Seq<u8> {
    ip_address_bytes(echo.remote) + u16_network_order_bytes(echo.sequence_number)
        + u16_network_order_bytes(echo.data.len() as u16) + echo.data
}

// https://www.rfc-editor.org/rfc/rfc792
pub const PROTOCOL_NUMBER_V4: ProtocolNumber = ProtocolNumber(1);

// https://www.rfc-editor.org/rfc/rfc4443#section-1
pub const PROTOCOL_NUMBER_V6: ProtocolNumber = ProtocolNumber(58);

// https://www.rfc-editor.org/rfc/rfc792
pub const ECHO_REQUEST_V4: u8 = 8;

// https://www.rfc-editor.org/rfc/rfc792
pub const ECHO_REPLY_V4: u8 = 0;

// https://www.rfc-editor.org/rfc/rfc4443#section-4.1
pub const ECHO_REQUEST_V6: u8 = 128;

// https://www.rfc-editor.org/rfc/rfc4443#section-4.2
pub const ECHO_REPLY_V6: u8 = 129;

// https://www.rfc-editor.org/rfc/rfc792
pub const ECHO_CODE: u8 = 0;

// https://www.rfc-editor.org/rfc/rfc792
pub const ECHO_HEADER_LENGTH: u16 = 8;

/// The echo request type of the source's IP version.
pub open spec fn echo_request_type(source: IpAddress) -> u8 {
    match source {
        IpAddress::V4(_) => ECHO_REQUEST_V4,
        IpAddress::V6 { .. } => ECHO_REQUEST_V6,
    }
}

/// The echo reply type of the source's IP version.
pub open spec fn echo_reply_type(source: IpAddress) -> u8 {
    match source {
        IpAddress::V4(_) => ECHO_REPLY_V4,
        IpAddress::V6 { .. } => ECHO_REPLY_V6,
    }
}

/// The internet datagram that carries an echo message of the type from the source to the destination.
pub open spec fn echo_internet_datagram(
    source: IpAddress,
    destination: IpAddress,
    message_type: u8,
    identifier: u16,
    sequence_number: u16,
    data: Seq<u8>,
) -> InternetProtocolDatagram {
    let protocol = match source {
        IpAddress::V4(_) => PROTOCOL_NUMBER_V4,
        IpAddress::V6 { .. } => PROTOCOL_NUMBER_V6,
    };
    let after_checksum = u16_network_order_bytes(identifier) + u16_network_order_bytes(
        sequence_number,
    ) + data;
    let unchecked = seq![message_type, ECHO_CODE] + u16_network_order_bytes(u16::MIN)
        + after_checksum;
    let covered = match source {
        IpAddress::V4(_) => unchecked,
        IpAddress::V6 { .. } => pseudo_header(source, destination, protocol, unchecked.len())
            + unchecked,
    };
    InternetProtocolDatagram {
        source,
        destination,
        protocol,
        payload: seq![message_type, ECHO_CODE] + u16_network_order_bytes(internet_checksum(covered))
            + after_checksum,
    }
}

/// Whether the reply is the echo reply to the request, with its identifier, sequence number and data.
pub open spec fn answers(
    reply: InternetProtocolDatagram,
    request: InternetProtocolDatagram,
) -> bool {
    exists|identifier: u16, sequence_number: u16, data: Seq<u8>|
        {
            &&& request == echo_internet_datagram(
                request.source,
                request.destination,
                echo_request_type(request.source),
                identifier,
                sequence_number,
                data,
            )
            &&& #[trigger] echo_internet_datagram(
                request.destination,
                request.source,
                echo_reply_type(request.destination),
                identifier,
                sequence_number,
                data,
            ) == reply
        }
}

} // verus!
