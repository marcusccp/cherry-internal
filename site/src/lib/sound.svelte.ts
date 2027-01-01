/** The game's own sounds. They only answer clicks, and the music is off until someone turns it up, so the page starts silent. */
export const sound = $state({ volume: 1, music: 0 });

let song: HTMLAudioElement | undefined;

/** Every lawn has its own song, like the worlds in the game. Call it after the lawn or the slider changed. */
export function music() {
	const src = `/audio/music-${document.documentElement.dataset.world ?? 'night'}.m4a`;
	if (song && !song.src.endsWith(src)) {
		song.pause();
		song = undefined;
	}
	if (!sound.music) return song?.pause();
	if (!song) {
		song = new Audio(src);
		song.loop = true;
	}
	song.volume = sound.music * 0.6;
	if (song.paused && !document.hidden) song.play().catch(() => {});
}

/** Sounds with more than one take, so repeats do not sound like a machine. */
const TAKES: Record<string, number> = { sun: 4, plant: 2, cone: 2, bucket: 2, fall: 4, groan: 4 };

const file = (name: string) => `/audio/${name}${TAKES[name] ? `-${Math.floor(Math.random() * TAKES[name])}` : ''}.m4a`;

export function play(name: string, level = 0.5) {
	if (!sound.volume) return;
	const audio = new Audio(file(name));
	audio.volume = level * sound.volume;
	audio.play().catch(() => {});
	return audio;
}

/** Buttons have to answer at once, so their small files are fetched ahead of the first click. */
export function warm() {
	try {
		sound.volume = Number(localStorage.getItem('volume') ?? 1);
		sound.music = Number(localStorage.getItem('music') ?? 0);
	} catch {
		// Storage is blocked. Both sliders start the same way each time.
	}
	document.addEventListener('visibilitychange', () => (document.hidden ? song?.pause() : music()));
	for (const name of ['press', 'click', 'pause', 'seed', 'menu-on', 'menu-off', 'page', 'tick']) fetch(`/audio/${name}.m4a`).catch(() => {});
}

export function save() {
	play('volume');
	try {
		localStorage.setItem('volume', String(sound.volume));
		localStorage.setItem('music', String(sound.music));
	} catch {
		// See warm().
	}
}

const own = (event: Event) => (event.target as Element).closest?.<HTMLElement>('[data-sound], .press, .rows a, nav a');

/** Every button clicks. `data-sound` names a sound for one that has its own in the game. */
export function onpointerdown(event: Event) {
	// Browsers keep a saved song quiet until the first touch.
	if (sound.music && song?.paused !== false) music();
	if (own(event)) play('press', 0.35);
}

export function onclick(event: Event) {
	const button = own(event);
	if (button) play(button.dataset.sound ?? 'click');
}
