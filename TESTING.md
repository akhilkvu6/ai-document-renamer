# TESTING.md — Test Strategy & Test Matrix

## 1. Security-First Testing & Verification Strategy

Under the **Security-First Approach**, Windows security protections on the primary PC are never disabled, weakened, or bypassed. Every verification result must explicitly distinguish between:
1. **Compiled successfully**
2. **Test binary generated**
3. **Test executed successfully**
4. **Runtime functionality verified**

### Available Checks on Primary PC
- **Frontend**: `npm run build`, `npx tsc --noEmit`
- **Rust**: `cargo test --no-run`, `cargo fmt --check` (and `cargo check` / `cargo clippy --all-targets` where build scripts are permitted)
- **Static & Design Review**: Static code inspection, dependency/configuration review, type checking, architecture consistency review, and unit-test source review.

### Runtime-Dependent Tests
- Runtime execution of compiled test binaries and the Tauri desktop executable remains **BLOCKED** or **PENDING** on this machine due to Windows Application Control (`os error 4551`).
- When full runtime execution is required, it will be performed in an approved separate development environment (e.g., an isolated Windows VM or dedicated CI runner) without weakening the primary PC's security.

1. **Unit Tests (Rust & TypeScript)**:
   - Filename validation rules (Windows invalid chars, reserved names, trailing dots/spaces, path length).
   - Pattern-based naming engine token substitution and sanitization.
   - AI JSON schema parsing and malformed-response handling.
   - Large-document sampling/chunking logic.
   - Sequential queue state machine transitions (ensuring no auto-advance).
2. **Integration Tests (Rust Backend)**:
   - File discovery (single, multi, recursive folder, ignoring temp/lock files).
   - Document content extraction across PDF, XLSX/XLS, DOCX, PPTX, TXT, CSV, RTF.
   - OCR extraction on scanned/image-only PDFs.
   - Safe Windows filesystem rename (collision detection, locked file error, permission error, Unicode filenames, content hash preservation).
   - Ollama client behavior against mock HTTP server (success, timeout, connection refused, missing model, malformed JSON).
3. **End-to-End UI & Manual Verification**:
   - Two-panel layout, resizing, viewer navigation (pages, sheets, slides).
   - Sequential workflow across multi-file queue (approve, edit, discard/skip).
   - SHA-256 content verification before and after rename.

---

## 2. Required Test Cases

