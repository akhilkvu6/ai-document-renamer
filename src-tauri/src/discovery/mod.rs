use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Supported document extensions in V1 (lowercase, without leading dot).
pub const SUPPORTED_EXTENSIONS: &[&str] = &[
    "pdf", "xls", "xlsx", "doc", "docx", "ppt", "pptx", "txt", "csv", "rtf",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveredDocument {
    pub full_path: String,
    pub directory: String,
    pub file_name: String,
    pub stem: String,
    pub extension: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryResult {
    pub documents: Vec<DiscoveredDocument>,
    pub skipped_unsupported: usize,
}

/// Checks if a file extension (case-insensitive) is in the supported format list.
pub fn is_supported_extension(ext: &str) -> bool {
    let lower = ext.to_ascii_lowercase();
    SUPPORTED_EXTENSIONS.iter().any(|&s| s == lower)
}

/// Filters out Office temporary lock files and OS metadata artifacts.
fn is_ignored_filename(name: &str) -> bool {
    name.starts_with("~$")
        || name.eq_ignore_ascii_case("thumbs.db")
        || name.eq_ignore_ascii_case(".ds_store")
        || name.eq_ignore_ascii_case("desktop.ini")
}

fn to_discovered_document(path: &Path) -> Option<DiscoveredDocument> {
    if !path.is_file() {
        return None;
    }

    let file_name = path.file_name()?.to_string_lossy().to_string();
    if is_ignored_filename(&file_name) {
        return None;
    }

    let extension = path
        .extension()
        .map(|e| e.to_string_lossy().to_string())
        .unwrap_or_default();

    if !is_supported_extension(&extension) {
        return None;
    }

    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let directory = path
        .parent()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();
    let size_bytes = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);

    Some(DiscoveredDocument {
        full_path: path.to_string_lossy().to_string(),
        directory,
        file_name,
        stem,
        extension,
        size_bytes,
    })
}

/// Discovers supported documents from a list of user-selected file and/or folder paths.
/// Folders are traversed recursively. Results are deduplicated and deterministically sorted.
pub fn discover_documents(input_paths: &[PathBuf]) -> DiscoveryResult {
    let mut seen = HashSet::new();
    let mut documents = Vec::new();
    let mut skipped_unsupported = 0usize;

    for raw_path in input_paths {
        if !raw_path.exists() {
            continue;
        }

        if raw_path.is_file() {
            let canonical_key = raw_path.to_string_lossy().to_ascii_lowercase();
            if seen.insert(canonical_key) {
                match to_discovered_document(raw_path) {
                    Some(doc) => documents.push(doc),
                    None => skipped_unsupported += 1,
                }
            }
        } else if raw_path.is_dir() {
            for entry in WalkDir::new(raw_path)
                .follow_links(false)
                .into_iter()
                .filter_map(Result::ok)
            {
                let path = entry.path();
                if !path.is_file() {
                    continue;
                }
                let canonical_key = path.to_string_lossy().to_ascii_lowercase();
                if seen.insert(canonical_key) {
                    match to_discovered_document(path) {
                        Some(doc) => documents.push(doc),
                        None => skipped_unsupported += 1,
                    }
                }
            }
        }
    }

    documents.sort_by(|a, b| {
        a.full_path
            .to_ascii_lowercase()
            .cmp(&b.full_path.to_ascii_lowercase())
    });

    DiscoveryResult {
        documents,
        skipped_unsupported,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;

    #[test]
    fn discovers_recursive_supported_files_and_ignores_temp_locks() {
        let root = std::env::temp_dir().join("ai_doc_renamer_discovery_test");
        let sub = root.join("nested");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&sub).unwrap();

        File::create(root.join("lecture.pdf")).unwrap();
        File::create(root.join("~$lecture.docx")).unwrap();
        File::create(root.join("notes.exe")).unwrap();
        File::create(sub.join("sheet.XLSX")).unwrap();
        File::create(sub.join("summary.txt")).unwrap();

        let result = discover_documents(&[root.clone()]);
        assert_eq!(result.documents.len(), 3);
        assert_eq!(result.skipped_unsupported, 2);
        assert!(result
            .documents
            .iter()
            .any(|d| d.file_name == "lecture.pdf"));
        assert!(result.documents.iter().any(|d| d.file_name == "sheet.XLSX"));
        assert!(result
            .documents
            .iter()
            .any(|d| d.file_name == "summary.txt"));

        let _ = std::fs::remove_dir_all(&root);
    }
}
