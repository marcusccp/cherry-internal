<script lang="ts">
	import PlantSprite from './PlantSprite.svelte';
	import Smasher from './Smasher.svelte';

	const LINKS = [
		{ name: 'GitHub', coin: 'github', href: 'https://github.com/marcusccp' },
		{ name: 'Facebook', coin: 'facebook', href: 'https://www.facebook.com/nam.nguyen2208/' },
		{ name: 'Discord', coin: 'discord', href: 'https://discord.com/users/681045960977285150' }
	];

	/** Each hit leaves the sign hanging another way. */
	const TILT = [0, 2.2, -1.5];
	let hits = $state(0);
</script>

<section id="about" aria-labelledby="about-heading">
	<h2 id="about-heading">About me</h2>

	<div class="row">
		<div class="sign" style:--tilt="{TILT[hits % TILT.length]}deg">
			{#key hits}
				<div class={{ struck: hits > 0 }}>
					<!-- The window the game shows for a prize: a name on orange, the thing itself behind glass, a few words. -->
					<div class="board">
						<div class="card">
							<h3>Marcus Nguyen</h3>
							<div class="body">
								<div class="glass" aria-hidden="true"><div><PlantSprite seed="cherry" /></div></div>
								<p>
									Hi, I'm Marcus. I made Cherry, the mod menu on this page, and Cherry Loader, the app that puts it into the game. I also made
									<a href="https://github.com/marcusccp/lupo">lupo</a>, a video and audio downloader written in Rust.
								</p>
							</div>
						</div>
					</div>
					<div class="edge">
						{#each LINKS as { name, coin, href } (name)}
							<a class="coin" data-sound="coin" {href} aria-label={name} title={name} style:--up="url(/img/game/ui/coin-{coin}.webp)" style:--down="url(/img/game/ui/coin-{coin}-on.webp)"></a>
						{/each}
					</div>
				</div>
			{/key}
		</div>
		<div class="smasher"><Smasher onhit={() => hits++} /></div>
	</div>
</section>

<style>
	section {
		width: var(--page);
		margin: var(--gap) auto 0;
	}

	h2 {
		margin-bottom: 26px;
		text-align: center;
	}

	.row {
		display: flex;
		align-items: flex-end;
		justify-content: center;
	}

	.sign {
		width: min(800px, 100%);
		rotate: var(--tilt);
		transform-origin: 0 0;
		transition: rotate 140ms ease-in;
	}

	/* He hits the right end, so that end drops and rattles. */
	.struck {
		transform-origin: 0 0;
		animation: struck 420ms ease-out;
	}

	@keyframes struck {
		0% {
			transform: rotate(3deg);
		}

		30% {
			transform: rotate(-1.4deg);
		}

		60% {
			transform: rotate(0.7deg);
		}
	}

	.smasher {
		--s: 0.8;
		z-index: 2;
		margin: 0 0 6px 18px;
	}

	.board {
		padding: 34px 36px 62px;
	}

	.body {
		display: grid;
		grid-template-columns: 220px minmax(0, 1fr);
		gap: 26px;
		padding: 18px 26px 22px 18px;
	}

	.glass {
		position: relative;
		height: 264px;
		border: 4px solid #5a2c05;
		border-radius: 6px;
		background: url(/img/game/ui/tiles.webp) 50% / 460px auto;
	}

	.glass::after {
		position: absolute;
		inset: 0;
		background: url(/img/game/ui/glass.webp) 0 0 / 100% 100%;
		content: '';
	}

	.glass div {
		--h: 150px;
		position: absolute;
		top: 74%;
		left: 50%;
	}

	p {
		padding: 8px 20px 0 0;
		color: #453b05;
		font: 700 25px/1.42 var(--display);
		letter-spacing: 0.01em;
	}

	p a {
		color: #a3360c;
	}

	p a:hover {
		color: #d6480f;
	}

	.edge {
		margin-top: -50px;
	}

	.coin {
		width: min(92px, 26vw);
		aspect-ratio: 1;
		/* The second picture is loaded but not shown, so the change is instant. */
		background: var(--up) 50% / contain no-repeat, var(--down) 0 0 / 0 0 no-repeat;
	}

	.coin:is(:hover, :active) {
		background: var(--down) 50% / contain no-repeat;
	}

	/* No room beside the sign, so he stands on top of it. */
	@media (max-width: 1179px) {
		.row {
			position: relative;
			margin-top: 190px;
		}

		.smasher {
			--s: 0.5;
			position: absolute;
			right: max(24px, 50% - 340px);
			bottom: calc(100% - 9px);
			margin: 0;
		}

		p {
			padding-right: 0;
		}
	}

	@media (max-width: 700px) {
		/* The sign is as wide as the screen here, so it can only lean a little. */
		.sign {
			rotate: calc(var(--tilt) * 0.4);
			transform-origin: 50% 0;
		}

		.struck {
			animation: none;
		}

		.board {
			margin-inline: -10px;
			padding: 26px 24px 58px;
		}

		.body {
			grid-template-columns: minmax(0, 1fr);
			gap: 12px;
			padding: 12px 14px 18px;
		}

		.glass {
			height: 190px;
		}

		.glass div {
			--h: 116px;
		}

		p {
			font-size: 21px;
		}
	}
</style>
