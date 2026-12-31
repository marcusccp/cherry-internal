<script lang="ts">
	/** `side` is where the bubble sits, seen from the one who talks. In the game Dave, Penny and Dr. Zomboss each have their own lettering. */
	let { text, side = 'right', who = '' }: { text: string; side?: 'left' | 'right' | 'top'; who?: string } = $props();
</script>

<p class={[side, who]}>{text}</p>

<style>
	@font-face {
		font-family: 'Dave';
		src: url('/fonts/bubble-dave.woff2') format('woff2');
		font-display: swap;
	}

	@font-face {
		font-family: 'Penny';
		src: url('/fonts/bubble-penny.woff2') format('woff2');
		font-display: swap;
	}

	@font-face {
		font-family: 'Zomboss';
		src: url('/fonts/bubble-zomboss.woff2') format('woff2');
		font-display: swap;
	}

	/* The game's own dialogue balloon: white, dark outline, a tail toward the speaker. */
	p {
		position: relative;
		width: max-content;
		max-width: min(270px, 100vw - 172px);
		padding: 14px 18px 16px;
		border: 3px solid #17210a;
		border-radius: 18px;
		background: #fff;
		color: #17210a;
		font: 600 16px/1.4 var(--ui);
		text-align: left;
		text-wrap: pretty;
		animation: say 120ms ease-out;
	}

	.dave {
		font: 400 20px/1.35 'Dave', var(--ui);
	}

	.penny {
		font: 400 17px/1.4 'Penny', var(--ui);
	}

	.zomboss {
		font: 400 22px/1.3 'Zomboss', var(--ui);
	}

	p::after {
		position: absolute;
		bottom: 18px;
		width: 18px;
		height: 18px;
		border: solid #17210a;
		border-width: 0 0 3px 3px;
		background: #fff;
		content: '';
	}

	.right::after {
		left: -11px;
		transform: skewY(-30deg);
	}

	.left::after {
		right: -11px;
		transform: scaleX(-1) skewY(-30deg);
	}

	.top::after {
		bottom: -11px;
		left: calc(50% - 9px);
		transform: skewX(-30deg);
		border-width: 0 3px 3px 0;
	}

	@media (max-width: 520px) {
		p.top {
			max-width: min(260px, 100vw - 32px);
		}
	}

	@keyframes say {
		from {
			opacity: 0;
		}
	}
</style>