| ID | Category | Test Case | Expected Result | Status |
|---|---|---|---|---|
| TC-01 | Extraction | PDF text extraction | Extracts multi-page text, headings, and metadata accurately | Pending |
| TC-02 | OCR | Scanned PDF OCR | Detects missing text layer, runs OCR, extracts readable text | Pending |
| TC-03 | Extraction/UI | Excel workbook reading (XLS/XLSX) | Renders spreadsheet grid; extracts sheet names, headers, key cells | Pending |
| TC-04 | Extraction/UI | Multiple Excel worksheets | Worksheet tabs switch cleanly; extraction covers all/relevant sheets | Pending |
| TC-05 | Extraction/UI | Word document (DOCX/DOC) | Renders layout in-app; extracts headings, body text, properties | Pending |
| TC-06 | Extraction/UI | PowerPoint document (PPTX/PPT) | Renders slides with navigation; extracts slide titles and text | Pending |
| TC-07 | Extraction/UI | TXT and CSV processing | Renders cleanly; CSV displays as grid; extracts content properly | Pending |
| TC-08 | Extraction | RTF document processing | Renders formatted preview and extracts readable text | Pending |
| TC-09 | Scale | Large documents (100+ pages / large sheets) | UI stays responsive; sampling extracts representative content without OOM | Pending |
| TC-10 | Discovery | Large folders & recursive selection | Discovers all nested supported files cleanly with accurate queue count | Pending |
| TC-11 | Filesystem | Unicode filenames | Properly displays, validates, and renames non-ASCII/Unicode filenames | Pending |
| TC-12 | Safety | Duplicate destination filenames | Blocks rename, warns user clearly, does not overwrite | Pending |
| TC-13 | Safety | Invalid Windows filenames | Rejects or sanitizes `< > : " / \ | ? *`, reserved names, trailing dots | Pending |
| TC-14 | Safety | Locked documents (open in Word/Excel) | Detects lock/sharing violation, reports error clearly, keeps queue on current doc | Pending |
| TC-15 | AI Resilience | Missing local AI runtime (Ollama off) | Reports clear status; Pattern & Custom options remain usable | Pending |
| TC-16 | AI Resilience | AI model unavailable | Reports missing model clearly; allows retry or Pattern/Custom rename | Pending |
| TC-17 | AI Resilience | AI malformed responses | Handles non-JSON/invalid schema gracefully without crashing | Pending |
| TC-18 | Resilience | Failed document extraction | Reports extraction failure clearly; allows Custom rename or Skip | Pending |
| TC-19 | Workflow | User discards suggestions / skips | File is untouched on disk; queue advances to next document | Pending |
| TC-20 | Workflow | User manually edits filename (Custom or edited option) | Exact user-approved filename (with valid extension) is used; Custom never overwritten | Pending |
| TC-21 | Workflow | Successful individual rename & queue advance | File renamed on disk; queue advances to next document only after approval | Pending |
| TC-22 | Integrity | Preserve original file contents | SHA-256 hash of file before and after rename is identical; file opens cleanly | Pending |
| TC-23 | Duplicates | Identical files with different filenames | SHA-256 detects exact duplicate; indicates identical content; no auto-delete | Pending |
| TC-24 | Duplicates | Identical files in different folders | Recursive discovery + SHA-256 detects exact duplicate across subfolders | Pending |
| TC-25 | Duplicates | Identical content with different extensions | SHA-256 detects byte-identical files regardless of extension | Pending |
| TC-26 | Duplicates | Different PDFs containing same text | Content-similarity detector flags pair as `ContentSimilar` (not `ExactDuplicate`) | Pending |
| TC-27 | Duplicates | Scanned vs searchable versions of same doc | OCR + extraction identifies `ContentSimilar`; AI advises on quality/readability | Pending |
| TC-28 | Duplicates | Similar documents with meaningful differences | Flagged as `ContentSimilar`; side-by-side viewer renders both; AI explains differences | Pending |
| TC-29 | Duplicates | Different revisions of same document | Flagged as `ContentSimilar` (not exact duplicate); user reviews differences side-by-side | Pending |
| TC-30 | Duplicates | AI unavailable during exact duplicate detection | SHA-256 exact duplicate detection succeeds reliably without AI runtime | Pending |
| TC-31 | Duplicates | User selects Keep A, Keep B, and Keep Both | Queue records decision accurately; zero automatic deletion or overwrite occurs | Pending |
| TC-32 | Privacy/Offline | First launch & offline operation | App opens directly to main two-panel UI without login/account/activation; works offline | Pending |

---

## 3. Test Results & Outstanding Issues

### Phase 6.2 V1 Installer Configuration Verification (2026-11-30)
- **Checks**: `npx.cmd tsc --noEmit` (**PASSED**), `npm.cmd run build` (**PASSED**, `4.87s`), `cargo fmt --check` (**PASSED**), `cargo test --no-run` (**PASSED**, `22.65s`, validates updated `tauri.conf.json` `targets: ["nsis"]`). Installer generation & runtime install/uninstall tests remain **BLOCKED / PENDING** (`os error 4551`).

### Phase 6 Packaging & Release Verification (2026-11-30 — Security-First Plan)
- **Frontend & Test-Profile Checks**: `npx.cmd tsc --noEmit` (**PASSED**), `npm.cmd run build` (**PASSED**, `3.34s`), `cargo fmt --check` (**PASSED**), `cargo test --no-run` (**PASSED**, `19.01s`).
- **Release Compilation (`cargo build --release`)**: **BLOCKED** at release-profile `serde_core` `build_script_build` (`os error 4551`).
- **Installer Generation (`tauri build` NSIS/MSI), Signing, Installation & Runtime**: **BLOCKED / PENDING** (`cli.win32-x64-msvc.node` blocked by Application Control; deferred to isolated Windows environment).
- **Phase 6 Artifacts**: `PHASE6_PACKAGING_PLAN.md`, `PHASE6_TEST_RESULTS.md`, `PHASE6_SECURITY_REVIEW.md`, `PHASE6_RELEASE_REPORT.md`.

### Phase 5.1 Remediation Verification (`DEF-01`, 2026-11-30)
- **Checks**: `npx.cmd tsc --noEmit` (**PASSED**), `npm.cmd run build` (**PASSED**, `3.20s`), `cargo fmt --check` (**PASSED**), `cargo test --no-run` (**PASSED**, `21.13s`, includes `sorts_pptx_slides_numerically_across_1_to_20`). Runtime execution remains **BLOCKED / PENDING** (`os error 4551`).

