//! A small QR encoder for artifact links (N87): byte mode, error correction M, the smallest version
//! from 1 to 10 that fits the payload, and the lowest-penalty mask. It writes SVG only.
//!
//! The implementation follows ISO/IEC 18004 directly (finder, timing and alignment patterns, format
//! and version bits, Reed–Solomon blocks and the zigzag placement), with no dependency and no
//! network: the payload is a `codync://artifact/<id>` link, capped at [`MAX_PAYLOAD`] bytes.

use anyhow::{Result, ensure};

/// A QR this large is far more than an artifact link; it also keeps version selection to 1–10.
pub const MAX_PAYLOAD: usize = 120;

/// The link a scanned artifact QR opens.
pub fn link(id: &str) -> String {
    format!("codync://artifact/{id}")
}

/// One encoded QR: its version, its module count and the dark modules.
#[derive(Clone, Debug)]
pub struct Qr {
    pub version: u8,
    pub size: usize,
    pub modules: Vec<Vec<bool>>,
}

impl Qr {
    /// The code as an SVG, with a four-module quiet zone and one path for every dark module.
    pub fn svg(&self) -> String {
        const QUIET: usize = 4;
        let side = self.size + QUIET * 2;
        let mut path = String::new();
        for (y, row) in self.modules.iter().enumerate() {
            for (x, dark) in row.iter().enumerate() {
                if *dark {
                    path.push_str(&format!("M{} {}h1v1h-1z", x + QUIET, y + QUIET));
                }
            }
        }
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {side} {side}\" width=\"{side}\" height=\"{side}\" shape-rendering=\"crispEdges\" role=\"img\" aria-label=\"QR code\"><rect width=\"{side}\" height=\"{side}\" fill=\"#ffffff\"/><path d=\"{path}\" fill=\"#000000\"/></svg>"
        )
    }
}

/// One version's error correction: ec codewords per block and its blocks as (count, data codewords).
struct Spec {
    version: u8,
    ec_per_block: usize,
    blocks: &'static [(usize, usize)],
}

/// Version 1–10 at error correction M.
const SPECS: [Spec; 10] = [
    Spec { version: 1, ec_per_block: 10, blocks: &[(1, 16)] },
    Spec { version: 2, ec_per_block: 16, blocks: &[(1, 28)] },
    Spec { version: 3, ec_per_block: 26, blocks: &[(1, 44)] },
    Spec { version: 4, ec_per_block: 18, blocks: &[(2, 32)] },
    Spec { version: 5, ec_per_block: 24, blocks: &[(2, 43)] },
    Spec { version: 6, ec_per_block: 16, blocks: &[(4, 27)] },
    Spec { version: 7, ec_per_block: 18, blocks: &[(4, 31)] },
    Spec { version: 8, ec_per_block: 22, blocks: &[(2, 38), (2, 39)] },
    Spec { version: 9, ec_per_block: 22, blocks: &[(3, 36), (2, 37)] },
    Spec { version: 10, ec_per_block: 26, blocks: &[(4, 43), (1, 44)] },
];

/// The alignment-pattern center coordinates for versions 1–10 (none for version 1).
const ALIGNMENT: [&[usize]; 10] =
    [&[], &[6, 18], &[6, 22], &[6, 26], &[6, 30], &[6, 34], &[6, 22, 38], &[6, 24, 42], &[6, 26, 46], &[6, 28, 50]];

/// Encodes `payload` in byte mode at error correction M, choosing the smallest version that fits.
pub fn encode(payload: &str) -> Result<Qr> {
    let bytes = payload.as_bytes();
    ensure!(!bytes.is_empty(), "the QR payload is empty");
    ensure!(bytes.len() <= MAX_PAYLOAD, "the QR payload is limited to {MAX_PAYLOAD} bytes");
    let spec = SPECS
        .iter()
        .find(|spec| bytes.len() <= capacity(spec))
        .ok_or_else(|| anyhow::anyhow!("the payload is too long for a version 10 QR code"))?;
    let data_codewords: usize = spec.blocks.iter().map(|(count, len)| count * len).sum();
    let bits = data_bits(bytes, spec.version, data_codewords);
    let codewords = interleave(&bits, spec);
    Ok(matrix(spec.version, &codewords))
}

/// How many payload bytes a version fits in byte mode: data codewords, minus mode and count bits.
fn capacity(spec: &Spec) -> usize {
    let data_codewords: usize = spec.blocks.iter().map(|(count, len)| count * len).sum();
    let count_bits = if spec.version <= 9 { 8 } else { 16 };
    (data_codewords * 8).saturating_sub(4 + count_bits) / 8
}

