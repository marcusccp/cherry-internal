<script lang="ts">
	import PlantSprite from './PlantSprite.svelte';

	const LINKS = [
		{ name: 'GitHub', coin: 'github', href: 'https://github.com/marcusccp' },
		{ name: 'Facebook', coin: 'facebook', href: 'https://www.facebook.com/nam.nguyen2208/' },
		{ name: 'Discord', coin: 'discord', href: 'https://discord.com/users/681045960977285150' }
	];
</script>

<section id="about" aria-labelledby="about-heading">
	<h2 id="about-heading">About me</h2>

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
			<a class="coin" data-sound="click" {href} aria-label={name} title={name} style:--up="url(/img/game/ui/coin-{coin}.webp)" style:--down="url(/img/game/ui/coin-{coin}-on.webp)"></a>
		{/each}
	</div>
</section>

<style>
	section {
		width: min(860px, var(--page));
		margin: var(--gap) auto 0;
	}

	h2 {
		margin-bottom: 26px;
		text-align: center;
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
		padding-top: 8px;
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

	@media (max-width: 700px) {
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
