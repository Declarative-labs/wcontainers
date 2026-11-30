#![no_std]

extern crate alloc;

use alloc::boxed::Box;
use core::marker::PhantomData;

use vstd::prelude::*;
use wcontainers_capability_table::{CapabilityTable, CreateError, DuplicateError};
use wcontainers_memory_capability_table::{
    BorrowForReadError, BorrowForWriteError, GuestMemoryAccess, MemoryCapabilityTable, MemoryError,
    SetPermissionsError, SplitError,
};
use wcontainers_memory_shard::{Access, MemoryPermissions, MemoryShard};
use wcontainers_volatile_bytes::{SharedVolatileBytes, VolatileBytes, VolatileBytesMut};

verus! {

/// The shards a task holds, under their start addresses, in an AVL tree ordered by start.
pub struct OrderedShardTree<MemoryView: VolatileBytes> {
    shards: BalancedShards<MemoryView>,
}

/// `length` bytes of a held shard from `offset`, lent for reading while the table is borrowed.
pub struct ReadOnlyShardBytes<'memory, MemoryView: VolatileBytes> {
    part: ShardPart<'memory, MemoryView>,
}

/// A narrowed view of a held shard, lent for writing while the table is mutably borrowed.
pub struct WritableShardBytes<'memory, MemoryView> {
    narrowed: MemoryView,
    table_borrow: PhantomData<&'memory mut ()>,
}

struct BalancedShards<MemoryView: VolatileBytes> {
    root: Option<Box<Node<MemoryView>>>,
}

struct Node<MemoryView> {
    start: u64,
    shard: MemoryShard<MemoryView>,
    height: u8,
    left: Option<Box<Node<MemoryView>>>,
    right: Option<Box<Node<MemoryView>>>,
}

struct ShardPart<'memory, MemoryView: VolatileBytes> {
    backing: &'memory MemoryView,
    offset: u64,
    length: u64,
}

spec fn shard_map<MemoryView>(tree: Option<Box<Node<MemoryView>>>) -> Map<u64, MemoryShard<MemoryView>>
    decreases tree,
{
    match tree {
        None => Map::empty(),
        Some(node) => shard_map(node.left).union_prefer_right(shard_map(node.right)).insert(node.start, node.shard),
    }
}

spec fn larger(first: nat, second: nat) -> nat {
    if first >= second {
        first
    } else {
        second
    }
}

spec fn height<MemoryView>(tree: Option<Box<Node<MemoryView>>>) -> nat
    decreases tree,
{
    match tree {
        None => 0,
        Some(node) => 1 + larger(height(node.left), height(node.right)),
    }
}

spec fn keys_lie_below<MemoryView>(tree: Option<Box<Node<MemoryView>>>, bound: u64) -> bool {
    forall|key: u64| #[trigger] shard_map(tree).contains_key(key) ==> key < bound
}

spec fn keys_lie_above<MemoryView>(tree: Option<Box<Node<MemoryView>>>, bound: u64) -> bool {
    forall|key: u64| #[trigger] shard_map(tree).contains_key(key) ==> bound < key
}

spec fn is_ordered<MemoryView>(tree: Option<Box<Node<MemoryView>>>) -> bool
    decreases tree,
{
    match tree {
        None => true,
        Some(node) => {
            &&& keys_lie_below(node.left, node.start)
            &&& keys_lie_above(node.right, node.start)
            &&& is_ordered(node.left)
            &&& is_ordered(node.right)
        },
    }
}

/// Whether every node's height is stored and its two subtrees' heights differ by at most one.
spec fn is_balanced<MemoryView>(tree: Option<Box<Node<MemoryView>>>) -> bool
    decreases tree,
{
    match tree {
        None => true,
        Some(node) => {
            &&& node.height == height(tree)
            &&& height(node.left) <= height(node.right) + 1
            &&& height(node.right) <= height(node.left) + 1
            &&& is_balanced(node.left)
            &&& is_balanced(node.right)
        },
    }
}

spec fn is_tree<MemoryView>(tree: Option<Box<Node<MemoryView>>>) -> bool {
    is_ordered(tree) && is_balanced(tree)
}

/// Whether every shard ends at or before the last address.
spec fn ends_in_address_space<MemoryView: VolatileBytes>(shards: Map<u64, MemoryShard<MemoryView>>) -> bool {
    forall|start: u64| #[trigger]
        shards.contains_key(start) ==> start + shards.index(start).backing.spec_view_target().length <= u64::MAX + 1
}

spec fn is_held_apart<MemoryView: VolatileBytes>(tree: Option<Box<Node<MemoryView>>>) -> bool {
    &&& is_tree(tree)
    &&& wcontainers_memory_capability_table::shards_are_disjoint(shard_map(tree))
    &&& ends_in_address_space(shard_map(tree))
}

// VERUS: a proof function cannot call `use_type_invariant`, so the state is empty for a tree that breaks the invariant.
spec fn held_shards<MemoryView: VolatileBytes>(tree: Option<Box<Node<MemoryView>>>) -> Map<u64, MemoryShard<MemoryView>> {
    if is_held_apart(tree) {
        shard_map(tree)
    } else {
        Map::empty()
    }
}