/// The data bits of a byte-mode segment, with its terminator and pad codewords.
fn data_bits(bytes: &[u8], version: u8, data_codewords: usize) -> Vec<u8> {
    let count_bits = if version <= 9 { 8 } else { 16 };
    let mut bits: Vec<bool> = Vec::with_capacity(data_codewords * 8);
    push(&mut bits, 0b0100, 4);
    push(&mut bits, bytes.len() as u32, count_bits);
    for &byte in bytes {
        push(&mut bits, u32::from(byte), 8);
    }
    let capacity = data_codewords * 8;
    for _ in 0..4.min(capacity.saturating_sub(bits.len())) {
        bits.push(false);
    }
    while bits.len() % 8 != 0 {
        bits.push(false);
    }
    let mut data: Vec<u8> = bits
        .chunks(8)
        .map(|chunk| chunk.iter().fold(0u8, |byte, bit| (byte << 1) | u8::from(*bit)))
        .collect();
    for pad in [0xEC, 0x11].iter().cycle() {
        if data.len() >= data_codewords {
            break;
        }
        data.push(*pad);
    }
    data
}

fn push(bits: &mut Vec<bool>, value: u32, count: usize) {
    for at in (0..count).rev() {
        bits.push((value >> at) & 1 != 0);
    }
}

/// Splits the data into its blocks, computes each block's Reed–Solomon codewords and interleaves both.
fn interleave(data: &[u8], spec: &Spec) -> Vec<u8> {
    let divisor = rs_divisor(spec.ec_per_block);
    let mut data_blocks: Vec<&[u8]> = Vec::new();
    let mut ec_blocks: Vec<Vec<u8>> = Vec::new();
    let mut at = 0;
    for &(count, length) in spec.blocks {
        for _ in 0..count {
            let block = &data[at..at + length];
            ec_blocks.push(rs_remainder(block, &divisor));
            data_blocks.push(block);
            at += length;
        }
    }
    let longest = data_blocks.iter().map(|block| block.len()).max().unwrap_or(0);
    let mut codewords = Vec::new();
    for index in 0..longest {
        for block in &data_blocks {
            if let Some(&byte) = block.get(index) {
                codewords.push(byte);
            }
        }
    }
    for index in 0..spec.ec_per_block {
        for block in &ec_blocks {
            codewords.push(block[index]);
        }
    }
    codewords
}

/// The generator polynomial for `degree` error-correction codewords, highest power first.
fn rs_divisor(degree: usize) -> Vec<u8> {
    let mut result = vec![0u8; degree];
    result[degree - 1] = 1;
    let mut root = 1u8;
    for _ in 0..degree {
        for at in 0..degree {
            result[at] = gf_mul(result[at], root);
            if at + 1 < degree {
                result[at] ^= result[at + 1];
            }
        }
        root = gf_mul(root, 0x02);
    }
    result
}

/// The Reed–Solomon remainder of one block.
fn rs_remainder(data: &[u8], divisor: &[u8]) -> Vec<u8> {
    let mut result = vec![0u8; divisor.len()];
    for &byte in data {
        let factor = byte ^ result[0];
        result.remove(0);
        result.push(0);
        for (at, &coefficient) in divisor.iter().enumerate() {
            result[at] ^= gf_mul(coefficient, factor);
        }
    }
    result
}

/// Multiplication in GF(256) with the QR polynomial x⁸ + x⁴ + x³ + x² + 1 (0x11D).
fn gf_mul(left: u8, right: u8) -> u8 {
    let mut product = 0u32;
    for at in (0..8).rev() {
        product = (product << 1) ^ ((product >> 7) * 0x11D);
        product ^= ((u32::from(right) >> at) & 1) * u32::from(left);
    }
    product as u8
}

