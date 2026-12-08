# PROJECT_STATUS.md

## Current Phase
**Phase 6.2 — V1 Installer Configuration Finalized (Static & Config-Build Verified)** (Finalized NSIS-only `currentUser` V1 target in `tauri.conf.json`, deferred MSI, documented WebView2 & SQLite preservation policies, created `PHASE6_2_CONFIGURATION_REPORT.md`; `tsc`, `npm run build`, `cargo fmt --check`, and `cargo test --no-run` **PASSED**; installer generation, signing, and runtime install/desktop testing remain **PENDING / BLOCKED** `os error 4551`; awaiting user approval).

## Security-First Environment Policy
- Windows security protections (Windows Defender, Smart App Control, WDAC, AppLocker, Code Integrity, registry/security policies) will **never** be disabled, weakened, bypassed, or modified.
- Because Windows Application Control (`os error 4551`) blocks execution of unsigned locally compiled binaries on this primary PC, runtime-dependent tests remain marked **BLOCKED** or **PENDING** until an approved separate verification environment (e.g., an isolated Windows VM or dedicated CI runner) is used.
- Development continues via static analysis, type-checking, compilation, and test-binary generation checks:
  - Frontend: `npm run build`, `npx tsc --noEmit`
  - Rust: `cargo test --no-run`, `cargo fmt --check` (plus `cargo check` / `cargo clippy` when not blocked by fresh build-script execution), static code inspection, architecture consistency review, and unit-test source review.

## Phase 0 Exit Code 1 Investigation
- **Cause**: The Phase 0 inspection command chained `Get-ChildItem -Force` with missing-tool checks (`node -v 2>$null; ...; tesseract --version 2>$null`). Because `node`, `rustc`, `cargo`, `ollama`, `soffice`, and `tesseract` were not installed, PowerShell raised `CommandNotFoundException` (which `2>$null` does not suppress as a non-zero exit status) and exited with code `1` on the final missing binary (`tesseract`).
- **Verification**: Re-ran a clean `Get-ChildItem -Force` + `Get-Command` check, which exited with code `0` and confirmed the workspace contains only the 7 documentation files and `winget` is available.

## Completed Work
- Investigated and documented Phase 0 exit code 1 root cause.
- Verified WebView2 Runtime (`158.0.4370.45`), Visual Studio Code (`1.148.0` x64), Node.js LTS (`v26.13.1` / `npm 11.20.0`), and Rust (`rustc 1.100.1` / `cargo 1.100.1`).
- Verified x64 MSVC environment (`vcvars64.bat`, `cl.exe` 19.52.37029 x64, `link.exe` 14.52.37025 x64) and Windows SDK (`10.0.26100.0` `rc.exe`).
- Scaffolded Tauri 2 + React 19 + TypeScript 5.7 + Vite 6 project (`package.json`, `tsconfig.json`, `vite.config.ts`, `index.html`, `src-tauri/`, `src-tauri/icons/`).
- Implemented Rust backend foundation (`src-tauri/src/lib.rs`, `src-tauri/src/main.rs`) and SQLite persistence (`src-tauri/src/storage/mod.rs`) with unit test `initializes_default_settings_and_persists_updates`.
- Implemented light-theme, resizable two-panel UI shell (`src/App.tsx`, `src/components/TopToolbar.tsx`, `src/components/DocumentViewerPanel.tsx`, `src/components/FilenamePanel.tsx`, `src/styles/app.css`).
- Verified `npm.cmd run build` (`tsc && vite build`, 36 modules, `dist/` built in 864ms), `npx.cmd tsc --noEmit`, `cargo fmt --check`, and `cargo test --no-run` (`46.99s`) for Phase 2.
- Implemented Phase 2 Rust backend modules:
  - `src-tauri/src/hashing/mod.rs`: Streamed 64 KiB SHA-256 hashing utility (`compute_file_sha256`) + unit test.
  - `src-tauri/src/discovery/mod.rs`: Single, multi-file, and recursive folder discovery (`discover_documents`) filtering supported formats and ignoring Office lock/OS metadata files + unit test.
  - `src-tauri/src/validator/mod.rs`: Windows filename validation (`validate_destination_filename`) with extension preservation, reserved name/invalid char/path length checks, and strict destination collision blocking + unit test.
  - `src-tauri/src/fs_ops/mod.rs`: Native Rust safe rename (`safe_rename_file`) with pre-flight validation, strict collision blocking, locked/permission error mapping, and before/after SHA-256 verification + unit test.
  - `src-tauri/src/queue/mod.rs`: Sequential queue state machine (`ProcessingQueue`) holding active item on rename failure and computing SHA-256 exact duplicate groups (`DuplicateKind::ExactDuplicate` vs `ContentSimilar`) without AI + unit test.
  - `src-tauri/src/lib.rs`: Exposed `load_queue_from_paths`, `get_queue_state`, `validate_destination_filename_cmd`, `approve_and_rename`, and `discard_and_skip`.
