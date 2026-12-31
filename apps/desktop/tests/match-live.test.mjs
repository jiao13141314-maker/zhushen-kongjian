// node --test tests/match-live.test.mjs   (Node 22.18+)
import test from "node:test";
import assert from "node:assert/strict";
import {actionText, armor, beatKey, countVotes, currentIncident, describePlayer, hasEcho, matchFeed, moveOf, publicRole, team} from "../src/components/live/match.ts";

const fighter=(id,name,extra={})=>({id,name,alive:true,...extra});
const side=[
  fighter("R01","沈九",{team:"青队",score:8}),fighter("R02","大孟",{team:"青队",score:4,hp:0,max_hp:9,alive:false}),
  fighter("arena_red_0","闻霜",{team:"赤队",score:7}),fighter("arena_red_1","陈烈",{team:"赤队",score:6}),
];
const teams={mode:"teams",phase:"终场",headline:"青队 12 ∶ 13 赤队",winner:"赤队",players:side,goal:12};

test("scores include earlier deliveries by eliminated players and may exceed the goal",()=>{
  assert.equal(team(side,"青队").score,12);
  assert.equal(team(side,"赤队").score,13);
  assert.equal(armor(side[1]),0);
  assert.equal(armor(side[0]),null);
  assert.equal(actionText(side[1],teams),"离场");
  const shot=fighter("R01","沈九",{action:"截击 +1 · 护甲 −2",target:"arena_red_0",hp:4,max_hp:8});
  assert.equal(armor(shot),50);
  assert.equal(actionText(shot,teams),"截击→闻霜");
  assert.match(describePlayer(shot,teams),/截击 \+1 · 护甲 −2 · 目标 闻霜 · 竞技护甲 4\/8/);
});
test("animate the chosen move, not words in its outcome",()=>{
  for(const [action,expected] of [
    ["固守 · 识破突袭 +1","guard"],["护送 +1","escort"],["取灯被截 · 护甲 −5","fetch"],
    ["拾星被打断","gather"],["突袭 · 被挡住","strike"],["取灯 +4 · 场外援助","fetch"],["离场","leave"]
  ])assert.equal(moveOf(fighter("x","人",{action}),"free"),expected);
  assert.equal(moveOf(fighter("x","人",{action:"截击 +1 · 护甲 −3 · 离场",alive:false}),"teams"),"leave");
});
test("seats use the published votes and echoes, never infer a role from elimination",()=>{
  const seats=[
    fighter("R01","沈九",{vote:"R03"}),fighter("R02","大孟",{vote:"R03",role:"隐藏"}),
    fighter("R03","阿岚",{vote:"R02",alive:false,speech:"我再想想。"}),fighter("x","白绮",{vote:"弃票"})
  ];
  const m={mode:"deduction",players:seats,phase:"唱票",headline:"",echo_seats:["R03"]};
  assert.deepEqual([...countVotes(seats)],[["R03",2],["R02",1]]);
  assert.equal(publicRole(seats[1]),"");
  assert.ok(hasEcho(m,"R03") && !hasEcho(m,"R02"));
  assert.equal(actionText(seats[0],m),"投给 阿岚");
  assert.equal(actionText(seats[2],m),"离场");
  assert.equal(actionText({...seats[2],role:"见证人"},m),"离场 · 见证人");
  assert.equal(actionText(seats[3],m),"弃票");
  assert.equal(moveOf(seats[0],"deduction"),"vote");
});
test("the same public beat stays stable on polling, but action and ballot updates animate",()=>{
  assert.equal(beatKey(teams,3),beatKey(structuredClone(teams),3));
  const next=structuredClone(teams);next.players[1].vote="R01";
  assert.notEqual(beatKey(next,3),beatKey(teams,3));
  assert.notEqual(beatKey(teams,4),beatKey(teams,3));
});
test("captions resolve the opposing team name without duplicating dialogue or changing the source",()=>{
  const event={actor_id:"arena_red_0",event_type:"CommunicationSent",visibility:"public",payload:{kind:"public",body:"闻霜说「我来接应。」"}};
  const view={match_view:teams,characters:[],events:[event,{...event,visibility:"private"},{...event,payload:{kind:"private_reply",body:"密封"}}]};
  const feed=matchFeed(view);
  assert.equal(feed.events[0].actor_id,"闻霜");
  assert.equal(feed.events[0].payload.body,"我来接应。");
  assert.equal(view.events[0].actor_id,"arena_red_0");
  assert.equal(feed.events[1],view.events[1]);assert.equal(feed.events[2],view.events[2]);
});
test("incidents appear only on their own beat, with unchanged wording and no score changes",()=>{
  assert.equal(currentIncident(teams,1),null);
  const before=structuredClone(teams);
  for(const status of ["omen","struck","passed"]){
    const incident={round:2,status,title:"夜渡人鸣笛",detail:"护送者带回 2 灯。"};
    const m={...teams,incident};
    assert.equal(currentIncident(m,2),incident);
    assert.equal(currentIncident(m,1),null);assert.equal(currentIncident(m,3),null);
  }
  assert.equal(currentIncident({...teams,incident:{round:1,status:"other"}},1),null);
  assert.deepEqual(before,teams);
});
