pub mod sampler;

use crate::converter::convert_to_temp_pdf;
use calamine::{open_workbook_auto, Data, Reader};
use quick_xml::events::Event;
use quick_xml::Reader as XmlReader;
use sampler::{build_intelligent_sample, detect_headings_and_toc, DEFAULT_SAMPLE_CHAR_BUDGET};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Read;
use std::path::Path;
use thiserror::Error;
use zip::ZipArchive;

#[derive(Debug, Error)]
pub enum ExtractionError {
    #[error("Failed to open file '{path}': {reason}")]
    Io { path: String, reason: String },
    #[error("Unsupported or unreadable format '{0}'")]
    UnsupportedFormat(String),
    #[error("Extraction failed for '{path}': {reason}")]
    ParseFailed { path: String, reason: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtractedDocument {
    pub format: String,
    pub page_or_sheet_count: usize,
    pub title: Option<String>,
    pub headings: Vec<String>,
    pub toc_lines: Vec<String>,
    pub full_text_char_count: usize,
    pub sampled_text: String,
    pub normalized_full_text: String,
    pub needs_ocr: bool,
    pub ocr_applied: bool,
    pub extraction_notes: Vec<String>,
}

/// Extracts document content and structural metadata independently from rendering.
pub fn extract_document_content(path: &Path) -> Result<ExtractedDocument, ExtractionError> {
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();

    match ext.as_str() {
        "txt" => extract_txt(path),
        "csv" => extract_csv(path),
        "xls" | "xlsx" => extract_spreadsheet(path, &ext),
        "docx" => extract_docx(path),
        "pptx" => extract_pptx(path),
        "pdf" => extract_pdf(path),
        "rtf" => extract_rtf(path),
        "doc" | "ppt" => extract_via_libreoffice_pdf(path, &ext),
        _ => Err(ExtractionError::UnsupportedFormat(ext)),
    }
}

fn extract_txt(path: &Path) -> Result<ExtractedDocument, ExtractionError> {
    let bytes = std::fs::read(path).map_err(|e| ExtractionError::Io {
        path: path.display().to_string(),
        reason: e.to_string(),
    })?;
    let text = String::from_utf8_lossy(&bytes).to_string();
    let (headings, toc_lines) = detect_headings_and_toc(&text);
    let title = text
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(|s| s.chars().take(120).collect());

    let sections: Vec<String> = text
        .as_bytes()
        .chunks(2000)
        .map(|c| String::from_utf8_lossy(c).to_string())
        .collect();

    let sampled_text = build_intelligent_sample(
        title.as_deref(),
        &headings,
        &toc_lines,
        &sections,
        DEFAULT_SAMPLE_CHAR_BUDGET,
    );

    Ok(ExtractedDocument {
        format: "txt".to_string(),
        page_or_sheet_count: 1,
        title,
        headings,
        toc_lines,
        full_text_char_count: text.chars().count(),
        sampled_text,
        normalized_full_text: text,
        needs_ocr: false,
        ocr_applied: false,
        extraction_notes: Vec::new(),
    })
}

fn extract_csv(path: &Path) -> Result<ExtractedDocument, ExtractionError> {
    let mut rdr = csv::ReaderBuilder::new()
        .flexible(true)
        .from_path(path)
        .map_err(|e| ExtractionError::ParseFailed {
            path: path.display().to_string(),
            reason: e.to_string(),
        })?;

    let mut lines = Vec::new();
    let mut headings = Vec::new();

    if let Ok(headers) = rdr.headers() {
        let header_list: Vec<String> = headers.iter().map(|h| h.trim().to_string()).collect();
        if !header_list.is_empty() {
            headings.push(format!("Columns: {}", header_list.join(", ")));
            lines.push(header_list.join(" | "));
        }
    }

    let mut row_count = 0usize;
    for result in rdr.records() {
        if let Ok(record) = result {
            row_count += 1;
            if row_count <= 200 {
                let row: Vec<&str> = record.iter().map(str::trim).collect();
                lines.push(row.join(" | "));
            }
        }
    }

    let full_text = lines.join("\n");
    let sampled_text = build_intelligent_sample(
        path.file_stem().and_then(|s| s.to_str()),
        &headings,
        &[],
        &[full_text.clone()],
        DEFAULT_SAMPLE_CHAR_BUDGET,
    );

    Ok(ExtractedDocument {
        format: "csv".to_string(),
        page_or_sheet_count: 1,
        title: None,
        headings,
        toc_lines: Vec::new(),
        full_text_char_count: full_text.chars().count(),
        sampled_text,
        normalized_full_text: full_text,
        needs_ocr: false,
        ocr_applied: false,
        extraction_notes: vec![format!("Total CSV data rows: {}", row_count)],
    })
}

fn format_cell(cell: &Data) -> String {
    match cell {
        Data::Empty => String::new(),
        Data::String(s) => s.trim().to_string(),
        Data::Float(f) => f.to_string(),
        Data::Int(i) => i.to_string(),
        Data::Bool(b) => b.to_string(),
        Data::DateTime(dt) => dt.to_string(),
        Data::DateTimeIso(s) => s.clone(),
        Data::DurationIso(s) => s.clone(),
        Data::Error(e) => format!("{:?}", e),
    }
}

fn extract_spreadsheet(path: &Path, ext: &str) -> Result<ExtractedDocument, ExtractionError> {
    let mut workbook = open_workbook_auto(path).map_err(|e| ExtractionError::ParseFailed {
        path: path.display().to_string(),
        reason: e.to_string(),
    })?;

    let sheet_names = workbook.sheet_names().to_owned();
    let mut sections = Vec::new();
    let mut headings = Vec::new();

    for name in &sheet_names {
        headings.push(format!("Worksheet: {}", name));
        if let Ok(range) = workbook.worksheet_range(name) {
            let mut sheet_lines = Vec::new();
            sheet_lines.push(format!("[Worksheet: {} ({} rows)]", name, range.height()));
            for row in range.rows().take(60) {
                let cells: Vec<String> = row
                    .iter()
                    .map(format_cell)
                    .filter(|s| !s.is_empty())
                    .collect();
                if !cells.is_empty() {
                    sheet_lines.push(cells.join(" | "));
                }
            }
            sections.push(sheet_lines.join("\n"));
        }
    }

    let full_text = sections.join("\n\n");
    let sampled_text =
        build_intelligent_sample(None, &headings, &[], &sections, DEFAULT_SAMPLE_CHAR_BUDGET);

    Ok(ExtractedDocument {
        format: ext.to_string(),
        page_or_sheet_count: sheet_names.len(),
        title: None,
        headings,
        toc_lines: Vec::new(),
        full_text_char_count: full_text.chars().count(),
        sampled_text,
        normalized_full_text: full_text,
        needs_ocr: false,
        ocr_applied: false,
        extraction_notes: Vec::new(),
    })
}

fn extract_docx(path: &Path) -> Result<ExtractedDocument, ExtractionError> {
    let file = File::open(path).map_err(|e| ExtractionError::Io {
        path: path.display().to_string(),
        reason: e.to_string(),
    })?;
    let mut archive = ZipArchive::new(file).map_err(|e| ExtractionError::ParseFailed {
        path: path.display().to_string(),
        reason: e.to_string(),
    })?;

    let mut xml_content = String::new();
    archive
        .by_name("word/document.xml")
        .map_err(|e| ExtractionError::ParseFailed {
            path: path.display().to_string(),
            reason: format!("Missing word/document.xml: {}", e),
        })?
        .read_to_string(&mut xml_content)
        .map_err(|e| ExtractionError::ParseFailed {
            path: path.display().to_string(),
            reason: e.to_string(),
        })?;

    let mut reader = XmlReader::from_str(&xml_content);
    reader.config_mut().trim_text(true);

    let mut paragraphs = Vec::new();
    let mut current_para = String::new();
    let mut in_text = false;
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) if e.name().as_ref().ends_with(b"t") => {
                in_text = true;
            }
            Ok(Event::End(e)) if e.name().as_ref().ends_with(b"t") => {
                in_text = false;
            }
            Ok(Event::End(e)) if e.name().as_ref().ends_with(b"p") => {
                let trimmed = current_para.trim().to_string();
                if !trimmed.is_empty() {
                    paragraphs.push(trimmed);
                }
                current_para.clear();
            }
            Ok(Event::Text(e)) if in_text => {
                if let Ok(txt) = e.unescape() {
                    current_para.push_str(&txt);
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => {
                return Err(ExtractionError::ParseFailed {
                    path: path.display().to_string(),
                    reason: e.to_string(),
                });
            }
            _ => {}
        }
        buf.clear();
    }

    let full_text = paragraphs.join("\n");
    let (headings, toc_lines) = detect_headings_and_toc(&full_text);
    let title = paragraphs.first().cloned();
    let sampled_text = build_intelligent_sample(
        title.as_deref(),
        &headings,
        &toc_lines,
        &paragraphs,
        DEFAULT_SAMPLE_CHAR_BUDGET,
    );

    Ok(ExtractedDocument {
        format: "docx".to_string(),
        page_or_sheet_count: 1,
        title,
        headings,
        toc_lines,
        full_text_char_count: full_text.chars().count(),
        sampled_text,
        normalized_full_text: full_text,
        needs_ocr: false,
        ocr_applied: false,
        extraction_notes: Vec::new(),
    })
}

fn parse_pptx_slide_number(name: &str) -> Option<usize> {
    let stripped = name
        .strip_prefix("ppt/slides/slide")?
        .strip_suffix(".xml")?;
    if stripped.is_empty() || !stripped.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    stripped.parse::<usize>().ok()
}

fn extract_pptx(path: &Path) -> Result<ExtractedDocument, ExtractionError> {
    let file = File::open(path).map_err(|e| ExtractionError::Io {
        path: path.display().to_string(),
        reason: e.to_string(),
    })?;
    let mut archive = ZipArchive::new(file).map_err(|e| ExtractionError::ParseFailed {
        path: path.display().to_string(),
        reason: e.to_string(),
    })?;

    let mut slide_names: Vec<String> = (0..archive.len())
        .filter_map(|i| {
            let name = archive.by_index(i).ok()?.name().to_string();
            if name.starts_with("ppt/slides/slide") && name.ends_with(".xml") {
                Some(name)
            } else {
                None
            }
        })
        .collect();
    slide_names.sort_by(|a, b| {
        let key_a = (parse_pptx_slide_number(a).unwrap_or(usize::MAX), a);
        let key_b = (parse_pptx_slide_number(b).unwrap_or(usize::MAX), b);
        key_a.cmp(&key_b)
    });

    let mut slides_text = Vec::with_capacity(slide_names.len());
    let mut headings = Vec::new();

    for (idx, slide_name) in slide_names.iter().enumerate() {
        let mut xml_content = String::new();
        if archive
            .by_name(slide_name)
            .and_then(|mut f| Ok(f.read_to_string(&mut xml_content)?))
            .is_err()
        {
            continue;
        }

        let mut reader = XmlReader::from_str(&xml_content);
        reader.config_mut().trim_text(true);
        let mut texts = Vec::new();
        let mut in_text = false;
        let mut buf = Vec::new();

        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Start(e)) if e.name().as_ref().ends_with(b"t") => in_text = true,
                Ok(Event::End(e)) if e.name().as_ref().ends_with(b"t") => in_text = false,
                Ok(Event::Text(e)) if in_text => {
                    if let Ok(txt) = e.unescape() {
                        let t = txt.trim();
                        if !t.is_empty() {
                            texts.push(t.to_string());
                        }
                    }
                }
                Ok(Event::Eof) => break,
                Err(_) => break,
                _ => {}
            }
            buf.clear();
        }

        if let Some(first) = texts.first() {
            headings.push(format!("Slide {}: {}", idx + 1, first));
        }
        slides_text.push(format!("[Slide {}]\n{}", idx + 1, texts.join(" ")));
    }

    let full_text = slides_text.join("\n\n");
    let title = headings.first().cloned();
    let sampled_text = build_intelligent_sample(
        title.as_deref(),
        &headings,
        &[],
        &slides_text,
        DEFAULT_SAMPLE_CHAR_BUDGET,
    );

    Ok(ExtractedDocument {
        format: "pptx".to_string(),
        page_or_sheet_count: slide_names.len(),
        title,
        headings,
        toc_lines: Vec::new(),
        full_text_char_count: full_text.chars().count(),
        sampled_text,
        normalized_full_text: full_text,
        needs_ocr: false,
        ocr_applied: false,
        extraction_notes: Vec::new(),
    })
}

