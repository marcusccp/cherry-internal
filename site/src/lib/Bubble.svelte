<script lang="ts">
	/** `side` is where the bubble sits, seen from the one who talks. */
	let { text, side = 'right' }: { text: string; side?: 'left' | 'right' } = $props();
</script>

<p class={side}>{text}</p>

<style>
	/* The game's own dialogue balloon: white, dark outline, a tail toward the speaker. */
	p {
		position: relative;
		width: max-content;
		max-width: 270px;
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

	@keyframes say {
		from {
			opacity: 0;
		}
	}
</style>
