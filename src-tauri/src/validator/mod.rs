use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const WINDOWS_INVALID_CHARS: &[char] = &['<', '>', ':', '"', '/', '\\', '|', '?', '*'];
const WINDOWS_RESERVED_NAMES: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];
const MAX_COMPONENT_LEN: usize = 255;
const MAX_WINDOWS_PATH_LEN: usize = 260;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ValidationResult {
    pub is_valid: bool,
    pub normalized_file_name: String,
    pub destination_path: String,
    pub is_collision: bool,
    pub is_unchanged: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

/// Validates a proposed destination filename stem against Windows naming rules,
/// preserves the original file extension, and performs strict destination collision detection.
pub fn validate_destination_filename(source_path: &Path, proposed_stem: &str) -> ValidationResult {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    let original_ext = source_path
        .extension()
        .map(|e| e.to_string_lossy().to_string())
        .unwrap_or_default();
    let parent_dir = source_path.parent().unwrap_or_else(|| Path::new(""));

    let trimmed_stem = proposed_stem.trim();

    if trimmed_stem.is_empty() {
        errors.push("Filename cannot be empty.".to_string());
    }

    if trimmed_stem.ends_with('.') || proposed_stem.ends_with(' ') {
        errors.push("Windows filenames cannot end with a period or trailing space.".to_string());
    }

    if trimmed_stem
        .chars()
        .any(|c| WINDOWS_INVALID_CHARS.contains(&c) || (c as u32) < 32)
    {
        errors.push(
            "Filename contains invalid Windows characters (< > : \" / \\ | ? * or control characters)."
                .to_string(),
        );
    }

    if trimmed_stem.contains('_') {
        warnings.push(
            "Naming rule preference: use readable spaces instead of underscores.".to_string(),
        );
    }

    let upper_stem = trimmed_stem.to_ascii_uppercase();
    if WINDOWS_RESERVED_NAMES.contains(&upper_stem.as_str()) {
        errors.push(format!(
            "'{}' is a reserved Windows device name and cannot be used.",
            trimmed_stem
        ));
    }

    let normalized_file_name = if original_ext.is_empty() {
        trimmed_stem.to_string()
    } else {
        format!("{}.{}", trimmed_stem, original_ext)
    };

    if normalized_file_name.chars().count() > MAX_COMPONENT_LEN {
        errors.push(format!(
            "Filename exceeds Windows maximum component length of {} characters.",
            MAX_COMPONENT_LEN
        ));
    }

    let destination_path_buf: PathBuf = parent_dir.join(&normalized_file_name);
    let destination_path = destination_path_buf.to_string_lossy().to_string();

    if destination_path.chars().count() >= MAX_WINDOWS_PATH_LEN {
        errors.push(format!(
            "Full destination path length ({}) meets or exceeds {} characters.",
            destination_path.chars().count(),
            MAX_WINDOWS_PATH_LEN
        ));
    }

    let source_lower = source_path.to_string_lossy().to_ascii_lowercase();
    let dest_lower = destination_path.to_ascii_lowercase();
    let is_unchanged = source_lower == dest_lower;

    // Strict blocking: never allow overwriting an existing file on disk.
    let is_collision = !is_unchanged && destination_path_buf.exists();
    if is_collision {
        errors.push(format!(
            "Destination file already exists: '{}'. Overwriting and automatic suffixing are disabled; please edit the filename.",
            normalized_file_name
        ));
    }

    ValidationResult {
        is_valid: errors.is_empty() && !is_unchanged,
        normalized_file_name,
        destination_path,
        is_collision,
        is_unchanged,
        errors,
        warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;

    #[test]
    fn rejects_invalid_chars_reserved_names_and_collisions() {
        let root = std::env::temp_dir().join("ai_doc_renamer_validator_test");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();

        let src = root.join("original.pdf");
        let existing = root.join("existing.pdf");
        File::create(&src).unwrap();
        File::create(&existing).unwrap();

        let invalid = validate_destination_filename(&src, "bad:name?");
        assert!(!invalid.is_valid);
        assert!(!invalid.errors.is_empty());

        let reserved = validate_destination_filename(&src, "CON");
        assert!(!reserved.is_valid);

        let collision = validate_destination_filename(&src, "existing");
        assert!(!collision.is_valid);
        assert!(collision.is_collision);

        let valid = validate_destination_filename(&src, "CS101 Module 1 Notes");
        assert!(valid.is_valid);
        assert_eq!(valid.normalized_file_name, "CS101 Module 1 Notes.pdf");

        let trailing_dot = validate_destination_filename(&src, "Notes.");
        assert!(!trailing_dot.is_valid);

        let long_stem = "A".repeat(260);
        let long_res = validate_destination_filename(&src, &long_stem);
        assert!(!long_res.is_valid);

        let _ = std::fs::remove_dir_all(&root);
    }
}
