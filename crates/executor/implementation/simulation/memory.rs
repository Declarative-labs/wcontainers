//! Guest memory as owned pages, shared between spaces only where a mapping shares them.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use wcontainers_abi::{PAGE_MASK, PAGE_SIZE, Permissions};
use wcontainers_executor::memory_space::{
    CopyMemoryError, InvalidAddressError, MapMemoryError, MemorySpace, PageTable,
};
use wcontainers_processor_architecture::{MemoryDelta, ProcessorArchitecture};
use wcontainers_processor_architecture_arm64::{
    Arm64, DataAccess, InstructionFetch, PagePermission, User,
};
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

use crate::{SimulatedBytes, SimulatedMemory, SimulatedPageTable};

const PAGE_BYTES: usize = PAGE_SIZE as usize;

/// The number of changes made to any space, counted after each change is in place.
///
/// One count serves every space, since a mapping shares pages between spaces: a copy taken at a count is current while
/// the count stays.
static CHANGES: AtomicU64 = AtomicU64::new(u64::MIN);

/// A space as the architecture's memory changes, kept current between instructions without copying it again.
#[derive(Default)]
pub(crate) struct SpaceCopy {
    /// The count of changes the copy is current at; None until taken, or once a change it cannot follow is made.
    changes: Option<u64>,
    deltas: Vec<MemoryDelta<'static, Arm64<User>>>,
    /// The place in the deltas of each page's bytes, by the page's first address.
    page_bytes: BTreeMap<u64, usize>,
}

impl SpaceCopy {
    pub(crate) fn deltas(&self) -> &[MemoryDelta<'static, Arm64<User>>] {
        &self.deltas
    }

    /// Writes the bytes into the copy's pages, adding a page of zeros where the copy had no bytes.
    fn write_at(&mut self, start: u64, bytes: &[u8]) {
        for (page, within, buffer) in split_at_pages(start, bytes.len()) {
            let deltas = &mut self.deltas;
            let place = *self.page_bytes.entry(page).or_insert_with(|| {
                deltas.push(MemoryDelta::ValueAssignment {
                    start: page,
                    bytes: Cow::Owned(vec![u8::MIN; PAGE_BYTES]),
                });
                deltas.len() - 1
            });
            if let Some(MemoryDelta::ValueAssignment {
                bytes: page_bytes, ..
            }) = self.deltas.get_mut(place)
            {
                page_bytes.to_mut()[within].copy_from_slice(&bytes[buffer]);
            }
        }
    }
}

/// The bytes of one page, held by every space that maps it.
type Frame = Arc<Mutex<Box<[u8]>>>;

/// One page of a space; a page with no entry reads as zeros and allows nothing.
#[derive(Clone)]
struct Page {
    /// None while the page reads as zeros and no space shares it.
    frame: Option<Frame>,
    /// Whether this space mapped the frame from another, so that a copy of the page shares it too and an unmap ends it.
    mapped: bool,
    permissions: Permissions,
}

impl Default for Page {
    fn default() -> Self {
        Self {
            frame: None,
            mapped: false,
            permissions: Permissions::empty(),
        }
    }
}

/// The pages of one space, which the space holds and its page table reaches while the space lives.
#[derive(Default)]
pub(crate) struct SpacePages {
    /// The pages that have bytes, a mapping or permissions, by their first address.
    pages: Mutex<BTreeMap<u64, Page>>,
}

/// Returns a space of zeros that allows nothing, and the one page table that changes its pages.
pub(crate) fn create_space() -> (SimulatedMemory, SimulatedPageTable) {
    let shared = Arc::new(SpacePages::default());
    let table = SimulatedPageTable {
        shared: Arc::downgrade(&shared),
    };
    (SimulatedMemory { shared }, table)
}

/// Takes the copy anew unless no space changed since it was taken.
pub(crate) fn refresh(space: &SimulatedMemory, copy: &mut SpaceCopy) {
    let changes = CHANGES.load(Ordering::Acquire);
    if copy.changes != Some(changes) {
        *copy = space.shared.take_copy(Some(changes));
    }
}

