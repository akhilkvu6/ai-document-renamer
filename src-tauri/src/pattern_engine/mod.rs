use crate::extractor::ExtractedDocument;
use crate::validator::{validate_destination_filename, ValidationResult};
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const DEFAULT_PATTERN: &str = "{course_code} {module} {part} {title}";

/// Supported tokens in the independent Pattern-Based Naming Engine.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PatternMetadata {
    pub title: Option<String>,
    pub subject: Option<String>,
    pub course_code: Option<String>,
    pub module: Option<String>,
    pub part: Option<String>,
    pub date: Option<String>,
    pub doc_type: Option<String>,
    pub institution: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PatternSuggestion {
    pub pattern_used: String,
    pub stem: String,
    pub validation: ValidationResult,
    pub extracted_metadata: PatternMetadata,
}

/// Extracts deterministic metadata for pattern tokens from `ExtractedDocument`
/// without any AI dependency.
pub fn extract_pattern_metadata(doc: &ExtractedDocument, original_stem: &str) -> PatternMetadata {
    let text = if !doc.sampled_text.trim().is_empty() {
        &doc.sampled_text
    } else {
        &doc.normalized_full_text
    };

    let course_code = find_course_code(text).or_else(|| find_course_code(original_stem));
    let module = find_labeled_number(text, &["module", "mod", "unit"]);
    let part = find_labeled_number(text, &["part", "pt"]);
    let date = find_date_token(text);
    let doc_type = infer_doc_type(text, &doc.format);
    let institution = find_institution(text);

    let title = doc
        .title
        .as_deref()
        .or_else(|| doc.headings.first().map(String::as_str))
        .map(clean_segment)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            let cleaned = clean_segment(original_stem);
            if cleaned.is_empty() {
                None
            } else {
                Some(cleaned)
            }
        });

    PatternMetadata {
        title,
        subject: None,
        course_code,
        module: module.map(|m| format!("Module {}", m)),
        part: part.map(|p| format!("Part {}", p)),
        date,
        doc_type,
        institution,
    }
}

/// Applies strict naming rules (no underscores, readable spaces, collapse redundant adjacent
/// words, strip Windows-invalid chars) to produce a clean filename stem from `pattern`.
pub fn render_pattern_stem(pattern: &str, meta: &PatternMetadata) -> String {
    let template = if pattern.trim().is_empty() {
        DEFAULT_PATTERN
    } else {
        pattern
    };

    let mut rendered = template.to_string();
    let replacements = [
        ("{title}", meta.title.as_deref().unwrap_or("")),
        ("{subject}", meta.subject.as_deref().unwrap_or("")),
        ("{course_code}", meta.course_code.as_deref().unwrap_or("")),
        ("{module}", meta.module.as_deref().unwrap_or("")),
        ("{part}", meta.part.as_deref().unwrap_or("")),
        ("{date}", meta.date.as_deref().unwrap_or("")),
        ("{doc_type}", meta.doc_type.as_deref().unwrap_or("")),
        ("{institution}", meta.institution.as_deref().unwrap_or("")),
    ];

    for (token, val) in replacements {
        rendered = rendered.replace(token, val);
    }

    sanitize_filename_stem(&rendered)
}

/// Generates and validates a Pattern-based filename suggestion independently of the AI engine.
pub fn generate_pattern_suggestion(
    source_path: &Path,
    pattern: &str,
    doc: &ExtractedDocument,
) -> PatternSuggestion {
    let original_stem = source_path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let metadata = extract_pattern_metadata(doc, &original_stem);
    let stem = render_pattern_stem(pattern, &metadata);
    let validation = validate_destination_filename(source_path, &stem);

    PatternSuggestion {
        pattern_used: if pattern.trim().is_empty() {
            DEFAULT_PATTERN.to_string()
        } else {
            pattern.to_string()
        },
        stem,
        validation,
        extracted_metadata: metadata,
    }
}

/// Normalizes a candidate filename stem according to the approved naming rules:
/// - No underscores (converted to spaces)
/// - Strip Windows-invalid characters
/// - Collapse redundant adjacent words (case-insensitive)
/// - Clean dangling commas/hyphens/whitespace
pub fn sanitize_filename_stem(raw: &str) -> String {
    let replaced = raw.replace('_', " ");
    let invalid = ['<', '>', ':', '"', '/', '\\', '|', '?', '*'];
    let filtered: String = replaced
        .chars()
        .map(|c| {
            if invalid.contains(&c) || (c as u32) < 32 {
                ' '
            } else {
                c
            }
        })
        .collect();

    let mut deduped_words: Vec<String> = Vec::new();
    for word in filtered.split_whitespace() {
        let trimmed = word.trim_matches(|c: char| c == '-' || c == ',');
        if trimmed.is_empty() {
            continue;
        }
        let is_dup = deduped_words
            .last()
            .map(|prev| prev.eq_ignore_ascii_case(word))
            .unwrap_or(false);
        if !is_dup {
            deduped_words.push(word.to_string());
        }
    }

    let joined = deduped_words.join(" ");
    let trimmed = joined
        .trim_matches(|c: char| c == ' ' || c == '.' || c == '-' || c == ',')
        .to_string();

    if trimmed.chars().count() > 140 {
        trimmed
            .chars()
            .take(140)
            .collect::<String>()
            .trim()
            .to_string()
    } else {
        trimmed
    }
}

