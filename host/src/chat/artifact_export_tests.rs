//! `exportArtifactFile`'s argument checking and answer shape, without Chromium: the file itself is
//! encoded from known bytes, so these tests never render anything.

use super::*;
use base64::Engine as _;
use serde_json::json;

fn artifact() -> Artifact {
    serde_json::from_value(json!({
        "id": "6f1c2d3e-4b5a-6978-8c9d-0e1f2a3b4c5d",
        "botId": "bot",
        "title": "Weekly report",
        "size": 11,
        "sha256": "0".repeat(64),
        "createdAt": 1,
        "updatedAt": 2
    }))
    .expect("an artifact")
}

#[test]
fn a_format_is_pdf_or_png_and_nothing_else() {
    assert_eq!(Format::parse(Some(&json!("pdf"))).unwrap(), Format::Pdf);
    assert_eq!(Format::parse(Some(&json!("png"))).unwrap(), Format::Png);
    assert_eq!(Format::parse(Some(&json!(" PDF "))).unwrap(), Format::Pdf, "case and spaces are forgiven");
    for bad in [None, Some(json!(null)), Some(json!("jpg")), Some(json!("html")), Some(json!(1))] {
        let error = Format::parse(bad.as_ref()).unwrap_err().to_string();
        assert!(error.contains("`format` must be \"pdf\" or \"png\""), "{error}");
    }
}

#[test]
fn an_export_answer_is_base64_with_its_size_sha_and_format() {
    let bytes = b"%PDF-1.7 test".to_vec();
    let artifact = artifact();
    let answer = answer(Format::Pdf, bytes.clone(), &artifact).unwrap();
    assert_eq!(answer["format"], "pdf");
    assert_eq!(answer["size"].as_u64(), Some(u64::try_from(bytes.len()).unwrap()));
    let data = base64::engine::general_purpose::STANDARD.decode(answer["data"].as_str().unwrap()).unwrap();
    assert_eq!(data, bytes);
    let sha256 = answer["sha256"].as_str().unwrap();
    assert_eq!(sha256.len(), 64);
    assert!(sha256.bytes().all(|byte| byte.is_ascii_hexdigit()));
    assert_eq!(digest_hex(&Sha256::digest(&bytes)), sha256);
    assert_eq!(answer["artifact"]["id"], artifact.id.as_str());

    let png = answer(Format::Png, vec![0x89, b'P', b'N', b'G'], &artifact).unwrap();
    assert_eq!(png["format"], "png");
    assert_eq!(png["size"].as_u64(), Some(4));
}

#[test]
fn an_empty_or_oversized_file_is_refused_before_it_is_encoded() {
    let artifact = artifact();
    assert!(answer(Format::Png, Vec::new(), &artifact).is_err(), "an empty file isn't an export");
    let oversized = vec![0; usize::try_from(MAX_EXPORT_BYTES).unwrap() + 1];
    assert!(answer(Format::Pdf, oversized, &artifact).is_err(), "a file past the answer cap is refused");
}

#[test]
fn the_export_document_keeps_the_watermark_and_a_decks_pages() {
    let mut deck = artifact();
    deck.kind = ArtifactKind::Deck;
    deck.slides = vec![
        crate::chat::artifacts::Slide { title: "One".into(), notes: None },
        crate::chat::artifacts::Slide { title: "Two".into(), notes: None },
    ];
    deck.watermark = Some("Draft & <review>".into());
    let html = "<!doctype html><html><head><title>Deck</title></head><body>\
                <section id=\"slide-1\">A</section><section data-slide=\"2\">B</section></body></html>";
    let page = document(&deck, html.as_bytes());
    assert!(page.contains("codync-watermark"), "the corner label is in the document");
    assert!(page.contains("Draft &amp; &lt;review&gt;"), "the label is escaped");
    assert!(page.contains("#slide-2,[data-slide=\"2\"]{break-before:page"), "slide 2 starts a page");
    assert!(page.contains("#slide-1,[data-slide=\"1\"]{break-before:avoid"), "slide 1 doesn't lead with a blank page");
    assert!(page.contains("@page{size:A4}"));
    assert!(page.find("codync-watermark").unwrap() < page.find("</body>").unwrap(), "the label goes inside the body");

    let mut page_artifact = artifact();
    page_artifact.watermark = None;
    let page = document(&page_artifact, b"<h1>Report</h1>");
    assert!(!page.contains("codync-watermark"));
    assert!(!page.contains("break-before:page"), "a page has no slide breaks");
    assert!(page.contains("@page{size:A4}"), "print rules still go in");
}