/// Applies a change an instruction made, whatever the permissions, to the space and to the copy it ran on.
///
/// The copy stays current only if no other change came between: otherwise it is taken anew at the next refresh.
pub(crate) fn apply(
    space: &SimulatedMemory,
    delta: MemoryDelta<'_, Arm64<User>>,
    copy: &mut SpaceCopy,
) {
    match delta {
        MemoryDelta::ValueAssignment { start, bytes } => {
            let before = space.shared.write_counted(start, &bytes);
            // The copy holds each page apart, so a write to a frame another page of the space shows needs a new copy.
            if copy.changes == Some(before) && !space.shared.shows_elsewhere(start, bytes.len()) {
                copy.write_at(start, &bytes);
                copy.changes = Some(before.wrapping_add(1));
            } else {
                copy.changes = None;
            }
        }
        MemoryDelta::PermissionAssignment {
            addresses,
            permission,
        } => {
            let mut pages = space.shared.lock_pages();
            for start in page_starts(&addresses) {
                pages.entry(start).or_default().permissions = to_permissions(permission);
            }
            count_change();
            copy.changes = None;
        }
    }
}

impl SpacePages {
    /// Returns the copy of every page, current at the count of changes given (read before the pages are).
    fn take_copy(&self, changes: Option<u64>) -> SpaceCopy {
        let pages = self.lock_pages();
        let mut copy = SpaceCopy {
            changes,
            ..SpaceCopy::default()
        };
        for (&start, page) in pages.iter() {
            if let Some(permission) = to_page_permission(page.permissions) {
                copy.deltas.push(MemoryDelta::PermissionAssignment {
                    addresses: start..start + PAGE_SIZE,
                    permission,
                });
            }
            if let Some(frame) = &page.frame {
                copy.page_bytes.insert(start, copy.deltas.len());
                copy.deltas.push(MemoryDelta::ValueAssignment {
                    start,
                    bytes: Cow::Owned(lock_frame(frame).to_vec()),
                });
            }
        }
        copy
    }

    /// Returns whether another page of the space shows the frame of a page the bytes from the address lie in.
    fn shows_elsewhere(&self, start: u64, length: usize) -> bool {
        let pages = self.lock_pages();
        split_at_pages(start, length)
            .into_iter()
            .any(|(page, _, _)| {
                pages
                    .get(&page)
                    .and_then(|written| written.frame.as_ref())
                    .is_some_and(|frame| {
                        // A frame no other page holds needs no search.
                        Arc::strong_count(frame) > 1
                            && pages.iter().any(|(other, shown)| {
                                *other != page
                                    && shown
                                        .frame
                                        .as_ref()
                                        .is_some_and(|other_frame| Arc::ptr_eq(frame, other_frame))
                            })
                    })
            })
    }

    fn lock_pages(&self) -> MutexGuard<'_, BTreeMap<u64, Page>> {
        self.pages.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn find_frame(&self, page: u64) -> Option<Frame> {
        self.lock_pages()
            .get(&page)
            .and_then(|found| found.frame.clone())
    }

    /// Returns the frame of the page, given one of zeros if it had none.
    fn make_frame(&self, page: u64) -> Frame {
        self.lock_pages()
            .entry(page)
            .or_default()
            .frame
            .get_or_insert_with(new_frame)
            .clone()
    }

    /// Returns the number of bytes read, starting at the address.
    fn read_at(&self, start: u64, into: &mut [u8]) -> usize {
        for (page, within, buffer) in split_at_pages(start, into.len()) {
            match self.find_frame(page) {
                Some(frame) => into[buffer].copy_from_slice(&lock_frame(&frame)[within]),
                None => into[buffer].fill(u8::MIN),
            }
        }
        into.len()
    }

    /// Returns the number of bytes written, starting at the address.
    fn write_at(&self, start: u64, bytes: &[u8]) -> usize {
        self.write_counted(start, bytes);
        bytes.len()
    }

    /// Writes the bytes, starting at the address, and returns the count of changes before the write.
    fn write_counted(&self, start: u64, bytes: &[u8]) -> u64 {
        for (page, within, buffer) in split_at_pages(start, bytes.len()) {
            lock_frame(&self.make_frame(page))[within].copy_from_slice(&bytes[buffer]);
        }
        count_change()
    }
}

impl MemorySpace for SimulatedMemory {
    type Bytes<'space> = SimulatedBytes<'space>;
    type PageTable = SimulatedPageTable;

    fn borrow(&self, addresses: Range<u64>) -> Result<SimulatedBytes<'_>, InvalidAddressError> {
        check_inside(&addresses)?;
        Ok(SimulatedBytes {
            space: self,
            addresses,
        })
    }
}

/// Returns the pages of the table's space, refused once the space is gone.
fn reach(table: &SimulatedPageTable) -> Result<Arc<SpacePages>, InvalidAddressError> {
    table.shared.upgrade().ok_or(InvalidAddressError)
}

