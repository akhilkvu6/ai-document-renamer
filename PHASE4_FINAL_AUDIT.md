# PHASE4_FINAL_AUDIT.md — Read-Only Phase 4 Final Audit

**Audit Date**: 2026-11-30  
**Audit Mode**: Strictly read-only source inspection (no application code modified; no AI models downloaded).

---

## Verification Tier Summary (Updated Phase 4.1 — 2026-11-30)
- **Phase 4.1 Remediation Implemented**: Both items from this audit (`validate_local_endpoint` strict `url::Url` parsing + `.redirects(0)`, and deterministic exact-duplicate content-equality enforcement in `ai_client/mod.rs` + `DuplicateComparisonView.tsx`) are implemented (see `PHASE4_1_REMEDIATION_REPORT.md`).
- **Compiled Tests (`cargo test --no-run`)**: **PASSED** (`28.80s`, test binaries generated for all Phase 1–4.1 modules).
- **Executed Tests (`cargo test`)**: **NOT EXECUTED (BLOCKED)** on primary PC (`os error 4551`).
- **Live Model Benchmarks (`Qwen2.5 1.5B` vs `3B`)**: **NOT EXECUTED (PENDING)** — `ollama` CLI not installed.

| Verification Tier | Status | Details |
|---|---|---|
| **Static Source Inspection** | **COMPLETE** | Inspected all Phase 4 Rust and TypeScript files; 1 security/URL-parsing edge case and 1 exact-duplicate phrasing edge case identified below. |
| **Compiled Tests (`cargo test --no-run`)** | **PASSED** | Test binaries generated (`52.54s`) for all Phase 1–4 modules (`pattern_engine`, `ai_client`, `lib`, `storage`, `hashing`, `discovery`, `validator`, `fs_ops`, `queue`, `converter`, `ocr`, `extractor`, `duplicates`). |
| **Executed Tests (`cargo test`)** | **NOT EXECUTED (BLOCKED)** | Execution of compiled test binaries blocked by Windows Application Control (`os error 4551`) on primary PC. |
| **Live Model Benchmarks (`Qwen2.5 1.5B` vs `3B`)** | **NOT EXECUTED (PENDING)** | `ollama` CLI not installed and `http://127.0.0.1:11434` not running; models not downloaded per project rules. |

---

## 1. Local-Only AI Audit

### 1.1 HTTP Request Paths Inspected
- **Only HTTP client in codebase**: `ureq` (with `default-features = false, features = ["json"]`, zero TLS) in `src-tauri/src/ai_client/mod.rs`:
  - `OllamaProvider::check_status` (`src-tauri/src/ai_client/mod.rs#L174-L250`): `GET <base>/api/tags` (3s timeout).
  - `call_ollama_chat` (`src-tauri/src/ai_client/mod.rs#L379-L433`): `POST <base>/api/chat` (60s timeout).
- **Frontend (`src/`)**: Zero `fetch`/`XMLHttpRequest`/CDN calls; `pdfjs-dist` worker is bundled locally via `new URL("pdfjs-dist/build/pdf.worker.min.mjs", import.meta.url)` (`src/components/viewers/PdfViewer.tsx`). Zero telemetry, zero cloud AI providers, zero login/account flows.

### 1.2 URL Validation Finding — **CONCRETE EDGE CASE FOUND**
- **Location**: `validate_local_endpoint` (`src-tauri/src/ai_client/mod.rs#L120-L128`):
  ```rust
  let is_local = lower.starts_with("http://127.0.0.1") || lower.starts_with("http://localhost");
  ```
- **Finding**: Prefix matching (`starts_with`) can be bypassed via crafted hostnames such as `http://localhost.evil.com:11434` or `http://127.0.0.1.evil.com` or `http://localhost@evil.com` if entered in Settings.
- **Recommended Fix (Awaiting Approval)**: Parse the URL authority (using `url::Url::parse`, already in `Cargo.lock` via Tauri) and require `scheme == "http"`, `username().is_empty()`, `password().is_none()`, and `host_str() == Some("127.0.0.1") || host_str() == Some("localhost")`.

---

## 2. Filename Pattern Engine Audit

- **Location**: `src-tauri/src/pattern_engine/mod.rs`
- **Token Coverage**:
  - `render_pattern_stem` supports all 8 required tokens: `{title}`, `{subject}`, `{course_code}`, `{module}`, `{part}`, `{date}`, `{doc_type}`, `{institution}`, with `DEFAULT_PATTERN = "{course_code} {module} {part} {title}"`.
  - Missing tokens substitute `""` and `sanitize_filename_stem` collapses whitespace, strips dangling `-`/`,`, converts `_` to spaces, removes `< > : " / \ | ? *`, and deduplicates adjacent identical words.
  - `generate_pattern_suggestion` delegates validation to `validator::validate_destination_filename`, preserving original extensions and enforcing Windows reserved names (`CON`, `PRN`, etc.) and strict destination collision blocking.
