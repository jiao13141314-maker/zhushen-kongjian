import type { UiView } from "../../types";
import type { Caption } from "./captions";
import { cycleStart, publicSpeech, roomAtLine, roomsAtLine, type Room, type Shot } from "./sequence.ts";
import { guestAt, sourceFor, type Guest } from "./speakers.ts";
import { huntRoster, mall, scene07, type Stage07 } from "./scene07.ts";
import { publicHunt } from "./huntPlayback.ts";
import { hasCaseCast } from "./caseCast.ts";

export type Camera={room:Room; roster?:Stage07; guest?:Guest};
export type RoomFeed={active:Camera; visible:Camera[]; others:Room[]; end:number};
const clean=(v:unknown)=>typeof v==="string"?v.trim():"";
const list=(v:unknown)=>Array.isArray(v)?v.map(clean).filter(Boolean):[];

// A walking subtitle can cover several attempts interleaved with receipts.
// The camera crosses on the cut, never between members of one group.
export function cameraEnd(view:UiView,shot:Shot,p:number,cursor:number,cue?:Caption){
  if(!shot.from || !shot.moveStartKey || !shot.endKey)return cursor;
  const start=view.events.findIndex(e=>e.event_id===shot.moveStartKey);
  if(start<0)return cursor;
  if(p<.5)return Math.min(start,cursor);
  if(cue && cue.end<=start && cue.key!==shot.key)return cursor;
  const last=view.events.findIndex(e=>e.event_id===shot.endKey);
  return Math.max(cursor,last<0?start+1:last+1);
}

function localVoices(view:UiView,end:number,cue:Caption|undefined,focus:string){
  const at=new Map<string,string>(), order=new Map<string,number>();
  let remote:Guest|undefined;
  const begin=cycleStart(view.events);
  for(let i=begin;i<end;i++){
    const e=view.events[i],p=e.payload;
    if(e.visibility!=="public" || p.content_hidden===true || e.event_type!=="KeeperBeatPlayed")continue;
    const current=i===end-1 && cue?.end===end;
    const scene=clean(p.scene_id) || (current?focus:"");
    if(!scene)continue;
    if(Array.isArray(p.stage_present)){
      for(const [n,room] of at)if(room===scene)at.delete(n);
      for(const n of list(p.stage_present))at.set(n,scene);
    }
    for(const n of list(p.stage_exit))if(at.get(n)===scene)at.delete(n);
    if(current && cue.kind!=="台词")continue;
    const n=clean(p.npc_name);
    if(!n || !clean(p.npc_line))continue;
    if(!order.has(n))order.set(n,order.size);
    const channel=clean(p.stage_voice);
    const source=channel==="phone"||channel==="radio"?channel:sourceFor(n,clean(p.narration));
    if(source==="npc" && !list(p.stage_exit).includes(n))at.set(n,scene);
    else if(current && scene===focus)remote={name:n,source,style:8,side:-1};
  }
  return {at,order,remote};
}

function guestFor(room:string,voices:ReturnType<typeof localVoices>,speaker?:string){
  const resident=(name:string,side:number):Guest=>({
    name,style:[8,10,7,11,9,6,5][(voices.order.get(name)??0)%7],source:"npc",side
  });
  const locals=Array.from(voices.at).filter(([,at])=>at===room).map(([name])=>name);
  const present=speaker&&locals.includes(speaker)?speaker:locals[locals.length-1];
  const first=speaker && voices.remote?.name===speaker?voices.remote:present?resident(present,locals.indexOf(present)%2?1:-1):undefined;
  if(!first)return;
  const other=locals.find(n=>n!==first.name);
  return other?{...first,attendant:resident(other,-first.side)}:first;
}

