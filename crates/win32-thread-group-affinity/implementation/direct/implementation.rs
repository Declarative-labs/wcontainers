//! Windows's own processor group affinity calls, made through windows-sys, and the active processors with their identification, read from the registry.
#![cfg(all(target_os = "windows", target_arch = "aarch64"))]

use std::ffi::c_void;
use std::io;
use std::mem::{offset_of, size_of};
use std::ptr;

use wcontainers_win32_thread_group_affinity::Win32ThreadGroupAffinity;
use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Kernel::PROCESSOR_NUMBER;
use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_QWORD, RegGetValueW};
use windows_sys::Win32::System::SystemInformation::{
    GROUP_AFFINITY, GROUP_RELATIONSHIP, GetLogicalProcessorInformationEx, PROCESSOR_GROUP_INFO,
    RelationGroup, SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcessorNumberEx, GetCurrentThread, GetThreadGroupAffinity, SetThreadGroupAffinity,
};

/// The registry key of one logical processor, before its index among the active processors.
///
/// https://learn.microsoft.com/en-us/windows-hardware/drivers/install/hklm-hardware-description-system
const PROCESSOR_KEY: &str = r"HARDWARE\DESCRIPTION\System\CentralProcessor\";

/// The value, in a processor's key, that holds the Main ID Register the processor reports, named by the register's encoding.
///
/// https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/MIDR-EL1--Main-ID-Register
const MAIN_IDENTIFICATION_VALUE: &str = "CP 4000";

/// The calls of the running Windows.
pub struct DirectThreadGroupAffinity;

/// A processor group and a mask of the processors in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroupAffinity {
    pub group: u16,
    pub mask: usize,
}

/// The processor's number is at or above the number of bits of a group's mask.
#[derive(Debug, PartialEq)]
pub struct ProcessorOutOfRange {
    pub group: u16,
    pub number: u8,
}

/// Why the active processors could not be listed.
#[derive(Debug)]
pub enum ActiveProcessorsError {
    /// Windows refused to describe its processor groups.
    GroupsUndescribed(io::Error),
    /// The description of the groups was shorter than its layout.
    GroupsMalformed { length: usize },
    /// A processor's identification could not be read from its registry key.
    IdentificationUnreadable { key: String, error: io::Error },
}

/// Writes text as the UTF-16 Windows reads, ended by a zero.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([u16::MIN]).collect()
}

/// Reads `LENGTH` bytes at `offset`, when they lie inside.
fn bytes_at<const LENGTH: usize>(bytes: &[u8], offset: usize) -> Option<[u8; LENGTH]> {
    bytes
        .get(offset..offset.checked_add(LENGTH)?)
        .and_then(|found| found.try_into().ok())
}

/// Reads each active group's number and the mask of its active processors from the group relationship Windows wrote.
fn parse_groups(bytes: &[u8]) -> Option<Vec<(u16, usize)>> {
    let relationship = offset_of!(SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX, Anonymous);
    let groups = u16::from_ne_bytes(bytes_at(
        bytes,
        relationship + offset_of!(GROUP_RELATIONSHIP, ActiveGroupCount),
    )?);
    let first = relationship + offset_of!(GROUP_RELATIONSHIP, GroupInfo);
    (u16::MIN..groups)
        .map(|group| {
            let info = first + usize::from(group) * size_of::<PROCESSOR_GROUP_INFO>();
            let mask = usize::from_ne_bytes(bytes_at(
                bytes,
                info + offset_of!(PROCESSOR_GROUP_INFO, ActiveProcessorMask),
            )?);
            Some((group, mask))
        })
        .collect()
}

/// Lists each active group with the mask of its active processors.
fn active_groups() -> Result<Vec<(u16, usize)>, ActiveProcessorsError> {
    let mut length: u32 = u32::MIN;
    #[expect(
        unsafe_code,
        reason = "asks for the length the description needs: with no buffer Windows writes only the length, through a pointer to a local"
    )]
    let _ =
        unsafe { GetLogicalProcessorInformationEx(RelationGroup, ptr::null_mut(), &mut length) };
    let mut buffer = vec![u64::MIN; (length as usize).div_ceil(size_of::<u64>())];
    let mut written = u32::try_from(buffer.len() * size_of::<u64>()).unwrap_or(u32::MAX);
    #[expect(
        unsafe_code,
        reason = "Windows writes at most `written` bytes into the buffer, which holds that many and is aligned for the description"
    )]
    let described = unsafe {
        GetLogicalProcessorInformationEx(RelationGroup, buffer.as_mut_ptr().cast(), &mut written)
    };
    if described == i32::from(false) {
        return Err(ActiveProcessorsError::GroupsUndescribed(
            io::Error::last_os_error(),
        ));
    }
    let bytes: Vec<u8> = buffer
        .iter()
        .flat_map(|word| word.to_ne_bytes())
        .take(written as usize)
        .collect();
    parse_groups(&bytes).ok_or(ActiveProcessorsError::GroupsMalformed {
        length: bytes.len(),
    })
}

