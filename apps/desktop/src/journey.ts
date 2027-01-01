import type { EventEntry, UiView } from "./types";
import { cycleStart, storyAction } from "./components/live/sequence.ts";

type Snapshot = Pick<UiView,"characters"|"events"|"scene_id"|"scene_name">;
export type Visit = {
  key:string; round:number; actors:string[]; room:string; from?:string; label:string; met:string[];
};
export type Place = {id:string; name:string; short:string};
const name=(v:unknown)=>typeof v==="string"?v.trim():"";

// Rewind each traveller separately. A saved game may have been opened while
// people were apart. An announced action or an unlocked exit never moves anyone.
export function journeyStart(view:Snapshot){
  const people=view.characters.filter(c=>c.in_lineup!==false);
  const events=view.events.slice(cycleStart(view.events)).filter(e=>e.visibility==="public" &&
    e.payload.content_hidden!==true && e.event_type!=="ActionSubmitted" && e.event_type!=="ActionIntent");
  const initial=new Map(people.map(c=>[c.id,c.scene_id||view.scene_id]));
  const living=new Set(people.filter(c=>c.alive).map(c=>c.id));
  for(let i=events.length-1;i>=0;i--){
    const e=events[i], id=e.actor_id;
    if(!id||!initial.has(id))continue;
    if(e.event_type==="WorldAdvanced" && name(e.payload.scene_to) && name(e.payload.scene_from)){
      initial.set(id,name(e.payload.scene_from));
    }
    if(e.event_type==="CharacterDied")living.add(id);
    if(e.event_type==="CharacterRevived")living.delete(id);
  }
  return {people,events,initial,living};
}

export function placeName(view:Pick<Snapshot,"scene_id"|"scene_name">,id:string){
  return (id===view.scene_id&&view.scene_name)||id||"地点待确认";
}

// The engine can interleave a walking action and a crossing for each companion.
// Resolve the group at the end of the crossing so companions using the same
// door together do not appear to split and reunite repeatedly.
export function journey(view:Snapshot){
  const {people,events,initial,living}=journeyStart(view);
  const rooms=new Map<string,Place>();
  function discover(id:string,label?:string){
    if(!id)return;
    const old=rooms.get(id);
    if(old && (!label || old.name!==id))return;
    const shown=label||placeName(view,id);
    rooms.set(id,{id,name:shown,short:shown});
  }
  const positions=new Map(initial);
  positions.forEach(id=>discover(id));
  const visits:Visit[]=[];
  const walks=new Map<string,Visit>();
  let move:Visit|undefined;
  function finish(){
    if(!move)return;
    const {actors,room}=move;
    for(const [who,at] of positions){
      if(at===room&&living.has(who)&&!actors.includes(who))move.met.push(who);
    }
    for(const who of actors)positions.set(who,room);
    visits.push(move);
    move=undefined;
  }
  const walking=new Map<string,EventEntry>();
  for(const e of events){
    const id=e.actor_id;
    if(!id||!positions.has(id))continue;
    const p=e.payload;
    if(e.event_type==="CharacterDied"||e.event_type==="CharacterRevived"){
      finish();
      if(e.event_type==="CharacterDied")living.delete(id);
      else living.add(id);
    }
    if(e.event_type!=="WorldAdvanced")continue;
    const room=name(p.scene_to);
    if(!room){
      if(!storyAction(e))continue;
      const at=name(p.scene_id)||positions.get(id)!;
      discover(at);
      if(p.walking===true){walking.set(id,e);continue}
      finish();
      visits.push({key:e.event_id,round:e.round_id,actors:[id],room:at,label:name(p.action_name),met:[]});
      continue;
    }
    const from=name(p.scene_from);
    discover(from, name(p.scene_from_name));
    discover(room, name(p.scene_to_name));
    const action=walking.get(id);
    walking.delete(id);
    const label=action?.round_id===e.round_id&&action.payload.scene_id===from?name(action.payload.action_name):"";
    if(!move||!from||from!==move.from||room!==move.room||e.round_id!==move.round||move.actors.includes(id)){
      finish();
      move={key:e.event_id,round:e.round_id,actors:[],room,from:from||undefined,label,met:[]};
    }
    move.actors.push(id);
    walks.set(e.event_id,move);
  }
  finish();
  const present=new Map(people.map(c=>[c.id,c.scene_id||positions.get(c.id)||view.scene_id]));
  present.forEach(id=>discover(id));
  discover(view.scene_id);
  const occupied=new Set(people.filter(c=>c.alive).map(c=>present.get(c.id)));
  const lastMove=[...visits].reverse().find(v=>!!v.from);
  const together=occupied.size===1&&!!lastMove?.met.length&&occupied.has(lastMove.room)&&
    lastMove.actors.some(id=>living.has(id))&&lastMove.met.some(id=>living.has(id));
  return {rooms:[...rooms.values()],people,visits,walks,present,occupied,together,events,initial};
}
