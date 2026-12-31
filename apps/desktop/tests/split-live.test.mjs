import test from "node:test";
import assert from "node:assert/strict";
import { cameraEnd, roomsForFrame } from "../src/components/live/roomFeed.ts";
import { liveView, makeShots, roomAtLine, roomsAtLine, subtitleEnd } from "../src/components/live/sequence.ts";
import { conversation, throughCaption } from "../src/components/live/conversation.ts";
import { CaptionPlayer, screenCaptions } from "../src/components/live/captions.ts";
import { Director } from "../src/components/live/director.ts";
import { lineRoom } from "../src/components/live/speakers.ts";

const theatre="请再上来一位", ferry="末班渡船", mall="偷天换日";
const south="南岸码头", north="北岸码头", barge="江心趸船", pier="下游老渡口";
const names=["沈九","大孟","阿岚","陈平","罗兰","卓青"];
const event=(event_id,actor_id,event_type,payload,round_id=1)=>({event_id,actor_id,event_type,payload,round_id,visibility:"public"});
const move=(key,id,from,to,round=1)=>event(key,id,"WorldAdvanced",{scene_from:from,scene_to:to},round);
const announce=(id,scene_id)=>event("b"+id,id,"WorldAdvanced",{scene_id,broadcast:["此地公开信息"]});
const line=(key,id,scene_id,body,round)=>event(key,id,"CommunicationSent",{scene_id,kind:"public",body},round);
const keeper=(id,scene_id,npc_name,extra={})=>event(id,"keeper","KeeperBeatPlayed",{
  scene_id,npc_name,npc_line:"我在这里。",narration:"门口有人。",...extra});
function snapshot(world_id,start,events=[],round=1){
  const characters=start.map((scene_id,i)=>({id:"r"+i,name:names[i],alive:true,scene_id}));
  for(const e of events){
    if(e.visibility!=="public" || e.payload.content_hidden)continue;
    const c=characters.find(c=>c.id===e.actor_id);
    if(!c)continue;
    if(e.event_type==="WorldAdvanced"&&e.payload.scene_to)c.scene_id=e.payload.scene_to;
    if(e.event_type==="CharacterDied")c.alive=false;
  }
  return liveView({events,characters,round,world_id,scene_id:characters[0].scene_id,save_seq:events.length,growth:{world_ended:false}});
}
const at=(v,end,id,cue)=>roomsForFrame(v,end,roomAtLine(v,end,id),cue);
const rooms=feed=>Object.fromEntries(feed.visible.map(({room})=>[room.id,room.people.map(c=>c.id)]));

test("ferry opening and later reunion are reconstructed at the subtitle cursor, including initial broadcasts",()=>{
  const events=[announce("r0",south),announce("r1",north),line("a","r0",south,"你在吗？"),
    move("c1","r0",south,barge),move("c2","r1",north,barge),move("s1","r0",barge,pier),move("s2","r1",barge,pier)];
  const v=snapshot(ferry,[south,north],events);
  assert.deepEqual(rooms(at(v,0,south)),{[south]:["r0"],[north]:["r1"]});
  assert.deepEqual(rooms(at(v,4,barge)),{[barge]:["r0"],[north]:["r1"]});
  assert.deepEqual(rooms(at(v,5,barge)),{[barge]:["r0","r1"]});
  assert.deepEqual(rooms(at(v,7,pier)),{[pier]:["r0","r1"]});
  assert.equal(at(v,3,north,screenCaptions(v)[0]).active.room.id,south);
  assert.equal(roomsAtLine(snapshot(ferry,[south,south],events.slice(0,2)),2).length,2);
});

