use crate::{
    guard,
    models::{AppConfig, PayloadInfo, ResolvedPayload},
    util::{self, atomic_write, hex_lower},
};
use flate2::read::DeflateDecoder;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Cursor, Read, Write},
    path::{Path, PathBuf},
    sync::Mutex,
    time::Duration,
};
use zip::{ZipArchive, ZipWriter};

mod embedded {
    include!(concat!(env!("OUT_DIR"), "/embedded_payload.rs"));
}

type R<T> = Result<T, String>;
const CACHE: &str = "cached-cherry.payload";
const CACHE_MAGIC: &[u8; 5] = b"CHRY\x01";
const META: &str = "remote-meta.json";
const BOM: char = '\u{feff}';
const NO_SCRIPT: &str = "Select a non-empty UTF-8 Cherry script or GP-Next ZIP pack.";
pub const HTML_ERROR: &str = "Selected file is an HTML preview/page, not a standalone Cherry .js script or GP-Next .zip pack.";
pub const MAX_UNPACKED: u64 = 32 << 20;
static CACHE_LOCK: Mutex<()> = Mutex::new(());
/// Payload, `updated_at` (remote cache only) and the local path (local mode only).
type Source = (ResolvedPayload, Option<String>, Option<PathBuf>);

#[derive(Debug, Clone)]
pub struct PayloadMeta {
    pub sha256: [u8; 32],
    pub version: Option<String>,
    pub is_zip: bool,
}

#[derive(Serialize, Deserialize)]
pub struct RemoteMeta {
    pub updated_at: String,
    pub source_url: String,
    #[serde(default)]
    pub etag: Option<String>,
    #[serde(default)]
    pub sha256_short: Option<String>,
}

fn reconstruct_master_key() -> [u8; 32] {
    let mut key = [0u8; 32];
    for share in &embedded::KEY_SHARES {
        for (dst, &s) in key.iter_mut().zip(share.iter()) {
            *dst ^= s;
        }
    }
    key
}

fn derive_cache_key() -> [u8; 32] {
    let mut master = reconstruct_master_key();
    let mut h = Sha256::new();
    h.update(master);
    h.update(b"cherry-cache-v1");
    guard::wipe_bytes(&mut master);
    h.finalize().into()
}

fn decode_bound_pubkey() -> Vec<u8> {
    embedded::PUBKEY_BOUND_ENC
        .iter()
        .enumerate()
        .map(|(i, &b)| b ^ embedded::STR_MASK[i & 31])
        .collect()
}

pub fn embedded_meta() -> PayloadMeta {
    PayloadMeta {
        sha256: embedded::EMBEDDED_SHA256,
        version: embedded::EMBEDDED_VERSION.map(str::to_owned),
        is_zip: false,
    }
}

pub fn embedded_payload_info(cfg: &AppConfig) -> PayloadInfo {
    PayloadInfo {
        source_mode: cfg.payload_mode.clone(),
        local_path: None,
        remote_url: cfg.remote_payload_url.clone(),
        ready: true,
        version: embedded::EMBEDDED_VERSION.map(str::to_owned),
        sha256_short: Some(digest_short(&embedded::EMBEDDED_SHA256)),
        size_bytes: Some(embedded::EMBEDDED_SIZE),
        is_gpnext_zip: false,
        updated_at: None,
        error: None,
    }
}

/// Decrypts, authenticates, and inflates the embedded payload strictly on demand.
pub fn decrypt_embedded_payload() -> R<ResolvedPayload> {
    guard::verify_runtime_or_abort();
    let mut master = reconstruct_master_key();
    let mut pubkey = decode_bound_pubkey();
    let expected_mac = guard::compute_mac(
        &master,
        b"cherry-embed-mac-v1",
        &embedded::EMBEDDED_NONCE,
        embedded::EMBEDDED_CIPHERTEXT,
        &pubkey,
    );
    guard::wipe_bytes(&mut pubkey);
    if !guard::ct_eq(&expected_mac, &embedded::EMBEDDED_MAC) {
        guard::wipe_bytes(&mut master);
        return Err("Embedded payload integrity check failed.".into());
    }
    let mut compressed = embedded::EMBEDDED_CIPHERTEXT.to_vec();
    guard::ctr_xor(&master, &embedded::EMBEDDED_NONCE, &mut compressed);
    guard::wipe_bytes(&mut master);

    let mut decoder = DeflateDecoder::new(compressed.as_slice());
    let mut plain = Vec::with_capacity(embedded::EMBEDDED_SIZE as usize);
    let read_res = decoder.read_to_end(&mut plain);
    guard::wipe_bytes(&mut compressed);
    if let Err(e) = read_res {
        guard::wipe_bytes(&mut plain);
        return Err(format!("Cannot unpack embedded payload: {e}"));
    }
    let hash = sha256(&plain);
    if !guard::ct_eq(&hash, &embedded::EMBEDDED_SHA256) {
        guard::wipe_bytes(&mut plain);
        return Err("Embedded payload digest mismatch.".into());
    }
    validate(plain)
}

