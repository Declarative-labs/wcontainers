//! Words one bit apart: a test names a field of an encoding by its bits, as Arm's encoding diagram gives them, and
//! tries the word with each bit of that field changed alone.

/// `word` with each bit from `low` to `high` (both included) flipped in turn: each word that differs from it in one
/// bit of that field and in nothing else.
pub fn one_bit_apart(word: u32, low: u32, high: u32) -> Vec<u32> {
    (low..=high).map(|bit| word ^ (1 << bit)).collect()
}

/// Each bit of the field and no other: bits 3 to 5 changed in 0 are 8, 16 and 32, and bit 0 changed in 1 is 0.
#[test]
fn one_bit_apart_changes_each_bit_of_the_field_alone() {
    assert_eq!(one_bit_apart(0, 3, 5), vec![8, 16, 32]);
    assert_eq!(one_bit_apart(1, 0, 0), vec![0]);
}
