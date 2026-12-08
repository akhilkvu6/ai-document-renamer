# CHANGELOG.md

## [0.6.2-phase6-config] - 2026-11-30 (Phase 6.2 — V1 Installer Configuration Finalization)
### Changed
- `src-tauri/tauri.conf.json`: Finalized V1 `bundle.targets` to `["nsis"]` (`currentUser`, non-admin) and removed/deferred `"msi"`.
- Verified `npx tsc --noEmit`, `npm run build` (`4.87s`), `cargo fmt --check`, and `cargo test --no-run` (`22.65s`).
- Created `PHASE6_2_CONFIGURATION_REPORT.md` and updated `PHASE6_PACKAGING_PLAN.md`, `PHASE6_FINAL_PACKAGING_AUDIT.md`, `PHASE6_RELEASE_REPORT.md`, `PROJECT_STATUS.md`, `TASKS.md`, `TESTING.md`.

## [0.6.0-phase6] - 2026-11-30 (Phase 6 — Windows Packaging & Release Preparation)
### Added
- `src-tauri/tauri.conf.json`: Enabled Windows x64 bundle (`nsis` with `currentUser` non-admin installMode + `msi`), WebView2 `downloadBootstrapper`, icons, and consistent product metadata.
- `src-tauri/src/lib.rs`, `src/types/app.ts`, `src/services/backend.ts`: Added `libreofficeAvailable` and `tesseractAvailable` flags to `SystemInfo`.
- Created `PHASE6_PACKAGING_PLAN.md`, `PHASE6_TEST_RESULTS.md`, `PHASE6_SECURITY_REVIEW.md`, and `PHASE6_RELEASE_REPORT.md`.
- Verified `npx tsc --noEmit`, `npm run build` (`3.34s`), `cargo fmt --check`, and `cargo test --no-run` (`19.01s`); recorded `cargo build --release` and `@tauri-apps/cli` Windows Application Control blocks (`os error 4551`).

## [0.5.1-phase5-remediation] - 2026-11-30 (Phase 5.1 — DEF-01 PPTX Numeric Slide Ordering)
### Fixed
- `src-tauri/src/extractor/mod.rs`: Fixed `DEF-01` by sorting PPTX slide entries numerically via `parse_pptx_slide_number` and added `sorts_pptx_slides_numerically_across_1_to_20` unit test.
- Verified `npx tsc --noEmit`, `npm run build` (`3.20s`), `cargo fmt --check`, and `cargo test --no-run` (`21.13s`).
- Created `PHASE5_1_REMEDIATION_REPORT.md` and updated `PHASE5_DEFECT_LOG.md`, `PHASE5_TEST_RESULTS.md`, `PHASE5_FINAL_REPORT.md`, `PROJECT_STATUS.md`, `TASKS.md`, `TESTING.md`.

## [0.5.0-phase5] - 2026-11-30 (Phase 5 — Comprehensive QA & Reliability)
### Added
- Added disposable synthetic unit tests in `src-tauri/src/validator/mod.rs` and `src-tauri/src/extractor/mod.rs` (`TXT`, `CSV`, `RTF`, `DOCX`, `PPTX`).
- Created `PHASE5_TEST_PLAN.md`, `PHASE5_TEST_RESULTS.md`, `PHASE5_DEFECT_LOG.md` (0 Critical/High/Medium, 1 Low `DEF-01`), and `PHASE5_FINAL_REPORT.md`.
- Verified `npx tsc --noEmit`, `npm run build` (`2.94s`), `cargo fmt --check`, and `cargo test --no-run` (`15.74s`, 19 unit tests compiled).

