use flate2::{write::DeflateEncoder, Compression};
use sha2::{Digest, Sha256};
use std::{
    collections::hash_map::RandomState,
    env, fs,
    hash::{BuildHasher, Hasher},
    io::Write,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

const BOM: char = '\u{feff}';

fn fill_entropy(out: &mut [u8], extra: &[u8]) {
    let mut seed = Vec::with_capacity(128 + extra.len());
    #[cfg(unix)]
    if let Ok(mut f) = fs::File::open("/dev/urandom") {
        use std::io::Read;
        let mut buf = [0u8; 64];
        if f.read_exact(&mut buf).is_ok() {
            seed.extend_from_slice(&buf);
        }
    }
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    seed.extend_from_slice(&nanos.to_le_bytes());
    seed.extend_from_slice(&std::process::id().to_le_bytes());
    for i in 0..4u64 {
        let mut hasher = RandomState::new().build_hasher();
        hasher.write_u64(i);
        seed.extend_from_slice(&hasher.finish().to_le_bytes());
    }
    seed.extend_from_slice(extra);

    let mut counter = 0u64;
    let mut offset = 0usize;
    while offset < out.len() {
        let mut h = Sha256::new();
        h.update(&seed);
        h.update(counter.to_le_bytes());
        let block = h.finalize();
        let take = (out.len() - offset).min(block.len());
        out[offset..offset + take].copy_from_slice(&block[..take]);
        offset += take;
        counter += 1;
    }
}

fn js_version(script: &str) -> Option<String> {
    let ident = |c: char| c.is_alphanumeric() || matches!(c, '_' | '$');
    script
        .match_indices("CHERRY_VERSION")
        .filter(|(i, _)| !script[..*i].ends_with(ident))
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

fn extract_updater_pubkey(conf: &str) -> String {
    let key = "\"pubkey\"";
    let Some(idx) = conf.find(key) else {
        return String::new();
    };
    let rest = conf[idx + key.len()..].trim_start();
    let Some(rest) = rest.strip_prefix(':') else {
        return String::new();
    };
    let rest = rest.trim_start();
    let Some(rest) = rest.strip_prefix('"') else {
        return String::new();
    };
    rest.split_once('"')
        .map(|(val, _)| val.to_owned())
        .unwrap_or_default()
}

fn ctr_xor(key: &[u8; 32], nonce: &[u8; 16], data: &mut [u8]) {
    let mut counter = 0u64;
    for chunk in data.chunks_mut(32) {
        let mut h = Sha256::new();
        h.update(key);
        h.update(nonce);
        h.update(counter.to_le_bytes());
        let block = h.finalize();
        for (dst, &k) in chunk.iter_mut().zip(block.iter()) {
            *dst ^= k;
        }
        counter += 1;
    }
}

fn compute_mac(key: &[u8; 32], domain: &[u8], nonce: &[u8; 16], ct: &[u8], aad: &[u8]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(key);
    h.update(domain);
    h.update(nonce);
    h.update(ct);
    h.update(aad);
    h.finalize().into()
}

fn fmt_bytes(bytes: &[u8]) -> String {
    let parts: Vec<String> = bytes.iter().map(|b| format!("0x{b:02x}")).collect();
    parts.join(", ")
}

fn generate_embedded_payload() {
    let payload_path = PathBuf::from("resources/cherry.js");
    let conf_path = PathBuf::from("tauri.conf.json");
    let raw = fs::read(&payload_path).expect("Missing resources/cherry.js");
    let text = std::str::from_utf8(&raw).expect("resources/cherry.js must be UTF-8");
    let version = js_version(text);
    let sha: [u8; 32] = Sha256::digest(&raw).into();
    let size = raw.len() as u64;

    let conf = fs::read_to_string(&conf_path).expect("Missing tauri.conf.json");
    let pubkey = extract_updater_pubkey(&conf);

    let mut enc = DeflateEncoder::new(Vec::new(), Compression::best());
    enc.write_all(&raw).expect("Deflate write failed");
    let mut data = enc.finish().expect("Deflate finish failed");

    let mut master_key = [0u8; 32];
    let mut nonce = [0u8; 16];
    let mut str_mask = [0u8; 32];
    let mut share_buf = [0u8; 96];
    fill_entropy(&mut master_key, &sha);
    fill_entropy(&mut nonce, &master_key);
    fill_entropy(&mut str_mask, &nonce);
    fill_entropy(&mut share_buf, &str_mask);

    ctr_xor(&master_key, &nonce, &mut data);
    let mac = compute_mac(
        &master_key,
        b"cherry-embed-mac-v1",
        &nonce,
        &data,
        pubkey.as_bytes(),
    );

    let mut s0 = [0u8; 32];
    let mut s1 = [0u8; 32];
    let mut s2 = [0u8; 32];
    let mut s3 = [0u8; 32];
    s0.copy_from_slice(&share_buf[0..32]);
    s1.copy_from_slice(&share_buf[32..64]);
    s2.copy_from_slice(&share_buf[64..96]);
    for i in 0..32 {
        s3[i] = master_key[i] ^ s0[i] ^ s1[i] ^ s2[i];
    }

    let pubkey_enc: Vec<u8> = pubkey
        .as_bytes()
        .iter()
        .enumerate()
        .map(|(i, &b)| b ^ str_mask[i & 31])
        .collect();

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("Missing OUT_DIR"));
    fs::write(out_dir.join("payload.bin"), &data).expect("Failed writing payload.bin");

    let version_expr = match version {
        Some(v) => format!("Some({v:?})"),
        None => "None".into(),
    };

    let generated = format!(
        "pub const EMBEDDED_CIPHERTEXT: &[u8] = include_bytes!(concat!(env!(\"OUT_DIR\"), \"/payload.bin\"));\n\
         pub const EMBEDDED_NONCE: [u8; 16] = [{}];\n\
         pub const EMBEDDED_MAC: [u8; 32] = [{}];\n\
         pub const EMBEDDED_SHA256: [u8; 32] = [{}];\n\
         pub const EMBEDDED_SIZE: u64 = {size}u64;\n\
         pub const EMBEDDED_VERSION: Option<&str> = {version_expr};\n\
         pub const KEY_SHARES: [[u8; 32]; 4] = [[{}], [{}], [{}], [{}]];\n\
         pub const STR_MASK: [u8; 32] = [{}];\n\
         pub const PUBKEY_BOUND_ENC: &[u8] = &[{}];\n",
        fmt_bytes(&nonce),
        fmt_bytes(&mac),
        fmt_bytes(&sha),
        fmt_bytes(&s0),
        fmt_bytes(&s1),
        fmt_bytes(&s2),
        fmt_bytes(&s3),
        fmt_bytes(&str_mask),
        fmt_bytes(&pubkey_enc),
    );
    fs::write(out_dir.join("embedded_payload.rs"), generated)
        .expect("Failed writing embedded_payload.rs");
}

fn compile(compiler: &str, args: &[&str]) {
    let status = Command::new(compiler)
        .args(args)
        .status()
        .unwrap_or_else(|e| {
            panic!("Could not start {compiler} to build the Cherry WebKit hook: {e}")
        });
    assert!(
        status.success(),
        "{compiler} failed to build the Cherry WebKit hook ({status})"
    );
}

use std::process::Command;

fn main() {
    fs::create_dir_all("resources").expect("Failed to create the Tauri resources directory");
    println!("cargo:rerun-if-changed=resources/cherry.js");
    println!("cargo:rerun-if-changed=tauri.conf.json");
    println!("cargo:rerun-if-changed=hooks/cherry_wk_hook.m");
    println!("cargo:rerun-if-changed=hooks/cherry_webkit_hook.c");

    generate_embedded_payload();

    match env::var("CARGO_CFG_TARGET_OS").as_deref() {
        Ok("macos") => {
            println!("cargo:rustc-link-lib=framework=Security");
            println!("cargo:rustc-link-lib=framework=CoreFoundation");
            compile(
                "clang",
                &[
                    "-dynamiclib",
                    "-arch",
                    "x86_64",
                    "-arch",
                    "arm64",
                    "-framework",
                    "Foundation",
                    "-framework",
                    "WebKit",
                    "-O2",
                    "-fvisibility=hidden",
                    "-o",
                    "resources/libcherry_wk_hook.dylib",
                    "hooks/cherry_wk_hook.m",
                ],
            );
            compile("strip", &["-x", "resources/libcherry_wk_hook.dylib"]);
        }
        Ok("linux") => compile(
            "cc",
            &[
                "-shared",
                "-fPIC",
                "-O2",
                "-fvisibility=hidden",
                "-s",
                "-o",
                "resources/libcherry_webkit_hook.so",
                "hooks/cherry_webkit_hook.c",
                "-ldl",
            ],
        ),
        _ => {}
    }
    tauri_build::build();
}
