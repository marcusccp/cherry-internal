<script lang="ts">
	export type Seed = 'peashooter' | 'sunflower' | 'wallnut' | 'cherry';

	let { seed, frame = 0, busy = false }: { seed: Seed; frame?: number; busy?: boolean } = $props();

	/** Idle frames come first in every sheet, then the 12 frames of its move. */
	const SHEETS: Record<Seed, { idle: number; rows: number }> = {
		peashooter: { idle: 12, rows: 4 },
		sunflower: { idle: 18, rows: 5 },
		wallnut: { idle: 18, rows: 3 },
		cherry: { idle: 6, rows: 3 }
	};

	const sheet = $derived(SHEETS[seed]);
	const cell = $derived(busy ? sheet.idle + Math.min(11, Math.floor(frame)) : Math.floor(frame) % sheet.idle);
</script>

<!-- Same --h as the zombies: both were rendered at the game's own scale. The point under the stem is at 0, 0. -->
<span
	style:background-image="url(/img/game/plant-{seed}.avif)"
	style:background-size="600% {sheet.rows * 100}%"
	style:background-position="{(cell % 6) * 20}% {(Math.floor(cell / 6) / (sheet.rows - 1)) * 100}%"
></span>

<style>
	span {
		position: absolute;
		bottom: calc(var(--h) * -0.238);
		left: calc(var(--h) * -0.599);
		width: calc(var(--h) * 1.278);
		height: calc(var(--h) * 1.278);
		pointer-events: none;
	}
</style>
