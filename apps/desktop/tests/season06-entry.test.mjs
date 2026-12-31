import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { orderedWorlds, parseIntro, publicCatalogue, scenarioInfo } from "../src/scenarioInfo.ts";
import { awaitingSettlement } from "../src/settlement.ts";

test("the lobby only projects public introduction fields and never falls back to the previous script",()=>{
  const info=parseIntro({
    genre:"海上调查",category:"长线",synopsis:" 候船 ",question:"谁定的航线？",
    acts:[{title:"风",body:"起风。\n船走了。",solution:"private"},null,{body:"不完整"}],
    cast:[{name:"领航员",role:"船员",note:"持票",intent:"private"},{name:null}],
    ending:"private",omen:{fact:"测试"}
  });
  assert.deepEqual(info.acts,[{title:"风",body:"起风。\n船走了。"}]);
  assert.deepEqual(info.cast,[{name:"领航员",role:"船员",note:"持票"}]);
  assert.equal(info.synopsis,"候船");
  assert.equal(info.omen,undefined);
  assert.ok(!JSON.stringify(info).includes("private"));
  assert.equal(parseIntro(null).category,"其他");
  assert.ok(!scenarioInfo({world_id:"__proto__",description:"旧剧透"}).synopsis.includes("旧剧透"));
  const worlds=[{world_id:"未知"},{world_id:"无光的灯塔"}];
  assert.equal(orderedWorlds(worlds)[0].world_id,"无光的灯塔");
  assert.equal(worlds[0].world_id,"未知");
});

test("public files are addressed by world id and have readable pages and a question",()=>{
  const path=new URL("../../../data/season06/intros/",import.meta.url);
  const files=readdirSync(path).filter(f=>f.endsWith(".json"));
  const sizes=JSON.parse(readFileSync(new URL("../../party_sizes.json",path),"utf8"));
  const records=Object.fromEntries(files.map(f=>["/intros/"+f,JSON.parse(readFileSync(new URL(f,path),"utf8"))]));
  const catalogue=publicCatalogue({...records,"/worlds/unused.json":{}});
  assert.deepEqual([...catalogue.keys()].sort(),Object.keys(sizes).sort());
  assert.ok(catalogue.has("沉城第九站"));
  assert.equal(catalogue.get("沉城第九站").category,"长线");
  for(const [id,info] of catalogue){
    const {min,max,recommended}=sizes[id];
    assert.ok([min,max,recommended].every(Number.isInteger)&&min>=1&&min<=recommended&&recommended<=max,id);
    assert.ok(info.question&&info.subtitle&&info.synopsis&&info.tip,id);
    assert.match(info.duration,/\d.*回合/,id);
    assert.notEqual(info.difficulty,"未知",id);
    assert.ok(info.acts.length>=2&&info.acts.length<=4,id);
    assert.notEqual(info.category,"其他",id);
    assert.equal(Boolean(info.omen),["双城夺灯","碎星角斗场"].includes(id),id);
  }
});

const event=(event_type,save_seq=117)=>({event_type,round_id:15,save_seq,visibility:"public",payload:{reason:"world_end"}});
const paid=event("ProgressCounterUpdated");
const ended=event("WorldEnded");
const sample=(events,save_seq=118)=>({events,save_seq,growth:{world_ended:true},round:15});
test("a locked ending does not display a balance from the pre-award checkpoint",()=>{
  assert.ok(awaitingSettlement(sample([],117)));
  assert.ok(awaitingSettlement(sample([ended],117)));
  assert.ok(awaitingSettlement(sample([ended,paid],117)));
  assert.equal(awaitingSettlement(sample([ended,paid])),false);
  // A real zero reward has a receipt too. No guessed grade or nonzero threshold.
  assert.equal(awaitingSettlement(sample([ended,{...paid,payload:{reason:"world_end",personal_points_awarded:{}}}])),false);
  assert.equal(awaitingSettlement(sample([]),true),false);
  assert.equal(awaitingSettlement({...sample([]),growth:{world_ended:false}}),false);
});

test("older cycles, private events and unrelated counters cannot unlock a new settlement",()=>{
  for(const history of [[paid,event("CycleStarted")],[paid,ended],[{...paid,round_id:14}],
    [{...paid,visibility:"private"}],[{...paid,payload:{reason:"other"}}]]){
    assert.ok(awaitingSettlement(sample(history)));
  }
  assert.equal(awaitingSettlement(sample([ended,paid,event("ShopResolved",118)],119)),false);
});