fn encrypt_cache_blob(plain: &[u8]) -> Vec<u8> {
    let mut key = derive_cache_key();
    let mut nonce = [0u8; 16];
    guard::fill_random(&mut nonce);
    let mut ct = plain.to_vec();
    guard::ctr_xor(&key, &nonce, &mut ct);
    let mac = guard::compute_mac(&key, b"cherry-cache-mac-v1", &nonce, &ct, CACHE_MAGIC);
    guard::wipe_bytes(&mut key);

    let mut out = Vec::with_capacity(CACHE_MAGIC.len() + 16 + 32 + ct.len());
    out.extend_from_slice(CACHE_MAGIC);
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&mac);
    out.extend_from_slice(&ct);
    out
}

fn decrypt_cache_blob(blob: &[u8]) -> R<Vec<u8>> {
    let header_len = CACHE_MAGIC.len() + 16 + 32;
    if blob.len() < header_len || &blob[..CACHE_MAGIC.len()] != CACHE_MAGIC {
        return Err("Cached payload is corrupt or tampered.".into());
    }
    let nonce: [u8; 16] = blob[CACHE_MAGIC.len()..CACHE_MAGIC.len() + 16]
        .try_into()
        .map_err(|_| "Invalid cached nonce.")?;
    let stored_mac: [u8; 32] = blob[CACHE_MAGIC.len() + 16..header_len]
        .try_into()
        .map_err(|_| "Invalid cached MAC.")?;
    let mut key = derive_cache_key();
    let ct = &blob[header_len..];
    let mac = guard::compute_mac(&key, b"cherry-cache-mac-v1", &nonce, ct, CACHE_MAGIC);
    if !guard::ct_eq(&mac, &stored_mac) {
        guard::wipe_bytes(&mut key);
        return Err("Cached payload integrity check failed.".into());
    }
    let mut plain = ct.to_vec();
    guard::ctr_xor(&key, &nonce, &mut plain);
    guard::wipe_bytes(&mut key);
    Ok(plain)
}

fn read_config(dir: &Path) -> Option<AppConfig> {
    serde_json::from_slice(&fs::read(dir.join("config.json")).ok()?).ok()
}

pub fn load_config(dir: &Path) -> AppConfig {
    read_config(dir).unwrap_or_default()
}

fn write_file(dir: &Path, name: &str, data: &[u8]) -> R<()> {
    let path = dir.join(name);
    fs::create_dir_all(dir)
        .and_then(|_| atomic_write(&path, |f| f.write_all(data)))
        .map_err(|e| format!("Could not save {}: {e}", path.display()))
}

pub fn save_config(dir: &Path, cfg: &AppConfig) -> R<()> {
    write_file(
        dir,
        "config.json",
        &serde_json::to_vec_pretty(cfg).map_err(|e| e.to_string())?,
    )
}

fn js_version(script: &str) -> Option<String> {
    let ident = |c: char| c.is_alphanumeric() || matches!(c, '_' | '$');
    let mut declared = script
        .match_indices("CHERRY_VERSION")
        .filter(|(i, _)| !script[..*i].ends_with(ident));
    declared
        .find_map(|(i, key)| {
            let value = script[i + key.len()..]
                .trim_start()
                .strip_prefix('=')?
                .trim_start();
            let quote = value.chars().next().filter(|c| matches!(c, '\'' | '"'))?;
            value[1..]
                .split_once(quote)
                .map(|(v, _)| v.to_owned())
                .filter(|v| !v.is_empty())
        })
        .or_else(|| {
            let line = script.trim_start_matches(BOM).trim_start().lines().next()?;
            let after = line
                .strip_prefix("//")?
                .trim_start()
                .strip_prefix("Cherry")?;
            let token = after
                .strip_prefix(char::is_whitespace)?
                .split_whitespace()
                .next()?;
            token
                .starts_with(|c: char| c.is_ascii_digit())
                .then(|| token.to_owned())
        })
}