proof fn lemma_node_map<MemoryView>(node: Box<Node<MemoryView>>)
    requires
        is_ordered(Some(node)),
    ensures
        keys_lie_below(node.left, node.start),
        keys_lie_above(node.right, node.start),
        is_ordered(node.left),
        is_ordered(node.right),
        forall|key: u64| #[trigger]
            shard_map(Some(node)).contains_key(key) <==> key == node.start || shard_map(node.left).contains_key(key)
                || shard_map(node.right).contains_key(key),
        shard_map(Some(node)).index(node.start) == node.shard,
        forall|key: u64| #[trigger]
            shard_map(node.left).contains_key(key) ==> shard_map(Some(node)).index(key) == shard_map(
                node.left,
            ).index(key),
        forall|key: u64| #[trigger]
            shard_map(node.right).contains_key(key) ==> shard_map(Some(node)).index(key) == shard_map(
                node.right,
            ).index(key),
{
    assert forall|key: u64| #[trigger] shard_map(node.left).contains_key(key) implies !shard_map(
        node.right,
    ).contains_key(key) && key != node.start by {
        if shard_map(node.right).contains_key(key) {
            assert(node.start < key);
        }
    }
}

proof fn lemma_node_heights<MemoryView>(node: Box<Node<MemoryView>>)
    requires
        is_balanced(Some(node)),
    ensures
        is_balanced(node.left),
        is_balanced(node.right),
        node.height == height(Some(node)),
        height(Some(node)) == 1 + larger(height(node.left), height(node.right)),
        height(node.left) <= height(node.right) + 1,
        height(node.right) <= height(node.left) + 1,
{
}

/// Whether every shard of a subtree is apart from the others.
proof fn lemma_subtrees_are_disjoint<MemoryView: VolatileBytes>(node: Box<Node<MemoryView>>)
    requires
        is_ordered(Some(node)),
        wcontainers_memory_capability_table::shards_are_disjoint(shard_map(Some(node))),
    ensures
        wcontainers_memory_capability_table::shards_are_disjoint(shard_map(node.left)),
        wcontainers_memory_capability_table::shards_are_disjoint(shard_map(node.right)),
{
    lemma_node_map(node);
    let whole = shard_map(Some(node));
    let left = shard_map(node.left);
    let right = shard_map(node.right);
    assert forall|first: u64, second: u64|
        #![trigger left.contains_key(first), left.contains_key(second)]
        left.contains_key(first) && left.contains_key(second) && first != second implies first
            + left.index(first).backing.spec_view_target().length <= second || second + left.index(
            second,
        ).backing.spec_view_target().length <= first by {
        assert(whole.contains_key(first) && whole.contains_key(second));
    }
    assert forall|first: u64, second: u64|
        #![trigger right.contains_key(first), right.contains_key(second)]
        right.contains_key(first) && right.contains_key(second) && first != second implies first
            + right.index(first).backing.spec_view_target().length <= second || second + right.index(
            second,
        ).backing.spec_view_target().length <= first by {
        assert(whole.contains_key(first) && whole.contains_key(second));
    }
}

/// Returns whether the shard starting at `start` holds the `length` bytes from the address and allows the access.
fn allows_access<MemoryView: VolatileBytes>(
    start: u64,
    shard: &MemoryShard<MemoryView>,
    address: u64,
    length: u64,
    access: &Access,
) -> (allowed: bool)
    ensures
        allowed == wcontainers_memory_capability_table::shard_allows_access(start, *shard, address, length as nat, *access),
{
    let permitted = match access {
        Access::Read => shard.permissions.read,
        Access::Write => shard.permissions.write,
        Access::Execute => shard.permissions.execute,
    };
    let held = shard.backing.len();
    permitted && start <= address && address - start < held && length <= held - (address - start)
}

fn height_of<MemoryView>(tree: &Option<Box<Node<MemoryView>>>) -> (tree_height: u8)
    requires
        is_balanced(*tree),
    ensures
        tree_height == height(*tree),
{
    match tree {
        None => u8::MIN,
        Some(node) => node.height,
    }
}

/// Makes the node the root over the two subtrees, which differ in height by at most one.
fn join<MemoryView>(
    mut node: Box<Node<MemoryView>>,
    left: Option<Box<Node<MemoryView>>>,
    right: Option<Box<Node<MemoryView>>>,
) -> (joined: Box<Node<MemoryView>>)
    requires
        is_tree(left),
        is_tree(right),
        keys_lie_below(left, node.start),
        keys_lie_above(right, node.start),
        height(left) <= height(right) + 1,
        height(right) <= height(left) + 1,
        larger(height(left), height(right)) < u8::MAX,
    ensures
        is_tree(Some(joined)),
        joined.start == node.start,
        joined.shard == node.shard,
        joined.left == left,
        joined.right == right,
        shard_map(Some(joined)) == shard_map(left).union_prefer_right(shard_map(right)).insert(node.start, node.shard),
        height(Some(joined)) == 1 + larger(height(left), height(right)),
{
    let left_height = height_of(&left);
    let right_height = height_of(&right);
    let taller = if left_height >= right_height {
        left_height
    } else {
        right_height
    };
    node.height = taller + 1;
    node.left = left;
    node.right = right;
    node
}

