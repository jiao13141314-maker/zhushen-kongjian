import type { UiView } from "../../types";
import type { Caption } from "./captions";
import { publicHunt, type HuntFrame } from "./huntPlayback.ts";
import { cycleStart } from "./sequence.ts";

const clean=(value:unknown)=>typeof value==="string"?value.trim():"";

export function roomWounds(h?:HuntFrame):[string,number][] {
  if(!h || !h.wounds || typeof h.wounds!=="object" || Array.isArray(h.wounds))return [];
  const marks=h.wounds as Record<string,unknown>;
  const result:[string,number][]=[];
  for(const name of new Set([...h.cast,...h.present??[]])){
    const n=marks[name];
    if(typeof n==="number" && Number.isInteger(n) && n>=0 && n<=3)result.push([name,n]);
  }
  return result;
}

// The hospital clock and verified observations travel with the audience.
// Only the active room supplies the local objective and injuries. A first
// visit starts blank until its own public camera is actually on screen.
export function cliffReadings(view:UiView,end:number,active?:Caption){
  const clues=new Set<string>();
  let timeLabel="",chapter="",isDay=false,countdown:number|undefined;
  const head=active?.end??end;
  if(head>=0 && head<=view.events.length)for(let i=cycleStart(view.events);i<head;i++){
    const e=view.events[i];
    if(!e.payload.hunt)continue;
    const h=publicHunt(e,"hunt");
    if(!h)continue;
    timeLabel=clean(h.timeLabel)||timeLabel;
    chapter=clean(h.chapter)||chapter;
    if(typeof h.isDay==="boolean")isDay=h.isDay;
    const n=h.countdown;
    countdown=typeof n==="number" && Number.isInteger(n) && n>=1 && n<=5?n:undefined;
    if(active?.beforeReply && i===head-1)continue;
    if(Array.isArray(h.clues))for(const value of h.clues){
      const note=clean(value);
      if(note)clues.add(note);
    }
  }
  return {timeLabel,chapter,isDay,countdown,clues:[...clues]};
}
