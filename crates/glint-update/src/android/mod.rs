use std::cmp::Ordering;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use rune_update::feed::compare_semver;
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::{Method, clean_notes};

const RELEASES: &str = "https://api.github.com/repos/orphytype/glint/releases?per_page=5";
const LATEST: &str = "https://api.github.com/repos/orphytype/glint/releases/latest";
const DOWNLOADS: &str = "https://github.com/orphytype/glint/releases/download/";
const MAX_DOWNLOAD: u64 = 400 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("network: {0}")]
    Network(#[from] reqwest::Error),
    #[error("unexpected answer: {0}")]
    Unexpected(String),
    #[error("the download does not match its checksum")]
    Checksum,
    #[error("{0}")]
    Io(#[from] std::io::Error),
    #[error("this copy of Glint cannot update itself")]
    Unsupported,
}

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asset {
    pub name: String,
    pub url: String,
    pub size: u64,
    pub sha256: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    pub page_url: String,
    pub notes: String,
    pub asset: Option<Asset>,
}

#[derive(Deserialize)]
struct ApiRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    assets: Vec<ApiAsset>,
}

#[derive(Deserialize)]
struct ApiAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    digest: Option<String>,
}

fn http() -> Result<reqwest::Client> {
    let roots = webpki_root_certs::TLS_SERVER_ROOT_CERTS.iter().map(|cert| reqwest::Certificate::from_der(cert.as_ref())).collect::<reqwest::Result<Vec<_>>>()?;
    Ok(reqwest::Client::builder()
        .user_agent(concat!("Glint/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(10))
        .read_timeout(Duration::from_secs(30))
        .tls_certs_only(roots)
        .redirect(reqwest::redirect::Policy::custom(|attempt| if attempt.url().scheme() == "https" && attempt.previous().len() < 8 { attempt.follow() } else { attempt.stop() }))
        .build()?)
}

fn clean_tag(tag: &str) -> &str {
    tag.trim().trim_start_matches(['v', 'V'])
}

fn is_prerelease(v: &str) -> bool {
    clean_tag(v).contains('-')
}

pub async fn check(current: &str, _method: Method) -> Result<Option<Release>> {
    let cur = clean_tag(current);
    if compare_semver(cur, cur).is_none() {
        return Err(Error::Unexpected(format!("own version {current:?}")));
    }
    let cur_pre = is_prerelease(cur);
    let url = if cur_pre { RELEASES } else { LATEST };
    let text = http()?.get(url).header("Accept", "application/vnd.github+json").header("X-GitHub-Api-Version", "2022-11-28").send().await?.error_for_status()?.text().await?;
    let list: Vec<ApiRelease> = if cur_pre {
        serde_json::from_str(&text).map_err(|e| Error::Unexpected(format!("releases JSON: {e}")))?
    } else {
        vec![serde_json::from_str(&text).map_err(|e| Error::Unexpected(format!("release JSON: {e}")))?]
    };
    let mut best: Option<(String, ApiRelease)> = None;
    for r in list.into_iter().filter(|r| !r.draft) {
        let ver = clean_tag(&r.tag_name);
        if !cur_pre && is_prerelease(ver) {
            continue;
        }
        if compare_semver(ver, cur) != Some(Ordering::Greater) {
            continue;
        }
        let is_newer = match &best {
            None => true,
            Some((prev, _)) => compare_semver(ver, prev) == Some(Ordering::Greater),
        };
        if is_newer {
            best = Some((ver.to_owned(), r));
        }
    }
    Ok(best.map(|(version, r)| {
        let asset = r
            .assets
            .iter()
            .find(|a| a.name.ends_with("-android-arm64.apk") || a.name.ends_with("-arm64-v8a.apk"))
            .or_else(|| r.assets.iter().find(|a| a.name.ends_with(".apk")))
            .and_then(trusted);
        Release { version, page_url: r.html_url, notes: clean_notes(&r.body), asset }
    }))
}

fn trusted(a: &ApiAsset) -> Option<Asset> {
    let hash = a.digest.as_deref()?.strip_prefix("sha256:")?.to_ascii_lowercase();
    let name_ok = !a.name.is_empty() && !a.name.contains(['/', '\\']);
    (a.browser_download_url.starts_with(DOWNLOADS) && hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()) && name_ok).then(|| Asset {
        name: a.name.clone(),
        url: a.browser_download_url.clone(),
        size: a.size,
        sha256: hash,
    })
}

pub fn download_path(base_dir: Option<&Path>, asset: &Asset) -> Result<PathBuf> {
    let dir = base_dir.map_or_else(|| std::env::temp_dir().join("glint-update"), Path::to_path_buf);
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join(&asset.name))
}

pub fn is_verified(path: &Path, asset: &Asset) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() || (asset.size > 0 && meta.len() != asset.size) {
        return false;
    }
    let Ok(mut file) = std::fs::File::open(path) else {
        return false;
    };
    let mut hash = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let read = match file.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(_) => return false,
        };
        hash.update(&buf[..read]);
    }
    let hex: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    hex == asset.sha256
}

pub async fn download(asset: &Asset, dest: &Path, mut progress: impl FnMut(u64, u64)) -> Result<()> {
    if !asset.url.starts_with(DOWNLOADS) {
        return Err(Error::Unsupported);
    }
    let mut resp = http()?.get(&asset.url).send().await?.error_for_status()?;
    let total = resp.content_length().unwrap_or(asset.size);
    let limit = if asset.size > 0 { asset.size.min(MAX_DOWNLOAD) } else { MAX_DOWNLOAD };
    let mut part = dest.as_os_str().to_owned();
    part.push(".part");
    let part = PathBuf::from(part);
    let result = async {
        let mut out = std::fs::File::create(&part)?;
        let mut hash = Sha256::new();
        let mut got = 0u64;
        while let Some(chunk) = resp.chunk().await? {
            got += chunk.len() as u64;
            if got > limit {
                return Err(Error::Unexpected("the file is larger than the release says".into()));
            }
            hash.update(&chunk);
            out.write_all(&chunk)?;
            progress(got, total);
        }
        out.flush()?;
        drop(out);
        let hex: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
        if hex != asset.sha256 {
            return Err(Error::Checksum);
        }
        std::fs::rename(&part, dest)?;
        Ok(())
    }
    .await;
    if result.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    result
}
