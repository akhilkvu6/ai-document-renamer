# PHASE6_2_CONFIGURATION_REPORT.md — V1 Installer Configuration Finalization

**Date**: 2026-11-30  
**Scope**: Finalization of V1 Windows x64 installer configuration (`src-tauri/tauri.conf.json`). No installers generated, no releases published, no Windows security settings altered.

---

## 1. Finalized V1 Installer Decisions
1. **Primary V1 Installer (`NSIS` only)**:
   - Updated `src-tauri/tauri.conf.json` `bundle.targets` from `["nsis", "msi"]` to `["nsis"]`.
   - Configured `"installMode": "currentUser"` (per-user `%LOCALAPPDATA%` installation, **no administrator privileges required**).
   - Identity: `productName: "AI Document Renamer"`, `identifier: "com.aidocumentrenamer.app"`, `version: "0.1.0"`, `icons/icon.ico`, `icons/icon.png`.
   - Shortcuts: Tauri's NSIS template creates a per-user Start Menu shortcut (`AI Document Renamer`) and supports Desktop shortcut creation during interactive install.
2. **MSI Deferred**:
   - Removed `"msi"` from V1 `bundle.targets` because WiX MSI defaults to per-machine (`Program Files`, admin elevation) and per-user MSI installation cannot be verified on the blocked primary PC. MSI is formally deferred.
3. **WebView2 Bootstrapper**:
   - Retained `"webviewInstallMode": { "type": "downloadBootstrapper" }` (not bundled).
   - **Online install (when missing)**: Downloads Microsoft's Evergreen WebView2 Bootstrapper.
   - **Offline install (when present)**: Succeeds on Windows 11 and updated Windows 10 where WebView2 is pre-installed.
   - **Limitation**: Offline legacy Windows 10 machines lacking WebView2 require installing Microsoft Edge WebView2 Runtime beforehand.
4. **Application Data & Uninstall Safety**:
   - Upgrades replace application binaries while preserving `%APPDATA%\com.aidocumentrenamer.app\ai_document_renamer.sqlite3` (settings, naming patterns, Ollama/OCR preferences).
   - Uninstalling removes application binaries and shortcuts while **preserving** `%APPDATA%\com.aidocumentrenamer.app\ai_document_renamer.sqlite3` by default (never silently deleting user-created data). User documents are **never** modified or deleted.

---

## 2. Verification Results
- `npx.cmd tsc --noEmit`: **PASSED** (0 errors)
- `npm.cmd run build`: **PASSED** (50 modules, `4.87s`)
- `cargo fmt --check`: **PASSED** (exit code 0)
- `cargo test --no-run` (with `vcvars64.bat`): **PASSED** (`22.65s`, `tauri.conf.json` context validated)
- Installer generation, signing, installation, upgrade, uninstall, and runtime verification remain **PENDING / BLOCKED** on primary PC (`os error 4551`) for an approved isolated Windows environment.