fn extract_pdf(path: &Path) -> Result<ExtractedDocument, ExtractionError> {
    let doc = lopdf::Document::load(path).map_err(|e| ExtractionError::ParseFailed {
        path: path.display().to_string(),
        reason: e.to_string(),
    })?;

    let pages = doc.get_pages();
    let page_count = pages.len();
    let mut page_texts = Vec::with_capacity(page_count);

    for (page_num, _) in &pages {
        if let Ok(txt) = doc.extract_text(&[*page_num]) {
            let trimmed = txt.trim().to_string();
            if !trimmed.is_empty() {
                page_texts.push(format!("[Page {}]\n{}", page_num, trimmed));
            }
        }
    }

    let full_text = page_texts.join("\n\n");
    let char_count = full_text.chars().count();
    let avg_chars_per_page = if page_count > 0 {
        char_count / page_count
    } else {
        0
    };
    let needs_ocr = page_count > 0 && avg_chars_per_page < 25;

    let (headings, toc_lines) = detect_headings_and_toc(&full_text);
    let title = full_text
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with("[Page "))
        .map(|s| s.chars().take(120).collect());

    let sampled_text = build_intelligent_sample(
        title.as_deref(),
        &headings,
        &toc_lines,
        &page_texts,
        DEFAULT_SAMPLE_CHAR_BUDGET,
    );

    let mut notes = Vec::new();
    if needs_ocr {
        notes.push(
            "Low extractable text density detected; document appears scanned and requires local Tesseract OCR."
                .to_string(),
        );
    }

    Ok(ExtractedDocument {
        format: "pdf".to_string(),
        page_or_sheet_count: page_count,
        title,
        headings,
        toc_lines,
        full_text_char_count: char_count,
        sampled_text,
        normalized_full_text: full_text,
        needs_ocr,
        ocr_applied: false,
        extraction_notes: notes,
    })
}

