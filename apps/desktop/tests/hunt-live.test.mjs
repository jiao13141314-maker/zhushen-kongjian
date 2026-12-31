import test from "node:test";
import assert from "node:assert/strict";
import { liveView,roomAtLine,makeShots,subtitleEnd } from "../src/components/live/sequence.ts";
import { cameraEnd,roomsForFrame } from "../src/components/live/roomFeed.ts";
import { screenCaptions,CaptionPlayer } from "../src/components/live/captions.ts";
import { Director } from "../src/components/live/director.ts";
import { paintShot,rescueLeadIn,rescueRate } from "../src/components/live/huntPlayback.ts";
import { cameraInput,clearHeads,placeBadge,projectedSpeaker,splitMagnification } from "../src/components/live/huntCamera.ts";
import { effectFor,transient,HuntSounds } from "../src/components/live/huntSounds.ts";

const a="中庭扶梯",b="监控室",c="卷帘机房";
const event=(event_id,payload,event_type="KeeperBeatPlayed",actor_id="keeper")=>({
  event_id,event_type,actor_id,payload,visibility:"public",round_id:1,source:"program"});
const h=(motion,focus="沈九",cast=["沈九","大孟"])=>({motion,focus,other:"",cast,at:2600});
const shot=(id,room,motion,text,cast,stage_present=[])=>event(id,{
  beat_id:"H1",scene_id:room,stage_present,narration:text,hunt:h(motion,cast?.[0],cast)
});
const move=(id,actor,scene_from,scene_to)=>event(id,{scene_from,scene_to},"WorldAdvanced",actor);
const view=(events,rooms=[a,a])=>liveView({world_id:"偷天换日",scene_id:rooms[0],round:1,save_seq:events.length,
  characters:rooms.map((scene_id,i)=>({id:"p"+i,name:["沈九","大孟","阿岚"][i],alive:true,in_lineup:true,scene_id})),
  events,growth:{world_ended:false}});
const at=(v,cue)=>roomsForFrame(v,cue.end,roomAtLine(v,cue.end,cue.room),cue,false,true);
const opening=()=>shot("first",a,"gate","卷帘门落下来。",undefined,["小康"]);

test("hunt picks only the public current room and keeps a separate last pose in the other pane",()=>{
  const v=view([opening(),move("left","p0",a,b),move("right","p1",a,c),
    shot("rope",b,"snap","绳子断了。",["沈九"],["小康"]),
    shot("knock",c,"knock","听见三下敲门声。",["大孟"]),
    event("radio",{kind:"public",body:"我上楼了。",scene_id:c,stage_present:[],hunt:h("call","大孟",["大孟"])},"CommunicationSent","p1"),
    move("join","p0",b,c),shot("join2",c,"rescue","他扶住了同伴。")
  ],[c,c]);
  const lines=screenCaptions(v);
  const start=at(v,lines[0]);
  assert.equal(start.visible.length,1);
  assert.deepEqual(start.active.roster.cast.map(n=>n.name),["小康"]);
  assert.equal(start.active.room.hunt.eventId,"first");
  const cut=at(v,lines[1]);
  assert.deepEqual(cut.visible.map(s=>s.room.hunt?.eventId),["rope",undefined]);
  assert.deepEqual(cut.visible[1].roster.cast,[]);
  const call=at(v,lines[3]);
  assert.deepEqual(call.visible.map(s=>s.room.hunt?.eventId),["rope","radio"]);
  assert.equal(call.active.room.hunt.lastAction.eventId,"knock");
  assert.equal(call.visible[0].room.hunt.progress,1);
  assert.deepEqual(call.visible.map(s=>s.room.people.map(r=>r.name)),[["沈九"],["大孟"]]);
  assert.equal(at(v,lines[4]).visible.length,1);
  assert.deepEqual(at(v,lines[1]),cut);
});

