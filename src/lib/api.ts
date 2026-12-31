import type {
	ActionResult,
	BootstrapData,
	GameTarget,
	InjectMethod,
	PayloadInfo,
	TargetStatus,
	UpdateStatus
} from './types';

export const DESKTOP_REQUIRED = 'Desktop runtime required for game detection and injection.';
const DEFAULT_REMOTE_URL = 'https://raw.githubusercontent.com/marcusccp/cherry-internal/main/cherry.js';

export const isTauriRuntime = () => typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

export const errorText = (error: unknown) => (error instanceof Error ? error.message : String(error));

async function run<T>(command: string, args?: Record<string, unknown>): Promise<T> {
	if (!isTauriRuntime()) throw new Error(DESKTOP_REQUIRED);
	const { invoke } = await import('@tauri-apps/api/core');
	return invoke<T>(command, args);
}

export function emptyPayload(): PayloadInfo {
	return {
		sourceMode: 'local',
		localPath: null,
		remoteUrl: DEFAULT_REMOTE_URL,
		ready: false,
		version: null,
		sha256Short: null,
		sizeBytes: null,
		isGpnextZip: false,
		updatedAt: null,
		error: null
	};
}

export async function bootstrap(): Promise<BootstrapData> {
	if (isTauriRuntime()) return run('bootstrap');
	return {
		platform: { os: 'browser', arch: '', loaderVersion: '0.1.0' },
		config: {
			selectedTargetPath: null,
			payloadMode: 'local',
			localPayloadPath: null,
			remotePayloadUrl: DEFAULT_REMOTE_URL,
			preferredMethod: null,
			autoUpdate: true
		},
		payload: emptyPayload(),
		targets: []
	};
}

export const inspectTargetPath = (path: string) => run<GameTarget>('inspect_target_path', { path });

export const setLocalPayload = (path: string) => run<PayloadInfo>('set_local_payload', { path });

export const checkTargetRunning = (executablePath: string) =>
	run<TargetStatus>('check_target_running', { executablePath });

export const launchAndInject = (targetPath: string, method: InjectMethod) =>
	run<ActionResult>('launch_and_inject', { targetPath, method });

export const checkForUpdates = () => run<UpdateStatus>('check_for_updates');

export const applyModUpdate = (url: string | null) => run<PayloadInfo>('apply_mod_update', { url });

export type LoaderUpdate = { version: string; percent: number };

/** Restarts the app once a newer loader is installed, so it only comes back when there is none. */
export async function updateLoader(onprogress: (update: LoaderUpdate) => void) {
	const { listen } = await import('@tauri-apps/api/event');
	const stop = await listen<LoaderUpdate>('cherry://update', (event) => onprogress(event.payload));
	return run<boolean>('update_loader').finally(stop);
}

type PickOptions = { title: string; directory: boolean; filters?: { name: string; extensions: string[] }[] };

async function pick(options: PickOptions): Promise<string | null> {
	const { open } = await import('@tauri-apps/plugin-dialog');
	const picked = await open({ ...options, multiple: false });
	return typeof picked === 'string' ? picked : null;
}

// macOS game installs are .app bundles, which the folder picker will not select.
export const pickGamePath = (os: string) =>
	pick({ title: 'Locate PvZ2 Gardendless', directory: os !== 'macos' });

export const pickPayloadFile = () =>
	pick({
		title: 'Select Cherry mod file',
		directory: false,
		filters: [{ name: 'Cherry mod', extensions: ['js', 'zip'] }]
	});

export async function closeWindow() {
	const { getCurrentWindow } = await import('@tauri-apps/api/window');
	await getCurrentWindow().close();
}