test("group walk is a single cut even when public bookkeeping separates receipts",()=>{
  const from="台口",to="道具间";
  const go=i=>event("go"+i,"r"+i,"WorldAdvanced",{story_action:true,walking:true,action_id:"fly",
    action_name:"去道具间",scene_id:from});
  const v=snapshot(theatre,[from,from],[go(0),move("a","r0",from,to),
    event("ack","r0","AIRequestDispatched",{}),go(1),move("b","r1",from,to)]);
  const shots=makeShots(v,0), lines=screenCaptions(v);
  assert.equal(lines.length,1);
  assert.equal(shots.length,1);
  assert.deepEqual(shots[0].actors,["r0","r1"]);
  for(const p of [0,.45,.47,.499,.5,.65,1]){
    const cut=cameraEnd(v,shots[0],p,lines[0].end,lines[0]);
    const room=p<.5?from:to;
    assert.deepEqual(rooms(at(v,cut,room)),{[room]:["r0","r1"]});
  }
});

test("a remark between two crossings prevents the second person appearing in the first room early",()=>{
  const v=snapshot(theatre,["台口","台口"],[move("m1","r0","台口","道具间"),
    keeper("remark","道具间","道具师"),move("m2","r1","台口","道具间")]);
  assert.deepEqual(makeShots(v,0).map(s=>s.actors),[["r0"],["r1"]]);
  assert.deepEqual(rooms(at(v,2,"道具间")),{道具间:["r0"],台口:["r1"]});
});

test("an extra checkpoint inside a group walk extends one shot and one caption without resetting their clocks",()=>{
  const a="中庭",b="监控室";
  const go=i=>[event("go"+i,"r"+i,"WorldAdvanced",{story_action:true,walking:true,action_id:"enter",
    action_name:"进监控室",scene_id:a}),move("at"+i,"r"+i,a,b)];
  const one=snapshot(mall,[a,a],[...go(0)]),both=snapshot(mall,[a,a],[...go(0),...go(1)]);
  const d=new Director(one);
  const c=new CaptionPlayer({setPlaybackBusy(){},pauseVoice(){},cancelVoice(){},speakLine:async()=>{}},()=>{});
  c.accept(one,screenCaptions(one),d.busy);
  d.tick(100,false,1);d.tick(200,false,1);
  c.tick(100,1,null,true);c.tick(200,1,null,true);
  const progress=d.progress,reading=c.readingProgress;
  d.accept(both);c.accept(both,screenCaptions(both),d.busy);
  assert.deepEqual(d.shot.actors,["r0","r1"]);
  assert.equal(d.progress,progress);assert.equal(c.readingProgress,reading);
  assert.equal(c.active.speaker,"沈九、大孟");
  for(let t=300;t<=4200;t+=100){
    const limit=subtitleEnd(both,d.shot,d.progress>=.47);
    const reading=c.tick(t,1,limit,d.busy);
    d.tick(t,false,1,reading,d.beforeAction(c.active?.key));
    const end=cameraEnd(both,d.shot,d.progress,Math.min(c.cursor,limit??4),c.presented);
    assert.equal(roomsAtLine(both,end).length,1);
  }
  assert(!c.pending&&!d.busy);
});

test("the lower transcript labels only the rooms already split in this frame",()=>{
  const a="台口",b="放映间";
  const events=[line("q","r0",a,"带上钥匙了吗？"),move("m","r1",a,b),
    line("r","r1",b,"门已经开了。"),keeper("reply",a,"班主")];
  const v=snapshot(theatre,[a,a],events);
  assert.equal(conversation(throughCaption(v,1))[0].relation,undefined);
  assert.deepEqual(conversation(v).map(l=>l.relation),[undefined,b,a,a]);
  assert.deepEqual(conversation(v).map(l=>[l.room,l.split]),[[a,false],[b,true],[a,true],[a,true]]);
  const joined=snapshot(theatre,[a,a],[...events,move("m2","r0",a,b),line("all","r0",b,"走吧。")]);
  assert.equal(conversation(joined).at(-1).relation,undefined);
  assert.deepEqual(conversation(throughCaption(joined,4)),conversation(v));
});

