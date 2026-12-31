use sha2::{Digest, Sha256};
use std::sync::atomic::{compiler_fence, Ordering};

#[cfg(not(debug_assertions))]
use std::sync::OnceLock;

/// Volatile zeroization prevents the compiler from eliding secret cleanup.
pub fn wipe_bytes(buf: &mut [u8]) {
    for b in buf.iter_mut() {
        // SAFETY: `b` is a valid mutable reference to an initialized byte.
        unsafe { std::ptr::write_volatile(b, 0) };
    }
    compiler_fence(Ordering::SeqCst);
}

pub fn wipe_string(s: &mut String) {
    // SAFETY: writing all zeroes produces valid UTF-8 (`\0` bytes), and the string is cleared right after.
    unsafe { wipe_bytes(s.as_bytes_mut()) };
    s.clear();
}

pub fn ctr_xor(key: &[u8; 32], nonce: &[u8; 16], data: &mut [u8]) {
    let mut counter = 0u64;
    for chunk in data.chunks_mut(32) {
        let mut h = Sha256::new();
        h.update(key);
        h.update(nonce);
        h.update(counter.to_le_bytes());
        let mut block: [u8; 32] = h.finalize().into();
        for (dst, &k) in chunk.iter_mut().zip(block.iter()) {
            *dst ^= k;
        }
        wipe_bytes(&mut block);
        counter += 1;
    }
}

pub fn compute_mac(
    key: &[u8; 32],
    domain: &[u8],
    nonce: &[u8; 16],
    ciphertext: &[u8],
    aad: &[u8],
) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(key);
    h.update(domain);
    h.update(nonce);
    h.update(ciphertext);
    h.update(aad);
    h.finalize().into()
}

pub fn ct_eq(a: &[u8; 32], b: &[u8; 32]) -> bool {
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

pub fn xor_decode(enc: &[u8], mask: u8) -> String {
    let bytes: Vec<u8> = enc.iter().map(|&b| b ^ mask).collect();
    String::from_utf8(bytes).unwrap_or_default()
}

/// Fills `out` using OS CSPRNG, falling back to hashed entropy only if unavailable.
pub fn fill_random(out: &mut [u8]) {
    if out.is_empty() {
        return;
    }
    #[cfg(unix)]
    {
        use std::io::Read;
        if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
            if f.read_exact(out).is_ok() {
                return;
            }
        }
    }
    #[cfg(windows)]
    {
        #[link(name = "bcrypt")]
        extern "system" {
            fn BCryptGenRandom(
                alg: *mut std::ffi::c_void,
                buf: *mut u8,
                len: u32,
                flags: u32,
            ) -> i32;
        }
        // BCRYPT_USE_SYSTEM_PREFERRED_RNG = 0x2
        if out.len() <= u32::MAX as usize {
            // SAFETY: valid writable buffer with system RNG flag.
            let status =
                unsafe { BCryptGenRandom(std::ptr::null_mut(), out.as_mut_ptr(), out.len() as u32, 0x2) };
            if status == 0 {
                return;
            }
        }
    }
    use std::{
        collections::hash_map::RandomState,
        hash::{BuildHasher, Hasher},
        time::{SystemTime, UNIX_EPOCH},
    };
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let pid = std::process::id();
    let mut seed = Vec::with_capacity(64);
    seed.extend_from_slice(&nanos.to_le_bytes());
    seed.extend_from_slice(&pid.to_le_bytes());
    for i in 0..4u64 {
        let mut h = RandomState::new().build_hasher();
        h.write_u64(i);
        seed.extend_from_slice(&h.finish().to_le_bytes());
    }
    let mut ctr = 0u64;
    for chunk in out.chunks_mut(32) {
        let mut h = Sha256::new();
        h.update(&seed);
        h.update(ctr.to_le_bytes());
        let block = h.finalize();
        chunk.copy_from_slice(&block[..chunk.len()]);
        ctr += 1;
    }
    wipe_bytes(&mut seed);
}

