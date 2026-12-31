import type { UiView } from "../../types";
import type { Caption } from "./captions";
import type { Guest, SpeakerPoint } from "./speakers";
import { anchor, caseCast, ferry, hasCaseCast, revealedAt, theatre, via } from "./caseCast.ts";
import { publicHunt } from "./huntPlayback.ts";
import { cycleStart, pixelStory, type Room } from "./sequence.ts";
import { mallCast, type MallState } from "./mallCast.ts";

export const school="妈妈来过了", shop="第三个劫匪", mall="偷天换日";
export const isEpisode07=(world?:string)=>world===school || world===shop || world===mall;
const gate="幼儿园门口", hall="营业厅", post="保安岗";
const left="左边的妈妈",right="右边的妈妈";
type Costume = "mother"|"girl"|"teacher"|"elder"|"chief"|"guard"|"repair"|"cleaner"|"manager"|"clerk"|"customer"|"officer"
  |"magician"|"assistant"|"prop"|"ticket"|"medic"|"injured"|"boatman"|"sailor"|"visitor";
export type Civilian={name:string; style:number; costume:Costume; role:string};
const person=(name:string,style:number,costume:Costume,role=""):Civilian=>({name,style,costume,role});
// Public introductions only. In particular, all four people in the store
// are treated alike. No solution, hidden role or character sheet is read.
const casts=new Map<string,Civilian[]>([
  [theatre,[person("杜衡",32,"magician","魔术师"),person("唐梨",35,"assistant","魔术助手"),person("何师傅",25,"prop","道具师")]],
  [ferry,[person("邵姨",14,"ticket","售票员"),person("许川",36,"medic","救护车司机"),
    person("陈松",33,"injured","伤员"),person("陆师傅",28,"boatman","船工"),person("小陆",38,"sailor","水手")]],
  [school,[person(left,23,"mother"),person(right,23,"mother"),person("桃桃",26,"girl"),
    person("林老师",29,"teacher","班主任"),person("老郭",25,"elder","门卫")]],
  [shop,[person("周姐",32,"manager","店长"),person("阿杰",28,"clerk","店员"),
    person("孙师傅",25,"customer","顾客"),person("程雪",35,"customer","顾客"),person("吴警官",38,"officer")]],
  [mall,[person("韩队长",22,"chief","领班"),person("小康",24,"guard","保安"),
    person("方师傅",25,"repair","修鞋匠"),person("赵霞",31,"cleaner","保洁"),person("小满",34,"cleaner","保洁")]]
]);

export type Resident=Civilian & {x:number;y:number;bound:boolean;behindGate:boolean;label:string};
export type Stage07={cast:Resident[]; phone?:string; talking?:string; target?:string; released:boolean; night?:MallState;
  revealed?:string[]; voice?:SpeakerPoint};
export function identity07(world:string,name:string){
  return casts.get(world)?.find(c=>c.name===name);
}
export function lineup07(room:Room,index:number) {
  const n=room.people.length;
  if(hasCaseCast(room.world) && n<=4)return 176+(index-(n-1)/2)*63.36;
  if(room.world===school && room.id===gate){
    return (n===1?[73]:n===2?[70,256]:[55,88,256])[index];
  }
  const span=n<=3?48:n===4?39:32;
  return 176+(index-(n-1)/2)*span;
}
const clean=(s:unknown)=>typeof s==="string"?s.trim():"";

// A hunt supplies the complete local cast. A second camera may be waiting
// for its first cut, so it must not borrow people from the older stories.
const nightWatch=new Map([
  person("老刘",25,"cleaner","夜班保洁"),person("小康",24,"guard","新保安"),
  person("韩队长",22,"chief","夜班领队"),
].map(c=>[c.name,c]));
export function huntRoster(view:UiView,room:Room,end:number,cue?:Caption):Stage07{
  const pixel=pixelStory(view);
  let names:string[]=pixel?room.hunt?.present??[]:[];
  const start=pixel?end:cycleStart(view.events);
  for(let i=start;i<end;i++){
    const e=view.events[i],p=e.payload;
    if(!Array.isArray(p.stage_present) || !publicHunt(e))continue;
    const present=p.stage_present.map(clean).filter(Boolean);
    names=p.scene_id===room.id?present:names.filter(n=>!present.includes(n));
  }
  const e=cue?.end===end && cue.kind==="台词"?view.events[end-1]:undefined;
  const local=e?.payload.scene_id===room.id;
  const talking=local && e?.event_type==="KeeperBeatPlayed"?cue?.speaker:undefined;
  const cast:Resident[]=[];
  const seats=room.people.map((_,i)=>lineup07(room,i));
  for(const name of new Set(names)){
    const profile=(view.world_id===mall?nightWatch.get(name):identity07(view.world_id,name))??
      {name,role:"",style:7+cast.length%5,costume:"visitor" as const};
    // In 3D these are only fallback slots. The projected point, not a
    // shortage of free columns on the old 2D canvas, decides visibility.
    const x=[32,320,68,284,176,104,248,140,212].find(q=>seats.every(p=>Math.abs(p-q)>=28))??176;
    seats.push(x);cast.push({...profile,x,y:107,label:name,bound:false,behindGate:false});
  }
  const source=talking?via(e?.payload.stage_voice,talking,""):undefined;
  const voice=source && source!=="npc"?anchor(room.id,source):
    talking && !names.includes(talking)?anchor(room.id,"offscreen"):undefined;
  return {cast,talking,voice,target:local?cue?.addressedTo:undefined,released:false,
    revealed:revealedAt(view,room.id,end,cue)};
}

