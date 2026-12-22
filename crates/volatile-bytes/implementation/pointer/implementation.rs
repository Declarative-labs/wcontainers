//! Bytes at a pointer for a length, which another party may change at any moment, reached only by the C library's
//! `memmove`.

mod recording;

use core::ffi::c_void;

use vstd::invariant::{AtomicInvariant, InvariantPredicate};
use vstd::prelude::*;
use vstd::resource::map::{GhostMapAuth, GhostPersistentPointsTo};
use vstd::resource::Loc;
use vstd::{open_atomic_invariant, open_atomic_invariant_in_proof};
use wcontainers_invariant_namespace::InvariantNamespace;
use wcontainers_memory_write_logs::allocation_ownership::*;
use wcontainers_memory_write_logs::allocation_ownership::{
    AddressSpaceToken as _, AllocationAttachmentFractionToken as _,
    AllocationOwnershipFractionToken as _,
};
use wcontainers_memory_write_logs::memory_allocation::MemoryWriteLogs as _;
use wcontainers_memory_write_logs::memory_allocation::*;
use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_memory_write_logs::memory_writer::*;
use wcontainers_memory_write_logs::writer_policy::*;
use wcontainers_memory_write_logs::*;
use wcontainers_memory_write_logs_atomic_invariant::{
    AddressSpaceToken, AttachmentFractionToken, MemoryWriteLogs, MemoryWriter,
};
use wcontainers_volatile_bytes::{SharedVolatileBytesMut, VolatileBytes, VolatileBytesMut};

use crate::recording::*;

// TODO: the copies call the C library's memmove because Rust has no copy that tolerates a source another party changes. Check on https://github.com/rust-lang/rust/issues/158947 (volatile atomics), https://github.com/rust-lang/rfcs/pull/3301 (a per-byte atomic copy) and https://github.com/rust-lang/rfcs/pull/2728 (volatile atomics); replace the call with Rust's own copy when one is stable.

/// The C library's `memmove`, which `copy` reads back by a volatile load so that the compiler cannot know which
/// function it calls and so cannot replace the call with its own copy.
static MEMMOVE: unsafe extern "C" fn(*mut c_void, *const c_void, usize) -> *mut c_void = libc::memmove;

verus! {

/// The count of no bytes: the length of an empty buffer, and of a copy that moves nothing.
const NO_BYTES: usize = usize::MIN;

/// The offset a copy is given for an end that is a buffer, which it does not use.
const BUFFER_OFFSET: u64 = u64::MIN;

/// A pointer and a length, made only by `PointerAndLength::new`, whose promise every copy relies on.
pub struct PointerAndLength {
    pointer: *mut u8,
    length: usize,
    contents: Ghost<Seq<u8>>,
}

impl PointerAndLength {
    /// # Safety
    /// For as long as this value and every view made from it live:
    /// - the `length` bytes from `pointer` are valid for reads and writes from any thread, reaching them never traps, no
    ///   one forms a reference or a slice over any of them, and every party reaches them as ordinary cached memory;
    /// - when `PointerBytes::new` makes them an allocation they hold `contents`, one value per byte;
    /// - every party that reads or writes them from then on is a memory writer of that allocation, in an address space
    ///   one of the views is attached to, with the allocation's turn while its policy is `Serial`, and writes only what
    ///   the policy allows; so while a memory writer has exclusive access no other party writes them;
    /// - no other allocation covers any of these bytes (no other `PointerAndLength`, slice or reference of this program),
    ///   so the logs that `PointerBytes::new` makes, which only the views hold, are the only logs of them.
    #[expect(unsafe_code, reason = "the promise each pointer and length makes, on which every copy relies")]
    #[allow(reviewable::proof_only_argument, reason = "the values the bytes start with are known only to proofs")]
    pub unsafe fn new(pointer: *mut u8, length: usize, contents: Ghost<Seq<u8>>) -> (made: PointerAndLength)
        ensures
            made.length() == length,
            made.contents() == contents@,
        no_unwind
    {
        PointerAndLength { pointer, length, contents }
    }

    /// How many bytes the pointer reaches.
    pub closed spec fn length(self) -> usize {
        self.length
    }

    /// The values the bytes hold when `PointerBytes::new` makes them an allocation.
    pub closed spec fn contents(self) -> Seq<u8> {
        self.contents@
    }
}

/// What every view of one allocation's bytes agrees on: the allocation, the address of its first byte, and its snapshots.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) ghost struct LogsKey {
    pub(crate) location: MemoryAllocationLoc,
    pub(crate) base: usize,
    pub(crate) snapshots: Loc,
}

