//! The order a load handles the address spaces it is handed in: by capability number, which no two address spaces of a machine
//! share, so that the core's sorted vectors change in increasing order of place and each of their entries moves at most once per
//! load. A heap sort that only swaps, so the order holds each handed address space exactly once; that it is sorted sets only the
//! cost, which the tests count.
use alloc::vec::Vec;
use vstd::prelude::*;

verus! {

/// Whether one of the first `count` places of the order holds the number.
pub open spec fn names(order: Seq<usize>, count: int, index: int) -> bool {
    exists|at: int| 0 <= at < count && #[trigger] order[at] == index
}

/// Whether the order holds each of the numbers below `count` exactly once.
pub open spec fn is_order_of(order: Seq<usize>, count: int) -> bool {
    &&& order.len() == count
    &&& forall|at: int| 0 <= at < count ==> (#[trigger] order[at]) < count
    &&& forall|first: int, second: int|
        0 <= first < second < count ==> #[trigger] order[first] != #[trigger] order[second]
    &&& forall|index: int| 0 <= index < count ==> #[trigger] names(order, count, index)
}

/// Swapping two places of an order keeps it an order.
proof fn lemma_swap_keeps_order(order: Seq<usize>, count: int, first: int, second: int)
    requires
        is_order_of(order, count),
        0 <= first < count,
        0 <= second < count,
    ensures
        is_order_of(order.update(first, order[second]).update(second, order[first]), count),
{
    let swapped = order.update(first, order[second]).update(second, order[first]);
    let from = |at: int|
        if at == first {
            second
        } else if at == second {
            first
        } else {
            at
        };
    assert forall|at: int| 0 <= at < count implies swapped[at] == order[from(at)] by {}
    assert forall|at: int| 0 <= at < count implies (#[trigger] swapped[at]) < count by {
        assert(swapped[at] == order[from(at)]);
    }
    assert forall|one: int, other: int| 0 <= one < other < count implies #[trigger] swapped[one]
        != #[trigger] swapped[other] by {
        assert(swapped[one] == order[from(one)]);
        assert(swapped[other] == order[from(other)]);
        assert(from(one) != from(other));
        if from(one) < from(other) {
            assert(order[from(one)] != order[from(other)]);
        } else {
            assert(order[from(other)] != order[from(one)]);
        }
    }
    assert forall|index: int| 0 <= index < count implies #[trigger] names(
        swapped,
        count,
        index,
    ) by {
        assert(names(order, count, index));
        let at = choose|at: int| 0 <= at < count && #[trigger] order[at] == index;
        let to = from(at);
        assert(swapped[to] == order[from(to)]);
        assert(from(to) == at);
    }
}

/// Swaps two places of the order.
fn swap_in_order(order: &mut Vec<usize>, first: usize, second: usize, count: Ghost<int>)
    requires
        is_order_of(old(order)@, count@),
        first < count@,
        second < count@,
    ensures
        is_order_of(final(order)@, count@),
{
    proof {
        lemma_swap_keeps_order(order@, count@, first as int, second as int);
    }
    let ghost before = order@;
    let held = order[first];
    let other = order[second];
    order.set(first, other);
    order.set(second, held);
    proof {
        assert(order@ =~= before.update(first as int, before[second as int]).update(
            second as int,
            before[first as int],
        ));
    }
}

/// Whether the number of the address space at the first place is below the number of the one at the second.
fn comes_before(keys: &[u64], order: &[usize], first: usize, second: usize) -> bool
    requires
        is_order_of(order@, keys@.len() as int),
        first < order@.len(),
        second < order@.len(),
{
    keys[order[first]] < keys[order[second]]
}

/// Moves the address space at the root down the heap of the first `end` places until neither child's number is above its own.
fn sift_down(keys: &[u64], order: &mut Vec<usize>, root: usize, end: usize)
    requires
        is_order_of(old(order)@, keys@.len() as int),
        root < end,
        end <= keys@.len(),
    ensures
        is_order_of(final(order)@, keys@.len() as int),
{
    let count = Ghost(keys@.len() as int);
    let mut root = root;
    let mut sifting = true;
    while sifting
        invariant
            is_order_of(order@, keys@.len() as int),
            count@ == keys@.len(),
            root < end,
            end <= keys@.len(),
        decreases
                end - root,
                if sifting {
                    1int
                } else {
                    0int
                },
    {
        if end < 2 || root > (end - 2) / 2 {
            sifting = false;
        } else {
            proof {
                assert(2 * root + 1 <= end - 1) by (nonlinear_arith)
                    requires
                        root <= (end - 2) / 2,
                        end >= 2,
                ;
            }
            let mut child = 2 * root + 1;
            if child + 1 < end && comes_before(keys, order.as_slice(), child, child + 1) {
                child += 1;
            }
            if comes_before(keys, order.as_slice(), root, child) {
                swap_in_order(order, root, child, count);
                root = child;
            } else {
                sifting = false;
            }
        }
    }
}

/// The places of the numbers, `0` to their count, in increasing order of number.
pub fn handling_order(keys: &[u64]) -> (order: Vec<usize>)
    ensures
        is_order_of(order@, keys@.len() as int),
{
    let count = keys.len();
    let mut order: Vec<usize> = Vec::new();
    let mut index: usize = 0;
    while index < count
        invariant
            count == keys@.len(),
            index <= count,
            order@.len() == index,
            forall|at: int| 0 <= at < index ==> #[trigger] order@[at] == at,
        decreases count - index,
    {
        order.push(index);
        index += 1;
    }
    proof {
        assert forall|wanted: int| 0 <= wanted < count implies #[trigger] names(
            order@,
            count as int,
            wanted,
        ) by {
            assert(order@[wanted] == wanted);
        }
    }
    let mut start = count / 2;
    while start > 0
        invariant
            count == keys@.len(),
            start <= count,
            is_order_of(order@, count as int),
        decreases start,
    {
        start -= 1;
        sift_down(keys, &mut order, start, count);
    }
    let mut end = count;
    while end > 1
        invariant
            count == keys@.len(),
            end <= count,
            is_order_of(order@, count as int),
        decreases end,
    {
        end -= 1;
        swap_in_order(&mut order, 0, end, Ghost(count as int));
        sift_down(keys, &mut order, 0, end);
    }
    order
}

} // verus!
