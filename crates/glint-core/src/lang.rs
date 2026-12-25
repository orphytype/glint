#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Lang {
    Ru,
    #[default]
    En,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::Ru => "ru",
            Lang::En => "en",
        }
    }

    pub fn from_code(code: &str) -> Option<Lang> {
        match code.to_ascii_lowercase().get(..2)? {
            "ru" | "be" | "uk" | "kk" => Some(Lang::Ru),
            "en" => Some(Lang::En),
            _ => None,
        }
    }

    pub fn from_env() -> Option<Lang> {
        for var in ["GLINT_LANG", "LC_ALL", "LANG"] {
            if let Some(l) = std::env::var(var).ok().and_then(|v| Lang::from_code(&v)) {
                return Some(l);
            }
        }
        None
    }

    pub fn tracks(self, n: usize) -> String {
        let count = group_digits(n as u64, self);
        match self {
            Lang::En => format!("{count} {}", if n == 1 { "track" } else { "tracks" }),
            Lang::Ru => format!("{count} {}", plural_ru(n, "трек", "трека", "треков")),
        }
    }

    pub fn duration(self, secs: u64) -> String {
        let (h, m) = (secs / 3600, (secs / 60) % 60);
        match (self, h) {
            (Lang::En, 0) => format!("{m} min"),
            (Lang::En, _) => format!("{h} h {m:02} min"),
            (Lang::Ru, 0) => format!("{m} мин"),
            (Lang::Ru, _) => format!("{h} ч {m:02} мин"),
        }
    }

    pub fn approx_size(self, bytes: u64) -> String {
        let mb = bytes as f64 / (1024.0 * 1024.0);
        if mb >= 1024.0 {
            let gb = decimal(self, mb / 1024.0);
            match self {
                Lang::En => format!("~{gb} GB"),
                Lang::Ru => format!("~{gb} ГБ"),
            }
        } else {
            let mb = mb.round().max(1.0) as u64;
            match self {
                Lang::En => format!("~{mb} MB"),
                Lang::Ru => format!("~{mb} МБ"),
            }
        }
    }

    pub fn month(self, n: u32) -> &'static str {
        const EN: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
        const RU: [&str; 12] = ["января", "февраля", "марта", "апреля", "мая", "июня", "июля", "августа", "сентября", "октября", "ноября", "декабря"];
        let i = (n.max(1) as usize).min(12) - 1;
        match self {
            Lang::En => EN[i],
            Lang::Ru => RU[i],
        }
    }
}

fn decimal(lang: Lang, n: f64) -> String {
    let text = format!("{n:.1}");
    match lang {
        Lang::Ru => text.replace('.', ","),
        Lang::En => text,
    }
}

pub fn group_digits(n: u64, lang: Lang) -> String {
    let sep = match lang {
        Lang::Ru => '\u{00a0}',
        Lang::En => ',',
    };
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 * 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(sep);
        }
        out.push(c);
    }
    out
}

pub fn release_date(date: &str, lang: Lang) -> String {
    let date = date.trim();
    let Some(head) = date.get(..10) else { return date.to_owned() };
    let mut parts = head.split('-');
    let (Some(y), Some(m), Some(d)) = (parts.next(), parts.next(), parts.next()) else { return date.to_owned() };
    let (Ok(y), Ok(m), Ok(d)) = (y.parse::<u32>(), m.parse::<u32>(), d.parse::<u32>()) else { return date.to_owned() };
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return date.to_owned();
    }
    format!("{d} {} {y}", lang.month(m))
}

fn plural_ru(n: usize, one: &'static str, few: &'static str, many: &'static str) -> &'static str {
    let (m10, m100) = (n % 10, n % 100);
    if m10 == 1 && m100 != 11 {
        one
    } else if (2..=4).contains(&m10) && !(12..=14).contains(&m100) {
        few
    } else {
        many
    }
}