fn pack_version(bytes: &[u8]) -> R<Option<String>> {
    let mut zip =
        ZipArchive::new(Cursor::new(bytes)).map_err(|e| format!("Invalid ZIP pack: {e}"))?;
    let mut name = None;
    for entry in zip.file_names() {
        if entry.starts_with('/')
            || entry.contains("//")
            || entry.contains(['\\', ':'])
            || entry.split('/').any(|p| matches!(p, "." | ".."))
        {
            return Err("Invalid path in GP-Next ZIP.".into());
        }
        let manifest = entry == "pack.json"
            || entry
                .split_once('/')
                .is_some_and(|(_, file)| file == "pack.json");
        if manifest && name.replace(entry.to_owned()).is_some() {
            return Err("Select a GP-Next ZIP containing a single pack.json.".into());
        }
    }
    let name = name
        .ok_or("GP-Next ZIP must contain pack.json at the root or inside one top-level folder.")?;
    let declared = (0..zip.len()).map(|i| zip.by_index_raw(i).map_or(0, |f| f.size()));
    if declared.fold(0u64, u64::saturating_add) > MAX_UNPACKED {
        return Err("GP-Next ZIP expands beyond 32 MiB.".into());
    }
    let manifest = zip
        .by_name(&name)
        .map_err(|e| format!("Cannot open pack.json: {e}"))?;
    if !manifest.is_file() || manifest.size() > 1 << 20 {
        return Err("Invalid or oversized pack.json.".into());
    }
    let json: Value = serde_json::from_reader(manifest.take(1 << 20))
        .map_err(|e| format!("Invalid pack.json: {e}"))?;
    Ok(
        match json
            .as_object()
            .ok_or("pack.json must contain a JSON object.")?
            .get("version")
        {
            Some(Value::String(s)) => Some(s.clone()),
            Some(Value::Number(n)) => Some(n.to_string()),
            _ => None,
        },
    )
}

/// True when the script is really markup: after BOMs, whitespace and any number of `<!-- -->` comments it opens an HTML/XML tag.
fn is_markup(script: &str) -> bool {
    const TAGS: &str = "<!doctype <html <head <body <?xml <svg <h1 <div <meta <script";
    let mut rest = script;
    loop {
        rest = rest.trim_start_matches(|c: char| c == BOM || c.is_whitespace());
        let Some((_, after)) = rest.strip_prefix("<!--").and_then(|a| a.split_once("-->")) else {
            break;
        };
        rest = after;
    }
    let head =
        String::from_utf8_lossy(&rest.as_bytes()[..rest.len().min(1024)]).to_ascii_lowercase();
    rest.starts_with('<') && TAGS.split(' ').any(|tag| head.contains(tag))
}

pub fn validate(bytes: Vec<u8>) -> R<ResolvedPayload> {
    let is_zip = bytes.starts_with(b"PK\x03\x04");
    let (text, version) = if is_zip {
        (None, pack_version(&bytes)?)
    } else {
        let script = std::str::from_utf8(&bytes)
            .map_err(|_| "Expected a UTF-8 Cherry script or a GP-Next ZIP pack.")?;
        let start = script.trim_start_matches(BOM).trim_start();
        if start.is_empty() || start.contains('\0') {
            return Err(NO_SCRIPT.into());
        }
        if is_markup(start) {
            return Err(HTML_ERROR.into());
        }
        (Some(script.to_owned()), js_version(script))
    };
    Ok(ResolvedPayload {
        bytes,
        text,
        is_zip,
        version,
    })
}

fn local(path: &Path) -> R<ResolvedPayload> {
    let payload =
        validate(fs::read(path).map_err(|e| format!("Cannot read {}: {e}", path.display()))?)?;
    let js = path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("js"));
    if payload.is_zip || js {
        Ok(payload)
    } else {
        Err("Select a standalone Cherry .js script or GP-Next .zip pack.".into())
    }
}

fn shipped_bundle(resource_dir: Option<&Path>) -> Option<PathBuf> {
    resource_dir
        .into_iter()
        .flat_map(|d| [d.join("resources/cherry.js"), d.join("cherry.js")])
        .find(|p| p.is_file())
}

