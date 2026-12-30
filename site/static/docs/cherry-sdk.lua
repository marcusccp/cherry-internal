---@meta
-- Cherry SDK for Lua Language Server. Add to your workspace library. Do not run.

---@alias EventName "battle.end"|"battle_end"|"battle.pause"|"battle.resume"|"battle.start"|"battle_start"|"cheats.change"|"cheats"|"combat.damage"|"combat.heal"|"entity.death"|"entity.health_changed"|"entity.remove"|"entity.spawn"|"game.ready"|"ready"|"input.key"|"kill"|"level.leave"|"level_leave"|"level.open"|"level_open"|"plant.placed"|"plant.removed"|"projectile.impact"|"projectile.spawn"|"resource.collected"|"session.change"|"session"|"status.applied"|"status.removed"|"status.updated"|"tick"|"wave.change"|"wave"|"zombie.spawn"
---@alias EffectName "food_rain"|"garg_party"|"horde"|"hypno_army"|"musical_chairs"|"quake"|"roll"|"roulette"|"sun_rain"|"thanos"
---@alias CheatKey "antiDebuff"|"autoChairs"|"autoCoin"|"autoGem"|"autoGraves"|"autoPlantfood"|"autoRoulette"|"autoSprout"|"autoSun"|"autoTicket"|"battleInfo"|"blackHole"|"bombFullScreen"|"braveScaredy"|"chainReaction"|"clickPower"|"coinMult"|"cooldownSpeed"|"countKOs"|"damageNumbers"|"dudBombs"|"electricNetwork"|"emptySlots"|"endlessJalapeno"|"espDistance"|"espLines"|"espNames"|"espPlant"|"espRainbow"|"espZombie"|"evolutionMode"|"extraShots"|"fireRate"|"fireShots"|"freePlant"|"freePowerups"|"freezeFrame"|"freezeWaves"|"freezeZombies"|"frenzySun"|"gameSpeed"|"giantPlants"|"graveOnDeath"|"greenSeconds"|"greenSpeed"|"homing"|"hpNumbers"|"hpNumbersOnly"|"hpPlant"|"hpTomb"|"hpZombie"|"hungryChomper"|"hypnoAura"|"hypnoOnBite"|"icyShots"|"icyThroughFire"|"ignoreHouse"|"immortalHypno"|"immortalPlants"|"impThrow"|"impType"|"infArmor"|"infNewspaper"|"infiniteCannon"|"infiniteChili"|"infiniteFood"|"infiniteHurrikale"|"infiniteMine"|"infiniteMowers"|"infinitePuff"|"infiniteShield"|"infiniteSquash"|"instantBlast"|"instantImitater"|"instantMagnet"|"instantPrimal"|"instantSunshroom"|"kernelButter"|"killStreaks"|"kingTorchwood"|"lockShovel"|"longEat"|"longPowerups"|"longPuff"|"mirrorLawn"|"necro"|"necroDelay"|"noCooldown"|"noFog"|"noLilyPads"|"noNaps"|"noWaits"|"noZombieSpecials"|"nuclearCherry"|"nuclearRadius"|"nutHealth"|"oneHit"|"oneHitBosses"|"pauseBoost"|"permaChill"|"permanentDoom"|"permanentLily"|"permanentTurnip"|"pierce"|"plantAnywhere"|"plantFill"|"plantSpeed"|"poisonPlants"|"potatoBosses"|"potatoEvery"|"potatoRadius"|"potatoSeconds"|"primalRadius"|"projectile"|"rageMode"|"randomArmor"|"rechargeTimers"|"redBosses"|"redIndicator"|"redLight"|"redRandom"|"redSeconds"|"replaceZombies"|"reverseShooter"|"rouletteSeconds"|"russianRoulette"|"shotsHurtPlants"|"shuffleSeeds"|"spikeSlow"|"strongBlover"|"sunMult"|"superMagnet"|"superTorchwood"|"unlimitedBulbs"|"unlimitedPlantFood"|"unlimitedSun"|"vampirePlants"|"vaseXray"|"zombieDamageTaken"|"zombieGod"|"zombieHealth"|"zombieMoonwalk"|"zombieRain"|"zombieSpeed"
---@alias CheatValue boolean|number|string
---@alias StorageKey string
---@alias JSON nil|boolean|number|string|table
---@alias UiAnchor "top_left"|"top_right"|"bottom_left"|"bottom_right"|"top_center"|"bottom_center"|"center"
---@alias CapabilityName "actions.await"|"assets.local"|"board.read"|"clock.game"|"combat.native"|"content.mutate"|"content.read"|"content.register"|"events.combat"|"events.entities"|"events.input"|"events.projectiles"|"events.status"|"extensions.commands"|"extensions.events"|"extensions.gamemodes"|"extensions.modules"|"extensions.packages"|"extensions.scopes"|"extensions.services"|"extensions.state"|"gameplay.modifiers"|"hud.text"|"locale.i18n"|"profile.metrics"|"render.2d"|"render.immediate"|"replay.observe"|"session.exact"|"session.watch"|"task.scheduler"|"ui.find"|"ui.section"|"ui.window"

---time: number (game seconds), wave: integer (currentWave + 1, clamped), waves: integer, zombies: integer (enemies), plants: integer, kos: integer. Counts omit displayed previews. KOs depend on enabled counters.
---@class Battle
local Battle = {}

---lanes, columns: integer, id: number?, name: string, disabled: boolean[]. Row r uses disabled[r+1].
---@class Lawn
local Lawn = {}

---id: number, name: string. Use the ID, not the position.
---@class LawnChoice
local LawnChoice = {}

---lanes, columns: integer, disabled: boolean[], name: string, cells: Occupant[][]. Cell (r,c) is cells[r*columns+c+1]. Each Occupant has name: string and kind: "plant" or "zombie". Includes friendly zombies.
---@class Grid
local Grid = {}

---id: integer, type, name: string, lane, col: integer?, hp, max_hp: number. Read-only live fields. ID stays readable after invalidation.
---@class Plant
---@field id integer
---@field type string
---@field name string
---@field lane integer?
---@field col integer?
---@field hp number
---@field max_hp number
local Plant = {}

---Dig up this plant.
---@return true
function Plant:dig() end

---Same data fields as Plant plus x, y: number?, armor, max_armor: number, is_boss, friendly, reversed: boolean. Fields follow the underlying entity and can be nil.
---@class Zombie
---@field id integer
---@field type string
---@field name string
---@field lane integer?
---@field col integer?
---@field x number?
---@field y number?
---@field hp number
---@field max_hp number
---@field armor number
---@field max_armor number
---@field is_boss boolean
---@field friendly boolean
---@field reversed boolean
local Zombie = {}

---Deal lethal ash damage with playDie fallback. No boss exclusion in this adapter.
---@return true
function Zombie:kill() end

---Remove without drops and fade when supported. Skips bosses.
---@return true
function Zombie:vanish() end

---Apply game zombie damage, optionally bypassing armor.
---@param amount number number 0–1000000000
---@param ignore_armor? boolean
---@return true
function Zombie:damage(amount, ignore_armor) end

---Request freeze using the game duration argument. Game immunities still apply.
---@param sec? number
---@return true
function Zombie:freeze(sec) end

---Request chill using the game duration argument. Game immunities still apply.
---@param sec? number
---@return true
function Zombie:chill(sec) end

---Request butter using the game duration argument. Game immunities still apply.
---@param sec? number
---@return true
function Zombie:butter(sec) end

---Mark a non-boss as friendly.
---@return true
function Zombie:hypnotize() end

---Set reversed movement on a non-boss.
---@param on? boolean
---@return true
function Zombie:reverse(on) end

---Move a non-boss to an enabled row with transition argument 0.5.
---@param lane integer integer 0–lanes−1
---@return true
function Zombie:set_lane(lane) end

---Scale relative to original magnitude, preserving sign. Skips bosses and missing scales.
---@param factor number number 0.1–10
---@return true
function Zombie:set_scale(factor) end

---Throw off existing armor on a non-boss.
---@return true
function Zombie:strip_armor() end

---Toss a non-boss away.
---@return true
function Zombie:toss() end

---Blow a non-boss away.
---@return true
function Zombie:blow() end

---lane?: enabled 0-based integer, count?: integer 1–60 = 1, friendly?, moonwalk?, every_lane?: boolean = false, delay?: number 0–60000 ms = 120. every_lane takes precedence but a supplied lane is still checked.
---@class SpawnOptions
local SpawnOptions = {}

---lane?: enabled 0-based integer, col?: 0-based integer. Only these two coordinates select the placement region.
---@class PlantOptions
local PlantOptions = {}

---available: boolean, status: "available" | "unsupported", provider: "cherry" | "page" | "gpnext" | "none", reason: string.
---@class CapabilityInfo
---@field available boolean
---@field status "available"|"unsupported"|"conditional"
---@field provider string
---@field reason string
local CapabilityInfo = {}

---id: string?, seq: integer, phase: "none" | "preparing" | "playing" | "paused" | "ended", source: "page", level_name: nil (unverified on page adapter), lawn_name: string?, wave: integer?, waves: integer?, wave_origin: "page_display" | "unknown", time: number?, paused: boolean, outcome: "unknown", end_reason: "left" | "replaced" | "ended" | nil.
---@class SessionSnapshot
---@field id? string
---@field seq integer
---@field phase "none"|"preparing"|"playing"|"paused"|"ended"
---@field source string
---@field level_name? string
---@field lawn_name? string
---@field wave? integer
---@field waves? integer
---@field wave_origin string
---@field time? number
---@field paused boolean
---@field outcome string
---@field end_reason? string
local SessionSnapshot = {}

---kind: "initial" | "entered" | "started" | "paused" | "resumed" | "wave" | "progress" | "ended", snapshot: SessionSnapshot (for cherry.on("session")), previous_wave?: integer?, wave?: integer?.
---@class SessionEvent
---@field kind "initial"|"entered"|"started"|"paused"|"resumed"|"wave"|"progress"|"ended"
---@field snapshot? SessionSnapshot
---@field previous_wave? integer
---@field wave? integer
local SessionEvent = {}

---tip?: string (max 240), bind?: boolean, bind_default?: string (non-safety key), bind_mode?: "toggle" | "hold".
---@class SwitchOptions
---@field tip? string
---@field bind? boolean
---@field bind_default? string
---@field bind_mode? "toggle"|"hold"
local SwitchOptions = {}

---min: number, max: number (min < max), step?: number = 1, default?: number = min, suffix?: string (max 12), tip?: string (max 240).
---@class SliderOptions
---@field min number
---@field max number
---@field step? number
---@field default? number
---@field suffix? string
---@field tip? string
local SliderOptions = {}

---style?: "default" | "accent" | "danger", confirm?: boolean, tip?: string (max 240), bind?: boolean, bind_default?: string (non-safety key).
---@class ButtonOptions
---@field style? "default"|"accent"|"danger"
---@field confirm? boolean
---@field tip? string
---@field bind? boolean
---@field bind_default? string
local ButtonOptions = {}

---visible?: boolean = true, open?: boolean = true, width?: number (200..480 = 250), max_height?: number (140..640 = 440), anchor?: UiAnchor = "top_left", toggle_key?: string (non-safety key).
---@class WindowOptions
---@field visible? boolean
---@field open? boolean
---@field width? number
---@field max_height? number
---@field anchor? UiAnchor
---@field toggle_key? string
local WindowOptions = {}

