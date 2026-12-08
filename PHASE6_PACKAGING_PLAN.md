# PHASE6_PACKAGING_PLAN.md — Windows x64 Packaging & Distribution Plan

**Date**: 2026-11-30  
**Target Platform**: Windows 10/11 x64 (`x86_64-pc-windows-msvc`)  
**Application Identity**:
- **Product Name**: `AI Document Renamer`
- **Identifier**: `com.aidocumentrenamer.app`
- **Version**: `0.1.0`
- **Icons**: `src-tauri/icons/icon.ico`, `src-tauri/icons/icon.png`

---

## 1. Distribution Format Evaluation

| Format | Evaluation | Recommendation |
|---|---|---|
| **NSIS Installer (`.exe`)** | Configured in `tauri.conf.json` (`"targets": ["nsis"]`, `"installMode": "currentUser"`). Installs per-user into `%LOCALAPPDATA%` without requiring administrator privileges, creates Start Menu and Desktop shortcuts, and supports clean upgrades/uninstalls. | **Approved Primary V1 Target** — Simplest, lowest-friction Windows x64 distribution. |
| **MSI Installer (`.msi`)** | Removed from V1 `bundle.targets` because WiX MSI defaults to per-machine (`Program Files`, admin elevation) and per-user MSI cannot be verified on this PC. | **Deferred (Not in V1)** |
| **Portable `.zip` / `.exe`** | Not claimed as supported yet. Requires runtime verification of WebView2, relative resource paths, and portable AppData SQLite behavior in an isolated environment before claiming support. | **Not Claimed (Deferred)** |

---

## 2. Dependency Handling Policy (No Unapproved Bundling)

| Dependency | Strategy | Behavior When Missing |
|---|---|---|
| **Microsoft Edge WebView2** | `webviewInstallMode: "downloadBootstrapper"` in `tauri.conf.json`. | Installer checks for WebView2 Runtime (`158.0.4370.45` verified on dev PC) and prompts/bootstraps if absent rather than failing silently. |
| **LibreOffice (`soffice`)** | **Optional / Unbundled**. Detected via `find_libreoffice_executable()`. | Exposed in `SystemInfo.libreofficeAvailable`. DOC/PPT/PPTX/RTF conversion uses headless `--headless --norestore` without GUI; if absent, returns `ConverterError::LibreOfficeNotFound` clearly. |
| **Tesseract OCR** | **Optional / Unbundled**. Detected via `find_tesseract_executable()`. | Exposed in `SystemInfo.tesseractAvailable`. Defaults to `eng`, extensible to `mal`/`eng+mal`; reports missing binary or `.traineddata` clearly while keeping non-OCR formats usable. |
| **Local Ollama + Models** | **Optional / Unbundled**. Detected via `check_ollama_status_cmd` (`127.0.0.1:11434`). | Pattern-based and Custom filename options remain 100% usable when Ollama or models (`qwen2.5:1.5b` / `qwen2.5:3b`) are unavailable. |

---

## 3. Installer & Uninstall Safety Policy
- **Privileges**: `installMode: "currentUser"` — requires **no administrator elevation**.
- **User Documents**: Installer/uninstaller never touches user document folders.
- **Application Data (`%APPDATA%\com.aidocumentrenamer.app\ai_document_renamer.sqlite3`)**: SQLite settings database is preserved across upgrades and uninstalls by default so user naming patterns and preferences are not silently destroyed.
- **Temporary Files**: LibreOffice (`ai_doc_renamer_lo_*`) and Tesseract (`ai_doc_renamer_ocr_*`) temp directories use RAII `Drop` cleanup.

---

## 4. Windows Code Signing Procedure (Future Release)
- **Unsigned Limitation**: Unsigned `.exe`/`.msi` installers trigger Windows Smart App Control (`os error 4551`) and SmartScreen warnings on locked-down systems.
- **Signing Procedure (When Ready for Distribution)**:
  1. Obtain an Authenticode EV or trusted CA code-signing certificate (no self-signed/untrusted keys).
  2. Sign both the compiled `ai-document-renamer.exe` and the generated NSIS/MSI installer via `signtool.exe sign /fd SHA256 /tr <RFC3161-timestamp-url> /td SHA256`.
  3. Verify with `signtool.exe verify /pa`.
