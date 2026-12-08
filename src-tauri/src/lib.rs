pub mod ai_client;
pub mod converter;
pub mod discovery;
pub mod duplicates;
pub mod extractor;
pub mod fs_ops;
pub mod hashing;
pub mod ocr;
pub mod pattern_engine;
pub mod queue;
pub mod storage;
pub mod validator;

use ai_client::{
    AiDuplicateRecommendation, AiFilenamePrediction, AiProvider, DuplicateComparisonInput,
    OllamaProvider, OllamaStatus,
};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use converter::{convert_to_temp_pdf, find_libreoffice_executable};
use duplicates::{detect_content_similar_pairs, ContentSimilarPair, DuplicateDecision};
use extractor::{extract_document_content, merge_ocr_into_extracted, ExtractedDocument};
use fs_ops::RenameOutcome;
use hashing::compute_file_sha256;
use ocr::{find_tesseract_executable, run_tesseract_on_png_pages};
use pattern_engine::{generate_pattern_suggestion, PatternSuggestion};
use queue::{ProcessingQueue, QueueSnapshot};
use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::UNIX_EPOCH;
use storage::{AppSettings, Database};
use tauri::Manager;
use validator::{validate_destination_filename, ValidationResult};

/// Cached OCR result bound to authoritative SHA-256 content identity
/// (with size and modification time used as preliminary fast-invalidation checks).
#[derive(Debug, Clone)]
pub struct CachedOcrEntry {
    pub sha256: String,
    pub size_bytes: u64,
    pub modified_nanos: Option<u128>,
    pub ocr_text: String,
}

fn read_modified_nanos(meta: &std::fs::Metadata) -> Option<u128> {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_nanos())
}

/// Validates a cached OCR entry against the current file on disk.
/// Uses size + mtime as preliminary checks and SHA-256 as the authoritative identity check.
/// Removes stale/inaccessible entries immediately.
pub fn get_valid_cached_ocr(
    cache: &mut HashMap<String, CachedOcrEntry>,
    file_path: &str,
) -> Option<String> {
    let path = Path::new(file_path);
    let meta = match std::fs::metadata(path) {
        Ok(m) if m.is_file() => m,
        _ => {
            cache.remove(file_path);
            return None;
        }
    };

    let current_size = meta.len();
    let current_mtime = read_modified_nanos(&meta);

    let (expected_sha256, cached_text) = match cache.get(file_path) {
        Some(entry) => {
            if entry.size_bytes != current_size || entry.modified_nanos != current_mtime {
                cache.remove(file_path);
                return None;
            }
            (entry.sha256.clone(), entry.ocr_text.clone())
        }
        None => return None,
    };

    // Authoritative SHA-256 verification before returning cached OCR.
    match compute_file_sha256(path) {
        Ok(current_sha) if current_sha == expected_sha256 => Some(cached_text),
        _ => {
            cache.remove(file_path);
            None
        }
    }
}

/// Stores OCR text bound to the file's current metadata and SHA-256 digest.
pub fn insert_cached_ocr(
    cache: &mut HashMap<String, CachedOcrEntry>,
    file_path: &str,
    ocr_text: String,
) {
    let path = Path::new(file_path);
    let Ok(meta) = std::fs::metadata(path) else {
        return;
    };
    let Ok(sha256) = compute_file_sha256(path) else {
        return;
    };
    cache.insert(
        file_path.to_string(),
        CachedOcrEntry {
            sha256,
            size_bytes: meta.len(),
            modified_nanos: read_modified_nanos(&meta),
            ocr_text,
        },
    );
}

/// Shared application state managed by Tauri.
pub struct AppState {
    pub db: Mutex<Database>,
    pub queue: Mutex<ProcessingQueue>,
    pub duplicate_decisions: Mutex<HashMap<String, DuplicateDecision>>,
    pub ocr_cache: Mutex<HashMap<String, CachedOcrEntry>>,
}

