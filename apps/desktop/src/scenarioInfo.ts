/// <reference types="vite/client" />
import type { RosterPreview, ScenarioOption } from "./types";
import sizes07 from "../../../data/season07/party_sizes.json" with {type:"json"};
import sizes08 from "../../../data/season08/party_sizes.json" with {type:"json"};
import sizes11 from "../../../data/season11/party_sizes.json" with {type:"json"};
import sizes10 from "../../../data/season10/party_sizes.json" with {type:"json"};
import sizes09 from "../../../data/season09/party_sizes.json" with {type:"json"};

export const scenarioCategories = ["入门", "怪谈", "穿越", "长线", "对抗", "激斗", "其他"] as const;
export type ScenarioCategory = typeof scenarioCategories[number];
export type ScenarioInfo = {
  category: ScenarioCategory;
  genre: string;
  difficulty: string;
  duration: string;
  tip: string;
  synopsis: string;
  subtitle: string;
  role?: string;
  credit?: string;
  acts: {title:string;body:string}[];
  cast: {name:string;role:string;note:string}[];
  question: string;
  omen?: { fact: string; signs: string; amplify: string; calm: string };
};

export const mallId="偷天换日";
export const oathId="誓约之血";
export const cliffId="长夜有崖";
const edition = import.meta.env?.VITE_MGS_EDITION ||
  (typeof document!=="undefined" && document.querySelector<HTMLMetaElement>('meta[name="mgs-edition"]')?.content);
export const edition07=edition==="07";
export const edition08=edition==="08";
export const edition09=edition==="09";
export const edition10=edition==="10";
export const edition11=edition==="11";
export const huntEdition=edition09||edition10||edition11;
export const huntId=edition11?cliffId:edition10?oathId:mallId;
export const collectionEdition=edition08||huntEdition;
export const collection08=[
  {id:mallId,path:"/mall",place:"百货大楼",role:"临时保安"},
  {id:"请再上来一位",path:"/stage",place:"县文化宫",role:"道具搬运工"},
  {id:"末班渡船",path:"/ferry",place:"江边码头",role:"临时搜救队"},
] as const;
const hunt09=[{id:mallId,path:"/mall",place:"百货大楼",role:"夜班保安"}] as const;
const oath10=[{id:oathId,path:"/oath",place:"残梦事务所",role:"残梦帮派成员"}] as const;
const cliff11=[{id:cliffId,path:"/cliff",place:"501 病房",role:"病人"}] as const;
const episodes=edition11?cliff11:edition10?oath10:edition09?hunt09:collection08;
export const cliffParty=sizes11[cliffId];
export function wardMates(cast:ScenarioInfo["cast"],count:number){
  return cast.filter(p=>p.name!=="俞新杰").slice(0,6-Math.min(4,Math.max(2,count)));
}
export const case08=(id?:string)=>episodes.find(c=>c.id===id);
export function availableMember(c:RosterPreview){
  return c.hp>0&&(!("alive" in c)||c.alive!==false);
}
export function recommendedCrew(world:ScenarioOption|undefined,roster:readonly RosterPreview[]){
  const party=world?.party;
  if(!party)return [];
  const ids=roster.filter(availableMember).slice(0,Math.min(party.max,party.recommended)).map(c=>c.id);
  return ids.length>=party.min?ids:[];
}
export const entry08=(path:string)=>episodes.find(c=>c.path===path.replace(/\/$/,""))?.id??"";
export function worlds08(worlds:readonly ScenarioOption[]):ScenarioOption[]{
  const sizes:Record<string,ScenarioOption["party"]>=edition11?sizes11:edition10?sizes10:edition09?sizes09:sizes08;
  return episodes.flatMap(({id})=>{
    const w=worlds.find(w=>w.world_id===id);
    if(!w)return [];
    const limits=w.party??(sizes[id]??(id===mallId?sizes07[mallId]:undefined));
    // Both collections default to two speakers. Keep the 07 standalone settings intact.
    const party=id===mallId&&limits&&limits.min<=2&&limits.max>=2
      ? {...limits,min:2,recommended:2}:limits;
    return [{...w,name:id,party}];
  });
}

export function mallWorlds(worlds:readonly ScenarioOption[]) {
  return worlds.filter(w=>w.world_id===mallId);
}

