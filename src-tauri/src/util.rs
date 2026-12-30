use std::{
    fs::{self, File},
    io,
    path::{Path, PathBuf},
    sync::{atomic::AtomicU64, atomic::Ordering::Relaxed, OnceLock},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

/// `[year, month, day, hour, minute, second]` from Unix seconds (Hinnant's civil-from-days).
fn civil(secs: i64) -> [i64; 6] {
    let z = secs.div_euclid(86_400) + 719_468;
    let (era, doe) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let (day, s) = (doy - (153 * mp + 2) / 5 + 1, secs.rem_euclid(86_400));
    let year = yoe + era * 400 + i64::from(month <= 2);
    [year, month, day, s / 3600, s % 3600 / 60, s % 60]
}

fn now_secs() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |d| d.as_secs() as i64)
}

pub fn rfc3339(secs: i64) -> String {
    let [y, mo, d, h, mi, s] = civil(secs);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

pub fn utc_rfc3339() -> String {
    rfc3339(now_secs())
}

/// Seconds to add to UTC for the machine's current time zone.
#[allow(unreachable_code)]
fn utc_offset(now: i64) -> i64 {
    #[cfg(unix)]
    {
        #[repr(C)]
        struct Tm([i32; 9], i64, usize); // tm_gmtoff is the second long
        extern "C" {
            fn localtime_r(t: *const i64, out: *mut Tm) -> *mut Tm;
        }
        let mut tm = Tm([0; 9], 0, 0);
        // SAFETY: `tm` matches libc's `struct tm` layout on 64-bit macOS and Linux.
        if cfg!(target_pointer_width = "64") && !unsafe { localtime_r(&now, &mut tm) }.is_null() {
            return tm.1;
        }
    }
    #[cfg(windows)]
    {
        extern "system" {
            fn GetLocalTime(out: *mut [u16; 8]);
        }
        let mut t = [0u16; 8]; // year, month, weekday, day, hour, minute, second, ms
                               // SAFETY: SYSTEMTIME is eight u16 fields.
        unsafe { GetLocalTime(&mut t) };
        let local = t[4] as i64 * 3600 + t[5] as i64 * 60 + t[6] as i64;
        return (local - now.rem_euclid(86_400) + 43_200).rem_euclid(86_400) - 43_200;
    }
    0
}

pub fn local_hms() -> String {
    let now = now_secs();
    let [.., h, m, s] = civil(now + utc_offset(now));
    format!("{h:02}:{m:02}:{s:02}")
}

pub fn hex_lower(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn base64_encode(bytes: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    bytes
        .chunks(3)
        .flat_map(|c| {
            let n = c
                .iter()
                .enumerate()
                .fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
            (0..4).map(move |i| {
                if i <= c.len() {
                    ABC[(n >> (18 - 6 * i) & 63) as usize] as char
                } else {
                    '='
                }
            })
        })
        .collect()
}

pub type Log<'a> = &'a (dyn Fn(&str, &str) + Sync);

/// Starts `command` in the executable's folder and reaps it in the background.
pub fn spawn_detached(command: &mut std::process::Command, exe: &Path) -> io::Result<u32> {
    if let Some(dir) = exe.parent().filter(|d| !d.as_os_str().is_empty()) {
        command.current_dir(dir);
    }
    let mut child = command.spawn()?;
    let pid = child.id();
    std::thread::spawn(move || drop(child.wait()));
    Ok(pid)
}

/// Writes through a unique sibling temp file and renames it into place.
pub fn atomic_write(
    path: &Path,
    write: impl FnOnce(&mut File) -> io::Result<()>,
) -> io::Result<()> {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let (tmp, mut file) = loop {
        let mut name = path.as_os_str().to_owned();
        name.push(format!(
            ".{}.{}.cherry.tmp",
            std::process::id(),
            SEQ.fetch_add(1, Relaxed)
        ));
        let tmp = PathBuf::from(name);
        match File::create_new(&tmp) {
            Ok(file) => break (tmp, file),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    };
    let result = write(&mut file).and_then(|_| file.sync_all());
    drop(file);
    result
        .and_then(|_| fs::rename(&tmp, path))
        .inspect_err(|_| drop(fs::remove_file(&tmp)))
}

pub fn http_client() -> Result<&'static reqwest::Client, String> {
    static CLIENT: OnceLock<Result<reqwest::Client, String>> = OnceLock::new();
    let build = || {
        let builder = reqwest::Client::builder();
        builder
            .user_agent("Cherry-Loader/0.1")
            .timeout(Duration::from_secs(10))
            .build()
            .map_err(|e| e.to_string())
    };
    CLIENT.get_or_init(build).as_ref().map_err(Clone::clone)
}
