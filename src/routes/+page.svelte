<script lang="ts">
	import '../app.css';
	import { onMount, tick } from 'svelte';
	import * as api from '$lib/api';
	import Notes from '$lib/Notes.svelte';
	import { CHANGELOG } from '$lib/notes';
	import { AUTO_ORDER } from '$lib/methods';
	import type { GameTarget } from '$lib/types';

	const desktop = api.isTauriRuntime();
	const launchRequired = 'Launch PvZ2 Gardendless first';
	const prefersReducedMotion = () => window.matchMedia('(prefers-reduced-motion: reduce)').matches;

	let phase = $state<'boot' | 'select' | 'injecting'>('boot');
	let bootState = $state<'in' | 'out'>('in');
	let bootLabel = $state('');
	let platformOs = $state('');
	let target = $state<GameTarget | null>(null);
	let payload = $state(api.emptyPayload());
	let selected = $state(false);
	let targetRunning = $state(false);
	let errorMessage = $state('');
	let bootFailed = $state(false);
	let busy = $state(false);
	let progress = $state<28 | 72 | 100>(28);
	let displayProgress = $state(0);
	let loaderUpdate = $state<api.LoaderUpdate | null>(null);
	let resolveProgressFull: (() => void) | undefined;
	let outro = $state<'none' | 'text' | 'bar' | 'chrome' | 'window'>('none');
	let app = $state<HTMLDivElement>();
	let injectButton = $state<HTMLButtonElement>();
	let notes = $state<Notes>();
	let firstBoot = true;
	let disposed = false;
	let cancelDelay: (() => void) | undefined;

	const versionLabel = $derived.by(() => {
		const raw = (payload.version ?? CHANGELOG[0].version).trim().replace(/^v/i, '');
		return `v${/[a-z]$/i.test(raw) ? raw : `${raw}r`}`;
	});
	const tileLocked = $derived(!!target && !targetRunning);
	const ready = $derived(selected && !!target && !tileLocked && payload.ready);
	const canUseInject = $derived(!tileLocked && (ready || (!!target && !payload.ready)));
	const statusLabel = $derived(
		errorMessage ||
			(!target
				? 'Game not found. Click tile to locate.'
				: tileLocked
					? 'Waiting for game'
					: !payload.ready
						? 'Select cherry.js'
						: 'Process found')
	);
	const progressLabel = { 28: 'Preparing Cherry...', 72: 'Injecting...', 100: 'Success!' };

	function delay(ms: number) {
		return new Promise<void>((resolve) => {
			function settle() {
				clearTimeout(timer);
				cancelDelay = undefined;
				resolve();
			}

			const timer = setTimeout(settle, ms);
			cancelDelay = settle;
		});
	}

	const motionDelay = (ms: number) => (prefersReducedMotion() ? Promise.resolve() : delay(ms));

	async function swapBootLabel(next: string) {
		bootState = 'out';
		await waitForOutro(210);
		if (disposed) return;
		bootLabel = next;
		bootState = 'in';
	}

	async function init() {
		const bootPromise = api.bootstrap();
		const bootResult = Promise.allSettled([bootPromise]);
		cancelDelay?.();
		outro = 'none';
		phase = 'boot';
		bootLabel = '';
		bootFailed = false;
		errorMessage = '';

		if (firstBoot) {
			firstBoot = false;
			await motionDelay(1040);
			if (disposed) return;
		}

		bootState = 'in';
		bootLabel = 'Initializing';
		const [[boot]] = await Promise.all([bootResult, motionDelay(780)]);
		if (disposed) return;
		if (boot.status === 'rejected') {
			errorMessage = api.errorText(boot.reason);
			bootFailed = true;
		} else {
			const data = boot.value;
			platformOs = data.platform.os;
			payload = data.payload;
			target = data.targets.find((game) => game.path === data.config.selectedTargetPath) ?? data.targets[0] ?? null;
			targetRunning = target?.running ?? false;
			selected = false;
		}

		if (desktop && boot.status === 'fulfilled') {
			const loaderPromise = boot.value.config.autoUpdate ? updateLoader() : undefined;
			await swapBootLabel('Checking for updates');
			if (disposed) return;
			const [updatedPayload] = await Promise.all([Promise.resolve(loaderPromise).then(updatePayload), motionDelay(720)]);
			if (disposed) return;
			if (updatedPayload?.ready) payload = updatedPayload;
		}

		bootState = 'out';
		await motionDelay(220);
		if (disposed) return;
		bootLabel = '';
		phase = 'select';
	}

	async function updateLoader() {
		try {
			await api.updateLoader((update) => (loaderUpdate = update));
		} catch {
			// Without a connection there is nothing to say. A started update that broke off is worth a word.
			if (loaderUpdate) errorMessage = 'Update failed. This version still works.';
		}
		loaderUpdate = null;
	}

	async function updatePayload() {
		try {
			const update = await api.checkForUpdates();
			if (!disposed && update.modUpdateAvailable) return await api.applyModUpdate(update.modDownloadUrl);
		} catch {
			// Offline startup can continue with the already resolved payload.
		}
	}

	function setTarget(game: GameTarget) {
		target = game;
		targetRunning = game.running;
	}

	async function chooseGame() {
		if (busy || tileLocked) return;
		if (target) {
			selected = !selected;
			errorMessage = '';
			return;
		}

		busy = true;
		try {
			if (!desktop) throw new Error(api.DESKTOP_REQUIRED);
			const path = await api.pickGamePath(platformOs);
			if (!path || disposed) return;
			const game = await api.inspectTargetPath(path);
			if (disposed) return;
			setTarget(game);
			selected = game.running;
			bootFailed = false;
			errorMessage = '';
		} catch (error) {
			if (!disposed) errorMessage = api.errorText(error);
		} finally {
			busy = false;
		}
	}

	async function useInject() {
		const game = target;
		if (!game || !canUseInject || busy || outro !== 'none') return;
		busy = true;
		try {
			if (!payload.ready) {
				const path = await api.pickPayloadFile();
				if (!path || disposed) return;
				const next = await api.setLocalPayload(path);
				if (disposed) return;
				payload = next;
				errorMessage = next.error ?? '';
				return;
			}

			errorMessage = '';
			const status = desktop ? await api.checkTargetRunning(game.executablePath) : null;
			if (disposed || outro !== 'none') return;
			if (status) targetRunning = status.running;
			if (status?.injected) {
				await finish();
				return;
			}
			if (status && !status.running) {
				errorMessage = launchRequired;
				return;
			}

			const method = AUTO_ORDER.find(
				(option) =>
					game.supportedMethods.includes(option) &&
					!(option === 'tauriMacosHook' && game.hardenedRuntime === true)
			);
			if (!method) throw new Error('No supported injection method found.');

			progress = 28;
			displayProgress = prefersReducedMotion() ? 28 : 0;
			phase = 'injecting';
			await motionDelay(400);
			if (disposed) return;
			progress = 72;

			const [result] = await Promise.all([api.launchAndInject(game.path, method), motionDelay(400)]);
			if (disposed) return;
			if (result.target) setTarget(result.target);
			if (!result.ok) throw new Error(result.message || 'Injection failed.');
			await finish();
		} catch (error) {
			if (disposed) return;
			errorMessage = api.errorText(error);
			if (phase === 'injecting') {
				selected = true;
				await showSelection();
			}
		} finally {
			busy = false;
		}
	}

	async function exitApp() {
		if (outro !== 'none' || !desktop) return;
		cancelDelay?.();
		outro = 'window';
		await waitForOutro(250, false);
		if (!disposed) await api.closeWindow();
	}

	async function showSelection() {
		cancelDelay?.();
		outro = 'none';
		phase = 'select';
		await tick();
		injectButton?.focus();
	}

	async function waitForOutro(ms: number, subtree = true) {
		await tick();
		if (disposed) return;
		const animations = app?.getAnimations({ subtree }) ?? [];
		await Promise.all([
			motionDelay(ms),
			Promise.allSettled(animations.map((animation) => animation.finished))
		]);
	}

	async function waitForProgressEnd() {
		if (prefersReducedMotion() || displayProgress >= 100) return;
		const timeout = delay(1500);
		resolveProgressFull = cancelDelay;
		await timeout;
		resolveProgressFull = undefined;
	}

	async function finish() {
		if (phase !== 'injecting') displayProgress = prefersReducedMotion() ? 100 : 0;
		progress = 100;
		phase = 'injecting';
		await waitForProgressEnd();
		if (disposed) return;
		displayProgress = 100;
		await delay(desktop ? (prefersReducedMotion() ? 520 : 220) : 1100);
		if (disposed) return;

		if (!desktop) {
			await showSelection();
			return;
		}

		if (!prefersReducedMotion()) {
			outro = 'text';
			await waitForOutro(190);
			if (disposed) return;
			outro = 'bar';
			await waitForOutro(350);
			if (disposed) return;
			outro = 'chrome';
			await waitForOutro(200);
			if (disposed) return;
			outro = 'window';
			await waitForOutro(350, false);
		}

		if (!disposed) await api.closeWindow();
	}

	onMount(() => {
		const blockMenu = (event: MouseEvent) => event.preventDefault();
		const blockKeys = (event: KeyboardEvent) => {
			const key = event.key.toUpperCase();
			if (
				key === 'F12' ||
				((event.ctrlKey || event.metaKey) && event.shiftKey && (key === 'I' || key === 'J' || key === 'C')) ||
				((event.ctrlKey || event.metaKey) && key === 'U')
			) {
				event.preventDefault();
			}
		};
		if (desktop) {
			window.addEventListener('contextmenu', blockMenu);
			window.addEventListener('keydown', blockKeys);
		}
		void init();
		return () => {
			disposed = true;
			cancelDelay?.();
			if (desktop) {
				window.removeEventListener('contextmenu', blockMenu);
				window.removeEventListener('keydown', blockKeys);
			}
		};
	});

	$effect(() => {
		if (phase !== 'injecting') return;
		if (prefersReducedMotion()) {
			displayProgress = progress;
			if (progress >= 100) resolveProgressFull?.();
			return;
		}

		let last = performance.now();
		let frame = requestAnimationFrame(updateProgress);

		function updateProgress(now: number) {
			const dt = Math.min(Math.max((now - last) / 1000, 0), 0.05);
			last = now;
			const alpha = 1 - Math.exp(-6.2 * dt);
			const next = displayProgress + (progress - displayProgress) * alpha;
			displayProgress = Math.abs(progress - next) < 0.35 ? progress : next;
			if (progress >= 100 && displayProgress >= 100) resolveProgressFull?.();
			frame = requestAnimationFrame(updateProgress);
		}

		return () => cancelAnimationFrame(frame);
	});

	$effect(() => {
		if (phase === 'select' && !targetRunning) selected = false;
	});

	$effect(() => {
		const executablePath = target?.executablePath;
		if (!desktop || phase !== 'select' || !executablePath || busy) return;
		let stale = false;
		let pending = false;

		async function poll(path: string) {
			if (document.hidden || pending) return;
			pending = true;
			const status = await api.checkTargetRunning(path).catch(() => null);
			pending = false;
			if (stale || !status) return;
			targetRunning = status.running;
			if (status.running && errorMessage === launchRequired) errorMessage = '';
		}

		void poll(executablePath);
		const timer = setInterval(() => void poll(executablePath), 1000);
		return () => {
			stale = true;
			clearInterval(timer);
		};
	});