test("entrance starts at zero, holds through a slow voice and restarts on explicit replay only",async()=>{
  const v=view([opening(),shot("next",a,"fall","他倒下了。")]);
  const lines=screenCaptions(v), d=new Director(v),speech=[];
  let finish;
  const p=new CaptionPlayer({pauseVoice(){},cancelVoice(){},setPlaybackBusy(){},
    speakLine(line){speech.push(line);return new Promise(r=>finish=r)}},()=>{});
  p.accept(v,lines,d.busy);
  assert.equal(d.shot.pose,"watch");
  const sample=()=>{
    const room=at(v,p.active).active.room;
    return paintShot(d.shot,room,0,p.active,p.elapsed).room.hunt;
  };
  p.tick(100,1,null,false);
  assert.equal(sample().elapsed,0);
  p.tick(200,.5,null,false);
  assert.equal(sample().elapsed,50);
  p.setPaused(true);p.tick(400,.5,null,false);assert.equal(sample().elapsed,50);
  p.setPaused(false);
  for(let t=500;t<=5000;t+=100)p.tick(t,2,null,false);
  assert.equal(sample().progress,1);assert.equal(sample().duration,2600);
  assert.equal(sample().eventId,"first");assert.equal(speech.length,1);
  finish();await Promise.resolve();
  for(let t=5100;t<=5400;t+=100)p.tick(t,1,null,false);
  assert.equal(sample().eventId,"next");assert.equal(speech.length,2);
  p.rewind(1);p.tick(5500,1,null,false);
  assert.equal(sample().eventId,"first");assert.equal(sample().elapsed,0);
  p.dispose();
});

test("a private or hidden take cannot replace the last camera, initiate effects or leak into the cast",()=>{
  const secret=shot("secret",b,"hit","不要公开。",["沈九"],["陌生人"]);
  const events=[opening(),{...secret,visibility:"private"},
    {...secret,event_id:"mask",payload:{...secret.payload,content_hidden:true}},
    event("dm",{kind:"private",body:"不要公开。",scene_id:b,hunt:h("hit"),stage_present:["陌生人"]},"CommunicationSent","p0")];
  const v={...view(events),events};
  const lines=screenCaptions(v),last=at(v,lines.at(-1));
  assert.equal(last.active.room.hunt.eventId,"first");
  assert.deepEqual(last.active.roster.cast.map(n=>n.name),["小康"]);
  assert(!lines.at(-1).cut);assert(!lines.at(-1).voice);
  assert.equal(cameraInput(last.active.room,last.active.roster,30,true,lines.at(-1)).text,"");
  const reset=view([...events,event("reset",{},"WorldStarted")]);
  assert(!roomAtLine(reset,reset.events.length,a).hunt);
});

test("NPC and player dialogue each get one silent cut, even when the prose has several pages",()=>{
  const e=shot("long",a,"fall","有东西砸在卷帘门上。".repeat(12),undefined,["小康"]);
  e.payload.npc_name="小康";e.payload.npc_line="小心！";
  const v=view([e,event("npc",{scene_id:a,npc_name:"小康",npc_line:"听到了吗？",hunt:h("call","小康"),stage_present:["小康"]}),
    event("answer",{scene_id:a,body:"听到了。",kind:"public",hunt:h("call"),stage_present:["小康"]},"CommunicationSent","p0")]);
  const lines=screenCaptions(v);
  assert(lines.length>4);
  assert.deepEqual(lines.filter(c=>c.cut).map(c=>c.cut.eventId),["long","npc","answer"]);
  assert(lines.filter(c=>c.kind==="台词").every(c=>!c.voice));
  assert(lines.filter(c=>c.kind==="旁白").every(c=>c.voice==="旁白"));
  assert.equal(at(v,lines.at(-1)).active.room.hunt.lastAction.eventId,"long");
});

