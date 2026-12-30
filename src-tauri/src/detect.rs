use crate::{
    asar, gpnext,
    models::{GameTarget, InjectMethod, TargetKind, TargetStatus},
    util,
};
use std::{
    collections::HashMap,
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    process::Command,
    sync::{Mutex, OnceLock},
};

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

fn search_roots() -> Vec<PathBuf> {
    let env = |key| std::env::var_os(key).map(PathBuf::from);
    let mut roots: Vec<PathBuf> = vec![];
    if cfg!(target_os = "macos") {
        roots.push("/Applications".into());
    } else if cfg!(windows) {
        roots.extend(env("LOCALAPPDATA").map(|p| p.join("Programs")));
        roots.extend(
            ["PROGRAMFILES", "PROGRAMFILES(X86)"]
                .into_iter()
                .filter_map(env),
        );
    } else {
        roots.push("/opt".into());
    }
    if let Some(home) = dirs::home_dir() {
        let add = |dirs: &[&str]| dirs.iter().map(|d| home.join(d)).collect::<Vec<_>>();
        roots.extend(add(if cfg!(windows) {
            &[]
        } else {
            &["Applications"]
        }));
        roots.extend(add(if cfg!(target_os = "linux") {
            &[".local/bin", ".local/share/applications"]
        } else {
            &[]
        }));
        roots.extend(add(&["Desktop", "Downloads"]));
    }
    roots
}

fn filename(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase()
}

fn game_name(name: &str) -> bool {
    !name.contains("cherry") && (name.contains("pvz") || name.contains("garden"))
}

fn entries(dir: &Path) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
}

/// Adds `target` unless its id is already listed, keeping the list sorted by path.
pub fn add_target(targets: &mut Vec<GameTarget>, target: GameTarget) {
    if !targets.iter().any(|t| t.id == target.id) {
        targets.push(target);
        targets.sort_by(|a, b| a.path.cmp(&b.path));
    }
}

pub fn scan_installations() -> Vec<GameTarget> {
    let mut targets = vec![];
    for path in search_roots()
        .iter()
        .flat_map(|root| entries(root))
        .filter(|p| game_name(&filename(p)))
    {
        let nested = (cfg!(not(target_os = "macos")) && path.is_dir())
            .then(|| entries(&path).filter(|p| game_name(&filename(p))));
        for candidate in [path.clone()]
            .into_iter()
            .chain(nested.into_iter().flatten())
        {
            inspect_path(&candidate)
                .into_iter()
                .for_each(|t| add_target(&mut targets, t));
        }
    }
    targets
}

fn executable(path: &Path) -> bool {
    let name = filename(path);
    if !path.is_file()
        || ["cherry", "unins", "crashpad", "helper", "setup", "updater"]
            .iter()
            .any(|s| name.contains(s))
    {
        return false;
    }
    let mut magic = [0; 4];
    let native = File::open(path)
        .and_then(|mut f| f.read_exact(&mut magic))
        .is_ok()
        && matches!(
            magic,
            [0x7f, b'E', b'L', b'F']
                | [0xfe, 0xed, 0xfa, 0xce | 0xcf]
                | [0xce | 0xcf, 0xfa, 0xed, 0xfe]
                | [0xca, 0xfe, 0xba, 0xbe | 0xbf]
                | [0xbe | 0xbf, 0xba, 0xfe, 0xca]
        );
    native || name.ends_with(".exe") || name.ends_with(".appimage")
}

fn methods(kind: TargetKind) -> Vec<InjectMethod> {
    use InjectMethod::*;
    let native = if cfg!(windows) {
        TauriWebview2Cdp
    } else if cfg!(target_os = "macos") {
        TauriMacosHook
    } else {
        TauriLinuxHook
    };
    match kind {
        TargetKind::ElectronAsar => vec![ElectronAsarPatch, ElectronCdp],
        TargetKind::ElectronUnpacked => vec![ElectronUnpackedPatch, ElectronCdp],
        TargetKind::TauriGpNext => vec![GpNextPack, native],
        TargetKind::TauriVanilla => vec![native],
    }
}

// Mach-O code-signature flags, read directly instead of spawning `codesign -dv`.
type At<'a> = dyn FnMut(u64, usize) -> Option<Vec<u8>> + 'a;
const CS_RUNTIME: u32 = 0x1_0000;

