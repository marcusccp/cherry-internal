//! Invariants, counterexample regressions, property tests and empirical benchmarks for the loader backend.

use cherry_loader_lib::{
    asar, bootstrap_data, cdp, check_target_method, detect, gpnext,
    models::{AppConfig, GameTarget, InjectMethod, InjectMethod::*, TargetKind, TargetStatus},
    payload, updater, util, validate_https_url,
};
use proptest::{collection::vec, prelude::*, sample::select};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashMap},
    fs,
    io::{Cursor, Read, Write},
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};
use tempfile::tempdir;

fn cfg() -> ProptestConfig {
    ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::default()
    }
}
use zip::{write::SimpleFileOptions, CompressionMethod, ZipArchive, ZipWriter};

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";
const LITE: &str = "/Applications/pvzge-lite.app";
const BLOCK: usize = 4 * 1024 * 1024;

fn log(_: &str, _: &str) {}

fn sha_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn leftovers(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(leftovers(&path));
        } else if path.to_string_lossy().ends_with(".cherry.tmp") {
            found.push(path);
        }
    }
    found
}

// ───────────────────────────── ASAR ─────────────────────────────

/// Independent ASAR writer (the oracle for the library's pickle/alignment code).
fn build_asar(header: &Value, data: &[u8]) -> Vec<u8> {
    let json = serde_json::to_vec(header).unwrap();
    let (len, pad) = (json.len() as u32, (4 - json.len() % 4) % 4);
    let pickle = len + 8 + pad as u32;
    let mut out: Vec<u8> = [4, pickle, pickle - 4, len]
        .iter()
        .flat_map(|w| w.to_le_bytes())
        .collect();
    out.extend(&json);
    out.extend(vec![0; pad]);
    out.extend(data);
    out
}

fn parse_asar(bytes: &[u8]) -> (Value, Vec<u8>) {
    let word = |i: usize| u32::from_le_bytes(bytes[i * 4..i * 4 + 4].try_into().unwrap()) as usize;
    let (len, aligned) = (word(3), word(3).next_multiple_of(4));
    assert_eq!(
        [word(0), word(1), word(2)],
        [4, 8 + aligned, 4 + aligned],
        "pickle words"
    );
    assert!(
        bytes[16 + len..16 + aligned].iter().all(|b| *b == 0),
        "zero padding"
    );
    (
        serde_json::from_slice(&bytes[16..16 + len]).unwrap(),
        bytes[16 + aligned..].to_vec(),
    )
}

fn packed(header: &Value, data: &[u8], path: &[&str]) -> Vec<u8> {
    let node = path.iter().fold(header, |n, key| &n["files"][*key]);
    let offset: usize = node["offset"].as_str().unwrap().parse().unwrap();
    data[offset..offset + node["size"].as_u64().unwrap() as usize].to_vec()
}

#[derive(Debug, Clone)]
struct Fixture {
    root: Vec<u8>,
    html: String,
    asset: Vec<u8>,
    pad: usize,
}

fn asar_fixture(f: &Fixture) -> (Value, Vec<u8>) {
    let keep = json!({"algorithm":"SHA256","blockSize":BLOCK,"hash":"keep","blocks":["keep"]});
    let (r, h) = (f.root.len(), f.html.len());
    let header = json!({
        "files": {
            "index.html": {"offset": "0", "size": r},
            "out": {"files": {"renderer": {"files": {"index.html": {"size": h, "offset": r.to_string(), "executable": true}}}}},
            "asset": {"size": f.asset.len(), "offset": (r + h).to_string(), "executable": true, "integrity": keep},
            "external": {"unpacked": true, "size": 10, "integrity": keep},
            "alias": {"link": "asset"}
        },
        "pad": "x".repeat(f.pad)
    });
    (
        header,
        [f.root.as_slice(), f.html.as_bytes(), f.asset.as_slice()].concat(),
    )
}

fn html_strategy() -> impl Strategy<Value = String> {
    let block = format!("{}{}{}", asar::START, asar::SCRIPT, asar::END);
    vec(
        prop_oneof![
            Just("<html>".to_string()),
            Just("<body>".to_string()),
            Just("</body>".to_string()),
            Just("</BODY>".to_string()),
            Just("</html>".to_string()),
            Just(block),
            Just("🌱".to_string()),
            "[a-z <>/]{0,8}",
        ],
        0..12,
    )
    .prop_map(|parts| parts.concat())
}

fn fixture_strategy() -> impl Strategy<Value = Fixture> {
    (
        vec(any::<u8>(), 0..40),
        html_strategy(),
        vec(any::<u8>(), 0..300),
        0..9usize,
    )
        .prop_map(|(root, html, asset, pad)| Fixture {
            root,
            html,
            asset,
            pad,
        })
}

proptest! {
    #![proptest_config(cfg())]
    #[test]
    fn patched_html_is_idempotent_with_exactly_one_block(html in html_strategy()) {
        let once = asar::patched_html(html).unwrap();
        prop_assert_eq!(once.matches(asar::START).count(), 1);
        prop_assert_eq!(once.matches(asar::END).count(), 1);
        prop_assert_eq!(asar::patched_html(once.clone()).unwrap(), once);
    }

    #[test]
    fn asar_patch_twice_then_restore_is_byte_exact(
        f in fixture_strategy(), js1 in "[ -~]{0,60}", js2 in "[ -~]{0,60}",
    ) {
        let root = tempdir().unwrap();
        let path = root.path().join("app.asar");
        let (header, data) = asar_fixture(&f);
        let original = build_asar(&header, &data);
        fs::write(&path, &original).unwrap();
        let bak = root.path().join("app.asar.cherry.bak");
        prop_assert_eq!(asar::is_asar_patched(&path), f.html.contains(asar::START), "marker present from the start");
        prop_assert!(asar::restore_asar(&path, None, &log).is_err());
        let expected_html = asar::patched_html(f.html.clone()).unwrap();
        for js in [&js1, &js2] {
            asar::patch_asar(&path, js, None, &log).unwrap();
            prop_assert!(asar::is_asar_patched(&path));
            prop_assert_eq!(&fs::read(&bak).unwrap(), &original);
            let (new_header, new_data) = parse_asar(&fs::read(&path).unwrap());
            prop_assert_eq!(packed(&new_header, &new_data, &["out", "renderer", "index.html"]), expected_html.as_bytes());
            prop_assert_eq!(packed(&new_header, &new_data, &["out", "renderer", "cherry.js"]), js.as_bytes());
            prop_assert_eq!(packed(&new_header, &new_data, &["asset"]), f.asset.clone());
            prop_assert_eq!(packed(&new_header, &new_data, &["index.html"]), f.root.clone());
            let files = &new_header["files"];
            prop_assert_eq!(&files["external"], &header["files"]["external"]);
            prop_assert_eq!(&files["alias"], &header["files"]["alias"]);
            prop_assert_eq!(&files["asset"]["integrity"], &header["files"]["asset"]["integrity"]);
            prop_assert_eq!(&files["asset"]["executable"], &json!(true));
            prop_assert_eq!(&new_header["pad"], &header["pad"]);
            let siblings = &files["out"]["files"]["renderer"]["files"];
            for (name, bytes) in [("index.html", expected_html.as_bytes()), ("cherry.js", js.as_bytes())] {
                let digest = sha_hex(bytes);
                prop_assert_eq!(&siblings[name]["integrity"], &json!({"algorithm":"SHA256","hash":digest,"blockSize":BLOCK,"blocks":[digest]}));
            }
            // Packed files tile the data region exactly: no gaps, no overlap, no leftovers.
            let mut ranges = Vec::new();
            fn collect(node: &Value, out: &mut Vec<(usize, usize)>) {
                for child in node["files"].as_object().unwrap().values() {
                    if child.get("files").is_some() { collect(child, out) }
                    else if child["unpacked"] != true && child.get("link").is_none() {
                        out.push((child["offset"].as_str().unwrap().parse().unwrap(), child["size"].as_u64().unwrap() as usize));
                    }
                }
            }
            collect(&new_header, &mut ranges);
            ranges.sort();
            let mut end = 0;
            for (offset, size) in ranges { prop_assert_eq!(offset, end); end += size; }
            prop_assert_eq!(end, new_data.len());
        }
        asar::restore_asar(&path, None, &log).unwrap();
        prop_assert_eq!(fs::read(&path).unwrap(), original);
        prop_assert!(!bak.exists());
        prop_assert!(leftovers(root.path()).is_empty());
    }

    #[test]
    fn asar_header_pickle_alignment_for_every_json_length(pad in 0..64usize, data in vec(any::<u8>(), 0..32)) {
        let root = tempdir().unwrap();
        let path = root.path().join("app.asar");
        let header = json!({"files": {"index.html": {"offset": "0", "size": data.len()}}, "pad": "y".repeat(pad)});
        // The fixture is arbitrary bytes rather than HTML, so patching may fail on UTF-8, but the archive must parse either way.
        fs::write(&path, build_asar(&header, &data)).unwrap();
        let result = asar::patch_asar(&path, "x", None, &log);
        if result.is_ok() {
            let (new_header, new_data) = parse_asar(&fs::read(&path).unwrap());
            prop_assert_eq!(packed(&new_header, &new_data, &["cherry.js"]), b"x".to_vec());
        } else {
            prop_assert_eq!(fs::read(&path).unwrap(), build_asar(&header, &data));
        }
    }

    #[test]
    fn asar_bounds_are_enforced_without_touching_the_archive(
        offset in prop_oneof![any::<u64>().prop_map(|n| n.to_string()), Just("bad".to_string()), Just("-1".to_string()), (0u64..8).prop_map(|n| n.to_string())],
        size in prop_oneof![any::<u64>(), 0u64..12],
    ) {
        let root = tempdir().unwrap();
        let path = root.path().join("app.asar");
        let original = build_asar(&json!({"files": {"test.html": {"offset": offset, "size": size}}}), b"<b>x</b>");
        fs::write(&path, &original).unwrap();
        match asar::patch_asar(&path, "x", None, &log) {
            Ok(_) => {
                let (header, data) = parse_asar(&fs::read(&path).unwrap());
                prop_assert_eq!(packed(&header, &data, &["cherry.js"]), b"x".to_vec());
            }
            Err(_) => {
                prop_assert_eq!(fs::read(&path).unwrap(), original);
                prop_assert!(!root.path().join("app.asar.cherry.bak").exists());
            }
        }
        prop_assert!(leftovers(root.path()).is_empty());
    }

    #[test]
    fn arbitrary_bytes_are_never_a_patchable_asar(bytes in vec(any::<u8>(), 0..256)) {
        let root = tempdir().unwrap();
        let path = root.path().join("app.asar");
        fs::write(&path, &bytes).unwrap();
        prop_assert!(!asar::is_asar_patched(&path));
        prop_assert!(asar::patch_asar(&path, "x", None, &log).is_err());
        prop_assert_eq!(fs::read(&path).unwrap(), bytes);
    }
}

#[test]
fn asar_json_header_is_capped_at_64_mib() {
    let root = tempdir().unwrap();
    let path = root.path().join("app.asar");
    let len: u32 = 64 * 1024 * 1024 + 1;
    let aligned = len.next_multiple_of(4);
    let mut file = fs::File::create(&path).unwrap();
    for word in [4, 8 + aligned, 4 + aligned, len] {
        file.write_all(&word.to_le_bytes()).unwrap();
    }
    file.set_len(16 + u64::from(aligned) + 8).unwrap(); // sparse: every other bounds check passes
    let error = asar::patch_asar(&path, "x", None, &log).unwrap_err();
    assert!(error.contains("64 MiB"), "{error}");
    assert!(!asar::is_asar_patched(&path));
}