/// Makes the node the root over the two subtrees, which differ in height by at most two, rotating to keep balance.
fn rebalance<MemoryView>(
    node: Box<Node<MemoryView>>,
    left: Option<Box<Node<MemoryView>>>,
    right: Option<Box<Node<MemoryView>>>,
) -> (balanced: Box<Node<MemoryView>>)
    requires
        is_tree(left),
        is_tree(right),
        keys_lie_below(left, node.start),
        keys_lie_above(right, node.start),
        height(left) <= height(right) + 2,
        height(right) <= height(left) + 2,
        larger(height(left), height(right)) < u8::MAX,
    ensures
        is_tree(Some(balanced)),
        shard_map(Some(balanced)) == shard_map(left).union_prefer_right(shard_map(right)).insert(node.start, node.shard),
        larger(height(left), height(right)) <= height(Some(balanced)) <= larger(height(left), height(right)) + 1,
        height(left) <= height(right) + 1 && height(right) <= height(left) + 1 ==> height(Some(balanced)) == 1
            + larger(height(left), height(right)),
{
    let left_height = height_of(&left);
    let right_height = height_of(&right);
    let ghost whole = shard_map(left).union_prefer_right(shard_map(right)).insert(node.start, node.shard);
    if left_height > right_height && left_height - right_height > 1 {
        let mut lower = left.unwrap();
        proof {
            lemma_node_map(lower);
            lemma_node_heights(lower);
        }
        let lower_left = lower.left.take();
        let lower_right = lower.right.take();
        proof {
            assert(shard_map(left).contains_key(lower.start));
            assert forall|key: u64| #[trigger] shard_map(lower_right).contains_key(key) implies lower.start < key
                && key < node.start by {
                assert(shard_map(left).contains_key(key));
            }
        }
        if height_of(&lower_left) >= height_of(&lower_right) {
            let inner = join(node, lower_right, right);
            proof {
                lemma_node_map(inner);
                assert forall|key: u64| #[trigger] shard_map(Some(inner)).contains_key(key) implies lower.start
                    < key by {
                    if shard_map(right).contains_key(key) {
                        assert(node.start < key);
                    }
                }
            }
            let joined = join(lower, lower_left, Some(inner));
            proof {
                lemma_node_map(joined);
                assert(shard_map(Some(joined)) =~= whole);
            }
            joined
        } else {
            let mut middle = lower_right.unwrap();
            proof {
                lemma_node_map(middle);
                lemma_node_heights(middle);
                assert(shard_map(lower_right).contains_key(middle.start));
            }
            let middle_left = middle.left.take();
            let middle_right = middle.right.take();
            proof {
                assert forall|key: u64| #[trigger] shard_map(middle_left).contains_key(key) implies lower.start
                    < key by {
                    assert(shard_map(lower_right).contains_key(key));
                }
                assert forall|key: u64| #[trigger] shard_map(middle_right).contains_key(key) implies key
                    < node.start by {
                    assert(shard_map(lower_right).contains_key(key));
                }
            }
            let first = join(lower, lower_left, middle_left);
            let second = join(node, middle_right, right);
            proof {
                lemma_node_map(first);
                lemma_node_map(second);
                assert forall|key: u64| #[trigger] shard_map(Some(first)).contains_key(key) implies key
                    < middle.start by {
                    if shard_map(lower_left).contains_key(key) {
                        assert(key < lower.start);
                    }
                }
                assert forall|key: u64| #[trigger] shard_map(Some(second)).contains_key(key) implies middle.start
                    < key by {
                    if shard_map(right).contains_key(key) {
                        assert(node.start < key);
                    }
                }
            }
            let joined = join(middle, Some(first), Some(second));
            proof {
                lemma_node_map(joined);
                assert(shard_map(Some(joined)) =~= whole);
            }
            joined
        }
    } else if right_height > left_height && right_height - left_height > 1 {
        let mut lower = right.unwrap();
        proof {
            lemma_node_map(lower);
            lemma_node_heights(lower);
        }
        let lower_left = lower.left.take();
        let lower_right = lower.right.take();
        proof {
            assert(shard_map(right).contains_key(lower.start));
            assert forall|key: u64| #[trigger] shard_map(lower_left).contains_key(key) implies node.start < key
                && key < lower.start by {
                assert(shard_map(right).contains_key(key));
            }
        }
        if height_of(&lower_right) >= height_of(&lower_left) {
            let inner = join(node, left, lower_left);
            proof {
                lemma_node_map(inner);
                assert forall|key: u64| #[trigger] shard_map(Some(inner)).contains_key(key) implies key
                    < lower.start by {
                    if shard_map(left).contains_key(key) {
                        assert(key < node.start);
                    }
                }
            }
            let joined = join(lower, Some(inner), lower_right);
            proof {
                lemma_node_map(joined);
                assert(shard_map(Some(joined)) =~= whole);
            }
            joined
        } else {
            let mut middle = lower_left.unwrap();
            proof {
                lemma_node_map(middle);
                lemma_node_heights(middle);
                assert(shard_map(lower_left).contains_key(middle.start));
            }
            let middle_left = middle.left.take();
            let middle_right = middle.right.take();
            proof {
                assert forall|key: u64| #[trigger] shard_map(middle_left).contains_key(key) implies node.start
                    < key by {
                    assert(shard_map(lower_left).contains_key(key));
                }
                assert forall|key: u64| #[trigger] shard_map(middle_right).contains_key(key) implies key
                    < lower.start by {
                    assert(shard_map(lower_left).contains_key(key));
                }
            }
            let first = join(node, left, middle_left);
            let second = join(lower, middle_right, lower_right);
            proof {
                lemma_node_map(first);
                lemma_node_map(second);
                assert forall|key: u64| #[trigger] shard_map(Some(first)).contains_key(key) implies key
                    < middle.start by {
                    if shard_map(left).contains_key(key) {
                        assert(key < node.start);
                    }
                }
                assert forall|key: u64| #[trigger] shard_map(Some(second)).contains_key(key) implies middle.start
                    < key by {
                    if shard_map(lower_right).contains_key(key) {
                        assert(lower.start < key);
                    }
                }
            }
            let joined = join(middle, Some(first), Some(second));
            proof {
                lemma_node_map(joined);
                assert(shard_map(Some(joined)) =~= whole);
            }
            joined
        }
    } else {
        join(node, left, right)
    }
}