/// The logs of one allocation, with snapshots of how they were, the count of which is `taken`.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct HeldLogs {
    pub(crate) tracked logs: MemoryWriteLogs,
    pub(crate) tracked snapshots: GhostMapAuth<nat, WriterEventLogs>,
    pub(crate) ghost taken: nat,
}

/// The rule that the held logs are of the allocation and that each snapshot is a consistent start of them.
pub(crate) struct KeepsLogs;

impl InvariantPredicate<LogsKey, HeldLogs> for KeepsLogs {
    closed spec fn inv(key: LogsKey, held: HeldLogs) -> bool {
        &&& held.logs.allocation_location() == key.location
        &&& held.snapshots.id() == key.snapshots
        &&& forall|snapshot: nat| #[trigger]
            held.snapshots@.contains_key(snapshot) ==> {
                &&& snapshot < held.taken
                &&& extends(held.logs.logs(), held.snapshots@.index(snapshot))
                &&& logs_are_consistent(held.snapshots@.index(snapshot))
            }
    }
}

/// The logs of one allocation, which every view of its bytes holds and any memory writer of it opens.
pub(crate) type LogsInvariant = AtomicInvariant<LogsKey, HeldLogs, KeepsLogs>;

/// The attachment a view reaches its bytes through, its allocation's logs, and where in the allocation it starts.
// VERUS: the plain build keeps the fields of a proof-only struct but erases the proof code that reads them, so the struct allows its unread fields.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct PointerProof {
    pub(crate) tracked attachment: AttachmentFractionToken,
    // VERUS: an invariant has no copy, so the views share one made permanent, which a proof can copy as a reference.
    pub(crate) tracked logs: &'static LogsInvariant,
    pub(crate) ghost start: nat,
}

/// The address of the byte at the position of an allocation whose first byte is at the base, wrapping as the copies do.
pub open spec fn address_of(base: usize, position: nat) -> usize {
    base.wrapping_add(position as usize)
}

/// Bytes at a pointer for a length, which another party, such as a guest, a C caller or another process, may read and
/// write at any moment.
///
/// While the other party writes, each byte a read copies is some value that byte held during the call; the bytes of one
/// call need not come from one moment, and a byte may be read more than once. A write stores only the bytes of the view,
/// each its new value, possibly more than once. Nothing here orders this program's other memory, atomics or locks. It
/// does not keep the memory alive.
pub struct PointerBytes {
    /// The address of the first byte, whose provenance `new` exposed.
    address: usize,
    length: usize,
    proof: Tracked<PointerProof>,
}

impl PointerBytes {
    #[verifier::type_invariant]
    spec fn is_view(self) -> bool {
        let attachment = self.proof@.attachment.attachment();
        let identifier = attachment.ownership.allocation.identifier;
        &&& attachment.owns_its_allocation()
        &&& attachment.identifier.coherence is Coherent
        &&& self.proof@.logs.namespace() == InvariantNamespace::MemoryWriteLogs as int
        &&& self.key().location == identifier.location
        &&& identifier.length <= usize::MAX
        &&& self.proof@.start + self.length <= identifier.length
        &&& self.address == address_of(self.key().base, self.proof@.start)
    }

    /// What every view of the bytes' allocation agrees on.
    pub(crate) closed spec fn key(self) -> LogsKey {
        self.proof@.logs.constant()
    }

