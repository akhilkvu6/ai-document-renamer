# PHASE3_COMPLETION_AUDIT.md — Read-Only Phase 3 Completion Audit

**Audit Date**: 2026-11-30  
**Audit Mode**: Strictly read-only source inspection (no application code modified; no Windows security settings altered).  
**Environment Constraint**: Windows Application Control (`os error 4551`) blocks execution of newly compiled Rust `build_script_build.exe` and test binaries on this primary PC. Therefore, **all Rust Phase 3 modules and all runtime UI/IPC flows remain Unverified at runtime**.

---

## Executive Summary

| Audit Area | Code Status | Runtime Status | Key Finding |
|---|---|---|---|
| 1. All 10 Formats (Viewing & Extraction) | **Implemented** (with edge-case risks) | **Unverified** | All 10 formats are routed in both viewer and extractor; LibreOffice temp filename collision risk exists when comparing same-named files. |
| 2. Scanned-PDF OCR Pipeline | **Implemented (Partial Integration)** | **Unverified** | PDF.js renders PNGs (capped at 5 pages) -> `run_tesseract_on_png_pages`; OCR text is not yet merged back into `ExtractedDocument`, and comparison view does not pass `onRunOcr`. |
| 3. Exact (SHA-256) vs Content-Similar Detection | **Implemented (Incomplete Queue Wiring)** | **Unverified** | Backend `ExactDuplicate` vs `ContentSimilar` separation is sound, but `App.tsx` only accumulates *visited* `loadedItems`, so unvisited duplicate partners are missing from `DuplicateComparisonView` and `findContentSimilarPairs`. |
| 4. Keep File A / Keep File B / Keep Both | **Implemented (Strictly Non-Destructive)** | **Unverified** | Zero deletion, overwrite, or rename calls exist in duplicate comparison paths. |
| 5. Phase 2 Sequential Queue & Regression Risks | **Implemented (Preserved)** | **Unverified** | Sequential state machine, strict collision blocking, and SHA-256 rename verification remain intact; `QueueSnapshot` omits full item list needed by comparison. |

---

## 1. Internal Viewing & Extraction Coverage (All 10 Supported Formats)

### 1.1 Format Matrix & Evidence

| Format | In-App Viewer (`src/`) | Content Extractor (`src-tauri/src/`) | Status |
|---|---|---|---|
| **PDF** | `read_document_for_viewer` (`src-tauri/src/lib.rs#L155-L208`) -> `DocumentRenderer` (`src/components/viewers/DocumentRenderer.tsx`) -> `PdfViewer` (`src/components/viewers/PdfViewer.tsx`, `pdfjs-dist` + local `pdf.worker.min.mjs`) | `extract_pdf` (`src-tauri/src/extractor/mod.rs`, `lopdf::Document::load`, all pages iterated) | **Implemented / Unverified at runtime** |
| **XLS / XLSX** | `read_document_for_viewer` -> `DocumentRenderer` -> `SpreadsheetViewer` (`src/components/viewers/SpreadsheetViewer.tsx`, `XLSX.read` + worksheet tabs) | `extract_spreadsheet` (`src-tauri/src/extractor/mod.rs`, `calamine::open_workbook_auto`, all sheet names + headers/rows) | **Implemented / Unverified at runtime** |
| **CSV** | `read_document_for_viewer` -> `DocumentRenderer` -> `SpreadsheetViewer` (`XLSX.read(base64Data, { type: "base64" })`) | `extract_csv` (`src-tauri/src/extractor/mod.rs`, `csv::ReaderBuilder`) | **Implemented / Unverified at runtime** *(Risk: SheetJS `type: "base64"` on raw CSV bytes not yet runtime-tested)* |
| **DOCX** | `read_document_for_viewer` -> `DocumentRenderer` -> `DocxViewer` (`src/components/viewers/DocxViewer.tsx`, `docx-preview` `renderAsync`) | `extract_docx` (`src-tauri/src/extractor/mod.rs`, `zip::ZipArchive` + `quick_xml` on `word/document.xml`) | **Implemented / Unverified at runtime** |
| **TXT** | `read_document_for_viewer` -> `DocumentRenderer` -> `TextViewer` (`src/components/viewers/TextViewer.tsx`, `TextDecoder("utf-8")`) | `extract_txt` (`src-tauri/src/extractor/mod.rs`, chunked sections + `detect_headings_and_toc`) | **Implemented / Unverified at runtime** |
| **PPTX** | `read_document_for_viewer` -> `convert_to_temp_pdf` (`src-tauri/src/converter/mod.rs`) -> `PdfViewer` | `extract_pptx` (`src-tauri/src/extractor/mod.rs`, `zip` + `quick_xml` on `ppt/slides/slide*.xml`) | **Implemented / Unverified at runtime** *(Viewing requires installed LibreOffice; fails clearly if absent)* |
| **RTF** | `read_document_for_viewer` -> `convert_to_temp_pdf` -> `PdfViewer` (with `txt` extracted fallback if LibreOffice absent, `src-tauri/src/lib.rs#L180-L191`) | `extract_rtf` (`src-tauri/src/extractor/mod.rs`, RTF control-word stripper) | **Implemented / Unverified at runtime** |
| **DOC / PPT** | `read_document_for_viewer` -> `convert_to_temp_pdf` -> `PdfViewer` | `extract_via_libreoffice_pdf` (`src-tauri/src/extractor/mod.rs` -> `convert_to_temp_pdf` -> `extract_pdf`) | **Implemented / Unverified at runtime** *(Requires installed LibreOffice; reports `ConverterError::LibreOfficeNotFound` if absent)* |

