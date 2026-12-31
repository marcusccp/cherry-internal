<script lang="ts" module>
	/** Cell size and where the feet are in it, in pixels of the sheet. Each sheet: 12 steps, 12 bites, 12 frames of falling. */
	const NARROW = [400, 370, 195, 300];
	const WIDE = [600, 440, 350, 330];
	const CELLS = { octo: WIDE, bully: WIDE, jester: NARROW, pharaoh: NARROW, snorkel: NARROW, news: NARROW };
	export type Guest = keyof typeof CELLS;
</script>

<script lang="ts">
	import { onMount } from 'svelte';
	import { play } from './sound.svelte';

	/** Zombies that walk in from the edge of the window, gnaw on the page, and fall over when clicked. They take turns. */
	let { cast, side }: { cast: Guest[]; side: 'left' | 'right' } = $props();

	const START = 340;
	const TICK = 1 / 15;

	let turn = $state(0);
	let away = $state(0);
	let frame = $state(0);
	let dead = $state(false);
	let near = $state(false);
	let body: HTMLDivElement;

	const guest = $derived(cast[turn % cast.length]);
	const [w, h, x, y] = $derived(CELLS[guest]);
	const cell = $derived(dead ? 24 + Math.min(11, Math.floor(frame)) : (away > 0 ? 0 : 12) + (Math.floor(frame) % 12));

	function hit() {
		if (dead) return;
		dead = true;
		frame = 0;
		play('fall');
	}

	onMount(() => {
		const still = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
		if (!still) away = START;
		let timer: ReturnType<typeof setInterval> | undefined;

		function step() {
			frame += (dead ? 9 : 8) * TICK;
			if (!dead) away = Math.max(0, away - 34 * TICK);
			else if (frame > 26) {
				dead = false;
				away = START;
				turn++;
			}
		}

		const watcher = new IntersectionObserver(
			([entry]) => {
				clearInterval(timer);
				near ||= entry.isIntersecting;
				if (entry.isIntersecting && !still) timer = setInterval(step, TICK * 1000);
			},
			{ rootMargin: '200px' }
		);
		watcher.observe(body.parentElement!);

		return () => {
			watcher.disconnect();
			clearInterval(timer);
		};
	});
</script>

<!-- svelte-ignore a11y_no_static_element_interactions (only for fun, hidden from screen readers) -->
<div bind:this={body} class="stroller" aria-hidden="true" onpointerdown={hit} style:translate="{side === 'left' ? -away : away}px">
	<span
		class={{ flip: side === 'left' }}
		style:width="{w}px"
		style:height="{h}px"
		style:left="{75 - x}px"
		style:top="{230 - y}px"
		style:transform-origin="{x}px 50%"
		style:background-image={near ? `url(/img/game/zoo-${guest}.avif)` : 'none'}
		style:background-position="{-(cell % 6) * w}px {-Math.floor(cell / 6) * h}px"
	></span>
</div>

<style>
	/* The box is the body, and the art hangs out of it. */
	.stroller {
		width: 150px;
		height: 230px;
		pointer-events: auto;
		cursor: pointer;
	}

	span {
		position: absolute;
		pointer-events: none;
	}

	.flip {
		transform: scaleX(-1);
	}
</style>
