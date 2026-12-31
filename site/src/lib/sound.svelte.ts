/** The game's own sounds. They only answer clicks, so the page is silent until someone uses it. */
export const sound = $state({ volume: 1 });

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
	} catch {
		// Storage is blocked. The volume starts at full each time.
	}
	for (const name of ['press', 'click', 'pause', 'resume', 'seed', 'menu-on', 'menu-off', 'page', 'tick']) fetch(`/audio/${name}.m4a`).catch(() => {});
}

export function save() {
	play('volume');
	try {
		localStorage.setItem('volume', String(sound.volume));
	} catch {
		// See warm().
	}
}

const own = (event: Event) => (event.target as Element).closest?.<HTMLElement>('[data-sound], .press, .rows a, nav a');

/** Every button clicks. `data-sound` names a sound for one that has its own in the game. */
export function onpointerdown(event: Event) {
	if (own(event)) play('press', 0.35);
}

export function onclick(event: Event) {
	const button = own(event);
	if (button) play(button.dataset.sound ?? 'click');
}