test("a mall witness cannot be in two split rooms, the inactive pane cannot inherit a speaker",()=>{
  const a="中庭",b="修鞋摊背后",c="监控室";
  const v=snapshot(mall,[a,a,a],[keeper("B",a,"小康",{stage_present:["小康"]}),
    move("to","r1",a,b),keeper("shop",b,"韩队长",{stage_present:["韩队长"]}),move("next","r0",a,c)]);
  const reply=screenCaptions(v).at(-1);
  const feed=at(v,3,b,reply);
  assert.equal(feed.active.roster.talking,"韩队长");
  assert.equal(feed.visible[0].roster.talking,undefined);
  assert.deepEqual(feed.visible[0].roster.cast.map(c=>c.name),["小康"]);
  const next=at(v,4,c);
  assert.equal(next.visible.length,3);
  const all=next.visible.flatMap(c=>c.roster.cast.map(p=>p.name));
  assert.equal(all.length,new Set(all).size);
});

test("an unrelated room and a hidden parent cannot supply an NPC's words, listener or quote",()=>{
  const q=line("q","r0",south,"那边有人吗？");
  const hidden=event("hide","r1","CommunicationSent",{kind:"private",body:"SECRET",scene_id:north});
  const answer={...keeper("reply",north,"船工",{source:"npc_dialogue",npc_to:"沈九"}),parent_event_id:"q"};
  const v=snapshot(ferry,[south,north],[q,hidden,answer,
    {...keeper("hidden",north,"SECRET"),visibility:"private"}]);
  const lines=screenCaptions(v);
  const response=lines.at(-1);
  assert.equal(response.addressedTo,undefined);
  assert.equal(response.reply,undefined);
  assert(!JSON.stringify([v,lines,at(v,3,north,response)]).includes("SECRET"));
  const local=snapshot(ferry,[north,south],[{...q,payload:{...q.payload,scene_id:north}},answer]);
  assert.equal(screenCaptions(local).at(-1).reply.speaker,"沈九");
  const before=screenCaptions(local).find(c=>c.kind==="旁白");
  assert(!at(local,before.end,north,before).active.guest);
});

test("maximum of four panes always includes the current speaker and lists the other posts",()=>{
  const start=["台口","道具间","放映间","舞台","侧门","后门"];
  const v=snapshot(theatre,start,[line("last","r5","后门","有人来过吗？")]);
  const feed=at(v,1,"台口",screenCaptions(v)[0]);
  assert.equal(feed.visible.length,4);assert.equal(feed.active.room.id,"后门");
  assert(feed.visible.includes(feed.active));
  assert.deepEqual(feed.others.map(r=>r.id),["舞台","侧门"]);
});

test("the last occupied post remains until the fall finishes and comes back on replay",()=>{
  const events=[line("before","r0",south,"听见了吗？"),event("down","r1","CharacterDied",{}),
    line("after","r0",south,"有人吗？")];
  const v=snapshot(ferry,[south,north],events);
  assert.equal(roomsForFrame(v,2,roomAtLine(v,2,north),undefined,true).visible.length,2);
  assert.equal(at(v,2,north).visible.length,1);
  assert.equal(at(v,1,north).visible.length,2);
  assert.deepEqual(conversation(v).map(c=>c.split),[true,false]);
  assert.equal(conversation(throughCaption(v,1))[0].split,true);
});

test("only intact script paragraphs either side of a recorded voice can be read aloud",()=>{
  const a="有人推开了小窗。",reply="“这里有人吗？”",b="他把手电筒放在桌上。";
  const take=(narration,source="script_fallback")=>snapshot(mall,["保安岗"],[
    keeper("case","保安岗","韩队长",{narration,source,npc_line:"你等一下。" })]);
  const v=take([a,reply,b].join("\n"));
  const cues=screenCaptions(v);
  assert.deepEqual(cues.map(c=>c.text),[a,reply,b,"你等一下。"]);
  assert.deepEqual(cues.map(c=>c.voice),["旁白",undefined,"旁白",undefined]);
  assert.deepEqual(cues.slice(0,3).map(c=>c.transcript.text),[a,a+"\n"+reply,[a,reply,b].join("\n")]);
  for(const unsafe of [take(a+reply+b),take([a,reply,b].join("\n"),"npc_dialogue"),
    take(a+"\n“有人吗？\n我没听清。\n刚才没听见。”\n"+reply)]){
    assert(!screenCaptions(unsafe).some(c=>c.voice));
  }
});