#[test]
fn stale_tmp_files_never_brick_installs() {
    let root = tempdir().unwrap();
    let path = root.path().join("app.asar");
    let fixture = Fixture {
        root: b"r".to_vec(),
        html: "<body></body>".into(),
        asset: b"a".to_vec(),
        pad: 1,
    };
    let (header, data) = asar_fixture(&fixture);
    fs::write(&path, build_asar(&header, &data)).unwrap();
    fs::write(
        root.path().join("app.asar.cherry.tmp"),
        b"stale from an older build",
    )
    .unwrap();
    fs::write(root.path().join("app.asar.cherry.bak.cherry.tmp"), b"stale").unwrap();
    for n in 0..256 {
        // Names the unique-temp scheme could collide with: pid + counter.
        let _ = fs::write(
            root.path()
                .join(format!("app.asar.{}.{n}.cherry.tmp", std::process::id())),
            b"stale",
        );
    }
    asar::patch_asar(&path, "ok()", None, &log).unwrap();
    assert!(asar::is_asar_patched(&path));
    asar::restore_asar(&path, None, &log).unwrap();
}

#[test]
fn unpacked_install_preserves_originals_and_removes_created_script() {
    for preexisting in [false, true] {
        let root = tempdir().unwrap();
        let dir = root.path().join("dist");
        fs::create_dir(&dir).unwrap();
        let (page, script) = (dir.join("index.html"), dir.join("cherry.js"));
        let original = "<body>🌱</BODY>";
        fs::write(&page, original).unwrap();
        fs::write(root.path().join("index.html"), "unused").unwrap();
        if preexisting {
            fs::write(&script, "keep").unwrap();
        }
        assert!(asar::restore_unpacked(root.path(), None, &log).is_err());
        fs::write(dir.join("index.html.cherry.tmp"), "stale").unwrap();
        for js in ["one", "two"] {
            asar::patch_unpacked(root.path(), js, None, &log).unwrap();
            assert!(asar::is_unpacked_patched(root.path()));
            assert_eq!(fs::read_to_string(&script).unwrap(), js);
            assert_eq!(
                fs::read_to_string(&page).unwrap(),
                format!(
                    "<body>🌱{}{}{}</BODY>",
                    asar::START,
                    asar::SCRIPT,
                    asar::END
                )
            );
            assert_eq!(
                fs::read_to_string(dir.join("index.html.cherry.bak")).unwrap(),
                original
            );
        }
        asar::restore_unpacked(root.path(), None, &log).unwrap();
        assert_eq!(fs::read_to_string(&page).unwrap(), original);
        assert!(!asar::is_unpacked_patched(root.path()));
        assert_eq!(script.exists(), preexisting);
        if preexisting {
            assert_eq!(fs::read_to_string(&script).unwrap(), "keep");
        }
    }
}

#[test]
fn unclosed_markers_are_rejected() {
    assert!(asar::patched_html(asar::START.into()).is_err());
    assert_eq!(
        asar::patched_html("text".into()).unwrap(),
        format!("text{}{}{}", asar::START, asar::SCRIPT, asar::END)
    );
}

// ───────────────────────────── GP-Next & ZIP payloads ─────────────────────────────

