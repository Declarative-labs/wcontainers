//! Map's lent memory through both glues, as a program sees it. The serving glue lends memory of its own from a pool
//! that a later Map of the same length reuses, so what each Map shows and what its Unmap gives back must follow
//! D3D11_MAP (d3d11.h) whatever an earlier lending left in the block:
//! - D3D11_MAP_WRITE_DISCARD (4): the contents are undefined, so every byte lent reads zero, neither the
//!   implementation's bytes nor an earlier lending's;
//! - every other kind: the implementation's bytes, and zero past their end, never an earlier lending's;
//! - D3D11_MAP_READ (1) gives nothing back at Unmap; every other kind gives back every byte the program left;
//! - a kind D3D11_MAP does not declare is refused before the implementation sees it.
//!
//! Its own test program, so that the pool holds only the blocks these tests lend: a block given back at Unmap is the one
//! the next Map of the same length on the thread takes.

#![forbid(unsafe_code)]

use wcontainers_component_object_model::constants::E_INVALIDARG;
use wcontainers_component_object_model::structures::Hmodule;
use wcontainers_direct3d_11::enumerations::{CreateDeviceFlag, Map, Usage};
use wcontainers_direct3d_11::names::ID3D11_DEVICE_CONTEXT_MAP;
use wcontainers_direct3d_11::structures::{BufferDesc, Texture2DDesc};
use wcontainers_direct3d_11::{Device as _, DeviceContext as _, Direct3D11, ResourceRef};
use wcontainers_direct3d_11_direct::{SystemDevice, SystemDeviceContext, SystemDirect3D11, served};
use wcontainers_direct3d_11_recorder::{self as recorder, RecordedBytes, Recorder};
use wcontainers_direct3d_common::enumerations::{DriverType, FeatureLevel};
use wcontainers_directx_graphics_infrastructure::enumerations::Format;
use wcontainers_directx_graphics_infrastructure::structures::SampleDesc;
use wcontainers_memory_write_logs::memory_writer::MemoryWriter;
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

/// The one test running: held by each test for its whole run (the generator opens every test with it, src/glue_write.rs
/// `serialized`), so that the tests run one at a time on any number of test threads: the lies planned, the objects alive
/// and the calls counted are the whole program's.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Waits until no other test of this file runs, and holds that until the guard drops. A test that failed while holding it
/// leaves it to the next (the lock is taken back, not refused).
fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// D3D11_MAP's five kinds.
const READ: Map = Map(1);
const WRITE: Map = Map(2);
const READ_WRITE: Map = Map(3);
const WRITE_DISCARD: Map = Map(4);
const WRITE_NO_OVERWRITE: Map = Map(5);
/// Every kind but the discarding one, which show the implementation's bytes.
const KEEPING: [Map; 4] = [READ, WRITE, READ_WRITE, WRITE_NO_OVERWRITE];

/// What an earlier lending's program left in every byte of the pool's block.
const EARLIER: u8 = 0xab;
/// The implementation's bytes.
const OWN: u8 = 0x5c;
/// What the program writes over the memory lent.
const WRITTEN: u8 = 0x31;
/// D3D11_SDK_VERSION.
const SDK_VERSION: u32 = 7;
/// The buffer's bytes.
const WIDTH: u32 = 256;

fn device() -> (
    SystemDevice<SystemDirect3D11>,
    SystemDeviceContext<SystemDirect3D11>,
) {
    let (device, _, context) = served(Recorder)
        .create_device(
            None,
            DriverType(1),
            Hmodule(0),
            CreateDeviceFlag(0),
            &[FeatureLevel(0xb000)],
            SDK_VERSION,
        )
        .expect("a device");
    (device, context)
}

/// A buffer the system made.
type Buffer = <SystemDirect3D11 as Direct3D11>::Buffer;

fn buffer_desc() -> BufferDesc {
    BufferDesc {
        byte_width: WIDTH,
        usage: Usage(0),
        bind_flags: 1,
        cpu_access_flags: 0,
        misc_flags: 0,
        structure_byte_stride: 0,
    }
}

/// Maps the buffer for writing, writes `EARLIER` over every byte lent, and unmaps it: the pool's block for this length
/// then holds `EARLIER` in every byte, for the next Map to take. Returns the length lent.
fn leave_earlier_bytes(context: &SystemDeviceContext<SystemDirect3D11>, buffer: &Buffer) -> usize {
    let mut mapped = context
        .map(ResourceRef::Buffer(buffer), 0, WRITE, 0)
        .expect("a Map");
    assert!(
        mapped.data.len() >= u64::from(WIDTH),
        "at least the description's bytes are lent"
    );
    let lent = usize::try_from(mapped.data.len()).expect("a length");
    mapped
        .data
        .write(&mut MemoryWriter::new(), &vec![EARLIER; lent]);
    drop(mapped);
    context.unmap(ResourceRef::Buffer(buffer), 0);
    lent
}