fn clean_segment(s: &str) -> String {
    sanitize_filename_stem(s)
}

fn find_course_code(text: &str) -> Option<String> {
    for raw in
        text.split(|c: char| c.is_whitespace() || c == ',' || c == ';' || c == '(' || c == ')')
    {
        let token = raw.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '-');
        if token.len() >= 5 && token.len() <= 10 {
            let letters: usize = token
                .chars()
                .take_while(|c| c.is_ascii_alphabetic())
                .count();
            let rest = &token[letters..];
            let digits = rest.chars().filter(|c| c.is_ascii_digit()).count();
            if (2..=4).contains(&letters)
                && digits >= 3
                && token.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
            {
                return Some(token.to_ascii_uppercase());
            }
        }
    }
    None
}

fn find_labeled_number(text: &str, labels: &[&str]) -> Option<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    for (idx, w) in words.iter().enumerate() {
        let lower = w
            .trim_matches(|c: char| !c.is_ascii_alphanumeric())
            .to_ascii_lowercase();
        if labels.contains(&lower.as_str()) {
            if let Some(next) = words.get(idx + 1) {
                let num = next.trim_matches(|c: char| !c.is_ascii_alphanumeric());
                if !num.is_empty()
                    && num.len() <= 4
                    && num
                        .chars()
                        .all(|c| c.is_ascii_digit() || c == 'I' || c == 'V')
                {
                    return Some(num.to_string());
                }
            }
        }
    }
    None
}

fn find_date_token(text: &str) -> Option<String> {
    for raw in text.split_whitespace() {
        let t = raw.trim_matches(|c: char| !c.is_ascii_digit() && c != '-');
        if t.len() == 10 {
            let bytes = t.as_bytes();
            if bytes[4] == b'-'
                && bytes[7] == b'-'
                && t.chars().filter(|c| c.is_ascii_digit()).count() == 8
            {
                return Some(t.to_string());
            }
        }
    }
    None
}

fn infer_doc_type(text: &str, format: &str) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    if lower.contains("syllabus") {
        Some("Syllabus".to_string())
    } else if lower.contains("lecture notes") || lower.contains("lecture ") {
        Some("Lecture Notes".to_string())
    } else if lower.contains("assignment") {
        Some("Assignment".to_string())
    } else if lower.contains("invoice") {
        Some("Invoice".to_string())
    } else if format == "xlsx" || format == "xls" || format == "csv" {
        Some("Spreadsheet".to_string())
    } else {
        None
    }
}

fn find_institution(text: &str) -> Option<String> {
    for line in text.lines().take(12) {
        let trimmed = line.trim();
        let lower = trimmed.to_ascii_lowercase();
        if (lower.contains("university")
            || lower.contains("institute")
            || lower.contains("college"))
            && trimmed.len() <= 80
        {
            return Some(clean_segment(trimmed));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;

    #[test]
    fn substitutes_tokens_omits_missing_cleanly_and_removes_underscores() {
        let meta = PatternMetadata {
            title: Some("Operating_Systems_Overview".to_string()),
            subject: Some("Computer Science".to_string()),
            course_code: Some("CS101".to_string()),
            module: Some("Module 2".to_string()),
            part: None, // Missing token must omit cleanly
            date: Some("2026-11-30".to_string()),
            doc_type: None,
            institution: None,
        };

        let stem = render_pattern_stem(DEFAULT_PATTERN, &meta);
        assert_eq!(stem, "CS101 Module 2 Operating Systems Overview");
        assert!(!stem.contains('_'));
        assert!(!stem.contains("  "));
    }

    #[test]
    fn collapses_redundant_adjacent_words_and_validates_against_windows_rules() {
        let root = std::env::temp_dir().join("ai_doc_renamer_pattern_test");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let src = root.join("raw_scan.pdf");
        File::create(&src).unwrap();

        let doc = ExtractedDocument {
            format: "pdf".to_string(),
            page_or_sheet_count: 1,
            title: Some("CON".to_string()), // Windows reserved name
            headings: Vec::new(),
            toc_lines: Vec::new(),
            full_text_char_count: 3,
            sampled_text: "CON".to_string(),
            normalized_full_text: "CON".to_string(),
            needs_ocr: false,
            ocr_applied: false,
            extraction_notes: Vec::new(),
        };

        let suggestion = generate_pattern_suggestion(&src, "{title}", &doc);
        assert_eq!(suggestion.stem, "CON");
        assert!(!suggestion.validation.is_valid);

        let deduped = sanitize_filename_stem("Notes Notes on Distributed_Systems:");
        assert_eq!(deduped, "Notes on Distributed Systems");

        let _ = std::fs::remove_dir_all(&root);
    }
}
