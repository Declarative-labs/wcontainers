//! The core identity's names: both registers in hexadecimal, as the baked samples are named.

use super::*;

/// A Neoverse V2's MIDR_EL1 and REVIDR_EL1, as the rented machine reads them, and a register of every digit.
const NEOVERSE_V2: CoreIdentity = CoreIdentity {
    main_id_register: 0x410f_d4f1,
    revision_id_register: 0x17,
};
const WIDE: CoreIdentity = CoreIdentity {
    main_id_register: 0x1_2345_6789,
    revision_id_register: 0xfedc_ba98_7654_3210,
};

/// The kind name holds each register in at least eight lowercase hexadecimal digits, zero-filled.
#[test]
fn the_kind_name_holds_both_registers_in_hexadecimal() {
    assert_eq!(NEOVERSE_V2.to_kind_name(), "midr-410fd4f1-revidr-00000017");
    assert_eq!(
        WIDE.to_kind_name(),
        "midr-123456789-revidr-fedcba9876543210"
    );
}

/// A baked identity names the type by its path and each register as a hexadecimal `u64` literal of at least eight
/// digits.
#[cfg(feature = "bake")]
#[test]
fn a_baked_identity_writes_each_register_in_hexadecimal() {
    use alloc::string::ToString;
    let env = databake::CrateEnv::default();
    assert_eq!(
        databake::Bake::bake(&NEOVERSE_V2, &env).to_string(),
        "wcontainers_processor_architecture_arm64 :: CoreIdentity { main_id_register : 0x410fd4f1u64 , revision_id_register : 0x00000017u64 , }"
    );
    assert_eq!(
        databake::Bake::bake(&WIDE, &env).to_string(),
        "wcontainers_processor_architecture_arm64 :: CoreIdentity { main_id_register : 0x123456789u64 , revision_id_register : 0xfedcba9876543210u64 , }"
    );
}