/// Maps the buffer as `kind` over the implementation's bytes `own`, and returns every byte the program sees; unmapped.
fn shown(
    context: &SystemDeviceContext<SystemDirect3D11>,
    buffer: &Buffer,
    kind: Map,
    own: Vec<u8>,
) -> Vec<u8> {
    RecordedBytes::lend_next(own);
    let mapped = context
        .map(ResourceRef::Buffer(buffer), 0, kind, 0)
        .expect("a Map");
    let mut bytes = vec![WRITTEN; usize::try_from(mapped.data.len()).expect("a length")];
    mapped.data.read(&mut MemoryWriter::new(), &mut bytes);
    drop(mapped);
    context.unmap(ResourceRef::Buffer(buffer), 0);
    bytes
}

#[test]
fn a_discarding_map_shows_zeros_never_an_earlier_lending_nor_the_implementations_bytes() {
    let _serial = serial();
    let (device, context) = device();
    let buffer = device
        .create_buffer(&buffer_desc(), None)
        .expect("a buffer");
    let lent = leave_earlier_bytes(&context, &buffer);
    // Implementation's bytes longer than any length lent, so that only the discarding kind clears the block.
    assert_eq!(
        shown(&context, &buffer, WRITE_DISCARD, vec![OWN; 1 << 22]),
        vec![0; lent],
        "every byte of a discarded lending reads zero"
    );
}

#[test]
fn a_keeping_map_shows_the_implementations_bytes_and_zeros_past_them() {
    let _serial = serial();
    let (device, context) = device();
    let buffer = device
        .create_buffer(&buffer_desc(), None)
        .expect("a buffer");
    for kind in KEEPING {
        let lent = leave_earlier_bytes(&context, &buffer);
        assert_eq!(
            shown(&context, &buffer, kind, vec![OWN; lent]),
            vec![OWN; lent],
            "{kind:?}: the implementation's bytes, every one"
        );
        // Implementation's bytes shorter than the length lent, by about half and by one: the rest of the reused block
        // reads zero.
        for less in [lent / 2, 1] {
            let lent = leave_earlier_bytes(&context, &buffer);
            let short = lent - less;
            let mut wanted = vec![OWN; short];
            wanted.resize(lent, 0);
            assert_eq!(
                shown(&context, &buffer, kind, vec![OWN; short]),
                wanted,
                "{kind:?}, {less} short: the implementation's bytes, then zeros"
            );
        }
    }
}

#[test]
fn only_a_reading_map_gives_nothing_back_at_unmap() {
    let _serial = serial();
    let (device, context) = device();
    let buffer = device
        .create_buffer(&buffer_desc(), None)
        .expect("a buffer");
    for kind in [READ, WRITE, READ_WRITE, WRITE_DISCARD, WRITE_NO_OVERWRITE] {
        let lent = leave_earlier_bytes(&context, &buffer);
        RecordedBytes::lend_next(vec![OWN; lent]);
        let mut mapped = context
            .map(ResourceRef::Buffer(&buffer), 0, kind, 0)
            .expect("a Map");
        mapped
            .data
            .write(&mut MemoryWriter::new(), &vec![WRITTEN; lent]);
        drop(mapped);
        context.unmap(ResourceRef::Buffer(&buffer), 0);
        let wanted = if kind.0 == READ.0 {
            vec![OWN; lent]
        } else {
            vec![WRITTEN; lent]
        };
        // In order: the program's bytes reach the implementation's memory before its Unmap, which ends that memory.
        assert_eq!(
            RecordedBytes::at_last_unmap(),
            Some(wanted.clone()),
            "{kind:?}: what the implementation's memory holds when its Unmap runs"
        );
        assert_eq!(
            RecordedBytes::last_lent(),
            Some(wanted),
            "{kind:?}: what the implementation holds after the Unmap"
        );
    }
}

