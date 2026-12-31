<script lang="ts">
	import { onMount } from 'svelte';
	import Talker from './Talker.svelte';
	import { play } from './sound.svelte';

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
	let zoomed = $state(false);
	let lightbox = $state<HTMLDialogElement>();

	const current = $derived(SLIDES[index]);
	const progress = $derived(((index + 1) / SLIDES.length) * 100);

	$effect(() => {
		if (zoomed && !lightbox?.open) lightbox?.showModal();
		else if (!zoomed && lightbox?.open) lightbox.close();
	});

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
			play('page');
		} else if (event.key === 'ArrowRight') {
			event.preventDefault();
			next();
			play('page');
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
				<img class="arrow flip" src="/img/game/ui/play.webp" width="20" height="22" alt="" />
			</button>

			<div class="stage board">
				<div class="well">
					<div class="screen">
						{#if current.video}
							{#key current.video}
								<video autoplay muted loop playsinline poster={current.img} aria-label={current.alt}>
									<source src={current.video} />
								</video>
							{/key}
						{:else}
							<button
								type="button"
								class="zoom-btn"
								aria-label="Zoom {current.tab}: {current.sub}"
								data-sound="menu-on"
								onclick={() => (zoomed = true)}
							>
								<img src={current.img} alt={current.alt} width="1496" height="986" loading="lazy" />
								<span class="zoom-tag" aria-hidden="true">Zoom</span>
							</button>
						{/if}
					</div>
				</div>
			</div>

			<button type="button" class="nav next" aria-label="Next screen" data-sound="page" onclick={next}>
				<img class="arrow" src="/img/game/ui/play.webp" width="20" height="22" alt="" />
			</button>
		</div>

		<div class="edge" role="group" aria-label="Menu tabs">
			{#each TABS as tab (tab)}
				<button
					type="button"
					class={['press', current.tab === tab ? 'green' : 'dark']}
					aria-pressed={current.tab === tab}
					data-sound="seed"
					onclick={() => jumpToTab(tab)}
				>{tab}</button>
			{/each}
		</div>

		<div class="meta">
			<div class="wave-meter" aria-hidden="true">
				<div class="wave-fill" style:width="{progress}%"></div>
				<img class="wave-flag" style:left="50%" src="/img/game/ui/flag.webp" width="18" height="14" alt="" />
				<img class="wave-flag" style:left="98%" src="/img/game/ui/flag.webp" width="18" height="14" alt="" />
				<img class="wave-head" style:left="{progress}%" src="/img/game/ui/head.webp" width="24" height="25" alt="" />
			</div>

			<div class="pager">
				<button type="button" class="nav inline" aria-label="Previous screen" data-sound="page" onclick={prev}>
					<img class="arrow flip" src="/img/game/ui/play.webp" width="18" height="20" alt="" />
				</button>
				<p class="status" aria-live="polite">{current.tab}: {current.sub} ({index + 1} / {SLIDES.length})</p>
				<button type="button" class="nav inline" aria-label="Next screen" data-sound="page" onclick={next}>
					<img class="arrow" src="/img/game/ui/play.webp" width="18" height="20" alt="" />
				</button>
			</div>

			<a class="feature-link" href="/docs/features.html">
				<img src="/img/game/ui/preview.webp" width="24" height="23" alt="" />
				See every feature
			</a>
		</div>
	</div>
</section>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<dialog
	class="lightbox"
	bind:this={lightbox}
	aria-label="{current.tab}: {current.sub}"
	onclose={() => {
		zoomed = false;
		play('menu-off');
	}}
	onclick={(event) => event.target === lightbox && (zoomed = false)}
	{onkeydown}
>
	<div class="lightbox-frame board">
		<div class="well">
			<img class="lightbox-img" src={current.img} alt={current.alt} width="1496" height="986" />
		</div>
		<div class="lightbox-bar">
			<button type="button" class="nav lb-nav" aria-label="Previous screen" data-sound="page" onclick={prev}>
				<img class="arrow flip" src="/img/game/ui/play.webp" width="18" height="20" alt="" />
			</button>
			<p class="lightbox-status">{current.tab}: {current.sub} ({index + 1} / {SLIDES.length})</p>
			<button type="button" class="nav lb-nav" aria-label="Next screen" data-sound="page" onclick={next}>
				<img class="arrow" src="/img/game/ui/play.webp" width="18" height="20" alt="" />
			</button>
		</div>
		<!-- svelte-ignore a11y_autofocus -->
		<button type="button" class="lb-close" aria-label="Close" autofocus onclick={() => (zoomed = false)}>
			<img src="/img/game/ui/close.webp" width="56" height="56" alt="" />
		</button>
	</div>
</dialog>

<style>
	section {
		width: min(1080px, var(--page));
		margin: 0 auto;
	}

	.lead {
		max-width: 58ch;
		margin-top: 8px;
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
		margin-top: 82px;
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
			font-size: clamp(34px, 3.6vw, 52px);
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
		width: min(820px, 100%);
		margin: 0 auto;
	}

	.topper {
		position: relative;
		z-index: 3;
		width: min(46%, 290px);
		margin: -34px auto -18px;
		pointer-events: none;
	}

	.frame-wrap {
		position: relative;
	}

	.stage {
		position: relative;
		z-index: 2;
		padding: 22px 24px 38px;
	}

	.well {
		padding: 6px;
		border: 0 solid;
		border-image: url(/img/game/ui/deep.webp) 64 fill / 18px;
		border-radius: 12px;
	}

	.screen {
		position: relative;
		aspect-ratio: 1496 / 986;
		border: 3px solid #1a0f07;
		border-radius: 8px;
		background: #1c1c1c;
		overflow: hidden;
		box-shadow: 0 3px 0 #1a0f07;
	}

	.screen :is(img, video) {
		display: block;
		width: 100%;
		height: 100%;
		object-fit: contain;
	}

	.zoom-btn {
		position: relative;
		display: block;
		width: 100%;
		height: 100%;
		padding: 0;
		border: 0;
		background: none;
		cursor: zoom-in;
	}

	.zoom-tag {
		position: absolute;
		right: 10px;
		bottom: 10px;
		padding: 5px 10px;
		border: 2px solid #f4eed6;
		border-radius: 6px;
		background: rgb(18 18 20 / 0.88);
		color: #fff;
		font: 700 14px/1 var(--ui);
		opacity: 0;
		transition: opacity 140ms;
		pointer-events: none;
	}

	.zoom-btn:is(:hover, :focus-visible) .zoom-tag {
		opacity: 1;
	}

	@media (hover: none) {
		.zoom-tag {
			opacity: 0.92;
		}
	}

	@media (max-width: 700px) {
		.zoom-tag {
			right: 6px;
			bottom: 6px;
			padding: 3px 7px;
			font-size: 11px;
		}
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

	.arrow {
		display: block;
		width: 20px;
		height: 22px;
		object-fit: contain;
		pointer-events: none;
	}

	.arrow.flip {
		transform: scaleX(-1);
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
		margin-top: -28px;
		gap: 8px;
	}

	.edge .press {
		min-height: 44px;
		padding-inline: 14px;
		font-size: 17px;
	}

	.meta {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: center;
		gap: 8px 18px;
		margin-top: 14px;
	}

	.wave-meter {
		position: relative;
		width: 150px;
		height: 14px;
		border: 2px solid #17210a;
		border-radius: 7px;
		background: #231409;
		box-shadow: inset 0 2px 4px rgb(0 0 0 / 0.65);
	}

	.wave-fill {
		height: 100%;
		border-radius: 5px;
		background: linear-gradient(#85ff68, #18b90e 45% 75%, #0a7a08);
		transition: width 220ms var(--ease);
	}

	.wave-flag {
		position: absolute;
		top: -11px;
		width: 18px;
		height: 14px;
		translate: -50% 0;
		pointer-events: none;
	}

	.wave-head {
		position: absolute;
		top: 50%;
		width: 24px;
		height: 25px;
		translate: -50% -52%;
		transition: left 220ms var(--ease);
		pointer-events: none;
	}

	.pager {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 12px;
	}

	.status {
		color: var(--soft);
		font: 700 17px/1.2 var(--ui);
		text-align: center;
	}

	.feature-link {
		display: inline-flex;
		align-items: center;
		gap: 7px;
		min-height: 44px;
		font: 700 17px/1.2 var(--ui);
	}

	dialog.lightbox {
		width: fit-content;
		max-width: min(94vw, 1140px);
		max-height: 94svh;
		padding: 0;
		border: 0;
		background: none;
		color: #fff;
		overflow: visible;
	}

	dialog.lightbox::backdrop {
		background: rgb(6 12 10 / 0.88);
	}

	.lightbox-frame {
		position: relative;
		padding: 20px 22px 20px;
	}

	.lightbox-frame .well {
		width: fit-content;
		max-width: 100%;
		margin: 0 auto;
	}

	.lightbox-img {
		display: block;
		width: auto;
		max-width: 100%;
		height: auto;
		max-height: 70svh;
		margin: 0 auto;
		border: 3px solid #1a0f07;
		border-radius: 8px;
	}

	.lightbox-bar {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: center;
		gap: 10px 14px;
		margin-top: 12px;
	}

	.lightbox-status {
		color: #fff8df;
		font: 700 18px/1.2 var(--display);
		paint-order: stroke fill;
		-webkit-text-stroke: 3px var(--ink);
		text-align: center;
	}

	.lb-nav {
		width: 48px;
		height: 48px;
	}

	/* Sits on the window's top-right corner, as on the game's dialogs. */
	.lb-close {
		position: absolute;
		top: -18px;
		right: -18px;
		width: 56px;
		height: 56px;
		min-width: 48px;
		min-height: 48px;
		padding: 0;
		border: 0;
		border-radius: 50%;
		background: none;
		cursor: pointer;
	}

	.lb-close img {
		display: block;
		width: 100%;
		height: 100%;
	}

	.lb-close:hover {
		filter: brightness(1.14);
	}

	.lb-close:active {
		filter: brightness(0.82);
		translate: 0 2px;
	}

	@media (max-width: 989px) {
		.nav.prev,
		.nav.next {
			display: none;
		}

		.nav.inline {
			display: grid;
		}

		.meta {
			flex-direction: column;
			gap: 8px;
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
			padding: 18px 18px 40px;
		}

		.well {
			padding: 5px;
			border-image-width: 12px;
		}

		.edge {
			gap: 6px;
			margin-top: -26px;
		}

		.edge .press {
			min-height: 44px;
			padding-inline: 11px;
			font-size: 14px;
		}

		.status {
			font-size: 16px;
		}

		.lightbox-frame {
			padding: 18px 18px 20px;
		}

		.lb-close {
			top: -20px;
			right: -10px;
			width: 48px;
			height: 48px;
		}
	}
</style>