fn word(b: &[u8], at: usize, be: bool) -> Option<u32> {
    let w = u32::from_le_bytes(b.get(at..at.checked_add(4)?)?.try_into().ok()?);
    Some(if be { w.swap_bytes() } else { w })
}

fn signature_runtime(at: &mut At, off: u64, size: usize) -> Option<bool> {
    let be = |b: &[u8], i| word(b, i, true);
    let head = at(off, 12)?;
    if size < 12 || be(&head, 0)? != 0xfade_0cc0 {
        return None;
    }
    let count = (be(&head, 8)? as usize).min(64);
    let index = at(off.saturating_add(12), count * 8)?;
    for i in 0..count {
        let entry = u64::from(be(&index, i * 8 + 4)?);
        if entry + 16 > size as u64 {
            continue;
        }
        let cd = at(off.saturating_add(entry), 16)?;
        if be(&cd, 0)? == 0xfade_0c02 {
            return Some(be(&cd, 12)? & CS_RUNTIME != 0);
        }
    }
    None
}

/// Follows a fat header to the native slice (once), then walks the load commands to `LC_CODE_SIGNATURE`.
fn runtime_flag(at: &mut At, base: u64, nested: bool) -> Option<bool> {
    let head = at(base, 32).or_else(|| at(base, 28))?;
    let magic = word(&head, 0, true)?;
    let (be, wide) = match magic {
        0xfeed_face | 0xcafe_babe => (true, false),
        0xfeed_facf | 0xcafe_babf => (true, true),
        0xcefa_edfe | 0xbeba_feca => (false, false),
        0xcffa_edfe | 0xbfba_feca => (false, true),
        _ => return None,
    };
    if matches!(magic.to_be_bytes(), [0xca, ..] | [.., 0xca]) {
        let (count, entry) = (word(&head, 4, be)? as usize, if wide { 32 } else { 20 });
        let arches = at(8, count.clamp(1, 16) * entry)?;
        let native = 0x0100_0000 | [7, 12][cfg!(target_arch = "aarch64") as u32 as usize]; // x86_64 / arm64
        let slices: Vec<_> = (0..count.min(16))
            .filter_map(|i| {
                let e = i * entry;
                let (a, b) = (
                    u64::from(word(&arches, e + 8, be)?),
                    u64::from(word(&arches, e + 12, be)?),
                );
                let off = match (wide, be) {
                    (false, _) => a,
                    (true, true) => a << 32 | b,
                    (true, false) => b << 32 | a,
                };
                Some((word(&arches, e, be)?, off))
            })
            .collect();
        let (_, off) = slices
            .iter()
            .find(|(cpu, _)| *cpu == native)
            .or(slices.first())?;
        return if nested {
            None
        } else {
            runtime_flag(at, *off, true)
        };
    }
    let (ncmds, size) = (word(&head, 16, be)?, word(&head, 20, be)? as usize);
    if size > 1 << 20 {
        return None;
    }
    let cmds = at(base.saturating_add(if wide { 32 } else { 28 }), size)?;
    let mut pos = 0;
    for _ in 0..ncmds {
        let (cmd, len) = (word(&cmds, pos, be)?, word(&cmds, pos + 4, be)? as usize);
        if len < 8 || pos.checked_add(len)? > cmds.len() {
            return None;
        }
        if cmd == 0x1d {
            let (data, len) = (word(&cmds, pos + 8, be)?, word(&cmds, pos + 12, be)?);
            return signature_runtime(at, base.saturating_add(u64::from(data)), len as usize);
        }
        pos += len;
    }
    Some(false) // a Mach-O without LC_CODE_SIGNATURE is unsigned, so not hardened
}

/// `Some(true)` when the executable's CodeDirectory carries `CS_RUNTIME`; `None` when not a readable Mach-O.
pub fn macho_hardened_runtime(bytes: &[u8]) -> Option<bool> {
    let mut at = |off: u64, n: usize| {
        let start = usize::try_from(off).ok()?;
        bytes.get(start..start.checked_add(n)?).map(<[u8]>::to_vec)
    };
    runtime_flag(&mut at, 0, false)
}

