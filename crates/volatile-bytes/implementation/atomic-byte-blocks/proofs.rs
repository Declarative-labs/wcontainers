//! Kani's harnesses: every offset, length and value a view's operations take, every place of a view in its allocation, and every
//! run of allocations up to their bounds, each against the documented behavior stated here and sharing no code with what it checks.
//!
//! A harness marked `should_panic` holds only when every path stops before it returns: a path that returns reaches
//! `never_returned`, whose loop no unwinding bound ends, and Kani reports that as an unwinding failure, which is not a panic and so
//! fails the harness (Kani 0.68 takes a failed `kani::assert` as a panic, measured).
//!
//! Every other harness ends with a `kani::cover!` of its end: Kani lists that cover as SATISFIED only when some input reaches the
//! end, so a harness whose assumptions leave no input, or whose checks were taken out, shows it UNSATISFIABLE or not at all, and
//! the crate's checks count that harness as failed (Kani 0.68 has no switch that fails an unsatisfiable cover itself).
use super::*;

/// Ends a path that must never get here: a `should_panic` harness that reaches it fails.
fn never_returned() -> ! {
    loop {}
}

/// How many bytes each of the two allocations of the block the view harnesses use holds.
const ALLOCATION: usize = 4;

/// How many bytes that block holds: the allocation of the views and, right after it, its neighbour.
const BLOCK: usize = 2 * ALLOCATION;

/// How many allocations the allocation harnesses make on the first core.
const MADE: usize = 3;

/// The most bytes each of those allocations holds.
const MOST: usize = 2;

/// A block of `length` bytes whose byte at each place holds that place plus one, so that every byte tells where it is.
fn numbered_block_of(length: usize) -> &'static [AtomicU8] {
    let block: Box<[AtomicU8]> = (1..=length as u8).map(AtomicU8::new).collect();
    Box::leak(block)
}

/// A numbered block of `BLOCK` bytes.
fn numbered_block() -> &'static [AtomicU8] {
    numbered_block_of(BLOCK)
}

/// What each byte of the block holds now.
fn snapshot(block: &[AtomicU8]) -> [u8; BLOCK] {
    core::array::from_fn(|place| block[place].load(Ordering::SeqCst))
}

/// A view of any bytes of the allocation: from any place in it, for any length that ends inside it.
fn any_view_of(allocation: &'static [AtomicU8]) -> StaticBytes {
    let (start, length): (usize, usize) = (kani::any(), kani::any());
    kani::assume(start <= allocation.len() && length <= allocation.len() - start);
    StaticBytes {
        allocation,
        start,
        length,
    }
}

/// A view of any bytes of the block's first allocation, and the block.
fn any_view() -> (&'static [AtomicU8], StaticBytes) {
    let block = numbered_block();
    (block, any_view_of(&block[..ALLOCATION]))
}

/// Whether `count` bytes from `offset` lie inside a view of `length` bytes, in arithmetic that cannot wrap.
fn inside(offset: u64, count: u64, length: usize) -> bool {
    offset as u128 + count as u128 <= length as u128
}

#[kani::proof]
#[kani::unwind(10)]
fn reads_the_bytes_at_the_offset() {
    let block = numbered_block();
    let (start, length): (usize, usize) = (kani::any(), kani::any());
    kani::assume(start <= ALLOCATION && length <= ALLOCATION - start);
    let view = StaticBytes {
        allocation: &block[..ALLOCATION],
        start,
        length,
    };
    assert_eq!(view.len(), length as u64);
    let offset: u64 = kani::any();
    kani::assume(inside(offset, 2, length));
    let place = start + offset as usize;
    assert_eq!(
        view.read_array_at::<2>(offset),
        [place as u8 + 1, place as u8 + 2]
    );
    kani::cover!(true, "the end is reached");
}

#[kani::proof]
#[kani::unwind(10)]
fn writes_the_bytes_at_the_offset_and_no_others() {
    let (block, mut view) = any_view();
    let (offset, bytes): (u64, [u8; 2]) = (kani::any(), kani::any());
    kani::assume(inside(offset, 2, view.length));
    let place = view.start + offset as usize;
    view.write_array_at(offset, bytes);
    let after = snapshot(block);
    for (other, held) in after.into_iter().enumerate() {
        let expected = if other == place {
            bytes[0]
        } else if other == place + 1 {
            bytes[1]
        } else {
            other as u8 + 1
        };
        assert_eq!(held, expected);
    }
    kani::cover!(true, "the end is reached");
}