/// Builds the module grid: function patterns, data in the zigzag, then the best of the eight masks.
fn matrix(version: u8, codewords: &[u8]) -> Qr {
    let size = usize::from(version) * 4 + 17;
    let mut modules = vec![vec![false; size]; size];
    let mut function = vec![vec![false; size]; size];
    let alignment = ALIGNMENT[usize::from(version) - 1];
    for at in 0..size {
        set_function(&mut modules, &mut function, at, 6, at % 2 == 0);
        set_function(&mut modules, &mut function, 6, at, at % 2 == 0);
    }
    for (x, y) in [(3, 3), (size - 4, 3), (3, size - 4)] {
        draw_finder(&mut modules, &mut function, x, y, size);
    }
    for (i, &x) in alignment.iter().enumerate() {
        for (j, &y) in alignment.iter().enumerate() {
            let corner = (i == 0 && j == 0)
                || (i == 0 && j == alignment.len() - 1)
                || (i == alignment.len() - 1 && j == 0);
            if !corner {
                draw_alignment(&mut modules, &mut function, x, y, size);
            }
        }
    }
    draw_format(&mut modules, &mut function, 0, size);
    draw_version(&mut modules, &mut function, version, size);
    place_data(&mut modules, &function, codewords, size);
    let mut best: Option<(i32, Vec<Vec<bool>>)> = None;
    for mask in 0..8u8 {
        let mut candidate = modules.clone();
        apply_mask(&mut candidate, &function, mask, size);
        draw_format(&mut candidate, &mut function, mask, size);
        let score = penalty(&candidate, size);
        if best.as_ref().is_none_or(|(lowest, _)| score < *lowest) {
            best = Some((score, candidate));
        }
    }
    let modules = best.map(|(_, modules)| modules).unwrap_or(modules);
    Qr { version, size, modules }
}

fn set_function(modules: &mut [Vec<bool>], function: &mut [Vec<bool>], x: usize, y: usize, dark: bool) {
    modules[y][x] = dark;
    function[y][x] = true;
}

/// A finder pattern and its separator, drawn from its center at `(x, y)`.
fn draw_finder(modules: &mut [Vec<bool>], function: &mut [Vec<bool>], x: usize, y: usize, size: usize) {
    for dy in -4i32..=4 {
        for dx in -4i32..=4 {
            let (some_x, some_y) = (x as i32 + dx, y as i32 + dy);
            if some_x < 0 || some_y < 0 || some_x >= size as i32 || some_y >= size as i32 {
                continue;
            }
            let distance = dx.abs().max(dy.abs());
            let dark = distance != 2 && distance != 4;
            set_function(modules, function, some_x as usize, some_y as usize, dark);
        }
    }
}

/// A 5×5 alignment pattern centered at `(x, y)`.
fn draw_alignment(modules: &mut [Vec<bool>], function: &mut [Vec<bool>], x: usize, y: usize, size: usize) {
    for dy in -2i32..=2 {
        for dx in -2i32..=2 {
            let (some_x, some_y) = (x as i32 + dx, y as i32 + dy);
            if some_x < 0 || some_y < 0 || some_x >= size as i32 || some_y >= size as i32 {
                continue;
            }
            let dark = dx.abs().max(dy.abs()) != 1;
            set_function(modules, function, some_x as usize, some_y as usize, dark);
        }
    }
}

/// The 15 format bits for `mask` (error correction M), in both of their copies, and the dark module.
fn draw_format(modules: &mut [Vec<bool>], function: &mut [Vec<bool>], mask: u8, size: usize) {
    let data = u32::from(mask);
    let mut remainder = data;
    for _ in 0..10 {
        remainder = (remainder << 1) ^ ((remainder >> 9) * 0x537);
    }
    let bits = ((data << 10) | remainder) ^ 0x5412;
    let bit = |at: u32| (bits >> at) & 1 != 0;
    for at in 0..=5 {
        set_function(modules, function, 8, at as usize, bit(at));
    }
    set_function(modules, function, 8, 7, bit(6));
    set_function(modules, function, 8, 8, bit(7));
    set_function(modules, function, 7, 8, bit(8));
    for at in 9..15 {
        set_function(modules, function, 14 - at as usize, 8, bit(at));
    }
    for at in 0..8 {
        set_function(modules, function, size - 1 - at as usize, 8, bit(at));
    }
    for at in 8..15 {
        set_function(modules, function, 8, size - 15 + at as usize, bit(at));
    }
    set_function(modules, function, 8, size - 8, true);
}

/// The 18 version bits for versions 7 and up, in both of their copies.
fn draw_version(modules: &mut [Vec<bool>], function: &mut [Vec<bool>], version: u8, size: usize) {
    if version < 7 {
        return;
    }
    let mut remainder = u32::from(version);
    for _ in 0..12 {
        remainder = (remainder << 1) ^ ((remainder >> 11) * 0x1F25);
    }
    let bits = (u32::from(version) << 12) | remainder;
    for at in 0..18u32 {
        let dark = (bits >> at) & 1 != 0;
        let a = size - 11 + (at as usize % 3);
        let b = at as usize / 3;
        set_function(modules, function, a, b, dark);
        set_function(modules, function, b, a, dark);
    }
}

