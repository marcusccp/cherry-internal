use std::{env, fs, process::Command};

fn main() {
    fs::create_dir_all("resources").expect("Failed to create the Tauri resources directory");
    println!("cargo:rerun-if-changed=hooks/cherry_wk_hook.m");
    println!("cargo:rerun-if-changed=hooks/cherry_webkit_hook.c");

    match env::var("CARGO_CFG_TARGET_OS").as_deref() {
        Ok("macos") => compile(
            "clang",
            &[
                "-dynamiclib",
                // Both kinds of Mac, so one app serves either.
                "-arch",
                "x86_64",
                "-arch",
                "arm64",
                "-framework",
                "Foundation",
                "-framework",
                "WebKit",
                "-O2",
                "-o",
                "resources/libcherry_wk_hook.dylib",
                "hooks/cherry_wk_hook.m",
            ],
        ),
        Ok("linux") => compile(
            "cc",
            &[
                "-shared",
                "-fPIC",
                "-O2",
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
