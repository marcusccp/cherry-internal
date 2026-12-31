<script lang="ts">
	import PlantSprite from './PlantSprite.svelte';
</script>

<section id="about" aria-labelledby="about-heading">
	<h2 id="about-heading">About me</h2>

	<!-- The window the game shows for a prize: a name on orange, the thing itself behind glass, a few words. -->
	<div class="board">
		<div class="prize">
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
	<div class="edge"><a class="press purple" href="https://github.com/marcusccp">See my GitHub</a></div>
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

	.prize {
		border: 2px solid #4b2606;
		border-radius: 13px;
		background: #ede5c4;
		box-shadow: 6px 7px 0 rgb(47 26 11 / 0.75);
		overflow: hidden;
	}

	h3 {
		margin: 0;
		padding: 18px 20px 20px;
		background: linear-gradient(#f68c10, #944c02);
		box-shadow: inset 0 2px 0 #ffb54a;
		color: #fff;
		font: 700 38px/1.1 var(--display);
		text-align: center;
		paint-order: stroke fill;
		-webkit-text-stroke: 6px var(--ink);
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

	@media (max-width: 700px) {
		.board {
			margin-inline: -10px;
			padding: 26px 24px 58px;
		}

		h3 {
			font-size: 29px;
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
