use crate::util::{atomic_write, hex_lower, Log};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{self, BufReader, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    process::{Command, Output},
};

const RENDERERS: [&str; 4] = [
    "out/renderer/index.html",
    "pvzge_web/docs/index.html",
    "dist/index.html",
    "index.html",
];
pub const START: &str = "<!-- cherry-loader:start -->";
pub const END: &str = "<!-- cherry-loader:end -->";
pub const SCRIPT: &str = r#"<script src="./cherry.js"></script>"#;
const BLOCK: usize = 4 * 1024 * 1024;
const MAX_HEADER: u64 = 64 * 1024 * 1024;
type Files = Map<String, Value>;
type R<T> = Result<T, String>;

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

/// Replaces every Cherry block with exactly one, placed before the last `</body>` (else `</html>`, else the end).
pub fn patched_html(mut html: String) -> io::Result<String> {
    while let Some(start) = html.find(START) {
        let end = html[start..]
            .find(END)
            .ok_or_else(|| invalid("Unclosed Cherry loader marker"))?;
        html.replace_range(start..start + end + END.len(), "");
    }
    let lower = html.to_ascii_lowercase();
    let at = lower
        .rfind("</body>")
        .or_else(|| lower.rfind("</html>"))
        .unwrap_or(html.len());
    html.insert_str(at, &format!("{START}{SCRIPT}{END}"));
    Ok(html)
}

fn marked(html: &str) -> bool {
    html.split_once(START)
        .is_some_and(|(_, rest)| rest.contains(END))
}

fn suffix(path: &Path, ending: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(ending);
    name.into()
}

fn backup(path: &Path) -> io::Result<()> {
    let bak = suffix(path, ".cherry.bak");
    if bak.is_file() {
        return Ok(());
    }
    atomic_write(&bak, |out| {
        let mut input = File::open(path)?;
        io::copy(&mut input, out)?;
        out.set_permissions(input.metadata()?.permissions())
    })
}

fn restore(path: &Path) -> R<()> {
    let bak = suffix(path, ".cherry.bak");
    if !bak.is_file() {
        return Err(format!("Missing Cherry backup at {}", bak.display()));
    }
    fs::rename(&bak, path).map_err(|e| format!("Cannot restore {}: {e}", path.display()))
}

fn resign_adhoc_if_needed(app_bundle: Option<&Path>, log: Log) -> R<()> {
    let Some(bundle) = app_bundle.filter(|_| cfg!(target_os = "macos")) else {
        return Ok(());
    };
    let codesign = |args: &[&str]| -> R<Output> {
        Command::new("/usr/bin/codesign")
            .args(args)
            .arg(bundle)
            .output()
            .map_err(|e| format!("Cannot run codesign: {e}"))
    };
    let check = codesign(&["-dv"])?;
    if !String::from_utf8_lossy(&check.stderr)
        .lines()
        .any(|l| l.trim() == "Signature=adhoc")
    {
        return Ok(());
    }
    log("info", "Re-signing the ad-hoc macOS application");
    let result = codesign(&["--force", "--deep", "--sign", "-"])?;
    if result.status.success() {
        return Ok(());
    }
    Err(format!(
        "Files were changed but re-signing failed: {}",
        String::from_utf8_lossy(&result.stderr).trim()
    ))
}

fn integrity(mut reader: impl Read, mut size: u64) -> io::Result<Value> {
    let (mut hash, mut blocks) = (Sha256::new(), vec![]);
    let mut buffer = vec![0; size.min(BLOCK as u64) as usize];
    while size > 0 {
        let chunk = &mut buffer[..size.min(BLOCK as u64) as usize];
        reader.read_exact(chunk)?;
        hash.update(&*chunk);
        blocks.push(hex_lower(&Sha256::digest(&*chunk)));
        size -= chunk.len() as u64;
    }
    let digest = hex_lower(&hash.finalize());
    if blocks.is_empty() {
        blocks.push(digest.clone());
    }
    Ok(json!({"algorithm": "SHA256", "hash": digest, "blockSize": BLOCK, "blocks": blocks}))
}

fn files(node: &Value) -> io::Result<&Files> {
    node["files"]
        .as_object()
        .ok_or_else(|| invalid("Missing ASAR files directory"))
}

fn renderer_path(root: &Value) -> io::Result<Vec<String>> {
    fn first_html(node: &Value) -> Option<Vec<String>> {
        files(node).ok()?.iter().find_map(|(name, child)| {
            if child.get("files").is_none() {
                let html = name.to_ascii_lowercase().ends_with(".html");
                return (html && child.get("offset").is_some()).then(|| vec![name.clone()]);
            }
            Some([vec![name.clone()], first_html(child)?].concat())
        })
    }
    let known = RENDERERS.iter().find(|path| {
        let entry = path
            .split('/')
            .try_fold(root, |node, name| node["files"].get(name));
        entry.is_some_and(|e| e.get("offset").is_some())
    });
    let known = known.map(|path| path.split('/').map(str::to_owned).collect());
    known
        .or_else(|| first_html(root))
        .ok_or_else(|| invalid("No packed HTML renderer in the ASAR"))
}