### Phase 5 QA & Reliability Results (2026-11-30 — Security-First Plan)
- **Static Source Inspection**: **PASSED** (1 Low-severity defect `DEF-01` logged in `PHASE5_DEFECT_LOG.md`; 0 Critical/High/Medium defects).
- **Frontend Type Check (`npx.cmd tsc --noEmit`)**: **PASSED** (0 errors).
- **Frontend Production Build (`npm.cmd run build`)**: **PASSED** (50 modules transformed, `dist/` built in `2.94s`).
- **Rust Formatting (`cargo fmt --check`)**: **PASSED** (exit code 0).
- **Rust Compilation & Test Binary Generation (`cargo test --no-run` with `vcvars64.bat`)**: **PASSED** (`15.74s`, zero errors/warnings; 19 unit tests across 14 modules compiled into test binaries).
- **Executed Tests & Desktop Runtime Verification**: **BLOCKED / PENDING** (`os error 4551` on primary PC; deferred to isolated Windows verification procedure in `PHASE5_TEST_PLAN.md`).
- **Full QA Artifacts**: `PHASE5_TEST_PLAN.md`, `PHASE5_TEST_RESULTS.md`, `PHASE5_DEFECT_LOG.md`, `PHASE5_FINAL_REPORT.md`.

### Phase 4.1 Hardening Verification Results (2026-11-30 — Security-First Plan)
- **Frontend Type Check (`npx.cmd tsc --noEmit`)**: **PASSED** (0 errors).
- **Frontend Production Build (`npm.cmd run build`)**: **PASSED** (50 modules transformed, `dist/` built in `2.90s`).
- **Rust Formatting (`cargo fmt --check`)**: **PASSED** (exit code 0).
- **Rust Compilation & Test Binary Generation (`cargo test --no-run` with `vcvars64.bat`)**: **PASSED** (`28.80s`, zero errors/warnings; test binaries generated including expanded `rejects_non_local_cloud_endpoints` and `rejects_malformed_json_and_enforces_exact_duplicate_rule`).
- **Executed Tests & Live Benchmarks**: **NOT EXECUTED (PENDING / BLOCKED)** on primary PC (`os error 4551`).

### Phase 4 Verification Results (2026-11-30 — Security-First Plan)
- **Frontend Type Check (`npx.cmd tsc --noEmit`)**: **PASSED** (0 errors).
- **Frontend Production Build (`npm.cmd run build`)**: **PASSED** (50 modules transformed, `dist/` built in `2.98s`).
- **Rust Formatting (`cargo fmt --check`)**: **PASSED** (exit code 0).
- **Rust Compilation & Test Binary Generation (`cargo test --no-run` with `vcvars64.bat`)**: **PASSED** — Compiled successfully (`52.54s`) and generated test binaries (`ai_document_renamer_lib-c1415e3e2dab11ec.exe`, `ai_document_renamer-a4de36a8fc0c6e4b.exe`) covering all Phase 1–4 modules (`storage`, `hashing`, `discovery`, `validator`, `fs_ops`, `queue`, `converter`, `ocr`, `extractor`, `duplicates`, `pattern_engine`, `ai_client`, `lib`).
- **Runtime Test Execution & Ollama Model Benchmarking (`TC-15`–`TC-17`, `Qwen2.5 1.5B` vs `3B`)**: **PENDING / BLOCKED** — Test binaries compiled and generated, **not executed** on primary PC (`os error 4551`); `ollama` CLI/service is not installed on this machine.

### Phase 3.2 Final Safety Remediation Verification Results (2026-11-30 — Security-First Plan)
- **Frontend Type Check (`npx.cmd tsc --noEmit`)**: **PASSED** (0 errors).
- **Frontend Production Build (`npm.cmd run build`)**: **PASSED** (49 modules transformed, `dist/` built in `2.49s`).
- **Rust Formatting (`cargo fmt --check`)**: **PASSED** (exit code 0).
- **Rust Compilation (`cargo test --no-run`)**: **BLOCKED at Build Scripts** — `crossbeam-deque` and `bzip2-sys` `build_script_build` blocked by Windows Application Control (`os error 4551`).
- **Runtime Verification**: **PENDING / BLOCKED** — New unit tests (`ocr_cache_invalidates_on_in_place_modification_and_replacement`, `terminates_hung_process_on_timeout_and_cleans_work_dir`) and live runtime flows await an approved separate Windows runtime environment.

### Phase 3.1 Remediation Verification Results (2026-11-30 — Security-First Plan)
- **Frontend Type Check (`npx.cmd tsc --noEmit`)**: **PASSED** (0 errors).
- **Frontend Production Build (`npm.cmd run build`)**: **PASSED** (49 modules transformed, `dist/` built in `2.85s`).
- **Rust Formatting (`cargo fmt --check`)**: **PASSED** (exit code 0).
- **Rust Compilation (`cargo test --no-run`)**: **BLOCKED at Build Scripts** — `encoding_rs` `build_script_build` blocked by Windows Application Control (`os error 4551`).
- **Runtime Verification**: **PENDING / BLOCKED** — New unit tests (`generates_distinct_unique_work_dirs_for_concurrent_calls`, `merges_ocr_text_without_duplication_and_preserves_existing_text`) and live UI/OCR/comparison flows await an approved separate Windows runtime environment.