impl PageTable for SimulatedPageTable {
    fn set_permissions(
        &mut self,
        addresses: Range<u64>,
        allowed: Permissions,
    ) -> Result<(), InvalidAddressError> {
        check_pages(&addresses)?;
        let shared = reach(self)?;
        let mut pages = shared.lock_pages();
        for start in page_starts(&addresses) {
            pages.entry(start).or_default().permissions = allowed;
        }
        count_change();
        Ok(())
    }

    fn map_from(
        &mut self,
        addresses: Range<u64>,
        other: &Self,
        other_start: u64,
    ) -> Result<(), MapMemoryError> {
        check_pages(&addresses).map_err(MapMemoryError::InvalidAddress)?;
        let other_addresses =
            shift(&addresses, other_start).map_err(MapMemoryError::InvalidAddress)?;
        let shared = reach(self).map_err(MapMemoryError::InvalidAddress)?;
        let other = reach(other).map_err(MapMemoryError::InvalidAddress)?;
        let frames: Vec<Frame> = page_starts(&other_addresses)
            .map(|page| other.make_frame(page))
            .collect();
        let mut pages = shared.lock_pages();
        for (start, frame) in page_starts(&addresses).zip(frames) {
            let page = pages.entry(start).or_default();
            page.frame = Some(frame);
            page.mapped = true;
        }
        count_change();
        Ok(())
    }

    fn unmap_from(&mut self, addresses: Range<u64>) -> Result<(), InvalidAddressError> {
        check_pages(&addresses)?;
        let shared = reach(self)?;
        let mut pages = shared.lock_pages();
        for (_, page) in pages.range_mut(addresses) {
            if page.mapped {
                page.frame = None;
                page.mapped = false;
            }
        }
        count_change();
        Ok(())
    }

    fn copy_from(
        &mut self,
        addresses: Range<u64>,
        other: &Self,
        other_start: u64,
    ) -> Result<(), CopyMemoryError> {
        check_pages(&addresses).map_err(CopyMemoryError::InvalidAddress)?;
        let other_addresses =
            shift(&addresses, other_start).map_err(CopyMemoryError::InvalidAddress)?;
        let shared = reach(self).map_err(CopyMemoryError::InvalidAddress)?;
        let other = reach(other).map_err(CopyMemoryError::InvalidAddress)?;
        let copied: Vec<Option<Page>> = {
            let other_pages = other.lock_pages();
            page_starts(&other_addresses)
                .map(|start| other_pages.get(&start).map(copy_page))
                .collect()
        };
        let mut pages = shared.lock_pages();
        for (start, page) in page_starts(&addresses).zip(copied) {
            match page {
                Some(page) => pages.insert(start, page),
                None => pages.remove(&start),
            };
        }
        count_change();
        Ok(())
    }
}

impl VolatileBytes for SimulatedBytes<'_> {
    fn len(&self) -> u64 {
        self.addresses.end - self.addresses.start
    }

    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> Option<[u8; LENGTH]> {
        if !holds(self.len(), offset, LENGTH) {
            return None;
        }
        let mut bytes = [u8::MIN; LENGTH];
        self.read_at(offset, &mut bytes);
        Some(bytes)
    }

    fn read_at(&self, offset: u64, into: &mut [u8]) -> usize {
        let count = within(self.len(), offset, into.len());
        if count == usize::MIN {
            return count;
        }
        self.space
            .shared
            .read_at(self.addresses.start + offset, &mut into[..count])
    }
}

impl VolatileBytesMut for SimulatedBytes<'_> {
    /// Checks that all the bytes fit first, so that an array that does not fit writes nothing.
    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH]) -> bool {
        let fits = holds(self.len(), offset, LENGTH);
        if fits {
            self.write_at(offset, &bytes);
        }
        fits
    }

    fn write_at(&mut self, offset: u64, bytes: &[u8]) -> usize {
        let count = within(self.len(), offset, bytes.len());
        if count == usize::MIN {
            return count;
        }
        self.space
            .shared
            .write_at(self.addresses.start + offset, &bytes[..count])
    }
}

/// Counts a change now in place, and returns the count of changes before it.
fn count_change() -> u64 {
    CHANGES.fetch_add(1, Ordering::AcqRel)
}

fn new_frame() -> Frame {
    Arc::new(Mutex::new(vec![u8::MIN; PAGE_BYTES].into_boxed_slice()))
}

fn lock_frame(frame: &Frame) -> MutexGuard<'_, Box<[u8]>> {
    frame.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Returns the page as a copy carries it: a mapped frame shared, an owned one copied.