fn zip_of(entries: &[(&str, &[u8])], method: CompressionMethod) -> Vec<u8> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes) in entries {
        writer
            .start_file(
                *name,
                SimpleFileOptions::default().compression_method(method),
            )
            .unwrap();
        writer.write_all(bytes).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

fn pack(name: &str, json: &[u8]) -> Vec<u8> {
    zip_of(
        &[(name, json), ("readme.txt", b"hi")],
        CompressionMethod::Deflated,
    )
}

fn read_entry(zip: &[u8], name: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    ZipArchive::new(Cursor::new(zip))
        .unwrap()
        .by_name(name)
        .unwrap()
        .read_to_end(&mut bytes)
        .unwrap();
    bytes
}

proptest! {
    #![proptest_config(cfg())]
    #[test]
    fn zip_manifest_paths_are_validated(
        prefix in prop_oneof![
            select(vec!["", "a/", "pack/"]).prop_map(|p| (p.to_string(), true)),
            "[a-z]{1,5}/".prop_map(|p| (p, true)),
            select(vec!["../", "/", "a\\", "a//", "a:", "./", "a/b/", "a/../", "C:/", "..\\", "a/./", "//"]).prop_map(|p| (p.to_string(), false)),
            "[a-z]{1,5}/[a-z]{1,5}/".prop_map(|p| (p, false)),
        ],
        version in "[0-9][0-9a-z.]{0,6}",
    ) {
        let (prefix, ok) = prefix;
        let bytes = pack(&format!("{prefix}pack.json"), format!(r#"{{"version":"{version}"}}"#).as_bytes());
        let result = payload::validate(bytes);
        prop_assert_eq!(result.is_ok(), ok, "{}: {:?}", prefix, result.as_ref().err());
        if let Ok(valid) = result {
            prop_assert_eq!(valid.version.as_deref(), Some(version.as_str()));
        }
    }

    #[test]
    fn built_pack_round_trips_and_ignores_stale_tmp(js in "[ -~\\n]{0,200}", version in prop::option::of("[0-9][0-9a-z.\\-]{0,8}")) {
        let root = tempdir().unwrap();
        let dir = root.path();
        fs::create_dir_all(dir.join("packs")).unwrap();
        for stale in ["packs/cherry-mod.zip.tmp", "packs/cherry-mod.zip.cherry.tmp"] {
            fs::write(dir.join(stale), b"stale").unwrap();
        }
        fs::write(dir.join("packs/other.zip"), b"keep").unwrap();
        prop_assert!(!gpnext::is_pack_installed(dir));
        gpnext::install_pack(dir, js.as_bytes(), false, version.as_deref(), &log).unwrap();
        prop_assert!(gpnext::is_pack_installed(dir));
        let bytes = fs::read(dir.join(gpnext::PACK)).unwrap();
        prop_assert_eq!(read_entry(&bytes, "scripts/main.js"), js.as_bytes());
        let manifest: Value = serde_json::from_slice(&read_entry(&bytes, "pack.json")).unwrap();
        prop_assert_eq!(manifest["version"].as_str(), Some(version.as_deref().unwrap_or("1.1.0")));
        prop_assert_eq!((&manifest["apiVersion"], &manifest["packFormatVersion"]), (&json!(2), &json!(1)));
        prop_assert_eq!(manifest["js"]["entry"].as_str(), Some("scripts/main.js"));
        // The installed pack passes the same validation a user-supplied ZIP gets.
        let validated = payload::validate(bytes).unwrap();
        prop_assert_eq!(validated.version.as_deref(), Some(version.as_deref().unwrap_or("1.1.0")));
        gpnext::uninstall_pack(dir, &log).unwrap();
        prop_assert!(!gpnext::is_pack_installed(dir));
        prop_assert_eq!(fs::read(dir.join("packs/other.zip")).unwrap(), b"keep");
        gpnext::uninstall_pack(dir, &log).unwrap();
    }
}

#[test]
fn zip_with_missing_duplicate_or_invalid_manifest_is_rejected() {
    let method = CompressionMethod::Stored;
    assert!(
        payload::validate(zip_of(&[("scripts/main.js", b"x")], method)).is_err(),
        "missing pack.json"
    );
    assert!(
        payload::validate(zip_of(
            &[("pack.json", b"{}"), ("dir/pack.json", b"{}")],
            method
        ))
        .is_err(),
        "duplicate"
    );
    for json in [&b"{"[..], b"[]", b"\"x\"", b"null", b""] {
        assert!(
            payload::validate(zip_of(&[("pack.json", json)], method)).is_err(),
            "{json:?}"
        );
    }
    assert!(payload::validate(b"PK\x03\x04broken".to_vec()).is_err());
}

#[test]
fn install_pack_validates_before_replacing_a_supplied_zip() {
    let root = tempdir().unwrap();
    let valid = gpnext::build_pack(b"foo()", None).unwrap();
    gpnext::install_pack(root.path(), &valid, true, None, &log).unwrap();
    let nested = zip_of(&[("nested/pack.json", b"{}")], CompressionMethod::Stored);
    for bytes in [b"invalid".as_slice(), &nested] {
        assert!(gpnext::install_pack(root.path(), bytes, true, None, &log).is_err());
        assert_eq!(fs::read(root.path().join(gpnext::PACK)).unwrap(), valid);
    }
}

#[test]
fn zip_bombs_are_rejected_before_anything_inflates_in_memory() {
    let dir = tempdir().unwrap();
    let write = |name: &str, bytes: &[u8]| {
        let path = dir.path().join(name);
        fs::write(&path, bytes).unwrap();
        AppConfig {
            local_payload_path: Some(path.to_string_lossy().into_owned()),
            ..Default::default()
        }
    };
    let big = vec![0u8; 33 * 1024 * 1024];
    let bomb = zip_of(
        &[("p/pack.json", b"{}"), ("p/big.bin", &big)],
        CompressionMethod::Deflated,
    );
    assert!(
        bomb.len() < 200 * 1024,
        "a real bomb: {} bytes compressed",
        bomb.len()
    );
    assert!(
        payload::validate(bomb.clone()).is_err(),
        "declared size cap at validation"
    );
    assert!(payload::strip_pack_folder(&bomb)
        .unwrap_err()
        .contains("32 MiB"));
    assert!(payload::read_active_payload(dir.path(), &write("bomb.zip", &bomb), None).is_err());
    let fine = zip_of(
        &[
            ("p/pack.json", b"{}"),
            ("p/data.bin", &big[..4 * 1024 * 1024]),
        ],
        CompressionMethod::Deflated,
    );
    let active = payload::read_active_payload(dir.path(), &write("fine.zip", &fine), None).unwrap();
    assert!(read_entry(&active.bytes, "pack.json") == b"{}");
    assert_eq!(read_entry(&active.bytes, "data.bin").len(), 4 * 1024 * 1024);
}

// ───────────────────────────── payload validation ─────────────────────────────

fn markup_prefix() -> impl Strategy<Value = String> {
    vec(
        prop_oneof![
            Just("\u{feff}".to_string()),
            "[ \\t\\r\\n]{1,4}",
            "<!--[ -~&&[^>]]{0,12}-->"
        ],
        0..40,
    )
    .prop_map(|parts| parts.concat())
}

proptest! {
    #![proptest_config(cfg())]
    #[test]
    fn markup_behind_bom_whitespace_and_comments_is_rejected(
        prefix in markup_prefix(),
        tag in select(vec!["<!doctype html>", "<!DOCTYPE html>", "<html>", "<HTML lang=en>", "<head>", "<body>", "<?xml version=\"1.0\"?>", "<svg xmlns=\"x\">", "<h1>", "<div id=a>", "<META charset=utf-8>", "<script>x</script>"]),
        tail in "[ -~]{0,40}",
    ) {
        let bytes = format!("{prefix}{tag}{tail}").into_bytes();
        prop_assert_eq!(payload::validate(bytes).unwrap_err(), payload::HTML_ERROR);
    }

    #[test]
    fn scripts_with_a_version_constant_are_accepted_and_versioned(
        version in "[0-9][0-9a-z.\\-]{0,10}", quote in select(vec!['\'', '"']),
        spaces in "[ \\t]{0,3}", head in select(vec!["", "const a = 1;\n", "\u{feff}// hi\n", "/* c */ "]), keyword in select(vec!["const", "let", "var"]),
    ) {
        let script = format!("{head}{keyword} CHERRY_VERSION{spaces}={spaces}{quote}{version}{quote};\nfoo();");
        let payload = payload::validate(script.clone().into_bytes()).unwrap();
        prop_assert_eq!(payload.version.as_deref(), Some(version.as_str()));
        prop_assert_eq!(payload.text.as_deref(), Some(script.as_str()));
        prop_assert!(!payload.is_zip);
    }

    #[test]
    fn cherry_comment_header_versions(version in "[0-9][0-9a-z.]{0,8}", gap in "[ \\t]{1,3}", bom in select(vec!["", "\u{feff}", "\n  "])) {
        let payload = payload::validate(format!("{bom}//{gap}Cherry {version} build\nrun();").into_bytes()).unwrap();
        prop_assert_eq!(payload.version.as_deref(), Some(version.as_str()));
        prop_assert_eq!(payload::validate(format!("{bom}//Cherryx {version}\nrun();").into_bytes()).unwrap().version, None);
    }

    #[test]
    fn arbitrary_bytes_never_panic_and_accepted_scripts_are_non_empty_text(bytes in vec(any::<u8>(), 0..300)) {
        if let Ok(payload) = payload::validate(bytes.clone()) {
            prop_assert_eq!(&payload.bytes, &bytes);
            if let Some(text) = &payload.text {
                prop_assert!(!text.trim_start_matches('\u{feff}').trim().is_empty(), "empty script accepted");
                prop_assert!(!text.contains('\0'));
            }
        }
    }
}

#[test]
fn empty_binary_and_huge_comment_inputs() {
    for bytes in [
        b"".as_slice(),
        b"  \n",
        b"\xff",
        b"\x00",
        b"PK\x03\x04broken",
        "\u{feff}".as_bytes(),
        b"ok\x00ok",
    ] {
        assert!(payload::validate(bytes.to_vec()).is_err(), "{bytes:?}");
    }
    let start = Instant::now();
    let comments = "<!-- c -->\n".repeat(50_000);
    assert_eq!(
        payload::validate(format!("{comments}<html>").into_bytes()).unwrap_err(),
        payload::HTML_ERROR
    );
    assert!(payload::validate(format!("{comments}run();").into_bytes()).is_ok());
    assert!(
        start.elapsed() < Duration::from_secs(5),
        "comment stripping must stay linear"
    );
}

#[test]
fn bundled_cherry_script_validates() {
    let bundled = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/cherry.js");
    let info = payload::validate_local_payload(&bundled).unwrap();
    assert!(info.ready && !info.is_gpnext_zip);
    assert_eq!(info.version.as_deref(), Some("1.7.0"));
    let bytes = fs::read(&bundled).unwrap();
    assert_eq!(info.sha256_short.as_deref(), Some(&sha_hex(&bytes)[..12]));
    assert_eq!(info.size_bytes, Some(bytes.len() as u64));
    let data = tempdir().unwrap();
    let empty = tempdir().unwrap();
    assert_eq!(
        payload::resolve_bundled_fallback(data.path(), Some(empty.path())).as_deref(),
        Some(bundled.as_path())
    );
}

#[test]
fn config_round_trip_fallback_and_drop_in_scripts() {
    let temp = tempdir().unwrap();
    let dir = temp.path().join("data");
    assert_eq!(payload::load_config(&dir), AppConfig::default());
    let cfg = AppConfig {
        local_payload_path: Some("Cherry.js".into()),
        selected_target_path: Some("PvZ.app".into()),
        ..Default::default()
    };
    payload::save_config(&dir, &cfg).unwrap();
    assert_eq!(payload::load_config(&dir), cfg);
    assert!(leftovers(&dir).is_empty());
    fs::write(dir.join("config.json"), b"{").unwrap();
    assert_eq!(payload::load_config(&dir), AppConfig::default());
    assert!(
        serde_json::from_str::<AppConfig>(r#"{"payloadMode":"local"}"#)
            .unwrap()
            .auto_update
    );

    let resources = tempdir().unwrap();
    let nested = resources.path().join("resources/cherry.js");
    fs::create_dir(nested.parent().unwrap()).unwrap();
    fs::write(
        resources.path().join("cherry.js"),
        "const CHERRY_VERSION = '2';",
    )
    .unwrap();
    fs::write(&nested, "const CHERRY_VERSION = '3';").unwrap();
    let info =
        payload::get_payload_info(temp.path(), &AppConfig::default(), Some(resources.path()));
    assert_eq!(
        (
            info.ready,
            info.version.as_deref(),
            info.local_path.as_deref()
        ),
        (true, Some("3"), nested.to_str())
    );
    let active =
        payload::read_active_payload(temp.path(), &AppConfig::default(), Some(resources.path()))
            .unwrap();
    assert_eq!(active.bytes, b"const CHERRY_VERSION = '3';");
    assert!(
        !payload::get_payload_info(
            &dir,
            &AppConfig {
                payload_mode: "remote".into(),
                ..Default::default()
            },
            None
        )
        .ready
    );
}

#[test]
fn stale_local_payload_upgrades_to_newer_shipped_bundle() {
    let data = tempdir().unwrap();
    let resources = tempdir().unwrap();
    let shipped_path = resources.path().join("resources/cherry.js");
    let shipped = "const CHERRY_VERSION = '1.4.0';";
    let custom = "const CHERRY_VERSION = '2.0.0';";
    fs::create_dir(shipped_path.parent().unwrap()).unwrap();
    fs::write(&shipped_path, shipped).unwrap();

    for (file, script, keep_saved) in [
        ("legacy.js", Some("const CHERRY_VERSION = '1.0.1b';"), false),
        ("unversioned.js", Some("console.log('old');"), false),
        ("custom.js", Some(custom), true),
        ("missing.js", None, false),
    ] {
        let saved_path = data.path().join(file);
        if let Some(script) = script {
            fs::write(&saved_path, script).unwrap();
        }
        let cfg = AppConfig {
            local_payload_path: Some(saved_path.to_str().unwrap().into()),
            ..Default::default()
        };
        let (path, version, script) = if keep_saved {
            (&saved_path, "2.0.0", custom)
        } else {
            (&shipped_path, "1.4.0", shipped)
        };
        let info = payload::get_payload_info(data.path(), &cfg, Some(resources.path()));
        assert!(info.ready, "{file}: {:?}", info.error);
        assert_eq!(info.local_path.as_deref(), path.to_str(), "{file}");
        assert_eq!(info.version.as_deref(), Some(version), "{file}");
        let active =
            payload::read_active_payload(data.path(), &cfg, Some(resources.path())).unwrap();
        assert_eq!(active.version.as_deref(), Some(version), "{file}");
        assert_eq!(active.bytes, script.as_bytes(), "{file}");
    }
}

async fn serve(status: &str, body: &str, expect_etag: Option<bool>) -> String {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/cherry.js", listener.local_addr().unwrap());
    let reply = format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\nETag: \"test\"\r\nConnection: close\r\n\r\n{body}", body.len());
    tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut request = Vec::new();
        while !request.ends_with(b"\r\n\r\n") {
            request.push(stream.read_u8().await.unwrap());
        }
        let request = String::from_utf8(request).unwrap().to_ascii_lowercase();
        assert!(
            request.contains("user-agent: cherry-loader/0.1"),
            "shared client user agent"
        );
        if let Some(expected) = expect_etag {
            assert_eq!(request.contains("if-none-match: \"test\""), expected);
        }
        stream.write_all(reply.as_bytes()).await.unwrap();
    });
    url
}

#[tokio::test]
async fn remote_fetch_validates_before_replacing_the_cache() {
    let temp = tempdir().unwrap();
    let (dir, mut cfg) = (temp.path(), AppConfig::default());
    for invalid in [
        "file:///tmp/foo",
        "ftp://example.com",
        "https:example.com",
        "invalid",
    ] {
        assert!(payload::fetch_remote_payload(dir, &mut cfg, Some(invalid))
            .await
            .is_err());
    }
    let script = "const CHERRY_VERSION = '5';";
    let url = serve("200 OK", script, None).await;
    let info = payload::fetch_remote_payload(dir, &mut cfg, Some(&url))
        .await
        .unwrap();
    assert!(
        info.ready
            && info
                .updated_at
                .as_deref()
                .is_some_and(|t| t.len() == 20 && t.ends_with('Z'))
    );
    assert_eq!(
        (info.version.as_deref(), &cfg.remote_payload_url),
        (Some("5"), &url)
    );
    assert_eq!(payload::load_config(dir), cfg);
    assert_eq!(payload::get_payload_info(dir, &cfg, None), info);
    assert!(leftovers(dir).is_empty());
    for (status, body) in [("404 Not Found", "missing"), ("200 OK", "<html>bad")] {
        let url = serve(status, body, None).await;
        assert!(payload::fetch_remote_payload(dir, &mut cfg, Some(&url))
            .await
            .is_err());
        assert_eq!(
            payload::read_active_payload(dir, &cfg, None).unwrap().bytes,
            script.as_bytes()
        );
    }
    cfg.remote_payload_url.push_str("?other");
    assert!(!payload::get_payload_info(dir, &cfg, None).ready);
}

// ───────────────────────────── updater ─────────────────────────────

fn semver_strategy() -> impl Strategy<Value = String> {
    let ident = prop_oneof!["0|[1-9][0-9]{0,3}", "[a-zA-Z-][a-zA-Z0-9-]{0,4}"];
    (
        select(vec!["", "v", "V"]),
        (0..4u64, 0..4u64, 0..4u64),
        prop::option::of(vec(ident, 1..4)),
        prop::option::of("[0-9A-Za-z-]{1,5}"),
    )
        .prop_map(|(v, (a, b, c), pre, build)| {
            let pre = pre
                .map(|ids| format!("-{}", ids.join(".")))
                .unwrap_or_default();
            let build = build.map(|b| format!("+{b}")).unwrap_or_default();
            format!("{v}{a}.{b}.{c}{pre}{build}")
        })
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 1024, ..cfg() })]
    #[test]
    fn semver_is_a_strict_partial_order(a in semver_strategy(), b in semver_strategy(), c in semver_strategy()) {
        let newer = updater::is_newer_semver;
        prop_assert!(!newer(&a, &a), "irreflexive");
        prop_assert!(!(newer(&a, &b) && newer(&b, &a)), "asymmetric");
        for (x, y, z) in [(&a, &b, &c), (&a, &c, &b), (&b, &a, &c), (&b, &c, &a), (&c, &a, &b), (&c, &b, &a)] {
            prop_assert!(!(newer(x, y) && newer(y, z)) || newer(x, z), "transitive {x} < {y} < {z}");
        }
        if !newer(&a, &b) && !newer(&b, &a) {
            prop_assert_eq!(newer(&c, &a), newer(&c, &b), "incomparable versions are interchangeable");
            prop_assert_eq!(newer(&a, &c), newer(&b, &c));
        }
    }

    #[test]
    fn prerelease_precedes_its_release_and_build_metadata_is_ignored(
        (a, b, c) in (0..30u64, 0..30u64, 0..30u64), pre in vec("0|[1-9][0-9]{0,3}|[a-zA-Z-][a-zA-Z0-9-]{0,4}", 1..4),
        build in "[0-9A-Za-z-]{1,6}", other in semver_strategy(),
    ) {
        let (release, prerelease) = (format!("{a}.{b}.{c}"), format!("{a}.{b}.{c}-{}", pre.join(".")));
        prop_assert!(updater::is_newer_semver(&prerelease, &release));
        prop_assert!(!updater::is_newer_semver(&release, &prerelease));
        for (x, y) in [(&release, &prerelease), (&prerelease, &release), (&release, &other), (&other, &prerelease)] {
            prop_assert_eq!(updater::is_newer_semver(x, y), updater::is_newer_semver(&format!("{x}+{build}"), &format!("{y}+{build}x")));
        }
    }
}

#[test]
fn semver_spec_example_chain_and_invalid_inputs() {
    let chain = [
        "1.0.0-alpha",
        "1.0.0-alpha.1",
        "1.0.0-alpha.beta",
        "1.0.0-beta",
        "1.0.0-beta.2",
        "1.0.0-beta.11",
        "1.0.0-rc.1",
        "1.0.0",
        "v1.0.1",
    ];
    for (i, low) in chain.iter().enumerate() {
        for high in &chain[i + 1..] {
            assert!(updater::is_newer_semver(low, high), "{low} < {high}");
            assert!(!updater::is_newer_semver(high, low), "{high} !< {low}");
        }
    }
    assert!(updater::is_newer_semver("0.1.0-rc.1", "0.1.0"));
    assert!(!updater::is_newer_semver("0.1.0", "0.1.0-rc.1"));
    assert!(
        updater::is_newer_semver("1.0.0-9", "1.0.0-10")
            && updater::is_newer_semver("1.0.0-99", "1.0.0-a")
    );
    assert!(
        !updater::is_newer_semver("0.1.0", "0.1.0+x")
            && updater::is_newer_semver("0.1.0", "v0.1.1+meta")
    );
    for invalid in [
        "",
        "1.2",
        "1.2.x",
        "1.2.3.4",
        "1.2.3-",
        "1.2.3-a..b",
        "1.2.3-a_b",
        "-1.2.3",
        "1..3",
        "x",
    ] {
        assert!(
            !updater::is_newer_semver("0.1.0", invalid)
                && !updater::is_newer_semver(invalid, "9.9.9"),
            "{invalid}"
        );
    }
}

