# PHASE4_1_REMEDIATION_REPORT.md — Localhost Security & Duplicate Recommendation Hardening

**Date**: 2026-11-30  
**Scope**: Remediation of only the two approved items from `PHASE4_FINAL_AUDIT.md`. Phase 5 has not started.

---

## 1. Defects & Corrections

### 1. Strict Ollama Endpoint Validation (`src-tauri/src/ai_client/mod.rs`, `src-tauri/Cargo.toml`)
- **Before**: `validate_local_endpoint` used prefix matching (`starts_with("http://127.0.0.1")` / `starts_with("http://localhost")`), which could be bypassed by crafted URLs like `http://localhost.evil.com` or `http://localhost@evil.com`. `ureq::AgentBuilder` also used default redirect behavior.
- **After**:
  - Added `url = "2"` (already present in `Cargo.lock`).
  - `validate_local_endpoint` parses with `url::Url::parse`, requires `scheme() == "http"`, rejects any `username()`/`password()`, rejects any `query()`/`fragment()`, and requires exact `host_str()` matching `Some("127.0.0.1") | Some("localhost")` (rejecting hostname suffixes, external IPs, IPv6, and cloud endpoints).
  - `validate_local_endpoint` is invoked immediately before every HTTP request (`check_status` and `call_ollama_chat`).
  - Both `ureq::AgentBuilder` instances set `.redirects(0)` so HTTP redirects can never forward requests to non-local hosts.
- **Compiled Unit Tests**: `rejects_non_local_cloud_endpoints` covers `http://127.0.0.1:11434`, `http://localhost:11434`, `http://localhost.evil.com`, `http://localhost@evil.com`, `http://127.0.0.1.evil.com`, `https://localhost:11434`, `http://192.168.1.10:11434`, `http://[::1]:11434`, `https://api.openai.com/v1`, `http://user:pass@localhost:11434`, `http://localhost:11434?foo=bar`, and `http://localhost:11434#frag`.

### 2. Exact Duplicate Recommendation Hardening (`src-tauri/src/ai_client/mod.rs`, `src/components/DuplicateComparisonView.tsx`)
- **Before**: `parse_and_validate_duplicate_recommendation` checked a small list of 4 phrases and `DuplicateComparisonView.tsx` displayed `aiRec.explanation` directly without a deterministic exact-duplicate header.
- **After**:
  - In `parse_and_validate_duplicate_recommendation`, when `is_exact_duplicate == true`, Rust deterministically prepends `"Both files are byte-for-byte identical (SHA-256 match); neither has better content quality."` and filters out any LLM content-superiority phrasing (`CONTENT_SUPERIORITY_PHRASES`), keeping filename/location notes separate.
  - In `DuplicateComparisonView.tsx`, when `active.isExact` is true, the advisory bar always displays the deterministic SHA-256 content-equality notice first and labels any AI advice strictly as filename/location preference. `Keep File A`, `Keep File B`, and `Keep Both` remain strictly non-destructive.
- **Compiled Unit Tests**: `rejects_malformed_json_and_enforces_exact_duplicate_rule` tests both exact (`is_exact_duplicate: true`) and non-exact (`is_exact_duplicate: false`) recommendations.

---

## 2. Build & Verification Results (Security-First Plan)
| Check | Stage / Result | Notes |
|---|---|---|
| `npx.cmd tsc --noEmit` | **PASSED** | Zero TypeScript errors |
| `npm.cmd run build` | **PASSED** | 50 modules transformed (`2.90s`) |
| `cargo fmt --check` | **PASSED** | Rust formatting verified (exit code 0) |
| `cargo test --no-run` (with `vcvars64.bat`) | **PASSED** | **Compiled successfully** & **test binaries generated** (`28.80s`, zero errors/warnings) |
| Executed Tests & Live Ollama Benchmarks | **NOT EXECUTED (PENDING / BLOCKED)** | Test binaries compiled, **not executed** on primary PC (`os error 4551`); Ollama not installed |
