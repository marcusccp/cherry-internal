<script lang="ts">
	import { onDestroy } from 'svelte';
	import Zombie, { type Kind } from './Zombie.svelte';
	import { play } from './sound.svelte';
	import Talker from './Talker.svelte';

	const source = `local hud = cherry.hud.text("waves", {
  title = "Wave", text = "Waiting"
})

cherry.on("wave.change", function(w)
  hud:set_text(w.wave .. "/" .. w.waves)
end)`;

	/** Same token colors as Cherry's editor. Order matters: strings first, so nothing inside them is matched. */
	const TOKEN = /("[^"]*")|\b(local|function|end)\b|\b(cherry|hud|text|on|set_text)(?=[.:(])|(\d+)|([^"\w]+|\w+)/g;
	const KINDS = ['str', 'kw', 'fn', 'num', 'op'];
	const lines = source.split('\n').map((line) => [...line.matchAll(TOKEN)].map((m) => ({ text: m[0], kind: KINDS[m.slice(1).findIndex(Boolean)] })));

	type Walker = { id: number; kind: Kind; x: number; row: number; frame: number };

	const LEVELS = [
		{ name: 'Wave Tracker', about: 'Tells you when a new wave starts. You can switch it off in Cherry.', world: 'egypt', who: 'explorer', link: 'extensions.html#:~:text=Create%20a%20module' },
		{ name: 'Wave Journal', about: 'Adds a panel to Cherry with a switch and a line that follows the wave.', world: 'cowboy', who: 'prospector', link: 'extensions.html#:~:text=Add%20a%20switch' },
		{ name: 'Session watcher', about: 'Prints each new wave and each change in the match.', world: 'pirate', who: 'captain', link: 'extensions.html#:~:text=Follow%20a%20session' },
		{ name: 'Greet command', about: 'Shows how to add a command of your own, with a name to pass in.', world: 'dark', who: 'wizard', link: 'extensions.html#:~:text=Add%20a%20command' }
	];

	const WAVES = 5;
	const HATS: Kind[] = ['basic', 'cone', 'basic', 'bucket', 'basic', 'cone', 'bucket'];

	let wave = $state(0);
	let running = $state(false);
	let widget = $state(false);
	let walkers = $state<Walker[]>([]);
	let loop = 0;
	let born = 0;

	function send(count: number) {
		for (let i = 0; i < count; i++) walkers.push({ id: born, kind: HATS[born % HATS.length], x: 104 + i * 9, row: born++ % 3, frame: born * 7 });
	}

	/** Stopping a script in Cherry also removes what it drew. */
	function stop() {
		cancelAnimationFrame(loop);
		running = widget = false;
		wave = 0;
		walkers = [];
	}

	function execute() {
		stop();
		widget = true;
		if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
			wave = WAVES;
			send(3);
			walkers.forEach((walker, index) => (walker.x = 62 + index * 15));
			return;
		}
		running = true;
		let last = performance.now();
		let next = 1;
		loop = requestAnimationFrame(function move(now) {
			const dt = Math.min((now - last) / 1000, 0.05);
			last = now;
			next -= dt;
			if (next <= 0 && wave < WAVES) {
				wave++;
				// The two flags on the meter.
				if (wave === 3) play('wave', 0.4);
				if (wave === WAVES) play('final-wave', 0.4);
				next = 2.4;
				send(wave > 2 ? 2 : 1);
			}
			for (const walker of walkers) {
				walker.x -= 6.4 * dt;
				walker.frame += 13 * dt;
			}
			if (walkers.some((walker) => walker.x < -14)) walkers = walkers.filter((walker) => walker.x >= -14);
			if (wave === WAVES && !walkers.length) running = false;
			else loop = requestAnimationFrame(move);
		});
	}

	onDestroy(() => {
		if (typeof cancelAnimationFrame === 'function') cancelAnimationFrame(loop);
	});
</script>

