use crate::queue::DuplicateKind;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const SIMILARITY_THRESHOLD: f64 = 0.45;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum DuplicateDecision {
    KeepFileA,
    KeepFileB,
    KeepBoth,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContentSimilarPair {
    pub pair_id: String,
    pub kind: DuplicateKind,
    pub index_a: usize,
    pub index_b: usize,
    pub similarity_score: f64,
    pub decision: Option<DuplicateDecision>,
}

/// Builds normalized 3-word shingles from extracted document text for content-similarity detection.
fn build_shingles(text: &str) -> HashSet<String> {
    let tokens: Vec<String> = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.len() >= 2)
        .map(|w| w.to_ascii_lowercase())
        .collect();

    if tokens.len() < 3 {
        return tokens.into_iter().collect();
    }

    tokens
        .windows(3)
        .map(|w| format!("{} {} {}", w[0], w[1], w[2]))
        .collect()
}

/// Computes Jaccard similarity (0.0..=1.0) between two shingle sets.
pub fn jaccard_similarity(a: &HashSet<String>, b: &HashSet<String>) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let intersection = a.intersection(b).count() as f64;
    let union = a.union(b).count() as f64;
    if union == 0.0 {
        0.0
    } else {
        intersection / union
    }
}

/// Detects content-similar document pairs from extracted texts.
/// Skips pairs that already share an identical SHA-256 hash (`ExactDuplicate`) so
/// exact duplicates and content-similar documents remain strictly distinct.
pub fn detect_content_similar_pairs(
    docs: &[(usize, Option<String>, String)],
) -> Vec<ContentSimilarPair> {
    let shingle_sets: Vec<(usize, Option<&str>, HashSet<String>)> = docs
        .iter()
        .map(|(idx, sha, text)| (*idx, sha.as_deref(), build_shingles(text)))
        .collect();

    let mut pairs = Vec::new();
    for i in 0..shingle_sets.len() {
        for j in (i + 1)..shingle_sets.len() {
            let (idx_a, sha_a, ref set_a) = shingle_sets[i];
            let (idx_b, sha_b, ref set_b) = shingle_sets[j];

            // Never classify byte-for-byte SHA-256 identical files as ContentSimilar.
            if let (Some(a), Some(b)) = (sha_a, sha_b) {
                if a == b {
                    continue;
                }
            }

            let score = jaccard_similarity(set_a, set_b);
            if score >= SIMILARITY_THRESHOLD {
                pairs.push(ContentSimilarPair {
                    pair_id: format!("sim-{}-{}", idx_a, idx_b),
                    kind: DuplicateKind::ContentSimilar,
                    index_a: idx_a,
                    index_b: idx_b,
                    similarity_score: (score * 1000.0).round() / 1000.0,
                    decision: None,
                });
            }
        }
    }

    pairs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_content_similar_across_different_hashes_and_skips_exact() {
        let doc_a = (
            0,
            Some("hash_aaa".to_string()),
            "CS101 Distributed Systems Lecture Notes Consensus Raft Paxos".to_string(),
        );
        let doc_b = (
            1,
            Some("hash_bbb".to_string()),
            "CS101 Distributed Systems Lecture Notes Consensus Raft Paxos Revised".to_string(),
        );
        let doc_c = (
            2,
            Some("hash_aaa".to_string()), // Same SHA-256 as doc_a -> ExactDuplicate, not ContentSimilar
            "CS101 Distributed Systems Lecture Notes Consensus Raft Paxos".to_string(),
        );

        let pairs = detect_content_similar_pairs(&[doc_a, doc_b, doc_c]);
        assert_eq!(pairs.len(), 1);
        assert_eq!(pairs[0].index_a, 0);
        assert_eq!(pairs[0].index_b, 1);
        assert_eq!(pairs[0].kind, DuplicateKind::ContentSimilar);
        assert!(pairs[0].similarity_score >= SIMILARITY_THRESHOLD);
    }
}
