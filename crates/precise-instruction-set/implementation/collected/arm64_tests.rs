extern crate std;

use wcontainers_processor_architecture::ProcessorArchitecture;
use wcontainers_processor_architecture_arm64::{Arm64, User};

use crate::arm64::SAMPLES;

type Architecture = Arm64<User>;

/// Checks each baked ARM64 sample's core against its file name, its order against the listing, and each behavior.
#[test]
fn every_arm64_sample_holds_each_listed_instruction_with_a_known_behavior() {
    assert!(!SAMPLES.is_empty(), "no ARM64 sample is baked");
    for (file_name, sample) in SAMPLES {
        assert_eq!(sample.core.to_kind_name(), *file_name);
        assert!(
            sample
                .measurements
                .iter()
                .map(|(instruction, _)| *instruction)
                .eq(Architecture::list_instructions()),
            "sample {file_name} does not hold every instruction once in listed order"
        );
        for &(instruction, behavior) in sample.measurements {
            assert!(
                Architecture::list_known_behaviors(instruction).any(|known| known == behavior),
                "sample {file_name} gives {instruction:?} a behavior that is not a known one"
            );
        }
    }
}
