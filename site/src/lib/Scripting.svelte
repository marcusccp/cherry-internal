<script lang="ts">
	import { onDestroy } from 'svelte';
	import Talker from './Talker.svelte';

	/** Drop a recorded Lua clip in static/media/lua.mp4 (or screenshot in static/img/) and set `video` or `image` below. */
	const LUA_MEDIA: { video: string | null; image: string | null; poster?: string; alt: string } = {
		video: null,
		image: null,
		alt: 'Lua script running inside Cherry in PvZ2 Gardendless'
	};

	const EXAMPLES = [
		{
			name: 'wave-hud.lua',
			source: `local hud = cherry.hud.text("waves", {
  title = "Wave", text = "Waiting"
})

cherry.on("wave.change", function(w)
  hud:set_text(w.wave .. "/" .. w.waves)
end)`
		},
		{
			name: 'wave-alert.lua',
			source: `local mod = cherry.module({
  id = "wave_alerts", name = "Wave Alerts"
})

mod:on("wave.change", function(w)
  cherry.notify("Wave " .. w.wave .. "/" .. w.waves)
end)`
		}
	];

	const TOKEN = /("[^"]*")|\b(local|function|end)\b|\b(cherry|hud|mod|module|notify|text|on|set_text)(?=[.:(])|(\d+)|([^"\w]+|\w+)/g;
	const KINDS = ['str', 'kw', 'fn', 'num', 'op'];
	const tokenize = (src: string) => src.split('\n').map((line) => [...line.matchAll(TOKEN)].map((m) => ({ text: m[0], kind: KINDS[m.slice(1).findIndex(Boolean)] })));

	let activeExample = $state(0);
	let copied = $state(false);
	let copyTimer: ReturnType<typeof setTimeout> | undefined;
	let toast = $state('');
	let toastTimer: ReturnType<typeof setTimeout> | undefined;

	const currentExample = $derived(EXAMPLES[activeExample]);
	const lines = $derived(tokenize(currentExample.source));

	async function copyCode() {
		try {
			await navigator.clipboard.writeText(currentExample.source);
			copied = true;
			toast = `Copied ${currentExample.name}`;
			clearTimeout(copyTimer);
			clearTimeout(toastTimer);
			copyTimer = setTimeout(() => (copied = false), 1500);
			toastTimer = setTimeout(() => (toast = ''), 2200);
		} catch {
			copied = false;
		}
	}

	onDestroy(() => {
		clearTimeout(copyTimer);
		clearTimeout(toastTimer);
	});

	const GUIDES = [
		['Quickstart', '/docs/quickstart.html'],
		['Browser playground', '/docs/playground.html'],
		['Build an extension', '/docs/extensions.html'],
		['Lua SDK file', '/docs/cherry.lua']
	];
</script>