/// Parses Linux `/proc/self/status` and returns `TracerPid`.
pub fn parse_tracer_pid(status_text: &str) -> u32 {
    status_text
        .lines()
        .find_map(|line| {
            let rest = line.strip_prefix("TracerPid:")?;
            rest.trim().parse::<u32>().ok()
        })
        .unwrap_or(0)
}

const IMAGE_MASK: u8 = 0x5A;
const PROC_MASK: u8 = 0xA7;
const ENV_MASK: u8 = 0x3D;

// XOR-encoded lowercase tokens so dumper/debugger names are absent from plaintext binary strings.
const SUSPICIOUS_IMAGES: &[&[u8]] = &[
    &[0x3c, 0x28, 0x33, 0x3e, 0x3b],                                     // frida
    &[0x39, 0x23, 0x39, 0x28, 0x33, 0x2a, 0x2e],                         // cycript
    &[0x29, 0x2f, 0x38, 0x29, 0x2e, 0x28, 0x3b, 0x2e, 0x3f],             // substrate
    &[0x36, 0x33, 0x38, 0x32, 0x35, 0x35, 0x31, 0x3f, 0x28],             // libhooker
    &[0x29, 0x29, 0x36, 0x31, 0x33, 0x36, 0x36, 0x29, 0x2d, 0x33, 0x2e, 0x39, 0x32], // sslkillswitch
    &[0x36, 0x33, 0x38, 0x36, 0x36, 0x3e, 0x38],                         // liblldb
    &[0x3d, 0x2f, 0x37, 0x77, 0x30, 0x29],                               // gum-js
    &[0x3d, 0x3e, 0x38, 0x29, 0x3f, 0x28, 0x2c, 0x3f, 0x28],             // gdbserver
    &[0x36, 0x33, 0x38, 0x2a, 0x28, 0x3f, 0x36, 0x35, 0x3b, 0x3e],       // libpreload
];

const SUSPICIOUS_PROCS: &[&[u8]] = &[
    &[0xdf, 0x91, 0x93, 0xc3, 0xc5, 0xc0],                                     // x64dbg
    &[0xdf, 0x94, 0x95, 0xc3, 0xc5, 0xc0],                                     // x32dbg
    &[0xc8, 0xcb, 0xcb, 0xde, 0xc3, 0xc5, 0xc0],                               // ollydbg
    &[0xc4, 0xcf, 0xc2, 0xc6, 0xd3, 0xc2, 0xc9, 0xc0, 0xce, 0xc9, 0xc2],       // cheatengine
    &[0xd4, 0xc4, 0xde, 0xcb, 0xcb, 0xc6],                                     // scylla
    &[0xca, 0xc2, 0xc0, 0xc6, 0xc3, 0xd2, 0xca, 0xd7, 0xc2, 0xd5],             // megadumper
    &[0xc2, 0xdf, 0xd3, 0xd5, 0xc2, 0xca, 0xc2, 0xc3, 0xd2, 0xca, 0xd7, 0xc2, 0xd5], // extremedumper
    &[0xcb, 0xc8, 0xd5, 0xc3, 0xd7, 0xc2],                                     // lordpe
    &[0xd7, 0xc2, 0xd3, 0xc8, 0xc8, 0xcb, 0xd4],                               // petools
    &[0xcc, 0xd4, 0xc3, 0xd2, 0xca, 0xd7, 0xc2, 0xd5],                         // ksdumper
    &[0xd7, 0xd5, 0xc8, 0xc4, 0xc3, 0xd2, 0xca, 0xd7],                         // procdump
    &[0xc1, 0xd5, 0xce, 0xc3, 0xc6, 0x8a, 0xd4, 0xc2, 0xd5, 0xd1, 0xc2, 0xd5], // frida-server
    &[0xcf, 0xd3, 0xd3, 0xd7, 0xc3, 0xc2, 0xc5, 0xd2, 0xc0, 0xc0, 0xc2, 0xd5], // httpdebugger
    &[0xc1, 0xce, 0xc3, 0xc3, 0xcb, 0xc2, 0xd5],                               // fiddler
    &[0xc4, 0xcf, 0xc6, 0xd5, 0xcb, 0xc2, 0xd4],                               // charles
    &[0xca, 0xce, 0xd3, 0xca, 0xd7, 0xd5, 0xc8, 0xdf, 0xde],                   // mitmproxy
    &[0xce, 0xc3, 0xc6],                                                       // ida
    &[0xce, 0xc3, 0xc6, 0x91, 0x93],                                           // ida64
    &[0xd0, 0xce, 0xc9, 0xc3, 0xc5, 0xc0],                                     // windbg
    &[0xd5, 0xc6, 0xc3, 0xc6, 0xd5, 0xc2, 0x95],                               // radare2
    &[0xc2, 0xc3, 0xc5],                                                       // edb
];

