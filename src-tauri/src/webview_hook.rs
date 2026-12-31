use crate::{models::GameTarget, util::Log};
#[cfg(unix)]
use crate::{guard, util::hex_lower};
#[cfg(unix)]
use std::{path::Path, process::Command};
#[cfg(unix)]
use tauri::Manager;

#[cfg(unix)]
const ENV_MASK: u8 = 0x4B;
// XOR-encoded "_WK_CFG_FD" and "_WK_CFG_TK"
#[cfg(unix)]
const ENV_FD_ENC: &[u8] = &[0x14, 0x1c, 0x00, 0x14, 0x08, 0x0d, 0x0c, 0x14, 0x0d, 0x0f];
#[cfg(unix)]
const ENV_TK_ENC: &[u8] = &[0x14, 0x1c, 0x00, 0x14, 0x08, 0x0d, 0x0c, 0x14, 0x1f, 0x00];

#[cfg(unix)]
extern "C" {
    fn write(fd: i32, buf: *const std::ffi::c_void, count: usize) -> isize;
    fn lseek(fd: i32, offset: i64, whence: i32) -> i64;
    fn fcntl(fd: i32, cmd: i32, ...) -> i32;
    fn close(fd: i32) -> i32;
}

#[cfg(target_os = "macos")]
extern "C" {
    fn mkstemp(template: *mut std::ffi::c_char) -> i32;
    fn unlink(path: *const std::ffi::c_char) -> i32;
}

#[cfg(target_os = "linux")]
extern "C" {
    fn syscall(num: std::ffi::c_long, ...) -> std::ffi::c_long;
}

#[cfg(unix)]
fn create_anonymous_fd(data: &[u8]) -> Result<i32, String> {
    let fd = create_backing_fd()?;
    let mut written = 0usize;
    while written < data.len() {
        // SAFETY: `data[written..]` is valid for reading `data.len() - written` bytes.
        let n = unsafe { write(fd, data[written..].as_ptr().cast(), data.len() - written) };
        if n <= 0 {
            let err = std::io::Error::last_os_error();
            if err.kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            unsafe { close(fd) };
            return Err(format!("Cannot stage runtime buffer: {err}"));
        }
        written += n as usize;
    }
    // SEEK_SET = 0, F_SETFD = 2 (clear FD_CLOEXEC so the child inherits the descriptor)
    unsafe {
        if lseek(fd, 0, 0) < 0 || fcntl(fd, 2, 0) < 0 {
            let err = std::io::Error::last_os_error();
            close(fd);
            return Err(format!("Cannot prepare runtime buffer: {err}"));
        }
    }
    Ok(fd)
}

#[cfg(target_os = "linux")]
fn create_backing_fd() -> Result<i32, String> {
    #[cfg(target_arch = "x86_64")]
    const SYS_MEMFD_CREATE: std::ffi::c_long = 319;
    #[cfg(target_arch = "aarch64")]
    const SYS_MEMFD_CREATE: std::ffi::c_long = 279;
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    return Err("Unsupported Linux architecture for memfd delivery.".into());

    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    {
        // SAFETY: memfd_create("", 0) allocates an anonymous RAM-backed file descriptor.
        let fd = unsafe { syscall(SYS_MEMFD_CREATE, c"".as_ptr(), 0usize) as i32 };
        if fd < 0 {
            return Err(format!(
                "Cannot allocate memory descriptor: {}",
                std::io::Error::last_os_error()
            ));
        }
        Ok(fd)
    }
}

#[cfg(target_os = "macos")]
fn create_backing_fd() -> Result<i32, String> {
    use std::os::unix::ffi::OsStrExt;
    let mut path = std::env::temp_dir()
        .join(".wkcfg-XXXXXX")
        .as_os_str()
        .as_bytes()
        .to_vec();
    path.push(0);
    // SAFETY: `path` is a NUL-terminated mutable buffer ending in `XXXXXX`.
    let fd = unsafe { mkstemp(path.as_mut_ptr().cast()) };
    if fd < 0 {
        return Err(format!(
            "Cannot allocate anonymous descriptor: {}",
            std::io::Error::last_os_error()
        ));
    }
    // Unlink immediately BEFORE writing any payload bytes so no file name exists on disk.
    unsafe { unlink(path.as_ptr().cast()) };
    Ok(fd)
}

/// Launches a WebKit game with the bundled native hook preloaded and zero-disk-file encrypted FD delivery.
pub fn launch_with_native_hook(
    app: &tauri::AppHandle,
    target: &GameTarget,
    js: &str,
    log: Log,
) -> Result<(String, Option<u32>), String> {
    #[cfg(windows)]
    {
        let _ = (app, target, js, log);
        return Err(
            "Native WebKit hooks require macOS or Linux. On Windows, use TauriWebview2Cdp.".into(),
        );
    }
    #[cfg(unix)]
    {
        let (name, var) = if cfg!(target_os = "macos") {
            ("libcherry_wk_hook.dylib", "DYLD_INSERT_LIBRARIES")
        } else {
            ("libcherry_webkit_hook.so", "LD_PRELOAD")
        };
        let res = app.path().resource_dir().map_err(|e| e.to_string())?;
        let bundled = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources");
        let hook = [res.join("resources"), res, bundled].map(|d| d.join(name));
        let hook = hook
            .iter()
            .find(|p| p.is_file())
            .ok_or_else(|| format!("Cannot find the bundled WebKit hook {name}"))?;
        if js.trim().is_empty() {
            return Err("Cannot launch with an empty Cherry script.".into());
        }

        let mut key = [0u8; 32];
        guard::fill_random(&mut key);
        let mut masked = js.as_bytes().to_vec();
        for (i, b) in masked.iter_mut().enumerate() {
            *b ^= key[i & 31] ^ ((i as u8).wrapping_mul(31));
        }

        let fd = match create_anonymous_fd(&masked) {
            Ok(fd) => fd,
            Err(e) => {
                guard::wipe_bytes(&mut masked);
                guard::wipe_bytes(&mut key);
                return Err(e);
            }
        };
        guard::wipe_bytes(&mut masked);

        let mut key_hex = hex_lower(&key);
        guard::wipe_bytes(&mut key);
        let env_fd = guard::xor_decode(ENV_FD_ENC, ENV_MASK);
        let env_tk = guard::xor_decode(ENV_TK_ENC, ENV_MASK);

        let exe = Path::new(&target.executable_path);
        let mut command = Command::new(exe);
        command
            .env(var, hook)
            .env(&env_fd, fd.to_string())
            .env(&env_tk, &key_hex);
        let spawn_res = crate::util::spawn_detached(&mut command, exe);
        guard::wipe_string(&mut key_hex);
        unsafe { close(fd) };

        let pid = spawn_res.map_err(|e| format!("Cannot launch {}: {e}", target.executable_path))?;
        let message = format!("Launched {} with the Cherry WebKit hook", target.name);
        log("info", &message);
        Ok((message, Some(pid)))
    }
}