fn copy_page(page: &Page) -> Page {
    let frame = match &page.frame {
        Some(frame) if page.mapped => Some(Arc::clone(frame)),
        Some(frame) => Some(Arc::new(Mutex::new(lock_frame(frame).clone()))),
        None => None,
    };
    Page {
        frame,
        mapped: page.mapped,
        permissions: page.permissions,
    }
}

fn check_inside(addresses: &Range<u64>) -> Result<(), InvalidAddressError> {
    let bounds = Arm64::<User>::ADDRESSABLE.start..=Arm64::<User>::ADDRESSABLE.end;
    let inside = bounds.contains(&addresses.start)
        && bounds.contains(&addresses.end)
        && addresses.start <= addresses.end;
    if inside {
        Ok(())
    } else {
        Err(InvalidAddressError)
    }
}

fn check_pages(addresses: &Range<u64>) -> Result<(), InvalidAddressError> {
    check_inside(addresses)?;
    if addresses.start & PAGE_MASK == u64::MIN && addresses.end & PAGE_MASK == u64::MIN {
        Ok(())
    } else {
        Err(InvalidAddressError)
    }
}

/// Returns the addresses as long as the given ones that start at the start, refused unless they are whole pages.
fn shift(addresses: &Range<u64>, start: u64) -> Result<Range<u64>, InvalidAddressError> {
    let end = start
        .checked_add(addresses.end - addresses.start)
        .ok_or(InvalidAddressError)?;
    check_pages(&(start..end))?;
    Ok(start..end)
}

/// Returns the first address of each page of addresses that start a page.
fn page_starts(addresses: &Range<u64>) -> impl Iterator<Item = u64> + use<> {
    addresses.clone().step_by(PAGE_BYTES)
}

/// Returns each page the bytes from the start touch, with the bytes' place in the page and in the buffer.
fn split_at_pages(start: u64, length: usize) -> Vec<(u64, Range<usize>, Range<usize>)> {
    let mut parts = Vec::new();
    let mut done = usize::MIN;
    while done < length {
        let address = start + done as u64;
        let within = to_count(address & PAGE_MASK);
        let count = (PAGE_BYTES - within).min(length - done);
        parts.push((
            address & !PAGE_MASK,
            within..within + count,
            done..done + count,
        ));
        done += count;
    }
    parts
}

/// Returns the length as a count of host bytes, at most the most the host can count.
fn to_count(length: u64) -> usize {
    usize::try_from(length).unwrap_or(usize::MAX)
}

/// Returns how many bytes a copy of a buffer of `buffer` bytes at the offset moves in bytes of the length: the shorter
/// of the buffer and what lies from the offset to the end, none from past the end.
fn within(length: u64, offset: u64, buffer: usize) -> usize {
    buffer.min(to_count(length.saturating_sub(offset)))
}

/// Returns whether all of an array of `array` bytes at the offset lies inside bytes of the length.
fn holds(length: u64, offset: u64, array: usize) -> bool {
    u64::try_from(array)
        .ok()
        .and_then(|array| offset.checked_add(array))
        .is_some_and(|end| end <= length)
}

/// Returns what the page allows as ARM64 sees it; a page that allows nothing is held unmapped.
fn to_page_permission(permissions: Permissions) -> Option<PagePermission> {
    if permissions.is_empty() {
        return None;
    }
    // ARM64 has no page that can be written and not read; Linux gives such a page read and write.
    let data_access = if permissions.contains(Permissions::WRITE) {
        DataAccess::ReadWrite
    } else if permissions.contains(Permissions::READ) {
        DataAccess::ReadOnly
    } else {
        DataAccess::Forbidden
    };
    let instruction_fetch = if permissions.contains(Permissions::EXECUTE) {
        InstructionFetch::Allowed
    } else {
        InstructionFetch::Forbidden
    };
    Some(PagePermission::Mapped {
        data_access,
        instruction_fetch,
    })
}

fn to_permissions(permission: PagePermission) -> Permissions {
    match permission {
        PagePermission::Unmapped => Permissions::empty(),
        PagePermission::Mapped {
            data_access,
            instruction_fetch,
        } => {
            let data = match data_access {
                DataAccess::Forbidden => Permissions::empty(),
                DataAccess::ReadOnly => Permissions::READ,
                DataAccess::ReadWrite => Permissions::READ.union(Permissions::WRITE),
            };
            match instruction_fetch {
                InstructionFetch::Forbidden => data,
                InstructionFetch::Allowed => data.union(Permissions::EXECUTE),
            }
        }
    }
}