fn assets(names: &[String]) -> Vec<updater::ReleaseAsset> {
    names
        .iter()
        .map(|n| updater::ReleaseAsset {
            name: n.clone(),
            browser_download_url: format!("https://x/{n}"),
        })
        .collect()
}

proptest! {
    #![proptest_config(cfg())]
    #[test]
    fn asset_precedence_is_cherry_js_then_cherry_zip_then_js_then_zip(
        names in vec(("[a-zA-Z]{0,4}", select(vec!["cherry", "Cherry", ""]), "[a-z]{0,3}", select(vec![".js", ".zip", ".JS", ".dmg", ".txt", ""])), 0..8),
    ) {
        let names: Vec<String> = names.into_iter().map(|(a, c, b, ext)| format!("{a}{c}{b}{ext}")).collect();
        let rank = |n: &str| {
            let n = n.to_ascii_lowercase();
            match (n.contains("cherry"), n.ends_with(".js"), n.ends_with(".zip")) {
                (true, true, _) => Some(3), (true, _, true) => Some(2), (_, true, _) => Some(1), (_, _, true) => Some(0), _ => None,
            }
        };
        let release = assets(&names);
        let picked = updater::pick_mod_asset(&release);
        let best = names.iter().filter_map(|n| rank(n)).max();
        prop_assert_eq!(picked.is_some(), best.is_some());
        if let Some(url) = picked {
            prop_assert_eq!(rank(url.trim_start_matches("https://x/")), best);
        }
    }

    #[test]
    fn https_guard_accepts_only_clean_https_urls(
        host in "[a-z]{1,8}(\\.[a-z]{2,3})?", path in "(/[a-zA-Z0-9_.~-]{0,6}){0,3}", query in prop::option::of("[a-z0-9=&]{0,8}"),
        scheme in select(vec!["http", "ftp", "file", "javascript", "data", "mailto", "ssh", "custom"]),
        junk in select(vec!['\0', '\u{1}', '\t', '\n', '\r', '\u{7f}', '\u{1b}']), at in 0..30usize,
    ) {
        let q = query.map(|q| format!("?{q}")).unwrap_or_default();
        let good = format!("https://{host}{path}{q}");
        let parsed = validate_https_url(&good).unwrap();
        prop_assert_eq!((parsed.scheme(), parsed.host_str().is_some()), ("https", true));
        prop_assert!(validate_https_url(&good.to_ascii_uppercase().replacen("HTTPS", "HtTpS", 1)).is_ok());
        prop_assert!(validate_https_url(&format!("{scheme}://{host}{path}")).is_err(), "other scheme");
        prop_assert!(validate_https_url(&format!("{scheme}:{host}")).is_err(), "no slashes");
        let mut dirty = good.clone();
        dirty.insert(at.min(dirty.len()), junk);
        prop_assert!(validate_https_url(&dirty).is_err(), "{dirty:?}");
        for bad in [format!(" {good}"), format!("{good} \n"), format!("https:{host}"), format!("https:/{host}"), "https://".into(), format!("https://{host}\u{0}"), host.clone()] {
            prop_assert!(validate_https_url(&bad).is_err(), "{bad:?}");
        }
    }
}

#[tokio::test]
async fn update_check_detects_changes_reuses_etags_per_url_and_honours_the_resource_dir() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let temp = tempdir().unwrap();
    let dir = temp.path();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/cherry.js", listener.local_addr().unwrap());
    let (script, updated) = (
        "const CHERRY_VERSION = '100.0.0';",
        "const CHERRY_VERSION = '200.0.0';",
    );
    let server = tokio::spawn(async move {
        for (expected_etag, status, body) in [
            (false, "200 OK", script),
            (false, "200 OK", script),
            (true, "304 Not Modified", ""),
            (false, "200 OK", script),
            (true, "200 OK", updated),
            (true, "404 Not Found", ""),
        ] {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut headers = Vec::new();
            while !headers.ends_with(b"\r\n\r\n") {
                headers.push(stream.read_u8().await.unwrap());
            }
            let headers = String::from_utf8(headers).unwrap().to_ascii_lowercase();
            assert_eq!(headers.contains("if-none-match: \"test\""), expected_etag);
            let reply = format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\nETag: \"test\"\r\nConnection: close\r\n\r\n{body}", body.len());
            stream.write_all(reply.as_bytes()).await.unwrap();
        }
    });
    let client = util::http_client().unwrap();
    let mut cfg = AppConfig::default();
    let mut status = updater::new_status("0.1.0");
    assert_eq!(status.checked_at.len(), 20);
    updater::check_mod(client, dir, &cfg, None, &url, &mut status)
        .await
        .unwrap();
    assert!(status.mod_update_available);
    let info = updater::apply_mod_update(dir, &mut cfg, Some(&url), &|_, _| {})
        .await
        .unwrap();
    assert_eq!(
        (&cfg.remote_payload_url, &status.mod_remote_sha256),
        (&url, &info.sha256_short)
    );
    updater::check_mod(client, dir, &cfg, None, &url, &mut status)
        .await
        .unwrap();
    assert!(!status.mod_update_available);
    assert_eq!(status.mod_remote_version.as_deref(), Some("100.0.0"));
    updater::check_mod(
        client,
        dir,
        &cfg,
        None,
        &format!("{url}?other"),
        &mut status,
    )
    .await
    .unwrap();
    assert!(!status.mod_update_available);
    updater::check_mod(client, dir, &cfg, None, &url, &mut status)
        .await
        .unwrap();
    assert!(status.mod_update_available);
    assert_eq!(status.mod_remote_version.as_deref(), Some("200.0.0"));
    let mut status = updater::new_status("0.1.0");
    updater::check_mod(client, dir, &cfg, None, &url, &mut status)
        .await
        .unwrap();
    assert_eq!(status.message, updater::NO_MOD_RELEASE);
    server.await.unwrap();
}

#[tokio::test]
async fn bundled_payload_is_found_through_resource_dir_without_mutating_config() {
    let (data, resources) = (tempdir().unwrap(), tempdir().unwrap());
    let current = "const CHERRY_VERSION = '7';";
    fs::write(resources.path().join("cherry.js"), current).unwrap();
    let cfg = AppConfig::default();
    assert!(cfg.local_payload_path.is_none() && cfg.payload_mode == "local");
    let client = util::http_client().unwrap();
    for (remote, available) in [
        (current, false),
        ("const CHERRY_VERSION = '8';", true),
        ("const CHERRY_VERSION = '7'; hotfix();", true),
        ("const CHERRY_VERSION = '6';", false),
    ] {
        let url = serve("200 OK", remote, None).await;
        let mut status = updater::new_status("0.1.0");
        updater::check_mod(
            client,
            data.path(),
            &cfg,
            Some(resources.path()),
            &url,
            &mut status,
        )
        .await
        .unwrap();
        assert_eq!(status.mod_update_available, available);
    }
    assert_eq!(cfg, AppConfig::default());
    // Without a resource dir the checked-in fallback script is still found, never the empty data dir.
    assert!(payload::active_payload(data.path(), &cfg, None).is_some());
    assert!(payload::active_payload(data.path(), &cfg, Some(resources.path())).is_some());
}

// ───────────────────────────── Mach-O & icns ─────────────────────────────

const CS_RUNTIME: u32 = 0x1_0000;

fn word(out: &mut Vec<u8>, value: u32, be: bool) {
    out.extend(if be {
        value.to_be_bytes()
    } else {
        value.to_le_bytes()
    });
}

fn superblob(flags: u32) -> Vec<u8> {
    let directory: Vec<u8> = [0xfade_0c02u32, 44, 0x2_0400, flags, 0, 0, 0, 0, 0, 0, 0]
        .iter()
        .flat_map(|w| w.to_be_bytes())
        .collect();
    let requirements: Vec<u8> = [0xfade_0c01u32, 12, 0]
        .iter()
        .flat_map(|w| w.to_be_bytes())
        .collect();
    let total = 28 + requirements.len() + directory.len();
    let mut blob: Vec<u8> = [
        0xfade_0cc0u32,
        total as u32,
        2,
        2,
        28,
        0,
        28 + requirements.len() as u32,
    ]
    .iter()
    .flat_map(|w| w.to_be_bytes())
    .collect();
    blob.extend(requirements);
    blob.extend(directory);
    blob
}

#[derive(Debug, Clone)]
struct Thin {
    wide: bool,
    be: bool,
    flags: u32,
    signed: bool,
    extra: usize,
}

fn thin(t: &Thin) -> Vec<u8> {
    let header = if t.wide { 32 } else { 28 };
    let commands = t.extra * 24 + if t.signed { 16 } else { 0 };
    let data_off = (header + commands).next_multiple_of(16);
    let signature = superblob(t.flags);
    let mut out = match (t.wide, t.be) {
        (false, true) => vec![0xfe, 0xed, 0xfa, 0xce],
        (true, true) => vec![0xfe, 0xed, 0xfa, 0xcf],
        (false, false) => vec![0xce, 0xfa, 0xed, 0xfe],
        (true, false) => vec![0xcf, 0xfa, 0xed, 0xfe],
    };
    let cpu = if t.wide { 0x0100_000c } else { 12 };
    for value in [
        cpu,
        0,
        2,
        (t.extra + usize::from(t.signed)) as u32,
        commands as u32,
        0,
    ] {
        word(&mut out, value, t.be);
    }
    if t.wide {
        word(&mut out, 0, t.be);
    }
    for _ in 0..t.extra {
        for value in [0x1b, 24] {
            word(&mut out, value, t.be);
        }
        out.extend([7u8; 16]);
    }
    if t.signed {
        for value in [0x1d, 16, data_off as u32, signature.len() as u32] {
            word(&mut out, value, t.be);
        }
    }
    out.resize(data_off, 0);
    out.extend(signature);
    out
}

fn fat(slices: &[(u32, Vec<u8>)], wide: bool, be: bool) -> Vec<u8> {
    let entry = if wide { 32 } else { 20 };
    let mut offset = (8 + entry * slices.len()).next_multiple_of(16);
    let mut out = match (wide, be) {
        (false, true) => vec![0xca, 0xfe, 0xba, 0xbe],
        (true, true) => vec![0xca, 0xfe, 0xba, 0xbf],
        (false, false) => vec![0xbe, 0xba, 0xfe, 0xca],
        (true, false) => vec![0xbf, 0xba, 0xfe, 0xca],
    };
    word(&mut out, slices.len() as u32, be);
    let mut placed = Vec::new();
    for (cpu, slice) in slices {
        word(&mut out, *cpu, be);
        word(&mut out, 0, be);
        let (off, len) = (offset as u64, slice.len() as u64);
        for value in [off, len] {
            if wide {
                let (high, low) = ((value >> 32) as u32, value as u32);
                for w in if be { [high, low] } else { [low, high] } {
                    word(&mut out, w, be)
                }
            } else {
                word(&mut out, value as u32, be);
            }
        }
        word(&mut out, 4, be);
        if wide {
            word(&mut out, 0, be);
        }
        placed.push((offset, slice));
        offset = (offset + slice.len()).next_multiple_of(16);
    }
    for (at, slice) in placed {
        out.resize(at, 0);
        out.extend(slice);
    }
    out
}

