import assert from "node:assert/strict";
import test from "node:test";
import { boardScore, readPreferences } from "../src/audio/score.ts";

function view(extra={}) {
  return { growth:{world_ended:false}, characters:[{id:"R01",scene_id:"门厅",alive:true,hp:4,max_hp:10}], ...extra };
}
test("music only tracks relevant threats, settlement and pause",()=>{
  const incoming={scene_id:"门厅",hp:1};
  assert.equal(boardScore(view({enemies:[{...incoming,scene_id:"地窖"},{...incoming,hp:0}]})),"passage");
  assert.equal(boardScore(view({enemies:[incoming]})),"alarm");
  assert.equal(boardScore(view({prompt:{}})),"alarm");
  assert.equal(boardScore(view({growth:{world_ended:true},enemies:[incoming]})),"atrium");
  assert.equal(boardScore(view({enemies:[incoming]}),true),"paused");
  for(const [extra,expected] of [[{},"alarm"],[{alive:false},"passage"],[{in_lineup:false},"passage"]]) {
    assert.equal(boardScore(view({characters:[{alive:true,hp:3,max_hp:10,...extra}]})),expected);
  }
});
test("match music uses only public mode and phase, never a player's identity",()=>{
  const score=(mode,phase,winner)=>boardScore(view({match_view:{mode,phase,winner,players:[{role:"未知"}]}}));
  assert.equal(score("teams","争夺"),"alarm");
  assert.equal(score("free","开局"),"alarm");
  assert.equal(score("deduction","讨论"),"passage");
  assert.equal(score("deduction","投票"),"alarm");
  assert.equal(score("teams","终局","青队"),"atrium");
});
test("music settings work without storage, and invalid or out-of-range data is safe",()=>{
  const descriptor=Object.getOwnPropertyDescriptor(globalThis,"localStorage");
  try {
    let raw;
    Object.defineProperty(globalThis,"localStorage",{configurable:true,value:{getItem(){if(raw===undefined)throw Error();return raw}}});
    for (raw of [undefined,"bad","null",'{"enabled":true,"volume":"zero"}']) assert.deepEqual(readPreferences(),{enabled:true,volume:32});
    raw=JSON.stringify({enabled:false,volume:138});
    assert.deepEqual(readPreferences(),{enabled:false,volume:100});
    raw=JSON.stringify({enabled:true,volume:-3});
    assert.deepEqual(readPreferences(),{enabled:true,volume:0});
  } finally {
    if(descriptor)Object.defineProperty(globalThis,"localStorage",descriptor);
    else delete globalThis.localStorage;
  }
});
