// node --test tests/pixel-live.test.mjs   (Node 22.18+)
import test from "node:test";
import assert from "node:assert/strict";
import { makeShots, currentRoom, subtitleEnd } from "../src/components/live/sequence.ts";
import { Director } from "../src/components/live/director.ts";
import { backdrop } from "../src/components/live/backdrops.ts";
import { readFileSync, existsSync } from "node:fs";

const ev = (n, type, actor, payload = {}, visibility = "public", round_id = 1) => ({
  event_id: "evt-" + n, event_type: type, actor_id: actor, round_id, payload, visibility,
});

test("all published story rooms have their own atlas row, unknown locations still render",()=>{
  const rows=new Set();
  const css=readFileSync(new URL("../src/components/live/live.css",import.meta.url),"utf8");
  for(const world of ["无光的灯塔","闹鬼屋","雪线来电","纸人开席","锈海擂台","零点退房","请勿替人答到","存档点失火了","替身先杀青","沉城第九站"]) {
    const filename=new URL("../../../data/worlds/"+world+".json",import.meta.url);
    const rooms=Object.values(JSON.parse(readFileSync(filename,"utf8")).scenes);
    for(const {scene_id} of rooms){
      const [atlas,row]=backdrop(world,scene_id);
      assert.ok(atlas!=="other"||row<2,scene_id);
      assert.ok(row>=0&&row<4,scene_id);
      assert.ok(!rows.has(atlas+row),scene_id);
      rows.add(atlas+row);
      const rule=css.split(".pl-"+atlas+" {")[1]?.split("}")[0];
      const url=rule?.match(/url\("([^"]+)"\)/)?.[1];
      assert.ok(url&&existsSync(new URL("../src/components/live/"+url,import.meta.url)),atlas);
    }
  }
  assert.equal(rows.size,49);
  assert.deepEqual(backdrop("未知","街口"),["other",2]);
  assert.deepEqual(backdrop("未知","室内"),["other",3]);
});
function snapshot(events, overrides = {}) {
  return {
    world_id: "无光的灯塔", scene_id: "守望屋", scene_name: "守望屋", round: 1, save_seq: events.length,
    growth: { world_ended: false }, events,
    characters: ["R01", "R02", "R03"].map((id, i) => ({
      id, name: id, alive: true, scene_id: "守望屋", in_lineup: i !== 2,
    })),
    ...overrides,
  };
}

test("only active participants and explicit public speech can be shown", () => {
  const view = snapshot([
    ev(1, "CommunicationSent", "R01", { kind: "private", body: "secret" }, "private"),
    ev(2, "CommunicationSent", "R02", { kind: "private_reply", body: "secret" }),
    ev(3, "CommunicationSent", "R01", { kind: "public", body: "secret" }, "main_god_only"),
    ev(4, "CommunicationSent", "R03", { kind: "public", body: "standby" }),
    ev(5, "CommunicationSent", "R02", { kind: "public", body: "电闸" }),
    ev(6, "CommunicationSent", "R02", {kind:"public",content_hidden:true,body:"secret"}),
    ev(7, "CommunicationSent", "R01", {kind:"public",body:"  "}),
  ]);
  const shots = makeShots(view, 0);
  assert.deepEqual(shots.map(s => s.label), ["电闸"]);
  assert.deepEqual(shots[0].room.people.map(c => c.id), ["R01","R02"]);
});

test("batch includes party crossing, separate checks and only one clue", () => {
  const move = { scene_from: "滩头", scene_to: "守望屋" };
  const action = { action_id: "读值班日志" };
  const view = snapshot([
    ev(1, "ActionSubmitted", "R01", { action_id: "走上海堤" }),
    ev(2, "WorldAdvanced", "R02", move), ev(3, "WorldAdvanced", "R01", move),
    ev(4, "ActionSubmitted", "R01", action, "public", 2),
    ev(5, "CheckResolved", "R02", { ...action, success: false, total: 8, target: 11 }, "public", 2),
    ev(6, "CheckResolved", "R01", { ...action, success: true, total: 15, target: 11 }, "public", 2),
    ev(7, "WorldFactChanged", "R01", {clue_id:"值班日志"}, "public", 2),
  ]);
  const before = JSON.stringify(view);
  const [walk, failed, found, extra] = makeShots(view, 0);
  assert.equal(extra, undefined);
  assert.equal(walk.from.id, "滩头");
  assert.equal(walk.room.id, "守望屋");
  assert.deepEqual(walk.actors, ["R02","R01"]);
  assert.equal(failed.pose,"read");
  assert.equal(failed.success,false);
  assert.equal(found.result,"发现 值班日志");
  assert.equal(subtitleEnd(view, walk, true), 3);
  assert.equal(subtitleEnd(view, found, false), 5);
  assert.equal(subtitleEnd(view, found, true), 7);
  assert.equal(JSON.stringify(view), before);
});