    /// Whether the memory writer checkpointed in the view's allocation and, with exclusive access, the logs are a consistent snapshot of its logs now.
    pub closed spec fn records_loads(
        self,
        writer_state: MemoryWriterState,
        logs: WriterEventLogs,
        snapshot: Option<GhostPersistentPointsTo<nat, WriterEventLogs>>,
    ) -> bool {
        let attachment = self.spec_view_target().attachment;
        &&& is_checkpointed(writer_state, attachment)
        &&& has_exclusive_access(writer_state, attachment) ==> {
            &&& snapshot is Some
            &&& snapshot->Some_0.id() == self.key().snapshots
            &&& snapshot->Some_0@.1 == logs
            &&& logs_are_consistent(logs)
            &&& are_logs_of_exclusive_writer(logs, writer_state, attachment)
        }
    }

    /// Makes the volatile bytes of the memory the pointer and length give, a new allocation in a new address space the memory writer is all of.
    #[allow(unused_variables, reason = "only proof code uses the memory writer, and the plain build has none")]
    pub fn new(config: PointerAndLength, memory_writer: &mut MemoryWriter) -> (bytes: PointerBytes)
        ensures
            bytes.spec_view_target().start == 0,
            bytes.spec_view_target().length == config.length(),
            bytes.spec_view_target().attachment.ownership.is_fully_coherent(),
            bytes.spec_view_target().attachment.attachment_fraction == 1real,
            forall|position: nat|
                position < config.length()
                    ==> #[trigger] bytes.spec_view_target().attachment.ownership.allocation.policy_starting_values.index(
                    position,
                ) == ISet::<u8>::empty().insert(config.contents()[position as int]),
            has_exclusive_access_since_checkpoint(
                final(memory_writer).writer_state(),
                bytes.spec_view_target().attachment,
            ),
            forall|write: ByteValue| #[trigger]
                (bytes.spec_view_target().attachment.ownership.allocation.policy.allows)(write),
            ({
                let address_space = bytes.spec_view_target().attachment.identifier.address_space;
                &&& !old(memory_writer).writer_state().belongs_to(address_space)
                &&& final(memory_writer).writer_state().has_turn(
                    address_space,
                    bytes.spec_view_target().attachment.ownership.allocation.identifier.location,
                )
                &&& final(memory_writer).writer_state() == (MemoryWriterState {
                    memberships: old(memory_writer).writer_state().memberships.insert(
                        address_space,
                        final(memory_writer).writer_state().membership(address_space),
                    ),
                    ..old(memory_writer).writer_state()
                })
            }),
        no_unwind
    {
        // VERUS: the macro writes a field pattern out in full, which the lint against redundant patterns refuses, so the
        // fields are bound to other names first.
        let PointerAndLength { pointer: first, length: count, contents: values } = config;
        let (pointer, length, contents) = (first, count, values);
        // The cast exposes the provenance of the pointer, which every copy reaches the bytes with.
        let address = pointer as usize;
        let tracked proof;
        proof {
            assert(usize::MAX <= u64::MAX);
            let tracked (token, membership) = MemoryWriter::new_address_space();
            let address_space = token.identity();
            let unjoined = memory_writer.writer_state();
            memory_writer.lemma_membership_fraction_is_bounded(&membership);
            memory_writer.combine_membership(address_space, membership);
            let initial_contents = Seq::new(length as nat, |position: int| contents@[position]);
            let identifier = MemoryAllocationIdentifier {
                location: arbitrary(),
                machine: arbitrary(),
                length: length as u64,
                initial_contents,
            };
            let policy = WriterPolicy {
                allows: |write: ByteValue| true,
                access_ordering: AccessOrdering::Parallel,
            };
            let tracked (ownership, mut logs, turn) = MemoryWriter::new_allocation(
                identifier,
                policy,
            );
            // The making memory writer takes the allocation's turn, as it would if the policy were `Serial`.
            memory_writer.accept_turn(address_space, turn);
            let tracked attachment = memory_writer.attach_first(
                &mut logs,
                ownership,
                &token,
                Coherence::Coherent,
            );
            let attached = memory_writer.writer_state();
            assert(attached.memberships =~= unjoined.memberships.insert(
                address_space,
                attached.membership(address_space),
            ));
            assert(has_exclusive_access_since_checkpoint(attached, attachment.attachment()));
            assert forall|position: nat| position < length implies #[trigger] attachment.attachment().ownership.allocation.policy_starting_values.index(
                position,
            ) == ISet::<u8>::empty().insert(contents@[position as int]) by {
                assert(identifier.initial_values().index(position) == ISet::<u8>::empty().insert(
                    initial_contents[position as int],
                ));
            }
            let tracked (snapshots, unused) = GhostMapAuth::<nat, WriterEventLogs>::new(
                Map::empty(),
            );
            let key = LogsKey {
                location: logs.allocation_location(),
                base: address,
                snapshots: snapshots.id(),
            };
            let tracked held = HeldLogs { logs, snapshots, taken: 0 };
            let tracked invariant = LogsInvariant::new(
                key,
                held,
                InvariantNamespace::MemoryWriteLogs as int,
            );
            proof = PointerProof { attachment, logs: vstd::modes::tracked_static_ref(invariant), start: 0 };
            assert(address_of(address, 0) == address);
        }
        PointerBytes { address, length, proof: Tracked(proof) }
    }
}