#[kani::proof]
#[kani::unwind(10)]
fn copies_the_source_bytes_as_they_were_and_writes_no_others() {
    let block = numbered_block();
    let mut target = any_view_of(&block[..ALLOCATION]);
    // The source is either a view of the same allocation, which may overlap the target, or of the neighbour.
    let in_neighbour: bool = kani::any();
    let source_allocation = if in_neighbour { ALLOCATION } else { 0 };
    let source = any_view_of(&block[source_allocation..source_allocation + ALLOCATION]);
    let (offset, source_offset, length): (u64, u64, usize) =
        (kani::any(), kani::any(), kani::any());
    kani::assume(inside(offset, length as u64, target.length));
    kani::assume(inside(source_offset, length as u64, source.length));
    let before = snapshot(block);
    let into = target.start + offset as usize;
    let from = source_allocation + source.start + source_offset as usize;
    target.copy_from(offset, &source, source_offset, length);
    let after = snapshot(block);
    for (place, held) in after.into_iter().enumerate() {
        let expected = if into <= place && place < into + length {
            before[from + place - into]
        } else {
            before[place]
        };
        assert_eq!(held, expected);
    }
    kani::cover!(true, "the end is reached");
}

#[kani::proof]
#[kani::unwind(10)]
fn slices_the_bytes_at_the_offset() {
    let (_block, view) = any_view();
    let (offset, length): (u64, u64) = (kani::any(), kani::any());
    kani::assume(inside(offset, length, view.length));
    let sliced = view.slice_bare(offset, length);
    assert_eq!(sliced.allocation.as_ptr(), view.allocation.as_ptr());
    assert_eq!(sliced.allocation.len(), ALLOCATION);
    assert_eq!(sliced.start, view.start + offset as usize);
    assert_eq!(sliced.length, length as usize);
    kani::cover!(true, "the end is reached");
}

#[kani::proof]
#[kani::unwind(10)]
fn splits_at_the_offset() {
    let (block, mut view) = any_view();
    let (start, length) = (view.start, view.length);
    let offset: u64 = kani::any();
    kani::assume(inside(offset, 0, length));
    let rest = view.split_off_bare(offset);
    for part in [&view, &rest] {
        assert_eq!(part.allocation.as_ptr(), block.as_ptr());
        assert_eq!(part.allocation.len(), ALLOCATION);
    }
    assert_eq!((view.start, view.length), (start, offset as usize));
    assert_eq!(
        (rest.start, rest.length),
        (start + offset as usize, length - offset as usize)
    );
    kani::cover!(true, "the end is reached");
}

#[kani::proof]
#[kani::unwind(10)]
fn appending_a_write_log_changes_no_byte_and_not_the_view() {
    let block = numbered_block();
    let mut view = any_view_of(&block[..ALLOCATION]);
    let other = any_view_of(&block[ALLOCATION..]);
    let (start, length) = (view.start, view.length);
    view.append_write_log(other);
    assert_eq!(view.allocation.as_ptr(), block.as_ptr());
    assert_eq!(view.allocation.len(), ALLOCATION);
    assert_eq!((view.start, view.length), (start, length));
    assert_eq!(
        snapshot(block),
        core::array::from_fn(|place| place as u8 + 1)
    );
    kani::cover!(true, "the end is reached");
}

#[kani::proof]
#[kani::should_panic]
#[kani::unwind(10)]
fn stops_a_read_that_does_not_end_inside_the_view() {
    let (_block, view) = any_view();
    let offset: u64 = kani::any();
    kani::assume(!inside(offset, 2, view.length));
    view.read_array_at::<2>(offset);
    never_returned();
}

#[kani::proof]
#[kani::should_panic]
#[kani::unwind(10)]
fn stops_a_write_that_does_not_end_inside_the_view() {
    let (_block, mut view) = any_view();
    let (offset, bytes): (u64, [u8; 2]) = (kani::any(), kani::any());
    kani::assume(!inside(offset, 2, view.length));
    view.write_array_at(offset, bytes);
    never_returned();
}

