#![allow(dead_code, clippy::pedantic, clippy::style, clippy::perf)]

//! Pure helpers ported from AppuBot's
//! `apps/desktop/src/main/core/services/memoryEmbedCore.ts` (Apache 2.0): text turned into the vectors
//! memory search compares — the e5 prefixes, the token cut, mean pooling over the model's hidden
//! state, the normalisation that makes a dot product a cosine, and the comparisons themselves.
//!
//! `bdots_memoryctx` fences the recalled context and `bdots_memory` describes the memory's switches;
//! neither does the arithmetic. Only `botInsights` uses this. The model itself (onnxruntime) is not
//! brought in: these are the rules around it.

/// The vectors' length (the model's own).
pub const DIMS: usize = 384;

/// What e5 wants in front of a search.
pub const QUERY_PREFIX: &str = "query: ";

/// What e5 wants in front of a stored fact.
pub const PASSAGE_PREFIX: &str = "passage: ";

/// Longer texts are cut to this many tokens (a memory entry is a line).
pub const MAX_TOKENS: usize = 256;

/// The two kinds of text the model embeds.
pub const KINDS: [&str; 2] = ["query", "passage"];

/// How many texts are embedded at once (one at a time, so memory stays small).
pub const BATCH: usize = 1;

/// The ids the model reads of a text (cut, with no padding).
pub fn feed_ids(ids: &[u64]) -> Vec<u64> {
    cut_tokens(ids)
}

/// The attention mask the model reads: all ones, as long as the ids (there is no padding).
pub fn feed_mask(ids: &[u64]) -> Vec<u64> {
    vec![1; cut_tokens(ids).len()]
}

/// A text with its kind's prefix.
pub fn prefixed(text: &str, kind: &str) -> String {
    let prefix = if kind == "query" { QUERY_PREFIX } else { PASSAGE_PREFIX };
    format!("{prefix}{text}")
}

/// The ids a long text is cut to: all but the last of the first `MAX_TOKENS`, then the last id (the
/// end-of-sequence the tokenizer put there), so the model still sees a finished sentence.
pub fn cut_tokens(ids: &[u64]) -> Vec<u64> {
    if ids.len() <= MAX_TOKENS {
        return ids.to_vec();
    }
    let mut out: Vec<u64> = ids[..MAX_TOKENS - 1].to_vec();
    if let Some(last) = ids.last() {
        out.push(*last);
    }
    out
}

/// The mean of the model's hidden state over the tokens, as a vector of `DIMS`.
pub fn mean_pool(hidden: &[f64], tokens: usize) -> Vec<f64> {
    let mut out = vec![0.0; DIMS];
    if tokens == 0 {
        return out;
    }
    for token in 0..tokens {
        for (at, slot) in out.iter_mut().enumerate() {
            let index = token * DIMS + at;
            if let Some(value) = hidden.get(index) {
                *slot += value;
            }
        }
    }
    for slot in &mut out {
        *slot /= tokens as f64;
    }
    out
}

/// A vector scaled to length one (a zero vector stays zero).
pub fn normalized(vector: &[f64]) -> Vec<f64> {
    let norm = vector.iter().map(|value| value * value).sum::<f64>().sqrt();
    if norm == 0.0 || !norm.is_finite() {
        return vector.to_vec();
    }
    vector.iter().map(|value| value / norm).collect()
}

/// The dot product of two vectors, over the shorter one.
pub fn dot(left: &[f64], right: &[f64]) -> f64 {
    left.iter().zip(right).map(|(a, b)| a * b).sum()
}

/// The cosine of two vectors (0 when either has no length).
pub fn cosine(left: &[f64], right: &[f64]) -> f64 {
    let norm = left.iter().map(|v| v * v).sum::<f64>().sqrt() * right.iter().map(|v| v * v).sum::<f64>().sqrt();
    if norm == 0.0 || !norm.is_finite() {
        return 0.0;
    }
    dot(left, right) / norm
}

/// How alike two normalised vectors are, as a whole percent (a cosine of 0.83 reads 83).
pub fn similarity(left: &[f64], right: &[f64]) -> u32 {
    let cosine = cosine(left, right).clamp(-1.0, 1.0);
    ((cosine * 100.0).round() as i64).clamp(0, 100) as u32
}

/// The order rows take by how close they are to the query: closest first, ties as they came.
pub fn ranked(query: &[f64], rows: &[Vec<f64>]) -> Vec<usize> {
    let mut scored: Vec<(f64, usize)> =
        rows.iter().enumerate().map(|(index, row)| (cosine(query, row), index)).collect();
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal).then_with(|| a.1.cmp(&b.1)));
    scored.into_iter().map(|(_, index)| index).collect()
}

/// Whether a vector has the length the model gives.
pub fn is_dimensioned(vector: &[f64]) -> bool {
    vector.len() == DIMS && vector.iter().all(|value| value.is_finite())
}

/// A vector kept short enough to show: its first few values rounded.
pub fn preview(vector: &[f64], values: usize) -> String {
    let shown: Vec<String> = vector.iter().take(values).map(|value| format!("{value:.2}")).collect();
    format!("[{}…]", shown.join(", "))
}

