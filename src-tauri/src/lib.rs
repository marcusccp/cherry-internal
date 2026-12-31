pub mod asar;
pub mod cdp;
pub mod detect;
pub mod gpnext;
pub mod guard;
pub mod models;
pub mod payload;
pub mod updater;
pub mod util;
pub mod webview_hook;

use models::{
    ActionResult, BootstrapData, GameTarget, InjectMethod, PayloadInfo, PlatformInfo, TargetStatus,
};
use models::{InjectMethod::*, ResolvedPayload, TargetKind, UpdateStatus};
use std::{
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::UpdaterExt;

type R<T> = Result<T, String>;

fn log(app: &AppHandle) -> impl Fn(&str, &str) + Sync + '_ {
    move |level, message| {
        let event =
            serde_json::json!({"timestamp": util::local_hms(), "level": level, "message": message});
        let _ = app.emit("cherry://log", event);
    }
}

/// App data dir and the bundled resource dir.
fn dirs(app: &AppHandle) -> R<(PathBuf, Option<PathBuf>)> {
    Ok((
        app.path().app_data_dir().map_err(|e| e.to_string())?,
        app.path().resource_dir().ok(),
    ))
}

/// Scans for games while the config and payload are read, so the UI needs a single round trip.
/// A manually located game saved in the config is inspected and merged into the list.
pub fn bootstrap_data(dir: &Path, resource_dir: Option<&Path>) -> R<BootstrapData> {
    std::thread::scope(|scope| {
        let scan = scope.spawn(detect::scan_installations);
        let config = payload::load_config(dir);
        let payload = payload::get_payload_info(dir, &config, resource_dir);
        let mut targets = scan
            .join()
            .map_err(|_| "Scanning for games failed.".to_string())?;
        let saved = config.selected_target_path.as_deref();
        if let Some(saved) = saved.filter(|s| !targets.iter().any(|t| t.path == *s)) {
            detect::inspect_path(Path::new(saved))
                .into_iter()
                .for_each(|t| detect::add_target(&mut targets, t));
        }
        let platform = PlatformInfo {
            os: std::env::consts::OS.into(),
            arch: std::env::consts::ARCH.into(),
            loader_version: env!("CARGO_PKG_VERSION").into(),
        };
        Ok(BootstrapData {
            platform,
            config,
            payload,
            targets,
        })
    })
}

#[tauri::command(async)]
fn bootstrap(app: AppHandle) -> R<BootstrapData> {
    let (dir, res) = dirs(&app)?;
    bootstrap_data(&dir, res.as_deref())
}

#[tauri::command(async)]
fn inspect_target_path(path: String) -> R<GameTarget> {
    detect::inspect_path(Path::new(&path))
}

#[tauri::command(async)]
fn set_local_payload(app: AppHandle, path: String) -> R<PayloadInfo> {
    let mut info = payload::validate_local_payload(Path::new(&path))?;
    let dir = dirs(&app)?.0;
    let mut cfg = payload::load_config(&dir);
    cfg.local_payload_path = Some(path);
    cfg.payload_mode = "local".into();
    info.remote_url.clone_from(&cfg.remote_payload_url);
    payload::save_config(&dir, &cfg)?;
    log(&app)("info", "Selected local Cherry payload.");
    Ok(info)
}

#[tauri::command]
async fn check_for_updates(app: AppHandle) -> R<UpdateStatus> {
    let (dir, res) = dirs(&app)?;
    let cfg = payload::load_config(&dir);
    Ok(updater::check_for_updates(
        &dir,
        &cfg,
        res.as_deref(),
        env!("CARGO_PKG_VERSION"),
        &log(&app),
    )
    .await)
}

#[tauri::command]
async fn apply_mod_update(app: AppHandle, url: Option<String>) -> R<PayloadInfo> {
    let dir = dirs(&app)?.0;
    updater::apply_mod_update(
        &dir,
        &mut payload::load_config(&dir),
        url.as_deref(),
        &log(&app),
    )
    .await
}

/// The release manifest lists Windows installs for everyone under their own name, because the plugin
/// only knows that both came from an NSIS installer.
fn system_install_target(exe: &Path, program_files: Option<&Path>) -> Option<String> {
    program_files
        .is_some_and(|dir| exe.starts_with(dir))
        .then(|| format!("windows-{}-system", std::env::consts::ARCH))
}

