use crate::{
    models::{AppConfig, PayloadInfo, UpdateStatus},
    payload,
    util::{self, Log},
};
use reqwest::{
    header::{ACCEPT, IF_NONE_MATCH},
    Client, StatusCode,
};
use serde::Deserialize;
use std::path::Path;

const LATEST_RELEASE: &str =
    "https://api.github.com/repos/marcusccp/cherry-internal/releases/latest";
pub const NO_MOD_RELEASE: &str =
    "No published Cherry mod release found yet. Ready once cherry.js is uploaded.";

#[derive(Deserialize)]
pub struct Release {
    pub tag_name: String,
    pub html_url: String,
    pub assets: Vec<ReleaseAsset>,
}

#[derive(Deserialize)]
pub struct ReleaseAsset {
    pub name: String,
    pub browser_download_url: String,
}

/// Best asset: `cherry*.js`, then `cherry*.zip`, then any `.js`, then any `.zip`.
pub fn pick_mod_asset(assets: &[ReleaseAsset]) -> Option<&str> {
    let rank = |a: &ReleaseAsset| {
        let name = a.name.to_ascii_lowercase();
        let js = name.ends_with(".js");
        (js || name.ends_with(".zip")).then_some((name.contains("cherry"), js))
    };
    let best = assets
        .iter()
        .filter_map(|a| Some((rank(a)?, a)))
        .max_by_key(|(r, _)| *r);
    best.map(|(_, a)| a.browser_download_url.as_str())
}

/// SemVer 2.0.0 precedence key: core, release-before-prerelease flag, then identifiers where
/// numeric ones (by value) sort below alphanumeric ones and a shorter prefix sorts first.
type Version<'a> = ([u64; 3], bool, Vec<(bool, usize, &'a str)>);

fn parse_semver(value: &str) -> Option<Version<'_>> {
    let value = value.trim();
    let value = value
        .strip_prefix(['v', 'V'])
        .unwrap_or(value)
        .split('+')
        .next()?;
    let (core, pre) = value
        .split_once('-')
        .map_or((value, None), |(core, pre)| (core, Some(pre)));
    let mut parts = core.split('.');
    let mut numbers = [0; 3];
    for number in &mut numbers {
        *number = parts
            .next()
            .filter(|p| p.bytes().all(|b| b.is_ascii_digit()))?
            .parse()
            .ok()?;
    }
    let ids = pre.map_or(vec![], |pre| pre.split('.').collect());
    let valid =
        |id: &str| !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    fn key(id: &str) -> (bool, usize, &str) {
        let digits = id.trim_start_matches('0');
        if id.bytes().all(|b| b.is_ascii_digit()) {
            (false, digits.len(), digits)
        } else {
            (true, 0, id)
        }
    }
    (parts.next().is_none() && ids.iter().copied().all(valid))
        .then(|| (numbers, pre.is_none(), ids.into_iter().map(key).collect()))
}

pub fn is_newer_semver(current: &str, candidate: &str) -> bool {
    matches!((parse_semver(current), parse_semver(candidate)), (Some(a), Some(b)) if b > a)
}

async fn latest_release(client: &Client) -> Result<Option<Release>, String> {
    let err = |e: reqwest::Error| format!("GitHub release check failed: {e}");
    let response = client
        .get(LATEST_RELEASE)
        .header(ACCEPT, "application/vnd.github+json")
        .send()
        .await
        .map_err(err)?;
    if response.status() == StatusCode::NOT_FOUND {
        return Ok(None);
    }
    let bytes = response
        .error_for_status()
        .map_err(err)?
        .bytes()
        .await
        .map_err(err)?;
    serde_json::from_slice(&bytes)
        .map(Some)
        .map_err(|e| format!("Cannot read GitHub release details: {e}"))
}