test("only the current spoken line drives the active room, and its clock follows pause and page seeking",async()=>{
  const rows=[keeper("n",south,"船工",{narration:"他把缆绳绕在柱子上。".repeat(9),npc_line:"快上船吧。"}),
    event("secret","r0","CommunicationSent",{kind:"private",body:"SECRET"}),
    event("action","r1","WorldAdvanced",{scene_id:north,story_action:true,action_name:"扶住跳板"}),
    event("clue","r1","WorldFactChanged",{scene_id:north,scope:"discovered",field_note:"跳板上留着一排脚印。"}),
    line("say","r1",north,"你看见谁上船了吗？")];
  const v=snapshot(ferry,[south,north],rows);
  const spoken=[],seen=[];
  const player=new CaptionPlayer({setPlaybackBusy(){},pauseVoice(){},cancelVoice(){},
    speakLine:async line=>{spoken.push([line.speaker,line.text])}},()=>{});
  const lines=screenCaptions(v);
  assert(lines.filter(c=>c.kind==="旁白").length>1);
  player.accept(v,lines,false);
  player.tick(100,.5,null,false);player.tick(200,.5,null,false);
  assert.equal(player.stageMotion.elapsed,50);
  player.setPaused(true);player.tick(7000,.5,null,false);
  assert.equal(player.stageMotion.elapsed,50);
  player.setPaused(false);
  for(let t=7100;player.pending&&t<120000;t+=100){
    await Promise.resolve();
    player.tick(t,.5,null,false);
    const c=player.active,m=player.stageMotion;
    if(!c||seen.at(-1)===c.key)continue;
    seen.push(c.key);
    if(c.kind==="私聊"||c.kind==="行动"){assert.equal(m,undefined);continue;}
    assert.equal(m.text,c.text);
    assert(!m.text.includes("SECRET"));
    assert.equal(m.key,c.key);
    if(c.kind==="台词"){
      assert.equal(m.speaker,c.speaker);
      player.seekDialogue(.5);
      assert.equal(player.stageMotion.elapsed,m.duration*.5);
    }else assert.equal(m.speaker,undefined);
  }
  assert.deepEqual(seen,lines.map(c=>c.key));
  assert.deepEqual(spoken,lines.filter(c=>["旁白","线索"].includes(c.kind)).map(c=>[c.kind,c.text]));
  assert.equal(player.stageMotion,undefined);
});

test("the case script shows inline quotations but only surrounding narration is sent for reading",()=>{
  const make=(source,narration)=>snapshot(mall,["保安岗"],[keeper("call","保安岗","韩队长",{
    source,beat_id:"A01",narration,npc_line:"还听得见吗？"})]);
  const text="桌上响了一声“叮”。他把电话放下了。".repeat(4)+"\n“有人在吗？”\n他起身关上窗。";
  const lines=screenCaptions(make("script_fallback",text));
  assert.equal(lines.filter(c=>c.kind==="旁白").map(c=>c.text).join(""),text.replaceAll("\n",""));
  const reading=lines.filter(c=>c.voice).map(c=>c.reading??c.text).join("");
  assert.equal(reading,text.replace(/“[^”]*”|\n/gu,""));
  assert(!screenCaptions(make("npc_dialogue",text)).some(c=>c.voice));
  assert(!screenCaptions(make("script_fallback","窗外响了一声。“这句话没有结束。")).some(c=>c.voice));
});

test("a published performance replaces the description without changing the physical action or its actor",()=>{
  const scene_id="保安岗";
  const action={scene_id,story_action:true,action_name:"翻值班簿",action_id:"簿",action_description:"查看今天的安排。"};
  const script=performance=>snapshot(mall,[scene_id],[event("hand","r0","WorldAdvanced",{...action,performance})]);
  const v=script("  翻到今天这一页，把簿子推给小康。  ");
  const [cue]=screenCaptions(v);
  assert.equal(cue.action,action.action_name);assert.equal(cue.speaker,"沈九");
  assert.equal(cue.text,"翻到今天这一页，把簿子推给小康。");
  assert.equal(makeShots(v,0)[0].label,action.action_name);
  assert.equal(cue.voice,undefined);
  assert.equal(screenCaptions(script(" "))[0].text,screenCaptions(script(undefined))[0].text);
  assert.equal(screenCaptions(script({private:"secret"}))[0].text,screenCaptions(script(undefined))[0].text);
});

