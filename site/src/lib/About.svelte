<script lang="ts">
	import { onDestroy } from 'svelte';
	import PlantSprite from './PlantSprite.svelte';
	import Smasher from './Smasher.svelte';

	const LINKS = [
		{ name: 'GitHub', coin: 'github', href: 'https://github.com/marcusccp' },
		{ name: 'Facebook', coin: 'facebook', href: 'https://www.facebook.com/nam.nguyen2208/' },
		{ name: 'Discord', coin: 'discord', href: 'https://discord.com/users/681045960977285150' }
	];

	let hits = $state(0);
	let crooked = $state(false);
	let timer: ReturnType<typeof setTimeout> | undefined;

	/** The end he hits drops. A moment later the sign swings back. */
	function hit() {
		hits++;
		crooked = true;
		clearTimeout(timer);
		timer = setTimeout(() => (crooked = false), 1900);
	}

	onDestroy(() => clearTimeout(timer));
</script>

<section id="about" aria-labelledby="about-heading">
	<h2 id="about-heading">About me</h2>

	<div class="row">
		<div class={['sign', { crooked }]}>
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
		<div class="smasher"><Smasher onhit={hit} /></div>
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

	/* The sign is in the middle of the page. He stands next to it and does not push it aside. */
	.row {
		position: relative;
		width: min(800px, 100%);
		margin: 0 auto;
	}

	.sign {
		transform-origin: 0 0;
		transition: rotate 600ms ease-in-out;
	}

	.sign.crooked {
		rotate: 2.2deg;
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
		position: absolute;
		bottom: 6px;
		left: calc(100% + 18px);
		z-index: 2;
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
		font: 700 29px/1.4 var(--display);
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
	@media (max-width: 1259px) {
		.row {
			margin-top: 190px;
		}

		.smasher {
			--s: 0.5;
			right: 40px;
			bottom: calc(100% - 9px);
			left: auto;
		}

		p {
			padding-right: 0;
		}
	}

	@media (max-width: 700px) {
		/* The sign is as wide as the screen here, so it can only lean a little. */
		.sign {
			transform-origin: 50% 0;
		}

		.sign.crooked {
			rotate: 0.9deg;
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
