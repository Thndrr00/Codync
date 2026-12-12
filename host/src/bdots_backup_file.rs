#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/services/backupFile.ts`
//! (Apache 2.0): the sealed backup file's magic, key costs, frame geometry, nonces, record
//! layout and the path rules a restore enforces. Only `botInsights` calls this.

/// First bytes of a backup file.
pub const MAGIC: &[u8] = b"APPUBAK1";

/// Plaintext bytes per frame.
pub const CHUNK: u64 = 1024 * 1024;

/// AES-GCM tag bytes per frame.
pub const TAG: usize = 16;

/// Largest readable head.
pub const HEAD_MAX: usize = 64 * 1024;

/// Default scrypt cost: memory.
pub const KDF_N: u64 = 131_072;

/// Default scrypt cost: block size.
pub const KDF_R: u64 = 8;

/// Default scrypt cost: parallelism.
pub const KDF_P: u64 = 1;

/// A head asking for more than this is refused.
pub const KDF_N_MAX: u64 = 1_048_576;

/// Largest record path.
pub const PATH_MAX: usize = 0xffff;

/// Magic and head length before the head's JSON.
pub const HEADER_LEN: usize = 12;

/// Whether bytes start like a backup.
pub fn is_magic(bytes: &[u8]) -> bool {
    bytes.starts_with(MAGIC)
}

/// Whether a head length is readable.
pub fn head_len_ok(len: usize) -> bool {
    (2..=HEAD_MAX).contains(&len)
}

/// Whether a frame's plaintext chunk is readable.
pub fn chunk_ok(chunk: u64) -> bool {
    (1024..=16 * CHUNK).contains(&chunk)
}

/// Whether a head's key costs are supported (deriveKey's checks).
pub fn kdf_supported(n: u64, r: u64, p: u64) -> bool {
    (2..=KDF_N_MAX).contains(&n) && n.is_power_of_two() && (1..=32).contains(&r) && (1..=16).contains(&p)
}

/// Whether a frame length fits its chunk and carries a tag.
pub fn frame_len_ok(len: usize, chunk: u64) -> bool {
    len >= TAG && u64::try_from(len).is_ok_and(|len| len <= chunk.saturating_add(TAG as u64))
}

/// Frames a plaintext of this length takes (the last one may be empty).
pub fn frame_count(plain_len: u64, chunk: u64) -> u64 {
    if chunk == 0 {
        return 0;
    }
    plain_len.div_ceil(chunk).max(1)
}

/// Where a head's frames start.
pub fn head_offset(head_len: usize) -> usize {
    HEADER_LEN + head_len
}

/// A frame's nonce: the head's 7 bytes, the frame number and the last-frame flag.
pub fn nonce(prefix: &[u8], n: u32, last: bool) -> Vec<u8> {
    let mut iv = vec![0u8; 12];
    let count = prefix.len().min(7);
    iv[..count].copy_from_slice(&prefix[..count]);
    iv[7..11].copy_from_slice(&n.to_be_bytes());
    iv[11] = u8::from(last);
    iv
}

/// The kind of failure opening a frame: the first is a wrong password, later ones damage.
pub fn frame_error(first: bool) -> &'static str {
    if first { "wrongPassword" } else { "damaged" }
}

/// A record's header length for a path.
pub fn record_head_len(name_len: usize) -> usize {
    1 + 2 + name_len + 4 + 8
}

/// Whether a path fits a record's length field.
pub fn path_fits(name_len: usize) -> bool {
    name_len <= PATH_MAX
}

/// A record kind from its first byte.
pub fn record_kind(byte: u8) -> &'static str {
    match byte {
        0 => "end",
        1 => "file",
        _ => "unknown",
    }
}

/// Whether bytes are the list's end record.
pub fn is_end_record(bytes: &[u8]) -> bool {
    bytes.len() == 1 && bytes[0] == 0
}

/// A record's mode, without its type bits.
pub fn record_mode(mode: u32) -> u32 {
    mode & 0o777
}

