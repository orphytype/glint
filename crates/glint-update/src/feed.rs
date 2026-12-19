//! GitHub Releases feed adapter for `rune-update`.
//!
//! Queries GitHub Releases with ETag caching (`CheckCtx::fetch_manifest_cached`), matches the best
//! verified release asset for the running OS/architecture/install layout, and keeps the release
//! notes and page URL for Glint's update UI.

use std::cmp::Ordering;
use std::sync::{Arc, Mutex};

use rune_update::feed::{CheckCtx, Feed, FeedCandidate, FeedOutcome, compare_semver};
use rune_update::model::{Checksum, DeliveryMode, InstallKind, LinuxPkgKind, Payload, PayloadFormat, TargetArch, TargetOs, UpdateError, UpdateOffer};
use serde::Deserialize;

use crate::{ReleaseInfo, clean_notes};

const RELEASES_URL: &str = "https://api.github.com/repos/orphytype/glint/releases?per_page=5";
const LATEST_URL: &str = "https://api.github.com/repos/orphytype/glint/releases/latest";
const DOWNLOADS_PREFIX: &str = "https://github.com/orphytype/glint/releases/download/";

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

#[derive(Clone, Default)]
pub(crate) struct ReleaseStore {
    inner: Arc<Mutex<Option<ReleaseInfo>>>,
}

impl ReleaseStore {
    pub(crate) fn set(&self, info: ReleaseInfo) {
        if let Ok(mut guard) = self.inner.lock() {
            *guard = Some(info);
        }
    }

    pub(crate) fn get(&self) -> Option<ReleaseInfo> {
        self.inner.lock().ok().and_then(|g| g.clone())
    }
}

pub(crate) struct GlintFeed {
    store: ReleaseStore,
    external_urls: Mutex<Vec<(String, String)>>,
}

impl GlintFeed {
    pub(crate) fn new(store: ReleaseStore) -> Self {
        Self { store, external_urls: Mutex::new(Vec::new()) }
    }

    fn record_external(&self, slug: &str, url: &str) {
        if url.is_empty() {
            return;
        }
        if let Ok(mut map) = self.external_urls.lock() {
            if let Some(entry) = map.iter_mut().find(|(k, _)| k == slug) {
                entry.1 = url.to_owned();
            } else {
                map.push((slug.to_owned(), url.to_owned()));
            }
        }
    }
}

fn clean_tag(tag: &str) -> &str {
    tag.trim().trim_start_matches(['v', 'V'])
}

fn is_prerelease(v: &str) -> bool {
    clean_tag(v).contains('-')
}

fn verified_payload(asset: &ApiAsset, format: PayloadFormat) -> Option<Payload> {
    let name_ok = !asset.name.is_empty() && !asset.name.contains(['/', '\\']);
    if !name_ok || !asset.browser_download_url.starts_with(DOWNLOADS_PREFIX) {
        return None;
    }
    let raw_digest = asset.digest.as_deref()?;
    let checksum = Checksum::parse_tagged(raw_digest).ok()?;
    Some(Payload { format, url: asset.browser_download_url.clone(), size: asset.size, checksum, signature: None, deltas: Vec::new() })
}

fn find_asset<'a>(assets: &'a [ApiAsset], suffix: &str) -> Option<&'a ApiAsset> {
    assets.iter().find(|a| a.name.ends_with(suffix))
}

impl Feed for GlintFeed {
    fn id(&self) -> &str {
        "glint-github-releases"
    }

    fn check(&self, ctx: &CheckCtx<'_>) -> Result<FeedOutcome, UpdateError> {
        let cur = clean_tag(ctx.current_version);
        if compare_semver(cur, cur).is_none() {
            return Err(UpdateError::format(format!("invalid current version: {}", ctx.current_version)));
        }
        let headers = [("Accept".to_owned(), "application/vnd.github+json".to_owned()), ("X-GitHub-Api-Version".to_owned(), "2022-11-28".to_owned())];
        // A stable build only needs the latest full release: the whole release list
        // outgrew rune-update's manifest size cap. Prerelease builds still read the list.
        let cur_pre = is_prerelease(cur);
        let fetched = ctx.fetch_manifest_cached(if cur_pre { RELEASES_URL } else { LATEST_URL }, &headers)?;
        let list: Vec<ApiRelease> = if cur_pre {
            serde_json::from_str(&fetched.body).map_err(|e| UpdateError::format(format!("invalid GitHub releases JSON: {e}")))?
        } else {
            vec![serde_json::from_str(&fetched.body).map_err(|e| UpdateError::format(format!("invalid GitHub release JSON: {e}")))?]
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
            let newer = match &best {
                None => true,
                Some((prev, _)) => compare_semver(ver, prev) == Some(Ordering::Greater),
            };
            if newer {
                best = Some((ver.to_owned(), r));
            }
        }

        let Some((version, rel)) = best else {
            return Ok(if fetched.from_cache { FeedOutcome::NotModified } else { FeedOutcome::UpToDate });
        };

        let notes = clean_notes(&rel.body);
        self.store.set(ReleaseInfo { version: version.clone(), page_url: rel.html_url.clone(), notes: notes.clone() });

        let (payload, fallback_url, target_key) = pick_target(&rel, ctx);
        self.record_external("default", &fallback_url);
        let (delivery, offer_payload) = match payload {
            Some(p) => (DeliveryMode::InAppRestart, Some(p)),
            None => (DeliveryMode::ExternalDownload { url: fallback_url }, None),
        };

        let offer = UpdateOffer { version, channel: ctx.build_channel, sequence: None, notes: (!notes.is_empty()).then_some(notes), delivery, payload: offer_payload };

        Ok(FeedOutcome::Available(Box::new(FeedCandidate {
            offer,
            app: "glint".to_owned(),
            artifact: "desktop".to_owned(),
            channel: ctx.feed_channel.to_owned(),
            target_key,
            fallback: None,
            fallback_target_key: None,
            alternate_sha256s: Vec::new(),
            required: false,
            rollout_percent: 100,
        })))
    }

