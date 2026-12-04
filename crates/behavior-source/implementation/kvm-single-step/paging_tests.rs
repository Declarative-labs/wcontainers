//! The entries the guest's translation tables hold and the pages a state's tables take, against Arm's VMSAv8-64 stage 1
//! descriptors for a 4 KiB granule and four levels: the bit numbers and the span of each level are written out here
//! from the architecture, not read from the code.

use std::borrow::Cow;
use wcontainers_processor_architecture::{MemoryDelta, ProcessorArchitecture};
use wcontainers_processor_architecture_arm64::{
    Arm64, DataAccess, InstructionFetch, PagePermission, User,
};

use crate::{
    MappedRange, RESIDENT_ROOM, UNMAPPED_TABLES, count_guest_pages, count_resident_pages,
    count_tables, to_canonical_address, to_page_entry, to_table_entry, to_unmapped_entry,
    unmapped_table,
};

/// Bit 0: the descriptor is valid.
pub(crate) const VALID: u64 = 1;
/// Bit 1: a table descriptor above the last level, a page descriptor at it.
pub(crate) const TABLE_OR_PAGE: u64 = 1 << 1;
/// AP[1], bit 6: EL0 may access.
pub(crate) const EL0_ACCESS: u64 = 1 << 6;
/// AP[2], bit 7: read-only.
pub(crate) const READ_ONLY: u64 = 1 << 7;
/// SH[1:0], bits 9:8, 0b11: inner shareable.
pub(crate) const INNER_SHAREABLE: u64 = 0b11 << 8;
/// AF, bit 10: accessed.
pub(crate) const ACCESSED: u64 = 1 << 10;
/// nG, bit 11: not global.
pub(crate) const NOT_GLOBAL: u64 = 1 << 11;
/// PXN, bit 53: EL1 may not execute.
pub(crate) const PXN: u64 = 1 << 53;
/// UXN, bit 54: EL0 may not execute.
pub(crate) const UXN: u64 = 1 << 54;

const KIB_4: u64 = 0x1000;
const MIB_2: u64 = 0x20_0000;
const GIB_1: u64 = 0x4000_0000;
const GIB_512: u64 = 0x80_0000_0000;

/// A page descriptor: the frame, valid, a page, attribute index 0 (bits 4:2, normal memory), inner shareable,
/// accessed, not global so that its translations carry the slot's ASID, never executable at EL1; AP[2:1] 00 where EL0
/// has no access, 01 read and write, 11 read only; UXN where EL0 may not execute.
#[test]
fn a_page_entry_holds_the_descriptor_bits_of_its_permission() {
    let frame = 0x4321_5000;
    let always = VALID | TABLE_OR_PAGE | INNER_SHAREABLE | ACCESSED | NOT_GLOBAL | PXN;
    for (data_access, access_bits) in [
        (DataAccess::Forbidden, 0),
        (DataAccess::ReadWrite, EL0_ACCESS),
        (DataAccess::ReadOnly, EL0_ACCESS | READ_ONLY),
    ] {
        for (instruction_fetch, fetch_bits) in [
            (InstructionFetch::Forbidden, UXN),
            (InstructionFetch::Allowed, 0),
        ] {
            assert_eq!(
                to_page_entry(frame, data_access, instruction_fetch),
                frame | always | access_bits | fetch_bits,
                "{data_access:?} {instruction_fetch:?}"
            );
        }
    }
}

/// A table descriptor is the next table's address with bits 1:0 set; the way an unmapped address takes ends at an
/// invalid last-level entry (0), through one table of each level below the top, on consecutive pages from
/// `UNMAPPED_TABLES`.
#[test]
fn an_unmapped_address_leads_to_an_invalid_last_level_entry() {
    assert_eq!(to_table_entry(0x1234_5000), 0x1234_5003);
    for (level, table) in [
        (1, UNMAPPED_TABLES),
        (2, UNMAPPED_TABLES + KIB_4),
        (3, UNMAPPED_TABLES + 2 * KIB_4),
    ] {
        assert_eq!(unmapped_table(level), table, "level {level}");
    }
    assert_eq!(to_unmapped_entry(3), 0);
    assert_eq!(to_unmapped_entry(2), (UNMAPPED_TABLES + 2 * KIB_4) | 0b11);
    assert_eq!(to_unmapped_entry(1), (UNMAPPED_TABLES + KIB_4) | 0b11);
    assert_eq!(to_unmapped_entry(0), UNMAPPED_TABLES | 0b11);
}

fn mapped(ranges: &[(u64, u64)]) -> Vec<MappedRange> {
    ranges
        .iter()
        .map(|&(start, end)| MappedRange {
            addresses: start..end,
            data_access: DataAccess::ReadWrite,
            instruction_fetch: InstructionFetch::Forbidden,
        })
        .collect()
}

