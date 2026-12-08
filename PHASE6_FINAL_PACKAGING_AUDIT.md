# PHASE6_FINAL_PACKAGING_AUDIT.md — Read-Only Packaging Configuration Audit

**Audit Date**: 2026-11-30  
**Audit Mode**: Strictly read-only inspection (no code modified, no installers generated, no releases published, no Windows security settings altered).

---

## 1. NSIS and MSI Configuration Audit (Updated Phase 6.2 — 2026-11-30)

- **Source File**: `src-tauri/tauri.conf.json` (`#L1-L44`)
- **Targets**: `bundle.active: true`, `bundle.targets: ["nsis"]` (`#L28-L29`). `"msi"` was removed in Phase 6.2 and formally deferred because WiX MSI defaults to per-machine (`Program Files`) and per-user MSI cannot be verified on the blocked primary PC.
- **Scope**:
  - **NSIS (`bundle.windows.nsis`, `#L38-L41`)**: Configured with `"installMode": "currentUser"` (per-user install in `%LOCALAPPDATA%`, no administrator UAC prompt required) and `"displayLanguageSelector": false`.
- **Identity, Icons, Version & Shortcuts**:
  - `productName`: `"AI Document Renamer"` (`#L3`)
  - `version`: `"0.1.0"` (`#L4`, matching `src-tauri/Cargo.toml` and `package.json`)
  - `identifier`: `"com.aidocumentrenamer.app"` (`#L5`)
  - `icon`: `["icons/icon.ico", "icons/icon.png"]` (`#L30`)
  - `publisher`, `shortDescription`, `longDescription` (`#L31-L33`)
  - Start Menu & Desktop shortcuts: Handled by Tauri 2's built-in NSIS/WiX templates (`currentUser` NSIS creates per-user Start Menu and Desktop shortcuts).

---

## 2. WebView2 Audit

- **Configuration**: `bundle.windows.webviewInstallMode.type: "downloadBootstrapper"` (`src-tauri/tauri.conf.json#L35-L37`).
- **Behavior With Internet Access**: During installation, if Microsoft Edge WebView2 Runtime is missing, the installer downloads and runs Microsoft's Evergreen Bootstrapper.
- **Behavior Without Internet Access**: On Windows 11 (and updated Windows 10), WebView2 is already pre-installed (`158.0.4370.45` verified on dev PC), so offline installation succeeds. On an offline legacy Windows 10 PC lacking WebView2, `downloadBootstrapper` cannot fetch the runtime; switching to `"offlineInstaller"` (larger installer) or documenting WebView2 as an offline prerequisite would be needed if offline legacy Windows 10 support is required.
- **Missing Runtime at Launch**: Tauri's `wry` / `webview2-com` surfaces a native Windows error dialog rather than failing silently.

---

## 3. Optional Dependencies Audit

| Dependency | Detection Location | Behavior When Missing | External GUI |
|---|---|---|---|
| **LibreOffice (`soffice`)** | `find_libreoffice_executable()` (`src-tauri/src/converter/mod.rs`), `SystemInfo.libreofficeAvailable` (`src-tauri/src/lib.rs#L164`) | DOC/PPT/PPTX return `ConverterError::LibreOfficeNotFound`; RTF falls back to extracted text (`lib.rs#L180-L191`). Non-Office formats unaffected. | **Never launched** (`--headless --norestore --invisible --nodefault`). |
| **Tesseract OCR** | `find_tesseract_executable()` (`src-tauri/src/ocr/mod.rs`), `SystemInfo.tesseractAvailable` (`src-tauri/src/lib.rs#L165`) | Non-OCR formats unaffected. Missing binary returns `OcrError::TesseractNotFound`; missing `.traineddata` (e.g., `eng`, `mal`) returns `OcrError::MissingLanguageData` at OCR time (note: language packs are not pre-checked at startup). | None (CLI `stdout`). |
| **Local Ollama** | `OllamaProvider::check_status` (`src-tauri/src/ai_client/mod.rs#L174-L250`) | Reports clear offline/missing-model status; Pattern-based and Custom filename options remain 100% usable. | None (localhost HTTP only). |

---

## 4. Uninstallation & Application Data Audit

- **SQLite Location**: `app.path().app_data_dir().join("ai_document_renamer.sqlite3")` (`src-tauri/src/lib.rs#L483-L489`), resolving to `%APPDATA%\com.aidocumentrenamer.app\ai_document_renamer.sqlite3`.
- **Upgrade Behavior**: Upgrading replaces application binaries while preserving `%APPDATA%\com.aidocumentrenamer.app\ai_document_renamer.sqlite3` (settings and naming patterns remain intact).
- **Uninstall Behavior**: Removes installed application binaries and shortcuts; **preserves** user-created SQLite settings in `%APPDATA%\com.aidocumentrenamer.app\` by default (not silently deleted). User documents are **never** touched or deleted.

---

## 5. Portable Distribution Feasibility

- **Assessment**: Partially feasible technically (compiling `ai-document-renamer.exe`), **but not supported or claimed** in V1 because:
  1. `app.path().app_data_dir()` stores SQLite in `%APPDATA%\com.aidocumentrenamer.app\` rather than beside the executable.
  2. Still depends on host WebView2 Runtime and optional host installations of LibreOffice, Tesseract, and Ollama.
  3. Runtime execution is unverified on this PC due to Windows Application Control (`os error 4551`).

---

## 6. Release Verification Status

- **Installer Presence Check**: Verified `src-tauri\target\release\bundle` does **not** exist; **zero installers have been generated**.

| Stage | Status | Notes |
|---|---|---|
| **Configuration (`tauri.conf.json`, `Cargo.toml`)** | **Verified (Static)** | Valid schema, identity, icons, `currentUser` NSIS |
| **Release Compilation (`cargo build --release`)** | **BLOCKED** | `serde_core` `build_script_build` blocked by Windows Application Control (`os error 4551`) |
| **Package Generation (NSIS / MSI)** | **BLOCKED** | `@tauri-apps/cli` `.node` addon blocked by Windows Application Control |
| **Code Signing** | **NOT PERFORMED** | No Authenticode certificate configured |
| **Installation & Upgrade/Uninstall Testing** | **PENDING** | Deferred to isolated Windows verification environment |
| **Desktop Runtime Verification** | **PENDING** | Deferred to isolated Windows verification environment |

---

## Recommendations (For Future Release Execution)
1. **MSI Scope Alignment**: If MSI is distributed alongside NSIS, consider adding `"bundle": { "windows": { "wix": ... } }` or dropping `"msi"` if non-admin `currentUser` installation is strictly preferred.
2. **Isolated Build & Sign Pipeline**: Execute `cargo build --release`, `tauri build`, Authenticode signing (`signtool.exe`), and clean install/upgrade/uninstall tests in an approved isolated Windows 10/11 environment.