#[kani::proof]
#[kani::should_panic]
#[kani::unwind(10)]
fn stops_a_copy_whose_target_does_not_end_inside_its_view() {
    let block = numbered_block();
    let mut target = any_view_of(&block[..ALLOCATION]);
    let source = any_view_of(&block[ALLOCATION..]);
    let (offset, source_offset, length): (u64, u64, usize) =
        (kani::any(), kani::any(), kani::any());
    kani::assume(!inside(offset, length as u64, target.length));
    target.copy_from(offset, &source, source_offset, length);
    never_returned();
}

#[kani::proof]
#[kani::should_panic]
#[kani::unwind(10)]
fn stops_a_copy_whose_source_alone_does_not_end_inside_its_view() {
    let block = numbered_block();
    let mut target = any_view_of(&block[..ALLOCATION]);
    let source = any_view_of(&block[ALLOCATION..]);
    let (offset, source_offset, length): (u64, u64, usize) =
        (kani::any(), kani::any(), kani::any());
    kani::assume(inside(offset, length as u64, target.length));
    kani::assume(!inside(source_offset, length as u64, source.length));
    target.copy_from(offset, &source, source_offset, length);
    never_returned();
}

#[kani::proof]
#[kani::should_panic]
#[kani::unwind(10)]
fn stops_a_slice_that_does_not_end_inside_the_view() {
    let (_block, view) = any_view();
    let (offset, length): (u64, u64) = (kani::any(), kani::any());
    kani::assume(!inside(offset, length, view.length));
    view.slice_bare(offset, length);
    never_returned();
}

#[kani::proof]
#[kani::should_panic]
#[kani::unwind(10)]
fn stops_a_split_past_the_views_end() {
    let (_block, mut view) = any_view();
    let offset: u64 = kani::any();
    kani::assume(!inside(offset, 0, view.length));
    view.split_off_bare(offset);
    never_returned();
}

/// Where the stated rule puts allocations of the lengths, made in order by one core: in its last block, right after the one
/// before, when they fit there, else at the start of a new block as large as the allocation and as all its blocks before
/// together. Gives each allocation's block and place in it (none for one of no bytes before the first block), and each block's
/// size, none past the last.
fn placed(lengths: [usize; MADE]) -> ([Option<(usize, usize)>; MADE], [Option<usize>; MADE]) {
    let mut places = [None; MADE];
    let mut sizes = [None; MADE];
    let (mut blocks, mut taken, mut used) = (0, 0, 0);
    for (made, length) in lengths.into_iter().enumerate() {
        let room = if blocks == 0 {
            0
        } else {
            sizes[blocks - 1].unwrap_or(0) - used
        };
        if length > room {
            let size = core::cmp::max(length, taken);
            sizes[blocks] = Some(size);
            blocks += 1;
            taken += size;
            used = 0;
        }
        if blocks > 0 {
            places[made] = Some((blocks - 1, used));
        }
        used += length;
    }
    (places, sizes)
}

/// Checks every run of `MADE` allocations of up to `MOST` bytes, one after another, whose first allocation holds `first` bytes,
/// made through `make` as every caller makes them. Each run's lengths are known, so Kani follows each without a length it does
/// not know.
fn allocations_lie_where_the_rule_puts_them(first: usize) {
    for (second, third) in
        (0..=MOST).flat_map(|second| (0..=MOST).map(move |third| (second, third)))
    {
        let lengths = [first, second, third];
        let (places, sizes) = placed(lengths);
        // The places the rule gives share no byte: two allocations that hold bytes in one block do not overlap.
        for made in 0..MADE {
            for other in made + 1..MADE {
                if let (Some((block, at)), Some((other_block, other_at))) =
                    (places[made], places[other])
                {
                    assert!(
                        block != other_block
                            || lengths[made] == 0
                            || lengths[other] == 0
                            || at + lengths[made] <= other_at
                            || other_at + lengths[other] <= at
                    );
                }
            }
        }
        let mut memory = StaticCoreMemory::for_cores(1).pop().unwrap();
        let views: [StaticBytes; MADE] = core::array::from_fn(|made| {
            memory
                .make(lengths[made] as u64, Ghost::assume_new())
                .unwrap()
        });
        assert_eq!(memory.chunks.len(), sizes.iter().flatten().count());
        for (chunk, size) in memory.chunks.iter().zip(sizes) {
            assert_eq!(Some(chunk.len()), size);
            for byte in chunk.iter() {
                assert_eq!(byte.load(Ordering::SeqCst), 0);
            }
        }
        for ((view, place), length) in views.iter().zip(places).zip(lengths) {
            assert_eq!(
                (view.start, view.length, view.allocation.len()),
                (0, length, length)
            );
            let expected = match place {
                Some((block, at)) => memory.chunks[block][at..].as_ptr(),
                None => <&[AtomicU8]>::default().as_ptr(),
            };
            assert_eq!(view.allocation.as_ptr(), expected);
        }
        kani::cover!(second == MOST && third == MOST, "the end is reached");
    }
}