test("split rooms, combat, death and rescue use event-time membership", () => {
  const view = snapshot([
    ev(1, "WorldAdvanced", "R01", {scene_from:"滩头",scene_to:"守望屋"}),
    ev(2, "CheckResolved", "R01", {action_id:"strike",success:true}),
    ev(3, "EnemyDamaged", "R01", {enemy_id:"E",hp_before:8,hp_after:3,damage:5}),
    ev(4, "DamageApplied", "R01", {source:"enemy_retaliation",amount:4}),
    ev(5, "CharacterDied", "R01"), ev(6, "CharacterRevived", "R01"),
  ], { enemies:[{scene_id:"守望屋",enemy_id:"E",hp:3,name:"敌人"}] });
  view.characters[1].scene_id = "滩头";
  const shots = makeShots(view,0);
  assert.deepEqual(shots.map(s=>s.pose),["walk","hit","hurt","down","heal"]);
  assert.equal(shots[0].from.people.length,2);
  assert.equal(shots[1].room.people.length,1);
  assert.equal(shots[1].room.enemies[0].hp,8);
  assert.equal(shots[2].room.enemies[0].hp,3);
  assert.equal(currentRoom(view,"滩头").people[0].id,"R02");
});

test("pause and duplicate polls do not replay, fast-forward and load discard stale animation", () => {
  const a = ev(1, "ActionSubmitted","R01",{action_id:"检查小艇"});
  const d = new Director(snapshot([a]));
  d.tick(1,false,1);
  d.tick(81,false,1);
  const start = d.progress;
  d.accept(snapshot([a]));
  d.tick(181,true,2);
  assert.equal(d.progress,start);
  d.tick(261,false,2);
  assert.ok(Math.abs(d.progress - 3 * start) < 1e-9);
  for (let time=361;time<=3461;time+=100) d.tick(time,false,1);
  assert.equal(d.busy,false);
  d.accept(snapshot([a]));
  assert.equal(d.busy,false);
  const events=[a,...Array.from({length:50},(_,i)=>ev(i+2,"ActionSubmitted","R01",{action_id:"observe"},"public",i+2))];
  d.accept(snapshot(events,{round:51}));
  assert.equal(d.shot.round,51);
  d.accept(snapshot([a]));
  assert.equal(d.busy,false);
  d.replay();
  assert.equal(d.replaying,true);
  d.accept(snapshot([a],{prompt:{character_id:"R02"}}));
  assert.equal(d.replaying,false);
  assert.equal(d.busy,false);
});

test("resuming and switching cycles do not play previous actions", () => {
  const events = [
    ev(1, "CommunicationSent", "R01", {kind:"public",body:"旧世界"}),
    ev(2, "CycleStarted", "system"),
    ev(3, "ActionSubmitted", "R02", {action_id:"观察新世界"}, "public", 3),
  ];
  const d = new Director(snapshot(events,{round:3}));
  assert.equal(d.busy,false);
  d.replay();
  assert.equal(d.shot.label,"观察新世界");
});

test("a hit after a spoken line keeps the line and the actual damage, even when a clue follows", () => {
  const view = snapshot([
    ev(1, "CommunicationSent", "R02", {kind:"public",body:"只打铜锁"}),
    ev(2, "ActionSubmitted", "R02", {action_id:"肘击裸锁"}),
    ev(3, "EnemyDamaged", "R02", {enemy_id:"E", enemy_name:"铜锁", hp_before:3, hp_after:0, damage:9}),
    ev(4, "EnemyDefeated", "R02", {enemy_id:"E"}),
    ev(5, "WorldFactChanged", "R02", {clue_id:"判胜已响"}),
  ], {enemies:[{scene_id:"守望屋",enemy_id:"E",name:"铜锁",hp:0}]});
  const shots = makeShots(view,0);
  assert.deepEqual(shots.map(s=>s.pose), ["talk","hit"]);
  assert.match(shots[1].result,/铜锁 −9/);
  assert.equal(shots[1].defeated,true);
  assert.equal(currentRoom(view).enemies.length,0);
});