### 1.2 Large-Document Sampling & Extraction Independence
- **Implemented / Unverified at runtime**: `build_intelligent_sample` and `detect_headings_and_toc` (`src-tauri/src/extractor/sampler.rs`) preserve `TITLE`, `TABLE OF CONTENTS / STRUCTURE`, and `HEADINGS`, and sample across evenly spaced slots (`target_slots = 8.min(sections.len())`) when content exceeds `DEFAULT_SAMPLE_CHAR_BUDGET` (`12_000` chars).
- **Independence**: `DocumentRenderer` (`src/components/viewers/DocumentRenderer.tsx`) calls `read_document_for_viewer`, while `App.tsx` (`src/App.tsx#L109`) independently calls `extractDocumentContent` -> `extract_document_cmd`.

### 1.3 Findings / Gaps in Viewing & Extraction
1. **Temp PDF Filename Collision Risk (`Incomplete / Bug Risk`)**: `convert_to_temp_pdf` (`src-tauri/src/converter/mod.rs`) writes to `temp_dir.join(format!("{}.pdf", stem))`. If two `.doc`/`.ppt`/`.pptx`/`.rtf` files in different folders share the same filename stem and are opened simultaneously in `DuplicateComparisonView`, they can overwrite/delete each other's temp PDF.
2. **Rust Build Blocked (`Unverified`)**: Adding `zip`, `quick-xml`, `calamine`, `csv`, `lopdf`, and `base64` triggered `build_script_build` execution for `serde_core`, `crossbeam-utils`, and `getrandom`, which failed with `os error 4551`.

---

## 2. Scanned-PDF OCR Pipeline

### 2.1 End-to-End Flow Evidence
1. **Detection**: `extract_pdf` (`src-tauri/src/extractor/mod.rs`) computes `avg_chars_per_page = char_count / page_count` and sets `needs_ocr = page_count > 0 && avg_chars_per_page < 25`.
2. **Page Rendering & PNG Generation**: `PdfViewer` (`src/components/viewers/PdfViewer.tsx`, `handleTriggerOcr`) renders up to `pagesToOcr = Math.min(pdfDoc.numPages, 5)` pages onto an offscreen `<canvas>` at `scale: 2.0`, exports `offscreen.toDataURL("image/png")`, strips the data-URL prefix, and passes `pngPages` to `onRunOcr`.
3. **IPC & Local Tesseract Execution**: `App.tsx#L184-L198` (`handleRunOcr`) invokes `runOcrOnPages` -> `run_ocr_on_pages_cmd` (`src-tauri/src/lib.rs#L218-L225`) -> `run_tesseract_on_png_pages` (`src-tauri/src/ocr/mod.rs`), which detects `tesseract.exe`, sanitizes `language` via `normalize_ocr_language` (supporting `eng`, `mal`, `eng+mal`), writes temporary `page_N.png` files, runs `tesseract <img_path> stdout -l <lang>`, removes temp PNGs, and returns combined `[OCR Page N]` text.

### 2.2 Findings / Gaps in OCR Pipeline
1. **Manual Trigger & 5-Page Cap (`Incomplete`)**: OCR is triggered manually via `"Run Local OCR"` and capped at 5 pages (`Math.min(pdfDoc.numPages, 5)`).
2. **OCR Output Not Merged into `ExtractedDocument` (`Incomplete`)**: `handleRunOcr` (`src/App.tsx#L189`) sets `ocrText` state for UI badge display, but does not update `extracted.normalizedFullText`, `extracted.sampledText`, or `extracted.ocrApplied` (needed before Phase 4 AI analysis).
3. **Comparison View Missing OCR Hook (`Incomplete`)**: `DuplicateComparisonView.tsx` renders `DocumentRenderer` without passing `needsOcr` / `onRunOcr`.

---

## 3. SHA-256 Exact Duplicate vs Content-Similar Detection

