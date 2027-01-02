import type { EventEntry, UiView } from "../../types";
import type { StoryLine } from "../../narrative";
import { actionNames } from "../../narrative";
import { actionLabel, roomsFor } from "../TacticalBoard";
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

export type Channel = "剧情"|"对话"|"判定"|"综合";
export type CheckResult = {
  name: string; rolls: number[]; modifier: number; total: number; target: number; success: boolean;
};
// 判定结果的结构化信息：面板用它来画骰子与成败提示，文本仍保留在行里。
export type CheckSpec = {
  kind: "action"|"intel";
  label: string;
  attr?: string;
  rolls?: number[];
  modifier?: number;
  total?: number;
  target?: number;
  success?: boolean;
  known?: boolean;
  results?: CheckResult[];
};
export type Transition = { from: string; to: string; detail?: string };
export type FeedLine = StoryLine & {
  speaker?:string; person?:string; relation?:string; question?:string;
  kind?:Caption["kind"]|"判定"|"决策"|"转场"; sight?:Sight;
  room?:string; split?:boolean; image?:string;
  chapter?:string; check?:CheckSpec; transition?:Transition;
};
const important = new Set(["InterventionUsed","CharacterDied","CharacterRevived","ItemGranted",
  "EnemyDefeated","ProgressCounterUpdated","WorldEnded"]);
const mechanics = new Set(["ActionSubmitted","CheckResolved","DamageApplied","EnemyDamaged",
  "InterventionUsed","TalentTriggered","ActionRejected","WorldFactChanged","WorldEnded","EnemyDefeated",
  "CharacterDied","CharacterRevived","ItemGranted","WorldAdvanced","ProgressCounterUpdated"]);
