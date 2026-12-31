import type { EventEntry, UiView } from "../../types";
import type { Caption } from "./captions";
import type { Room, Shot } from "./sequence";

// "at" is the suggested length of this cut. Only the active
// caption advances a cut. Other cameras always display the last full pose.
export type HuntFrame = Record<string,unknown> & {
  eventId:string; motion:string; focus:string; other:string; cast:string[]; at:number;
  duration:number; elapsed:number; progress:number; take?:number; present?:string[];
  lastAction?:HuntFrame;
};
const name=(v:unknown)=>typeof v==="string"?v.trim():"";
const positive=(v:unknown)=>typeof v==="number" && Number.isFinite(v) && v>0?v:0;

export function publicHunt(e:EventEntry,primary?:"hunt"):HuntFrame|undefined {
  const p=e.payload,h=p.hunt;
  const actorLine=e.event_type==="CommunicationSent" && p.kind==="public" && name(p.body)!=="";
  if(!h || e.visibility!=="public" || p.content_hidden===true || !(actorLine || e.event_type==="KeeperBeatPlayed") ||
     p.arena || p.incident || !name(p.scene_id) || typeof h!=="object" || Array.isArray(h))return;
  const data=h as Record<string,unknown>;
  const motion=name(data.motion);
  if(!motion)return;
  const ms=positive(data.duration_ms)||positive(data.at);
  const duration=ms?Math.min(15000,Math.max(160,ms)):1900;
  const present=primary==="hunt" && Array.isArray(data.present)?data.present:
    Array.isArray(p.stage_present)?p.stage_present:data.present;
  return {...data,motion,focus:name(data.focus),other:name(data.other),
    cast:Array.isArray(data.cast)?data.cast.map(name).filter(Boolean):[],
    present:Array.isArray(present)?present.map(name).filter(Boolean):undefined,
    take:positive(data.take)||undefined,
    at:positive(data.at),eventId:e.event_id,duration,elapsed:duration,progress:1,lastAction:undefined};
}

// The board withholds the dialog from the camera while the actual emergency
// is playing. A cold mount during that window still needs the injury shots.
// A second decision for the same incident does not replay the first one.
export function rescueLeadIn(view:UiView){
  if(view.prompt || view.growth.world_ended)return;
  let first=-1,seconds=0,id="";
  for(let i=view.events.length-1;i>=0;i--){
    const e=view.events[i];
    if(e.visibility!=="public" || e.payload.content_hidden===true)continue;
    if(e.round_id!==view.round || e.event_type==="WorldStarted" || e.event_type==="CycleStarted")break;
    if(e.event_type==="InterventionDecided" || e.event_type==="InterventionTimedOut")return;
    if(e.event_type==="InterventionPrompted"){
      seconds=positive(e.payload.remaining_seconds);
      id=name(e.payload.decision_id)||e.event_id;
    }
    if(publicHunt(e))first=i;
  }
  if(first>=0 && id){
    while(first>0 && view.events[first-1].round_id===view.round &&
      view.events[first-1].event_type==="WorldAdvanced" && view.events[first-1].payload.scene_to)first--;
    return {first,seconds,id};
  }
}

// Keep ten seconds for the choice on the engine's running clock. Only
// adjust a slow or backlogged picture. Voice completion still gates the cut.
export function rescueRate(rate:number,queuedMs:number,remainingMs:number){
  if(queuedMs<=0)return rate;
  return Math.max(rate,Math.min(2,queuedMs/Math.max(1,remainingMs-10000)));
}

// Attach the timing only to the first line, never to a later page, an
// appended NPC reply or a second event whose beat_id happens to match.
export function bindHunt(lines:Caption[],events:EventEntry[]) {
  let previous=-1;
  for(const cue of lines){
    if(cue.end===previous)continue;
    previous=cue.end;
    const h=publicHunt(events[cue.end-1]);
    if(h && (cue.kind==="旁白" || cue.kind==="台词"))cue.cut={eventId:h.eventId,duration:cue.silentShot && cue.holdMs?cue.holdMs:h.duration};
  }
}

export function paintShot(shot:Shot,room:Room,progress:number,line:Caption|undefined,time:number):Shot {
  const h=room.hunt;
  if(!h)return shot;
  let camera=room;
  if(line?.cut?.eventId===h.eventId){
    const duration=line.silentShot && line.holdMs?line.holdMs:h.duration;
    const elapsed=Math.max(0,Math.min(time,duration));
    camera={...room,hunt:{...h,duration,elapsed,progress:elapsed/duration}};
  }
  return shot.from && progress<.5 ? {...shot,from:camera} : {...shot,room:camera};
}
