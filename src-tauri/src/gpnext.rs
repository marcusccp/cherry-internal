use crate::util::{atomic_write, Log};
use serde_json::json;
use std::{
    fs,
    io::{self, Cursor, Write},
    path::{Path, PathBuf},
};
use zip::{write::SimpleFileOptions, ZipArchive, ZipWriter};

pub const PACK: &str = "packs/cherry-mod.zip";

pub fn default_gp_next_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    let base = std::env::var_os("APPDATA").map(PathBuf::from);
    #[cfg(not(windows))]
    let base = dirs::data_dir();
    base.map(|dir| dir.join("com.pvzge.game/gp-next"))
}

pub fn is_pack_installed(dir: &Path) -> bool {
    dir.join(PACK).is_file()
}

pub fn build_pack(js: &[u8], version: Option<&str>) -> io::Result<Vec<u8>> {
    let manifest = json!({
        "uuid": "c4a9f3d2-1b6e-4d87-a5f0-7e3b9c2d8a16", "name": "Cherry", "author": "marcusccp",
        "version": version.unwrap_or("1.1.0"), "packFormatVersion": 1, "apiVersion": 2,
        "gpNextVersion": ">=1.5.2", "description": "Cherry mod menu for PvZ2 Gardendless",
        "js": {"entry": "scripts/main.js"}
    });
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    zip.start_file("pack.json", SimpleFileOptions::default())?;
    serde_json::to_writer(&mut zip, &manifest)?;
    zip.start_file("scripts/main.js", SimpleFileOptions::default())?;
    zip.write_all(js)?;
    Ok(zip.finish()?.into_inner())
}

pub fn install_pack(
    dir: &Path,
    bytes: &[u8],
    zip: bool,
    version: Option<&str>,
    log: Log,
) -> Result<String, String> {
    let built;
    let data = if zip {
        let mut archive =
            ZipArchive::new(Cursor::new(bytes)).map_err(|e| format!("Invalid GP-Next ZIP: {e}"))?;
        let manifest = archive.by_name("pack.json");
        if !manifest
            .map_err(|e| format!("Cannot read pack.json at the root of the ZIP: {e}"))?
            .is_file()
        {
            return Err("Expected a pack.json file at the root of the ZIP".into());
        }
        bytes
    } else {
        built = build_pack(bytes, version).map_err(|e| format!("Cannot build Cherry pack: {e}"))?;
        &built
    };
    let path = dir.join(PACK);
    fs::create_dir_all(dir.join("packs"))
        .map_err(|e| format!("Cannot create GP-Next packs directory: {e}"))?;
    atomic_write(&path, |f| f.write_all(data))
        .map_err(|e| format!("Cannot install {}: {e}", path.display()))?;
    let message = format!("Installed Cherry pack at {}", path.display());
    log("info", &message);
    Ok(message)
}

pub fn uninstall_pack(dir: &Path, log: Log) -> Result<String, String> {
    let path = dir.join(PACK);
    let message = match fs::remove_file(&path) {
        Ok(()) => "Removed Cherry pack",
        Err(e) if e.kind() == io::ErrorKind::NotFound => "Cherry pack is already absent",
        Err(e) => return Err(format!("Cannot remove {}: {e}", path.display())),
    };
    log("info", message);
    Ok(message.into())
}
