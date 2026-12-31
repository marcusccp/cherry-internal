<script lang="ts">
	import { onMount } from 'svelte';
	import Talker from './Talker.svelte';

	type Slide = {
		id: string;
		tab: string;
		sub: string;
		img: string;
		video: string | null;
		alt: string;
	};

	const TABS = ['Cheats', 'World', 'Troll', 'Visual', 'Profile', 'Scripts', 'Settings'] as const;

	/** Set `video` on any slide (e.g. '/media/troll.mp4') to swap that screenshot for a recorded clip. */
	const SLIDES: Slide[] = [
		{ id: 'cheats-economy', tab: 'Cheats', sub: 'Economy', img: '/docs/guide-cheats-41175bdbea6d.webp', video: null, alt: 'Cherry Cheats tab, Economy page showing sun, multiplier and auto-collect toggles' },
		{ id: 'cheats-combat', tab: 'Cheats', sub: 'Combat', img: '/img/menu/menu-cheats-combat.webp', video: null, alt: 'Cherry Cheats tab, Combat page showing damage, defense and plant ability toggles' },
		{ id: 'world-level', tab: 'World', sub: 'Level', img: '/img/menu/menu-world-level.webp', video: null, alt: 'Cherry World tab, Level page showing speed, waves, lawn care and stage teleporter' },
		{ id: 'world-spawn', tab: 'World', sub: 'Spawn', img: '/docs/guide-world-c009a733a90e.webp', video: null, alt: 'Cherry World tab, Spawn page showing zombie and plant spawner controls' },
		{ id: 'troll-chaos', tab: 'Troll', sub: 'Chaos', img: '/docs/guide-troll-92263c7979c0.webp', video: null, alt: 'Cherry Troll tab, Chaos page showing roulette, drops and zombie effect actions' },
		{ id: 'troll-projectiles', tab: 'Troll', sub: 'Projectiles', img: '/img/menu/menu-troll-projectiles.webp', video: null, alt: 'Cherry Troll tab, Projectiles page showing custom projectile and explosive settings' },
		{ id: 'visual-esp', tab: 'Visual', sub: 'ESP', img: '/docs/guide-visual-717683ba2d83.webp', video: null, alt: 'Cherry Visual tab, ESP page showing tracking colors and health bar settings' },
		{ id: 'visual-lawn', tab: 'Visual', sub: 'Lawn', img: '/img/menu/menu-visual-lawn.webp', video: null, alt: 'Cherry Visual tab, Lawn page showing lawn override and radar settings' },
		{ id: 'profile-unlock', tab: 'Profile', sub: 'Unlock', img: '/docs/guide-profile-122f477a1774.webp', video: null, alt: 'Cherry Profile tab, Unlock page showing plant, world and upgrade unlocks' },
		{ id: 'scripts-executor', tab: 'Scripts', sub: 'Executor', img: '/img/menu/menu-scripts.webp', video: null, alt: 'Cherry Scripts tab, Executor page showing the built-in Lua code editor' },
		{ id: 'settings-config', tab: 'Settings', sub: 'Config', img: '/docs/guide-settings-d0c685d59cf6.webp', video: null, alt: 'Cherry Settings tab, Config page showing saved profiles and import or export' },
		{ id: 'settings-theme', tab: 'Settings', sub: 'Theme', img: '/img/menu/menu-settings-theme.webp', video: null, alt: 'Cherry Settings tab, Theme page showing accent, background and text color presets' }
	];

	let index = $state(0);
	let wide = $state(true);

	const current = $derived(SLIDES[index]);

	function prev() {
		index = (index - 1 + SLIDES.length) % SLIDES.length;
	}

	function next() {
		index = (index + 1) % SLIDES.length;
	}

	function jumpToTab(tab: string) {
		const matching = SLIDES.map((s, i) => (s.tab === tab ? i : -1)).filter((i) => i >= 0);
		if (!matching.length) return;
		const pos = matching.indexOf(index);
		index = pos >= 0 ? matching[(pos + 1) % matching.length] : matching[0];
	}

	function onkeydown(event: KeyboardEvent) {
		if (event.key === 'ArrowLeft') {
			event.preventDefault();
			prev();
		} else if (event.key === 'ArrowRight') {
			event.preventDefault();
			next();
		}
	}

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
	<p class="lead">Press P or Insert to open it in a match. Any setting takes a key bind.</p>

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

	<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
	<div class="showcase" role="region" aria-label="Menu preview" {onkeydown}>
		<img class="topper" src="/img/game/ui/topper.webp" width="670" height="193" alt="" />

		<div class="frame-wrap">
			<button type="button" class="nav prev" aria-label="Previous screen" data-sound="page" onclick={prev}>
				<svg viewBox="0 0 24 24" aria-hidden="true">
					<path class="shade" d="M16 4L5 12l11 8V4z" />
					<path class="tri" d="M18 4L7 12l11 8V4z" />
				</svg>
			</button>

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

			<button type="button" class="nav next" aria-label="Next screen" data-sound="page" onclick={next}>
				<svg viewBox="0 0 24 24" aria-hidden="true">
					<path class="shade" d="M8 4l11 8-11 8V4z" />
					<path class="tri" d="M6 4l11 8-11 8V4z" />
				</svg>
			</button>
		</div>

		<div class="edge" role="group" aria-label="Menu tabs">
			{#each TABS as tab (tab)}
				<button
					type="button"
					class={['press', current.tab === tab ? 'green' : 'dark']}
					aria-pressed={current.tab === tab}
					data-sound="page"
					onclick={() => jumpToTab(tab)}
				>{tab}</button>
			{/each}
		</div>

		<div class="pager">
			<button type="button" class="nav inline" aria-label="Previous screen" data-sound="page" onclick={prev}>
				<svg viewBox="0 0 24 24" aria-hidden="true">
					<path class="shade" d="M16 4L5 12l11 8V4z" />
					<path class="tri" d="M18 4L7 12l11 8V4z" />
				</svg>
			</button>
			<p class="status" aria-live="polite">{current.tab}: {current.sub} ({index + 1} / {SLIDES.length})</p>
			<button type="button" class="nav inline" aria-label="Next screen" data-sound="page" onclick={next}>
				<svg viewBox="0 0 24 24" aria-hidden="true">
					<path class="shade" d="M8 4l11 8-11 8V4z" />
					<path class="tri" d="M6 4l11 8-11 8V4z" />
				</svg>
			</button>
		</div>
	</div>

	<p class="links"><a href="/docs/features.html">See every feature</a></p>
</section>

<style>
	section {
		width: min(1080px, var(--page));
		margin: 0 auto;
	}

	.lead {
		max-width: 58ch;
		margin-top: 10px;
		color: var(--soft);
		font-size: 18px;
	}

	/* It takes no room itself. They rise from its bottom edge, behind the grass and at both sides of the screen. */
	.duo {
		position: relative;
		left: 50%;
		z-index: 1;
		width: 100vw;
		height: 0;
		margin-top: 96px;
		translate: -50%;
		pointer-events: none;
	}

	.duo::after {
		position: absolute;
		right: 0;
		bottom: -56px;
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

	.showcase {
		position: relative;
		width: min(920px, 100%);
		margin: 0 auto;
	}

	.topper {
		position: relative;
		z-index: 3;
		width: min(46%, 300px);
		margin: -34px auto -20px;
		pointer-events: none;
	}

	.frame-wrap {
		position: relative;
	}

	.stage {
		position: relative;
		z-index: 2;
		padding: 26px 28px 46px;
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

	.nav {
		display: grid;
		place-items: center;
		width: 56px;
		height: 56px;
		padding: 0;
		border: 0 solid;
		border-image: url(/img/game/ui/brown.webp) 60 70 fill / 24px 28px;
		background: linear-gradient(#c87430, #5a2c12) 50% / calc(100% - 14px) calc(100% - 14px) no-repeat border-box;
		cursor: pointer;
	}

	.nav:hover {
		filter: brightness(1.12);
	}

	.nav:active {
		border-image-source: url(/img/game/ui/brown-down.webp);
	}

	.nav svg {
		width: 24px;
		height: 24px;
		display: block;
	}

	.nav .shade {
		fill: #1a0f07;
	}

	.nav .tri {
		fill: #fffdf4;
	}

	.nav.prev,
	.nav.next {
		position: absolute;
		top: 50%;
		z-index: 3;
		translate: 0 -50%;
	}

	.nav.prev {
		left: -66px;
	}

	.nav.next {
		right: -66px;
	}

	.nav.inline {
		display: none;
		width: 48px;
		height: 48px;
	}

	/* Over the window, which itself is over the grass. */
	.edge {
		z-index: 3;
		margin-top: -32px;
		gap: 8px;
	}

	.edge .press {
		min-height: 44px;
		padding-inline: 14px;
		font-size: 17px;
	}

	.pager {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 14px;
		margin-top: 12px;
	}

	.status {
		color: var(--soft);
		font: 700 17px/1.2 var(--ui);
		text-align: center;
		min-width: 18ch;
	}

	.links {
		margin-top: 4px;
		text-align: center;
	}

	@media (max-width: 1079px) {
		.nav.prev,
		.nav.next {
			display: none;
		}

		.nav.inline {
			display: grid;
		}
	}

	@media (max-width: 700px) {
		.duo {
			margin-top: calc(min(50vw, 290px) + 46px);
		}

		.topper {
			width: min(60%, 240px);
			margin: -22px auto -16px;
		}

		.stage {
			margin-inline: -10px;
			padding: 20px 20px 44px;
		}

		.edge {
			gap: 6px;
			margin-top: -28px;
		}

		.edge .press {
			min-height: 44px;
			padding-inline: 11px;
			font-size: 14px;
		}

		.status {
			min-width: 0;
			font-size: 16px;
		}
	}
</style>