/// Newer versions of rpm refuse a package without an rpm signature, and the plugin runs a plain `rpm -U`.
/// The bytes have passed the updater's own signature check by now, so rpm can skip its own.
#[cfg(target_os = "linux")]
fn install_rpm(package: &[u8]) -> R<()> {
    let file = tempfile::Builder::new()
        .suffix(".rpm")
        .tempfile()
        .map_err(|e| e.to_string())?;
    std::fs::write(file.path(), package).map_err(|e| e.to_string())?;
    // pkexec asks for the password in a window. sudo helps where there is none to ask for.
    let installed = [vec!["pkexec"], vec!["sudo", "-n"]].iter().any(|admin| {
        Command::new(admin[0])
            .args(&admin[1..])
            .args(["rpm", "-U", "--nosignature"])
            .arg(file.path())
            .status()
            .is_ok_and(|status| status.success())
    });
    installed
        .then_some(())
        .ok_or_else(|| "The package could not be installed.".into())
}

/// Installs a newer Cherry Loader and restarts into it. Returns false when this one is the newest.
#[tauri::command]
async fn update_loader(app: AppHandle) -> R<bool> {
    if cfg!(debug_assertions) {
        return Ok(false);
    }
    let text = |e: tauri_plugin_updater::Error| e.to_string();
    let mut updater = app.updater_builder().timeout(Duration::from_secs(8));
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let program_files = std::env::var_os("ProgramFiles").map(PathBuf::from);
    if let Some(target) = system_install_target(&exe, program_files.as_deref()) {
        updater = updater.target(target);
    }
    let found = updater.build().map_err(text)?.check().await.map_err(text)?;
    let Some(update) = found else {
        return Ok(false);
    };
    let report = |percent: u64| {
        let event = serde_json::json!({"version": update.version, "percent": percent});
        let _ = app.emit("cherry://update", event);
    };
    report(0);
    let (mut received, mut shown) = (0, 0);
    let progress = |chunk: usize, total: Option<u64>| {
        received += chunk as u64;
        let percent = received * 100 / total.unwrap_or(u64::MAX).max(1);
        if percent > shown {
            shown = percent;
            report(percent);
        }
    };
    #[cfg(target_os = "linux")]
    if tauri::utils::platform::bundle_type() == Some(tauri::utils::config::BundleType::Rpm) {
        let package = update.download(progress, || {}).await.map_err(text)?;
        install_rpm(&package)?;
        app.restart();
    }
    update
        .download_and_install(progress, || {})
        .await
        .map_err(text)?;
    app.restart()
}

/// Accepts only well-formed `https://` URLs with a host and no control characters.
pub fn validate_https_url(url: &str) -> R<reqwest::Url> {
    let plain = !url.chars().any(|c| c.is_ascii_control())
        && url
            .get(..8)
            .is_some_and(|s| s.eq_ignore_ascii_case("https://"));
    let parsed = reqwest::Url::parse(url)
        .ok()
        .filter(|u| plain && u.scheme() == "https" && u.host_str().is_some());
    parsed.ok_or_else(|| "Only https:// links can be opened.".into())
}

fn active_payload(app: &AppHandle) -> R<ResolvedPayload> {
    guard::verify_runtime_or_abort();
    let (dir, res) = dirs(app)?;
    payload::read_active_payload(&dir, &payload::load_config(&dir), res.as_deref())
}

fn wipe_payload(payload: &mut ResolvedPayload) {
    guard::wipe_bytes(&mut payload.bytes);
    if let Some(text) = payload.text.as_mut() {
        guard::wipe_string(text);
    }
    payload.text = None;
}