fn extract_rtf(path: &Path) -> Result<ExtractedDocument, ExtractionError> {
    let raw = std::fs::read_to_string(path).map_err(|e| ExtractionError::Io {
        path: path.display().to_string(),
        reason: e.to_string(),
    })?;

    // Basic RTF control-word stripper for text extraction without external tools.
    let mut out = String::new();
    let mut chars = raw.chars().peekable();
    let mut skip_group_depth = 0usize;
    let mut brace_depth = 0usize;

    while let Some(c) = chars.next() {
        match c {
            '{' => {
                brace_depth += 1;
            }
            '}' => {
                if skip_group_depth == brace_depth {
                    skip_group_depth = 0;
                }
                brace_depth = brace_depth.saturating_sub(1);
            }
            '\\' => {
                let mut word = String::new();
                while let Some(&next) = chars.peek() {
                    if next.is_ascii_alphabetic() {
                        word.push(next);
                        chars.next();
                    } else {
                        break;
                    }
                }
                if word == "par" || word == "line" {
                    out.push('\n');
                } else if word == "tab" {
                    out.push(' ');
                } else if word == "fonttbl" || word == "colortbl" || word == "stylesheet" {
                    skip_group_depth = brace_depth;
                }
                while let Some(&next) = chars.peek() {
                    if next.is_ascii_digit() || next == '-' {
                        chars.next();
                    } else {
                        break;
                    }
                }
                if let Some(&' ') = chars.peek() {
                    chars.next();
                }
            }
            '\r' | '\n' => {}
            _ => {
                if skip_group_depth == 0 {
                    out.push(c);
                }
            }
        }
    }

    let cleaned = out.trim().to_string();
    let (headings, toc_lines) = detect_headings_and_toc(&cleaned);
    let title = cleaned
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(|s| s.chars().take(120).collect());

    let sampled_text = build_intelligent_sample(
        title.as_deref(),
        &headings,
        &toc_lines,
        &[cleaned.clone()],
        DEFAULT_SAMPLE_CHAR_BUDGET,
    );

    Ok(ExtractedDocument {
        format: "rtf".to_string(),
        page_or_sheet_count: 1,
        title,
        headings,
        toc_lines,
        full_text_char_count: cleaned.chars().count(),
        sampled_text,
        normalized_full_text: cleaned,
        needs_ocr: false,
        ocr_applied: false,
        extraction_notes: Vec::new(),
    })
}

