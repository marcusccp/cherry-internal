<script lang="ts">
	import Header from './Header.svelte';
	import Pause from './Pause.svelte';

	/** Drop a recorded clip in static/media/hero.mp4 (or .webm) and set `video` below to switch from the screenshot. */
	const HERO_MEDIA: { video: string | null; poster: string; alt: string } = {
		video: null,
		poster: '/img/menu-troll.webp',
		alt: 'Cherry mod menu running in PvZ2 Gardendless'
	};

	let paused = $state(false);
	let rx = $state(3);
	let ry = $state(-7);
	let gx = $state(28);
	let gy = $state(22);
	let active = $state(false);

	function tilt(event: PointerEvent) {
		if (event.pointerType !== 'mouse') return;
		const box = (event.currentTarget as HTMLElement).getBoundingClientRect();
		const px = Math.min(Math.max((event.clientX - box.left) / box.width, 0), 1);
		const py = Math.min(Math.max((event.clientY - box.top) / box.height, 0), 1);
		active = true;
		ry = -9 + px * 18;
		rx = 6 - py * 12;
		gx = px * 100;
		gy = py * 100;
	}

	function resetTilt() {
		active = false;
		rx = 3;
		ry = -7;
		gx = 28;
		gy = 22;
	}
</script>

<section class="hero" id="top">
	<Header>
		<button type="button" class="pause" data-sound="pause" aria-label="Pause" aria-haspopup="dialog" onclick={() => (paused = true)}></button>
	</Header>
	<Pause bind:open={paused} />

	<div class="stage">
		<div class="copy">
			<h1><span>The mod menu for</span> <span>PvZ2 Gardendless</span></h1>
			<p>Mod menu and Lua engine for PvZ2 Gardendless.</p>
			<div class="actions">
				<a class="press" href="#download">Download Cherry</a>
				<a class="press dark" href="/docs/start.html"><img src="/img/game/ui/book.avif" width="38" height="30" alt="" />Read the guide</a>
			</div>
		</div>

		<!-- svelte-ignore a11y_no_static_element_interactions -->
		<div class="showcase" onpointermove={tilt} onpointerleave={resetTilt}>
			<div
				class={['tilt', { active }]}
				style:--rx="{rx.toFixed(2)}deg"
				style:--ry="{ry.toFixed(2)}deg"
				style:--gx="{gx.toFixed(1)}%"
				style:--gy="{gy.toFixed(1)}%"
			>
				<img class="topper" src="/img/game/ui/topper.webp" width="670" height="193" alt="" />
				<div class="board">
					<div class={['viewport', { shot: !HERO_MEDIA.video }]}>
						{#if HERO_MEDIA.video}
							<video autoplay muted loop playsinline poster={HERO_MEDIA.poster} aria-label={HERO_MEDIA.alt}>
								<source src={HERO_MEDIA.video} />
							</video>
						{:else}
							<img src={HERO_MEDIA.poster} alt={HERO_MEDIA.alt} width="2244" height="1479" fetchpriority="high" />
						{/if}
					</div>
				</div>
			</div>
		</div>
	</div>
</section>

<style>
	.hero {
		position: relative;
		min-height: clamp(640px, 88svh, 900px);
		padding-bottom: clamp(110px, 12vw, 150px);
		background:
			linear-gradient(100deg, rgb(14 22 7 / 0.78) 0%, rgb(14 22 7 / 0.45) 48%, rgb(14 22 7 / 0.18) 100%),
			url(/img/game/yard-day.avif) 50% 62% / cover no-repeat #4d7a27;
		overflow: hidden;
	}

	.pause {
		width: 52px;
		height: 52px;
		padding: 0;
		border: 0;
		background: url(/img/game/ui/pause.webp) 50% / contain no-repeat;
		cursor: pointer;
	}

	.pause:hover {
		filter: brightness(1.12);
	}

	.pause:active {
		background-image: url(/img/game/ui/pause-on.webp);
	}

	.stage {
		position: relative;
		z-index: 2;
		display: grid;
		grid-template-columns: minmax(0, 1fr) minmax(0, 1.18fr);
		gap: clamp(28px, 4vw, 56px);
		align-items: center;
		width: var(--page);
		margin: clamp(18px, 5vw, 64px) auto 0;
	}

	h1 {
		font-size: clamp(40px, 5vw, 74px);
		line-height: 1;
	}

	h1 span {
		display: block;
	}

	.copy p {
		max-width: 38ch;
		margin-top: 20px;
		color: #f3f6ea;
		font-size: clamp(18px, 1.4vw, 22px);
		line-height: 1.45;
		text-shadow: 0 2px 4px rgb(12 18 6 / 0.7);
	}

	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: 12px;
		margin-top: 28px;
	}

	.showcase {
		min-width: 0;
		perspective: 1200px;
	}

	.tilt {
		transform-style: preserve-3d;
		transform: rotateX(var(--rx, 3deg)) rotateY(var(--ry, -7deg));
		transition: transform 320ms var(--ease);
	}

	.tilt.active {
		transition-duration: 90ms;
	}

	.topper {
		position: relative;
		z-index: 2;
		width: min(64%, 380px);
		margin: 0 auto -36px;
		transform: translateZ(28px);
		pointer-events: none;
	}

	.board {
		padding: 24px;
		transform-style: preserve-3d;
		filter: drop-shadow(0 26px 32px rgb(6 14 4 / 0.62)) drop-shadow(0 8px 0 rgb(18 10 4 / 0.7));
	}

	.viewport {
		position: relative;
		aspect-ratio: 16 / 9;
		border: 3px solid #1a0f07;
		border-radius: 10px;
		background: #1c1c1c;
		overflow: hidden;
		transform: translateZ(14px);
		box-shadow: 0 6px 0 #1a0f07;
	}

	.viewport.shot {
		aspect-ratio: 2244 / 1479;
	}

	.viewport::after {
		position: absolute;
		inset: 0;
		background: radial-gradient(circle at var(--gx, 28%) var(--gy, 22%), rgb(255 255 255 / 0.14), transparent 56%);
		content: '';
		pointer-events: none;
	}

	.viewport :is(img, video) {
		display: block;
		width: 100%;
		height: 100%;
		object-fit: cover;
	}

	.viewport.shot img {
		object-fit: contain;
	}

	@media (max-width: 1000px) {
		.hero {
			min-height: auto;
			padding-bottom: 112px;
			background-image:
				linear-gradient(180deg, rgb(14 22 7 / 0.78) 0%, rgb(14 22 7 / 0.44) 60%, rgb(14 22 7 / 0.35) 100%),
				url(/img/game/yard-day-small.avif);
		}

		.stage {
			grid-template-columns: minmax(0, 1fr);
			gap: 32px;
			margin-top: 22px;
		}

		.copy {
			text-align: center;
		}

		.copy p {
			margin-inline: auto;
		}

		.actions {
			justify-content: center;
		}

		.tilt,
		.topper,
		.viewport {
			transform: none;
		}

		.viewport::after {
			display: none;
		}

		.topper {
			margin-bottom: -28px;
		}

		.board {
			margin-inline: -6px;
			padding: 18px;
			filter: drop-shadow(0 16px 20px rgb(6 14 4 / 0.55));
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.tilt,
		.topper,
		.viewport {
			transform: none;
		}

		.viewport::after {
			display: none;
		}
	}
</style>
