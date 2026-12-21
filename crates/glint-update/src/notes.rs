pub(crate) fn clean_notes(body: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    for raw in body.lines() {
        let trimmed = raw.trim();
        let lower = trimmed.to_ascii_lowercase();
        if lower.starts_with("## which file") || lower.starts_with("### which file") || lower.starts_with("which file to download") {
            break;
        }
        if trimmed.is_empty() || trimmed.starts_with("---") || trimmed.starts_with('|') {
            continue;
        }
        let stripped = trimmed.trim_start_matches('#').trim();
        let plain = if let Some(rest) = stripped.strip_prefix("- ").or_else(|| stripped.strip_prefix("* ")) { format!("• {}", strip_md(rest)) } else { strip_md(stripped) };
        if !plain.is_empty() {
            lines.push(plain);
        }
        if lines.len() >= 12 {
            break;
        }
    }
    lines.join("\n")
}

fn strip_md(s: &str) -> String {
    s.replace("**", "").replace('`', "").trim().to_owned()
}
