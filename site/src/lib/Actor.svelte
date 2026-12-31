<script lang="ts" module>
	/** Sheets with 6 pictures in a row, rendered from the game's own animations: first standing, then talking. */
	export type Sheet = { src: string; width: number; height: number; rows: number; stand: [count: number, seconds: number]; say: [count: number, seconds: number] };
</script>

<script lang="ts">
	import { onMount } from 'svelte';

	let { sheet, talking }: { sheet: Sheet; talking: boolean } = $props();

	let time = $state(0);
	let near = $state(false);
	let body: HTMLSpanElement;

	const cell = $derived.by(() => {
		const [count, seconds] = talking ? sheet.say : sheet.stand;
		return (talking ? sheet.stand[0] : 0) + Math.floor(((time % seconds) / seconds) * count);
	});

	onMount(() => {
		const still = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
		let timer: ReturnType<typeof setInterval> | undefined;
		const watcher = new IntersectionObserver(
			([entry]) => {
				clearInterval(timer);
				near ||= entry.isIntersecting;
				if (entry.isIntersecting && !still) timer = setInterval(() => (time += 0.08), 80);
			},
			{ rootMargin: '300px' }
		);
		watcher.observe(body);
		return () => {
			watcher.disconnect();
			clearInterval(timer);
		};
	});
</script>

<span
	bind:this={body}
	style:aspect-ratio="{sheet.width} / {sheet.height}"
	style:background-image={near ? `url(${sheet.src})` : 'none'}
	style:background-size="600% {sheet.rows * 100}%"
	style:background-position="{(cell % 6) * 20}% {(Math.floor(cell / 6) / (sheet.rows - 1)) * 100}%"
></span>

<style>
	span {
		display: block;
		height: var(--h);
	}
</style>
