<script lang="ts">
	import type { Snippet } from 'svelte';
	import Wordmark from './Wordmark.svelte';

	/** The game's own buttons go in the corner, after the links. */
	let { children }: { children?: Snippet } = $props();
</script>

<header>
	<a class="home" href="#top" aria-label="Cherry, back to top"><Wordmark color="#fff" /></a>
	<nav aria-label="Main">
		<a class="blue" href="#menu">Menu</a>
		<a class="green" href="#scripts">Scripts</a>
		<a class="orange" href="/docs/index.html">Docs</a>
		<a class="yellow" href="#download">Download</a>
	</nav>
	{@render children?.()}
</header>

<style>
	header {
		position: relative;
		z-index: 3;
		display: flex;
		align-items: center;
		gap: 8px clamp(10px, 2vw, 26px);
		width: var(--page);
		margin: 0 auto;
		padding: 20px 0;
	}

	.home {
		margin-right: auto;
		display: inline-flex;
		align-items: center;
		min-height: 44px;
	}

	/* The same folder tabs as on the download window, hanging from the top of the screen. */
	nav {
		display: flex;
		gap: clamp(4px, 0.7vw, 10px);
		align-self: flex-start;
		margin-top: -20px;
	}

	nav a {
		display: grid;
		place-items: center;
		min-width: 96px;
		min-height: 62px;
		padding: 8px 12px 0;
		border: 4px solid #f4eed6;
		border-top: 0;
		border-radius: 0 0 15px 15px;
		background: linear-gradient(var(--from), var(--to));
		box-shadow: 0 0 0 2px #14100f, 0 4px 0 2px #14100f;
		color: #fff;
		font: 700 19px/1 var(--display);
		paint-order: stroke fill;
		-webkit-text-stroke: 4px var(--ink);
	}

	nav a:hover {
		color: #fff;
		filter: brightness(1.14);
	}

	/* Same order as the tabs in the game's shop. */
	.blue {
		--from: #3c74e4;
		--to: #2450a6;
	}

	.green {
		--from: #86ae31;
		--to: #5a7c1c;
	}

	.orange {
		--from: #cf8332;
		--to: #98581c;
	}

	.yellow {
		--from: #eed055;
		--to: #cfa92f;
	}

	a:focus-visible {
		outline-color: #fff;
	}

	/* The pause menu has the same links. */
	@media (max-width: 720px) {
		nav {
			display: none;
		}
	}
</style>