- **Independence**: `pattern_engine/mod.rs` has zero imports from `ai_client`; `App.tsx` (`runNamingEngines`) runs `generatePatternSuggestion` independently before/regardless of Ollama availability.
- **Compiled Unit Tests**: `substitutes_tokens_omits_missing_cleanly_and_removes_underscores`, `collapses_redundant_adjacent_words_and_validates_against_windows_rules` (compiled, not executed).

---

## 3. AI Predictions Audit

- **Location**: `OllamaProvider::predict_filename`, `parse_and_validate_ai_prediction` (`src-tauri/src/ai_client/mod.rs#L252-L315`, `#L436-L485`).
- **Findings**:
  - **Structured JSON Validation**: Sends JSON Schema via Ollama `format` parameter and deserializes strictly via `serde_json::from_str::<RawAiFilenameJson>`. Malformed JSON returns `AiError::InvalidModelOutput`.
  - **No Invented Metadata**: System/user prompt instructs strict grounding in extracted content; missing fields remain `None`.
  - **Confidence & Uncertainty**: Parses `high`/`medium`/`low` into `ConfidenceLevel`; automatically populates `uncertainty_notes` when `confidence == Low` if the model omitted it.
  - **OCR & Large-Document Content**: `predict_filename` reads `doc.sampled_text` (falling back to `doc.normalized_full_text`), which `extract_document_cmd` and `run_ocr_on_pages_cmd` populate via `build_intelligent_sample` and `merge_ocr_into_extracted`.
  - **Zero Filesystem Capability**: `ai_client/mod.rs` has zero `std::fs::rename`, `remove_file`, `write`, or `create` calls.
- **Compiled Unit Tests**: `validates_structured_ai_json_and_sanitizes_underscores`, `rejects_malformed_json_and_enforces_exact_duplicate_rule`, `reports_ollama_unavailable_cleanly_without_filesystem_changes` (compiled, not executed).

---

## 4. Exactly Three Filename Choices Audit

- **Location**: `src/components/FilenamePanel.tsx`, `src/App.tsx`
- **Findings**:
  - Renders **A. Existing Filename** (read-only) and **exactly three** selectable, editable options:
    1. **B. Option 1 — Pattern-Based**
    2. **C. Option 2 — AI-Predicted**
    3. **D. Option 3 — Custom** (never overwritten by automatic suggestions)
  - Every rename requires clicking `Approve & Rename`, which invokes `approve_and_rename` for `queue.current_index` only. No bulk auto-rename loop exists.

---

## 5. Duplicate Recommendations Audit

- **Location**: `OllamaProvider::recommend_duplicate`, `parse_and_validate_duplicate_recommendation` (`src-tauri/src/ai_client/mod.rs#L317-L376`, `#L489-L519`), `src/components/DuplicateComparisonView.tsx`, `src-tauri/src/lib.rs#L302-L313`.
- **Findings**:
  - `AiDuplicateRecommendation.advisory_only` is hardcoded `true`.
  - `Keep File A`, `Keep File B`, and `Keep Both` only call `record_duplicate_decision` (in-memory `HashMap` insert; zero delete/overwrite/rename).
  - **Exact Duplicate Rule Edge Case (Minor)**: `parse_and_validate_duplicate_recommendation` enforces `"identical"` and `"neither has better content quality"` if `explanation` omits `"identical"` or uses phrases like `"better content"`. Unconditionally prepending the exact-duplicate content-equality disclaimer whenever `is_exact_duplicate == true` would prevent any phrasing variant from slipping through.

---

## 6. Model Benchmark Readiness & Procedure

- **Detection Verified in Source**: `check_ollama_status_cmd` -> `OllamaProvider::check_status` detects offline Ollama, empty model list, and missing configured model (`configured_model_available`).
- **Benchmark Procedure (To Execute in Approved Runtime Environment After User Approves Model Downloads)**:
  1. Install Ollama locally and verify `ollama --version`.
  2. Pull candidate models (~1.0 GB + ~1.9 GB):
     - `ollama pull qwen2.5:1.5b` (Instruct Q4_K_M)
     - `ollama pull qwen2.5:3b` (Instruct Q4_K_M)
  3. Prepare synthetic fixture set (PDF, scanned PDF + OCR, DOCX, XLSX, PPTX, TXT, CSV, RTF — no personal device files).
  4. For each model (`qwen2.5:1.5b`, `qwen2.5:3b`), record:
     - `ollama ps` VRAM/RAM footprint and Windows Task Manager peak RAM.
     - Wall-clock response time per document (`predict_ai_filename_cmd` + `recommend_duplicate_preference_cmd`).
     - Accuracy on title, course code, module, part, document type, hallucination rate, and UI responsiveness on the 4 GB VRAM / 8 GB RAM target.
  5. Select default model strictly from measured benchmark evidence.