/// A record's path made safe to write under a folder: relative, `/`-separated, no `..`.
pub fn safe_relative(path: &str) -> Option<String> {
    if path.is_empty() || path.contains('\0') || path.starts_with('/') || path.contains('\\') {
        return None;
    }
    let bytes = path.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return None;
    }
    let parts: Vec<&str> = path.split('/').collect();
    if parts.iter().any(|part| part.is_empty() || *part == "." || *part == "..") {
        return None;
    }
    Some(parts.join("/"))
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(frames: u64, files: usize) -> Vec<(&'static str, String)> {
    vec![
        ("frames", count_label(usize::try_from(frames).unwrap_or(usize::MAX))),
        ("files", count_label(files)),
        ("chunk", count_label((CHUNK / 1024) as usize)),
        ("paths", count_label(PATH_MAX)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn magic_and_head() {
        assert_eq!(MAGIC, b"APPUBAK1");
        assert_eq!(CHUNK, 1_048_576);
        assert_eq!(TAG, 16);
        assert_eq!(HEAD_MAX, 65_536);
        assert_eq!(KDF_N, 131_072);
        assert_eq!(KDF_R, 8);
        assert_eq!(KDF_P, 1);
        assert_eq!(KDF_N_MAX, 1_048_576);
        assert_eq!(PATH_MAX, 65_535);
        assert_eq!(HEADER_LEN, 12);
        assert!(is_magic(b"APPUBAK1rest"));
        assert!(!is_magic(b"APPUBAK2"));
        assert!(head_len_ok(2));
        assert!(head_len_ok(HEAD_MAX));
        assert!(!head_len_ok(1));
        assert!(!head_len_ok(HEAD_MAX + 1));
        assert!(chunk_ok(1024));
        assert!(chunk_ok(16 * CHUNK));
        assert!(!chunk_ok(1023));
        assert!(!chunk_ok(16 * CHUNK + 1));
        assert!(kdf_supported(KDF_N, KDF_R, KDF_P));
        assert!(kdf_supported(2, 1, 1));
        assert!(!kdf_supported(1, 1, 1));
        assert!(!kdf_supported(3, 1, 1));
        assert!(!kdf_supported(KDF_N_MAX * 2, 1, 1));
        assert!(!kdf_supported(KDF_N, 0, 1));
        assert!(!kdf_supported(KDF_N, 33, 1));
        assert!(!kdf_supported(KDF_N, 1, 0));
        assert!(!kdf_supported(KDF_N, 1, 17));
    }

    #[test]
    fn frames() {
        assert!(frame_len_ok(TAG, CHUNK));
        assert!(frame_len_ok(100, CHUNK));
        assert!(!frame_len_ok(TAG - 1, CHUNK));
        assert!(!frame_len_ok((CHUNK + TAG as u64 + 1) as usize, CHUNK));
        assert_eq!(frame_count(0, CHUNK), 1);
        assert_eq!(frame_count(1, CHUNK), 1);
        assert_eq!(frame_count(CHUNK, CHUNK), 1);
        assert_eq!(frame_count(CHUNK + 1, CHUNK), 2);
        assert_eq!(frame_count(2 * CHUNK, CHUNK), 2);
        assert_eq!(frame_count(5, 0), 0);
        assert_eq!(head_offset(100), 112);
        assert_eq!(nonce(&[1, 2, 3, 4, 5, 6, 7], 3, false), vec![1, 2, 3, 4, 5, 6, 7, 0, 0, 0, 3, 0]);
        assert_eq!(nonce(&[9; 9], 1, true), vec![9, 9, 9, 9, 9, 9, 9, 0, 0, 0, 1, 1]);
        assert_eq!(nonce(&[], 2, false), vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0]);
        assert_eq!(frame_error(true), "wrongPassword");
        assert_eq!(frame_error(false), "damaged");
    }

    #[test]
    fn records() {
        assert_eq!(record_head_len(4), 19);
        assert!(path_fits(PATH_MAX));
        assert!(!path_fits(PATH_MAX + 1));
        assert_eq!(record_kind(0), "end");
        assert_eq!(record_kind(1), "file");
        assert_eq!(record_kind(7), "unknown");
        assert!(is_end_record(&[0]));
        assert!(!is_end_record(&[0, 1]));
        assert_eq!(record_mode(0o100_644), 0o644);
        assert_eq!(safe_relative("bots/a.txt").as_deref(), Some("bots/a.txt"));
        assert_eq!(safe_relative("a/b/c").as_deref(), Some("a/b/c"));
        assert_eq!(safe_relative(""), None);
        assert_eq!(safe_relative("/etc/passwd"), None);
        assert_eq!(safe_relative("a\\b"), None);
        assert_eq!(safe_relative("C:/x"), None);
        assert_eq!(safe_relative("a\u{0}b"), None);
        assert_eq!(safe_relative("a//b"), None);
        assert_eq!(safe_relative("./a"), None);
        assert_eq!(safe_relative("a/../b"), None);
        assert_eq!(safe_relative("a/."), None);
        assert_eq!(count_label(1_500), "1.5K");
        assert_eq!(summary(3, 2).len(), 4);
    }
}
