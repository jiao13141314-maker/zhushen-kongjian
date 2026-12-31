import test from "node:test";
import assert from "node:assert/strict";
import { CaptionPlayer, captionsFor, readingTime } from "../src/components/live/captions.ts";
import { Director } from "../src/components/live/director.ts";
import { subtitleEnd } from "../src/components/live/sequence.ts";

function snapshot(items, options={}) {
  const events=items.map(([event_type,payload,who="R01",visibility="public",round_id=1],i)=>({
    event_id:"e"+i,event_type,payload,actor_id:who,target_id:"R02",visibility,round_id
  }));
  return {
    world_id:"无光的灯塔",scene_id:"滩头",round:1,events,save_seq:events.length,
    characters:[{id:"R01",name:"沈九",alive:true},{id:"R02",name:"大孟",alive:true}],
    growth:{world_ended:false},...options
  };
}
const lines=captionsFor;
function setup() {
  const spoken=[],busy=[],stopped=[],paused=[],display=[];
  const c=new CaptionPlayer({
    speakLine:line=>new Promise(resolve=>spoken.push({...line,resolve})),
    setPlaybackBusy:value=>busy.push(value),cancelVoice:key=>stopped.push(key),pauseVoice:value=>paused.push(value),
  },(line,end)=>display.push([line?.key??null,end]));
  let now=1;
  const run=(ms,rate=1,limit=null,motion=false)=>{
    for(let i=0;i<ms;i+=50)c.tick(now+=50,rate,limit,motion);
  };
  return {c,spoken,busy,stopped,paused,display,run};
}
const narration=["KeeperBeatPlayed",{narration:"黑潮一下一下拍在礁石上。"}];
const talk=["CommunicationSent",{kind:"public",body:"沈九：“我在门口等你。”"}];
const clue=["WorldFactChanged",{clue_id:"值班日志",scope:"discovered"}];

test("voice is opt-in per line, including when dialogue appears inside a keeper event",()=>{
  const view=snapshot([
    narration,talk,clue,clue,
    ["CommunicationSent",{kind:"private",body:"密文"}],
    ["CommunicationSent",{kind:"private_reply",body:"密文"}],
    ["CommunicationSent",{kind:"public",body:"密文"},"R01","private"],
    ["CommunicationSent",{kind:"public",body:"密文",content_hidden:true}],
    ["CommunicationSent",{kind:"public",body:"   "}],
    ["KeeperBeatPlayed",{narration:"墙外有人说：“开门。”"}],
    ["KeeperBeatPlayed",{narration:"还剩 3 秒。倒计时开始。"}],
    ["KeeperBeatPlayed",{narration:"从沈九起顺时针投票。"}],
    ["KeeperBeatPlayed",{narration:"沈九投给白绮，白绮投给阿岚。"}],
    ["KeeperBeatPlayed",{narration:"沈九和阿岚意见不同。",title:"记名票单"}],
    ["KeeperBeatPlayed",{narration:"信封全部拆开。沈九（见证人）。",title:"拆封"}],
    ["KeeperBeatPlayed",{narration:"青队获胜。",arena:true}],
    ["KeeperBeatPlayed",{narration:"你听到脚步声。"},"keeper","main_god_only"],
    ["WorldFactChanged",{clue_id:"旗帜",scope:"hidden"}],
    ["WorldFactChanged",{clue_id:"鸭子上弦",scope:"discovered"}],
    ["WorldFactChanged",{clue_id:"回线接通",scope:"discovered"}],
    ["TalentTriggered",{text:"触发技能"}],["ActionSubmitted",{intent:"寻找线索"}],
    ["CheckResolved",{success:true}], ["ActionIntent",{}],
    ["CommunicationSent",{kind:"public",body:"闻霜：“闻霜说「我来取灯。」”"},"R05"],
  ],{match_view:{players:[{id:"R05",name:"闻霜"}]}});
  const all=lines(view);
  assert.deepEqual(all.filter(c=>c.voice).map(c=>[c.voice,c.text]),[
    ["旁白","黑潮一下一下拍在礁石上。"],["线索","沈九发现了新线索，值班日志。"]]);
  assert.equal(all[1].text,"我在门口等你。");
  assert.equal(all.at(-1).text,"我来取灯。");
  assert.equal(all.at(-1).speaker,"闻霜");
  assert.equal(all.find(c=>c.kind==="私聊").text,"与大孟私聊，内容不公开。");
  assert.doesNotMatch(JSON.stringify(all),/密文/);
  assert(!all.some(c=>!c.text.trim()));
});