/// Like [`macho_hardened_runtime`] but seeks inside the file; accepts a `.app` and inspects its executable.
pub fn macho_hardened_runtime_file(path: &Path) -> Option<bool> {
    let exe = if path.is_dir() {
        bundle_exe(
            path,
            &parse_plist_dict(&path.join("Contents/Info.plist")).ok()?,
        )
        .ok()?
    } else {
        path.to_owned()
    };
    let mut file = File::open(exe).ok()?;
    let len = file.metadata().ok()?.len();
    let mut at = |off: u64, n: usize| {
        if n > 1 << 20 || off.checked_add(n as u64)? > len {
            return None;
        }
        let mut buf = vec![0; n];
        file.seek(SeekFrom::Start(off)).ok()?;
        file.read_exact(&mut buf).ok()?;
        Some(buf)
    };
    runtime_flag(&mut at, 0, false)
}

fn unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

fn parse_xml_plist(xml: &str) -> Result<HashMap<String, String>, String> {
    let (mut map, mut key, mut depth, mut rest) = (HashMap::new(), None::<String>, 0usize, xml);
    while let Some(start) = rest.find('<') {
        rest = &rest[start..];
        if let Some(after) = rest.strip_prefix("<!--") {
            rest = after.split_once("-->").ok_or("Unterminated comment")?.1;
            continue;
        }
        let (tag, after) = rest[1..].split_once('>').ok_or("Malformed plist")?;
        rest = after;
        let mut text = |close: &str| -> Result<String, String> {
            let (text, after) = rest.split_once(close).ok_or("Malformed plist")?;
            rest = after;
            Ok(unescape(text))
        };
        match tag.split_whitespace().next().unwrap_or_default() {
            "key" if depth == 1 => key = Some(text("</key>")?),
            "string" if depth == 1 => {
                let value = text("</string>")?;
                map.extend(key.take().map(|k| (k, value)));
            }
            "string/" if depth == 1 => map.extend(key.take().map(|k| (k, String::new()))),
            "dict" | "array" => (key, depth) = (None, depth + 1),
            "/dict" | "/array" => depth = depth.saturating_sub(1),
            _ if depth == 1 => key = None,
            _ => {}
        }
    }
    Ok(map)
}

/// Top-level string entries of an Info.plist; binary plists fall back to `plutil`.
pub fn parse_plist_dict(path: &Path) -> Result<HashMap<String, String>, String> {
    let mut bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if bytes.starts_with(b"bplist00") {
        let args = ["-convert", "xml1", "-o", "-"];
        bytes = Command::new("plutil")
            .args(args)
            .arg(path)
            .output()
            .map_err(|e| format!("plutil: {e}"))?
            .stdout;
    }
    parse_xml_plist(&String::from_utf8_lossy(&bytes))
}

fn bundle_exe(app: &Path, info: &HashMap<String, String>) -> Result<PathBuf, String> {
    let name = info
        .get("CFBundleExecutable")
        .filter(|s| !s.is_empty())
        .ok_or("Missing CFBundleExecutable in Info.plist.")?;
    if Path::new(name).file_name() != Some(name.as_ref()) {
        return Err("Invalid CFBundleExecutable in Info.plist.".into());
    }
    Ok(app.join("Contents/MacOS").join(name))
}

/// First PNG in `.icns` preference order, at most 256 KiB.
pub fn extract_icns_png(bytes: &[u8]) -> Option<Vec<u8>> {
    const PREFERRED: [&[u8]; 5] = [b"ic12", b"icp6", b"ic07", b"ic11", b"ic08"];
    let total = bytes
        .starts_with(b"icns")
        .then(|| word(bytes, 4, true))
        .flatten()? as usize;
    let end = if total >= 8 {
        total.min(bytes.len())
    } else {
        bytes.len()
    };
    let (mut pos, mut best) = (8, None::<(usize, &[u8])>);
    while pos + 8 <= end {
        let len = word(bytes, pos + 4, true)? as usize;
        if len < 8 || len > end - pos {
            break;
        }
        let (kind, body) = (&bytes[pos..pos + 4], &bytes[pos + 8..pos + len]);
        let rank = PREFERRED.iter().position(|p| *p == kind);
        let better = |r: &usize| {
            body.starts_with(PNG) && body.len() <= 256 * 1024 && best.is_none_or(|(b, _)| *r < b)
        };
        best = rank.filter(better).map_or(best, |r| Some((r, body)));
        pos += len;
    }
    best.map(|(_, png)| png.to_vec())
}

