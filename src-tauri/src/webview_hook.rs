use crate::{models::GameTarget, util::Log};
use std::{fs, path::Path, process::Command};
use tauri::Manager;

/// Launches a WebKit game with the bundled native hook preloaded. Hardened Runtime builds are rejected earlier by `check_target_method`.
pub fn launch_with_native_hook(
    app: &tauri::AppHandle,
    target: &GameTarget,
    js: &str,
    log: Log,
) -> Result<(String, Option<u32>), String> {
    if cfg!(windows) {
        return Err(
            "Native WebKit hooks require macOS or Linux. On Windows, use TauriWebview2Cdp.".into(),
        );
    }
    let (name, var) = if cfg!(target_os = "macos") {
        ("libcherry_wk_hook.dylib", "DYLD_INSERT_LIBRARIES")
    } else {
        ("libcherry_webkit_hook.so", "LD_PRELOAD")
    };
    let (res, data) = (app.path().resource_dir(), app.path().app_data_dir());
    let (res, data) = (
        res.map_err(|e| e.to_string())?,
        data.map_err(|e| e.to_string())?,
    );
    let bundled = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources");
    let hook = [res.join("resources"), res, bundled].map(|d| d.join(name));
    let hook = hook
        .iter()
        .find(|p| p.is_file())
        .ok_or_else(|| format!("Cannot find the bundled WebKit hook {name}"))?;
    if js.trim().is_empty() {
        return Err("Cannot launch with an empty Cherry script.".into());
    }
    fs::create_dir_all(&data).map_err(|e| format!("Cannot create {}: {e}", data.display()))?;
    let script = data.join("cherry-runtime.js");
    fs::write(&script, js).map_err(|e| format!("Cannot write {}: {e}", script.display()))?;
    log(
        "info",
        &format!(
            "Resolved WebKit hook: {} | runtime script: {} ({} bytes)",
            hook.display(),
            script.display(),
            js.len()
        ),
    );
    let exe = Path::new(&target.executable_path);
    let mut command = Command::new(exe);
    command.env(var, hook).env("CHERRY_SCRIPT_PATH", &script);
    let pid = crate::util::spawn_detached(&mut command, exe)
        .map_err(|e| format!("Cannot launch {}: {e}", target.executable_path))?;
    let message = format!("Launched {} with the Cherry WebKit hook", target.name);
    log("info", &message);
    Ok((message, Some(pid)))
}