test("pending speech holds the exact subtitle through a poll, pause and slow motion",async()=>{
  const v=snapshot([narration,talk,clue]);
  const {c,spoken,busy,paused,display,run}=setup();
  c.accept(v,lines(v),true);
  run(18000,2);
  c.accept(structuredClone(v),lines(v),true);run(3000);
  assert.deepEqual(display.at(-1),["e0",1]);assert.equal(spoken.length,1);
  c.setPaused(true);spoken[0].resolve();await Promise.resolve();
  run(13000);assert.deepEqual(display.at(-1),["e0",1]);c.setPaused(false);
  run(380);assert.deepEqual(display.at(-1),["e1",2]);assert.deepEqual(paused,[true,false]);
  run(3750,.5);assert.deepEqual(display.at(-1),["e1",2]);
  run(3200,.5);assert.deepEqual(display.at(-1),["e2",3]);assert.equal(spoken.length,2);
  run(18000);assert.deepEqual(busy,[true]);spoken[1].resolve();await Promise.resolve();
  run(350);assert.deepEqual(busy,[true,false]);assert.equal(c.pending,false);
});

test("replay invalidates late completion and prompt or unmount releases the engine",async()=>{
  const v=snapshot([narration,talk]);
  const {c,spoken,busy,stopped,display,run}=setup();
  c.accept(v,lines(v),true);run(500);c.rewind(1);run(300);
  assert.notEqual(spoken[0].key,spoken[1].key);
  spoken[0].resolve();await Promise.resolve();run(16000);
  assert.deepEqual(display.at(-1),["e0",1]);assert.deepEqual(busy,[true]);
  c.accept({...v,prompt:{character_id:"R01"}},lines(v),true);
  assert.deepEqual(busy,[true,false]);assert.equal(c.pending,false);
  assert.deepEqual(stopped,[spoken[0].key,spoken[1].key]);assert.deepEqual(display.at(-1),[null,null]);
  c.dispose();c.accept(v,lines(v),false);run(400);c.dispose();
  assert.deepEqual(busy,[true,false,true,false]);
});

test("muted long lines keep their reading time, no auto-acceleration in a full queue",()=>{
  const text="不要急着往前走。".repeat(12);
  const v=snapshot([["CommunicationSent",{kind:"public",body:text}],...Array(11).fill(talk)]);
  const {c,spoken,display,run}=setup();
  c.setAudible(false);c.accept(v,lines(v),false);run(readingTime(text)-100);
  assert.deepEqual(display.at(-1),["e0",1]);assert.equal(spoken.length,0);
  run(400);assert.deepEqual(display.at(-1),["e1",2]);
  const d=new Director(v);d.tick(1,false,1);d.tick(101,false,1);
  assert.equal(d.progress,100/d.shot.duration);
});

test("camera cannot reveal checks during the preceding line or cut before the clue",async()=>{
  const v=snapshot([narration,["ActionSubmitted",{action_id:"读值班日志"}],
    ["CheckResolved",{action_id:"读值班日志",success:true,total:13,target:11}],clue]);
  const d=new Director(v);
  const {c,spoken,display,busy}=setup();
  c.accept(v,lines(v),d.busy);
  let now=0;
  const step=ms=>{for(let i=0;i<ms;i+=50){
    const waiting=c.tick(now+=50,1,subtitleEnd(v,d.shot,d.progress>=.47),d.busy);
    d.tick(now,false,1,waiting);
  }};
  step(20000);assert.equal(d.shot.pose,"arrive");assert.deepEqual(display.at(-1),["e0",1]);
  spoken[0].resolve();await Promise.resolve();step(1100);
  assert.equal(d.shot.pose,"read");assert(d.progress<.47);
  assert(!display.some(([key])=>key==="e1"||key==="e2"));
  step(19000);assert.equal(d.shot.pose,"read");assert(d.progress>=.47);
  assert.deepEqual(display.at(-1),["e3",4]);assert.equal(spoken.at(-1).speaker,"线索");
  spoken.at(-1).resolve();await Promise.resolve();step(1800);
  assert.equal(d.busy,false);assert.deepEqual(busy,[true,false]);
});

test("keeper narration and the named NPC take distinct turns, with no duplicate NPC audio",async()=>{
  const body="海面上亮起一排舷窗。", words="你看见我爸了吗？";
  const v=snapshot([["KeeperBeatPlayed",{narration:body+"\n阿汀：“"+words+"”",npc_name:"阿汀",npc_line:words}],
    ["ActionSubmitted",{intent:"内心想法"}],["CheckResolved",{total:13}],
    ...Array(3).fill(["WorldAdvanced",{scene_to:"守望屋"}])]);
  const {c,spoken,display,run,busy}=setup();
  const cues=lines(v);
  assert.deepEqual(cues.map(l=>[l.key,l.speaker,l.text,l.voice]),[
    ["e0","旁白",body,"旁白"],["e0-npc","阿汀",words,undefined]]);
  c.accept(v,cues,true);run(9300);assert.deepEqual(display.at(-1),["e0",0]);
  spoken[0].resolve();await Promise.resolve();run(400);
  assert.deepEqual(display.at(-1),["e0-npc",1]);assert.equal(spoken.length,1);
  c.skip();run(500);c.accept(structuredClone(v),cues,false);run(9000);
  assert.deepEqual(busy,[true,false]);assert.deepEqual(display.at(-1),[null,null]);
  assert.equal(spoken.length,1);
});
