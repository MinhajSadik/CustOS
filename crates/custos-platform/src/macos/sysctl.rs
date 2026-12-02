use std::ffi::CStr;
use std::io;
use std::mem::size_of;
use std::ptr;

pub(crate) const KINFO_PROC_SIZE: usize = 648;
const ATTEMPTS: usize = 3;

pub(crate) fn by_name_u64(name: &CStr) -> Option<u64> {
    let mut value: u64 = 0;
    let mut length = size_of::<u64>();
    let status = unsafe {
        libc::sysctlbyname(
            name.as_ptr(),
            (&raw mut value).cast(),
            &raw mut length,
            ptr::null_mut(),
            0,
        )
    };
    (status == 0 && length == size_of::<u64>()).then_some(value)
}

pub(crate) fn by_name_string(name: &CStr) -> Option<String> {
    let mut length: libc::size_t = 0;
    let status = unsafe {
        libc::sysctlbyname(
            name.as_ptr(),
            ptr::null_mut(),
            &raw mut length,
            ptr::null_mut(),
            0,
        )
    };
    if status != 0 || length <= 1 {
        return None;
    }
    let mut buffer = vec![0u8; length];
    let status = unsafe {
        libc::sysctlbyname(
            name.as_ptr(),
            buffer.as_mut_ptr().cast(),
            &raw mut length,
            ptr::null_mut(),
            0,
        )
    };
    if status != 0 {
        return None;
    }
    buffer.truncate(length.min(buffer.len()));
    let text = buffer.split(|byte| *byte == 0).next().unwrap_or_default();
    String::from_utf8(text.to_vec())
        .ok()
        .filter(|value| !value.is_empty())
}

pub(crate) fn process_table() -> Option<Vec<u8>> {
    let mut management = [libc::CTL_KERN, libc::KERN_PROC, libc::KERN_PROC_ALL, 0];
    let levels = management.len() as libc::c_uint;
    for _ in 0..ATTEMPTS {
        let mut needed: libc::size_t = 0;
        let status = unsafe {
            libc::sysctl(
                management.as_mut_ptr(),
                levels,
                ptr::null_mut(),
                &raw mut needed,
                ptr::null_mut(),
                0,
            )
        };
        if status != 0 || needed == 0 {
            return None;
        }
        let capacity = needed
            .saturating_add(needed / 4)
            .saturating_add(KINFO_PROC_SIZE * 16);
        let mut buffer = vec![0u8; capacity];
        let mut length = capacity;
        let status = unsafe {
            libc::sysctl(
                management.as_mut_ptr(),
                levels,
                buffer.as_mut_ptr().cast(),
                &raw mut length,
                ptr::null_mut(),
                0,
            )
        };
        if status == 0 {
            buffer.truncate(length.min(capacity));
            return Some(buffer);
        }
        if io::Error::last_os_error().raw_os_error() != Some(libc::ENOMEM) {
            return None;
        }
    }
    None
}