---title?: string (max 60), text?: string (max 1024), anchor?: UiAnchor = "top_left", color?: string (#rrggbb), visible?: boolean = true.
---@class HudTextOptions
---@field title? string
---@field text? string
---@field anchor? UiAnchor
---@field color? string
---@field visible? boolean
local HudTextOptions = {}

---ok: boolean, requested, succeeded, skipped, failed: integer, reason: string?, cancelled: boolean.
---@class ActionResult
---@field ok boolean
---@field requested integer
---@field succeeded integer
---@field skipped integer
---@field failed integer
---@field reason? string
---@field cancelled boolean
local ActionResult = {}

---lane, col: integer, disabled: boolean, square_type: integer? (verify 0.16.44), plants: Plant[], zombies: Zombie[], has_tomb: boolean | nil (nil when TombPool unavailable), world_x, world_y: number?.
---@class BoardCell
---@field lane integer
---@field col integer
---@field disabled boolean
---@field square_type? integer
---@field plants Plant[]
---@field zombies Zombie[]
---@field has_tomb? boolean
---@field world_x? number
---@field world_y? number
local BoardCell = {}

---lane: integer, disabled: boolean, enemies, friendly, bosses, plants: integer, total_hp, total_armor: number, front_x: number?, threat_score: number.
---@class LaneSummary
---@field lane integer
---@field disabled boolean
---@field enemies integer
---@field friendly integer
---@field bosses integer
---@field plants integer
---@field total_hp number
---@field total_armor number
---@field front_x? number
---@field threat_score number
local LaneSummary = {}

---generation, uptime_ms, instructions_total, instructions_window, bridge_calls, events_handled, event_queue_peak, render_layers, render_cmds, render_replay_ms, active_timers, active_listeners.
---@class ProfileStats
local ProfileStats = {}

---id, name, version, author: string?, requires: string[], library: boolean.
---@class ScriptMeta
---@field id? string
---@field name? string
---@field version? string
---@field author? string
---@field requires string[]
---@field library boolean
local ScriptMeta = {}

---Call the subscription or use :unsubscribe() to stop receiving events.
---@class Subscription
---@overload fun():boolean
local Subscription = {}

---Stop receiving events. Calling the subscription directly has the same effect.
---@return boolean
function Subscription:unsubscribe() end

---Remove this listener. You can also call :unsubscribe().
---@return boolean
function Subscription:dispose() end

---Check whether this subscription can still receive events.
---@return boolean
function Subscription:active() end

---Stop delivering events without removing the listener.
---@return boolean
function Subscription:pause() end

---Start delivering events to a paused listener again.
---@return boolean
function Subscription:resume() end

---Check whether a listener is paused.
---@return boolean
function Subscription:paused() end

---Remove the listener after its next event.
---@return boolean
function Subscription:once() end

---An extension with its own settings, keybinds and enabled state.
---@class Module
local Module = {}

---Read the stable ID used to look up this module.
---@return string
function Module:id() end

---Read the name, author and other details of the module.
---@return ModuleDescriptor?
function Module:meta() end

---Check whether the module is enabled.
---@return boolean
function Module:is_enabled() end

---Enable this module and its listeners.
---@return boolean, string?
function Module:enable() end

---Disable this module and release its active resources.
---@return boolean, string?
function Module:disable() end

---With no arguments, toggle the extension itself. Pass a setting ID and label to create a saved switch.
---@overload fun(self:Module,id_or_label:string,label_or_default?:string|boolean,default_or_opts?:boolean|table,opts?:table):any
---@return UiControl|boolean, string?
function Module:toggle() end

---Listen for a game event or for enable, disable, unload or settings_changed. An enable listener runs immediately on an enabled module unless initial is false.
---@param event string
---@param fn_or_opts function|table
---@param opts_or_fn? table|function table | function
---@return Subscription
function Module:on(event, fn_or_opts, opts_or_fn) end

---Pass a keyboard code. With a callback, the key runs it while the module is enabled. Without one, the key toggles the module.
---@param key_or_spec string|{ key?: string, code?: string } string | { key?: string, code?: string }
---@param fn? function
---@return Subscription
function Module:bind(key_or_spec, fn) end

---Get the scope that owns this module’s resources while it’s enabled.
---@return Scope
function Module:scope() end

---Restore the default values of this extension’s settings.
---@return boolean
function Module:reset_settings() end

---Read a saved setting by ID. Changing the label leaves its ID intact.
---@param setting_id string
---@return any
function Module:get(setting_id) end

---Change the value of one setting by ID.
---@param setting_id string
---@param value any
---@return any
function Module:set(setting_id, value) end

---Read this module’s settings.
---@return table<string, any>
function Module:settings() end

---Add a persisted switch. Omit the ID to derive it from the label.
---@param id_or_label string
---@param label_or_default? string|boolean string | boolean
---@param default_or_opts? boolean|table boolean | table
---@param opts? table tip?, bind?, bind_default?, bind_mode?
---@return UiControl
function Module:checkbox(id_or_label, label_or_default, default_or_opts, opts) end

---Add a bounded number setting.
---@param id_or_label string
---@param label_or_opts string|table|number string | table | number
---@param opts? table min, max, default?, step?, suffix?, tip?
---@return UiControl
function Module:slider(id_or_label, label_or_opts, opts) end

---Offer a single choice from a list.
---@param id_or_label string
---@param ... any
---@return UiControl
function Module:combo(id_or_label, ...) end

---Let the player choose one item from a dropdown.
---@param id_or_label string
---@param ... any
---@return UiControl
function Module:dropdown(id_or_label, ...) end

---Let the player select several options.
---@param id_or_label string
---@param ... any
---@return UiControl
function Module:multi_combo(id_or_label, ...) end

---Add a color picker.
---@param id_or_label string
---@param ... any
---@return UiControl
function Module:color(id_or_label, ...) end

---Add a configurable keyboard shortcut.
---@param id_or_label string
---@param ... any
---@return UiKeybind
function Module:keybind(id_or_label, ...) end

---Add a text field. With an explicit ID, include a default or nil after the label.
---@param id_or_label string
---@param ... any
---@return UiControl
function Module:text(id_or_label, ...) end

---Add a numeric input.
---@param id_or_label string
---@param opts? table
---@return UiControl
function Module:number(id_or_label, opts) end

---Add a list that the player can filter by typing.
---@param id_or_label string
---@param opts table
---@return UiControl
function Module:searchable_combo(id_or_label, opts) end

---Show progress toward a goal.
---@param id_or_label string
---@param opts? table
---@return UiControl
function Module:progress(id_or_label, opts) end

---Display rows of data. Use :set_rows() to refresh them.
---@param id_or_label string
---@param opts table
---@return UiTable
function Module:table(id_or_label, opts) end

---Show nested items. Use :set_nodes() when the items change.
---@param id_or_label string
---@param opts table
---@return UiTree
function Module:tree(id_or_label, opts) end

---Display artwork bundled with Cherry.
---@param id_or_label string
---@param opts table
---@return UiControl
function Module:image(id_or_label, opts) end

---Run a callback when the player clicks the button.
---@param label string
---@param fn function
---@param opts? table tip?, style?, confirm?, bind?, bind_default?, bind_mode?, collapsed?
---@return UiButton
function Module:button(label, fn, opts) end

---Add a heading for the next set of controls.
---@param title string
---@param opts? table collapsed?
---@return Module
function Module:section(title, opts) end

---Group related settings together.
---@param title string
---@param opts? table collapsed?
---@return Module
function Module:group(title, opts) end

---A live plant or zombie. Check :is_valid() after waiting.
---@class Entity
local Entity = {}

---Read a copy of one group of values, such as health or position. Returns nil if the entity lacks it.
---@param name string
---@return table?
function Entity:component(name) end

---Read a copy of every component on this entity.
---@return table<string, table>
function Entity:components() end

---Check whether an entity has a component.
---@param name string
---@return boolean
function Entity:has_component(name) end

---Copy the entity’s current values. The copy does not change later.
---@return table
function Entity:snapshot() end

---Run a function when a property or component changes.
---@param property string
---@param fn function
---@return Subscription
function Entity:on_change(property, fn) end

---Run a function when the entity leaves the lawn. It receives the ID and the last snapshot.
---@param fn function
---@return Subscription
function Entity:on_destroy(fn) end

---Convert an older plant or zombie handle to one with method access.
---@return Entity
function Entity:as_entity() end

---Get the entity ID.
---@return integer
function Entity:id() end

---Read the entity kind, such as plant or zombie.
---@return "plant"|"zombie"
function Entity:kind() end

---Read the entity’s type identifier.
---@return string
function Entity:type() end

---Read the entity’s name.
---@return string
function Entity:name() end

---Read the team this entity currently belongs to.
---@return "plant"|"zombie"
function Entity:team() end

---Check whether the entity is a boss.
---@return boolean
function Entity:is_boss() end

---Check whether the entity is friendly.
---@return boolean
function Entity:is_friendly() end

---Check whether the entity has reversed direction.
---@return boolean
function Entity:is_reversed() end

---Check whether the entity is alive.
---@return boolean
function Entity:is_alive() end

---Read the entity’s current health.
---@return number
function Entity:health() end

---Read the entity’s armor.
---@return number|false
function Entity:armor() end

---Read the world position.
---@return { x: number, y: number }?
function Entity:position() end

---Read the position on screen.
---@return { x: number, y: number }?
function Entity:screen_pos() end

---Read the lane number. The top lane is 0.
---@return integer?
function Entity:lane() end

---Read the column number. The first column is 0.
---@return integer?
function Entity:col() end

---Find the cell occupied by this entity.
---@return { lane: integer, col: integer }?
function Entity:cell() end

---Read velocity sampled across game ticks.
---@return { x: number, y: number }?
function Entity:velocity() end

---Read the movement speed.
---@return number?
function Entity:speed() end

---Measure the distance to another target.
---@param target Entity|{ x: number, y: number } Entity | { x: number, y: number }
---@return number?
function Entity:distance_to(target) end

---List active effects.
---@return table<string, number>
function Entity:effects() end

---Check whether a named effect is active.
---@param name string
---@return boolean
function Entity:has_effect(name) end

---Read timed effects, poison a zombie, stun an entity or feed a plant.
---@param dps? number
---@param seconds? number
---@return boolean
function Entity:poison(dps, seconds) end

---Read timed effects, poison a zombie, stun an entity or feed a plant.
---@param seconds? number
---@return boolean
function Entity:stun(seconds) end

---Read timed effects, poison a zombie, stun an entity or feed a plant.
---@return boolean
function Entity:feed() end

---Check that the handle still points to an entity. Check again after waiting.
---@return boolean
function Entity:is_valid() end

---Check whether a handle is still live.
---@return boolean
function Entity:isvalid() end

---Heal an entity, or heal it fully when no amount is given.
---@param amount? number
---@return boolean
function Entity:heal(amount) end

---A group of resources released in reverse order.
---@class Scope
local Scope = {}

---Give this scope a resource or cleanup function to release.
---@param disposable_or_fn any
---@return any
function Scope:add(disposable_or_fn) end

---Add a callback to run when this scope closes.
---@param fn function
---@return function
function Scope:defer(fn) end

---Run a function with this scope as the owner of its resources.
---@param fn function
---@param ... any
---@return any...
function Scope:run(fn, ...) end

---Release the resources in reverse order of registration.
---@return boolean
function Scope:dispose() end

---Own resources, run with scope ownership or dispose in reverse order.
---@return boolean
function Scope:clean() end

---Check whether this scope is still open.
---@return boolean
function Scope:active() end

---Count the resources owned by this scope.
---@return integer
function Scope:count() end

---Chain filters and then read the results with :collect(), :first() or :count().
---@class EntityQuery
local EntityQuery = {}

---Run functions when entities start or stop matching a query, or change while they match.
---@param callbacks table
---@return Subscription
function EntityQuery:watch(callbacks) end

---Find the match closest to an entity or a point. The second result is the distance.
---@param entity_or_pos Entity|{ x: number, y: number } Entity | { x: number, y: number }
---@return Entity?
function EntityQuery:closest_to(entity_or_pos) end

---Sort the matches into groups by a property or a function’s result.
---@param key_or_fn string|fun(entity: Entity): any string | fun(entity: Entity): any
---@return table<any, Entity[]>
function EntityQuery:group_by(key_or_fn) end

---Add up a number from every match.
---@param key_or_fn string|fun(entity: Entity): number? string | fun(entity: Entity): number?
---@return number
function EntityQuery:sum(key_or_fn) end

---Average a number across the matches. Returns nil if no match has one.
---@param key_or_fn string|fun(entity: Entity): number? string | fun(entity: Entity): number?
---@return number?
function EntityQuery:average(key_or_fn) end

---Find the lowest number among the matches.
---@param key_or_fn string|fun(entity: Entity): number? string | fun(entity: Entity): number?
---@return number?
function EntityQuery:min(key_or_fn) end

---Find the highest number among the matches.
---@param key_or_fn string|fun(entity: Entity): number? string | fun(entity: Entity): number?
---@return number?
function EntityQuery:max(key_or_fn) end

---Pick a random match. Pass a generator from cherry.random.new to repeat the same picks.
---@param rng? Rng
---@return Entity?
function EntityQuery:random(rng) end

---Keep the first match for each value of a property or function.
---@param key_or_fn string|fun(entity: Entity): any string | fun(entity: Entity): any
---@return EntityQuery
function EntityQuery:distinct(key_or_fn) end

---Keep only living entities.
---@return EntityQuery
function EntityQuery:alive() end

---Keep a single kind of entity, such as plant or zombie.
---@param kind "plant"|"zombie" "plant" | "zombie"
---@return EntityQuery
function EntityQuery:kind(kind) end

---Keep a single type, such as peashooter.
---@param type string
---@return EntityQuery
function EntityQuery:type(type) end

---Keep entities in one lane. Use 0 for the top lane.
---@param lane integer
---@return EntityQuery
function EntityQuery:lane(lane) end

---Keep entities in one column. Use 0 for the first column.
---@param col integer
---@return EntityQuery
function EntityQuery:col(col) end

---Keep entities on a particular team.
---@param team "plant"|"zombie" "plant" | "zombie"
---@return EntityQuery
function EntityQuery:team(team) end

---Keep bosses only.
---@return EntityQuery
function EntityQuery:boss() end

---Keep friendly entities.
---@return EntityQuery
function EntityQuery:friendly() end

---Keep matches inside a circle in world coordinates.
---@param x number
---@param y number
---@param r number
---@return EntityQuery
function EntityQuery:within_radius(x, y, r) end

---Keep matches inside a rectangle in world coordinates.
---@param x1 number
---@param y1 number
---@param x2 number
---@param y2 number
---@return EntityQuery
function EntityQuery:within_area(x1, y1, x2, y2) end

---Keep each match for which your callback returns true.
---@param fn function
---@return EntityQuery
function EntityQuery:where(fn) end

---Keep the matches that pass your predicate.
---@param fn function
---@return EntityQuery
function EntityQuery:filter(fn) end

---Transform each match with a function.
---@param fn function
---@return EntityQuery
function EntityQuery:map(fn) end

---Order two matches at a time with your comparison function.
---@param fn function
---@return EntityQuery
function EntityQuery:sort(fn) end

---Order matches by a field. Pass true for descending order.
---@param key string
---@param desc? boolean
---@return EntityQuery
function EntityQuery:sort_by(key, desc) end

---Find the closest match to a world position.
---@param x number
---@param y number
---@return Entity?, number?
function EntityQuery:nearest(x, y) end

---Find the match farthest from a world position.
---@param x number
---@param y number
---@return Entity?, number?
function EntityQuery:farthest(x, y) end

---Get the first matching entity, or nil if there are no matches.
---@return Entity|nil
function EntityQuery:first() end

---Get the last matching entity, or nil if there are no matches.
---@return Entity|nil
function EntityQuery:last() end

---Count the matches without collecting the list.
---@return integer
function EntityQuery:count() end

---Check whether at least one match passes the condition.
---@param fn? function
---@return boolean
function EntityQuery:any(fn) end

---Check whether every match passes the condition.
---@param fn? function
---@return boolean
function EntityQuery:all(fn) end

---Call a function once per match.
---@param fn function
function EntityQuery:each(fn) end

---Keep at most n matches.
---@param n integer
---@return EntityQuery
function EntityQuery:limit(n) end

---Return the matches as a Lua list.
---@return table
function EntityQuery:collect() end

---A value you can read, change and observe.
---@class State
local State = {}

---Read the current value.
---@return any
function State:get() end

---Replace the value and notify listeners when it changes.
---@param value any
---@return any
function State:set(value) end

---Pass a function that takes the current value and returns the next one.
---@param fn function
---@return any
function State:update(fn) end

---Restore the initial value.
---@return any
function State:reset() end

---Connect a state value to a UI control.
---@param control UiControl
---@return Subscription
function State:bind(control) end

---Observe changes as (value, previous).
---@param fn function
---@return Subscription
function State:subscribe(fn) end

---Observe changes as (value, previous).
---@param fn function
---@return Subscription
function State:on_change(fn) end

---Observe changes as (value, previous).
---@param fn_or_sub function|Subscription
---@return boolean
function State:unsubscribe(fn_or_sub) end

---A value derived from other state.
---@class Computed
local Computed = {}

---Read the current result of the calculation.
---@return any
function Computed:get() end

---Read, observe or dispose a computed value.
---@param fn function
---@return Subscription
function Computed:subscribe(fn) end

---Read, observe or dispose a computed value.
---@param fn function
---@return Subscription
function Computed:on_change(fn) end

---Read, observe or dispose a computed value.
---@param fn_or_sub function|Subscription
---@return boolean
function Computed:unsubscribe(fn_or_sub) end

---Stop tracking changes in the source values.
---@return boolean
function Computed:dispose() end

---A local challenge with objectives, a score and a lifecycle.
---@class GameMode
local GameMode = {}

---Read current game mode metadata, score, wave, result and objectives.
---@return string
function GameMode:id() end

---Read current game mode metadata, score, wave, result and objectives.
---@return table?
function GameMode:meta() end

---Read current game mode metadata, score, wave, result and objectives.
---@return boolean
function GameMode:is_active() end

---Read current game mode metadata, score, wave, result and objectives.
---@return { active: boolean, score: number, wave: integer, wave_count: integer?, result: string?, objectives: table[] }
function GameMode:state() end

---Listen for a mode phase. A wave callback receives the current wave and the total wave count.
---@param phase string start, wave, finish, tick, objective
---@param fn function
---@return Subscription
function GameMode:on(phase, fn) end

---Start this mode. Pass starting_sun to set its initial sun.
---@param opts? table starting_sun?
---@return boolean, string?
function GameMode:start(opts) end

---Stop the mode and release its temporary overrides.
---@param reason? string
---@return boolean
function GameMode:stop(reason) end

---End the challenge with a result and release its temporary overrides.
---@param result? string
---@return boolean
function GameMode:finish(result) end

---Read the current score.
---@return number
function GameMode:score() end

---Replace the current score.
---@param n number
---@return number
function GameMode:set_score(n) end

---Add points to the current score. Use a negative number to subtract points.
---@param delta number
---@return number
function GameMode:add_score(delta) end

---Show a short goal for this run.
---@param text_or_table string|table string | table
---@return table
function GameMode:set_objective(text_or_table) end

---Read the objectives for this run.
---@return table[]
function GameMode:objectives() end

---Apply a setting override until the mode ends.
---@param spec table key, value
---@return boolean
function GameMode:add_modifier(spec) end

---Pass an allow list or a deny list of plants for this mode.
---@param spec table allow?, deny?
---@return boolean
function GameMode:restrict_plants(spec) end

---id: string, kind: "image", "json" or "text", bytes: integer, refs: integer, builtin: boolean, ref, src, data: string?. Pass the ID to other asset functions.
---@class AssetDescriptor
---@field id string
---@field kind "image"|"json"|"text"
---@field bytes integer
---@field refs integer
---@field builtin boolean
---@field ref? string
---@field src? string
---@field data? string
local AssetDescriptor = {}

---id, name, version, author, description, category, icon: string, enabled: boolean, priority: number, dependencies: table, missing_deps, capabilities: string[], error: string?.
---@class ModuleDescriptor
---@field script_id string
---@field id string
---@field name string
---@field version string
---@field author string
---@field description string
---@field category string
---@field icon string
---@field enabled boolean
---@field priority number
---@field dependencies table[]
---@field missing_deps string[]
---@field capabilities string[]
---@field error? string
local ModuleDescriptor = {}

---width, height, dpr, time, dt, fps, scale: number.
---@class RenderFrame
---@field width number
---@field height number
---@field dpr number
---@field time number
---@field dt number
---@field fps number
---@field scale number
local RenderFrame = {}

---A running recording. Read its size or stop it.
---@class Recorder
local Recorder = {}

---Stop this recording and get a summary.
---@return ReplaySummary
function Recorder:stop() end

---Check whether this recording is still running.
---@return boolean
function Recorder:active() end

---Count the events recorded so far.
---@return integer
function Recorder:count() end

---Read the size of the recording in bytes.
---@return integer
function Recorder:bytes() end

---A recording being played back. Pause, resume or stop it.
---@class Playback
local Playback = {}

---Stop playback.
---@return boolean
function Playback:stop() end

---Pause playback.
---@return boolean
function Playback:pause() end

---Continue paused playback.
---@return boolean
function Playback:resume() end

---Check whether playback is still running.
---@return boolean
function Playback:active() end

---event, origin: string, time_ms: number, snapshot: table with battle and entities.
---@class ReplayEvent
---@field event string
---@field origin string
---@field time_ms number
---@field snapshot table
local ReplayEvent = {}

---events, bytes: integer, duration_ms: number.
---@class ReplaySummary
---@field events integer
---@field bytes integer
---@field duration_ms number
---@field observation_only boolean
---@field deterministic_simulation boolean
local ReplaySummary = {}

---ok: boolean, count: integer, duration_ms: number, error: string?.
---@class ReplayLoadResult
---@field ok boolean
---@field count integer
---@field duration_ms number
---@field error? string
local ReplayLoadResult = {}

---index: integer, time_ms: number, event: table?, snapshot: table with battle and entities.
---@class ReplaySeekResult
---@field index integer
---@field time_ms number
---@field event? table
---@field observation_only boolean
---@field snapshot table
local ReplaySeekResult = {}

---id: string?, wave, waves: integer?, kills: integer, damage_dealt, damage_taken: number, plants_placed, resources_collected: integer, elapsed: number, paused: boolean, outcome: string.
---@class SessionStats
---@field id? string
---@field wave? integer
---@field waves? integer
---@field kills integer
---@field damage_dealt number
---@field damage_taken number
---@field plants_placed integer
---@field resources_collected integer
---@field elapsed number
---@field paused boolean
---@field origin "native"|"sampled"
---@field source "page"|"gpnext"
---@field outcome string
local SessionStats = {}

---event, origin, phase: string, timestamp: integer.
---@class EventHistoryRow
---@field event string
---@field origin string
---@field phase string
---@field timestamp integer
local EventHistoryRow = {}

---event: string, id: integer, priority: number, group, phase: string?, once, paused: boolean, calls: integer.
---@class ListenerInfo
---@field event string
---@field id integer
---@field priority number
---@field group? string
---@field phase? string
---@field once boolean
---@field paused boolean
---@field calls integer
local ListenerInfo = {}

---name, canonical: string, alias_of: string?, phases: string[], origin: string, available: boolean, fields: string[].
---@class EventSchema
---@field name string
---@field canonical string
---@field alias_of? string
---@field phases string[]
---@field origin "native"|"hook"|"sampled"
---@field available boolean
---@field fields string[]
local EventSchema = {}

---name, signature, description, group: string, params: string[], returns: string?, options: table, capabilities: string[], example: string?.
---@class SdkDoc
---@field name string
---@field signature string
---@field description string
---@field group string
---@field params string[]
---@field returns? string
---@field options table
---@field capabilities string[]
---@field example? string
local SdkDoc = {}

---@class WaveInfo
---@field wave integer
---@field waves integer
local WaveInfo = {}

---@class Vec2
---@field x number
---@field y number
local Vec2 = {}

---Rotate, compare, project or reflect 2D vectors.
---@return Vec2
function Vec2:perp() end

---Rotate, compare, project or reflect 2D vectors.
---@param rad number
---@return Vec2
function Vec2:rotate(rad) end

---Rotate, compare, project or reflect 2D vectors.
---@return number
function Vec2:angle() end

---Rotate, compare, project or reflect 2D vectors.
---@param other Vec2
---@return number
function Vec2:angle_to(other) end

---Rotate, compare, project or reflect 2D vectors.
---@param other Vec2
---@return Vec2
function Vec2:project(other) end

---Rotate, compare, project or reflect 2D vectors.
---@param normal Vec2
---@return Vec2
function Vec2:reflect(normal) end

---Rotate, compare, project or reflect 2D vectors.
---@param max_len number
---@return Vec2
function Vec2:clamp_len(max_len) end

---Round components, compare with a tolerance or return x and y.
---@return Vec2
function Vec2:floor() end

---Round components, compare with a tolerance or return x and y.
---@return Vec2
function Vec2:ceil() end

---Round components, compare with a tolerance or return x and y.
---@return Vec2
function Vec2:round() end

---Round components, compare with a tolerance or return x and y.
---@param other Vec2
---@param eps? number
---@return boolean
function Vec2:approx_eq(other, eps) end

---Round components, compare with a tolerance or return x and y.
---@return number, number
function Vec2:unpack() end

---Methods on Vec2 values.
---@param o Vec2
---@return Vec2
function Vec2:add(o) end

---Methods on Vec2 values.
---@param o Vec2
---@return Vec2
function Vec2:sub(o) end

---Methods on Vec2 values.
---@param s number
---@return Vec2
function Vec2:mul(s) end

---Methods on Vec2 values.
---@param s number
---@return Vec2
function Vec2:div(s) end

---Methods on Vec2 values.
---@return number
function Vec2:len() end

---Methods on Vec2 values.
---@return number
function Vec2:len2() end

---Methods on Vec2 values.
---@return Vec2
function Vec2:norm() end

---Methods on Vec2 values.
---@param o Vec2
---@return number
function Vec2:dot(o) end

---Methods on Vec2 values.
---@param o Vec2
---@return number
function Vec2:dist(o) end

---Methods on Vec2 values.
---@param o Vec2
---@param t number
---@return Vec2
function Vec2:lerp(o, t) end

---@class Color
---@field r number
---@field g number
---@field b number
---@field a number
local Color = {}

---Methods on Color values.
---@param a number
---@return Color
function Color:with_alpha(a) end

---Methods on Color values.
---@param o Color
---@param t number
---@return Color
function Color:lerp(o, t) end

---Methods on Color values.
---@param o Color
---@param t number
---@return Color
function Color:mix(o, t) end

---Methods on Color values.
---@param f number
---@return Color
function Color:darken(f) end

---Methods on Color values.
---@param f number
---@return Color
function Color:lighten(f) end

---Methods on Color values.
---@return string
function Color:to_hex() end

---Methods on Color values.
---@return string
function Color:to_css() end

---Methods on Color values.
---@return number, number, number, number
function Color:to_hsl() end

---@class LayerOptions
local LayerOptions = {}

---@class Task
local Task = {}

---Cancel a task handle or check whether it is still scheduled or running. task.cancel accepts either a task ID or a handle.
---@return boolean
function Task:cancel() end

---Cancel a task handle or check whether it is still scheduled or running. task.cancel accepts either a task ID or a handle.
---@return boolean
function Task:active() end

---@class DamageEvent
local DamageEvent = {}

---Replace the amount of damage before a hit is applied.
---@param amount number
---@return boolean
function DamageEvent:set_damage(amount) end

---Cancel a hit during the before phase of combat.damage.
---@return boolean
function DamageEvent:cancel() end

---@class Command
local Command = {}

---Unregister this command.
---@return boolean
function Command:remove() end

---@class Rng
local Rng = {}

---Restart this generator with a seed.
---@param n number
---@return Rng
function Rng:seed(n) end

---Pick a decimal value in a range.
---@param min? number
---@param max? number
---@return number
function Rng:float(min, max) end

---Pick an integer in a range.
---@param min integer
---@param max integer
---@return integer
function Rng:int(min, max) end

---Pick true or false using an optional probability.
---@param p? number
---@return boolean
function Rng:bool(p) end

---Check a random outcome with probability p.
---@param p number
---@return boolean
function Rng:chance(p) end

---Choose one item from a list.
---@param list T[]
---@return T?
function Rng:choice(list) end

---Choose one item using its weight.
---@param items table
---@return any
function Rng:weighted(items) end

---Shuffle a list into random order.
---@param list T[]
---@return T[]
function Rng:shuffle(list) end

---Choose k items from a list.
---@param list T[]
---@param k integer
---@return T[]
function Rng:sample(list, k) end

---Draw a number from a normal distribution.
---@param mean? number
---@param std? number
---@return number
function Rng:gaussian(mean, std) end

---@class Cooldown
local Cooldown = {}

---Check or reset a cooldown. The functions also work with dot calls.
---@return boolean
function Cooldown:ready() end

---Check or reset a cooldown. The functions also work with dot calls.
---@return boolean
function Cooldown:trigger() end

---Check or reset a cooldown. The functions also work with dot calls.
---@return number
function Cooldown:remaining() end

---Check or reset a cooldown. The functions also work with dot calls.
function Cooldown:reset() end

---@class Sequence
local Sequence = {}

---Advance a sequence and inspect its state.
---@param dt number
---@return number?
function Sequence:step(dt) end

---Advance a sequence and inspect its state.
---@return number?
function Sequence:value() end

---Advance a sequence and inspect its state.
---@return boolean
function Sequence:done() end

---@class PingPong
local PingPong = {}

---Advance a repeating tween or return to the starting value.
---@param dt number
---@return number
function PingPong:step(dt) end

---Advance a repeating tween or return to the starting value.
---@return number
function PingPong:value() end

---Advance a repeating tween or return to the starting value.
function PingPong:reset() end

---@class AnimationGroup
local AnimationGroup = {}

---Manage a set of animations together.
---@param animation Tween|Spring|Sequence|PingPong Tween | Spring | Sequence | PingPong
---@return any
function AnimationGroup:add(animation) end

---Manage a set of animations together.
---@param dt number
---@return number[]
function AnimationGroup:step(dt) end

---Manage a set of animations together.
function AnimationGroup:pause() end

---Manage a set of animations together.
function AnimationGroup:resume() end

---Manage a set of animations together.
function AnimationGroup:cancel() end

---@class RenderLayer
local RenderLayer = {}

---Draw each frame with a fresh batch and frame snapshot. Pass nil to stop drawing.
---@param fn_or_nil (fun(ctx: DrawBatch, frame: RenderFrame))?
---@return boolean
function RenderLayer:on_draw(fn_or_nil) end

---Draw a triangle between three points.
---@param x1 number
---@param y1 number
---@param x2 number
---@param y2 number
---@param x3 number
---@param y3 number
---@param opts? table fill?, stroke?, alpha?, width? (triangle)
---@return RenderLayer
function RenderLayer:triangle(x1, y1, x2, y2, x3, y3, opts) end

---Move, rotate or scale the following drawing commands.
---@param tx number
---@param ty number
---@param rot? number
---@param sx? number
---@param sy? number
---@return RenderLayer
function RenderLayer:push_transform(tx, ty, rot, sx, sy) end

---Restore the previous transform.
---@return RenderLayer
function RenderLayer:pop_transform() end

---Draw an image bundled with Cherry.
---@param asset_key string logo, word, zombie, cherry
---@param x number
---@param y number
---@param w? number
---@param h? number
---@param opts? table alpha?
---@return RenderLayer
function RenderLayer:image(asset_key, x, y, w, h, opts) end

---Draw text at a point on the board. It follows the camera.
---@param wx number
---@param wy number
---@param text string
---@param opts? table color?, size?, align?, outline?, shadow?
---@return RenderLayer
function RenderLayer:world_text(wx, wy, text, opts) end

---Draw a line between two points on the board. It follows the camera.
---@param x1 number
---@param y1 number
---@param x2 number
---@param y2 number
---@param opts? table color?, size?, dash?
---@return RenderLayer
function RenderLayer:world_line(x1, y1, x2, y2, opts) end

---Draw a label on a plant or zombie. It follows the entity.
---@param entity Entity
---@param text string
---@param opts? table color?, size?, offset?
---@return RenderLayer
function RenderLayer:entity_label(entity, text, opts) end

---Draw a box around a plant or zombie. Use pad to make the box larger.
---@param entity Entity
---@param opts? table pad?, stroke?, fill?, radius?
---@return RenderLayer
function RenderLayer:entity_bounds(entity, opts) end

---Draw a shape from points or from move, line, quad, cubic and close steps. A path holds up to 128 steps.
---@param ops_or_points table
---@param opts? table fill?, stroke?, width?, alpha?, gradient?, closed?, radius?, dash?, cap?, join?, shadow?, world?
---@return RenderLayer
function RenderLayer:path(ops_or_points, opts) end

---Draw a curve. Pass two control points for a cubic curve or one for a quadratic curve.
---@param x1 number
---@param y1 number
---@param cx1 number
---@param cy1 number
---@param cx2 number
---@param cy2 number
---@param x2 number
---@param y2 number
---@param opts? table fill?, stroke?, width?, alpha?, gradient?, closed?, radius?, dash?, cap?, join?, shadow?, world?
---@return RenderLayer
function RenderLayer:bezier(x1, y1, cx1, cy1, cx2, cy2, x2, y2, opts) end

---Draw a bar filled to a ratio from 0 to 1.
---@param x number
---@param y number
---@param w number
---@param h number
---@param ratio number
---@param opts? table color?, bg?, border?, radius?, gradient?
---@return RenderLayer
function RenderLayer:progress(x, y, w, h, ratio, opts) end

---Draw a health bar with optional armor. Its color follows the ratio unless you set one.
---@param x number
---@param y number
---@param w number
---@param h number
---@param ratio number
---@param opts? table color?, bg?, border?, radius?, armor?, armor_color?
---@return RenderLayer
function RenderLayer:health_bar(x, y, w, h, ratio, opts) end

---Draw text with an outline so it stays readable over the lawn.
---@param x number
---@param y number
---@param text string
---@param opts? table color?, outline?, shadow?, align?, wrap?, max_width?, size?
---@return RenderLayer
function RenderLayer:outlined_text(x, y, text, opts) end

---Move, rotate and scale everything drawn inside a function. The transform ends even if the function fails.
---@param tx number
---@param ty number
---@param rot number
---@param sx number
---@param sy number
---@param fn function
---@return RenderLayer
function RenderLayer:transform_group(tx, ty, rot, sx, sy, fn) end

---Draw inside a rectangle and hide anything outside it. The clip ends even if the function fails.
---@param x number
---@param y number
---@param w number
---@param h number
---@param r number
---@param fn function
---@return RenderLayer
function RenderLayer:clip_region(x, y, w, h, r, fn) end

---Draw a rectangle. Set shadow to true or a { color, blur, x, y } table.
---@param x number
---@param y number
---@param w number
---@param h number
---@param opts? table fill?, stroke?, width?, radius?, alpha?, gradient?, shadow?, world?
---@return RenderLayer
function RenderLayer:rect(x, y, w, h, opts) end

---Draw a circle. Set shadow to true or a { color, blur, x, y } table.
---@param x number
---@param y number
---@param r number
---@param opts? table fill?, stroke?, width?, alpha?, gradient?, shadow?, world?
---@return RenderLayer
function RenderLayer:circle(x, y, r, opts) end

---Draw a line between two points. Set world to true to use board coordinates.
---@param x1 number
---@param y1 number
---@param x2 number
---@param y2 number
---@param opts? table color?, width?, alpha?, cap?, dash?, shadow?, world?
---@return RenderLayer
function RenderLayer:line(x1, y1, x2, y2, opts) end

---Draw a shape from a list of points. Use radius to round its corners or dash for a dashed outline.
---@param points table[]
---@param opts? table fill?, stroke?, width?, closed?, alpha?, gradient?, shadow?, world?, radius?, dash?
---@return RenderLayer
function RenderLayer:poly(points, opts) end

---Draw text. Set wrap and max_width to break long lines, and line_height to space them.
---@param x number
---@param y number
---@param text string
---@param opts? table color?, size?, font?, align?, baseline?, outline?, alpha?, max_width?, bold?, shadow?, world?, wrap?, line_height?, dx?, dy?
---@return RenderLayer
function RenderLayer:text(x, y, text, opts) end

---Clear staging buffer (committed frame untouched).
---@return RenderLayer
function RenderLayer:begin() end

---Atomically swap staging buffer to live overlay.
---@return integer
function RenderLayer:commit() end

---Single-crossing batch parse, validate and commit.
---@param batch DrawBatch
---@return integer
function RenderLayer:submit(batch) end

---Empty committed commands immediately.
---@return boolean
function RenderLayer:clear() end

---Set z-order (-100..100).
---@param z integer
---@return integer
function RenderLayer:set_z(z) end

---Read/set layer visibility.
---@param on? boolean
---@return boolean
function RenderLayer:visible(on) end

---Return layer ID.
---@return string
function RenderLayer:id() end

---Remove layer and free keep-alive.
---@return boolean
function RenderLayer:remove() end

---Stage arc/ring.
---@param x number
---@param y number
---@param r number
---@param a0 number
---@param a1 number
---@param opts? table
---@return RenderLayer
function RenderLayer:arc(x, y, r, a0, a1, opts) end

---Cache linear/radial gradient (2..16 stops, max 16/layer).
---@param id string
---@param spec table type?, x0?, y0?, x1?, y1?, r0?, r1?, stops
---@return string
function RenderLayer:gradient(id, spec) end

---Push clip region (max depth 4).
---@param x number
---@param y number
---@param w number
---@param h number
---@param r? number
---@return RenderLayer
function RenderLayer:push_clip(x, y, w, h, r) end

---Pop clip region.
---@return RenderLayer
function RenderLayer:pop_clip() end

---Push multiplicative alpha (max depth 8).
---@param a number
---@return RenderLayer
function RenderLayer:push_alpha(a) end

---Pop alpha stack.
---@return RenderLayer
function RenderLayer:pop_alpha() end

---@class DrawBatch
local DrawBatch = {}

---Draw a triangle between three points.
---@param x1 number
---@param y1 number
---@param x2 number
---@param y2 number
---@param x3 number
---@param y3 number
---@param opts? table fill?, stroke?, alpha?, width? (triangle)
---@return DrawBatch
function DrawBatch:triangle(x1, y1, x2, y2, x3, y3, opts) end

---Move, rotate or scale the following drawing commands.
---@param tx number
---@param ty number
---@param rot? number
---@param sx? number
---@param sy? number
---@return DrawBatch
function DrawBatch:push_transform(tx, ty, rot, sx, sy) end

---Restore the previous transform.
---@return DrawBatch
function DrawBatch:pop_transform() end

---Draw an image bundled with Cherry.
---@param asset_key string logo, word, zombie, cherry
---@param x number
---@param y number
---@param w? number
---@param h? number
---@param opts? table alpha?
---@return DrawBatch
function DrawBatch:image(asset_key, x, y, w, h, opts) end

---Add text at a point on the board to the batch.
---@param wx number
---@param wy number
---@param text string
---@param opts? table
---@return DrawBatch
function DrawBatch:world_text(wx, wy, text, opts) end

---Add a line between two points on the board to the batch.
---@param x1 number
---@param y1 number
---@param x2 number
---@param y2 number
---@param opts? table
---@return DrawBatch
function DrawBatch:world_line(x1, y1, x2, y2, opts) end

---Add a label that follows a plant or zombie to the batch.
---@param entity Entity
---@param text string
---@param opts? table
---@return DrawBatch
function DrawBatch:entity_label(entity, text, opts) end

---Add a box around a plant or zombie to the batch.
---@param entity Entity
---@param opts? table
---@return DrawBatch
function DrawBatch:entity_bounds(entity, opts) end

---Add a shape made from points or path steps to the batch.
---@param ops_or_points table
---@param opts? table
---@return DrawBatch
function DrawBatch:path(ops_or_points, opts) end

---Add a curve with two control points to the batch.
---@param x1 number
---@param y1 number
---@param cx1 number
---@param cy1 number
---@param cx2 number
---@param cy2 number
---@param x2 number
---@param y2 number
---@param opts? table
---@return DrawBatch
function DrawBatch:bezier(x1, y1, cx1, cy1, cx2, cy2, x2, y2, opts) end

---Add a bar filled to a ratio from 0 to 1.
---@param x number
---@param y number
---@param w number
---@param h number
---@param ratio number
---@param opts? table
---@return DrawBatch
function DrawBatch:progress(x, y, w, h, ratio, opts) end

---Add a health bar with optional armor to the batch.
---@param x number
---@param y number
---@param w number
---@param h number
---@param ratio number
---@param opts? table
---@return DrawBatch
function DrawBatch:health_bar(x, y, w, h, ratio, opts) end

---Add outlined text to the batch.
---@param x number
---@param y number
---@param text string
---@param opts? table
---@return DrawBatch
function DrawBatch:outlined_text(x, y, text, opts) end

---Move, rotate and scale the commands added inside a function.
---@param tx number
---@param ty number
---@param rot number
---@param sx number
---@param sy number
---@param fn function
---@return DrawBatch
function DrawBatch:transform_group(tx, ty, rot, sx, sy, fn) end

---Clip the commands added inside a function to a rectangle.
---@param x number
---@param y number
---@param w number
---@param h number
---@param r number
---@param fn function
---@return DrawBatch
function DrawBatch:clip_region(x, y, w, h, r, fn) end

---Pure-Lua batch builder method :clear.
---@return DrawBatch
function DrawBatch:clear() end

---Pure-Lua batch builder method :count.
---@return integer
function DrawBatch:count() end

---Pure-Lua batch builder method :rect.
---@param x number
---@param y number
---@param w number
---@param h number
---@param opts? table fill?, stroke?, width?, radius?, alpha?, gradient?
---@return DrawBatch
function DrawBatch:rect(x, y, w, h, opts) end

---Pure-Lua batch builder method :circle.
---@param x number
---@param y number
---@param r number
---@param opts? table fill?, stroke?, width?, alpha?, gradient?
---@return DrawBatch
function DrawBatch:circle(x, y, r, opts) end

---Pure-Lua batch builder method :line.
---@param x1 number
---@param y1 number
---@param x2 number
---@param y2 number
---@param opts? table color?, width?, alpha?, cap?, dash?
---@return DrawBatch
function DrawBatch:line(x1, y1, x2, y2, opts) end

---Pure-Lua batch builder method :arc.
---@param x number
---@param y number
---@param r number
---@param a0 number
---@param a1 number
---@param opts? table stroke?, fill?, width?, alpha?, ccw?
---@return DrawBatch
function DrawBatch:arc(x, y, r, a0, a1, opts) end

---Pure-Lua batch builder method :poly.
---@param pts table[]
---@param opts? table fill?, stroke?, width?, closed?, alpha?, gradient?
---@return DrawBatch
function DrawBatch:poly(pts, opts) end

---Pure-Lua batch builder method :text.
---@param x number
---@param y number
---@param text string
---@param opts? table color?, size?, font?, align?, baseline?, outline?, alpha?, max_width?, bold?
---@return DrawBatch
function DrawBatch:text(x, y, text, opts) end

---Pure-Lua batch builder method :push_clip.
---@param x number
---@param y number
---@param w number
---@param h number
---@param r? number
---@return DrawBatch
function DrawBatch:push_clip(x, y, w, h, r) end

---Pure-Lua batch builder method :pop_clip.
---@return DrawBatch
function DrawBatch:pop_clip() end

---Pure-Lua batch builder method :push_alpha.
---@param a number
---@return DrawBatch
function DrawBatch:push_alpha(a) end

---Pure-Lua batch builder method :pop_alpha.
---@return DrawBatch
function DrawBatch:pop_alpha() end

---@class Spring
local Spring = {}

---Methods on Spring instances.
---@param t number
function Spring:set_target(t) end

---Methods on Spring instances.
---@param dt number
---@return number, boolean
function Spring:step(dt) end

---Methods on Spring instances.
---@return number
function Spring:value() end

---Methods on Spring instances.
---@return number
function Spring:velocity() end

---Methods on Spring instances.
---@param v? number
---@return boolean
function Spring:reset(v) end

---Methods on Spring instances.
---@return boolean
function Spring:settled() end

---@class Tween
local Tween = {}

---Methods on Tween and Timeline instances.
---@param dt number
---@return number, boolean
function Tween:step(dt) end

---Methods on Tween and Timeline instances.
---@return number
function Tween:value() end

---Methods on Tween and Timeline instances.
---@return number
function Tween:progress() end

---Methods on Tween and Timeline instances.
function Tween:reset() end

---Methods on Tween and Timeline instances.
---@return boolean
function Tween:done() end

---@class Timeline
local Timeline = {}

---Methods on Tween and Timeline instances.
---@param t number
---@return number
function Timeline:sample(t) end

---@class Modifier
local Modifier = {}

---Apply a temporary cheat layer with { key, value } that reverts on Stop or Panic.
---@return boolean
function Modifier:remove() end

---@class UiContainer
local UiContainer = {}

---Show or hide a section or window as a state value changes.
---@param state_or_computed State<any>|Computed<any> State<any> | Computed<any>
---@return Subscription
function UiContainer:bind_visible(state_or_computed) end

---Add a persistent boolean switch control, optionally with a Bind chip (Toggle or Hold).
---@param id string string ([a-z0-9_-]{1,40})
---@param label string
---@param default? boolean
---@param opts? SwitchOptions tip?, bind?, bind_default?, bind_mode?
---@return UiControl
function UiContainer:switch(id, label, default, opts) end

---Add a persistent dropdown selector control.
---@param id string string ([a-z0-9_-]{1,40})
---@param label string
---@param options string[]|{value:any,label:string}[] string[] | { value, label }[] (1..100)
---@param default? string
---@param opts? table tip?
---@return UiControl
function UiContainer:combo(id, label, options, default, opts) end

---Add multi-select dropdown (max 32 selected). Passing {} clears selection.
---@param id string
---@param label string
---@param options table
---@param defaults? string[]
---@param opts? table tip?
---@return UiControl
function UiContainer:multi_combo(id, label, options, defaults, opts) end

---Add a persistent numeric slider control with finite min < max.
---@param id string string ([a-z0-9_-]{1,40})
---@param label string
---@param opts SliderOptions min, max, step?, default?, suffix?, tip?
---@return UiControl
function UiContainer:slider(id, label, opts) end

---Add a persistent color swatch control (strict #rrggbb lowercase normalized).
---@param id string string ([a-z0-9_-]{1,40})
---@param label string
---@param default? string string (#rrggbb)
---@param opts? table tip?
---@return UiControl
function UiContainer:color(id, label, default, opts) end

---Add single-line text input (max 160 chars).
---@param id string
---@param label string
---@param default? string
---@param opts? table tip?, max_len?, placeholder?
---@return UiControl
function UiContainer:text(id, label, default, opts) end

---Add standalone keybind row (safety keys rejected; supports mode="hold").
---@param id string
---@param label string
---@param default_key? string
---@param opts? table tip?, mode?
---@return UiKeybind
function UiContainer:keybind(id, label, default_key, opts) end

---Add a numeric input.
---@param id_or_label string
---@param opts? table min?, max?, step?, default?, suffix?, tip?
---@return UiControl
function UiContainer:number(id_or_label, opts) end

---Add a list that the player can filter by typing.
---@param id_or_label string
---@param opts table
---@return UiControl
function UiContainer:searchable_combo(id_or_label, opts) end

---Show progress toward a goal.
---@param id_or_label string
---@param opts? table min?, max?, value?, default?, color?, tip?
---@return UiControl
function UiContainer:progress(id_or_label, opts) end

---Display rows of data. Use :set_rows() to refresh them.
---@param id_or_label string
---@param opts table columns, rows?, max_rows?, sortable?, searchable?, on_select?, tip?
---@return UiTable
function UiContainer:table(id_or_label, opts) end

---Show nested items. Use :set_nodes() when the items change.
---@param id_or_label string
---@param opts table nodes?, on_select?, tip?
---@return UiTree
function UiContainer:tree(id_or_label, opts) end

---Display artwork bundled with Cherry.
---@param id_or_label string
---@param opts table asset?, src?, width?, height?, alt?, tip?
---@return UiControl
function UiContainer:image(id_or_label, opts) end

---Add an action button control with optional style, confirm and Bind chip.
---@param id string string ([a-z0-9_-]{1,40})
---@param label string
---@param fn fun()
---@param opts? ButtonOptions style?, confirm?, tip?, bind?, bind_default?
---@return UiButton
function UiContainer:button(id, label, fn, opts) end

---Add a visual divider line, optionally labeled (rendered as --- text --- in floating windows).
---@param title? string
---@return true
function UiContainer:divider(title) end

---Add a dynamic text label control.
---@param id string string ([a-z0-9_-]{1,40})
---@param text string string (max 400)
---@return UiLabel
function UiContainer:label(id, text) end

---Add collapsible subgroup inside section/window.
---@param id string
---@param title string
---@param opts? table collapsed?
---@return UiContainer
function UiContainer:group(id, title, opts) end

---Add inline tab strip (1..6 tabs).
---@param id string
---@param tabs table
---@return UiTabs
function UiContainer:tabs(id, tabs) end

---Rename the section card or floating window.
---@param title string string (max 60)
---@return true
function UiContainer:set_title(title) end

---Set or clear card/window header badge pill.
---@param text? string
---@param color? string
---@return true
function UiContainer:set_badge(text, color) end

---Read or set whether the section card or floating window is visible.
---@param on? boolean
---@return boolean
function UiContainer:visible(on) end

---Add buttons, dividers, labels, collapsible groups, inline tabs, context menus and status badges, or update and remove a custom section or window.
---@param items table[]
---@return boolean
function UiContainer:context_menu(items) end

---Remove the section or window and clean up its controls, subscriptions and binds. Returns false if already removed.
---@return boolean
function UiContainer:remove() end

---@class UiWindow : UiContainer
local UiWindow = {}

---Read or set whether a floating window is open. Available only on handles returned by cherry.ui.window.
---@param on? boolean
---@return boolean
function UiWindow:open(on) end

---@class UiControl
local UiControl = {}

---Keep a control’s caption in step with a state value.
---@param state_or_computed State<any>|Computed<any> State<any> | Computed<any>
---@return Subscription
function UiControl:bind_text(state_or_computed) end

---Change the text of a control.
---@param text string
---@return boolean
function UiControl:set_text(text) end

---Change the caption of a control.
---@param text string
---@return boolean
function UiControl:set_label(text) end

---Show or hide a control as a state value changes. A hidden control keeps its value.
---@param state_or_computed State<any>|Computed<any> State<any> | Computed<any>
---@return Subscription
function UiControl:bind_visible(state_or_computed) end

---Show or hide a control. A hidden control keeps its value.
---@param on boolean
---@return boolean
function UiControl:set_shown(on) end

---Enable or disable a control as a state value changes. Add a reason to show it as the tooltip while disabled.
---@param state_or_computed State<any>|Computed<any> State<any> | Computed<any>
---@param reason_or_state? string|State<any>|Computed<any> string | State<any> | Computed<any>
---@return Subscription
function UiControl:bind_enabled(state_or_computed, reason_or_state) end

---Set the tooltip shown while a control is disabled.
---@param text? string
---@return boolean
function UiControl:set_disabled_reason(text) end

---Keep a control’s tooltip in step with a state value.
---@param state_or_computed State<any>|Computed<any> State<any> | Computed<any>
---@return Subscription
function UiControl:bind_tooltip(state_or_computed) end

---Change the tooltip of a control.
---@param text? string
---@return boolean
function UiControl:set_tip(text) end

---Replace the options in a dropdown. If the selected option is gone, the control returns to its default.
---@param options (string|{ value: string, label: string }|string[])[] string, { value, label }, { value, label } pair
---@return boolean
function UiControl:set_options(options) end

---Keep the options in a dropdown in step with a state value.
---@param state_or_computed State<any>|Computed<any> State<any> | Computed<any>
---@return Subscription
function UiControl:bind_options(state_or_computed) end

---Change the range of a slider, number or progress control. The value moves into the new range.
---@param min number
---@param max number
---@param step? number
---@return boolean
function UiControl:set_bounds(min, max, step) end

---Keep a range in step with a state value that holds { min, max, step? }.
---@param state_or_computed State<any>|Computed<any> State<any> | Computed<any>
---@return Subscription
function UiControl:bind_bounds(state_or_computed) end

---Color a label or progress bar, or set the value of a color control.
---@param color string|Color string | Color
---@return boolean
function UiControl:set_color(color) end

---Keep a control’s color in step with a state value.
---@param state_or_computed State<any>|Computed<any> State<any> | Computed<any>
---@return Subscription
function UiControl:bind_color(state_or_computed) end

---Reject invalid input and show a message under the control. Pass a rule table, or a function that returns true or a message.
---@param fn_or_rule fun(value: any): boolean|string|nil|{ required?: boolean, min?: number, max?: number, pattern?: string, message?: string } fun(value: any): boolean | string | nil | { required?: boolean, min?: number, max?: number, pattern?: string, message?: string }
---@return boolean
function UiControl:validate(fn_or_rule) end

---Read the message shown under a control. Returns nil if there is none.
---@return string?
function UiControl:error() end

---Show a message under a control.
---@param text? string
---@return boolean
function UiControl:set_error(text) end

---Run a function when the control’s section or window is removed.
---@param fn function
---@return Subscription
function UiControl:on_remove(fn) end

---Read the current control value.
---@return boolean|number|string
function UiControl:get() end

---Validate, clamp/normalize, persist and notify subscribers of a new control value. Re-entrancy is capped at depth 4.
---@param value boolean|number|string boolean | number | string
---@return boolean|number|string
function UiControl:set(value) end

---Read, update, reset, observe, enable/disable, attach context menus or declare dependencies for a custom UI control.
---@return any
function UiControl:reset() end

---Subscribe to value changes from the UI, binds or :set(). Returns an unsubscribe closure.
---@param fn fun(value:any,previous:any)
---@return fun():boolean
function UiControl:on_change(fn) end

---Read or set whether the control row is visible.
---@param on? boolean
---@return boolean
function UiControl:visible(on) end

---Read/set disabled state.
---@param on? boolean
---@return boolean
function UiControl:enabled(on) end

---Hide or disable control based on another live control (cycle/depth-4 checked; isolated predicate budget).
---@param other UiControl|UiKeybind
---@param expected_or_fn any
---@param mode? string
---@return true
function UiControl:depends_on(other, expected_or_fn, mode) end

---Read, update, reset, observe, enable/disable, attach context menus or declare dependencies for a custom UI control.
---@param items table[]
---@return boolean
function UiControl:context_menu(items) end

---Return the control ID string.
---@return string
function UiControl:id() end

---@class UiKeybind
local UiKeybind = {}

---Subscribe to keybind press.
---@param fn function
---@return true
function UiKeybind:on_press(fn) end

---Subscribe to keybind release.
---@param fn function
---@return true
function UiKeybind:on_release(fn) end

---Read assigned key code.
---@return string|nil
function UiKeybind:get() end

---Read or set keybind row visibility.
---@param on? boolean
---@return boolean
function UiKeybind:visible(on) end

---Read or set keybind row enabled state.
---@param on? boolean
---@return boolean
function UiKeybind:enabled(on) end

---Hide or disable keybind row based on another live control.
---@param other UiControl|UiKeybind
---@param expected_or_fn any
---@param mode? string
---@return true
function UiKeybind:depends_on(other, expected_or_fn, mode) end

---Return keybind control ID.
---@return string
function UiKeybind:id() end

---@class UiTabs
local UiTabs = {}

---Get builder for named inline tab.
---@param id string
---@return UiContainer
function UiTabs:tab(id) end

---Read or switch active tab ID.
---@param id? string
---@return string
function UiTabs:active(id) end

---Subscribe to inline tab switches.
---@param fn function
---@return true
function UiTabs:on_tab(fn) end

---@class UiButton
local UiButton = {}

---Update the button caption.
---@param label string string (max 60)
---@return true
function UiButton:set_label(label) end

---Read or set button visibility.
---@param on? boolean
---@return boolean
function UiButton:visible(on) end

---Read/set button enabled state.
---@param on? boolean
---@return boolean
function UiButton:enabled(on) end

---@class UiLabel
local UiLabel = {}

---Keep a label in step with a state value.
---@param state_or_computed State<any>|Computed<any> State<any> | Computed<any>
---@return Subscription
function UiLabel:bind_text(state_or_computed) end

---Update label text. Returns false when unchanged.
---@param text string string (max 400)
---@return boolean
function UiLabel:set_text(text) end

---Set or clear label badge pill.
---@param text? string
---@param color? string
---@return true
function UiLabel:set_badge(text, color) end

---Read or set label visibility.
---@param on? boolean
---@return boolean
function UiLabel:visible(on) end

---@class HudText
local HudText = {}

---Update HUD widget body text. Returns false when unchanged.
---@param text string string (max 1024)
---@return boolean
function HudText:set_text(text) end

---Update HUD widget title. Returns false when unchanged.
---@param title string string (max 60)
---@return boolean
function HudText:set_title(title) end

---Set the widget accent/text highlight color (#rrggbb). Returns false when unchanged.
---@param hex string string (#rrggbb)
---@return boolean
function HudText:set_color(hex) end

---Read or set HUD widget visibility.
---@param on? boolean
---@return boolean
function HudText:visible(on) end

---Remove the HUD widget. Returns false if already removed.
---@return boolean
function HudText:remove() end

---@class UiModal
local UiModal = {}

---Close this dialog.
---@return boolean
function UiModal:close() end

---Check whether the dialog is open.
---@return boolean
function UiModal:is_open() end

---@class UiTable
local UiTable = {}

---Keep the rows of a table in step with a state value.
---@param state_or_computed State<any>|Computed<any> State<any> | Computed<any>
---@return Subscription
function UiTable:bind_rows(state_or_computed) end

---Replace the rows in this table.
---@param rows table[]
---@return integer
function UiTable:set_rows(rows) end

---Read the rows in this table.
---@return table[]
function UiTable:get() end

---@class UiTree
local UiTree = {}

---Keep the nodes of a tree in step with a state value.
---@param state_or_computed State<any>|Computed<any> State<any> | Computed<any>
---@return Subscription
function UiTree:bind_nodes(state_or_computed) end

---Replace the nodes in this tree.
---@param nodes table[]
---@return integer
function UiTree:set_nodes(nodes) end

---Read the current tree nodes.
---@return table[]
function UiTree:get() end

---@class UiFind
local UiFind = {}

---Return the stable control ID (e.g. "cheat.unlimitedSun").
---@return string
function UiFind:id() end

---Read the effective live cheat value (including active script overrides).
---@return CheatValue
function UiFind:get() end

---Read the underlying saved cheat value without transient script overrides.
---@return CheatValue
function UiFind:saved() end

---Apply a transient layered override that never writes savedS or Cherry.cheats. Returns a release closure; auto-released on stop.
---@param value CheatValue
---@return fun():boolean
function UiFind:override(value) end

---Subscribe to effective value changes for this cheat key. Returns an unsubscribe closure.
---@param fn fun(value:any)
---@return fun():boolean
function UiFind:on_change(fn) end

animation = {}
cherry = {}
cherry.actions = {}
cherry.animation = {}
cherry.assets = {}
cherry.board = {}
cherry.color = {}
cherry.commands = {}
cherry.entities = {}
cherry.events = {}
---@class CherryFactory_cherry_gamemode
---@overload fun(spec:table):GameMode
cherry.gamemode = {}
cherry.hud = {}
cherry.input = {}
cherry.json = {}
cherry.locale = {}
cherry.math = {}
cherry.math.ease = {}
cherry.modifiers = {}
cherry.modules = {}
cherry.profile = {}
cherry.projectiles = {}
cherry.random = {}
cherry.registry = {}
cherry.render = {}
cherry.replay = {}
---@class CherryFactory_cherry_seeds
---@overload fun():string[]
cherry.seeds = {}
cherry.services = {}
cherry.session = {}
cherry.storage = {}
cherry.time = {}
cherry.ui = {}
cherry.vec2 = {}
cherry.waves = {}
color = {}
task = {}
---@class CherryFactory_vec2
---@overload fun(x?:number,y?:number):Vec2
vec2 = {}

---Write a tab-separated Info entry to the Cherry Console. Up to 30 values and 2,000 JS text units of joined output. Objects print their type.
---@param ... any
---@return nil
function cherry.print(...) end

---Write a tab-separated Warn entry to the Cherry Console. Up to 30 values and 2,000 JS text units of joined output. Objects print their type.
---@param ... any
---@return nil
function cherry.warn(...) end

---Write a message to the Cherry Console.
---@param msg string
---@return nil
function cherry.log(msg) end

---Plain toast, 400 JS text units. Kinds info, success, warning, error. Returns false after six in one second. Cinematic mode can hide it.
---@param text string
---@param kind? string
---@return boolean
function cherry.notify(text, kind) end

---Send up to 160 JS text units to the banner UI.
---@param text string
---@return nil
function cherry.banner(text) end

---Wall time in Unix milliseconds, independent of the battle clock.
---@return number
function cherry.now() end

---Read a known setting. Unknown keys raise.
---@param key CheatKey
---@return CheatValue
function cherry.get(key) end

---Validate a setting, layer the change and return the requested value. Normally restored on stop.
---@param key CheatKey
---@param value CheatValue
---@return CheatValue
function cherry.set(key, value) end

---Invert a boolean setting and return the new value.
---@param key CheatKey boolean CheatKey
---@return boolean
function cherry.toggle(key) end

---Snapshot of all current cheat settings.
---@return table<string, CheatValue>
function cherry.cheats() end

---Apply changed defaults through the script override layer. The ordinary restoration policy still applies.
---@return true
function cherry.reset_cheats() end

---Set whether this script’s overrides survive termination. Returns the flag.
---@param on boolean
---@return boolean
function cherry.keep_cheats(on) end

---Whether the game modules are connected.
---@return boolean
function cherry.ready() end

---Whether an active level component exists, including pre-battle.
---@return boolean
function cherry.in_level() end

---Read game UI or director pause state.
---@return boolean
function cherry.is_paused() end

---Current battle snapshot, or nil without a level component.
---@return Battle|nil
function cherry.battle() end

---Dimensions, lawn identity and disabled rows while a level is open.
---@return Lawn|nil
function cherry.lawn() end

---Snapshot of a playing board of 1–300 cells with a Square adapter, otherwise nil.
---@return Grid|nil
function cherry.grid() end

---Available lawn IDs and display names.
---@return LawnChoice[]
function cherry.lawns() end

---Dispatch a lawn change. Omit or pass nil to restore the original lawn.
---@param id? number number in lawns(), 0–1000000
---@return true
function cherry.set_lawn(id) end

---Read sun with a level and counter, otherwise nil.
---@return number|nil
function cherry.sun() end

---Set sun.
---@param n number number 0–9900
---@return nil
function cherry.set_sun(n) end

---Adjust sun, clamped to 0–9900.
---@param delta number number −9900–9900
---@return nil
function cherry.add_sun(delta) end

---Fill the available plant food slots.
---@return nil
function cherry.fill_plant_food() end

---Permanently add local coins. This edits save data and is not reverted on stop.
---@param n number number 0–1000000000
---@return nil
function cherry.add_coins(n) end

---Request the next wave.
---@return true
function cherry.next_wave() end

---Ash non-boss enemies. Returns processed count, which can include skipped bosses.
---@return integer
function cherry.kill_all() end

---Remove non-boss enemies without drops. Count can include skipped bosses.
---@return integer
function cherry.vanish_all() end

---Call victory on the current battle. Can end the level.
---@return true
function cherry.win() end

---Remove tombs and return the original list length. Requires the tomb pool.
---@return integer
function cherry.clear_graves() end

---Zero positive crater countdowns and return their count.
---@return integer
function cherry.clear_craters() end

---Heal live plants and count successful calls.
---@return integer
function cherry.heal_plants() end

---Try to restore health and armor of live enemy zombies. Returns processed count.
---@return integer
function cherry.heal_zombies() end

---Attempt to dig all live plants. Returns original count, including skipped failures.
---@return integer
function cherry.dig_all() end

---Launch remaining mowers and return count. Raises if none remain.
---@return integer
function cherry.release_mowers() end

---Start sending remaining waves about 120 ms apart. No completion count is returned.
---@return true
function cherry.all_waves() end

---Request missing mowers on eligible rows. Needs mower properties. No completion count is returned.
---@return true
function cherry.restore_mowers() end

---Change a seed using a one-based slot. Pass 1 for the first slot, or use cherry.seeds.set with 0.
---@param slot integer integer 1–#seeds
---@param type string string from plant_types()
---@return true
function cherry.set_seed(slot, type) end

---Try a random known plant on each current card, skipping failures.
---@return nil
function cherry.randomize_seeds() end

---Queue a spawn batch. every_lane applies count per enabled row. A nil lane passes through to the game.
---@param type string string from zombie_types()
---@param opts? SpawnOptions lane?, count?, friendly?, moonwalk?, every_lane?, delay?
---@return true
function cherry.spawn(type, opts) end

---Request placement. Omitting a coordinate selects the whole axis. Omitting both fills the lawn except disabled rows. Placement can fail after dispatch.
---@param type string string from plant_types()
---@param where? PlantOptions lane?, col?
---@return true
function cherry.plant(type, where) end

---Available zombie type IDs.
---@return string[]
function cherry.zombie_types() end

---Known plant IDs, with a built-in name-table fallback.
---@return string[]
function cherry.plant_types() end

---Projectile choices after core filtering.
---@return string[]
function cherry.projectile_types() end

---Run one named effect. Synchronous count for thanos or musical_chairs, true for screen effects or asynchronous dispatch. See effects for all accepted names.
---@param name EffectName
---@return true|integer
function cherry.fx(name) end

---Schedule one callback on the wall clock in milliseconds. Returns a task ID.
---@param ms number number 0–86400000
---@param fn fun()
---@return integer
function cherry.after(ms, fn) end

---Schedule repeated callbacks without overlapping a yielded call on the wall clock in milliseconds. Returns a task ID.
---@param ms number number 30–86400000
---@param fn fun()
---@return integer
function cherry.every(ms, fn) end

---Schedule one callback on the battle clock in seconds. Returns a task ID.
---@param sec number number 0–86400
---@param fn fun()
---@return integer
function cherry.game_after(sec, fn) end

---Schedule repeated callbacks without overlapping a yielded call on the battle clock in seconds. Returns a task ID.
---@param sec number number 0.03–86400
---@param fn fun()
---@return integer
function cherry.game_every(sec, fn) end

---Cancel a timer or another suspended owned task. Returns whether anything was removed. Use the returned closure for event subscriptions.
---@param id integer integer 1–9007199254740991
---@return boolean
function cherry.cancel(id) end

---Create an extension. Adding a setting gives it a card under Scripts → Extensions.
---@param spec table id, name?, version?, author?, description?, category?, enabled?, dependencies?: { id, optional? }[] | string[], priority?, icon?
---@return Module
function cherry.module(spec) end

---List extension descriptions in descending priority order.
---@return table
function cherry.modules.list() end

---Find a module by ID. The script that created it gets the module handle.
---@param id string
---@return Module|nil
function cherry.modules.get(id) end

---Check whether an extension is enabled by its ID.
---@param id string
---@return boolean
function cherry.modules.is_enabled(id) end

---Enable a module by ID. Missing dependencies return false and a reason.
---@param id string
---@return boolean, string?
function cherry.modules.enable(id) end

---Disable a module by ID.
---@param id string
---@return boolean, string?
function cherry.modules.disable(id) end

---Switch an enabled module off, or a disabled one on.
---@param id string
---@return boolean, string?
function cherry.modules.toggle(id) end

---Get the current mode, if one is running.
---@return GameMode|nil
function cherry.gamemode.active() end

---List the available game modes.
---@return table
function cherry.gamemode.list() end

---Create a value that can notify listeners when it changes. Use persist_key to save it between runs.
---@param initial any
---@param opts? table equals?, persist_key?
---@return State
function cherry.state(initial, opts) end

---Derive a value from state. Pass a function to track its reads or supply the dependencies yourself.
---@param deps_or_fn State<any>[]|function State<any>[] | function
---@param compute_fn? function
---@return Computed
function cherry.computed(deps_or_fn, compute_fn) end

---Group cleanup work so you can release several resources at once.
---@return Scope
function cherry.scope() end

---Run a callback when the script is cleaned up. The last callback you register runs first.
---@param fn function
---@return boolean
function cherry.on_cleanup(fn) end

---Queue a function for the next scheduler turn.
---@param fn function
---@param ... any
---@return Task
function task.defer(fn, ...) end

---Repeat a callback at an interval in seconds. A new call waits for the previous call to finish.
---@param seconds number
---@param fn function
---@return Task
function task.interval(seconds, fn) end

---Pause until the next animation frame.
---@return number
function task.next_frame() end

---Wait for a matching event. Read the second return value before using the payload. The timeout is in seconds.
---@param event EventName
---@param opts_or_pred? function|{ bus?: boolean, filter?: function, priority?: number, phase?: string }
---@param timeout_sec? number
---@return any, boolean
function task.await_event(event, opts_or_pred, timeout_sec) end

---Check a condition until it succeeds or the timeout expires. Both durations use seconds.
---@param pred_fn function
---@param timeout_sec? number
---@param poll_sec? number
---@return any, boolean
function task.wait_until(pred_fn, timeout_sec, poll_sec) end

---Run the tasks together and return their results in input order.
---@param tasks_or_fns (function|Task|integer)[] (function | Task | integer)[]
---@return table
function task.all(tasks_or_fns) end

---Keep the first result and cancel the remaining tasks. Returns the value, index and completion record.
---@param tasks_or_fns (function|Task|integer)[] (function | Task | integer)[]
---@return any, integer, table
function task.race(tasks_or_fns) end

---Send a copy of a JSON value to listeners on this topic.
---@param topic string
---@param payload? any
---@return boolean
function cherry.events.emit(topic, payload) end

---Listen for messages from this script or another extension.
---@param topic string
---@param fn function
---@param opts? table priority?, filter?
---@return Subscription
function cherry.events.listen(topic, fn, opts) end

---Handle the next message on a topic, then unsubscribe.
---@param topic string
---@param fn function
---@param opts? table priority?, filter?
---@return Subscription
function cherry.events.once(topic, fn, opts) end

---Expose a table of Lua functions to other scripts. Arguments and results must be JSON values.
---@param name string
---@param api_table table
---@param opts? table version?
---@return table
function cherry.services.register(name, api_table, opts) end

---Look up a service by name before calling its methods.
---@param name string
---@return table?
function cherry.services.get(name) end

---Find the services registered by running extensions.
---@return table[]
function cherry.services.list() end

---Remove a service by name.
---@param name string
---@return boolean
function cherry.services.unregister(name) end

---Register a console command. The callback receives each argument separately. Quoted words stay together.
---@param name string
---@param spec_or_fn table|function table | function
---@param opts? table description?, usage?, args?, complete?
---@return Command
function cherry.command(name, spec_or_fn, opts) end

---List commands registered with Cherry.
---@return table[]
function cherry.commands.list() end

---Run a command line and read its success flag, output and error.
---@param line string
---@return boolean, any, any
function cherry.commands.run(line) end

---Find completions for a partial command line.
---@param prefix string
---@return string[]
function cherry.commands.complete(prefix) end

---Unregister a command by name.
---@param name string
---@return boolean
function cherry.commands.remove(name) end

---Keep a number within the given range.
---@param n number
---@param min number
---@param max number
---@return number
function cherry.math.clamp(n, min, max) end

---Move from a to b by a fraction t.
---@param a number
---@param b number
---@param t number
---@return number
function cherry.math.lerp(a, b, t) end

---Find the fraction of the way from a to b at which the value lies.
---@param a number
---@param b number
---@param value number
---@return number
function cherry.math.inverse_lerp(a, b, value) end

---Convert a value from one range to another. Pass true to clamp it.
---@param value number
---@param a0 number
---@param a1 number
---@param b0 number
---@param b1 number
---@param clamp? boolean
---@return number
function cherry.math.remap(value, a0, a1, b0, b1, clamp) end

---Round to the nearest integer.
---@param n number
---@return number
function cherry.math.round(n) end

---Read the sign of a number.
---@param n number
---@return number
function cherry.math.sign(n) end

---Move toward b by at most one step.
---@param a number
---@param b number
---@param step number
---@return number
function cherry.math.approach(a, b, step) end

---Wrap the value around the given range.
---@param n number
---@param min number
---@param max number
---@return number
function cherry.math.wrap(n, min, max) end

---Convert radians to degrees.
---@param rad number
---@return number
function cherry.math.deg(rad) end

---Convert degrees to radians.
---@param deg number
---@return number
function cherry.math.rad(deg) end

---Measure the distance between two points.
---@param x number
---@param y number
---@param x2 number
---@param y2 number
---@return number
function cherry.math.dist(x, y, x2, y2) end

---Get the squared distance between two points.
---@param x number
---@param y number
---@param x2 number
---@param y2 number
---@return number
function cherry.math.dist_sq(x, y, x2, y2) end

---Find an angle from a direction or a pair of points.
---@param x number
---@param y number
---@param x2? number
---@param y2? number
---@return number
function cherry.math.angle(x, y, x2, y2) end

---Measure the shortest distance from a point to a line segment.
---@param x number
---@param y number
---@param ax number
---@param ay number
---@param bx number
---@param by number
---@return number
function cherry.math.segment_dist(x, y, ax, ay, bx, by) end

---Check whether a point falls inside a rectangle.
---@param x number
---@param y number
---@param rx number
---@param ry number
---@param w number
---@param h number
---@return boolean
function cherry.math.point_in_rect(x, y, rx, ry, w, h) end

---Check whether a point falls inside a circle.
---@param x number
---@param y number
---@param cx number
---@param cy number
---@param r number
---@return boolean
function cherry.math.point_in_circle(x, y, cx, cy, r) end

---Check whether two rectangles overlap.
---@param x number
---@param y number
---@param w number
---@param h number
---@param x2 number
---@param y2 number
---@param w2 number
---@param h2 number
---@return boolean
function cherry.math.rects_overlap(x, y, w, h, x2, y2, w2, h2) end

---Check whether two circles overlap.
---@param x number
---@param y number
---@param r number
---@param x2 number
---@param y2 number
---@param r2 number
---@return boolean
function cherry.math.circles_overlap(x, y, r, x2, y2, r2) end

---Same function as vec2.from_angle.
---@param rad number
---@param len? number
---@return Vec2
function cherry.vec2.from_angle(rad, len) end
---Construct a direction vector or access standard vectors.
---@type Vec2
cherry.vec2.zero = {}
---Construct a direction vector or access standard vectors.
---@type Vec2
cherry.vec2.one = {}
---Construct a direction vector or access standard vectors.
---@type Vec2
cherry.vec2.up = {}
---Construct a direction vector or access standard vectors.
---@type Vec2
cherry.vec2.down = {}
---Construct a direction vector or access standard vectors.
---@type Vec2
cherry.vec2.left = {}
---Construct a direction vector or access standard vectors.
---@type Vec2
cherry.vec2.right = {}

---Create a seeded generator with the same operations as the default generator.
---@param seed? number
---@return Rng
function cherry.random.new(seed) end

---Convert a Lua value to JSON text. Invalid input returns nil and an error.
---@param value any
---@param opts? table pretty?, indent?
---@return string?, string?
function cherry.json.encode(value, opts) end

---Parse JSON text. A JSON null becomes cherry.json.null. Invalid input returns nil and an error.
---@param text string
---@return any, string?
function cherry.json.decode(text) end
---Use this value to keep a JSON null in a Lua list. Assigning nil would remove the entry.
---@type table
cherry.json.null = {}

---Read the wall clock in milliseconds since the Unix epoch.
---@return number
function cherry.time.now() end

---Read a monotonic clock in seconds. Subtract two readings to measure elapsed time.
---@return number
function cherry.time.clock() end

---Format a duration in seconds for display.
---@param sec number
---@return string
function cherry.time.format(sec) end

---Create a cooldown with a duration in seconds.
---@param sec number
---@return Cooldown
function cherry.time.cooldown(sec) end

---Delay a callback until calls have stopped for the given number of seconds.
---@param sec number
---@param fn function
---@return function
function cherry.time.debounce(sec, fn) end

---Limit how often a callback runs. The interval is in seconds.
---@param sec number
---@param fn function
---@return function
function cherry.time.throttle(sec, fn) end

---Check whether a keyboard key is held down.
---@param code string
---@return boolean
function cherry.input.is_down(code) end

---Read the pointer position in viewport coordinates.
---@return { x: number, y: number, buttons: integer }
function cherry.input.mouse() end

---Listen for keyboard presses and releases.
---@param fn function
---@param opts? table priority?, filter?
---@return Subscription
function cherry.input.on_key(fn, opts) end

---Damp motion, sequence tweens and callbacks, oscillate between values or group animations.
---@param cur number
---@param target number
---@param vel number
---@param smooth_time number
---@param max_speed number
---@param dt number
---@return number, number
function cherry.animation.smooth_damp(cur, target, vel, smooth_time, max_speed, dt) end

---Damp motion, sequence tweens and callbacks, oscillate between values or group animations.
---@param steps table[]
---@return Sequence
function cherry.animation.sequence(steps) end

---Damp motion, sequence tweens and callbacks, oscillate between values or group animations.
---@param from number
---@param to number
---@param duration number
---@param ease? string
---@return PingPong
function cherry.animation.ping_pong(from, to, duration, ease) end

---Damp motion, sequence tweens and callbacks, oscillate between values or group animations.
---@return AnimationGroup
function cherry.animation.group() end

---Read the current width, height, pixel ratio, time, frame duration, FPS and scale.
---@return table
function cherry.render.frame() end

---Resolve a named screen position with optional offsets.
---@param name string top_left, top_right, bottom_left, bottom_right, top_center, bottom_center, center
---@param ox? number
---@param oy? number
---@return { x: number, y: number }
function cherry.render.anchor(name, ox, oy) end

---Convert a board point to a screen point. The result also says whether it is visible.
---@param wx number
---@param wy number
---@return { x: number, y: number, visible: boolean }?
function cherry.render.project(wx, wy) end

---Convert a screen point to a board point. Returns nil while the game view is unavailable.
---@param sx number
---@param sy number
---@return { x: number, y: number }?
function cherry.render.unproject(sx, sy) end

---Get the screen box around a live entity. Set space to "world" for board units.
---@param entity Entity
---@param opts? table space? ("screen" or "world")
---@return { x: number, y: number, w: number, h: number, cx: number, cy: number, visible: boolean }?
function cherry.render.entity_bounds(entity, opts) end

---Draw text at a board point on a layer or batch.
---@param layer RenderLayer|DrawBatch RenderLayer | DrawBatch
---@param wx number
---@param wy number
---@param text string
---@param opts? table color?, size?, align?, outline?, shadow?
---@return RenderLayer|DrawBatch
function cherry.render.world_text(layer, wx, wy, text, opts) end

---Draw a line between board points on a layer or batch.
---@param layer RenderLayer|DrawBatch RenderLayer | DrawBatch
---@param x1 number
---@param y1 number
---@param x2 number
---@param y2 number
---@param opts? table color?, size?, dash?
---@return RenderLayer|DrawBatch
function cherry.render.world_line(layer, x1, y1, x2, y2, opts) end

---Check whether a key has a saved value.
---@param key string
---@return boolean
function cherry.storage.has(key) end

---List this script’s saved keys in order. Pass a prefix to narrow the list.
---@param prefix? string
---@return string[]
function cherry.storage.keys(prefix) end

---Read a saved value, or your default if the key is missing.
---@param key string
---@param default any
---@return any
function cherry.storage.get_or(key, default) end

---Replace a saved value with the result of a function. If the function fails, the old value stays. It cannot wait.
---@param key string
---@param fn function
---@return any
function cherry.storage.update(key, fn) end

---Run a function after a saved value changes. Pass nil to watch every key.
---@param key_or_nil string?
---@param fn function
---@return Subscription
function cherry.storage.watch(key_or_nil, fn) end

---Save several values together. If the function fails or the data goes over 64 KB, nothing is saved. It cannot wait.
---@param fn function
---@return any
function cherry.storage.transaction(fn) end

---Delete everything saved by this script.
---@return boolean
function cherry.storage.reset() end

---Get this script’s saved data as JSON text.
---@return string
function cherry.storage.export() end

---Load saved data from JSON text or a table. This replaces the current data unless merge is true.
---@param json_or_table string|table string | table
---@param opts? table merge?
---@return integer
function cherry.storage.import(json_or_table, opts) end

---Wait for a function or task for a limited time. Returns true and the results, or false and "timeout".
---@param sec number
---@param fn_or_task function|Task|integer
---@return boolean, any
function task.timeout(sec, fn_or_task) end

---Run a function again until it succeeds. Returning false counts as a failure. The delay is in seconds.
---@param opts_or_n integer|{ attempts: integer, delay?: number, backoff?: number } integer | { attempts: integer, delay?: number, backoff?: number }
---@param fn function
---@return boolean, any
function task.retry(opts_or_n, fn) end

---Get a function that waits until calls stop for the given time, then runs once.
---@param sec number
---@param fn function
---@return fun(...: any)
function task.debounce(sec, fn) end

---Get a function that runs at most once in the given time.
---@param sec number
---@param fn function
---@return fun(...: any)
function task.throttle(sec, fn) end

---Run up to 64 functions in order. Each one receives the previous result.
---@param fns (fun(previous: any): any)[]
---@return any[]
function task.sequence(fns) end

---Run up to 64 functions at the same time. Use max_concurrency to limit how many run at once.
---@param fns function[]
---@param opts? table max_concurrency?
---@return { ok: boolean, value: any, error: string? }[]
function task.parallel(fns, opts) end

---Cancel every task this script started, or only those in a scope.
---@param scope? Scope
---@return integer
function task.cancel_all(scope) end

---Get the running task. Returns nil outside a task.
---@return Task?
function task.current() end

---Wait until a clock time or until a function returns a value. Set game to true to use battle seconds.
---@param target number|fun(): any number | fun(): any
---@param opts? table game?, timeout?, poll?
---@return any, boolean
function task.sleep_until(target, opts) end

---Load a Cherry image, or your own image, JSON or text as inline data. Web links and file paths are rejected. The limit is 256 KiB per asset and 1 MiB in total.
---@param id string
---@param source? string
---@param opts? table kind? ("image" | "json" | "text")
---@return AssetDescriptor
function cherry.assets.load(id, source, opts) end

---Look up a loaded asset by ID. Returns nil if it is missing.
---@param id string
---@return AssetDescriptor?
function cherry.assets.get(id) end

---Check whether this script can use an asset ID.
---@param id string
---@return boolean
function cherry.assets.exists(id) end

---List the built-in assets and the ones this script loaded.
---@return AssetDescriptor[]
function cherry.assets.list() end

---Release an asset you no longer need. Built-in assets stay available.
---@param id string
---@return boolean
function cherry.assets.release(id) end

---Load several assets at once. The result lists what loaded and what failed.
---@param ids_or_map string[]|table<string, string> string[] | table<string, string>
---@return { loaded: AssetDescriptor[], failed: table }
function cherry.assets.preload(ids_or_map) end

---Start recording battle events. A recording holds up to 2,000 events or 512 KiB.
---@param opts? table events?, max_events?, max_bytes?
---@return Recorder
function cherry.replay.record(opts) end

---Stop recording and get a summary.
---@return ReplaySummary
function cherry.replay.stop() end

---List the recorded events. Filter them by name, origin or time.
---@param filter? EventName|{ event?: EventName, origin?: string, from_ms?: number, to_ms?: number } event?, origin?, from_ms?, to_ms?
---@return ReplayEvent[]
function cherry.replay.events(filter) end

---Get the recording as JSON text.
---@return string
function cherry.replay.export() end

---Load a recording from JSON text or a table. This does not change the live game.
---@param json_or_table string|table string | table
---@return ReplayLoadResult
function cherry.replay.load(json_or_table) end

---Send the recorded events to your script again. Playback never starts a battle or changes the game.
---@param opts? table speed?, on_event?, dispatch?, from?
---@return Playback
function cherry.replay.play(opts) end

---Read the recording at a time in milliseconds or an event index.
---@param time_ms_or_index number|{ time_ms?: number, index?: integer } number | { time_ms?: number, index?: integer }
---@param opts? table speed?, on_event?, dispatch?, from?
---@return ReplaySeekResult
function cherry.replay.seek(time_ms_or_index, opts) end

---Read Cherry’s language code.
---@return string
function cherry.locale.current() end

---Change Cherry’s language. The choice is saved.
---@param lang string
---@return string
function cherry.locale.set(lang) end

---Add translated text for one language. Only this script can read it.
---@param lang string
---@param strings_table table<string, string>
---@return integer
function cherry.locale.register(lang, strings_table) end

---Read a translation. If the language has none, Cherry tries English and then returns the key.
---@param key string
---@param lang? string
---@return string
function cherry.locale.get(key, lang) end

---Read a translation and fill in its {name} placeholders.
---@param key string
---@param params? table<string, any>
---@param lang? string
---@return string
function cherry.locale.format(key, params, lang) end

---Run a function when the player changes the language.
---@param fn function
---@return Subscription
function cherry.locale.on_change(fn) end

---Evaluate an easing curve at t.
---@param t number
---@return number
function cherry.math.ease.linear(t) end

---Evaluate an easing curve at t.
---@param t number
---@return number
function cherry.math.ease.in_quad(t) end

---Evaluate an easing curve at t.
---@param t number
---@return number
function cherry.math.ease.out_quad(t) end

---Evaluate an easing curve at t.
---@param t number
---@return number
function cherry.math.ease.in_out_quad(t) end

---Evaluate an easing curve at t.
---@param t number
---@return number
function cherry.math.ease.in_cubic(t) end

---Evaluate an easing curve at t.
---@param t number
---@return number
function cherry.math.ease.out_cubic(t) end

---Evaluate an easing curve at t.
---@param t number
---@return number
function cherry.math.ease.in_out_cubic(t) end

---Evaluate an easing curve at t.
---@param t number
---@return number
function cherry.math.ease.in_quart(t) end

---Evaluate an easing curve at t.
---@param t number
---@return number
function cherry.math.ease.out_quart(t) end

---Evaluate an easing curve at t.
---@param t number
---@return number
function cherry.math.ease.in_out_quart(t) end

---Evaluate an easing curve at t.
---@param t number
---@return number
function cherry.math.ease.in_sine(t) end

---Evaluate an easing curve at t.
---@param t number
---@return number
function cherry.math.ease.out_sine(t) end

---Evaluate an easing curve at t.
---@param t number
---@return number
function cherry.math.ease.in_out_sine(t) end

---Evaluate an easing curve at t.
---@param t number
---@return number
function cherry.math.ease.in_expo(t) end

---Evaluate an easing curve at t.
---@param t number
---@return number
function cherry.math.ease.out_expo(t) end

---Evaluate an easing curve at t.
---@param t number
---@return number
function cherry.math.ease.in_out_expo(t) end

---Evaluate an easing curve at t.
---@param t number
---@return number
function cherry.math.ease.in_back(t) end

---Evaluate an easing curve at t.
---@param t number
---@return number
function cherry.math.ease.out_back(t) end

---Evaluate an easing curve at t.
---@param t number
---@return number
function cherry.math.ease.in_out_back(t) end

---Evaluate an easing curve at t.
---@param t number
---@return number
function cherry.math.ease.out_bounce(t) end

---Evaluate an easing curve at t.
---@param t number
---@return number
function cherry.math.ease.out_elastic(t) end

---Restart this generator with a seed.
---@param n number
---@return Rng
function cherry.random.seed(n) end

---Pick a decimal value in a range.
---@param min? number
---@param max? number
---@return number
function cherry.random.float(min, max) end

---Pick an integer in a range.
---@param min integer
---@param max integer
---@return integer
function cherry.random.int(min, max) end

---Pick true or false using an optional probability.
---@param p? number
---@return boolean
function cherry.random.bool(p) end

---Check a random outcome with probability p.
---@param p number
---@return boolean
function cherry.random.chance(p) end

---Choose one item from a list.
---@param list T[]
---@return T?
function cherry.random.choice(list) end

---Choose one item using its weight.
---@param items table
---@return any
function cherry.random.weighted(items) end

---Shuffle a list into random order.
---@param list T[]
---@return T[]
function cherry.random.shuffle(list) end

---Choose k items from a list.
---@param list T[]
---@param k integer
---@return T[]
function cherry.random.sample(list, k) end

---Draw a number from a normal distribution.
---@param mean? number
---@param std? number
---@return number
function cherry.random.gaussian(mean, std) end

---Run functions when matching entities appear, change or leave. Pass at least one of enter, change or leave.
---@param filter table
---@param callbacks table enter?, leave?, change?
---@return Subscription
function cherry.entities.watch(filter, callbacks) end

---Get a scope that is cleaned up when the current battle ends. Call it during a battle.
---@return Scope
function cherry.session.scope() end

---Run a function when a battle starts.
---@param fn function
---@return Subscription
function cherry.session.on_start(fn) end

---Run a function when a battle ends.
---@param fn function
---@return Subscription
function cherry.session.on_end(fn) end

---Read the battle clock in seconds.
---@return number
function cherry.session.elapsed() end

---Read kills, damage, plants placed and other totals for the current battle.
---@return SessionStats
function cherry.session.stats() end

---List the stats of finished battles. Cherry keeps the last 32.
---@param limit? integer
---@return SessionStats[]
function cherry.session.history(limit) end

---Remove every listener in a group. Returns how many it removed.
---@param group string
---@return integer
function cherry.events.off_group(group) end

---Pause every listener in a group.
---@param group string
---@return integer
function cherry.events.pause_group(group) end

---Resume every paused listener in a group.
---@param group string
---@return integer
function cherry.events.resume_group(group) end

---Print matching events to the Console while you test. Use max to limit the number of lines.
---@param opts? table enabled?, events?, max?
---@return Subscription
function cherry.events.trace(opts) end

---List recent game events. Cherry keeps the last 256.
---@param filter? EventName|{ event?: EventName, origin?: string }|fun(row: EventHistoryRow): boolean EventName | { event?: EventName, origin?: string } | fun(row: EventHistoryRow): boolean
---@return EventHistoryRow[]
function cherry.events.history(filter) end

---List this script’s listeners with their group, priority and call count.
---@param event? EventName
---@return ListenerInfo[]
function cherry.events.listeners(event) end

---Turn a value into readable text, including tables and Cherry objects.
---@param value any
---@param opts? table depth?, max_chars?, show_meta?
---@return string
function cherry.inspect(value, opts) end

---Print a value as readable text and return the text.
---@param value any
---@param opts? table depth?, max_chars?, show_meta?
---@return string
function cherry.dump(value, opts) end

---Read the type of a value. Cherry objects return their own type name.
---@param value any
---@return string
function cherry.typeof(value) end

---List the methods you can call on a value.
---@param value any
---@return string[]
function cherry.methods(value) end

---Read the documentation of a function or event as a table.
---@param name string
---@return SdkDoc|EventSchema|nil
function cherry.describe(name) end

---Read help for a function or event as text.
---@param name? string
---@return string?
function cherry.help(name) end

---List every event with its phases and fields.
---@return EventSchema[]
function cherry.list_events() end

---Change game data for one item while your script runs. This needs a GP-Next host.
---@param type string
---@param id string
---@param patch table
---@return boolean
function cherry.registry.patch(type, id, patch) end

---Undo this script’s changes to one type of game data.
---@param type string
---@return boolean
function cherry.registry.restore(type) end
---Read the name of the scripting engine.
---@type string
cherry.engine = ""
---Read the installed SDK version.
---@type string
cherry.version = ""
---Read the installed Cherry version.
---@type string
cherry.cherry_version = ""

---Return live Cherry theme hex colors.
---@return {accent:any,background:any,text:any}
function cherry.theme() end

---Return whether a named capability is currently available. Built-in keys: hud.text, ui.section, ui.window, ui.find, session.watch, session.exact, clock.game, combat.native.
---@param cap CapabilityName
---@return boolean
function cherry.supports(cap) end

---Return full capability metadata { available, status, provider, reason } for a named capability.
---@param cap CapabilityName
---@return CapabilityInfo
function cherry.capability(cap) end

---List the features reported by the current host.
---@return table
function cherry.capabilities() end

---Create a retained double-buffered 2D overlay layer (max 4/script). Keeps script alive.
---@param id string
---@param opts? LayerOptions z?, space?, visible?, clip?
---@return RenderLayer
function cherry.render.layer(id, opts) end

---Read viewport dimensions, DPR and game canvas rect.
---@return {width:number,height:number,dpr:number,game_rect:table}
function cherry.render.viewport() end

---Create a pure-Lua dense DrawBatch submitted in one bridge crossing.
---@return DrawBatch
function cherry.render.batch() end

---Convert world coordinates to screen pixels.
---@param x number
---@param y number
---@return number?, number?
function cherry.render.world_to_screen(x, y) end

---Convert screen pixels to world coordinates.
---@param sx number
---@param sy number
---@return number?, number?
function cherry.render.screen_to_world(sx, sy) end

---Measure text metrics using 256-entry LRU cache.
---@param text string
---@param opts? table size?, font?, bold?
---@return {width:number,height:number,ascent:number,descent:number}
function cherry.render.measure_text(text, opts) end

---Construct a 2D vector.
---@param x? number
---@param y? number
---@return Vec2
function vec2.new(x, y) end

---Unit vector from angle in radians.
---@param rad number
---@return Vec2
function vec2.from_angle(rad) end

---Zero-allocation scalar linear interpolation.
---@param ... any
---@return number, number
function vec2.lerp_xy(...) end

---Zero-allocation Euclidean distance.
---@param ... any
---@return number
function vec2.dist_xy(...) end

---Construct clamped RGB(A) color.
---@param r number
---@param g number
---@param b number
---@param a? number
---@return Color
function color.rgb(r, g, b, a) end

---Construct clamped RGBA color.
---@param r number
---@param g number
---@param b number
---@param a number
---@return Color
function color.rgba(r, g, b, a) end

---Parse #rgb/#rgba/#rrggbb/#rrggbbaa.
---@param str string
---@param a? number
---@return Color
function color.hex(str, a) end

---Construct color from HSL.
---@param h number
---@param s number
---@param l number
---@param a? number
---@return Color
function color.hsl(h, s, l, a) end

---Return live Cherry theme colors as Color values.
---@return {accent:any,background:any,text:any}
function color.theme() end

---Linear interpolation.
---@param a number
---@param b number
---@param t number
---@return number
function animation.lerp(a, b, t) end

---Clamp v to [lo, hi].
---@param v number
---@param lo number
---@param hi number
---@return number
function animation.clamp(v, lo, hi) end

---Remap value across ranges.
---@param v number
---@param a0 number
---@param a1 number
---@param b0 number
---@param b1 number
---@param clamp? boolean
---@return number
function animation.remap(v, a0, a1, b0, b1, clamp) end

---Evaluate named easing curve.
---@param name string
---@param t number
---@return number
function animation.ease(name, t) end

---Create a pure-Lua tween.
---@param from number
---@param to number
---@param dur number
---@param ease? string
---@return Tween
function animation.tween(from, to, dur, ease) end

---Create a pure-Lua damped spring (dt clamped to 0.05s).
---@param initial number
---@param opts? table stiffness?, damping?, mass?, precision?
---@return Spring
function animation.spring(initial, opts) end

---Create a multi-stop keyframe timeline.
---@param keyframes table[]
---@return Timeline
function animation.timeline(keyframes) end

---Read live per-script performance counters.
---@return ProfileStats
function cherry.profile.stats() end

---Record a timing marker (32-entry ring buffer) and return timestamp ms.
---@param label string
---@return number
function cherry.profile.mark(label) end

---Pure-Lua timing wrapper returning elapsed ms followed by fn return values.
---@param label string
---@param fn function
---@return number, ...any
function cherry.profile.measure(label, fn) end

---Read lawn dimensions and disabled lanes.
---@return {lanes:integer,columns:integer,disabled:table}|nil
function cherry.board.size() end

---Inspect one tile; returns nil if out of bounds or level closed.
---@param lane integer
---@param col integer
---@return BoardCell|nil
function cherry.board.cell(lane, col) end

---Inspect filtered tiles (max 300).
---@param filter? table lane?, col?, has_plant?, has_zombie?, has_tomb?
---@return BoardCell[]
function cherry.board.cells(filter) end

---Best-effort planting legality heuristic and reason string.
---@param type string
---@param lane integer
---@param col integer
---@return boolean, string
function cherry.board.can_plant(type, lane, col) end

---Single-crossing filtered/sorted entity query returning pooled-safe handles.
---@param filter? table
---@return Entity[]
function cherry.entities.query(filter) end

---Find nearest matching entity and Euclidean distance.
---@param x number
---@param y number
---@param filter? table
---@return Entity?, number?
function cherry.entities.nearest(x, y, filter) end

---Look up a live cached handle by numeric ID.
---@param id integer
---@return Entity|nil
function cherry.entities.by_id(id) end

---Single-crossing per-lane aggregate counts, HP, armor, front_x and threat_score.
---@return LaneSummary[]
function cherry.entities.lane_summary() end

---Coroutine-yielding plant action returning { ok, requested, succeeded, skipped, failed, reason, cancelled }.
---@param type string
---@param where? PlantOptions lane?, col?
---@return ActionResult
function cherry.actions.plant(type, where) end

---Coroutine-yielding spawn action returning completion counts.
---@param type string
---@param opts? SpawnOptions lane?, count?, friendly?, moonwalk?, every_lane?, delay?
---@return ActionResult
function cherry.actions.spawn(type, opts) end

---Coroutine-yielding lawn switch action.
---@param id? integer
---@return ActionResult
function cherry.actions.set_lawn(id) end

---Coroutine-yielding mower restore action.
---@return ActionResult
function cherry.actions.restore_mowers() end

---Load and cache a saved local script module with cycle detection (max depth 8).
---@param name string
---@return any
function cherry.require(name) end

---Return parsed --@meta header fields for the running script.
---@return ScriptMeta
function cherry.meta() end

---Find entities within a circle in world coordinates.
---@param x number
---@param y number
---@param radius number
---@param filter? table
---@return Entity[]
function cherry.entities.in_radius(x, y, radius, filter) end

---Find entities in one lane. The top lane is 0.
---@param lane integer
---@param filter? table
---@return Entity[]
function cherry.entities.in_lane(lane, filter) end

---Find entities on a tile. The top-left tile is (0, 0).
---@param lane integer
---@param col integer
---@param filter? table
---@return Entity[]
function cherry.entities.in_cell(lane, col, filter) end

---Find entities inside a rectangle in world coordinates.
---@param x1 number
---@param y1 number
---@param x2 number
---@param y2 number
---@param filter? table
---@return Entity[]
function cherry.entities.within_area(x1, y1, x2, y2, filter) end

---Look up entities by their type.
---@param type string
---@param filter? table
---@return Entity[]
function cherry.entities.by_type(type, filter) end

---Count the entities that match the filter.
---@param filter? table
---@return integer
function cherry.entities.count(filter) end

---Keep entities for which your function returns true.
---@param fn function
---@param filter? table
---@return Entity[]
function cherry.entities.filter(fn, filter) end

---Start a query. Chain filters and finish with :first(), :count() or :collect().
---@param kind? "plant"|"zombie" "plant" | "zombie"
---@return EntityQuery
function cherry.entities.select(kind) end

---Read the current wave number.
---@return integer?
function cherry.waves.current() end

---Read the number of waves in the battle.
---@return integer?
function cherry.waves.total() end

---Send the next wave.
---@return boolean
function cherry.waves.next() end

---Set this script’s wave freeze override.
---@param on? boolean
---@return boolean
function cherry.waves.freeze(on) end

---Read the current seed slots.
---@return table
function cherry.seeds.list() end

---Read a seed by slot. The first slot is 0.
---@param slot integer
---@return string?
function cherry.seeds.get(slot) end

---Change a seed in a zero-based slot. Pass 0 for the first slot.
---@param slot integer
---@param type string
---@return boolean
function cherry.seeds.set(slot, type) end

---Read or change the cooldown of a zero-based seed slot in seconds.
---@param slot integer
---@param seconds? number
---@return number?
function cherry.seeds.cooldown(slot, seconds) end

---Apply a temporary cheat layer with { key, value } that reverts on Stop or Panic.
---@param spec table key, value
---@return Modifier
function cherry.modifiers.add(spec) end

---Shoot a straight projectile with world x/y and optional lane, vx, vy, height and enemy_type. Yields for the action result.
---@param type string
---@param opts table x, y, lane?, vx?, vy?, height?, enemy_type?
---@return ActionResult
function cherry.projectiles.spawn(type, opts) end
---Read available identifiers and register content when the host supplies a registrar.
---@type string[]
cherry.registry.plants = {}
---Read available identifiers and register content when the host supplies a registrar.
---@type string[]
cherry.registry.zombies = {}
---Read available identifiers and register content when the host supplies a registrar.
---@type string[]
cherry.registry.projectiles = {}
---Read available identifiers and register content when the host supplies a registrar.
---@type string[]
cherry.registry.effects = {}
---Read available identifiers and register content when the host supplies a registrar.
---@type string[]
cherry.registry.resources = {}
---Read available identifiers and register content when the host supplies a registrar.
---@type string[]
cherry.registry.levels = {}

---Register content through a compatible host. Check content.register first. Standalone builds cannot register new content.
---@param spec table
---@return boolean, string?
function cherry.registry.register(spec) end

---Live enemy handles, optionally including hypnotized zombies. Empty outside battle.
---@param include_friendly? boolean
---@return Zombie[]
function cherry.zombies(include_friendly) end

---Live plant handles. Empty outside battle.
---@return Plant[]
function cherry.plants() end

---Yield the managed script thread for at least 0.016 seconds on the wall clock. Raw user coroutines cannot use this wait.
---@param sec? number
function wait(sec) end

---Yield the managed script thread for at least 0.016 seconds on the battle clock. Raw user coroutines cannot use this wait.
---@param sec? number
function game_wait(sec) end

---Schedule a callback on a zero-delay wall timer, forwarding extra Lua arguments.
---@param fn fun(...:any)
---@param ... any
---@return integer
function task.spawn(fn, ...) end

---Schedule a callback in wall seconds with forwarded Lua arguments.
---@param sec number
---@param fn fun(...:any)
---@param ... any
---@return integer
function task.delay(sec, fn, ...) end

---Stop a scheduled task by its ID or handle.
---@param id integer|Task integer | Task
---@return boolean
function task.cancel(id) end

---Listen for each matching event. Call the subscription or use :unsubscribe() to stop listening.
---@overload fun(event:"wave.change",fn:fun(value:WaveInfo),opts?:table):Subscription
---@overload fun(event:"session.change",fn:fun(value:SessionEvent),opts?:table):Subscription
---@overload fun(event:"wave",fn:fun(value:WaveInfo),opts?:table):Subscription
---@overload fun(event:"session",fn:fun(value:SessionEvent),opts?:table):Subscription
---@overload fun(event:EventName,opts:table,fn:function):Subscription
---@param event EventName
---@param fn fun(payload:table)
---@param opts? table
---@return Subscription
function cherry.on(event, fn, opts) end

---Listen for the first match. Cherry removes the subscription before your callback runs.
---@overload fun(event:"wave.change",fn:fun(value:WaveInfo),opts?:table):Subscription
---@overload fun(event:"session.change",fn:fun(value:SessionEvent),opts?:table):Subscription
---@overload fun(event:"wave",fn:fun(value:WaveInfo),opts?:table):Subscription
---@overload fun(event:"session",fn:fun(value:SessionEvent),opts?:table):Subscription
---@param event EventName
---@param fn fun(payload:table)
---@param opts? table
---@return Subscription
function cherry.once(event, fn, opts) end

---Return a snapshot of the active battle session, or { phase = "none", id = nil, outcome = "unknown", ... } outside a level. Page adapter reports source = "page" and wave_origin = "page_display"|"unknown".
---@return SessionSnapshot
function cherry.session.current() end

---Watch session lifecycle transitions (entered, started, paused, resumed, wave, progress, ended). When opts.initial is true, queues one initial delivery with previous = nil and event.kind = "initial". Keeps script alive until unsubscribed.
---@param fn fun(snapshot:SessionSnapshot,previous:SessionSnapshot?,event:SessionEvent)
---@param opts? table initial?, kind?
---@return fun():boolean
function cherry.session.watch(fn, opts) end

---Create a custom section card under Scripts -> Extensions (max 8 per script). Keeps the script alive until removed or stopped. Controls persist in Cherry.lua.prefs.v1.
---@param id string string ([a-z0-9_-]{1,40})
---@param title string
---@param opts? table visible?
---@return UiContainer
function cherry.ui.section(id, title, opts) end

---Exact alias of cherry.ui.section (same Lua function object).
---@param id string string ([a-z0-9_-]{1,40})
---@param title string
---@param opts? table visible?
---@return UiContainer
function cherry.ui.group(id, title, opts) end

---Create a draggable floating window (max 4 per script). Position persists in Cherry.ui stage.plugins; hides in Cinematic mode and Panic. Keeps the script alive until removed or stopped.
---@param id string string ([a-z0-9_-]{1,40})
---@param title string
---@param opts? WindowOptions visible?, open?, width?, max_height?, anchor?, toggle_key?
---@return UiWindow
function cherry.ui.window(id, title, opts) end

---Attach to a built-in cheat control by stable ID (currently cheat.<CheatKey>). Returns nil for unknown IDs.
---@param stable_id string string ("cheat.<CheatKey>")
---@return UiFind|nil
function cherry.ui.find(stable_id) end

---Open a dialog that you can close from Lua.
---@param opts table title, message?, confirm_text?, cancel_text?, danger?, on_confirm?, on_cancel?, on_close?
---@return UiModal
function cherry.ui.modal(opts) end

---Create a script-owned floating HUD text widget (max 8 per script). Respects Edit layout and protected corner avoidance. Keeps the script alive until removed or stopped.
---@param id string string ([a-z0-9_-]{1,40})
---@param opts? HudTextOptions title?, text?, anchor?, color?, visible?
---@return HudText
function cherry.hud.text(id, opts) end

---Read a JSON copy or nil when absent.
---@param key StorageKey
---@return JSON|nil
function cherry.storage.get(key) end

---Write one script-scoped JSON value. Persistent across runs using this script ID. Omitted or nil value writes JSON null.
---@param key StorageKey
---@param value JSON
---@return true
function cherry.storage.set(key, value) end

---Remove a key, including a missing key.
---@param key StorageKey
---@return true
function cherry.storage.delete(key) end

---Remove all saved data for this script ID. Destructive.
---@return true
function cherry.storage.clear() end

---Yield the managed script thread for at least 0.016 seconds on the battle clock. Raw user coroutines cannot use this wait.
---@param seconds? number number ≤86400
function task.game_wait(seconds) end

---Yield the managed script thread for at least 0.016 seconds on the wall clock. Raw user coroutines cannot use this wait.
---@param seconds? number number ≤86400
function task.wait(seconds) end

---Write a tab-separated Info entry to the Cherry Console. Up to 30 values and 2,000 JS text units of joined output. Objects print their type.
---@param ... any
---@return nil
function print(...) end

---Write a tab-separated Warn entry to the Cherry Console. Up to 30 values and 2,000 JS text units of joined output. Objects print their type.
---@param ... any
---@return nil
function warn(...) end
---Construct a direction vector or access standard vectors.
---@type Vec2
vec2.zero = {}
---Construct a direction vector or access standard vectors.
---@type Vec2
vec2.one = {}
---Construct a direction vector or access standard vectors.
---@type Vec2
vec2.up = {}
---Construct a direction vector or access standard vectors.
---@type Vec2
vec2.down = {}
---Construct a direction vector or access standard vectors.
---@type Vec2
vec2.left = {}
---Construct a direction vector or access standard vectors.
---@type Vec2
vec2.right = {}

---Damp motion, sequence tweens and callbacks, oscillate between values or group animations.
---@param cur number
---@param target number
---@param vel number
---@param smooth_time number
---@param max_speed number
---@param dt number
---@return number, number
function animation.smooth_damp(cur, target, vel, smooth_time, max_speed, dt) end

---Damp motion, sequence tweens and callbacks, oscillate between values or group animations.
---@param steps table[]
---@return Sequence
function animation.sequence(steps) end

---Damp motion, sequence tweens and callbacks, oscillate between values or group animations.
---@param from number
---@param to number
---@param duration number
---@param ease? string
---@return PingPong
function animation.ping_pong(from, to, duration, ease) end

---Damp motion, sequence tweens and callbacks, oscillate between values or group animations.
---@return AnimationGroup
function animation.group() end

---Construct a 2D vector.
---@param x? number
---@param y? number
---@return Vec2
function cherry.vec2.new(x, y) end

---Zero-allocation scalar linear interpolation.
---@param ... any
---@return number, number
function cherry.vec2.lerp_xy(...) end

---Zero-allocation Euclidean distance.
---@param ... any
---@return number
function cherry.vec2.dist_xy(...) end

---Construct clamped RGB(A) color.
---@param r number
---@param g number
---@param b number
---@param a? number
---@return Color
function cherry.color.rgb(r, g, b, a) end

---Construct clamped RGBA color.
---@param r number
---@param g number
---@param b number
---@param a number
---@return Color
function cherry.color.rgba(r, g, b, a) end

---Parse #rgb/#rgba/#rrggbb/#rrggbbaa.
---@param str string
---@param a? number
---@return Color
function cherry.color.hex(str, a) end

---Construct color from HSL.
---@param h number
---@param s number
---@param l number
---@param a? number
---@return Color
function cherry.color.hsl(h, s, l, a) end

---Return live Cherry theme colors as Color values.
---@return {accent:any,background:any,text:any}
function cherry.color.theme() end

---Linear interpolation.
---@param a number
---@param b number
---@param t number
---@return number
function cherry.animation.lerp(a, b, t) end

---Clamp v to [lo, hi].
---@param v number
---@param lo number
---@param hi number
---@return number
function cherry.animation.clamp(v, lo, hi) end

---Remap value across ranges.
---@param v number
---@param a0 number
---@param a1 number
---@param b0 number
---@param b1 number
---@param clamp? boolean
---@return number
function cherry.animation.remap(v, a0, a1, b0, b1, clamp) end

---Evaluate named easing curve.
---@param name string
---@param t number
---@return number
function cherry.animation.ease(name, t) end

---Create a pure-Lua tween.
---@param from number
---@param to number
---@param dur number
---@param ease? string
---@return Tween
function cherry.animation.tween(from, to, dur, ease) end

---Create a pure-Lua damped spring (dt clamped to 0.05s).
---@param initial number
---@param opts? table stiffness?, damping?, mass?, precision?
---@return Spring
function cherry.animation.spring(initial, opts) end

---Create a multi-stop keyframe timeline.
---@param keyframes table[]
---@return Timeline
function cherry.animation.timeline(keyframes) end
