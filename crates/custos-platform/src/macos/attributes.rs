use std::ffi::CStr;
use std::os::fd::{AsRawFd, BorrowedFd};

use custos_core::BlockSharing;

const ATTR_CMN_RETURNED_ATTRS: u32 = 0x8000_0000;
const ATTR_CMN_FILEID: u32 = 0x0200_0000;
const ATTR_CMNEXT_PRIVATESIZE: u32 = 0x0000_0008;
const ATTR_CMNEXT_EXT_FLAGS: u32 = 0x0000_0200;
const FSOPT_NOFOLLOW: u32 = 0x0000_0001;
const FSOPT_ATTR_CMN_EXTENDED: u32 = 0x0000_0020;
const EF_MAY_SHARE_BLOCKS: u64 = 0x0000_0001;
const LENGTH_FIELD: usize = 4;
const RETURNED_SET: usize = 20;
const COMMON_ATTRIBUTES_OFFSET: usize = LENGTH_FIELD;
const FORK_ATTRIBUTES_OFFSET: usize = LENGTH_FIELD + 16;

fn word(buffer: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_ne_bytes(
        buffer.get(offset..offset + 4)?.try_into().ok()?,
    ))
}

fn double_word(buffer: &[u8], offset: usize) -> Option<u64> {
    Some(u64::from_ne_bytes(
        buffer.get(offset..offset + 8)?.try_into().ok()?,
    ))
}

pub(crate) fn parse_block_sharing(buffer: &[u8], expected_inode: u64) -> BlockSharing {
    let Some(length) = word(buffer, 0).map(|length| length as usize) else {
        return BlockSharing::default();
    };
    if length < LENGTH_FIELD + RETURNED_SET || length > buffer.len() {
        return BlockSharing::default();
    }
    let reply = &buffer[..length];
    let (Some(common), Some(fork)) = (
        word(reply, COMMON_ATTRIBUTES_OFFSET),
        word(reply, FORK_ATTRIBUTES_OFFSET),
    ) else {
        return BlockSharing::default();
    };
    let mut offset = LENGTH_FIELD + RETURNED_SET;
    if common & ATTR_CMN_FILEID == 0 || double_word(reply, offset) != Some(expected_inode) {
        return BlockSharing::default();
    }
    offset += 8;
    let mut sharing = BlockSharing::default();
    if fork & ATTR_CMNEXT_PRIVATESIZE != 0 {
        sharing.private_bytes = double_word(reply, offset).and_then(|value| i64::try_from(value).ok());
        offset += 8;
    }
    if fork & ATTR_CMNEXT_EXT_FLAGS != 0 {
        sharing.may_share_blocks = double_word(reply, offset).map(|flags| flags & EF_MAY_SHARE_BLOCKS != 0);
    }
    sharing
}

pub(crate) fn block_sharing(directory: BorrowedFd<'_>, name: &CStr, expected_inode: u64) -> BlockSharing {
    let mut request = libc::attrlist {
        bitmapcount: libc::ATTR_BIT_MAP_COUNT,
        reserved: 0,
        commonattr: ATTR_CMN_RETURNED_ATTRS | ATTR_CMN_FILEID,
        volattr: 0,
        dirattr: 0,
        fileattr: 0,
        forkattr: ATTR_CMNEXT_PRIVATESIZE | ATTR_CMNEXT_EXT_FLAGS,
    };
    let mut buffer = [0u8; 64];
    let status = unsafe {
        libc::getattrlistat(
            directory.as_raw_fd(),
            name.as_ptr(),
            (&raw mut request).cast(),
            buffer.as_mut_ptr().cast(),
            buffer.len(),
            libc::c_ulong::from(FSOPT_NOFOLLOW | FSOPT_ATTR_CMN_EXTENDED),
        )
    };
    if status != 0 {
        return BlockSharing::default();
    }
    parse_block_sharing(&buffer, expected_inode)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INODE: u64 = 0x1234_5678;

    fn reply(file_id: Option<u64>, returned_fork: u32, values: &[u64]) -> Vec<u8> {
        let mut common = ATTR_CMN_RETURNED_ATTRS;
        let mut payload = Vec::new();
        if let Some(file_id) = file_id {
            common |= ATTR_CMN_FILEID;
            payload.push(file_id);
        }
        payload.extend_from_slice(values);
        let mut buffer = Vec::new();
        let length = (LENGTH_FIELD + RETURNED_SET + payload.len() * 8) as u32;
        buffer.extend_from_slice(&length.to_ne_bytes());
        for group in [common, 0, 0, 0, returned_fork] {
            buffer.extend_from_slice(&group.to_ne_bytes());
        }
        for value in payload {
            buffer.extend_from_slice(&value.to_ne_bytes());
        }
        buffer.resize(64, 0xAA);
        buffer
    }

    const BOTH: u32 = ATTR_CMNEXT_PRIVATESIZE | ATTR_CMNEXT_EXT_FLAGS;

    #[test]
    fn parses_both_attributes_in_bit_order() {
        let sharing = parse_block_sharing(&reply(Some(INODE), BOTH, &[4096, 1]), INODE);
        assert_eq!(
            sharing,
            BlockSharing {
                private_bytes: Some(4096),
                may_share_blocks: Some(true)
            }
        );
        let unshared = parse_block_sharing(&reply(Some(INODE), BOTH, &[8192, 0]), INODE);
        assert_eq!(
            unshared,
            BlockSharing {
                private_bytes: Some(8192),
                may_share_blocks: Some(false)
            }
        );
    }

    #[test]
    fn a_reply_for_a_different_file_is_unknown() {
        let replaced = reply(Some(INODE + 1), BOTH, &[4096, 1]);
        assert_eq!(parse_block_sharing(&replaced, INODE), BlockSharing::default());
        let unidentified = reply(None, BOTH, &[4096, 1]);
        assert_eq!(parse_block_sharing(&unidentified, INODE), BlockSharing::default());
    }

    #[test]
    fn attributes_the_volume_did_not_return_stay_unknown() {
        assert_eq!(
            parse_block_sharing(&reply(Some(INODE), 0, &[]), INODE),
            BlockSharing::default()
        );
        let flags_only = parse_block_sharing(&reply(Some(INODE), ATTR_CMNEXT_EXT_FLAGS, &[1]), INODE);
        assert_eq!(
            flags_only,
            BlockSharing {
                private_bytes: None,
                may_share_blocks: Some(true)
            }
        );
    }

    #[test]
    fn malformed_replies_are_unknown() {
        assert_eq!(parse_block_sharing(&[], INODE), BlockSharing::default());
        let mut short = reply(Some(INODE), ATTR_CMNEXT_PRIVATESIZE, &[1]);
        short[..4].copy_from_slice(&8u32.to_ne_bytes());
        assert_eq!(parse_block_sharing(&short, INODE), BlockSharing::default());
        let mut overlong = reply(Some(INODE), ATTR_CMNEXT_PRIVATESIZE, &[1]);
        overlong[..4].copy_from_slice(&1000u32.to_ne_bytes());
        assert_eq!(parse_block_sharing(&overlong, INODE), BlockSharing::default());
        let truncated = reply(Some(INODE), BOTH, &[1]);
        assert_eq!(parse_block_sharing(&truncated, INODE).may_share_blocks, None);
        let negative = parse_block_sharing(&reply(Some(INODE), ATTR_CMNEXT_PRIVATESIZE, &[u64::MAX]), INODE);
        assert_eq!(negative.private_bytes, None);
    }
}
