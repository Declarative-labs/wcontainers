#![no_std]

use core::num::NonZeroU32;
use vstd::prelude::*;

verus! {

// VERUS: no description of `core::net::IpAddr` or `core::net::SocketAddr` in vstd, so the addresses are types of this crate.
#[derive(Clone, Copy)]
pub enum IpAddress {
    V4([u8; (u32::BITS / u8::BITS) as usize]),
    V6 { bytes: [u8; (u128::BITS / u8::BITS) as usize], scope_id: Option<NonZeroU32> },
}

#[derive(Clone, Copy)]
pub struct SocketAddress {
    pub ip: IpAddress,
    pub port: u16,
}

pub open spec fn ip_address_bytes(address: IpAddress) -> Seq<u8> {
    match address {
        IpAddress::V4(bytes) => seq![bytes@.len() as u8] + bytes@,
        IpAddress::V6 { bytes, scope_id } => seq![bytes@.len() as u8] + bytes@
            + u32_network_order_bytes(
            match scope_id {
                Some(scope_id) => scope_id@,
                None => u32::MIN,
            },
        ),
    }
}

pub open spec fn socket_address_bytes(address: SocketAddress) -> Seq<u8> {
    ip_address_bytes(address.ip) + u16_network_order_bytes(address.port)
}

// https://www.rfc-editor.org/rfc/rfc791#:~:text=resolved%20to%20the%20octet%20level
pub open spec fn u16_network_order_bytes(value: u16) -> Seq<u8> {
    seq![(value >> u8::BITS) as u8, value as u8]
}

pub open spec fn u32_network_order_bytes(value: u32) -> Seq<u8> {
    u16_network_order_bytes((value >> u16::BITS) as u16) + u16_network_order_bytes(value as u16)
}

// https://www.rfc-editor.org/rfc/rfc1122#section-3.2.1.3
pub const LOOPBACK_NETWORK_V4: u8 = 127;

// https://www.rfc-editor.org/rfc/rfc4291#section-2.5.3
pub const LOOPBACK_LAST_BYTE_V6: u8 = 1;

// https://www.rfc-editor.org/rfc/rfc1122#section-3.2.1.3
pub const THIS_NETWORK_V4: u8 = 0;

// https://www.rfc-editor.org/rfc/rfc5771#section-3
pub const MULTICAST_FIRST_V4: u8 = 224;

// https://www.rfc-editor.org/rfc/rfc5771#section-3
pub const MULTICAST_LAST_V4: u8 = 239;

// https://www.rfc-editor.org/rfc/rfc4291#section-2.7
pub const MULTICAST_FIRST_BYTE_V6: u8 = u8::MAX;

/// The form of an address: every address has exactly one.
// https://www.rfc-editor.org/rfc/rfc1122#section-3.2.1.3
// https://www.rfc-editor.org/rfc/rfc5771#section-3
// https://www.rfc-editor.org/rfc/rfc4291#section-2.5.2
// https://www.rfc-editor.org/rfc/rfc4291#section-2.5.3
// https://www.rfc-editor.org/rfc/rfc4291#section-2.7
pub enum AddressForm {
    /// Every byte is zero: the source of a host that does not know its own address yet.
    Unspecified,
    /// An IPv4 host on network 0, a destination no host sends to.
    ThisNetwork,
    Loopback,
    Multicast,
    /// Every byte of an IPv4 address is 255.
    LimitedBroadcast,
    Unicast,
}

pub open spec fn address_form(address: IpAddress) -> AddressForm {
    match address {
        IpAddress::V4(bytes) => {
            if forall|index: int|
                0 <= index < bytes@.len() ==> #[trigger] bytes@[index] == u8::MIN {
                AddressForm::Unspecified
            } else if bytes@.first() == THIS_NETWORK_V4 {
                AddressForm::ThisNetwork
            } else if bytes@.first() == LOOPBACK_NETWORK_V4 {
                AddressForm::Loopback
            } else if MULTICAST_FIRST_V4 <= bytes@.first() <= MULTICAST_LAST_V4 {
                AddressForm::Multicast
            } else if forall|index: int|
                0 <= index < bytes@.len() ==> #[trigger] bytes@[index] == u8::MAX {
                AddressForm::LimitedBroadcast
            } else {
                AddressForm::Unicast
            }
        },
        IpAddress::V6 { bytes, .. } => {
            if forall|index: int|
                0 <= index < bytes@.len() ==> #[trigger] bytes@[index] == u8::MIN {
                AddressForm::Unspecified
            } else if bytes@.last() == LOOPBACK_LAST_BYTE_V6 && forall|index: int|
                0 <= index < bytes@.len() - 1 ==> #[trigger] bytes@[index] == u8::MIN {
                AddressForm::Loopback
            } else if bytes@.first() == MULTICAST_FIRST_BYTE_V6 {
                AddressForm::Multicast
            } else {
                AddressForm::Unicast
            }
        },
    }
}

pub open spec fn is_same_version(first: IpAddress, second: IpAddress) -> bool {
    first is V4 == second is V4
}

/// An address of this machine; an IPv4 one has the length of the network prefix it is in.
// https://www.rfc-editor.org/rfc/rfc1122#section-3.2.1.3
// https://www.rfc-editor.org/rfc/rfc4632#section-3.1
// https://www.rfc-editor.org/rfc/rfc4291#section-2
#[derive(Clone, Copy)]
pub enum AssignedAddress {
    V4 { address: [u8; (u32::BITS / u8::BITS) as usize], prefix_length: u8 },
    V6 { bytes: [u8; (u128::BITS / u8::BITS) as usize], scope_id: Option<NonZeroU32> },
}

pub open spec fn assigned_ip_address(assigned: AssignedAddress) -> IpAddress {
    match assigned {
        AssignedAddress::V4 { address, .. } => IpAddress::V4(address),
        AssignedAddress::V6 { bytes, scope_id } => IpAddress::V6 { bytes, scope_id },
    }
}

// https://www.rfc-editor.org/rfc/rfc1122#section-3.2.1.3
pub const SHORTEST_HOST_NUMBER: u32 = 2;

/// The byte at the index of an IPv4 address with ones over the host number after the prefix.
pub open spec fn host_mask_byte(prefix_length: u8, index: int) -> u8 {
    let covered = prefix_length - u8::BITS * index;
    if covered >= u8::BITS {
        u8::MIN
    } else if covered <= 0 {
        u8::MAX
    } else {
        u8::MAX >> (covered as u8)
    }
}

/// Whether the address is the assigned address with its host number, of two bits or more, all ones, or all zeros in the non-standard form.
// https://www.rfc-editor.org/rfc/rfc1122#section-3.2.1.3
// https://www.rfc-editor.org/rfc/rfc1122#section-3.3.6
// https://www.rfc-editor.org/rfc/rfc1812#section-5.3.5
pub open spec fn is_directed_broadcast(assigned: AssignedAddress, address: IpAddress) -> bool {
    match (assigned, address) {
        (AssignedAddress::V4 { address, prefix_length }, IpAddress::V4(broadcast)) => {
            &&& prefix_length <= u32::BITS - SHORTEST_HOST_NUMBER
            &&& (forall|index: int|
                0 <= index < address@.len() ==> #[trigger] broadcast@[index] == address@[index]
                    | host_mask_byte(prefix_length, index)) || (forall|index: int|
                0 <= index < address@.len() ==> #[trigger] broadcast@[index] == address@[index]
                    & !host_mask_byte(prefix_length, index))
        },
        _ => false,
    }
}

} // verus!
