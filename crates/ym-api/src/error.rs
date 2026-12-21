use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Error)]
pub enum Error {
    #[error("network error: {0}")]
    Network(#[from] reqwest::Error),
    #[error("HTTP {status}: {body}")]
    Http { status: u16, body: String },
    #[error("not signed in (token missing or expired)")]
    Unauthorized,
    #[error("not available in your region")]
    RegionRestricted,
    #[error("API error: {0}")]
    Api(String),
    #[error("unexpected response: {0}")]
    Parse(String),
}

impl Error {
    pub fn is_transient(&self) -> bool {
        match self {
            Error::Network(e) => e.is_timeout() || e.is_connect(),
            Error::Http { status, .. } => *status == 429 || *status >= 500,
            _ => false,
        }
    }

    pub fn brief(&self) -> String {
        match self {
            Error::Network(e) if e.is_timeout() => "Request timed out".into(),
            Error::Network(_) => "Network error".into(),
            Error::Http { status, .. } => format!("Server error ({status})"),
            Error::Unauthorized => "Please sign in again".into(),
            Error::RegionRestricted => "Not available in your region".into(),
            Error::Api(m) | Error::Parse(m) => m.clone(),
        }
    }
}