fn read_max(path: &Path, max: u64) -> Option<Vec<u8>> {
    let file = File::open(path).ok()?;
    let mut bytes = vec![];
    (file.metadata().ok()?.len() <= max).then_some(())?;
    file.take(max).read_to_end(&mut bytes).ok()?;
    Some(bytes)
}

fn bundle_icon(app: &Path, info: &HashMap<String, String>) -> Option<Vec<u8>> {
    let named = info
        .get("CFBundleIconFile")
        .filter(|n| Path::new(n).file_name() == Some(n.as_ref()));
    let named = named.map(|n| {
        if Path::new(n).extension().is_some() {
            n.clone()
        } else {
            format!("{n}.icns")
        }
    });
    let dir = app.join("Contents/Resources");
    named
        .into_iter()
        .chain(["icon.icns".into()])
        .find_map(|n| extract_icns_png(&read_max(&dir.join(n), 16 << 20)?))
}

fn loose_icon(near: [&Path; 2]) -> Option<Vec<u8>> {
    let files = near
        .iter()
        .flat_map(|d| [d.join("icon.png"), d.join("resources/icon.png")]);
    files
        .into_iter()
        .find_map(|p| read_max(&p, 128 * 1024).filter(|b| b.starts_with(PNG)))
}

/// Streams the reader in 64 KiB chunks looking (ASCII case-insensitively) for Tauri/GP-Next markers.
pub fn scan_tauri_markers(mut reader: impl Read) -> io::Result<Option<TargetKind>> {
    const CHUNK: usize = 64 * 1024;
    const TAIL: usize = 8;
    let ci = |hay: &[u8], pat: &[u8]| {
        hay.get(..pat.len())
            .is_some_and(|h| h.eq_ignore_ascii_case(pat))
    };
    let (mut buf, mut keep, mut tauri) = (vec![0; CHUNK + TAIL], 0, false);
    loop {
        let read = reader.read(&mut buf[keep..])?;
        if read == 0 {
            return Ok(tauri.then_some(TargetKind::TauriVanilla));
        }
        let end = keep + read;
        for i in 0..end {
            let rest = &buf[i..end];
            match buf[i] | 0x20 {
                b'g' if ci(rest, b"gp-next") => return Ok(Some(TargetKind::TauriGpNext)),
                b't' if ci(rest, b"tauri") => tauri = true,
                b'w' if ci(rest, b"wry") => tauri = true,
                _ => {}
            }
        }
        keep = TAIL.min(end);
        buf.copy_within(end - keep..end, 0);
    }
}

pub fn tauri_kind(exe: &Path, bundle_id: Option<&str>) -> Result<TargetKind, String> {
    if bundle_id == Some("com.pvzge.game") {
        return Ok(TargetKind::TauriGpNext);
    }
    let kind = if exe.as_os_str().is_empty() {
        None
    } else {
        File::open(exe)
            .and_then(|f| scan_tauri_markers(f.take(16 << 20)))
            .map_err(|e| format!("Cannot inspect {}: {e}", exe.display()))?
    };
    kind.ok_or_else(|| {
        "Unrecognized application layout. Select an Electron or Tauri build of PvZ2 Gardendless."
            .into()
    })
}

