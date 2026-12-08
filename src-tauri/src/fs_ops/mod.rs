use crate::hashing::compute_file_sha256;
use crate::validator::validate_destination_filename;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum FsOpsError {
    #[error("Source file does not exist: '{0}'")]
    SourceMissing(String),
    #[error("Source path is not a regular file: '{0}'")]
    SourceNotFile(String),
    #[error("Validation failed: {0}")]
    ValidationFailed(String),
    #[error("Destination file already exists (strict blocking): '{0}'")]
    DestinationCollision(String),
    #[error("Permission denied while renaming '{0}'")]
    PermissionDenied(String),
    #[error("File is currently locked or in use by another process: '{0}'")]
    FileLocked(String),
    #[error("SHA-256 hashing failed: {0}")]
    HashError(String),
    #[error(
        "SHA-256 integrity verification failed after rename! Before: {before}, After: {after}"
    )]
    IntegrityMismatch { before: String, after: String },
    #[error("Filesystem rename failed: {0}")]
    IoError(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameOutcome {
    pub old_path: String,
    pub new_path: String,
    pub new_file_name: String,
    pub sha256_before: String,
    pub sha256_after: String,
    pub integrity_verified: bool,
}

fn map_windows_io_error(err: std::io::Error, path_display: &str) -> FsOpsError {
    match err.raw_os_error() {
        // ERROR_SHARING_VIOLATION (32) or ERROR_LOCK_VIOLATION (33)
        Some(32) | Some(33) => FsOpsError::FileLocked(path_display.to_string()),
        _ => match err.kind() {
            std::io::ErrorKind::PermissionDenied => {
                FsOpsError::PermissionDenied(path_display.to_string())
            }
            std::io::ErrorKind::AlreadyExists => {
                FsOpsError::DestinationCollision(path_display.to_string())
            }
            _ => FsOpsError::IoError(err.to_string()),
        },
    }
}

/// Safely renames `source_path` to `proposed_stem` (preserving original directory and extension).
/// Enforces strict collision blocking, never deletes files, and verifies SHA-256 before and after.
pub fn safe_rename_file(
    source_path: &Path,
    proposed_stem: &str,
) -> Result<RenameOutcome, FsOpsError> {
    if !source_path.exists() {
        return Err(FsOpsError::SourceMissing(source_path.display().to_string()));
    }
    if !source_path.is_file() {
        return Err(FsOpsError::SourceNotFile(source_path.display().to_string()));
    }

    let validation = validate_destination_filename(source_path, proposed_stem);
    if validation.is_collision {
        return Err(FsOpsError::DestinationCollision(
            validation.destination_path,
        ));
    }
    if !validation.is_valid {
        return Err(FsOpsError::ValidationFailed(validation.errors.join(" ")));
    }

    let dest_path = PathBuf::from(&validation.destination_path);
    if dest_path.exists() {
        return Err(FsOpsError::DestinationCollision(
            validation.destination_path,
        ));
    }

    let sha256_before =
        compute_file_sha256(source_path).map_err(|e| FsOpsError::HashError(e.to_string()))?;

    std::fs::rename(source_path, &dest_path)
        .map_err(|e| map_windows_io_error(e, &source_path.display().to_string()))?;

    let sha256_after =
        compute_file_sha256(&dest_path).map_err(|e| FsOpsError::HashError(e.to_string()))?;

    if sha256_before != sha256_after {
        return Err(FsOpsError::IntegrityMismatch {
            before: sha256_before,
            after: sha256_after,
        });
    }

    Ok(RenameOutcome {
        old_path: source_path.to_string_lossy().to_string(),
        new_path: dest_path.to_string_lossy().to_string(),
        new_file_name: validation.normalized_file_name,
        sha256_before,
        sha256_after,
        integrity_verified: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;

    #[test]
    fn renames_safely_with_sha256_verification_and_blocks_collisions() {
        let root = std::env::temp_dir().join("ai_doc_renamer_fs_ops_test");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();

        let src = root.join("draft_01.txt");
        let blocker = root.join("Final Report.txt");

        {
            let mut f = File::create(&src).unwrap();
            f.write_all(b"Synthetic content for SHA-256 rename test")
                .unwrap();
        }
        {
            let mut f = File::create(&blocker).unwrap();
            f.write_all(b"Existing destination file").unwrap();
        }

        // Strict collision block must fail without overwriting or deleting source
        let collision_err = safe_rename_file(&src, "Final Report").unwrap_err();
        assert!(matches!(collision_err, FsOpsError::DestinationCollision(_)));
        assert!(src.exists());

        // Valid rename must succeed and preserve SHA-256
        let outcome = safe_rename_file(&src, "CS101 Module 1 Notes").unwrap();
        assert!(outcome.integrity_verified);
        assert_eq!(outcome.sha256_before, outcome.sha256_after);
        assert!(!src.exists());
        assert!(Path::new(&outcome.new_path).exists());

        let _ = std::fs::remove_dir_all(&root);
    }
}
