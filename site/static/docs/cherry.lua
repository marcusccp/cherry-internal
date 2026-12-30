---@meta
-- Cherry Docs • LuaLS definitions for the replay host only.
-- Add this file to your editor's Lua workspace library. Do not execute it.
---@alias Cancel fun():boolean
---@class CherrySession
---@field id string
---@field levelName string
---@class CherrySessionEvent
---@field type 'initial'|'wave'|'ended'
---@field session CherrySession
---@field wave? integer
---@field previousWave? integer
---@field reason? string
---@class CherryCell
---@field laneIndex integer Zero-based
---@field columnIndex integer Zero-based
---@class CherryActor: CherryCell
---@field id string
---@field kind 'plant'|'zombie'
---@field codename string
---@field health {current:number,max:number}
---@class CherryLabel
local Label = {}
---@param text string
function Label:setText(text) end

cherry = {host = 'replay'}
---@param name 'game.sessions'|'game.state'|'clock'|'entities'|'board'|'combat.observe'|'ui'|'storage'|string
---@return boolean
function cherry.supports(name) end
---@param text string
---@param kind? string
---@return boolean
function cherry.notify(text,kind) end
---@param ... any
function cherry.log(...) end

game = {sessions = {}}
---@return {phase:string,levelName:string?}
function game.state() end
---@return CherrySession?
function game.sessions.current() end
---@param cb fun(event:CherrySessionEvent)
---@return Cancel
function game.sessions.watch(cb) end

board = {}
---@return CherryCell[]
function board.listCells() end
entities = {}
---@param filter? {kind?:string,laneIndex?:integer}
---@return CherryActor[]
function entities.list(filter) end

clock = {}
---@return number
function clock.now() end
---@param cb fun(tick:{deltaSeconds:number,seconds:number})
---@return Cancel
function clock.onTick(cb) end

combat = {}
---@param cb fun(hit:{targetId:string,amount:number,origin:string})
---@return Cancel
function combat.watchDamage(cb) end
ui = {}
---@param text string
---@return CherryLabel
function ui.label(text) end
storage = {}
---@param key string
---@return any
function storage.get(key) end
---@param key string
---@param value any
function storage.set(key,value) end

---@class ReplaySubscription
---@overload fun():boolean
---@field active fun(self:ReplaySubscription):boolean
---@field unsubscribe fun(self:ReplaySubscription):boolean
---@field dispose fun(self:ReplaySubscription):boolean
---@class WaveInfo
---@field wave integer
---@field waves integer

---@param event "wave.change"|"session.change"|"wave"|"session"
---@param listener fun(info:table)
---@return ReplaySubscription
function cherry.on(event,listener) end
---@param event "wave.change"|"session.change"|"wave"|"session"
---@param listener fun(info:table)
---@return ReplaySubscription
function cherry.once(event,listener) end
---@param seconds? number
function wait(seconds) end
---@param ... any
function cherry.print(...) end
---@param name string
---@return {available:boolean,status:string,provider:string,reason:string}
function cherry.capability(name) end
---@class ReplaySnapshot
---@field id string
---@field wave integer
---@field waves integer
---@field time number
---@field phase string
---@field outcome string
---@field source string
cherry.session={}
---@return ReplaySnapshot
function cherry.session.current() end
---@param fn fun(snapshot:ReplaySnapshot,previous:ReplaySnapshot?,event:table)
---@param opts? {initial?:boolean}
---@return Cancel
function cherry.session.watch(fn,opts) end
---@class ReplayHud
---@field set_text fun(self:ReplayHud,text:string):boolean
---@field set_title fun(self:ReplayHud,title:string):boolean
---@field set_color fun(self:ReplayHud,color:string):boolean
---@field visible fun(self:ReplayHud,on?:boolean):boolean
---@field remove fun(self:ReplayHud):boolean
cherry.hud={}
---@param id string
---@param opts? {title?:string,text?:string,visible?:boolean,color?:string}
---@return ReplayHud
function cherry.hud.text(id,opts) end

-- Virtual time advances for six seconds per Run.
---@param ... any
function warn(...) end
cherry.warn=warn
game_wait=wait
---@return number
function cherry.now() end
---@param ms number
---@param fn fun()
---@return integer
function cherry.after(ms,fn) end
cherry.every=cherry.after
---@param seconds number
---@param fn fun()
---@return integer
function cherry.game_after(seconds,fn) end
cherry.game_every=cherry.game_after
---@param id integer
---@return boolean
function cherry.cancel(id) end
task={cancel=cherry.cancel,wait=wait,game_wait=game_wait}
---@param seconds number
---@param fn function
---@param ... any
---@return integer
function task.delay(seconds,fn,...) end
---@param fn function
---@param ... any
---@return integer
function task.spawn(fn,...) end
---@class ReplayVector
---@field x number
---@field y number
---@field len fun(self:ReplayVector):number
vec2={}
---@param x? number
---@param y? number
---@return ReplayVector
function vec2.new(x,y) end
---@param rad number
---@return ReplayVector
function vec2.from_angle(rad) end
---@return number, number
function vec2.lerp_xy(x1,y1,x2,y2,t) end
---@return number
function vec2.dist_xy(x1,y1,x2,y2) end
cherry.vec2=vec2
animation={}
---@return number
function animation.lerp(a,b,t) end
---@return number
function animation.clamp(v,lo,hi) end
---@param clamp? boolean
---@return number
function animation.remap(v,a0,a1,b0,b1,clamp) end
cherry.animation=animation

---@class ReplayState
---@field get fun(self:ReplayState):any
---@field set fun(self:ReplayState,value:any)
---@field reset fun(self:ReplayState)
---@field update fun(self:ReplayState,fn:function)
---@field subscribe fun(self:ReplayState,fn:function):ReplaySubscription
---@field on_change fun(self:ReplayState,fn:function):ReplaySubscription
---@field unsubscribe fun(self:ReplayState,sub:ReplaySubscription|function)
---@return ReplayState
function cherry.state(initial,opts) end
---@class ReplayScope
---@field add fun(self:ReplayScope,resource:ReplaySubscription|function)
---@field defer fun(self:ReplayScope,fn:function)
---@field dispose fun(self:ReplayScope)
---@field active fun(self:ReplayScope):boolean
---@field count fun(self:ReplayScope):integer
---@return ReplayScope
function cherry.scope() end
function cherry.on_cleanup(fn) end
function cherry.capabilities() end
cherry.math = {clamp=animation.clamp, lerp=animation.lerp, remap=animation.remap, dist=vec2.dist_xy}
cherry.time = {clock=clock.now, now=cherry.now}
