<script lang="ts">
	import { onMount, tick } from 'svelte';
	import Header from './Header.svelte';
	import Pause from './Pause.svelte';
	import Wordmark from './Wordmark.svelte';
	import Zombie from './Zombie.svelte';
	import PlantSprite from './PlantSprite.svelte';
	import { COLUMNS, Lawn, MAX_ARMOR, MAX_HEALTH, ROWS, SEEDS, type Seed, type Sun, type Walker } from './lawn.svelte';
	import { NAMES } from './Zombie.svelte';
	import { play } from './sound.svelte';

	const PACKETS: Seed[] = ['sunflower', 'peashooter', 'wallnut', 'cherry'];

	const fresh = () => Object.assign(new Lawn(), { onnews: (text: string) => (status = text), onboom: () => play('boom', 0.6) });
	let lawn = $state.raw(fresh());
	let field = $state<HTMLDivElement>();
	let bank = $state<HTMLDivElement>();
	let open = $state(true);
	let paused = $state(false);
	let speed = $state(1);
	let status = $state('');
	let chosen = $state<Seed | null>(null);

	function restart() {
		lawn = Object.assign(fresh(), { lanes: lawn.lanes });
		speed = 1;
		status = '';
		chosen = null;
	}

	/** A spot on the lawn in tiles. Container units keep moving things off the layout path. */
	const at = (x: number, y: number) => `${((x / COLUMNS) * 100).toFixed(3)}cqw ${((y / ROWS) * 100).toFixed(3)}cqh`;

	function say(count: number, done: string) {
		status = count ? `${count} ${count === 1 ? 'zombie' : 'zombies'} ${done}.` : 'No zombies on the lawn. Send a horde.';
	}

	function send() {
		const count = lawn.horde();
		if (count) play('groan');
		status = count ? `${count} zombies on the way.` : 'The lawn is full.';
	}

	const waiting = (seed: Seed) => (lawn.ready(seed) ? 0 : lawn.recharge[seed] / SEEDS[seed].recharge);

	/** `keyboard` moves focus to the lawn, since the tiles come before the packets on the page. */
	async function pick(seed: Seed, keyboard: boolean) {
		const { name, cost } = SEEDS[seed];
		const open = chosen !== seed && lawn.affordable(seed) && lawn.ready(seed);
		play(open ? 'seed' : chosen === seed ? 'seed-back' : 'buzzer');
		if (chosen === seed) chosen = null;
		else if (!lawn.affordable(seed)) status = `${name} costs ${cost} sun. Turn on Unlimited sun.`;
		else if (!lawn.ready(seed)) status = `${name} is recharging. Turn on No cooldown.`;
		else {
			chosen = seed;
			status = `Pick a tile for the ${name}.`;
			await tick();
			if (keyboard) field?.querySelector<HTMLElement>('.tile')?.focus();
		}
	}

	/** A hat rings, a head comes off. */
	function hit(zombie: Walker) {
		if (zombie.state !== 'walk') return;
		const hat = zombie.armor > 0 && zombie.kind !== 'basic' ? zombie.kind : null;
		lawn.hit(zombie, 60);
		play(lawn.zombies.find((z) => z.id === zombie.id)?.state === 'dying' ? 'limb' : (hat ?? 'bonk'));
	}

	function collect(sun: Sun) {
		play('sun');
		lawn.collect(sun);
	}

	function drop() {
		const held = field?.contains(document.activeElement) ? bank?.querySelector<HTMLElement>('[aria-pressed="true"]') : null;
		chosen = null;
		held?.focus();
	}

	function sow(lane: number, column: number) {
		if (!chosen || !lawn.plant(chosen, lane, column)) return;
		play('plant');
		status = `${SEEDS[chosen].name} planted.`;
		drop();
	}

	function onkeydown(event: KeyboardEvent) {
		if (event.code === 'Escape' && chosen) drop();
		const typing = (event.target as HTMLElement).closest?.('input[type="text"], textarea, [contenteditable]');
		if (event.code !== 'KeyP' || typing || event.repeat || event.ctrlKey || event.metaKey || event.altKey) return;
		open = !open;
		play(open ? 'menu-on' : 'menu-off');
	}

	onMount(() => {
		const narrow = window.matchMedia('(max-width: 1000px)');
		const fit = () => (lawn.lanes = narrow.matches ? [1, 2, 3, 4] : [3, 4]);
		fit();
		narrow.addEventListener('change', fit);
		const calm = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
		if (calm) lawn.mods.freeze = true;
		// These show up a few seconds in, so they stay out of the way of the first paint.
		const later = setTimeout(() => {
			for (const kind of Object.keys(NAMES)) new Image().src = `/img/game/zombie-eat-${kind}.avif`;
			for (const sheet of ['zombie-fall', 'boom', 'plant-wallnut', 'plant-cherry']) new Image().src = `/img/game/${sheet}.avif`;
		}, 1500);

		let visible = true;
		let last = performance.now();
		let frame = requestAnimationFrame(move);
		const watcher = new IntersectionObserver(([entry]) => (visible = entry.isIntersecting));
		watcher.observe(field!);

		function move(now: number) {
			const dt = Math.min((now - last) / 1000, 0.05) * speed;
			last = now;
			if (visible && !paused) lawn.step(dt, calm);
			frame = requestAnimationFrame(move);
		}

		return () => {
			cancelAnimationFrame(frame);
			clearTimeout(later);
			narrow.removeEventListener('change', fit);
			watcher.disconnect();
		};
	});
