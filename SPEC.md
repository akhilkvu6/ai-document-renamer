# SPEC.md — AI Document Renamer

## 1. Product Overview

**AI Document Renamer** is a local-first Windows desktop application designed to read documents, display them inside the application, extract and understand their actual contents using a locally running AI model, generate meaningful filename suggestions, and allow the user to review, edit, approve, or discard/skip renaming each document **individually and sequentially**.

This is **not** a conventional bulk file-renaming utility and **never** performs automatic bulk renaming.

---

## 2. Core Functional Requirements

### 2.1 File & Folder Selection
- **FR-01**: Select a single individual file.
- **FR-02**: Select multiple individual files.
- **FR-03**: Select an entire folder.
- **FR-04**: Recursively discover and enqueue supported documents inside selected folders and subfolders.
- **FR-05**: Maintain a sequential processing queue of discovered files; display queue progress (e.g., current index / total count) without skipping ahead automatically.

### 2.2 In-App Document Viewer (Left Panel)
- **FR-06**: Render the currently active document inside the application without requiring external applications.
- **FR-07**: Preserve original document layout as closely as possible.
- **FR-08**: Support page/section/worksheet navigation appropriate to the document format.
- **FR-09**: Support the initial format set:
  - `PDF` (native text PDFs and scanned/image-based PDFs)
  - `XLS`, `XLSX` (spreadsheet-style viewer with worksheet tab navigation)
  - `DOC`, `DOCX` (document layout preview)
  - `PPT`, `PPTX` (presentation slide preview and navigation)
  - `TXT` (native text viewer)
  - `CSV` (spreadsheet grid viewer)
  - `RTF` (formatted document preview)
- **FR-10**: Explicitly report unsupported or unrenderable files rather than pretending a format is supported.
- **FR-11**: Design the viewer registry/architecture to be extensible for future formats.

### 2.3 Content Extraction & OCR
- **FR-12**: Separate document content extraction from document rendering.
- **FR-13**: Extract meaningful text and structural context (titles, headings, chapters, dates, identifiers, worksheet names, column headers, key cell data) rather than only the first page or first few lines.
- **FR-14**: Apply a structured content-sampling/chunking strategy for large documents so key sections across the document are represented within the AI model's context budget.
- **FR-15**: Detect scanned/image-only PDFs (or pages lacking a text layer) and run local **Tesseract OCR** (starting with English `eng`, extensible for additional languages including Malayalam `mal`) to extract readable text before AI analysis, while preserving the original scanned document.

### 2.4 Local AI Understanding & Filename Prediction
- **FR-16**: Communicate over local HTTP with a locally running AI runtime (proposed: **Ollama**).
- **FR-17**: Never silently fall back to any cloud AI service.
- **FR-18**: Send extracted document content to the local AI model and request **structured output** (JSON schema) containing extracted metadata/context and a predicted filename.
- **FR-19**: Ground predictions strictly in extracted document content (subject, title, headings, document type, relevant dates, module numbers, course codes, document identifiers); do not invent unsupported details or base predictions solely on the existing filename.
- **FR-20**: Handle missing AI runtime, unavailable model, timeouts, and malformed AI responses gracefully with clear user-facing errors while still allowing Pattern-based or Custom renaming.

### 2.5 Right Panel — Filename Generation & User Control
Display the following for the current document:
- **FR-21 (A. Existing Filename)**: Display the original filename and extension (read-only reference).
- **FR-22 (B. Option 1 — Pattern-Based)**: Generate a filename using a configurable token-based naming-pattern engine, independent of the AI model.
  - Initial supported tokens: `{title}`, `{subject}`, `{course_code}`, `{module}`, `{part}`, `{date}`, `{doc_type}`, `{institution}`.
  - Default pattern: `{course_code} {module} {part} {title}`.
  - Missing tokens must be omitted cleanly without leaving extra spaces or dangling separators.
  - Editable/selectable by the user.
- **FR-23 (C. Option 2 — AI-Predicted)**: Display the filename predicted by the local AI model from document contents. Editable/selectable by the user.
- **FR-24 (D. Option 3 — Custom)**: Provide an editable input field for manual filename entry. Custom input must never be overwritten by automatic suggestions.
- **FR-25**: Preserve the original file extension across all options.

### 2.6 Naming Rules
- **FR-26**: Readable filenames using spaces instead of underscores (no underscores).
- **FR-27**: Preserve original file extension.
- **FR-28**: Avoid unnecessarily long filenames and redundant filler words; use commas when separating multiple topics.
- **FR-29**: Do not invent academic or document classifications not supported by the content.
- **FR-30**: Preserve meaningful dates, module numbers, course codes, and document identifiers found in content.
- **FR-31**: Enforce Windows filename compatibility (invalid character removal/rejection, reserved device names, trailing dots/spaces, path length awareness).