pub fn has_suspicious_image_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    SUSPICIOUS_IMAGES.iter().any(|enc| {
        let needle = xor_decode(enc, IMAGE_MASK);
        lower.contains(&needle)
    })
}

pub fn has_suspicious_process_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    let stem = lower.strip_suffix(".exe").unwrap_or(&lower);
    SUSPICIOUS_PROCS.iter().any(|enc| {
        let target = xor_decode(enc, PROC_MASK);
        stem == target || stem.starts_with(&format!("{target}-")) || stem.starts_with(&format!("{target}_"))
    })
}

/// Detects software breakpoints (`INT3`/`BRK`) and inline JMP hooks in a function prologue.
pub fn prologue_has_breakpoint(bytes: &[u8]) -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        if let Some(&first) = bytes.first() {
            if first == 0xCC || first == 0xE9 {
                return true;
            }
        }
        return bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0x25;
    }
    #[cfg(target_arch = "aarch64")]
    {
        if bytes.len() >= 4 {
            let insn = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
            return (insn & 0xFFE0_001F) == 0xD420_0000;
        }
        return false;
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        let _ = bytes;
        false
    }
}

#[cfg(not(debug_assertions))]
fn prologue_hash() -> [u8; 32] {
    let fns: [usize; 3] = [
        init as *const () as usize,
        verify_runtime_or_abort as *const () as usize,
        detect_tamper as *const () as usize,
    ];
    let mut h = Sha256::new();
    for addr in fns {
        // SAFETY: function code addresses in the running binary are readable for 32 bytes.
        let slice = unsafe { std::slice::from_raw_parts(addr as *const u8, 32) };
        h.update(slice);
    }
    h.finalize().into()
}

#[cfg(not(debug_assertions))]
fn prologues_clean() -> bool {
    let fns: [usize; 3] = [
        init as *const () as usize,
        verify_runtime_or_abort as *const () as usize,
        detect_tamper as *const () as usize,
    ];
    for addr in fns {
        // SAFETY: function code addresses in the running binary are readable for 16 bytes.
        let slice = unsafe { std::slice::from_raw_parts(addr as *const u8, 16) };
        if prologue_has_breakpoint(slice) {
            return false;
        }
    }
    true
}

#[cfg(not(debug_assertions))]
static PROLOGUE_BASELINE: OnceLock<[u8; 32]> = OnceLock::new();

#[cfg(target_os = "macos")]
mod os {
    use super::{has_suspicious_image_name, xor_decode, ENV_MASK};
    use std::ffi::{c_char, c_int, c_void, CStr};

    // Verified via clang on Darwin 64-bit: sizeof(kinfo_proc)=648, offsetof(kp_proc.p_flag)=32, P_TRACED=0x800.
    const CTL_KERN: c_int = 1;
    const KERN_PROC: c_int = 14;
    const KERN_PROC_PID: c_int = 1;
    const KINFO_PROC_SIZE: usize = 648;
    const P_FLAG_OFFSET: usize = 32;
    const P_TRACED: i32 = 0x800;
    #[cfg(not(debug_assertions))]
    const PT_DENY_ATTACH: c_int = 31;
    const ERR_SEC_CS_UNSIGNED: i32 = -67062;