fn thin_strategy() -> impl Strategy<Value = Thin> {
    (
        any::<bool>(),
        any::<bool>(),
        any::<u32>(),
        any::<bool>(),
        0..5usize,
    )
        .prop_map(|(wide, be, flags, signed, extra)| Thin {
            wide,
            be,
            flags,
            signed,
            extra,
        })
}

const ARM64: u32 = 0x0100_000c;
const X86_64: u32 = 0x0100_0007;

proptest! {
    #![proptest_config(cfg())]
    #[test]
    fn thin_macho_reports_exactly_cs_runtime(t in thin_strategy()) {
        let expected = Some(t.signed && t.flags & CS_RUNTIME != 0);
        prop_assert_eq!(detect::macho_hardened_runtime(&thin(&t)), expected);
    }

    #[test]
    fn fat_macho_reports_exactly_cs_runtime(
        wide in any::<bool>(), be in any::<bool>(), flags in any::<u32>(), count in 1..4usize, t in thin_strategy(),
    ) {
        let cpus = [ARM64, X86_64, 0x12];
        let slices: Vec<_> = (0..count).map(|i| (cpus[i], thin(&Thin { flags, signed: true, ..t.clone() }))).collect();
        prop_assert_eq!(detect::macho_hardened_runtime(&fat(&slices, wide, be)), Some(flags & CS_RUNTIME != 0));
    }

    #[test]
    fn macho_parsers_never_panic_on_arbitrary_or_mutated_input(
        random in vec(any::<u8>(), 0..400), t in thin_strategy(), wide in any::<bool>(), be in any::<bool>(), as_fat in any::<bool>(),
        cut in 0.0..1.0f64, flips in vec((any::<prop::sample::Index>(), any::<u8>()), 0..8),
    ) {
        let _ = detect::macho_hardened_runtime(&random);
        let mut valid = thin(&Thin { signed: true, ..t });
        if as_fat { valid = fat(&[(ARM64, valid.clone()), (X86_64, valid)], wide, be); }
        prop_assert!(detect::macho_hardened_runtime(&valid).is_some());
        for len in [0, 1, 3, 4, 7, 8, 12, 28, 32, valid.len() / 2, (valid.len() as f64 * cut) as usize, valid.len() - 1] {
            let _ = detect::macho_hardened_runtime(&valid[..len.min(valid.len())]);
        }
        for (at, value) in flips { let i = at.index(valid.len()); valid[i] = value; }
        let _ = detect::macho_hardened_runtime(&valid);
        let file = tempdir().unwrap();
        fs::write(file.path().join("bin"), &valid).unwrap();
        prop_assert_eq!(detect::macho_hardened_runtime_file(&file.path().join("bin")), detect::macho_hardened_runtime(&valid));
    }
}

#[test]
fn macho_hostile_fields_do_not_overflow_or_allocate() {
    let mut huge_cmds = thin(&Thin {
        wide: true,
        be: false,
        flags: 0,
        signed: true,
        extra: 0,
    });
    huge_cmds[20..24].copy_from_slice(&u32::MAX.to_le_bytes()); // sizeofcmds
    let mut huge_sig = thin(&Thin {
        wide: true,
        be: false,
        flags: 0,
        signed: true,
        extra: 0,
    });
    huge_sig[40..48].copy_from_slice(&[0xff; 8]); // dataoff/datasize
    let max_fat = {
        let mut bytes = fat(
            &[(
                ARM64,
                thin(&Thin {
                    wide: true,
                    be: true,
                    flags: 0,
                    signed: true,
                    extra: 0,
                }),
            )],
            true,
            true,
        );
        bytes[16..24].copy_from_slice(&u64::MAX.to_be_bytes());
        bytes
    };
    let java_class = [0xca, 0xfe, 0xba, 0xbe, 0, 0, 0, 52, 0, 0];
    for (name, bytes) in [
        ("sizeofcmds", huge_cmds),
        ("signature", huge_sig),
        ("fat offset", max_fat),
        ("java", java_class.to_vec()),
    ] {
        assert_eq!(detect::macho_hardened_runtime(&bytes), None, "{name}");
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("bin"), &bytes).unwrap();
        assert_eq!(
            detect::macho_hardened_runtime_file(&dir.path().join("bin")),
            None,
            "{name} (file)"
        );
    }
}

#[test]
fn fat_macho_prefers_the_native_architecture_slice() {
    let slice = |flags| {
        thin(&Thin {
            wide: true,
            be: false,
            flags,
            signed: true,
            extra: 1,
        })
    };
    let (native, other) = if cfg!(target_arch = "aarch64") {
        (ARM64, X86_64)
    } else {
        (X86_64, ARM64)
    };
    for order in [
        [(other, slice(0)), (native, slice(CS_RUNTIME))],
        [(native, slice(CS_RUNTIME)), (other, slice(0))],
    ] {
        assert_eq!(
            detect::macho_hardened_runtime(&fat(&order, false, true)),
            Some(true)
        );
    }
    assert_eq!(
        detect::macho_hardened_runtime(&fat(
            &[(0x12, slice(CS_RUNTIME)), (0x13, slice(0))],
            true,
            false
        )),
        Some(true),
        "first slice when none is native"
    );
}

fn icns(chunks: &[([u8; 4], Vec<u8>)]) -> Vec<u8> {
    let body: usize = chunks.iter().map(|(_, b)| 8 + b.len()).sum();
    let mut out = b"icns".to_vec();
    out.extend((8 + body as u32).to_be_bytes());
    for (kind, bytes) in chunks {
        out.extend(kind);
        out.extend((8 + bytes.len() as u32).to_be_bytes());
        out.extend(bytes);
    }
    out
}

fn png(len: usize, seed: u8) -> Vec<u8> {
    [
        PNG,
        &(0..len)
            .map(|i| seed.wrapping_add(i as u8))
            .collect::<Vec<_>>(),
    ]
    .concat()
}

proptest! {
    #![proptest_config(cfg())]
    #[test]
    fn icns_returns_the_most_compact_preferred_png(
        chunks in vec((select(vec![*b"ic12", *b"icp6", *b"ic07", *b"ic11", *b"ic08", *b"ic09", *b"ic10", *b"icp4", *b"TOC "]), any::<bool>(), prop_oneof![9 => 0..200usize, 1 => Just(256 * 1024 - 7), 1 => Just(256 * 1024)], any::<u8>()), 0..9),
    ) {
        let chunks: Vec<_> = chunks.into_iter().map(|(kind, is_png, len, seed)| (kind, if is_png { png(len, seed) } else { vec![seed; len + 1] })).collect();
        let preferred = [*b"ic12", *b"icp6", *b"ic07", *b"ic11", *b"ic08"];
        let valid = |body: &Vec<u8>| body.starts_with(PNG) && body.len() <= 256 * 1024;
        let expected = preferred.iter().find_map(|p| chunks.iter().find(|(k, b)| k == p && valid(b)).map(|(_, b)| b.clone()));
        prop_assert_eq!(detect::extract_icns_png(&icns(&chunks)), expected);
    }

    #[test]
    fn icns_parser_never_panics(random in vec(any::<u8>(), 0..300), chunks in vec((select(vec![*b"ic12", *b"ic07"]), 0..60usize), 0..4), cut in 0.0..1.0f64, lie in any::<u32>(), flip in any::<(prop::sample::Index, u8)>()) {
        let _ = detect::extract_icns_png(&random);
        let mut forged = b"icns".to_vec();
        forged.extend(random.iter().take(300));
        let _ = detect::extract_icns_png(&forged);
        let chunks: Vec<_> = chunks.into_iter().map(|(k, n)| (k, png(n, 1))).collect();
        let mut valid = icns(&chunks);
        let _ = detect::extract_icns_png(&valid[..(valid.len() as f64 * cut) as usize]);
        valid[4..8].copy_from_slice(&lie.to_be_bytes());
        let _ = detect::extract_icns_png(&valid);
        let i = flip.0.index(valid.len());
        valid[i] = flip.1;
        let _ = detect::extract_icns_png(&valid);
    }
}

#[test]
fn icns_edge_cases() {
    let good = png(10, 1);
    assert_eq!(
        detect::extract_icns_png(&icns(&[(*b"ic12", good.clone())])),
        Some(good.clone())
    );
    assert_eq!(
        detect::extract_icns_png(&icns(&[(*b"ic08", png(5, 2)), (*b"ic12", good.clone())])),
        Some(good.clone()),
        "rank beats order"
    );
    assert_eq!(
        detect::extract_icns_png(&icns(&[(*b"ic12", vec![0; 20]), (*b"ic07", good.clone())])),
        Some(good.clone()),
        "non-PNG skipped"
    );
    assert_eq!(
        detect::extract_icns_png(&icns(&[(*b"ic12", png(256 * 1024, 0))])),
        None,
        "over 256 KiB"
    );
    assert_eq!(
        detect::extract_icns_png(&icns(&[(*b"ic09", good)])),
        None,
        "unpreferred type"
    );
    assert_eq!(detect::extract_icns_png(b""), None);
    assert_eq!(detect::extract_icns_png(b"icns"), None);
    assert_eq!(detect::extract_icns_png(b"PNG not icns"), None);
}

// ───────────────────────────── plist ─────────────────────────────

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn plist_xml(entries: &BTreeMap<String, String>, comments: bool, decoys: bool) -> String {
    let mut xml = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\">\n<dict>\n");
    for (i, (key, value)) in entries.iter().enumerate() {
        if comments {
            xml += &format!("<!-- <key>{key}</key><string>fake</string> -->\n");
        }
        let string = if value.is_empty() && i % 2 == 0 {
            "<string/>".to_string()
        } else {
            format!("<string>{}</string>", escape(value))
        };
        xml += &format!("\t<key>{}</key>\n\t{string}\n", escape(key));
        if decoys && i % 2 == 1 {
            xml += &format!("<key>Nested{i}</key><dict><key>{key}</key><string>decoy</string><key>x</key><array><string>y</string></array></dict>\n");
            xml += "<key>List</key><array><string>decoy</string></array>\n";
        }
    }
    xml + "<key>Count</key><integer>3</integer><key>Flag</key><true/><key>Empty</key><dict/><key>Real</key><real>1.5</real>\n</dict>\n</plist>\n"
}

proptest! {
    #![proptest_config(cfg())]
    #[test]
    fn plist_parser_round_trips_escapes_comments_and_ignores_nested_values(
        entries in prop::collection::btree_map("k[A-Za-z0-9]{0,8}", "[ -~]{0,20}", 0..8), comments in any::<bool>(), decoys in any::<bool>(),
    ) {
        let dir = tempdir().unwrap();
        let path = dir.path().join("Info.plist");
        fs::write(&path, plist_xml(&entries, comments, decoys)).unwrap();
        let parsed = detect::parse_plist_dict(&path).unwrap();
        let expected: HashMap<_, _> = entries.into_iter().collect();
        prop_assert_eq!(parsed, expected);
    }
}

#[test]
fn plist_edge_cases_and_binary_fallback() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("Info.plist");
    fs::write(
        &path,
        "<plist><dict><key>A</key><string>&lt;&amp;lt;&gt;&quot;&apos;</string></dict></plist>",
    )
    .unwrap();
    assert_eq!(
        detect::parse_plist_dict(&path).unwrap()["A"],
        "<&lt;>\"'",
        "&amp; is decoded last"
    );
    fs::write(&path, "<plist><dict><!-- unterminated").unwrap();
    assert!(detect::parse_plist_dict(&path).is_err());
    assert!(detect::parse_plist_dict(&dir.path().join("missing")).is_err());
    if cfg!(target_os = "macos") {
        let entries: BTreeMap<_, _> = [
            ("CFBundleExecutable".to_string(), "game & co".to_string()),
            ("CFBundleName".into(), "PvZ <2>".into()),
        ]
        .into();
        fs::write(&path, plist_xml(&entries, false, true)).unwrap();
        assert!(Command::new("plutil")
            .args(["-convert", "binary1"])
            .arg(&path)
            .status()
            .unwrap()
            .success());
        assert!(fs::read(&path).unwrap().starts_with(b"bplist00"));
        let parsed = detect::parse_plist_dict(&path).unwrap();
        assert_eq!(
            parsed
                .iter()
                .filter(|(k, _)| k.starts_with("CFBundle"))
                .count(),
            2
        );
        assert_eq!(parsed["CFBundleExecutable"], "game & co");
    }
}