/// Checks the recorder's count of reads and writes past the end of its bytes, which the test below reads.
///
/// A read or a write that reaches past the end counts one; one that ends at the end, or lies inside, counts none; a copy
/// counts none, even past the end of either view.
#[test]
fn the_recorder_counts_each_read_and_write_past_the_end_of_its_bytes() {
    let _serial = serial();
    let mut bytes = RecordedBytes::new();
    let end = bytes.len();
    let before = RecordedBytes::requests_past_the_end();
    let mut into = [0_u8; 4];
    bytes.read_at(&mut MemoryWriter::new(), end - 4, &mut into);
    bytes.write_at(&mut MemoryWriter::new(), end - 4, &into);
    assert_eq!(
        RecordedBytes::requests_past_the_end(),
        before,
        "requests that end at the end"
    );
    bytes.read_at(&mut MemoryWriter::new(), end - 3, &mut into);
    assert_eq!(
        RecordedBytes::requests_past_the_end(),
        before + 1,
        "a read one byte past the end"
    );
    bytes.write_at(&mut MemoryWriter::new(), end - 3, &into);
    assert_eq!(
        RecordedBytes::requests_past_the_end(),
        before + 2,
        "a write one byte past the end"
    );
    // A copy of 4 bytes, all inside the source, to 3 before the target's end: one byte reaches past it.
    let source = RecordedBytes::new();
    bytes.copy_from(&mut MemoryWriter::new(), end - 3, &source, 0, 4);
    assert_eq!(
        RecordedBytes::requests_past_the_end(),
        before + 2,
        "a copy one byte past the end of the target"
    );
    // And one that reaches past the end of the source.
    bytes.copy_from(&mut MemoryWriter::new(), 0, &source, end - 3, 4);
    assert_eq!(
        RecordedBytes::requests_past_the_end(),
        before + 2,
        "a copy one byte past the end of the source"
    );
}

/// A Map over implementation bytes shorter than the length lent, by about half and by one, of every kind: the glue asks
/// those bytes for none past their end (the owner's requirement; the recorder counts each request that does), reading
/// them in at Map and writing the program's bytes back at Unmap, which leaves the implementation's bytes the program's
/// first ones (its own for a reading Map, which gives nothing back).
#[test]
fn a_map_over_shorter_bytes_asks_them_for_none_past_their_end() {
    let _serial = serial();
    let (device, context) = device();
    let buffer = device
        .create_buffer(&buffer_desc(), None)
        .expect("a buffer");
    for kind in [READ, WRITE, READ_WRITE, WRITE_DISCARD, WRITE_NO_OVERWRITE] {
        let lent = leave_earlier_bytes(&context, &buffer);
        for short in [lent / 2, lent - 1] {
            let before = RecordedBytes::requests_past_the_end();
            RecordedBytes::lend_next(vec![OWN; short]);
            let mut mapped = context
                .map(ResourceRef::Buffer(&buffer), 0, kind, 0)
                .expect("a Map");
            mapped
                .data
                .write(&mut MemoryWriter::new(), &vec![WRITTEN; lent]);
            drop(mapped);
            context.unmap(ResourceRef::Buffer(&buffer), 0);
            assert_eq!(
                RecordedBytes::requests_past_the_end(),
                before,
                "{kind:?}, {short} of {lent} bytes: no request past their end"
            );
            let wanted = if kind.0 == READ.0 {
                vec![OWN; short]
            } else {
                vec![WRITTEN; short]
            };
            assert_eq!(
                RecordedBytes::last_lent(),
                Some(wanted),
                "{kind:?}, {short} of {lent} bytes: the implementation's after the Unmap"
            );
        }
    }
}

#[test]
fn a_kind_d3d11_map_does_not_declare_never_reaches_the_implementation() {
    let _serial = serial();
    let (device, context) = device();
    let buffer = device
        .create_buffer(&buffer_desc(), None)
        .expect("a buffer");
    let before = recorder::calls(ID3D11_DEVICE_CONTEXT_MAP).len();
    for kind in [Map(0), Map(6), Map(-1), Map(i32::MAX)] {
        assert_eq!(
            context.map(ResourceRef::Buffer(&buffer), 0, kind, 0).err(),
            Some(E_INVALIDARG),
            "{kind:?}"
        );
    }
    assert_eq!(
        recorder::calls(ID3D11_DEVICE_CONTEXT_MAP).len(),
        before,
        "no undeclared kind reached the implementation"
    );
    for kind in [READ, WRITE_NO_OVERWRITE] {
        let mapped = context
            .map(ResourceRef::Buffer(&buffer), 0, kind, 0)
            .expect("the first and last kinds D3D11_MAP declares");
        drop(mapped);
        context.unmap(ResourceRef::Buffer(&buffer), 0);
    }
    assert_eq!(recorder::calls(ID3D11_DEVICE_CONTEXT_MAP).len(), before + 2);
}