/// With a 4 KiB granule a level 3 table covers 2 MiB, a level 2 table 1 GiB and a level 1 table 512 GiB; the pages of
/// mapped ranges are a frame each and the tables of levels 1 to 3 they lie under, one table counted once however many
/// ranges lie under it.
#[test]
fn mapped_ranges_take_a_frame_a_page_and_each_table_they_lie_under() {
    // (ranges, tables of levels 1, 2 and 3, guest pages)
    let cases: [(&[(u64, u64)], [u64; 3], u64); 8] = [
        (&[(KIB_4, 2 * KIB_4)], [1, 1, 1], 4),
        // A range that ends where a table ends lies under that table alone.
        (&[(MIB_2 - KIB_4, MIB_2)], [1, 1, 1], 4),
        (&[(MIB_2 - KIB_4, MIB_2 + KIB_4)], [1, 1, 2], 6),
        (&[(KIB_4, 2 * KIB_4), (3 * KIB_4, 5 * KIB_4)], [1, 1, 1], 6),
        (&[(0, KIB_4), (GIB_1, GIB_1 + KIB_4)], [1, 2, 2], 7),
        (&[(GIB_512 - KIB_4, GIB_512 + KIB_4)], [2, 2, 2], 8),
        (&[(0, KIB_4), (2 * MIB_2, 2 * MIB_2 + KIB_4)], [1, 1, 2], 6),
        // The second range lies in the table the first one ends in, not the one it starts in.
        (
            &[
                (KIB_4, MIB_2 + KIB_4),
                (MIB_2 + 3 * KIB_4, MIB_2 + 4 * KIB_4),
            ],
            [1, 1, 2],
            512 + 1 + 4,
        ),
    ];
    for (ranges, tables, pages) in cases {
        let mapped = mapped(ranges);
        for (level, count) in (1..=3).zip(tables) {
            assert_eq!(
                count_tables(&mapped, level),
                count,
                "{ranges:?} level {level}"
            );
        }
        assert_eq!(count_guest_pages(&mapped), pages, "{ranges:?}");
    }
}

fn values(start: u64, length: u64) -> MemoryDelta<'static, Arm64<User>> {
    MemoryDelta::ValueAssignment {
        start,
        bytes: Cow::Owned(vec![0xA5; length as usize]),
    }
}

/// The resident pages a state needs are its guest pages and each page its values reach; none where its values reach
/// past the addresses a program can use (2^48) or the pages past the room left after the resident slot and top-level
/// table in the last 64 MiB (16382 pages).
#[test]
fn a_state_needs_its_guest_pages_and_each_page_its_values_reach() {
    let one_page = mapped(&[(KIB_4, 2 * KIB_4)]);
    assert_eq!(count_resident_pages(&[], &one_page), Some(4));
    // Four bytes across a page boundary reach two pages; empty values, inside a page or past the addressable ones, and
    // permissions reach none.
    let permission = MemoryDelta::PermissionAssignment {
        addresses: 0..KIB_4,
        permission: PagePermission::Unmapped,
    };
    assert_eq!(
        count_resident_pages(
            &[
                values(2 * KIB_4 - 2, 4),
                values(5 * KIB_4, 0),
                values(7 * KIB_4 + 3, 0),
                values(u64::MAX, 0),
                permission
            ],
            &one_page
        ),
        Some(6)
    );
    let end = 1 << 48;
    assert_eq!(Arm64::<User>::ADDRESSABLE.end, end);
    assert_eq!(count_resident_pages(&[values(end - 2, 2)], &[]), Some(1));
    assert_eq!(count_resident_pages(&[values(end - 1, 2)], &[]), None);
    assert_eq!(count_resident_pages(&[values(u64::MAX, 2)], &[]), None);
    assert_eq!(RESIDENT_ROOM, 16382);
    assert_eq!(
        count_resident_pages(&[values(0, RESIDENT_ROOM * KIB_4)], &[]),
        Some(RESIDENT_ROOM)
    );
    assert_eq!(
        count_resident_pages(&[values(0, RESIDENT_ROOM * KIB_4 + 1)], &[]),
        None
    );
}

/// A breakpoint register holds an address with bits 63:49 equal to bit 48.
#[test]
fn a_breakpoint_address_is_sign_extended_from_bit_48() {
    for (address, canonical) in [
        (0x0000_0000_0000_1000, 0x0000_0000_0000_1000),
        (0x0000_FFFF_FFFF_FFFC, 0x0000_FFFF_FFFF_FFFC),
        (0x0001_0000_0000_0000, 0xFFFF_0000_0000_0000),
        (0x7FFF_0000_0000_1234, 0xFFFF_0000_0000_1234),
        (0x8000_0000_0000_1234, 0x0000_0000_0000_1234),
        (0xFFFF_8000_0000_0000, 0xFFFF_8000_0000_0000),
    ] {
        assert_eq!(to_canonical_address(address), canonical, "{address:#x}");
    }
}
