<script lang="ts">
	import About from '$lib/About.svelte';
	import Download from '$lib/Download.svelte';
	import Footer from '$lib/Footer.svelte';
	import Hero from '$lib/Hero.svelte';
	import MenuTour from '$lib/MenuTour.svelte';
	import Scripting from '$lib/Scripting.svelte';
	import Stroller from '$lib/Stroller.svelte';
	import Talker from '$lib/Talker.svelte';
	import { onclick, onpointerdown, warm } from '$lib/sound.svelte';
	import { onMount } from 'svelte';

	onMount(() => {
		const timer = setTimeout(warm, 1200);
		return () => clearTimeout(timer);
	});
</script>

<!-- Captured, so a button is read before its own click changes it. -->
<svelte:window onclickcapture={onclick} {onpointerdown} />

<svelte:head>
	<title>Cherry, the mod menu for PvZ2 Gardendless</title>
	<meta name="description" content="Cherry changes sun, waves, plants and zombies while you play PvZ2 Gardendless. ESP, radar, custom spawns and Lua scripts. Offline and single player." />
	<meta name="theme-color" content="#4d7a27" />
</svelte:head>

<main>
	<Hero />
	<div class="night">
		<div class="scene">
			<div class="rail">
				<Talker
					name="Crazy Dave"
					voice="dave"
					idle="sway"
					src="/img/game/dave.avif"
					width={336}
					height={760}
					lines={[
						"Greetings, neighbor! The name's Crazy Dave. But you can just call me Crazy Dave.",
						'Press P in the game and the menu shows up. Press it again and it hides. Like my taco!',
						"Why do I wear a pot on my head? Because I'm CRAAAZY!",
						'Click the tabs in that menu, neighbor. They all work. I checked with my elbow.',
						'Wabby wabbo!'
					]}
				/>
			</div>
			<div class="rail right walk"><Stroller cast={['octo', 'news', 'pharaoh']} side="right" /></div>
			<MenuTour />
		</div>
		<div class="scene">
			<div class="rail right">
				<Talker
					name="Dr. Zomboss"
					voice="zomboss"
					idle="loom"
					src="/img/game/zomboss.avif"
					width={354}
					height={589}
					side="left"
					lines={[
						'So this is where you change the rules. My zombies would like a word.',
						'I earned my doctorate in thanatology in only two weeks. You needed a mod menu.',
						'Go on, press Execute. Watch my zombies walk. Beautiful, yes?',
						'Stop poking the robot. It was expensive.'
					]}
				/>
			</div>
			<div class="rail walk"><Stroller cast={['jester', 'snorkel', 'bully']} side="left" /></div>
			<Scripting />
		</div>
		<div class="road">
			<div class="chase">
				<Talker
					name="Penny"
					voice="penny"
					idle="rumble"
					src="/img/game/penny.avif"
					width={960}
					height={768}
					lines={['Let me postulate: Dave wants to go back in time to eat his taco. Again.', 'User Dave is not in the vehicle. This is a problem.', 'My scanners detect one large zombie behind us.']}
				/>
				<Talker name="Gargantuar" voice="gargantuar" idle="stomp" src="/img/game/gargantuar.avif" width={583} height={575} side="left" lines={['GRAAAARGH!', 'Van. Smash van.', 'Imp throw self this time.']} />
			</div>
		</div>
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
		padding-top: clamp(150px, 15vw, 210px);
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

	/* The cast lives in the margins and moves with the scroll position. */
	.scene {
		position: relative;
		view-timeline: --scene;
	}

	.rail {
		--from: -115%;
		position: absolute;
		top: var(--gap);
		bottom: 0;
		left: 0;
		z-index: 3;
		display: flex;
		align-items: flex-start;
		justify-content: flex-end;
		width: calc((100% - var(--page)) / 2);
		padding-right: 14px;
		pointer-events: none;
	}

	.rail.right {
		--from: 100%;
		right: 0;
		left: auto;
		justify-content: flex-start;
		padding: 0 0 0 14px;
	}

	.rail > :global(*) {
		--h: 380px;
		position: sticky;
		top: calc(50vh - 190px);
		flex: none;
	}

	.rail.right > :global(*) {
		--h: 460px;
	}

	/* Zombies bring their own walk, so the scroll position leaves them alone. */
	.rail.walk {
		padding: 0;
	}

	.rail.walk > :global(*) {
		top: calc(50vh - 20px);
	}

	/* Both sides of the game's title picture. They close in on the download window as it scrolls into view. */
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

	.road {
		position: relative;
		z-index: 3;
		margin: calc(var(--gap) * 0.7) 0 calc(var(--gap) * -0.4);
		view-timeline: --road;
	}

	.chase {
		--h: clamp(170px, 23vw, 330px);
		display: flex;
		gap: 4vw;
		align-items: flex-end;
		width: max-content;
		translate: calc(50vw - 50%);
	}

	@supports (animation-timeline: view()) {
		.rail:not(.walk) > :global(*) {
			animation: peek linear both;
			animation-timeline: --scene;
		}

		.army {
			--away: -70%;
			animation: march linear both;
			animation-timeline: --scene;
			animation-range: entry 10% cover 34%;
		}

		.army.zombies {
			--away: 70%;
		}

		.chase {
			animation: drive linear both;
			animation-timeline: --road;
		}
	}

	@keyframes peek {
		0%,
		18% {
			translate: var(--from);
			rotate: -8deg;
		}

		38%,
		68% {
			translate: 0;
			rotate: 0deg;
		}

		88%,
		100% {
			translate: var(--from);
			rotate: -8deg;
		}
	}

	@keyframes march {
		from {
			translate: var(--away);
		}
	}

	/* Penny faces left, so scrolling down drives her forward and scrolling up backs her out. */
	@keyframes drive {
		0% {
			translate: 100vw 0;
		}

		25%,
		75% {
			rotate: 0.8deg;
		}

		50% {
			translate: calc(50vw - 50%) -5px;
			rotate: -0.8deg;
		}

		100% {
			translate: -100% 0;
		}
	}

	/* Never leave a focused character off the screen. */
	:is(.rail, .road) > :global(*:has(:focus-visible)) {
		animation: none !important;
	}

	/* No room beside the page. Penny still drives through. */
	@media (max-width: 1379px) {
		.rail {
			display: none;
		}
	}

	@media (max-width: 1100px) {
		.army {
			display: none;
		}
	}
</style>