/// A Map whose pitches the serving glue cannot lend (a row pitch of u32::MAX, past any resource's bytes) is refused with
/// E_FAIL, and the implementation's mapping is given back by an Unmap of the same texture and subresource: subresource 1
/// of a 2D texture of two levels, so that neither the resource nor the subresource can be another's.
#[test]
fn a_mapping_whose_pitches_cannot_be_lent_is_unmapped_as_mapped() {
    let _serial = serial();
    let (device, context) = device();
    let desc = Texture2DDesc {
        width: 16,
        height: 16,
        mip_levels: 2,
        array_size: 1,
        format: Format(28),
        sample_desc: SampleDesc {
            count: 1,
            quality: 0,
        },
        usage: Usage(0),
        bind_flags: 0x8,
        cpu_access_flags: 0,
        misc_flags: 0,
    };
    let others = [
        device.create_texture_2d(&desc, &[]).expect("a texture"),
        device.create_texture_2d(&desc, &[]).expect("a texture"),
    ];
    let texture = device.create_texture_2d(&desc, &[]).expect("a texture");
    let from = recorder::arguments_logged();
    RecordedBytes::pitches_next(u32::MAX, u32::MAX);
    assert_eq!(
        context
            .map(ResourceRef::Texture2D(&texture), 1, WRITE, 0)
            .err(),
        Some(wcontainers_component_object_model::constants::E_FAIL)
    );
    let received = recorder::arguments_since(from);
    let map = received
        .iter()
        .find(|line| line.starts_with("ID3D11DeviceContext::Map("))
        .expect("the Map reached the implementation");
    let mapped = map
        .split("resource=")
        .nth(1)
        .and_then(|rest| rest.split(", ").next())
        .expect("the resource mapped")
        .to_string();
    let unmaps: Vec<&String> = received
        .iter()
        .filter(|line| line.starts_with("ID3D11DeviceContext::Unmap("))
        .collect();
    assert_eq!(
        unmaps,
        [&format!(
            "ID3D11DeviceContext::Unmap(resource={mapped}, subresource=1)"
        )],
        "the implementation's mapping given back as it was made"
    );
    drop(others);
}

/// A subresource stays busy from the start of its Unmap to its end: a Map of it from another thread while the
/// implementation's Unmap is under way (after the program's bytes were written back) is refused with E_INVALIDARG and
/// never reaches the implementation; once the Unmap has ended, the same Map from another thread is lent.
#[test]
fn a_subresource_stays_busy_until_its_unmap_ends() {
    let _serial = serial();
    let (device, context) = device();
    let buffer = device
        .create_buffer(&buffer_desc(), None)
        .expect("a buffer");
    let mapped = context
        .map(ResourceRef::Buffer(&buffer), 0, WRITE, 0)
        .expect("a Map");
    drop(mapped);
    let maps_before = recorder::calls(ID3D11_DEVICE_CONTEXT_MAP).len();
    let during: std::sync::Arc<
        std::sync::Mutex<Option<Option<wcontainers_component_object_model::structures::HResult>>>,
    > = std::sync::Arc::default();
    let (other_context, other_buffer, seen) = (context.clone(), buffer.clone(), during.clone());
    RecordedBytes::during_next_unmap(move || {
        let answer = std::thread::spawn(move || {
            let answer = other_context
                .map(ResourceRef::Buffer(&other_buffer), 0, WRITE, 0)
                .map(drop)
                .err();
            if answer.is_none() {
                other_context.unmap(ResourceRef::Buffer(&other_buffer), 0);
            }
            answer
        })
        .join()
        .expect("the other thread's Map ended");
        *seen
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(answer);
    });
    context.unmap(ResourceRef::Buffer(&buffer), 0);
    let answered = during
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take();
    assert_eq!(
        answered,
        Some(Some(E_INVALIDARG)),
        "a Map from another thread during the Unmap is refused"
    );
    assert_eq!(
        recorder::calls(ID3D11_DEVICE_CONTEXT_MAP).len(),
        maps_before,
        "the refused Map never reached the implementation"
    );
    let (other_context, other_buffer) = (context.clone(), buffer.clone());
    let after = std::thread::spawn(move || {
        let answer = other_context
            .map(ResourceRef::Buffer(&other_buffer), 0, WRITE, 0)
            .map(drop)
            .err();
        other_context.unmap(ResourceRef::Buffer(&other_buffer), 0);
        answer
    })
    .join()
    .expect("the other thread's Map ended");
    assert_eq!(
        after, None,
        "after the Unmap ended, a Map from another thread is lent"
    );
    assert_eq!(
        recorder::calls(ID3D11_DEVICE_CONTEXT_MAP).len(),
        maps_before + 1,
        "that Map reached the implementation"
    );
}