/// Adds a shard under a start the tree does not hold.
fn insert<MemoryView>(tree: Option<Box<Node<MemoryView>>>, start: u64, shard: MemoryShard<MemoryView>) -> (inserted:
    Box<Node<MemoryView>>)
    requires
        is_tree(tree),
        !shard_map(tree).contains_key(start),
        height(tree) < u8::MAX,
    ensures
        is_tree(Some(inserted)),
        shard_map(Some(inserted)) == shard_map(tree).insert(start, shard),
        height(tree) <= height(Some(inserted)) <= height(tree) + 1,
    decreases height(tree),
{
    match tree {
        None => {
            let leaf = Box::new(Node { start, shard, height: u8::MIN, left: None, right: None });
            let joined = join(leaf, None, None);
            assert(shard_map(Some(joined)) =~= shard_map(tree).insert(start, shard));
            joined
        },
        Some(mut node) => {
            proof {
                lemma_node_map(node);
                lemma_node_heights(node);
            }
            let ghost whole = shard_map(Some(node));
            let left = node.left.take();
            let right = node.right.take();
            if start < node.start {
                let left = insert(left, start, shard);
                proof {
                    lemma_node_map(left);
                }
                let balanced = rebalance(node, Some(left), right);
                assert(shard_map(Some(balanced)) =~= whole.insert(start, shard));
                balanced
            } else {
                let right = insert(right, start, shard);
                proof {
                    lemma_node_map(right);
                }
                let balanced = rebalance(node, left, Some(right));
                assert(shard_map(Some(balanced)) =~= whole.insert(start, shard));
                balanced
            }
        },
    }
}

/// Takes the node with the least start out of a tree, returning what is left and that node.
fn remove_least<MemoryView>(mut node: Box<Node<MemoryView>>) -> (removed: (Option<Box<Node<MemoryView>>>, Box<Node<MemoryView>>))
    requires
        is_tree(Some(node)),
    ensures
        is_tree(removed.0),
        shard_map(Some(node)).contains_key(removed.1.start),
        shard_map(Some(node)).index(removed.1.start) == removed.1.shard,
        shard_map(removed.0) == shard_map(Some(node)).remove(removed.1.start),
        keys_lie_above(removed.0, removed.1.start),
        height(removed.0) <= height(Some(node)) <= height(removed.0) + 1,
    decreases height(Some(node)),
{
    proof {
        lemma_node_map(node);
        lemma_node_heights(node);
    }
    let ghost whole = shard_map(Some(node));
    let left = node.left.take();
    let right = node.right.take();
    match left {
        None => {
            assert(shard_map(right) =~= whole.remove(node.start));
            (right, node)
        },
        Some(lower) => {
            proof {
                lemma_node_map(lower);
            }
            let (rest, least) = remove_least(lower);
            let balanced = rebalance(node, rest, right);
            proof {
                lemma_node_map(balanced);
                assert(shard_map(Some(balanced)) =~= whole.remove(least.start));
            }
            (Some(balanced), least)
        },
    }
}

/// Removes the shard held under `start`, if any.
fn remove<MemoryView>(tree: Option<Box<Node<MemoryView>>>, start: u64) -> (removed: Option<Box<Node<MemoryView>>>)
    requires
        is_tree(tree),
    ensures
        is_tree(removed),
        shard_map(removed) == shard_map(tree).remove(start),
        height(removed) <= height(tree) <= height(removed) + 1,
    decreases height(tree),
{
    match tree {
        None => {
            assert(shard_map(tree).remove(start) =~= shard_map(tree));
            None
        },
        Some(mut node) => {
            proof {
                lemma_node_map(node);
                lemma_node_heights(node);
            }
            let ghost whole = shard_map(Some(node));
            let left = node.left.take();
            let right = node.right.take();
            if start < node.start {
                let left = remove(left, start);
                let balanced = rebalance(node, left, right);
                assert(shard_map(Some(balanced)) =~= whole.remove(start));
                Some(balanced)
            } else if start > node.start {
                let right = remove(right, start);
                let balanced = rebalance(node, left, right);
                assert(shard_map(Some(balanced)) =~= whole.remove(start));
                Some(balanced)
            } else {
                match right {
                    None => {
                        assert(shard_map(left) =~= whole.remove(start));
                        left
                    },
                    Some(higher) => {
                        proof {
                            lemma_node_map(higher);
                        }
                        let (rest, least) = remove_least(higher);
                        let balanced = rebalance(least, left, rest);
                        assert(shard_map(Some(balanced)) =~= whole.remove(start));
                        Some(balanced)
                    },
                }
            }
        },
    }
}

/// Finds the shard held under `start`.
fn find_start<'tree, MemoryView>(tree: &'tree Option<Box<Node<MemoryView>>>, start: u64) -> (found: Option<
    &'tree MemoryShard<MemoryView>,
>)
    requires
        is_ordered(*tree),
    ensures
        match found {
            Some(shard) => shard_map(*tree).contains_key(start) && *shard == shard_map(*tree).index(start),
            None => !shard_map(*tree).contains_key(start),
        },
    decreases *tree,
{
    match tree {
        None => None,
        Some(node) => {
            proof {
                lemma_node_map(*node);
            }
            if start < node.start {
                find_start(&node.left, start)
            } else if start > node.start {
                find_start(&node.right, start)
            } else {
                Some(&node.shard)
            }
        },
    }
}