#[kani::proof]
#[kani::unwind(12)]
fn allocations_after_one_of_no_bytes_lie_where_the_rule_puts_them_hold_zeros_and_share_no_byte() {
    allocations_lie_where_the_rule_puts_them(0);
}

#[kani::proof]
#[kani::unwind(12)]
fn allocations_after_one_of_one_byte_lie_where_the_rule_puts_them_hold_zeros_and_share_no_byte() {
    allocations_lie_where_the_rule_puts_them(1);
}

#[kani::proof]
#[kani::unwind(12)]
fn allocations_after_one_of_two_bytes_lie_where_the_rule_puts_them_hold_zeros_and_share_no_byte() {
    allocations_lie_where_the_rule_puts_them(MOST);
}

#[kani::proof]
#[kani::unwind(12)]
fn ending_an_allocation_hands_none_of_its_bytes_out_again() {
    for (ended, next) in (0..=MOST).flat_map(|ended| (0..=MOST).map(move |next| (ended, next))) {
        let mut memory = StaticCoreMemory::for_cores(1).pop().unwrap();
        let view = memory.make(ended as u64, Ghost::assume_new()).unwrap();
        memory.end(view, Tracked::assume_new());
        let made = memory.make(next as u64, Ghost::assume_new()).unwrap();
        let (from, to) = (
            view.allocation.as_ptr() as usize,
            made.allocation.as_ptr() as usize,
        );
        assert!(ended == 0 || next == 0 || from + ended <= to || to + next <= from);
        kani::cover!(ended == MOST && next == MOST, "the end is reached");
    }
}

#[kani::proof]
#[kani::unwind(10)]
fn refuses_a_length_no_block_can_hold_and_takes_nothing() {
    let mut memory = StaticCoreMemory::for_cores(1).pop().unwrap();
    let before = memory.make(1, Ghost::assume_new()).unwrap();
    let length: u64 = kani::any();
    // A block holds at most `isize::MAX` bytes: https://doc.rust-lang.org/std/alloc/struct.Layout.html#method.array
    kani::assume(length > isize::MAX as u64);
    assert!(memory.make(length, Ghost::assume_new()).is_none());
    // Nothing was taken: the next allocation of one byte lies where it would have with no refused call between, in a new block of
    // one byte, the size of everything taken before it.
    let after = memory.make(1, Ghost::assume_new()).unwrap();
    assert_eq!(memory.chunks.len(), 2);
    assert_eq!(memory.chunks[1].len(), 1);
    assert_eq!(before.allocation.as_ptr(), memory.chunks[0].as_ptr());
    assert_eq!(after.allocation.as_ptr(), memory.chunks[1].as_ptr());
    kani::cover!(true, "the end is reached");
}

#[kani::proof]
#[kani::unwind(8)]
fn each_core_gets_a_memory_holding_no_block() {
    for cores in 0..=4u64 {
        let memories = StaticCoreMemory::for_cores(cores);
        assert_eq!(memories.len() as u64, cores);
        for memory in &memories {
            assert!(memory.chunks.is_empty());
        }
        kani::cover!(cores == 4, "the end is reached");
    }
}

/// How many bytes each of the two blocks the allocations of the take-back harnesses lie in holds.
const TAKEN_FROM: usize = 4;

/// An allocation as the core's memory makes them, by the allocation harnesses above: bytes of one of two blocks from `at` for
/// `length`, or no bytes in no block, made before the core had a block, whose bytes are the empty default every such allocation
/// shares.
#[derive(Clone, Copy, PartialEq)]
struct Allocation {
    block: Option<usize>,
    at: usize,
    length: usize,
}