<section id="scripts" aria-labelledby="scripts-heading">
	<h2 id="scripts-heading">Write your own mods in Lua</h2>
	<p class="lead">Seven lines put a wave counter on the screen. Press Execute to watch a short replay.</p>

	<div class="stage">
		<div class="boss">
			<Talker
				name="Dr. Zomboss"
				voice="zomboss"
				side="left"
				art={{ src: '/img/game/zomboss.avif', width: 354, height: 589 }}
				lines={[
					'So this is where you change the rules. My zombies would like a word.',
					'I earned my doctorate in thanatology in only two weeks. You needed a mod menu.',
					'Go on, press Execute. Watch my zombies walk. Beautiful, yes?',
					'Stop poking the robot. It was expensive.'
				]}
			/>
		</div>
		<!-- Laid out like the Executor page in Cherry. -->
		<div class="editor">
			<div class="tabs"><span>wave-hud</span></div>
			<p class="info">{lines.length} lines | Lua | {(source.length / 1024).toFixed(1)}/256 KB</p>
			<!-- svelte-ignore a11y_no_noninteractive_tabindex (keyboard users need to scroll long lines) -->
			<pre tabindex="0" aria-label="wave-hud.lua"><code>{#each lines as tokens, index (index)}<span class="line"
							>{#each tokens as token, at (at)}<span class={token.kind}>{token.text}</span>{/each}{'\n'}</span
						>{/each}</code></pre>
			<div class="tools">
				<button type="button" data-sound="rock" onclick={execute}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 2L20 12L6 22Z" /></svg>Execute</button>
				<button type="button" data-sound="seed-back" disabled={!widget} onclick={stop}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 4H20V20H4Z" /></svg>Stop</button>
				<span role="status">{running ? 'Running' : widget ? 'Idle' : ''}</span>
			</div>
		</div>

		<div class="game board">
			<div class="yard">
			<div class="meter" aria-hidden="true" style:--done={wave / WAVES}><i></i><b class={{ up: wave >= 3 }}></b><b class={{ up: wave >= WAVES }}></b><span></span></div>
			{#if widget}
				<div class="hud">
					<h3 id="wave-label">Wave</h3>
					<output aria-labelledby="wave-label">{wave ? `${wave}/${WAVES}` : 'Waiting'}</output>
				</div>
			{/if}
			<div class="zombies" aria-hidden="true">
				{#each walkers as walker (walker.id)}
					<div style:z-index={walker.row} style:translate="{walker.x}cqw {50 + walker.row * 20}cqh">
						<Zombie kind={walker.kind} frame={walker.frame} />
					</div>
				{/each}
			</div>
			</div>
		</div>
	</div>

	<!-- Laid out like a list of levels. Every script is from the docs. -->
	<ul class="levels">
		{#each LEVELS as { name, about, world, who, link } (name)}
			<li style:background-image="linear-gradient(90deg, rgb(10 8 6 / 0.72), rgb(10 8 6 / 0.5)), url(/img/game/ui/world-{world}.webp)">
				<div class="who"><img src="/img/game/zoo-{who}.avif" width="480" height="440" alt="" loading="lazy" /></div>
				<div class="about">
					<h3>{name}</h3>
					<p>{about}</p>
				</div>
				<a class="press green" href="/docs/{link}" aria-label="See the code for {name}">See the code</a>
			</li>
		{/each}
	</ul>

	<p class="links">
		<a href="/docs/quickstart.html">Learn the basics</a>
		<a href="/docs/playground.html">Edit the counter in the playground</a>
	</p>
</section>

<style>
	section {
		width: var(--page);
		margin: var(--gap) auto 0;
	}

	.lead {
		max-width: 58ch;
		margin-top: 12px;
		color: var(--soft);
		font-size: 18px;
	}

	.stage {
		position: relative;
		margin-top: 34px;
		padding-bottom: 40px;
	}

	/* He stands on the window's right corner. */
	.boss {
		--h: clamp(300px, 27vw, 400px);
		position: absolute;
		right: 40px;
		bottom: calc(100% - 9px);
		z-index: 2;
	}

	@media (min-width: 701px) {
		section {
			margin-top: calc(var(--gap) + 84px);
		}

		h2,
		.lead {
			max-width: min(58ch, 100% - 290px);
		}
	}

	@media (max-width: 700px) {
		.stage {
			margin-top: 262px;
		}

		.boss {
			--h: 240px;
			right: 14px;
		}
	}

	.game {
		padding: 26px 26px 30px;
	}

	.yard {
		position: relative;
		height: 460px;
		border: 3px solid #1a0f07;
		border-radius: 12px;
		background: url(/img/game/yard-day.avif) 38% 78% / 1560px auto;
		overflow: hidden;
	}

	.editor {
		position: absolute;
		bottom: 0;
		left: 54px;
		z-index: 1;
		width: min(500px, 46%);
		border-radius: 8px;
		background: #1a1a1b;
		font-family: var(--app);
		box-shadow: var(--slab);
		overflow: hidden;
	}

	.tabs {
		padding: 5px 6px 0;
		border-bottom: 1px solid #2c2c2e;
		background: #121214;
	}

	.tabs span {
		display: inline-block;
		padding: 7px 18px 6px;
		border-bottom: 2px solid var(--cherry);
		border-radius: 5px 5px 0 0;
		background: #3a3a3d;
		font-size: 14px;
	}

	.info {
		padding: 8px 14px;
		font-size: 13px;
	}

	pre {
		margin: 0 8px;
		padding: 10px 0;
		border: 1px solid #0f0f10;
		border-radius: 4px;
		background: linear-gradient(90deg, #202022 0 43px, #323235 43px 44px, transparent 44px) #1d1d1f;
		color: #d1d5db;
		font: 500 13.5px/1.7 ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
		counter-reset: line;
		overflow-x: auto;
	}

	code {
		font: inherit;
	}

	.line {
		display: block;
		min-width: max-content;
		padding-right: 14px;
	}

	.line::before {
		display: inline-block;
		width: 44px;
		margin-right: 12px;
		padding-right: 11px;
		color: #85858c;
		text-align: right;
		content: counter(line);
		counter-increment: line;
	}

	.str {
		color: #98c577;
	}

	.kw {
		color: #e87d86;
	}

	.fn {
		color: #69b1ec;
	}

	.num {
		color: #e6b065;
	}

	.tools {
		display: flex;
		align-items: center;
		gap: 6px;
		padding: 8px;
	}

	.tools button {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		min-height: 38px;
		padding: 0 14px;
		border: 1px solid var(--line);
		border-radius: 4px;
		background: #242426;
		font-size: 14px;
		cursor: pointer;
	}

	.tools button:first-child {
		border-color: #d95558;
		background: var(--cherry-deep);
		color: #fff;
	}

	.tools button:hover:enabled {
		filter: brightness(1.15);
	}

	.tools button:disabled {
		color: #8d8b91;
		cursor: default;
	}

	.tools svg {
		width: 13px;
		height: 13px;
		fill: currentcolor;
	}

	.tools span {
		margin-left: auto;
		padding-right: 8px;
		color: var(--dim);
		font-size: 13px;
	}

	.zombies {
		--h: 160px;
		position: absolute;
		inset: 0;
		container-type: size;
	}

	.zombies div {
		position: absolute;
		top: 0;
		left: 0;
		width: 0;
		height: 0;
	}

	.zombies div > :global(.zombie) {
		position: absolute;
		bottom: 0;
		left: 0;
	}

	/* The game's own wave meter: a zombie head moves from right to left, past a flag for each big wave. */
	.meter {
		position: absolute;
		top: 30px;
		left: 24px;
		z-index: 60;
		width: 250px;
		height: 20px;
		border: 3px solid var(--ink);
		border-radius: 10px;
		background: #2a2f1c;
	}

	.meter i {
		position: absolute;
		inset: 0;
		border-radius: 7px;
		background: #7be03a;
		clip-path: inset(0 0 0 calc((1 - var(--done)) * 100%));
		transition: clip-path 700ms linear;
	}

	.meter b {
		position: absolute;
		top: -14px;
		left: 40%;
		width: 26px;
		height: 24px;
		background: url(/img/game/ui/flag.webp) 50% / contain no-repeat;
		transition: transform 300ms var(--ease);
	}

	.meter b + b {
		left: 0;
	}

	.meter b.up {
		transform: translateY(-9px);
	}

	.meter span {
		position: absolute;
		top: -12px;
		left: calc((1 - var(--done)) * 100% - 18px);
		width: 36px;
		height: 38px;
		background: url(/img/game/ui/head.webp) 50% / contain no-repeat;
		transition: left 700ms linear;
	}

	.hud {
		position: absolute;
		top: 24px;
		right: 24px;
		z-index: 60;
		width: 136px;
		border-radius: 5px;
		background: var(--panel);
		font-family: var(--app);
		overflow: hidden;
	}

	.hud h3 {
		margin: 0;
		padding: 6px 12px;
		border-bottom: 1px solid var(--cherry);
		background: var(--bar);
		font: 600 14px/1.4 var(--app);
	}

	output {
		display: block;
		padding: 7px 12px 9px;
		font-size: 20px;
		line-height: 1.3;
	}

	/* A dark tray with one card per script. */
	.levels {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 14px;
		margin: 30px 0 0;
		padding: 26px;
		border: 0 solid;
		border-image: url(/img/game/ui/deep.webp) 80 fill / 40px;
		list-style: none;
	}

	.levels li {
		position: relative;
		display: grid;
		grid-template-columns: 136px minmax(0, 1fr);
		gap: 0 14px;
		align-items: center;
		min-height: 164px;
		padding: 14px 16px 14px 0;
		border: 4px solid #f4eed6;
		border-radius: 12px;
		background-position: 50%;
		background-size: cover;
		box-shadow: 0 0 0 2px #14100f;
		overflow: hidden;
	}

	/* The art is wide, so only the zombie in the middle of it shows. */
	.who {
		grid-row: 1 / 3;
		align-self: end;
		height: 142px;
		margin-bottom: -14px;
	}

	.who img {
		max-width: none;
		width: auto;
		height: 100%;
		translate: calc(76px - 50%);
	}

	.about {
		align-self: end;
	}

	.levels h3 {
		margin: 0;
		color: #ffe14d;
		font: 700 27px/1.05 var(--display);
		paint-order: stroke fill;
		-webkit-text-stroke: 5px var(--ink);
	}

	.levels p {
		margin-top: 4px;
		color: #fff;
		font-size: 16px;
		line-height: 1.4;
		text-shadow: 0 1px 2px #000;
	}

	.levels .press {
		grid-column: 2;
		justify-self: end;
		align-self: end;
		min-height: 48px;
		margin-top: 8px;
		padding-inline: 18px;
		font-size: 17px;
	}

	.links {
		display: flex;
		flex-wrap: wrap;
		gap: 0 28px;
		margin-top: 16px;
	}

	@media (max-width: 1000px) {
		.levels {
			grid-template-columns: minmax(0, 1fr);
			margin-inline: -10px;
			padding: 18px;
		}

		.stage {
			padding-bottom: 0;
		}

		.editor {
			position: relative;
			left: 0;
			width: 100%;
		}

		.game {
			margin: 22px -10px 0;
			padding: 20px 18px 24px;
		}

		.yard {
			height: 320px;
			background-size: 1000px auto;
		}

		.zombies {
			--h: 108px;
		}

		.tools button {
			min-height: 44px;
		}
	}

	@media (max-width: 600px) {
		pre {
			font-size: 12px;
		}

		.meter {
			left: 20px;
			width: 170px;
		}

		.hud {
			top: 14px;
			right: 14px;
			width: 104px;
		}
	}
</style>