/// Finds the shard whose bytes contain the address, with the start it is held under.
fn find_holder<'tree, MemoryView: VolatileBytes>(tree: &'tree Option<Box<Node<MemoryView>>>, address: u64) -> (found:
    Option<(u64, &'tree MemoryShard<MemoryView>)>)
    requires
        is_ordered(*tree),
        wcontainers_memory_capability_table::shards_are_disjoint(shard_map(*tree)),
    ensures
        match found {
            Some((start, shard)) => {
                &&& shard_map(*tree).contains_key(start)
                &&& *shard == shard_map(*tree).index(start)
                &&& wcontainers_memory_capability_table::contains_address(start, *shard, address)
            },
            None => forall|start: u64| #[trigger]
                shard_map(*tree).contains_key(start) ==> !wcontainers_memory_capability_table::contains_address(
                    start,
                    shard_map(*tree).index(start),
                    address,
                ),
        },
    decreases *tree,
{
    match tree {
        None => None,
        Some(node) => {
            proof {
                lemma_node_map(*node);
            }
            let ghost whole = shard_map(*tree);
            proof {
                lemma_subtrees_are_disjoint(*node);
            }
            if address < node.start {
                find_holder(&node.left, address)
            } else if address - node.start < node.shard.backing.len() {
                Some((node.start, &node.shard))
            } else {
                proof {
                    assert(whole.contains_key(node.start));
                }
                find_holder(&node.right, address)
            }
        },
    }
}

/// Finds the least start held above the address.
fn find_least_above<MemoryView>(tree: &Option<Box<Node<MemoryView>>>, address: u64) -> (found: Option<u64>)
    requires
        is_ordered(*tree),
    ensures
        match found {
            Some(least) => {
                &&& shard_map(*tree).contains_key(least)
                &&& address < least
                &&& forall|start: u64| #[trigger]
                    shard_map(*tree).contains_key(start) && address < start ==> least <= start
            },
            None => forall|start: u64| #[trigger] shard_map(*tree).contains_key(start) ==> start <= address,
        },
    decreases *tree,
{
    match tree {
        None => None,
        Some(node) => {
            proof {
                lemma_node_map(*node);
            }
            if node.start <= address {
                find_least_above(&node.right, address)
            } else {
                match find_least_above(&node.left, address) {
                    Some(least) => Some(least),
                    None => Some(node.start),
                }
            }
        },
    }
}

/// Returns a view of `length` bytes of the shard held under `start` from `offset`, leaving the tree as it was.
fn narrow_at<MemoryView: SharedVolatileBytes>(
    tree: &mut Option<Box<Node<MemoryView>>>,
    start: u64,
    offset: u64,
    length: u64,
) -> (narrowed: MemoryView)
    requires
        is_ordered(*old(tree)),
        shard_map(*old(tree)).contains_key(start),
        offset + length <= shard_map(*old(tree)).index(start).backing.spec_view_target().length,
    ensures
        *final(tree) == *old(tree),
        wcontainers_volatile_bytes::views_bytes_of(
            narrowed,
            shard_map(*old(tree)).index(start).backing,
            offset as int,
            length as int,
        ),
        offset == 0 && length == shard_map(*old(tree)).index(start).backing.spec_view_target().length ==> narrowed
            == shard_map(*old(tree)).index(start).backing,
    decreases *old(tree),
{
    match tree {
        None => vstd::pervasive::unreached(),
        Some(node) => {
            proof {
                lemma_node_map(*node);
            }
            if start < node.start {
                narrow_at(&mut node.left, start, offset, length)
            } else if start > node.start {
                narrow_at(&mut node.right, start, offset, length)
            } else {
                node.shard.backing.narrow(offset, length)
            }
        },
    }
}

/// Sets the permissions of the shard held under `start`, keeping its bytes.
fn set_permissions_at<MemoryView>(
    tree: &mut Option<Box<Node<MemoryView>>>,
    start: u64,
    permissions: MemoryPermissions,
)
    requires
        is_tree(*old(tree)),
        shard_map(*old(tree)).contains_key(start),
    ensures
        is_tree(*final(tree)),
        height(*final(tree)) == height(*old(tree)),
        shard_map(*final(tree)) == shard_map(*old(tree)).insert(
            start,
            MemoryShard { backing: shard_map(*old(tree)).index(start).backing, permissions },
        ),
    decreases *old(tree),
{
    match tree {
        None => vstd::pervasive::unreached(),
        Some(node) => {
            proof {
                lemma_node_map(*node);
            }
            let ghost whole = shard_map(Some(*node));
            if start < node.start {
                set_permissions_at(&mut node.left, start, permissions);
            } else if start > node.start {
                set_permissions_at(&mut node.right, start, permissions);
            } else {
                node.shard.permissions = permissions;
            }
            proof {
                lemma_node_map(*node);
                assert(shard_map(Some(*node)) =~= whole.insert(
                    start,
                    MemoryShard { backing: whole.index(start).backing, permissions },
                ));
            }
        },
    }
}

/// Puts a shard in place of the one held under `start`.
fn replace_at<MemoryView>(tree: &mut Option<Box<Node<MemoryView>>>, start: u64, shard: MemoryShard<MemoryView>)
    requires
        is_tree(*old(tree)),
        shard_map(*old(tree)).contains_key(start),
    ensures
        is_tree(*final(tree)),
        height(*final(tree)) == height(*old(tree)),
        shard_map(*final(tree)) == shard_map(*old(tree)).insert(start, shard),
    decreases *old(tree),
{
    match tree {
        None => vstd::pervasive::unreached(),
        Some(node) => {
            proof {
                lemma_node_map(*node);
            }
            let ghost whole = shard_map(Some(*node));
            if start < node.start {
                replace_at(&mut node.left, start, shard);
            } else if start > node.start {
                replace_at(&mut node.right, start, shard);
            } else {
                node.shard = shard;
            }
            proof {
                lemma_node_map(*node);
                assert(shard_map(Some(*node)) =~= whole.insert(start, shard));
            }
        },
    }
}

impl<MemoryView: VolatileBytes> BalancedShards<MemoryView> {
    #[verifier::type_invariant]
    spec fn shards_are_held_apart(self) -> bool {
        is_held_apart(self.root)
    }
}

impl<MemoryView: SharedVolatileBytes> BalancedShards<MemoryView> {
    // VERUS: no mutable borrow of a field of a type with a type invariant, so the root is taken out and put back.
    fn take_root(&mut self) -> (root: Option<Box<Node<MemoryView>>>)
        ensures
            root == old(self).root,
            is_held_apart(root),
    {
        proof {
            use_type_invariant(&*self);
        }
        let mut taken = BalancedShards { root: None };
        core::mem::swap(self, &mut taken);
        proof {
            use_type_invariant(&taken);
        }
        taken.root
    }

    /// Returns a view of `length` bytes of the shard held under `start` from `offset`, leaving the tree as it was.
    fn narrow(&mut self, start: u64, offset: u64, length: u64) -> (narrowed: MemoryView)
        requires
            shard_map(old(self).root).contains_key(start),
            offset + length <= shard_map(old(self).root).index(start).backing.spec_view_target().length,
        ensures
            final(self).root == old(self).root,
            wcontainers_volatile_bytes::views_bytes_of(
                narrowed,
                shard_map(old(self).root).index(start).backing,
                offset as int,
                length as int,
            ),
            offset == 0 && length == shard_map(old(self).root).index(start).backing.spec_view_target().length
                ==> narrowed == shard_map(old(self).root).index(start).backing,
    {
        let mut root = self.take_root();
        let narrowed = narrow_at(&mut root, start, offset, length);
        *self = BalancedShards { root };
        narrowed
    }

    /// Holds a shard at a start where none is held, unless it overlaps a held shard or ends past the last address.
    fn hold(&mut self, start: u64, shard: MemoryShard<MemoryView>) -> (held: Result<(), MemoryError>)
        requires
            !shard_map(old(self).root).contains_key(start),
        ensures
            match held {
                Ok(()) => shard_map(final(self).root) == shard_map(old(self).root).insert(start, shard),
                Err(_) => final(self).root == old(self).root,
            },
    {
        proof {
            use_type_invariant(&*self);
        }
        let length = shard.backing.len();
        if (start as u128) + (length as u128) > (u64::MAX as u128) + 1 {
            return Err(MemoryError::OutOfMemory);
        }
        if find_holder(&self.root, start).is_some() {
            return Err(MemoryError::Overlap);
        }
        if let Some(least) = find_least_above(&self.root, start) {
            if length > least - start {
                return Err(MemoryError::Overlap);
            }
        }
        if height_of(&self.root) == u8::MAX {
            return Err(MemoryError::OutOfMemory);
        }
        let root = self.take_root();
        let ghost before = shard_map(root);
        let inserted = insert(root, start, shard);
        let ghost after = shard_map(Some(inserted));
        proof {
            assert forall|first: u64, second: u64|
                #![trigger after.contains_key(first), after.contains_key(second)]
                after.contains_key(first) && after.contains_key(second) && first != second implies first
                    + after.index(first).backing.spec_view_target().length <= second || second + after.index(
                    second,
                ).backing.spec_view_target().length <= first by {
                if first != start && second != start {
                    assert(before.contains_key(first) && before.contains_key(second));
                } else if first == start {
                    assert(before.contains_key(second));
                } else {
                    assert(before.contains_key(first));
                }
            }
        }
        *self = BalancedShards { root: Some(inserted) };
        Ok(())
    }
}

impl<MemoryView: SharedVolatileBytes + 'static> OrderedShardTree<MemoryView> {
    pub fn new() -> (tree: Self)
        ensures
            tree.state() == Map::<u64, MemoryShard<MemoryView>>::empty(),
    {
        let tree = OrderedShardTree { shards: BalancedShards { root: None } };
        assert(shard_map(tree.shards.root) =~= Map::<u64, MemoryShard<MemoryView>>::empty());
        tree
    }
}

impl<MemoryView: SharedVolatileBytes + 'static> CapabilityTable<
    u64,
    MemoryShard<MemoryView>,
    MemoryShard<MemoryView>,
    MemoryError,
> for OrderedShardTree<MemoryView> {
    closed spec fn state(&self) -> Map<u64, MemoryShard<MemoryView>> {
        held_shards(self.shards.root)
    }

    fn create(&mut self, identifier: u64, config: MemoryShard<MemoryView>) -> (created: Result<
        (),
        CreateError<MemoryError>,
    >) {
        proof {
            use_type_invariant(&self.shards);
        }
        if find_start(&self.shards.root, identifier).is_some() {
            return Err(CreateError::IdentifierTaken);
        }
        match self.shards.hold(identifier, config) {
            Ok(()) => {
                proof {
                    use_type_invariant(&self.shards);
                }
                assert(self.state().remove(identifier) =~= old(self).state());
                Ok(())
            },
            Err(error) => Err(CreateError::Failed(error)),
        }
    }

    fn get(&self, identifier: &u64) -> (capability: Option<&MemoryShard<MemoryView>>) {
        proof {
            use_type_invariant(&self.shards);
        }
        find_start(&self.shards.root, *identifier)
    }

    fn drop(&mut self, identifier: &u64) {
        proof {
            use_type_invariant(&self.shards);
        }
        let root = self.shards.take_root();
        let removed = remove(root, *identifier);
        self.shards = BalancedShards { root: removed };
    }

    fn duplicate_within(&mut self, identifier: &u64, new_identifier: u64) -> (duplicated: Result<
        (),
        DuplicateError<MemoryError>,
    >) {
        proof {
            use_type_invariant(&self.shards);
        }
        let (permissions, length) = match find_start(&self.shards.root, *identifier) {
            Some(shard) => (shard.permissions, shard.backing.len()),
            None => return Err(DuplicateError::NothingHeld),
        };
        if find_start(&self.shards.root, new_identifier).is_some() {
            return Err(DuplicateError::IdentifierTaken);
        }
        let duplicate = MemoryShard { backing: self.shards.narrow(*identifier, u64::MIN, length), permissions };
        match self.shards.hold(new_identifier, duplicate) {
            Ok(()) => {
                proof {
                    use_type_invariant(&self.shards);
                }
                Ok(())
            },
            Err(error) => Err(DuplicateError::Failed(error)),
        }
    }

    fn duplicate_from(&mut self, other: &mut Self, identifier: &u64, new_identifier: u64) -> (duplicated:
        Result<(), DuplicateError<MemoryError>>) {
        proof {
            use_type_invariant(&self.shards);
            use_type_invariant(&other.shards);
        }
        let (permissions, length) = match find_start(&other.shards.root, *identifier) {
            Some(shard) => (shard.permissions, shard.backing.len()),
            None => return Err(DuplicateError::NothingHeld),
        };
        if find_start(&self.shards.root, new_identifier).is_some() {
            return Err(DuplicateError::IdentifierTaken);
        }
        let duplicate = MemoryShard { backing: other.shards.narrow(*identifier, u64::MIN, length), permissions };
        match self.shards.hold(new_identifier, duplicate) {
            Ok(()) => {
                proof {
                    use_type_invariant(&self.shards);
                }
                Ok(())
            },
            Err(error) => Err(DuplicateError::Failed(error)),
        }
    }
}

impl<MemoryView: SharedVolatileBytes + 'static> MemoryCapabilityTable<MemoryView> for OrderedShardTree<MemoryView> {
    proof fn lemma_shards_are_disjoint(&self) {
    }

    proof fn lemma_reached_shards_are_held(&self) {
    }

    fn lookup(&self, address: u64) -> (found: Option<(u64, &MemoryShard<MemoryView>)>) {
        proof {
            use_type_invariant(&self.shards);
        }
        find_holder(&self.shards.root, address)
    }

    fn set_permissions(&mut self, address: &u64, permissions: MemoryPermissions) -> (set: Result<
        (),
        SetPermissionsError,
    >) {
        proof {
            use_type_invariant(&self.shards);
        }
        if find_start(&self.shards.root, *address).is_none() {
            return Err(SetPermissionsError::NothingHeld);
        }
        let mut root = self.shards.take_root();
        let ghost before = shard_map(root);
        set_permissions_at(&mut root, *address, permissions);
        proof {
            let after = shard_map(root);
            assert forall|first: u64, second: u64|
                #![trigger after.contains_key(first), after.contains_key(second)]
                after.contains_key(first) && after.contains_key(second) && first != second implies first
                    + after.index(first).backing.spec_view_target().length <= second || second + after.index(
                    second,
                ).backing.spec_view_target().length <= first by {
                assert(before.contains_key(first) && before.contains_key(second));
            }
        }
        self.shards = BalancedShards { root };
        assert(self.state().remove(*address) =~= old(self).state().remove(*address));
        Ok(())
    }

    fn split(&mut self, address: &u64, offset: u64) -> (split: Result<(), SplitError>) {
        proof {
            use_type_invariant(&self.shards);
        }
        let (permissions, length) = match find_start(&self.shards.root, *address) {
            Some(shard) => (shard.permissions, shard.backing.len()),
            None => return Err(SplitError::NothingHeld),
        };
        if offset == u64::MIN || offset >= length {
            return Err(SplitError::OutsideShard);
        }
        if height_of(&self.shards.root) == u8::MAX {
            return Err(SplitError::Failed(MemoryError::OutOfMemory));
        }
        let ghost before = shard_map(self.shards.root);
        let first = MemoryShard { backing: self.shards.narrow(*address, u64::MIN, offset), permissions };
        let second = MemoryShard { backing: self.shards.narrow(*address, offset, length - offset), permissions };
        let second_start = *address + offset;
        let mut root = self.shards.take_root();
        replace_at(&mut root, *address, first);
        proof {
            assert forall|start: u64| #[trigger] before.contains_key(start) && start != *address implies start
                + before.index(start).backing.spec_view_target().length <= *address || *address + length
                <= start by {
                assert(before.contains_key(*address));
            }
            assert(!shard_map(root).contains_key(second_start));
        }
        let inserted = insert(root, second_start, second);
        let ghost after = shard_map(Some(inserted));
        proof {
            assert(after == before.insert(*address, first).insert(second_start, second));
            assert forall|start: u64| #[trigger] after.contains_key(start) implies start + after.index(
                start,
            ).backing.spec_view_target().length <= u64::MAX + 1 by {
                if start != *address && start != second_start {
                    assert(before.contains_key(start));
                }
            }
            assert forall|one: u64, other: u64|
                #![trigger after.contains_key(one), after.contains_key(other)]
                after.contains_key(one) && after.contains_key(other) && one != other implies one + after.index(
                    one,
                ).backing.spec_view_target().length <= other || other + after.index(
                    other,
                ).backing.spec_view_target().length <= one by {
                if one != *address && one != second_start && other != *address && other != second_start {
                    assert(before.contains_key(one) && before.contains_key(other));
                }
            }
        }
        self.shards = BalancedShards { root: Some(inserted) };
        assert(self.state().remove(*address).remove(second_start) =~= old(self).state().remove(*address));
        Ok(())
    }
}

