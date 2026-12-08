use crate::extractor::ExtractedDocument;
use crate::pattern_engine::sanitize_filename_stem;
use crate::validator::{validate_destination_filename, ValidationResult};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::path::Path;
use std::time::Duration;
use thiserror::Error;

const OLLAMA_HTTP_TIMEOUT: Duration = Duration::from_secs(60);
const OLLAMA_HEALTH_TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Debug, Error)]
pub enum AiError {
    #[error("Rejected non-local AI endpoint '{0}'. Only localhost / 127.0.0.1 Ollama endpoints are permitted.")]
    NonLocalEndpoint(String),
    #[error("Local Ollama service is not reachable at '{endpoint}'. Start Ollama locally to enable AI predictions (Pattern-based and Custom renaming remain available). Details: {details}")]
    OllamaUnavailable { endpoint: String, details: String },
    #[error("No AI model is configured. Select an installed Ollama model (e.g., qwen2.5:1.5b or qwen2.5:3b) in Settings.")]
    ModelNotConfigured,
    #[error("Configured model '{model}' is not available in local Ollama. Run 'ollama pull {model}' or select an installed model.")]
    ModelMissing { model: String },
    #[error("Local Ollama failed while loading or running model '{model}': {details}")]
    ModelExecutionFailed { model: String, details: String },
    #[error("Local AI request timed out after {secs}s.")]
    Timeout { secs: u64 },
    #[error("Local AI returned invalid or malformed structured output: {0}")]
    InvalidModelOutput(String),
    #[error(
        "Extracted document content is empty or incomplete; cannot run AI prediction reliably."
    )]
    IncompleteContent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OllamaStatus {
    pub reachable: bool,
    pub endpoint: String,
    pub available_models: Vec<String>,
    pub configured_model: String,
    pub configured_model_available: bool,
    pub status_message: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ConfidenceLevel {
    High,
    Medium,
    Low,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiFilenamePrediction {
    pub model_used: String,
    pub title: Option<String>,
    pub subject: Option<String>,
    pub course_code: Option<String>,
    pub module: Option<String>,
    pub part: Option<String>,
    pub date: Option<String>,
    pub doc_type: Option<String>,
    pub institution: Option<String>,
    pub suggested_stem: String,
    pub confidence: ConfidenceLevel,
    pub explanation: String,
    pub uncertainty_notes: Option<String>,
    pub validation: ValidationResult,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateComparisonInput {
    pub is_exact_duplicate: bool,
    pub file_a_name: String,
    pub file_a_dir: String,
    pub file_a_ocr_applied: bool,
    pub file_a_char_count: usize,
    pub file_a_sample: String,
    pub file_b_name: String,
    pub file_b_dir: String,
    pub file_b_ocr_applied: bool,
    pub file_b_char_count: usize,
    pub file_b_sample: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiDuplicateRecommendation {
    pub model_used: String,
    pub preferred: String, // "A" | "B" | "Equal"
    pub explanation: String,
    pub is_exact_duplicate: bool,
    pub advisory_only: bool,
}

/// Modular AI provider trait so the local model or runtime can be swapped later.
pub trait AiProvider {
    fn check_status(&self, endpoint: &str, configured_model: &str) -> OllamaStatus;
    fn predict_filename(
        &self,
        endpoint: &str,
        model: &str,
        source_path: &Path,
        doc: &ExtractedDocument,
    ) -> Result<AiFilenamePrediction, AiError>;
    fn recommend_duplicate(
        &self,
        endpoint: &str,
        model: &str,
        input: &DuplicateComparisonInput,
    ) -> Result<AiDuplicateRecommendation, AiError>;
}

pub struct OllamaProvider;

/// Enforces the local-only network rule using strict URL parsing:
/// - Only `http` scheme
/// - Only exact host `127.0.0.1` or `localhost` (no suffixes, external IPs, IPv6, or cloud hosts)
/// - No credentials (`username`/`password`), query strings, or fragments
pub fn validate_local_endpoint(endpoint: &str) -> Result<String, AiError> {
    let trimmed = endpoint.trim();
    let parsed =
        url::Url::parse(trimmed).map_err(|_| AiError::NonLocalEndpoint(endpoint.to_string()))?;

    if parsed.scheme() != "http" {
        return Err(AiError::NonLocalEndpoint(endpoint.to_string()));
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(AiError::NonLocalEndpoint(endpoint.to_string()));
    }
    if parsed.query().is_some() || parsed.fragment().is_some() {
        return Err(AiError::NonLocalEndpoint(endpoint.to_string()));
    }
    if !matches!(parsed.host_str(), Some("127.0.0.1") | Some("localhost")) {
        return Err(AiError::NonLocalEndpoint(endpoint.to_string()));
    }

    let base = match parsed.port() {
        Some(port) => format!("http://{}:{}", parsed.host_str().unwrap(), port),
        None => format!("http://{}", parsed.host_str().unwrap()),
    };
    Ok(base)
}

#[derive(Debug, Deserialize)]
struct RawOllamaTags {
    models: Option<Vec<RawOllamaModel>>,
}

#[derive(Debug, Deserialize)]
struct RawOllamaModel {
    name: String,
}

#[derive(Debug, Deserialize)]
struct RawOllamaChatResponse {
    message: Option<RawOllamaMessage>,
    error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawOllamaMessage {
    content: String,
}

#[derive(Debug, Deserialize)]
struct RawAiFilenameJson {
    title: Option<String>,
    subject: Option<String>,
    course_code: Option<String>,
    module: Option<String>,
    part: Option<String>,
    date: Option<String>,
    doc_type: Option<String>,
    institution: Option<String>,
    suggested_filename: String,
    confidence: Option<String>,
    explanation: Option<String>,
    uncertainty_notes: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawAiDuplicateJson {
    preferred: String,
    explanation: String,
}

impl AiProvider for OllamaProvider {
    fn check_status(&self, endpoint: &str, configured_model: &str) -> OllamaStatus {
        let base = match validate_local_endpoint(endpoint) {
            Ok(b) => b,
            Err(e) => {
                return OllamaStatus {
                    reachable: false,
                    endpoint: endpoint.to_string(),
                    available_models: Vec::new(),
                    configured_model: configured_model.to_string(),
                    configured_model_available: false,
                    status_message: e.to_string(),
                };
            }
        };

        let url = format!("{}/api/tags", base);
        let agent = ureq::AgentBuilder::new()
            .timeout(OLLAMA_HEALTH_TIMEOUT)
            .redirects(0)
            .build();

        match agent.get(&url).call() {
            Ok(resp) => match resp.into_json::<RawOllamaTags>() {
                Ok(parsed) => {
                    let models: Vec<String> = parsed
                        .models
                        .unwrap_or_default()
                        .into_iter()
                        .map(|m| m.name)
                        .collect();
                    let model_ok = !configured_model.trim().is_empty()
                        && models.iter().any(|m| {
                            m == configured_model || m.starts_with(&format!("{}:", configured_model))
                        });
                    let msg = if models.is_empty() {
                        "Ollama is running, but no models are installed. Pull qwen2.5:1.5b or qwen2.5:3b locally."
                            .to_string()
                    } else if configured_model.trim().is_empty() {
                        format!(
                            "Ollama is running ({} model(s) installed). Select a model in Settings.",
                            models.len()
                        )
                    } else if !model_ok {
                        format!(
                            "Ollama is running, but configured model '{}' is not installed.",
                            configured_model
                        )
                    } else {
                        format!("Ollama ready ({})", configured_model)
                    };

                    OllamaStatus {
                        reachable: true,
                        endpoint: base,
                        available_models: models,
                        configured_model: configured_model.to_string(),
                        configured_model_available: model_ok,
                        status_message: msg,
                    }
                }
                Err(e) => OllamaStatus {
                    reachable: false,
                    endpoint: base,
                    available_models: Vec::new(),
                    configured_model: configured_model.to_string(),
                    configured_model_available: false,
                    status_message: format!("Invalid Ollama /api/tags response: {}", e),
                },
            },
            Err(e) => OllamaStatus {
                reachable: false,
                endpoint: base,
                available_models: Vec::new(),
                configured_model: configured_model.to_string(),
                configured_model_available: false,
                status_message: format!(
                    "Ollama not detected at {} ({}). Pattern-based and Custom renaming remain available.",
                    endpoint, e
                ),
            },
        }
    }

    fn predict_filename(
        &self,
        endpoint: &str,
        model: &str,
        source_path: &Path,
        doc: &ExtractedDocument,
    ) -> Result<AiFilenamePrediction, AiError> {
        let base = validate_local_endpoint(endpoint)?;
        if model.trim().is_empty() {
            return Err(AiError::ModelNotConfigured);
        }

        let content = if !doc.sampled_text.trim().is_empty() {
            doc.sampled_text.trim()
        } else {
            doc.normalized_full_text.trim()
        };
        if content.len() < 15 {
            return Err(AiError::IncompleteContent);
        }

        let schema = json!({
            "type": "object",
            "properties": {
                "title": { "type": ["string", "null"] },
                "subject": { "type": ["string", "null"] },
                "course_code": { "type": ["string", "null"] },
                "module": { "type": ["string", "null"] },
                "part": { "type": ["string", "null"] },
                "date": { "type": ["string", "null"] },
                "doc_type": { "type": ["string", "null"] },
                "institution": { "type": ["string", "null"] },
                "suggested_filename": { "type": "string" },
                "confidence": { "type": "string", "enum": ["high", "medium", "low"] },
                "explanation": { "type": "string" },
                "uncertainty_notes": { "type": ["string", "null"] }
            },
            "required": ["suggested_filename", "confidence", "explanation"]
        });

        let prompt = format!(
            "Analyze the extracted document content below and predict a concise, meaningful Windows filename (WITHOUT extension).\n\
            Rules:\n\
            - Base predictions strictly on the extracted content; NEVER invent metadata, course codes, dates, or classifications not present.\n\
            - Use spaces instead of underscores. Avoid redundant words. Use commas when separating multiple topics.\n\
            - Preserve meaningful course codes, module numbers, part numbers, dates, and document identifiers.\n\
            - If content is ambiguous or incomplete, set confidence to 'low' and explain in uncertainty_notes.\n\n\
            Document format: {}\nPages/Sheets: {}\nOCR Applied: {}\n\nEXTRACTED CONTENT:\n{}",
            doc.format, doc.page_or_sheet_count, doc.ocr_applied, content
        );

        let body = json!({
            "model": model,
            "stream": false,
            "format": schema,
            "options": { "temperature": 0.1 },
            "messages": [
                {
                    "role": "system",
                    "content": "You are a precise document-naming assistant. Return only valid JSON matching the requested schema."
                },
                { "role": "user", "content": prompt }
            ]
        });

        let raw_json_str = call_ollama_chat(&base, model, body)?;
        parse_and_validate_ai_prediction(model, source_path, &raw_json_str)
    }

    fn recommend_duplicate(
        &self,
        endpoint: &str,
        model: &str,
        input: &DuplicateComparisonInput,
    ) -> Result<AiDuplicateRecommendation, AiError> {
        let base = validate_local_endpoint(endpoint)?;
        if model.trim().is_empty() {
            return Err(AiError::ModelNotConfigured);
        }

        let schema = json!({
            "type": "object",
            "properties": {
                "preferred": { "type": "string", "enum": ["A", "B", "Equal"] },
                "explanation": { "type": "string" }
            },
            "required": ["preferred", "explanation"]
        });

        let exact_instruction = if input.is_exact_duplicate {
            "IMPORTANT: File A and File B are SHA-256 EXACT DUPLICATES with byte-for-byte identical content. \
            You MUST state that both files have identical content, and you MUST NOT claim either copy has better content quality, OCR quality, or completeness. \
            You may only recommend which filename or folder location is more meaningful (or 'Equal' if neither is clearer)."
        } else {
            "Evaluate content completeness, readability, OCR quality, formatting/structure, metadata quality, and meaningful filename."
        };

        let prompt = format!(
            "Compare File A and File B and give an advisory recommendation.\n{}\n\n\
            FILE A: {} (Folder: {}, OCR: {}, Chars: {})\nSample:\n{}\n\n\
            FILE B: {} (Folder: {}, OCR: {}, Chars: {})\nSample:\n{}",
            exact_instruction,
            input.file_a_name,
            input.file_a_dir,
            input.file_a_ocr_applied,
            input.file_a_char_count,
            input.file_a_sample,
            input.file_b_name,
            input.file_b_dir,
            input.file_b_ocr_applied,
            input.file_b_char_count,
            input.file_b_sample
        );

        let body = json!({
            "model": model,
            "stream": false,
            "format": schema,
            "options": { "temperature": 0.1 },
            "messages": [
                {
                    "role": "system",
                    "content": "You are an advisory document-comparison assistant. Return only valid JSON."
                },
                { "role": "user", "content": prompt }
            ]
        });

        let raw_json_str = call_ollama_chat(&base, model, body)?;
        parse_and_validate_duplicate_recommendation(model, input.is_exact_duplicate, &raw_json_str)
    }
}

fn call_ollama_chat(base: &str, model: &str, body: serde_json::Value) -> Result<String, AiError> {
    let validated_base = validate_local_endpoint(base)?;
    let url = format!("{}/api/chat", validated_base);
    let agent = ureq::AgentBuilder::new()
        .timeout(OLLAMA_HTTP_TIMEOUT)
        .redirects(0)
        .build();

    let resp = agent.post(&url).send_json(body).map_err(|err| match err {
        ureq::Error::Status(404, _) => AiError::ModelMissing {
            model: model.to_string(),
        },
        ureq::Error::Status(code, resp) => {
            let text = resp.into_string().unwrap_or_default();
            if text.to_ascii_lowercase().contains("not found") {
                AiError::ModelMissing {
                    model: model.to_string(),
                }
            } else {
                AiError::ModelExecutionFailed {
                    model: model.to_string(),
                    details: format!("HTTP {}: {}", code, text),
                }
            }
        }
        ureq::Error::Transport(t) => {
            let msg = t.to_string();
            if msg.to_ascii_lowercase().contains("timed out") {
                AiError::Timeout {
                    secs: OLLAMA_HTTP_TIMEOUT.as_secs(),
                }
            } else {
                AiError::OllamaUnavailable {
                    endpoint: base.to_string(),
                    details: msg,
                }
            }
        }
    })?;

    let chat: RawOllamaChatResponse = resp
        .into_json()
        .map_err(|e| AiError::InvalidModelOutput(e.to_string()))?;

    if let Some(err_msg) = chat.error {
        return Err(AiError::ModelExecutionFailed {
            model: model.to_string(),
            details: err_msg,
        });
    }

    chat.message
        .map(|m| m.content)
        .ok_or_else(|| AiError::InvalidModelOutput("Missing message content".to_string()))
}

/// Parses, sanitizes, and validates the AI filename JSON response before showing it to the user.
pub fn parse_and_validate_ai_prediction(
    model: &str,
    source_path: &Path,
    raw_json: &str,
) -> Result<AiFilenamePrediction, AiError> {
    let parsed: RawAiFilenameJson = serde_json::from_str(raw_json)
        .map_err(|e| AiError::InvalidModelOutput(format!("JSON parse failed: {}", e)))?;

    let sanitized_stem = sanitize_filename_stem(&parsed.suggested_filename);
    if sanitized_stem.is_empty() {
        return Err(AiError::InvalidModelOutput(
            "Model produced an empty or invalid suggested_filename.".to_string(),
        ));
    }

    let confidence = match parsed
        .confidence
        .as_deref()
        .unwrap_or("medium")
        .to_ascii_lowercase()
        .as_str()
    {
        "high" => ConfidenceLevel::High,
        "low" => ConfidenceLevel::Low,
        _ => ConfidenceLevel::Medium,
    };

    let mut uncertainty_notes = parsed.uncertainty_notes.filter(|s| !s.trim().is_empty());
    if confidence == ConfidenceLevel::Low && uncertainty_notes.is_none() {
        uncertainty_notes = Some(
            "Model reported low confidence; review document content carefully before approving."
                .to_string(),
        );
    }

    let validation = validate_destination_filename(source_path, &sanitized_stem);

    Ok(AiFilenamePrediction {
        model_used: model.to_string(),
        title: parsed.title.filter(|s| !s.trim().is_empty()),
        subject: parsed.subject.filter(|s| !s.trim().is_empty()),
        course_code: parsed.course_code.filter(|s| !s.trim().is_empty()),
        module: parsed.module.filter(|s| !s.trim().is_empty()),
        part: parsed.part.filter(|s| !s.trim().is_empty()),
        date: parsed.date.filter(|s| !s.trim().is_empty()),
        doc_type: parsed.doc_type.filter(|s| !s.trim().is_empty()),
        institution: parsed.institution.filter(|s| !s.trim().is_empty()),
        suggested_stem: sanitized_stem,
        confidence,
        explanation: parsed
            .explanation
            .unwrap_or_else(|| "Predicted from extracted document content.".to_string()),
        uncertainty_notes,
        validation,
    })
}

const CONTENT_SUPERIORITY_PHRASES: &[&str] = &[
    "better content",
    "more complete",
    "higher ocr",
    "better ocr",
    "better readability",
    "superior",
    "better quality",
    "clearer text",
    "more text",
    "better formatting",
    "more detailed",
    "higher quality",
];

/// Parses and validates the AI duplicate recommendation, deterministically enforcing
/// that exact SHA-256 duplicates never claim content-quality superiority.
pub fn parse_and_validate_duplicate_recommendation(
    model: &str,
    is_exact_duplicate: bool,
    raw_json: &str,
) -> Result<AiDuplicateRecommendation, AiError> {
    let parsed: RawAiDuplicateJson = serde_json::from_str(raw_json)
        .map_err(|e| AiError::InvalidModelOutput(format!("JSON parse failed: {}", e)))?;

    let preferred = match parsed.preferred.trim().to_ascii_uppercase().as_str() {
        "A" => "A".to_string(),
        "B" => "B".to_string(),
        _ => "Equal".to_string(),
    };

    let raw_explanation = parsed.explanation.trim();
    let explanation = if is_exact_duplicate {
        let lower = raw_explanation.to_ascii_lowercase();
        let claims_content_superiority = CONTENT_SUPERIORITY_PHRASES
            .iter()
            .any(|phrase| lower.contains(phrase));

        let location_note = if claims_content_superiority || raw_explanation.is_empty() {
            format!(
                "Advisory preference ({}) applies to filename/storage location only.",
                preferred
            )
        } else {
            format!("Filename/location note: {}", raw_explanation)
        };

        format!(
            "Both files are byte-for-byte identical (SHA-256 match); neither has better content quality. {}",
            location_note
        )
    } else if raw_explanation.is_empty() {
        "Advisory comparison based on extracted content and metadata.".to_string()
    } else {
        raw_explanation.to_string()
    };

    Ok(AiDuplicateRecommendation {
        model_used: model.to_string(),
        preferred,
        explanation,
        is_exact_duplicate,
        advisory_only: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;

    #[test]
    fn rejects_non_local_cloud_endpoints() {
        // Allowed localhost endpoints
        assert_eq!(
            validate_local_endpoint("http://127.0.0.1:11434").unwrap(),
            "http://127.0.0.1:11434"
        );
        assert_eq!(
            validate_local_endpoint("http://localhost:11434/").unwrap(),
            "http://localhost:11434"
        );

        // Rejected bypasses, non-http, external IPs/domains, credentials, queries, fragments
        let rejected = [
            "http://localhost.evil.com",
            "http://localhost@evil.com",
            "http://127.0.0.1.evil.com",
            "https://localhost:11434",
            "http://192.168.1.10:11434",
            "http://[::1]:11434",
            "https://api.openai.com/v1",
            "http://user:pass@localhost:11434",
            "http://localhost:11434?foo=bar",
            "http://localhost:11434#frag",
        ];

        for bad in rejected {
            assert!(
                matches!(
                    validate_local_endpoint(bad),
                    Err(AiError::NonLocalEndpoint(_))
                ),
                "Expected '{}' to be rejected",
                bad
            );
        }
    }

    #[test]
    fn validates_structured_ai_json_and_sanitizes_underscores() {
        let root = std::env::temp_dir().join("ai_doc_renamer_ai_parse_test");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let src = root.join("scan01.pdf");
        File::create(&src).unwrap();

        let json = r#"{
            "title": "Database Indexing",
            "subject": "Databases",
            "course_code": "CS301",
            "module": "Module 4",
            "part": null,
            "date": null,
            "doc_type": "Lecture Notes",
            "institution": null,
            "suggested_filename": "CS301_Module_4_Database_Indexing:",
            "confidence": "low",
            "explanation": "Extracted from Module 4 heading.",
            "uncertainty_notes": null
        }"#;

        let pred = parse_and_validate_ai_prediction("qwen2.5:1.5b", &src, json).unwrap();
        assert_eq!(pred.suggested_stem, "CS301 Module 4 Database Indexing");
        assert!(!pred.suggested_stem.contains('_'));
        assert_eq!(pred.confidence, ConfidenceLevel::Low);
        assert!(pred.uncertainty_notes.is_some());
        assert!(pred.validation.is_valid);

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_malformed_json_and_enforces_exact_duplicate_rule() {
        let root = std::env::temp_dir().join("ai_doc_renamer_ai_err_test");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let src = root.join("doc.pdf");
        File::create(&src).unwrap();

        assert!(matches!(
            parse_and_validate_ai_prediction("qwen2.5:1.5b", &src, "not json"),
            Err(AiError::InvalidModelOutput(_))
        ));

        let dup_json = r#"{"preferred":"A","explanation":"File A has superior text and better content quality."}"#;
        let rec =
            parse_and_validate_duplicate_recommendation("qwen2.5:1.5b", true, dup_json).unwrap();
        assert!(rec.advisory_only);
        assert!(rec.is_exact_duplicate);
        assert!(rec.explanation.to_ascii_lowercase().contains("identical"));
        assert!(rec
            .explanation
            .to_ascii_lowercase()
            .contains("neither has better content quality"));
        assert!(!rec
            .explanation
            .to_ascii_lowercase()
            .contains("superior text"));

        let sim_json =
            r#"{"preferred":"B","explanation":"File B includes Chapter 5 and cleaner OCR."}"#;
        let sim_rec =
            parse_and_validate_duplicate_recommendation("qwen2.5:1.5b", false, sim_json).unwrap();
        assert!(sim_rec.advisory_only);
        assert!(!sim_rec.is_exact_duplicate);
        assert_eq!(sim_rec.preferred, "B");
        assert!(sim_rec.explanation.contains("Chapter 5"));

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn reports_ollama_unavailable_cleanly_without_filesystem_changes() {
        let provider = OllamaProvider;
        let status = provider.check_status("http://127.0.0.1:59999", "qwen2.5:1.5b");
        assert!(!status.reachable);
        assert!(!status.configured_model_available);
        assert!(status.status_message.contains("Pattern-based and Custom"));
    }
}