// ───────────────────────────── target detection ─────────────────────────────

fn target(
    name: &str,
    kind: TargetKind,
    methods: &[InjectMethod],
    hardened: Option<bool>,
) -> GameTarget {
    GameTarget {
        id: format!("/x/{name}"),
        name: name.into(),
        path: format!("/x/{name}"),
        executable_path: format!("/x/{name}/bin"),
        kind,
        version: None,
        asar_path: None,
        unpacked_dir: None,
        gp_next_dir: None,
        installed: false,
        running: false,
        injected: false,
        install_detail: None,
        hardened_runtime: hardened,
        icon_data_url: None,
        supported_methods: methods.to_vec(),
    }
}

// ───────────────────────── running-process detection ─────────────────────────

#[test]
fn find_running_pids_ignores_cherry_itself_and_missing_executables() {
    let me = std::process::id();
    let own = std::env::current_exe().unwrap();
    assert!(!detect::find_running_pids(&own).contains(&me));
    assert!(detect::find_running_pids(Path::new("/nonexistent/cherry-test/game")).is_empty());
    assert!(!detect::is_target_running(Path::new("")));
}

#[cfg(unix)]
#[test]
fn find_running_pids_sees_an_isolated_sleep_copy_and_stop_closes_it() {
    let dir = tempdir().unwrap();
    let exe = dir.path().join("fake-game");
    fs::copy("/bin/sleep", &exe).unwrap();
    let mut command = Command::new(&exe);
    command.arg("60");
    util::spawn_detached(&mut command, &exe).unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    while !detect::is_target_running(&exe) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    let pids = detect::find_running_pids(&exe);
    assert!(!pids.is_empty() && !pids.contains(&std::process::id()));
    assert!(detect::stop_target_processes(&exe).unwrap() >= 1);
    assert!(detect::find_running_pids(&exe).is_empty());
    assert_eq!(detect::stop_target_processes(&exe), Ok(0));
}

#[test]
fn ensure_target_running_refuses_to_launch_on_its_own() {
    let t = target("Fake Game", TargetKind::TauriVanilla, &[], None);
    let missing = Path::new("/nonexistent/cherry-test/game");
    assert_eq!(
        cherry_loader_lib::ensure_target_running(&t, missing),
        Err("Launch Fake Game first, then click Inject.".to_string())
    );
}

#[cfg(unix)]
#[test]
fn ensure_target_running_closes_a_running_copy_and_reports_its_pids() {
    let dir = tempdir().unwrap();
    let exe = dir.path().join("fake-game");
    fs::copy("/bin/sleep", &exe).unwrap();
    let mut command = Command::new(&exe);
    command.arg("60");
    util::spawn_detached(&mut command, &exe).unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    while !detect::is_target_running(&exe) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    let t = target("Fake Game", TargetKind::TauriVanilla, &[], None);
    let pids = cherry_loader_lib::ensure_target_running(&t, &exe).unwrap();
    assert!(!pids.is_empty());
    assert!(!detect::is_target_running(&exe));
}

#[cfg(unix)]
#[test]
fn injected_pid_is_reported_while_alive_and_cleared_when_the_game_exits() {
    let dir = tempdir().unwrap();
    let exe = dir.path().join("fake-game");
    fs::copy("/bin/sleep", &exe).unwrap();
    let mut command = Command::new(&exe);
    command.arg("60");
    let pid = util::spawn_detached(&mut command, &exe).unwrap();
    let wait_until = |done: &dyn Fn() -> bool| {
        let deadline = Instant::now() + Duration::from_secs(5);
        while !done() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    wait_until(&|| detect::is_target_running(&exe));
    let idle = TargetStatus {
        running: true,
        injected: false,
    };
    assert_eq!(detect::target_status(&exe), idle);
    detect::record_injected_pid(&exe, pid);
    let live = TargetStatus {
        running: true,
        injected: true,
    };
    assert_eq!(detect::target_status(&exe), live);
    detect::stop_target_processes(&exe).unwrap();
    wait_until(&|| !detect::is_target_running(&exe));
    let gone = TargetStatus {
        running: false,
        injected: false,
    };
    assert_eq!(detect::target_status(&exe), gone);
    assert!(
        !detect::is_target_injected(&exe, &[pid]),
        "stale entry was cleared"
    );
    assert_eq!(
        serde_json::to_value(live).unwrap(),
        json!({"running": true, "injected": true})
    );
}

#[test]
fn game_target_serializes_running_as_camel_case() {
    let mut t = target("Fake Game", TargetKind::TauriVanilla, &[], None);
    t.running = true;
    assert_eq!(serde_json::to_value(&t).unwrap()["running"], json!(true));
}

proptest! {
    #![proptest_config(cfg())]
    #[test]
    fn tauri_markers_are_found_across_chunk_boundaries_and_partial_reads(
        len in 1000..140_000usize, filler in vec(select(b"abcdef 01\0".to_vec()), 1..64),
        markers in vec((select(vec!["gp-next", "GP-Next", "tauri", "TAURI", "wry", "Wry"]), 0..4usize, 0..12usize), 0..3),
        sizes in vec(1..70_000usize, 1..6),
    ) {
        let mut data: Vec<u8> = filler.iter().cycle().take(len).copied().collect();
        for (marker, boundary, back) in &markers {
            let at = (boundary * 65_536).saturating_sub(*back);
            if at + marker.len() <= data.len() {
                data[at..at + marker.len()].copy_from_slice(marker.as_bytes());
            }
        }
        // Later markers may overwrite earlier ones, so derive the truth from the final bytes.
        let lower = data.to_ascii_lowercase();
        let has = |needle: &str| lower.windows(needle.len()).any(|w| w == needle.as_bytes());
        let (has_gp, has_tauri) = (has("gp-next"), has("tauri") || has("wry"));
        struct Dribble<'a>(&'a [u8], Vec<usize>, usize);
        impl Read for Dribble<'_> {
            fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
                let n = self.1[self.2 % self.1.len()].min(buf.len()).min(self.0.len());
                self.2 += 1;
                buf[..n].copy_from_slice(&self.0[..n]);
                self.0 = &self.0[n..];
                Ok(n)
            }
        }
        let kind = detect::scan_tauri_markers(Dribble(&data, sizes, 0)).unwrap();
        let expected = if has_gp { Some(TargetKind::TauriGpNext) } else if has_tauri { Some(TargetKind::TauriVanilla) } else { None };
        prop_assert_eq!(kind, expected);
        prop_assert_eq!(detect::scan_tauri_markers(Cursor::new(&data)).unwrap(), expected);
    }
}

#[test]
fn marker_scan_exits_on_gp_next_without_reading_further() {
    struct Booby(Vec<u8>, bool);
    impl Read for Booby {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            if self.1 {
                return Err(std::io::Error::other("read past the marker"));
            }
            self.1 = true;
            let n = self.0.len().min(buf.len());
            buf[..n].copy_from_slice(&self.0[..n]);
            Ok(n)
        }
    }
    assert_eq!(
        detect::scan_tauri_markers(Booby(b"..tauri..GP-NEXT".to_vec(), false)).unwrap(),
        Some(TargetKind::TauriGpNext)
    );
    assert!(
        detect::scan_tauri_markers(Booby(b"..tauri..".to_vec(), false)).is_err(),
        "no early exit without gp-next"
    );
}

proptest! {
    #![proptest_config(cfg())]
    #[test]
    fn kind_precedence_is_asar_then_unpacked_then_gpnext_then_vanilla(asar in any::<bool>(), unpacked in any::<bool>(), tauri in any::<bool>(), gp in any::<bool>()) {
        let dir = tempdir().unwrap();
        let game = dir.path().join("PvZ2 Game");
        fs::create_dir_all(game.join("resources")).unwrap();
        if asar { fs::write(game.join("resources/app.asar"), b"mock").unwrap(); }
        if unpacked { fs::create_dir_all(game.join("resources/app")).unwrap(); }
        fs::write(game.join("PvZ2.exe"), format!("--{}--{}--", if tauri { "TAURI" } else { "none" }, if gp { "gp-NEXT" } else { "none" })).unwrap();
        let result = detect::inspect_path(&game);
        let expected = match (asar, unpacked, gp, tauri) {
            (true, ..) => Some((TargetKind::ElectronAsar, vec![ElectronAsarPatch, ElectronCdp])),
            (false, true, ..) => Some((TargetKind::ElectronUnpacked, vec![ElectronUnpackedPatch, ElectronCdp])),
            (false, false, true, _) => Some((TargetKind::TauriGpNext, vec![GpNextPack])),
            (false, false, false, true) => Some((TargetKind::TauriVanilla, vec![])),
            _ => None,
        };
        match (result, expected) {
            (Ok(found), Some((kind, methods))) => {
                prop_assert_eq!(found.kind, kind);
                prop_assert_eq!(&found.supported_methods[..methods.len()], &methods[..]);
                prop_assert_eq!(found.id, detect::inspect_path(&game.join("PvZ2.exe")).unwrap().id);
            }
            (Err(_), None) => {}
            (other, expected) => prop_assert!(false, "{:?} vs {:?}", other.map(|t| t.kind), expected),
        }
    }

    // Windows does not allow a name that ends in a space.
    #[test]
    fn anything_named_cherry_is_rejected(flips in vec(any::<bool>(), 6), before in "[A-Za-z0-9 ]{0,6}", after in "([A-Za-z0-9 ]{0,5}[A-Za-z0-9])?", is_app in any::<bool>()) {
        let word: String = "cherry".chars().zip(flips).map(|(c, up)| if up { c.to_ascii_uppercase() } else { c }).collect();
        let dir = tempdir().unwrap();
        let game = dir.path().join(format!("{before}{word}{after}{}", if is_app { ".app" } else { "" }));
        fs::create_dir_all(game.join("resources/app")).unwrap();
        prop_assert!(detect::inspect_path(&game).unwrap_err().contains("instead of Cherry"));
    }

    #[test]
    fn hook_launch_is_rejected_for_hardened_runtime_and_wrong_targets(
        hardened in prop::option::of(any::<bool>()), name in select(vec!["PvZ2", "gardendless", "Plants vs Zombies 2", "Other App", "cherry-helper"]),
        kind in select(vec![TargetKind::ElectronAsar, TargetKind::ElectronUnpacked, TargetKind::TauriGpNext, TargetKind::TauriVanilla]),
        method in select(vec![GpNextPack, ElectronAsarPatch, ElectronUnpackedPatch, ElectronCdp, TauriWebview2Cdp, TauriMacosHook, TauriLinuxHook]),
        supported in vec(select(vec![GpNextPack, ElectronAsarPatch, ElectronUnpackedPatch, ElectronCdp, TauriWebview2Cdp, TauriMacosHook, TauriLinuxHook]), 0..5),
    ) {
        let target = target(name, kind, &supported, hardened);
        let game = ["pvz", "gardendless", "plants vs"].iter().any(|n| name.to_ascii_lowercase().contains(n));
        let outcome = check_target_method(&target, method);
        if !supported.contains(&method) || (method == TauriMacosHook && hardened == Some(true)) || (!game && kind != TargetKind::TauriGpNext) {
            prop_assert!(outcome.is_err(), "{outcome:?}");
        } else {
            prop_assert!(outcome.is_ok(), "{outcome:?}");
        }
    }
}