test("empty narration and a player's public reply with hunt metadata stay with their own speakers",()=>{
  const cast=["沈九"],present=["小康"];
  const speech=(name,word)=>event(name,{scene_id:b,stage_present:present,narration:"",
    npc_name:name,npc_line:word,hunt:h("call",name,cast)});
  const answer=event("reply",{scene_id:b,stage_present:present,kind:"public",body:"听到了。",
    hunt:h("call","沈九",cast)},"CommunicationSent","p0");
  const v=view([speech("小康","你听见了吗？"),{...answer,source:"ai_intent"},
    speech("对讲机","快出来。"),speech("水里的声音","来帮我。"),speech("坡底的声音","等等我。")],[b,c]);
  const lines=screenCaptions(v);
  assert.deepEqual(lines.map(c=>c.speaker),["小康","沈九","对讲机","水里的声音","坡底的声音"]);
  for(const [index,cue] of lines.entries()){
    const {active,visible}=at(v,cue);
    assert.equal(cue.kind,"台词");assert(!cue.voice);
    assert.equal(cue.cut.eventId,v.events[index].event_id);
    assert.equal(active.room.id,b);assert.equal(visible.length,2);
    const input=cameraInput(active.room,active.roster,100,true,cue);
    assert.equal(input.speaker,cue.speaker);
    assert.equal(input.hunt.motion,"call");
    assert.equal(input.text,cue.text);
    assert.deepEqual(input.npcs.map(c=>c.name),["小康"]);
    assert.equal(!!active.roster.voice,index>=2);
    assert(!visible.find(p=>p.room.id===c).room.hunt);
  }
});

test("party members pass through one door together and a new location has no borrowed action",()=>{
  const v=view([opening(),move("a","p0",a,b),move("b","p1",a,b),shot("after",b,"look","他回过头。")],[b,b]);
  const [walk]=makeShots(v,0);
  assert.deepEqual(walk.actors,["p0","p1"]);
  for(const p of [.18,.49,.5,.76]){
    const end=cameraEnd(v,walk,p,p<.47?1:3),room=roomAtLine(v,end,p<.5?a:b);
    assert.equal(roomsForFrame(v,end,room).visible.length,1);
    assert.equal(room.hunt?.eventId,p<.5?"first":undefined);
    const input=cameraInput(room,undefined,450,true,undefined,walk,p);
    assert.deepEqual(input.walking.names,["沈九","大孟"]);
    assert.equal(input.walking.entering,p>=.5);
  }
});

test("only the public prose around a shouted warning can reach the voice port",()=>{
  const first=shot("scene",a,"pull","小康喊：“让开！”接着按下急停。");
  const [line]=screenCaptions(view([first]));
  assert.equal(line.voice,"旁白");
  assert.equal(line.reading,"小康喊。接着按下急停。");
  assert(!screenCaptions(view([{...first,source:"ai_intent"}]))[0].voice);
});

test("3D speech follows heads or remote sound sources and falls back for a missing speaker",()=>{
  const out={points:[{name:"沈九",x:300,y:360,headX:240,headY:135},{name:"大孟",x:700,y:325,visible:false}]};
  assert.deepEqual(projectedSpeaker(out,"沈九"),{x:.25,y:.25});
  assert(!projectedSpeaker(out,"大孟"));
  assert.equal(splitMagnification(320,180,out),1);
  assert.equal(splitMagnification(410,480,out),1.36);
  assert.equal(splitMagnification(410,480,{points:[{name:"沈九",x:75,y:213}]}),1);
  assert.deepEqual(projectedSpeaker({...out,mouth:{x:480,y:270}},"广播"),{x:.5,y:.5});
  const heads=[{x:.43,y:.38,feet:.61}];
  const moved=clearHeads(heads,480,270,268,156,69,224,50);
  assert(moved.x>=222 && moved.x<=254 && moved.y===69);
  const raised=clearHeads(heads,480,270,268,126,69,284,50);
  assert(raised.y+50<.38*270 && raised.x>=6 && raised.x+284<=474);
  assert.deepEqual(clearHeads([{x:.43,y:.75,feet:.91}],480,270,268,126,69,284,50),{x:126,y:69});
});