### Phase 3 Verification Results (2026-11-30 — Security-First Plan)
- **Frontend Type Check (`npx.cmd tsc --noEmit`)**: **PASSED** (0 errors).
- **Frontend Production Build (`npm.cmd run build`)**: **PASSED** (`tsc && vite build`, 49 modules transformed including local `pdf.worker.min.mjs`, `dist/` built in `2.66s`).
- **Rust Formatting (`cargo fmt --check`)**: **PASSED** (exit code 0).
- **Rust Compilation (`cargo test --no-run`)**: **BLOCKED at Build Scripts** — After adding Phase 3 crates (`zip`, `quick-xml`, `calamine`, `csv`, `lopdf`, `base64`), Cargo's recompiled `build_script_build` executables (`serde_core`, `crossbeam-utils`, `getrandom`) were blocked by Windows Application Control (`os error 4551`).
- **Runtime Test Execution (`TC-01`–`TC-09`, `TC-18`, `TC-26`–`TC-29`, `TC-31`)**: **PENDING / BLOCKED** — Deferred to an approved separate Windows runtime verification environment.

### Phase 2 Verification Results (2026-11-30 — Security-First Plan)
- **Frontend Type Check (`npx.cmd tsc --noEmit`)**: **PASSED** (0 errors).
- **Frontend Production Build (`npm.cmd run build`)**: **PASSED** (`tsc && vite build`, 36 modules transformed, `dist/` built in `864ms`).
- **Rust Formatting (`cargo fmt --check`)**: **PASSED** (exit code 0).
- **Rust Compilation & Test Binary Generation (`cargo test --no-run` with `vcvars64.bat`)**: **PASSED** — Compiled successfully (`46.99s`) and generated test binaries (`ai_document_renamer_lib-3e384c5b6735d230.exe`, `ai_document_renamer-887632dd7dd33465.exe`) covering unit tests in `storage`, `hashing`, `discovery`, `validator`, `fs_ops`, and `queue`.
- **Rust `cargo check` (clean profile)**: **BLOCKED** (`selectors` `build_script_build` blocked by Windows Application Control `os error 4551`; full type-check and compilation verified via `cargo test --no-run`).
- **Runtime Test Execution (`TC-10`–`TC-14`, `TC-19`–`TC-25`, `TC-30`, `TC-32`)**: **PENDING / BLOCKED** — Test binaries compiled and generated, **not executed** on primary PC due to Windows Application Control (`os error 4551`).

### Phase 1 Verification Results (2026-11-30 — Security-First Baseline)
- **x64 MSVC & Windows SDK Verification**: **PASSED** (`vcvars64.bat`, `cl.exe` 19.52.37029 x64, `link.exe` 14.52.37025 x64, `rc.exe` 10.0.26100.0).
- **Frontend Type Check (`npx tsc --noEmit`)**: **PASSED**.
- **Frontend Production Build (`npm.cmd run build`)**: **PASSED** (`tsc && vite build`, 35 modules transformed, built `dist/` in `987ms`, 0 npm vulnerabilities).
- **Rust Formatting (`cargo fmt --check`)**: **PASSED** (exit code 0).
- **Rust Test Binary Generation (`cargo test --no-run` with `vcvars64.bat`)**: **PASSED** — Compiled successfully and test binaries generated (`ai_document_renamer_lib-e5c9393ff1329003.exe`, `ai_document_renamer-4c781a2942737708.exe` in `1.51s`).
- **Rust Clippy (`cargo clippy --all-targets`)**: **BLOCKED** — Fresh clippy profile `build_script_build` (`web_atoms`) blocked by Windows Application Control (`os error 4551`).
- **Rust Test Execution (`ai_document_renamer_lib-*.exe`) & SQLite Runtime Persistence**: **BLOCKED** — Compiled and test binary generated, **not executed** (`os error 4551`).
- **Tauri CLI (`@tauri-apps/cli`)**: **BLOCKED** — `cli.win32-x64-msvc.node` blocked by Windows Application Control.
- **Tauri Desktop Launch, Live UI / Panel Resizing, & File-Selection Dialogs**: **PENDING / BLOCKED** — Not executed on primary PC; deferred to an approved separate runtime verification environment.
