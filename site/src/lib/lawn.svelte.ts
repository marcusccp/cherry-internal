import type { Kind } from './Zombie.svelte';

export type Seed = 'sunflower' | 'peashooter' | 'wallnut' | 'cherry';

type Thing = { id: number; lane: number };

export type Walker = Thing & {
	kind: Kind;
	/** Distance from the house in tiles. The lawn is 9 tiles wide, the street starts after it. */
	x: number;
	/** Lift off the ground in tiles, used while tossed. */
	y: number;
	vy: number;
	speed: number;
	health: number;
	armor: number;
	state: 'walk' | 'dying' | 'dust';
	eating: boolean;
	/** Seconds left before a dead zombie is removed. */
	fade: number;
	frame: number;
};

export type Plant = Thing & { seed: Seed; column: number; health: number; frame: number; busy: boolean; wait: number };
export type Pea = Thing & { x: number };
export type Sun = Thing & { x: number; age: number };
export type Boom = Thing & { x: number; frame: number };

export const COLUMNS = 9;
export const ROWS = 5;
export const MAX_HEALTH = 200;
export const MAX_ARMOR = 200;

/** Costs match PvZ2. Recharge is shorter than in the game, so nobody waits around on a web page. */
export const SEEDS: Record<Seed, { name: string; cost: number; recharge: number; health: number }> = {
	sunflower: { name: 'Sunflower', cost: 50, recharge: 3, health: 300 },
	peashooter: { name: 'Peashooter', cost: 100, recharge: 3, health: 300 },
	wallnut: { name: 'Wall-nut', cost: 50, recharge: 8, health: 2400 },
	cherry: { name: 'Cherry Bomb', cost: 150, recharge: 12, health: 9999 }
};

const HAT: Record<Kind, number> = { basic: 0, cone: 100, bucket: 200 };
const KINDS: Kind[] = ['basic', 'cone', 'basic', 'bucket'];
const STREET = 11.4;
const FADE = 1.1;
const LIMIT = 14;
const SUN_CAP = 9900;
/** Longest step the rules can take. A pea must not jump over a zombie at high speed or on a slow screen. */
const TICK = 1 / 30;

let nextId = 0;

export class Lawn {
	zombies = $state<Walker[]>([]);
	plants = $state<Plant[]>([]);
	peas = $state<Pea[]>([]);
	suns = $state<Sun[]>([]);
	booms = $state<Boom[]>([]);
	sun = $state(150);
	kills = $state(0);
	recharge = $state<Record<Seed, number>>({ sunflower: 0, peashooter: 0, wallnut: 0, cherry: 0 });
	mods = $state({ sun: false, cooldown: false, collect: false, esp: true, freeze: false, moonwalk: false });
	/** Called when something happens that the player should read. */
	onnews: (text: string) => void = () => {};
	onboom: () => void = () => {};
	/** On wide screens the headline and the menu cover the upper lanes, so the fight stays in the lower two. */
	lanes = $state([3, 4]);
	#nextWalker = 5;

	constructor() {
		this.open();
	}

	open() {
		this.plants = [this.#plant('peashooter', 3, 1), this.#plant('sunflower', 4, 0), this.#plant('peashooter', 4, 1)];
		this.zombies = [this.#walker(3, 6.4, 'bucket'), this.#walker(4, 8.2, 'cone'), this.#walker(4, 5.1, 'basic')];
	}

	#walker(lane: number, x: number, kind: Kind = KINDS[nextId % KINDS.length]): Walker {
		return {
			id: nextId++,
			kind,
			lane,
			x,
			y: 0,
			vy: 0,
			speed: 0.19 + (nextId % 5) * 0.012,
			health: MAX_HEALTH,
			armor: HAT[kind],
			state: 'walk',
			eating: false,
			fade: FADE,
			frame: (nextId * 7) % 30
		};
	}

	#plant(seed: Seed, lane: number, column: number): Plant {
		return { id: nextId++, seed, lane, column, health: SEEDS[seed].health, frame: 0, busy: seed === 'cherry', wait: seed === 'sunflower' ? 4 : 0.6 };
	}

