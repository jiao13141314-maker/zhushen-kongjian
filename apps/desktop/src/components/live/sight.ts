import type {UiView} from "../../types";
import {cycleStart, publicSpeech} from "./sequence.ts";

type Receipt = {round:number; room:string; text:string};
export type Sight = {room:string; facts:string[]; discoveries:Receipt[]};
const plain=(v:unknown)=>typeof v==="string"?v.trim():"";

// A speech can refer to the writing on a wall long before the narrator
// explains it. Use each speaker's own public receipts up to that line.
// Do not reconstruct them from the latest room, role profile or private notes.
export function sightAtSpeech(view:UiView):Map<string,Sight>{
  const result=new Map<string,Sight>();
  if(view.match_view)return result;
  const roster=new Set(view.characters.map(c=>c.id));
  const present=new Map<string,{round:number;room:string;facts:string[]}>();
  const finds=new Map<string,Receipt[]>();
  for(let i=cycleStart(view.events);i<view.events.length;i++){
    const e=view.events[i],p=e.payload,id=e.actor_id;
    if(!id||!roster.has(id)||e.visibility!=="public"||p.content_hidden===true)continue;
    const room=plain(p.scene_id);
    if(e.event_type==="WorldAdvanced"){
      if(plain(p.scene_to))present.delete(id);
      else if(Array.isArray(p.broadcast)){
        const facts=[...new Set(p.broadcast.map(plain).filter(Boolean))];
        if(room&&facts.length)present.set(id,{round:e.round_id,room,facts});
        else present.delete(id);
      } else if(room&&present.get(id)?.room!==room)present.delete(id);
    }else if(e.event_type==="WorldFactChanged"&&p.scope==="discovered"&&p.story_clue===true){
      const text=plain(p.field_note),at=present.get(id);
      if(!text||!room||at?.room!==room||at.round!==e.round_id)continue;
      const row={round:e.round_id,room,text};
      const older=(finds.get(id)??[]).filter(r=>r.text!==text||r.room!==room);
      finds.set(id,[row,...older.slice(0,2)]);
    }else if(e.event_type==="CommunicationSent"&&p.kind==="public"&&publicSpeech(e)){
      const at=present.get(id);
      if(!at||at.round!==e.round_id||room&&room!==at.room)continue;
      result.set(e.event_id,{room:at.room,facts:at.facts,discoveries:finds.get(id)??[]});
    }
  }
  return result;
}
