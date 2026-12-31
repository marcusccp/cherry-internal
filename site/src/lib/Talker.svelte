<script lang="ts" module>
	/** Only one of them talks at a time. */
	const floor = $state<{ speaker: string | null }>({ speaker: null });
	let voice: HTMLAudioElement | undefined;
</script>

<script lang="ts">
	import { onDestroy } from 'svelte';
	import Bubble from './Bubble.svelte';
	import { play } from './sound.svelte';

	/** `voice` is the name of the sound files. There is one per line. */
	type Props = { name: string; voice: string; src: string; width: number; height: number; side?: 'left' | 'right'; lines: string[]; idle: 'sway' | 'loom' | 'rumble' | 'stomp' };

	let { name, voice: files, src, width, height, side = 'right', lines, idle }: Props = $props();

	let said = $state(0);
	const open = $derived(floor.speaker === name);
	let timer: ReturnType<typeof setTimeout> | undefined;

	function hush() {
		clearTimeout(timer);
		if (open) floor.speaker = null;
	}

	/** Each click is the next line. The bubble leaves once there was time to read it. */
	function talk() {
		if (open) said++;
		clearTimeout(timer);
		floor.speaker = name;
		voice?.pause();
		voice = play(`${files}-${said % lines.length}`, 0.8);
		timer = setTimeout(() => {
			hush();
			said++;
		}, 2200 + lines[said % lines.length].length * 55);
	}

	onDestroy(hush);
</script>

<div class="talker">
	<button type="button" aria-label="Talk to {name}" onclick={talk} onkeydown={(event) => event.key === 'Escape' && hush()}>
		<img class={[idle, { talking: open }]} {src} {width} {height} alt="" loading="lazy" draggable="false" />
	</button>
	<div class={['say', side]} role="status">
		{#if open}{#key said}<Bubble text={lines[said % lines.length]} {side} who={files} />{/key}{/if}
	</div>
</div>

<style>
	/* Set --h to size it. */
	.talker {
		position: relative;
		width: max-content;
	}

	button {
		display: block;
		padding: 0;
		border: 0;
		background: none;
		cursor: pointer;
		pointer-events: auto;
	}

	img {
		width: auto;
		max-width: none;
		height: var(--h);
		transform-origin: 50% 100%;
	}

	/* Nobody stands still. Everything pivots at the feet, so they never slide. */
	.sway {
		animation: sway 2.6s ease-in-out infinite alternate;
	}

	.loom {
		animation: loom 3.4s ease-in-out infinite alternate;
	}

	.rumble {
		animation: rumble 0.22s linear infinite;
	}

	.stomp {
		animation: stomp 1.1s ease-in-out infinite;
	}

	.talking:is(.sway, .loom) {
		animation-duration: 0.42s;
	}

	@keyframes sway {
		from {
			transform: rotate(-2.2deg) scaleY(0.99);
		}

		to {
			transform: rotate(2.2deg) scaleY(1.012);
		}
	}

	@keyframes loom {
		from {
			transform: translateX(10px) rotate(1.6deg);
		}

		to {
			transform: translateX(-10px) rotate(-1.6deg);
		}
	}

	@keyframes rumble {
		50% {
			transform: translateY(-2px) rotate(0.35deg);
		}
	}

	@keyframes stomp {
		0%,
		50%,
		100% {
			transform: rotate(0deg);
		}

		25% {
			transform: translateY(-9px) rotate(-3.5deg);
		}

		75% {
			transform: translateY(-9px) rotate(3deg);
		}
	}

	.say {
		position: absolute;
		bottom: calc(100% - var(--h) * 0.34);
		z-index: 2;
	}

	.say.right {
		left: calc(100% - 4px);
	}

	.say.left {
		right: calc(100% - 4px);
	}
</style>
