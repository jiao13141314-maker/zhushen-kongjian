import type { UiView } from "../../types";
import type { Caption } from "./captions";
import { cycleStart } from "./sequence.ts";
import { sourceFor } from "./speakers.ts";

type Transmission="phone"|"radio"|"recording"|"lift";
export type MallState={
  source?:Transmission;
  guard?: "down"|"dead";
  falling?:boolean;
  adOff:boolean;
  phone?:string;
  shutter?:"closed"|"opening"|"open";
  exited?:boolean;
  street?:boolean;
  outage?:boolean;
  deskCall?:boolean;
  lift?:"closed"|"hand"|"knock"|"open";
};
const chief="韩队长", guard="小康", repair="方师傅";
const text=(v:unknown)=>typeof v==="string"?v.trim():"";
const names=(v:unknown)=>Array.isArray(v)?v.map(text).filter(Boolean):[];
const channel=(v:unknown,name:string)=>{
  const kind=text(v && typeof v==="object" ? (v as Record<string,unknown>)[name] : v);
  if(/^(?:phone|call|电话|手机)$/.test(kind))return "phone";
  if(/^(?:radio|intercom|remote|对讲机|对讲|广播|远程)$/.test(kind))return "radio";
  if(/^(?:video|screen|recording|monitor|playback|录像|回放|监控|录音)$/.test(kind))return "recording";
  if(/^(?:local|npc|person|现场)$/.test(kind))return "npc";
};

// Only facts already reached by the public subtitle clock apply. Rebuild on
// a cut or seek, so rewinding across a branch undoes exactly that branch.
export function mallCast(view:UiView,room:string,end:number,cue?:Caption) {
  const post=room==="保安岗",atrium=room==="中庭",cctv=room==="监控室";
  const passage=room==="员工通道",dock=room==="卸货口";
  const present=new Set<string>(atrium?[guard]:room==="修鞋摊背后"?[]:[chief,guard]);
  const state:MallState={adOff:false,phone:post?repair:undefined};
  if(dock)state.shutter="closed";
  if(passage)state.lift="closed";
  let arrived=false;
  for(let i=cycleStart(view.events);i<Math.min(end,view.events.length);i++){
    const e=view.events[i],p=e.payload;
    if(e.visibility!=="public" || p.content_hidden===true)continue;
    if(dock && state.exited && e.event_type==="WorldAdvanced" && p.story_action===true && p.action_id==="在街对面交班")
      state.street=true;
    if(e.event_type!=="KeeperBeatPlayed" || p.arena || p.incident)continue;
    const here=text(p.scene_id), beat=text(p.beat_id);
    const current=i===end-1 && cue?.end===end;
    const prose=current && cue.kind==="旁白" ? cue.transcript?.text??cue.text : text(p.narration).split("\n")[0];
    if(here==="中庭"){
      if(beat==="B11b" && (!current || !cue.beforeReply || prose.includes("倒"))){
        state.guard="down";
        state.falling=current;
      }
      if(beat==="B12b")state.guard="dead";
      if(beat==="B10a")state.adOff=true;
      if(beat==="B13")arrived=true;
    }
    // Only the woman who has stepped out of the lift follows the party.
    // Mentions in footage, testimony and the badge on the trolley are not entrances.
    if((passage || dock) && here==="员工通道" && /^D1[24][ab]$/.test(beat)){
      if(passage)state.lift="open";
      const survivor=beat.endsWith("a")?"小满":"赵霞";
      if(!current || !cue.beforeReply || prose.includes(survivor)){
        present.delete(survivor==="小满"?"赵霞":"小满");
        present.add(survivor);
      }
    }
    if(dock && p.epilogue===true && /^N[1-4]$/.test(beat)){
      // A restored coda may lack the earlier door receipts. The epilogue
      // itself is public confirmation of the handover across the street.
      if(!state.exited)present.clear();
      state.exited=true;
      state.shutter="open";
      state.outage=false;
      state.street=true;
      // The witnesses who left at the loading bay come back into view only
      // when the current paragraph mentions them, not at the start of N1.
      if(current && cue.kind==="旁白"){
        const visible=cue.beforeReply ? prose : text(p.narration);
        if((beat==="N1" || beat==="N3") && visible.includes(chief))present.add(chief);
        if((beat==="N1" || beat==="N2") && visible.includes(guard))present.add(guard);
      }
      if(current && cue.kind==="台词" && text(p.npc_name))present.add(text(p.npc_name));
    }
    if(here!==room)continue;
    if(passage && state.lift!=="open" && current){
      if(beat==="D01" || (text(p.npc_name)==="门里的女人" && /伸出|手腕|袖子/.test(prose)))state.lift="hand";
      else if(text(p.npc_name)==="门里的女人")state.lift="knock";
    }
    if(dock){
      if(beat==="E01")state.outage=true;
      if(/^E02/.test(beat))state.outage=false;
      if(beat==="E11a" || beat==="E13"){
        const revealed=!current || !cue.beforeReply || /卷帘门/.test(prose);
        if(revealed)state.shutter=current?"opening":"open";
      }
      if(beat==="E14"){
        state.shutter="open";state.exited=true;
        present.clear();
      }
      if(state.exited)continue;
    }
    if(atrium && beat==="B07")state.deskCall=current;
    if(post && (/挂断|挂了电话|通话结束|手机黑了|电话断了/.test(prose) || beat==="A05" || beat==="A06"))state.phone=undefined;
    if(atrium && beat==="B13" && (!current || !cue.beforeReply || prose.includes(chief)))present.add(chief);
    // A supplied list is a snapshot of local NPCs, including silent ones.
    const explicit=Array.isArray(p.stage_present);
    if(explicit){
      present.clear();
      for(const n of names(p.stage_present))present.add(n);
    }
    for(const n of names(p.stage_exit))present.delete(n);
    if(current && cue.kind!=="台词")continue;
    const name=text(p.npc_name);
    if(!name || !text(p.npc_line))continue;
    if(passage && name==="门里的女人"){
      if(current)state.source="lift";
      continue;
    }
    const fallback=post && beat==="A03a" && name===repair && /录音|回放/.test(prose)?"recording":
      dock && beat==="E10" && name===chief?"npc":
      post && name===repair?"phone":atrium && !arrived && name===chief?"phone":
      cctv && name===repair?"recording":sourceFor(name,prose);
    const source=channel(p.stage_voice,name)??(explicit && !present.has(name) && fallback==="npc"?
      (cctv?"recording":"radio"):fallback);
    if(source==="phone" || source==="radio" || source==="recording"){
      if(!explicit)present.delete(name);
      if(source==="phone" && post)state.phone=name;
      if(current)state.source=source;
    }else if(!explicit && !names(p.stage_exit).includes(name)){
      if((dock || passage) && (name==="小满" || name==="赵霞"))
        present.delete(name==="小满"?"赵霞":"小满");
      present.add(name);
    }
  }
  if(state.guard && !atrium)present.delete(guard);
  if(!atrium)state.guard=undefined;
  return {present,state};
}
