<script lang="ts">
	import { page } from '$app/state';
	import Zombie from '$lib/Zombie.svelte';
</script>

<svelte:head><title>Page not found, Cherry</title></svelte:head>

<main>
	<div>
		<h1>{page.status === 404 ? 'Page not found' : 'This page did not load'}</h1>
		<p>{page.status === 404 ? 'The zombies got to it first.' : 'Reload the page to try again.'} <a href="/">Go to the home page</a></p>
	</div>
	<img src="/img/game/ui/brain.webp" width="260" alt="A half-eaten brain on a plate" />
	<Zombie esp name distance="404 tiles" />
</main>

<style>
	main {
		--h: 240px;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: center;
		gap: 80px;
		min-height: 100dvh;
		padding: 60px 24px;
		background: linear-gradient(rgb(16 24 8 / 0.6) 0 0), url(/img/game/yard-day.avif) 40% 60% / cover;
	}

	h1 {
		font-size: clamp(40px, 6vw, 72px);
	}

	p {
		margin-top: 12px;
	}
</style>