function mallRooms(view:UiView,cameras:Camera[],end:number,active:Camera,cue?:Caption){
  for(const c of cameras)c.roster=scene07(view,c.room,end,c===active?cue:undefined);
  if(cameras.length<2)return;
  // The default mall scene kit includes travelling guards. During a split
  // each body can stand in only one place. A phone call is not an arrival.
  const owner=new Map<string,Camera>();
  const rank=["保安岗","中庭","修鞋摊背后","监控室","员工通道","卸货口"];
  const explicit=new Map<string,string>();
  for(let i=cycleStart(view.events);i<end;i++){
    const e=view.events[i],p=e.payload,scene=clean(p.scene_id);
    if(!scene || e.visibility!=="public" || p.content_hidden===true || e.event_type!=="KeeperBeatPlayed")continue;
    for(const n of list(p.stage_present))explicit.set(n,scene);
    for(const n of list(p.stage_exit))if(explicit.get(n)===scene)explicit.delete(n);
  }
  for(const camera of cameras)for(const {name} of camera.roster?.cast??[]){
    const prior=owner.get(name);
    if(!prior || explicit.get(name)===camera.room.id || (explicit.get(name)!==prior.room.id &&
        rank.indexOf(camera.room.id)>rank.indexOf(prior.room.id)))owner.set(name,camera);
  }
  if(active.roster?.talking && !active.roster.night?.source)owner.set(active.roster.talking,active);
  for(const camera of cameras)if(camera.roster)
    camera.roster.cast=camera.roster.cast.filter(c=>owner.get(c.name)===camera);
}

export function roomsForFrame(view:UiView,end:number,preferred:Room,cue?:Caption,down=false,hunting=false):RoomFeed {
  const rooms=roomsAtLine(view,end);
  const event=cue && view.events[cue.end-1];
  const speaking=event && publicSpeech(event)?event.actor_id:undefined;
  const speakerRoom=speaking && rooms.find(r=>r.people.some(c=>c.id===speaking));
  const rescue=hunting && view.prompt && rooms.find(r=>r.people.some(c=>c.id===view.prompt?.character_id));
  const focus=rescue || speakerRoom || rooms.find(r=>r.id===preferred.id);
  // Ignore an empty former post once everyone has left. A live public
  // narration can still deliberately cut away to an unoccupied location.
  const cutaway=cue?.room===preferred.id && (event?.event_type==="KeeperBeatPlayed" || cue.kind==="线索");
  const current=focus && (rescue || down || cutaway || focus.people.some(c=>c.alive)) ? focus :
    (cutaway?roomAtLine(view,end,preferred.id):rooms.find(r=>r.people.some(c=>c.alive))) || preferred;
  const occupied=rooms.filter(r=>r===current || r.people.some(c=>c.alive));
  if(!occupied.includes(current))occupied.push(current);
  const cameras:Camera[]=occupied.map(room=>({room}));
  const active=cameras.find(c=>c.room===current)!;
  if(hunting || cameras.some(c=>c.room.hunt) || view.events.slice(cycleStart(view.events),end).some(e=>e.payload.hunt && publicHunt(e))){
    for(const camera of cameras)camera.roster=huntRoster(view,camera.room,end,camera===active?cue:undefined);
  }else if(view.world_id===mall)mallRooms(view,cameras,end,active,cue);
  else if(hasCaseCast(view.world_id)){
    // Every camera must agree on how far we have read. A witness cannot
    // disappear from the other side before their arrival is on screen.
    for(const c of cameras)c.roster=scene07(view,c.room,end,c===active || event?.payload.scene_id?cue:undefined);
  }
  else {
    const voices=localVoices(view,end,cue,current.id);
    for(const c of cameras){
      const speaker=c===active && !speaking && cue?.kind==="台词"?cue.speaker:undefined;
      c.guest=guestFor(c.room.id,voices,speaker);
      if(speaker && c.guest?.name!==speaker)c.guest=guestAt(view,c.room.id,end,cue);
    }
  }
  const visible=cameras.slice(0,4);
  if(!visible.includes(active))visible[3]=active;
  const others=cameras.filter(c=>!visible.includes(c)).map(c=>c.room);
  return {active,visible,others,end};
}
