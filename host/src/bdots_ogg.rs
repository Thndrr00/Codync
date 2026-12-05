#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/audio/ogg.ts` (Apache 2.0):
//! Ogg CRC-32, lacing, granule positions and the OpusHead header. Only `botInsights` calls this.

use serde_json::{Value, json};

/// Ogg capture pattern.
pub const OGGS: [u8; 4] = [0x4f, 0x67, 0x67, 0x53];

/// Page flag: the page opens with the rest of a packet.
pub const FLAG_CONTINUED: u8 = 1;

/// Page flag: first page of the stream.
pub const FLAG_BOS: u8 = 2;

/// Page flag: last page of the stream.
pub const FLAG_EOS: u8 = 4;

/// Granule value when no packet ends on the page.
pub const NO_GRANULE: i64 = -1;

/// Most packets on one page (PACKETS_PER_PAGE).
pub const PACKETS_PER_PAGE: usize = 50;

/// Length of the fixed OpusHead header.
pub const OPUS_HEAD_LEN: usize = 19;

/// libopus's look-ahead at 48 kHz (2.5 ms + 4 ms).
pub const PRE_SKIP: u16 = 312;

/// Opus always decodes at 48 kHz.
pub const SAMPLE_RATE: u32 = 48_000;

fn crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    for (index, slot) in table.iter_mut().enumerate() {
        let mut value = (index as u32) << 24;
        for _ in 0..8 {
            value = if value & 0x8000_0000 != 0 { (value << 1) ^ 0x04c1_1db7 } else { value << 1 };
        }
        *slot = value;
    }
    table
}

/// Ogg's CRC-32 (polynomial 0x04c11db7, not reflected, init 0, no final xor).
pub fn ogg_crc32(bytes: &[u8]) -> u32 {
    let table = crc_table();
    let mut crc = 0u32;
    for byte in bytes {
        crc = (crc << 8) ^ table[(((crc >> 24) ^ u32::from(*byte)) & 0xff) as usize];
    }
    crc
}

/// Whether bytes start with `OggS` at an offset.
pub fn is_oggs(bytes: &[u8], offset: usize) -> bool {
    bytes.get(offset..offset + 4).is_some_and(|window| window == OGGS)
}

/// Whether bytes start with an ASCII tag.
pub fn starts_with(bytes: &[u8], tag: &str) -> bool {
    bytes.starts_with(tag.as_bytes())
}

/// Lacing values of a packet: 255 per full segment, then the remainder (0 for exact multiples).
pub fn lacing_of(len: usize) -> Vec<u8> {
    let mut out = vec![255u8; len / 255];
    out.push((len % 255) as u8);
    out
}

/// Number of segments in a packet.
pub fn segment_count(len: usize) -> usize {
    len / 255 + 1
}

/// Body length from lacing values.
pub fn body_length(lacing: &[u8]) -> usize {
    lacing.iter().map(|value| usize::from(*value)).sum()
}

/// Page header length from its segment count.
pub fn header_len(segments: usize) -> usize {
    27 + segments
}

/// Whole page length.
pub fn page_len(segments: usize, body_len: usize) -> usize {
    header_len(segments) + body_len
}

/// Whether a page continues a packet.
pub fn is_continued(flags: u8) -> bool {
    flags & FLAG_CONTINUED != 0
}

/// Whether a page is the first of its stream.
pub fn is_bos(flags: u8) -> bool {
    flags & FLAG_BOS != 0
}

/// Whether a page is the last of its stream.
pub fn is_eos(flags: u8) -> bool {
    flags & FLAG_EOS != 0
}

/// Granule split into its little-endian words.
pub fn granule_words(granule: i64) -> (u32, u32) {
    if granule == NO_GRANULE { (0xffff_ffff, 0xffff_ffff) } else { (granule as u32, ((granule as u64) >> 32) as u32) }
}

/// Granule from its little-endian words.
pub fn granule_from_words(low: u32, high: u32) -> i64 {
    if low == 0xffff_ffff && high == 0xffff_ffff { NO_GRANULE } else { (i64::from(high) << 32) | i64::from(low) }
}

/// Total samples a stream covers, pre-skip included.
pub fn total_samples(packets: usize, frame_samples: u64, pre_skip: u64) -> u64 {
    pre_skip + packets as u64 * frame_samples
}

/// Last granule, trimmed to the real length when the last packet was padded.
pub fn trimmed_end(packets: usize, frame_samples: u64, pre_skip: u64, samples: Option<u64>) -> u64 {
    let total = total_samples(packets, frame_samples, pre_skip);
    samples.map_or(total, |real| total.min(pre_skip + real))
}

/// Pages needed for a packet count at PACKETS_PER_PAGE.
pub fn page_count(packets: usize) -> usize {
    if packets == 0 { 1 } else { packets.div_ceil(PACKETS_PER_PAGE) }
}

