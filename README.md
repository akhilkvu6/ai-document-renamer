# AI Document Renamer

A **100% local-first Windows desktop application** that reads documents in-app, understands their actual contents using a locally running AI model (Ollama), and lets you review, edit, and explicitly approve renaming **one document at a time**.

- **No login, no account, no cloud AI, no telemetry** — opens directly into the main workspace.
- **No automatic bulk renaming** — bulk/recursive selection loads a sequential queue; every rename requires explicit user approval.
- **Zero-deletion policy** — never deletes or silently overwrites files (strict destination collision blocking + SHA-256 before/after integrity verification).

---

## Core Features

1. **In-App Document Viewer (Left Panel)**
   - **PDF** (via PDF.js) & **Scanned PDF** (via local Tesseract OCR: `eng`, extensible to `mal`)
   - **XLS / XLSX / CSV** (via SheetJS with worksheet tabs)
   - **DOCX** (via `docx-preview`)
   - **TXT** (native viewer)
   - **DOC / PPT / PPTX / RTF** (via optional unbundled headless LibreOffice conversion)
2. **Three Filename Options (Right Panel)**
   - **Option 1 — Pattern-Based**: Independent token engine (`{course_code} {module} {part} {title}` default; supports `{title}`, `{subject}`, `{course_code}`, `{module}`, `{part}`, `{date}`, `{doc_type}`, `{institution}`).
   - **Option 2 — AI-Predicted**: Local Ollama structured JSON prediction grounded in extracted content and OCR text.
   - **Option 3 — Custom**: Manual entry (never overwritten by automatic suggestions).
3. **Duplicate Identification & Side-by-Side Comparison**
   - **Exact Duplicates**: SHA-256 byte-for-byte detection (works even when Ollama is offline).
   - **Content-Similar Documents**: Extracted text/structure similarity detection (distinct from exact duplicates).
   - **Side-by-Side Comparison**: File A vs File B internal viewers, advisory AI recommendation, and non-destructive `Keep File A` / `Keep File B` / `Keep Both`.

---

## Tech Stack

- **Desktop**: Tauri 2 (Windows x64, NSIS `currentUser` installer)
- **Frontend**: React 19, TypeScript, Vite, Modern CSS
- **Backend**: Rust (`rusqlite`, `sha2`, `walkdir`, `calamine`, `lopdf`, `zip`, `quick-xml`, `csv`, `ureq`)
- **Local AI**: Ollama (`http://127.0.0.1:11434` / `localhost` only)
- **Local Storage**: SQLite

---

## Project Structure

```text
.
├── .github/workflows/       # Windows CI build, test, and NSIS packaging workflow
├── docs/reports/            # Phase 3–6 audit, remediation, QA, and release reports
├── src/                     # React + TypeScript frontend
│   ├── components/
│   │   ├── viewers/         # PDF.js, SheetJS, docx-preview, Text viewers
│   │   ├── DuplicateComparisonView.tsx
│   │   ├── DocumentViewerPanel.tsx
│   │   ├── FilenamePanel.tsx
│   │   ├── SettingsModal.tsx
│   │   └── TopToolbar.tsx
│   ├── services/            # Typed Tauri IPC wrappers
│   └── types/               # Shared TypeScript interfaces
├── src-tauri/               # Rust backend & Tauri 2 configuration
│   └── src/
│       ├── ai_client/       # Local-only Ollama HTTP client & duplicate advisor
│       ├── converter/       # Optional headless LibreOffice converter
│       ├── discovery/       # File & recursive folder discovery
│       ├── duplicates/      # Content-similarity detector & decisions
│       ├── extractor/       # Multi-format content extraction & large-doc sampler
│       ├── fs_ops/          # Safe native Windows rename + SHA-256 verification
│       ├── hashing/         # Streamed SHA-256 utility
│       ├── ocr/             # Local Tesseract OCR adapter
│       ├── pattern_engine/  # Independent token-based naming engine
│       ├── queue/           # Sequential processing state machine
│       ├── storage/         # Local SQLite settings persistence
│       └── validator/       # Windows filename & strict collision validation
├── SPEC.md                  # Product requirements
├── PROJECT_RULES.md         # Non-negotiable engineering & safety rules
├── ARCHITECTURE.md          # System architecture & data flow
├── PROJECT_STATUS.md        # Current phase & verification status
├── TASKS.md                 # Phased roadmap
├── TESTING.md               # Test strategy & verification matrix
└── CHANGELOG.md             # Version & phase change history
```

---

## Development & Build Commands

```powershell
# Frontend type check & production bundle
npx tsc --noEmit
npm run build

# Rust formatting & unit tests (requires MSVC x64 Build Tools on Windows)
cd src-tauri
cargo fmt --check
cargo test --no-fail-fast

# Build V1 Windows x64 NSIS installer
npm run tauri build -- --bundles nsis
```

### Optional Runtime Dependencies
- **Ollama**: Local AI predictions & advisory duplicate recommendations (`ollama serve`). Pattern-based and Custom renaming work without Ollama.
- **Tesseract OCR**: Scanned PDF text extraction (`eng` default, extensible to `mal`).
- **LibreOffice**: Headless preview/conversion for legacy `.doc`, `.ppt`, `.pptx`, and `.rtf` layouts.