/// Places the codewords in the two-column zigzag from the bottom right, skipping function modules.
fn place_data(modules: &mut [Vec<bool>], function: &[Vec<bool>], codewords: &[u8], size: usize) {
    let mut at = 0usize;
    let mut right = size - 1;
    loop {
        if right == 6 {
            right = 5;
        }
        let upward = ((right + 1) & 2) == 0;
        for vert in 0..size {
            for offset in 0..2 {
                let x = right - offset;
                let y = if upward { size - 1 - vert } else { vert };
                if function[y][x] {
                    continue;
                }
                let dark = at < codewords.len() * 8 && (codewords[at >> 3] >> (7 - (at & 7))) & 1 != 0;
                modules[y][x] = dark;
                at += 1;
            }
        }
        if right < 2 {
            break;
        }
        right -= 2;
    }
}

/// XORs the mask over every data module.
fn apply_mask(modules: &mut [Vec<bool>], function: &[Vec<bool>], mask: u8, size: usize) {
    for y in 0..size {
        for x in 0..size {
            if !function[y][x] && mask_bit(mask, x, y) {
                modules[y][x] = !modules[y][x];
            }
        }
    }
}

fn mask_bit(mask: u8, x: usize, y: usize) -> bool {
    let (x, y) = (x as u32, y as u32);
    match mask {
        0 => (x + y) % 2 == 0,
        1 => y % 2 == 0,
        2 => x % 3 == 0,
        3 => (x + y) % 3 == 0,
        4 => (y / 2 + x / 3) % 2 == 0,
        5 => (x * y % 2) + (x * y % 3) == 0,
        6 => ((x * y % 2) + (x * y % 3)) % 2 == 0,
        7 => ((x + y) % 2 + x * y % 3) % 2 == 0,
        _ => false,
    }
}

/// The mask penalty of ISO/IEC 18004 §7.8.3: runs, 2×2 blocks, finder-like patterns and balance.
fn penalty(modules: &[Vec<bool>], size: usize) -> i32 {
    const RUN: i32 = 3;
    const BLOCK: i32 = 3;
    const FINDER: i32 = 40;
    const BALANCE: i32 = 10;
    let mut score = 0;
    for horizontal in [true, false] {
        for line in 0..size {
            let mut color = false;
            let mut length = 0;
            let mut history = [0i32; 7];
            for at in 0..size {
                let next = if horizontal { modules[line][at] } else { modules[at][line] };
                if next == color {
                    length += 1;
                    if length == 5 {
                        score += RUN;
                    } else if length > 5 {
                        score += 1;
                    }
                    continue;
                }
                add_history(length, &mut history, size);
                if !color {
                    score += count_patterns(&history) * FINDER;
                }
                color = next;
                length = 1;
            }
            score += finish_line(color, length, &mut history, size) * FINDER;
        }
    }
    for y in 0..size.saturating_sub(1) {
        for x in 0..size.saturating_sub(1) {
            let color = modules[y][x];
            if color == modules[y][x + 1] && color == modules[y + 1][x] && color == modules[y + 1][x + 1] {
                score += BLOCK;
            }
        }
    }
    let dark = modules.iter().flatten().filter(|module| **module).count() as i32;
    let total = (size * size) as i32;
    score += (dark * 20 - total * 10).abs() / total * BALANCE;
    score
}

/// The 1:1:3:1:1 finder-like pattern in a run history, with at least four light modules on one side.
fn count_patterns(history: &[i32; 7]) -> i32 {
    let unit = history[1];
    let core = unit > 0 && history[2] == unit && history[3] == unit * 3 && history[4] == unit && history[5] == unit;
    i32::from(core && history[0] >= unit * 4 && history[6] >= unit)
        + i32::from(core && history[6] >= unit * 4 && history[0] >= unit)
}

fn add_history(length: i32, history: &mut [i32; 7], size: usize) {
    let mut length = length;
    if history[0] == 0 {
        // The light border around the symbol belongs to the first run.
        length += size as i32;
    }
    for at in (1..7).rev() {
        history[at] = history[at - 1];
    }
    history[0] = length;
}

fn finish_line(color: bool, length: i32, history: &mut [i32; 7], size: usize) -> i32 {
    let mut length = length;
    if color {
        add_history(length, history, size);
        length = 0;
    }
    length += size as i32;
    add_history(length, history, size);
    count_patterns(history)
}

#[cfg(test)]
#[path = "artifact_qr_tests.rs"]
mod tests;
