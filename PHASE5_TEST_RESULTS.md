# PHASE5_TEST_RESULTS.md — Verification Results Matrix

**Verification Date**: 2026-11-30  
**Environment**: Primary PC (Windows, i5-11300H, 8 GB RAM, RTX 3050 4 GB VRAM) under Windows Application Control (`os error 4551`).

---

## 1. Five-Tier Verification Summary

| Verification Tier | Status | Details |
|---|---|---|
| **1. Static Source Inspection** | **PASSED** | All Rust and TypeScript modules inspected across Phases 1–5. |
| **2. Compilation (`tsc`, `vite build`, `cargo fmt --check`)** | **PASSED** | `npx.cmd tsc --noEmit` (0 errors); `npm.cmd run build` (50 modules, `3.20s`); `cargo fmt --check` (exit code 0). |
| **3. Test-Binary Generation (`cargo test --no-run`)** | **PASSED** | `Finished test profile` in `21.13s` (zero errors/warnings; includes Phase 5.1 `sorts_pptx_slides_numerically_across_1_to_20`). |
| **4. Test Execution (`cargo test`)** | **BLOCKED / PENDING** | Compiled test binaries cannot execute on primary PC (`An Application Control policy has blocked this file. (os error 4551)`). |
| **5. Desktop Runtime & Performance Verification** | **PENDING** | Deferred to approved isolated Windows verification environment; Ollama/Tesseract/LibreOffice not installed on primary PC. |

---

## 2. Compiled Unit Tests Inventory (Generated, Not Executed on Primary PC)

| Module | Test Function(s) | Scope Covered |
|---|---|---|
| `storage` | `initializes_default_settings_and_persists_updates` | SQLite schema, defaults, clamping, persistence |
| `hashing` | `computes_consistent_sha256_regardless_of_filename` | Streamed SHA-256 across different filenames/extensions |
| `discovery` | `discovers_recursive_supported_files_and_ignores_temp_locks` | Recursive folders, supported extensions, `~$*` filtering |
| `validator` | `rejects_invalid_chars_reserved_names_and_collisions` | Invalid chars, reserved names, collisions, trailing dots, long paths |
| `fs_ops` | `renames_safely_with_sha256_verification_and_blocks_collisions` | Safe rename, strict collision block, SHA-256 integrity |
| `queue` | `processes_sequentially_detects_exact_duplicates_and_holds_on_error` | Sequential advance, error hold, exact duplicate grouping |
| `converter` | `generates_distinct_unique_work_dirs_for_concurrent_calls`, `terminates_hung_process_on_timeout_and_cleans_work_dir` | Concurrent isolation, 120s timeout kill + cleanup |
| `ocr` | `normalizes_ocr_language_codes_including_malayalam` | `eng`, `mal`, `eng+mal`, injection sanitization |
| `extractor::sampler` | `samples_across_beginning_middle_and_end_for_large_documents` | Multi-region large-document sampling |
| `extractor` | `merges_ocr_text_without_duplication_and_preserves_existing_text`, `extracts_txt_csv_rtf_docx_and_pptx_from_disposable_fixtures` | Non-duplicating OCR merge; TXT/CSV/RTF/DOCX/PPTX extraction |
| `duplicates` | `detects_content_similar_across_different_hashes_and_skips_exact` | `ContentSimilar` vs `ExactDuplicate` separation |
| `pattern_engine` | `substitutes_tokens_omits_missing_cleanly_and_removes_underscores`, `collapses_redundant_adjacent_words_and_validates_against_windows_rules` | All 8 tokens, missing tokens, underscores, dedup, validation |
| `ai_client` | `rejects_non_local_cloud_endpoints`, `validates_structured_ai_json_and_sanitizes_underscores`, `rejects_malformed_json_and_enforces_exact_duplicate_rule`, `reports_ollama_unavailable_cleanly_without_filesystem_changes` | Strict localhost URL validation, JSON schema, confidence, exact-duplicate rule, offline fallback |
| `lib` | `ocr_cache_invalidates_on_in_place_modification_and_replacement` | SHA-256 OCR cache invalidation & File A/B isolation |

---

## 3. Functional, Safety, Duplicate, AI & Performance Status
- **Functional (`TC-01`–`TC-10`, `TC-19`–`TC-21`, `TC-32`)**: Static & compile verified; runtime execution **PENDING**.
- **Filesystem Safety (`TC-11`–`TC-14`, `TC-22`)**: Static & compile verified; runtime execution **PENDING**.
- **Duplicates (`TC-23`–`TC-31`)**: Static & compile verified; runtime execution **PENDING**.
- **AI & Benchmarks (`TC-15`–`TC-18`, `Qwen2.5 1.5B` vs `3B`)**: Static & compile verified; runtime execution & model benchmarks **PENDING** (awaiting Ollama + model download approval in isolated environment).
- **Performance (Section J)**: **PENDING** (awaiting isolated Windows runtime environment).
