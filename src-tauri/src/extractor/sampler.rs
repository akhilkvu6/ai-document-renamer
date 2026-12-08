/// Maximum character budget for the sampled representation sent to local AI.
pub const DEFAULT_SAMPLE_CHAR_BUDGET: usize = 12_000;

/// Builds a representative multi-region sample from extracted document sections.
/// Preserves title, headings, and table-of-contents lines first, then samples
/// across beginning, middle, and ending sections so large documents are never
/// judged solely by their first page.
pub fn build_intelligent_sample(
    title: Option<&str>,
    headings: &[String],
    toc_lines: &[String],
    sections: &[String],
    max_chars: usize,
) -> String {
    let mut out = String::new();

    if let Some(t) = title {
        let trimmed = t.trim();
        if !trimmed.is_empty() {
            out.push_str("TITLE: ");
            out.push_str(trimmed);
            out.push_str("\n\n");
        }
    }

    if !toc_lines.is_empty() {
        out.push_str("TABLE OF CONTENTS / STRUCTURE:\n");
        for line in toc_lines.iter().take(25) {
            out.push_str("- ");
            out.push_str(line.trim());
            out.push('\n');
        }
        out.push('\n');
    }

    if !headings.is_empty() {
        out.push_str("HEADINGS:\n");
        for h in headings.iter().take(30) {
            out.push_str("- ");
            out.push_str(h.trim());
            out.push('\n');
        }
        out.push('\n');
    }

    let joined_len: usize = sections.iter().map(|s| s.len() + 2).sum();
    if out.len() + joined_len <= max_chars {
        for s in sections {
            if !s.trim().is_empty() {
                out.push_str(s.trim());
                out.push_str("\n\n");
            }
        }
        return out.trim().to_string();
    }

    // Large document: pick evenly distributed sections (first, middle intervals, last).
    let remaining_budget = max_chars.saturating_sub(out.len());
    if sections.is_empty() || remaining_budget < 200 {
        return out.chars().take(max_chars).collect();
    }

    let target_slots = 8.min(sections.len());
    let mut selected_indices = Vec::with_capacity(target_slots);
    for slot in 0..target_slots {
        let idx = if target_slots == 1 {
            0
        } else {
            slot * (sections.len() - 1) / (target_slots - 1)
        };
        if !selected_indices.contains(&idx) {
            selected_indices.push(idx);
        }
    }

    let per_slot_budget = (remaining_budget / selected_indices.len().max(1)).max(250);
    for idx in selected_indices {
        let section = sections[idx].trim();
        if section.is_empty() {
            continue;
        }
        out.push_str(&format!("[Section {}/{}]\n", idx + 1, sections.len()));
        let snippet: String = section.chars().take(per_slot_budget).collect();
        out.push_str(&snippet);
        out.push_str("\n\n");
        if out.len() >= max_chars {
            break;
        }
    }

    out.chars().take(max_chars).collect()
}

/// Identifies likely table-of-contents or heading lines from plain text lines.
pub fn detect_headings_and_toc(text: &str) -> (Vec<String>, Vec<String>) {
    let mut headings = Vec::new();
    let mut toc_lines = Vec::new();
    let mut in_toc = false;

    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.len() > 140 {
            continue;
        }

        let lower = line.to_ascii_lowercase();
        if lower == "table of contents" || lower == "contents" {
            in_toc = true;
            continue;
        }

        if in_toc {
            if toc_lines.len() < 25
                && (line.contains("..") || line.chars().any(|c| c.is_ascii_digit()))
            {
                toc_lines.push(line.to_string());
                continue;
            } else {
                in_toc = false;
            }
        }

        let looks_like_heading = (lower.starts_with("chapter ")
            || lower.starts_with("module ")
            || lower.starts_with("unit ")
            || lower.starts_with("section ")
            || lower.starts_with("part ")
            || (line.len() >= 4
                && line.len() <= 72
                && line.chars().filter(|c| c.is_alphabetic()).count() >= 3
                && line == line.to_uppercase()))
            && !headings.contains(&line.to_string());

        if looks_like_heading && headings.len() < 30 {
            headings.push(line.to_string());
        }
    }

    (headings, toc_lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_across_beginning_middle_and_end_for_large_documents() {
        let sections: Vec<String> = (1..=20)
            .map(|i| format!("Section {} body {}", i, "word ".repeat(300)))
            .collect();
        let headings = vec![
            "Chapter 1 Intro".to_string(),
            "Chapter 20 Conclusion".to_string(),
        ];
        let sample = build_intelligent_sample(
            Some("Distributed Systems Syllabus"),
            &headings,
            &[],
            &sections,
            4000,
        );

        assert!(sample.contains("TITLE: Distributed Systems Syllabus"));
        assert!(sample.contains("[Section 1/20]"));
        assert!(sample.contains("[Section 20/20]"));
        assert!(sample.chars().count() <= 4000);
    }
}
