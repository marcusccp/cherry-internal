<script lang="ts">
	import { onMount } from 'svelte';
	import Talker from './Talker.svelte';

	type Demo = Window & { __cherry?: { ui: { show(tab: string, page: string): void } } };

	const places = [
		['Send a zombie horde', 'World', 'Spawn'],
		['Cause some chaos', 'Troll', 'Chaos'],
		['Change what ESP shows', 'Visual', 'ESP'],
		['Run a Lua script', 'Scripts', 'Executor']
	];

	let stage = $state<HTMLDivElement>();
	let frame = $state<HTMLIFrameElement>();
	let wide = $state(true);
	let load = $state(false);
	let status = $state<'waiting' | 'ready' | 'failed'>('waiting');

	const menu = () => (frame?.contentWindow as Demo | null)?.__cherry?.ui;

	function go(tab: string, page: string) {
		menu()?.show(tab, page);
		stage?.scrollIntoView({ block: 'nearest' });
	}

	onMount(() => {
		// On a wide screen they talk toward each other. On a phone there is only room above them.
		const room = window.matchMedia('(min-width: 901px)');
		const fit = () => (wide = room.matches);
		fit();
		room.addEventListener('change', fit);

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
			room.removeEventListener('change', fit);
			watcher.disconnect();
			clearTimeout(timer);
			window.removeEventListener('message', onmessage);
		};
	});
</script>

<section id="menu" aria-labelledby="menu-heading">
	<h2 id="menu-heading">Try the real menu</h2>
	<p class="lead">This is Cherry itself, running on a practice lawn. Open the tabs, flip the switches and see what happens.</p>

	<!-- Dave on the left and Penny on the right, at the two sides of the screen, as in the game. -->
	<div class="duo">
		<div class="dave">
			<Talker
				name="Crazy Dave"
				voice="dave"
				side={wide ? 'right' : 'top'}
				art={{ src: '/img/game/dave.avif', width: 396, height: 570, rows: 4, stand: [14, 3.4], say: [10, 1.5] }}
				lines={[
					"Greetings, neighbor! The name's Crazy Dave. But you can just call me Crazy Dave.",
					'Press P in the game and the menu shows up. Press it again and it hides. Like my taco!',
					"Why do I wear a pot on my head? Because I'm CRAAAZY!",
					'Click the tabs in that menu, neighbor. They all work. I checked with my elbow.',
					'Wabby wabbo!'
				]}
			/>
		</div>
		<div class="penny">
			<Talker
				name="Penny"
				voice="penny"
				noise="engine"
				side={wide ? 'left' : 'top'}
				art={{ src: '/img/game/penny.avif', width: 676, height: 440, rows: 4, stand: [12, 1.4], say: [12, 1.4] }}
				lines={['Let me postulate: Dave wants to go back in time to eat his taco. Again.', 'My engine is running. It is not recommended to turn it off.', 'My scanners detect one large zombie further down this page.']}
			/>
		</div>
	</div>
	<div class="stage board" bind:this={stage}>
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

	<div class="edge" role="group" aria-label="Things to try">
		{#each places as [label, tab, page] (label)}
			<button type="button" class="press purple" disabled={status !== 'ready'} onclick={() => go(tab, page)}>{label}</button>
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
		z-index: 2;
		padding: 26px 26px 48px;
	}

	/* It takes no room itself. They rise from its bottom edge, behind the grass and at both sides of the screen. */
	.duo {
		position: relative;
		left: 50%;
		z-index: 1;
		width: 100vw;
		height: 0;
		margin-top: 44px;
		translate: -50%;
		pointer-events: none;
	}

	.duo::after {
		position: absolute;
		right: 0;
		bottom: -34px;
		left: 0;
		height: 84px;
		background: url(/img/art/grass-trim.avif) 50% 100% / auto 100% repeat-x;
		mask-image: linear-gradient(#000 70%, transparent);
		content: '';
	}

	.dave,
	.penny {
		position: absolute;
		bottom: 0;
	}

	.dave {
		--h: clamp(290px, 31vw, 500px);
		--bubble-left: 0;
		left: 0;
	}

	.penny {
		--h: clamp(210px, 24vw, 390px);
		--bubble-right: 0;
		right: 0;
	}

	h2,
	.lead {
		width: fit-content;
		margin-inline: auto;
		text-align: center;
	}

	@media (min-width: 901px) {
		h2 {
			font-size: clamp(34px, 3.6vw, 58px);
		}

		.lead {
			max-width: min(26em, 32vw);
		}

		/* Penny is wider than Dave, so the middle between them is a bit to the left. */
		h2,
		.lead {
			translate: -6vw;
		}
	}

	@media (max-width: 900px) {
		.duo {
			margin-top: calc(min(56vw, 330px) + 30px);
		}

		.dave {
			--h: min(56vw, 330px);
			--bubble-left: 10px;
		}

		.penny {
			--h: min(39vw, 230px);
			--bubble-right: 10px;
		}
	}

	.screen {
		position: relative;
		border: 3px solid #1a0f07;
		border-radius: 12px;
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

	/* Over the window, which itself is over the grass. */
	.edge {
		z-index: 3;
	}

	.links {
		margin-top: 12px;
		text-align: center;
	}

	@media (max-width: 700px) {
		.stage {
			margin-inline: -10px;
			padding: 20px 18px 44px;
		}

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
