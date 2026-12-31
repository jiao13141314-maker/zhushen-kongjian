import test from "node:test";
import assert from "node:assert/strict";
import {journey} from "../src/journey.ts";

let seq=0;
const event=(who,payload,event_type="WorldAdvanced",round_id=1,visibility="public")=>({
  event_id:"step-"+(++seq),event_type,visibility,actor_id:who,payload,round_id
});
const move=(who,a,b,r)=>event(who,{scene_from:a,scene_to:b},undefined,r);
const act=(who,room,label,walk=false)=>event(who,{story_action:true,action_name:label,scene_id:room,walking:walk});
const snapshot=(a,b,events)=>({
  scene_id:a,scene_name:a,events,characters:[
    {id:"甲",name:"队员甲",scene_id:a,alive:true},{id:"乙",name:"队员乙",scene_id:b,alive:true},
    {id:"丙",name:"候补",scene_id:"候补地点",in_lineup:false,alive:true}
  ]
});

test("public positions separate, remember branches and rejoin on arrival",()=>{
  const events=[act("甲","门厅","翻登记簿"),move("甲","门厅","小院",2),move("乙","门厅","后门",3)];
  const split=journey(snapshot("小院","后门",events));
  assert.deepEqual([...split.occupied],["小院","后门"]);
  assert.deepEqual([...split.initial.values()],["门厅","门厅"]);
  assert.equal(split.visits[0].label,"翻登记簿");
  assert.equal(split.together,false);
  const meet=journey(snapshot("小院","小院",[...events,move("乙","后门","小院",4)]));
  assert.deepEqual(meet.visits.at(-1).met,["甲"]);
  assert.equal(meet.together,true);
  assert.equal(meet.rooms.length,3);
  assert.equal(meet.people.length,2);
});

test("companions following the same route in one round do not create a false reunion",()=>{
  const events=[act("甲","大厅","走廊通行",true),move("甲","大厅","走廊"),
    act("乙","大厅","走廊通行",true),move("乙","大厅","走廊")];
  const route=journey(snapshot("走廊","走廊",events));
  assert.equal(route.visits.length,1);
  assert.equal(route.together,false);
  assert.deepEqual(route.visits[0].actors,["甲","乙"]);
  assert.equal(route.visits[0].label,"走廊通行");
  assert.equal(route.walks.get(events[1].event_id),route.walks.get(events[3].event_id));
});

test("no planned, hidden, non-participant or earlier-world locations",()=>{
  const events=[move("甲","旧起点","旧终点"),event("system",{},"CycleStarted"),
    event("甲",{scene_to:"假地址",intent:"路线"},"ActionSubmitted"),
    event("甲",{scene_to:"未批准"},"ActionRejected"),
    event("甲",{exit_unlocked:"未走过"}),act("甲","新地点","敲门",true),
    event("乙",{scene_to:"隐蔽",content_hidden:true}),
    event("乙",{scene_from:"隐蔽",scene_to:"隐蔽"},undefined,1,"private"),move("丙","候补地点","隐藏入口")];
  const route=journey(snapshot("新地点","新地点",events));
  assert.deepEqual(route.rooms.map(r=>r.id),["新地点"]);
  assert.equal(route.walks.size,0);
  assert.equal(route.together,false);
});

test("a saved party can already be split and cannot meet a dead companion",()=>{
  const v=snapshot("庭院","庭院",[event("甲",{},"CharacterDied"),move("乙","门外","庭院",2)]);
  v.characters[0].alive=false;
  const route=journey(v);
  assert.deepEqual([...route.initial.values()],["庭院","门外"]);
  assert.deepEqual(route.visits.at(-1).met,[]);
  assert.equal(route.together,false);
});
