# PHASE3_1_REMEDIATION_REPORT.md — Phase 3.1 Targeted Remediation

**Date**: 2026-11-30  
**Scope**: Remediation of the three approved gaps from `PHASE3_COMPLETION_AUDIT.md` only. Phase 4 was not started.

---

## 1. Defects & Corrections

### Defect 1 — Temporary PDF Conversion Collisions (`src-tauri/src/converter/mod.rs`)
- **Before**: `convert_to_temp_pdf` wrote all converted PDFs into a single shared directory (`%TEMP%/ai_doc_renamer_lo_cache/<stem>.pdf`). Concurrent conversions of two files with the same filename stem (e.g., File A and File B in side-by-side comparison) could overwrite or delete each other's output.
- **After**: `convert_to_temp_pdf` now creates a unique per-conversion working directory via `create_unique_work_dir()` (`ai_doc_renamer_lo_<pid>_<nanos>_<atomic_seq>`) and returns an RAII guard `TempConvertedPdf` whose `Drop` implementation removes `work_dir` automatically on scope exit. On `Command::output` failure, non-zero exit status, or missing output PDF, `work_dir` is explicitly cleaned up before returning `Err`.
- **Unit Test Added**: `converter::tests::generates_distinct_unique_work_dirs_for_concurrent_calls`.

### Defect 2 — Incomplete OCR Integration (`ocr/mod.rs`, `extractor/mod.rs`, `lib.rs`, `App.tsx`, `DuplicateComparisonView.tsx`)
- **Before**:
  - `run_ocr_on_pages_cmd` returned raw OCR text to React state (`ocrText`), never updating `ExtractedDocument` or content-similarity inputs.
  - `ocr/mod.rs` used a shared temp directory (`ai_doc_renamer_ocr_tmp`) and did not distinguish missing language packs from generic execution errors.
  - `DuplicateComparisonView.tsx` did not expose OCR execution for File A or File B.
- **After**:
  - `ocr::run_tesseract_on_png_pages` now uses an isolated per-run RAII `TempOcrDir` (`ai_doc_renamer_ocr_<pid>_<nanos>_<atomic_seq>`) and surfaces `OcrError::MissingLanguageData` when Tesseract reports missing `.traineddata` (e.g., `eng` or `mal`).
  - `extractor::merge_ocr_into_extracted` preserves existing extracted document text, strips any prior `--- LOCAL TESSERACT OCR ---` block to prevent duplication on re-runs, re-computes `headings`, `toc_lines`, `full_text_char_count`, and `sampled_text`, and sets `ocr_applied = true`, `needs_ocr = false`.
  - `AppState.ocr_cache` (`Mutex<HashMap<String, String>>` keyed by exact `file_path`) stores OCR text per file path so File A and File B OCR results cannot leak into one another. Both `extract_document_cmd` and `find_content_similar_pairs_cmd` merge cached OCR text for each file.
  - `DuplicateComparisonView.tsx` maintains independent `paneA` and `paneB` (`PaneOcrState`) keyed by `pathA` and `pathB`, enabling `"Run Local OCR"` in both File A and File B `PdfViewer`s without cross-contamination. Failed OCR displays an explicit error banner and never marks `ocrApplied`.
- **Unit Test Added**: `extractor::tests::merges_ocr_text_without_duplication_and_preserves_existing_text`.

### Defect 3 — Duplicate Queue Wiring (`queue/mod.rs`, `lib.rs`, `types/app.ts`, `App.tsx`)
- **Before**: `QueueSnapshot` exposed only `currentItem`. `App.tsx` accumulated `loadedItems` only as the user visited items, causing unvisited duplicate partners to be missing from `DuplicateComparisonView` and `findContentSimilarPairs`.
- **After**:
  - `QueueSnapshot` now includes `items: Vec<QueueItem>`, populated by `ProcessingQueue::snapshot()`.
  - `find_content_similar_pairs_cmd` reads all items directly from `state.queue.snapshot().items` (visited and unvisited) without modifying `current_index` or `phase`.
  - `App.tsx` builds `itemsByIndex` directly from `queue.items` and refreshes `similarPairs` on queue load and comparison open. Sequential `approveAndRename` / `discardAndSkip` and Phase 2 strict collision blocking + SHA-256 verification remain untouched.

---

## 2. Exact Files & Functions Modified
- `src-tauri/src/converter/mod.rs`: `TempConvertedPdf` (`Drop`), `create_unique_work_dir`, `convert_to_temp_pdf`, `generates_distinct_unique_work_dirs_for_concurrent_calls`.
- `src-tauri/src/ocr/mod.rs`: `OcrError::MissingLanguageData`, `TempOcrDir` (`Drop`), `create_unique_ocr_dir`, `run_tesseract_on_png_pages`.
- `src-tauri/src/extractor/mod.rs`: `extract_via_libreoffice_pdf`, `merge_ocr_into_extracted`, `merges_ocr_text_without_duplication_and_preserves_existing_text`.
- `src-tauri/src/queue/mod.rs`: `QueueSnapshot.items`, `ProcessingQueue::snapshot`.
- `src-tauri/src/lib.rs`: `AppState.ocr_cache`, `load_queue_from_paths`, `read_document_for_viewer`, `extract_document_cmd`, `run_ocr_on_pages_cmd`, `find_content_similar_pairs_cmd`.
- `src/types/app.ts`: `QueueSnapshot.items`.
- `src/services/backend.ts`: `runOcrOnPages`, `findContentSimilarPairs`.
- `src/components/DocumentViewerPanel.tsx`: `DocumentViewerPanel` (`extracted.ocrApplied` badge).
- `src/components/DuplicateComparisonView.tsx`: `DuplicateComparisonView`, `handlePaneOcr`, independent `paneA` / `paneB` OCR state.
- `src/App.tsx`: `refreshContentSimilarPairs`, `handleSelection`, `handleRunOcr`, `handleOpenComparison`, `itemsByIndex`.

---

## 3. Static & Build Test Results (Security-First Plan)
| Check | Stage / Result | Notes |
|---|---|---|
| `npx.cmd tsc --noEmit` | **PASSED** | Zero TypeScript errors across all modified frontend files |
| `npm.cmd run build` | **PASSED** | 49 modules transformed including local `pdf.worker.min.mjs` (`2.85s`) |
| `cargo fmt --check` | **PASSED** | Rust formatting verified (exit code 0) |
| `cargo test --no-run` | **BLOCKED at Build Scripts** | `encoding_rs` `build_script_build` blocked by Windows Application Control (`os error 4551`) |
| Runtime Execution | **PENDING / BLOCKED** | All Rust unit tests and live UI/OCR/LibreOffice/comparison flows remain unexecuted on primary PC (`os error 4551`) |

---

## 4. Remaining Limitations & Runtime Verification Status
1. **5-Page OCR Cap in `PdfViewer.tsx`**: `handleTriggerOcr` still renders up to 5 pages per manual OCR trigger (`Math.min(pdfDoc.numPages, 5)`) to keep memory bounded on the 8 GB RAM target.
2. **Runtime Verification Status**: **PENDING** — Requires an approved separate Windows runtime environment (with no weakening of primary PC security) to execute `cargo test` and verify live LibreOffice conversion, Tesseract OCR, and full-queue duplicate comparison.