/// Rejects methods the build cannot use and apps that merely resemble a game build.
pub fn check_target_method(target: &GameTarget, method: InjectMethod) -> R<()> {
    if !target.supported_methods.contains(&method) {
        return Err("This method is unavailable for the selected game build and platform.".into());
    }
    if method == TauriMacosHook && target.hardened_runtime == Some(true) {
        return Err("macOS Hardened Runtime blocks DYLD_INSERT_LIBRARIES for this game. Use the GP-Next pack if available.".into());
    }
    // A matching Electron or Tauri layout alone also identifies unrelated desktop apps.
    let is_game = [&target.name, &target.path, &target.executable_path]
        .iter()
        .any(|value| {
            let name = Path::new(value)
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_ascii_lowercase();
            name.contains("pvz") || name.contains("gardendless") || name.contains("plants vs")
        });
    if !is_game && target.kind != TargetKind::TauriGpNext {
        return Err("Select the PvZ2 Gardendless game before applying a mod.".into());
    }
    Ok(())
}

fn bundle(target: &GameTarget) -> Option<&Path> {
    let path = Path::new(&target.path);
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("app"))
        .then_some(path)
}

/// GP-Next data folder or Electron resources (`app.asar` or the unpacked `app` folder).
fn target_dir(target: &GameTarget, method: InjectMethod) -> R<&Path> {
    let (dir, missing) = if method == GpNextPack {
        (
            target.gp_next_dir.as_deref(),
            "Cannot locate the GP-Next data folder.",
        )
    } else {
        (
            target
                .asar_path
                .as_deref()
                .or(target.unpacked_dir.as_deref()),
            "Cannot locate the Electron application resources.",
        )
    };
    dir.map(Path::new).ok_or_else(|| missing.into())
}

fn javascript(payload: &ResolvedPayload) -> R<&str> {
    let need = "This method requires a standalone Cherry .js script. ZIP packs require GP-Next.";
    payload.text.as_deref().ok_or_else(|| need.into())
}

fn install(app: &AppHandle, target: &GameTarget, method: InjectMethod) -> R<String> {
    let (mut payload, log, dir) = (active_payload(app)?, log(app), target_dir(target, method)?);
    let result = match method {
        GpNextPack => gpnext::install_pack(
            dir,
            &payload.bytes,
            payload.is_zip,
            payload.version.as_deref(),
            &log,
        ),
        ElectronAsarPatch => asar::patch_asar(dir, javascript(&payload)?, bundle(target), &log),
        ElectronUnpackedPatch => {
            asar::patch_unpacked(dir, javascript(&payload)?, bundle(target), &log)
        }
        _ => Err("This method runs only during launch. Use Launch and Inject.".into()),
    };
    wipe_payload(&mut payload);
    result
}

fn refreshed(target: GameTarget, message: String) -> ActionResult {
    let target = detect::inspect_path(Path::new(&target.path)).unwrap_or(target);
    ActionResult {
        ok: true,
        message,
        target: Some(target),
    }
}

fn executable(target: &GameTarget) -> R<&Path> {
    let missing =
        "Cannot find the game executable. Select the game application or executable directly.";
    let path = Path::new(&target.executable_path);
    path.is_file().then_some(path).ok_or_else(|| missing.into())
}