pub async fn check_mod(
    client: &Client,
    dir: &Path,
    cfg: &AppConfig,
    resource_dir: Option<&Path>,
    url: &str,
    status: &mut UpdateStatus,
) -> Result<(), String> {
    let url = url.trim();
    let mut request = client.get(payload::parse_remote_url(url)?);
    let cached = payload::read_cached_payload(dir).ok().map(|(p, m)| {
        let hash = payload::sha256(&p.bytes);
        (p, m, hash)
    });
    let hit = cached.as_ref().filter(|(_, meta, hash)| {
        meta.source_url == url
            && meta
                .sha256_short
                .as_ref()
                .is_none_or(|s| *s == payload::digest_short(hash))
    });
    let etag = hit.and_then(|(_, meta, _)| meta.etag.as_deref());
    if let Some(etag) = etag {
        request = request.header(IF_NONE_MATCH, etag);
    }
    let response = request
        .send()
        .await
        .map_err(|e| format!("Cherry mod update check failed: {e}"))?;
    let (version, hash, available) = match response.status() {
        StatusCode::NOT_MODIFIED => {
            let no_match = "The server returned HTTP 304 without a matching cached Cherry payload.";
            let (p, _, hash) = hit.filter(|_| etag.is_some()).ok_or(no_match)?;
            (p.version.clone(), *hash, false)
        }
        StatusCode::OK => {
            let bytes = response
                .bytes()
                .await
                .map_err(|e| format!("Cannot read remote Cherry payload: {e}"))?;
            let remote = payload::validate(bytes.to_vec())?;
            let hash = payload::sha256(&remote.bytes);
            let remote_meta = payload::PayloadMeta {
                sha256: hash,
                version: remote.version.clone(),
                is_zip: remote.is_zip,
            };
            let current = payload::active_payload_meta(dir, cfg, resource_dir);
            // A stale hosted script must never replace a newer active one.
            let available = current
                .is_none_or(|current| current.sha256 != hash && !payload::is_newer_meta(&remote_meta, &current));
            (remote.version, hash, available)
        }
        StatusCode::NOT_FOUND => {
            status.message = NO_MOD_RELEASE.into();
            return Ok(());
        }
        code => return Err(format!("Cherry mod update check failed with HTTP {code}.")),
    };
    status.mod_update_available = available;
    status.mod_remote_version = version;
    status.mod_remote_sha256 = Some(payload::digest_short(&hash));
    status.mod_download_url = Some(url.into());
    Ok(())
}

pub fn new_status(current_loader_version: &str) -> UpdateStatus {
    UpdateStatus {
        current_loader_version: current_loader_version.into(),
        checked_at: util::utc_rfc3339(),
        ..Default::default()
    }
}

pub async fn check_for_updates(
    dir: &Path,
    cfg: &AppConfig,
    resource_dir: Option<&Path>,
    loader_version: &str,
    log: Log<'_>,
) -> UpdateStatus {
    let mut status = new_status(loader_version);
    let client = match util::http_client() {
        Ok(client) => client,
        Err(e) => {
            let error = format!("Cannot start the update check: {e}");
            log("warn", &error);
            (status.error, status.message) = (Some(error), "Update check failed.".into());
            return status;
        }
    };
    let mut errors = Vec::new();
    let mut release_url = None;
    match latest_release(client).await {
        Ok(Some(release)) => {
            status.loader_update_available = is_newer_semver(loader_version, &release.tag_name);
            release_url = pick_mod_asset(&release.assets).map(str::to_owned);
            status.latest_loader_url = Some(release.html_url);
            status.latest_loader_version = Some(release.tag_name);
        }
        Ok(None) => log("info", "No GitHub release is published yet."),
        Err(error) => errors.push(error),
    }
    let url = release_url.as_deref().unwrap_or(&cfg.remote_payload_url);
    if let Err(error) = check_mod(client, dir, cfg, resource_dir, url, &mut status).await {
        errors.push(error);
    }
    errors.iter().for_each(|e| log("warn", e));
    if !errors.is_empty() {
        status.error = Some(errors.join(" "));
    }
    if status.message.is_empty() {
        let (m, l) = (status.mod_update_available, status.loader_update_available);
        status.message = match (m, l, status.error.is_some()) {
            (true, true, _) => "Cherry mod and loader updates are available.",
            (true, false, _) => "A Cherry mod update is available.",
            (false, true, _) => "A Cherry loader update is available.",
            (false, false, true) => "Update check failed.",
            (false, false, false) => "Cherry mod and loader are up to date.",
        }
        .into();
    }
    status
}

pub async fn apply_mod_update(
    dir: &Path,
    cfg: &mut AppConfig,
    url: Option<&str>,
    log: Log<'_>,
) -> Result<PayloadInfo, String> {
    let info = payload::fetch_remote_payload(dir, cfg, url).await?;
    log("info", "Downloaded and validated the Cherry mod update.");
    Ok(info)
}