fn directory<'a>(mut node: &'a mut Value, dirs: &[String]) -> io::Result<&'a mut Files> {
    for dir in dirs {
        node = node["files"]
            .get_mut(dir)
            .ok_or_else(|| invalid("Missing ASAR directory"))?;
    }
    node["files"]
        .as_object_mut()
        .ok_or_else(|| invalid("Invalid ASAR directory"))
}

fn write_header(writer: &mut File, header: &Value) -> io::Result<()> {
    let bytes = serde_json::to_vec(header)?;
    let len = u32::try_from(bytes.len()).map_err(|_| invalid("ASAR header too large"))?;
    let padding = (4 - len % 4) % 4;
    let pickle = len
        .checked_add(8 + padding)
        .ok_or_else(|| invalid("ASAR header too large"))?;
    for word in [4, pickle, pickle - 4, len] {
        writer.write_all(&word.to_le_bytes())?;
    }
    writer.write_all(&bytes)?;
    writer.write_all(&[0; 3][..padding as usize])
}

struct Archive {
    file: File,
    header: Value,
    data_start: u64,
    data_len: u64,
}

impl Archive {
    fn open(path: &Path) -> io::Result<Self> {
        let mut file = File::open(path)?;
        let mut bytes = [0; 16];
        file.read_exact(&mut bytes)?;
        let w: Vec<u64> = bytes
            .chunks(4)
            .map(|c| u64::from(u32::from_le_bytes(c.try_into().unwrap())))
            .collect();
        if w[3] > MAX_HEADER {
            return Err(invalid("ASAR header exceeds 64 MiB"));
        }
        let aligned = (w[3] + 3) & !3;
        if w[0] != 4 || w[1] != 8 + aligned || w[2] != 4 + aligned {
            return Err(invalid("Invalid ASAR header pickle lengths"));
        }
        let data_start = 16 + aligned;
        let data_len = file
            .metadata()?
            .len()
            .checked_sub(data_start)
            .ok_or_else(|| invalid("Truncated ASAR header"))?;
        let header = serde_json::from_reader(BufReader::new((&mut file).take(w[3])))?;
        files(&header)?;
        Ok(Self {
            file,
            header,
            data_start,
            data_len,
        })
    }
    fn range(&self, node: &Value) -> io::Result<(u64, u64)> {
        let offset = node["offset"]
            .as_str()
            .and_then(|s| s.parse::<u64>().ok())
            .ok_or_else(|| invalid("Invalid ASAR offset"))?;
        let size = node["size"]
            .as_u64()
            .ok_or_else(|| invalid("Invalid ASAR size"))?;
        if offset > self.data_len || size > self.data_len - offset {
            return Err(invalid("ASAR file extends past the end of the archive"));
        }
        Ok((self.data_start + offset, size))
    }
    fn read_html(&mut self, path: &[String]) -> io::Result<String> {
        let entry = path
            .iter()
            .fold(&self.header, |node, name| &node["files"][name]);
        let (offset, size) = self.range(entry)?;
        self.file.seek(SeekFrom::Start(offset))?;
        let mut html = String::new();
        (&mut self.file).take(size).read_to_string(&mut html)?;
        if html.len() as u64 != size {
            return Err(invalid("Truncated HTML renderer"));
        }
        Ok(html)
    }
    /// Assigns new offsets before the header is written; large game assets stay on disk.
    fn layout(
        &mut self,
        node: &mut Value,
        copies: &mut Vec<(u64, u64)>,
        offset: &mut u64,
    ) -> io::Result<()> {
        let children = node["files"]
            .as_object_mut()
            .ok_or_else(|| invalid("Invalid ASAR directory"))?;
        for child in children.values_mut() {
            if child.get("files").is_some() {
                self.layout(child, copies, offset)?;
            } else if child["unpacked"] != true && child.get("link").is_none() {
                let (start, size) = self.range(child)?;
                copies.push((start, size));
                child["offset"] = json!(offset.to_string());
                if child.get("integrity").is_none() {
                    self.file.seek(SeekFrom::Start(start))?;
                    child["integrity"] = integrity(&mut self.file, size)?;
                }
                *offset = offset
                    .checked_add(size)
                    .ok_or_else(|| invalid("ASAR size overflow"))?;
            }
        }
        Ok(())
    }
    fn patch(&mut self, path: &Path, js: &str) -> io::Result<()> {
        let renderer = renderer_path(&self.header)?;
        let html = patched_html(self.read_html(&renderer)?)?;
        let (name, dirs) = renderer
            .split_last()
            .ok_or_else(|| invalid("Missing renderer name"))?;
        let mut header = self.header.take();
        let siblings = directory(&mut header, dirs)?;
        let mut index = siblings
            .remove(name)
            .ok_or_else(|| invalid("Missing renderer"))?;
        let mut script = siblings.remove("cherry.js").unwrap_or_else(|| json!({}));
        if !script.is_object()
            || script.get("files").is_some()
            || script.get("link").is_some()
            || script["unpacked"] == true
        {
            return Err(invalid("The existing cherry.js is not a packed file"));
        }
        let (mut copies, mut offset) = (vec![], 0);
        self.layout(&mut header, &mut copies, &mut offset)?;
        for (entry, content) in [(&mut index, html.as_bytes()), (&mut script, js.as_bytes())] {
            entry["offset"] = json!(offset.to_string());
            entry["size"] = json!(content.len());
            entry["integrity"] = integrity(content, content.len() as u64)?;
            offset = offset
                .checked_add(content.len() as u64)
                .ok_or_else(|| invalid("ASAR size overflow"))?;
        }
        let siblings = directory(&mut header, dirs)?;
        siblings.insert(name.clone(), index);
        siblings.insert("cherry.js".into(), script);
        backup(path)?;
        atomic_write(path, |out| {
            write_header(out, &header)?;
            for (start, size) in copies {
                self.file.seek(SeekFrom::Start(start))?;
                if io::copy(&mut (&mut self.file).take(size), out)? != size {
                    return Err(invalid("Truncated ASAR payload"));
                }
            }
            out.write_all(html.as_bytes())?;
            out.write_all(js.as_bytes())?;
            out.set_permissions(self.file.metadata()?.permissions())
        })
    }
}

