<script lang="ts">
	/** The button takes the file most people need. Every /get address is in static/_redirects. */
	const SYSTEMS = [
		{ id: 'mac', name: 'Mac', files: [['universal', 'Universal'], ['arm64', 'Apple silicon'], ['x64', 'Intel']] },
		{
			id: 'windows',
			name: 'Windows',
			files: [['x64-user', 'x64, just for you'], ['arm64-user', 'ARM64, just for you'], ['x64-system', 'x64, all users'], ['arm64-system', 'ARM64, all users']]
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
	<img class="topper" src="/img/game/ui/topper.webp" width="670" height="193" alt="" loading="lazy" />

	<div class="board loader">
		<img src="/img/guide-loader.webp" alt="Cherry Loader with the game tile selected and the Inject button ready" width="948" height="684" loading="lazy" />
		<div class="about">
			<h3>Cherry Loader</h3>
			<p class="paper">Open the game, click its tile in Cherry Loader, then click Inject. The game reopens with Cherry loaded. New versions install themselves.</p>
			<p class="paper">
				Apple and Microsoft have not certified the app, so the first launch is blocked. On a Mac, open System Settings, Privacy &amp; Security, then click
				Open Anyway. On Windows, click More info, then Run anyway.
			</p>
		</div>
		<div class="files">
			{#each SYSTEMS as system (system.id)}
				<div>
					<a class="press" href="/get/{system.id}" rel="external"><img src="/img/art/os-{system.id}.{system.id === 'linux' ? 'avif' : 'svg'}" width="36" height="36" alt="" />{system.name}</a>
					<ul class={['rows', system.id]}>
						{#each system.files as [file, label] (file)}<li><a href="/get/{system.id}-{file}" rel="external">{label}</a></li>{/each}
					</ul>
				</div>
			{/each}
		</div>
	</div>

	<div class="other">
		<div>
			<div class="board">
				<h3>In a browser</h3>
				<p class="paper">Install the userscript in Tampermonkey or Violentmonkey, then play at play.pvzge.com.</p>
			</div>
			<div class="edge"><a class="press dark" href="/downloads/Cherry-1.7.user.js">Install the userscript</a></div>
		</div>
		<div>
			<div class="board">
				<h3>With GP-Next</h3>
				<p class="paper">Add the ZIP file as a mod.</p>
			</div>
			<div class="edge"><a class="press dark" href="/downloads/Cherry-1.7-gpnext.zip" download>Download the mod</a></div>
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

	h2 {
		text-align: center;
	}

	.topper {
		margin-top: 14px;
	}

	.loader {
		display: grid;
		grid-template-columns: 300px minmax(0, 1fr);
		gap: 26px 32px;
		align-items: center;
		padding: 74px 48px 50px;
	}

	.loader > img {
		border-radius: 8px;
		box-shadow:
			0 7px 0 #0b0b0c,
			0 18px 22px rgb(47 26 11 / 0.6);
	}

	h3 {
		margin: 0;
		color: #fff;
		font: 700 28px/1.1 var(--display);
		paint-order: stroke fill;
		-webkit-text-stroke: 5px var(--ink);
	}

	.about .paper {
		margin-top: 12px;
	}

	.about .paper + .paper {
		font-size: 15px;
	}

	.files {
		display: grid;
		grid-column: 1 / -1;
		grid-template-columns: 0.62fr 1fr 1fr;
		gap: 18px;
		align-items: start;
	}

	.files .press {
		width: 100%;
	}

	.files .rows {
		margin-top: 6px;
	}

	.rows:is(.windows, .linux) {
		grid-template-columns: 1fr 1fr;
	}

	.other {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 24px;
		margin-top: 28px;
		text-align: center;
	}

	.other > div {
		display: flex;
		flex-direction: column;
	}

	.other .board {
		flex: 1;
		padding: 42px 46px 58px;
	}

	.other .paper {
		margin-top: 14px;
	}

	.after {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: center;
		gap: 4px 8px;
		margin-top: 32px;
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

	@media (max-width: 900px) {
		.loader {
			padding: 62px 32px 40px;
		}

		.files {
			grid-template-columns: minmax(0, 1fr);
		}

		.rows.mac {
			grid-template-columns: repeat(3, 1fr);
		}
	}

	@media (max-width: 700px) {
		.loader,
		.other .board {
			margin-inline: -10px;
		}

		.loader,
		.other {
			grid-template-columns: minmax(0, 1fr);
		}

		.loader {
			padding: 50px 26px 34px;
		}

		.other .board {
			padding: 36px 30px 56px;
		}

		.rows a {
			padding-inline: 10px;
			font-size: 17px;
		}

		.after {
			justify-content: flex-start;
		}

		.after a {
			margin: 0 16px 0 0;
		}
	}
</style>
