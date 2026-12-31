import type { EventEntry, UiView } from "../../types";
import type { Caption } from "./captions";
import { publicHunt,type HuntFrame } from "./huntPlayback.ts";
import { cycleStart } from "./sequence.ts";

const clean=(value:unknown)=>typeof value==="string"?value.trim():"";

// Only a named listener at the time of this shot may be added to a bubble.
// A future roster, a nearby player, or the previous speaker alone isn't evidence.
export function addressOathLines(lines:Caption[],view:UiView){
  const spoken=new Map<string,Caption>();
  for(const line of lines){
    if(line.kind!=="台词")continue;
    const event=view.events[line.end-1];
    const h=publicHunt(event,"hunt");
    if(!h)continue;
    const here=new Set([...h.cast,...(h.present??[])]);
    here.delete(line.speaker);
    const p=event.payload;
    const to=clean(p.npc_to)||clean(p.addressed_to);
    const named=view.characters.find(c=>c.id===to)?.name || to || line.addressedTo ||
      (h.motion==="call"?h.other:"");
    const parent=spoken.get(event.parent_event_id??"");
    const reply=parent && parent.room===line.room && parent.addressedTo===line.speaker &&
      line.round-parent.round<=1 && here.has(parent.speaker)?parent:undefined;
    const sentences=line.text.split(/(?<=[。！？!?])\s*/u);
    const calls=[...here].filter(name=>sentences.some(part=>part.startsWith(name) &&
      /^[，,！!？?…：:\s]/u.test(part.slice(name.length))));
    const addressed=calls.length===1?calls[0]:undefined;
    line.addressedTo=named?(here.has(named)?named:undefined):reply?.speaker??addressed;
    if(line.reply?.speaker!==line.addressedTo)line.reply=undefined;
    spoken.set(event.event_id,line);
  }
}

export type OathReading={
  chapter:string; timeLabel:string; intent:string;
  latest?:Caption; previous?:Caption; history:Caption[];
  sanity?:[string,number][];
  check?:{who:string;skill:string;roll:number;target:number};
  vials?:number;hits?:number;charges?:number;
};

const count=(n:unknown):n is number=>typeof n==="number" && Number.isInteger(n) && n>=0;
export const localCharges=(h?:HuntFrame)=>count(h?.charges)?h.charges:undefined;

// These are momentary measurements. Never look back for a missing value,
// especially a roll, or combine a room's sanity with the live save state.
function measurements(result:OathReading,h:HuntFrame,playing:boolean){
  const levels=h.sanity;
  if(levels && typeof levels==="object" && !Array.isArray(levels)){
    const values=levels as Record<string,unknown>;
    result.sanity=[];
    for(const name of new Set(h.cast)){
      const level=values[name];
      if(count(level))result.sanity.push([name,level]);
    }
  }
  result.charges=localCharges(h);
  if(result.charges==null && count(h.vials))result.vials=h.vials;
  if(count(h.hits))result.hits=h.hits;
  if(!playing || !h.check || typeof h.check!=="object")return;
  const {skill,who,roll,target}=h.check as Record<string,unknown>;
  if(clean(skill) && clean(who) && count(roll) && count(target))
    result.check={skill:clean(skill),who:clean(who),roll,target};
}

function connected(events:EventEntry[],a:Caption,b:Caption){
  if(a.room!==b.room || a.text===b.text || b.round-a.round>1)return false;
  if(a.end===b.end)return true;
  const first=events[a.end-1],second=events[b.end-1];
  if(second.parent_event_id===first.event_id || b.reply?.speaker===a.speaker && b.reply.text===a.text)return true;
  if(a.kind==="台词" && b.kind==="台词" && a.speaker!==b.speaker && a.round===b.round &&
    !a.addressedTo && !b.addressedTo && /[？?]$/.test(a.text)){
    const topic=publicHunt(first)?.intent;
    if(clean(topic) && topic===publicHunt(second)?.intent)return true;
  }
  function subjects(c:Caption,e:EventEntry){
    const h=publicHunt(e,"hunt");
    return [c.kind==="台词" || c.kind==="行动"?c.speaker:"",c.addressedTo,h?.focus,h?.other].filter((s):s is string=>!!s);
  }
  const left=subjects(a,first),right=subjects(b,second);
  return left.some(s=>right.includes(s) || b.text.includes(s)) || right.some(s=>a.text.includes(s));
}

// The cursor counts events, not subtitle pages. Several pages, including a
// witness's reply, can have precisely the same end. Stop at the on-air key.
export function oathReading(view:UiView,room:string,lines:Caption[],end:number,active?:Caption):OathReading{
  const events=view.events;
  const result:OathReading={chapter:"",timeLabel:"",intent:"",history:[]};
  const head=active?active.end:end;
  if(!room || head<=0 || head>events.length || active?.room && active.room!==room)return result;
  let i=active?lines.findIndex(c=>c.key===active.key && c.end===head):lines.length-1;
  if(active && i<0)return result;
  let start=cycleStart(events);
  let current=true;
  for(let k=head-1;k>=start;k--){
    const e=events[k],p=e.payload;
    if(e.visibility!=="public" || p.content_hidden===true)continue;
    if(e.event_type==="WorldAdvanced" && p.scene_to===room && p.scene_from!==room){
      start=k+1;
      break;
    }
    if(p.scene_id!==room || !p.hunt)continue;
    const h=publicHunt(e,"hunt");
    if(!h)continue;
    if(current){
      measurements(result,h,active?.end===k+1);
      current=false;
    }
    const chapter=clean(h.chapter);
    if(result.chapter && chapter && chapter!==result.chapter){
      start=k+1;
      break;
    }
    result.chapter||=chapter;
    result.timeLabel||=clean(h.timeLabel);
    result.intent||=clean(h.intent);
  }
  let adjacent=true;
  for(;i>=0 && result.history.length<8;i--){
    const c=lines[i];
    if(c.end>head)continue;
    if(c.end<=start)break;
    const e=events[c.end-1];
    if(c.silentShot || c.room!==room || c.kind==="私聊" || e.visibility!=="public" || e.payload.content_hidden===true){
      adjacent=false;
      continue;
    }
    // Reassemble only pages that have already been reached. An active
    // page still has its own clock, but a completed paragraph should not
    // read like two different narrators when the camera comes to rest.
    const later=result.history[0];
    if(c.kind==="旁白" && later?.kind==="旁白" && later.end===c.end && later.key!==active?.key){
      const joined={...later,text:c.text+later.text};
      result.history[0]=joined;
      if(result.latest===later)result.latest=joined;
      if(result.previous===later)result.previous=joined;
      continue;
    }
    if(!result.latest){
      result.latest=c;
    }else if(adjacent && connected(events,c,result.latest)){
      result.previous=c;
    }
    adjacent=adjacent && result.history.length===0;
    result.history.unshift(c);
  }
  return result;
}