const text=(x:unknown)=>typeof x==="string"?x.trim():"";
const numeric=(x:unknown,fallback=0)=>typeof x==="number"&&Number.isFinite(x)?x:fallback;
const numbers=(x:unknown)=>Array.isArray(x)?x.filter((v):v is number=>typeof v==="number"&&Number.isFinite(v)):[];
function name(view:UiView,id:unknown) {
  return view.characters.find(p=>p.id===id)?.name ??
    view.match_view?.players?.find(p=>p.id===id||p.name===id)?.name;
}
function sceneName(view:UiView,id:string){
  return roomsFor(view).find(r=>r.id===id)?.name ?? id;
}
function checkSpec(view:UiView,e:EventEntry):CheckSpec|undefined{
  const p=e.payload;
  if(e.event_type==="CheckResolved"){
    const rolls=numbers(p.rolls);
    if(!rolls.length)return undefined;
    const id=text(p.action_id);
    return {kind:"action",label:actionNames(view).get(id)??actionLabel(id),rolls,
      modifier:numeric(p.modifier),total:numeric(p.total),target:numeric(p.target),success:p.success===true};
  }
  if(e.event_type==="EnemyIntelChecked"){
    const raw=Array.isArray(p.results)?p.results:[];
    const results:CheckResult[]=raw.map(item=>{
      const row=(item&&typeof item==="object"?item:{}) as Record<string,unknown>;
      return {name:name(view,row.character_id)??"队员",rolls:numbers(row.rolls),
        modifier:numeric(row.modifier),total:numeric(row.total),target:numeric(row.target),success:row.success===true};
    }).filter(row=>row.rolls.length>0||row.target>0);
    if(!results.length)return undefined;
    return {kind:"intel",label:"被动察觉",attr:text(p.attr)||"观察",known:p.known===true,
      success:p.known===true,results};
  }
  return undefined;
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
    if(c.image)line.image=c.image;
    // 单线世界同样携带场景名：视觉小说分镜按场景切换开新段。
    // 平行世界保留原始 id 供分栏逻辑使用。
    if(room){
      line.room=parallelWorld(view)?room:(roomsFor(view).find(r=>r.id===room)?.name??room);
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
  const merged=channel==="综合";
  const words=channel==="判定"?[]:conversation(view);
  if(channel==="对话")return words.filter(c=>c.kind==="台词");
  const out:FeedLine[]=[];
  const byKey=new Map(words.map(c=>[c.key,c] as const));
  const steps=storySteps(view.events);
  const receipts=new Set([...steps.values()].flatMap(step=>step.moves));
  const stepByMove=new Map<string,{first:EventEntry;end:number;actors:string[];moves:string[]}>();
  for(const step of steps.values())for(const move of step.moves)stepByMove.set(move,step);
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
    if(merged){
      // 本地剧本接管等调度附注只留在旧的「判定」频道，不进合并后的故事流。
      if(t==="CheckResolved"){
        const spec=checkSpec(view,e);
        const line=narrate(view,e);
        if(line)out.push({...line,kind:"判定",speaker:who,check:spec});
        else if(spec)out.push({...entry,kind:"判定",speaker:who,check:spec,
          text:`${who}${spec.label}检定${spec.success?"成功":"失败"}。`});
        continue;
      }
      if(t==="EnemyIntelChecked"){
        const spec=checkSpec(view,e);
        if(spec)out.push({...entry,kind:"判定",speaker:"全队",check:spec,
          text:`全队被动察觉（${spec.attr}）：${spec.known?"看破了对方的路数":"未能看破对方的路数"}。`});
        continue;
      }
      if(t==="ActionSubmitted"||t==="TalentTriggered"){
        const line=narrate(view,e);
        if(line)out.push({...line,kind:"决策"});
        continue;
      }
    }
    const to=text(p.scene_to),from=text(p.scene_from);
    if(t==="WorldAdvanced"&&to&&(merged||!receipts.has(e.event_id))){
      if(merged){
        const toName=text(p.scene_to_name)||sceneName(view,to);
        const fromName=text(p.scene_from_name)||sceneName(view,from);
        const step=stepByMove.get(e.event_id);
        const detail=text(step?.first.payload.action_description)||text(step?.first.payload.action_name);
        const chapter=text(p.scene_chapter);
        if(!crossing||crossing.to!==to||crossing.from!==from||crossing.row.round!==e.round_id||
            crossing.row!==out[out.length-1]){
          crossing={from,to,who:new Set(),row:{...entry,kind:"转场",text:"",speaker:"",chapter,
            image:text(p.scene_image_key)||undefined,
            room:toName,transition:{from:fromName,to:toName,detail}}};
          out.push(crossing.row);
        }
        crossing.who.add(who);
        if(detail)crossing.row.transition!.detail=detail;
        if(chapter)crossing.row.chapter=chapter;
        crossing.row.room=toName;
        crossing.row.speaker=[...crossing.who].join("、");
        crossing.row.text=crossing.row.transition?.detail||`${crossing.row.speaker}前往${toName}。`;
        continue;
      }
      // Compress one party crossing the same door. Never infer unobserved actors.
      if(!crossing||crossing.to!==to||crossing.from!==from||crossing.row.round!==e.round_id||
          crossing.row!==out[out.length-1]){
        crossing={from,to,who:new Set(),row:{...entry,text:"",image:text(p.scene_image_key)||undefined}};
        out.push(crossing.row);
      }
      crossing.who.add(who);
      crossing.row.text=[...crossing.who].join("、")+"前往"+to+"。";
    } else if(t==="DamageApplied" && typeof p.amount==="number" && p.amount>0) {
      out.push({...entry,text:who+"受伤 −"+p.amount+"。"});
    } else if(t==="EnemyDamaged" && typeof p.damage==="number" && p.damage>0) {
      out.push({...entry,text:who+"击中"+(text(p.enemy_name)||"敌人")+" −"+p.damage+"。"});
    } else if(important.has(t) || (t==="WorldAdvanced"&&typeof p.heal==="number") ||
        (t==="KeeperBeatPlayed"&&(p.arena||p.incident))){
      const line=narrate(view,e);
      if(line)out.push(line);
    } else if(merged && mechanics.has(t)){
      const line=narrate(view,e);
      const last=out[out.length-1];
      if(line && !(last&&last.round===line.round&&last.kind==="决策"&&last.text===line.text))
        out.push({...line,kind:"决策"});
    }
  }
  return out;
}
