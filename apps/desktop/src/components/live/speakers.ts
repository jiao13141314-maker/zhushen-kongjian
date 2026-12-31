import type { UiView } from "../../types";
import type { Caption } from "./captions";
import { cycleStart, publicSpeech } from "./sequence.ts";

export type Source = "person"|"npc"|"phone"|"radio"|"recording"|"lift"|"offscreen"|"cabinet"|"curtain"|"window"|"intercom"|"pipe"|"quilt";
export type Point = {x:number; y:number};
export type SpeakerPoint = Point & {source:Source};
export type Guest = {name:string; source:Exclude<Source,"person"|"offscreen">; style:number; side:number; attendant?:Guest};
type CastEntry = {source:Guest["source"]; style?:number; side?:number;role?:string};

// Optional assignments for scripts which use a personal name as the label
// of a remote voice. Keyed by world, public scene and public display name.
const assignments = new Map<string,CastEntry>([
  ["沉城第九站/煤渣站/许姨",{source:"phone",side:1}],
  ["沉城第九站/白杨站/许姨",{source:"phone",side:1}],
  ["沉城第九站/日出街/许姨",{source:"phone",side:1}],
  ["沉城第九站/学堂站/宋禾",{source:"pipe",side:1}],
  ["沉城第九站/天台晾场/杜婶",{source:"pipe",side:1}],
  ["锈海擂台/双角拳台/白仔",{source:"pipe"}],
  ["锈海擂台/岸吊驾驶室/白仔",{source:"pipe"}],
  ["零点退房/旋转门/镜中的住客",{source:"phone"}],
  ["零点退房/旋转门/叫早总机",{source:"phone"}],
  ["雪线来电/雪场话务棚/邵蝉",{source:"phone"}],
  ["雪线来电/隔音廊/许有根",{source:"phone"}],
  ["零点退房/行李房/于河",{source:"curtain"}],
  ["零点退房/行李房/柜里的人",{source:"curtain"}],
  ["零点退房/发车雨棚/柜里的人",{source:"cabinet"}],
  ["零点退房/末班车/柜里的人",{source:"cabinet"}],
  ["零点退房/十七号柜/于河",{source:"cabinet"}],
  ["零点退房/廊下公话/于河",{source:"phone"}],
  ["零点退房/廊下公话/听筒",{source:"phone"}],
  ["零点退房/十七号柜/柜里的人",{source:"cabinet"}],
  ["零点退房/夜班前台/穿雨衣的客人",{source:"window",style:16}],
  ["零点退房/廊下公话/穿雨衣的客人",{source:"window",style:16}],
]);
const cast=new Map<string,CastEntry>([
  ["沉城第九站/程杏",{source:"npc",style:17,role:"邮差"}],
  ["沉城第九站/贺舟",{source:"npc",style:19,role:"检修领班"}],
  ["沉城第九站/许姨",{source:"npc",style:14,role:"邮局长"}],
  ["沉城第九站/阿柴",{source:"npc",style:13,role:"锅炉工"}],
  ["沉城第九站/杜婶",{source:"npc",style:9,role:"菜贩"}],
  ["沉城第九站/宋禾",{source:"npc",style:10,role:"教师"}],
  ["沉城第九站/小丘",{source:"npc",style:21,role:"邮差"}],
  ["沉城第九站/绒婆",{source:"quilt",side:-1}],
  ["沉城第九站/白衣人",{source:"npc",style:20}],
  ["雪线来电/彭杏",{source:"npc",style:17,role:"调度员"}],
  ["雪线来电/邵蝉",{source:"npc",style:6}],
  ["雪线来电/许有根",{source:"npc",style:13,role:"清雪车司机"}],
  ["纸人开席/牛四娘",{source:"npc",style:14,role:"掌勺人"}],
  ["纸人开席/迟小满",{source:"npc",style:17,role:"绣工"}],
  ["纸人开席/柳三刀",{source:"npc",style:8}],
  ["纸人开席/迟母",{source:"npc",style:10}],
  ["请勿替人答到/高潞",{source:"npc",style:17,role:"夜班员"}],
  ["请勿替人答到/马小川",{source:"npc",style:15,role:"前救生员"}],
  ["请勿替人答到/石沅",{source:"npc",style:10,role:"老教练"}],
  ["存档点失火了/栓子",{source:"npc",style:15,role:"修车匠"}],
  ["存档点失火了/九格",{source:"npc",style:7,role:"裁判"}],
  ["存档点失火了/白鹭",{source:"npc",style:17,role:"冠军"}],
  ["替身先杀青/罗礼",{source:"npc",style:8,role:"制片"}],
  ["替身先杀青/魏弦",{source:"npc",style:17,role:"对白替身"}],
  ["替身先杀青/徐阿照",{source:"npc",style:10,role:"放映员"}],
  ["闹鬼屋/门外的人",{source:"intercom",side:-1}],
  ["闹鬼屋/对讲机",{source:"intercom",side:-1}],
  ["闹鬼屋/梅姨",{source:"npc",style:14,side:1,role:"母亲"}],
  ["闹鬼屋/安宁",{source:"npc",style:17,side:1,role:"女儿"}],
  ["锈海擂台/闻鸥",{source:"npc",style:6,side:-1,role:"红角拳手"}],
  ["锈海擂台/范叔",{source:"npc",style:8,side:1,role:"场主"}],
  ["锈海擂台/白仔",{source:"npc",style:18,side:1,role:"潜水员"}],
  ["锈海擂台/报幕员",{source:"radio",side:1}],
  ["无光的灯塔/棠姐",{source:"radio",side:-1,role:"船长"}],
  ["无光的灯塔/小满",{source:"radio",side:-1,role:"旧录音"}],
  ["无光的灯塔/连伯",{source:"npc",style:7,role:"报务员"}],
]);
const costumes=new Map([["于灯",12],["骆琴",14],["石满",13],["于河",15],["穿雨衣的客人",16]]);
const roles=new Map([["于灯","值夜员"],["石满","司机"],["骆琴","缝纫师"]]);
export function guestRole(world:string,guest?:Guest){
  if(!guest)return;
  if(guest.source==="pipe")return world==="沉城第九站"?"传声管":"蓝管内";
  if(world==="零点退房")return roles.get(guest.name);
  return cast.get(world+"/"+guest.name)?.role;
}