pub fn inspect_path(path: &Path) -> Result<GameTarget, String> {
    let mut path = path
        .canonicalize()
        .map_err(|e| format!("Cannot open {}: {e}", path.display()))?;
    if path.is_file() && path.parent().is_some_and(|p| p.ends_with("Contents/MacOS")) {
        if let Some(app) = path
            .ancestors()
            .nth(3)
            .filter(|p| filename(p).ends_with(".app"))
        {
            path = app.to_owned();
        }
    }
    if filename(&path).contains("cherry") {
        return Err("Select the game application instead of Cherry.".into());
    }
    let mut name = path
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let (mut version, mut bundle_id, mut icon) = (None, None, None);
    let (exe, resources) = if path.is_dir() && filename(&path).ends_with(".app") {
        let info = parse_plist_dict(&path.join("Contents/Info.plist"))
            .map_err(|e| format!("Cannot read the game's Info.plist: {e}"))?;
        let field = |key: &str| info.get(key).filter(|s| !s.is_empty()).cloned();
        let exe = bundle_exe(&path, &info)?;
        if !exe.is_file() {
            return Err(format!("Missing game executable at {}.", exe.display()));
        }
        name = field("CFBundleDisplayName")
            .or_else(|| field("CFBundleName"))
            .unwrap_or(name);
        version = field("CFBundleShortVersionString").or_else(|| field("CFBundleVersion"));
        (bundle_id, icon) = (field("CFBundleIdentifier"), bundle_icon(&path, &info));
        (exe, path.join("Contents/Resources"))
    } else if path.is_dir() {
        let best = entries(&path)
            .filter(|p| executable(p))
            .min_by_key(|p| (!game_name(&filename(p)), filename(p)));
        (best.unwrap_or_default(), path.join("resources"))
    } else if executable(&path) {
        (
            path.clone(),
            path.parent().unwrap_or(&path).join("resources"),
        )
    } else {
        return Err(
            "Select the PvZ2 Gardendless application, executable, or installation folder.".into(),
        );
    };
    let icon = icon.or_else(|| loose_icon([exe.parent().unwrap_or(&path), &path]));
    let (asar, unpacked, mut gp_next) = (resources.join("app.asar"), resources.join("app"), None);
    let (kind, installed) = if asar.is_file() {
        (TargetKind::ElectronAsar, asar::is_asar_patched(&asar))
    } else if unpacked.is_dir() {
        (
            TargetKind::ElectronUnpacked,
            asar::is_unpacked_patched(&unpacked),
        )
    } else {
        let kind = tauri_kind(&exe, bundle_id.as_deref())?;
        gp_next = (kind == TargetKind::TauriGpNext)
            .then(gpnext::default_gp_next_dir)
            .flatten();
        (
            kind,
            gp_next.as_deref().is_some_and(gpnext::is_pack_installed),
        )
    };
    let show = |p: &Path| p.to_string_lossy().into_owned();
    let identity = if exe.as_os_str().is_empty() {
        &path
    } else {
        &exe
    };
    let status = target_status(&exe);
    Ok(GameTarget {
        id: show(&identity.canonicalize().unwrap_or_else(|_| identity.clone())),
        name,
        path: show(&path),
        executable_path: show(&exe),
        kind,
        version,
        asar_path: (kind == TargetKind::ElectronAsar).then(|| show(&asar)),
        unpacked_dir: (kind == TargetKind::ElectronUnpacked).then(|| show(&unpacked)),
        gp_next_dir: gp_next.as_deref().map(show),
        installed,
        running: status.running,
        injected: status.injected,
        install_detail: installed.then(|| {
            if kind == TargetKind::TauriGpNext {
                "Cherry GP-Next pack installed"
            } else {
                "Cherry Electron patch installed"
            }
            .into()
        }),
        hardened_runtime: cfg!(target_os = "macos")
            .then(|| macho_hardened_runtime_file(&exe))
            .flatten(),
        icon_data_url: icon
            .map(|png| format!("data:image/png;base64,{}", util::base64_encode(&png))),
        supported_methods: methods(kind),
    })
}

// ───────────────────────── running-process detection ─────────────────────────
// Zero subprocesses: libproc on macOS, /proc on Linux, Toolhelp32 on Windows.

#[cfg(unix)]
extern "C" {
    fn kill(pid: i32, sig: i32) -> i32;
}

#[cfg(target_os = "macos")]
mod procs {
    use std::{ffi::c_void, ffi::OsStr, os::unix::ffi::OsStrExt, path::Path};

    extern "C" {
        fn proc_listallpids(buffer: *mut c_void, buffersize: i32) -> i32;
        fn proc_pidpath(pid: i32, buffer: *mut c_void, buffersize: u32) -> i32;
    }

    /// `<bundle>.app/Contents/` when `exe` lives in `Contents/MacOS`, so Electron helpers match too.
    fn bundle_contents(exe: &Path) -> Option<&Path> {
        let contents = exe.parent()?.parent()?;
        let app = contents.parent()?;
        (exe.parent()?.ends_with("Contents/MacOS")
            && app
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("app")))
        .then_some(contents)
    }

    pub fn scan(exe: &Path) -> Vec<u32> {
        let bundle = bundle_contents(exe);
        // SAFETY: a null buffer only asks for the pid count.
        let count = unsafe { proc_listallpids(std::ptr::null_mut(), 0) };
        if count <= 0 {
            return vec![];
        }
        let mut pids = vec![0i32; count as usize + 64];
        let bytes = (pids.len() * 4) as i32;
        // SAFETY: `pids` is writable for `bytes` bytes.
        let n = unsafe { proc_listallpids(pids.as_mut_ptr().cast(), bytes) };
        pids.truncate(n.max(0) as usize);
        let mut buf = [0u8; 4096];
        pids.into_iter()
            .filter(|&pid| {
                // SAFETY: `buf` is writable for its full length.
                let len = unsafe { proc_pidpath(pid, buf.as_mut_ptr().cast(), buf.len() as u32) };
                let path = Path::new(OsStr::from_bytes(&buf[..len.max(0) as usize]));
                len > 0 && (path == exe || bundle.is_some_and(|b| path.starts_with(b)))
            })
            .map(|pid| pid as u32)
            .collect()
    }
}

