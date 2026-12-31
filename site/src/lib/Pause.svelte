<script lang="ts">
	import { onMount } from 'svelte';
	import { save, sound } from './sound.svelte';

	/** The game's pause menu. It holds the site's links too, since small screens have no room for them in the header. */
	let { open = $bindable(false), onrestart }: { open?: boolean; onrestart?: () => void } = $props();

	let dialog = $state<HTMLDialogElement>();
	let world = $state<string>('night');

	const WORLDS = [
		{ id: 'night', name: 'Night Yard', img: '/img/art/lawn-dark.png' },
		{ id: 'egypt', name: 'Ancient Egypt', img: '/img/game/ui/world-egypt.webp' },
		{ id: 'pirate', name: 'Pirate Seas', img: '/img/game/ui/world-pirate.webp' },
		{ id: 'cowboy', name: 'Wild West', img: '/img/game/ui/world-cowboy.webp' },
		{ id: 'dark', name: 'Dark Ages', img: '/img/game/ui/world-dark.webp' }
	] as const;

	function applyWorld(id: string) {
		if (id === 'night') delete document.documentElement.dataset.world;
		else document.documentElement.dataset.world = id;
	}

	function setWorld(id: string) {
		world = id;
		applyWorld(id);
		try {
			localStorage.setItem('cherry-world', id);
		} catch {
			// Storage is blocked.
		}
	}

	onMount(() => {
		try {
			const saved = localStorage.getItem('cherry-world');
			if (saved && WORLDS.some((w) => w.id === saved)) {
				world = saved;
				applyWorld(saved);
			}
		} catch {
			// Storage is blocked.
		}
	});

	$effect(() => {
		if (open) dialog?.showModal();
		else dialog?.close();
	});

	const LINKS = [
		['Menu', '#menu'],
		['Scripts', '#scripts'],
		['Docs', '/docs/index.html'],
		['Download', '#download']
	];

	function restart() {
		onrestart?.();
		open = false;
	}
</script>

<dialog bind:this={dialog} aria-labelledby="pause-title" onclose={() => (open = false)} onclick={(event) => event.target === dialog && (open = false)}>
	<h2 id="pause-title">Game Paused</h2>
	<img class="topper" src="/img/game/ui/topper.webp" width="670" height="193" alt="" />
	<div class="board">
		<button type="button" class="close-x" aria-label="Close" data-sound="menu-off" onclick={() => (open = false)}>
			<img src="/img/game/ui/close.webp" width="52" height="52" alt="" />
		</button>
		<label>Sound FX <input type="range" min="0" max="1" step="0.05" bind:value={sound.volume} onchange={save} style:--at="{sound.volume * 100}%" /></label>
		<div class="worlds" role="group" aria-label="Lawn world">
			<span class="world-lbl">Lawn</span>
			{#each WORLDS as w (w.id)}
				<button
					type="button"
					class={['world-tile', { active: world === w.id }]}
					aria-label={w.name}
					aria-pressed={world === w.id}
					title={w.name}
					data-sound="seed"
					style:background-image="url({w.img})"
					onclick={() => setWorld(w.id)}
				></button>
			{/each}
		</div>
		<nav aria-label="Pause menu" class="rows">
			{#each LINKS as [label, href] (href)}<a {href} onclick={() => (open = false)}>{label}</a>{/each}
		</nav>
	</div>
	<div class="edge">
		{#if onrestart}
			<button type="button" class="press purple" data-sound="restart" onclick={restart}>Restart</button>
		{/if}
		<!-- svelte-ignore a11y_autofocus (the way out of the menu gets the focus, as in the game) -->
		<button type="button" class="press dark" data-sound="resume" autofocus onclick={() => (open = false)}>Resume</button>
	</div>
</dialog>

<style>
	dialog {
		width: min(560px, 100vw - 24px);
		max-width: none;
		max-height: none;
		padding: 0;
		border: 0;
		background: none;
		color: #fff;
		text-align: center;
		overflow: visible;
	}

	dialog::backdrop {
		background: rgb(0 0 0 / 0.5);
	}

	h2 {
		font-size: 44px;
	}

	.board {
		position: relative;
		padding: 64px 48px 62px;
	}

	.close-x {
		position: absolute;
		top: -18px;
		right: -16px;
		z-index: 3;
		width: 52px;
		height: 52px;
		min-width: 48px;
		min-height: 48px;
		padding: 0;
		border: 0;
		border-radius: 50%;
		background: none;
		cursor: pointer;
	}

	.close-x img {
		display: block;
		width: 100%;
		height: 100%;
	}

	.close-x:hover {
		filter: brightness(1.14);
	}

	.close-x:active {
		filter: brightness(0.82);
		translate: 0 2px;
	}

	.rows {
		grid-template-columns: 1fr 1fr;
	}

	.rows a {
		justify-content: center;
		min-height: 54px;
		font-size: 22px;
	}

	label {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 14px;
		margin-bottom: 14px;
		font: 700 24px/1 var(--display);
		paint-order: stroke fill;
		-webkit-text-stroke: 4px var(--ink);
	}

	.worlds {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: center;
		gap: 10px;
		margin-bottom: 18px;
	}

	.world-lbl {
		margin-right: 2px;
		font: 700 22px/1 var(--display);
		paint-order: stroke fill;
		-webkit-text-stroke: 4px var(--ink);
	}

	.world-tile {
		width: 44px;
		height: 44px;
		padding: 0;
		border: 3px solid #f4eed6;
		border-radius: 10px;
		background-position: 50%;
		background-size: cover;
		box-shadow: 0 3px 0 #17210a;
		cursor: pointer;
	}

	.world-tile:hover {
		filter: brightness(1.12);
	}

	.world-tile.active {
		border-color: #ffe45e;
		box-shadow: 0 0 0 2px #17210a, 0 0 12px rgb(255 228 94 / 0.65);
		scale: 1.08;
	}

	/* The game's slider: green fill in a dark slot, with a bolt to hold. */
	input {
		width: min(210px, 46vw);
		height: 44px;
		margin: 0;
		background:
			linear-gradient(#7dff62, #14b80c 35% 70%, #0a7a08) 0 50% / var(--at) 13px no-repeat,
			linear-gradient(#24130a, #4a2c17) 0 50% / 100% 13px no-repeat;
		appearance: none;
		cursor: pointer;
	}

	input::-webkit-slider-thumb {
		width: 34px;
		height: 34px;
		background: url(/img/game/ui/bolt.webp) 50% / contain no-repeat;
		appearance: none;
	}

	input::-moz-range-thumb {
		width: 34px;
		height: 34px;
		border: 0;
		border-radius: 0;
		background: url(/img/game/ui/bolt.webp) 50% / contain no-repeat;
	}

	/* A phone on its side. */
	@media (max-height: 460px) {
		h2 {
			font-size: 30px;
		}

		.topper {
			display: none;
		}

		.board {
			padding: 26px 40px 46px;
		}
	}

	@media (max-width: 480px) {
		.board {
			padding: 48px 28px 56px;
		}

		.close-x {
			top: -14px;
			right: -8px;
			width: 48px;
			height: 48px;
		}

		.world-tile {
			width: 40px;
			height: 40px;
		}
	}

	@media (max-width: 380px) {
		label {
			flex-direction: column;
			gap: 4px;
			font-size: 20px;
		}

		input {
			width: 100%;
		}

		.board {
			padding: 40px 20px 48px;
		}

		.rows a {
			min-height: 46px;
			font-size: 18px;
		}

		.world-tile {
			width: 36px;
			height: 36px;
		}
	}
</style>