fn launch(app: &AppHandle, target: &GameTarget) -> R<(String, Option<u32>)> {
    let exe = executable(target)?;
    let fail = |e: &dyn std::fmt::Display| format!("Cannot launch {}: {e}", target.name);
    let pid = if cfg!(target_os = "macos") && bundle(target).is_some() {
        let result = Command::new("/usr/bin/open")
            .arg(&target.path)
            .output()
            .map_err(|e| fail(&e))?;
        if !result.status.success() {
            return Err(fail(&String::from_utf8_lossy(&result.stderr).trim()));
        }
        // `open` returns before the process shows up, so poll briefly for its PID.
        let end = std::time::Instant::now() + std::time::Duration::from_secs(3);
        loop {
            let pid = detect::find_running_pids(exe).into_iter().next();
            if pid.is_some() || std::time::Instant::now() >= end {
                break pid;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    } else {
        let pid = util::spawn_detached(&mut Command::new(exe), exe).map_err(|e| fail(&e))?;
        Some(pid)
    };
    let message = format!("Launched {}.", target.name);
    log(app)("info", &message);
    Ok((message, pid))
}

/// Requires the game to be running, then closes it so it can be relaunched with the hook.
/// Returns the PIDs that were running. A running game also releases Electron's `app.asar` lock.
pub fn ensure_target_running(target: &GameTarget, exe: &Path) -> R<Vec<u32>> {
    let pids = detect::find_running_pids(exe);
    if pids.is_empty() {
        return Err(format!("Launch {} first, then click Inject.", target.name));
    }
    detect::stop_target_processes(exe)?;
    Ok(pids)
}

#[tauri::command(async)]
fn check_target_running(executable_path: String) -> R<TargetStatus> {
    let exe = Path::new(&executable_path);
    let idle = TargetStatus {
        running: false,
        injected: false,
    };
    Ok(if exe.is_file() {
        detect::target_status(exe)
    } else {
        idle
    })
}

#[tauri::command]
async fn launch_and_inject(
    app: AppHandle,
    target_path: String,
    method: InjectMethod,
) -> R<ActionResult> {
    let target = detect::inspect_path(Path::new(&target_path))?;
    check_target_method(&target, method)?;
    let exe = executable(&target)?.to_owned();
    let status = detect::target_status(&exe);
    if !status.running {
        return Err(format!("Launch {} first, then click Inject.", target.name));
    }
    if status.injected {
        let target = detect::inspect_path(Path::new(&target.path)).unwrap_or(target);
        return Ok(ActionResult {
            ok: true,
            message: "Cherry is already injected.".into(),
            target: Some(target),
        });
    }
    // Validate the payload before closing the game so a bad payload never costs the player their session.
    let mut payload = active_payload(&app)?;
    let persistent = matches!(
        method,
        GpNextPack | ElectronAsarPatch | ElectronUnpackedPatch
    );
    if !persistent {
        if let Err(e) = javascript(&payload) {
            wipe_payload(&mut payload);
            return Err(e);
        }
    }
    let (t, e) = (target.clone(), exe.clone());
    let pids = match tauri::async_runtime::spawn_blocking(move || ensure_target_running(&t, &e)).await {
        Ok(Ok(pids)) => pids,
        Ok(Err(err)) => {
            wipe_payload(&mut payload);
            return Err(err);
        }
        Err(err) => {
            wipe_payload(&mut payload);
            return Err(err.to_string());
        }
    };
    log(&app)(
        "info",
        &format!("Closed {} running process(es): {pids:?}.", pids.len()),
    );
    if persistent {
        wipe_payload(&mut payload);
        let installed = install(&app, &target, method)?;
        let (launched, pid) = launch(&app, &target).map_err(|e| format!("{installed} {e}"))?;
        pid.into_iter()
            .for_each(|pid| detect::record_injected_pid(&exe, pid));
        return Ok(refreshed(target, format!("{installed} {launched}")));
    }
    let js = match javascript(&payload) {
        Ok(js) => js,
        Err(err) => {
            wipe_payload(&mut payload);
            return Err(err);
        }
    };
    let inject_res = match method {
        ElectronCdp => cdp::launch_and_inject_cdp(&exe, cdp::CdpLaunchMode::Electron, js.to_owned(), log(&app)).await,
        TauriWebview2Cdp => cdp::launch_and_inject_cdp(&exe, cdp::CdpLaunchMode::WindowsWebView2, js.to_owned(), log(&app)).await,
        _ => webview_hook::launch_with_native_hook(&app, &target, js, &log(&app)),
    };
    wipe_payload(&mut payload);
    let (message, pid) = inject_res?;
    pid.into_iter()
        .for_each(|pid| detect::record_injected_pid(&exe, pid));
    Ok(refreshed(target, message))
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            bootstrap,
            inspect_target_path,
            set_local_payload,
            check_for_updates,
            apply_mod_update,
            update_loader,
            launch_and_inject,
            check_target_running
        ])
        .run(tauri::generate_context!())
        .expect("Failed to run Cherry Loader");
}

#[cfg(test)]
mod tests {
    use super::system_install_target;
    use std::path::Path;

    #[test]
    fn only_installs_for_everyone_use_the_system_installer() {
        let all = Path::new("/Program Files");
        let system =
            system_install_target(Path::new("/Program Files/Cherry/cherry.exe"), Some(all));
        assert!(system.is_some_and(|t| t.starts_with("windows-") && t.ends_with("-system")));
        let user = Path::new("/Users/dave/AppData/Local/Cherry/cherry.exe");
        assert_eq!(system_install_target(user, Some(all)), None);
        assert_eq!(system_install_target(user, None), None);
    }
}
