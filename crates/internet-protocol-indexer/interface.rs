#![no_std]

use vstd::prelude::*;
use wcontainers_indexer::Indexer;
use wcontainers_internet_protocol_address::{AssignedAddress, IpAddress};
use wcontainers_internet_protocol_datagram::InternetProtocolDatagram;
// VERUS: a build without Verus has no spec functions, so no import can name one: the crate is imported whole.
use wcontainers_internet_protocol_address::*;

verus! {

/// The indexer of a link's datagrams, which provides a way to filter for datagrams that are for this instance.
// https://www.rfc-editor.org/rfc/rfc1122#section-3.2.1.3
pub trait InternetProtocolIndexer: Indexer<InternetProtocolDatagram> {
    /// The addresses that this instance has been assigned.
    spec fn addresses(config: Self::Config) -> Set<AssignedAddress>;

    /// The tag that is assigned to a datagram to discard it.
    spec fn discard_tag() -> Self::Tag;

    broadcast proof fn lemma_tags_for_this_instance(
        config: Self::Config,
        datagram: InternetProtocolDatagram,
    )
        ensures
            #![trigger Self::tags(config, datagram)]
            if is_for_this_instance(Self::addresses(config), datagram) {
                !Self::tags(config, datagram).contains(Self::discard_tag())
            } else {
                &&& Self::tags(config, datagram) == set![Self::discard_tag()]
                &&& Self::reads_without_view(datagram, Self::discard_tag())
            },
    ;
}

pub open spec fn is_assigned(addresses: Set<AssignedAddress>, address: IpAddress) -> bool {
    exists|assigned: AssignedAddress| #[trigger]
        addresses.contains(assigned) && assigned_ip_address(assigned) == address
}

/// Whether the address is one of this instance's or a loopback address.
pub open spec fn is_local(addresses: Set<AssignedAddress>, address: IpAddress) -> bool {
    is_assigned(addresses, address) || address_form(address) is Loopback
}

/// Whether the address is the limited broadcast address or the directed broadcast of a prefix of this instance.
// https://www.rfc-editor.org/rfc/rfc1122#section-3.3.6
pub open spec fn is_broadcast(addresses: Set<AssignedAddress>, address: IpAddress) -> bool {
    ||| address_form(address) is LimitedBroadcast
    ||| exists|assigned: AssignedAddress| #[trigger]
        addresses.contains(assigned) && is_directed_broadcast(assigned, address)
}

// https://www.rfc-editor.org/rfc/rfc4291#section-2.7
pub const MULTICAST_SCOPE_INDEX_V6: usize = 1;

// https://www.rfc-editor.org/rfc/rfc4291#section-2.7
pub const MULTICAST_SCOPE_BITS_V6: u8 = 4;

/// Whether the address is a multicast group, other than an IPv6 one of the reserved scope that every node drops.
// https://www.rfc-editor.org/rfc/rfc1122#section-3.2.1.3
// https://www.rfc-editor.org/rfc/rfc4291#section-2.7
pub open spec fn is_group(address: IpAddress) -> bool {
    &&& address_form(address) is Multicast
    &&& address matches IpAddress::V6 { bytes, .. } ==> bytes@[MULTICAST_SCOPE_INDEX_V6 as int] & (
    u8::MAX >> MULTICAST_SCOPE_BITS_V6) != u8::MIN
}

/// Whether this instance may send a datagram from the source to the destination.
// https://www.rfc-editor.org/rfc/rfc1122#section-3.2.1.3
pub open spec fn is_source(
    addresses: Set<AssignedAddress>,
    source: IpAddress,
    destination: IpAddress,
) -> bool {
    &&& address_form(source) is Unicast || address_form(source) is Loopback
    &&& !is_broadcast(addresses, source)
    &&& !(address_form(destination) is Unspecified || address_form(destination) is ThisNetwork)
    &&& is_same_version(source, destination)
    &&& if is_local(addresses, destination) {
        is_local(addresses, source)
    } else {
        is_assigned(addresses, source) && !(address_form(source) is Loopback)
    }
}

/// Whether a datagram from the source to the destination that arrives from the link is for this instance.
// https://www.rfc-editor.org/rfc/rfc1122#section-3.2.1.3
// https://www.rfc-editor.org/rfc/rfc1122#section-3.3.6
// https://www.rfc-editor.org/rfc/rfc2131#section-4.1
// https://www.rfc-editor.org/rfc/rfc4291#section-2.8
// https://www.rfc-editor.org/rfc/rfc4862#section-5.4.2
pub open spec fn is_arrival(
    addresses: Set<AssignedAddress>,
    source: IpAddress,
    destination: IpAddress,
) -> bool {
    &&& is_assigned(addresses, destination) || is_broadcast(addresses, destination) || is_group(
        destination,
    )
    &&& !(address_form(destination) is Loopback)
    &&& {
        ||| address_form(source) is Unicast && !is_broadcast(addresses, source)
        ||| address_form(source) is Unspecified && address_form(destination) is LimitedBroadcast
        ||| address_form(source) is Unspecified && source is V6 && is_group(destination)
    }
    &&& !is_local(addresses, source)
    &&& is_same_version(source, destination)
}

/// Whether the link may give the datagram to this instance: an arrival, or one that this instance sends to itself or to a group.
pub open spec fn is_for_this_instance(
    addresses: Set<AssignedAddress>,
    datagram: InternetProtocolDatagram,
) -> bool {
    let (source, destination) = (datagram.source, datagram.destination);
    is_arrival(addresses, source, destination) || is_source(addresses, source, destination) && (
    is_local(addresses, destination) || is_group(destination))
}

#[cfg_attr(verus_keep_ghost, verifier::broadcast_use_by_default_when_this_crate_is_imported)]
pub broadcast group group_internet_protocol_indexer_default {
    InternetProtocolIndexer::lemma_tags_for_this_instance,
}

} // verus!