### 3.1 Evidence
- **Exact Duplicates**: `ProcessingQueue::load_from_paths` (`src-tauri/src/queue/mod.rs`) computes `compute_file_sha256` (`src-tauri/src/hashing/mod.rs`) for every discovered file with zero AI dependency, grouping identical digests into `ExactDuplicateGroup` with `DuplicateKind::ExactDuplicate`.
- **Content-Similar Documents**: `detect_content_similar_pairs` (`src-tauri/src/duplicates/mod.rs`) builds 3-word shingles (`build_shingles`) and computes `jaccard_similarity` against `SIMILARITY_THRESHOLD = 0.45`, tagging matches as `DuplicateKind::ContentSimilar` and explicitly skipping pairs with equal SHA-256 hashes (`if a == b { continue; }`).

### 3.2 Critical Integration Gap Found
- **`loadedItems` Only Tracks Visited Items (`Incomplete / Regression Risk`)**:
  - `QueueSnapshot` (`src-tauri/src/queue/mod.rs`) only sends `currentItem: Option<QueueItem>` to the frontend, not the full `items` list.
  - In `src/App.tsx#L53`, `src/App.tsx#L96-L102`, and `src/App.tsx#L232-L255`, `loadedItems` only appends items as they become `queue.currentItem`.
  - Consequently, if the user clicks `"Compare Duplicates"` before stepping through the entire queue, `itemsByIndex` in `DuplicateComparisonView` will be missing unvisited duplicate partners, and `handleOpenComparison` (`findContentSimilarPairs`) will only evaluate already-visited items.

---

## 4. Non-Destructive Decisions (`Keep File A`, `Keep File B`, `Keep Both`)

### 4.1 Evidence
- **Frontend (`src/components/DuplicateComparisonView.tsx`)**: `choose(decision)` only updates local React state `localDecisions` and calls `onRecordDecision(active.pairId, decision)`. No delete, unlink, overwrite, or rename calls exist.
- **IPC & Backend (`src-tauri/src/lib.rs#L254-L265`, `src-tauri/src/duplicates/mod.rs`)**: `record_duplicate_decision` only inserts `DuplicateDecision` (`KeepFileA`, `KeepFileB`, `KeepBoth`) into `AppState.duplicate_decisions` (`Mutex<HashMap<String, DuplicateDecision>>`).
- **Status**: **Implemented (Strictly Non-Destructive) / Unverified at runtime**.

---

## 5. Phase 2 Sequential Queue Integrity & Regression Risks

### 5.1 Evidence
- **Sequential State Machine (`src-tauri/src/queue/mod.rs`)**: `ProcessingQueue::approve_and_rename` calls `safe_rename_file` (`src-tauri/src/fs_ops/mod.rs`) and only calls `self.advance()` on `Ok(...)`. Any validation error, strict destination collision (`ValidationResult.is_collision`), lock error (`ERROR_SHARING_VIOLATION`/`ERROR_LOCK_VIOLATION`), or SHA-256 mismatch returns `Err(...)`, leaving `current_index` unchanged in `QueuePhase::ReadyForDecision`.
- **SHA-256 Verification (`src-tauri/src/fs_ops/mod.rs`)**: Computes `sha256_before`, executes `std::fs::rename`, computes `sha256_after`, and verifies `sha256_before == sha256_after`.
- **Frontend Wiring (`src/App.tsx#L200-L230`)**: `handleApproveAndRename` and `handleDiscardAndSkip` only update `queue` from the backend response; no automatic bulk renaming or auto-advance exists.
- **Regression Risks Identified**:
  1. The `QueueSnapshot` / `loadedItems` gap noted in Section 3.2 affects duplicate comparison completeness, though it does **not** compromise sequential rename safety.
  2. `App.tsx#L122` (`useEffect(..., [queue.currentItem])`) re-runs extraction whenever `queue.currentItem` object identity changes; currently safe because `queue` only updates on load, rename, or skip.

---

## 6. Remediation Status (Updated 2026-11-30 — Phase 3.1)
All three recommended remediations have been implemented in code (see `PHASE3_1_REMEDIATION_REPORT.md`); runtime verification remains pending due to Windows Application Control (`os error 4551`):
1. `QueueSnapshot.items` now exposes all queue items (visited and unvisited) to `DuplicateComparisonView` and `find_content_similar_pairs_cmd`.
2. `convert_to_temp_pdf` now uses a unique per-conversion RAII directory (`TempConvertedPdf`).
3. `run_ocr_on_pages_cmd` now merges OCR text into `ExtractedDocument` (`merge_ocr_into_extracted`), caches per-file-path in `AppState.ocr_cache`, and exposes independent File A / File B OCR controls in `DuplicateComparisonView`.
