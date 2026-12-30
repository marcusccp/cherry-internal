<script lang="ts">
	import { CHANGELOG, DEVLOG } from './notes';

	let dialog = $state<HTMLDialogElement>();
	let panel = $state<HTMLDivElement>();
	let tab = $state<'changelog' | 'devlog'>('changelog');
	let closing = $state(false);

	export function open() {
		tab = 'changelog';
		closing = false;
		dialog?.showModal();
		panel?.scrollTo(0, 0);
	}

	function close() {
		if (closing) return;
		closing = true;
		// The fade never runs under reduced motion, so close at once.
		if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) dialog?.close();
	}

	function select(next: typeof tab) {
		tab = next;
		panel?.scrollTo(0, 0);
	}
</script>

<dialog
	bind:this={dialog}
	class:closing
	aria-label="What changed in Cherry"
	oncancel={(event) => {
		event.preventDefault();
		close();
	}}
	onclick={(event) => event.target === dialog && close()}
	onanimationend={(event) => event.target === dialog && closing && dialog?.close()}
>
	<div class="sheet">
		<header data-tauri-drag-region>
			<div class="tabs">
				<button type="button" aria-pressed={tab === 'changelog'} onclick={() => select('changelog')}>Changelog</button>
				<button type="button" aria-pressed={tab === 'devlog'} onclick={() => select('devlog')}>Devlog</button>
			</div>
			<button type="button" class="close" onclick={close}>Close</button>
		</header>

		<!-- svelte-ignore a11y_no_noninteractive_tabindex (keyboard users need to scroll the notes) -->
		<div bind:this={panel} class="body" role="region" aria-label={tab === 'changelog' ? 'Changelog' : 'Devlog'} tabindex="0">
			{#if tab === 'changelog'}
				{#each CHANGELOG as release (release.version)}
					<section>
						<h2>v{release.version}{#if release.date}<small>{release.date}</small>{/if}</h2>
						<ul>
							{#each release.changes as change (change)}<li>{change}</li>{/each}
							<li>Removed Herobrine.</li>
						</ul>
					</section>
				{/each}
			{:else}
				{#each DEVLOG as post (post.title)}
					<section>
						<h2>{post.title}</h2>
						<small>{post.date}</small>
						{#each post.body as paragraph (paragraph)}<p>{paragraph}</p>{/each}
					</section>
				{/each}
			{/if}
		</div>
	</div>
</dialog>

<style>
	dialog {
		width: auto;
		height: auto;
		max-width: none;
		max-height: none;
		margin: 0;
		inset: 6px;
		padding: 0;
		border: 1px solid #2f2f2f;
		border-radius: 6px;
		background: #181818;
		color: #b8b6bc;
		overflow: hidden;
	}

	dialog[open] {
		animation: sheet-in 260ms cubic-bezier(0.22, 1, 0.36, 1) both;
	}

	/* The desktop window is transparent, so the dimmer follows its rounded corners. */
	dialog::backdrop {
		background: rgba(8, 8, 8, 0.72);
		border-radius: 10px;
		animation: dim-in 200ms ease-out both;
	}

	dialog.closing {
		animation: sheet-out 160ms ease-in both;
	}

	dialog.closing::backdrop {
		animation: dim-out 160ms ease-in both;
	}

	@keyframes sheet-in {
		from {
			opacity: 0;
			transform: translateY(8px);
		}
	}

	@keyframes sheet-out {
		to {
			opacity: 0;
			transform: translateY(6px);
		}
	}

	@keyframes dim-in {
		from { opacity: 0; }
	}

	@keyframes dim-out {
		to { opacity: 0; }
	}

	.sheet {
		display: flex;
		flex-direction: column;
		height: 100%;
	}

	header {
		flex: none;
		display: flex;
		align-items: center;
		justify-content: space-between;
		height: 30px;
		padding: 0 6px 0 4px;
		background: #202020;
		border-bottom: 1px solid #2b2b2b;
	}

	.tabs {
		display: flex;
		height: 100%;
	}

	.tabs button {
		position: relative;
		padding: 0 8px;
		border: 0;
		background: none;
		font-size: 11px;
		color: #96949a;
		cursor: pointer;
	}

	.tabs button:hover {
		color: #ecebed;
	}

	.tabs button[aria-pressed='true'] {
		color: #f3f3f3;
	}

	.tabs button[aria-pressed='true']::after {
		content: '';
		position: absolute;
		inset: auto 8px -1px;
		height: 1px;
		background: #c95658;
	}

	.close {
		height: 20px;
		padding: 0 9px;
		border: 1px solid #2f2f2f;
		border-radius: 3px;
		background: #1a1a1a;
		font-size: 10.5px;
		color: #b4b2b8;
		cursor: pointer;
	}

	.close:hover {
		background: #242424;
		border-color: #3a3a3a;
		color: #ecebed;
	}

	button:focus-visible,
	.body:focus-visible {
		outline-offset: -2px;
	}

	.body {
		flex: 1;
		min-height: 0;
		overflow-y: auto;
		overscroll-behavior: contain;
		padding: 10px 12px 12px;
		font-size: 11px;
		line-height: 1.45;
		scrollbar-width: thin;
		scrollbar-color: #3a3a3a transparent;
	}

	section + section {
		margin-top: 12px;
		padding-top: 10px;
		border-top: 1px solid #262626;
	}

	h2 {
		margin: 0;
		font-size: 12px;
		line-height: 1.3;
		color: #f3f3f3;
	}

	h2 small {
		margin-left: 6px;
	}

	small {
		font-size: 10px;
		color: #96949a;
	}

	ul {
		margin: 5px 0 0;
		padding-left: 13px;
	}

	li + li {
		margin-top: 3px;
	}

	li::marker {
		color: #c95658;
	}

	p {
		margin: 6px 0 0;
	}

	@media (pointer: coarse) {
		header {
			height: 44px;
		}

		.close {
			height: 44px;
			min-width: 52px;
		}
	}
</style>
