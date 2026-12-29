#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteKind {
    New,
    Changed,
    Fixed,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoteSection {
    pub kind: NoteKind,
    pub heading: String,
    pub items: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReleaseNotes {
    pub summary: Option<String>,
    pub sections: Vec<NoteSection>,
}

impl ReleaseNotes {
    pub fn is_empty(&self) -> bool {
        self.summary.is_none() && self.sections.is_empty()
    }
}

pub fn parse(raw: &str) -> ReleaseNotes {
    let mut summary_lines: Vec<String> = Vec::new();
    let mut sections: Vec<NoteSection> = Vec::new();
    let mut current: Option<NoteSection> = None;
    let mut saw_section = false;

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        if lower.starts_with("which file to download") || lower.starts_with("signing in uses your yandex") {
            break;
        }
        if let Some((kind, heading)) = parse_heading(trimmed) {
            if let Some(sec) = current.take()
                && !sec.items.is_empty()
            {
                sections.push(sec);
            }
            saw_section = true;
            current = Some(NoteSection { kind, heading, items: Vec::new() });
            continue;
        }
        if let Some(item) = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* ")) {
            let cleaned = clean_inline(item);
            if cleaned.is_empty() || is_download_bullet(&cleaned) {
                continue;
            }
            if let Some(sec) = current.as_mut() {
                sec.items.push(cleaned);
            } else {
                saw_section = true;
                sections.push(NoteSection { kind: NoteKind::Other, heading: String::new(), items: vec![cleaned] });
            }
            continue;
        }
        let cleaned = clean_inline(trimmed);
        if cleaned.is_empty() || is_download_bullet(&cleaned) {
            continue;
        }
        if !saw_section {
            summary_lines.push(cleaned);
        } else if let Some(sec) = current.as_mut()
            && let Some(last) = sec.items.last_mut()
        {
            last.push(' ');
            last.push_str(&cleaned);
        }
    }

    if let Some(sec) = current
        && !sec.items.is_empty()
    {
        sections.push(sec);
    }

    let summary = (!summary_lines.is_empty()).then(|| summary_lines.join(" "));
    ReleaseNotes { summary, sections }
}

fn parse_heading(line: &str) -> Option<(NoteKind, String)> {
    let md_heading = line.starts_with('#');
    let bare = line.trim_start_matches('#').trim();
    let colon_heading = bare.ends_with(':') && !bare.contains(". ");
    if !md_heading && !colon_heading {
        return None;
    }
    let name = bare.trim_end_matches(':').trim();
    if name.is_empty() || name.len() > 40 {
        return None;
    }
    let kind = match name.to_ascii_lowercase().as_str() {
        "new" | "added" | "features" => NoteKind::New,
        "changed" | "updated" | "improvements" => NoteKind::Changed,
        "fixed" | "bug fixes" | "fixes" => NoteKind::Fixed,
        _ if md_heading => NoteKind::Other,
        _ => return None,
    };
    Some((kind, name.to_owned()))
}

fn is_download_bullet(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.contains(".exe") || lower.contains(".dmg") || lower.contains(".appimage") || lower.contains(".deb") || lower.contains(".rpm")
}

fn clean_inline(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '`' => {}
            '*' if chars.peek() == Some(&'*') => {
                chars.next();
            }
            _ => out.push(c),
        }
    }
    out.trim().to_owned()
}
