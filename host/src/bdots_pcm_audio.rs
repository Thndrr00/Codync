#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's `apps/desktop/src/main/core/audio/pcm.ts` (Apache 2.0):
//! WAV framing, sample conversion, downmixing and resampling arithmetic. Only `botInsights` calls
//! this.

/// Bytes in a canonical PCM WAV header.
pub const WAV_HEADER: u32 = 44;

/// Default sample rate for voice notes.
pub const DEFAULT_RATE: u32 = 16_000;

/// Bits per sample of the canonical format.
pub const BITS: u16 = 16;

/// Channels of the canonical format (mono).
pub const CHANNELS: u16 = 1;

/// Ratio past which downsampling needs a low-pass filter.
pub const LOW_PASS_RATIO: f64 = 1.2;

/// Output samples' worth of taps on each side of the filter.
pub const TAPS_PER_OUTPUT: u32 = 4;

/// RIFF size field for a payload of `byte_len`.
pub fn riff_size(byte_len: u32) -> u32 {
    36 + byte_len
}

/// Byte rate of a PCM stream.
pub fn byte_rate(rate: u32, channels: u16, bits: u16) -> u32 {
    rate * u32::from(channels) * u32::from(bits) / 8
}

/// Block alignment of a PCM stream.
pub fn block_align(channels: u16, bits: u16) -> u16 {
    channels * bits / 8
}

/// A canonical 44-byte mono 16-bit WAV header (pcmToWav).
pub fn wav_header(byte_len: u32, rate: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(WAV_HEADER as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_size(byte_len).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&CHANNELS.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&byte_rate(rate, CHANNELS, BITS).to_le_bytes());
    out.extend_from_slice(&block_align(CHANNELS, BITS).to_le_bytes());
    out.extend_from_slice(&BITS.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&byte_len.to_le_bytes());
    out
}

/// Whether bytes start like a RIFF/WAVE file (wavDecode's first check).
pub fn is_wav(bytes: &[u8]) -> bool {
    bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WAVE"
}

/// Whether a channel count is usable.
pub fn valid_channels(channels: u16) -> bool {
    channels >= 1
}

/// Whether a PCM encoding is supported (integer 8..32 bit or float 32/64).
pub fn supported_format(bits: u16, float: bool) -> bool {
    let width = bits / 8;
    if bits % 8 != 0 {
        return false;
    }
    if float { width == 4 || width == 8 } else { (1..=4).contains(&width) }
}

/// Four-byte ASCII chunk tag.
pub fn chunk_tag(bytes: &[u8], at: usize) -> String {
    bytes.get(at..at + 4).map_or_else(String::new, |tag| String::from_utf8_lossy(tag).into_owned())
}

/// Interleaved samples averaged into mono (downmix).
pub fn downmix(interleaved: &[i16], channels: u16) -> Vec<i16> {
    if channels <= 1 {
        return interleaved.to_vec();
    }
    let count = interleaved.len() / channels as usize;
    (0..count)
        .map(|index| {
            let start = index * channels as usize;
            let sum: i32 = interleaved[start..start + channels as usize].iter().map(|sample| i32::from(*sample)).sum();
            (sum as f64 / f64::from(channels)).round() as i16
        })
        .collect()
}

/// Clamp an integer sample to the 16-bit range.
pub fn clamp_int(value: i64) -> i16 {
    value.clamp(i64::from(i16::MIN), i64::from(i16::MAX)) as i16
}

/// A -1..1 float as a 16-bit sample (clamp in wavDecode).
pub fn clamp_float(value: f64) -> i16 {
    if value >= 1.0 {
        i16::MAX
    } else if value <= -1.0 {
        i16::MIN
    } else {
        (value * 32768.0).round() as i16
    }
}

/// 16-bit samples as -1..1 floats (int16ToFloat).
pub fn int16_to_float(samples: &[i16]) -> Vec<f32> {
    samples.iter().map(|sample| f32::from(*sample) / 32768.0).collect()
}

/// -1..1 floats as 16-bit samples (floatToInt16).
pub fn float_to_int16(samples: &[f32]) -> Vec<i16> {
    samples.iter().map(|sample| clamp_float(f64::from(*sample))).collect()
}

/// Duration of `samples` samples at `rate`, in whole milliseconds (durationMs).
pub fn duration_ms(samples: usize, rate: u32) -> u64 {
    if rate == 0 { 0 } else { (samples as u64 * 1000).div_ceil(u64::from(rate)) }
}

/// Output length of a resample (resample's outLen).
pub fn resample_length(length: usize, from: u32, to: u32) -> usize {
    if from == 0 || to == 0 {
        0
    } else {
        ((length as u64 * u64::from(to)) as f64 / f64::from(from)).round().max(1.0) as usize
    }
}

