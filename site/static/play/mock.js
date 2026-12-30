// A stand-in for the parts of the game the trainer touches, using the same module ids,
// export names and member names read from the 0.16.1 web build. It is NOT the game.
(() => {
  const calls = [];
  const log = (...a) => calls.push(a.join(':'));
  const classes = {};
  const reg = (name, cls) => { classes[name] = cls; Object.defineProperty(cls, '__cn', { value: name }); return cls; };

  // ---- level + HUD
  class LevelPlay {
    static component = null;
    static get gaming() { return this.component && this.component.node.active && this.component.gaming; }
    static get gameStarted() { return !!this.component && this.component.gameStarted; }
    static get AutoCollectList() { return this.component ? this.component.AutoCollectList : []; }
  }
  class levelController {
    constructor() { this.node = { isValid: true, active: true, activeInHierarchy: true }; this.gameStarted = true; this.currentWave = 1; this.AutoCollectList = []; this.won = 0; this.waves = 0; this.PowerUpsForceShow = false; this.PowerUpsForceHide = false; this.NextWaveCountdown = 25; this.mowerProps = [{ MowerType: 'lawnmower', MowerRows: [true, true, true, true, true] }]; this.waveManagerProps = { WaveCount: 10, FlagWaveInterval: 5 }; }
    get gaming() { return this.gameStarted && !this.won; }
    victory() { this.won += 1; log('victory'); }
    nextWave() { this.waves += 1; this.currentWave += 1; }
    judgeNextWave() { return true; }
    rhythmUpdate(dt) { const list = this.rhythmGameProps && this.rhythmGameProps.Zombies; if (list && list.length) { const e = list.shift(); return zombies.spawnZombieFromLaneByType(+e.Row, e.Type); } }
    async readWave_DropShipZombieSpawner(t) { return cells[2][4].SpawnZombieByZombieType((t && t.DropShipType) || 'pirate'); }
  }
  reg('levelController', levelController);

  class SunCount {
    static component = null;
    static get Value() { return this.component ? this.component.CurrentValue : 0; }
    constructor() { this.CurrentValue = 150; }
    setSunCount(n) { this.CurrentValue = n; }
    SunAdd(n = 0) { this.CurrentValue = Math.min(this.CurrentValue + n, 9900); }
    SunDec(n = 0) { this.CurrentValue -= n; }
  }
  class PlantFoodCount {
    static component = null;
    constructor() { this.plantFoodNum = 1; this.maxCount = 3; }
    setPlantFoodNum(n) { this.plantFoodNum = Math.max(0, Math.min(this.maxCount, n)); }
    plantFoodDec() { this.plantFoodNum -= 1; }
    plantFoodAdd() { this.setPlantFoodNum(this.plantFoodNum + 1); }
  }
  class CoinCount {
    static component = null;
    get value() { return SaveStore.currentPlayer.coin; }
    set value(v) { this._v = v; SaveStore.currentPlayer.coin = v; }  // the real one saves through onValueSet
    addCoinCount(n) { this.value += n; }
    decCoinCount(n) { this.value -= n; }
  }
  class PowerupFingers {
    static component = null;
    constructor() { this.shown = false; this.countDown = 0; this.totalTime = 5; }
    show() { if (LevelPlay.component.PowerUpsForceShow && !LevelPlay.component.PowerUpsForceHide) this.shown = true; }
    hide() { this.shown = false; }
    powerUpStart() { this.totalTime = 4; this.countDown = 4; }
  }
  class SandBoxLevelSettingWindow {
    static get freePlant() { return false; }
    static get noCDPlant() { return false; }
    static get freePF() { return false; }
  }
  class CardUIUpper {
    constructor() { this.CD = 10; this.Cooldown = 10; this.node = { isValid: true, worldPosition: { x: 100, y: 300 } }; }
    coolDown(dt) { if (this.CD > 0) this.CD -= dt; if (this.CD <= 0 || SandBoxLevelSettingWindow.noCDPlant) this.CD = 0; }
  }

  // ---- characters
  const zombiePool = [];
  const plantPool = [];
  const tombs = [];
  const lanes = [];
  class Damage {
    constructor(d = 0, armor = true, knock, body, direction, type = 0) { this._damage = d; this._armorProtection = armor; this._damageType = type; }
    get damage() { return this._damage; }
    get damageType() { return this._damageType; }
    replaceDamage(d) { const n = new Damage(d, this._armorProtection); n._damageType = this._damageType; return n; }
  }
  const armorNames = ['modern_armor1', 'modern_armor2', 'modern_armor4', 'egypt_armor1', 'egypt_armor2'];
  const armorEnum = { amount: armorNames.length };
  const armors = { features: armorNames.map((n, i) => { armorEnum[n] = i; armorEnum[i] = n; return { CODENAME: n, RES: n, PROPS: `RTID(${n}@ArmorProps)` }; }) };
  const NodePools = { destroyPooly(n) { if (n) log('destroyPooly', n.name || 'node'); } };
  class Armor {
    constructor(id = 'modern_armor1') {
      this.ID = typeof id === 'number' ? id : (armorEnum[id] !== undefined ? armorEnum[id] : 0);
      this.props = { Toughness: 370 };
      this.health = 370;
      this.owner = null;
      this.node = { layer: 1, parent: { layer: 1 }, isValid: true };
    }
    get toughness() { return this.props.Toughness; }
    initialize(t, e) { if (t !== undefined) this.ID = t; if (e !== undefined) this.owner = e; this.health = this.toughness; }
    onEnable() { if (!this.node || !this.node.parent) throw new TypeError("Cannot read properties of undefined (reading 'layer')"); this.health = this.toughness; }
    dealDamage(d) { this.health -= d; return this.health; }
  }
  reg('Armor', Armor);
  class Zombie {
    constructor(type, lane, opts = {}) { this.Zombie_Type = type; this.lane = lane; this.isBoss = type.includes('zombossmech'); this.isRealZombie = opts.isRealZombie !== undefined ? opts.isRealZombie : !type.includes('shield'); this.isBrainEater = true; this.isRhythm = false; this.reversed = !!opts.reversed; this.hypnotized = !!opts.hypnotized; this.flying = !!opts.flying; this.chompable = opts.chompable !== false; this.zombieHead = opts.headless ? null : { name: 'head' }; this.objdataOwn = { ChillInsteadOfFreeze: !!opts.chillOnly, CannotBeHypnotizedByProjectiles: !!opts.noHypno }; this.x = 900; this.hits = 0; this.warningCD = 0; this.armors = []; this.armorSocket = opts.noArmorSocket ? null : { name: 'ArmorSocket', layer: 1 }; this.body = { node: { scale: { x: 1, y: 1, z: 1 }, isValid: true, setScale(x, y, z) { this.scale = { x, y, z }; } }, IdleAnm: 'Idle', WalkAnm: 'Walk', EatAnm: 'Eat', DeathAnm: 'Death', playAnimation(n) { this.lastAnim = n; } }; this.characterOnEnable(); if (type.includes('armor')) { const a = new Armor(type.includes('armor2') ? 'modern_armor2' : 'modern_armor1'); a.onEnable(); a.initialize(a.ID, this); this.armors.push(a); } if (opts.reversed) this.reversed = true; }
        get toughness() { return 200; }
        get worldPositionX() { return this.x; }
        set worldPositionX(v) { this.x = v; }
        get worldPositionY() { return Square.getSquareWorldPosition(this.lane, 0).y; }
        // The real game calls this on every spawn, pooled objects included.
        characterOnEnable() { this.health = this.toughness; this.dead = false; this.blew = false; this.fallingInSky = false; this.dirtSpawning = false; this.switching = false; this.isWalking = true; this.displayed = false; this.scale = 1; if (this.body && this.body.node) this.body.node.scale = { x: 1, y: 1, z: 1 }; this.chill = 0; this.freeze = 0; this.butter = this.butterStun = this.chiliStun = 0; this.poison = { DPS: 0, duration: 0 }; this.reversed = false; this.dealDamageScale = []; if (this.specialZombieOnEnable) this.specialZombieOnEnable(); }
        characterOnDisable() { const i = zombiePool.indexOf(this); if (i >= 0) zombiePool.splice(i, 1); }
    specialZombieOnEnable() {}
        defaultShouldSpeedScale() { if (this.dead) return 1; return this.freeze > 0 || this.butter > 0 ? 0 : 1; }
        armorParent(id) { return this.armorSocket; }
        async addArmor(e, i = false) { if (!this.isAlive() && !i) return null; const a = new Armor(e); a.node = { layer: 1, parent: this.armorParent(a.ID), isValid: true }; a.onEnable(); a.initialize(a.ID, this); this.armors.unshift(a); return a; }
        damageToArmors(d, scale = 1) { const a = this.armors[0]; if (!a) return; const n = a.dealDamage(d.damage * scale); if (n <= 0) { this.armors.shift(); NodePools.destroyPooly(a.node); this.dealDamage(d.replaceDamage(-n)); } }
    defaultDealDamage(d = new Damage()) { if (this.dead || !(d.damage > 0)) return this.health; if (this.armors.length && d._armorProtection) { this.damageToArmors(d, 1); return this.health; } this.health -= d.damage; if (this.health <= 0) { this.health = 0; this.playDie(); } return this.health; }
    dealDamage(d) { return this.defaultDealDamage(d); }
    heal(t = this.toughness) { if (!this.dead) this.health = Math.min(this.toughness, this.health + t); }
    healArmors() { this.armors.forEach((a) => { a.health = a.toughness; }); }
    replayAnimation() { this.replayed = (this.replayed || 0) + 1; }
    playWalk() { this.isWalking = true; }
    detectPlant() {}
    specialZombieUpdateBeforePlantDetect() {}
    specialZombieUpdate() {}
    specialZombieUpdateForced() { this.forcedUpdates = (this.forcedUpdates || 0) + 1; }
    specialZombieUpdateIgnoredLogic() { this.ignoredUpdates = (this.ignoredUpdates || 0) + 1; }
    switchingFalse() { this.switching = false; const e = this.defaultShouldSpeedScale(); this.specialZombieUpdateBeforePlantDetect(0.001 * e, 0.001, e); this.detectPlant(0.001 * e); }
    characterLateUpdate() {}
    lateUpdate(dt) { this.characterLateUpdate(dt); }
    playDirtSpawn(t, e = true) { this.dirtSpawned = (this.dirtSpawned || 0) + 1; }
    fadeAway() { this.fading = true; log('fade', this.Zombie_Type); }
    playDie(forced = false, cause = null, special = true, kind, hurt = true, quiet = false, drops = true) { this.dieArgs = [forced, drops]; if (this.dead) return; this.dead = true; log('die', this.Zombie_Type, this.lastDamageType); const i = zombiePool.indexOf(this); if (i >= 0) zombiePool.splice(i, 1); }
    chomp(drops = true) { this.playDie(true, null, false, 0, false, false, drops); }
    isAlive() { return !this.dead; }
    judgeCloseToHouseWarning() { if (!this.hypnotized && this.isBrainEater && this.isRealZombie && this.worldPositionX < 180) { this.warningCD = 0.5; log('houseWarn', this.Zombie_Type); } }
    characterUpdate(dt) {
      if (this.dead) return;
      this.judgeCloseToHouseWarning(dt, true);
      if (this.worldPositionX < FrontYard.zombieWinX && !this.reversed && !this.hypnotized && !this.isRhythm && this.isBrainEater && this.isRealZombie) UIInGame.component.loseDarken(this);
      if (this.worldPositionX <= Math.max(FrontYard.zombieWinX - Square.SquareWidth, -100) && !this.reversed) this.playDie(true, null, false, 0, false, false, false);
      if (!this.dead && this.inLane && !this.dirtSpawning) {
        const e = this.defaultShouldSpeedScale();
        this.specialZombieUpdateBeforePlantDetect(dt * e, dt, e);
        this.detectPlant(dt * e);
        this.specialZombieUpdate(dt * e, dt, e);
      }
      this.specialZombieUpdateIgnoredLogic(dt, dt, 1);
      this.specialZombieUpdateForced(dt, dt, 1);
    }
    walkPixelPerSecond() { return 20; }
    setButter(t) { this.butter = this.butterStun = Math.max(this.butterStun, t); }
    setPoison(dps, duration) { this.poison = { DPS: Math.max(this.poison.DPS, dps), duration: Math.max(this.poison.duration, duration) }; }
    setChiliStun(t) { this.chiliStun = Math.max(this.chiliStun, t); }
    setChill(t) { this.chill = t > this.chill ? t : this.chill; }
    // Same rule as the real Zombie.setFreeze (0.16.1).
    setFreeze(t, e = true) {
      if (this.invincible) return false;
      if (!this.dead) { if (this.objdataOwn.ChillInsteadOfFreeze || (e && this.flying)) this.chill = t > this.chill ? t : this.chill; else this.freeze = t > this.freeze ? t : this.freeze; }
      return true;
    }
    get lIndex() { return this.lane; }
    // the tile under the zombie, like the real Zombie.inLnC (null off the lawn)
    get inLnC() { const c = colOf(this); return c >= 0 && c < 9 ? cells[this.lane][c] : null; }
    get bodyRec() { const x = zombieX(this); const y = 175 + this.lane * 110; return worldRect(x - 20 * this.scale, y - 40 * this.scale, x + 20 * this.scale, y + 40 * this.scale); }
    get bodyRecForShooter() { return this.bodyRec; }
    get bodyRecReal() { return this.bodyRec; }
    get inLane() { return lanes[this.lane]; }
    chilibeanFart(duration) { (this.gas ||= []).push(duration); this.chilibeanFartTween = {}; }
    setStun(t) { this.stunned = t; }
    laneChangable(l) { return this.lane !== l && !this.iceblocked && !this.gummed; }
    changeLaneTo(l) { this.lane = l; log('lane', this.Zombie_Type, l); }
    commonShotPopOnTouch() { return true; }
    get worldPosition() { return { x: zombieX(this), y: 175 + this.lane * 110 }; }
    blowAway() { log('blow', this.Zombie_Type); this.playDie(); }
    tossAway() { log('toss', this.Zombie_Type); this.playDie(); }
    throwAllArmors() { log('strip', this.Zombie_Type); this.armors = []; }
  }
  reg('Zombie', Zombie);
  const gargantuar = {
    async throwOneImpToWP(type, lane, fromWP, toWP) {
      const h = await zombies.getZombieCompByType(type);
      if (!h) return null;
      h.lane = lane ? lane.LaneIndex : 2;
      h.worldPositionX = toWP && typeof toWP.x === 'number' ? toWP.x : 650;
      zombiePool.push(h);
      log('throwOneImp', h.Zombie_Type);
      return h;
    },
  };
  class GargantuarZombie extends Zombie {
    constructor(type = 'egypt_gargantuar', lane = 2, opts = {}) { super(type, lane, opts); this._haveImp = true; this.thrown = 0; this.objdataOwn.ImpType = type === 'pirate_gargantuar' ? 'pirate_imp' : type === 'sky_gargantuar' ? 'sky_imp' : 'tutorial_imp'; }
    get toughness() { return 3600; }
    throwImpNow() { return this._haveImp && this.health < this.toughness / 2; }
    throwImp() { if (!this._haveImp) return; this._haveImp = false; this.thrown += 1; log('throwImp', this.Zombie_Type); gargantuar.throwOneImpToWP(this.objdataOwn.ImpType, this.inLane); }
    specialZombieUpdate() { if (this.throwImpNow()) this.throwImp(); }
  }
  reg('GargantuarZombie', GargantuarZombie);
  class PirateGargantuarZombie extends GargantuarZombie {
    throwImp() { if (!this._haveImp) return; this._haveImp = false; this.thrown += 2; log('throwImp', this.Zombie_Type); gargantuar.throwOneImpToWP(this.objdataOwn.ImpType, this.inLane); }
  }
  reg('PirateGargantuarZombie', PirateGargantuarZombie);
  class IceageGargantuarZombie extends GargantuarZombie {
    throwImpNow() { return this._haveImp && this.health < this.toughness * 0.8; }
  }
  reg('IceageGargantuarZombie', IceageGargantuarZombie);
  class SkyGargantuarZombie extends GargantuarZombie {
    throwImpNow() { return this._haveImp && this.health < this.toughness * 0.75; }
  }
  reg('SkyGargantuarZombie', SkyGargantuarZombie);
  class FutureGargantuarZombie extends Zombie {
    constructor(type = 'future_gargantuar', lane = 2, opts = {}) { super(type, lane, opts); this._haveImp = true; this.thrown = 0; this.objdataOwn.ImpType = 'future_imp'; }
    get toughness() { return 3600; }
    async _throwImp() { if (!this._haveImp) return null; this._haveImp = false; this.thrown += 1; log('throwImp', this.Zombie_Type); return gargantuar.throwOneImpToWP(this.objdataOwn.ImpType, this.inLane); }
    specialMechUpdate(dt) { if (dt > 0 && this._haveImp && this.health < this.toughness / 2) this._throwImp(); }
    specialZombieUpdate(dt) { this.specialMechUpdate(dt); }
  }
  reg('FutureGargantuarZombie', FutureGargantuarZombie);
  class SupernovaGargantuarZombie extends GargantuarZombie {
    constructor(type = 'supernova_gargantuar', lane = 2, opts = {}) { super(type, lane, opts); this.objdataOwn.ImpType = ''; }
    throwImpNow() { return false; }
  }
  reg('SupernovaGargantuarZombie', SupernovaGargantuarZombie);
  class ZoybeanGargantuarZombie extends GargantuarZombie {
    throwImpNow() { return false; }
    throwImp() {}
  }
  reg('ZoybeanGargantuarZombie', ZoybeanGargantuarZombie);
  class KongfuBronzeZombie extends GargantuarZombie {
    constructor(type = 'kongfu_bronze', lane = 2, opts = {}) { super(type, lane, opts); this.specialRuns = 0; }
    specialGargantuarOnEnable() { this.specialBronzeOnEnable(); }
    specialBronzeOnEnable() {}
    throwImpNow() { return false; }
    specialZombieUpdateBeforePlantDetect(e, n, t) { this.specialRuns += 1; this.specialBronzeUpdateBeforePlantDetect(e, n, t); }
    specialBronzeUpdateBeforePlantDetect() {}
  }
  reg('KongfuBronzeZombie', KongfuBronzeZombie);
  class KongfuBronzeStrongZombie extends KongfuBronzeZombie {
    constructor(type = 'kongfu_bronze_strong', lane = 2, opts = {}) {
      super(type, lane, opts);
      this.enraged = false;
      this.objdataOwn = { EnragedWalkingSpeedScale: 2.5, EnragedSmashingSpeedScale: 1.5, EnrageHealthPct: 0.3, ImpType: '' };
    }
    specialBronzeOnEnable() { this.enraged = false; }
    shouldSpeedScale() { let e = this.defaultShouldSpeedScale(); if (this.enraged) e *= this.isWalking ? this.objdataOwn.EnragedWalkingSpeedScale : this.objdataOwn.EnragedSmashingSpeedScale; return e; }
    specialBronzeUpdateBeforePlantDetect(e, n, t) {
      if (!this.enraged && t > 0 && !this.switching && this.health < this.toughness * this.objdataOwn.EnrageHealthPct) {
        this.isWalking = false; this.switching = true; this.body.playAnimation('Enrage', Infinity, 0.1);
      }
    }
    specialBronzeAnimationListener(e) { if (e && e.name === 'enrage') this.enraged = true; }
  }
  reg('KongfuBronzeStrongZombie', KongfuBronzeStrongZombie);
  class ModernNewspaperZombieZombie extends Zombie {
    constructor(type = 'modern_newspaper', lane = 2, opts = {}) {
      super(type, lane, opts);
      this._paperToughness = 800;
      this._paperHealth = 800;
      this.ignited = false;
      this.objdataOwn = Object.assign(this.objdataOwn, { WalkSPS: 0.25, EatDPS: 100, EnragedSpeedScale: 4, EnragedDamageScale: 4, NewspaperHealth: 800 });
      this.specialZombieOnEnable();
    }
    get paperHealth() { return this._paperHealth; }
    set paperHealth(v) { this._paperHealth = v; }
    get havePaper() { return this.paperHealth > 0; }
    get squarePerSec() { return this.havePaper ? this.objdataOwn.WalkSPS : this.objdataOwn.WalkSPS * this.objdataOwn.EnragedSpeedScale; }
    get dps() { return this.havePaper ? this.objdataOwn.EatDPS : this.objdataOwn.EatDPS * this.objdataOwn.EnragedDamageScale; }
    specialZombieOnEnable() { this.body.IdleAnm = 'Idle'; this.body.WalkAnm = 'Walk'; this.body.EatAnm = 'Eat'; this.body.DeathAnm = 'Death'; this._paperToughness = 800; this.paperHealth = this._paperToughness; this.replayAnimation(); this.ignite(false); }
    playPaperDestroy() { this.paperHealth = 0; this.ignite(false); log('paperDestroy', this.Zombie_Type); }
    playDie(...a) { if (!this.dead && this.havePaper) this.playPaperDestroy(); return super.playDie(...a); }
    ignite(e = true) { this.ignited = e; }
    dealDamage(e) {
      if (this.havePaper && e._armorProtection) {
        this.paperHealth -= e.damage;
        const t = -this._paperHealth;
        const i = this.defaultDealDamage(e.replaceDamage(t > 0 ? t : 0));
        if (!this.havePaper) {
          this.playPaperDestroy();
          if (this.isAlive()) {
            this.body.IdleAnm = 'Idle_Angry'; this.body.WalkAnm = 'Walk_Angry'; this.body.EatAnm = 'Eat_Angry'; this.body.DeathAnm = 'Death_Angry';
            this.body.playAnimation('GetAngry'); this.switching = true; this.isWalking = false;
          }
        }
        return i;
      }
      return this.defaultDealDamage(e);
    }
    specialZombieUpdate(dt) { if (dt > 0 && this.havePaper) this.reading = (this.reading || 0) + 1; }
  }
  reg('ModernNewspaperZombieZombie', ModernNewspaperZombieZombie);
  class SpecialAbilityZombie extends Zombie {
    constructor(type = 'dark_wizard', lane = 2, opts = {}) { super(type, lane, opts); this.abilityCalls = 0; this.beforeCalls = 0; }
    specialZombieUpdateBeforePlantDetect() { this.beforeCalls += 1; }
    specialZombieUpdate() { this.abilityCalls += 1; }
  }
  reg('SpecialAbilityZombie', SpecialAbilityZombie);
  class PirateImpCannonZombie extends SpecialAbilityZombie { constructor(type = 'cannon', lane = 2, opts = {}) { super(type, lane, opts); } }
  reg('PirateImpCannonZombie', PirateImpCannonZombie);
  class SkyDropShipZombie extends SpecialAbilityZombie { constructor(type = 'sky_dropship', lane = 2, opts = {}) { super(type, lane, Object.assign({ isRealZombie: false }, opts)); } }
  reg('SkyDropShipZombie', SkyDropShipZombie);
  class KongfuBronzeStatueZombie extends SpecialAbilityZombie { constructor(type = 'kongfu_bronze_statue', lane = 2, opts = {}) { super(type, lane, opts); } }
  reg('KongfuBronzeStatueZombie', KongfuBronzeStatueZombie);
  class EasterEggZombie extends SpecialAbilityZombie { constructor(type = 'easter_egg', lane = 2, opts = {}) { super(type, lane, Object.assign({ isRealZombie: false }, opts)); } }
  reg('EasterEggZombie', EasterEggZombie);
  class PirateBarrelZombie extends SpecialAbilityZombie { constructor(type = 'pirate_barrel', lane = 2, opts = {}) { super(type, lane, opts); } }
  reg('PirateBarrelZombie', PirateBarrelZombie);
  class ZombossMechZombie extends SpecialAbilityZombie { constructor(type = 'zombossmech_egypt', lane = 2, opts = {}) { super(type, lane, opts); } }
  reg('ZombossMechZombie', ZombossMechZombie);
  class Plant {
    constructor(type, lane, col) { this.type = type; this.Plant_Type = type; this.ID = plants.getPlantEnumByCodename(type); this.lane = lane; this.col = col; this.dead = false; this.clock = 0; this.anmScale = 1; this.toughness = this.health = 300; this.flyingPlant = false; this.amphibiousPlant = false; this.eaterDetectable = true; this.node = { destroy: () => { this.destroyed = true; this.dieOnLnC(); } }; this.body = { scale: { x: 1, y: 1, z: 1 }, isValid: true, setScale(x, y, z) { this.scale = { x, y, z }; } }; }
    lateUpdate(dt) { this.specialPlantLateUpdate(dt); }
    specialPlantLateUpdate() {}
    specialPlantUpdate() {}
    get invincible() { return false; }
    get inLnC() { return this.plantInLnC; }
    get inLane() { return lanes[this.lane]; }
    get lIndex() { return this.lane; }
    get worldPosition() { return { x: this.worldPositionX, y: this.worldPositionY }; }
    get worldPositionX() { return Square.getSquareWorldPosition(this.lane, this.col).x; }
    get worldPositionY() { return Square.getSquareWorldPosition(this.lane, this.col).y; }
    // Same order as the real Plant.food / foodEnd (0.16.44): the plant-specific part is specialPlantFood / specialPlantFoodEnd.
    get foodable() { return this._foodable !== false && !this.sheepend; }
    set foodable(v) { this._foodable = v; }
    food(t = true) { if (!this.fooding && this.foodable && !this.dead && !this.leapTween && !this.sheepend) { this.fooding = true; this.health = this.toughness; this.specialPlantFood(t); return true; } return false; }
    specialPlantFood() {}
    foodEnd() { this.fooding = false; this.specialPlantFoodEnd(); }
    specialPlantFoodEnd() {}
    characterOnEnable() { this.dead = false; this.fooding = false; this.stunned = 0; this.health = this.toughness; if (!plantPool.includes(this)) plantPool.push(this); }
    characterOnDisable() { this.die(); }
    heal(t) { this.health = Math.min((this.health === undefined ? 300 : this.health) + t, this.toughness); }
    // Same shape as the real game: one scale drives the animation and the timers.
    // Same rule as the real Plant.defaultShouldSpeedScale (0.16.1).
    defaultShouldSpeedScale() {
      if (this.fallingInSky || this.threwAway) return 0;
      if (this.dead) return 0;
      const c = this.plantInLnC;
      if (this.sheepend || this.stunned > 0 || (c && c.plantStuck) || (c && c.ChargePlantStucking)) return 0;
      return c && c.PlantChilling ? 0.5 : 1;
    }
    get sheepend() { const c = this.plantInLnC; return !!(c && c.sheep); }
    setStun(t) { this.stunned = Math.max(this.stunned || 0, t); }
    canbeIceBlocked() { return !this.fooding && !this.invincible; }
    shouldSpeedScale() { return this.defaultShouldSpeedScale(); }
    characterUpdate(dt) { const a = this.shouldSpeedScale(); this.anmScale = a; this.clock += dt * a; }
    dieOnLnC() { const c = cells[this.lane][this.col]; const i = c.plants.indexOf(this); if (i >= 0) c.plants.splice(i, 1); }
    kill() { if (!this.invincible && !this.fooding) { this.dieOnLnC(); this.die(); } }
    die() { if (this.fooding) this.foodEnd(); this.dead = true; const i = plantPool.indexOf(this); if (i >= 0) plantPool.splice(i, 1); }
    get _bodyRec() { const x = 474 + this.col * 88; const y = 175 + this.lane * 110; return worldRect(x - 28, y - 28, x + 28, y + 28); }
    get realBodyRec() { return this._bodyRec; }
    get bodyRecForSnowball() { return this._bodyRec; }
    get plantInLnC() { return cells[this.lane][this.col]; }
    // Same order as the real Plant.eat: take the bite, then tell the plant what is left.
    dealDamage(d) { if (this.invincible || this.dead) return; this.health -= (d && d.damage !== undefined ? d.damage : d); }
    eat(d, z) { const before = this.health; this.dealDamage(d); if (before !== this.health) this.specialPlantOnEaten(d, z, before, this.health); }
    specialPlantOnEaten() {}
    // Same rule as the real Plant.pushTideListener: when its tile changes type, the plant checks it may still stand there.
    onTileTypeChange() { if (!this.dead && !this.invincible) this.pushTideListener(); }
    pushTideListener() {
      const c = this.plantInLnC;
      if (c.squareType === 3) { this.drown(); return; }
      if (c.putPlantAvailable(false, this.Plant_Type, true)) return;
      if (c.squareType === 2 && !this.flyingPlant && !this.amphibiousPlant) this.drown(); else { this.dieOnLnC(); this.die(); }
    }
    drown() { this.dieOnLnC(); this.die(); log('drown', this.Plant_Type); }
    leapDisable() { return this.dead; }
    leapTo(cell) { log('leap', this.Plant_Type); this.dieOnLnC(); this.lane = cell.lane; this.col = cell.col; cell.plants.push(this); }
    throwAway() { if (this.invincible) return; this.dieOnLnC(); this.die(); log('yeet', this.Plant_Type); }
  }
  reg('Plant', Plant);
  class GarlicPlant extends Plant {}
  // Same control flow as the real HypnoShroomPlant.specialPlantOnEaten (0.16.1).
  class HypnoShroomPlant extends Plant {
    constructor(...a) { super(...a); this.toughness = this.health = 25; this._objdataOwn = { HypnoedZombieDamageScale: 0.95, MintPotionLevel: 3 }; this.fooded = false; this.MintBoosted = false; }
    get objdataOwn() { return this._objdataOwn; }
    async spawnHypnotizedZombie(type, x) { const z = new Zombie(type, this.lane); z.x = x; z.hypnotized = true; zombiePool.push(z); log('hypnoGarg', type); }
    specialPlantOnEaten(n, o, t, e) {
      if (e <= 0) {
        if (this.fooded) { o.playDie(true); this.spawnHypnotizedZombie('gargantuar', o.x); } else { o.hypnotized = true; o.dealDamageScale.push(this._objdataOwn.HypnoedZombieDamageScale); }
        log('hypnoTurn');
        this.die(); this.node.destroy();
      }
    }
  }
  reg('HypnoShroomPlant', HypnoShroomPlant);
  reg('GarlicPlant', GarlicPlant);
  class SpringBean extends Plant { constructor(...a) { super(...a); this.asleep = 0; } }
  reg('SpringBean', SpringBean);
  class GlacierShroom extends Plant { constructor(...a) { super(...a); this.sleeping = 0; } }
  reg('GlacierShroom', GlacierShroom);
  // ---- stand-ins with the same control flow as the real 0.16.1 plants
  const anm = () => ({ timeScale: 1, played: [], playAnimation(n, times, fade, speed) { this.played.push(n); this.timeScale = speed === undefined || isNaN(speed) ? 1 : speed; }, setTimeScale(t) { this.bodyScale = t; } });
  const booms = [];
  // Cherry Bomb family: the fuse is the "Attack" animation; its "explode" event deals damage, then the plant dies.
  class CherryBombPlant extends Plant {
    constructor(...a) { super(...a); this.anmControl = anm(); this.fuse = 0; }
    specialPlantOnEnable() { this.anmControl.playAnimation('Attack', 1); this.specialCherryBombOnEnable(); }
    specialCherryBombOnEnable() {}
    explode() { this.inLnC.explodeCherry3x3(1800, true); }
    animationListener(e) { if (e.name === 'explode') { this.explode(); this.die(); } }
    characterUpdate(dt) {
      if (this.dead) return;
      const before = this.anmControl.played.length;
      this.specialPlantUpdate(dt);
      if (this.anmControl.played.length !== before) this.fuse = 0;
      this.fuse += dt * this.anmControl.timeScale;
      if (this.fuse >= 1) { this.fuse = -Infinity; this.animationListener({ name: this instanceof PowerLilyPlant ? 'produce' : 'explode' }); }
    }
  }
  reg('CherryBombPlant', CherryBombPlant);
  class GrapeShotPlant extends CherryBombPlant { explode() { booms.push('grapeshot'); } }
  class JalapenoPlant extends CherryBombPlant { explode() { booms.push('jalapeno'); this.die(); } }
  class DoomShroomPlant extends CherryBombPlant {
    constructor(...a) { super(...a); this._objdataOwn = { TileCrackleDuration: 180 }; }
    explode() {
      booms.push('doomshroom'); this.inLnC.getAllPlants().forEach(p => p.kill());
      this.die(); this.inLnC.crackleCountdown = this._objdataOwn.TileCrackleDuration;
    }
  }
  class ChillyPepperPlant extends CherryBombPlant { explode() { booms.push('chillypepper'); } }
  class PowerLilyPlant extends CherryBombPlant {
    explode() { booms.push('powerlily-plantfood'); }
    animationListener(e) { if (e.name === 'produce') { this.explode(); this.die(); } }
  }
  // 0.16.44 support plants. The stand-in records effects instead of rendering particles and tweens.
  class ChiliBean extends Plant {
    specialPlantOnEaten(d, z, before, after) { if (after <= 0 && z) z.chilibeanFart(this.MintBoosted ? 20 : 10); }
  }
  class HurrikalePlant extends Plant {
    constructor(...a) { super(...a); this._objdataOwn = { PushDuration: 3, MintDurationFactor: 2 }; }
    animationListener(e) {
      if (e.name === 'die') this.die(true);
      if (e.name === 'push') this.inLane.setHurrikaleDuration(this.MintBoosted ? 6 : 3);
    }
  }
  class InfiNutPlant extends Plant {
    constructor(...a) { super(...a); this.foodShields = []; this.waiting = false; this.spawned = 0; }
    shieldOnDamaged(shield, hp) { if (hp <= 0) this.killAllShields(); }
    killAllShields() { this.foodShields = []; }
    async spawnShields() {
      this.killAllShields(); this.waiting = true; this.spawned++; await Promise.resolve();
      this.foodShields = lanes.map(() => ({ masterPlant: this })); this.waiting = false;
    }
    specialPlantUpdateForce() {}
  }
  class LightningReedPlant extends Plant {
    constructor(...a) { super(...a); this.links = []; this._objdataOwn = { SplashDamage: 10, MintDamageFactor: 5, RedAttackStunDuration: .25 }; }
    spawnParticle(from, z) { this.links.push(z); return z.worldPosition; }
    playAttack() {
      const first = this.inLane.zombiePool()[0];
      if (first) { this.spawnParticle(this.worldPosition, first); first.dealDamage(new Damage(10)); }
    }
  }
  class CabbagePultPlant extends Plant { csFunc() {} }
  // 0.16.44: MelonPult and TurkeyPult override csFunc without calling the base one.
  class MelonPultPlant extends CabbagePultPlant { csFunc() {} }
  class TurkeyPultPlant extends CabbagePultPlant { csFunc() {} }
  class BonkChoyPlant extends Plant {
    animationListener(e) { if (e.name === 'attackGoal') this.inLane.zombiePool()[0]?.dealDamage(new Damage(50)); }
  }
  Object.assign(classes, { ChiliBean, HurrikalePlant, InfiNutPlant, LightningReedPlant, CabbagePultPlant, MelonPultPlant, TurkeyPultPlant, BonkChoyPlant });
  class ExplodeONutPlant extends Plant { explode() { booms.push('explodeonut'); } }
  // Potato Mines arm when growthCountdown_ runs out; the "explode" event calls explodeAction (real PotatoMinePlant, 0.16.44).
  // A zombie on a grown, activated mine makes detectEnemy call die(); the death animation (deathAnm) carries the "explode" event.
  class PotatoMinePlant extends Plant {
    constructor(...a) { super(...a); this._objdataOwn = { ChargeTime: 14, Damage: 1800, MintDamageFactor: 3 }; this.anmControl = anm(); this.growthCountdown_ = 14; this.grown = false; this.activated = false; this.deathAnm = 'Death_Baby'; this.eatDamagable = true; this.smasherDetectable = true; this.MintBoosted = false; }
    specialPlantOnEnable() { this.activated = false; this.grown = false; this.growthCountdown_ = this._objdataOwn.ChargeTime; this.anmControl.playAnimation('Spawn_Baby', 1); this.anmControl.IdleAnim = 'Idle_Baby'; this.anmControl.RandomAnim = []; this.deathAnm = 'Death_Baby'; }
    grow() { this.grown = true; this.eatDamagable = false; this.anmControl.playAnimation('Grow', 1); this.anmControl.IdleAnim = 'Idle'; this.deathAnm = 'Charging'; this.eaterDetectable = false; this.smasherDetectable = false; }
    detectEnemy() { const hit = zombiePool.some((z) => z.lane === this.lane && !z.dead && !z.flying && colOf(z) === this.col); if (hit) { this.activated = false; this.die(); } }
    die() { if (this.dead) return; this.diedWith = this.deathAnm; super.die(); }
    animationListener(e) { if (e.name === 'activate') this.activated = true; else if (e.name === 'explode') this.explodeAction(); else if (e.name === 'die') { this.deathAnm = ''; this.die(); } }
    specialPlantUpdate(t) {
      if (!this.grown) { if (this.growthCountdown_ > 0) this.growthCountdown_ -= t; if (this.growthCountdown_ <= 0) this.grow(); }
      if (this.activated && !this.fooding && !this.sheepend) this.detectEnemy();
    }
    explodeAction() { booms.push('potatomine'); }
  }
  // Real PotatoMinePrimalPlant only swaps explodeAction for the 3x3 blast (LnC.explodeSpudow3x3): every tile within one lane and one column.
  class PotatoMinePrimalPlant extends PotatoMinePlant {
    explodeAction() {
      const f = this.MintBoosted && this._objdataOwn.MintDamageFactor > 0 ? this._objdataOwn.MintDamageFactor : 1;
      booms.push('potatomine_primal');
      zombiePool.concat().forEach((z) => { if (!z.dead && !z.flying && Math.abs(z.lane - this.lane) <= 1 && Math.abs(colOf(z) - this.col) <= 1) z.dealDamage(new Damage(f * this._objdataOwn.Damage)); });
    }
  }
  // The real Rectangle.createRectangleSide: from `start` to the right, centred on start.y; point1 bottom left, point3 top right.
  class Vec2 {
    constructor(x = 0, y = 0) { this.x = x; this.y = y; }
    clone() { return new Vec2(this.x, this.y); }
    normalize() { const l = Math.hypot(this.x, this.y) || 1; return new Vec2(this.x / l, this.y / l); }
    multiplyScalar(k) { return new Vec2(this.x * k, this.y * k); }
  }
  const Rectangle = {
    createRectangleNodeCenter(node, width, height) {
      const { x, y } = node.worldPosition;
      return this.createRectangleSide({ x: x - width / 2, y }, width, height);
    },
    createRectangleSide(start, width, height) {
      const x1 = start.x, y1 = start.y - height / 2;
      const r = { point1: { x: x1, y: y1 }, point2: { x: x1 + width, y: y1 }, point3: { x: x1 + width, y: y1 + height }, point4: { x: x1, y: y1 + height } };
      r.judgeCrossRec = (o) => !!o && r.point1.x <= o.point3.x && r.point3.x >= o.point1.x && r.point1.y <= o.point3.y && r.point3.y >= o.point1.y;
      return r;
    },
  };
  const forward = (p, tiles, height = 1) => Rectangle.createRectangleSide(
    Square.getSquareWorldPosition(p.lane, p.col), Square.SquareWidth * tiles, Square.SquareHeight * height);
  const firstTarget = (p) => p.inLane.zombiePool().sort((a, b) => a.x - b.x).find(z => p.detector.judgeCrossRec(z.bodyRecForShooter));
  class ChomperPlant extends Plant {
    constructor(...a) { super(...a); this.cds = []; this.inMouthAmount = 0; this.attacking = false; this.swallowed = 0; this.detector = forward(this, 2); }
    detectEnemy() { return !!firstTarget(this); }
    chompEnemy() { const z = firstTarget(this); if (z) this.chompZombie(z); }
    // Same rule as the real ChomperPlant.chompZombie (0.16.44): only a chompable zombie is swallowed, anything else takes ChompFailDamage.
    chompZombie(z) { if (z.chompable) { this.swallowedNow = (this.swallowedNow || 0) + 1; z.playDie(true); } else { this.failed = (this.failed || 0) + 1; z.dealDamage(new Damage(100)); } }
    specialPlantUpdate(t) { if (this.inMouthAmount > 0 && !this.attacking) { const a = []; this.cds.forEach((o) => { if ((o -= t) > 0) a.push(o); }); if (this.cds.length !== a.length) { this.swallowed += this.cds.length - a.length; this.inMouthAmount = a.length; } this.cds = a; } }
  }
  class SnapPeaPlant extends Plant {
    constructor(...a) { super(...a); this.chewing = false; this.ZombiesChewing = []; this.shooting = false; this.detector = forward(this, Square.ColumnCount - this.col, 20); }
    getLaneZombie() { return firstTarget(this); }
    // Real SnapPeaPlant.chompZombie sends a child; snappea_child plays Play1 (a chomp: child_chomp + Zombie.chomp()) only for a
    // chompable zombie that is not easyToChomp and has a head. Anything else gets Play0, which only shoots a pea at it.
    chompZombie(t) {
      if (!t || !t.isAlive()) return;
      const bites = t.chompable && !t.easyToChomp && t.zombieHead;
      if (bites) { this.ZombiesChewing.push({ CD: 20, head: t.zombieHead }); this.bitNow = (this.bitNow || 0) + 1; t.chomp(); } else this.shotOnly = (this.shotOnly || 0) + 1;
    }
    specialPlantUpdate(t) { if (this.chewing) { this.ZombiesChewing.forEach((z) => { z.CD -= t; }); if (!this.shooting && this.ZombiesChewing.some((z) => z.CD <= 0)) this.shooting = true; } }
  }
  class ToadstoolPlant extends Plant {
    constructor(...a) { super(...a); this.zombiesInMouth = []; this.willProduceCount = 0; this._cdScale = 1; this.detector = forward(this, 3.5); }
    detectZombie() { return firstTarget(this); }
    // Real ToadstoolPlant._tongue: a chompable zombie is pulled to the plant and swallowed (playDie(true) + destroy);
    // anything else only takes the tongue slap. The wait that follows is the plant digesting, not the zombie surviving.
    _tongue() {
      const n = this.detectZombie();
      if (!n) return;
      if (n.chompable) { if (n.easyToChomp) n.playDie(); else { this.zombiesInMouth.push(5); n.playDie(true); } this.swallowedNow = (this.swallowedNow || 0) + 1; }
      else { n.dealDamage(new Damage(30)); this.failed = (this.failed || 0) + 1; }
    }
    specialPlantUpdate(t) { const a = []; this.zombiesInMouth.forEach((n) => { if ((n -= t / this._cdScale) > 0) a.push(n); else this.willProduceCount++; }); this.zombiesInMouth = a; }
  }
  // Scaredy-shroom hides while detectScary() is 1 or 2 and comes out when it is 0.
  class ScaredyShroomPlant extends Plant {
    constructor(...a) { super(...a); this.hiding = false; this.shooting = false; this.scary = 0; }
    detectScary() { return this.scary; }
    hide() { this.hiding = true; }
    hideEnd() { this.hiding = false; }
    specialPlantUpdate(t, o, n = 1) { if (n > 0) { const e = this.detectScary(); if (!this.hiding && e && !this.shooting) this.hide(e); if (this.hiding && e === 0) this.hideEnd(); } }
  }
  // Real TorchwoodPlant (0.16.44): plant food sets fooded and the Idle_Blue idle, and nothing ever clears them.
  // specialPlantLateUpdate lights every shot in its tile that is at most 100 high (ignite swaps it for its YellowIgnited
  // type, or BlueIgnited when fooded, and remembers the new shot in ignitedCSs so it is not lit twice).
  const IGNITED = { pea: ['pea_flame_yellow', 'pea_flame_blue'], pea_snow: ['pea', 'pea'], pea_sling_0: ['pea_sling_0_flame_yellow', 'pea_sling_0_flame_blue'], pea_flame_yellow: ['', ''], pea_flame_blue: ['', ''] };
  const shotPool = [];
  class TorchwoodPlant extends Plant {
    constructor(...a) { super(...a); this.fooded = false; this.ignitedCSs = []; this.anmControl = { IdleAnim: 'Idle', RandomAnim: ['Random'], idles: 0, playIdle() { this.idles += 1; } }; }
    specialPlantOnEnable() { this.fooded = false; this.anmControl.IdleAnim = 'Idle'; this.anmControl.RandomAnim = ['Random']; }
    specialPlantFood() { this.foodCalls = (this.foodCalls || 0) + 1; this.fooded = true; this.anmControl.IdleAnim = 'Idle_Blue'; this.anmControl.RandomAnim = []; }
    async ignite(shot, t = false) {
      const to = t ? shot.BlueIgnited : shot.YellowIgnited;
      if (!to) return null;
      shot.torchwoodWaiting = true; shot.ignitedInto = to; shot.dead = true;
      const l = new commonShot(shot.enemyType, {}, { x: shot.worldPosition.x, y: shot.worldPosition.y, lane: shot.lane, col: shot.col });
      l.type = to; l.YellowIgnited = (IGNITED[to] || ['', ''])[0]; l.BlueIgnited = (IGNITED[to] || ['', ''])[1]; l.height = shot.height;
      shotPool.push(l); this.ignitedCSs.push(l);
      return l;
    }
    specialPlantLateUpdate() {
      if (this.sheepend) return;
      const t = this.fooded;
      this.inLane.prjPool().concat().forEach(async (i) => {
        if (i.torchwoodWaiting || i.inLnC !== this.inLnC || !(i.height <= 100) || this.ignitedCSs.includes(i)) return;
        await this.ignite(i, t);
      });
      this.ignitedCSs.concat().forEach((e) => { if (e.inLnC !== this.inLnC || e.dead) this.ignitedCSs.splice(this.ignitedCSs.indexOf(e), 1); });
    }
  }
  // Shots: the same hit order as commonShot.detectEnemyNormal.
  class commonShot {
    constructor(enemyType = 0, objdata = {}, pos = { x: 500, y: 395 }) { this.worldPosition = Object.assign({}, pos); this.LocatedZombie = null; this.gravity = 0; this.enemyType = enemyType; this.lane = pos.lane !== undefined ? pos.lane : 2; this.col = pos.col !== undefined ? pos.col : Math.round((this.worldPosition.x - 474) / 88); this.vx = pos.vx || 0; this._objdata = Object.assign({ ChillDuration: 0, FreezeDuration: 0 }, objdata); this.chill = this._objdata.ChillDuration; this.freeze = this._objdata.FreezeDuration; this.pops = 0; this.characterOnEnable(); }
    get objdata() { return this._objdata; }
    get inLane() { return lanes[this.lane]; }
    get inLnC() { return cells[this.lane] && cells[this.lane][this.col]; }
    bodyRec() { if (this.dead) return worldRect(1e5, 1e5, 1e5, 1e5); return worldRect(this.worldPosition.x - 6, this.worldPosition.y - 6, this.worldPosition.x + 6, this.worldPosition.y + 6); }
    characterOnEnable() { this.dead = false; }
    beforeZombieHit(z) { z.touched = (z.touched || 0) + 1; }
    // The real one builds the hit from this.chill and this.freeze (commonShot.dealDamageToZombie, 0.16.1).
    // Like the real one: a hit that brings its own damage details (splash) ignores this.chill and this.freeze.
    dealDamageToZombie(z, t = true, info = null) { z.hits += 1; const d = info || { chillDuration: this.chill, freezeDuration: this.freeze }; if (d.chillDuration > 0) z.setChill(d.chillDuration); if (d.freezeDuration > 0) z.setFreeze(d.freezeDuration); if (this.damage > 0) z.dealDamage(new Damage(this.damage)); }
    onZombieHit(z) {}
    async pop() { this.pops += 1; this.dead = true; }
    // real one: move() steers toward LocatedZombie when it is set
    characterUpdate(dt) { if (this.dead) return; this.steeredAt = this.LocatedZombie; if (this.vx) { this.worldPosition.x += this.vx * dt; this.col = Math.round((this.worldPosition.x - 474) / 88); } }
    // touching: the zombies under the shot this frame, nearest first
    detectEnemyNormal(touching) { const u = touching[0]; if (u && u.commonShotPopOnTouch(this)) { this.beforeZombieHit(u); this.dealDamageToZombie(u); this.onZombieHit(u); this.pop(); } }
  }
  class boomerang extends commonShot {}
  reg('boomerang', boomerang);
  class SpikeweedPlant extends Plant {
    damageOnZombie(z, dmg) { z.dealDamage(new Damage(dmg)); }
    normalSmash(z) { z.dealDamage(new Damage(10)); this.dieOnLnC(); this.die(); }
  }
  reg('SpikeweedPlant', SpikeweedPlant);
  class SpikerockPlant extends SpikeweedPlant {
    constructor(...a) { super(...a); this.spikeLeft = 3; }
    normalSmash(z) { z.dealDamage(new Damage(10)); this.spikeLeft -= 1; if (this.spikeLeft <= 0) { this.dieOnLnC(); this.die(); } }
  }
  reg('SpikerockPlant', SpikerockPlant);
  class IceweedPlant extends SpikeweedPlant {
    constructor(...a) { super(...a); this._objdataOwn = { ChillDuration: 3, FreezeDuration: 0 }; }
    damageOnZombie(z, dmg) { z.dealDamage(new Damage(dmg)); z.setChill(this._objdataOwn.ChillDuration); }
    normalSmash(z) { z.dealDamage(new Damage(10)); z.setChill(this._objdataOwn.ChillDuration); }
  }
  reg('IceweedPlant', IceweedPlant);
  Object.assign(classes, { GrapeShotPlant, JalapenoPlant, DoomShroomPlant, ChillyPepperPlant, PowerLilyPlant, boomerang, SpikeweedPlant, SpikerockPlant, IceweedPlant });
  // Same throw choice as the real KernelPultPlant._lobCabbageAnimation (0.16.1).
  class KernelPultPlant extends Plant {
    constructor(...a) {
      super(...a);
      this._objdataOwn = { ThrowInterval: 3, ChanceToButter: 0.3, ButterType: 'butter', MintChanceToButterFactor: 2 };
      this.MintBoosted = false; this.lobCD = 3; this.minLobbingAnmTime = 1; this.played = [];
      this.anmControl = { playAnimation: (name) => this.played.push(name) };
    }
    _lobCabbageAnimation() {
      const t = this.MintBoosted && this._objdataOwn.MintChanceToButterFactor > 0 ? this._objdataOwn.MintChanceToButterFactor : 1;
      const n = Math.random() > t * this._objdataOwn.ChanceToButter ? 'Lob' : 'Lob_Butter';
      this.anmControl.playAnimation(n, 1, 0.1, Math.max(this.minLobbingAnmTime / this.lobCD, 1));
    }
  }
  reg('KernelPultPlant', KernelPultPlant);
  // Same timer shape as the real SunflowerPlant (0.16.44): setCD sets the countdown (busy), scaled by _cdScale.
  class SunflowerPlant extends Plant {
    constructor(...a) { super(...a); this.busy = 0; this.producing = false; this._cdScale = 1; }
    setCD(n) { this._cdScale && (n *= this._cdScale); this.busy = n; }
    getBetweenCD() { return 23.5; }
  }
  reg('SunflowerPlant', SunflowerPlant);
  // Same flow as the real ImitaterPlant (0.16.44): the first tile change plays "Death" once; its showPlant event does the swap.
  class ImitaterPlant extends Plant {
    constructor(...a) { super(...a); this.played = false; this.anmControl = { timeScale: 1, setTimeScale(v) { this.bodyScale = v; }, playAnimation(name, times, fade, scale = 1) { this.timeScale = scale; this.last = name; } }; }
    specialPlantOnSquareChange() { if (!this.played) { this.anmControl.playAnimation('Death', 1); this.played = true; } }
  }
  reg('ImitaterPlant', ImitaterPlant);
  // Same smash as the real SquashPlant (0.16.44): damage everything in a 2-tile box, then leftTime-- and die at 0.
  class SquashPlant extends Plant {
    constructor(...a) { super(...a); this.leftTime = 1; this.fooding = false; this._objdataOwn = { SmashDamage: 1800 }; this.smashes = 0; }
    getZombiesInSmashingRange() { return zombiePool.filter((z) => z.lane === this.lane && Math.abs(colOf(z) - this.col) <= 1); }
    smashZombies() {
      let hit = false;
      const d = new Damage(this._objdataOwn.SmashDamage);
      this.getZombiesInSmashingRange().forEach((z) => { z.dealDamage(d); hit = true; });
      this.smashes += 1;
      if (!this.fooding && hit) { this.leftTime--; if (this.leftTime <= 0) this.die(); }
    }
  }
  reg('SquashPlant', SquashPlant);
  // Same as the real BloverPlant (0.16.44): while blowing, update-force raises the wind (blowing && the third argument).
  class BloverPlant extends Plant {
    constructor(...a) { super(...a); this.blowing = false; this.windy = 0; }
    specialPlantUpdateForce(t, n, o) { if (this.blowing && o) this.windy += 1; }
  }
  reg('BloverPlant', BloverPlant);
  // Real SunShroomPlant (0.16.44): grows a stage whenever growthCountdown reaches 0 and it is not mid-produce, up to stage 2.
  class SunShroomPlant extends SunflowerPlant {
    constructor(...a) { super(...a); this.growthStage = 0; this.growthCountdown = 18; }
    grow() { this.growthStage++; this.growthCountdown = 54; }
    specialPlantUpdate(t) {
      this.growthCountdown > 0 && this.growthStage < 2 && (this.growthCountdown -= t);
      this.growthCountdown <= 0 && (this.growthCountdown = 0, !this.producing && this.growthStage < 2 && this.grow());
    }
  }
  reg('SunShroomPlant', SunShroomPlant);
  // Real MagnetShroomPlant (0.16.44): absorbCatch starts a RestTime rest; the update counts it down and recover() ends it.
  class MagnetShroomPlant extends Plant {
    getMagnetedObject() { return this.metal?.shift() || null; }
    constructor(...a) { super(...a); this.resting = 0; this._cdScale = 1; this._objdataOwn = { RestTime: 10 }; this.recovered = 0; }
    absorbCatch() { this.resting = this._objdataOwn.RestTime * this._cdScale; }
    recover() { this.recovered += 1; }
    specialPlantUpdate(t) { if (this.resting > 0) { this.resting -= t; if (this.resting <= 0) this.recover(); } }
  }
  reg('MagnetShroomPlant', MagnetShroomPlant);
  // Real PeashooterPlant (0.16.44): the detector reaches to the end of the lane; _shoot(random, food, type, speed, direction, spawn, height)
  // reads the spawn point's world x and y only, and aims with direction.normalize().multiplyScalar(speed). Puff-shroom narrows the detector
  // to 3.5 tiles, caps its pea at 4 tiles and carries a lifeCD that specialPeashooterUpdate counts down (the setter kills the plant at 0).
  class PeashooterBase extends Plant {
    constructor(...a) { super(...a); this.shootCD = 0; this.shooting = false; this.peaSpawnpoint = { worldPosition: { x: this.worldPositionX + 12, y: this.worldPositionY + 15 } }; this.setDetecter(); }
    setDetecter() { this.detector = forward(this, Square.ColumnCount - this.col); }
    detectEnemy() { return !!firstTarget(this); }
    get defaultPea() { return 'pea'; }
    async _shoot(o = false, e = false, n = this.defaultPea, a = 8, i = new Vec2(1, 0), s = this.peaSpawnpoint, h = NaN) {
      const shot = await PrjFunctions.shootOnePea(n, { x: s.worldPosition.x, y: this.worldPositionY }, isNaN(h) ? Math.max(1, s.worldPosition.y - this.worldPositionY) : h, null, i.normalize().multiplyScalar(a), 0, false);
      this.shotInitialize(shot);
      return shot;
    }
    shotInitialize() {}
  }
  reg('PeashooterPlant', PeashooterBase);
  class PuffShroomPlant extends PeashooterBase {
    constructor(...a) { super(...a); this._objdataOwn = { PeaMaxGridCrossing: 4, LifeSpan: 60 }; this._lifeCD = 60; this.setDetecter(); }
    setDetecter() { this.detector = forward(this, 3.5); }
    shotInitialize(shot) { shot.maxDistance = this._objdataOwn.PeaMaxGridCrossing; }
    getFadeTimeMult() { return 1; }
    get lifeCD() { return this._lifeCD; }
    set lifeCD(t) { this._lifeCD = t; this.lifeWrites = (this.lifeWrites || 0) + 1; if (t <= 0) { this.deathAnm = 'Fade'; this.die(); } }
    specialPeashooterUpdate(t) { this.fooding || (this.lifeCD -= t * this.getFadeTimeMult()); }
    specialPlantUpdate(t) { this.specialPeashooterUpdate(t); }
  }
  reg('PuffShroomPlant', PuffShroomPlant);
  // the real Sea-shroom fades faster out of water (FadeSpeedMultInWater) and overrides getFadeTimeMult
  class SeaShroomPlant extends PuffShroomPlant { getFadeTimeMult() { return 2; } }
  reg('SeaShroomPlant', SeaShroomPlant);
  // 0.16.44: HomingThistle overrides shotInitialize like Puff-shroom does, again without calling the base one.
  class HomingThistlePlant extends PeashooterBase { shotInitialize(shot) { shot.JudgesZombieBodyRecForShooter = false; } }
  reg('HomingThistlePlant', HomingThistlePlant);
  // Real BowlingBulbPlant (0.16.44): _shoot(n) marks ball n as used (plant food, n = 3, loads all three); the rest of the plant only plays animations.
  class BowlingBulbPlant extends Plant {
    constructor(...a) { super(...a); this.ball0Loaded = this.ball1Loaded = this.ball2Loaded = true; this.shooting = false; this.shots = []; this.shot = true; }
    get haveBall() { return this.ball1Loaded || this.ball2Loaded || this.ball0Loaded; }
    get haveAllBalls() { return this.ball1Loaded && this.ball2Loaded && this.ball0Loaded; }
    async _shoot(o = 0) {
      if (o === 0) this.ball0Loaded = false; else if (o === 1) this.ball1Loaded = false; else if (o === 2) this.ball2Loaded = false; else this.ball0Loaded = this.ball1Loaded = this.ball2Loaded = true;
      this.shot = true; this.shots.push(o);
      await Promise.resolve();
    }
  }
  reg('BowlingBulbPlant', BowlingBulbPlant);
  // Real CoconutCannonPlant (0.16.44): a click starts shootAnimation; its "sleepStart" event sets sleepCD to RestTime, specialPlantUpdate counts it
  // down and wakes the plant. The click only works while sleepCD <= 0 and the plant is not shooting.
  class CoconutCannonPlant extends Plant {
    constructor(...a) { super(...a); this._objdataOwn = { RestTime: 8, AlwaysShoots: false }; this.sleepCD = 0; this.shooting = false; this.shootCD = 0; this.anmControl = anm(); this.fired = 0; this.wakes = 0; }
    get objdataOwn() { return this._objdataOwn; }
    shootAnimation(food = false) { this.shooting = true; this.anmControl.playAnimation(food ? 'Food' : 'Shoot', 2, 0.1); this.anmControl.IdleAnim = 'Sleep'; this.anmControl.RandomAnim = []; }
    wake() { this.sleepCD = 0; this.wakes += 1; this.anmControl.playAnimation('Wake', 1); this.anmControl.IdleAnim = 'Idle'; }
    animationListener(e) { if (e.name === 'Shoot') this.fired += 1; else if (e.name === 'sleepStart') { this.shooting = false; this.sleepCD = this._objdataOwn.RestTime * (this._cdScale || 1); } }
    specialPlantUpdate(t) { if (this.sleepCD > 0) { this.sleepCD -= t; if (this.sleepCD <= 0) this.wake(); } }
    specialPlantOnMouseDown() { const ok = this.sleepCD <= 0 && !this.shooting; if (ok) this.shootAnimation(false); return ok; }
  }
  reg('CoconutCannonPlant', CoconutCannonPlant);
  // Real TileTurnipPlant (0.16.44): its Dig animation's "tile" event kills the plant and spawns a Power Tile (SpawnTile) on its square.
  class TileTurnipPlant extends Plant {
    constructor(...a) { super(...a); this.tilesMade = 0; }
    spawnTile() { this.tilesMade += 1; this.plantInLnC.tilesInSquare.push({ ID: 'powertile_epsilon', foodLinkID: 4, dead: false }); }
    animationListener(e) { if (e.name === 'tile') { this.die(); this.spawnTile(); } }
  }
  reg('TileTurnipPlant', TileTurnipPlant);
  class FumeShroomPlant extends Plant {
    constructor(...a) {
      super(...a);
      this._objdataOwn = { DetectDistance: 4.5, ShootDistance: 5.5, Damage: 40 };
      this.enemyDetector = forward(this, this._objdataOwn.DetectDistance);
    }
    detectShootEnemy() { return this.inLane.zombiePool().some(z => this.enemyDetector.judgeCrossRec(z.bodyRecForShooter)); }
    _shoot() {
      const hit = forward(this, this._objdataOwn.ShootDistance);
      for (const z of this.inLane.zombiePool()) if (hit.judgeCrossRec(z.bodyRecReal)) z.dealDamage(new Damage(this._objdataOwn.Damage));
    }
  }
  reg('FumeShroomPlant', FumeShroomPlant);

  class Tomb {
    constructor(lane, column) { this.lIndexReal = lane; this.cIndexReal = column; }
    canBePushedLeft() { return this.cIndexReal > 0; }
    canBePushedRight() { return this.cIndexReal < 8; }
  }
  reg('Tomb', Tomb);
  class GridIcecube extends Tomb {   // overrides without calling super, like the real one
    canBePushedLeft() { return this.cIndexReal > 0; }
    canBePushedRight() { return this.cIndexReal < 8; }
  }
  reg('GridIcecube', GridIcecube);

  const cells = [];
  class LnC {
    constructor(l, c) { this.lane = l; this.col = c; this.plants = []; this.indexPoint = 0; this.UIInGame = { currentCF: null, index: -1, picks: [], tryChangingIndex(e) { this.index = e; this.picks.push(e); } }; this.crackleCountdown = 0; this.tilesInSquare = []; this.vases = []; this.cart = null; this.rail = null; this.mold = null; this._tombStone = null; this._tombwaiting = false; this.squareType = 0; this.lilypad = null; }
    get hasLilyPad() { return !!(this.lilypad && !this.lilypad.dead); }
    get haveTomb() { return this._tombwaiting || !!this.tombstone; }
    get tombstone() { return this._tombStone && !this._tombStone.dead ? this._tombStone : null; }
    set tombstone(v) { this._tombStone = v; }
    get plant() { return this.plants[0] || null; }
    set plant(v) { this.plants = v ? [v] : []; }
    getAllPlants() { return this.plants.concat(); }
    get node() { return this.plantPoint; }
    get3x3() { return cells.flat().filter(t => Math.abs(t.col - this.col) <= 1 && Math.abs(t.lane - this.lane) <= 1); }
    isInLawn() { return true; }
    get lIndex() { return this.lane; }
    get cIndex() { return this.col; }
    tombable(checkTomb = true, checkPlants = true) { if (checkPlants && this.plants.length) return false; if (checkTomb && this.haveTomb) return false; return [0, 2, 4].includes(this.squareType); }
    async SpawnTomb(type) { if (!this.tombable(true, true)) return undefined; const t = { type, lIndexReal: this.lane, cIndexReal: this.col, dead: false, health: 700, toughness: 700, bodyRec: worldRect(430 + this.col * 88 + 20, 130 + this.lane * 110, 430 + this.col * 88 + 70, 220 + this.lane * 110), die: () => { t.dead = true; this.tombstone = null; const i = tombs.indexOf(t); if (i >= 0) tombs.splice(i, 1); } }; this.tombstone = t; tombs.push(t); return t; }
    async SpawnZombieByZombieType(type, style, settle, xScale, delay, opts, check, reversed, hypnotized) {
      const z = new Zombie(type, this.lane, { reversed, hypnotized });
      if (style === LnCSpawnZombieStyleEnum.dirtspawn) {
        z.worldPositionX = this.plantPoint.worldPosition.x;
        z.playDirtSpawn(delay, check);
      }
      zombiePool.push(z); log('lncSpawn', type); return [z];
    }
    // Same reach as the real LnC.explodeCherry3x3: this tile and the eight around it, fire damage.
    explodeCherry3x3(damage, big, prefab, sound, hit) {
      booms.push('cherry3x3:' + this.lane + ',' + this.col + ':' + damage);
      zombiePool.concat().forEach((z) => { if (!z.dead && !z.hypnotized && Math.abs(z.lane - this.lane) <= 1 && Math.abs(colOf(z) - this.col) <= 1) { hit?.(z); z.dealDamage(new Damage(damage, false, false, false, null, 1)); } });
    }
    removePlant() { const p = this.plants.shift(); if (p) p.die(); this.UIInGame.index = -1; this.UIInGame.tryChangingIndex(-1); }
    get plantPoint() { return { worldPosition: { x: (474 + this.col * 88 - VIEW.x) / VIEW.s, y: (720 - (175 + this.lane * 110) - VIEW.y) / VIEW.s } }; }
    // Same order as the real LnC.PlaceUIPlant: check, charge, empty the hand, then spawn.
    PlaceUIPlant() {
      const ui = this.UIInGame; const cf = ui.currentCF;
      if (!cf || !this.putPlantAvailable(true, cf.Type)) return;
      ui.charged = (ui.charged || 0) + 1; ui.currentCF = null;
      setTimeout(() => this.SpawnPlantByType(cf.Type, false, true, true, true, !!cf.isImitater, true), 0);
    }
    // Same routing as the real LnC.putPlantAvailable: t is "check the tile is free", n is "check the ground".
    putPlantTypeAvailable(t, type, n = true) { return this.putPlantAvailable(t, type, n); }
    putPlantAvailable(t, type, n = true) { if (FrontYard.CurrentLawn.DisabledLanes.includes(this.lIndex) || this.crackleCountdown > 0) return false; return this.plantable(t, type, n); }
    // Same rule as the real LnC.plantable (0.16.1) for what the stand-in has: a free tile, water needs a lily pad, never the sea.
    plantable(t, e, n = true) { if (t && this.plants.length) return false; if (n && this.squareType === 2 && !this.hasLilyPad) return false; return this.squareType !== 3; }
    setTileType(type) { const old = this.squareType; this.squareType = type; this.getAllPlants().forEach((p) => p.onTileTypeChange(this, old, type)); }
    // Real signature: (type, check the rules, check the tile is free, ...).
    async SpawnPlantByType(type, check, occupied) {
      if (check && !this.putPlantAvailable(!!occupied, type)) return undefined;
      const P = type === 'hypnoshroom' ? HypnoShroomPlant : type === 'garlic' ? GarlicPlant : type === 'springbean' ? SpringBean : type === 'glaciershroom' ? GlacierShroom : Plant;
      const p = new P(type, this.lane, this.col);
      p.ID = plants.getPlantEnumByCodename(type);
      this.plants.push(p); p.characterOnEnable(); return p;
    }
  }
  const LnCSpawnZombieStyleEnum = { appear: 0, fromlane: 1, dirtspawn: 2, sandstorm: 3, snowstorm: 4, amount: 5 };
  reg('LnC', LnC);
  const prjCalls = [];
  const PrjFunctions = {
    shootOnePea(type, pos, height, layer, vel, enemyType, mint) { prjCalls.push(['shoot', type]); const shot = Number.isInteger(layer?.lane)
      ? new commonShot(enemyType, {}, { x: pos.x, y: pos.y, lane: layer.lane, vx: vel.x })
      : {};
      Object.assign(shot, { type, pos, height, vel, enemyType });
      if (shot instanceof commonShot) shotPool.push(shot);
      this.lastShot = shot; return Promise.resolve(shot); },
    throwOneBananaOnPos(type) { prjCalls.push(['banana', type]); return Promise.resolve({ type }); },
    throwOneBananaOnNode(o, t, a, r, n, s, l) { return this.throwOneBananaOnPos(o, t, a, r, n, s, l); },
    lobOneCabbageOnPos(type) { prjCalls.push(['lob', type]); return Promise.resolve({ type }); },
    lobOneCabbageOnNode(o, t, a, r, n, s, l, _, p, u) { return this.lobOneCabbageOnPos(o, t, a, r, n, s, l, _, 0, false, u); },
    lobOneCabbageOnZombie(o, t, a, r, n, s, l, _, p, c, u, b, m) { return this.lobOneCabbageOnPos(o, t, a, r, null, s, l, p, 0, u, m); },
  };
  // Same lawn names as the real LawnStageEnum (0.16.1); the real FrontYard loads a lawn prefab, then swaps it in.
  const LAWN_NAMES = ['ModernStage', 'ModernNightStage', 'EgyptStage', 'EgyptNightStage', 'PirateStage', 'WestStage', 'KongfuStage', 'MonkStage', 'AbbotStage', 'KongfuBossStage', 'FutureStage', 'FutureNightStage', 'DarkStage', 'BeachStage', 'IceageStage', 'IceageVeteranStage', 'LostCityStage', 'LostCityNightStage', 'LostCityVolcanoStage', 'SkyStage', 'SkyShiplessStage', 'SkyShiplessNightStage', 'EightiesStage', 'DinoStage'];
  const LawnStageEnum = {};
  LAWN_NAMES.forEach((n, i) => { LawnStageEnum[n] = i; LawnStageEnum[i] = n; });
  LawnStageEnum.yardAmount = LAWN_NAMES.length; LawnStageEnum[LAWN_NAMES.length] = 'yardAmount';
  // internal, so tests can hide FrontYard.getLawnFeature from Cherry without breaking the stand-in itself
  const lawnFeature = (e) => ({ RESNAME: String(LAWN_NAMES[e] || 'Modern').replace(/Stage$/, '') });
  const FrontYard = {
    CurrentLawn: { DisabledLanes: [] }, CurrentLawnID: 22, CurrentLawnProps: { Gravestone: ['gravestone_egypt'] }, zombieWinX: 0, lawnRes: { Eighties: {} }, loads: [], changes: [],
    getLawnFeature(e) { return lawnFeature(e); },
    async loadLawns(list) { this.loads.push(list.slice()); list.forEach((i) => { this.lawnRes[lawnFeature(i).RESNAME] = {}; }); },
    changeLawn(e, t = true) { if (!this.lawnRes[lawnFeature(e).RESNAME]) throw new Error('lawn prefab not loaded'); this.CurrentLawnID = e; this.changes.push([e, t]); },
  };
  reg('FrontYard', FrontYard);
  class Lane {
    setHurrikaleDuration(t) { this.hurrikaleDuration = Math.max(this.hurrikaleDuration || 0, t); }
    constructor(i) { this.LaneIndex = i; this.prjLayer = { lane: i }; this.mower = null; this.spawned = 0; }
    zombiePool() { return zombiePool.filter(z => !z.hypnotized && z.lane === this.LaneIndex); }
    plantPool() { return plantPool.filter(p => !p.dead && p.lane === this.LaneIndex); }
    prjPool() { return shotPool.filter((x) => !x.dead && x.lane === this.LaneIndex); }
    async spawnMower(type) {
      if (FrontYard.CurrentLawn.DisabledLanes.includes(this.LaneIndex)) return undefined;
      if (this.mower) return this.mower;
      await new Promise((r) => setTimeout(r, 40));
      const lane = this; this.spawned += 1; log('spawnMower', this.LaneIndex, type);
      this.mower = { launch() { lane.mower = null; log('mower'); } }; return this.mower;
    }
  }
  for (let l = 0; l < 5; l += 1) { cells.push([]); for (let c = 0; c < 9; c += 1) cells[l].push(new LnC(l, c)); lanes.push(new Lane(l)); }
  const Square = {
    LaneCount: 5, ColumnCount: 9, SquareWidth: 44, SquareHeight: 55,
    judgeLIndex(y) { return Math.ceil((this.getSquareWorldPosition(0, 0, 0, 0).y - y) / this.SquareHeight) - 1; },
    judgeCIndex(x) { return Math.ceil((x - this.getSquareWorldPosition(0, 0, 0, 0).x) / this.SquareWidth) - 1; },
    getLnC: (l, c) => cells[l] && cells[l][c],
    getAllLnC: () => cells.flat(),
    getAllLane: () => lanes,
    getSquareWorldPosition: (l, c, dx = .5, dy = .5) => ({
      x: (430 + (c + dx) * 88 - VIEW.x) / VIEW.s, y: (720 - 120 - (l + dy) * 110 - VIEW.y) / VIEW.s,
    }),
    component: { fogLayer: { active: true } },
  };
  const ZOMBIE_ID_MAP = {
    12: 'imp', 13: 'egypt_gargantuar', 14: 'pirate_gargantuar', 15: 'future_gargantuar', 16: 'modern_newspaper',
    17: 'kongfu_bronze', 18: 'kongfu_bronze_strong', 19: 'tutorial_imp', 20: 'pirate_imp', 21: 'future_imp',
    71: 'mummy', 72: 'mummy_armor1', 73: 'mummy_armor2', 80: 'pirate', 100: 'zombossmech_egypt', 101: 'future_infinut_shield',
  };
  const ZOMBIE_TYPE_TO_ID = Object.fromEntries(Object.entries(ZOMBIE_ID_MAP).map(([id, t]) => [t, Number(id)]));
  const makeZombieComp = (type, lane = 2, opts = {}) => {
    if (type === 'modern_newspaper') return new ModernNewspaperZombieZombie(type, lane, opts);
    if (type === 'kongfu_bronze_strong') return new KongfuBronzeStrongZombie(type, lane, opts);
    if (type === 'kongfu_bronze') return new KongfuBronzeZombie(type, lane, opts);
    if (type === 'egypt_gargantuar') return new GargantuarZombie(type, lane, opts);
    if (type === 'pirate_gargantuar') return new PirateGargantuarZombie(type, lane, opts);
    if (type === 'future_gargantuar') return new FutureGargantuarZombie(type, lane, opts);
    if (type === 'zombossmech_egypt') return new ZombossMechZombie(type, lane, opts);
    return new Zombie(type, lane, opts);
  };
  const zombies = {
    zombossList() { return [100]; },
    get f1BlackList() { return this.zombossList().concat([101, 102]); },
    getZombieEnumWithPropByZombieTypes(type) {
      return { id: ZOMBIE_TYPE_TO_ID[type] !== undefined ? ZOMBIE_TYPE_TO_ID[type] : 71, prop: {}, filled_type: {} };
    },
    async getZombieCompByID(id, createGhost = false, opts = null) {
      const type = ZOMBIE_ID_MAP[id] || 'mummy';
      const z = makeZombieComp(type, 2, opts || {});
      if (createGhost) z.displayed = true;
      return z;
    },
    async getZombieCompByType(type, createGhost = false, opts = null) {
      const t = this.getZombieEnumWithPropByZombieTypes(type);
      const z = await this.getZombieCompByID(t.id, createGhost, opts);
      if (z) z.Zombie_Type = type;
      return z;
    },
    async spawnZombieFromLaneByType(lane, type, opts, settle, reversed, hypnotized) {
      const l = lane === null || lane === undefined ? Math.floor(Math.random() * 5) : lane;
      const z = await this.getZombieCompByType(type, false, opts);
      z.lane = l;
      if (reversed) z.reversed = true;
      if (hypnotized) z.hypnotized = true;
      zombiePool.push(z); log('spawn', type, z.lane, hypnotized ? 'friendly' : 'enemy', reversed ? 'rev' : 'fwd'); return z;
    },
    async spawnZombieFromLaneByID(lane, id, opts, settle, reversed, hypnotized) {
      const l = lane === null || lane === undefined ? Math.floor(Math.random() * 5) : lane;
      const z = await this.getZombieCompByID(id, false, opts);
      const type = z.Zombie_Type;
      z.lane = l;
      if (reversed) z.reversed = true;
      if (hypnotized) z.hypnotized = true;
      zombiePool.push(z); log('spawnByID', type, z.lane); return z;
    },
  };
  const tombsApi = { getTombTypesByLawn() { return FrontYard.CurrentLawnProps.Gravestone; } };
  const CharacterManager = {
    ZombieDamageDetails: Damage, ZombieDamageType: { fire: 1, electricity: 2 },
    Rectangle,
    wizard: { getPlantCanbeSheepened(t, n = false) { return !!t && !t.invincible && !t.fooding; } },
    ZombiePool: { pool: () => zombiePool.filter((z) => !z.hypnotized), hypnoPool: () => zombiePool.filter((z) => z.hypnotized) },
    PlantPool: { pool: () => plantPool },
    TombPool: { pool: () => tombs },
    ZombieDamage: (d) => new Damage(d),
  };

  // ---- cards, drops, data
  class Card { constructor(t) { this.Type = t; this.view = new CardUIUpper(); this.view.cf = this; } cardGrouperByType(t) { this.Type = t; } }
  class Cards { static component = null; constructor() { this.CFs = ['sunflower', 'peashooter', 'wallnut', 'potatomine'].map((t) => new Card(t)); this.maxSlotCount = 6; } HaveMatchedChallengeDecks() { return false; } GameStartable() { return this.HaveMatchedChallengeDecks() || this.CFs.length === this.maxSlotCount; } }
  reg('Cards', Cards);
  const drops = [];
  class dropping {
    constructor(type) { this.DroppingType = type; this.collected = false; }
    collect() { this.goToUI(); }
    goToUI() {
      if (this.collected) return;
      this.collected = true;
      if (this.DroppingType === 'sun') SunCount.component.SunAdd(25);
      if (this.DroppingType === 'coin') CoinCount.component.addCoinCount(10);
      if (this.DroppingType === 'plantfood') PlantFoodCount.component.plantFoodAdd();
      const i = drops.indexOf(this);
      if (i >= 0) drops.splice(i, 1);
    }
    characterUpdate() { if (LevelPlay.AutoCollectList.includes(this.DroppingType)) this.collect(); }
  }
  const sunflower = {
    produceSun: () => { log('sun'); },
    producePlantFood: () => { log('plantfood-drop'); },
  };
  const PlantEnum = { sunflower: 0, peashooter: 1, garlic: 142, newplant: 3, tool_thing: 4, 0: 'sunflower', 1: 'peashooter', 142: 'garlic', 3: 'newplant', 4: 'tool_thing' };
  Object.assign(PlantEnum, { Wallnut: 2, Pumpkin: 13, PrimalWallnut: 41, Tallnut: 63, ExplodeONut: 73, InfiNut: 96, Peanut: 110,
    Endurian: 134, Gumnut: 179, MurkadamiaNut: 196, Mirrornut: 208 });
  const features = [
    { CODENAME: 'sunflower', COSTUME: 8, OBTAINWORLD: 'frontyard', ZENGARDEN: { PlantPlace: 'dirt' } },
    { CODENAME: 'peashooter', COSTUME: 3, OBTAINWORLD: 'frontyard', ZENGARDEN: { PlantPlace: 'dirt' } },
    { CODENAME: 'wallnut' },
    { CODENAME: 'newplant', COSTUME: 0, OBTAINWORLD: 'future', ZENGARDEN: { PlantPlace: 'fly' } },
    { CODENAME: 'tool_thing', COSTUME: 0, OBTAINWORLD: '' },
  ];
  features[PlantEnum.garlic] = { CODENAME: 'garlic', COSTUME: 2, OBTAINWORLD: 'dark', ZENGARDEN: { PlantPlace: 'dirt' } };
  for (const [name, id] of Object.entries(PlantEnum)) {
    if (typeof id === 'number' && !features[id]) {
      features[id] = { CODENAME: ({ InfiNut: 'holonut', MurkadamiaNut: 'murkadamia' })[name] || name.toLowerCase() };
    }
  }
  const plants = {
    getPlantEnumByCodename: (c) => features.findIndex(f => f && f.CODENAME === c),
    getPlantFeature: (i) => features[i] || features[0],
  };
  const PvZ2ObjectContainer = {
    PlantTypes: ['sunflower', 'peashooter', 'wallnut', 'potatomine', 'garlic', 'newplant', 'tool_thing', 'cabbagepult'].map((n) => ({ aliases: [n] })),
    // the real game's data when the fixture is loaded (types point at props; fire and chill live in props)
    ProjectileTypes: window.__realProjectiles ? window.__realProjectiles.ProjectileTypes : [['pea', 'pea', { YellowIgnitedType: 'pea_flame' }], ['pea_flame', 'pea_flame_yellow'], ['snowpea', 'pea_snow', { ChillDuration: 10, YellowIgnitedType: 'pea' }],
      ['cabbage', 'cabbage', { YellowIgnitedType: 'RTID(cabbage_fire@ProjectileTypes)' }], ['cabbage_fire', 'cabbage_fire'], ['coconut', 'coconut'], ['melon', 'melon'], ['butter', 'butter'],
      ['blastberry', 'blastberry'], ['goopea_pf', 'pea_goo_pf'], ['snappea_child', 'pea']].map(([n, b, more]) => ({ aliases: [n], objdata: Object.assign({ ProjectileBasedOn: b, YellowIgnitedType: '' }, more || {}) })),
    ProjectileProps: window.__realProjectiles ? window.__realProjectiles.ProjectileProps : [],
    ZombieTypes: ['mummy', 'mummy_armor1', 'mummy_armor2', 'pirate', 'egypt_gargantuar', 'pirate_gargantuar', 'zombossmech_egypt', 'imp',
      'future_imp', 'lostcity_lostpilot', 'lostcity_lostpilot_veteran'].map((n) => ({ aliases: [n] })),
  };

  // ---- save
  const KEY = 'PvZ2_PlayerProperties';
  const fresh = () => ({ name: 'New Player', worldkey: 0, gem: 0, coin: 500, sprout: 0, forceLevel: 'tutorial1', difficulty: 2, features: {}, plantProps: { sunflower: { progress: 2, tutorialLevel: 0, costume: -1, costumes: [], boost: 0, medal: false } }, worldProps: { 1: { unlocked: true, viewed: true, wmx: 0 } }, levelProps: { egypt1: { progress: 4 } }, player_upgrades: {} });
  class SaveStore {
    static allPlayers = [fresh()];
    static currentPlayer = SaveStore.allPlayers[0];
    static saves = 0;
    static savePP() { this.saves += 1; localStorage.setItem(KEY, JSON.stringify(this.allPlayers)); }
    static getPlantProgressProps() { return this.currentPlayer.plantProps; }
    static getWorldProps() { return this.currentPlayer.worldProps; }
    static getLevelProps() { return this.currentPlayer.levelProps; }
    static getUpgradeProgressProps() { return this.currentPlayer.player_upgrades; }
    static getFeatureProps() { return this.currentPlayer.features; }
    static getDangerRoomProperty(w) { const p = this.currentPlayer; p.player_dangerroom = p.player_dangerroom || {}; return (p.player_dangerroom[w] = p.player_dangerroom[w] || { level: 1 }); }
  }

  const KeyListener = { async goToLevel(ids) { log('goto', ids.join(',')); } };

  // ---- engine
  class Label {}
  const sceneLabels = [{ font: { _fontFamily: 'MockPvZ' }, useSystemFont: false }, { font: { _fontFamily: 'MockPvZ' }, useSystemFont: false }, { font: { _fontFamily: 'OtherFont' }, useSystemFont: false }, { font: null, useSystemFont: true }];
  const director = {
    getScene: () => ({ getComponentsInChildren: (cls) => (cls === Label ? sceneLabels.map((l) => Object.assign(new Label(), l)) : []) }),
    gameSpeed: 1, elapsed: 0,
    isPaused: () => false,
    tick(dt) {
      const d = dt * this.gameSpeed; this.elapsed += d;
      Cards.component?.CFs.forEach((card) => card.view.coolDown(d));
      plantPool.forEach((p) => {
        p.characterUpdate(d);
        if (!UIInGame.component.paused && p.stunned > 0) p.stunned = Math.max(0, p.stunned - d);
      });
      if (!UIInGame.component.paused) zombiePool.forEach((z) => {
        for (const field of ['chill', 'freeze', 'butterStun', 'chiliStun']) if (z[field] > 0) z[field] = Math.max(0, z[field] - d);
        if (z.poison?.duration > 0) z.poison.duration = Math.max(0, z.poison.duration - d);
      });
      drops.concat().forEach((x) => x.characterUpdate(d));
      zombiePool.forEach((z) => { z.x -= z.walkPixelPerSecond() * d * z.defaultShouldSpeedScale() * (z.reversed || z.hypnotized ? -1 : 1) * 0.2; });
    },
  };
  // world (UI) units -> canvas pixels, origin bottom-left, like cc.view
  const VIEW = { s: 2, x: 40, y: 0 };
  const view = { getScaleX: () => VIEW.s, getScaleY: () => VIEW.s, getViewportRect: () => ({ x: VIEW.x, y: VIEW.y, width: 1200, height: 720 }) };
  // a rectangle given in canvas pixels (top-left origin) as the game's world-space Rectangle
  const worldRect = (left, top, right, bottom) => {
    const x = (px) => (px - VIEW.x) / VIEW.s; const y = (py) => (720 - py - VIEW.y) / VIEW.s;
    const r = { point1: { x: x(left), y: y(bottom) }, point2: { x: x(right), y: y(bottom) }, point3: { x: x(right), y: y(top) }, point4: { x: x(left), y: y(top) } };
    r.judgeCrossRec = (o) => !!o && r.point1.x <= o.point3.x && r.point3.x >= o.point1.x && r.point1.y <= o.point3.y && r.point3.y >= o.point1.y;
    return r;
  };
  const zombieX = (z) => Math.max(440, Math.min(1270, z.x + 250));
  const colOf = (z) => Math.round((zombieX(z) - 474) / 88);
  // hideUI is the real UIInGame toggle behind the game's own ` key
  class UIInGame {
    hideUI() { this.uiHidden = !this.uiHidden; log('hideUI', this.uiHidden); }
    loseDarken(e = null) { this.losses = (this.losses || 0) + 1; this.lostBy = e; log('loseDarken', e ? e.Zombie_Type : ''); }
  }
  UIInGame.component = Object.assign(new UIInGame(), { paused: false, uiHidden: false, losses: 0, lostBy: null });
  class CardFeature {
    constructor() { this._FORCE_BOOSTED = false; this._PP_BOOSTED = false; }
    get BOOSTED() { return this._FORCE_BOOSTED || this._PP_BOOSTED; }
    get FORCE_BOOSTED() { return this._FORCE_BOOSTED; }
    get PP_BOOSTED() { return this._PP_BOOSTED; }
  }
  const cc = {
    view,
    Vec2,
    js: { getClassByName: (n) => classes[n] || null, getClassName: (ctor) => ctor.__cn || ctor.name },
    director, Label, game: { frameRate: Infinity },
    JsonAsset: class {},
    resources: {
      getDirWithPath: () => ['egypt1', 'egypt2', 'egypt10', 'pirate1', 'appease1_0', 'worldkey'].map((n) => ({ path: 'levels/' + n })),
      load: (path, type, cb) => cb(null, { json: { WORLDMAPS: [{ CODENAME: 'egypt', LEVELS: ['egypt1', 'egypt_new_stage'] }] } }),
    },
  };

  const MODULES = {
    PowerLily: { PowerLilyPlant }, ChiliBean: { ChiliBean }, InfiNut: { InfiNutPlant }, Hurrikale: { HurrikalePlant },
    LightningReed: { LightningReedPlant }, CabbagePult: { CabbagePultPlant }, MelonPult: { MelonPultPlant }, TurkeyPult: { TurkeyPultPlant }, HomingThistle: { HomingThistlePlant }, BonkChoy: { BonkChoyPlant },
    levelController: { LevelPlay, levelController }, SunCount: { SunCount }, PlantFoodCount: { PlantFoodCount }, PowerupFingers: { PowerupFingers },
    CoinCount: { CoinCount }, SandBoxLevelSettingWindow: { SandBoxLevelSettingWindow }, CharacterManager, Zombie: { Zombie }, Plant: { Plant }, Armor: { Armor }, LnC: { LnC, LnCSpawnZombieStyleEnum, SquareType: { solid: 0, sky: 1, water: 2, sea: 3, deck: 4 } }, FrontYard: { FrontYard, LawnStageEnum },
    Zombies: { zombies }, Plants: { plants, PlantEnum }, JSONs: { PvZ2ObjectContainer }, Square: { Square }, Tomb: { Tomb }, GridIcecube: { GridIcecube }, PlayerProperties: { AllPlayerProperties: SaveStore },
    Cards: { Cards }, CardUIUpper: { CardUIUpper }, CardFeature: { CardFeature }, UI: { UIInGame }, dropping: { dropping }, Sunflower: { sunflower, SunflowerPlant }, Imitater: { ImitaterPlant }, Squash: { SquashPlant }, Blover: { BloverPlant }, SunShroom: { SunShroomPlant }, MagnetShroom: { MagnetShroomPlant }, PuffShroom: { PuffShroomPlant }, SeaShroom: { SeaShroomPlant }, Peashooter: { PeashooterPlant: PeashooterBase }, BowlingBulb: { BowlingBulbPlant }, CoconutCannon: { CoconutCannonPlant }, TileTurnip: { TileTurnipPlant }, FumeShroom: { FumeShroomPlant }, KeyListener: { KeyListener }, KernelPult: { KernelPultPlant }, Projectiles: { PrjFunctions },
    CherryBomb: { CherryBombPlant }, GrapeShot: { GrapeShotPlant }, Jalapeno: { JalapenoPlant }, DoomShroom: { DoomShroomPlant }, ChillyPepper: { ChillyPepperPlant },
    ExplodeONut: { ExplodeONutPlant }, PotatoMine: { PotatoMinePlant }, PotatoMinePrimal: { PotatoMinePrimalPlant }, Chomper: { ChomperPlant }, SnapPea: { SnapPeaPlant },
    Toadstool: { ToadstoolPlant }, ScaredyShroom: { ScaredyShroomPlant }, Torchwood: { TorchwoodPlant }, commonShot: { commonShot }, HypnoShroom: { HypnoShroomPlant },
    boomerang: { boomerang }, Spikeweed: { SpikeweedPlant }, Spikerock: { SpikerockPlant }, Iceweed: { IceweedPlant },
    GargantuarZombie: { GargantuarZombie, gargantuar }, PirateGargantuarZombie: { PirateGargantuarZombie }, IceageGargantuarZombie: { IceageGargantuarZombie },
    SkyGargantuarZombie: { SkyGargantuarZombie }, FutureGargantuarZombie: { FutureGargantuarZombie }, Tombs: { tombs: tombsApi },
    ModernNewspaperZombie: { ModernNewspaperZombieZombie }, KongfuBronzeZombie: { KongfuBronzeZombie }, KongfuBronzeStrongZombie: { KongfuBronzeStrongZombie },
    Armors: { armors, armorEnum }, NodePools: { NodePools },
  };

  function enterLevel() {
    zombiePool.length = 0; shotPool.length = 0; plantPool.length = 0; drops.length = 0; tombs.length = 0;
    cells.forEach((row) => row.forEach((c) => { c.plants = []; c.squareType = 0; c.lilypad = null; c.crackleCountdown = 0; c.tilesInSquare = []; c.indexPoint = 0; c.UIInGame.currentCF = null; c.vases = []; c.cart = null; c.rail = null; c.mold = null; c._tombStone = null; c._tombwaiting = false; }));
    FrontYard.CurrentLawn.DisabledLanes = [];
    FrontYard.CurrentLawnProps = { Gravestone: ['gravestone_egypt'] };
    UIInGame.component.paused = false; UIInGame.component.uiHidden = false; UIInGame.component.losses = 0; UIInGame.component.lostBy = null;
    LevelPlay.component = new levelController();
    SunCount.component = new SunCount();
    PlantFoodCount.component = new PlantFoodCount();
    PowerupFingers.component = new PowerupFingers();
    CoinCount.component = new CoinCount();
    Cards.component = new Cards();
    lanes.forEach((l) => { l.spawned = 0; l.mower = { launch() { l.mower = null; log('mower'); } }; });
    for (let i = 0; i < 3; i += 1) { const c = cells[i][8]; const t = { lIndexReal: i, cIndexReal: 8, dead: false, health: 700, toughness: 700, bodyRec: worldRect(1180, 130 + i * 110, 1230, 220 + i * 110), die() { t.dead = true; c.tombstone = null; const j = tombs.indexOf(t); if (j >= 0) tombs.splice(j, 1); } }; c.tombstone = t; tombs.push(t); }
  }
  function leaveLevel() { LevelPlay.component.node.isValid = false; }

  // Event channels for exercising Cherry's GP-Next adapters in the browser stand-in.
  function createGpNextHost() {
    const listeners = new Map(), statusTargets = new Map();
    let current = null, state = null;
    const table = { peashooter: { damage: 20 } };
    let backup = null;
    const channel = (name, callback) => {
      if (!listeners.has(name)) listeners.set(name, new Set());
      const set = listeners.get(name);
      set.add(callback);
      return () => set.delete(callback);
    };
    const send = (name, event) => {
      for (const callback of [...(listeners.get(name) ?? [])]) callback(event);
    };
    const capability = () => ({ available: true, coverage: 'partial', boundaries: [], uncovered: [] });
    const ctx = {
      runtime: { onDispose: (fn) => channel('dispose', fn) },
      game: {
        sessions: { getCapabilities: capability, current: () => current, watch: (fn) => channel('session', fn) },
        getState: () => state,
        watchState: (fn) => channel('state', fn),
      },
      clock: { isAvailable: () => true, onTick: (fn) => channel('clock', fn) },
      combat: {
        getNativeCapabilities: capability,
        watchDamage(fn, opts) {
          if (opts.origin !== 'native') throw new Error('Expected native damage options');
          return channel('damage', fn);
        },
      },
      entities: {
        list: () => [],
        watch: (_, fn) => channel('entity', fn),
        watchDeath: (fn) => channel('death', fn),
      },
      status: {
        watch(target, fn) {
          statusTargets.set(target.id, target);
          const off = channel('status:' + target.id, fn);
          return () => { statusTargets.delete(target.id); return off(); };
        },
      },
      impacts: { getCapabilities: capability, watch: (fn) => channel('impact', fn) },
      content: {
        getEntry: (_, id) => table[id],
        getTypeInfo: () => ({ kind: 'objects' }),
        hasBackup: () => backup !== null,
        setObjectsData(_, id, patch) {
          if (!table[id]) return null;
          backup ??= structuredClone(table);
          return Object.assign(table[id], patch);
        },
        restore() {
          if (!backup) return false;
          Object.assign(table, backup);
          backup = null;
          return true;
        },
      },
    };
    return {
      ctx, send, table, statusTargets,
      count: () => [...listeners.values()].reduce((count, set) => count + set.size, 0),
      session(type, details = {}) {
        current = type === 'ended' ? null : (details.session ?? current);
        send('session', { type, session: details.session ?? current, ...details });
      },
      state(next) { state = next; send('state', { type: 'changed', current: next }); },
    };
  }

  window.__mock = { createGpNextHost, shotPool, BowlingBulbPlant, CoconutCannonPlant, TileTurnipPlant, PuffShroomPlant, SeaShroomPlant, PeashooterPlant: PeashooterBase, CharacterManager, sceneLabels, booms, CherryBombPlant, GrapeShotPlant, JalapenoPlant, DoomShroomPlant, ChillyPepperPlant, PowerLilyPlant, ExplodeONutPlant, PotatoMinePlant, PotatoMinePrimalPlant, ChomperPlant, SnapPeaPlant, ToadstoolPlant, ScaredyShroomPlant, TorchwoodPlant, commonShot, boomerang, SpikeweedPlant, SpikerockPlant, IceweedPlant, GargantuarZombie, PirateGargantuarZombie, IceageGargantuarZombie, SkyGargantuarZombie, FutureGargantuarZombie, SupernovaGargantuarZombie, ZoybeanGargantuarZombie, KongfuBronzeZombie, KongfuBronzeStrongZombie, ModernNewspaperZombieZombie, SpecialAbilityZombie, PirateImpCannonZombie, SkyDropShipZombie, KongfuBronzeStatueZombie, EasterEggZombie, PirateBarrelZombie, ZombossMechZombie, gargantuar, armors, armorEnum, NodePools, prjCalls, PrjFunctions, KernelPultPlant, Square, calls, lanes, Armor, LnC, FrontYard, classes, Tomb, GridIcecube, director, cc, MODULES, SaveStore, LevelPlay, levelController, zombies, tombsApi, SunCount, PlantFoodCount, PowerupFingers, CoinCount, Sandbox: SandBoxLevelSettingWindow, CardUIUpper, Zombie, Plant, GarlicPlant, Damage, zombiePool, plantPool, tombs, drops, dropping, cells, Cards, CardFeature, UIInGame, VIEW, enterLevel, leaveLevel, canvasKeys: [] };

  // The engine "finishes loading" a moment after the page does, like the real game.
  setTimeout(() => {
    enterLevel();
    window.System = {
      async import(id) {
        if (id === 'cc') return cc;
        const m = id.match(/^chunks:\/\/\/_virtual\/(.+)\.ts$/);
        if (m && MODULES[m[1]]) return MODULES[m[1]];
        throw new Error('unknown module ' + id);
      },
    };
    let last = performance.now();
    const loop = (now) => { director.tick(Math.min(0.05, (now - last) / 1000)); last = now; draw(); requestAnimationFrame(loop); };
    requestAnimationFrame(loop);
  }, 700);

  function draw() {
    const cv = document.getElementById('GameCanvas'); const g = cv.getContext('2d');
    g.fillStyle = '#c9a45c'; g.fillRect(0, 0, cv.width, cv.height);
    for (let l = 0; l < 5; l += 1) for (let c = 0; c < 9; c += 1) { g.fillStyle = (l + c) % 2 ? '#d9b671' : '#cfa95f'; g.fillRect(430 + c * 88, 120 + l * 110, 88, 110); }
    g.font = '15px sans-serif'; g.textAlign = 'center';
    tombs.forEach((t, i) => { g.fillStyle = '#8b8b8b'; g.fillRect(1180, 130 + i * 110, 50, 90); });
    plantPool.forEach((p) => { const x = 474 + p.col * 88; const y = 175 + p.lane * 110; g.fillStyle = '#3f9b3a'; g.beginPath(); g.arc(x, y, 28, 0, 7); g.fill(); g.fillStyle = '#fff'; g.fillText(p.type.slice(0, 9), x, y + 46); });
    zombiePool.forEach((z) => { const x = zombieX(z); const y = 175 + z.lane * 110; g.fillStyle = z.hypnotized ? '#b063c9' : '#6f7f68'; g.fillRect(x - 20 * z.scale, y - 40 * z.scale, 40 * z.scale, 80 * z.scale); g.fillStyle = '#000'; g.fillText(z.Zombie_Type.slice(0, 10), x, y - 46); });
    g.fillStyle = '#000'; g.fillText('MOCK GAME (not PvZ2)  sun ' + (SunCount.component ? SunCount.component.CurrentValue : '-'), 800, 60);
  }
})();
