use super::*;

#[test]
fn a_short_string_fits_a_version_one_code() {
    let qr = encode("HELLO WORLD").unwrap();
    assert_eq!(qr.version, 1);
    assert_eq!(qr.size, 21);
    assert_eq!(qr.modules.len(), 21);
    assert!(qr.modules.iter().all(|row| row.len() == 21));
}

#[test]
fn the_version_is_the_smallest_that_holds_the_payload() {
    assert_eq!(encode(&"a".repeat(14)).unwrap().version, 1, "version 1 holds 14 bytes at M");
    assert_eq!(encode(&"a".repeat(15)).unwrap().version, 2);
    assert_eq!(encode(&"a".repeat(42)).unwrap().version, 3);
    assert_eq!(encode(&"a".repeat(43)).unwrap().version, 4);
    assert_eq!(encode(&"a".repeat(106)).unwrap().version, 6);
    assert_eq!(encode(&"a".repeat(107)).unwrap().version, 7, "version 7 adds its version bits");
    assert_eq!(encode(&"a".repeat(MAX_PAYLOAD)).unwrap().version, 7);
    assert_eq!(encode(&"a".repeat(MAX_PAYLOAD)).unwrap().size, 45);
}

#[test]
fn an_artifact_link_chooses_its_version_from_its_bytes() {
    let link = link("8b0a5e7c-2a44-4a41-9a44-1f1f25a8a1d1");
    assert_eq!(link.len(), 54);
    let qr = encode(&link).unwrap();
    assert_eq!(qr.version, 4);
    assert_eq!(qr.size, 33);
    let svg = qr.svg();
    assert!(svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""), "{svg}");
    assert!(svg.contains("viewBox=\"0 0 41 41\""), "four quiet modules on each side: {svg}");
}

#[test]
fn every_code_carries_three_finders_and_their_separators() {
    let longest = "a".repeat(MAX_PAYLOAD);
    for payload in ["A", "HELLO WORLD", longest.as_str()] {
        let qr = encode(payload).unwrap();
        let size = qr.size;
        for (corner_x, corner_y) in [(0, 0), (size - 7, 0), (0, size - 7)] {
            for y in 0..7 {
                for x in 0..7 {
                    let border = x == 0 || y == 0 || x == 6 || y == 6;
                    let middle = (2..=4).contains(&x) && (2..=4).contains(&y);
                    assert_eq!(
                        qr.modules[corner_y + y][corner_x + x],
                        border || middle,
                        "finder at ({corner_x}, {corner_y}) in version {}",
                        qr.version
                    );
                }
            }
        }
    }
}

#[test]
fn a_payload_over_the_cap_is_refused() {
    assert!(encode(&"a".repeat(MAX_PAYLOAD + 1)).is_err());
    assert!(encode("").is_err());
}
