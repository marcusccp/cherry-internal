<script lang="ts" module>
	/** Only one of them talks at a time. */
	const floor = $state<{ speaker: string | null }>({ speaker: null });
	let voice: HTMLAudioElement | undefined;
</script>

<script lang="ts">
	import { onDestroy } from 'svelte';
	import Actor, { type Sheet } from './Actor.svelte';
	import Bubble from './Bubble.svelte';
	import { play } from './sound.svelte';

	/** `voice` is the name of the sound files. There is one per line. `noise` plays under it. */
	type Props = { name: string; voice: string; noise?: string; art: Sheet | { src: string; width: number; height: number }; side?: 'left' | 'right' | 'top'; lines: string[] };

	let { name, voice: files, noise, art, side = 'right', lines }: Props = $props();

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
		if (noise) play(noise, 0.3);
		timer = setTimeout(() => {
			hush();
			said++;
		}, 2200 + lines[said % lines.length].length * 55);
	}

	onDestroy(hush);
</script>

<div class="talker">
	<button type="button" aria-label="Talk to {name}" onclick={talk} onkeydown={(event) => event.key === 'Escape' && hush()}>
		{#if 'rows' in art}<Actor sheet={art} talking={open} />{:else}<img class={{ talking: open }} {...art} alt="" loading="lazy" draggable="false" />{/if}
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

	/* He leans from the feet, so he never slides. */
	img {
		animation: loom 3.4s ease-in-out infinite alternate;
	}

	img.talking {
		animation-duration: 0.42s;
	}

	@keyframes loom {
		from {
			transform: translateX(10px) rotate(1.6deg);
		}

		to {
			transform: translateX(-10px) rotate(-1.6deg);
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

	.say.top {
		bottom: calc(100% + 14px);
		right: var(--bubble-right, auto);
		left: var(--bubble-left, auto);
	}
</style>
