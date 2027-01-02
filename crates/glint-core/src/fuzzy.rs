use std::sync::{Mutex, OnceLock};

pub struct Query {
    forms: Vec<Form>,
}

struct Form {
    words: Vec<Vec<u8>>,
    fuzzy: bool,
}

pub type Tier = u8;
const EXACT: Tier = 0;

struct Scratch {
    buf_a: Vec<u8>,
    buf_b: Vec<u8>,
    buf_c: Vec<u8>,
    folded: Vec<u8>,
    joined: Vec<u8>,
    word_ranges: Vec<(usize, usize)>,
    dp0: Vec<usize>,
    dp1: Vec<usize>,
    dp2: Vec<usize>,
}

impl Scratch {
    fn new() -> Self {
        Scratch {
            buf_a: Vec::with_capacity(128),
            buf_b: Vec::with_capacity(128),
            buf_c: Vec::with_capacity(128),
            folded: Vec::with_capacity(256),
            joined: Vec::with_capacity(256),
            word_ranges: Vec::with_capacity(16),
            dp0: Vec::new(),
            dp1: Vec::new(),
            dp2: Vec::new(),
        }
    }
}

static SCRATCH: OnceLock<Mutex<Scratch>> = OnceLock::new();

impl Query {
    pub fn new(text: &str) -> Option<Query> {
        let words = split(&fold(text));
        if words.is_empty() {
            return None;
        }
        let mut forms = vec![Form { words, fuzzy: true }];
        if let Some(other) = other_layout(text) {
            let words = split(&fold(&other));
            if !words.is_empty() && forms.iter().all(|f| f.words != words) {
                forms.push(Form { words, fuzzy: false });
            }
        }
        Some(Query { forms })
    }

    pub fn tier(&self, fields: &[&str]) -> Option<Tier> {
        let scratch = SCRATCH.get_or_init(|| Mutex::new(Scratch::new()));
        let mut sc = match scratch.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        let s = &mut *sc;
        s.folded.clear();
        for f in fields {
            fold_into(f, &mut s.buf_a, &mut s.buf_b, &mut s.buf_c, &mut s.folded);
            s.folded.push(b' ');
        }
        s.joined.clear();
        s.word_ranges.clear();
        let mut i = 0usize;
        let len = s.folded.len();
        while i < len {
            while i < len && s.folded[i] == b' ' {
                i += 1;
            }
            let start = i;
            while i < len && s.folded[i] != b' ' {
                i += 1;
            }
            if i > start {
                s.word_ranges.push((start, i));
                s.joined.extend_from_slice(&s.folded[start..i]);
            }
        }
        let folded = &s.folded;
        let joined = &s.joined;
        let word_ranges = &s.word_ranges;
        let dp0 = &mut s.dp0;
        let dp1 = &mut s.dp1;
        let dp2 = &mut s.dp2;
        self.forms.iter().filter_map(|form| form.tier(folded, joined, word_ranges, dp0, dp1, dp2)).min()
    }

    pub fn matches(&self, fields: &[&str]) -> bool {
        self.tier(fields).is_some()
    }

    pub fn exact(&self, fields: &[&str]) -> bool {
        self.tier(fields) == Some(EXACT)
    }
}

pub fn best(tiers: impl IntoIterator<Item = Option<Tier>>) -> Vec<usize> {
    let all: Vec<(usize, Tier)> = tiers.into_iter().enumerate().filter_map(|(i, t)| Some((i, t?))).collect();
    let Some(top) = all.iter().map(|&(_, t)| t).min() else { return Vec::new() };
    all.into_iter().filter(|&(_, t)| t == top).map(|(i, _)| i).collect()
}

pub fn other_layout(text: &str) -> Option<String> {
    const EN: [char; 33] =
        ['q', 'w', 'e', 'r', 't', 'y', 'u', 'i', 'o', 'p', '[', ']', 'a', 's', 'd', 'f', 'g', 'h', 'j', 'k', 'l', ';', '\'', 'z', 'x', 'c', 'v', 'b', 'n', 'm', ',', '.', '`'];
    const RU: [char; 33] =
        ['й', 'ц', 'у', 'к', 'е', 'н', 'г', 'ш', 'щ', 'з', 'х', 'ъ', 'ф', 'ы', 'в', 'а', 'п', 'р', 'о', 'л', 'д', 'ж', 'э', 'я', 'ч', 'с', 'м', 'и', 'т', 'ь', 'б', 'ю', 'ё'];
    let cyrillic = text.chars().any(|c| RU.contains(&c.to_lowercase().next().unwrap_or(c)));
    let (from, to) = if cyrillic { (&RU, &EN) } else { (&EN, &RU) };
    let mut out = String::with_capacity(text.len());
    let mut changed = false;
    for c in text.chars() {
        let low = c.to_lowercase().next().unwrap_or(c);
        match from.iter().position(|&x| x == low) {
            Some(i) if c != low => {
                let mapped = to[i].to_uppercase().next().unwrap_or(to[i]);
                changed |= mapped != c;
                out.push(mapped);
            }
            Some(i) => {
                changed |= to[i] != c;
                out.push(to[i]);
            }
            None => out.push(c),
        }
    }
    changed.then_some(out)
}

