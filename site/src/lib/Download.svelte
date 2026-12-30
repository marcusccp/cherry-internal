<script lang="ts">
	import PlantSprite from './PlantSprite.svelte';

	/** The button takes the file most people need. Every /get address is in static/_redirects. */
	const SYSTEMS = [
		{ id: 'mac', name: 'Mac', files: [['universal', 'Universal'], ['arm64', 'Apple silicon'], ['x64', 'Intel']] },
		{
			id: 'windows',
			name: 'Windows',
			files: [['x64-user', 'x64, just for you'], ['x64-system', 'x64, all users'], ['arm64-user', 'ARM64, just for you'], ['arm64-system', 'ARM64, all users']]
		},
		{
			id: 'linux',
			name: 'Linux',
			files: [['x64-appimage', 'AppImage x64'], ['arm64-appimage', 'AppImage ARM64'], ['x64-deb', '.deb x64'], ['arm64-deb', '.deb ARM64'], ['x64-rpm', '.rpm x64'], ['arm64-rpm', '.rpm ARM64']]
		}
	];
</script>

<section id="download" aria-labelledby="download-heading">
	<h2 id="download-heading">Download Cherry</h2>

	<div class="ways">
		<div class="mac">
			<div class="guards" aria-hidden="true"><div><PlantSprite seed="sunflower" frame={3} /></div><div><PlantSprite seed="cherry" /></div></div>
			<img src="/img/guide-loader.webp" alt="Cherry Loader with the game tile selected and the Inject button ready" width="948" height="684" loading="lazy" />
			<div>
				<h3>Cherry Loader</h3>
				<p>Open the game, click its tile in Cherry Loader, then click Inject. The game reopens with Cherry loaded.</p>
			</div>
			<div class="files">
				{#each SYSTEMS as system (system.id)}
					<div>
						<a class="press" href="/get/{system.id}" rel="external"><img src="/img/art/os-{system.id}.{system.id === 'linux' ? 'avif' : 'svg'}" width="36" height="36" alt="" />{system.name}</a>
						<ul>
							{#each system.files as [file, label] (file)}<li><a href="/get/{system.id}-{file}" rel="external">{label}</a></li>{/each}
						</ul>
					</div>
				{/each}
			</div>
			<p class="note">
				The apps are not signed, so the first launch is blocked. On a Mac, open System Settings, Privacy &amp; Security, then click Open Anyway.
				On Windows, click More info, then Run anyway.
			</p>
		</div>

		<div class="other">
			<h3>In a browser</h3>
			<p>Install the userscript in Tampermonkey or Violentmonkey, then play at play.pvzge.com.</p>
			<a class="press dark" href="/downloads/Cherry-1.7.user.js">Install the userscript</a>

			<h3>With GP-Next</h3>
			<p>Add the ZIP file as a mod.</p>
			<a class="press dark" href="/downloads/Cherry-1.7-gpnext.zip" download>Download the mod</a>
		</div>
	</div>

	<p class="after">
		Then press <kbd>P</kbd> in the game to open the menu.
		<a href="/docs/start.html">Read the guide</a>
		<a href="/docs/troubleshooting.html">Fix a problem</a>
	</p>
</section>

<style>
	section {
		width: var(--page);
		margin: var(--gap) auto 0;
	}

	.ways {
		display: grid;
		grid-template-columns: minmax(0, 1.75fr) minmax(0, 1fr);
		gap: clamp(32px, 5vw, 72px);
		align-items: center;
		margin-top: 74px;
	}

	.mac {
		position: relative;
		display: grid;
		grid-template-columns: 300px minmax(0, 1fr);
		gap: 36px;
		padding: 0 36px 34px;
		border-radius: 8px;
		background: linear-gradient(#2b2b2d, #171718);
		box-shadow: inset 0 2px 0 #515156, inset 0 -3px 0 #0b0b0c, var(--board);
	}

	/* Sunflower and Cherry Bomb stand on the panel's top edge. */
	.guards {
		--h: 118px;
		position: absolute;
		top: 6px;
		right: 60px;
		display: flex;
		gap: 96px;
	}

	.guards div {
		position: relative;
	}

	/* The loader stands above the panel, the way it floats over the game. */
	.mac > img {
		margin-top: -40px;
		border-radius: 8px;
		box-shadow:
			0 8px 0 #0b0b0c,
			0 24px 30px rgb(0 0 0 / 0.6);
	}

	.mac > div {
		padding-top: 30px;
	}

	h3 {
		margin: 0;
		font: 700 28px/1.1 var(--display);
		text-wrap: balance;
	}

	h3 + p {
		margin-top: 8px;
		color: var(--soft);
	}

	.press {
		margin-top: 18px;
	}

	.files {
		display: grid;
		grid-column: 1 / -1;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: 18px;
		margin-top: -8px;
		padding: 0;
	}

	.files .press {
		width: 100%;
		margin: 0;
	}

	.files ul {
		margin: 8px 0 0;
		padding: 0 0 0 6px;
		list-style: none;
	}

	.files li a {
		display: flex;
		align-items: center;
		min-height: 34px;
		font-size: 15px;
	}

	.note {
		grid-column: 1 / -1;
		margin-top: -14px;
		color: var(--dim);
		font-size: 14px;
	}

	.other h3:not(:first-child) {
		margin-top: 40px;
	}

	.other h3 {
		font-size: 24px;
	}

	.after {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 4px 8px;
		margin-top: 40px;
		color: var(--soft);
	}

	.after a {
		margin-left: 16px;
	}

	kbd {
		padding: 1px 9px;
		border-radius: 4px;
		background: var(--panel);
		color: var(--text);
		font: inherit;
	}

	@media (max-width: 1080px) {
		.ways {
			grid-template-columns: minmax(0, 1fr);
		}
	}

	@media (max-width: 700px) {
		.guards {
			display: none;
		}

		.mac {
			grid-template-columns: minmax(0, 1fr);
			gap: 0;
			padding: 0 20px 26px;
		}

		.files {
			grid-template-columns: minmax(0, 1fr);
			gap: 6px;
			margin-top: 22px;
		}

		.files ul {
			display: grid;
			grid-template-columns: repeat(2, minmax(0, 1fr));
			margin-bottom: 14px;
		}

		.files li a {
			min-height: 44px;
		}

		.note {
			margin-top: 14px;
		}

		.after a {
			margin: 0 16px 0 0;
		}
	}
</style>
