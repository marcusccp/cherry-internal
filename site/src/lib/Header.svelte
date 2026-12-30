<script lang="ts">
	import Wordmark from './Wordmark.svelte';
</script>

<header>
	<a class="home" href="#top" aria-label="Cherry, back to top"><Wordmark color="#fff" /></a>
	<nav aria-label="Main">
		<a href="#menu">Menu</a>
		<a href="#scripts">Scripts</a>
		<a href="/docs/index.html">Docs</a>
		<a href="#download">Download</a>
	</nav>
</header>

<style>
	header {
		position: relative;
		z-index: 3;
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 16px;
		width: var(--page);
		margin: 0 auto;
		padding: 20px 0;
	}

	.home {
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
		font-size: 16px;
		text-shadow: 0 1px 0 var(--ink), 0 0 6px rgb(16 24 8 / 0.9);
		text-decoration: none;
	}

	nav a:hover {
		color: #ffd9d9;
	}

	a:focus-visible {
		outline-color: #fff;
	}

	@media (max-width: 520px) {
		nav a {
			font-size: 15px;
		}

		nav a:nth-child(-n + 2) {
			display: none;
		}
	}
</style>
