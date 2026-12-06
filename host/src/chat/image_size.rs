//! Dimensions from the first bytes of an attachment, without decoding it (agentes.chat 95f924d467).
//! The host owns uploads; clients get an aspect ratio before the file finishes loading.

use serde_json::{Value, json};

const MAX: u32 = 100_000;

fn be16(b: &[u8], at: usize) -> u16 {
    u16::from_be_bytes([b[at], b[at + 1]])
}
fn be32(b: &[u8], at: usize) -> u32 {
    u32::from_be_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}
fn le16(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

fn ok(size: (u32, u32)) -> Option<(u32, u32)> {
    (size.0 > 0 && size.1 > 0 && size.0 <= MAX && size.1 <= MAX).then_some(size)
}

fn png(b: &[u8]) -> Option<(u32, u32)> {
    if b.len() < 24 || b[0] != 0x89 || &b[1..4] != b"PNG" || &b[12..16] != b"IHDR" {
        return None;
    }
    ok((be32(b, 16), be32(b, 20)))
}

fn gif(b: &[u8]) -> Option<(u32, u32)> {
    if b.len() < 10 || &b[..4] != b"GIF8" {
        return None;
    }
    ok((u32::from(le16(b, 6)), u32::from(le16(b, 8))))
}

fn webp(b: &[u8]) -> Option<(u32, u32)> {
    if b.len() < 30 || &b[..4] != b"RIFF" || &b[8..12] != b"WEBP" {
        return None;
    }
    match &b[12..16] {
        b"VP8 " => ok((u32::from(le16(b, 26) & 0x3fff), u32::from(le16(b, 28) & 0x3fff))),
        b"VP8L" => {
            let bits = u32::from_le_bytes([b[21], b[22], b[23], b[24]]);
            ok(((bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1))
        }
        b"VP8X" => {
            let w = 1 + u32::from(b[24]) + (u32::from(b[25]) << 8) + (u32::from(b[26]) << 16);
            let h = 1 + u32::from(b[27]) + (u32::from(b[28]) << 8) + (u32::from(b[29]) << 16);
            ok((w, h))
        }
        _ => None,
    }
}

fn jpeg(b: &[u8]) -> Option<(u32, u32)> {
    if b.len() < 4 || b[0] != 0xff || b[1] != 0xd8 {
        return None;
    }
    let mut at = 2;
    while at + 9 < b.len() {
        if b[at] != 0xff {
            return None;
        }
        while b.get(at) == Some(&0xff) {
            at += 1;
        }
        let marker = *b.get(at)?;
        if marker == 0xd9 || marker == 0xda {
            return None;
        }
        let len = usize::from(be16(b, at + 1));
        if (0xc0..=0xcf).contains(&marker) && !matches!(marker, 0xc4 | 0xc8 | 0xcc) {
            return ok((u32::from(be16(b, at + 7)), u32::from(be16(b, at + 5))));
        }
        at += 2 + len;
    }
    None
}

pub fn size(b: &[u8]) -> Value {
    match png(b).or_else(|| gif(b)).or_else(|| webp(b)).or_else(|| jpeg(b)) {
        Some((width, height)) => json!({"width": width, "height": height}),
        None => json!({"width": Value::Null, "height": Value::Null}),
    }
}

pub fn from_body(body: &Value) -> Value {
    let bytes: Vec<u8> = body["bytes"]
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_u64()).map(|n| u8::try_from(n).unwrap_or(0)).collect())
        .unwrap_or_default();
    size(&bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_png_header_gives_its_dimensions() {
        let mut b = vec![0; 24];
        b[0] = 0x89;
        b[1..4].copy_from_slice(b"PNG");
        b[12..16].copy_from_slice(b"IHDR");
        b[16..20].copy_from_slice(&320u32.to_be_bytes());
        b[20..24].copy_from_slice(&240u32.to_be_bytes());
        assert_eq!(png(&b), Some((320, 240)));
    }

    #[test]
    fn a_gif_header_gives_its_dimensions() {
        let mut b = vec![0; 10];
        b[..4].copy_from_slice(b"GIF8");
        b[6..8].copy_from_slice(&11u16.to_le_bytes());
        b[8..10].copy_from_slice(&7u16.to_le_bytes());
        assert_eq!(gif(&b), Some((11, 7)));
    }

    #[test]
    fn an_unknown_or_absurd_header_is_not_guessed() {
        assert!(size(b"not an image").get("width").is_some_and(Value::is_null));
    }
}
