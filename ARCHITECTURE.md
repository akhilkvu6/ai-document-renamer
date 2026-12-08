# ARCHITECTURE.md — AI Document Renamer

## 1. High-Level System Architecture

AI Document Renamer is a **Tauri 2** desktop application with a **React + TypeScript** frontend (WebView2 on Windows) and a **Rust** backend. It runs 100% locally with **no login, no account, and no external network transmission**, launching directly into the main two-panel workspace.

```text
+-----------------------------------------------------------------------+
|                        Tauri 2 Desktop Shell                          |
|                                                                       |
|  +-------------------------------+  +------------------------------+  |
|  |   Frontend (React + TS)       |  |   Backend (Rust)             |  |
|  |                               |  |                              |  |
|  |  - File/Folder Picker UI      |  |  1. File Discovery Service   |  |
|  |  - Queue Progress Bar         |  |  2. Sequential Queue Engine  |  |
|  |  - Resizable Two-Panel Layout |  |  3. Content Extraction Hub   |  |
|  |    * Left: Format Viewers     |  |  4. OCR Engine Adapter       |  |
|  |      (PDF.js, SheetJS,        |  |  5. Pattern Naming Engine    |  |
|  |       docx-preview, etc.)     |  |  6. Local AI Client (HTTP)   |  |
|  |    * Right: Naming Panel      |  |  7. Filename Validator       |  |
|  |      (Existing, Pattern,      |  |  8. Safe Windows FS Ops      |  |
|  |       AI, Custom, Actions)    |  |  9. SQLite Persistence       |  |
|  +---------------+---------------+  +--------------+---------------+  |
|                  |      Tauri IPC (Commands/Events)|                  |
|                  +---------------------------------+                  |
+----------------------------------------------------+------------------+
                                                     | Local HTTP (127.0.0.1)
                                                     v
                                          +---------------------+
                                          | Local AI Runtime    |
                                          | (Ollama)            |
                                          +---------------------+
```

---

## 2. Independent Component Architecture

1. **File Selection & Discovery (`discovery`)**
   - Accepts single file, multi-file, or folder paths via Tauri dialog.
   - Recursively walks folders, filters by supported extensions, ignores hidden/system/temp office lock files (e.g., `~$*.docx`), and outputs an ordered queue of `DocumentItem` records.
2. **Sequential Processing State Machine (`queue`)**
   - Owns the active queue index and strict per-document lifecycle.
   - Guarantees the next document cannot load until the current document reaches `Renamed`, `Skipped`, or `ErrorAcknowledged`.
3. **Document Rendering Registry (`viewer` — Frontend)**
   - Maps document format to an in-app renderer component.
   - Separated from extraction so rendering fidelity and text extraction can evolve independently.
4. **Document Content Extraction (`extractor` — Backend)**
   - Extracts normalized `ExtractedDocument` payloads (title, headings, table of contents, sections/pages, spreadsheet sheet names/headers/sample rows, metadata, char counts, `needs_ocr` flag).
   - Extracts content from all pages where practical; does not assume the first page represents the entire document.
   - Implements an intelligent multi-region sampling strategy (cover/title, headings/TOC, representative middle/end sections) when context limits require it.
5. **OCR Engine (`ocr` — Backend)**
   - Invoked when a PDF has no extractable text layer (or below a configurable character-per-page threshold).
   - Renders PDF pages to raster images and runs **Tesseract OCR** locally (starting with English `eng`, extensible language-pack architecture including Malayalam `mal`), preserving the original scanned document.
6. **Pattern-Based Naming Engine (`pattern_engine` — Backend)**
   - Pure deterministic token-based engine independent of AI.
   - Supported tokens: `{title}`, `{subject}`, `{course_code}`, `{module}`, `{part}`, `{date}`, `{doc_type}`, `{institution}`.
   - Default template: `{course_code} {module} {part} {title}` with missing tokens omitted cleanly.
   - Enforces naming rules: no underscores, readable spaces, commas for multiple topics, preserve meaningful identifiers, avoid redundant words, preserve original extension.
7. **Local AI Integration (`ai_client` — Backend)**
   - Modular `AiProvider` trait with an `OllamaProvider` implementation over `http://127.0.0.1:11434`.
   - Sends structured prompt + extracted content and requests JSON-schema constrained output.
   - Validates and sanitizes AI output; never executes filesystem actions.
8. **Filename Validator (`validator` — Backend)**
   - Enforces Windows naming rules: invalid characters (`< > : " / \ | ? *`, ASCII 0–31), reserved device names (`CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`), trailing spaces/dots, max component (255 chars) and path length checks, extension preservation, and destination collision detection.
9. **Safe Windows Filesystem Operations (`fs_ops` — Backend)**
   - Native Rust `std::fs` / Windows API operations.
   - Pre-flight checks: source exists, destination does not exist (**strict blocking** — never overwrite, never auto-suffix, display conflicting filename and require user edit + re-approval), file not locked, write permission present.
   - Computes SHA-256 hash before and after rename to verify document contents are unmodified.
   - Atomic rename within same volume; explicit error mapping for `PermissionDenied`, `SharingViolation` / locked file, `AlreadyExists`, and long paths.