	get wallet() {
		return this.mods.sun ? SUN_CAP : this.sun;
	}

	affordable = (seed: Seed) => this.wallet >= SEEDS[seed].cost;
	ready = (seed: Seed) => this.mods.cooldown || this.recharge[seed] <= 0;
	free = (lane: number, column: number) => !this.plants.some((p) => p.lane === lane && p.column === column);

	plant(seed: Seed, lane: number, column: number) {
		if (!this.affordable(seed) || !this.ready(seed) || !this.free(lane, column)) return false;
		if (!this.mods.sun) this.sun -= SEEDS[seed].cost;
		this.recharge[seed] = SEEDS[seed].recharge;
		this.plants.push(this.#plant(seed, lane, column));
		return true;
	}

	collect(sun: Sun) {
		if (!this.suns.includes(sun)) return;
		this.suns.splice(this.suns.indexOf(sun), 1);
		this.sun = Math.min(SUN_CAP, this.sun + 50);
	}

	horde() {
		const room = Math.max(0, Math.min(6, LIMIT - this.zombies.length));
		for (let i = 0; i < room; i++) this.zombies.push(this.#walker(this.lanes[i % this.lanes.length], COLUMNS + Math.random() * 2.2));
		return room;
	}

	#kill(zombie: Walker, state: 'dying' | 'dust' = 'dying') {
		if (zombie.state !== 'walk') return false;
		Object.assign(zombie, { state, health: 0, fade: FADE, eating: false, frame: state === 'dying' ? 0 : zombie.frame });
		this.kills++;
		return true;
	}

	/** The hat takes the damage first and falls off when it is gone. */
	hit(zombie: Walker, damage: number) {
		if (zombie.state !== 'walk') return;
		const blocked = Math.min(zombie.armor, damage);
		zombie.armor -= blocked;
		if (zombie.armor === 0) zombie.kind = 'basic';
		zombie.health = Math.max(0, zombie.health - (damage - blocked));
		if (zombie.health === 0) this.#kill(zombie);
	}

	killAll = () => this.zombies.filter((z) => this.#kill(z)).length;

	snap() {
		const alive = this.zombies.filter((z) => z.state === 'walk').sort(() => Math.random() - 0.5);
		return alive.slice(0, Math.ceil(alive.length / 2)).filter((z) => this.#kill(z, 'dust')).length;
	}

	toss() {
		const alive = this.zombies.filter((z) => z.state === 'walk' && z.y === 0);
		for (const zombie of alive) zombie.vy = 4.2 + Math.random();
		return alive.length;
	}

	/** Moves the lawn by `dt` game seconds. `calm` is for reduced motion: same rules, but nothing flies, sways or walks in. */
	step(dt: number, calm: boolean) {
		for (let left = dt; left > 0; left -= TICK) this.#tick(Math.min(left, TICK), calm);
	}

	#tick(dt: number, calm: boolean) {
		this.#stepZombies(dt);
		this.#stepPlants(dt, calm);
		this.#stepPeas(dt, calm);
		if (!calm) {
			this.#nextWalker -= dt;
			if (this.#nextWalker <= 0) {
				this.#nextWalker = 7 + Math.random() * 4;
				if (this.zombies.length < 5) this.zombies.push(this.#walker(this.lanes[Math.floor(Math.random() * this.lanes.length)], STREET));
			}
		}
		for (const seed of Object.keys(this.recharge) as Seed[]) if (this.recharge[seed] > 0) this.recharge[seed] -= dt;
		for (const sun of [...this.suns]) {
			sun.age += dt;
			if (this.mods.collect && sun.age > 0.7) this.collect(sun);
			else if (sun.age > 12) this.suns.splice(this.suns.indexOf(sun), 1);
		}
		for (const boom of this.booms) boom.frame += dt * 18;
		if (this.booms.some((b) => b.frame >= 15)) this.booms = this.booms.filter((b) => b.frame < 15);
	}

	#stepZombies(dt: number) {
		for (const z of this.zombies) {
			if (z.state !== 'walk') {
				z.fade -= dt;
				if (z.state === 'dying') z.frame += dt * 13;
			} else if (z.y > 0 || z.vy !== 0) {
				z.vy -= 9 * dt;
				z.y = Math.max(0, z.y + z.vy * dt);
				z.x = Math.min(STREET, z.x + 2.2 * dt);
				if (z.y === 0) z.vy = 0;
			} else if (!this.mods.freeze) {
				const meal = this.plants.find((p) => p.lane === z.lane && p.seed !== 'cherry' && z.x > p.column && z.x - p.column < 0.95);
				z.eating = !!meal;
				z.frame += dt * (meal ? 9 : 11);
				if (meal) {
					meal.health -= 100 * dt;
					continue;
				}
				z.x -= z.speed * dt;
				if (z.x < -1.3) {
					z.x = STREET;
					this.onnews('The zombies ate your brains!');
				}
			}
		}
		if (this.zombies.some((z) => z.fade <= 0)) this.zombies = this.zombies.filter((z) => z.fade > 0);
		if (this.plants.some((p) => p.health <= 0)) this.plants = this.plants.filter((p) => p.health > 0);
	}

	#stepPlants(dt: number, calm: boolean) {
		for (const p of [...this.plants]) {
			if (p.busy) p.frame += calm ? 12 : dt * 16;
			else if (!calm) p.frame += dt * 10;
			p.wait -= dt;
			if (p.seed === 'cherry') {
				if (p.frame >= 12) this.#explode(p);
			} else if (p.busy) {
				// Pea leaves and sun drops halfway through the move, then the plant goes back to idling.
				if (p.frame >= 6 && p.wait <= 0) {
					if (p.seed === 'peashooter') this.peas.push({ id: nextId++, lane: p.lane, x: p.column + 0.95 });
					else this.suns.push({ id: nextId++, lane: p.lane, x: p.column + 0.5, age: 0 });
					p.wait = p.seed === 'peashooter' ? 1 : 8;
				}
				if (p.frame >= 12) Object.assign(p, { busy: false, frame: 0 });
			} else if (p.wait <= 0 && p.seed !== 'wallnut') {
				const target = p.seed === 'sunflower' || this.zombies.some((z) => z.state === 'walk' && z.lane === p.lane && z.x > p.column && z.x < COLUMNS + 0.4);
				if (target) Object.assign(p, { busy: true, frame: 0 });
			}
		}
	}

	#stepPeas(dt: number, calm: boolean) {
		const spent = new Set<Pea>();
		for (const pea of this.peas) {
			pea.x += 4.4 * dt;
			const ahead = this.zombies.filter((z) => z.lane === pea.lane && z.state === 'walk' && z.y < 0.5 && z.x + 0.52 > pea.x).sort((a, b) => a.x - b.x);
			const target = ahead.find((z) => calm || z.x + 0.08 < pea.x);
			if (target) this.hit(target, 20);
			if (target || calm || pea.x > STREET + 0.6) spent.add(pea);
		}
		if (spent.size) this.peas = this.peas.filter((pea) => !spent.has(pea));
	}

	#explode(bomb: Plant) {
		this.plants.splice(this.plants.indexOf(bomb), 1);
		this.onboom();
		this.booms.push({ id: nextId++, lane: bomb.lane, x: bomb.column + 0.5, frame: 0 });
		for (const z of this.zombies) if (Math.abs(z.x - bomb.column) < 1.9 && Math.abs(z.lane - bomb.lane) < 2) this.#kill(z, 'dust');
	}
}