## [0.4.1-phase4-hardening] - 2026-11-30 (Phase 4.1 — Localhost Security & Duplicate Hardening)
### Fixed
- `src-tauri/src/ai_client/mod.rs` & `Cargo.toml`: Replaced prefix URL check with strict `url::Url` parsing (HTTP only, exact `127.0.0.1` / `localhost` host, no credentials/queries/fragments/suffixes/IPv6/external IPs), added `.redirects(0)` on all `ureq` agents, and validated before every HTTP call.
- `src-tauri/src/ai_client/mod.rs` & `src/components/DuplicateComparisonView.tsx`: Deterministically enforced exact-duplicate SHA-256 content-equality disclaimer and filtered content-superiority phrases from LLM output.
- Verified `npx tsc --noEmit`, `npm run build` (`2.90s`), `cargo fmt --check`, and `cargo test --no-run` (`28.80s`).
- Created `PHASE4_1_REMEDIATION_REPORT.md`.

## [0.4.0-phase4] - 2026-11-30 (Phase 4 — Local AI, Pattern Engine & AI Duplicate Recommendations)
### Added
- `src-tauri/src/pattern_engine/mod.rs`: Independent token-based naming engine (`{course_code} {module} {part} {title}` default, naming rules, validator integration) + unit tests.
- `src-tauri/src/ai_client/mod.rs`: Modular `AiProvider` trait and `OllamaProvider` (localhost-only HTTP, JSON schema filename prediction, confidence/uncertainty handling, advisory duplicate recommendation with exact-duplicate rule) + unit tests.
- `src-tauri/src/lib.rs`: Added `check_ollama_status_cmd`, `generate_pattern_suggestion_cmd`, `predict_ai_filename_cmd`, and `recommend_duplicate_preference_cmd`.
- `src/components/SettingsModal.tsx` and updated `TopToolbar.tsx`, `FilenamePanel.tsx`, `DuplicateComparisonView.tsx`, `App.tsx`: Wired 3-option naming UI, local settings, Ollama status, and advisory duplicate advice.
- Verified `npx tsc --noEmit`, `npm run build` (`2.98s`), `cargo fmt --check`, and `cargo test --no-run` (`52.54s`).
- Created `PHASE4_IMPLEMENTATION_REPORT.md`.

## [0.3.2-phase3-safety] - 2026-11-30 (Phase 3.2 — Final Safety Remediation)
### Fixed
- `src-tauri/src/lib.rs`: Added `CachedOcrEntry`, `get_valid_cached_ocr`, and `insert_cached_ocr` using `(size_bytes, modified_nanos)` preliminary checks and authoritative `compute_file_sha256` validation to prevent stale OCR reuse on modified/replaced/deleted files + unit test.
- `src-tauri/src/converter/mod.rs`: Replaced unbounded `Command::output()` with `run_command_with_timeout` (`DEFAULT_CONVERSION_TIMEOUT` = 120s, 100ms polling, `child.kill()` + `child.wait()` before `work_dir` cleanup) + unit test.
- Added `PHASE3_2_REMEDIATION_REPORT.md` and updated `PHASE3_FINAL_REVIEW.md`, `PROJECT_STATUS.md`, `TASKS.md`, `TESTING.md`.

## [0.3.1-phase3-remediation] - 2026-11-30 (Phase 3.1 — Targeted Remediation)
### Fixed
- `src-tauri/src/converter/mod.rs`: Replaced shared temp filename with unique per-conversion RAII directory (`TempConvertedPdf`) to prevent concurrent conversion collisions.
- `src-tauri/src/ocr/mod.rs`, `extractor/mod.rs`, `lib.rs`, `DuplicateComparisonView.tsx`, `App.tsx`: Merged local Tesseract OCR output into `ExtractedDocument` (`merge_ocr_into_extracted`), added per-file-path `AppState.ocr_cache`, added `OcrError::MissingLanguageData`, and enabled isolated File A / File B OCR controls in `DuplicateComparisonView`.
- `src-tauri/src/queue/mod.rs`, `lib.rs`, `src/App.tsx`: Added `items: Vec<QueueItem>` to `QueueSnapshot` so all selected items (visited and unvisited) participate in exact and content-similar duplicate detection without altering `current_index`.
- Added `PHASE3_COMPLETION_AUDIT.md` and `PHASE3_1_REMEDIATION_REPORT.md`.