10. **Local Persistence (`storage` — Backend SQLite)**
    - Stores app settings (Ollama endpoint/model, active naming pattern, UI split ratio, OCR settings) and optional rename/duplicate-decision audit records (no cloud sync).
11. **Duplicate Identification & Comparison (`duplicates` — Backend + Comparison UI)**
    - **Exact Duplicate Detector**: Computes SHA-256 hashes (reusing the `fs_ops` hashing utility) during discovery/queue loading to group byte-for-byte identical files regardless of filename or extension. Operates deterministically with zero AI dependency.
    - **Content-Similarity Detector**: Reuses `extractor` output (`ExtractedDocument` normalized text, headings, and structural fingerprints such as shingles/MinHash or TF-IDF cosine similarity) to flag content-similar pairs across different formats, layouts, or filenames. Distinctly tagged as `ContentSimilar` (never `ExactDuplicate`).
    - **Advisory AI Comparison**: Calls `ai_client` with a structured comparison prompt when a pair is reviewed:
      - For `ContentSimilar`: evaluates content completeness, readability, document quality, OCR quality, formatting, metadata, and meaningful filename; returns `preferred: "A" | "B" | "Equal"` + `explanation`.
      - For `ExactDuplicate`: explicitly informs the user that both files have identical byte-for-byte content; AI may advise on filename/location preference only and is prohibited from claiming content-quality superiority.
    - **Side-by-Side Comparison View (Frontend)**: Reuses the existing `viewer` registry in both Left Panel (File A: filename, path, navigable viewer) and Right Panel (File B: filename, path, navigable viewer), paired with an advisory banner and explicit `Keep File A` / `Keep File B` / `Keep Both` decision controls. Zero-deletion invariant enforced: decisions only mark queue disposition without deleting or overwriting any file.

---

## 3. Technology Stack Evaluation

| Layer | Proposed | Evaluation & Notes |
|---|---|---|
| Desktop | **Tauri 2** | Lightweight on Windows (uses system WebView2), strong Rust IPC, native Windows API access, small binary footprint compared to Electron. |
| Frontend | **React + TypeScript + Modern CSS** | Ideal for resizable two-panel layout, format-specific viewer components, and strict state rendering. |
| Backend | **Rust** | Safe, fast native Windows filesystem operations, SQLite (`rusqlite`), HTTP client (`reqwest`), and Windows API access (including native Windows OCR). |
| Local AI | **Ollama** | Standard local HTTP API (`/api/chat` with `format` JSON schema), easy model management, local-only execution. Abstracted behind `AiProvider` trait. |
| Storage | **SQLite** | Embedded, zero-config local persistence for settings and naming patterns. |

### Document Rendering & Extraction Matrix (Compatibility & Challenges)

| Format | Rendering (Left Panel) | Content Extraction (Backend) | Known Challenges & Mitigations |
|---|---|---|---|
| **PDF** | **PDF.js** (canvas + text layer, page navigation, zoom) | Rust PDF text extractor (`pdf-extract` / `lopdf` or `pdfium-render`) | Scanned PDFs have no text layer -> detect low text density and trigger OCR. |
| **Scanned PDF** | **PDF.js** renders page images visually | Local OCR on rendered page images (Windows Media.Ocr or Tesseract) | Slow on large scanned PDFs -> OCR first N representative pages + user-selectable range, with progress indicator. |
| **XLS / XLSX** | **SheetJS (`xlsx`)** + custom React grid with worksheet tabs | Rust (`calamine`) for fast native XLS/XLSX/ODS/CSV sheet, header, and cell extraction | Merged cells, formulas, huge sheets -> render/extract bounded rows/cols with sheet navigation; evaluate cached formula values. |
| **CSV** | **SheetJS** or PapaParse + React virtualized grid | Rust `csv` crate (UTF-8 / encoding detection) | Delimiter detection (comma/semicolon/tab) and large files -> stream preview + sampled extraction. |
| **DOCX** | **`docx-preview`** | Rust ZIP/XML parser (`docx-rs` or direct `word/document.xml` + `docProps`) | Complex tables/headers/footers -> `docx-preview` preserves layout well; XML parser extracts headings, styles, and core properties cleanly. |
| **TXT** | Native React monospace/clean text viewer | Direct UTF-8/UTF-16/CP1252 decoded read in Rust | Encoding detection (BOM / fallback) and very large files -> chunked/virtualized rendering. |
| **RTF** | HTML-converted preview or structured RTF viewer | Dedicated Rust RTF parser / converter | Embedded images/complex RTF tables -> **Candidate: LibreOffice headless** conversion to PDF/HTML if native RTF fidelity is insufficient. |
| **DOC / PPT** (Legacy binary) | **Challenge**: No reliable pure-JS browser renderer for legacy `.doc` / `.ppt` binary formats | **Challenge**: Binary OLE2 format | **Recommended**: Detect LibreOffice (`soffice --headless --convert-to pdf`) for high-fidelity in-app rendering via PDF.js + extraction. If LibreOffice is absent, honestly report limited/unsupported preview rather than faking support. |
| **PPTX** | Dedicated PPTX-to-HTML/SVG viewer OR LibreOffice headless -> PDF.js | Rust ZIP/XML (`ppt/slides/slide*.xml`) | Pure-JS PPTX renderers often break SmartArt/charts/fonts. Evaluating `pptxtohtml`/custom SVG vs. LibreOffice -> PDF.js for highest visual fidelity. |