fn synthetic_app(root: &Path, plist: &str, exe: &[u8], icns: Option<(&str, &[u8])>) -> PathBuf {
    let app = root.join("PvZ Test.app");
    fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
    fs::create_dir_all(app.join("Contents/Resources")).unwrap();
    fs::write(app.join("Contents/Info.plist"), plist).unwrap();
    fs::write(app.join("Contents/MacOS/game"), exe).unwrap();
    if let Some((name, bytes)) = icns {
        fs::write(app.join("Contents/Resources").join(name), bytes).unwrap();
    }
    app
}

fn info_plist(extra: &str) -> String {
    format!("<plist><dict><key>CFBundleExecutable</key><string>game</string><key>CFBundleName</key><string>PvZ Test</string><key>CFBundleIdentifier</key><string>com.pvzge.game</string>{extra}</dict></plist>")
}

proptest! {
    #![proptest_config(cfg())]
    #[test]
    fn app_bundles_report_icon_and_hardened_runtime_from_the_executable(
        icon_key in select(vec!["icon", "icon.icns", "Missing", ""]), flags in any::<u32>(), seed in any::<u8>(), len in 0..200usize,
    ) {
        let dir = tempdir().unwrap();
        let icon = png(len, seed);
        let chunks = [(*b"ic08", png(len + 1, seed ^ 1)), (*b"ic12", icon.clone())];
        let exe = thin(&Thin { wide: true, be: false, flags, signed: true, extra: 1 });
        let extra = if icon_key.is_empty() { String::new() } else { format!("<key>CFBundleIconFile</key><string>{icon_key}</string>") };
        // `icon.icns` is also the fallback when CFBundleIconFile names nothing that exists.
        let app = synthetic_app(dir.path(), &info_plist(&extra), &exe, Some(("icon.icns", &icns(&chunks))));
        let target = detect::inspect_path(&app).unwrap();
        let expected_icon = format!("data:image/png;base64,{}", util::base64_encode(&icon));
        prop_assert_eq!(target.icon_data_url.as_deref(), Some(expected_icon.as_str()));
        prop_assert_eq!(target.hardened_runtime, cfg!(target_os = "macos").then_some(flags & CS_RUNTIME != 0));
        prop_assert_eq!(detect::macho_hardened_runtime_file(&app), Some(flags & CS_RUNTIME != 0), ".app is resolved to its executable");
        prop_assert_eq!(target.kind, TargetKind::TauriGpNext);
        // Passing the executable itself resolves to the very same target.
        prop_assert_eq!(detect::inspect_path(&app.join("Contents/MacOS/game")).unwrap(), target);
    }
}

#[test]
fn loose_png_icons_are_picked_up_beside_non_bundle_games() {
    let dir = tempdir().unwrap();
    let game = dir.path().join("PvZ2");
    fs::create_dir_all(game.join("resources/app")).unwrap();
    assert_eq!(detect::inspect_path(&game).unwrap().icon_data_url, None);
    let icon = png(300, 9);
    fs::write(game.join("resources/icon.png"), &icon).unwrap();
    let expected = Some(format!(
        "data:image/png;base64,{}",
        util::base64_encode(&icon)
    ));
    assert_eq!(detect::inspect_path(&game).unwrap().icon_data_url, expected);
    fs::write(game.join("resources/icon.png"), png(128 * 1024, 1)).unwrap();
    assert_eq!(
        detect::inspect_path(&game).unwrap().icon_data_url,
        None,
        "over 128 KB"
    );
    fs::write(game.join("resources/icon.png"), b"not a png").unwrap();
    assert_eq!(detect::inspect_path(&game).unwrap().icon_data_url, None);
}

#[test]
fn bootstrap_returns_platform_config_payload_and_targets_in_one_call() {
    let (data, resources) = (tempdir().unwrap(), tempdir().unwrap());
    fs::write(
        resources.path().join("cherry.js"),
        "const CHERRY_VERSION = '9';",
    )
    .unwrap();
    let boot = bootstrap_data(data.path(), Some(resources.path())).unwrap();
    assert_eq!(boot.config, AppConfig::default());
    assert_eq!(
        boot.payload,
        payload::get_payload_info(data.path(), &boot.config, Some(resources.path()))
    );
    assert_eq!(boot.payload.version.as_deref(), Some("9"));
    assert_eq!(boot.platform.os, std::env::consts::OS);
    assert_eq!(boot.targets, detect::scan_installations());
    let json = serde_json::to_value(&boot).unwrap();
    for key in ["platform", "config", "payload", "targets"] {
        assert!(json.get(key).is_some(), "{key}");
    }
    let sample = serde_json::to_value(target("PvZ", TargetKind::TauriVanilla, &[], None)).unwrap();
    assert!(sample.get("iconDataUrl").is_some() && sample.get("executablePath").is_some());
}

// ───────────────────────────── util ─────────────────────────────

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

fn decode_base64(text: &str) -> Vec<u8> {
    const A: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = Vec::new();
    for group in text.as_bytes().chunks(4) {
        let vals: Vec<u32> = group
            .iter()
            .take_while(|c| **c != b'=')
            .map(|c| A.find(*c as char).unwrap() as u32)
            .collect();
        let n = vals
            .iter()
            .enumerate()
            .fold(0, |n, (i, v)| n | v << (18 - 6 * i));
        out.extend((0..vals.len() - 1).map(|i| (n >> (16 - 8 * i)) as u8));
    }
    out
}

proptest! {
    #![proptest_config(cfg())]
    #[test]
    fn base64_and_hex_match_independent_decoders(bytes in vec(any::<u8>(), 0..200)) {
        let encoded = util::base64_encode(&bytes);
        prop_assert_eq!(encoded.len(), bytes.len().div_ceil(3) * 4);
        prop_assert_eq!(decode_base64(&encoded), bytes.clone());
        let hex = util::hex_lower(&bytes);
        prop_assert_eq!(hex.clone(), bytes.iter().map(|b| format!("{b:02x}")).collect::<String>());
        prop_assert!(hex.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c)));
    }

    #[test]
    fn rfc3339_inverts_days_from_civil(secs in 0i64..8_000_000_000) {
        let text = util::rfc3339(secs);
        let n = |range: std::ops::Range<usize>| text[range].parse::<i64>().unwrap();
        prop_assert_eq!(text.len(), 20);
        prop_assert!(text.ends_with('Z') && &text[10..11] == "T");
        let back = days_from_civil(n(0..4), n(5..7), n(8..10)) * 86_400 + n(11..13) * 3600 + n(14..16) * 60 + n(17..19);
        prop_assert_eq!(back, secs);
    }

    #[test]
    fn atomic_write_is_all_or_nothing(content in vec(any::<u8>(), 0..64), fail in any::<bool>(), previous in prop::option::of(vec(any::<u8>(), 0..8))) {
        let dir = tempdir().unwrap();
        let path = dir.path().join("file.bin");
        if let Some(previous) = &previous { fs::write(&path, previous).unwrap(); }
        let result = util::atomic_write(&path, |file| {
            file.write_all(&content)?;
            if fail { Err(std::io::Error::other("boom")) } else { Ok(()) }
        });
        prop_assert_eq!(result.is_err(), fail);
        let expected = if fail { previous } else { Some(content) };
        prop_assert_eq!(fs::read(&path).ok(), expected);
        prop_assert!(leftovers(dir.path()).is_empty());
    }
}

#[test]
fn rfc3339_known_values_and_local_clock() {
    assert_eq!(util::rfc3339(0), "1970-01-01T00:00:00Z");
    assert_eq!(util::rfc3339(951_782_400), "2000-02-29T00:00:00Z");
    assert_eq!(util::rfc3339(1_700_000_000), "2023-11-14T22:13:20Z");
    assert_eq!(util::rfc3339(4_102_444_799), "2099-12-31T23:59:59Z");
    assert_eq!(util::base64_encode(b"Man"), "TWFu");
    assert_eq!(util::base64_encode(b"Ma"), "TWE=");
    assert_eq!(util::base64_encode(b"M"), "TQ==");
    assert_eq!(util::base64_encode(b""), "");
    let now = util::utc_rfc3339();
    assert!(now.starts_with("20") && now.ends_with('Z'), "{now}");
    let hms = util::local_hms();
    assert!(
        hms.len() == 8
            && hms.split(':').count() == 3
            && hms.split(':').all(|p| p.parse::<u8>().is_ok()),
        "{hms}"
    );
    if cfg!(unix) {
        let date = |t: &str| {
            String::from_utf8(Command::new("date").arg(t).output().unwrap().stdout)
                .unwrap()
                .trim()
                .to_string()
        };
        let (before, ours, after) = (date("+%H:%M"), util::local_hms(), date("+%H:%M"));
        assert!(
            ours.starts_with(&before) || ours.starts_with(&after),
            "local_hms {ours} vs date {before}/{after}"
        );
    }
}

#[test]
fn concurrent_atomic_writes_never_collide() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("shared");
    std::thread::scope(|scope| {
        for i in 0..16u8 {
            let path = &path;
            scope.spawn(move || {
                for _ in 0..20 {
                    util::atomic_write(path, |file| file.write_all(&[i; 512])).unwrap();
                }
            });
        }
    });
    let bytes = fs::read(&path).unwrap();
    assert!(
        bytes.len() == 512 && bytes.iter().all(|b| *b == bytes[0]),
        "a single writer's content survives intact"
    );
    assert!(leftovers(dir.path()).is_empty());
}

// ───────────────────────────── CDP ─────────────────────────────

#[test]
fn cdp_reports_protocol_and_javascript_errors() {
    for reply in [
        json!({"error":{"message":"denied"}}),
        json!({"result":{"exceptionDetails":{"text":"denied"}}}),
    ] {
        assert!(cdp::check_reply("Runtime.evaluate", &reply)
            .unwrap_err()
            .contains("denied"));
    }
    assert!(cdp::check_reply("x", &json!({})).is_err());
    assert!(cdp::check_reply("x", &json!({"result":{}})).is_ok());
}