</script>

<div class="frame">
	<div
		bind:this={app}
		class="app"
		class:closing={outro === 'window'}
		class:quick-close={outro === 'window' && phase === 'select'}
		inert={outro === 'window'}
	>
		<header
			class="titlebar"
			class:exiting={phase === 'injecting' && (outro === 'chrome' || outro === 'window')}
			data-tauri-drag-region
		>
			<span class="brand" data-tauri-drag-region>
				<img class="title-logo" src="/assets/logo.webp" alt="" width="15" height="15" draggable="false" />
				<span class="title">cherry</span>
			</span>
		</header>

		{#if phase === 'boot'}
			<main class="center">
				<div class="boot-stage" role="status">
					{#if loaderUpdate}
						<p class="boot-label">Updating to v{loaderUpdate.version}</p>
					{:else if bootLabel}
						{#key bootLabel}
							<p class="boot-label" class:exiting={bootState === 'out'}>{bootLabel}</p>
						{/key}
					{/if}
				</div>
				{#if loaderUpdate}
					<div class="bar-track" role="progressbar" aria-label="Update progress" aria-valuemin={0} aria-valuemax={100} aria-valuenow={loaderUpdate.percent}>
						<div class="bar-fill" style:width="{loaderUpdate.percent}%"></div>
					</div>
				{/if}
			</main>
		{:else if phase === 'select'}
			<main class="selection">
				<div class="game-tile-wrap">
					<button
						type="button"
						class="game-tile"
						class:selected
						class:locked={tileLocked}
						aria-label={target ? undefined : 'Locate PvZ2 Gardendless'}
						aria-pressed={target ? selected : undefined}
						aria-disabled={busy || tileLocked}
						onclick={chooseGame}
					>
						{#if target?.iconDataUrl}
							<img class="game-icon" src={target.iconDataUrl} alt="" width="34" height="34" draggable="false" />
						{:else}
							<svg class="plant-icon" width="28" height="28" viewBox="0 0 42 42" fill="none" aria-hidden="true">
								<path
									d="M20 35v-8c0-13 6-19 15-20 0 10-5 17-15 18M20 29C12 29 7 24 7 16c7 0 11 3 13 9"
									stroke="currentColor"
									stroke-width="2"
									stroke-linecap="round"
									stroke-linejoin="round"
								/>
							</svg>
						{/if}
						<span>PvZ2 Gardendless</span>
					</button>
				</div>

				<div class="status-row">
					<p class="status" class:error={!!errorMessage} role="status" title={statusLabel}>{statusLabel}</p>
					{#if bootFailed}
						<button type="button" class="retry" aria-disabled={busy} onclick={() => !busy && init()}>Retry</button>
					{/if}
				</div>

				<div class="actions">
					<button
						bind:this={injectButton}
						type="button"
						class="inject-btn"
						class:ready
						class:actionable={canUseInject && !busy}
						aria-disabled={!canUseInject || busy}
						aria-label={target && !payload.ready ? 'Inject: select cherry.js' : undefined}
						onclick={useInject}
					>Inject</button>
					<button type="button" class="exit-btn" aria-disabled={!desktop} onclick={exitApp}>Exit</button>
				</div>
			</main>
		{:else}
			<main class="center progress">
				{#key progress}
					<p class="progress-label" class:exiting={outro !== 'none'} role="status">{progressLabel[progress]}</p>
				{/key}
				<div
					class="bar-track"
					class:exiting={outro !== 'none' && outro !== 'text'}
					role="progressbar"
					aria-label="Injection progress"
					aria-valuemin={0}
					aria-valuemax={100}
					aria-valuenow={progress}
				>
					<div class="bar-fill" style:width={displayProgress.toFixed(2) + '%'}></div>
				</div>
			</main>
		{/if}
		{#if phase !== 'boot'}
			<button
				type="button"
				class="version"
				class:entering={phase === 'select'}
				class:fading={phase === 'injecting' && outro !== 'none'}
				disabled={phase !== 'select'}
				title="Changelog and devlog"
				aria-haspopup="dialog"
				onclick={() => notes?.open()}
			>{versionLabel}</button>
		{/if}
		<Notes bind:this={notes} />
	</div>
</div>

<style>
	.frame {
		width: 100%;
		height: 100dvh;
		padding: clamp(0px, (100dvh - 204px) / 2, 18px) clamp(0px, (100vw - 280px) / 2, 18px);
		display: grid;
		place-items: center;
		background: #0d0d0d;
	}

	:global(html[data-desktop]) .frame {
		padding: 0;
		display: flex;
		background: transparent;
	}

	.app {
		--ease-out: cubic-bezier(0.16, 1, 0.3, 1);
		--ease-quint-out: cubic-bezier(0.22, 1, 0.36, 1);
		--ease-quart-in: cubic-bezier(0.5, 0, 0.75, 0);
		--ease-in: cubic-bezier(0.7, 0, 0.84, 0);
		position: relative;
		display: flex;
		flex: 1;
		flex-direction: column;
		width: 100%;
		height: 100%;
		min-width: 0;
		min-height: 0;
		overflow: hidden;
		background: #1c1c1c;
		border-radius: 10px;
		box-shadow: none;
		transform-origin: center center;
		animation: window-in 380ms var(--ease-out) both;
	}

	@media (min-width: 356px) and (min-height: 268px) {
		:global(html:not([data-desktop])) .app {
			width: 316px;
			height: 228px;
			flex: none;
		}
	}

	.app.closing {
		animation: window-out 340ms var(--ease-in) both;
		pointer-events: none;
	}

	.app.closing.quick-close {
		animation: fade-out 240ms var(--ease-quint-out) both;
	}

	@keyframes window-out {
		to {
			opacity: 0;
			transform: scale(0.12);
		}
	}

	@keyframes window-in {
		from {
			opacity: 0;
			transform: scale(0.12);
		}

		to {
			opacity: 1;
			transform: scale(1);
		}
	}

	.titlebar {
		position: relative;
		height: 30px;
		flex: none;
		overflow: hidden;
		background: transparent;
		display: flex;
		align-items: center;
		justify-content: center;
		user-select: none;
		-webkit-user-select: none;
	}

	.titlebar::before,
	.titlebar::after {
		content: '';
		position: absolute;
		pointer-events: none;
	}

	.titlebar::before {
		inset: 0;
		background: #232323;
		animation: fade-in 260ms var(--ease-out) 360ms both;
	}

	.titlebar::after {
		left: 0;
		right: 0;
		bottom: 0;
		height: 1px;
		background: #c95658;
		transform-origin: right center;
		animation: accent-rtl 320ms var(--ease-quint-out) 720ms both;
	}

	.titlebar.exiting::before {
		animation: fade-out 180ms var(--ease-in) both;
	}

	.titlebar.exiting::after {
		animation: accent-out 190ms var(--ease-in) both;
	}

	@keyframes accent-out {
		to {
			transform: scaleX(0);
			opacity: 0;
		}
	}

	@keyframes accent-rtl {
		from {
			opacity: 0.4;
			transform: scaleX(0);
		}

		to {
			opacity: 1;
			transform: scaleX(1);
		}
	}

	.brand {
		position: relative;
		z-index: 1;
		display: inline-flex;
		align-items: center;
		gap: 6px;
		animation: brand-drop 380ms var(--ease-quint-out) 380ms both;
	}

	.titlebar.exiting .brand {
		animation: brand-out 180ms var(--ease-in) both;
	}

	@keyframes brand-out {
		to {
			opacity: 0;
			transform: translateY(-10px);
		}
	}

	@keyframes brand-drop {
		from {
			opacity: 0;
			transform: translateY(-8px) scale(0.94);
		}

		99.9%,
		to {
			opacity: 1;
			transform: none;
		}
	}

	.title-logo,
	.title {
		pointer-events: none;
	}

	.title {
		font-size: 13px;
		color: #ecebed;
		text-shadow: 0 1px 0 rgba(0, 0, 0, 0.85);
	}

	.center {
		flex: 1;
		min-height: 0;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		text-align: center;
		font-size: 14px;
	}

	.center p {
		margin: 0;
	}

	.boot-stage {
		min-height: 24px;
	}

	.boot-label {
		color: #ecebed;
		text-shadow: 0 1px 1px rgba(0, 0, 0, 0.85);
		animation: boot-word-in 560ms var(--ease-out) both;
	}

	@keyframes boot-word-in {
		0% {
			opacity: 0;
			color: #78767d;
			letter-spacing: 0.045em;
			transform: translateY(7px) scale(0.97);
			filter: blur(3px);
		}

		45% {
			opacity: 0.72;
			color: #9c9aa1;
			filter: blur(0.4px);
		}

		100% {
			opacity: 1;
			color: #ecebed;
			letter-spacing: 0;
			transform: none;
			filter: blur(0);
		}
	}

	.boot-label.exiting {
		animation: boot-word-out 210ms var(--ease-in) both;
	}

	@keyframes boot-word-out {
		from {
			opacity: 1;
			transform: none;
			filter: blur(0);
		}

		to {
			opacity: 0;
			transform: translateY(-6px) scale(0.985);
			filter: blur(2.5px);
		}
	}

	.selection {
		flex: 1;
		min-height: 0;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 9px;
		padding: 10px 14px 12px;
	}

	.game-tile-wrap {
		flex: none;
		animation: tile-in 820ms both;
	}

	/* Hold the final transform at none so the fill retains no transform matrix. */
	@keyframes tile-in {
		0% {
			opacity: 0;
			transform: translateY(26px) scale(0.95);
			animation-timing-function: cubic-bezier(0.22, 1, 0.36, 1);
		}

		44% {
			opacity: 1;
			transform: translateY(26px) scale(1);
			animation-timing-function: linear;
		}

		48% {
			opacity: 1;
			transform: translateY(26px) scale(1);
			animation-timing-function: var(--ease-out);
		}

		99.9%,
		100% {
			opacity: 1;
			transform: none;
		}
	}

	@keyframes rise-in {
		from {
			opacity: 0;
			transform: translateY(6px);
		}

		to {
			opacity: 1;
			transform: none;
		}
	}

	.game-tile {
		width: 82px;
		height: 76px;
		flex: none;
		border-radius: 6px;
		background: #131313;
		border: 1px solid #282828;
		box-shadow: none;
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 5px;
		padding: 5px 4px;
		font-size: 9.5px;
		color: #b8b6bc;
		cursor: pointer;
		white-space: nowrap;
		transition:
			filter 320ms cubic-bezier(0.22, 1, 0.36, 1),
			opacity 320ms cubic-bezier(0.22, 1, 0.36, 1),
			border-color 180ms ease,
			background-color 180ms ease;
	}

	.game-tile.selected {
		background: #1b1415;
		border-color: #d65557;
		color: #f3f3f3;
	}

	.game-tile.locked {
		opacity: 0.45;
		filter: grayscale(1);
		background: #151515;
		border-color: #242424;
		cursor: not-allowed;
	}

	.game-icon {
		border-radius: 6px;
		object-fit: contain;
	}

	.plant-icon {
		margin-block: 4px;
	}

	.status-row {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 8px;
		width: 100%;
		min-height: 13px;
		font-size: 10px;
		line-height: 13px;
		animation: status-rise 420ms var(--ease-out) 480ms both;
	}

	@keyframes status-rise {
		from {
			opacity: 0;
			transform: translateY(22px);
		}

		99.9%,
		to {
			opacity: 1;
			transform: none;
		}
	}

	.status {
		min-width: 0;
		margin: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		text-align: center;
		color: #b8b6bc;
	}

	.status.error {
		color: #f17b7c;
	}

	.retry {
		flex: none;
		padding: 0 4px;
		border: 0;
		background: none;
		color: #ecebed;
		text-decoration: underline;
		cursor: pointer;
	}

	.actions {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 5px;
		animation: actions-rise 440ms var(--ease-out) 560ms both;
	}

	@keyframes actions-rise {
		from {
			opacity: 0;
			transform: translateY(28px);
		}

		99.9%,
		to {
			opacity: 1;
			transform: none;
		}
	}

	.exit-btn,
	.inject-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		flex: none;
		width: 58px;
		min-width: 58px;
		height: 20px;
		padding: 0;
		border-radius: 3px;
		font-size: 10.5px;
		border: 1px solid #2b2b2b;
		box-shadow: none;
	}

	.exit-btn {
		background: #1a1a1a;
		color: #b4b2b8;
		cursor: pointer;
	}

	.exit-btn:hover {
		background: #242424;
		border-color: #3a3a3a;
		color: #ecebed;
	}

	.inject-btn {
		background: #1f1f1f;
		color: #8c8a90;
		cursor: default;
	}

	.inject-btn.actionable {
		cursor: pointer;
	}

	.inject-btn.ready {
		background: #b64345;
		border-color: #e45859;
		color: #ffffff;
	}

	.inject-btn.ready.actionable:hover {
		background: #c84b4d;
	}

	.progress {
		gap: 12px;
		font-weight: 700;
		color: #f3f3f3;
	}

	.progress-label {
		animation: progress-word-in 280ms var(--ease-out) both;
	}

	@keyframes progress-word-in {
		from {
			opacity: 0;
			transform: translateY(5px) scale(0.98);
			filter: blur(2px);
		}

		to {
			opacity: 1;
			transform: none;
			filter: blur(0);
		}
	}

	.bar-track {
		width: min(184px, calc(100% - 36px));
		height: 5px;
		border-radius: 999px;
		background: #121212;
		border: 1px solid #2a2a2a;
		box-shadow: none;
		overflow: hidden;
		animation: rise-in 280ms var(--ease-out) 90ms both;
	}

	.bar-track.exiting {
		animation:
			bar-collapse 340ms var(--ease-quart-in) both,
			bar-fade 100ms ease-in 240ms both;
	}

	@keyframes bar-collapse {
		from {
			clip-path: inset(0 0% 0 0% round 999px);
		}

		to {
			clip-path: inset(0 50% 0 50% round 999px);
		}
	}

	@keyframes bar-fade {
		from {
			opacity: 1;
		}

		to {
			opacity: 0;
		}
	}

	.bar-fill {
		height: 100%;
		border-radius: 999px;
		background: #e45859;
		box-shadow: none;
	}

	.version {
		position: absolute;
		left: 10px;
		bottom: 9px;
		padding: 0;
		border: 0;
		background: none;
		font-size: 9.5px;
		line-height: 1;
		letter-spacing: 0.01em;
		color: #96949a;
		cursor: pointer;
		user-select: none;
	}

	.version::before {
		position: absolute;
		inset: -9px -10px;
		content: '';
	}

	.version:hover {
		color: #ecebed;
	}

	.version:disabled {
		color: #96949a;
		pointer-events: none;
	}

	.version.entering {
		animation: version-rise 340ms var(--ease-out) 640ms both;
	}

	@keyframes version-rise {
		from {
			opacity: 0;
			transform: translateY(10px);
		}

		99.9%,
		to {
			opacity: 1;
			transform: none;
		}
	}

	@keyframes fade-in {
		from { opacity: 0; }
		to { opacity: 1; }
	}

	@keyframes fade-out {
		to { opacity: 0; }
	}

	.progress-label.exiting,
	.version.fading {
		animation: text-out 180ms var(--ease-in) both;
	}

	@keyframes text-out {
		to {
			opacity: 0;
			transform: scale(0.84) translateY(3px);
			filter: blur(2px);
		}
	}

	@media (pointer: coarse) {
		.exit-btn,
		.inject-btn {
			position: relative;
		}

		.exit-btn::before,
		.inject-btn::before,
		.retry::before {
			position: absolute;
			content: '';
		}

		.exit-btn::before,
		.inject-btn::before {
			inset: -12px 0;
			min-height: 44px;
		}

		.retry {
			position: relative;
			min-width: 44px;
		}

		.retry::before {
			inset: -14px 0;
		}

		.version::before {
			inset: -26px -10px -9px;
		}
	}
</style>
