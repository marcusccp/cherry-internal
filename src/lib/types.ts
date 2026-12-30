export type InjectMethod =
	| 'gpNextPack'
	| 'electronAsarPatch'
	| 'electronUnpackedPatch'
	| 'electronCdp'
	| 'tauriWebview2Cdp'
	| 'tauriMacosHook'
	| 'tauriLinuxHook';

export interface GameTarget {
	id: string;
	name: string;
	path: string;
	executablePath: string;
	kind: 'electronAsar' | 'electronUnpacked' | 'tauriGpNext' | 'tauriVanilla';
	version: string | null;
	asarPath: string | null;
	unpackedDir: string | null;
	gpNextDir: string | null;
	installed: boolean;
	running: boolean;
	injected: boolean;
	installDetail: string | null;
	hardenedRuntime: boolean | null;
	supportedMethods: InjectMethod[];
	iconDataUrl: string | null;
}

export type TargetStatus = { running: boolean; injected: boolean };

export interface PayloadInfo {
	sourceMode: string;
	localPath: string | null;
	remoteUrl: string;
	ready: boolean;
	version: string | null;
	sha256Short: string | null;
	sizeBytes: number | null;
	isGpnextZip: boolean;
	updatedAt: string | null;
	error: string | null;
}

export interface AppConfig {
	selectedTargetPath: string | null;
	payloadMode: string;
	localPayloadPath: string | null;
	remotePayloadUrl: string;
	preferredMethod: InjectMethod | null;
	autoUpdate: boolean;
}

export interface UpdateStatus {
	modUpdateAvailable: boolean;
	modRemoteVersion: string | null;
	modRemoteSha256: string | null;
	modDownloadUrl: string | null;
	loaderUpdateAvailable: boolean;
	currentLoaderVersion: string;
	latestLoaderVersion: string | null;
	latestLoaderUrl: string | null;
	checkedAt: string;
	message: string;
	error: string | null;
}

export interface PlatformInfo {
	os: string;
	arch: string;
	loaderVersion: string;
}

export interface ActionResult {
	ok: boolean;
	message: string;
	target: GameTarget | null;
}

export type BootstrapData = {
	platform: PlatformInfo;
	config: AppConfig;
	payload: PayloadInfo;
	targets: GameTarget[];
};

