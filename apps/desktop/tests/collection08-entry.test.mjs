import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { entry08, case08, worlds08, ready08, parseIntro, mallWorlds } from "../src/scenarioInfo.ts";

const ids=["偷天换日","请再上来一位","末班渡船"];
const [mall,stage,ferry]=ids.map(world_id=>({world_id,name:world_id}));
const party={min:2,max:4,recommended:3};
const intro=parseIntro({
  synopsis:"开场",acts:[{title:"第一幕",body:"公开的现场"}],
  question:"公开的任务",role:"队员身份",truth:"不公开"
});

test("08 routes point to exactly the three stories on the menu",()=>{
  for(const [i,path] of ["/mall","/stage","/ferry"].entries()){
    assert.equal(entry08(path),ids[i]);
    assert.equal(entry08(path+"/"),ids[i]);
    assert.equal(case08(ids[i]).path,path);
  }
  for(const path of ["/","/city","/midnight","/stage/extra","/other"])assert.equal(entry08(path),"");
});

test("08 orders only stories returned by the server and does not change the 07 filter",()=>{
  const input=[ferry,{world_id:"闹鬼屋"},stage,stage,{world_id:"第三个劫匪"},mall];
  assert.deepEqual(worlds08(input).map(w=>w.world_id),ids);
  assert.deepEqual(worlds08([ferry]).map(w=>w.world_id),[ferry.world_id]);
  assert.deepEqual(worlds08([]),[]);
  assert.deepEqual(mallWorlds(input),[mall]);
  assert.equal(input[0],ferry);
});

test("08 respects server party sizes and only opens a complete public brief",()=>{
  const offer={...stage,party};
  assert.deepEqual(worlds08([offer])[0].party,party);
  assert.equal(ready08(offer,intro),true);
  assert.equal(ready08({...offer,world_id:"其他"},intro),false);
  assert.equal(ready08({...offer,party:{...party,recommended:5}},intro),false);
  assert.equal(ready08({...offer,party:undefined},intro),false);
  for(const missing of [{question:""},{acts:[]},{synopsis:""}]){
    assert.equal(ready08(offer,parseIntro({...intro,...missing})),false);
  }
  assert.equal(intro.role,"队员身份");
  assert.ok(!("truth" in intro));
});

test("each public 08 story has a readable briefing and recommends two living members",()=>{
  const entries=worlds08([stage,ferry,mall]);
  for(const w of entries){
    const source=w.world_id===mall.world_id?"season07":"season08";
    const data=readFileSync(new URL("../../../data/"+source+"/intros/"+w.world_id+".json",import.meta.url),"utf8");
    const raw=JSON.parse(data);
    const info=parseIntro(raw);
    assert.equal(ready08(w,info),true,w.world_id);
    assert.equal(info.question,raw.question);
    assert.equal(info.acts.length,raw.acts.length);
    assert.equal(info.difficulty,"超困难");
    assert.equal(w.party.recommended,2);
  }
  assert.deepEqual(entries.map(w=>w.party.min),[2,1,2]);
  assert.deepEqual(entries.slice(1).map(w=>w.party.max),[4,4]);
});

test("the 08 mall still uses the published mall prologue and has a fallback lineup",()=>{
  const brief=parseIntro(JSON.parse(readFileSync(new URL("../../../data/season07/intros/偷天换日.json",import.meta.url),"utf8")));
  const original={...mall,party:{min:2,max:6,recommended:3}};
  assert.ok(ready08(worlds08([mall])[0],brief));
  assert.deepEqual(worlds08([original])[0].party,{min:2,max:6,recommended:2});
  assert.equal(mallWorlds([original])[0].party.recommended,3);
  assert.equal(brief.difficulty,"超困难");
});
