<script lang="ts">
	import { onMount } from 'svelte';
	import { music, save, sound } from './sound.svelte';

	/** The game's pause menu. It is the site's settings page too, and it holds the links, since small screens have no room for them in the header. */
	let { open = $bindable(false) }: { open?: boolean } = $props();

	let dialog = $state<HTMLDialogElement>();
	let exit = $state<HTMLDialogElement>();
	let leaving = $state(false);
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
		music();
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
		if (open) {
			dialog?.showModal();
			// Or it lands on a slider, with its ring showing.
			dialog?.focus();
		} else dialog?.close();
	});

	const LINKS = [
		['Menu', '#menu'],
		['Scripts', '#scripts'],
		['Docs', '/docs/index.html'],
		['Download', '#download']
	];

	$effect(() => {
		if (leaving) {
			exit?.showModal();
			// Not on the link, so Enter does not leave by accident.
			exit?.focus();
		} else exit?.close();
	});
</script>

<dialog bind:this={dialog} class={['pause', { leaving }]} tabindex="-1" aria-labelledby="pause-title" onclose={() => (open = false)} onclick={(event) => event.target === dialog && (open = false)}>
	<h2 id="pause-title">Site Paused</h2>
	<img class="topper" src="/img/game/ui/zomboss-topper.webp" width="1320" height="319" alt="" />
	<div class="board">
		<label for="music">Music</label>
		<input id="music" type="range" min="0" max="1" step="0.05" bind:value={sound.music} oninput={music} onchange={save} style:--at={sound.music} />
		<label for="fx">Sound FX</label>
		<input id="fx" type="range" min="0" max="1" step="0.05" bind:value={sound.volume} onchange={save} style:--at={sound.volume} />
		<span class="name" id="lawn">Lawn</span>
		<div class="worlds" role="group" aria-labelledby="lawn">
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
		<nav aria-label="Pages" class="rows">
			{#each LINKS as [label, href] (href)}<a {href} onclick={() => (open = false)}>{label}</a>{/each}
		</nav>
	</div>
	<div class="edge">
		<button type="button" class="press purple" aria-haspopup="dialog" onclick={() => (leaving = true)}>Save and exit</button>
	</div>
</dialog>

<!-- The game asks before it leaves. Leaving this page leads into the game. -->
<dialog bind:this={exit} class="exit" tabindex="-1" aria-labelledby="exit-title" onclose={() => (leaving = false)} onclick={(event) => event.target === exit && (leaving = false)}>
	<div class="board">
		<h2 id="exit-title">Exit website?</h2>
		<p>This opens PvZ2 Gardendless in your browser. Press outside the box to stay.</p>
	</div>
	<div class="edge">
		<a class="press purple" href="https://play.pvzge.com">Exit website</a>
	</div>
</dialog>

<style>
	dialog {
		max-width: none;
		max-height: none;
		padding: 0;
		border: 0;
		background: none;
		color: #fff;
		text-align: center;
		overflow: visible;
	}

	dialog:focus {
		outline: 0;
	}

	dialog::backdrop {
		background: rgb(0 0 0 / 0.55);
	}

	/* Everything in here is a share of the window's width, so it keeps the proportions of the game's own at any size. */
	.pause {
		--w: min(760px, 100vw - 24px, (100svh - 24px) * 1.16);
		width: var(--w);
	}

	/* Only one window at a time. */
	.leaving {
		opacity: 0;
	}

	.pause h2 {
		font-size: calc(var(--w) * 0.062);
		line-height: 1;
		text-transform: uppercase;
	}

	.topper {
		position: relative;
		z-index: 2;
		width: 65%;
		height: auto;
		/* The clouds lie on the board's edge, and only the puffs and the sleeves hang over it. */
		margin: 1.5% auto -3.6%;
		pointer-events: none;
	}

	.pause .board {
		display: grid;
		grid-template-columns: 1fr 1.9fr;
		gap: calc(var(--w) * 0.012) calc(var(--w) * 0.045);
		align-items: center;
		padding: calc(var(--w) * 0.075) calc(var(--w) * 0.075) calc(var(--w) * 0.088);
	}

	label,
	.name {
		font: 700 calc(var(--w) * 0.046) / 1 var(--display);
		text-align: right;
		paint-order: stroke fill;
		-webkit-text-stroke: max(3px, calc(var(--w) * 0.006)) var(--ink);
	}

	/* The game's slider: a green bar with a dark line and a pale rim, and a bolt to hold. */
	input {
		--bolt: max(34px, calc(var(--w) * 0.066));
		--bar: max(16px, calc(var(--w) * 0.033));
		width: 100%;
		height: max(40px, calc(var(--w) * 0.066));
		margin: 0;
		background: none;
		appearance: none;
		cursor: pointer;
	}

	input::-webkit-slider-runnable-track {
		box-sizing: border-box;
		height: var(--bar);
		border: 1.5px solid #3a332d;
		border-radius: 99px;
		background: linear-gradient(#8fca40, #7eb136 30%, #609f2c) 0 0 / calc(var(--bolt) / 2 + (100% - var(--bolt)) * var(--at)) 100% no-repeat #4a2a16;
		box-shadow: 0 0 0 max(2px, calc(var(--w) * 0.0045)) #b88a64;
	}

	input::-moz-range-track {
		box-sizing: border-box;
		height: var(--bar);
		border: 1.5px solid #3a332d;
		border-radius: 99px;
		background: linear-gradient(#8fca40, #7eb136 30%, #609f2c) 0 0 / calc(var(--bolt) / 2 + (100% - var(--bolt)) * var(--at)) 100% no-repeat #4a2a16;
		box-shadow: 0 0 0 max(2px, calc(var(--w) * 0.0045)) #b88a64;
	}

	input::-webkit-slider-thumb {
		width: var(--bolt);
		height: var(--bolt);
		border: 0;
		border-radius: 0;
		background: url(/img/game/ui/bolt.webp) 50% / contain no-repeat;
		margin-top: calc((var(--bar) - var(--bolt)) / 2 - 1.5px);
		appearance: none;
	}

	input::-moz-range-thumb {
		width: var(--bolt);
		height: var(--bolt);
		border: 0;
		border-radius: 0;
		background: url(/img/game/ui/bolt.webp) 50% / contain no-repeat;
	}

	.pause .edge {
		margin-top: calc(var(--w) * -0.052);
	}

	.pause .press {
		min-height: max(46px, calc(var(--w) * 0.076));
		margin: 0;
		padding: 0 calc(var(--w) * 0.05) 1px;
		font-size: clamp(14px, var(--w) * 0.033, 25px);
	}

	.exit {
		width: min(560px, 100vw - 24px);
	}

	.exit .board {
		padding: 34px 46px 62px;
	}

	/* The gold of the game's own questions. */
	.exit h2 {
		color: #ffdc5e;
		font-size: 40px;
	}

	.exit p {
		max-width: 26em;
		margin: 8px auto 6px;
		text-wrap: balance;
		font: 700 22px/1.3 var(--display);
		paint-order: stroke fill;
		-webkit-text-stroke: 4px var(--ink);
	}

	.rows {
		grid-column: 1 / -1;
		grid-template-columns: repeat(4, 1fr);
		margin-top: calc(var(--w) * 0.016);
	}

	.rows a {
		justify-content: center;
		min-height: max(44px, calc(var(--w) * 0.066));
		padding-inline: 6px;
		font-size: clamp(16px, var(--w) * 0.03, 22px);
	}

	.worlds {
		display: flex;
		gap: calc(var(--w) * 0.014);
		justify-content: space-between;
		max-width: calc(var(--w) * 0.42);
	}

	.world-tile {
		flex: 0 1 calc(var(--w) * 0.066);
		min-width: 0;
		aspect-ratio: 1;
		padding: 0;
		border: 3px solid #f4eed6;
		border-radius: 9px;
		background-position: 50%;
		background-size: cover;
		box-shadow: 0 2px 0 #17210a;
		cursor: pointer;
	}

	.world-tile:hover {
		filter: brightness(1.12);
	}

	.world-tile.active {
		border-color: #ffe45e;
		box-shadow: 0 0 0 2px #17210a;
	}

	@media (max-width: 480px) {
		.pause .press {
			font-size: 18px;
		}

		.pause .board {
			padding-inline: calc(var(--w) * 0.08);
		}

		.rows {
			grid-template-columns: 1fr 1fr;
		}

		.worlds {
			max-width: none;
		}

		.world-tile {
			flex-basis: 40px;
		}

		.exit .board {
			padding: 28px 26px 56px;
		}

		.exit p {
			font-size: 19px;
		}
	}

	/* A phone on its side. */
	@media (max-height: 460px) {
		.exit .board {
			padding-block: 20px 48px;
		}

		.exit p {
			margin: 4px auto 10px;
			font-size: 18px;
		}

		.exit {
			width: min(660px, 100vw - 24px);
		}
	}
</style>
