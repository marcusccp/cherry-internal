<script lang="ts">
	import About from '$lib/About.svelte';
	import Download from '$lib/Download.svelte';
	import Footer from '$lib/Footer.svelte';
	import Hero from '$lib/Hero.svelte';
	import MenuTour from '$lib/MenuTour.svelte';
	import Scripting from '$lib/Scripting.svelte';
	import { onclick, onpointerdown, warm } from '$lib/sound.svelte';
	import { onMount } from 'svelte';

	const SITE = 'https://cherry-gardendless.netlify.app';
	const TITLE = 'Cherry: PvZ2 Gardendless mod menu for Mac, Windows, Linux';
	const ABOUT =
		'Free mod menu for PvZ2 Gardendless on Mac, Windows and Linux. Unlimited sun, zombie ESP, custom spawns, game speed and Lua scripts. Offline, single player.';

	/** What Google may show next to the result. Only things this page says too. */
	const FACTS = {
		'@context': 'https://schema.org',
		'@graph': [
			{ '@type': 'WebSite', name: 'Cherry', alternateName: 'Cherry for PvZ2 Gardendless', url: `${SITE}/` },
			{
				'@type': 'SoftwareApplication',
				name: 'Cherry',
				description: ABOUT,
				url: `${SITE}/`,
				image: `${SITE}/img/share.jpg`,
				applicationCategory: 'GameApplication',
				operatingSystem: 'macOS, Windows, Linux',
				downloadUrl: `${SITE}/#download`,
				offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
				author: { '@type': 'Person', name: 'Marcus Nguyen', url: 'https://github.com/marcusccp' }
			}
		]
	};

	onMount(() => {
		const timer = setTimeout(warm, 1200);
		return () => clearTimeout(timer);
	});
</script>

<!-- Captured, so a button is read before its own click changes it. -->
<svelte:window onclickcapture={onclick} {onpointerdown} />

<svelte:head>
	<title>{TITLE}</title>
	<meta name="description" content={ABOUT} />
	<link rel="canonical" href="{SITE}/" />
	<meta name="theme-color" content="#4d7a27" />
	<meta property="og:type" content="website" />
	<meta property="og:site_name" content="Cherry" />
	<meta property="og:url" content="{SITE}/" />
	<meta property="og:title" content={TITLE} />
	<meta property="og:description" content={ABOUT} />
	<meta property="og:image" content="{SITE}/img/share.jpg" />
	<meta property="og:image:width" content="1200" />
	<meta property="og:image:height" content="630" />
	<meta property="og:image:alt" content="Crazy Dave and Penny next to the words Cherry, the mod menu for PvZ2 Gardendless" />
	<meta name="twitter:card" content="summary_large_image" />
	{@html `<script type="application/ld+json">${JSON.stringify(FACTS)}</script>`}
</svelte:head>

<main>
	<Hero />
	<div class="night">
		<MenuTour />
		<Scripting />
		<About />
		<div class="scene">
			<div class="army plants"></div>
			<div class="army zombies"></div>
			<Download />
		</div>
	</div>
</main>
<Footer />

<style>
	/* The yard ends in a cut through its own soil, and the night garden is under it. */
	.night {
		position: relative;
		padding-top: clamp(150px, 22vw, 380px);
		overflow-x: clip;
		isolation: isolate;
	}

	/* The painted garden fades into the dark lawn that covers the rest of the page. */
	.night::after {
		position: absolute;
		top: 0;
		right: 0;
		left: 0;
		z-index: -2;
		height: max(45.8vw, 687px);
		background: url(/img/art/night-garden.avif) 50% 0 / auto 100%;
		mask-image: linear-gradient(#000 38%, transparent 72%);
		content: '';
	}

	.night::before {
		position: absolute;
		top: -76px;
		right: 0;
		left: 0;
		z-index: 4;
		height: 112px;
		background: url(/img/art/ground-edge.avif) 50% 0 / auto 100% repeat-x;
		content: '';
		pointer-events: none;
	}

	.scene {
		position: relative;
	}

	/* Both sides of the game's title picture. They face each other across the download window. */
	.army {
		position: absolute;
		top: 20px;
		left: 0;
		/* Ends with the section, so nobody mistakes them for the zombies behind the fence. */
		z-index: -1;
		height: calc(100% - 20px);
		max-width: 50vw;
		aspect-ratio: 720 / 1229;
		background: url(/img/art/plants.avif) 0 0 / cover no-repeat;
		pointer-events: none;
	}

	.army.zombies {
		right: 0;
		left: auto;
		aspect-ratio: 734 / 1229;
		background-position: 100% 0;
		background-image: url(/img/art/zombies.avif);
	}

	@media (max-width: 1100px) {
		.army {
			display: none;
		}
	}
</style>
