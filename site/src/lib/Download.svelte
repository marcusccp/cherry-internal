<script lang="ts">
	import { onMount } from 'svelte';

	/** The red button takes the file most people need. Every /get address is in static/_redirects. */
	const WAYS = [
		{
			id: 'mac',
			name: 'Mac',
			title: 'Cherry Loader for Mac',
			first: 'Apple has not certified the app, so the first launch is blocked. Open System Settings, Privacy & Security, then click Open Anyway.',
			files: [['universal', 'Universal'], ['arm64', 'Apple silicon'], ['x64', 'Intel']]
		},
		{
			id: 'windows',
			name: 'Windows',
			title: 'Cherry Loader for Windows',
			first: 'Microsoft has not certified the app, so the first launch is blocked. Click More info, then Run anyway.',
			files: [['x64-user', 'x64, just for you'], ['arm64-user', 'ARM64, just for you'], ['x64-system', 'x64, all users'], ['arm64-system', 'ARM64, all users']]
		},
		{
			id: 'linux',
			name: 'Linux',
			title: 'Cherry Loader for Linux',
			first: 'The AppImage runs on most distributions. Make it executable first. On Debian and Ubuntu take the .deb, on Fedora and openSUSE the .rpm.',
			files: [['x64-appimage', 'AppImage x64'], ['arm64-appimage', 'AppImage ARM64'], ['x64-deb', '.deb x64'], ['arm64-deb', '.deb ARM64'], ['x64-rpm', '.rpm x64'], ['arm64-rpm', '.rpm ARM64']]
		}
	];

	let way = $state('mac');
	let tabs = $state<HTMLDivElement>();

	onMount(() => {
		const agent = navigator.userAgent;
		if (/Windows/.test(agent)) way = 'windows';
		else if (/Linux|X11/.test(agent) && !/Android/.test(agent)) way = 'linux';
	});

	/** Arrow keys walk along the tabs. */
	function onkeydown(event: KeyboardEvent) {
		const step = { ArrowRight: 1, ArrowLeft: -1 }[event.key];
		if (!step) return;
		event.preventDefault();
		const at = WAYS.findIndex(({ id }) => id === way);
		const next = (at + step + WAYS.length) % WAYS.length;
		way = WAYS[next].id;
		(tabs?.children[next] as HTMLElement).focus();
	}
</script>

