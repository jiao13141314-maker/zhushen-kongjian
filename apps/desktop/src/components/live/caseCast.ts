import type { UiView } from "../../types";
import type { Caption } from "./captions";
import type { Civilian, Resident, Stage07 } from "./scene07";
import { cycleStart, parallelWorld, type Room } from "./sequence.ts";
import { sourceFor, type SpeakerPoint } from "./speakers.ts";

export const theatre="请再上来一位", ferry="末班渡船";
export const hasCaseCast=(world?:string)=>world===theatre || world===ferry;
const clean=(s:unknown)=>typeof s==="string"?s.trim():"";
const names=(v:unknown)=>Array.isArray(v)?v.map(clean).filter(Boolean):[];

export function revealedAt(view:UiView,room:string,end:number,cue?:Caption) {
  if(!parallelWorld(view))return;
  const beats=new Set<string>();
  for(let i=cycleStart(view.events);i<Math.min(end,view.events.length);i++){
    const e=view.events[i],p=e.payload;
    if(e.visibility!=="public" || p.content_hidden===true || e.event_type!=="KeeperBeatPlayed" ||
       clean(p.scene_id)!==room || p.arena || p.incident || (cue?.beforeReply && i===cue.end-1))continue;
    const beat=clean(p.beat_id);
    if(beat)beats.add(beat);
  }
  return [...beats];
}

// These are the public people stationed at each place, not everybody in
// the cast list. Travellers can occupy just one camera at a time.
const stagePosts=new Map([["杜衡","台口"],["何师傅","道具间"]]);
// The passenger is still missing when the party boards. Neither an
// account from the banks nor a sound below deck locates him on the pier.
const ferryPosts=new Map([["邵姨","南岸码头"],["许川","北岸码头"],["陆师傅","江心趸船"]]);
const points:Record<string,number>={杜衡:31,何师傅:321,唐梨:236,邵姨:43,许川:309,陈松:36,陆师傅:316,小陆:276};
// The cast list describes the end of R1/R2. In both versions a shoe or
// an injury appears on screen before the girl herself reaches the stage.
const emerged=/唐梨(?:从柜[子门底里中]*|终于|慢慢|自己|扶着柜门)?(?:走|爬|钻|跌|迈|滚|跳)出|唐梨(?:走|站|跪|坐|跌|倒)在(?:了)?(?:舞台|台板|台上)|从柜[子门底里中]*出来的(?:姑娘|女孩|人)?(?:就)?是唐梨/;

export function via(v:unknown,name:string,body:string,remoteBank=false):SpeakerPoint["source"] {
  const code=clean(v && typeof v==="object"?(v as Record<string,unknown>)[name]:v);
  if(/^(cabinet|柜内|柜里)$/.test(code))return "cabinet";
  if(/^(lift|电梯)$/.test(code))return "lift";
  if(/^(offscreen|画外)$/.test(code))return "offscreen";
  if(/^(phone|call|电话|听筒|手机)$/.test(code))return "phone";
  if(/^(radio|remote|intercom|对讲机|广播|对讲|远程)$/.test(code))return "radio";
  if(/^(recording|screen|video|playback|录像|录音|回放)$/.test(code))return "recording";
  if(/^(local|npc|person|现场)$/.test(code))return "npc";
  const source=sourceFor(name,body.replace(/(电话那头|电话里|听筒里|话筒里|对讲机里|广播里)[，,]\s*/gu,"$1"));
  return remoteBank && source==="npc"?"phone":source;
}
export function anchor(room:string,source:SpeakerPoint["source"]):SpeakerPoint{
  if(source==="lift")return {x:99,y:54,source};
  if(room==="保安岗" && source==="phone")return {x:73,y:68,source};
  if(room==="中庭" && source==="phone")return {x:55,y:75,source};
  if(source==="cabinet")return {x:115,y:47,source};
  if(source==="recording")return {x:141,y:49,source};
  if(room==="南岸码头")return {x:65,y:61,source};
  if(room==="北岸码头")return {x:234,y:57,source};
  return {x:78,y:66,source};
}

