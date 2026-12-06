//! Runs the verified scenario on real threads: three cores, one address space, changes, a copy kept outside the range, the kernel's questions.
use std::sync::atomic::{AtomicU8, Ordering};

use wcontainers_address_space_software_memory_management_unit::scenario::{
    Reached, STORED_BYTE, three_cores_one_address_space,
};
use wcontainers_volatile_bytes::{SharedVolatileBytes, VolatileBytes, VolatileBytesMut};

const MEMORY_SIZE: usize = 0x3000;
const VIEW_SIZE: usize = 0x1000;
const RUNS: usize = 1000;

static MEMORY: [AtomicU8; MEMORY_SIZE] = [const { AtomicU8::new(0) }; MEMORY_SIZE];

/// A view of a range of one static array of atomic bytes.
#[derive(Clone, Copy)]
struct StaticBytes {
    start: usize,
    length: usize,
}

impl VolatileBytes for StaticBytes {
    fn len(&self) -> u64 {
        self.length as u64
    }

    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> Option<[u8; LENGTH]> {
        let offset = usize::try_from(offset).ok()?;
        if offset.checked_add(LENGTH)? > self.length {
            return None;
        }
        Some(std::array::from_fn(|index| {
            MEMORY[self.start + offset + index].load(Ordering::SeqCst)
        }))
    }
}

impl VolatileBytesMut for StaticBytes {
    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH]) -> bool {
        let Ok(offset) = usize::try_from(offset) else {
            return false;
        };
        if offset
            .checked_add(LENGTH)
            .is_none_or(|end| end > self.length)
        {
            return false;
        }
        for (index, byte) in bytes.into_iter().enumerate() {
            MEMORY[self.start + offset + index].store(byte, Ordering::SeqCst);
        }
        true
    }

    fn copy_from(
        &mut self,
        offset: u64,
        source: &Self,
        source_offset: u64,
        length: usize,
    ) -> usize {
        let mut count = 0;
        while count < length {
            match source.read_array_at::<1>(source_offset + count as u64) {
                Some(byte) if self.write_array_at(offset + count as u64, byte) => count += 1,
                _ => break,
            }
        }
        count
    }
}

impl SharedVolatileBytes for StaticBytes {
    fn narrow(&mut self, offset: u64, length: u64) -> Self {
        StaticBytes {
            start: self.start + offset as usize,
            length: length as usize,
        }
    }
}

#[test]
fn three_cores_on_three_threads_wait_for_rows_to_clear() {
    let mut most_questions = 0;
    let mut kept_copy_hits = 0;
    let mut fewest_hits = u64::MAX;
    let mut most_hits = 0;
    let started = std::time::Instant::now();
    for _ in 0..RUNS {
        MEMORY
            .iter()
            .for_each(|byte| byte.store(0, Ordering::SeqCst));
        let reached = three_cores_one_address_space(
            StaticBytes {
                start: 0,
                length: VIEW_SIZE,
            },
            StaticBytes {
                start: VIEW_SIZE,
                length: VIEW_SIZE,
            },
            StaticBytes {
                start: 2 * VIEW_SIZE,
                length: VIEW_SIZE,
            },
        );
        let Reached::Done {
            hits,
            kept_outside_range,
            kept_copy_hit,
            questions,
        } = reached
        else {
            panic!("the scenario stopped at {reached:?}");
        };
        assert!(hits >= 2, "the first core did not hit its copies");
        assert!(
            kept_outside_range,
            "the range invalidate dropped the copy outside the range"
        );
        kept_copy_hits += usize::from(kept_copy_hit);
        fewest_hits = fewest_hits.min(hits);
        most_hits = most_hits.max(hits);
        most_questions = most_questions.max(questions);
        assert_eq!(MEMORY[0].load(Ordering::SeqCst), STORED_BYTE);
    }
    println!(
        "most rounds of questions the kernel asked before every row cleared: {most_questions}"
    );
    println!(
        "attack: first core hits per scenario: fewest {fewest_hits}, most {most_hits}; 1000 scenarios took {:?}",
        started.elapsed()
    );
    println!(
        "runs whose store in the copy kept outside the range hit it: {kept_copy_hits} of {RUNS}"
    );
}