/// Copies `length` bytes with the C library's `memmove` as if all were read before any is written, and returns the value each byte was copied with.
// VERUS: vstd gives verified code no pointer of a slice, so the one copy takes a buffer and a view for each end and a
// constant names which it reads, which the compiler resolves.
#[allow(reviewable::code_not_verified, reason = "the one call to the C library's memmove, which Verus cannot check")]
#[allow(reviewable::proof_only_argument, reason = "the logs a copy found and their snapshot exist only in proofs")]
#[inline(always)]
#[allow(unused_variables, reason = "a copy reads only the ends its kind names")]
// It never unwinds: the C library's `memmove` does not, as the standard library's own `copy`, which the compiler turns
// into a call to it, is marked https://github.com/rust-lang/rust/blob/1.100.1/library/core/src/intrinsics/mod.rs#L3257-L3259
// and the volatile load's one check stops the program without unwinding
// https://github.com/rust-lang/rust/blob/1.100.1/library/core/src/ptr/mod.rs#L2152-L2165
#[verifier::external_body]
fn copy<const INTO_BUFFER: bool, const OUT_OF_BUFFER: bool>(
    into: &mut [u8],
    destination: &PointerBytes,
    offset: u64,
    out_of: &[u8],
    source: &PointerBytes,
    source_offset: u64,
    length: usize,
    memory_writer: &MemoryWriter,
    found: Ghost<WriterEventLogs>,
    snapshot: Tracked<Option<GhostPersistentPointsTo<nat, WriterEventLogs>>>,
) -> (copied: Ghost<Seq<u8>>)
    requires
        INTO_BUFFER ==> old(into)@.len() == length,
        !INTO_BUFFER ==> offset + length <= destination.spec_view_target().length,
        OUT_OF_BUFFER ==> out_of@.len() == length,
        !OUT_OF_BUFFER ==> source_offset + length <= source.spec_view_target().length,
        !OUT_OF_BUFFER && length > 0 ==> source.records_loads(
            memory_writer.writer_state(),
            found@,
            snapshot@,
        ),
    ensures
        // TRUSTED (the C library's memmove): it copies `length` bytes, and the last value it stores to a byte is the one
        // returned for that byte.
        copied@.len() == length,
        // TRUSTED (the C library's memmove): a buffer of this program ends holding the value returned for each of its bytes.
        INTO_BUFFER ==> final(into)@ == copied@,
        // TRUSTED (the C library's memmove): each value it stores to a byte is one it loaded from the matching source byte
        // during the call.
        !OUT_OF_BUFFER ==> forall|index: int|
            #![trigger copied@[index]]
            // TRUSTED (the C library's memmove): when the source and the destination are the same bytes it may load and
            // store nothing, which leaves each byte as storing back the value returned for it, at a moment it held that
            // value, would.
            0 <= index < length ==> {
                // TRUSTED (the chip): the value returned for each byte of an allocation is the value of one load of it,
                // or, when nothing loads it, a value it holds at one moment of the call, as one load would have.
                let state = memory_writer.writer_state();
                let attachment = source.spec_view_target().attachment;
                let first = (source.spec_view_target().start + source_offset) as nat;
                let position = (first + index) as nat;
                // TRUSTED (the chip): with exclusive access, after no non-coherent write, that value is one possible for
                // the logs as the copy found them, which is the first of observe_read's two requirements.
                &&& exclusive_read_is_possible(state, found@, attachment, position, copied@[index])
                // TRUSTED (the chip): beside other writers, that value meets the read's promise for the log as the read
                // of that byte is recorded, after the reads of the bytes before it, which is observe_read's second.
                &&& shared_read_is_allowed(
                    after_reads(state, attachment, first, copied@.take(index)),
                    attachment,
                    position,
                    copied@[index],
                )
            },
    no_unwind
{
    if length == NO_BYTES {
        return Ghost::assume_new();
    }
    // SAFETY: the requirements put the `length` bytes of each end inside a buffer of this program or inside a view, whose
    // bytes the promise of `PointerAndLength::new` keeps readable and writable with no reference over them, reached
    // through the provenance `PointerBytes::new` exposed.
    let to = if INTO_BUFFER {
        into.as_mut_ptr()
    } else {
        core::ptr::with_exposed_provenance_mut::<u8>(destination.address.wrapping_add(offset as usize))
    };
    // SAFETY: so neither buffer is over the view's bytes.
    let from = if OUT_OF_BUFFER {
        out_of.as_ptr()
    } else {
        core::ptr::with_exposed_provenance::<u8>(source.address.wrapping_add(source_offset as usize))
    };
    // SAFETY: the two ends may overlap, which `memmove` allows.
    #[expect(unsafe_code, reason = "the one foreign call, to the C library's memmove, that every copy uses")]
    // SAFETY: what `memmove` does with a source another party changes meanwhile is the C library's: each byte it stores is
    // a value it loaded from the source byte during the call, it may load or store a byte more than once, where the two
    // overlap no byte it stores is loaded back, and where the two are the same bytes it may load and store nothing.
    unsafe {
        // SAFETY: `MEMMOVE` is a static that lives for the whole program and holds a valid function pointer, so the
        // volatile load reads a valid value.
        let memmove = (&raw const MEMMOVE).read_volatile();
        memmove(to.cast(), from.cast(), length);
    }
    Ghost::assume_new()
}

