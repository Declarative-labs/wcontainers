//! Loom's models of every operation two threads can run at once on the same atomic bytes: a read, a write or a copy beside a
//! write, two writes, and two views of one allocation, and its neighbour, used on two threads. Each model runs every order of
//! the threads' loads and stores, with no bound, and checks it against the documented behavior: every byte read or copied holds a
//! value that byte held at some moment, and no operation changes a byte outside its own range.
use super::*;
use loom::thread;

/// How many bytes each view the models use holds.
const LENGTH: usize = 3;

/// What the bytes of a view hold before a model starts, every byte a value no model writes.
const BEFORE: [u8; LENGTH] = [0x11, 0x22, 0x33];

/// What one thread writes.
const FIRST: [u8; LENGTH] = [0xA1, 0xA2, 0xA3];

/// What another thread writes.
const SECOND: [u8; LENGTH] = [0xB1, 0xB2, 0xB3];

/// A fresh core's memory and a view of a new allocation of `length` bytes of it.
fn allocation(memory: &mut StaticCoreMemory, length: usize) -> StaticBytes {
    memory.allocate(length as u64).unwrap()
}

/// A fresh core's memory.
fn memory() -> StaticCoreMemory {
    StaticCoreMemory::for_cores(1).pop().unwrap()
}

/// Checks that each byte read holds one of the values the stated writes left in its own place.
fn each_byte_one_of(read: [u8; LENGTH], held: &[[u8; LENGTH]]) {
    for (place, byte) in read.into_iter().enumerate() {
        assert!(
            held.iter().any(|values| values[place] == byte),
            "byte {place} read {byte:#x}, which it never held"
        );
    }
}

#[test]
fn a_read_beside_a_write_sees_each_byte_before_or_after_it() {
    loom::model(|| {
        let mut memory = memory();
        let mut view = allocation(&mut memory, LENGTH);
        view.write_array_at(0, BEFORE);
        let mut writer = view;
        let writing = thread::spawn(move || writer.write_array_at(0, FIRST));
        each_byte_one_of(view.read_array_at(0), &[BEFORE, FIRST]);
        writing.join().unwrap();
        assert_eq!(view.read_array_at::<LENGTH>(0), FIRST);
    });
}

#[test]
fn two_writes_leave_each_byte_from_one_of_them_and_a_read_sees_only_held_values() {
    loom::model(|| {
        let mut memory = memory();
        let mut view = allocation(&mut memory, LENGTH);
        view.write_array_at(0, BEFORE);
        let (mut first, mut second) = (view, view);
        let writing = thread::spawn(move || first.write_array_at(0, FIRST));
        second.write_array_at(0, SECOND);
        each_byte_one_of(view.read_array_at(0), &[FIRST, SECOND]);
        writing.join().unwrap();
        each_byte_one_of(view.read_array_at(0), &[FIRST, SECOND]);
    });
}

/// Runs the model of a copy beside a write to its source, with the source made before the target in one block or after it.
///
/// Loom replays the steps of earlier runs of a model, so every run must take the same steps; a copy picks its direction by where
/// its two ranges lie, so the source and the target are made in one block, where their order is the same in every run, and the
/// model runs once for each order, so both directions are searched.
fn copy_beside_a_write(source_first: bool) {
    loom::model(move || {
        let mut memory = memory();
        // A first allocation fills the first block, so the next block holds the next two allocations.
        allocation(&mut memory, 2 * LENGTH);
        let (mut source, mut target) = if source_first {
            let source = allocation(&mut memory, LENGTH);
            (source, allocation(&mut memory, LENGTH))
        } else {
            let target = allocation(&mut memory, LENGTH);
            (allocation(&mut memory, LENGTH), target)
        };
        source.write_array_at(0, BEFORE);
        target.write_array_at(0, SECOND);
        let (mut writer, mut copier) = (source, target);
        let writing = thread::spawn(move || writer.write_array_at(0, FIRST));
        let copying = thread::spawn(move || copier.copy_from(0, &source, 0, LENGTH));
        each_byte_one_of(target.read_array_at(0), &[SECOND, BEFORE, FIRST]);
        writing.join().unwrap();
        copying.join().unwrap();
        each_byte_one_of(target.read_array_at(0), &[BEFORE, FIRST]);
        assert_eq!(source.read_array_at::<LENGTH>(0), FIRST);
    });
}

#[test]
fn a_copy_toward_the_end_beside_a_write_to_its_source_copies_each_byte_before_or_after_it() {
    copy_beside_a_write(true);
}

#[test]
fn a_copy_toward_the_start_beside_a_write_to_its_source_copies_each_byte_before_or_after_it() {
    copy_beside_a_write(false);
}

#[test]
fn two_parts_of_one_allocation_on_two_threads_and_its_neighbour_keep_their_own_bytes() {
    loom::model(|| {
        let mut memory = memory();
        // One allocation cut in two, and the allocation made right after it in the same block.
        let mut front = allocation(&mut memory, 2 * LENGTH);
        let mut neighbour = allocation(&mut memory, LENGTH);
        let mut back = front.split_off_bare(LENGTH as u64);
        front.write_array_at(0, BEFORE);
        back.write_array_at(0, BEFORE);
        neighbour.write_array_at(0, BEFORE);
        let (mut front_writer, mut back_writer) = (front, back);
        let writing_front = thread::spawn(move || front_writer.write_array_at(0, FIRST));
        let writing_back = thread::spawn(move || {
            back_writer.write_array_at(0, SECOND);
            each_byte_one_of(front.read_array_at(0), &[BEFORE, FIRST]);
        });
        assert_eq!(neighbour.read_array_at::<LENGTH>(0), BEFORE);
        each_byte_one_of(back.read_array_at(0), &[BEFORE, SECOND]);
        writing_front.join().unwrap();
        writing_back.join().unwrap();
        assert_eq!(front.read_array_at::<LENGTH>(0), FIRST);
        assert_eq!(back.read_array_at::<LENGTH>(0), SECOND);
        assert_eq!(neighbour.read_array_at::<LENGTH>(0), BEFORE);
    });
}