impl<MemoryView: SharedVolatileBytes + 'static> GuestMemoryAccess<MemoryView> for OrderedShardTree<MemoryView> {
    type ReadOnlyBytes<'memory> = ReadOnlyShardBytes<'memory, MemoryView>;

    type WritableBytes<'memory> = WritableShardBytes<'memory, MemoryView>;

    closed spec fn shards(&self) -> Map<u64, MemoryShard<MemoryView>> {
        held_shards(self.shards.root)
    }

    fn borrow_for_read(&self, address: u64, length: u64, access: Access) -> (borrowed: Result<
        ReadOnlyShardBytes<'_, MemoryView>,
        BorrowForReadError,
    >) {
        proof {
            use_type_invariant(&self.shards);
        }
        let (start, shard) = match find_holder(&self.shards.root, address) {
            Some(found) => found,
            None => return Err(BorrowForReadError::NotAllowed),
        };
        if !allows_access(start, shard, address, length, &access) {
            proof {
                lemma_holder_refuses(self.shards.root, start, address, length as nat, access);
            }
            return Err(BorrowForReadError::NotAllowed);
        }
        assert(self.shards().contains_key(start));
        Ok(ReadOnlyShardBytes { part: ShardPart::new(&shard.backing, address - start, length) })
    }

    fn borrow_for_write(&mut self, address: u64, length: u64) -> (borrowed: Result<
        WritableShardBytes<'_, MemoryView>,
        BorrowForWriteError,
    >) {
        proof {
            use_type_invariant(&self.shards);
        }
        let start = match find_holder(&self.shards.root, address) {
            Some((start, shard)) => {
                if !allows_access(start, shard, address, length, &Access::Write) {
                    proof {
                        lemma_holder_refuses(self.shards.root, start, address, length as nat, Access::Write);
                    }
                    return Err(BorrowForWriteError::NotWritable);
                }
                start
            },
            None => return Err(BorrowForWriteError::NotWritable),
        };
        let narrowed = self.shards.narrow(start, address - start, length);
        assert(old(self).shards().contains_key(start));
        Ok(WritableShardBytes { narrowed, table_borrow: PhantomData })
    }
}