test("alternating mall receipts give one split and one reunion without skipping the intervening line",()=>{
  const end="玻璃连廊";
  const v=view([opening(),move("l","p0",a,b),move("r","p1",a,c),
    shot("alarm",b,"knock","门响了。",["沈九"]),
    move("r2","p1",c,end),move("l2","p0",b,end),shot("meet",end,"run","他们赶到玻璃连廊。")],[end,end]);
  const shots=makeShots(v,0);
  assert.deepEqual(shots.map(s=>s.travel),["split","gather"]);
  assert.deepEqual(shots.map(s=>[s.moveStartKey,s.endKey]),[["l","r"],["r2","l2"]]);
  for(const [i,s] of shots.entries())for(const p of [.14,.49,.51,.83]){
    const cursor=cameraEnd(v,s,p,i?6:3);
    const room=roomAtLine(v,cursor,p<.5?s.from.id:s.room.id);
    const panes=roomsForFrame(v,cursor,room,undefined,false,true).visible;
    const split=i===0?p>=.5:p<.5;
    assert.equal(panes.length,split?2:1);
    assert(!panes.some(c=>c.room.hunt?.eventId==="meet"));
    const moves=panes.map(c=>cameraInput(c.room,c.roster,45,false,undefined,s,p).walking);
    assert.deepEqual(moves.flatMap(m=>m.names).sort(),["沈九","大孟"].sort());
    assert(moves.every(m=>m.entering===(p>=.5)));
  }
  const separate=view([opening(),move("l","p0",a,b),shot("call",a,"look","他回头看了一眼。",["大孟"]),
    move("r","p1",a,c)],[b,c]);
  assert.equal(makeShots(separate,0).length,2);
});

test("an earlier death is reversible on replay and never leaves a third pane in the split",()=>{
  const before=shot("before",a,"teeth","他仍然在场。",["沈九","大孟","阿岚"]);
  const call=(id,room,name,actor)=>event(id,{scene_id:room,stage_present:[],
    kind:"public",body:"听得见吗？",hunt:h("call",name,[name])},"CommunicationSent",actor);
  const v=view([before,event("loss",{},"CharacterDied","p0"),move("left","p1",a,c),move("right","p2",a,b),
    call("mic",b,"阿岚","p2"),call("motor",c,"大孟","p1")],[a,c,b]);
  v.characters[0].alive=false;
  const lines=screenCaptions(v);
  assert.deepEqual(lines.map(l=>l.cut?.eventId),["before","mic","motor"]);
  for(const line of lines.slice(1)){
    const f=at(v,line);
    assert.equal(f.active.room.id,line.room);
    assert.equal(f.active.room.hunt.focus,line.speaker);
    assert.deepEqual(f.visible.map(p=>p.room.id).sort(),[b,c].sort());
    assert.equal(f.others.length,0);
  }
  assert.equal(at(v,lines[0]).active.room.people.filter(q=>q.alive).length,3);
});

