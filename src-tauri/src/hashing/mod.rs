use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;
use thiserror::Error;

const BUFFER_SIZE: usize = 64 * 1024;

#[derive(Debug, Error)]
pub enum HashingError {
    #[error("Failed to open file for SHA-256 hashing '{path}': {source}")]
    Open {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed while reading file for SHA-256 hashing '{path}': {source}")]
    Read {
        path: String,
        #[source]
        source: std::io::Error,
    },
}

/// Computes the lowercase hex SHA-256 digest of a file using streamed 64 KiB reads
/// to avoid unnecessary memory consumption on large documents.
pub fn compute_file_sha256(path: &Path) -> Result<String, HashingError> {
    let file = File::open(path).map_err(|source| HashingError::Open {
        path: path.display().to_string(),
        source,
    })?;
    let mut reader = BufReader::with_capacity(BUFFER_SIZE, file);
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; BUFFER_SIZE];

    loop {
        let bytes_read = reader
            .read(&mut buffer)
            .map_err(|source| HashingError::Read {
                path: path.display().to_string(),
                source,
            })?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(&buffer[..bytes_read]);
    }

    Ok(hex::encode(hasher.finalize()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn computes_consistent_sha256_regardless_of_filename() {
        let temp_dir = std::env::temp_dir().join("ai_doc_renamer_hash_test");
        std::fs::create_dir_all(&temp_dir).unwrap();

        let file_a = temp_dir.join("alpha.txt");
        let file_b = temp_dir.join("beta.pdf");

        {
            let mut f = File::create(&file_a).unwrap();
            f.write_all(b"Identical synthetic document payload")
                .unwrap();
        }
        {
            let mut f = File::create(&file_b).unwrap();
            f.write_all(b"Identical synthetic document payload")
                .unwrap();
        }

        let hash_a = compute_file_sha256(&file_a).unwrap();
        let hash_b = compute_file_sha256(&file_b).unwrap();
        assert_eq!(hash_a, hash_b);
        assert_eq!(hash_a.len(), 64);

        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}
