import type { EventEntry, UiView } from "../../types";
import type { StoryLine } from "../../narrative";
import { captionsFor, type Caption } from "./captions.ts";
import { cycleStart, parallelWorld, roomsAtLine, storySteps } from "./sequence.ts";
import { sightAtSpeech, type Sight } from "./sight.ts";

// A single narration event may end with a character speaking. Reveal only
// the narrator portion already playing, even though both share an event ID.
export function throughCaption(view:UiView,end:number|null,pending?:Caption):UiView {
  if(end===null || end>=view.events.length)return view;
  const events=view.events.slice(0,end);
  const next=view.events[end];
  if(pending?.beforeReply && pending.kind==="旁白" && pending.key===next?.event_id &&
    next.visibility==="public" && next.payload.content_hidden!==true && next.event_type==="KeeperBeatPlayed") {
    const {scene_id,chapter,story_turn}=next.payload;
    events.push({...next,payload:{scene_id,chapter,story_turn,narration:pending.text}});
  }
  if(parallelWorld(view)){
    // The truncated transcript cannot undo future movement receipts. Copy
    // the positions at this cut so a replay doesn't label a future split.
    const at=new Map<string,{scene_id:string;alive:boolean}>();
    for(const room of roomsAtLine(view,end))for(const c of room.people)at.set(c.id,{scene_id:room.id,alive:c.alive});
    const characters=view.characters.map(c=>({...c,...at.get(c.id)}));
    return {...view,events,characters};
  }
  return {...view,events};
}

export type Channel = "剧情"|"对话"|"判定";
export type FeedLine = StoryLine & {
  speaker?:string; person?:string; relation?:string; question?:string; kind?:Caption["kind"]; sight?:Sight;
  room?:string; split?:boolean;
};
const important = new Set(["InterventionUsed","CharacterDied","CharacterRevived","ItemGranted",
  "EnemyDefeated","ProgressCounterUpdated","WorldEnded"]);
const mechanics = new Set(["ActionSubmitted","CheckResolved","DamageApplied","EnemyDamaged",
  "InterventionUsed","TalentTriggered","ActionRejected","WorldFactChanged","WorldEnded","EnemyDefeated",
  "CharacterDied","CharacterRevived","ItemGranted","WorldAdvanced","ProgressCounterUpdated"]);
const text=(x:unknown)=>typeof x==="string"?x.trim():"";
function name(view:UiView,id:unknown) {
  return view.characters.find(p=>p.id===id)?.name ??
    view.match_view?.players?.find(p=>p.id===id||p.name===id)?.name;
}

// No choices at this point in the scene means a normal wait. The engine
// records a cancellation without ever needing to call a provider.
function scriptHandover(e:EventEntry) {
  const p=e.payload;
  return e.visibility==="public" && p.content_hidden!==true && p.fallback==="script" &&
    !(e.event_type==="AIRequestCancelled" && (text(p.reason)||text(p.error))==="no_interaction");
}

export function handovers(view:UiView,round:number) {
  const people=new Set<string>();
  for(let i=view.events.length-1;i>=0;i--) {
    const e=view.events[i];
    if(e.event_type==="CycleStarted"||e.event_type==="WorldStarted"||e.round_id<round)break;
    if(e.round_id===round&&scriptHandover(e))
      people.add(name(view,e.actor_id)??"队员");
  }
  return [...people];
}

