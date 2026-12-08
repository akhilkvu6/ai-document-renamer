# PHASE5_TEST_PLAN.md — Comprehensive QA & Reliability Test Plan

**Target Hardware Baseline**: Intel Core i5-11300H (4C/8T), 8 GB RAM, NVIDIA RTX 3050 Laptop GPU (4 GB VRAM).  
**Test Data Policy**: 100% synthetic disposable fixtures only (`std::env::temp_dir()`); zero personal device files used; strict zero-deletion policy.  
**Security Policy**: Windows security protections on the primary PC remain intact; runtime execution is performed in an approved isolated Windows verification environment.

---

## Test Categories (A–J)

### A. File Discovery & Sequential Queue (`discovery/mod.rs`, `queue/mod.rs`)
- **A1**: Single file, multi-file, and recursive nested folder selection.
- **A2**: Supported extensions (`pdf`, `xls`, `xlsx`, `doc`, `docx`, `ppt`, `pptx`, `txt`, `csv`, `rtf` case-insensitive) vs unsupported/temp lock files (`~$*`, `Thumbs.db`, `.exe`).
- **A3**: Sequential queue invariant: advancing only on explicit `approve_and_rename` (succeeding) or `discard_and_skip`; holding active document on rename error; no automatic bulk renaming.

### B. Document Rendering & Content Extraction (`viewers/`, `extractor/mod.rs`, `converter/mod.rs`)
- **B1**: In-app rendering for all 10 formats (PDF.js, SheetJS, `docx-preview`, TextViewer, LibreOffice headless temp-PDF for DOC/PPT/PPTX/RTF).
- **B2**: Independent content extraction for all 10 formats (`extract_document_content`).
- **B3**: Large-document multi-region sampling (`build_intelligent_sample`, `detect_headings_and_toc`) and spreadsheet worksheet/header/cell extraction.

### C. OCR & Scanned PDFs (`ocr/mod.rs`, `PdfViewer.tsx`, `lib.rs`)
- **C1**: Scanned PDF detection (`needs_ocr = true` when `< 25` chars/page).
- **C2**: Offscreen PNG rendering -> local Tesseract (`eng`, extensible to `mal` / `eng+mal`) -> `merge_ocr_into_extracted` without duplication.
- **C3**: OCR cache invalidation on in-place modification, replacement, and deletion (`get_valid_cached_ocr` with SHA-256).
- **C4**: Missing Tesseract / missing language data error reporting.

### D. Exact & Content-Similar Duplicate Detection (`hashing/mod.rs`, `duplicates/mod.rs`, `queue/mod.rs`)
- **D1**: Exact duplicates (SHA-256) across different filenames, folders, and extensions, with Ollama offline.
- **D2**: Content-similar documents (`ContentSimilar` via 3-word shingle Jaccard similarity) including different revisions and OCR-derived similarity, strictly distinct from `ExactDuplicate`.
- **D3**: Full-queue participation (`QueueSnapshot.items`) including unvisited items without altering `current_index`.

### E. Filename Pattern Engine (`pattern_engine/mod.rs`)
- **E1**: All 8 tokens (`{title}`, `{subject}`, `{course_code}`, `{module}`, `{part}`, `{date}`, `{doc_type}`, `{institution}`) and default `{course_code} {module} {part} {title}`.
- **E2**: Missing tokens omitted cleanly, no underscores, redundant adjacent words collapsed, original extension preserved, works without Ollama.

### F. Local Ollama Integration (`ai_client/mod.rs`)
- **F1**: Strict localhost-only URL validation (`http://127.0.0.1`, `http://localhost`, `.redirects(0)`), rejecting suffixes, credentials, queries, fragments, HTTPS, external IPs, IPv6, and cloud URLs.
- **F2**: Structured JSON parsing, confidence (`high`/`medium`/`low`), `uncertainty_notes`, malformed JSON handling, timeout, missing model, and Ollama offline fallback.
- **F3**: Model benchmark protocol (`qwen2.5:1.5b` vs `qwen2.5:3b` Q4_K_M) in isolated runtime environment after model download approval.

### G. Duplicate Recommendations (`ai_client/mod.rs`, `DuplicateComparisonView.tsx`)
- **G1**: Side-by-side File A / File B viewers with isolated per-pane OCR and advisory-only AI recommendation.
- **G2**: Exact SHA-256 duplicates never receive content-quality superiority claims.
- **G3**: `Keep File A`, `Keep File B`, and `Keep Both` remain strictly non-destructive.

### H. Safe Filesystem Operations (`validator/mod.rs`, `fs_ops/mod.rs`)
- **H1**: Before/after SHA-256 verification (`sha256_before == sha256_after`).
- **H2**: Strict collision blocking (no overwrite, no auto-suffix), Windows invalid chars, reserved device names, trailing dots/spaces, long paths (`>= 260`), locked files (`ERROR_SHARING_VIOLATION`), permission errors, missing source files.

### I. UI & Error Handling (`App.tsx`, `TopToolbar.tsx`, `FilenamePanel.tsx`, `SettingsModal.tsx`)
- **I1**: Direct launch without login/account/activation; resizable two-panel layout; exactly three editable filename choices; Custom never overwritten.

### J. Performance & Resource Usage
- **J1**: Measure processing time, peak RAM/VRAM, CPU, UI responsiveness, and temp directory cleanup across small/large TXT, multi-page PDF, scanned PDF, multi-sheet XLSX, large folders, and concurrent conversions on the 8 GB RAM / 4 GB VRAM baseline.

---

## Approved Isolated Windows Verification Procedure (For Runtime Execution)
1. Provision an isolated Windows 11 VM or dedicated CI runner (separate from the primary PC; primary PC security policies remain untouched).
2. Install Node.js LTS, Rust (`x86_64-pc-windows-msvc`), WebView2, Tesseract OCR (`eng` + `mal`), LibreOffice, and Ollama (with `qwen2.5:1.5b` and `qwen2.5:3b` upon approval).
3. Run `npx tsc --noEmit`, `npm run build`, `cargo test --no-fail-fast`, and `tauri dev` against synthetic disposable fixtures in `%TEMP%`.
4. Execute `TC-01` through `TC-32` and the Section J performance suite, recording timings and Task Manager / `ollama ps` metrics in `PHASE5_TEST_RESULTS.md`.