#[cfg(target_os = "linux")]
mod procs {
    use std::{fs, os::unix::ffi::OsStrExt, path::Path};

    pub fn scan(exe: &Path) -> Vec<u32> {
        let appimage = exe
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("appimage"));
        let needle = [b"APPIMAGE=", exe.as_os_str().as_bytes()].concat();
        let Ok(dir) = fs::read_dir("/proc") else {
            return vec![];
        };
        dir.flatten()
            .filter_map(|e| e.file_name().to_str()?.parse::<u32>().ok())
            .filter(|pid| {
                fs::read_link(format!("/proc/{pid}/exe")).is_ok_and(|p| p == exe)
                    || appimage
                        && fs::read(format!("/proc/{pid}/environ"))
                            .is_ok_and(|env| env.split(|&b| b == 0).any(|kv| kv == needle))
            })
            .collect()
    }
}

#[cfg(windows)]
mod procs {
    use std::{ffi::c_void, mem, path::Path, time::Duration};

    type Handle = *mut c_void;
    const INVALID: Handle = -1isize as Handle;

    #[repr(C)]
    struct ProcessEntry32W {
        size: u32,
        usage: u32,
        pid: u32,
        heap: usize,
        module: u32,
        threads: u32,
        parent: u32,
        pri: i32,
        flags: u32,
        exe_file: [u16; 260],
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> Handle;
        fn Process32FirstW(snap: Handle, entry: *mut ProcessEntry32W) -> i32;
        fn Process32NextW(snap: Handle, entry: *mut ProcessEntry32W) -> i32;
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Handle;
        fn QueryFullProcessImageNameW(
            process: Handle,
            flags: u32,
            name: *mut u16,
            size: *mut u32,
        ) -> i32;
        fn TerminateProcess(process: Handle, code: u32) -> i32;
        fn WaitForSingleObject(handle: Handle, ms: u32) -> u32;
        fn CloseHandle(handle: Handle) -> i32;
    }

    const TERMINATE: u32 = 0x1;
    const SYNCHRONIZE: u32 = 0x10_0000;
    const QUERY_LIMITED: u32 = 0x1000;

    /// Lowercased path without the `\\?\` prefix `canonicalize` adds.
    fn norm(path: &str) -> String {
        let lower = path.to_lowercase();
        lower.strip_prefix(r"\\?\").unwrap_or(&lower).to_owned()
    }

    fn image_path(pid: u32) -> Option<String> {
        // SAFETY: plain Win32 calls; the handle is closed before returning.
        unsafe {
            let handle = OpenProcess(QUERY_LIMITED, 0, pid);
            if handle.is_null() {
                return None;
            }
            let mut buf = vec![0u16; 32_768];
            let mut size = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut size);
            CloseHandle(handle);
            (ok != 0).then(|| String::from_utf16_lossy(&buf[..size as usize]))
        }
    }

    /// Every process whose image is `exe`: the main process and Electron's children, which hold `app.asar` open.
    pub fn scan(exe: &Path) -> Vec<u32> {
        let want = norm(&exe.to_string_lossy());
        let name = exe
            .file_name()
            .map_or(String::new(), |n| norm(&n.to_string_lossy()));
        let mut pids = vec![];
        // SAFETY: `entry` is zeroed, sized, and only read after the API filled it.
        unsafe {
            let snap = CreateToolhelp32Snapshot(0x2, 0);
            if snap == INVALID {
                return pids;
            }
            let mut entry: ProcessEntry32W = mem::zeroed();
            entry.size = mem::size_of::<ProcessEntry32W>() as u32;
            let mut ok = Process32FirstW(snap, &mut entry);
            while ok != 0 {
                let len = entry.exe_file.iter().position(|&c| c == 0).unwrap_or(260);
                let file = String::from_utf16_lossy(&entry.exe_file[..len]).to_lowercase();
                if file == name && image_path(entry.pid).is_some_and(|p| norm(&p) == want) {
                    pids.push(entry.pid);
                }
                ok = Process32NextW(snap, &mut entry);
            }
            CloseHandle(snap);
        }
        pids
    }