impl Form {
    fn tier(&self, folded: &[u8], joined: &[u8], word_ranges: &[(usize, usize)], dp0: &mut Vec<usize>, dp1: &mut Vec<usize>, dp2: &mut Vec<usize>) -> Option<Tier> {
        let mut worst = EXACT;
        for w in &self.words {
            let t = if find(folded, w) || find(joined, w) {
                EXACT
            } else if self.fuzzy
                && let Some(off) = near(folded, word_ranges, w, dp0, dp1, dp2)
            {
                off
            } else {
                return None;
            };
            worst = worst.max(t);
        }
        Some(worst)
    }
}

fn near(folded: &[u8], word_ranges: &[(usize, usize)], w: &[u8], dp0: &mut Vec<usize>, dp1: &mut Vec<usize>, dp2: &mut Vec<usize>) -> Option<Tier> {
    let n = w.len();
    if n < 3 {
        return None;
    }
    let k = match n {
        3 => 0,
        4..=5 => 1,
        6..=8 => 2,
        _ => 3,
    };
    let mut typo: Option<usize> = None;
    if k > 0 {
        for &(s, e) in word_ranges {
            let d = prefix_distance(w, &folded[s..e], k, dp0, dp1, dp2);
            if d <= k {
                typo = Some(typo.map_or(d, |cur| cur.min(d)));
                if d == 1 {
                    break;
                }
            }
        }
    }
    let gap = if typo.is_none() && word_ranges.iter().any(|&(s, e)| skipped(w, &folded[s..e])) { Some(k + 1) } else { None };
    typo.or(gap).map(|d| d as Tier)
}

#[inline]
fn find(hay: &[u8], w: &[u8]) -> bool {
    let wlen = w.len();
    if wlen == 0 {
        return true;
    }
    if wlen > hay.len() {
        return false;
    }
    let first = w[0];
    let last = hay.len() - wlen;
    let mut i = 0usize;
    while i <= last {
        if hay[i] == first && &hay[i..i + wlen] == w {
            return true;
        }
        i += 1;
    }
    false
}

fn skipped(w: &[u8], h: &[u8]) -> bool {
    if w.len() < 3 || w.first() != h.first() || w.len() * 2 < h.len() {
        return false;
    }
    let mut it = h.iter();
    w.iter().all(|c| it.any(|x| x == c))
}

fn prefix_distance_slices(w: &[u8], h: &[u8], k: usize, prev2: &mut [usize], prev: &mut [usize], cur: &mut [usize]) -> usize {
    let (m, n) = (w.len(), h.len());
    for (j, slot) in prev.iter_mut().enumerate().take(n + 1) {
        *slot = j;
    }
    let (mut p2, mut p1, mut p0) = (prev2, prev, cur);
    for i in 1..=m {
        p0[0] = i;
        let mut row_min = i;
        let wi = w[i - 1];
        let wi_prev = if i > 1 { w[i - 2] } else { 0 };
        for j in 1..=n {
            let hj = h[j - 1];
            let cost = usize::from(wi != hj);
            let mut d = (p1[j] + 1).min(p0[j - 1] + 1).min(p1[j - 1] + cost);
            if i > 1 && j > 1 && wi == h[j - 2] && wi_prev == hj {
                d = d.min(p2[j - 2] + 1);
            }
            p0[j] = d;
            if d < row_min {
                row_min = d;
            }
        }
        if row_min > k {
            return row_min;
        }
        std::mem::swap(&mut p2, &mut p1);
        std::mem::swap(&mut p1, &mut p0);
    }
    p1.iter().take(n + 1).copied().min().unwrap_or(m)
}

fn prefix_distance(w: &[u8], h: &[u8], k: usize, dp0: &mut Vec<usize>, dp1: &mut Vec<usize>, dp2: &mut Vec<usize>) -> usize {
    let n = h.len().min(w.len() + k);
    let h_slice = &h[..n];
    if n < 64 {
        let mut s0 = [0usize; 64];
        let mut s1 = [0usize; 64];
        let mut s2 = [0usize; 64];
        return prefix_distance_slices(w, h_slice, k, &mut s0, &mut s1, &mut s2);
    }
    let need = n + 1;
    if dp0.len() < need {
        dp0.resize(need, 0);
        dp1.resize(need, 0);
        dp2.resize(need, 0);
    }
    prefix_distance_slices(w, h_slice, k, &mut dp0[..need], &mut dp1[..need], &mut dp2[..need])
}

fn split(folded: &str) -> Vec<Vec<u8>> {
    folded.split(' ').filter(|w| !w.is_empty()).map(|w| w.as_bytes().to_vec()).collect()
}

#[inline]
fn is_vowel(b: u8) -> bool {
    matches!(b, b'a' | b'e' | b'i' | b'o' | b'u')
}