### 2.7 Sequential Approval Workflow (Critical)
- **FR-32**: Process documents strictly one at a time in queue order:
  1. Load selected documents into queue.
  2. Open first/current document.
  3. Display document in Left Panel.
  4. Extract content (and OCR if needed).
  5. Send extracted content to local AI.
  6. Generate Pattern-based filename and AI-predicted filename.
  7. Display Existing, Pattern-based, AI-predicted, and Custom options in Right Panel.
  8. User selects/edits a filename OR chooses to discard/skip.
  9. Rename the actual Windows file **only** upon explicit user approval (e.g., "Approve & Rename").
  10. Advance to the next document only after the user's decision.
  11. Repeat until queue completes.
- **FR-33**: Never automatically advance or rename without explicit user action.

### 2.8 Safe Windows Filesystem Operations
- **FR-34**: Perform all filesystem operations natively in the Rust backend (never via AI or Python scripts).
- **FR-35**: Validate Windows-invalid characters (`< > : " / \ | ? *`, control chars), reserved names (`CON`, `PRN`, `AUX`, `NUL`, `COM1`-`COM9`, `LPT1`-`LPT9`), trailing dots/spaces, and path lengths.
- **FR-36**: Enforce **strict blocking** on duplicate/existing destination filenames: never overwrite existing files, never automatically rename to another name, display the conflicting filename, let the user manually edit the destination filename, and require explicit approval again.
- **FR-37**: Handle locked files, insufficient permissions, and long paths gracefully with clear error reporting.
- **FR-38**: Preserve original file contents (verified via SHA-256 hash comparison before and after rename) and never delete documents as part of renaming.

### 2.9 Duplicate Identification & Side-by-Side Comparison (Approved Scope Amendment)
- **FR-39 (Exact Duplicate Detection)**: Compute SHA-256 hashes during discovery/processing to detect byte-for-byte identical files across selected files and recursive folders, regardless of filename or extension. Must work reliably even when the local AI model is unavailable.
- **FR-40 (Content-Similar Document Detection)**: Compare extracted text and document structure (reusing the existing extraction engine) to identify documents with the same or overlapping material despite different formatting, filenames, or formats. Clearly distinguish content-similar pairs from exact duplicates and never automatically classify similar documents as identical.
- **FR-41 (Side-by-Side Comparison Interface)**: When a duplicate or content-similar pair is reviewed, display both documents inside the application using the existing format-appropriate internal viewers:
  - **Left Panel**: File A — original filename, file location, and navigable in-app document viewer.
  - **Right Panel**: File B — original filename, file location, and navigable in-app document viewer.
- **FR-42 (Advisory AI Preference)**: Use the local AI model to recommend a preferred copy when meaningful differences exist, evaluating content completeness, readability, document quality, OCR quality, formatting, metadata, and meaningful filename, and display an explanation.
  - For **exact duplicates**, explicitly indicate that both files have identical content; the AI may recommend which filename or location is preferable, but must **never** claim one copy has better content quality.
  - The AI recommendation is strictly **advisory**.
- **FR-43 (User Decision & Zero-Deletion Policy)**: Present explicit user choices: **Keep File A**, **Keep File B**, or **Keep Both**.
  - Never automatically delete or overwrite a document, and never trigger deletion simply by choosing a preferred copy.
  - Preserve the zero-deletion policy; any later quarantine or removal action requires separate explicit user approval.
  - Does not alter the existing sequential filename-generation workflow.

---

## 3. Non-Functional Requirements

- **NFR-01 (Privacy, Offline & No-Account Operation)**:
  - 100% local execution for document processing, OCR, AI inference (local Ollama), file renaming, duplicate identification, and SQLite storage.
  - **No Login / No Account**: Never require user registration, email, password, Google/Microsoft sign-in, online account creation, cloud authentication, or subscription activation.
  - **Network Restrictions**: Never transmit document contents, filenames, extracted text, OCR results, or personal files to external servers. Internet access is only used manually outside normal operation (e.g., downloading the app, dependencies, OCR language packs, or AI models).
  - **First-Launch Experience**: Launch directly into the main two-panel application interface with no login screen, registration screen, account setup wizard, or mandatory online activation.
- **NFR-02 (UI/UX)**: Minimal, modern light theme; white background, clean typography, subtle grey borders, rounded corners, clear visual hierarchy, resizable Left/Right panels, no excessive animations or clutter.
- **NFR-03 (Modularity)**: Strict separation of concerns across discovery, rendering, extraction, OCR, pattern engine, AI client, validation, queue state machine, and filesystem operations.
- **NFR-04 (Persistence)**: Local SQLite storage for application settings, naming patterns, and session/audit state as needed (without altering core scope).

---

## 4. Explicit Out-of-Scope Constraints

- No automatic bulk renaming.
- No automatic duplicate deletion or automatic bulk duplicate removal.
- No cloud AI fallback or external API calls.
- No automatic file classification, tagging, or folder organization/moving.
- No unrelated file-management features (bulk copy, archive, etc.).
- No dummy implementations or placeholder viewers presented as complete.
