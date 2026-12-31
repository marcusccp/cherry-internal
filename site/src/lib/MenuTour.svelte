<script lang="ts">
	import { onMount } from 'svelte';
	import Talker from './Talker.svelte';

	type Tab = {
		id: string;
		label: string;
		img: string;
		video: string | null;
		alt: string;
	};

	/** Set `video` on any tab (e.g. '/media/troll.mp4') to swap that screenshot for a recorded clip. */
	const TABS: Tab[] = [
		{ id: 'cheats', label: 'Cheats', img: '/docs/guide-cheats-41175bdbea6d.webp', video: null, alt: 'Cherry Cheats tab showing economy and plant toggles' },
		{ id: 'world', label: 'World', img: '/docs/guide-world-c009a733a90e.webp', video: null, alt: 'Cherry World tab showing zombie and plant spawner' },
		{ id: 'troll', label: 'Troll', img: '/docs/guide-troll-92263c7979c0.webp', video: null, alt: 'Cherry Troll tab showing chaos events and zombie effects' },
		{ id: 'visual', label: 'Visual', img: '/docs/guide-visual-717683ba2d83.webp', video: null, alt: 'Cherry Visual tab showing ESP and health bar settings' },
		{ id: 'settings', label: 'Settings', img: '/docs/guide-settings-d0c685d59cf6.webp', video: null, alt: 'Cherry Settings tab showing config profiles and sharing' }
	];

	let active = $state<string>('cheats');
	let wide = $state(true);

	const current = $derived(TABS.find((t) => t.id === active) ?? TABS[0]);

	onMount(() => {
		const room = window.matchMedia('(min-width: 901px)');
		const fit = () => (wide = room.matches);
		fit();
		room.addEventListener('change', fit);
		return () => room.removeEventListener('change', fit);
	});
</script>

<section id="menu" aria-labelledby="menu-heading">
	<h2 id="menu-heading">Inside the menu</h2>
	<p class="lead">Clean dark UI, hotkeys on every toggle, instant search.</p>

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

	<div class="stage board">
		<div class="screen">
			{#if current.video}
				{#key current.video}
					<video autoplay muted loop playsinline poster={current.img} aria-label={current.alt}>
						<source src={current.video} />
					</video>
				{/key}
			{:else}
				<img src={current.img} alt={current.alt} width="1496" height="986" loading="lazy" />
			{/if}
		</div>
	</div>

	<div class="edge" role="group" aria-label="Menu tabs">
		{#each TABS as tab (tab.id)}
			<button
				type="button"
				class={['press', active === tab.id ? 'green' : 'purple']}
				aria-pressed={active === tab.id}
				data-sound="page"
				onclick={() => (active = tab.id)}
			>{tab.label}</button>
		{/each}
	</div>
	<p class="links"><a href="/docs/features.html">See every feature</a></p>
</section>

<style>
	section {
		width: min(1040px, var(--page));
		margin: 0 auto;
	}

	.lead {
		max-width: 58ch;
		margin-top: 10px;
		color: var(--soft);
		font-size: 18px;
	}

	.stage {
		position: relative;
		z-index: 2;
		padding: 36px 38px 54px;
	}

	/* It takes no room itself. They rise from its bottom edge, behind the grass and at both sides of the screen. */
	.duo {
		position: relative;
		left: 50%;
		z-index: 1;
		width: 100vw;
		height: 0;
		margin-top: 56px;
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
		--h: clamp(200px, 19.5vw, 280px);
		--bubble-left: 0;
		left: 0;
	}

	.penny {
		--h: clamp(150px, 15.5vw, 220px);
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
			font-size: clamp(34px, 3.6vw, 56px);
		}

		.lead {
			max-width: min(28em, 36vw);
		}
	}

	@media (max-width: 900px) {
		.duo {
			margin-top: calc(min(50vw, 290px) + 22px);
		}

		.dave {
			--h: min(50vw, 290px);
			--bubble-left: 10px;
		}

		.penny {
			--h: min(35vw, 200px);
			--bubble-right: 10px;
		}
	}

	.screen {
		position: relative;
		aspect-ratio: 1496 / 986;
		border: 3px solid #1a0f07;
		border-radius: 10px;
		background: #1c1c1c;
		overflow: hidden;
		box-shadow: 0 6px 0 #1a0f07;
	}

	.screen :is(img, video) {
		display: block;
		width: 100%;
		height: 100%;
		object-fit: contain;
	}

	/* Over the window, which itself is over the grass. */
	.edge {
		z-index: 3;
	}

	.edge .press {
		min-height: 48px;
		padding-inline: 18px;
		font-size: 18px;
	}

	.links {
		margin-top: 10px;
		text-align: center;
	}

	@media (max-width: 700px) {
		.stage {
			margin-inline: -10px;
			padding: 22px 20px 48px;
		}

		.edge {
			gap: 8px;
		}

		.edge .press {
			min-height: 44px;
			padding-inline: 14px;
			font-size: 16px;
		}
	}
</style>
