import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { mallId, mallWorlds, orderedWorlds, publicCatalogue } from "../src/scenarioInfo.ts";
import { partyFor, partyLabel } from "../src/party.ts";

const mall={world_id:"偷天换日",name:"偷天换日"};

test("07 only offers the mall even when another catalogue is returned",()=>{
  const list=[{world_id:"older"},mall,{world_id:"other"}];
  assert.equal(mallId,mall.world_id);
  assert.deepEqual(mallWorlds(list),[mall]);
  assert.deepEqual(mallWorlds(list.slice(0,1)),[]);
  assert.deepEqual(mallWorlds([]),[]);
  assert.equal(orderedWorlds(list)[0],mall);
  assert.equal(list[0].world_id,"older");
});

test("07 party limits apply when the web preview omits party information",()=>{
  assert.deepEqual(partyFor(mall),{min:2,max:6,recommended:3});
  assert.equal(partyLabel(mall),"2–6 人");
  const supplied={min:2,max:3,recommended:2};
  assert.equal(partyFor({...mall,party:supplied}),supplied);
  assert.equal(partyLabel({world_id:"无光的灯塔"}),"1–3 人");
});

test("the mall menu has a public premise and complete prologue without loading the engine script",()=>{
  const path="../../../data/season07/intros/"+mallId+".json";
  const json=JSON.parse(readFileSync(new URL(path,import.meta.url),"utf8"));
  const entries=publicCatalogue({[path]:json,"/worlds/other.json":{secret:true}});
  const info=entries.get(mallId);
  assert.equal(entries.size,1);
  assert.equal(info.difficulty,"超困难");
  assert.match(info.duration,/回合/);
  assert.ok(info.synopsis&&info.question&&info.acts.length>=2);
  assert.equal(info.acts.length,json.acts.length);
  assert.ok(info.cast.every(actor=>actor.name&&actor.role));
});
