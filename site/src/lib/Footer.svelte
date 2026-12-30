<script lang="ts">
	import { onMount } from 'svelte';
	import Bubble from './Bubble.svelte';

	type Hole = { left: number; who: string; tough: number; up: boolean; hits: number; hurt: boolean; boss: boolean };

	const BOSS_HITS = 12;
	/** What he says as the hits go up. The last one is his exit. */
	const COMPLAINTS = ['Ow! I am a doctor!', 'That robot has a warranty, you know.', 'Stop that at once!', 'You have not seen the last of me!'];

	/** Six different zombies, and Dr. Zomboss has the middle to himself. The number is how many hits each one takes. */
	const CAST: [string, number, number][] = [
		['zoo-captain', 6, 2],
		['zoo-prospector', 19, 1],
		['zoo-wizard', 32, 2],
		['zomboss', 50, BOSS_HITS],
		['zoo-hunter', 68, 1],
		['zoo-explorer', 81, 1],
		['zoo-pilot', 94, 1]
	];

	let holes = $state<Hole[]>(
		CAST.map(([who, left, tough], index) => ({ left, who, tough, hits: tough, up: index % 3 === 0, hurt: false, boss: who === 'zomboss' }))
	);
	let yard = $state<HTMLDivElement>();
	let whacked = 0;
	let mallet = $state<{ x: number; y: number } | null>(null);
	let swings = $state(0);
	let bang = $state<{ x: number; y: number; id: number } | null>(null);
	let complaint = $state('');
	const naps: ReturnType<typeof setTimeout>[] = [];

	const later = (ms: number, run: () => void) => naps.push(setTimeout(run, ms));

	function spot(event: PointerEvent) {
		const box = yard!.getBoundingClientRect();
		return { x: event.clientX - box.left, y: event.clientY - box.top };
	}

	/** Loaded with the first swing, so nobody downloads sound they never hear. A copy per hit lets quick hits overlap. */
	const sounds: Record<string, HTMLAudioElement> = {};
	function play(name: 'swing' | 'bonk', volume: number) {
		const sound = (sounds[name] ??= new Audio(`/audio/${name}.m4a`)).cloneNode() as HTMLAudioElement;
		sound.volume = volume;
		sound.play().catch(() => {});
	}

	function swing(event: PointerEvent) {
		mallet = spot(event);
		swings++;
		play('swing', 0.35);
	}

	/** A finger leaves the moment it lifts, so the mallet stays until the swing is over. */
	function leave(event: PointerEvent) {
		const last = swings;
		if (event.pointerType === 'mouse') mallet = null;
		else later(260, () => swings === last && (mallet = null));
	}

	function whack(hole: Hole, event: PointerEvent) {
		if (!hole.up || hole.hurt) return;
		bang = { ...spot(event), id: swings };
		play('bonk', 0.6);
		hole.hits--;
		hole.hurt = true;
		later(170, () => (hole.hurt = false));
		if (hole.boss && (hole.hits === BOSS_HITS - 1 || hole.hits % 4 === 0)) {
			const line = COMPLAINTS[Math.floor((BOSS_HITS - hole.hits) / 4)];
			complaint = line;
			later(2600, () => complaint === line && (complaint = ''));
		}
		if (hole.hits > 0) return;
		whacked++;
		hole.up = false;
		if (hole.boss)
			later(9000, () => {
				hole.hits = hole.tough;
				hole.up = true;
			});
	}

	function rise(hole: Hole) {
		hole.hits = hole.tough;
		hole.up = true;
		later(Math.max(900, 2600 - whacked * 45) + Math.random() * 900, () => (hole.up = false));
	}

	onMount(() => {
		if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;
		let timer: ReturnType<typeof setTimeout>;

		function next() {
			const hidden = holes.filter((hole) => !hole.up && !hole.boss);
			if (hidden.length > 2) rise(hidden[Math.floor(Math.random() * hidden.length)]);
			timer = setTimeout(next, Math.max(380, 1200 - whacked * 22));
		}

		const watcher = new IntersectionObserver(([entry]) => {
			clearTimeout(timer);
			if (!entry.isIntersecting) return;
			timer = setTimeout(next, 700);
			// Ready before the first hit, which is over in half a second.
			new Image().src = '/img/art/whack.avif';
		});
		watcher.observe(yard!);

		return () => {
			watcher.disconnect();
			clearTimeout(timer);
			naps.forEach(clearTimeout);
		};
	});
</script>

