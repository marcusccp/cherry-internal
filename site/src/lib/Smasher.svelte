<script lang="ts" module>
	/** The sheet has 10 frames of standing around, then these moments of the game's 3 second smash. It lands on the eleventh. */
	const STAND = 10;
	const SMASH = [0.15, 0.4, 0.6, 0.75, 0.88, 1, 1.1, 1.2, 1.26, 1.3, 1.34, 1.42, 1.6, 1.8, 2, 2.2, 2.4, 2.6, 2.75, 2.9];
	const LANDS = 1.34;
</script>

<script lang="ts">
	import { onMount } from 'svelte';
	import { play } from './sound.svelte';

	/** Smashes whatever is on his left once when he comes into view, and again on every click. */
	let { onhit }: { onhit: () => void } = $props();

	let cell = $state(0);
	let near = $state(false);
	let time = 0;
	let smashing = false;
	let landed = false;
	let loud = false;
	let groan = 0;
	let body: HTMLButtonElement;

	function swing(withSound: boolean) {
		if (smashing) return;
		smashing = true;
		landed = false;
		loud = withSound;
		time = 0;
	}

	function step(dt: number) {
		time += dt;
		if (!smashing) {
			cell = Math.floor(time * 5) % STAND;
			return;
		}
		if (loud && time >= 0.95 && time - dt < 0.95) play('heave');
		if (!landed && time >= LANDS) {
			landed = true;
			onhit();
			if (loud) play('smash', 0.8);
		}
		if (loud && time >= 1.8 && time - dt < 1.8) play(`gargantuar-${groan++ % 3}`);
		const at = SMASH.findLastIndex((moment) => moment <= time);
		cell = at < 0 ? 0 : STAND + at;
		if (time >= 3) {
			smashing = false;
			time = 0;
		}
	}

	onMount(() => {
		// The hit still counts for people who asked for less motion. It just happens at once.
		if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
			near = true;
			return;
		}
		let timer: ReturnType<typeof setInterval> | undefined;
		let first = true;
		const loading = new IntersectionObserver(([entry]) => (near ||= entry.isIntersecting), { rootMargin: '600px' });
		const watcher = new IntersectionObserver(
			([entry]) => {
				clearInterval(timer);
				if (!entry.isIntersecting) return;
				timer = setInterval(step, 40, 0.04);
				if (first) swing(false);
				first = false;
			},
			{ threshold: 0.9 }
		);
		loading.observe(body);
		watcher.observe(body);
		return () => {
			loading.disconnect();
			watcher.disconnect();
			clearInterval(timer);
		};
	});

	function onclick() {
		if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
			onhit();
			play('smash', 0.8);
		} else swing(true);
	}
</script>

<button bind:this={body} type="button" aria-label="Let Gargantuar smash the sign" {onclick}>
	<span
		style:background-image={near ? 'url(/img/game/gargantuar-smash.avif)' : 'none'}
		style:background-position="{(cell % 6) * 20}% {Math.floor(cell / 6) * 25}%"
	></span>
</button>

<style>
	/* The box is his body, with the feet on its bottom edge. --s sizes him. */
	button {
		position: relative;
		flex: none;
		width: calc(230px * var(--s));
		height: calc(370px * var(--s));
		padding: 0;
		border: 0;
		background: none;
		cursor: pointer;
	}

	button:active {
		translate: none;
	}

	span {
		position: absolute;
		left: calc(50% - 332px * var(--s));
		bottom: calc(-57px * var(--s));
		width: calc(704px * var(--s));
		height: calc(696px * var(--s));
		background-size: 600% 500%;
		pointer-events: none;
	}
</style>