test("full replay routes the lines before each crossing through pauses, polls and speed changes",async()=>{
  const exit="玻璃连廊";
  const v=view([opening(),event("voice",{scene_id:a,hunt:h("call","小康"),stage_present:["小康"],
    npc_name:"小康",npc_line:"那边的灯灭了，快来帮忙。",narration:""}),
    move("l","p0",a,b),move("r","p1",a,c),
    shot("look",b,"watch","他盯着监控画面。",["沈九"]),
    event("motor",{kind:"public",body:"我看见手轮了。",scene_id:c,hunt:h("call","大孟",["大孟"]),
      stage_present:[]},"CommunicationSent","p1"),
    move("l2","p0",b,exit),move("r2","p1",c,exit),shot("end",exit,"meet","两扇门同时打开。")
  ],[exit,exit]);
  v.growth.world_ended=true;
  const d=new Director(v),lines=screenCaptions(v),seen=[],voices=[];
  const p=new CaptionPlayer({pauseVoice(){},cancelVoice(){},setPlaybackBusy(){},
    async speakLine(line){voices.push(line)}},()=>{});
  p.accept(v,lines,d.busy);
  assert(!p.pending);
  d.replay();p.rewind();
  for(let i=1;i<1500&&(p.pending||d.busy);i++){
    const now=i*97,rate=i%51<30 ? .5 : 2,hold=i%29<3;
    if(i%40===0){
      const poll=structuredClone(v);
      d.accept(poll);p.accept(poll,screenCaptions(poll),d.busy);
    }
    const limit=subtitleEnd(v,d.shot,d.progress>=(d.shot.from?.id ? .5 : .47));
    p.setPaused(hold);
    const reading=p.tick(now,rate,limit,d.busy);await Promise.resolve();
    if(!hold)d.tick(now,false,rate,reading,d.beforeAction(p.active?.key));
    const cue=p.active;
    if(!cue)continue;
    const end=cameraEnd(v,d.shot,d.progress,Math.min(p.cursor,limit??v.events.length),cue);
    const f=roomsForFrame(v,end,roomAtLine(v,cue.end,cue.room),cue,false,true);
    assert.equal(f.active.room.hunt.eventId,cue.cut.eventId);
    if(seen.at(-1)?.[0]!==cue.key)seen.push([cue.key,f.visible.length]);
  }
  assert.deepEqual(seen,[["first",1],["voice-npc",1],["look",2],["motor",2],["end",1]]);
  assert.deepEqual(voices.map(v=>v.speaker),["旁白","旁白","旁白"]);
  assert(!p.pending&&!d.busy);p.dispose();
});

test("short procedural effects stay bounded and fire once at contact, never on a held frame",()=>{
  for(const key of ["gate","snap","knock","splash","impact","glass","ratchet","stuck"]){
    const samples=transient(key,48000);
    assert(samples.length<48000 && samples.every(x=>Number.isFinite(x)&&Math.abs(x)<.2));
    assert(samples.some(x=>Math.abs(x)>.035));
  }
  assert.equal(effectFor({motion:"call"}),undefined);
  assert.equal(effectFor({motion:"call",sfx:"gate"}),undefined);
  assert.equal(effectFor({motion:"closing"}),"ratchet");
  assert.equal(effectFor({motion:"fracture"}),"glass");
  assert.equal(effectFor({motion:"jam"}),"stuck");
  assert.equal(effectFor({motion:"turn_water"}),"splash");
  assert.equal(effectFor({motion:"read",sfx:"snap"}),"snap");
  const old=globalThis.document;
  globalThis.document={hidden:false,hasFocus:()=>true};
  try{
    const effects=new HuntSounds(),log=[];
    effects.ctx={state:"running",sampleRate:24000,createBuffer:(_,length)=>({getChannelData:()=>new Float32Array(length)}),
      createBufferSource:()=>({connect(){},start(){log.push("start")},stop(){log.push("stop")}})};
    const run=(progress,enabled=true,key="one")=>effects.tick({motion:"gate",progress},key,enabled);
    run(.1);assert.deepEqual(log,[]);
    run(.4);run(.5);run(.5,false);run(.7);run(1);
    assert.deepEqual(log,["start","stop"]);
    run(.4,true,"replay");
    assert.deepEqual(log,["start","stop","start"]);
    run(.5,false,"muted");
    run(.6,true,"muted");
    effects.tick({motion:"roll",progress:.74},"roll",true);
    assert.deepEqual(log,["start","stop","start","stop"]);
    effects.tick({motion:"roll",progress:.81},"roll",true);
    assert.equal(log.at(-1),"start");
    const taps=log.filter(e=>e==="start").length;
    for(const p of [.05,.29,.5,.5,.55,.77,.8,.93])
      effects.tick({motion:"jam",progress:p},"jam",p!==.5);
    assert.equal(log.filter(e=>e==="start").length,taps+2);
  }finally{if(old===undefined)delete globalThis.document;else globalThis.document=old}
});