/// Reads exactly the bytes the caller asks for, which the caller's requirement keeps inside the view.
impl VolatileBytes for PointerBytes {
    type MemoryWriter = MemoryWriter;

    // Every party reaches the bytes as ordinary cached memory, which the promise of `PointerAndLength::new` states.
    open spec fn coherence() -> Coherence {
        Coherence::Coherent
    }

    closed spec fn spec_view_target(&self) -> MemoryViewTarget {
        MemoryViewTarget {
            attachment: self.proof@.attachment.attachment(),
            start: self.proof@.start,
            length: self.length as u64,
        }
    }

    proof fn lemma_attachment_has_coherence_of_bytes(tracked &self) {
        use_type_invariant(self);
    }

    fn len(&self) -> u64 {
        proof {
            assert(usize::MAX <= u64::MAX);
        }
        self.length as u64
    }

    fn read_array_at<const LENGTH: usize>(
        &self,
        memory_writer: &mut MemoryWriter,
        offset: u64,
    ) -> [u8; LENGTH] {
        let mut bytes: [u8; LENGTH] = wcontainers_standard_library_assumptions::fill_array(u8::MIN);
        self.read_at(memory_writer, offset, &mut bytes);
        bytes
    }

    #[allow(unused_variables, reason = "only proof code uses the values copied and the proofs taken apart, and the plain build has none")]
    fn read_at(&self, memory_writer: &mut MemoryWriter, offset: u64, into: &mut [u8]) {
        proof {
            use_type_invariant(self);
            assert(usize::MAX <= u64::MAX);
        }
        let length = into.len();
        let ghost unread = memory_writer.writer_state();
        let ghost target = self.spec_view_target();
        let tracked mut snapshot: Option<GhostPersistentPointsTo<nat, WriterEventLogs>> = None;
        let tracked mut kept: Option<GhostPersistentPointsTo<nat, WriterEventLogs>> = None;
        let ghost mut found = WriterEventLogs::empty();
        open_atomic_invariant!(self.proof.borrow().logs => held => {
            proof {
                if length > NO_BYTES {
                    let tracked made = checkpoint_and_snapshot(
                        memory_writer,
                        &mut held,
                        &self.proof.borrow().attachment,
                        self.key(),
                    );
                    found = held.logs.logs();
                    snapshot = Some(made.duplicate());
                    kept = Some(made);
                }
            }
        });
        let ghost checkpointed = memory_writer.writer_state();
        let none: [u8; NO_BYTES] = [];
        let copied = copy::<true, false>(
            into,
            self,
            BUFFER_OFFSET,
            none.as_slice(),
            self,
            offset,
            length,
            memory_writer,
            Ghost(found),
            Tracked(snapshot),
        );
        open_atomic_invariant!(self.proof.borrow().logs => held => {
            proof {
                if length > NO_BYTES {
                    let tracked kept = kept.tracked_unwrap();
                    let attachment = self.spec_view_target().attachment;
                    kept.agree(&held.snapshots);
                    if !has_exclusive_access(checkpointed, attachment) {
                        memory_writer.lemma_log_kept_without_exclusive_access(
                            &held.logs,
                            &self.proof.borrow().attachment,
                        );
                    }
                    record_loads(
                        memory_writer,
                        &mut held,
                        &self.proof.borrow().attachment,
                        &kept,
                        self.key(),
                        unread,
                        found,
                        target,
                        offset,
                        copied@,
                    );
                }
            }
        });
    }
}

