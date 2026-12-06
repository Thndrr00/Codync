//! Size and type gates for files fed to a model (agentes.chat 4d5e168c95).
//! Uploaded files are untrusted: the checks are linear and always say what was shown or why not.

use serde_json::{Value, json};

pub const MODEL_FILE_READ_BYTES: u64 = 50_000_000;
pub const MODEL_PDF_BYTES: u64 = 5_000_000;
pub const MODEL_PDF_PAGES: u64 = 100;
pub const ANY_TEXT_BYTES: u64 = 5_000_000;
pub const PDF_TEXT_CHARS: usize = 50_000;
pub const ZIP_LIST_MAX: usize = 300;
pub const SHEET_ROWS_MAX: usize = 5_000;
pub const SHEET_COLUMNS_MAX: usize = 16_384;

fn extension(name: &str) -> String {
    name.rsplit_once('.').map(|(_, ext)| ext.to_ascii_lowercase()).unwrap_or_default()
}

fn group(ext: &str) -> Option<&'static str> {
    match ext {
        "mp3" | "m4a" | "ogg" | "oga" | "opus" | "wav" | "aac" | "flac" | "weba" => Some("audio"),
        "mp4" | "mov" | "webm" | "mkv" | "avi" | "m4v" | "wmv" | "3gp" => Some("video"),
        "heic" | "heif" | "bmp" | "tif" | "tiff" | "avif" | "ico" | "raw" | "cr2" | "nef" | "psd" => Some("picture"),
        "pdf" => Some("pdf"),
        "zip" => Some("zip"),
        "json" | "xml" | "yaml" | "yml" | "txt" | "md" | "csv" | "tsv" => Some("text"),
        _ => None,
    }
}

/// The host's decision: whether to read, and a note that never says only "binary".
pub fn gate(name: &str, bytes: u64) -> Value {
    let ext = extension(name);
    let kind = group(&ext).unwrap_or("unknown");
    if bytes > MODEL_FILE_READ_BYTES {
        return json!({"kind": kind, "read": false, "note": "over the 50 MB model read limit"});
    }
    match kind {
        "pdf" if bytes > MODEL_PDF_BYTES => {
            json!({"kind": kind, "read": false, "note": "PDF over 5 MB; convert a page range first"})
        }
        "text" if bytes > ANY_TEXT_BYTES => {
            json!({"kind": kind, "read": false, "note": "text over 5 MB; read a range instead"})
        }
        _ => json!({"kind": kind, "read": true, "note": "read within the host limits"}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_voice_file_is_recognised_without_a_content_type() {
        assert_eq!(group(&extension("take.m4a")), Some("audio"));
        assert_eq!(group(&extension("take.MP3")), Some("audio"));
    }

    #[test]
    fn an_oversized_file_is_refused_with_a_reason() {
        let out = gate("report.txt", ANY_TEXT_BYTES + 1);
        assert_eq!(out["read"], false);
        assert_eq!(out["note"], "text over 5 MB; read a range instead");
    }

    #[test]
    fn an_unknown_extension_is_not_rejected_out_of_hand() {
        assert_eq!(gate("blob", 10)["read"], true);
    }
}