#[tokio::test]
async fn cdp_sends_commands_in_order_and_skips_events() {
    use futures_util::{SinkExt, StreamExt};
    use tokio_tungstenite::tungstenite::Message;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("ws://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();
        for method in [
            "Page.enable",
            "Page.addScriptToEvaluateOnNewDocument",
            "Runtime.evaluate",
        ] {
            let message = ws.next().await.unwrap().unwrap();
            let request: Value = serde_json::from_str(message.to_text().unwrap()).unwrap();
            assert_eq!(request["method"], method);
            match method {
                "Runtime.evaluate" => assert_eq!(request["params"]["expression"], "test()"),
                "Page.addScriptToEvaluateOnNewDocument" => {
                    assert_eq!(request["params"]["source"], "test()")
                }
                _ => {}
            }
            ws.send(Message::text(r#"{"method":"Page.loadEventFired"}"#))
                .await
                .unwrap();
            ws.send(Message::text(
                json!({"id": request["id"], "result": {}}).to_string(),
            ))
            .await
            .unwrap();
        }
    });
    cdp::inject(&url, "test()".into()).await.unwrap();
    server.await.unwrap();
}

#[cfg(unix)]
#[tokio::test]
async fn cdp_launch_uses_the_game_directory_and_kills_the_child_when_injection_fails() {
    if Command::new("python3").arg("--version").output().is_err() {
        eprintln!("python3 unavailable; skipping");
        return;
    }
    use std::os::unix::fs::PermissionsExt;
    let dir = tempdir().unwrap();
    let game = dir.path().join("game dir");
    fs::create_dir(&game).unwrap();
    fs::write(game.join("server.py"), r#"
import sys, http.server
port = int([a for a in sys.argv if a.startswith('--remote-debugging-port=')][0].split('=')[1])
class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path in ('/json/list', '/json'):
            body = ('[{"type":"page","webSocketDebuggerUrl":"ws://127.0.0.1:%d/devtools/page/1"}]' % port).encode()
            self.send_response(200); self.send_header('Content-Length', str(len(body))); self.end_headers(); self.wfile.write(body)
        else:
            self.send_response(400); self.send_header('Content-Length', '0'); self.end_headers()
    def log_message(self, *a): pass
http.server.HTTPServer(('127.0.0.1', port), H).serve_forever()
"#).unwrap();
    let script = game.join("run.sh");
    fs::write(&script, "#!/bin/sh\nd=\"$(dirname \"$0\")\"\npwd > \"$d/cwd.txt\"\necho $$ > \"$d/pid.txt\"\nexec python3 \"$d/server.py\" \"$@\"\n").unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    let error =
        cdp::launch_and_inject_cdp(&script, cdp::CdpLaunchMode::Electron, "x()".into(), log)
            .await
            .unwrap_err();
    assert!(error.contains("debugger"), "{error}");
    let cwd = fs::read_to_string(game.join("cwd.txt")).unwrap();
    assert_eq!(
        fs::canonicalize(cwd.trim()).unwrap(),
        fs::canonicalize(&game).unwrap(),
        "current_dir is the executable's folder"
    );
    let pid = fs::read_to_string(game.join("pid.txt")).unwrap();
    let alive = Command::new("kill")
        .args(["-0", pid.trim()])
        .output()
        .unwrap()
        .status
        .success();
    assert!(
        !alive,
        "child {} must be killed after a failed injection",
        pid.trim()
    );
}

// ───────────────────────────── empirical benchmarks ─────────────────────────────

fn codesign_says_runtime(app: &Path) -> Option<bool> {
    let output = Command::new("/usr/bin/codesign")
        .arg("-dv")
        .arg(app)
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&[output.stdout, output.stderr].concat()).into_owned();
    Some(
        text.contains("Runtime Version")
            || text
                .split_whitespace()
                .any(|s| s.starts_with("flags=") && s.contains("runtime")),
    )
}

fn median(mut samples: Vec<Duration>) -> Duration {
    samples.sort();
    samples[samples.len() / 2]
}

fn time<T>(runs: usize, mut f: impl FnMut() -> T) -> Duration {
    median(
        (0..runs)
            .map(|_| {
                let start = Instant::now();
                std::hint::black_box(f());
                start.elapsed()
            })
            .collect(),
    )
}

fn micros(d: Duration) -> String {
    format!("{:>12.1} µs", d.as_secs_f64() * 1e6)
}

#[test]
fn lite_bundle_matches_codesign_and_yields_an_icon() {
    let app = Path::new(LITE);
    if !app.exists() {
        eprintln!("{LITE} not installed; skipping");
        return;
    }
    let target = detect::inspect_path(app).unwrap();
    assert_eq!(target.kind, TargetKind::TauriGpNext);
    assert!(target.supported_methods.contains(&GpNextPack));
    let ours = detect::macho_hardened_runtime_file(app);
    assert_eq!(
        ours,
        codesign_says_runtime(app),
        "pure-Rust CS_RUNTIME equals codesign -dv"
    );
    assert_eq!(target.hardened_runtime, ours);
    let url = target.icon_data_url.expect("pvzge-lite.app has an icon");
    let b64 = url
        .strip_prefix("data:image/png;base64,")
        .expect("data URL prefix");
    let png_bytes = decode_base64(b64);
    assert!(
        png_bytes.starts_with(PNG) && png_bytes.len() > 100 && png_bytes.len() <= 256 * 1024,
        "{} bytes",
        png_bytes.len()
    );
    println!(
        "pvzge-lite: hardened_runtime={ours:?}, icon={} bytes PNG",
        png_bytes.len()
    );
}

#[test]
fn empirical_hot_path_benchmarks() {
    println!("\n── Cherry hot-path benchmarks (debug test profile; medians) ──");
    let app = Path::new(LITE);
    if app.exists() {
        let exe = app.join("Contents/MacOS/pvzge");
        let codesign = time(5, || codesign_says_runtime(app));
        let ours = time(500, || detect::macho_hardened_runtime_file(app));
        let speedup = codesign.as_secs_f64() / ours.as_secs_f64();
        println!("codesign -dv subprocess      {}", micros(codesign));
        println!(
            "macho_hardened_runtime_file  {}   ({speedup:.0}x faster, binary {} MiB)",
            micros(ours),
            fs::metadata(&exe).map_or(0, |m| m.len() >> 20)
        );
        assert!(speedup >= 50.0, "expected >= 50x, got {speedup:.1}x");
        let icns = fs::read(app.join("Contents/Resources/icon.icns")).unwrap();
        println!(
            "fs::read + extract_icns_png  {}   ({} KiB icns)",
            micros(time(200, || detect::extract_icns_png(
                &fs::read(app.join("Contents/Resources/icon.icns")).unwrap()
            ))),
            icns.len() >> 10
        );
        println!(
            "extract_icns_png (in memory) {}",
            micros(time(500, || detect::extract_icns_png(&icns)))
        );
        println!(
            "inspect_path(pvzge-lite.app) {}",
            micros(time(20, || detect::inspect_path(app).unwrap()))
        );
        println!(
            "tauri_kind streaming (16 MiB){}",
            micros(time(3, || detect::tauri_kind(&exe, None)))
        );
    } else {
        println!("{LITE} not installed: skipping codesign/icns/tauri_kind comparisons");
    }
    let own_exe = std::env::current_exe().unwrap();
    println!(
        "find_running_pids (own exe)  {}",
        micros(time(200, || detect::find_running_pids(&own_exe)))
    );
    println!(
        "scan_installations()         {}",
        micros(time(5, detect::scan_installations))
    );
    let cherry = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/cherry.js");
    let bytes = fs::read(&cherry).unwrap();
    let validate = time(200, || {
        let payload = payload::validate(bytes.clone()).unwrap();
        payload::sha256(&payload.bytes)
    });
    println!(
        "cherry.js validate + SHA-256 {}   ({} KiB)",
        micros(validate),
        bytes.len() >> 10
    );
    let synthetic = thin(&Thin {
        wide: true,
        be: false,
        flags: CS_RUNTIME,
        signed: true,
        extra: 3,
    });
    println!(
        "macho_hardened_runtime(bytes){}",
        micros(time(2000, || detect::macho_hardened_runtime(&synthetic)))
    );
    let blob = vec![b'a'; 16 << 20];
    println!(
        "scan_tauri_markers 16 MiB    {}",
        micros(time(3, || detect::scan_tauri_markers(Cursor::new(&blob))
            .unwrap()))
    );
    println!("──────────────────────────────────────────────────────────────");
}

// ───────────────────────────── guard & encryption ─────────────────────────────

#[test]
fn embedded_payload_decrypts_to_exact_resources_script() {
    let bundled = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/cherry.js");
    let disk = fs::read(&bundled).unwrap();
    let decrypted = payload::decrypt_embedded_payload().unwrap();
    assert_eq!(decrypted.bytes, disk);
    assert_eq!(decrypted.version.as_deref(), Some("1.7.0"));
    assert!(!decrypted.is_zip);
    let meta = payload::embedded_meta();
    assert_eq!(meta.sha256, payload::sha256(&disk));
    assert_eq!(meta.version.as_deref(), Some("1.7.0"));
}

#[test]
fn ctr_xor_and_mac_round_trip_and_reject_single_bit_flips() {
    use cherry_loader_lib::guard;
    let key = [0x42u8; 32];
    let nonce = [0x13u8; 16];
    let aad = b"cherry-aad";
    let plain = b"console.log('cherry payload');".to_vec();
    let mut ct = plain.clone();
    guard::ctr_xor(&key, &nonce, &mut ct);
    assert_ne!(ct, plain);
    let mac = guard::compute_mac(&key, b"dom", &nonce, &ct, aad);

    let mut back = ct.clone();
    guard::ctr_xor(&key, &nonce, &mut back);
    assert_eq!(back, plain);
    assert!(guard::ct_eq(&mac, &guard::compute_mac(&key, b"dom", &nonce, &ct, aad)));

    let mut bad_ct = ct.clone();
    bad_ct[0] ^= 1;
    assert!(!guard::ct_eq(&mac, &guard::compute_mac(&key, b"dom", &nonce, &bad_ct, aad)));

    let mut bad_nonce = nonce;
    bad_nonce[0] ^= 1;
    assert!(!guard::ct_eq(&mac, &guard::compute_mac(&key, b"dom", &bad_nonce, &ct, aad)));

    let mut bad_mac = mac;
    bad_mac[31] ^= 1;
    assert!(!guard::ct_eq(&mac, &bad_mac));

    let mut bad_aad = aad.to_vec();
    bad_aad[0] ^= 1;
    assert!(!guard::ct_eq(&mac, &guard::compute_mac(&key, b"dom", &nonce, &ct, &bad_aad)));
}

#[tokio::test]
async fn remote_cache_is_encrypted_and_rejects_tampering() {
    let temp = tempdir().unwrap();
    let (dir, mut cfg) = (temp.path(), AppConfig::default());
    let marker = "UNIQUE_PLAINTEXT_MARKER_987654";
    let script = format!("// Cherry 9.9.9\nconsole.log('{marker}');");
    let url = serve("200 OK", &script, None).await;
    let info = payload::fetch_remote_payload(dir, &mut cfg, Some(&url))
        .await
        .unwrap();
    assert!(info.ready);

    let cache_path = dir.join("cached-cherry.payload");
    let mut disk = fs::read(&cache_path).unwrap();
    assert!(disk.starts_with(b"CHRY\x01"));
    assert!(!String::from_utf8_lossy(&disk).contains(marker));

    let (read_back, _) = payload::read_cached_payload(dir).unwrap();
    assert_eq!(read_back.text.as_deref(), Some(script.as_str()));

    let last = disk.len() - 1;
    disk[last] ^= 0x01;
    fs::write(&cache_path, &disk).unwrap();
    assert!(payload::read_cached_payload(dir).is_err());
}

#[test]
fn guard_wipe_and_detection_helpers_work() {
    use cherry_loader_lib::guard;
    let mut secret = vec![0xAAu8; 64];
    guard::wipe_bytes(&mut secret);
    assert!(secret.iter().all(|&b| b == 0));

    assert_eq!(guard::parse_tracer_pid("Name:\tcherry\nTracerPid:\t0\n"), 0);
    assert_eq!(guard::parse_tracer_pid("Name:\tcherry\nTracerPid:\t1234\n"), 1234);
    assert_eq!(guard::parse_tracer_pid("Name:\tcherry\n"), 0);

    assert!(guard::has_suspicious_image_name("/usr/lib/libfrida-agent.dylib"));
    assert!(guard::has_suspicious_image_name("C:\\tmp\\gum-js-loop.dll"));
    assert!(!guard::has_suspicious_image_name("/usr/lib/libSystem.B.dylib"));

    assert!(guard::has_suspicious_process_name("x64dbg.exe"));
    assert!(guard::has_suspicious_process_name("CheatEngine-x86_64.exe"));
    assert!(guard::has_suspicious_process_name("ida64.exe"));
    assert!(!guard::has_suspicious_process_name("explorer.exe"));
    assert!(!guard::has_suspicious_process_name("idea64.exe"));

    #[cfg(target_arch = "aarch64")]
    {
        assert!(guard::prologue_has_breakpoint(&0xD420_0000u32.to_le_bytes()));
        assert!(guard::prologue_has_breakpoint(&0xD420_0020u32.to_le_bytes()));
        assert!(!guard::prologue_has_breakpoint(&0xD503_201Fu32.to_le_bytes()));
    }
    #[cfg(target_arch = "x86_64")]
    {
        assert!(guard::prologue_has_breakpoint(&[0xCC, 0x90, 0x90, 0x90]));
        assert!(guard::prologue_has_breakpoint(&[0xE9, 0x00, 0x00, 0x00]));
        assert!(guard::prologue_has_breakpoint(&[0xFF, 0x25, 0x00, 0x00]));
        assert!(!guard::prologue_has_breakpoint(&[0x55, 0x48, 0x89, 0xE5]));
    }
}
