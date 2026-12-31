<script lang="ts">
	import type { Snippet } from 'svelte';
	import Wordmark from './Wordmark.svelte';

	/** The game's own buttons go in the corner, after the links. */
	let { children }: { children?: Snippet } = $props();
</script>

<header>
	<a class="home" href="#top" aria-label="Cherry, back to top"><Wordmark color="#fff" /></a>
	<nav aria-label="Main">
		<a class="green" href="#menu">Menu</a>
		<a class="purple" href="#scripts">Scripts</a>
		<a class="blue" href="/docs/index.html">Docs</a>
		<a class="red" href="#download">Download</a>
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

	.green {
		--from: #74b40c;
		--to: #477a00;
	}

	.purple {
		--from: #b82bbb;
		--to: #651071;
	}

	.blue {
		--from: #1a5fd0;
		--to: #0a3488;
	}

	.red {
		--from: #e2292b;
		--to: #8f1214;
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