/// Phase 1 health-check payload returned to the frontend shell.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    pub app_version: &'static str,
    pub sqlite_ready: bool,
    pub libreoffice_available: bool,
    pub tesseract_available: bool,
    pub settings: AppSettings,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApproveRenameResponse {
    pub outcome: RenameOutcome,
    pub queue: QueueSnapshot,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewerPayload {
    pub original_format: String,
    pub render_format: String,
    pub base64_data: String,
    pub converted_via_libreoffice: bool,
    pub notice: Option<String>,
}

/// Returns initial backend health and persisted settings from SQLite.
#[tauri::command]
fn get_system_info(state: tauri::State<'_, AppState>) -> Result<SystemInfo, String> {
    let db = state
        .db
        .lock()
        .map_err(|_| "Failed to acquire database lock".to_string())?;
    let settings = db.get_settings().map_err(|e| e.to_string())?;
    Ok(SystemInfo {
        app_version: env!("CARGO_PKG_VERSION"),
        sqlite_ready: true,
        libreoffice_available: find_libreoffice_executable().is_some(),
        tesseract_available: find_tesseract_executable().is_some(),
        settings,
    })
}

/// Persists updated application settings to SQLite.
#[tauri::command]
fn save_app_settings(
    settings: AppSettings,
    state: tauri::State<'_, AppState>,
) -> Result<AppSettings, String> {
    let db = state
        .db
        .lock()
        .map_err(|_| "Failed to acquire database lock".to_string())?;
    db.save_settings(&settings).map_err(|e| e.to_string())?;
    db.get_settings().map_err(|e| e.to_string())
}

/// Discovers supported documents from selected file/folder paths and loads the sequential queue.
#[tauri::command]
fn load_queue_from_paths(
    paths: Vec<String>,
    state: tauri::State<'_, AppState>,
) -> Result<QueueSnapshot, String> {
    let mut queue = state
        .queue
        .lock()
        .map_err(|_| "Failed to acquire queue lock".to_string())?;
    let path_bufs: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
    if let Ok(mut decisions) = state.duplicate_decisions.lock() {
        decisions.clear();
    }
    if let Ok(mut cache) = state.ocr_cache.lock() {
        cache.clear();
    }
    Ok(queue.load_from_paths(&path_bufs))
}

/// Returns the current sequential queue snapshot.
#[tauri::command]
fn get_queue_state(state: tauri::State<'_, AppState>) -> Result<QueueSnapshot, String> {
    let queue = state
        .queue
        .lock()
        .map_err(|_| "Failed to acquire queue lock".to_string())?;
    Ok(queue.snapshot())
}

/// Validates a proposed destination filename stem against Windows rules and destination collisions.
#[tauri::command]
fn validate_destination_filename_cmd(
    source_path: String,
    proposed_stem: String,
) -> ValidationResult {
    validate_destination_filename(Path::new(&source_path), &proposed_stem)
}

/// Approves and executes a safe native Windows rename for the active document only.
#[tauri::command]
fn approve_and_rename(
    proposed_stem: String,
    state: tauri::State<'_, AppState>,
) -> Result<ApproveRenameResponse, String> {
    let mut queue = state
        .queue
        .lock()
        .map_err(|_| "Failed to acquire queue lock".to_string())?;
    let (outcome, queue_snap) = queue.approve_and_rename(&proposed_stem)?;
    Ok(ApproveRenameResponse {
        outcome,
        queue: queue_snap,
    })
}

/// Discards filename suggestions and skips the current document, advancing to the next.
#[tauri::command]
fn discard_and_skip(state: tauri::State<'_, AppState>) -> Result<QueueSnapshot, String> {
    let mut queue = state
        .queue
        .lock()
        .map_err(|_| "Failed to acquire queue lock".to_string())?;
    queue.discard_and_skip()
}

/// Loads document bytes for in-app rendering. For DOC, PPT, PPTX, and RTF, attempts optional
/// headless LibreOffice PDF conversion while preserving the original document.
#[tauri::command]
fn read_document_for_viewer(path: String) -> Result<ViewerPayload, String> {
    let src = PathBuf::from(&path);
    if !src.is_file() {
        return Err(format!("Document not found: '{}'", path));
    }

    let ext = src
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();

    match ext.as_str() {
        "doc" | "ppt" | "pptx" | "rtf" => match convert_to_temp_pdf(&src) {
            Ok(converted) => {
                let bytes = std::fs::read(&converted.pdf_path).map_err(|e| e.to_string())?;
                // `converted` drops here, automatically cleaning up its unique temp directory.
                Ok(ViewerPayload {
                    original_format: ext,
                    render_format: "pdf".to_string(),
                    base64_data: BASE64.encode(bytes),
                    converted_via_libreoffice: true,
                    notice: None,
                })
            }
            Err(err) => {
                if ext == "rtf" {
                    let extracted = extract_document_content(&src).map_err(|e| e.to_string())?;
                    Ok(ViewerPayload {
                        original_format: ext,
                        render_format: "txt".to_string(),
                        base64_data: BASE64.encode(extracted.normalized_full_text.as_bytes()),
                        converted_via_libreoffice: false,
                        notice: Some(format!(
                            "LibreOffice unavailable ({}); showing extracted RTF plain-text fallback.",
                            err
                        )),
                    })
                } else {
                    Err(err.to_string())
                }
            }
        },
        _ => {
            let bytes = std::fs::read(&src).map_err(|e| e.to_string())?;
            Ok(ViewerPayload {
                original_format: ext.clone(),
                render_format: ext,
                base64_data: BASE64.encode(bytes),
                converted_via_libreoffice: false,
                notice: None,
            })
        }
    }
}

/// Extracts document content and structure independently from rendering,
/// merging any previously captured per-file OCR text for `path`.
#[tauri::command]
fn extract_document_cmd(
    path: String,
    state: tauri::State<'_, AppState>,
) -> Result<ExtractedDocument, String> {
    let doc = extract_document_content(Path::new(&path)).map_err(|e| e.to_string())?;
    let cached_ocr = state
        .ocr_cache
        .lock()
        .ok()
        .and_then(|mut cache| get_valid_cached_ocr(&mut cache, &path));
    Ok(match cached_ocr {
        Some(ocr_text) => merge_ocr_into_extracted(doc, &ocr_text),
        None => doc,
    })
}

/// Runs local Tesseract OCR on base64-encoded PNG page images for `file_path`,
/// caches OCR text bound to the file's SHA-256 identity, and returns the updated `ExtractedDocument`.
#[tauri::command]
fn run_ocr_on_pages_cmd(
    file_path: String,
    pages_base64_png: Vec<String>,
    language: String,
    state: tauri::State<'_, AppState>,
) -> Result<ExtractedDocument, String> {
    let mut decoded = Vec::with_capacity(pages_base64_png.len());
    for b64 in pages_base64_png {
        let bytes = BASE64.decode(b64).map_err(|e| e.to_string())?;
        decoded.push(bytes);
    }
    let ocr_text = run_tesseract_on_png_pages(&decoded, &language).map_err(|e| e.to_string())?;

    if let Ok(mut cache) = state.ocr_cache.lock() {
        insert_cached_ocr(&mut cache, &file_path, ocr_text.clone());
    }

    let base_doc = extract_document_content(Path::new(&file_path)).map_err(|e| e.to_string())?;
    Ok(merge_ocr_into_extracted(base_doc, &ocr_text))
}

/// Detects content-similar document pairs across ALL items in the queue (visited and unvisited)
/// by reusing `extractor` and validated per-file cached OCR text, without altering queue position.
#[tauri::command]
fn find_content_similar_pairs_cmd(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<ContentSimilarPair>, String> {
    let items = {
        let queue = state
            .queue
            .lock()
            .map_err(|_| "Failed to acquire queue lock".to_string())?;
        queue.snapshot().items
    };

    let mut extracted_docs = Vec::with_capacity(items.len());
    for item in items {
        let path_str = item.document.full_path;
        if let Ok(mut doc) = extract_document_content(Path::new(&path_str)) {
            let valid_ocr = state
                .ocr_cache
                .lock()
                .ok()
                .and_then(|mut cache| get_valid_cached_ocr(&mut cache, &path_str));
            if let Some(ocr_text) = valid_ocr {
                doc = merge_ocr_into_extracted(doc, &ocr_text);
            }
            extracted_docs.push((item.index, item.sha256, doc.normalized_full_text));
        }
    }

    let mut pairs = detect_content_similar_pairs(&extracted_docs);
    if let Ok(decisions) = state.duplicate_decisions.lock() {
        for p in &mut pairs {
            if let Some(d) = decisions.get(&p.pair_id) {
                p.decision = Some(*d);
            }
        }
    }
    Ok(pairs)
}

/// Records a user's duplicate comparison decision (`KeepFileA`, `KeepFileB`, `KeepBoth`).
/// Strictly preserves the zero-deletion policy (never deletes or overwrites any file).
#[tauri::command]
fn record_duplicate_decision(
    pair_id: String,
    decision: DuplicateDecision,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let mut decisions = state
        .duplicate_decisions
        .lock()
        .map_err(|_| "Failed to acquire duplicate decisions lock".to_string())?;
    decisions.insert(pair_id, decision);
    Ok(())
}

/// Checks local Ollama availability and installed models using persisted settings.
#[tauri::command]
fn check_ollama_status_cmd(state: tauri::State<'_, AppState>) -> Result<OllamaStatus, String> {
    let settings = state
        .db
        .lock()
        .map_err(|_| "Failed to acquire database lock".to_string())?
        .get_settings()
        .map_err(|e| e.to_string())?;
    let provider = OllamaProvider;
    Ok(provider.check_status(&settings.ollama_endpoint, &settings.ollama_model))
}

/// Generates an independent Pattern-based filename suggestion from extracted document content.
#[tauri::command]
fn generate_pattern_suggestion_cmd(
    source_path: String,
    doc: ExtractedDocument,
    state: tauri::State<'_, AppState>,
) -> Result<PatternSuggestion, String> {
    let pattern = state
        .db
        .lock()
        .map_err(|_| "Failed to acquire database lock".to_string())?
        .get_settings()
        .map_err(|e| e.to_string())?
        .naming_pattern;
    Ok(generate_pattern_suggestion(
        Path::new(&source_path),
        &pattern,
        &doc,
    ))
}

/// Generates a structured AI-predicted filename using the configured local Ollama model.
#[tauri::command]
fn predict_ai_filename_cmd(
    source_path: String,
    doc: ExtractedDocument,
    state: tauri::State<'_, AppState>,
) -> Result<AiFilenamePrediction, String> {
    let settings = state
        .db
        .lock()
        .map_err(|_| "Failed to acquire database lock".to_string())?
        .get_settings()
        .map_err(|e| e.to_string())?;
    let provider = OllamaProvider;
    provider
        .predict_filename(
            &settings.ollama_endpoint,
            &settings.ollama_model,
            Path::new(&source_path),
            &doc,
        )
        .map_err(|e| e.to_string())
}

/// Generates an advisory AI recommendation for a duplicate or content-similar pair.
#[tauri::command]
fn recommend_duplicate_preference_cmd(
    input: DuplicateComparisonInput,
    state: tauri::State<'_, AppState>,
) -> Result<AiDuplicateRecommendation, String> {
    let settings = state
        .db
        .lock()
        .map_err(|_| "Failed to acquire database lock".to_string())?
        .get_settings()
        .map_err(|e| e.to_string())?;
    let provider = OllamaProvider;
    provider
        .recommend_duplicate(&settings.ollama_endpoint, &settings.ollama_model, &input)
        .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("Failed to resolve Tauri app data directory");
            std::fs::create_dir_all(&app_data_dir)
                .expect("Failed to create application data directory");

            let db_path = app_data_dir.join("ai_document_renamer.sqlite3");
            let db = Database::open(&db_path).expect("Failed to initialize SQLite database");

            app.manage(AppState {
                db: Mutex::new(db),
                queue: Mutex::new(ProcessingQueue::default()),
                duplicate_decisions: Mutex::new(HashMap::new()),
                ocr_cache: Mutex::new(HashMap::new()),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_system_info,
            save_app_settings,
            load_queue_from_paths,
            get_queue_state,
            validate_destination_filename_cmd,
            approve_and_rename,
            discard_and_skip,
            read_document_for_viewer,
            extract_document_cmd,
            run_ocr_on_pages_cmd,
            find_content_similar_pairs_cmd,
            record_duplicate_decision,
            check_ollama_status_cmd,
            generate_pattern_suggestion_cmd,
            predict_ai_filename_cmd,
            recommend_duplicate_preference_cmd
        ])
        .run(tauri::generate_context!())
        .expect("Error while running AI Document Renamer");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;

    #[test]
    fn ocr_cache_invalidates_on_in_place_modification_and_replacement() {
        let root = std::env::temp_dir().join("ai_doc_renamer_ocr_cache_test");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();

        let file_a = root.join("scanned_a.pdf");
        let file_b = root.join("scanned_b.pdf");
        {
            let mut f = File::create(&file_a).unwrap();
            f.write_all(b"Original A bytes").unwrap();
        }
        {
            let mut f = File::create(&file_b).unwrap();
            f.write_all(b"Original B bytes").unwrap();
        }

        let path_a = file_a.to_string_lossy().to_string();
        let path_b = file_b.to_string_lossy().to_string();

        let mut cache = HashMap::new();
        insert_cached_ocr(&mut cache, &path_a, "OCR_FOR_A".to_string());
        insert_cached_ocr(&mut cache, &path_b, "OCR_FOR_B".to_string());

        // Valid hit & strict isolation between File A and File B
        assert_eq!(
            get_valid_cached_ocr(&mut cache, &path_a).as_deref(),
            Some("OCR_FOR_A")
        );
        assert_eq!(
            get_valid_cached_ocr(&mut cache, &path_b).as_deref(),
            Some("OCR_FOR_B")
        );

        // Modify File A in place -> cache entry for A must invalidate, while B stays valid
        {
            let mut f = File::create(&file_a).unwrap();
            f.write_all(b"Modified A bytes with different length")
                .unwrap();
        }
        assert_eq!(get_valid_cached_ocr(&mut cache, &path_a), None);
        assert!(!cache.contains_key(&path_a));
        assert_eq!(
            get_valid_cached_ocr(&mut cache, &path_b).as_deref(),
            Some("OCR_FOR_B")
        );

        // Delete File B -> cache entry for B must invalidate safely
        std::fs::remove_file(&file_b).unwrap();
        assert_eq!(get_valid_cached_ocr(&mut cache, &path_b), None);

        let _ = std::fs::remove_dir_all(&root);
    }
}