/// No held shard allows the access when the one holder of the address refuses it.
proof fn lemma_holder_refuses<MemoryView: VolatileBytes>(
    tree: Option<Box<Node<MemoryView>>>,
    holder: u64,
    address: u64,
    length: nat,
    access: Access,
)
    requires
        wcontainers_memory_capability_table::shards_are_disjoint(shard_map(tree)),
        shard_map(tree).contains_key(holder),
        wcontainers_memory_capability_table::contains_address(holder, shard_map(tree).index(holder), address),
        !wcontainers_memory_capability_table::shard_allows_access(
            holder,
            shard_map(tree).index(holder),
            address,
            length,
            access,
        ),
    ensures
        !wcontainers_memory_capability_table::shards_allow_access(shard_map(tree), address, length, access),
{
    let shards = shard_map(tree);
    assert forall|start: u64| #[trigger] shards.contains_key(start) implies !wcontainers_memory_capability_table::shard_allows_access(
        start,
        shards.index(start),
        address,
        length,
        access,
    ) by {
        if start != holder {
            assert(shards.contains_key(holder));
        }
    }
}

impl<'memory, MemoryView: VolatileBytes> ShardPart<'memory, MemoryView> {
    #[verifier::type_invariant]
    spec fn lies_inside_backing(self) -> bool {
        self.offset + self.length <= self.backing.spec_view_target().length
    }