<section id="scripts" aria-labelledby="scripts-heading">
	<h2 id="scripts-heading">Write your own mods in Lua</h2>
	<p class="lead">Cherry has Lua 5.3 built in. Read wave and lawn events, or draw your own counters on screen.</p>

	<div class="stage">
		<div class="board">
			<div class="card green">
				<h3><span class="ribbon-title">Lua 5.3</span></h3>
				<div class="body">
					<div class="well media">
						{#if LUA_MEDIA.video}
							<video autoplay muted loop playsinline poster={LUA_MEDIA.poster} aria-label={LUA_MEDIA.alt}>
								<source src={LUA_MEDIA.video} />
							</video>
						{:else if LUA_MEDIA.image}
							<img src={LUA_MEDIA.image} alt={LUA_MEDIA.alt} loading="lazy" />
						{:else}
							<div class="code-card">
								<div class="tab-bar" role="group" aria-label="Lua examples">
									{#each EXAMPLES as ex, i (ex.name)}
										<button
											type="button"
											class={['code-tab', { active: activeExample === i }]}
											aria-pressed={activeExample === i}
											data-sound="page"
											onclick={() => {
												activeExample = i;
												copied = false;
											}}
										>{ex.name}</button>
									{/each}
									<button type="button" class="copy-btn" data-sound="tick" onclick={copyCode}>{copied ? 'Copied' : 'Copy'}</button>
								</div>
								<!-- svelte-ignore a11y_no_noninteractive_tabindex (keyboard users need to scroll long lines) -->
								<pre tabindex="0" aria-label={currentExample.name}><code>{#each lines as tokens, index (index)}<span class="line"
											>{#each tokens as token, at (at)}<span class={token.kind}>{token.text}</span>{/each}{'\n'}</span
										>{/each}</code></pre>
							</div>
						{/if}
					</div>

					<div class="info">
						<div class="note">
							<p>Paste a script into the Executor tab and press Play. Modules can add their own switches under Extensions.</p>
						</div>
						<ul class="rows">
							{#each GUIDES as [label, href] (href)}
								<li><a data-sound="page" {href}>{label}</a></li>
							{/each}
						</ul>
					</div>
				</div>
			</div>
		</div>

		<div class="edge">
			<a class="press green" href="/docs/quickstart.html"><img src="/img/game/ui/book.avif" width="34" height="27" alt="" />Read the Lua guide</a>
			<a class="press dark" href="/docs/playground.html"><img src="/img/game/ui/plant-food.webp" width="26" height="27" alt="" />Open the playground</a>
		</div>

		<div class="boss">
			<Talker
				name="Dr. Zomboss"
				voice="zomboss"
				side="left"
				art={{ src: '/img/game/zomboss.avif', width: 354, height: 589 }}
				lines={[
					'So this is where you change the rules. My zombies would like a word.',
					'I earned my doctorate in thanatology in only two weeks. You needed a mod menu.',
					'Stop poking the robot. It was expensive.'
				]}
			/>
		</div>
	</div>
</section>

{#if toast}
	<div class="tip-toast" role="status" aria-live="polite">{toast}</div>
{/if}

<style>
	section {
		width: var(--page);
		margin: var(--gap) auto 0;
	}

	h2,
	.lead {
		margin-inline: auto;
		text-align: center;
	}

	.lead {
		max-width: 58ch;
		margin-top: 12px;
		color: var(--soft);
		font-size: 18px;
	}

	.stage {
		position: relative;
		width: min(920px, 100%);
		margin: 28px auto 0;
	}

	/* Zomboss stands beside the right edge of the frame on wide screens, matching Gargantuar in About me. */
	.boss {
		--h: clamp(220px, 19vw, 270px);
		position: absolute;
		bottom: 18px;
		left: calc(100% + 10px);
		z-index: 2;
	}

	@media (max-width: 1259px) {
		.stage {
			margin-top: 172px;
		}

		.boss {
			--h: 175px;
			right: 20px;
			bottom: calc(100% - 10px);
			left: auto;
		}
	}

	@media (max-width: 700px) {
		.stage {
			margin-top: 148px;
		}

		.boss {
			--h: 150px;
			right: 12px;
		}
	}

	.board {
		position: relative;
		z-index: 1;
		padding: 34px 36px 58px;
	}

	.green {
		--from: #74b40c;
		--to: #477a00;
	}

	.green h3 {
		padding: 8px 16px 10px;
	}

	.ribbon-title {
		display: inline-grid;
		place-items: center;
		width: min(320px, 88%);
		aspect-ratio: 562 / 108;
		padding-bottom: 6px;
		background: url(/img/game/ui/ribbon.webp) 50% 50% / contain no-repeat;
		font-size: clamp(24px, 3.2vw, 34px);
		line-height: 1;
	}

	.tip-toast {
		position: fixed;
		right: 0;
		bottom: max(24px, env(safe-area-inset-bottom));
		left: 0;
		z-index: 60;
		padding: 12px 20px;
		border-top: 2px solid rgb(244 238 214 / 0.25);
		border-bottom: 2px solid rgb(244 238 214 / 0.25);
		background: rgb(16 12 8 / 0.86);
		color: #fff3a8;
		font: 700 clamp(19px, 2.2vw, 24px)/1.2 var(--display);
		text-align: center;
		paint-order: stroke fill;
		-webkit-text-stroke: 4px var(--ink);
		pointer-events: none;
		animation: tip-in 180ms var(--ease);
	}

	@keyframes tip-in {
		from {
			opacity: 0;
			translate: 0 10px;
		}
	}

	.body {
		display: grid;
		grid-template-columns: minmax(0, 1.18fr) minmax(0, 1fr);
		gap: 24px 26px;
		align-items: center;
		padding: 24px 26px 26px;
	}

	.well {
		padding: 6px;
		border: 0 solid;
		border-image: url(/img/game/ui/deep.webp) 64 fill / 18px;
		border-radius: 12px;
	}

	.media :is(video, img) {
		display: block;
		width: 100%;
		aspect-ratio: 16 / 9;
		border: 3px solid #1a0f07;
		border-radius: 8px;
		background: #141414;
		object-fit: cover;
		box-shadow: 0 4px 0 #1a0f07;
	}

	.code-card {
		border: 3px solid #1a0f07;
		border-radius: 8px;
		background: #1a1a1b;
		font-family: var(--app);
		box-shadow: 0 4px 0 #1a0f07;
		overflow: hidden;
	}

	.tab-bar {
		display: flex;
		align-items: center;
		gap: 4px;
		padding: 6px 8px 0;
		border-bottom: 1px solid #2c2c2e;
		background: #121214;
	}

	.code-tab {
		padding: 6px 12px 5px;
		border: 0;
		border-bottom: 2px solid transparent;
		border-radius: 5px 5px 0 0;
		background: transparent;
		color: #9b99a2;
		font-size: 13px;
		cursor: pointer;
	}

	.code-tab:hover {
		color: #ecebed;
	}

	.code-tab.active {
		border-bottom-color: var(--cherry);
		background: #303034;
		color: #ecebed;
	}

	.copy-btn {
		margin: 0 0 4px auto;
		padding: 4px 10px;
		border: 1px solid #3c3c40;
		border-radius: 5px;
		background: #232326;
		color: #ecebed;
		font-size: 12px;
		cursor: pointer;
	}

	.copy-btn:hover {
		background: #323236;
	}

	pre {
		margin: 0;
		padding: 14px 0;
		background: linear-gradient(90deg, #202022 0 38px, #323235 38px 39px, transparent 39px) #1d1d1f;
		color: #d1d5db;
		font: 500 13px/1.65 ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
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
		width: 38px;
		margin-right: 12px;
		padding-right: 10px;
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

	.note {
		padding: 16px 20px;
		border: 0 solid;
		border-image: url(/img/game/ui/paper.webp) 24 fill / 16px;
	}

	.info p {
		color: #453b05;
		font: 700 20px/1.35 var(--display);
	}

	.rows {
		grid-template-columns: 1fr;
		margin-top: 14px;
	}

	@media (max-width: 820px) {
		.board {
			margin-inline: -10px;
			padding: 22px 20px 54px;
		}

		.body {
			grid-template-columns: minmax(0, 1fr);
			gap: 18px;
			padding: 18px 16px 20px;
		}

		.well {
			padding: 5px;
			border-image-width: 12px;
		}

		pre {
			font-size: 12px;
		}

		.info p {
			font-size: 19px;
		}
	}

	@media (max-width: 360px) {
		.edge .press {
			padding-inline: 14px;
			font-size: 17px;
		}

		.note {
			padding: 12px 14px;
		}
	}
</style>