/// Reads the Main ID Register of the active processor with the index given, from its registry key.
fn identification(index: usize) -> Result<u64, ActiveProcessorsError> {
    let key = format!("{PROCESSOR_KEY}{index}");
    let (wide_key, wide_value) = (wide(&key), wide(MAIN_IDENTIFICATION_VALUE));
    let mut value = u64::MIN;
    let mut length = size_of::<u64>() as u32;
    #[expect(
        unsafe_code,
        reason = "both names end in a zero, and Windows writes at most `length` bytes, one u64, into a local"
    )]
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            wide_key.as_ptr(),
            wide_value.as_ptr(),
            RRF_RT_REG_QWORD,
            ptr::null_mut(),
            (&raw mut value).cast::<c_void>(),
            &mut length,
        )
    };
    if status != ERROR_SUCCESS {
        return Err(ActiveProcessorsError::IdentificationUnreadable {
            key,
            error: io::Error::from_raw_os_error(status as i32),
        });
    }
    Ok(value)
}

impl Win32ThreadGroupAffinity for DirectThreadGroupAffinity {
    type GroupAffinity = GroupAffinity;
    type ThreadGroupAffinityError = io::Error;
    type SetThreadGroupAffinityError = io::Error;
    type GroupAffinityOfOneError = ProcessorOutOfRange;
    type ActiveProcessorsError = ActiveProcessorsError;

    fn thread_group_affinity(&self) -> Result<GroupAffinity, io::Error> {
        let mut affinity = GROUP_AFFINITY {
            Mask: usize::MIN,
            Group: u16::MIN,
            Reserved: [u16::MIN; 3],
        };
        #[expect(
            unsafe_code,
            reason = "Windows writes one GROUP_AFFINITY into a local; the current thread's pseudo handle needs no closing"
        )]
        let read = unsafe { GetThreadGroupAffinity(GetCurrentThread(), &mut affinity) };
        if read == i32::from(false) {
            return Err(io::Error::last_os_error());
        }
        Ok(GroupAffinity {
            group: affinity.Group,
            mask: affinity.Mask,
        })
    }

    fn set_thread_group_affinity(&self, affinity: &GroupAffinity) -> Result<(), io::Error> {
        let affinity = GROUP_AFFINITY {
            Mask: affinity.mask,
            Group: affinity.group,
            Reserved: [u16::MIN; 3],
        };
        #[expect(
            unsafe_code,
            reason = "Windows reads one GROUP_AFFINITY from a local and is asked for no earlier one; the current thread's pseudo handle needs no closing"
        )]
        let set = unsafe { SetThreadGroupAffinity(GetCurrentThread(), &affinity, ptr::null_mut()) };
        if set == i32::from(false) {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    fn group_affinity_of_one(
        &self,
        group: u16,
        number: u8,
    ) -> Result<GroupAffinity, ProcessorOutOfRange> {
        let mask = 1usize
            .checked_shl(u32::from(number))
            .ok_or(ProcessorOutOfRange { group, number })?;
        Ok(GroupAffinity { group, mask })
    }

    fn current_processor(&self) -> (u16, u8) {
        let mut number = PROCESSOR_NUMBER {
            Group: u16::MIN,
            Number: u8::MIN,
            Reserved: u8::MIN,
        };
        #[expect(
            unsafe_code,
            reason = "Windows writes one PROCESSOR_NUMBER into a local"
        )]
        unsafe {
            GetCurrentProcessorNumberEx(&mut number)
        };
        (number.Group, number.Number)
    }

    fn active_processors(&self) -> Result<Vec<(u16, u8, u64)>, ActiveProcessorsError> {
        let mut processors = Vec::new();
        for (group, mask) in active_groups()? {
            for number in (u8::MIN..).take(usize::BITS as usize) {
                if mask & 1 << number != usize::MIN {
                    processors.push((group, number, identification(processors.len())?));
                }
            }
        }
        Ok(processors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makes_an_affinity_of_one_processor_only_below_the_bits_of_a_mask() {
        let last = (usize::BITS - 1) as u8;
        for number in [u8::MIN, 1, last] {
            assert_eq!(
                DirectThreadGroupAffinity.group_affinity_of_one(1, number),
                Ok(GroupAffinity {
                    group: 1,
                    mask: 1 << number
                })
            );
        }
        assert_eq!(
            DirectThreadGroupAffinity.group_affinity_of_one(u16::MIN, last + 1),
            Err(ProcessorOutOfRange {
                group: u16::MIN,
                number: last + 1
            })
        );
    }

    #[test]
    fn reads_each_active_groups_mask_from_a_written_relationship() {
        let relationship = offset_of!(SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX, Anonymous);
        let first = relationship + offset_of!(GROUP_RELATIONSHIP, GroupInfo);
        let masks = [usize::MAX, 1];
        let mut bytes = vec![u8::MIN; first + masks.len() * size_of::<PROCESSOR_GROUP_INFO>()];
        let count = relationship + offset_of!(GROUP_RELATIONSHIP, ActiveGroupCount);
        bytes[count..count + size_of::<u16>()].copy_from_slice(&(masks.len() as u16).to_ne_bytes());
        for (group, mask) in masks.iter().enumerate() {
            let at = first
                + group * size_of::<PROCESSOR_GROUP_INFO>()
                + offset_of!(PROCESSOR_GROUP_INFO, ActiveProcessorMask);
            bytes[at..at + size_of::<usize>()].copy_from_slice(&mask.to_ne_bytes());
        }
        assert_eq!(
            parse_groups(&bytes),
            Some(vec![(u16::MIN, usize::MAX), (1, 1)])
        );
        assert_eq!(parse_groups(&bytes[..bytes.len() - 1]), None);
    }
}