/// The glue refuses only the same subresource mapped twice (its record is by context, resource and subresource): two
/// buffers mapped at once are each lent, each through memory of its own, and each Unmap ends only its own.
#[test]
fn two_resources_mapped_at_once_are_each_lent_memory_of_their_own() {
    let _serial = serial();
    let (device, context) = device();
    let first = device
        .create_buffer(&buffer_desc(), None)
        .expect("a buffer");
    let second = device
        .create_buffer(&buffer_desc(), None)
        .expect("a second buffer");
    let maps_before = recorder::calls(ID3D11_DEVICE_CONTEXT_MAP).len();
    let mut one = context
        .map(ResourceRef::Buffer(&first), 0, WRITE, 0)
        .expect("the first buffer mapped");
    let mut other = context
        .map(ResourceRef::Buffer(&second), 0, WRITE, 0)
        .expect("the second buffer mapped while the first is");
    assert_eq!(
        recorder::calls(ID3D11_DEVICE_CONTEXT_MAP).len(),
        maps_before + 2,
        "both Maps reached the implementation"
    );
    let lent = usize::try_from(one.data.len().min(other.data.len())).expect("a length");
    one.data.write(&mut MemoryWriter::new(), &vec![OWN; lent]);
    other
        .data
        .write(&mut MemoryWriter::new(), &vec![WRITTEN; lent]);
    let (mut seen_one, mut seen_other) = (vec![0_u8; lent], vec![0_u8; lent]);
    one.data.read(&mut MemoryWriter::new(), &mut seen_one);
    other.data.read(&mut MemoryWriter::new(), &mut seen_other);
    assert_eq!(
        (seen_one, seen_other),
        (vec![OWN; lent], vec![WRITTEN; lent]),
        "each view holds what was written through it"
    );
    context.unmap(ResourceRef::Buffer(&first), 0);
    let mut still = vec![0_u8; lent];
    other.data.read(&mut MemoryWriter::new(), &mut still);
    assert_eq!(
        still,
        vec![WRITTEN; lent],
        "the first Unmap left the second mapping lent"
    );
    context.unmap(ResourceRef::Buffer(&second), 0);
    drop((one, other));
}

/// The serving glue lends a subresource at most its rows a page apart, or 64 KiB for a small one (lengths.rs
/// `within_served_bound_*`): an implementation's pitches past that are refused (E_FAIL) and its mapping given back. The 8
/// by 8 level of a 16 by 16 RGBA8 texture: 8 rows 8192 bytes apart are 64 KiB, lent; 8193 apart, refused.
#[test]
fn pitches_at_the_served_bound_are_lent_and_one_past_it_refused() {
    let _serial = serial();
    let (device, context) = device();
    let desc = Texture2DDesc {
        width: 16,
        height: 16,
        mip_levels: 2,
        array_size: 1,
        format: Format(28),
        sample_desc: SampleDesc {
            count: 1,
            quality: 0,
        },
        usage: Usage(0),
        bind_flags: 0x8,
        cpu_access_flags: 0,
        misc_flags: 0,
    };
    let texture = device.create_texture_2d(&desc, &[]).expect("a texture");
    RecordedBytes::pitches_next(8192, 8192 * 8);
    let lent = context
        .map(ResourceRef::Texture2D(&texture), 1, WRITE, 0)
        .map(drop);
    assert_eq!(lent, Ok(()), "pitches at the bound are lent");
    context.unmap(ResourceRef::Texture2D(&texture), 1);
    let from = recorder::arguments_logged();
    RecordedBytes::pitches_next(8193, 8193 * 8);
    assert_eq!(
        context
            .map(ResourceRef::Texture2D(&texture), 1, WRITE, 0)
            .err(),
        Some(wcontainers_component_object_model::constants::E_FAIL),
        "pitches one past the bound are refused"
    );
    let unmaps = recorder::arguments_since(from)
        .iter()
        .filter(|line| line.starts_with("ID3D11DeviceContext::Unmap("))
        .count();
    assert_eq!(unmaps, 1, "the implementation's mapping given back");
}