pub fn resolve_bundled_fallback(dir: &Path, resource_dir: Option<&Path>) -> Option<PathBuf> {
    shipped_bundle(resource_dir).or_else(|| {
        [
            Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/cherry.js"),
            dir.join("cherry.js"),
        ]
        .into_iter()
        .find(|p| p.is_file())
    })
}

fn version_rank(v: &str) -> Option<(Vec<u64>, bool)> {
    let mut numbers = Vec::new();
    let mut clean = true;
    for segment in v.strip_prefix(['v', 'V']).unwrap_or(v).split('.') {
        let digit_end = segment
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(segment.len());
        numbers.push(segment[..digit_end].parse().ok()?);
        clean &= digit_end == segment.len();
    }
    Some((numbers, clean))
}

fn is_newer_version_str(old: Option<&str>, new: Option<&str>) -> bool {
    match (old, new) {
        (None, Some(_)) => true,
        (Some(old), Some(new)) => {
            crate::updater::is_newer_semver(old, new)
                || matches!((version_rank(old), version_rank(new)), (Some(a), Some(b)) if b > a)
        }
        _ => false,
    }
}

pub fn is_newer_version(saved: &ResolvedPayload, shipped: &ResolvedPayload) -> bool {
    if saved.is_zip || shipped.is_zip {
        return false;
    }
    is_newer_version_str(saved.version.as_deref(), shipped.version.as_deref())
}

pub fn is_newer_meta(saved: &PayloadMeta, shipped: &PayloadMeta) -> bool {
    if saved.is_zip || shipped.is_zip {
        return false;
    }
    is_newer_version_str(saved.version.as_deref(), shipped.version.as_deref())
}

pub fn read_cached_payload(dir: &Path) -> R<(ResolvedPayload, RemoteMeta)> {
    let _guard = CACHE_LOCK.lock().map_err(|e| e.to_string())?;
    let meta = fs::read(dir.join(META))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .ok_or("Download the remote payload first.")?;
    let blob =
        fs::read(dir.join(CACHE)).map_err(|e| format!("Cannot read cached payload: {e}"))?;
    let mut plain = decrypt_cache_blob(&blob)?;
    let validated = validate(std::mem::take(&mut plain));
    guard::wipe_bytes(&mut plain);
    Ok((validated?, meta))
}

pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

pub fn digest_short(digest: &[u8; 32]) -> String {
    hex_lower(&digest[..6])
}

pub fn sha256_short(bytes: &[u8]) -> String {
    digest_short(&sha256(bytes))
}

fn resolve(dir: &Path, cfg: &AppConfig, resource_dir: Option<&Path>) -> R<Source> {
    match cfg.payload_mode.as_str() {
        "local" => {
            if let Some(saved_str) = cfg.local_payload_path.as_ref() {
                let saved_path = PathBuf::from(saved_str);
                if !saved_path.is_file() {
                    if let Some(sp) = shipped_bundle(resource_dir) {
                        return Ok((local(&sp)?, None, Some(sp)));
                    }
                    return Ok((decrypt_embedded_payload()?, None, None));
                }
                let saved = local(&saved_path)?;
                if let Some(sp) = shipped_bundle(resource_dir).filter(|p| p != &saved_path) {
                    if let Ok(shipped) = local(&sp) {
                        if is_newer_version(&saved, &shipped) {
                            return Ok((shipped, None, Some(sp)));
                        }
                    }
                } else if !saved.is_zip
                    && is_newer_version_str(saved.version.as_deref(), embedded::EMBEDDED_VERSION)
                {
                    return Ok((decrypt_embedded_payload()?, None, None));
                }
                return Ok((saved, None, Some(saved_path)));
            }
            if let Some(sp) = shipped_bundle(resource_dir) {
                return Ok((local(&sp)?, None, Some(sp)));
            }
            Ok((decrypt_embedded_payload()?, None, None))
        }
        "remote" => {
            let (payload, meta) = read_cached_payload(dir)?;
            if meta.source_url != cfg.remote_payload_url {
                return Err("Download the payload for the selected URL first.".into());
            }
            Ok((payload, Some(meta.updated_at), None))
        }
        _ => Err("Select local or remote payload mode.".into()),
    }
}

pub fn read_active_payload(
    dir: &Path,
    cfg: &AppConfig,
    resource_dir: Option<&Path>,
) -> R<ResolvedPayload> {
    let mut payload = resolve(dir, cfg, resource_dir)?.0;
    if payload.is_zip {
        let flat = strip_pack_folder(&payload.bytes)
            .map_err(|e| format!("Cannot prepare GP-Next ZIP: {e}"))?;
        payload.bytes = flat.unwrap_or(payload.bytes);
    }
    Ok(payload)
}