## [0.3.0-phase3] - 2026-11-30 (Phase 3 — Viewers, Extraction, OCR & Duplicate Comparison)
### Added
- `src-tauri/src/converter/mod.rs`: Optional unbundled LibreOffice headless converter for DOC, PPT, PPTX, RTF.
- `src-tauri/src/ocr/mod.rs`: Local Tesseract OCR runner (`eng`, extensible to `mal`) + unit test.
- `src-tauri/src/extractor/mod.rs` & `sampler.rs`: Independent content & structure extraction + large-document multi-region sampling + unit test.
- `src-tauri/src/duplicates/mod.rs`: Content-similar document detector (`ContentSimilar`, distinct from SHA-256 `ExactDuplicate`) + unit test.
- `src/components/viewers/`: `PdfViewer.tsx` (PDF.js), `SpreadsheetViewer.tsx` (SheetJS), `DocxViewer.tsx` (`docx-preview`), `TextViewer.tsx`, `DocumentRenderer.tsx`.
- `src/components/DuplicateComparisonView.tsx`: Side-by-side File A / File B comparison UI with `Keep File A`, `Keep File B`, and `Keep Both` (zero-deletion enforced).
- Verified `npx tsc --noEmit`, `npm run build` (`2.66s`), and `cargo fmt --check`; recorded `cargo test --no-run` build-script block (`os error 4551`) in `PROJECT_STATUS.md` and `TESTING.md`.

## [0.2.0-phase2] - 2026-11-30 (Phase 2 — Discovery, Queue, Validator, Safe FS Ops & Dialogs)
### Added
- `src-tauri/src/hashing/mod.rs`: Streamed SHA-256 hashing utility (`compute_file_sha256`) + unit test.
- `src-tauri/src/discovery/mod.rs`: Single, multi-file, and recursive folder discovery (`discover_documents`) + unit test.
- `src-tauri/src/validator/mod.rs`: Windows filename validation, extension preservation, and strict destination collision blocking + unit test.
- `src-tauri/src/fs_ops/mod.rs`: Safe native Rust rename (`safe_rename_file`) with SHA-256 before/after verification and lock/permission mapping + unit test.
- `src-tauri/src/queue/mod.rs`: Sequential queue state machine (`ProcessingQueue`) and AI-independent SHA-256 exact duplicate grouping + unit test.
- Exposed Phase 2 Tauri commands in `src-tauri/src/lib.rs` and wired `@tauri-apps/plugin-dialog` file/folder selection and queue UI in `src/`.
- Verified `npx tsc --noEmit`, `npm run build`, `cargo fmt --check`, and `cargo test --no-run`.

## [0.1.4-security-plan] - 2026-11-30 (Security-First Verification Strategy)
### Changed
- Adopted the **Security-First Development & Verification Plan** in `PROJECT_STATUS.md` and `TESTING.md`:
  - Preserves all Windows security protections intact with zero bypasses or policy changes.
  - Establishes 4-tier verification reporting (Compiled / Test binary generated / Test executed / Runtime verified).
  - Recorded Phase 1 baseline results: `npx tsc --noEmit`, `npm run build`, `cargo fmt --check`, and `cargo test --no-run` **PASSED**; runtime test execution and desktop launch remain **BLOCKED / PENDING** (`os error 4551`) for an approved separate environment.

## [0.1.3-phase1-verify] - 2026-11-30 (Phase 1 Verification)
### Verified & Changed
- Verified x64 MSVC toolchain (`cl.exe` 19.52.37029, `link.exe` 14.52.37025) and Windows 10/11 SDK (`10.0.26100.0`).
- Generated `src-tauri/icons/icon.ico` and `src-tauri/icons/icon.png` for Windows resource compilation.
- Verified `npm run build` (`987ms`) and `cargo test` compilation & linking (`42.76s`).
- Documented Windows Application Control policy block (`os error 4551`) preventing execution of locally compiled `.exe` and `.node` binaries in `PROJECT_STATUS.md`, `TASKS.md`, and `TESTING.md`.