<footer>
	<!-- Whack a zombie. It is only for fun, so it stays out of the way of screen readers and the tab order. -->
	<div
		class="yard"
		aria-hidden="true"
		bind:this={yard}
		onpointermove={(event) => event.pointerType === 'mouse' && (mallet = spot(event))}
		onpointerdown={swing}
		onpointerleave={leave}
	>
		{#each holes as hole, index (index)}
			<div class={['hole', { up: hole.up, hurt: hole.hurt, boss: hole.boss }]} style:left="{hole.left}%">
				<!-- svelte-ignore a11y_no_static_element_interactions -->
				<div class="target" onpointerdown={(event) => whack(hole, event)}>
					<img
						class={{ flip: hole.left < 45 }}
						src="/img/game/{hole.who}.avif"
						width={hole.boss ? 354 : 480}
						height={hole.boss ? 589 : 440}
						alt=""
						loading="lazy"
						draggable="false"
					/>
				</div>
			</div>
		{/each}
		<div class="fence"></div>
		<div class="grass"></div>
		{#if complaint}<div class="complaint"><Bubble text={complaint} /></div>{/if}
		{#if bang}
			{#key bang.id}<img class="bang" src="/img/art/whack.avif" width="162" height="144" alt="" style:left="{bang.x}px" style:top="{bang.y}px" />{/key}
		{/if}
		{#if mallet}
			<div class="mallet" style:translate="{mallet.x}px {mallet.y}px">
				{#key swings}<img class={{ swing: swings > 0 }} src="/img/art/mallet.avif" width="87" height="112" alt="" draggable="false" />{/key}
			</div>
		{/if}
	</div>
	<div class="ground">
		<div class="inner">
			<nav aria-label="Footer">
				<a href="/docs/index.html">Docs</a>
				<a href="/docs/changelog.html">Changelog</a>
				<a href="https://github.com/marcusccp/cherry-internal">GitHub</a>
			</nav>
			<p>
				Cherry is a fan project by Marcus Nguyen for offline single player. Plants vs. Zombies and its art belong to Electronic Arts and PopCap,
				who have not endorsed this site. Not affiliated with the PvZ2 Gardendless team.
			</p>
		</div>
	</div>
</footer>

<style>
	footer {
		margin-top: 40px;
		overflow: hidden;
	}

	.yard {
		position: relative;
		isolation: isolate;
		height: 440px;
		overflow: hidden;
		touch-action: manipulation;
		user-select: none;
	}

	@media (hover: hover) and (pointer: fine) {
		.yard {
			cursor: none;
		}
	}

	.fence,
	.grass {
		position: absolute;
		right: 0;
		bottom: 0;
		left: 0;
		pointer-events: none;
	}

	.fence {
		height: 230px;
		background: url(/img/art/fence.avif) 50% 100% / auto 100% repeat-x;
	}

	.grass {
		height: 76px;
		background: url(/img/art/grass-trim.avif) 50% 100% / auto 100% repeat-x;
	}

	.hole {
		--h: 220px;
		position: absolute;
		bottom: 0;
		width: calc(var(--h) * 0.68);
		height: var(--h);
		translate: -50% 30px;
		transition: translate 190ms ease-in;
	}

	.hole.up {
		translate: -50% -78px;
		transition: translate 260ms var(--ease);
	}

	.hole.hurt {
		translate: -50% -48px;
		transition: translate 70ms ease-out;
	}

	/* Hit zombies flash purple, like they do in the game. */
	.hurt img {
		filter: brightness(0.62) sepia(1) hue-rotate(215deg) saturate(2.6);
	}

	.hole.boss {
		--h: 500px;
		z-index: -1;
		width: auto;
		translate: -50% 280px;
		transition-duration: 420ms;
	}

	.hole.boss.up {
		translate: -50% 84px;
		transition-duration: 700ms;
	}

	.hole.boss.hurt {
		translate: -50% 98px;
		transition-duration: 70ms;
	}

	.complaint {
		position: absolute;
		top: 40px;
		left: calc(50% + 30px);
		pointer-events: none;
	}

	/* The feet are at 230, 350 in the art. */
	.hole img {
		position: absolute;
		bottom: calc(var(--h) * -0.36);
		left: calc(50% - var(--h) * 0.92);
		width: auto;
		max-width: none;
		height: calc(var(--h) * 1.76);
		pointer-events: none;
	}

	.hole .flip {
		transform: scaleX(-1);
	}

	.hole.boss img {
		position: static;
		height: 100%;
	}

	.target {
		width: 100%;
		height: 100%;
	}

	.mallet,
	.bang {
		position: absolute;
		pointer-events: none;
	}

	.mallet {
		top: 0;
		left: 0;
		z-index: 3;
	}

	/* The striking face sits on the pointer. The hand is at the end of the handle. */
	.mallet img {
		max-width: none;
		margin: -56px 0 0 -14px;
		transform-origin: 78% 90%;
		rotate: 32deg;
	}

	.mallet .swing {
		animation: swing 230ms ease-out;
	}

	@keyframes swing {
		35% {
			rotate: -18deg;
		}
	}

	.bang {
		/* In front of the mallet, or it hides the word. */
		z-index: 4;
		max-width: none;
		translate: -66% -56%;
		opacity: 0;
		animation: bang 480ms ease-out;
	}

	@keyframes bang {
		0% {
			opacity: 1;
			scale: 0.8;
		}

		18%,
		75% {
			opacity: 1;
			scale: 1;
		}
	}

	.ground {
		background: #122221;
	}

	.inner {
		width: var(--page);
		margin: 0 auto;
		padding: 18px 0 30px;
	}

	nav {
		display: flex;
		gap: 26px;
	}

	.inner p {
		max-width: 84ch;
		margin-top: 8px;
		color: #b4c4c0;
		font-size: 14px;
	}

	@media (max-width: 700px) {
		.yard {
			height: 310px;
		}

		.fence {
			height: 170px;
		}

		.grass {
			height: 58px;
		}

		.hole {
			--h: 160px;
		}

		.hole.up {
			translate: -50% -58px;
		}

		.hole.boss {
			--h: 350px;
			translate: -50% 200px;
		}

		.hole.boss.up {
			translate: -50% 50px;
		}

		.hole.boss.hurt {
			translate: -50% 60px;
		}

		/* Seven heads would overlap here. */
		.hole:nth-child(odd) {
			display: none;
		}
	}
</style>