test("the guard post recording, shutter and street witnesses follow the visible paragraph on replay",()=>{
  const post="保安岗",dock="卸货口";
  const recording=keeper("clip",post,"方师傅",{beat_id:"A03a",narration:"他按下了录音回放键。"});
  const first=snapshot(mall,[post],[recording]);
  assert.equal(at(first,1,post,screenCaptions(first).at(-1)).active.roster.night.source,"recording");
  const fromScript=(beat_id,narration,epilogue=false)=>event(beat_id,"keeper","KeeperBeatPlayed",{
    beat_id,narration,source:"script_fallback",scene_id:epilogue?undefined:dock,epilogue});
  const v=snapshot(mall,[dock],[fromScript("E11a","交班簿合上了。\n“大家请从这里离开。”\n卷帘门升起来了。"),
    fromScript("E14","他们离开了。"),fromScript("N1","韩队长接通电话。\n“等一下。”\n小康接过了电话。",true)]);
  const lines=screenCaptions(v);
  const cast=cue=>at(v,cue.end,dock,cue).active.roster;
  assert.equal(cast(lines[0]).night.shutter,"closed");
  assert.equal(cast(lines[2]).night.shutter,"opening");
  assert(cast(lines.at(-1)).night.street);
  assert.deepEqual(cast(lines.at(-1)).cast.map(c=>c.name),["韩队长","小康"]);
  assert.deepEqual(cast(lines.at(-3)).cast.map(c=>c.name),["韩队长"]);
  assert(!cast(lines[3]).night.street);
});

test("a slow replay keeps fresh split events, freezes on pause and does not cross the door early",()=>{
  const q=line("one","r0",south,"你把缆绳系在哪里了？".repeat(6));
  const es=[q,move("two","r0",south,barge,2),line("three","r0",barge,"我已经上来了。",2),
    move("four","r1",north,barge,3),line("five","r1",barge,"走吧。",3)];
  const first=snapshot(ferry,[south,north],[q]),later=snapshot(ferry,[south,north],es,3);
  const seen=[],spoken=[];
  const d=new Director(first);
  const c=new CaptionPlayer({setPlaybackBusy(){},pauseVoice(){},cancelVoice(){},speakLine:async l=>spoken.push(l)},
    l=>{if(l)seen.push(l.key)});
  c.accept(first,screenCaptions(first),d.busy);c.tick(100,.5,null,true);
  c.setPaused(true);d.accept(later);c.accept(later,screenCaptions(later),d.busy);
  c.tick(8000,.5,null,true);assert.equal(c.active.key,"one");
  d.replay(1);c.rewind(1);c.setPaused(false);seen.length=0;
  const counts=new Map();
  for(let t=8100;t<180000 && (c.pending||d.busy);t+=100){
    const limit=subtitleEnd(later,d.shot,d.progress>=.47);
    const reading=c.tick(t,.5,limit,d.busy);
    d.tick(t,false,.5,reading,d.beforeAction(c.active?.key));
    if(!c.active)continue;
    const end=cameraEnd(later,d.shot,d.progress,Math.min(c.cursor,limit??es.length),c.active);
    const feed=at(later,end,lineRoom(later,c.active),c.active);
    counts.set(c.active.key,feed.visible.length);
    assert(feed.active.room.people.some(p=>p.name===c.active.speaker));
  }
  assert.deepEqual(seen,["one","three","five"]);assert.deepEqual([...counts.values()],[2,2,1]);
  assert(!c.pending&&!d.busy);assert.deepEqual(spoken,[]);
});