pub fn active_payload(
    dir: &Path,
    cfg: &AppConfig,
    resource_dir: Option<&Path>,
) -> Option<ResolvedPayload> {
    resolve(dir, cfg, resource_dir).ok().map(|source| source.0)
}

/// Lightweight active payload metadata that avoids decrypting the embedded payload into memory.
pub fn active_payload_meta(
    dir: &Path,
    cfg: &AppConfig,
    resource_dir: Option<&Path>,
) -> Option<PayloadMeta> {
    match cfg.payload_mode.as_str() {
        "local" => {
            if let Some(saved_str) = cfg.local_payload_path.as_ref() {
                let saved_path = PathBuf::from(saved_str);
                if !saved_path.is_file() {
                    if let Some(sp) = shipped_bundle(resource_dir) {
                        let p = local(&sp).ok()?;
                        return Some(PayloadMeta {
                            sha256: sha256(&p.bytes),
                            version: p.version,
                            is_zip: p.is_zip,
                        });
                    }
                    return Some(embedded_meta());
                }
                let saved = local(&saved_path).ok()?;
                if let Some(sp) = shipped_bundle(resource_dir).filter(|p| p != &saved_path) {
                    if let Ok(shipped) = local(&sp) {
                        if is_newer_version(&saved, &shipped) {
                            return Some(PayloadMeta {
                                sha256: sha256(&shipped.bytes),
                                version: shipped.version,
                                is_zip: shipped.is_zip,
                            });
                        }
                    }
                } else if !saved.is_zip
                    && is_newer_version_str(saved.version.as_deref(), embedded::EMBEDDED_VERSION)
                {
                    return Some(embedded_meta());
                }
                return Some(PayloadMeta {
                    sha256: sha256(&saved.bytes),
                    version: saved.version,
                    is_zip: saved.is_zip,
                });
            }
            if let Some(sp) = shipped_bundle(resource_dir) {
                let p = local(&sp).ok()?;
                return Some(PayloadMeta {
                    sha256: sha256(&p.bytes),
                    version: p.version,
                    is_zip: p.is_zip,
                });
            }
            Some(embedded_meta())
        }
        "remote" => {
            let (payload, meta) = read_cached_payload(dir).ok()?;
            if meta.source_url != cfg.remote_payload_url {
                return None;
            }
            Some(PayloadMeta {
                sha256: sha256(&payload.bytes),
                version: payload.version,
                is_zip: payload.is_zip,
            })
        }
        _ => None,
    }
}

/// GP-Next loads only root manifests, so a single top-level folder is unwrapped. The ZIP must
/// inflate to at most 32 MiB. The original bytes stay authoritative for caching and hashes.
pub fn strip_pack_folder(bytes: &[u8]) -> R<Option<Vec<u8>>> {
    let err = |e: zip::result::ZipError| e.to_string();
    let mut zip = ZipArchive::new(Cursor::new(bytes)).map_err(err)?;
    let mut budget = MAX_UNPACKED;
    for index in 0..zip.len() {
        let file = zip.by_index(index).map_err(err)?;
        let inflated =
            io::copy(&mut file.take(budget + 1), &mut io::sink()).map_err(|e| e.to_string())?;
        budget = budget
            .checked_sub(inflated)
            .ok_or("uncompressed size exceeds 32 MiB")?;
    }
    if zip.index_for_name("pack.json").is_some() {
        return Ok(None);
    }
    let folder = zip.file_names().find_map(|n| {
        n.split_once('/')
            .filter(|(_, file)| *file == "pack.json")
            .map(|(f, _)| format!("{f}/"))
    });
    let prefix = folder.ok_or("pack.json not found")?;
    let mut output = ZipWriter::new(Cursor::new(Vec::new()));
    for index in 0..zip.len() {
        let file = zip.by_index_raw(index).map_err(err)?;
        if let Some(name) = file
            .name()
            .strip_prefix(&prefix)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
        {
            output.raw_copy_file_rename(file, name).map_err(err)?;
        }
    }
    Ok(Some(output.finish().map_err(err)?.into_inner()))
}

