<script lang="ts">
	import type { Snippet } from 'svelte';
	import Wordmark from './Wordmark.svelte';

	/** The game's own buttons go in the corner, after the links. */
	let { children }: { children?: Snippet } = $props();
</script>

<header>
	<a class="home" href="#top" aria-label="Cherry, back to top"><Wordmark color="#fff" /></a>
	<nav aria-label="Main">
		<a href="#menu">Menu</a>
		<a href="#scripts">Scripts</a>
		<a href="/docs/index.html">Docs</a>
		<a href="#download">Download</a>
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

	nav {
		display: flex;
		gap: clamp(2px, 1.6vw, 18px);
	}

	nav a {
		display: inline-flex;
		align-items: center;
		min-height: 44px;
		padding: 0 8px;
		color: #fff;
		font: 700 20px/1 var(--display);
		paint-order: stroke fill;
		-webkit-text-stroke: 4px var(--ink);
		text-decoration: none;
	}

	nav a:hover {
		color: #ffd45a;
	}

	a:focus-visible {
		outline-color: #fff;
	}

	/* The pause menu has the same links. */
	@media (max-width: 600px) {
		nav {
			display: none;
		}
	}
</style>