pub fn is_asar_patched(asar_path: &Path) -> bool {
    let html = Archive::open(asar_path).and_then(|mut a| a.read_html(&renderer_path(&a.header)?));
    html.is_ok_and(|html| marked(&html))
}

pub fn patch_asar(
    asar_path: &Path,
    payload_js: &str,
    app_bundle: Option<&Path>,
    log: Log,
) -> R<String> {
    log("info", "Backing up and updating the Electron archive");
    let patched = Archive::open(asar_path).and_then(|mut a| a.patch(asar_path, payload_js));
    patched.map_err(|e| format!("Cannot patch {}: {e}", asar_path.display()))?;
    resign_adhoc_if_needed(app_bundle, log)?;
    Ok("Installed Cherry in the Electron archive".into())
}

pub fn restore_asar(asar_path: &Path, app_bundle: Option<&Path>, log: Log) -> R<String> {
    restore(asar_path)?;
    resign_adhoc_if_needed(app_bundle, log)?;
    Ok("Restored the original Electron archive".into())
}

fn unpacked_renderer(app_dir: &Path) -> io::Result<PathBuf> {
    fn first_html(dir: &Path) -> io::Result<Option<PathBuf>> {
        let mut entries = fs::read_dir(dir)?.collect::<io::Result<Vec<_>>>()?;
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let (kind, path) = (entry.file_type()?, entry.path());
            if kind.is_dir() {
                if let Some(found) = first_html(&path)? {
                    return Ok(Some(found));
                }
            } else if kind.is_file()
                && path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("html"))
            {
                return Ok(Some(path));
            }
        }
        Ok(None)
    }
    let root = app_dir.canonicalize()?;
    for renderer in RENDERERS {
        let path = app_dir.join(renderer);
        if path.is_file() && !path.is_symlink() && path.canonicalize()?.starts_with(&root) {
            return Ok(path);
        }
    }
    first_html(app_dir)?.ok_or_else(|| invalid("No HTML renderer in the unpacked application"))
}

pub fn is_unpacked_patched(app_dir: &Path) -> bool {
    unpacked_renderer(app_dir)
        .and_then(fs::read_to_string)
        .is_ok_and(|html| marked(&html))
}

pub fn patch_unpacked(
    app_dir: &Path,
    payload_js: &str,
    app_bundle: Option<&Path>,
    log: Log,
) -> R<String> {
    let install = || -> io::Result<()> {
        let index = unpacked_renderer(app_dir)?;
        let script = index.with_file_name("cherry.js");
        let html = patched_html(fs::read_to_string(&index)?)?;
        if !suffix(&index, ".cherry.bak").exists() && script.is_file() {
            backup(&script)?;
        }
        backup(&index)?;
        atomic_write(&index, |out| {
            out.write_all(html.as_bytes())?;
            atomic_write(&script, |out| out.write_all(payload_js.as_bytes()))
        })
    };
    log("info", "Backing up and updating the unpacked game renderer");
    install().map_err(|e| format!("Cannot patch {}: {e}", app_dir.display()))?;
    resign_adhoc_if_needed(app_bundle, log)?;
    Ok("Installed Cherry in the unpacked Electron application".into())
}

pub fn restore_unpacked(app_dir: &Path, app_bundle: Option<&Path>, log: Log) -> R<String> {
    let index = unpacked_renderer(app_dir).map_err(|e| format!("Cannot locate renderer: {e}"))?;
    let script = index.with_file_name("cherry.js");
    restore(&index)?;
    if suffix(&script, ".cherry.bak").is_file() {
        restore(&script)?;
    } else if let Err(e) = fs::remove_file(&script) {
        if e.kind() != io::ErrorKind::NotFound {
            return Err(format!("Cannot remove {}: {e}", script.display()));
        }
    }
    resign_adhoc_if_needed(app_bundle, log)?;
    Ok("Restored the original unpacked Electron application".into())
}