</script>

<svelte:window {onkeydown} />

{#snippet toggle(label: string, key: keyof typeof lawn.mods)}
	<label class="toggle">
		<input type="checkbox" data-sound="tick" bind:checked={lawn.mods[key]} />
		<span class="box" aria-hidden="true"></span>
		{label}
	</label>
{/snippet}

<section class="hero" id="top">
	<div class="yard">
		<div class="lawn" bind:this={field}>
			{#each lawn.plants as p (p.id)}
				<div class="spot" style:z-index={p.lane * 10 + 1} style:translate={at(p.column + 0.5, p.lane + 0.8)}>
					<PlantSprite seed={p.seed} frame={p.frame} busy={p.busy} />
				</div>
			{/each}
			{#each lawn.zombies as z (z.id)}
				<button
					type="button"
					class={['spot', 'walker', z.state]}
					tabindex="-1"
					aria-hidden="true"
					onpointerdown={() => hit(z)}
					style:z-index={z.lane * 10 + 2}
					style:translate={at(z.x, z.lane + 0.84 - z.y)}
				>
					<Zombie
						kind={z.kind}
						frame={z.frame}
						fallen={z.state === 'dying'}
						eating={z.eating}
						flip={lawn.mods.moonwalk}
						esp={lawn.mods.esp && z.state === 'walk'}
						name={lawn.mods.esp && z.state === 'walk'}
						health={lawn.mods.esp && z.state === 'walk' ? z.health / MAX_HEALTH : undefined}
						armor={z.armor / MAX_ARMOR}
						distance={lawn.mods.esp && z.state === 'walk' ? `${Math.max(0, z.x).toFixed(1)} tiles` : undefined}
					/>
				</button>
			{/each}
			{#each lawn.peas as pea (pea.id)}
				<i class="pea" style:z-index={pea.lane * 10 + 3} style:translate={at(pea.x, pea.lane + 0.3)}></i>
			{/each}
			{#each lawn.booms as boom (boom.id)}
				<i
					class="boom"
					style:translate={at(boom.x, boom.lane + 0.8)}
					style:background-position="{(Math.floor(boom.frame) % 6) * 20}% {Math.floor(boom.frame / 6) * 50}%"
				></i>
			{/each}
			{#each lawn.suns as sun (sun.id)}
				<button
					type="button"
					class="sun"
					aria-label="Collect 50 sun"
					onpointerenter={() => collect(sun)}
					onclick={() => collect(sun)}
					style:translate={at(sun.x, sun.lane + 0.62)}
				></button>
			{/each}
			{#if chosen}
				{#each lawn.lanes as lane (lane)}
					{#each { length: COLUMNS } as _, column (column)}
						{#if lawn.free(lane, column)}
							<button
								type="button"
								class="tile"
								aria-label="Plant {SEEDS[chosen].name} in row {lane + 1}, column {column + 1}"
								onclick={() => sow(lane, column)}
								style:left="{(column / COLUMNS) * 100}%"
								style:top="{(lane / ROWS) * 100}%"
							></button>
						{/if}
					{/each}
				{/each}
			{/if}
		</div>
	</div>

	<Header>
		<div class="hud">
			<button type="button" class="fast" data-sound={speed === 2 ? 'fast-off' : 'fast-on'} aria-label="Double speed" aria-pressed={speed === 2} onclick={() => (speed = speed === 2 ? 1 : 2)}></button>
			<button type="button" class="pause" data-sound="pause" aria-label="Pause" aria-haspopup="dialog" onclick={() => (paused = true)}></button>
		</div>
	</Header>
	<Pause bind:open={paused} onrestart={restart} />

	<div class="stage">
		<div class="copy">
			<h1><span>The mod menu for</span> <span>PvZ2 Gardendless</span></h1>
			<p>Cherry changes the rules while you play. Pick a seed packet, plant it, then flip a switch in the menu.</p>
			<div class="actions">
				<a class="press" href="#download">Download Cherry</a>
				<a class="press dark" href="/docs/start.html"><img src="/img/game/ui/book.avif" width="38" height="30" alt="" />Read the guide</a>
			</div>
		</div>

		<div class="bank" bind:this={bank} role="group" aria-label="Seed packets">
			<p class="wallet"><img src="/img/game/ui/sun.webp" width="34" height="34" alt="Sun" />{lawn.wallet}</p>
			{#each PACKETS as seed (seed)}
				<button
					type="button"
					class={['packet', { poor: !lawn.affordable(seed) }]}
					aria-pressed={chosen === seed}
					aria-label="{SEEDS[seed].name}, {SEEDS[seed].cost} sun"
					onclick={(event) => pick(seed, event.detail === 0)}
				>
					<img src="/img/game/ui/card-{seed}.webp" width="240" height="152" alt="" />
					<span class="wait" style:height="{waiting(seed) * 100}%"></span>
					<span class="cost">{SEEDS[seed].cost}</span>
				</button>
			{/each}
		</div>

		<div class="menu-slot">
			{#if open}
				<div class="menu" role="group" aria-label="Cherry menu demo">
					<div class="titlebar">
						<Wordmark size={24} color="#f3f3f3" />
						<button type="button" class="key" data-sound="menu-off" onclick={() => (open = false)}>Hide (P)</button>
					</div>
					<div class="cards">
						<fieldset>
							<legend>Sun &amp; planting</legend>
							{@render toggle('Unlimited sun', 'sun')}
							{@render toggle('No cooldown', 'cooldown')}
							{@render toggle('Auto collect', 'collect')}
						</fieldset>
						<fieldset>
							<legend>Zombies</legend>
							{@render toggle('Zombie ESP', 'esp')}
							{@render toggle('Freeze zombies', 'freeze')}
							{@render toggle('Zombie Moonwalk', 'moonwalk')}
						</fieldset>
						<label class="speed">
							<span>Game speed <output>{speed}x</output></span>
							<input type="range" min="0.25" max="5" step="0.25" bind:value={speed} onchange={() => play('volume')} style:--at="{((speed - 0.25) / 4.75) * 100}%" />
						</label>
						<div class="buttons">
							<button type="button" onclick={send}>Zombie horde</button>
							<button type="button" data-sound="toss" onclick={() => say(lawn.toss(), 'tossed')}>Toss everyone</button>
							<button type="button" data-sound="snap" onclick={() => say(lawn.snap(), 'turned to dust')}>Thanos snap</button>
							<button type="button" class="red" data-sound="boom" onclick={() => say(lawn.killAll(), 'wiped')}>Kill all zombies</button>
						</div>
					</div>
					<p class="status"><span role="status">{status || 'Click a zombie to hit it.'}</span><span>Kills {lawn.kills}</span></p>
				</div>
			{:else}
				<button type="button" class="reopen" data-sound="menu-on" onclick={() => (open = true)}>Show menu (P)</button>
			{/if}
		</div>
	</div>

</section>

<style>
	/*
	 * The game's front yard. --yard is the picture's width, and everything on it is placed in percent.
	 * The hero is one screen tall, and the picture grows with the screen in both directions, so the two
	 * lower lanes always sit below the menu.
	 */
	.hero {
		--yard: max(110vw, 1400px, 182svh);
		position: relative;
		height: clamp(730px, 100svh, 1240px);
		background: #4d7a27;
		overflow: hidden;
	}

	.yard {
		position: absolute;
		bottom: 0;
		left: calc(50% - var(--yard) * 0.455);
		width: var(--yard);
		aspect-ratio: 2560 / 1420;
		isolation: isolate;
		background: url(/img/game/yard-day.avif) 0 0 / 100% 100%;
	}

	/* The house throws its shade over the left of the lawn, which keeps the text readable. */
	.yard::before {
		position: absolute;
		inset: 0;
		background: linear-gradient(97deg, rgb(16 24 8 / 0.74) 20%, rgb(16 24 8 / 0.52) 40%, transparent 56%);
		content: '';
	}

	.lawn {
		position: absolute;
		top: 22.5%;
		left: 16.7%;
		width: 57.5%;
		height: 68.2%;
	}

	/* Fast forward and pause, in the corner where the game keeps them. */
	.hud {
		display: flex;
		gap: 4px;
	}

	.hud button {
		width: 52px;
		height: 52px;
		padding: 0;
		border: 0;
		background: 50% / contain no-repeat;
		cursor: pointer;
	}

	.hud button:hover {
		filter: brightness(1.12);
	}

	.hud .fast {
		background-image: url(/img/game/ui/fast.webp);
	}

	.hud .fast[aria-pressed='true'] {
		background-image: url(/img/game/ui/fast-on.webp);
	}

	.hud .pause {
		background-image: url(/img/game/ui/pause.webp);
	}

	.hud .pause:active {
		background-image: url(/img/game/ui/pause-on.webp);
	}

	.stage {
		position: relative;
		z-index: 2;
		display: grid;
		grid-template-columns: 104px minmax(0, 1fr) 440px;
		gap: 0 clamp(18px, 2vw, 32px);
		align-items: start;
		width: var(--page);
		margin: 0 auto;
		padding-top: 18px;
		pointer-events: none;
	}

	.stage :is(a, .menu, .reopen, .packet) {
		pointer-events: auto;
	}

	h1 {
		font-size: clamp(38px, 5vw, 80px);
		line-height: 1;
	}

	h1 span {
		display: block;
	}

	.copy p {
		max-width: 40ch;
		margin-top: 20px;
		color: #f3f6ea;
		font-size: 19px;
	}

	.actions {
		display: flex;
		flex-wrap: wrap;
		gap: 10px;
		margin-top: 28px;
	}

	/* The demo copies the app window: dark panel, cherry divider, compact rows. */
	.menu {
		border-radius: 8px;
		background: var(--panel);
		color: var(--text);
		font-family: var(--app);
		font-size: 14px;
		box-shadow: var(--slab);
		overflow: hidden;
	}

	.titlebar {
		display: flex;
		align-items: center;
		height: 46px;
		padding: 0 12px;
		border-bottom: 1px solid var(--cherry);
		background: var(--bar);
	}

	.menu button,
	.reopen {
		min-height: 32px;
		padding: 0 10px;
		border: 1px solid var(--line);
		border-radius: 4px;
		background: #141414;
		color: var(--text);
		font-size: 13px;
		cursor: pointer;
	}

	.menu button:hover {
		background: #2a2a2a;
	}

	.menu .key {
		margin-left: auto;
	}

	.reopen {
		display: block;
		font-family: var(--app);
		min-height: 44px;
		margin-left: auto;
		padding: 0 16px;
		font-size: 15px;
	}

	.cards {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 8px;
		padding: 8px;
	}

	fieldset {
		min-width: 0;
		margin: 0;
		padding: 0 10px 10px;
		border: 0;
		border-radius: 5px;
		background: #242424;
	}

	legend {
		float: left;
		width: calc(100% + 20px);
		margin: 0 -10px 6px;
		padding: 7px 10px;
		border-bottom: 1px solid var(--cherry-deep);
	}

	.toggle {
		display: flex;
		clear: both;
		align-items: center;
		gap: 8px;
		min-height: 28px;
		color: var(--dim);
		white-space: nowrap;
		cursor: pointer;
	}

	.toggle:has(:checked) {
		color: var(--text);
	}

	.toggle input {
		position: absolute;
		opacity: 0;
	}

	.box {
		display: grid;
		flex: none;
		place-items: center;
		width: 15px;
		height: 15px;
		border: 1px solid #3c3c3c;
		border-radius: 3px;
		background: #141414;
	}

	input:checked + .box {
		border-color: var(--cherry);
		background: var(--cherry);
	}

	input:checked + .box::after {
		width: 8px;
		height: 4px;
		border: solid #fff;
		border-width: 0 0 2px 2px;
		content: '';
		transform: translateY(-1px) rotate(-45deg);
	}

	input:focus-visible + .box {
		outline: 2px solid #fff;
		outline-offset: 2px;
	}

	.speed,
	.buttons {
		grid-column: 1 / -1;
	}

	.speed {
		padding: 8px 10px 10px;
		border-radius: 5px;
		background: #242424;
	}

	.speed span {
		display: flex;
		justify-content: space-between;
	}

	.speed input {
		display: block;
		width: 100%;
		height: 22px;
		margin: 2px 0 0;
		background: linear-gradient(var(--cherry), var(--cherry)) 0 50% / var(--at) 5px no-repeat, linear-gradient(#111, #111) 0 50% / 100% 5px no-repeat;
		appearance: none;
		cursor: pointer;
	}

	.speed input::-webkit-slider-thumb {
		width: 9px;
		height: 18px;
		border-radius: 2px;
		background: #fff;
		appearance: none;
	}

	.speed input::-moz-range-thumb {
		width: 9px;
		height: 18px;
		border: 0;
		border-radius: 2px;
		background: #fff;
	}

	.buttons {
		display: grid;
		grid-template-columns: repeat(4, auto);
		gap: 5px;
	}

	.menu .buttons button {
		padding: 0 4px;
		font-size: 12px;
		white-space: nowrap;
	}

	.menu .buttons .red {
		border-color: #6d2c30;
		background: #2c1517;
		color: #ff9a9b;
	}

	.menu .buttons .red:hover {
		background: #3b1b1e;
	}

	.status {
		display: flex;
		justify-content: space-between;
		gap: 12px;
		padding: 2px 12px 10px;
		color: var(--dim);
		font-size: 13px;
	}

	.lawn {
		--h: calc(var(--yard) * 0.088);
		container-type: size;
	}

	.spot {
		position: absolute;
		top: 0;
		left: 0;
		width: 0;
		height: 0;
		padding: 0;
		border: 0;
		background: none;
	}

	.walker {
		cursor: crosshair;
	}

	.pea {
		position: absolute;
		top: 0;
		left: 0;
		width: calc(var(--h) * 0.155);
		height: calc(var(--h) * 0.155);
		border: 2px solid #1f5a08;
		border-radius: 50%;
		background: radial-gradient(circle at 36% 30%, #e0ff9c 0 16%, #8fe02f 20% 62%, #63b81a 66%);
	}

	.boom {
		position: absolute;
		top: 0;
		left: 0;
		z-index: 60;
		width: calc(var(--h) * 2.96);
		height: calc(var(--h) * 2.57);
		background: url(/img/game/boom.avif) 0 0 / 600% 300%;
		margin: calc(var(--h) * -2.043) 0 0 calc(var(--h) * -1.48);
		pointer-events: none;
	}

	.sun {
		position: absolute;
		top: 0;
		left: 0;
		z-index: 70;
		width: calc(var(--h) * 0.5);
		height: calc(var(--h) * 0.5);
		padding: 0;
		border: 0;
		background: url(/img/game/ui/sun.webp) 50% / contain no-repeat;
		margin: calc(var(--h) * -0.25);
		cursor: pointer;
		animation: drop 420ms var(--ease);
	}

	@keyframes drop {
		from {
			opacity: 0;
			transform: translateY(-46px);
		}
	}

	.tile {
		position: absolute;
		z-index: 80;
		width: calc(100% / 9);
		height: 20%;
		padding: 0;
		border: 2px solid rgb(255 255 255 / 0.28);
		border-radius: 6px;
		background: rgb(255 255 255 / 0.08);
		cursor: pointer;
	}

	.tile:is(:hover, :focus-visible) {
		border-color: #fff;
		background: rgb(255 255 255 / 0.34);
	}

	/* Seed bank down the left edge, where the game keeps it. */
	.bank {
		display: grid;
		grid-row: 1;
		grid-column: 1;
		gap: 6px;
	}

	.wallet {
		display: flex;
		align-items: center;
		gap: 4px;
		min-height: 38px;
		padding: 0 8px 0 4px;
		border-radius: 10px;
		background: rgb(12 16 6 / 0.86);
		color: #fff;
		font: 700 21px/1 var(--display);
		font-variant-numeric: tabular-nums;
	}

	.packet {
		position: relative;
		padding: 0;
		border: 0;
		border-radius: 7px;
		background: none;
		cursor: pointer;
	}

	.packet:hover {
		filter: brightness(1.1);
	}

	.packet[aria-pressed='true'] {
		outline: 4px solid #ffc21c;
		outline-offset: -1px;
	}

	.packet.poor img {
		filter: grayscale(0.7) brightness(0.6);
	}

	.wait {
		position: absolute;
		inset: 3px 4px auto;
		max-height: calc(100% - 8px);
		background: rgb(8 10 4 / 0.66);
		pointer-events: none;
	}

	.cost {
		position: absolute;
		right: 9px;
		bottom: 7px;
		color: #fff;
		font: 700 20px/1 var(--display);
		paint-order: stroke fill;
		-webkit-text-stroke: 4px var(--ink);
	}

	.walker > :global(.zombie) {
		position: absolute;
		bottom: 0;
		left: 0;
	}

	.walker.dying {
		opacity: 0;
		transition: opacity 240ms 860ms;
	}

	.walker.dust {
		opacity: 0;
		filter: grayscale(1);
		transition: opacity 700ms ease-in;
	}

	/* Narrow screens stack: text, seed packets on the lawn, then the menu right below it. */
	@media (max-width: 1000px) {
		.hero {
			/* All nine columns fit the screen, and four lanes are open. */
			--yard: 170.5vw;
			display: flex;
			flex-direction: column;
			height: auto;
			padding-bottom: 72px;
			background: #1c2a10;
		}

		.stage {
			display: contents;
		}

		.copy,
		.bank,
		.menu-slot {
			z-index: 2;
			width: var(--page);
			margin: 0 auto;
		}

		.copy {
			order: 1;
			padding-top: 12px;
		}

		.bank {
			order: 2;
			grid-template-columns: max-content repeat(4, minmax(0, 96px));
			align-items: center;
			margin-top: 26px;
		}

		.yard {
			position: relative;
			bottom: auto;
			left: calc(var(--yard) * -0.161);
			flex: none;
			order: 3;
			/* The hedge and the path slide up behind the packets. */
			margin-top: calc(var(--yard) * -0.15);
			background-image: url(/img/game/yard-day-small.avif);
		}

		.yard::before {
			background: linear-gradient(rgb(28 42 16) 0 14%, transparent 27%);
		}

		.menu-slot {
			order: 4;
			margin-top: 14px;
		}

		.reopen {
			margin-left: 0;
		}

		.wallet {
			font-size: 18px;
		}

		.cost {
			right: 6px;
			bottom: 5px;
			font-size: 16px;
		}
	}

	@media (max-width: 600px) {
		/* Names and distances would cover each other at this size. The boxes and health bars stay. */
		.walker :global(:is(b, small)) {
			display: none;
		}

		.packet {
			height: 46px;
		}

		.packet img {
			width: 100%;
			height: 100%;
		}
	}

	@media (max-width: 600px), (pointer: coarse) {
		.menu button,
		.toggle {
			min-height: 44px;
		}

		.titlebar {
			height: 56px;
		}

		.buttons {
			grid-template-columns: 1fr 1fr;
		}

		.menu .buttons button {
			font-size: 14px;
		}

		.speed input {
			height: 44px;
		}
	}
</style>