    const DYLD_VARS: &[&[u8]] = &[
        &[0x79, 0x64, 0x71, 0x79, 0x62, 0x74, 0x73, 0x6e, 0x78, 0x6f, 0x69, 0x62, 0x71, 0x74, 0x7f, 0x6f, 0x7c, 0x6f, 0x74, 0x78, 0x6e], // DYLD_INSERT_LIBRARIES
        &[0x79, 0x64, 0x71, 0x79, 0x62, 0x7b, 0x72, 0x6f, 0x7e, 0x78, 0x62, 0x7b, 0x71, 0x7c, 0x69, 0x62, 0x73, 0x7c, 0x70, 0x78, 0x6e, 0x6d, 0x7c, 0x7e, 0x78], // DYLD_FORCE_FLAT_NAMESPACE
        &[0x79, 0x64, 0x71, 0x79, 0x62, 0x71, 0x74, 0x7f, 0x6f, 0x7c, 0x6f, 0x64, 0x62, 0x6d, 0x7c, 0x69, 0x75], // DYLD_LIBRARY_PATH
        &[0x79, 0x64, 0x71, 0x79, 0x62, 0x7b, 0x6f, 0x7c, 0x70, 0x78, 0x6a, 0x72, 0x6f, 0x76, 0x62, 0x6d, 0x7c, 0x69, 0x75], // DYLD_FRAMEWORK_PATH
        &[0x79, 0x64, 0x71, 0x79, 0x62, 0x74, 0x70, 0x7c, 0x7a, 0x78, 0x62, 0x6e, 0x68, 0x7b, 0x7b, 0x74, 0x65], // DYLD_IMAGE_SUFFIX
    ];

    extern "C" {
        #[cfg(not(debug_assertions))]
        fn ptrace(request: c_int, pid: i32, addr: *mut c_char, data: c_int) -> c_int;
        fn getpid() -> i32;
        fn sysctl(
            name: *mut c_int,
            namelen: u32,
            oldp: *mut c_void,
            oldlenp: *mut usize,
            newp: *mut c_void,
            newlen: usize,
        ) -> c_int;
        fn _dyld_image_count() -> u32;
        fn _dyld_get_image_name(image_index: u32) -> *const c_char;
        fn SecCodeCopySelf(flags: u32, self_code: *mut *const c_void) -> i32;
        fn SecCodeCheckValidity(code: *const c_void, flags: u32, requirement: *const c_void) -> i32;
        fn CFRelease(cf: *const c_void);
    }

    #[cfg(not(debug_assertions))]
    pub fn harden() {
        // SAFETY: standard Darwin anti-attach call.
        unsafe {
            ptrace(PT_DENY_ATTACH, 0, std::ptr::null_mut(), 0);
        }
    }

    fn is_traced() -> bool {
        let mut mib = [CTL_KERN, KERN_PROC, KERN_PROC_PID, unsafe { getpid() }];
        let mut buf = [0u8; KINFO_PROC_SIZE];
        let mut size = KINFO_PROC_SIZE;
        // SAFETY: `mib` has 4 entries and `buf` holds `KINFO_PROC_SIZE` bytes.
        let rc = unsafe {
            sysctl(
                mib.as_mut_ptr(),
                mib.len() as u32,
                buf.as_mut_ptr().cast(),
                &mut size,
                std::ptr::null_mut(),
                0,
            )
        };
        if rc != 0 || size < P_FLAG_OFFSET + 4 {
            return false;
        }
        let p_flag = i32::from_ne_bytes(buf[P_FLAG_OFFSET..P_FLAG_OFFSET + 4].try_into().unwrap());
        (p_flag & P_TRACED) != 0
    }