fn extract_via_libreoffice_pdf(
    path: &Path,
    ext: &str,
) -> Result<ExtractedDocument, ExtractionError> {
    let converted = convert_to_temp_pdf(path).map_err(|e| ExtractionError::ParseFailed {
        path: path.display().to_string(),
        reason: e.to_string(),
    })?;
    let mut extracted = extract_pdf(&converted.pdf_path)?;
    // `converted` drops here, cleaning up its unique temporary directory automatically.
    extracted.format = ext.to_string();
    extracted.extraction_notes.push(
        "Extracted via headless LibreOffice PDF conversion (original preserved).".to_string(),
    );
    Ok(extracted)
}

const OCR_MARKER: &str = "--- LOCAL TESSERACT OCR ---";

/// Merges local Tesseract OCR text into an `ExtractedDocument` without duplicating
/// previously merged OCR text and while preserving any existing document text.
pub fn merge_ocr_into_extracted(mut doc: ExtractedDocument, ocr_text: &str) -> ExtractedDocument {
    let trimmed_ocr = ocr_text.trim();
    if trimmed_ocr.is_empty() {
        return doc;
    }

    let base_text = match doc.normalized_full_text.find(OCR_MARKER) {
        Some(idx) => doc.normalized_full_text[..idx].trim_end().to_string(),
        None => doc.normalized_full_text.trim().to_string(),
    };

    let combined = if base_text.is_empty() {
        format!("{}\n{}", OCR_MARKER, trimmed_ocr)
    } else {
        format!("{}\n\n{}\n{}", base_text, OCR_MARKER, trimmed_ocr)
    };

    let (headings, toc_lines) = detect_headings_and_toc(&combined);
    let title = doc.title.clone().or_else(|| {
        trimmed_ocr
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty() && !l.starts_with("[OCR Page "))
            .map(|s| s.chars().take(120).collect())
    });

    let sections: Vec<String> = combined
        .as_bytes()
        .chunks(2000)
        .map(|c| String::from_utf8_lossy(c).to_string())
        .collect();

    let sampled_text = build_intelligent_sample(
        title.as_deref(),
        &headings,
        &toc_lines,
        &sections,
        DEFAULT_SAMPLE_CHAR_BUDGET,
    );

    doc.title = title;
    doc.headings = headings;
    doc.toc_lines = toc_lines;
    doc.full_text_char_count = combined.chars().count();
    doc.sampled_text = sampled_text;
    doc.normalized_full_text = combined;
    doc.needs_ocr = false;
    doc.ocr_applied = true;
    doc.extraction_notes
        .push("Local Tesseract OCR text merged into extracted document.".to_string());
    doc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_ocr_text_without_duplication_and_preserves_existing_text() {
        let base = ExtractedDocument {
            format: "pdf".to_string(),
            page_or_sheet_count: 2,
            title: None,
            headings: Vec::new(),
            toc_lines: Vec::new(),
            full_text_char_count: 12,
            sampled_text: "Cover Header".to_string(),
            normalized_full_text: "Cover Header".to_string(),
            needs_ocr: true,
            ocr_applied: false,
            extraction_notes: Vec::new(),
        };

        let merged_once = merge_ocr_into_extracted(base, "[OCR Page 1]\nCS101 Operating Systems");
        assert!(merged_once.ocr_applied);
        assert!(!merged_once.needs_ocr);
        assert!(merged_once.normalized_full_text.contains("Cover Header"));
        assert!(merged_once
            .normalized_full_text
            .contains("CS101 Operating Systems"));

        let merged_twice =
            merge_ocr_into_extracted(merged_once.clone(), "[OCR Page 1]\nCS101 Operating Systems");
        assert_eq!(
            merged_once.normalized_full_text,
            merged_twice.normalized_full_text
        );
    }

    #[test]
    fn extracts_txt_csv_rtf_docx_and_pptx_from_disposable_fixtures() {
        use std::io::Write;
        use zip::write::SimpleFileOptions;

        let root = std::env::temp_dir().join("ai_doc_renamer_phase5_extractor_test");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();

        // TXT
        let txt_path = root.join("notes.txt");
        std::fs::write(&txt_path, "CS201 Algorithms\nModule 1 Sorting").unwrap();
        let txt_doc = extract_document_content(&txt_path).unwrap();
        assert_eq!(txt_doc.format, "txt");
        assert!(txt_doc.normalized_full_text.contains("Algorithms"));

        // CSV
        let csv_path = root.join("grades.csv");
        std::fs::write(&csv_path, "Student,Course,Grade\nAlice,CS201,A\n").unwrap();
        let csv_doc = extract_document_content(&csv_path).unwrap();
        assert_eq!(csv_doc.format, "csv");
        assert!(csv_doc.headings.iter().any(|h| h.contains("Student")));

        // RTF
        let rtf_path = root.join("syllabus.rtf");
        std::fs::write(
            &rtf_path,
            r"{\rtf1\ansi {\fonttbl} CS201 Syllabus \par Module 2}",
        )
        .unwrap();
        let rtf_doc = extract_document_content(&rtf_path).unwrap();
        assert_eq!(rtf_doc.format, "rtf");
        assert!(rtf_doc.normalized_full_text.contains("CS201 Syllabus"));

        // Minimal synthetic DOCX
        let docx_path = root.join("lecture.docx");
        {
            let file = File::create(&docx_path).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            zip.start_file("word/document.xml", SimpleFileOptions::default())
                .unwrap();
            zip.write_all(
                br#"<?xml version="1.0"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:t>Distributed Consensus</w:t></w:r></w:p></w:body></w:document>"#,
            )
            .unwrap();
            zip.finish().unwrap();
        }
        let docx_doc = extract_document_content(&docx_path).unwrap();
        assert_eq!(docx_doc.format, "docx");
        assert!(docx_doc
            .normalized_full_text
            .contains("Distributed Consensus"));

        // Minimal synthetic PPTX
        let pptx_path = root.join("slides.pptx");
        {
            let file = File::create(&pptx_path).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            zip.start_file("ppt/slides/slide1.xml", SimpleFileOptions::default())
                .unwrap();
            zip.write_all(
                br#"<?xml version="1.0"?><p:sld xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:cSld><p:spTree><p:sp><p:txBody><a:p><a:r><a:t>Slide One Title</a:t></a:r></a:p></p:txBody></p:sp></p:spTree></p:cSld></p:sld>"#,
            )
            .unwrap();
            zip.finish().unwrap();
        }
        let pptx_doc = extract_document_content(&pptx_path).unwrap();
        assert_eq!(pptx_doc.format, "pptx");
        assert_eq!(pptx_doc.page_or_sheet_count, 1);
        assert!(pptx_doc.normalized_full_text.contains("Slide One Title"));

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn sorts_pptx_slides_numerically_across_1_to_20() {
        use std::io::Write;
        use zip::write::SimpleFileOptions;

        assert_eq!(parse_pptx_slide_number("ppt/slides/slide1.xml"), Some(1));
        assert_eq!(parse_pptx_slide_number("ppt/slides/slide20.xml"), Some(20));
        assert_eq!(parse_pptx_slide_number("ppt/slides/slide.xml"), None);
        assert_eq!(parse_pptx_slide_number("ppt/slides/slide_notes.xml"), None);

        let root = std::env::temp_dir().join("ai_doc_renamer_pptx_order_test");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();

        let pptx_path = root.join("ordered.pptx");
        {
            let file = File::create(&pptx_path).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            // Insert slides in scrambled order to ensure numeric sort is enforced.
            for slide_num in [20usize, 10, 2, 11, 1, 9] {
                let entry_name = format!("ppt/slides/slide{}.xml", slide_num);
                zip.start_file(&entry_name, SimpleFileOptions::default())
                    .unwrap();
                let xml = format!(
                    r#"<?xml version="1.0"?><p:sld xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><p:cSld><p:spTree><p:sp><p:txBody><a:p><a:r><a:t>Topic {}</a:t></a:r></a:p></p:txBody></p:sp></p:spTree></p:cSld></p:sld>"#,
                    slide_num
                );
                zip.write_all(xml.as_bytes()).unwrap();
            }
            zip.finish().unwrap();
        }

        let doc = extract_document_content(&pptx_path).unwrap();
        assert_eq!(doc.page_or_sheet_count, 6);
        assert_eq!(
            doc.headings,
            vec![
                "Slide 1: Topic 1",
                "Slide 2: Topic 2",
                "Slide 3: Topic 9",
                "Slide 4: Topic 10",
                "Slide 5: Topic 11",
                "Slide 6: Topic 20",
            ]
        );

        let pos_2 = doc.normalized_full_text.find("Topic 2").unwrap();
        let pos_9 = doc.normalized_full_text.find("Topic 9").unwrap();
        let pos_10 = doc.normalized_full_text.find("Topic 10").unwrap();
        let pos_11 = doc.normalized_full_text.find("Topic 11").unwrap();
        let pos_20 = doc.normalized_full_text.find("Topic 20").unwrap();
        assert!(pos_2 < pos_9 && pos_9 < pos_10 && pos_10 < pos_11 && pos_11 < pos_20);

        let _ = std::fs::remove_dir_all(&root);
    }
}
