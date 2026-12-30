// Plays the lawn without a browser. Run with: node scripts/check-lawn.mjs
import assert from 'node:assert/strict';

globalThis.$state = (value) => value;
const { Lawn } = await import('../src/lib/lawn.svelte.ts');

const play = (lawn, seconds, fps, speed = 1, calm = false) => {
	for (let i = 0; i < seconds * fps; i++) lawn.step(speed / fps, calm);
};

// Peas hit at every speed and frame rate, including a slow screen at 5x.
for (const [fps, speed] of [[60, 1], [60, 5], [30, 5], [20, 5], [10, 5]]) {
	const lawn = new Lawn();
	lawn.mods.freeze = true;
	const first = [...lawn.zombies];
	play(lawn, 60 / speed, fps, speed);
	assert(first.every((z) => z.state !== 'walk'), `frozen zombies survive at ${fps} fps and ${speed}x`);
}

// Reduced motion keeps the rules: bombs go off, sun drops, peas do damage.
const calm = new Lawn();
calm.sun = 150;
assert(calm.plant('cherry', 4, 6));
play(calm, 1, 60, 1, true);
assert(!calm.plants.some((p) => p.seed === 'cherry') && calm.kills > 0, 'cherry bomb stays put');
play(calm, 8, 60, 1, true);
assert(calm.suns.length > 0, 'no sun');

// Costs, recharge and occupied tiles.
const shop = new Lawn();
assert(!shop.plant('cherry', 3, 1), 'planted on a taken tile');
assert(shop.plant('wallnut', 3, 4) && shop.sun === 100);
assert(!shop.plant('wallnut', 3, 5), 'recharge ignored');
shop.mods.cooldown = shop.mods.sun = true;
assert(shop.plant('wallnut', 3, 5) && shop.sun === 100, 'unlimited sun still charged');

// Ten minutes at 5x with constant hordes stays bounded.
const long = new Lawn();
long.mods.sun = long.mods.cooldown = true;
for (let s = 0; s < 600; s++) {
	play(long, 1, 30, 5);
	long.horde();
	for (const lane of long.lanes) long.plant('peashooter', lane, s % 9);
	if (s % 7 === 0) long.toss();
	assert(long.zombies.length <= 40 && long.plants.length <= 18 && long.peas.length <= 40 && long.suns.length <= 40, `piles up after ${s} s`);
}
assert(long.sun >= 0 && long.sun <= 9900);
console.log('The lawn plays by the rules.', long.kills, 'kills in the long run.');
