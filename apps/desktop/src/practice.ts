// Isolated, deterministic teaching snapshots. This module never imports the native
// bridge, touches a save slot, or changes the outcomes of a real game.
import shen from "../../../data/characters/R01.json" with {type:"json"};
import meng from "../../../data/characters/R02.json" with {type:"json"};
import lan from "../../../data/characters/R03.json" with {type:"json"};
import shop from "../../../data/shop.json" with {type:"json"};
import constants from "../../../data/constants.json" with {type:"json"};
import innate from "../../../data/talents/innate.json" with {type:"json"};
import inborn from "../../../data/talents/inborn.json" with {type:"json"};
import returns from "./trainingReturns.json" with {type:"json"};
import type {CharacterView, EventEntry, InnateTalentView, ScenarioOption, ShopItemView, UiView} from "./types";

export const exercises:ScenarioOption[]=[
  {world_id:"无光的灯塔",name:"无光的灯塔",world_tier:1,description:"风暴过后，守塔小队抵达一座没有灯光的灯塔。潮水只给他们一夜时间。"},
  {world_id:"闹鬼屋",name:"闹鬼屋",world_tier:1,description:"贝德福德街角的砖房闹了许多年。今晚，小队要弄清是什么让房间在夜里出声。"}
];
export const practiceRoster=[shen,meng,lan].map(card=>{
  // 练习只展示同一份天赋说明，实际使用记录由正式对局的引擎提供。
  const id = innate.starters[card.id as keyof typeof innate.starters];
  const def = innate.talents.find(t => t.talent_id === id);
  const innate_talent:InnateTalentView|undefined = def && {talent_id:def.talent_id, rank:"D",
    name:def.name, description:def.description, motto:def.motto, marks:0, clears:0};
  const fixed = inborn.starters[card.id as keyof typeof inborn.starters];
  const inborn_talent = inborn.talents.find(t => t.talent_id === fixed);
  return {...card, hp:card.status.hp, max_hp:card.status.max_hp, personal_points:0, innate_talent, inborn_talent};
});
export const practiceShop:ShopItemView[]=shop.items
  .map(item=>({...{max_hp_bonus:0,modifier:0,attribute:"",applicable_actions:[]},...item,kind:item.kind as ShopItemView["kind"]}));
const scope=practiceShop.find(item=>item.item_id==="SHOP_SCOPE")!;
export const guidedShop=[scope,...practiceShop.filter(item=>item!==scope).slice(0,2)];
export const practiceRules={
  budget:Math.floor(constants.treasury.initial_balance*constants.treasury.run_budget_ratio),
  rewrite:constants.interventions.rewrite_fact,
  points:shop.personal_points_by_grade.A,
  scope:scope.price
};
const rooms=[
  [
    ["滩头","黑潮滩","搁浅的小艇","退潮的礁石滩","没有灯光的灯塔"],
    ["守望屋","守望屋","冷透的煤油灯","墙角的电闸箱","通往灯塔的窄门"],
    ["灯室","灯室","蒙盐的透镜","空着的灯座","向下的石阶"],
    ["灯室","灯室","擦亮的透镜","微微发热的灯座"],
    ["灯室","灯室","转动的透镜","海上传来船笛声"]
  ],[
    ["街道","贝德福德街","钻满藤蔓的砖房","虚掩的前门"],
    ["书房","书房","摊开的皮面日记","轻微晃动的书柜","向下的木门"],
    ["地窖","地窖","歪斜的符号","缠着锁链的木箱"],
    ["地窖","地窖","冷风穿过石墙","残缺的祭文"],
    ["地窖","地窖","消失的符号","平静的烛光"]
  ]
];
const goals=[
  ["在潮水回落前重新点亮灯塔","查明守塔人最后一晚留下了什么"],
  ["查明这栋房子夜里作响的原因","让地窖里的旧仪式停下来"]
];

export interface PracticeState {
  guided:boolean; world:number; ids:string[]; stage:number; changed:boolean;
  returned?:boolean;
}
// Safe rehearsal for every lineup, with no fatal choice or rescue charge.
export function advancePractice(state:PracticeState):PracticeState{
  if(state.stage>=4)return state;
  const stage=state.ids.length===1&&state.stage===1?3:state.stage+1;
  return {...state,stage};
}

