<script lang="ts">
	import { onMount } from 'svelte';

	type Demo = Window & { __cherry?: { ui: { show(tab: string, page: string): void } } };

	const places = [
		['Send a zombie horde', 'World', 'Spawn'],
		['Cause some chaos', 'Troll', 'Chaos'],
		['Change what ESP shows', 'Visual', 'ESP'],
		['Run a Lua script', 'Scripts', 'Executor']
	];

	let stage = $state<HTMLDivElement>();
	let frame = $state<HTMLIFrameElement>();
	let load = $state(false);
	let status = $state<'waiting' | 'ready' | 'failed'>('waiting');

	const menu = () => (frame?.contentWindow as Demo | null)?.__cherry?.ui;

	function go(tab: string, page: string) {
		menu()?.show(tab, page);
		stage?.scrollIntoView({ block: 'nearest' });
	}

	onMount(() => {
		// The menu is a 1.6 MB script, so it loads only when someone scrolls close to it.
		let timer: ReturnType<typeof setTimeout>;
		const watcher = new IntersectionObserver(
			([entry]) => {
				if (!entry.isIntersecting) return;
				watcher.disconnect();
				load = true;
				timer = setTimeout(() => status === 'waiting' && (status = 'failed'), 20000);
			},
			{ rootMargin: '80px' }
		);
		watcher.observe(stage!);

		function onmessage(event: MessageEvent) {
			if (event.origin === location.origin && event.data === 'cherry-ready') status = 'ready';
		}

		window.addEventListener('message', onmessage);
		return () => {
			watcher.disconnect();
			clearTimeout(timer);
			window.removeEventListener('message', onmessage);
		};
	});
</script>

<section id="menu" aria-labelledby="menu-heading">
	<h2 id="menu-heading">Try the real menu</h2>
	<p class="lead">This is Cherry itself, running on a practice lawn. Open the tabs, flip the switches and see what happens.</p>

	<div class="stage" bind:this={stage}>
		<div class="screen">
			<picture class={{ hidden: status === 'ready' }}>
				<source media="(max-width: 700px)" srcset="/img/menu-troll-phone.webp" width="1110" height="1253" />
				<img src="/img/menu-troll.webp" width="2244" height="1479" alt="The Cherry menu open on the Troll tab" loading="lazy" />
			</picture>
			{#if load}
				<iframe bind:this={frame} src="/play/index.html" title="Cherry menu, live demo" class={{ ready: status === 'ready' }}></iframe>
			{/if}
			{#if load && status !== 'ready'}
				<p class="loading" role="status">{status === 'failed' ? 'The menu did not load. Reload the page to try again.' : 'Loading the menu'}</p>
			{/if}
		</div>
	</div>

	<noscript><p class="lead">Turn on JavaScript to play with the lawn and the menu. Downloads and docs work without it.</p></noscript>

	<div class="places" role="group" aria-label="Things to try">
		{#each places as [label, tab, page] (label)}
			<button type="button" class="press dark" disabled={status !== 'ready'} onclick={() => go(tab, page)}>{label}</button>
		{/each}
	</div>
	<p class="links"><a href="/docs/features.html">See every feature</a></p>
</section>

<style>
	section {
		width: var(--page);
		margin: 0 auto;
	}

	.lead {
		max-width: 58ch;
		margin-top: 12px;
		color: var(--soft);
		font-size: 18px;
	}

	.stage {
		position: relative;
		margin-top: 28px;
		border: 3px solid var(--ink);
		border-radius: 8px;
		overflow: hidden;
	}

	.screen {
		position: relative;
		aspect-ratio: 16 / 9;
		background: url(/img/game/yard-night.avif) 0 0 / 100% 100%;
		overflow: hidden;
	}

	picture img {
		position: absolute;
		top: 50%;
		left: 22px;
		width: min(64%, 636px);
		translate: 0 -50%;
	}

	.hidden {
		visibility: hidden;
	}

	iframe {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		border: 0;
		opacity: 0;
	}

	iframe.ready {
		opacity: 1;
		transition: opacity 240ms ease-out;
	}

	.loading {
		position: absolute;
		right: 16px;
		bottom: 14px;
		padding: 6px 12px;
		border-radius: 5px;
		background: var(--panel);
		font-size: 14px;
	}

	.places {
		display: flex;
		flex-wrap: wrap;
		gap: 12px 10px;
		margin-top: 20px;
	}

	.places button:disabled {
		opacity: 0.6;
		cursor: default;
	}

	.links {
		margin-top: 8px;
	}

	@media (max-width: 700px) {
		.screen {
			aspect-ratio: auto;
			height: calc(56.25vw + 420px);
			background: #101c2c;
		}

		picture img {
			top: auto;
			bottom: 0;
			left: 0;
			width: 100%;
			translate: none;
		}
	}
</style>