/// Writes exactly the bytes the caller gives, which the caller's requirement keeps inside the view.
impl VolatileBytesMut for PointerBytes {
    fn write_array_at<const LENGTH: usize>(
        &mut self,
        memory_writer: &mut MemoryWriter,
        offset: u64,
        bytes: [u8; LENGTH],
    ) {
        // VERUS: vstd marks `as_slice`, but not the coercion of `&bytes`, as never unwinding, so the slice is taken with `as_slice`.
        self.write_at(memory_writer, offset, bytes.as_slice());
    }

    fn write_at(&mut self, memory_writer: &mut MemoryWriter, offset: u64, bytes: &[u8]) {
        proof {
            use_type_invariant(&*self);
            assert(usize::MAX <= u64::MAX);
        }
        let length = bytes.len();
        let mut nothing: [u8; NO_BYTES] = [];
        copy::<false, true>(
            &mut nothing,
            self,
            offset,
            bytes,
            self,
            BUFFER_OFFSET,
            length,
            memory_writer,
            Ghost(WriterEventLogs::empty()),
            Tracked(None),
        );
        let ghost target = self.spec_view_target();
        open_atomic_invariant!(self.proof.borrow().logs => held => {
            proof {
                if length > NO_BYTES {
                    record_stores(
                        memory_writer,
                        &mut held,
                        &self.proof.borrow().attachment,
                        self.key(),
                        target,
                        offset,
                        bytes@,
                    );
                }
            }
        });
    }

