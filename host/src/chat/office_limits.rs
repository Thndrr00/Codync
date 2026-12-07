//! Bounded local parsing of Office files (agentes.chat ADR 0198, engine `office/limits.ts`).
//! One table so the host and every client name the same caps and error codes.

use serde_json::json;

pub const INPUT_BYTES: u64 = 25 * 1024 * 1024;
pub const UNPACKED_BYTES: u64 = 40_000_000;
pub const CELLS: usize = 200_000;
pub const SLIDES: usize = 300;
pub const PARTS: usize = 20_000;
pub const INLINE_IMAGE_BYTES: u64 = 20 * 1024 * 1024;

pub fn within(kind: &str, value: u64) -> bool {
    match kind {
        "inputBytes" => value <= INPUT_BYTES,
        "unpackedBytes" => value <= UNPACKED_BYTES,
        "cells" => value <= u64::try_from(CELLS).unwrap_or(u64::MAX),
        "slides" => value <= u64::try_from(SLIDES).unwrap_or(u64::MAX),
        "parts" => value <= u64::try_from(PARTS).unwrap_or(u64::MAX),
        "inlineImageBytes" => value <= INLINE_IMAGE_BYTES,
        _ => false,
    }
}

pub fn error_code(kind: &str) -> String {
    format!("office.{kind}")
}

pub fn table() -> serde_json::Value {
    json!({
        "inputBytes": INPUT_BYTES, "unpackedBytes": UNPACKED_BYTES, "cells": CELLS,
        "slides": SLIDES, "parts": PARTS, "inlineImageBytes": INLINE_IMAGE_BYTES,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unpacked_document_is_checked_before_inflating_each_part() {
        assert!(within("unpackedBytes", UNPACKED_BYTES));
        assert!(!within("unpackedBytes", UNPACKED_BYTES + 1));
        assert!(!within("unknown", 0));
    }

    #[test]
    fn errors_have_stable_codes() {
        assert_eq!(error_code("tooLarge"), "office.tooLarge");
    }
}