/// A canonical 19-byte OpusHead.
pub fn opus_head(channels: u8, pre_skip: u16, input_rate: u32) -> Vec<u8> {
    let mut head = Vec::with_capacity(OPUS_HEAD_LEN);
    head.extend_from_slice(b"OpusHead");
    head.push(1);
    head.push(channels);
    head.extend_from_slice(&pre_skip.to_le_bytes());
    head.extend_from_slice(&input_rate.to_le_bytes());
    head.extend_from_slice(&0u16.to_le_bytes());
    head.push(0);
    head
}

/// OpusHead fields, or `None` when the bytes are not one (demuxOggOpus's checks).
pub fn parse_opus_head(bytes: &[u8]) -> Option<Value> {
    if bytes.len() < OPUS_HEAD_LEN || !starts_with(bytes, "OpusHead") || bytes[8] >> 4 != 0 {
        return None;
    }
    let pre_skip = u16::from_le_bytes([bytes[10], bytes[11]]);
    let rate = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]);
    Some(json!({"channels": bytes[9], "preSkip": pre_skip, "inputRate": rate, "version": bytes[8]}))
}

/// Duration of a sample count at 48 kHz, in whole milliseconds.
pub fn duration_ms(samples: u64) -> u64 {
    (samples * 1000).div_ceil(u64::from(SAMPLE_RATE))
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(packets: usize, frame_samples: u64) -> Vec<(&'static str, String)> {
    let end = trimmed_end(packets, frame_samples, u64::from(PRE_SKIP), None);
    vec![
        ("packets", count_label(packets)),
        ("pages", count_label(page_count(packets))),
        ("samples", count_label(end as usize)),
        ("ms", format!("{}", duration_ms(end))),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headers_and_flags() {
        assert_eq!(OGGS, *b"OggS");
        assert_eq!(FLAG_CONTINUED, 1);
        assert_eq!(FLAG_BOS, 2);
        assert_eq!(FLAG_EOS, 4);
        assert_eq!(NO_GRANULE, -1);
        assert_eq!(PACKETS_PER_PAGE, 50);
        assert_eq!(OPUS_HEAD_LEN, 19);
        assert_eq!(PRE_SKIP, 312);
        assert_eq!(SAMPLE_RATE, 48_000);
        assert!(is_oggs(b"OggS....", 0));
        assert!(!is_oggs(b"Ogg", 0));
        assert!(starts_with(b"OpusHead", "OpusHead"));
        assert!(!starts_with(b"Opus", "OpusHead"));
        assert!(is_bos(2));
        assert!(is_eos(4));
        assert!(is_continued(5));
        assert!(!is_continued(2));
        assert_eq!(ogg_crc32(b""), 0);
        assert_ne!(ogg_crc32(b"OggS"), ogg_crc32(b"OggT"));
    }

    #[test]
    fn lacing_and_pages() {
        assert_eq!(lacing_of(0), [0]);
        assert_eq!(lacing_of(255), [255, 0]);
        assert_eq!(lacing_of(256), [255, 1]);
        assert_eq!(segment_count(0), 1);
        assert_eq!(segment_count(255), 2);
        assert_eq!(body_length(&[255, 1]), 256);
        assert_eq!(header_len(1), 28);
        assert_eq!(page_len(1, 19), 47);
        assert_eq!(granule_words(48_000), (48_000, 0));
        assert_eq!(granule_words(NO_GRANULE), (0xffff_ffff, 0xffff_ffff));
        assert_eq!(granule_from_words(48_000, 0), 48_000);
        assert_eq!(granule_from_words(0xffff_ffff, 0xffff_ffff), NO_GRANULE);
        assert_eq!(page_count(0), 1);
        assert_eq!(page_count(50), 1);
        assert_eq!(page_count(51), 2);
    }

    #[test]
    fn opus_and_durations() {
        let head = opus_head(1, PRE_SKIP, SAMPLE_RATE);
        assert_eq!(head.len(), OPUS_HEAD_LEN);
        let parsed = parse_opus_head(&head).expect("OpusHead");
        assert_eq!(parsed["channels"], 1);
        assert_eq!(parsed["preSkip"], 312);
        assert_eq!(parsed["inputRate"], 48_000);
        assert!(parse_opus_head(b"nope").is_none());
        let mut bad_version = head.clone();
        bad_version[8] = 0x10;
        assert!(parse_opus_head(&bad_version).is_none());
        assert_eq!(total_samples(2, 960, 312), 2_232);
        assert_eq!(trimmed_end(2, 960, 312, Some(1_500)), 1_812);
        assert_eq!(trimmed_end(2, 960, 312, None), 2_232);
        assert_eq!(duration_ms(48_000), 1_000);
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(100, 960).len(), 4);
    }
}
