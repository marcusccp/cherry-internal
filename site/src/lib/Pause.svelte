<script lang="ts">
	import { save, sound } from './sound.svelte';

	/** The game's pause menu. It holds the site's links too, since small screens have no room for them in the header. */
	let { open = $bindable(false), onrestart }: { open?: boolean; onrestart?: () => void } = $props();

	let dialog = $state<HTMLDialogElement>();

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
		<label>Sound FX <input type="range" min="0" max="1" step="0.05" bind:value={sound.volume} onchange={save} style:--at="{sound.volume * 100}%" /></label>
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
		padding: 64px 48px 62px;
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
			padding: 48px 32px 56px;
		}
	}
</style>