// Both the stage and the written feed start with the same public utterances.
// A public question may link only to an earlier, mutually addressed utterance.
export function conversation(view:UiView) {
  const rows:FeedLine[]=[];
  const sights=sightAtSpeech(view);
  for(const c of captionsFor(view)) {
    const e=view.events[c.end-1];
    if(e?.visibility!=="public")continue;
    // On a parallel opening, name the scene even in the text-only channel.
    // One spectator's transcript must not turn two distant lines into a reply.
    const room=c.room;
    const split=c.split || view.world_id==="闹鬼屋" && (room==="朝南客厅" || room==="北楼梯");
    const line:FeedLine={key:c.key,round:c.round,tone:e.event_type,text:c.text,kind:c.kind,speaker:c.speaker};
    if(parallelWorld(view) && room){
      line.room=room;
      line.split=!!split;
    }
    if(c.kind==="行动"){
      line.relation="行动";
      if(e.event_id===c.key)line.person=e.actor_id??undefined;
    }
    if(c.kind==="台词" && c.addressedTo){
      line.relation=(c.reply?"回复 ":"对 ")+c.addressedTo;
      if(c.reply)line.question=c.reply.text;
    }
    if(c.kind==="台词"&&e.event_type==="CommunicationSent") {
      line.person=e.actor_id??undefined;
      const sight=sights.get(e.event_id);
      if(sight)line.sight=sight;
    }
    if(split)line.relation=room+(line.relation?" · "+line.relation:"");
    rows.push(line);
  }
  return rows;
}

export function makeFeed(view:UiView,channel:Channel,narrate:(v:UiView,e:EventEntry)=>StoryLine|null) {
  const words=channel==="判定"?[]:conversation(view);
  if(channel==="对话")return words.filter(c=>c.kind==="台词");
  const out:FeedLine[]=[];
  const byKey=new Map(words.map(c=>[c.key,c] as const));
  const receipts=new Set([...storySteps(view.events).values()].flatMap(step=>step.moves));
  let crossing:{from:string;to:string;who:Set<string>;row:FeedLine}|undefined;
  for(let i=cycleStart(view.events);i<view.events.length;i++){
    const e=view.events[i];
    if(e.visibility!=="public")continue;
    const p=e.payload,t=e.event_type,who=name(view,e.actor_id)??"队员";
    const entry={key:e.event_id,round:e.round_id,tone:t};
    if(channel==="判定"){
      if(scriptHandover(e)){
        const stage:Record<string,string>={communication:"发言",private_reply:"私聊回应",action:"行动"};
        const type=stage[text(p.stage)]??"决策";
        const reason=text(p.reason)||text(p.error);
        const timing=t==="AIRequestTimedOut"||t==="AIRequestLate"||/timeout|late/.test(reason);
        out.push({...entry,text:who+"的"+type+(timing?"超时，":"由")+"本地剧本接管。"});
      } else if(mechanics.has(t) || (t==="KeeperBeatPlayed"&&(p.arena||p.incident))){
        const line=narrate(view,e);
        if(line)out.push(line);
      }
      continue;
    }
    const first=byKey.get(e.event_id),reply=byKey.get(e.event_id+"-npc");
    if (first||reply){
      if(first)out.push(first);
      if(reply)out.push(reply);
      continue;
    }
    const to=text(p.scene_to),from=text(p.scene_from);
    if(t==="WorldAdvanced"&&to&&!receipts.has(e.event_id)){
      // Compress one party crossing the same door. Never infer unobserved actors.
      if(!crossing||crossing.to!==to||crossing.from!==from||crossing.row.round!==e.round_id||
          crossing.row!==out[out.length-1]){
        crossing={from,to,who:new Set(),row:{...entry,text:""}};
        out.push(crossing.row);
      }
      crossing.who.add(who);
      crossing.row.text=[...crossing.who].join("、")+"前往"+to+"。";
    } else if(t==="DamageApplied" && typeof p.amount==="number" && p.amount>0) {
      out.push({...entry,text:who+"受伤，失去 "+p.amount+" 点生命。"});
    } else if(t==="EnemyDamaged" && typeof p.damage==="number" && p.damage>0) {
      out.push({...entry,text:who+"击中"+(text(p.enemy_name)||"敌人")+"，造成 "+p.damage+" 点伤害。"});
    } else if(important.has(t) || (t==="WorldAdvanced"&&typeof p.heal==="number") ||
        (t==="KeeperBeatPlayed"&&(p.arena||p.incident))){
      const line=narrate(view,e);
      if(line)out.push(line);
    }
  }
  return out;
}