impl Allocation {
    fn bytes(&self, blocks: [&'static [AtomicU8]; 2]) -> &'static [AtomicU8] {
        match self.block {
            Some(block) => &blocks[block][self.at..self.at + self.length],
            None => Default::default(),
        }
    }
}

/// Either of the two blocks, or none.
fn any_block() -> Option<usize> {
    let (in_block, second): (bool, bool) = (kani::any(), kani::any());
    in_block.then_some(usize::from(second))
}

/// Two allocations as the core's memory makes them: they lie one after the other and share no byte, though one of no bytes may sit
/// right where the other starts or ends; each in either block, or in none. Either may be the one made first.
fn any_two_allocations() -> (Allocation, Allocation) {
    let (first_block, second_block) = (any_block(), any_block());
    // Four places in a block, in order: the earlier allocation from the first to the second, the later from the third to the
    // fourth.
    let places: [usize; 4] = kani::any();
    kani::assume(
        places[0] <= places[1]
            && places[1] <= places[2]
            && places[2] <= places[3]
            && places[3] <= TAKEN_FROM,
    );
    let earlier_first: bool = kani::any();
    let (earlier, later) = (
        (places[0], places[1] - places[0]),
        (places[2], places[3] - places[2]),
    );
    let ((at, length), (other_at, other_length)) = if earlier_first {
        (earlier, later)
    } else {
        (later, earlier)
    };
    let in_block = |block: Option<usize>, at: usize, length: usize| match block {
        Some(_) => Allocation { block, at, length },
        None => Allocation {
            block,
            at: 0,
            length: 0,
        },
    };
    let pair = (
        in_block(first_block, at, length),
        in_block(second_block, other_at, other_length),
    );
    // The cases that tell allocations apart, each reached: an allocation of no bytes right where another starts in its block, two
    // of one length in two blocks, two that touch in one block, and two of no bytes in no block.
    let (one, other) = pair;
    kani::cover!(
        one.block.is_some()
            && one.block == other.block
            && one.length == 0
            && other.length > 0
            && one.at == other.at
    );
    kani::cover!(
        one.block.is_some()
            && other.block.is_some()
            && one.block != other.block
            && one.length == other.length
            && one.length > 0
    );
    kani::cover!(
        one.block.is_some()
            && one.block == other.block
            && one.length > 0
            && other.length > 0
            && one.at + one.length == other.at
    );
    kani::cover!(one.block.is_none() && other.block.is_none());
    pair
}

/// A view of any bytes of an allocation, with the allocation and whether it is the first of the two drawn.
struct Drawn {
    view: StaticBytes,
    allocation: Allocation,
    first: bool,
}

/// Two views, each of any bytes of either of two allocations as the core's memory makes them.
fn any_two_views() -> (Drawn, Drawn) {
    let blocks = [numbered_block_of(TAKEN_FROM), numbered_block_of(TAKEN_FROM)];
    let (first, second) = any_two_allocations();
    let draw = || {
        let of_first: bool = kani::any();
        let allocation = if of_first { first } else { second };
        Drawn {
            view: any_view_of(allocation.bytes(blocks)),
            allocation,
            first: of_first,
        }
    };
    (draw(), draw())
}

/// Whether the stated rule takes the rest back into the view: the two are of the same allocation, or of two allocations of no
/// bytes at the same byte, which hold no byte to tell apart; and the rest starts where the view ends. Allocations of no bytes are
/// at the same byte when they are at the same place of one block, or both in no block.
fn taken_back(view: &Drawn, rest: &Drawn) -> bool {
    let (one, other) = (view.allocation, rest.allocation);
    let same_byte = one.block == other.block && one.at == other.at;
    let same = view.first == rest.first || (one.length == 0 && other.length == 0 && same_byte);
    same && rest.view.start == view.view.start + view.view.length
}

#[kani::proof]
#[kani::unwind(10)]
fn takes_back_the_bytes_right_after_a_view_of_the_same_allocation() {
    let (mut view, rest) = any_two_views();
    kani::assume(taken_back(&view, &rest));
    let (allocation, start) = (view.view.allocation, view.view.start);
    view.view.unsplit_bare(rest.view);
    assert_eq!(view.view.allocation.as_ptr(), allocation.as_ptr());
    assert_eq!(view.view.allocation.len(), allocation.len());
    assert_eq!(view.view.start, start);
    assert_eq!(view.view.length, rest.view.start + rest.view.length - start);
    kani::cover!(true, "the end is reached");
}

#[kani::proof]
#[kani::should_panic]
#[kani::unwind(10)]
fn stops_taking_back_any_other_bytes() {
    let (mut view, rest) = any_two_views();
    kani::assume(!taken_back(&view, &rest));
    view.view.unsplit_bare(rest.view);
    never_returned();
}