    #[allow(unused_variables, reason = "only proof code uses the values copied and the proofs taken apart, and the plain build has none")]
    fn copy_from(
        &mut self,
        memory_writer: &mut MemoryWriter,
        offset: u64,
        source: &PointerBytes,
        source_offset: u64,
        length: usize,
    ) {
        proof {
            use_type_invariant(&*self);
            use_type_invariant(source);
            assert(usize::MAX <= u64::MAX);
            assert(may_write(
                memory_writer.writer_state(),
                self.spec_view_target(),
                offset,
                Seq::<u8>::empty(),
            ));
        }
        let ghost before = *memory_writer;
        let ghost unread = memory_writer.writer_state();
        let ghost source_target = source.spec_view_target();
        let ghost target = self.spec_view_target();
        let tracked mut snapshot: Option<GhostPersistentPointsTo<nat, WriterEventLogs>> = None;
        let tracked mut kept: Option<GhostPersistentPointsTo<nat, WriterEventLogs>> = None;
        let ghost mut found = WriterEventLogs::empty();
        open_atomic_invariant!(source.proof.borrow().logs => held => {
            proof {
                if length > NO_BYTES {
                    let tracked made = checkpoint_and_snapshot(
                        memory_writer,
                        &mut held,
                        &source.proof.borrow().attachment,
                        source.key(),
                    );
                    found = held.logs.logs();
                    snapshot = Some(made.duplicate());
                    kept = Some(made);
                }
            }
        });
        let ghost checkpointed = memory_writer.writer_state();
        let mut nothing: [u8; NO_BYTES] = [];
        let none: [u8; NO_BYTES] = [];
        let copied = copy::<false, false>(
            &mut nothing,
            self,
            offset,
            none.as_slice(),
            source,
            source_offset,
            length,
            memory_writer,
            Ghost(found),
            Tracked(snapshot),
        );
        open_atomic_invariant!(source.proof.borrow().logs => held => {
            proof {
                if length > NO_BYTES {
                    let tracked kept = kept.tracked_unwrap();
                    let attachment = source_target.attachment;
                    kept.agree(&held.snapshots);
                    if !has_exclusive_access(checkpointed, attachment) {
                        memory_writer.lemma_log_kept_without_exclusive_access(
                            &held.logs,
                            &source.proof.borrow().attachment,
                        );
                    }
                    record_loads(
                        memory_writer,
                        &mut held,
                        &source.proof.borrow().attachment,
                        &kept,
                        source.key(),
                        unread,
                        found,
                        source_target,
                        source_offset,
                        copied@,
                    );
                }
            }
        });
        let ghost read = *memory_writer;
        proof {
            assert(may_write(unread, target, offset, copied@));
            // The reads keep the memory writer's turns, as the interface's lemma on logged accesses says.
            assert(reads_are_logged(
                read.writer_state(),
                before.writer_state(),
                source_target,
                source_offset,
                copied@,
            ));
            assert(read.writer_state().membership(target.attachment.identifier.address_space).turns
                == unread.membership(target.attachment.identifier.address_space).turns);
            lemma_writes_stay_allowed(read.writer_state(), unread, target, offset, copied@);
        }
        open_atomic_invariant!(self.proof.borrow().logs => held => {
            proof {
                if length > NO_BYTES {
                    record_stores(
                        memory_writer,
                        &mut held,
                        &self.proof.borrow().attachment,
                        self.key(),
                        target,
                        offset,
                        copied@,
                    );
                }
            }
        });
        proof {
            assert(reads_are_logged(
                read.writer_state(),
                unread,
                source_target,
                source_offset,
                copied@,
            ));
        }
    }
}

/// Slices the pointer and length; the promise of `PointerAndLength::new` covers each part.
impl SharedVolatileBytesMut for PointerBytes {
    proof fn borrow_attachment(tracked &self) -> (tracked attachment: &AttachmentFractionToken) {
        use_type_invariant(self);
        &self.proof.borrow().attachment
    }

    fn slice(&mut self, offset: u64, length: u64) -> (sliced: PointerBytes) {
        proof {
            use_type_invariant(&*self);
            assert(usize::MAX <= u64::MAX);
        }
        let address = self.address.wrapping_add(offset as usize);
        let tracked part;
        proof {
            part = split_view(self.proof.borrow_mut(), offset as nat);
            lemma_address_of_later(self.key().base, self.proof@.start, offset as nat);
        }
        PointerBytes { address, length: length as usize, proof: Tracked(part) }
    }

