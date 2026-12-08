use crate::discovery::{discover_documents, DiscoveredDocument};
use crate::fs_ops::{safe_rename_file, RenameOutcome};
use crate::hashing::compute_file_sha256;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Strict sequential queue lifecycle states.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum QueuePhase {
    Idle,
    ReadyForDecision,
    QueueComplete,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ItemDisposition {
    Pending,
    Renamed,
    Skipped,
}

/// Distinctly separates byte-for-byte exact duplicates (SHA-256) from
/// content-similar documents (Phase 3/4 text & structure comparison).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum DuplicateKind {
    ExactDuplicate,
    ContentSimilar,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueItem {
    pub index: usize,
    pub document: DiscoveredDocument,
    pub sha256: Option<String>,
    pub disposition: ItemDisposition,
    pub renamed_to: Option<String>,
    pub exact_duplicate_group_id: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExactDuplicateGroup {
    pub group_id: usize,
    pub kind: DuplicateKind,
    pub sha256: String,
    pub item_indices: Vec<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueSnapshot {
    pub phase: QueuePhase,
    pub total_count: usize,
    pub current_index: Option<usize>,
    pub current_item: Option<QueueItem>,
    pub items: Vec<QueueItem>,
    pub renamed_count: usize,
    pub skipped_count: usize,
    pub skipped_unsupported_on_load: usize,
    pub exact_duplicate_groups: Vec<ExactDuplicateGroup>,
}

#[derive(Debug, Default)]
pub struct ProcessingQueue {
    phase: QueuePhase,
    items: Vec<QueueItem>,
    current_index: Option<usize>,
    skipped_unsupported_on_load: usize,
    exact_duplicate_groups: Vec<ExactDuplicateGroup>,
}

impl Default for QueuePhase {
    fn default() -> Self {
        Self::Idle
    }
}

impl ProcessingQueue {
    /// Loads discovered documents from user-selected file/folder paths into the sequential queue
    /// and performs deterministic SHA-256 exact duplicate detection (no AI dependency).
    pub fn load_from_paths(&mut self, paths: &[PathBuf]) -> QueueSnapshot {
        let discovery = discover_documents(paths);
        self.skipped_unsupported_on_load = discovery.skipped_unsupported;

        let mut hash_buckets: HashMap<String, Vec<usize>> = HashMap::new();
        let mut items = Vec::with_capacity(discovery.documents.len());

        for (idx, doc) in discovery.documents.into_iter().enumerate() {
            let sha256 = compute_file_sha256(Path::new(&doc.full_path)).ok();
            if let Some(ref digest) = sha256 {
                hash_buckets.entry(digest.clone()).or_default().push(idx);
            }
            items.push(QueueItem {
                index: idx,
                document: doc,
                sha256,
                disposition: ItemDisposition::Pending,
                renamed_to: None,
                exact_duplicate_group_id: None,
            });
        }

        let mut exact_duplicate_groups = Vec::new();
        let mut next_group_id = 1usize;
        for (sha256, indices) in hash_buckets {
            if indices.len() > 1 {
                let group_id = next_group_id;
                next_group_id += 1;
                for &idx in &indices {
                    items[idx].exact_duplicate_group_id = Some(group_id);
                }
                exact_duplicate_groups.push(ExactDuplicateGroup {
                    group_id,
                    kind: DuplicateKind::ExactDuplicate,
                    sha256,
                    item_indices: indices,
                });
            }
        }
        exact_duplicate_groups.sort_by_key(|g| g.group_id);

        self.items = items;
        self.exact_duplicate_groups = exact_duplicate_groups;

        if self.items.is_empty() {
            self.current_index = None;
            self.phase = QueuePhase::Idle;
        } else {
            self.current_index = Some(0);
            self.phase = QueuePhase::ReadyForDecision;
        }

        self.snapshot()
    }

    /// Explicitly approves and executes a rename for the current active document only.
    /// If renaming fails, the active document remains in `ReadyForDecision` and the queue does NOT advance.
    pub fn approve_and_rename(
        &mut self,
        proposed_stem: &str,
    ) -> Result<(RenameOutcome, QueueSnapshot), String> {
        let idx = self
            .current_index
            .ok_or_else(|| "No active document in the queue.".to_string())?;
        if self.phase != QueuePhase::ReadyForDecision {
            return Err("Queue is not ready for a rename decision.".to_string());
        }

        let source_path = PathBuf::from(&self.items[idx].document.full_path);
        let outcome = safe_rename_file(&source_path, proposed_stem).map_err(|e| e.to_string())?;

        self.items[idx].disposition = ItemDisposition::Renamed;
        self.items[idx].renamed_to = Some(outcome.new_path.clone());
        self.advance();

        Ok((outcome, self.snapshot()))
    }

    /// Discards suggestions and skips renaming the current active document, advancing to the next.
    pub fn discard_and_skip(&mut self) -> Result<QueueSnapshot, String> {
        let idx = self
            .current_index
            .ok_or_else(|| "No active document in the queue.".to_string())?;
        if self.phase != QueuePhase::ReadyForDecision {
            return Err("Queue is not ready to skip.".to_string());
        }

        self.items[idx].disposition = ItemDisposition::Skipped;
        self.advance();
        Ok(self.snapshot())
    }

    fn advance(&mut self) {
        if let Some(idx) = self.current_index {
            let next = idx + 1;
            if next < self.items.len() {
                self.current_index = Some(next);
                self.phase = QueuePhase::ReadyForDecision;
            } else {
                self.current_index = None;
                self.phase = QueuePhase::QueueComplete;
            }
        }
    }

    pub fn snapshot(&self) -> QueueSnapshot {
        let current_item = self
            .current_index
            .and_then(|idx| self.items.get(idx))
            .cloned();
        let renamed_count = self
            .items
            .iter()
            .filter(|i| i.disposition == ItemDisposition::Renamed)
            .count();
        let skipped_count = self
            .items
            .iter()
            .filter(|i| i.disposition == ItemDisposition::Skipped)
            .count();

        QueueSnapshot {
            phase: self.phase,
            total_count: self.items.len(),
            current_index: self.current_index,
            current_item,
            items: self.items.clone(),
            renamed_count,
            skipped_count,
            skipped_unsupported_on_load: self.skipped_unsupported_on_load,
            exact_duplicate_groups: self.exact_duplicate_groups.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;

    #[test]
    fn processes_sequentially_detects_exact_duplicates_and_holds_on_error() {
        let root = std::env::temp_dir().join("ai_doc_renamer_queue_test");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();

        let f1 = root.join("a_copy.txt");
        let f2 = root.join("b_copy.txt");
        let f3 = root.join("c_unique.txt");

        for p in [&f1, &f2] {
            let mut f = File::create(p).unwrap();
            f.write_all(b"Same exact bytes").unwrap();
        }
        {
            let mut f = File::create(&f3).unwrap();
            f.write_all(b"Different unique bytes").unwrap();
        }

        let mut queue = ProcessingQueue::default();
        let snap = queue.load_from_paths(&[root.clone()]);
        assert_eq!(snap.phase, QueuePhase::ReadyForDecision);
        assert_eq!(snap.total_count, 3);
        assert_eq!(snap.current_index, Some(0));
        assert_eq!(snap.exact_duplicate_groups.len(), 1);
        assert_eq!(
            snap.exact_duplicate_groups[0].kind,
            DuplicateKind::ExactDuplicate
        );

        // Attempt invalid rename (collision with b_copy): must stay on index 0
        let err = queue.approve_and_rename("b_copy").unwrap_err();
        assert!(err.contains("already exists"));
        assert_eq!(queue.snapshot().current_index, Some(0));

        // Skip index 0 -> advances to index 1
        let snap_after_skip = queue.discard_and_skip().unwrap();
        assert_eq!(snap_after_skip.current_index, Some(1));
        assert_eq!(snap_after_skip.skipped_count, 1);

        // Rename index 1 -> advances to index 2
        let (outcome, snap_after_rename) = queue.approve_and_rename("Renamed Copy").unwrap();
        assert!(outcome.integrity_verified);
        assert_eq!(snap_after_rename.current_index, Some(2));
        assert_eq!(snap_after_rename.renamed_count, 1);

        // Skip index 2 -> QueueComplete
        let snap_done = queue.discard_and_skip().unwrap();
        assert_eq!(snap_done.phase, QueuePhase::QueueComplete);
        assert_eq!(snap_done.current_index, None);

        let _ = std::fs::remove_dir_all(&root);
    }
}