const danger=(id,actor,kind,payload={})=>({...event(id,payload,kind,actor),round_id:19});
const warning=(id,actor)=>danger(id,actor,"InterventionPrompted",{
  decision_id:id,character_id:actor,remaining_seconds:60});
const lift="货梯";
function liftView(records,prompt=null){
  const v=view(records,[lift,lift]);
  return {...v,prompt,round:19};
}
const liftShots=()=>[
  {...shot("start",lift,"dent","他抡起扳手。"),round_id:19},
  {...shot("impact",lift,"crash","轿底砸进了地坑。"),round_id:19},
  danger("hurt0","p0","DamageApplied",{hp_after:0,amount:4}),
  danger("down0","p0","CharacterDied"),danger("down1","p1","CharacterDied"),
  warning("decision0","p0"),warning("decision1","p1")
];

test("a cold rescue mount shows the current danger once, waits for narration, then settles in engine order",async()=>{
  const prior={...opening(),round_id:18};
  const pack=[prior,...liftShots()];
  const v=liftView(pack);
  assert.deepEqual(rescueLeadIn(v),{first:1,id:"decision0",seconds:60});
  assert.equal(makeShots(v,0).length,0);
  const d=new Director(v),spoken=[],states=[];
  let finish;
  const p=new CaptionPlayer({pauseVoice(){},cancelVoice(){},setPlaybackBusy(on){states.push(on)},
    speakLine(line){spoken.push(line.text);return new Promise(ok=>finish=ok)}},()=>{});
  const send=view=>{d.accept(view);p.accept(view,screenCaptions(view),d.busy)};
  send(v);
  let now=0;
  function play(n){for(let i=0;i<n;i++)p.tick(now+=100,1,null,d.busy)}
  play(5);assert.equal(p.active.key,"start");
  const token=p.playId;
  send(structuredClone(v));assert.equal(p.playId,token);
  finish();await Promise.resolve();play(35);
  assert.equal(p.active.key,"impact");
  play(65);assert.equal(p.active.key,"impact");assert.deepEqual(states,[true]);
  finish();await Promise.resolve();play(5);
  assert.deepEqual(states,[true,false]);
  send(liftView(pack,{character_id:"p0",decision_id:"decision0"}));
  const next=[...pack,danger("reply0","p0","InterventionDecided",{decision_id:"decision0",choice:"decline"})];
  assert(!rescueLeadIn(liftView(next)));
  send(liftView(next));play(4);
  assert(!p.pending);
  const second=liftView(next,{character_id:"p1",decision_id:"decision1"});
  send(second);
  assert(roomAtLine(second,next.length,lift).people.every(c=>c.downed));
  const still=shot("still",lift,"still","沈九的手垂了下来。",["大孟"]);
  still.payload.hunt.focus="沈九";
  const restored=shot("breath",lift,"breath","大孟猛地吸进一口气。",["大孟"]);
  const complete=liftView([...next,danger("save","p1","InterventionUsed",{hp_after:1}),
    danger("reply1","p1","InterventionDecided",{decision_id:"decision1",choice:"intervene"}),
    {...still,round_id:19},{...restored,round_id:19}]);
  complete.characters[0].alive=false;
  send(complete);play(3);
  assert.equal(p.active.key,"still");
  const [dead,awaiting]=at(complete,p.active).active.room.people;
  assert(!dead.alive&&!dead.downed);assert(awaiting.downed);
  finish();await Promise.resolve();play(35);
  assert.equal(p.active.key,"breath");
  assert(!at(complete,p.active).active.room.people[1].downed);
  finish();await Promise.resolve();play(40);
  assert.equal(spoken.length,4);assert.deepEqual(states,[true,false,true,false]);p.dispose();
});