/// Summary rows for the card.
pub fn summary(vectors: usize, dims: usize, kind: &str) -> Vec<(&'static str, String)> {
    vec![
        ("vectors", crate::bdots_desk::compact_count(vectors as u64)),
        ("dims", crate::bdots_desk::compact_count(dims as u64)),
        ("kind", if KINDS.contains(&kind) { kind.to_owned() } else { "passage".to_owned() }),
        ("tokens", crate::bdots_desk::compact_count(MAX_TOKENS as u64)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants() {
        assert_eq!(DIMS, 384);
        assert_eq!(QUERY_PREFIX, "query: ");
        assert_eq!(PASSAGE_PREFIX, "passage: ");
        assert_eq!(MAX_TOKENS, 256);
        assert_eq!(KINDS.len(), 2);
        assert_eq!(BATCH, 1);
    }

    #[test]
    fn prefixes() {
        assert_eq!(prefixed("hola", "query"), "query: hola");
        assert_eq!(prefixed("hola", "passage"), "passage: hola");
        assert_eq!(prefixed("hola", "weird"), "passage: hola");
    }

    #[test]
    fn cutting() {
        let short: Vec<u64> = (0..10).collect();
        assert_eq!(cut_tokens(&short), short);
        let long: Vec<u64> = (0..300).collect();
        let cut = cut_tokens(&long);
        assert_eq!(cut.len(), MAX_TOKENS);
        assert_eq!(cut[MAX_TOKENS - 1], 299);
        assert_eq!(cut[0], 0);
        assert!(cut_tokens(&[]).is_empty());
        let exact: Vec<u64> = (0..MAX_TOKENS as u64).collect();
        assert_eq!(cut_tokens(&exact).len(), MAX_TOKENS);
    }

    #[test]
    fn feeding() {
        assert_eq!(feed_ids(&[1, 2, 3]), [1, 2, 3]);
        assert_eq!(feed_mask(&[1, 2, 3]), vec![1, 1, 1]);
        // a long text is cut on both the ids and the mask
        let long: Vec<u64> = (0..400).collect();
        assert_eq!(feed_ids(&long).len(), MAX_TOKENS);
        assert_eq!(feed_mask(&long).len(), MAX_TOKENS);
        assert!(feed_mask(&[]).is_empty());
    }

    #[test]
    fn pooling() {
        let hidden: Vec<f64> = (0..(DIMS * 2)).map(|value| value as f64).collect();
        let pooled = mean_pool(&hidden, 2);
        assert_eq!(pooled.len(), DIMS);
        // token 0's first value is 0, token 1's is 384: the mean is 192
        assert_eq!(pooled[0], 192.0);
        assert_eq!(pooled[1], 192.5);
        assert!(mean_pool(&[], 0).iter().all(|value| *value == 0.0));
        // a short hidden state fills what it has
        let partial = mean_pool(&[2.0, 4.0], 1);
        assert_eq!(partial[0], 2.0);
        assert_eq!(partial[2], 0.0);
    }

    #[test]
    fn normalising() {
        let norm = normalized(&[3.0, 4.0]);
        assert!((norm[0] - 0.6).abs() < 1e-9);
        assert!((norm[1] - 0.8).abs() < 1e-9);
        assert_eq!(normalized(&[0.0, 0.0]), vec![0.0, 0.0]);
        assert!((dot(&norm, &norm) - 1.0).abs() < 1e-9);
        assert_eq!(dot(&[1.0, 2.0], &[3.0]), 3.0);
        assert_eq!(dot(&[], &[1.0]), 0.0);
    }

    #[test]
    fn cosines() {
        assert!((cosine(&[1.0, 0.0], &[1.0, 0.0]) - 1.0).abs() < 1e-9);
        assert!((cosine(&[1.0, 0.0], &[0.0, 1.0])).abs() < 1e-9);
        assert!((cosine(&[1.0, 0.0], &[-1.0, 0.0]) + 1.0).abs() < 1e-9);
        assert_eq!(cosine(&[0.0, 0.0], &[1.0, 1.0]), 0.0);
        assert_eq!(similarity(&[1.0, 0.0], &[1.0, 0.0]), 100);
        assert_eq!(similarity(&[1.0, 0.0], &[0.0, 1.0]), 0);
        // a negative cosine reads as no likeness at all
        assert_eq!(similarity(&[1.0, 0.0], &[-1.0, 0.0]), 0);
        // 0.83 reads 83
        assert_eq!(similarity(&[1.0, 0.0], &[0.83, 0.557_764]), 83);
    }

    #[test]
    fn ordering() {
        let query = vec![1.0, 0.0];
        let rows = vec![vec![0.0, 1.0], vec![1.0, 0.0], vec![1.0, 1.0], vec![0.0, 1.0]];
        let order = ranked(&query, &rows);
        assert_eq!(order[0], 1);
        assert_eq!(order[1], 2);
        // the two alike rows keep the order they came in
        assert_eq!(order[2], 0);
        assert_eq!(order[3], 3);
        assert!(ranked(&query, &[]).is_empty());
    }

    #[test]
    fn shapes_and_words() {
        assert!(is_dimensioned(&vec![0.5; DIMS]));
        assert!(!is_dimensioned(&vec![0.5; DIMS - 1]));
        assert!(!is_dimensioned(&vec![f64::NAN; DIMS]));
        assert_eq!(preview(&[0.123, 0.456, 0.789], 2), "[0.12, 0.46…]");
        assert_eq!(preview(&[], 2), "[…]");
        assert_eq!(summary(3, DIMS, "query").len(), 4);
        assert_eq!(summary(3, DIMS, "weird")[2].1, "passage");
    }
}
