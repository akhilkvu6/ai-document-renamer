use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use thiserror::Error;

static OCR_RUN_COUNTER: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Error)]
pub enum OcrError {
    #[error("Tesseract OCR was not detected on this system. Install Tesseract OCR with English ('eng') language data for scanned PDF support.")]
    TesseractNotFound,
    #[error("Tesseract language data for '{lang}' is missing or unreadable. Install the '{lang}.traineddata' pack. Details: {details}")]
    MissingLanguageData { lang: String, details: String },
    #[error("Tesseract OCR execution failed: {0}")]
    ExecutionFailed(String),
    #[error("Failed to write temporary image for OCR: {0}")]
    TempIo(String),
}

struct TempOcrDir(PathBuf);

impl Drop for TempOcrDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn create_unique_ocr_dir() -> Result<TempOcrDir, OcrError> {
    let seq = OCR_RUN_COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("ai_doc_renamer_ocr_{}_{}_{}", pid, nanos, seq));
    std::fs::create_dir_all(&dir).map_err(|e| OcrError::TempIo(e.to_string()))?;
    Ok(TempOcrDir(dir))
}

/// Detects an existing local Tesseract OCR installation on Windows.
pub fn find_tesseract_executable() -> Option<PathBuf> {
    let candidates = [
        PathBuf::from(r"C:\Program Files\Tesseract-OCR\tesseract.exe"),
        PathBuf::from(r"C:\Program Files (x86)\Tesseract-OCR\tesseract.exe"),
    ];

    for candidate in candidates {
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    if let Ok(output) = Command::new("where").arg("tesseract").output() {
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            if let Some(first_line) = stdout.lines().next() {
                let p = PathBuf::from(first_line.trim());
                if p.is_file() {
                    return Some(p);
                }
            }
        }
    }

    None
}

/// Validates and normalizes the requested Tesseract language string (e.g. "eng", "mal", "eng+mal").
pub fn normalize_ocr_language(lang: &str) -> String {
    let filtered: String = lang
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '+' || *c == '_')
        .collect();
    if filtered.is_empty() {
        "eng".to_string()
    } else {
        filtered
    }
}

/// Runs local Tesseract OCR on PNG page images rendered in-app from a scanned PDF.
/// Uses an isolated temporary directory per run and preserves the original scanned PDF untouched.
pub fn run_tesseract_on_png_pages(
    pages_png: &[Vec<u8>],
    language: &str,
) -> Result<String, OcrError> {
    let tesseract = find_tesseract_executable().ok_or(OcrError::TesseractNotFound)?;
    let lang = normalize_ocr_language(language);
    let temp_dir = create_unique_ocr_dir()?;

    let mut combined_text = Vec::with_capacity(pages_png.len());

    for (idx, png_bytes) in pages_png.iter().enumerate() {
        let img_path = temp_dir.0.join(format!("page_{}.png", idx + 1));
        std::fs::write(&img_path, png_bytes).map_err(|e| OcrError::TempIo(e.to_string()))?;

        let output = Command::new(&tesseract)
            .arg(&img_path)
            .arg("stdout")
            .arg("-l")
            .arg(&lang)
            .output()
            .map_err(|e| OcrError::ExecutionFailed(e.to_string()))?;

        let _ = std::fs::remove_file(&img_path);

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).to_string();
            let lower = stderr.to_ascii_lowercase();
            if lower.contains("failed loading language")
                || lower.contains("error opening data file")
            {
                return Err(OcrError::MissingLanguageData {
                    lang,
                    details: stderr.trim().to_string(),
                });
            }
            return Err(OcrError::ExecutionFailed(stderr));
        }

        let page_text = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !page_text.is_empty() {
            combined_text.push(format!("[OCR Page {}]\n{}", idx + 1, page_text));
        }
    }

    Ok(combined_text.join("\n\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_ocr_language_codes_including_malayalam() {
        assert_eq!(normalize_ocr_language("eng"), "eng");
        assert_eq!(normalize_ocr_language("eng+mal"), "eng+mal");
        assert_eq!(normalize_ocr_language("  "), "eng");
        assert_eq!(normalize_ocr_language("mal; rm -rf"), "malrmrf");
    }
}
