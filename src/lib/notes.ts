type Release = { version: string; date?: string; changes: string[] };
type Post = { title: string; date: string; body: string[] };

// Condensed from CHANGELOG.md and DEVLOG.md in the Cherry repository. Newest first.
export const CHANGELOG: Release[] = [
	{
		version: '1.7.2',
		changes: ['Updates also install on newer versions of Fedora.']
	},
	{
		version: '1.7.1',
		changes: ['Cherry Loader updates itself when you open it.']
	},
	{
		version: '1.7.0',
		date: 'December 2026',
		changes: [
			'The Lua tab is now Scripts. Run a file in Executor and change its controls in Extensions.',
			'Troll → Chaos has new Plant mods and Zombie mods cards.',
			'New trolls: Black Hole, Russian Roulette, Mirror Lawn, Endless zombie rain and Turn into sun.',
			'New plant abilities: Hungry Chomper, King Torchwood, Infinite Squash, Reverse shooter and more.',
			'Imp throw has three modes: Normal, Never and Spam.',
			'Replace incoming turns every wave zombie into the type you pick.',
			'Rainbow colors for the accent and each ESP color.',
			'Panic also suspends Always On binds.'
		]
	},
	{
		version: '1.5.0',
		changes: [
			'Seven tabs: Cheats, World, Troll, Visual, Profile, Lua and Settings.',
			'Favorites, Layout, Config, Radar and ESP Preview moved into Tools.',
			'Pick which items the watermark shows.'
		]
	},
	{
		version: '1.4.0',
		changes: [
			'Drag and snap HUD widgets in Edit layout.',
			'Favorites, saved configs, and Toggle, Hold and Always On binds.',
			'ESP preview, radar and the Cherry Console.',
			'Panic and Unload keys, DPI scale and theme presets.',
			'Fixed Fire shots and Icy shots.'
		]
	}
];

export const DEVLOG: Post[] = [
	{
		title: 'From a Lua placeholder to a working HUD',
		date: 'December 2026',
		body: [
			'In 1.5, clicking Lua showed “Coming soon.” In 1.7 you can open Wave Journal halfway through a battle and watch it count how long you have been tracking the run.',
			'It counts game time. Play one second, pause for three, then play one second at double speed: the journal shows three seconds, while five passed on the wall clock.',
			'Dynamic Health Bars redraws 20 times a second. Reading every zombie on each frame could go over the 4 ms drawing budget.',
			'Battle Replay Viewer records up to 2,000 events so you can step through a battle again. It never changes the live lawn.'
		]
	}
];
