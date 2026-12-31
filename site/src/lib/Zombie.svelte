<script lang="ts" module>
	export type Kind = 'basic' | 'cone' | 'bucket';

	export const NAMES: Record<Kind, string> = { basic: 'Zombie', cone: 'Conehead Zombie', bucket: 'Buckethead Zombie' };
	const COLUMNS = 6;
</script>

<script lang="ts">
	type Props = {
		kind?: Kind;
		/** Any number. It wraps around the walk cycle, or stops at the end of the fall. */
		frame?: number;
		fallen?: boolean;
		eating?: boolean;
		flip?: boolean;
		esp?: boolean;
		name?: boolean;
		health?: number;
		armor?: number;
		distance?: string;
	};

	let { kind = 'bucket', frame = 0, fallen = false, eating = false, flip = false, esp = false, name = false, health, armor = 0, distance }: Props = $props();

	const cell = $derived(fallen ? Math.min(11, Math.floor(frame)) : Math.floor(frame) % (eating ? 12 : 30));
	const rows = $derived(fallen || eating ? 2 : 5);
	const position = $derived(`${((cell % COLUMNS) / (COLUMNS - 1)) * 100}% ${(Math.floor(cell / COLUMNS) / (rows - 1)) * 100}%`);
</script>

<!-- Frames are rendered from the game's own walk and fall animations. Set --h to size it. -->
<span class="zombie">
	<span
		class={['art', { fallen, flip }]}
		style:background-image="url(/img/game/zombie-{fallen ? 'fall' : eating ? `eat-${kind}` : kind}.avif)"
		style:background-size="{COLUMNS * 100}% {rows * 100}%"
		style:background-position={position}
	></span>
	{#if esp}<i class={['esp', kind]}></i>{/if}
	{#if name}<b class={kind}>{NAMES[kind]}</b>{/if}
	{#if health !== undefined}
		{#if armor > 0}<i class={['bar', 'armor', kind]} style:--v={armor}></i>{/if}
		<i class={['bar', 'hp', kind]} style:--v={health}></i>
	{/if}
	{#if distance}<small>{distance}</small>{/if}
</span>

<style>
	/* The box is the zombie's body. The art cell is larger, so it hangs out on every side. */
	.zombie {
		position: relative;
		display: block;
		width: calc(var(--h) * 0.68);
		height: var(--h);
		user-select: none;
	}

	.art {
		position: absolute;
		bottom: calc(var(--h) * -0.22);
		left: calc(var(--h) * -0.337);
		width: calc(var(--h) * 1.366);
		height: calc(var(--h) * 1.718);
		background-repeat: no-repeat;
	}

	.art.fallen {
		bottom: calc(var(--h) * -0.352);
		left: calc(var(--h) * -0.937);
		width: calc(var(--h) * 1.894);
		height: calc(var(--h) * 1.85);
	}

	.art.flip {
		transform: scaleX(-1);
	}

	i,
	b,
	small {
		position: absolute;
		pointer-events: none;
	}

	.esp {
		--c: #ff4b4e;
		--top: -4px;
		inset: var(--top) -6px -6px;
		background:
			linear-gradient(var(--c) 0 0) 0 0 / 20px 2px,
			linear-gradient(var(--c) 0 0) 0 0 / 2px 20px,
			linear-gradient(var(--c) 0 0) 100% 0 / 20px 2px,
			linear-gradient(var(--c) 0 0) 100% 0 / 2px 20px,
			linear-gradient(var(--c) 0 0) 0 100% / 20px 2px,
			linear-gradient(var(--c) 0 0) 0 100% / 2px 20px,
			linear-gradient(var(--c) 0 0) 100% 100% / 20px 2px,
			linear-gradient(var(--c) 0 0) 100% 100% / 2px 20px;
		background-repeat: no-repeat;
	}

	.esp:is(.cone, .bucket) {
		--top: calc(var(--h) * -0.24);
	}

	.bar {
		--lift: 8px;
		right: -6px;
		bottom: calc(100% + var(--lift));
		left: -6px;
		height: 5px;
		background: linear-gradient(currentcolor 0 0) 0 / calc(var(--v) * 100%) no-repeat #101010;
	}

	.bar.hp {
		color: #43d15a;
	}

	.bar.armor {
		color: #b9c4ff;
		translate: 0 -6px;
	}

	.bar:is(.cone, .bucket) {
		--lift: calc(var(--h) * 0.24 + 4px);
	}

	b,
	small {
		left: 50%;
		padding: 1px 6px;
		border-radius: 3px;
		background: rgb(16 16 16 / 0.86);
		color: #fff;
		font-family: var(--app);
		font-size: 12px;
		line-height: 1.4;
		white-space: nowrap;
		translate: -50% 0;
	}

	b {
		bottom: calc(100% + 18px);
	}

	b:is(.cone, .bucket) {
		bottom: calc(100% + var(--h) * 0.24 + 20px);
	}

	small {
		top: calc(100% + 10px);
	}
</style>