// Roster changes follow the public cursor, never the latest server snapshot.
// A new visit discards incidental visitors from the previous visit.
export function scene07(view:UiView,room:Room,end:number,cue?:Caption,guest?:Guest):Stage07|undefined{
  const story=view.world_id,people=casts.get(story);
  if(!people)return;
  if(room.hunt)return huntRoster(view,room,end,cue);
  const id=room.id;
  if(hasCaseCast(story))return caseCast(view,room,end,cue,people,room.people.map((_,i)=>lineup07(room,i)));
  const atGate=story===school && id===gate;
  const inside=story===shop && id===hall;
  const office=story===mall && id===post;
  const fixed=atGate?[left,right,"桃桃","林老师","老郭"]:inside?["周姐","阿杰","孙师傅","程雪"]:
    office?["韩队长","小康"]:story===shop && id==="警戒线"?["吴警官"]:[];
  const shift=story===mall?mallCast(view,id,end,cue):undefined;
  const present=shift?.present??new Set(fixed), known=new Set<string>();
  const opening=cycleStart(view.events);
  let phone=shift?.state.phone, released=false;
  const local=cue?.end===end && cue.kind==="台词" && view.events[end-1]?.event_type==="KeeperBeatPlayed";
  const talking=local?cue?.speaker:undefined;
  for(let i=opening;!shift && i<end;i++){
    const e=view.events[i],p=e.payload;
    if(e.visibility!=="public" || p.content_hidden===true)continue;
    if(e.event_type==="WorldAdvanced" && p.scene_from===id && p.scene_to && p.scene_to!==id){
      present.clear();
      fixed.forEach(n=>present.add(n));
      phone=undefined;continue;
    }
    if(e.event_type!=="KeeperBeatPlayed")continue;
    const current=i===end-1 && cue?.end===end;
    const name=current && !local?"":clean(p.npc_name);
    const prose=current && cue?.kind==="旁白" ? cue.transcript?.text??cue.text : clean(p.narration).split("\n")[0];
    if(story===shop && /(?:四个人|四名人质|大家|所有人).{0,8}(?:都解开了|都松了绑|松了绑|都站了起来)|红绳全被剪断/.test(prose))released=true;
    if(clean(p.scene_id)!==id)continue;
    for(const c of people){
      if(name===c.name || prose.includes(c.name))known.add(c.name);
    }
    // Hearing a name is not proof the person is in this room.
    if(!name)continue;
    if((inside && name==="吴警官") ||
       (current && (guest?.source==="phone" || guest?.source==="radio"))){
      phone=name;
      present.delete(name);
    }else{
      if(phone===name)phone=undefined;
      present.add(name);
    }
  }
  if(talking && !shift && phone!==talking)present.add(talking);
  const assigned:Record<string,number>=atGate?{[left]:128,[right]:221,桃桃:326,林老师:291,老郭:22}:
    inside?{周姐:30,阿杰:78,孙师傅:274,程雪:322}:shift?{韩队长:26,小康:326}:{};
  const xs=room.people.map((_,i)=>lineup07(room,i));
  const cast:Resident[]=[];
  // When the whole six-person team is together the four remaining slots
  // belong to local witnesses. Retain the current speaker above all others.
  const priority=[...present].filter(n=>n===talking || n in assigned || identity07(story,n));
  if(shift){
    const order=people.map(p=>p.name);
    priority.sort((a,b)=>order.indexOf(a)-order.indexOf(b));
    if(room.people.length>=5 && priority.indexOf(talking??"")>=4)
      priority[3]=priority.pop()!;
  }else if(talking && priority.includes(talking) && priority.length>4 && !atGate){
    priority.splice(priority.indexOf(talking),1);
    priority.unshift(talking);
  }
  for(const name of priority){
    const c=identity07(story,name);
    if(!c)continue;
    const slots=shift?[291,66,247,105,26,326]:[321,31,283,69,241,111];
    const x=assigned[name]??slots.find(v=>xs.every(q=>Math.abs(q-v)>=30));
    if(x==null)continue;
    xs.push(x);
    const behindGate=atGate && c.costume==="mother";
    const bound=inside && !released;
    const label=inside && !known.has(name) ? "" : name;
    cast.push({...c,x,y:behindGate?101:bound?104:107,bound,behindGate,label});
  }
  let target=cue?.addressedTo;
  if(shift && !target && cue?.kind==="台词"){
    target=cast.find(c=>cue.text.startsWith(c.name) && /^[，、,！!？?：:]/u.test(cue.text.slice(c.name.length)))?.name;
  }
  return {cast,phone,talking,target,released,night:shift?.state,revealed:revealedAt(view,id,end,cue)};
}
