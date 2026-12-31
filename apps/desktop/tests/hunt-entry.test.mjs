import test from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {huntPower} from "../src/components/huntPower.ts";
import {huntAccess,canEnterHunt} from "../src/huntAccess.ts";

test("09 requires a confirmed empty slot or a completed run before starting again",()=>{
  const id="偷天换日";
  const slot={world_id:id,round:4};
  assert.equal(huntAccess(null,id),"fresh");
  assert.equal(huntAccess(null,id,true),"unavailable");
  for(const info of [undefined,slot,{world_id:"旧剧本",phase:"world_end"}]){
    assert.equal(huntAccess(info,id),"unavailable");
  }
  for(const phase of ["world_start","action","awaiting_intervention","round_end","unknown"]){
    assert.equal(huntAccess({...slot,phase},id),"resume");
  }
  assert.equal(huntAccess({...slot,phase:"world_end"},id,true),"settled");
  for(const mode of ["checking","unavailable","resume"])assert.equal(canEnterHunt(mode),false);
  for(const mode of ["fresh","settled"])assert.equal(canEnterHunt(mode),true);
});

test("09 exposes only the mall and accepts the current public introduction",async()=>{
  const original=globalThis.document;
  globalThis.document={querySelector:name=>name==='meta[name="mgs-edition"]'?{content:"09"}:null};
  try{
    const info=await import("../src/scenarioInfo.ts?edition=09");
    assert.equal(info.edition09,true);
    assert.equal(info.edition08,false);
    assert.equal(info.entry08("/mall/"),"偷天换日");
    assert.equal(info.entry08("/stage"),"");
    assert.equal(info.entry08("/ferry"),"");
    const choices=info.worlds08(["末班渡船","请再上来一位","偷天换日","无光的灯塔"].map(world_id=>({world_id})));
    assert.deepEqual(choices.map(w=>w.world_id),["偷天换日"]);
    const [mall]=choices;
    assert.equal(info.identity08(mall.world_id),"百货大楼 · 夜班保安");
    assert.deepEqual(mall.party,{min:2,max:6,recommended:2});
    const data=JSON.parse(readFileSync(new URL("../../../data/season09/intros/偷天换日.json",import.meta.url),"utf8"));
    assert.equal(info.ready08(mall,info.parseIntro(data)),true);
    assert.equal(info.ready08(mall,info.parseIntro({...data,question:""})),false);
    const roster=[{id:"A",hp:0},{id:"B",hp:1},{id:"C",hp:8,alive:false},{id:"D",hp:4},{id:"E",hp:8}];
    assert.deepEqual(info.recommendedCrew(mall,roster),["B","D"]);
    assert.deepEqual(info.recommendedCrew(mall,roster.slice(0,3)),[]);
  }finally{
    if(original===undefined)delete globalThis.document;
    else globalThis.document=original;
  }
});

const fact={fact_id:"扶梯急停",value:"按钮内陷",allowed_values:["按钮内陷","按钮弹起"]};
const rewrite={kind:"rewrite_fact",enabled:true,remaining_quota:1,price:50};
const state={
  scene_id:"中庭扶梯",editable_facts:[fact],intervention_entries:[rewrite],
  growth:{world_ended:false},prompt:null,interventions_remaining:1,
  treasury:{run_available:150,vault_balance:120}
};
const inspect=(overrides={})=>huntPower({...state,...overrides},state.scene_id);
test("only a control in the room on screen gets a hint",()=>{
  const unseen=huntPower(state,"其他地点");
  assert.equal(unseen.opportunity,null);
  assert.deepEqual(unseen.facts,[]);
  assert.equal(inspect().opportunity.value,"按钮弹起");
  assert.match(inspect().opportunity.help,/急停|按钮/);
  assert.equal(inspect({editable_facts:[{...fact,value:"按钮弹起"}]}).opportunity,null);
  for(const override of [{editable_facts:[]},{growth:{world_ended:true}},{prompt:{}},{interventions_remaining:0},
    {intervention_entries:[{...rewrite,enabled:false}]},{intervention_entries:[{...rewrite,remaining_quota:0}]}])
    assert.equal(inspect(override).opportunity,null);
});
test("a control with too little power explains the cost without claiming it is affordable",()=>{
  for(const treasury of [{run_available:35,vault_balance:120},{run_available:120,vault_balance:35}]){
    const result=inspect({treasury,intervention_entries:[{...rewrite,enabled:false}]});
    assert.equal(result.opportunity.affordable,false);
    assert.equal(result.opportunity.price-result.points,15);
  }
});
