<script lang="ts">
	import PlantSprite from './PlantSprite.svelte';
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
			<ul class="files">
				<li>
					<a class="press" href="/get/mac" rel="external"><img src="/img/art/os-mac.avif" width="42" height="42" alt="" />Mac</a>
					<p>Intel and Apple silicon</p>
				</li>
				<li>
					<a class="press" href="/get/windows" rel="external"><img src="/img/art/os-windows.avif" width="42" height="42" alt="" />Windows</a>
					<p><a href="/get/windows-msi" rel="external">.msi</a> <a href="/get/windows-arm" rel="external">ARM</a></p>
				</li>
				<li>
					<a class="press" href="/get/linux" rel="external"><img src="/img/art/os-linux.avif" width="42" height="42" alt="" />Linux</a>
					<p><a href="/get/linux-deb" rel="external">.deb</a> <a href="/get/linux-rpm" rel="external">.rpm</a> <a href="/get/all" rel="external">ARM</a></p>
				</li>
			</ul>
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
		background: var(--panel);
		outline: 3px solid var(--ink);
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
		outline: 3px solid var(--ink);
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
		margin: -8px 0 0;
		padding: 0;
		list-style: none;
	}

	.files .press {
		width: 100%;
		margin: 0;
	}

	.files p {
		display: flex;
		justify-content: center;
		align-items: center;
		gap: 4px 18px;
		min-height: 44px;
		color: var(--dim);
		font-size: 15px;
	}

	.files p a {
		display: inline-flex;
		align-items: center;
		min-height: 44px;
	}

	.note {
		grid-column: 1 / -1;
		margin-top: -22px;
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

		.note {
			margin-top: 14px;
		}

		.after a {
			margin: 0 16px 0 0;
		}
	}
</style>