export function caseCast(view:UiView,room:Room,end:number,cue:Caption|undefined,people:Civilian[],xs:number[]):Stage07{
  const play=view.world_id===theatre;
  const at=new Map(play?stagePosts:ferryPosts);
  let talking:string|undefined,voice:SpeakerPoint|undefined;
  const here=room.id;
  // A figure in an old photo, a recording or the search notice is not
  // a live entrance. In particular the girl's voice cannot open the cabinet.
  for(let i=cycleStart(view.events);i<Math.min(end,view.events.length);i++){
    const e=view.events[i],p=e.payload;
    if(e.visibility!=="public" || p.content_hidden===true || e.event_type!=="KeeperBeatPlayed" || p.arena || p.incident)continue;
    const current=i===end-1 && cue?.end===end;
    const scene=clean(p.scene_id) || (current?here:"");
    if(!scene)continue;
    const spoken=current && cue.kind==="台词";
    // A quoted account, a poster and an old film cannot establish a live
    // appearance. Ignore an incomplete quotation at the end of a page too.
    const prose=current && cue.kind==="旁白" && cue.beforeReply ? cue.transcript?.text??cue.text : clean(p.narration);
    const body=prose.replace(/[“「『"][^”」』"]*(?:[”」』"]|$)/gu,"")
      .split(/[。！？\n]/u).filter(s=>!/照片|海报|寻人启事|录像|胶片|银幕|幕布上|画面里|回放|好像|仿佛|如果|要是/.test(s)).join("。");
    const declared=Array.isArray(p.stage_present);
    if(declared){
      for(const [who,id] of at)if(id===scene)at.delete(who);
      for(const who of names(p.stage_present)){
        if(play && who==="唐梨"){
          if(scene!=="舞台" || via(p.stage_voice,who,body)==="cabinet")continue;
          if(current && cue.beforeReply && /^R[12]$/.test(clean(p.beat_id)) && !emerged.test(body))continue;
        }
        at.set(who,scene);
      }
    }
    const exits=names(p.stage_exit);
    for(const who of exits)if(at.get(who)===scene)at.delete(who);
    if(!declared && !exits.length){
      if(play && scene==="舞台"){
        if(/杜衡(?:在台上|站|走|把|从|正|伸|抬|拉|扶|推|弯|手|蹲|转|抓|接|向|往|穿|跪|牵|摘|松)/.test(body))at.set("杜衡",scene);
        if(/何师傅(?:站|走|从|正|推|提|抱|搬|拖|蹲|递|拉|拽|掀|拿|把)/.test(body))at.set("何师傅",scene);
        if(emerged.test(body))at.set("唐梨",scene);
      }
    }
    if(current && !spoken)continue;
    const who=clean(p.npc_name);
    if(!who || !clean(p.npc_line))continue;
    // During the opening split the driver and clerk call the opposite
    // bank. Hearing them in that camera doesn't move their bodies there.
    const across=!play && ((who==="许川" && scene==="南岸码头") || (who==="邵姨" && scene==="北岸码头"));
    let source=via(p.stage_voice,who,body,across && at.get(who)!==scene);
    if(!play && who==="陈松" && scene==="江心趸船" && at.get(who)!==scene && source==="npc")source="offscreen";
    if(play && ((who==="唐梨" && at.get(who)!==scene) || /柜[子里内中]/.test(who)) &&
       source==="npc")source=scene==="放映间"?"recording":"cabinet";
    if(source==="npc" && !exits.includes(who) && (!declared || at.get(who)===scene))at.set(who,scene);
    if(spoken && scene===here){
      talking=who;
      if(source!=="npc")voice=anchor(scene,source);
      else if(at.get(who)!==scene)voice=anchor(scene,"offscreen");
    }
  }
  const cast:Resident[]=[];
  const present=[...at].filter(([,place])=>place===here).map(([name])=>name);
  for(const name of present){
    const profile=people.find(c=>c.name===name)??{name,role:"",style:7+cast.length%5,costume:"visitor" as const};
    const x=[points[name],31,321,176,63,289,111,241].find(pos=>typeof pos==="number" && xs.every(p=>Math.abs(p-pos)>=29));
    if(x===undefined)continue;
    xs.push(x);
    cast.push({...profile,x,y:107,label:name,bound:false,behindGate:false});
  }
  const target=cue && (cue.room??clean(view.events[cue.end-1]?.payload.scene_id))===here?cue.addressedTo:undefined;
  return {cast,talking,voice,target,released:false,revealed:revealedAt(view,here,end,cue)};
}