<section id="download" aria-labelledby="download-heading">
	<h2 id="download-heading">Download Cherry</h2>

	<!-- svelte-ignore a11y_interactive_supports_focus (the tabs inside take the focus) -->
	<div class="tabs" role="tablist" aria-label="Your system" bind:this={tabs} {onkeydown}>
		{#each WAYS as { id, name } (id)}
			<button type="button" role="tab" id="tab-{id}" data-sound="page" class={['tab', id]} aria-selected={way === id} aria-controls="way-{id}" tabindex={way === id ? 0 : -1} onclick={() => (way = id)}>{name}</button>
		{/each}
	</div>

	<div class="board">
		{#each WAYS as { id, name, title, first, files } (id)}
			<div class="card" role="tabpanel" id="way-{id}" aria-labelledby="tab-{id}" hidden={way !== id}>
				<h3>{title}</h3>
				<div class="body">
					<img src="/img/guide-loader.webp" alt="Cherry Loader with the game tile selected and the Inject button ready" width="948" height="684" loading="lazy" />
					<div>
						<p>Open the game, click its tile in Cherry Loader, then click Inject. The game reopens with Cherry loaded. New versions install themselves.</p>
						<p class="first">{first}</p>
					</div>
					<a class="press" href="/get/{id}" rel="external"><img src="/img/art/os-{id}.{id === 'linux' ? 'avif' : 'svg'}" width="36" height="36" alt="" />Download for {name}</a>
					<ul class="rows">
						{#each files as [file, label] (file)}<li><a href="/get/{id}-{file}" rel="external">{label}</a></li>{/each}
					</ul>
				</div>
			</div>
		{/each}
	</div>

	<div class="other">
		<div>
			<div class="board">
				<div class="card green">
					<h3>In your browser</h3>
					<p>Install the userscript in Tampermonkey or Violentmonkey, then play at <a href="https://play.pvzge.com">play.pvzge.com</a>.</p>
				</div>
			</div>
			<div class="edge"><a class="press dark" href="/downloads/Cherry-1.7.user.js">Install the userscript</a></div>
		</div>
		<div>
			<div class="board">
				<div class="card purple">
					<h3>With GP-Next</h3>
					<p>Add the ZIP file as a mod.</p>
				</div>
			</div>
			<div class="edge"><a class="press dark" href="/downloads/Cherry-1.7-gpnext.zip" download>Download the mod</a></div>
		</div>
	</div>

	<noscript><style>#download [hidden] { display: block !important; } #download .tabs { display: none; }</style></noscript>

	<!-- The game writes its tips on a dark band across the lawn. -->
	<p class="tip">Press <kbd>P</kbd> in the game to open the menu!</p>
	<div class="help">
		<a class="press dark" href="/docs/start.html">Read the guide</a>
		<a class="press purple" href="/docs/troubleshooting.html">Fix a problem</a>
	</div>
</section>

<style>
	section {
		width: min(1040px, var(--page));
		margin: var(--gap) auto 0;
	}

	h2 {
		text-align: center;
	}

	/* Folder tabs behind the window. The open one points down into it. */
	.tabs {
		display: flex;
		justify-content: center;
		gap: clamp(4px, 1.4vw, 16px);
		margin-top: 30px;
		padding: 0 22px;
	}

	.tab {
		position: relative;
		flex: 0 1 190px;
		min-width: 0;
		min-height: 62px;
		margin-bottom: -6px;
		padding: 0 6px 6px;
		border: 5px solid #f4eed6;
		border-bottom: 0;
		border-radius: 17px 17px 0 0;
		background: linear-gradient(var(--from), var(--to));
		box-shadow: 0 0 0 2px #14100f;
		color: #fff;
		font: 700 clamp(19px, 2vw, 22px)/1 var(--display);
		white-space: nowrap;
		paint-order: stroke fill;
		-webkit-text-stroke: 4px var(--ink);
		cursor: pointer;
	}

	.mac {
		--from: #e2292b;
		--to: #8f1214;
	}

	.windows {
		--from: #1a5fd0;
		--to: #0a3488;
	}

	.linux {
		--from: #f2cf2a;
		--to: #c78d0e;
	}

	.green {
		--from: #74b40c;
		--to: #477a00;
	}

	.purple {
		--from: #b82bbb;
		--to: #651071;
	}

	.tab:hover {
		filter: brightness(1.14);
	}

	.tab:active {
		translate: none;
	}

	.tab[aria-selected='true'] {
		z-index: 2;
	}

	.tab[aria-selected='true']::after {
		position: absolute;
		top: calc(100% - 1px);
		right: 12%;
		left: 12%;
		height: 19px;
		background: var(--to);
		clip-path: polygon(0 0, 100% 0, 50% 100%);
		content: '';
	}

	.board {
		position: relative;
		z-index: 1;
		padding: 36px;
	}

	.card[hidden] {
		display: none;
	}

	.body {
		display: grid;
		grid-template-columns: 300px minmax(0, 1fr);
		gap: 22px 30px;
		align-items: center;
		padding: 26px 28px 30px;
	}

	.body > img {
		border-radius: 8px;
		box-shadow:
			0 7px 0 #0b0b0c,
			0 16px 20px rgb(47 26 11 / 0.5);
	}

	.first {
		margin-top: 12px;
		font-size: 16px;
	}

	.other {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 22px;
		margin-top: 20px;
	}

	.other > div {
		display: flex;
		flex-direction: column;
	}

	.other .board {
		display: grid;
		flex: 1;
		padding: 28px 30px 58px;
	}

	.other h3 {
		padding: 12px 14px 14px;
		font-size: 27px;
	}

	.other p {
		padding: 16px 20px 20px;
		text-align: center;
	}

	.other a:not(.press) {
		color: #a3360c;
	}

	.rows {
		grid-template-columns: 1fr 1fr;
	}

	#way-mac .rows {
		grid-template-columns: repeat(3, 1fr);
	}

	.tip {
		position: relative;
		left: 50%;
		width: 100vw;
		margin-top: 34px;
		padding: 20px 16px 22px;
		background: rgb(0 0 0 / 0.62);
		color: #fff3a3;
		font: 700 clamp(23px, 2.6vw, 34px)/1.2 var(--display);
		text-align: center;
		paint-order: stroke fill;
		-webkit-text-stroke: 5px #000;
		translate: -50%;
	}

	kbd {
		color: #fff;
		font: inherit;
	}

	.help {
		display: flex;
		flex-wrap: wrap;
		justify-content: center;
		gap: 10px;
		margin-top: 18px;
	}

	@media (max-width: 820px) {
		.board {
			margin-inline: -10px;
			padding: 24px 22px 26px;
		}

		.other .board {
			padding: 22px 22px 54px;
		}

		.tabs {
			gap: 3px;
			padding: 0 8px;
		}

		.tab {
			flex: 1 1 auto;
			min-height: 54px;
			padding-inline: 2px;
			border-width: 3px;
			border-bottom: 0;
			border-radius: 12px 12px 0 0;
		}

		.body,
		.other {
			grid-template-columns: minmax(0, 1fr);
		}

		.body {
			gap: 18px;
			padding: 18px 14px 20px;
		}

		.rows a {
			padding-inline: 8px;
			font-size: 16px;
		}
	}
</style>
