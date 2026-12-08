# PHASE5_DEFECT_LOG.md — Severity-Ranked Defect & Environment Log

**Date**: 2026-11-30

---

## 1. Open Code Defects

| ID | Severity | Location | Description | Phase 5 / 5.1 Action |
|---|---|---|---|---|
| `DEF-01` | **Low** | `src-tauri/src/extractor/mod.rs` (`extract_pptx`) | `slide_names.sort()` sorted `ppt/slides/slide*.xml` lexicographically (`slide10.xml` before `slide2.xml`). | **Fixed in Phase 5.1** via `parse_pptx_slide_number` numeric key sort + `sorts_pptx_slides_numerically_across_1_to_20` unit test (compile-verified; runtime execution pending). |

- **Open Critical / High / Medium / Low Code Defects**: `0`

*(Note: Previously identified defects from Phases 3 and 4—temp PDF collisions, OCR merge, queue snapshot items, OCR cache invalidation, LibreOffice timeout, localhost URL bypass, and exact-duplicate disclaimer—were all remediated and compile-verified in Phases 3.1, 3.2, and 4.1.)*

---

## 2. Environmental Blockers (Non-Code)

| ID | Severity | Component | Description |
|---|---|---|---|
| `ENV-01` | **Blocker (Runtime)** | Windows Application Control (`os error 4551`) | Primary PC blocks execution of unsigned locally compiled `.exe` and `.node` binaries. Security protections are preserved untouched; runtime execution requires an approved isolated Windows environment. |
| `ENV-02` | **Pending Dependency** | Ollama / Tesseract / LibreOffice | Not installed on primary PC; required in the isolated runtime environment to execute live OCR, LibreOffice conversion, and `Qwen2.5 1.5B` vs `3B` benchmarks. |
