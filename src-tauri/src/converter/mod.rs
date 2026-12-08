use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use thiserror::Error;

static CONVERSION_COUNTER: AtomicU64 = AtomicU64::new(1);

/// Default bounded timeout for headless LibreOffice document conversion.
pub const DEFAULT_CONVERSION_TIMEOUT: Duration = Duration::from_secs(120);
const POLL_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Debug, Error)]
pub enum ConverterError {
    #[error("LibreOffice (soffice) was not detected on this system. Install LibreOffice to preview/convert legacy DOC, PPT, PPTX, or RTF layouts in-app.")]
    LibreOfficeNotFound,
    #[error("LibreOffice headless conversion failed for '{path}': {reason}")]
    ConversionFailed { path: String, reason: String },
    #[error("LibreOffice headless conversion timed out after {timeout_secs}s for '{path}'.")]
    ConversionTimedOut { path: String, timeout_secs: u64 },
    #[error("Converted PDF output was not produced for '{0}'.")]
    OutputMissing(String),
}

/// RAII guard for a per-conversion unique temporary working directory.
/// Automatically cleans up the temporary PDF and directory when dropped.
pub struct TempConvertedPdf {
    work_dir: PathBuf,
    pub pdf_path: PathBuf,
}

impl Drop for TempConvertedPdf {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.work_dir);
    }
}

fn create_unique_work_dir() -> Result<PathBuf, std::io::Error> {
    let seq = CONVERSION_COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("ai_doc_renamer_lo_{}_{}_{}", pid, nanos, seq));
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Detects an existing LibreOffice (`soffice`) installation on Windows without bundling it.
pub fn find_libreoffice_executable() -> Option<PathBuf> {
    let candidates = [
        PathBuf::from(r"C:\Program Files\LibreOffice\program\soffice.exe"),
        PathBuf::from(r"C:\Program Files (x86)\LibreOffice\program\soffice.exe"),
    ];

    for candidate in candidates {
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    if let Ok(output) = Command::new("where").arg("soffice").output() {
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

/// Executes a conversion `Command` with bounded polling and terminates the child process
/// (waiting for exit) before returning on timeout or error so no orphaned processes remain.
fn run_command_with_timeout(
    mut cmd: Command,
    source_display: &str,
    work_dir: &Path,
    timeout: Duration,
) -> Result<(), ConverterError> {
    cmd.stdout(Stdio::null()).stderr(Stdio::piped());

    let mut child = cmd.spawn().map_err(|e| {
        let _ = std::fs::remove_dir_all(work_dir);
        ConverterError::ConversionFailed {
            path: source_display.to_string(),
            reason: e.to_string(),
        }
    })?;

    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if status.success() {
                    return Ok(());
                }
                let mut stderr_buf = String::new();
                if let Some(mut stderr) = child.stderr.take() {
                    let _ = stderr.read_to_string(&mut stderr_buf);
                }
                let _ = std::fs::remove_dir_all(work_dir);
                return Err(ConverterError::ConversionFailed {
                    path: source_display.to_string(),
                    reason: if stderr_buf.trim().is_empty() {
                        format!("Exit code {:?}", status.code())
                    } else {
                        stderr_buf.trim().to_string()
                    },
                });
            }
            Ok(None) => {
                if start.elapsed() >= timeout {
                    // Terminate hung child and wait for exit BEFORE cleaning up `work_dir`.
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = std::fs::remove_dir_all(work_dir);
                    return Err(ConverterError::ConversionTimedOut {
                        path: source_display.to_string(),
                        timeout_secs: timeout.as_secs(),
                    });
                }
                std::thread::sleep(POLL_INTERVAL);
            }
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = std::fs::remove_dir_all(work_dir);
                return Err(ConverterError::ConversionFailed {
                    path: source_display.to_string(),
                    reason: e.to_string(),
                });
            }
        }
    }
}

/// Converts a document (DOC, PPT, PPTX, RTF) to a PDF inside a unique temporary directory
/// using LibreOffice headless mode with the default 120-second timeout.
/// Never opens the LibreOffice GUI and never modifies the original document.
pub fn convert_to_temp_pdf(source_path: &Path) -> Result<TempConvertedPdf, ConverterError> {
    convert_to_temp_pdf_with_timeout(source_path, DEFAULT_CONVERSION_TIMEOUT)
}

pub fn convert_to_temp_pdf_with_timeout(
    source_path: &Path,
    timeout: Duration,
) -> Result<TempConvertedPdf, ConverterError> {
    let soffice = find_libreoffice_executable().ok_or(ConverterError::LibreOfficeNotFound)?;

    let work_dir = create_unique_work_dir().map_err(|e| ConverterError::ConversionFailed {
        path: source_path.display().to_string(),
        reason: e.to_string(),
    })?;

    let mut cmd = Command::new(&soffice);
    cmd.arg("--headless")
        .arg("--norestore")
        .arg("--invisible")
        .arg("--nodefault")
        .arg("--convert-to")
        .arg("pdf")
        .arg("--outdir")
        .arg(&work_dir)
        .arg(source_path);

    run_command_with_timeout(cmd, &source_path.display().to_string(), &work_dir, timeout)?;

    let stem = source_path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "converted".to_string());
    let output_pdf = work_dir.join(format!("{}.pdf", stem));

    if !output_pdf.is_file() {
        let _ = std::fs::remove_dir_all(&work_dir);
        return Err(ConverterError::OutputMissing(
            source_path.display().to_string(),
        ));
    }

    Ok(TempConvertedPdf {
        work_dir,
        pdf_path: output_pdf,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_distinct_unique_work_dirs_for_concurrent_calls() {
        let d1 = create_unique_work_dir().unwrap();
        let d2 = create_unique_work_dir().unwrap();
        assert_ne!(d1, d2);
        assert!(d1.is_dir());
        assert!(d2.is_dir());
        let _ = std::fs::remove_dir_all(&d1);
        let _ = std::fs::remove_dir_all(&d2);
    }

    #[test]
    fn terminates_hung_process_on_timeout_and_cleans_work_dir() {
        let work_dir = create_unique_work_dir().unwrap();
        let mut cmd = Command::new("cmd");
        cmd.args(["/C", "ping -n 10 127.0.0.1 >nul"]);

        let err = run_command_with_timeout(
            cmd,
            "synthetic_hung.docx",
            &work_dir,
            Duration::from_millis(150),
        )
        .unwrap_err();

        assert!(matches!(err, ConverterError::ConversionTimedOut { .. }));
        assert!(!work_dir.exists());
    }
}