test("slow rescue playback reserves time to choose and an urgent modal cancels a long voice exactly once",async()=>{
  assert.equal(rescueRate(.5,8000,60000),.5);
  assert.equal(rescueRate(.5,35000,60000),.7);
  assert.equal(rescueRate(1,30000,8000),2);
  const v=liftView(liftShots()),stops=[];
  let finish;
  const p=new CaptionPlayer({pauseVoice(){},setPlaybackBusy(){},cancelVoice(key){stops.push(key)},
    speakLine(){return new Promise(ok=>finish=ok)}},()=>{});
  p.accept(v,screenCaptions(v),false);p.tick(100,1,null,false);
  const key=p.playId;
  const visible=liftView(v.events,{character_id:"p0",decision_id:"decision0",remaining_seconds:5});
  p.accept(visible,screenCaptions(visible),false);
  p.accept(structuredClone(visible),screenCaptions(visible),false);
  finish();await Promise.resolve();p.tick(200,1,null,false);
  assert.deepEqual(stops,[key]);assert(!p.pending && !p.presented);p.dispose();
});

test("simultaneous injuries in different rooms keep both cameras until each outcome",()=>{
  const events=[{...shot("gate",b,"crush","卷帘卡住了他的衣角。",["沈九"]),round_id:19},
    danger("fallen","p0","CharacterDied"),{...shot("pump",c,"slip","他摔下了台阶。",["大孟"]),round_id:19},
    danger("second","p1","CharacterDied"),warning("d0","p0"),warning("d1","p1")];
  for(const [id,place] of [["p0",b],["p1",c]]){
    const v={...view(events,[b,c]),round:19,prompt:{character_id:id}};
    const f=roomsForFrame(v,events.length,roomAtLine(v,events.length,b),undefined,false,true);
    assert.equal(f.visible.length,2);assert.equal(f.active.room.id,place);
    assert.deepEqual(f.visible.map(p=>p.room.hunt.eventId),["gate","pump"]);
  }
});

test("a waiting poll and a new rescue never replace the previous round's unfinished cut",async()=>{
  const old={...opening(),round_id:18};
  const d=new Director({...view([]),round:18});
  const p=new CaptionPlayer({pauseVoice(){},setPlaybackBusy(){},cancelVoice(){},
    async speakLine(){}},()=>{});
  const send=v=>{d.accept(v);p.accept(v,screenCaptions(v),d.busy)};
  const prev={...view([old]),round:18};
  send({...view([]),round:18});
  send(prev);p.tick(10,1,null,false);await Promise.resolve();
  const token=p.playId;
  send({...prev,phase:"ai_request",round:19});
  const next=liftView([old,...liftShots()]);
  send(next);
  assert.equal(p.playId,token);assert.equal(p.active.key,old.event_id);
  const seen=[];
  for(let i=1;i<200;i++){
    if(i%6===0)send(structuredClone(next));
    p.tick(i*100,1,null,d.busy);await Promise.resolve();
    if(p.active && seen.at(-1)!==p.active.key)seen.push(p.active.key);
  }
  assert.deepEqual(seen,["first","start","impact"]);
  assert.equal(p.queuedMs,0);p.dispose();
});

test("a badge avoids a nearer face and an existing name on mobile and desktop",()=>{
  for(const width of [320,390,1366]){
    const x=width/2,y=90,h=16,w=38;
    const face={x:x-10,y:y-2,w:20,h:27};
    const used={x:x-20,y:y+29,w:40,h:16};
    const rect=placeBadge({x,y,w,h},width,180,[used],[face]);
    for(const b of [face,used])
      assert(rect.x+w<=b.x || rect.x>=b.x+b.w || rect.y+h<=b.y || rect.y>=b.y+b.h);
    assert(rect.x>=2 && rect.y+h<=178 && rect.x+w<=width-2);
  }
});
