# PHASE3_FINAL_REVIEW.md — Final Read-Only Edge-Case Review

**Review Date**: 2026-11-30  
**Mode**: Strictly read-only source inspection (no code modified; awaiting user approval to fix the two concrete defects identified below).  
**Runtime Status**: Unverified at runtime on primary PC due to Windows Application Control (`os error 4551`).

---

## Summary Table

| Review Item | Result | Status |
|---|---|---|
| 1. OCR Cache Invalidation | **Concrete Defect Found** | Keyed only by `file_path`; does not validate file SHA-256, size, or `mtime`. |
| 2. LibreOffice Temp Dir Cleanup & Timeout | **Partial Pass / Concrete Defect Found** | Temp directory RAII cleanup is sound, but `Command::output()` has **no timeout** and no `kill()` for hung `soffice.exe` processes. |
| 3. `QueueSnapshot` Consistency | **Pass (Static Inspection)** | All selected files represented; `find_content_similar_pairs_cmd` is read-only on `queue.snapshot().items` and cannot alter `current_index`, `phase`, or ordering. |
| 4. `Keep File A` / `Keep File B` / `Keep Both` | **Pass (Static Inspection)** | Strictly non-destructive (`AppState.duplicate_decisions` map insert only; zero delete/overwrite/rename calls). |
| 5. Comparison Pane OCR Isolation | **Pass (Static Inspection)** | Separate `paneA` / `paneB` state in `DuplicateComparisonView.tsx` and `file_path`-keyed backend cache prevent cross-pane leakage. |

---

## Detailed Findings & Exact Source Locations

### 1. OCR Cache Invalidation — **CONCRETE DEFECT**
- **Source Locations**:
  - `src-tauri/src/lib.rs#L31`: `pub ocr_cache: Mutex<HashMap<String, String>>`
  - `src-tauri/src/lib.rs#L222-L226` (`extract_document_cmd`)
  - `src-tauri/src/lib.rs#L249-L251` (`run_ocr_on_pages_cmd`)
  - `src-tauri/src/lib.rs#L281-L283` (`find_content_similar_pairs_cmd`)
- **Finding**: `ocr_cache` is keyed solely by `file_path` (`String`). While `load_queue_from_paths` (`lib.rs#L103-L105`) clears `ocr_cache` when a new queue is loaded, there is no file-identity check (SHA-256 digest or `(modified_time, size_bytes)`) on cache lookup. If a source PDF at `file_path` is modified or replaced on disk during an active queue session, `extract_document_cmd` and `find_content_similar_pairs_cmd` will reuse stale OCR text.
- **Recommended Fix (Awaiting Approval)**: Key or validate `ocr_cache` entries using `(sha256_or_mtime_and_size, ocr_text)` and invalidate/evict on mismatch.

### 2. LibreOffice Temporary Directory Cleanup & Process Termination — **PARTIAL PASS / CONCRETE DEFECT**
- **Cleanup & Premature Deletion Check (PASS)**:
  - `src-tauri/src/converter/mod.rs#L20-L28`: `TempConvertedPdf` implements `Drop` to call `std::fs::remove_dir_all(&self.work_dir)`.
  - `src-tauri/src/converter/mod.rs#L98, #L108, #L126`: Explicit `remove_dir_all(&work_dir)` on spawn failure, non-zero exit status, and missing output PDF.
  - `src-tauri/src/lib.rs#L172-L180` and `src-tauri/src/extractor/mod.rs#L561-L565`: Both callers finish reading `&converted.pdf_path` before `converted` goes out of scope, preventing premature directory deletion.
- **Process Timeout & Orphaned Process Check (CONCRETE DEFECT)**:
  - `src-tauri/src/converter/mod.rs#L83-L93` (`convert_to_temp_pdf`): Uses `Command::new(&soffice)...output()`, which blocks **indefinitely** with **no timeout**. If headless `soffice.exe` hangs on a corrupt/password-protected `.doc`/`.ppt`/`.pptx`/`.rtf` file, the worker thread hangs indefinitely and can leave an orphaned `soffice.exe` process.
- **Recommended Fix (Awaiting Approval)**: Spawn child process (`Command::spawn()`), poll/wait with a bounded timeout (e.g., 30–45s), call `child.kill()` + `child.wait()` on timeout, and clean up `work_dir` before returning `ConverterError::ConversionFailed`.

### 3. `QueueSnapshot` Consistency — **PASS (Static Inspection)**
- **Source Locations**:
  - `src-tauri/src/queue/mod.rs#L54-L64` (`QueueSnapshot.items`)
  - `src-tauri/src/queue/mod.rs#L210-L223` (`ProcessingQueue::snapshot`)
  - `src-tauri/src/lib.rs#L260-L297` (`find_content_similar_pairs_cmd`)
  - `src/App.tsx#L257-L263` (`itemsByIndex`)
- **Finding**: `QueueSnapshot.items` clones all discovered items in deterministic order. `find_content_similar_pairs_cmd` reads `queue.snapshot().items` and drops the queue lock immediately; it cannot modify `current_index`, `phase`, or item ordering.

### 4. Non-Destructive Duplicate Decisions — **PASS (Static Inspection)**
- **Source Locations**:
  - `src/components/DuplicateComparisonView.tsx` (`choose` -> `onRecordDecision`)
  - `src-tauri/src/lib.rs#L302-L313` (`record_duplicate_decision`)
- **Finding**: Recording `KeepFileA`, `KeepFileB`, or `KeepBoth` only updates `AppState.duplicate_decisions` (`HashMap`). No filesystem delete, overwrite, or rename calls exist in any duplicate comparison path.

### 5. Comparison Pane OCR Isolation — **PASS (Static Inspection)**
- **Source Locations**:
  - `src/components/DuplicateComparisonView.tsx` (`paneA`, `paneB`, `useEffect` on `pathA` / `pathB`, `handlePaneOcr`)
  - `src-tauri/src/lib.rs#L236-L255` (`run_ocr_on_pages_cmd`)
- **Finding**: Each comparison pane maintains independent `PaneOcrState` reset when `pathA` or `pathB` changes, and backend `ocr_cache` is keyed by `file_path`. File A OCR data cannot leak into File B.

---

## Verification Status & Remediation Update (Phase 3.2 — 2026-11-30)
- **Remediation Implemented**: Both defects above have been fixed in code (see `PHASE3_2_REMEDIATION_REPORT.md`):
  1. `AppState.ocr_cache` in `src-tauri/src/lib.rs` now uses `CachedOcrEntry` with preliminary `(size_bytes, modified_nanos)` check and authoritative `compute_file_sha256` validation.
  2. `convert_to_temp_pdf` in `src-tauri/src/converter/mod.rs` now uses `run_command_with_timeout` (120s default timeout, 100ms polling, `child.kill()` + `child.wait()` before `work_dir` cleanup).
- **Static Checks**: `npx.cmd tsc --noEmit`, `npm.cmd run build` (`2.49s`), and `cargo fmt --check` **PASSED**.
- **Rust Build / Runtime Execution**: **BLOCKED / PENDING** on primary PC due to Windows Application Control (`os error 4551` on `build_script_build` and test binaries).
