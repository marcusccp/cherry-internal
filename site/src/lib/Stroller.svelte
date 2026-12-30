<script lang="ts">
	import { onMount } from 'svelte';
	import Zombie, { type Kind } from './Zombie.svelte';

	/** A zombie that walks in from the edge of the window, gnaws on the page, and falls over when clicked. */
	let { kind, side }: { kind: Kind; side: 'left' | 'right' } = $props();

	const START = 300;
	const TICK = 1 / 15;

	let away = $state(0);
	let frame = $state(0);
	let dead = $state(false);
	let body: HTMLDivElement;

	function hit() {
		if (dead) return;
		dead = true;
		frame = 0;
	}

	onMount(() => {
		if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;
		away = START;
		let timer: ReturnType<typeof setInterval> | undefined;

		function step() {
			frame += (away > 0 || dead ? 14 : 11) * TICK;
			if (!dead) away = Math.max(0, away - 34 * TICK);
			else if (frame > 40) {
				dead = false;
				away = START;
			}
		}

		const watcher = new IntersectionObserver(([entry]) => {
			clearInterval(timer);
			if (entry.isIntersecting) timer = setInterval(step, TICK * 1000);
		});
		watcher.observe(body.parentElement!);

		return () => {
			watcher.disconnect();
			clearInterval(timer);
		};
	});
</script>

<!-- svelte-ignore a11y_no_static_element_interactions (only for fun, hidden from screen readers) -->
<div bind:this={body} class="stroller" aria-hidden="true" onpointerdown={hit} style:translate="{side === 'left' ? -away : away}px">
	<Zombie {kind} {frame} fallen={dead} eating={!dead && away === 0} flip={side === 'left'} />
</div>

<style>
	.stroller {
		pointer-events: auto;
		cursor: pointer;
	}
</style>