    fn new(backing: &'memory MemoryView, offset: u64, length: u64) -> (part: Self)
        requires
            offset + length <= backing.spec_view_target().length,
        ensures
            part.backing == backing,
            part.offset == offset,
            part.length == length,
    {
        ShardPart { backing, offset, length }
    }
}

impl<'memory, MemoryView: VolatileBytes> VolatileBytes for ReadOnlyShardBytes<'memory, MemoryView> {
    closed spec fn spec_view_target(&self) -> wcontainers_volatile_bytes::MemoryViewTarget {
        let backing = self.part.backing.spec_view_target();
        wcontainers_volatile_bytes::MemoryViewTarget {
            allocation: backing.allocation,
            start: (backing.start + self.part.offset) as nat,
            length: self.part.length,
        }
    }

    fn len(&self) -> (length: u64) {
        self.part.length
    }

    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> (bytes: Option<[u8; LENGTH]>) {
        proof {
            use_type_invariant(&self.part);
        }
        if offset > self.part.length || LENGTH as u64 > self.part.length - offset {
            return None;
        }
        self.part.backing.read_array_at(self.part.offset + offset)
    }

    fn read_at(&self, offset: u64, into: &mut [u8]) -> (count: usize) {
        proof {
            use_type_invariant(&self.part);
        }
        if offset >= self.part.length {
            return usize::MIN;
        }
        let remaining = self.part.length - offset;
        let count = if into.len() as u64 <= remaining {
            into.len()
        } else {
            remaining as usize
        };
        let (head, _) = into.split_at_mut(count);
        self.part.backing.read_at(self.part.offset + offset, head)
    }
}

impl<'memory, MemoryView: VolatileBytesMut> VolatileBytes for WritableShardBytes<'memory, MemoryView> {
    closed spec fn spec_view_target(&self) -> wcontainers_volatile_bytes::MemoryViewTarget {
        self.narrowed.spec_view_target()
    }

    fn len(&self) -> (length: u64) {
        self.narrowed.len()
    }

    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> (bytes: Option<[u8; LENGTH]>) {
        self.narrowed.read_array_at(offset)
    }

    fn read_at(&self, offset: u64, into: &mut [u8]) -> (count: usize) {
        self.narrowed.read_at(offset, into)
    }
}

impl<'memory, MemoryView: VolatileBytesMut> VolatileBytesMut for WritableShardBytes<'memory, MemoryView> {
    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH]) -> (written: bool) {
        self.narrowed.write_array_at(offset, bytes)
    }

    fn write_at(&mut self, offset: u64, bytes: &[u8]) -> (count: usize) {
        self.narrowed.write_at(offset, bytes)
    }
}

} // verus!