    fn has_dyld_env() -> bool {
        DYLD_VARS
            .iter()
            .any(|enc| std::env::var_os(xor_decode(enc, ENV_MASK)).is_some_and(|v| !v.is_empty()))
    }

    fn has_suspicious_image() -> bool {
        // SAFETY: Darwin dyld image enumeration APIs.
        unsafe {
            let count = _dyld_image_count();
            for i in 0..count {
                let ptr = _dyld_get_image_name(i);
                if ptr.is_null() {
                    continue;
                }
                if let Ok(name) = CStr::from_ptr(ptr).to_str() {
                    if has_suspicious_image_name(name) {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn signature_tampered() -> bool {
        let in_app_bundle = std::env::current_exe()
            .ok()
            .is_some_and(|p| p.to_string_lossy().contains(".app/Contents/MacOS/"));
        let mut code: *const c_void = std::ptr::null();
        // SAFETY: Security.framework self-code validity check.
        unsafe {
            let copy_rc = SecCodeCopySelf(0, &mut code);
            if copy_rc != 0 || code.is_null() {
                if !code.is_null() {
                    CFRelease(code);
                }
                return in_app_bundle && copy_rc != ERR_SEC_CS_UNSIGNED;
            }
            let valid_rc = SecCodeCheckValidity(code, 0, std::ptr::null());
            CFRelease(code);
            if valid_rc == 0 {
                return false;
            }
            if valid_rc == ERR_SEC_CS_UNSIGNED && !in_app_bundle {
                return false;
            }
            true
        }
    }

    pub fn detect() -> bool {
        is_traced() || has_dyld_env() || has_suspicious_image() || signature_tampered()
    }
}

#[cfg(target_os = "linux")]
mod os {
    use super::{has_suspicious_image_name, parse_tracer_pid, xor_decode, ENV_MASK};
    use std::fs;

    #[cfg(not(debug_assertions))]
    const PR_SET_DUMPABLE: i32 = 4;
    const PRELOAD_VARS: &[&[u8]] = &[
        &[0x71, 0x79, 0x62, 0x6d, 0x6f, 0x78, 0x71, 0x72, 0x7c, 0x79], // LD_PRELOAD
        &[0x71, 0x79, 0x62, 0x7c, 0x68, 0x79, 0x74, 0x69],             // LD_AUDIT
    ];

    #[cfg(not(debug_assertions))]
    extern "C" {
        fn prctl(option: i32, arg2: usize, arg3: usize, arg4: usize, arg5: usize) -> i32;
    }

    #[cfg(not(debug_assertions))]
    pub fn harden() {
        // Blocks core dumps, /proc/pid/mem reads, and non-root ptrace.
        // SAFETY: standard Linux prctl call.
        unsafe {
            prctl(PR_SET_DUMPABLE, 0, 0, 0, 0);
        }
    }

    fn is_traced() -> bool {
        fs::read_to_string("/proc/self/status").is_ok_and(|text| parse_tracer_pid(&text) != 0)
    }

    fn has_preload_env() -> bool {
        // Never check LD_LIBRARY_PATH — AppImage relies on it.
        PRELOAD_VARS
            .iter()
            .any(|enc| std::env::var_os(xor_decode(enc, ENV_MASK)).is_some_and(|v| !v.is_empty()))
    }

    fn has_suspicious_map() -> bool {
        fs::read_to_string("/proc/self/maps").is_ok_and(|maps| {
            maps.lines().any(|line| {
                line.rsplit_once(' ')
                    .is_some_and(|(_, path)| has_suspicious_image_name(path))
            })
        })
    }

    pub fn detect() -> bool {
        is_traced() || has_preload_env() || has_suspicious_map()
    }
}

#[cfg(windows)]
mod os {
    use super::{has_suspicious_image_name, has_suspicious_process_name};
    use std::{ffi::c_void, mem};

    type Handle = *mut c_void;
    const INVALID: Handle = -1isize as Handle;
    const TH32CS_SNAPPROCESS: u32 = 0x2;
    const TH32CS_SNAPMODULE: u32 = 0x8;
    const TH32CS_SNAPMODULE32: u32 = 0x10;

    #[repr(C)]
    struct ModuleEntry32W {
        size: u32,
        module_id: u32,
        process_id: u32,
        glbl_cnt_usage: u32,
        proc_cnt_usage: u32,
        mod_base_addr: *mut u8,
        mod_base_size: u32,
        h_module: Handle,
        module: [u16; 256],
        exe_path: [u16; 260],
    }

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

    type NtQueryInfoProcessFn = unsafe extern "system" fn(
        Handle,
        u32,
        *mut c_void,
        u32,
        *mut u32,
    ) -> i32;
    #[cfg(not(debug_assertions))]
    type NtSetInfoThreadFn = unsafe extern "system" fn(Handle, u32, *mut c_void, u32) -> i32;

    #[link(name = "kernel32")]
    extern "system" {
        fn IsDebuggerPresent() -> i32;
        fn CheckRemoteDebuggerPresent(process: Handle, is_present: *mut i32) -> i32;
        fn GetCurrentProcess() -> Handle;
        fn GetCurrentProcessId() -> u32;
        #[cfg(not(debug_assertions))]
        fn GetCurrentThread() -> Handle;
        fn GetModuleHandleA(name: *const u8) -> Handle;
        fn GetProcAddress(module: Handle, name: *const u8) -> *mut c_void;
        fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> Handle;
        fn Module32FirstW(snap: Handle, entry: *mut ModuleEntry32W) -> i32;
        fn Module32NextW(snap: Handle, entry: *mut ModuleEntry32W) -> i32;
        fn Process32FirstW(snap: Handle, entry: *mut ProcessEntry32W) -> i32;
        fn Process32NextW(snap: Handle, entry: *mut ProcessEntry32W) -> i32;
        fn CloseHandle(handle: Handle) -> i32;
    }

    #[cfg(not(debug_assertions))]
    fn hide_thread_from_debugger() {
        // SAFETY: dynamic lookup against ntdll.dll for ThreadHideFromDebugger (0x11).
        unsafe {
            let ntdll = GetModuleHandleA(b"ntdll.dll\0".as_ptr());
            if ntdll.is_null() {
                return;
            }
            let addr = GetProcAddress(ntdll, b"NtSetInformationThread\0".as_ptr());
            if addr.is_null() {
                return;
            }
            let func: NtSetInfoThreadFn = mem::transmute(addr);
            func(GetCurrentThread(), 0x11, std::ptr::null_mut(), 0);
        }
    }

    #[cfg(not(debug_assertions))]
    pub fn harden() {
        hide_thread_from_debugger();
    }

    fn nt_debug_detected() -> bool {
        // SAFETY: dynamic lookup against ntdll.dll for process debug queries.
        unsafe {
            let ntdll = GetModuleHandleA(b"ntdll.dll\0".as_ptr());
            if ntdll.is_null() {
                return false;
            }
            let addr = GetProcAddress(ntdll, b"NtQueryInformationProcess\0".as_ptr());
            if addr.is_null() {
                return false;
            }
            let query: NtQueryInfoProcessFn = mem::transmute(addr);
            let proc_handle = GetCurrentProcess();

            // ProcessDebugPort (7)
            let mut debug_port: usize = 0;
            let mut ret_len = 0u32;
            if query(
                proc_handle,
                7,
                (&mut debug_port as *mut usize).cast(),
                mem::size_of::<usize>() as u32,
                &mut ret_len,
            ) == 0
                && debug_port != 0
            {
                return true;
            }

            // ProcessDebugObjectHandle (30)
            let mut debug_obj: Handle = std::ptr::null_mut();
            if query(
                proc_handle,
                30,
                (&mut debug_obj as *mut Handle).cast(),
                mem::size_of::<Handle>() as u32,
                &mut ret_len,
            ) == 0
                && !debug_obj.is_null()
            {
                return true;
            }

            // ProcessDebugFlags (31): 0 indicates a debugger is attached.
            let mut debug_flags: u32 = 1;
            if query(
                proc_handle,
                31,
                (&mut debug_flags as *mut u32).cast(),
                mem::size_of::<u32>() as u32,
                &mut ret_len,
            ) == 0
                && debug_flags == 0
            {
                return true;
            }
        }
        false
    }

    fn has_suspicious_module() -> bool {
        // SAFETY: Toolhelp32 module enumeration over our own process.
        unsafe {
            let snap =
                CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, GetCurrentProcessId());
            if snap == INVALID {
                return false;
            }
            let mut entry: ModuleEntry32W = mem::zeroed();
            entry.size = mem::size_of::<ModuleEntry32W>() as u32;
            let mut ok = Module32FirstW(snap, &mut entry);
            let mut found = false;
            while ok != 0 {
                let len = entry.module.iter().position(|&c| c == 0).unwrap_or(256);
                let name = String::from_utf16_lossy(&entry.module[..len]);
                let plen = entry.exe_path.iter().position(|&c| c == 0).unwrap_or(260);
                let path = String::from_utf16_lossy(&entry.exe_path[..plen]);
                if has_suspicious_image_name(&name) || has_suspicious_image_name(&path) {
                    found = true;
                    break;
                }
                ok = Module32NextW(snap, &mut entry);
            }
            CloseHandle(snap);
            found
        }
    }

    fn has_suspicious_process() -> bool {
        // SAFETY: Toolhelp32 process enumeration.
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snap == INVALID {
                return false;
            }
            let mut entry: ProcessEntry32W = mem::zeroed();
            entry.size = mem::size_of::<ProcessEntry32W>() as u32;
            let mut ok = Process32FirstW(snap, &mut entry);
            let mut found = false;
            while ok != 0 {
                let len = entry.exe_file.iter().position(|&c| c == 0).unwrap_or(260);
                let name = String::from_utf16_lossy(&entry.exe_file[..len]);
                if has_suspicious_process_name(&name) {
                    found = true;
                    break;
                }
                ok = Process32NextW(snap, &mut entry);
            }
            CloseHandle(snap);
            found
        }
    }

    pub fn detect() -> bool {
        // SAFETY: standard Win32 debugger queries.
        let win32_dbg = unsafe {
            let mut remote = 0i32;
            IsDebuggerPresent() != 0
                || (CheckRemoteDebuggerPresent(GetCurrentProcess(), &mut remote) != 0 && remote != 0)
        };
        win32_dbg || nt_debug_detected() || has_suspicious_module() || has_suspicious_process()
    }
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
mod os {
    #[cfg(not(debug_assertions))]
    pub fn harden() {}
    pub fn detect() -> bool {
        false
    }
}

pub fn detect_tamper() -> bool {
    os::detect()
}

pub fn verify_runtime_or_abort() {
    #[cfg(not(debug_assertions))]
    {
        let baseline_ok = PROLOGUE_BASELINE
            .get()
            .is_none_or(|expected| ct_eq(expected, &prologue_hash()));
        if !prologues_clean() || !baseline_ok || detect_tamper() {
            std::process::abort();
        }
    }
}

pub fn init() {
    #[cfg(not(debug_assertions))]
    {
        os::harden();
        if !prologues_clean() || detect_tamper() {
            std::process::abort();
        }
        let _ = PROLOGUE_BASELINE.set(prologue_hash());
        let _ = std::thread::Builder::new()
            .name("rt-chk".into())
            .spawn(|| {
                os::harden();
                let mut jitter = [0u8; 2];
                loop {
                    fill_random(&mut jitter);
                    let extra_ms = u64::from(u16::from_le_bytes(jitter)) % 1501;
                    std::thread::sleep(std::time::Duration::from_millis(2000 + extra_ms));
                    verify_runtime_or_abort();
                }
            });
    }
}
