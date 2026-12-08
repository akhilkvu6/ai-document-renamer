# TASKS.md — Development Phases & Tasks

## Phase 0 — Analysis & Planning (Approved)
- [x] Analyze complete requirements and constraints
- [x] Inspect workspace and development hardware
- [x] Investigate Phase 0 inspection exit code 1
- [x] Evaluate technology stack, rendering/extraction engines, and local AI constraints
- [x] Create and update permanent project documentation with approved user decisions
- [x] Obtain user approval on plan and decisions

## Phase 1 — Environment & Project Foundation (Current)
- [x] Verify WebView2 Runtime (`158.0.4370.45`) and install Node.js LTS (`v26.13.1`) + Rust (`1.100.1`)
- [x] Verify Visual Studio 2026 Build Tools x64 (`cl.exe` 19.52.37029, `link.exe` 14.52.37025) and Windows SDK (`10.0.26100.0`)
- [x] Scaffold Tauri 2 + React + TypeScript project structure and generate app icons
- [x] Set up SQLite persistence layer for settings and naming patterns (`src-tauri/src/storage/mod.rs`)
- [x] Implement resizable two-panel light-theme UI shell (Topbar, Left Viewer, Right Naming Panel)
- [x] Verify frontend build (`tsc && vite build`) and Rust `cargo test` compilation & linking
- [ ] Execute `cargo test` binary and Tauri desktop launch (blocked by Windows Application Control policy `os error 4551`)

## Phase 2 — File Discovery, Queue State Machine & Safe Filesystem Ops (Implemented — Static/Compile Verified)
- [x] Implement file/multi-file/recursive folder discovery service (`src-tauri/src/discovery/mod.rs`)
- [x] Implement SHA-256 hashing utility (`src-tauri/src/hashing/mod.rs`) for rename integrity and exact duplicate detection
- [x] Implement sequential queue state machine (`src-tauri/src/queue/mod.rs`)
- [x] Implement Windows filename validator (`src-tauri/src/validator/mod.rs`)
- [x] Implement native Rust safe rename (`src-tauri/src/fs_ops/mod.rs`) with strict collision blocking, lock/permission error handling, SHA-256 verification, and atomic rename
- [x] Integrate frontend file/folder selection dialogs and queue UI (`TopToolbar.tsx`, `FilenamePanel.tsx`, `DocumentViewerPanel.tsx`, `App.tsx`)
- [ ] Execute Phase 2 runtime unit & integration tests (deferred to separate runtime environment under Security-First Plan)

## Phase 3 — Document Rendering, Content Extraction & Similarity Detection (Implemented — Frontend/Fmt Verified; Rust Build-Script Blocked)
- [x] Implement TXT & CSV extraction and native/grid viewers (`TextViewer.tsx`, `SpreadsheetViewer.tsx`, `extractor/mod.rs`)
- [x] Implement PDF.js viewer (`PdfViewer.tsx`) and Rust PDF text extraction (`lopdf`)
- [x] Implement scanned PDF detection and local Tesseract OCR pipeline (`ocr/mod.rs`, `eng`, extensible to `mal`)
- [x] Implement XLS/XLSX SheetJS viewer (with worksheet tabs) and `calamine` extraction
- [x] Implement DOCX `docx-preview` viewer (`DocxViewer.tsx`) and XML content extraction
- [x] Implement RTF, DOC, PPT, PPTX rendering and extraction (including optional unbundled LibreOffice headless conversion in `converter/mod.rs`)
- [x] Implement large-document multi-region content sampling strategy (`extractor/sampler.rs`)
- [x] Implement Content-Similarity Detector reusing `extractor` output (`duplicates/mod.rs`, distinct from SHA-256 exact duplicates)
- [x] Implement Side-by-Side Comparison UI reusing existing internal viewers (`DuplicateComparisonView.tsx`: Left File A, Right File B, `Keep File A` / `Keep File B` / `Keep Both`)
- [x] Verify Phase 3 frontend build (`tsc && vite build`, 49 modules) and `cargo fmt --check`
- [x] **Phase 3.1 Remediation**: Unique per-conversion temp directories (`converter/mod.rs`), full `ExtractedDocument` OCR merge + per-pane comparison OCR (`ocr/mod.rs`, `extractor/mod.rs`, `DuplicateComparisonView.tsx`), and full `QueueSnapshot.items` duplicate wiring (`queue/mod.rs`, `App.tsx`)
- [x] **Phase 3.2 Final Safety Remediation**: SHA-256 authoritative OCR cache validation (`lib.rs`) and 120s bounded LibreOffice process timeout + `kill()`/`wait()` (`converter/mod.rs`)
- [ ] Verify Phase 3 / 3.1 / 3.2 Rust compilation & runtime tests in separate environment (`cargo test --no-run` blocked on `build_script_build` by `os error 4551`)

