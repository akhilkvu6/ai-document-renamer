# PROJECT_RULES.md — Non-Negotiable Implementation Rules

1. **Sequential Approval Only**: Bulk selection means loading multiple files into a sequential queue. It **never** means automatic bulk renaming. The active document must not be replaced until the user explicitly approves a rename or discards/skips it.
2. **Local-First AI & Zero-Account Policy**: All AI inference, OCR, document processing, duplicate detection, and renaming must run locally (Ollama over localhost HTTP). The application must **never** silently fall back to cloud AI services, **never** require login/registration/email/OAuth/cloud activation, **never** transmit user document data to external servers, and must open directly into the main application interface on first launch.
3. **Content-Grounded Predictions**: AI filename predictions must be derived from extracted document content and structured JSON output—never solely from the existing filename, and never inventing unsupported classifications or metadata.
4. **Independent Naming Engines**:
   - The Pattern-based engine and AI-prediction engine must remain independent.
   - The AI must not override the predefined naming pattern.
   - The Custom filename field must never be overwritten by automatic suggestions.
5. **Native Filesystem Safety**:
   - Only the native Rust backend may perform Windows filesystem operations.
   - Never use an AI model or Python scripts to rename Windows files.
   - Enforce **strict blocking** on destination collisions: never overwrite an existing file, never automatically rename to a suffixed name, display the conflicting filename, let the user edit, and require approval again.
   - Never delete a document during renaming.
   - Verify content integrity via SHA-256 hash comparison before and after renaming.
   - Validate Windows filename rules, path lengths, locks, and permissions before/during rename.
6. **Honest Format Support & Optional LibreOffice**:
   - Rendering and extraction are separate responsibilities. Do not claim a file format is supported unless its contents can actually be rendered inside the app and extracted for analysis. No placeholder viewers as final implementations.
   - LibreOffice headless (`soffice`) may be used as an optional internal converter for `.doc`, `.ppt`, `.pptx`, and `.rtf` when installed, without opening the LibreOffice GUI, without modifying originals, and without bundling LibreOffice into V1.
7. **Synthetic Test Data Only**: Never use personal/existing files on the user's device for testing or verification. Always create isolated synthetic test files inside the project's test fixtures directory.
8. **Strict Scope Control**: Do not add unrequested features (e.g., folder auto-organization, cloud sync, bulk auto-rename, generic file-manager operations).
9. **Technology Stack Discipline**: Approved stack is **Tauri 2 + React + TypeScript + Modern CSS + Rust + Ollama + SQLite + Tesseract OCR**. Do not alter the stack without documenting the concrete technical limitation/advantage and obtaining explicit user approval.
10. **Modular Architecture**: Keep file discovery, rendering, extraction, OCR, duplicate detection/comparison, pattern generation, AI integration, validation, queue state machine, and filesystem operations decoupled behind clear interfaces. Do not place all logic in a single file, and do not create duplicate document-processing engines.
11. **Zero-Deletion & Duplicate Control**: Never automatically delete or overwrite documents during duplicate detection or comparison. Choosing a preferred copy (`Keep File A`, `Keep File B`, `Keep Both`) is strictly user-driven and advisory-guided; any later quarantine or removal requires separate explicit user approval. Exact duplicates must be identified via SHA-256 independently of AI availability, and content-similar documents must never be mislabeled as exact duplicates.
12. **Documentation Consistency**: Keep `SPEC.md`, `PROJECT_RULES.md`, `ARCHITECTURE.md`, `PROJECT_STATUS.md`, `TASKS.md`, `CHANGELOG.md`, and `TESTING.md` synchronized whenever requirements or architectural decisions change.