export function sourceFor(name:string,body:string):Guest["source"] {
  if(/电话|听筒|话筒里|总机|来电|接线员|通话中/.test(name))return "phone";
  if(/广播|电台|对讲|扩音|喇叭|扬声器|录音|收音机/.test(name))return "radio";
  // A phone being mentioned in a sentence is not enough to move a person
  // off screen. Require a direct attribution in the public prose.
  const prose=body.split(/\n[^\n]{1,24}[：:]\s*[“「"]/u)[0];
  // The intercom can imitate someone standing in front of us. The spoken
  // line belongs to the witness, while the quotation is part of the narration.
  if(name && prose.includes("真正的"+name+"就站在旁边"))return "npc";
  if(["听筒里","电话那头","电话另一端","话筒里","电话里"].some(s=>prose.includes(s+name) ||
     prose.includes(s+"传来"+name) || prose.includes(s+"是"+name) || prose.includes(name+"的声音从"+s)))return "phone";
  if(["广播里","对讲机里","扬声器里"].some(s=>prose.includes(s+name)||prose.includes(s+"传来"+name)))return "radio";
  return "npc";
}

export function speakerId(view:UiView,cue?:Caption) {
  if(cue?.kind!=="台词")return;
  const e=view.events[cue.end-1];
  if(!e || e.event_id!==cue.key || !publicSpeech(e))return;
  const players=view.match_view?.players??[];
  return players.find(p=>p.id===e.actor_id)?.id??players.find(p=>p.name===e.actor_id)?.id??e.actor_id??undefined;
}

export function lineRoom(view:UiView,cue?:Caption) {
  if(!cue)return;
  const e=view.events[cue.end-1];
  if(!e || e.visibility!=="public" || e.payload.content_hidden===true)return;
  if(publicSpeech(e)){
    if(cue.room)return cue.room;
    let room=view.characters.find(c=>c.id===e.actor_id && c.in_lineup!==false)?.scene_id;
    if(!room)return;
    for(let i=view.events.length-1;i>=cue.end;i--){
      const future=view.events[i];
      if(future.actor_id===e.actor_id && future.event_type==="WorldAdvanced" && future.visibility==="public" &&
          future.payload.content_hidden!==true && future.payload.scene_to && typeof future.payload.scene_from==="string")
        room=future.payload.scene_from;
    }
    return room;
  }
  if(cue.kind==="线索" || (cue.kind==="行动" && e.payload.walking!==true))return cue.room;
  if(e.event_type!=="KeeperBeatPlayed")return;
  return typeof e.payload.scene_id==="string" && e.payload.scene_id.trim() || undefined;
}

const clean=(v:unknown)=>typeof v==="string"?v.trim():"";
const palette=[8,10,7,11,9,6,5];

export function guestAt(view:UiView,room:string,end:number,cue?:Caption):Guest|undefined {
  const start=cycleStart(view.events);
  const roster=new Map<string,number>();
  let guest:Guest|undefined;
  for(let i=start;i<Math.min(end,view.events.length);i++){
    const e=view.events[i],p=e.payload;
    if(e.visibility!=="public" || p.content_hidden===true)continue;
    if(e.event_type==="WorldAdvanced" && p.scene_from===room && p.scene_to!==room && p.scene_to)guest=undefined;
    if(e.event_type!=="KeeperBeatPlayed" || p.arena || p.incident)continue;
    const name=clean(p.npc_name), words=clean(p.npc_line);
    if(!name||!words){
      if(guest && guest.source!=="npc")guest=undefined;
      continue;
    }
    const scene=clean(p.scene_id);
    const beacon=view.world_id==="无光的灯塔";
    const assigned=assignments.get([view.world_id,scene||room,name].join("/"))??cast.get(view.world_id+"/"+name);
    const remote=view.world_id==="零点退房" && (
      (name==="石满" && scene==="廊下公话" && (p.beat_id==="宿_问扣" || p.beat_id==="宿_问血")) ||
      (name==="于河" && p.beat_id==="宿_两清"));
    const detected=sourceFor(name,clean(p.narration));
    const source=remote?"phone":assigned?.source==="npc"?detected:assigned?.source??detected;
    if(source==="npc"&&!roster.has(name))roster.set(name,roster.size);
    if(scene && scene!==room)continue;
    const visible=cue && i===cue.end-1 && cue.kind!=="台词";
    const prose=visible?(cue.transcript?.text??cue.text):clean(p.narration).split("\n")[0];
    const attendant:Guest|undefined=beacon && source==="radio" && prose.includes("连伯")
      ? {name:"连伯",source:"npc",style:7,side:1}:undefined;
    if(visible && (source!=="npc" || !prose.includes(name))){
      if(attendant)guest=attendant;
      continue;
    }
    const slot=roster.get(name)??0;
    const costume=view.world_id==="零点退房"?costumes.get(name):undefined;
    guest={name,source,style:assigned?.style??costume??palette[slot%palette.length],side:assigned?.side??(slot%2?-1:1),attendant};
  }
  return guest;
}

// Do not put a new face in front of another actor, an enemy or an exit.
export function guestPosition(guest:Guest,xs:number[],enemies:boolean):Point {
  const positions=guest.side===1?[308,44,278,74]:[44,308,74,278];
  const room=positions.find(x=>(x<270||!enemies)&&xs.every(n=>Math.abs(n-x)>28));
  return {x:room??(enemies?26:326),y:103};
}

// Score all page breaks together. A short first sentence can be a much
// better break than cutting a noun in half to fill the first page.
export function dialoguePages(text:string,capacity:number) {
  const chars=Array.from(text);
  const limit=Math.max(8,Math.floor(capacity));
  const items:{text:string;start:number;end:number}[]=[];
  const n=chars.length;
  if(!n)return items;
  if(n<=limit)return [{text,start:0,end:1}];
  const cost=new Array<number>(n+1).fill(Infinity),next:number[]=[];
  cost[n]=0;
  const min=Math.min(10,Math.ceil(limit/2));
  for(let i=n-1;i>=0;i--){
    for(let j=i+1;j<=Math.min(i+limit,n);j++){
      const len=j-i;
      let penalty=10+Math.pow(1-len/limit,2)*8+Math.max(0,min-len)*2;
      if(j<n){
        if(/[。！？；…!?，、,：:”’」』）]/u.test(chars[j]) || /[“‘「『（]/u.test(chars[j-1]))penalty+=100;
        else if(/[。！？；…!?”」』]/u.test(chars[j-1]))penalty+=0;
        else if(/[，、,：:\s]/u.test(chars[j-1]))penalty+=4;
        else penalty+=20;
      }
      if(cost[j]+penalty<cost[i]){cost[i]=cost[j]+penalty;next[i]=j;}
    }
  }
  // Give short replies enough time even when they are a separate last page.
  let units=0;
  for(let i=0;i<n;i=next[i]){
    const to=next[i],start=units;
    units+=Math.max(min,to-i);
    items.push({text:chars.slice(i,to).join(""),start,end:units});
  }
  for(const item of items){item.start/=units;item.end/=units;}
  return items;
}