    /// Terminates `pids` and returns the ones still alive after 2.5 s.
    pub fn terminate(pids: &[u32]) -> Vec<u32> {
        pids.iter()
            .copied()
            .filter(|&pid| {
                // SAFETY: the handle is closed before returning.
                unsafe {
                    let handle = OpenProcess(TERMINATE | SYNCHRONIZE, 0, pid);
                    if handle.is_null() {
                        return false; // already gone
                    }
                    let stopped = TerminateProcess(handle, 1) != 0
                        && WaitForSingleObject(
                            handle,
                            Duration::from_millis(2500).as_millis() as u32,
                        ) == 0;
                    CloseHandle(handle);
                    !stopped
                }
            })
            .collect()
    }
}

/// PIDs of every process running `executable_path`, including its helper processes; never Cherry itself.
pub fn find_running_pids(executable_path: &Path) -> Vec<u32> {
    let Ok(exe) = executable_path.canonicalize() else {
        return vec![];
    };
    let me = std::process::id();
    let mut pids = procs::scan(&exe);
    pids.retain(|&pid| pid != me);
    pids
}

pub fn is_target_running(executable_path: &Path) -> bool {
    !find_running_pids(executable_path).is_empty()
}

static INJECTED_PIDS: OnceLock<Mutex<HashMap<PathBuf, u32>>> = OnceLock::new();

fn injected_pids() -> std::sync::MutexGuard<'static, HashMap<PathBuf, u32>> {
    INJECTED_PIDS
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

/// Remembers the PID Cherry injected into so later checks can tell the game is still hooked.
pub fn record_injected_pid(executable_path: &Path, pid: u32) {
    let key = executable_path
        .canonicalize()
        .unwrap_or_else(|_| executable_path.to_path_buf());
    injected_pids().insert(key, pid);
}

/// True while the recorded PID is still in `running_pids`; a stale entry is dropped.
pub fn is_target_injected(executable_path: &Path, running_pids: &[u32]) -> bool {
    let Ok(key) = executable_path.canonicalize() else {
        return false;
    };
    let mut map = injected_pids();
    match map.get(&key) {
        Some(pid) if running_pids.contains(pid) => true,
        Some(_) => {
            map.remove(&key);
            false
        }
        None => false,
    }
}

pub fn target_status(executable_path: &Path) -> TargetStatus {
    let pids = find_running_pids(executable_path);
    TargetStatus {
        running: !pids.is_empty(),
        injected: is_target_injected(executable_path, &pids),
    }
}

/// SIGTERM, wait up to 2.5 s, then SIGKILL the stragglers and wait up to 0.5 s. Returns what is left.
#[cfg(unix)]
fn terminate(exe: &Path, pids: &[u32]) -> Vec<u32> {
    let signal = |pids: &[u32], sig| {
        for &pid in pids {
            // SAFETY: plain syscall; a vanished pid just yields ESRCH.
            unsafe { kill(pid as i32, sig) };
        }
    };
    let wait = |ms| {
        let end = std::time::Instant::now() + std::time::Duration::from_millis(ms);
        loop {
            let left = find_running_pids(exe);
            if left.is_empty() || std::time::Instant::now() >= end {
                return left;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
    };
    signal(pids, 15);
    let left = wait(2500);
    if left.is_empty() {
        return left;
    }
    signal(&left, 9);
    wait(500)
}

#[cfg(windows)]
fn terminate(_exe: &Path, pids: &[u32]) -> Vec<u32> {
    procs::terminate(pids)
}

/// Closes every running instance of the game so it can be relaunched with the hook. Returns how many processes stopped.
pub fn stop_target_processes(executable_path: &Path) -> Result<usize, String> {
    let pids = find_running_pids(executable_path);
    let left = terminate(executable_path, &pids);
    if left.is_empty() {
        Ok(pids.len())
    } else {
        Err(format!(
            "Could not close {} game process(es). Quit the game manually, then click Inject again.",
            left.len()
        ))
    }
}