fn replace_bytes_into(src: &[u8], from: &[u8], to: &[u8], dst: &mut Vec<u8>) -> bool {
    let flen = from.len();
    if flen == 0 || flen > src.len() {
        return false;
    }
    let first = from[0];
    let mut pos = 0usize;
    let limit = src.len() - flen;
    let mut found = false;
    let mut i = 0usize;
    while i <= limit {
        if src[i] == first && &src[i..i + flen] == from {
            if !found {
                dst.clear();
                found = true;
            }
            dst.extend_from_slice(&src[pos..i]);
            dst.extend_from_slice(to);
            i += flen;
            pos = i;
        } else {
            i += 1;
        }
    }
    if found {
        dst.extend_from_slice(&src[pos..]);
    }
    found
}

fn sound_alike_into(w: &[u8], cur: &mut Vec<u8>, tmp: &mut Vec<u8>, out: &mut Vec<u8>) {
    const SAME: [(&[u8], &[u8]); 14] = [
        (b"shch", b"sh"),
        (b"sch", b"sh"),
        (b"tch", b"ch"),
        (b"kh", b"h"),
        (b"ts", b"c"),
        (b"tz", b"c"),
        (b"ph", b"f"),
        (b"ck", b"k"),
        (b"ja", b"ya"),
        (b"ju", b"yu"),
        (b"x", b"ks"),
        (b"w", b"v"),
        (b"q", b"k"),
        (b"j", b"y"),
    ];
    let has_trigger = w.iter().any(|&b| matches!(b, b's' | b't' | b'k' | b'p' | b'c' | b'j' | b'x' | b'w' | b'q'));
    if !has_trigger {
        out.extend_from_slice(w);
        return;
    }
    cur.clear();
    cur.extend_from_slice(w);
    for (from, to) in SAME {
        if replace_bytes_into(cur, from, to, tmp) {
            std::mem::swap(cur, tmp);
        }
    }
    out.extend_from_slice(cur);
}

fn fold_into(text: &str, buf_a: &mut Vec<u8>, buf_b: &mut Vec<u8>, buf_c: &mut Vec<u8>, out: &mut Vec<u8>) {
    buf_a.clear();
    for c in text.chars().flat_map(char::to_lowercase) {
        let s: &[u8] = match c {
            'a'..='z' | '0'..='9' => {
                buf_a.push(c as u8);
                continue;
            }
            'а' | 'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' => b"a",
            'б' => b"b",
            'в' => b"v",
            'г' => b"g",
            'д' => b"d",
            'е' | 'ё' | 'э' | 'è' | 'é' | 'ê' | 'ë' | 'ē' => b"e",
            'ж' => b"zh",
            'з' | 'ž' | 'ź' | 'ż' => b"z",
            'и' | 'і' | 'ì' | 'í' | 'î' | 'ï' => b"i",
            'й' | 'ы' | 'ý' | 'ÿ' => b"y",
            'к' => b"k",
            'л' | 'ł' => b"l",
            'м' => b"m",
            'н' | 'ñ' | 'ń' => b"n",
            'о' | 'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' => b"o",
            'п' => b"p",
            'р' => b"r",
            'с' | 'š' | 'ś' => b"s",
            'т' => b"t",
            'у' | 'ù' | 'ú' | 'û' | 'ü' => b"u",
            'ф' => b"f",
            'х' => b"h",
            'ц' | 'ç' | 'č' | 'ć' => b"c",
            'ч' => b"ch",
            'ш' | 'щ' => b"sh",
            'ю' => b"yu",
            'я' => b"ya",
            'ь' | 'ъ' | '\'' | '’' | '`' => b"",
            'ß' => b"ss",
            _ => b" ",
        };
        buf_a.extend_from_slice(s);
    }
    let len = buf_a.len();
    let mut prev_orig = 0u8;
    for i in 0..len {
        let cur = buf_a[i];
        let after_vowel = i > 0 && is_vowel(prev_orig);
        let before_vowel = i + 1 < len && is_vowel(buf_a[i + 1]);
        if cur == b'y' && after_vowel && !before_vowel {
            buf_a[i] = b'i';
        }
        prev_orig = cur;
    }
    let mut first_word = true;
    let mut i = 0usize;
    while i < len {
        while i < len && buf_a[i] == b' ' {
            i += 1;
        }
        let start = i;
        while i < len && buf_a[i] != b' ' {
            i += 1;
        }
        if i > start {
            if !first_word {
                out.push(b' ');
            }
            first_word = false;
            sound_alike_into(&buf_a[start..i], buf_b, buf_c, out);
        }
    }
}

pub fn fold(text: &str) -> String {
    let mut a = Vec::with_capacity(text.len());
    let mut b = Vec::new();
    let mut c = Vec::new();
    let mut out = Vec::with_capacity(text.len());
    fold_into(text, &mut a, &mut b, &mut c, &mut out);
    String::from_utf8(out).unwrap_or_default()
}