// Import only the public brief. The script, private goals and future dialogue
// must never be pulled into the lobby, even when an old save is open.
const order = [mallId,"无光的灯塔","闹鬼屋","雪线来电","纸人开席","零点退房","请勿替人答到",
  "存档点失火了","替身先杀青","沉城第九站","双城夺灯","碎星角斗场","雾钟公馆","锈海擂台"];
const clean=(v:unknown)=>typeof v==="string"?v.trim():"";
const object=(v:unknown):v is Record<string,unknown>=>!!v&&typeof v==="object"&&!Array.isArray(v);
const rows=(v:unknown)=>Array.isArray(v)?v.filter(object):[];

export function parseIntro(source:unknown):ScenarioInfo {
  const raw=object(source)?source:{};
  const category=scenarioCategories.find(item=>item===raw.category)??"其他";
  const acts=rows(raw.acts).map(a=>({title:clean(a.title),body:clean(a.body)}))
    .filter(a=>a.title&&a.body).slice(0,4);
  const cast=rows(raw.cast).map(c=>({name:clean(c.name),role:clean(c.role),note:clean(c.note)}))
    .filter(c=>c.name);
  const o=object(raw.omen)?raw.omen:null;
  const omen=o&&{fact:clean(o.fact),signs:clean(o.signs),amplify:clean(o.amplify),calm:clean(o.calm)};
  return {
    category, genre:clean(raw.genre)||"探索", difficulty:clean(raw.difficulty)||"未知",
    duration:clean(raw.duration)||"回合待定", subtitle:clean(raw.subtitle),
    ...(clean(raw.credit)?{credit:clean(raw.credit)}:{}),
    ...(clean(raw.role)?{role:clean(raw.role)}:{}),
    synopsis:clean(raw.synopsis)||"本剧本暂未提供公开背景。",
    tip:clean(raw.tip)||"先看出战名单，进入序章了解现场。",
    question:clean(raw.question), acts, cast,
    ...(omen&&Object.values(omen).every(Boolean)?{omen}:{})
  };
}

export function publicCatalogue(files:Record<string,unknown>){
  const result=new Map<string,ScenarioInfo>();
  for(const [path,data] of Object.entries(files)){
    const id=path.match(/\/intros\/([^/]+)\.json$/)?.[1];
    if(id)result.set(id,parseIntro(data));
  }
  return result;
}

// Node's native type stripping does not install the Vite glob transform.
// The parser and catalogue builder are also usable with explicit Node fixtures.
const catalogue=publicCatalogue(import.meta.env
  ? {...(edition07||collectionEdition?{}:import.meta.glob("../../../data/season06/intros/*.json",{eager:true,import:"default"})),
     ...(edition08?import.meta.glob("../../../data/season08/intros/{请再上来一位,末班渡船}.json",{eager:true,import:"default"}):{}),
     ...(edition11?import.meta.glob("../../../data/season11/intros/长夜有崖.json",{eager:true,import:"default"})
       :edition10?import.meta.glob("../../../data/season10/intros/誓约之血.json",{eager:true,import:"default"})
       :edition09?import.meta.glob("../../../data/season09/intros/偷天换日.json",{eager:true,import:"default"})
       :import.meta.glob("../../../data/season07/intros/偷天换日.json",{eager:true,import:"default"}))}
  : {});
const unavailable=parseIntro(null);
export function scenarioInfo(world?: Pick<ScenarioOption,"world_id"> | string): ScenarioInfo {
  const id=typeof world==="string"?world:world?.world_id;
  return (id&&catalogue.get(id))||unavailable;
}

export function identity08(id:string){
  const c=case08(id);
  return c?[c.place,scenarioInfo(id).role||c.role].filter(Boolean).join(" · "):"";
}

export function ready08(world?:ScenarioOption,brief=scenarioInfo(world)){
  const p=world?.party;
  return !!(case08(world?.world_id)&&p&&[p.min,p.max,p.recommended].every(Number.isInteger)
    &&p.min>=1&&p.min<=p.recommended&&p.recommended<=p.max
    &&brief.acts.length&&brief.question&&brief.synopsis!==unavailable.synopsis);
}

export function orderedWorlds(worlds: readonly ScenarioOption[]) {
  const rank = ({world_id}: ScenarioOption) => {
    const i = order.indexOf(world_id);
    return i < 0 ? order.length : i;
  };
  return [...worlds].sort((a,b) => rank(a) - rank(b));
}
