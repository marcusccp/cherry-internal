use serde::{Deserialize, Serialize};

macro_rules! api {
    ($($item:item)*) => {$(
        #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "camelCase")]
        $item
    )*};
}

api! {
    #[derive(Copy, Hash)]
    pub enum TargetKind {
        ElectronAsar,
        ElectronUnpacked,
        TauriGpNext,
        TauriVanilla,
    }
    #[derive(Copy, Hash)]
    pub enum InjectMethod {
        GpNextPack,
        ElectronAsarPatch,
        ElectronUnpackedPatch,
        ElectronCdp,
        TauriWebview2Cdp,
        TauriMacosHook,
        TauriLinuxHook,
    }
    pub struct GameTarget {
        pub id: String,
        pub name: String,
        pub path: String,
        pub executable_path: String,
        pub kind: TargetKind,
        pub version: Option<String>,
        pub asar_path: Option<String>,
        pub unpacked_dir: Option<String>,
        pub gp_next_dir: Option<String>,
        pub installed: bool,
        pub running: bool,
        pub injected: bool,
        pub install_detail: Option<String>,
        pub hardened_runtime: Option<bool>,
        pub icon_data_url: Option<String>,
        pub supported_methods: Vec<InjectMethod>,
    }
    #[derive(Default)]
    pub struct PayloadInfo {
        pub source_mode: String,
        pub local_path: Option<String>,
        pub remote_url: String,
        pub ready: bool,
        pub version: Option<String>,
        pub sha256_short: Option<String>,
        pub size_bytes: Option<u64>,
        pub is_gpnext_zip: bool,
        pub updated_at: Option<String>,
        pub error: Option<String>,
    }
    #[serde(default)]
    pub struct AppConfig {
        pub selected_target_path: Option<String>,
        pub payload_mode: String,
        pub local_payload_path: Option<String>,
        pub remote_payload_url: String,
        pub preferred_method: Option<InjectMethod>,
        pub auto_update: bool,
    }
    #[derive(Default)]
    pub struct UpdateStatus {
        pub mod_update_available: bool,
        pub mod_remote_version: Option<String>,
        pub mod_remote_sha256: Option<String>,
        pub mod_download_url: Option<String>,
        pub loader_update_available: bool,
        pub current_loader_version: String,
        pub latest_loader_version: Option<String>,
        pub latest_loader_url: Option<String>,
        pub checked_at: String,
        pub message: String,
        pub error: Option<String>,
    }
    pub struct PlatformInfo {
        pub os: String,
        pub arch: String,
        pub loader_version: String,
    }
    pub struct BootstrapData {
        pub platform: PlatformInfo,
        pub config: AppConfig,
        pub payload: PayloadInfo,
        pub targets: Vec<GameTarget>,
    }
    pub struct ActionResult {
        pub ok: bool,
        pub message: String,
        pub target: Option<GameTarget>,
    }
    pub struct ResolvedPayload {
        pub bytes: Vec<u8>,
        pub text: Option<String>,
        pub is_zip: bool,
        pub version: Option<String>,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetStatus {
    pub running: bool,
    pub injected: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            selected_target_path: None,
            payload_mode: "local".into(),
            local_payload_path: None,
            remote_payload_url:
                "https://raw.githubusercontent.com/marcusccp/cherry-internal/main/cherry.js".into(),
            preferred_method: None,
            auto_update: true,
        }
    }
}