    #[allow(unused_variables, reason = "only proof code uses the values copied and the proofs taken apart, and the plain build has none")]
    fn combine(&mut self, other: PointerBytes) {
        proof {
            use_type_invariant(&*self);
            use_type_invariant(&other);
        }
        let PointerBytes { address: _, length: _, proof: other_proof } = other;
        proof {
            combine_views(self.proof.borrow_mut(), other_proof.get());
        }
    }

    fn split_off(&mut self, offset: u64) -> (rest: PointerBytes) {
        proof {
            use_type_invariant(&*self);
            assert(usize::MAX <= u64::MAX);
        }
        let address = self.address.wrapping_add(offset as usize);
        let rest_length = self.length - offset as usize;
        let tracked part;
        proof {
            part = split_view(self.proof.borrow_mut(), offset as nat);
            lemma_address_of_later(self.key().base, self.proof@.start, offset as nat);
        }
        self.length = offset as usize;
        PointerBytes { address, length: rest_length, proof: Tracked(part) }
    }

    #[allow(unused_variables, reason = "only proof code uses the values copied and the proofs taken apart, and the plain build has none")]
    fn rejoin(&mut self, rest: PointerBytes) {
        proof {
            use_type_invariant(&*self);
            use_type_invariant(&rest);
        }
        let PointerBytes { address: _, length: rest_length, proof: rest_proof } = rest;
        proof {
            combine_views(self.proof.borrow_mut(), rest_proof.get());
        }
        self.length = self.length + rest_length;
    }

    proof fn attach_subsequent(
        tracked &mut self,
        tracked copy: &mut PointerBytes,
        tracked credit: vstd::invariant::OpenInvariantCredit,
        tracked memory_writer: &MemoryWriter,
        tracked address_space: &AddressSpaceToken,
        ownership_fraction: real,
    ) {
        use_type_invariant(&*self);
        use_type_invariant(&*copy);
        let tracked logs = self.proof.borrow().logs;
        open_atomic_invariant_in_proof!(credit => logs => held => {
            attach_view(
                self.proof.borrow_mut(),
                copy.proof.borrow_mut(),
                &mut held.logs,
                memory_writer,
                address_space,
                ownership_fraction,
            );
        });
    }

    #[allow(unused_variables, reason = "only proof code uses the values copied and the proofs taken apart, and the plain build has none")]
    fn destroy_attachment_into(&mut self, other: PointerBytes) {
        proof {
            use_type_invariant(&*self);
            use_type_invariant(&other);
        }
        let PointerBytes { address: _, length: _, proof: other_proof } = other;
        let tracked logs = self.proof.borrow().logs;
        open_atomic_invariant!(logs => held => {
            proof {
                destroy_view(self.proof.borrow_mut(), other_proof.get(), &mut held.logs);
            }
        });
    }

    #[allow(unused_variables, reason = "only proof code uses the memory writer and the policy, and the plain build has none")]
    fn replace_policy(
        self,
        memory_writer: &MemoryWriter,
        policy: Ghost<WriterPolicy>,
    ) -> (replaced: PointerBytes) {
        proof {
            use_type_invariant(&self);
        }
        // VERUS: the macro writes a field pattern out in full, which the lint against redundant patterns refuses, so the
        // fields are bound to other names first.
        let PointerBytes { address: first, length: count, proof: held } = self;
        let (address, length, proof) = (first, count, held);
        let tracked replaced_proof;
        let tracked logs = proof.borrow().logs;
        open_atomic_invariant!(logs => held => {
            proof {
                replaced_proof = replace_view_policy(proof.get(), memory_writer, &mut held.logs, policy@);
            }
        });
        PointerBytes { address, length, proof: Tracked(replaced_proof) }
    }
}

} // verus!