fn info(cfg: &AppConfig, source: R<Source>) -> PayloadInfo {
    let base = PayloadInfo {
        source_mode: cfg.payload_mode.clone(),
        local_path: cfg.local_payload_path.clone(),
        remote_url: cfg.remote_payload_url.clone(),
        ..Default::default()
    };
    match source {
        Ok((payload, updated_at, path)) => PayloadInfo {
            ready: true,
            local_path: path
                .map(|p| p.to_string_lossy().into_owned())
                .or(base.local_path),
            sha256_short: Some(sha256_short(&payload.bytes)),
            size_bytes: Some(payload.bytes.len() as u64),
            version: payload.version,
            is_gpnext_zip: payload.is_zip,
            updated_at,
            ..base
        },
        Err(error) => PayloadInfo {
            error: Some(error),
            ..base
        },
    }
}

pub fn get_payload_info(dir: &Path, cfg: &AppConfig, resource_dir: Option<&Path>) -> PayloadInfo {
    if cfg.payload_mode == "local"
        && cfg.local_payload_path.is_none()
        && shipped_bundle(resource_dir).is_none()
    {
        return embedded_payload_info(cfg);
    }
    if cfg.payload_mode == "local" {
        if let Some(saved_str) = cfg.local_payload_path.as_ref() {
            let saved_path = PathBuf::from(saved_str);
            if !saved_path.is_file() && shipped_bundle(resource_dir).is_none() {
                return embedded_payload_info(cfg);
            }
            if let Ok(saved) = local(&saved_path) {
                if shipped_bundle(resource_dir)
                    .filter(|p| p != &saved_path)
                    .is_none()
                    && !saved.is_zip
                    && is_newer_version_str(saved.version.as_deref(), embedded::EMBEDDED_VERSION)
                {
                    return embedded_payload_info(cfg);
                }
            }
        }
    }
    info(cfg, resolve(dir, cfg, resource_dir))
}

pub fn validate_local_payload(path: &Path) -> R<PayloadInfo> {
    let cfg = AppConfig {
        local_payload_path: Some(path.to_string_lossy().into_owned()),
        ..Default::default()
    };
    Ok(info(&cfg, Ok((local(path)?, None, None))))
}

pub fn parse_remote_url(url: &str) -> R<reqwest::Url> {
    let parsed = reqwest::Url::parse(url).map_err(|_| "Enter a valid HTTP or HTTPS URL.")?;
    let scheme_first = url
        .to_ascii_lowercase()
        .starts_with(&format!("{}://", parsed.scheme()));
    if matches!(parsed.scheme(), "http" | "https") && scheme_first {
        Ok(parsed)
    } else {
        Err("Enter an http:// or https:// URL.".into())
    }
}

pub async fn fetch_remote_payload(
    dir: &Path,
    cfg: &mut AppConfig,
    url: Option<&str>,
) -> R<PayloadInfo> {
    let url = url.unwrap_or(&cfg.remote_payload_url).trim();
    // Larger mod packs need longer than the shared client's 10 s default.
    let request = util::http_client()?
        .get(parse_remote_url(url)?)
        .timeout(Duration::from_secs(30));
    let response = request
        .send()
        .await
        .map_err(|e| format!("Download failed: {e}"))?;
    if !response.status().is_success() {
        return Err(format!("Download failed with HTTP {}.", response.status()));
    }
    let etag = response
        .headers()
        .get(reqwest::header::ETAG)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let bytes = response
        .bytes()
        .await
        .map_err(|e| format!("Cannot read download: {e}"))?;
    let payload = validate(bytes.to_vec())?;
    let meta = RemoteMeta {
        updated_at: util::utc_rfc3339(),
        source_url: url.into(),
        etag,
        sha256_short: Some(sha256_short(&payload.bytes)),
    };
    let json = serde_json::to_vec(&meta).map_err(|e| e.to_string())?;
    let encrypted = encrypt_cache_blob(&payload.bytes);
    let _guard = CACHE_LOCK.lock().map_err(|e| e.to_string())?;
    // An interrupted update must never pair a new script with the previous URL.
    match fs::remove_file(dir.join(META)) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => {
            return Err(format!("Cannot replace remote metadata: {e}"))
        }
        _ => {}
    }
    write_file(dir, CACHE, &encrypted)?;
    write_file(dir, META, &json)?;
    let updated = AppConfig {
        payload_mode: "remote".into(),
        remote_payload_url: meta.source_url,
        ..read_config(dir).unwrap_or_else(|| cfg.clone())
    };
    save_config(dir, &updated)?;
    *cfg = updated;
    Ok(info(cfg, Ok((payload, Some(meta.updated_at), None))))
}
