# PHASE3_2_REMEDIATION_REPORT.md — Phase 3.2 Final Safety Remediation

**Date**: 2026-11-30  
**Scope**: Remediation of only the two concrete defects identified in `PHASE3_FINAL_REVIEW.md`. Phase 4 was not started.

---

## 1. Defects & Corrections

### A. OCR Cache Identity Validation (`src-tauri/src/lib.rs`)
- **Defect**: `AppState.ocr_cache` was keyed solely by `file_path` (`HashMap<String, String>`), allowing stale OCR text to be returned if a file at that path was modified or replaced during an active queue session.
- **Correction**:
  - Replaced `String` values with `CachedOcrEntry { sha256, size_bytes, modified_nanos, ocr_text }`.
  - Implemented `get_valid_cached_ocr(cache, file_path)`:
    1. Checks `std::fs::metadata(path)`; if missing or inaccessible, removes the entry and returns `None`.
    2. Performs a preliminary fast check on `size_bytes` and `modified_nanos`; if either changed, immediately invalidates/removes the entry without hashing.
    3. Authoritatively verifies `compute_file_sha256(path) == entry.sha256`; returns `Some(ocr_text)` only on exact SHA-256 match, otherwise evicts the stale entry and returns `None`.
  - Implemented `insert_cached_ocr(cache, file_path, ocr_text)` which binds OCR text to the file's current metadata and SHA-256 digest.
  - Updated `extract_document_cmd`, `run_ocr_on_pages_cmd`, and `find_content_similar_pairs_cmd` to use `get_valid_cached_ocr` / `insert_cached_ocr`.
- **Unit Test Added**: `tests::ocr_cache_invalidates_on_in_place_modification_and_replacement` (covers File A / File B isolation, in-place modification invalidation, and deleted-file invalidation).

### B. LibreOffice Process Timeout & Termination (`src-tauri/src/converter/mod.rs`)
- **Defect**: `convert_to_temp_pdf` used `Command::new(&soffice)...output()`, blocking indefinitely on hung `soffice.exe` processes and risking orphaned processes.
- **Correction**:
  - Added `DEFAULT_CONVERSION_TIMEOUT` (`120` seconds), `POLL_INTERVAL` (`100` ms), `ConverterError::ConversionTimedOut`, and `convert_to_temp_pdf_with_timeout`.
  - Implemented `run_command_with_timeout` using `Command::spawn()` + `child.try_wait()` polling.
  - On timeout (or `try_wait` error), explicitly calls `child.kill()` and `child.wait()` **before** removing `work_dir`, ensuring no orphaned `soffice.exe` process remains and file handles are released prior to cleanup.
  - Preserved unique per-conversion RAII `TempConvertedPdf` (`Drop`), non-zero exit/missing-output cleanup, and zero modification of original documents.
- **Unit Test Added**: `converter::tests::terminates_hung_process_on_timeout_and_cleans_work_dir`.

---

## 2. Static Inspection & Regression Checklist
- **OCR cache isolation between File A and File B**: Verified (`ocr_cache` keyed by `file_path` + `DuplicateComparisonView` independent `paneA`/`paneB` states).
- **Cache invalidation on replace / in-place modify / delete**: Verified in `get_valid_cached_ocr`.
- **LibreOffice timeout & process termination before cleanup**: Verified in `run_command_with_timeout` (`child.kill()` -> `child.wait()` -> `remove_dir_all(work_dir)`).
- **Concurrent conversions**: Verified (`create_unique_work_dir` uses PID + timestamp + atomic sequence).
- **Phase 2 rename safety & zero-deletion policy**: Untouched and preserved (`safe_rename_file`, `ProcessingQueue`, `record_duplicate_decision`).

---

## 3. Build & Verification Results (Security-First Plan)
| Check | Stage / Result | Notes |
|---|---|---|
| `npx.cmd tsc --noEmit` | **PASSED** | Zero TypeScript errors |
| `npm.cmd run build` | **PASSED** | 49 modules transformed (`2.49s`) |
| `cargo fmt --check` | **PASSED** | Rust formatting verified (exit code 0) |
| `cargo test --no-run` | **BLOCKED at Build Scripts** | `crossbeam-deque` and `bzip2-sys` `build_script_build` blocked by Windows Application Control (`os error 4551`) |
| Runtime Test Execution | **PENDING / BLOCKED** | Unit tests and live runtime verification remain unexecuted on primary PC (`os error 4551`) |
