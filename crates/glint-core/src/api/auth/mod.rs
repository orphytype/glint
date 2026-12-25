pub const OAUTH_CLIENT_ID: &str = "23cabbbdc6cd418abb4b39c32c41195d";

pub fn authorize_url() -> String {
    format!("https://oauth.yandex.ru/authorize?response_type=token&client_id={OAUTH_CLIENT_ID}")
}

fn plausible(t: &str) -> Option<String> {
    let t = t.trim();
    let ok = (20..=512).contains(&t.len()) && t.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'));
    ok.then(|| t.to_owned())
}

pub fn extract_token(pasted: &str) -> Option<String> {
    let s = pasted.trim().trim_matches(|c: char| matches!(c, '"' | '\'' | '`' | '<' | '>')).trim();
    const KEY: &str = "access_token=";
    if let Some(i) = s.find(KEY) {
        let rest = &s[i + KEY.len()..];
        let end = rest.find(['&', '#', ' ', '"', '\'', '\r', '\n']).unwrap_or(rest.len());
        return plausible(&rest[..end]);
    }
    let bare = s.strip_prefix("OAuth ").or_else(|| s.strip_prefix("oauth ")).or_else(|| s.strip_prefix("Bearer ")).unwrap_or(s);
    plausible(bare)
}