## Phase 4 — Naming Engines, Local AI & Advisory Duplicate Comparison (Implemented — Static/Compile Verified)
- [x] Implement independent configurable token-based Pattern-Based Naming Engine (`src-tauri/src/pattern_engine/mod.rs`, `{course_code} {module} {part} {title}` default) + unit tests
- [x] Implement `AiProvider` trait and `OllamaProvider` local HTTP client with JSON schema output (`src-tauri/src/ai_client/mod.rs`) + unit tests
- [x] Implement graceful AI error handling (missing runtime/model, malformed JSON, timeout, low confidence) ensuring Pattern & Custom remain usable offline
- [x] Implement advisory AI duplicate/similarity preference evaluation (`Keep File A` / `Keep File B` / `Keep Both`, zero-deletion enforced, exact-duplicate content-equality rule)
- [x] Wire Right Panel options (Existing, Pattern, AI, Custom), `SettingsModal.tsx`, and `DuplicateComparisonView.tsx` advisory bar
- [x] Verify `npx tsc --noEmit`, `npm run build` (50 modules), `cargo fmt --check`, and `cargo test --no-run` (`52.54s`)
- [x] **Phase 4.1 Hardening**: Strict `url::Url` localhost validation + `.redirects(0)` (`ai_client/mod.rs`) and deterministic exact-duplicate content-equality enforcement (`ai_client/mod.rs`, `DuplicateComparisonView.tsx`); `cargo test --no-run` **PASSED** (`28.80s`)
- [ ] Benchmark `Qwen2.5 1.5B Q4_K_M` vs `Qwen2.5 3B Q4_K_M` on minimum target hardware (pending Ollama installation & model download approval) and execute runtime tests in separate environment

## Phase 5 — Verification & Quality Assurance (Static/Compile Verified; Runtime Pending Isolated Environment)
- [x] Author comprehensive Phase 5 test plan (`PHASE5_TEST_PLAN.md`) covering Categories A–J and isolated Windows verification procedure
- [x] Add disposable synthetic unit tests for `validator` and `extractor` (`TXT`, `CSV`, `RTF`, `DOCX`, `PPTX`)
- [x] Verify `npx tsc --noEmit`, `npm run build` (`2.94s`), `cargo fmt --check`, and `cargo test --no-run` (`15.74s`, all 19 unit tests compiled)
- [x] Author `PHASE5_TEST_RESULTS.md`, `PHASE5_DEFECT_LOG.md`, and `PHASE5_FINAL_REPORT.md`
- [x] **Phase 5.1 (`DEF-01`)**: Fixed PPTX numeric slide ordering (`parse_pptx_slide_number`) + `sorts_pptx_slides_numerically_across_1_to_20` test (`cargo test --no-run` **PASSED** `21.13s`, 0 open code defects)
- [ ] Execute `TC-01`–`TC-32` runtime tests, SHA-256 live rename verification, and `Qwen2.5 1.5B` vs `3B` benchmarks in approved isolated Windows environment

## Phase 6 — Packaging & Documentation Finalization (Config/Static Verified; Installer/Runtime Pending Isolated Environment)
- [x] Configure Windows x64 NSIS (`currentUser`) V1 bundle, icons, and WebView2 `downloadBootstrapper` in `src-tauri/tauri.conf.json` (MSI deferred in Phase 6.2)
- [x] Expose optional LibreOffice/Tesseract availability in `SystemInfo` (`lib.rs`, `app.ts`, `backend.ts`)
- [x] Verify `npx tsc --noEmit`, `npm run build` (`4.87s`), `cargo fmt --check`, and `cargo test --no-run` (`22.65s`)
- [x] Author `PHASE6_PACKAGING_PLAN.md`, `PHASE6_TEST_RESULTS.md`, `PHASE6_SECURITY_REVIEW.md`, `PHASE6_RELEASE_REPORT.md`, `PHASE6_FINAL_PACKAGING_AUDIT.md`, and `PHASE6_2_CONFIGURATION_REPORT.md`
- [x] Synchronize `PROJECT_STATUS.md`, `TESTING.md`, and `CHANGELOG.md`
- [ ] Execute `cargo build --release`, `tauri build` (NSIS generation), Authenticode signing, and clean install/upgrade/uninstall tests in approved isolated Windows environment