/// Whether a resample needs the low-pass stage.
pub fn needs_low_pass(from: u32, to: u32) -> bool {
    to > 0 && f64::from(from) / f64::from(to) > LOW_PASS_RATIO
}

/// Hamming-windowed sinc taps summing to one (lowPass).
pub fn low_pass_taps(cutoff: f64, taps: usize) -> Vec<f64> {
    if taps == 0 {
        return Vec::new();
    }
    let mid = (taps - 1) as f64 / 2.0;
    let mut h = Vec::with_capacity(taps);
    let mut sum = 0.0;
    for index in 0..taps {
        let x = index as f64 - mid;
        let sinc = if x == 0.0 {
            2.0 * cutoff
        } else {
            (2.0 * std::f64::consts::PI * cutoff * x).sin() / (std::f64::consts::PI * x)
        };
        let window = 0.54 - 0.46 * (2.0 * std::f64::consts::PI * index as f64 / (taps - 1).max(1) as f64).cos();
        let value = sinc * window;
        h.push(value);
        sum += value;
    }
    if sum != 0.0 {
        for value in &mut h {
            *value /= sum;
        }
    }
    h
}

/// Linear interpolation between two samples (resample's inner step).
pub fn interpolate(a: f64, b: f64, t: f64) -> i16 {
    clamp_int((a + (b - a) * t).round() as i64)
}

/// Compact count label, reusing the shared formatter.
pub fn count_label(n: usize) -> String {
    crate::bdots_desk::compact_count(n as u64)
}

/// Summary rows for the card.
pub fn summary(bytes: u32, rate: u32, channels: u16) -> Vec<(&'static str, String)> {
    vec![
        ("header", count_label(WAV_HEADER as usize)),
        ("rate", format!("{rate}")),
        ("channels", format!("{channels}")),
        ("bytes", count_label(bytes as usize)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_fields() {
        assert_eq!(WAV_HEADER, 44);
        assert_eq!(DEFAULT_RATE, 16_000);
        assert_eq!(BITS, 16);
        assert_eq!(CHANNELS, 1);
        assert_eq!(riff_size(100), 136);
        assert_eq!(byte_rate(16_000, 1, 16), 32_000);
        assert_eq!(block_align(1, 16), 2);
        let header = wav_header(320, 16_000);
        assert_eq!(header.len(), 44);
        assert_eq!(chunk_tag(&header, 0), "RIFF");
        assert_eq!(chunk_tag(&header, 8), "WAVE");
        assert_eq!(chunk_tag(&header, 36), "data");
        assert!(is_wav(&header));
        assert!(!is_wav(b"nope"));
        assert!(valid_channels(1));
        assert!(!valid_channels(0));
        assert!(supported_format(16, false));
        assert!(supported_format(24, false));
        assert!(supported_format(32, true));
        assert!(!supported_format(12, false));
        assert!(!supported_format(16, true));
    }

    #[test]
    fn samples() {
        assert_eq!(downmix(&[100, 200, 300, 400], 2), [150, 350]);
        assert_eq!(downmix(&[1, 2, 3], 1), [1, 2, 3]);
        assert_eq!(clamp_int(40_000), 32_767);
        assert_eq!(clamp_int(-40_000), -32_768);
        assert_eq!(clamp_float(1.0), 32_767);
        assert_eq!(clamp_float(-1.0), -32_768);
        assert_eq!(clamp_float(0.5), 16_384);
        assert_eq!(int16_to_float(&[16_384]), [0.5]);
        assert_eq!(float_to_int16(&[0.5]), [16_384]);
        assert_eq!(duration_ms(16_000, 16_000), 1_000);
        assert_eq!(duration_ms(1, 16_000), 1);
        assert_eq!(duration_ms(10, 0), 0);
        assert_eq!(interpolate(0.0, 10.0, 0.5), 5);
    }

    #[test]
    fn resampling() {
        assert_eq!(LOW_PASS_RATIO, 1.2);
        assert_eq!(TAPS_PER_OUTPUT, 4);
        assert_eq!(resample_length(48_000, 48_000, 16_000), 16_000);
        assert_eq!(resample_length(0, 48_000, 16_000), 1);
        assert_eq!(resample_length(10, 0, 16_000), 0);
        assert!(needs_low_pass(48_000, 16_000));
        assert!(!needs_low_pass(48_000, 44_100));
        let taps = low_pass_taps(0.1, 9);
        assert_eq!(taps.len(), 9);
        let sum: f64 = taps.iter().sum();
        assert!((sum - 1.0).abs() < 0.0001);
        assert!(low_pass_taps(0.1, 0).is_empty());
        assert_eq!(count_label(1500), "1.5K");
        assert_eq!(summary(320, 16_000, 1).len(), 4);
    }
}