export function practiceView(state:PracticeState):UiView{
  const {world,stage,changed,ids}=state;
  const lighthouse=world===0;
  const ended=stage>=4;
  const scene=rooms[world][stage],scenario=exercises[world];
  const [scene_id,scene_name,...visible_information]=scene;
  const [lead,front=lead,medic=lead]=ids;
  const costs=constants.interventions;
  const spent=changed?costs.rewrite_fact:0;
  const used=Number(changed),available=costs.per_world_limit-used;
  const switchName=lighthouse?"电闸":"书柜开关";
  // Only the healthy purchase receipts belong to this rehearsal.
  const results=ended&&state.returned?returns.healthy.filter(v=>ids.includes(v.bill.character_id)):[];
  const squad:CharacterView[]=practiceRoster.map(card=>{
    const result=results.find(x=>x.bill.character_id===card.id);
    const bonus=ended&&ids.includes(card.id)?shop.personal_points_by_grade.A:0;
    return {...card,alive:true,hp:result?.hp??card.hp,max_hp:result?.max_hp??card.max_hp,
      attributes:result?.attributes??card.attributes,equipment:result?.equipment??card.equipment,
      innate_talent:result?.talent as InnateTalentView|undefined??card.innate_talent,
      personal_talents:result?.personal_talents??[],bloodline:result?.bloodline??null,
      personal_talent_names:result?.personal_talents.map(id=>practiceShop.find(x=>x.item_id===id)?.name??id)??[],
      in_lineup:ids.includes(card.id),scene_id:ids.includes(card.id)?scene_id:"",
      personal_points:result?.bill.after??bonus,
      current_goal:card.id===front&&front!==lead?(lighthouse?"查清通往灯室的路线":"找到通往地窖的入口"):card.current_goal};
  });
  const events:EventEntry[]=[];
  const event=(round_id:number,event_type:string,actor_id:string|null,payload:Record<string,unknown>)=>{
    const seq=events.length+1;events.push({event_id:"practice-"+seq,actor_id,target_id:null,event_type,payload,visibility:"public",source:"program",round_id,save_seq:seq,timestamp:"",parent_event_id:null,correlation_id:"practice"});
  };
  const story=(round:number,narration:string)=>event(round,"KeeperBeatPlayed",null,{narration});
  const talk=(round:number,who:string,body:string)=>event(round,"CommunicationSent",who,{body,kind:"public"});
  const move=(round:number,to:number)=>ids.forEach(id=>{event(round,"WorldAdvanced",id,{scene_from:rooms[world][to-1][0],scene_to:rooms[world][to][0]})});
  event(1,"WorldStarted",null,{name:scenario.name});
  story(1,lighthouse?"风暴刚退，潮水一下一下拍在黑色礁石上。远处的灯塔像一根熄灭的火柴。":"窗帘后面像有谁挪了一步，门廊的旧木板在夜风里轻轻呻吟。");
  talk(1,lead,lighthouse?"船上没人，缆绳却系得很牢。有人比我们先上岸。":"门口的泥脚印只有进去的，没有出来的。");
  talk(1,front,lighthouse?"沿海堤走。守望屋里也许有线索。":"门没锁，我先去看看。");
  if(stage>=1){
    move(2,1);
    event(2,"ActionSubmitted",lead,{action_id:lighthouse?"读值班日志":"读日记",intent:lighthouse?"翻到值班日志最后一页，辨认被海水泡开的字。":"翻开书桌上那本皮面日记。"});
    event(2,"CheckResolved",lead,{action_id:lighthouse?"读值班日志":"读日记",rolls:[4,5,3],modifier:3,total:15,target:14,success:true});
    talk(2,lead,lighthouse?"最后一行写着，备用线路还能用。":"日记里提到，夜里的声响来自地窖中的仪式。");
    talk(2,medic,lighthouse?"电闸还关着，楼梯上一点光也没有。":"书柜后面有风。这里像是有个开关。");
    if(changed){
      event(2,"InterventionUsed","main_god",{kind:"rewrite_fact",fact_id:switchName,cost:costs.rewrite_fact});
      story(2,lighthouse?"电闸深处传来一声闷响。墙里的电线嗡嗡作响，楼梯一层层亮了起来。":"墙里一声轻响，书柜滑开了半尺，露出一道向下的门。");
    }
  }
  if(stage>=2){
    if(!changed)talk(2,front,lighthouse?"备用电闸合上了，可以上楼了。":"找到开关了。小心台阶。");
    move(3,2);
    if(ids.length>1){
      story(3,lighthouse
        ?(changed?"楼梯灯照出两颗锈断的螺栓。走在最前面的人及时收手，避开了松脱的扶手。":"浪头撞上塔身。听见金属的脆响，前锋沿内墙蹲下，扶手擦过肩头掉进海里。")
        :(changed?"书柜后的灯映出了脚下的裂纹。队伍避开薄木板，踩着横梁下了地窖。":"地板发出一声空响。前锋用鞋跟探了探，在旁边找到了支撑的横梁。"));
      talk(3,front,lighthouse?"贴着里侧走，别碰栏杆。":"踩着我的脚印过来，下面是空的。");
    }
  }
  if(stage>=3)talk(4,squad.find(c=>c.in_lineup&&c.alive)?.id??lead,lighthouse?"透镜擦干净了，试试点灯。":"我看清那些刻痕了，把祭文连在一起试试。");
  if(ended){
    story(5,lighthouse?"镜片聚起一束苍白的光。海雾被劈开，远处有船笛遥遥回应。":"最后一道符号从墙上褪去。楼上那座停了许多年的挂钟又开始走了。");
    event(5,"WorldEnded",null,{reason:"world_cleared"});
    for(const c of squad.filter(c=>c.in_lineup&&c.alive))event(5,"PersonalPointsAwarded",c.id,{amount:shop.personal_points_by_grade.A,balance:shop.personal_points_by_grade.A});
    for(const r of results)for(const p of r.bill.purchases)event(5,"ShopPurchase",r.bill.character_id,{...p});
  }
  const {budget}=practiceRules;
  return {world_id:scenario.world_id,world_name:scenario.name,round:stage+1,max_rounds:0,phase:ended?"world_end":"communication",scene_id,scene_name,visible_information,
    public_objectives:goals[world].map((description,i)=>({description,completed:ended||stage>0&&i===(lighthouse?1:0)})),
    editable_facts:stage===1&&!changed?[{fact_id:switchName,value:false,allowed_values:[false,true]}]:[],
    scenarios_played:[scenario.name],air_drop_items:[],characters:squad,enemies:[],
    treasury:{vault_balance:constants.treasury.initial_balance-spent,run_available:budget-spent,run_spent:spent},
    interventions_used:used,interventions_remaining:available,death_override_price:costs.death_override,
    death_override_used:0,death_override_remaining:costs.death_override_per_world_max,
    intervention_entries:[{kind:"rewrite_fact",label:"改写事实",price:costs.rewrite_fact,remaining_quota:available,enabled:stage===1&&!changed,consequence:"改变现场状态"}],
    prompt:null,
    world_ended:ended?{reason:"world_cleared",round:5}:null,
    growth:{world_ended:ended,space_level:1,space_title:"初入空间",character_slots:3,world_tier:1,talent_slots:0,talents:[],upgrade:null,memory_bodies:[],inheritance_records:[],counters:{},achievements:[],recruit_candidates:[],recruitment:{tendencies:[],cost:0,refreshes_max:0,refreshes_used:0,candidates_per_recruit:0,required_boundary_severity:""},inheritance_rules:{cost:0,copies_per_inheritance:0,attribute_cap:0,skill_cap:0,max_per_character:0,require_memory_body:true},worlds:[],shop_items:practiceShop,shop_decisions:state.returned?results.map(x=>x.bill):null,personal_points_by_grade:shop.personal_points_by_grade},
    events,save_seq:events.length};
}