## [0.1.2-amendment] - 2026-11-30 (No Login / No Account & Local-Only Policy)
### Added
- Explicitly codified the **No Login / No Account / Offline-First** requirement in `SPEC.md` (`NFR-01`), `PROJECT_RULES.md` (Rule 2), `TESTING.md` (`TC-32`), and `CHANGELOG.md`:
  - Direct launch into the main two-panel UI with no sign-in, registration, OAuth, or online activation.
  - Zero outbound transmission of document contents, filenames, extracted text, or OCR results.

## [0.1.1-amendment] - 2026-11-30 (Scope Amendment — Duplicate Identification & Comparison)
### Added
- Integrated approved Duplicate Identification & Comparison module into `SPEC.md`, `PROJECT_RULES.md`, `ARCHITECTURE.md`, `PROJECT_STATUS.md`, `TASKS.md`, `TESTING.md`, and `CHANGELOG.md`:
  - Exact duplicate detection via SHA-256 (works independently of AI).
  - Content-similar document detection reusing the existing extraction engine (distinct from exact duplicates).
  - Side-by-side comparison UI reusing existing internal viewers (Left: File A, Right: File B).
  - Advisory local AI preference recommendation (prohibited from claiming content superiority on exact duplicates).
  - Explicit user decisions (`Keep File A`, `Keep File B`, `Keep Both`) preserving the strict zero-deletion policy.
  - Added test cases `TC-23` through `TC-31` in `TESTING.md`.

## [0.1.0-phase1] - 2026-11-30 (Phase 1 — Foundation & UI Shell)
### Added
- Installed Node.js LTS (`v26.13.1`), Rustup (`1.29.3`), and Rust (`1.100.1`); verified WebView2 (`158.0.4370.45`).
- Scaffolded Tauri 2 + React 19 + TypeScript 5.7 + Vite 6 application (`package.json`, `tsconfig.json`, `vite.config.ts`, `index.html`, `src-tauri/`).
- Implemented Rust backend foundation (`src-tauri/src/lib.rs`, `src-tauri/src/main.rs`) and SQLite persistence (`src-tauri/src/storage/mod.rs`) with `get_system_info` and `save_app_settings` commands.
- Implemented resizable light-theme two-panel UI shell (`src/App.tsx`, `src/components/TopToolbar.tsx`, `src/components/DocumentViewerPanel.tsx`, `src/components/FilenamePanel.tsx`, `src/styles/app.css`).

## [0.0.2] - 2026-11-30 (Phase 0 Approved -> Phase 1 Started)
### Changed
- Incorporated approved architecture decisions into `SPEC.md`, `PROJECT_RULES.md`, `ARCHITECTURE.md`, and `TASKS.md`:
  - Optional unbundled LibreOffice headless conversion for DOC, PPT, PPTX, RTF.
  - Tesseract OCR (English initial, extensible to Malayalam).
  - Minimum target hardware (i5-11300H, 8 GB RAM, RTX 3050 4 GB VRAM) and required `Qwen2.5 1.5B` vs `3B` Q4_K_M benchmark.
  - Token-based naming engine (`{course_code} {module} {part} {title}` default, strict naming rules).
  - Strict destination collision blocking and SHA-256 content-integrity verification.
  - Synthetic test data only policy.
- Documented Phase 0 workspace inspection exit code 1 root cause in `PROJECT_STATUS.md`.

## [0.0.1] - 2026-11-30 (Phase 0 — Project Foundation & Planning)
### Added
- Initialized permanent project documentation:
  - `SPEC.md`: Complete functional and non-functional requirements.
  - `PROJECT_RULES.md`: Non-negotiable engineering, safety, and scope rules.
  - `ARCHITECTURE.md`: Modular system architecture, technology stack evaluation, hardware analysis, state machine, and UI layout.
  - `PROJECT_STATUS.md`: Current phase tracking and hardware/environment baseline.
  - `TASKS.md`: Phased development roadmap (Phases 0–6).
  - `TESTING.md`: Comprehensive test strategy and 22-case test matrix.
  - `CHANGELOG.md`: Project change history.