---

## 4. Hardware & Local AI Strategy

### 4.1 Observed Development Machine Hardware
- **CPU**: 11th Gen Intel Core i5-11300H (4 cores / 8 threads @ 3.10 GHz)
- **System RAM**: 8 GB (~7.69 GiB usable)
- **GPU**: NVIDIA GeForce RTX 3050 Laptop GPU (**4 GB VRAM**) + Intel Iris Xe
- **Disk**: ~459 GiB free on `C:`

### 4.2 Hardware Constraints & Model Benchmarking Plan
- **Minimum Development Target**: Intel Core i5-11300H, 8 GB RAM, NVIDIA RTX 3050 Laptop GPU (4 GB VRAM).
- With **4 GB VRAM** and **8 GB system RAM**, 7B–8B models exceed VRAM and cause severe system RAM paging alongside Windows + WebView2 + document viewers. Avoid unnecessary background memory consumption.
- **Required Phase 4 Benchmark**: Evaluate both **`qwen2.5:1.5b` (Q4_K_M)** and **`qwen2.5:3b` (Q4_K_M)** on actual VRAM/RAM usage, inference speed, and structured filename prediction accuracy before selecting the default model. Do not automatically choose the larger model.

### 4.3 Structured AI Output Contract
Ollama `/api/chat` will be called with `format` JSON Schema requiring:
```json
{
  "subject": "string",
  "document_type": "string",
  "title": "string",
  "date": "string | null",
  "identifiers": ["string"],
  "suggested_filename": "string",
  "confidence_notes": "string"
}
```
The backend post-processes `suggested_filename` through the Naming Rules sanitizer (spaces instead of underscores, strip invalid chars, enforce length, re-attach original extension).

---

## 5. Sequential Processing State Machine

```text
  [Idle] --(Select Files/Folder)--> [QueueLoaded]
                                         |
                                         v
                                  [LoadingDocument]
                                  (Render + Extract + OCR if needed)
                                         |
                          +--------------+--------------+
                          |                             |
                    (Extraction OK)              (Extraction Failed)
                          |                             |
                          v                             v
                  [AnalyzingWithAI]              [ReadyForDecision]
                  (Pattern + AI + Validate)      (Pattern/Custom only, error shown)
                          |                             |
                          +--------------+--------------+
                                         |
                                         v
                                 [ReadyForDecision]
                                 (User views Left, edits/picks Right)
                                    /          \
                   (Approve & Rename)          (Discard / Skip)
                          |                          |
                          v                          v
                  [RenamingFile]              [Skipped]
                  (Native Rust FS)               |
                    /          \                 |
              (Success)     (FS Error)           |
                  |             |                |
                  v             +--> [ReadyForDecision] (Show error, stay on doc)
             [Renamed]                           |
                  \                              /
                   +------------+---------------+
                                |
                                v
                     (More items in queue?)
                       /               \
                    (Yes)              (No)
                      |                 |
                      v                 v
              [LoadingDocument]   [QueueComplete]
```

**Critical Invariant**: Transitions out of `ReadyForDecision` to the next document **only** occur on explicit user action (`Approve & Rename` succeeding, or `Discard / Skip`).

---

## 6. Two-Panel UI Structure

- **Top Toolbar**: File/Folder selection buttons (`Select File`, `Select Files`, `Select Folder`), Queue indicator (`Document 3 of 42`), Ollama status badge, Settings button (Pattern config, Model selection).
- **Left Panel (Document Viewer, ~60–65% default width, resizable)**:
  - Format-appropriate viewer (PDF canvas, Spreadsheet grid with sheet tabs, DOCX layout, Slide viewer, Text viewer).
  - Viewer controls (Page/Slide prev/next, Zoom, Sheet selector, OCR indicator if scanned).
- **Right Panel (Filename Generation, ~35–40% default width, resizable)**:
  - **A. Existing Filename**: Read-only display of name + extension + folder path.
  - **B. Option 1 — Pattern-Based**: Selectable radio/card + editable input + live preview with extension.
  - **C. Option 2 — AI-Predicted**: Selectable radio/card + editable input + AI status/error/retry button + extracted context summary.
  - **D. Option 3 — Custom**: Selectable radio/card + free-form editable input (never overwritten by auto-suggestions).
  - **Validation & Collision Banner**: Real-time feedback (invalid chars, duplicate destination, path length).
  - **Action Footer**: `Discard & Skip` (secondary) and `Approve & Rename` (primary).