- Implemented Phase 2 Frontend dialog & queue integration (`src/types/app.ts`, `src/services/backend.ts`, `src/components/TopToolbar.tsx`, `src/components/DocumentViewerPanel.tsx`, `src/components/FilenamePanel.tsx`, `src/App.tsx`, `src/styles/app.css`).
- Incorporated approved **Duplicate Identification & Comparison** and **No Login / No Account** amendments across all 7 permanent project documentation files.

- Implemented Phase 3 Rust backend modules:
  - `src-tauri/src/converter/mod.rs`: Optional unbundled LibreOffice headless (`soffice`) detector & temp-PDF converter for DOC, PPT, PPTX, RTF (preserving originals).
  - `src-tauri/src/ocr/mod.rs`: Local Tesseract OCR adapter (`eng` initial, extensible to `mal`/`eng+mal`) operating on rendered PNG page images.
  - `src-tauri/src/extractor/sampler.rs` & `src-tauri/src/extractor/mod.rs`: Independent content & structure extraction for PDF, XLS/XLSX, DOCX, PPTX, TXT, CSV, RTF, and DOC/PPT (with multi-region sampling for large documents and scanned-PDF detection).
  - `src-tauri/src/duplicates/mod.rs`: Content-similarity detection (`ContentSimilar` via 3-word shingle Jaccard similarity, strictly distinct from SHA-256 `ExactDuplicate`) + user decision tracking (`KeepFileA`, `KeepFileB`, `KeepBoth`).
  - `src-tauri/src/lib.rs`: Exposed `read_document_for_viewer`, `extract_document_cmd`, `run_ocr_on_pages_cmd`, `find_content_similar_pairs_cmd`, and `record_duplicate_decision`.
- Implemented Phase 3 Frontend viewers and comparison UI:
  - `src/components/viewers/PdfViewer.tsx` (PDF.js + local worker + page/zoom + OCR trigger), `SpreadsheetViewer.tsx` (SheetJS + worksheet tabs), `DocxViewer.tsx` (`docx-preview`), `TextViewer.tsx`, `DocumentRenderer.tsx`.
  - `src/components/DuplicateComparisonView.tsx`: Side-by-side File A / File B comparison reusing `DocumentRenderer` with `Keep File A`, `Keep File B`, `Keep Both` and zero-deletion enforcement.
- Verified Phase 3 `npx.cmd tsc --noEmit`, `npm.cmd run build` (49 modules, `2.66s`), and `cargo fmt --check`.

## Incomplete Work & Current Blocker
- **Runtime & Build-Script Execution Block (Windows Application Control Policy — `os error 4551`)**:
  - Per the Security-First Plan, Windows security protections remain untouched. After adding Phase 3 Rust crates (`zip`, `quick-xml`, `calamine`, `csv`, `lopdf`, `base64`), `cargo test --no-run` was blocked when Cargo attempted to execute recompiled `build_script_build.exe` binaries (`serde_core`, `crossbeam-utils`, `getrandom` — `os error 4551`).
  - Runtime tests (`cargo test`, live viewers, OCR, LibreOffice conversion, comparison UI) remain **BLOCKED / PENDING** an approved separate Windows verification environment.
- Phases 4–6 (not started; awaiting user approval to begin Phase 4).