    fn external_artifact_url(&self, _ctx: &CheckCtx<'_>, target_slug: &str) -> Option<String> {
        let map = self.external_urls.lock().ok()?;
        map.iter().find(|(k, _)| k == target_slug).or_else(|| map.iter().find(|(k, _)| k == "default")).map(|(_, u)| u.clone())
    }
}

fn pick_target(rel: &ApiRelease, ctx: &CheckCtx<'_>) -> (Option<Payload>, String, String) {
    let arch = ctx.platform.arch;
    let page = rel.html_url.clone();
    match ctx.platform.os {
        TargetOs::Windows => {
            let win_arch = match arch {
                TargetArch::Aarch64 => "arm64",
                TargetArch::X86_64 => "x64",
            };
            let zst_suffix = format!("-windows-{win_arch}.tar.zst");
            let zip_suffix = format!("-windows-{win_arch}-portable.zip");
            let setup_suffix = format!("-windows-{win_arch}-setup.exe");
            let payload = find_asset(&rel.assets, &zst_suffix)
                .and_then(|a| verified_payload(a, PayloadFormat::TarZst))
                .or_else(|| find_asset(&rel.assets, &zip_suffix).and_then(|a| verified_payload(a, PayloadFormat::Zip)));
            let fallback = find_asset(&rel.assets, &setup_suffix).map(|a| a.browser_download_url.clone()).unwrap_or(page);
            (payload, fallback, format!("windows-{win_arch}"))
        }
        TargetOs::Linux => {
            let linux_arch = match arch {
                TargetArch::Aarch64 => "aarch64",
                TargetArch::X86_64 => "x86_64",
            };
            let deb_arch = match arch {
                TargetArch::Aarch64 => "arm64",
                TargetArch::X86_64 => "amd64",
            };
            let appimage_suffix = format!("-{linux_arch}.AppImage");
            let zst_suffix = format!("-linux-{linux_arch}.tar.zst");
            let deb_suffix = format!("_{deb_arch}.deb");
            let rpm_suffix = format!(".{linux_arch}.rpm");
            match ctx.platform.install {
                InstallKind::Linux(LinuxPkgKind::AppImage) => {
                    let payload = find_asset(&rel.assets, &appimage_suffix).and_then(|a| verified_payload(a, PayloadFormat::AppImage));
                    let fallback = find_asset(&rel.assets, &appimage_suffix).map(|a| a.browser_download_url.clone()).unwrap_or(page);
                    (payload, fallback, format!("linux-{linux_arch}-appimage"))
                }
                InstallKind::Linux(LinuxPkgKind::Unpacked) => {
                    let payload = find_asset(&rel.assets, &zst_suffix).and_then(|a| verified_payload(a, PayloadFormat::TarZst));
                    (payload, page, format!("linux-{linux_arch}-zst"))
                }
                InstallKind::Linux(LinuxPkgKind::Deb) => {
                    let url = find_asset(&rel.assets, &deb_suffix).map(|a| a.browser_download_url.clone()).unwrap_or(page);
                    (None, url, format!("linux-{linux_arch}-deb"))
                }
                InstallKind::Linux(LinuxPkgKind::Rpm) => {
                    let url = find_asset(&rel.assets, &rpm_suffix).map(|a| a.browser_download_url.clone()).unwrap_or(page);
                    (None, url, format!("linux-{linux_arch}-rpm"))
                }
                _ => (None, page, format!("linux-{linux_arch}")),
            }
        }
        TargetOs::Macos => {
            let mac_arch = match arch {
                TargetArch::Aarch64 => "arm64",
                TargetArch::X86_64 => "x64",
            };
            let payload = find_asset(&rel.assets, "-macos.tar.zst")
                .and_then(|a| verified_payload(a, PayloadFormat::TarZst))
                .or_else(|| find_asset(&rel.assets, "-macos.zip").and_then(|a| verified_payload(a, PayloadFormat::Zip)));
            let fallback = find_asset(&rel.assets, "-macos.dmg").map(|a| a.browser_download_url.clone()).unwrap_or(page);
            (payload, fallback, format!("macos-{mac_arch}"))
        }
    }
}
