import test from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {liveView,makeShots,parallelWorld,roomAtLine} from "../src/components/live/sequence.ts";
import {cameraEnd,roomsForFrame} from "../src/components/live/roomFeed.ts";
import {CaptionPlayer,screenCaptions} from "../src/components/live/captions.ts";
import {cameraInput,placeBadge} from "../src/components/live/huntCamera.ts";
import {paintShot} from "../src/components/live/huntPlayback.ts";
import {localCharges,oathReading} from "../src/components/live/oathLines.ts";
import {effectFor} from "../src/components/live/huntSounds.ts";

const a="残梦事务所",b="河畔大学",c="董事会议厅",world="誓约之血";
const team=["沈九","大孟","阿岚","程诺","老贺"];
const guests=["李鸿瑞","马尔斯","胖子","黑水仙","大师兄","黄亚健","拉里","执行官","埃德加","市长","女警",
  "秘书","威廉","守卫","看护员","哈珀","操作员","深潜者"];
const frame={chapter:"第一章",timeLabel:"周五 09:00",intent:"核对委托人的支票。",cast:team.slice(0,2),
  present:["李鸿瑞","马尔斯"],at:1800,focus:"李鸿瑞",motion:"offer"};
const event=(event_id,payload,event_type="KeeperBeatPlayed",actor_id="keeper")=>({
  event_id,event_type,actor_id,payload,visibility:"public",round_id:1,source:"program"});
const cut=(id,room,text,h={},npc)=>event(id,{scene_id:room,beat_id:id,narration:text,
  ...(npc?{npc_name:h.focus,npc_line:npc}:{}),hunt:{...frame,...h}});
const say=(id,room,i,body,h={})=>event(id,{scene_id:room,kind:"public",body,
  hunt:{...frame,focus:team[i],motion:"call",...h}},"CommunicationSent","R0"+(i+1));
const walk=(id,i,scene_from,scene_to)=>event(id,{scene_from,scene_to},"WorldAdvanced","R0"+(i+1));
const snapshot=(events,rooms=[a,a])=>liveView({world_id:world,scene_id:rooms[0],round:1,save_seq:events.length,
  characters:rooms.map((scene_id,i)=>({id:"R0"+(i+1),name:team[i],alive:true,in_lineup:true,scene_id})),
  events,growth:{world_ended:false}});
const at=(v,cue)=>roomsForFrame(v,cue.end,roomAtLine(v,cue.end,cue.room),cue,false,true);
const read=(v,cue,room=cue.room)=>oathReading(v,room,screenCaptions(v),cue.end,cue);
const offer=cut("A1",a,"李鸿瑞掏出一张支票，马尔斯没伸手。");
const question=cut("A2",a,"",{focus:"马尔斯",motion:"call"},"李鸿瑞，这钱是你出的吗？");
const answer=cut("A3",a,"",{motion:"call",other:"马尔斯"},"三十个同学一起凑的。");

test("edition 10 forwards all locations and two to five people to the pixel camera using only the current cut",()=>{
  const data=JSON.parse(readFileSync(new URL("../../../data/season10/誓约之血.json",import.meta.url),"utf8"));
  assert.equal(parallelWorld(data.world_id),true);
  assert.equal(data.scenes.length,30);
  for(const [i,{scene_id:room}] of data.scenes.entries()){
    const cast=team.slice(0,2+i%4),focus=guests[i%guests.length];
    const e=cut("n",room,"",{motion:"call",focus,present:[focus],cast},"请进。");
    e.payload.stage_present=["过时的名字"];
    const v=snapshot([e,cut("later",room,"门关上了。",{cast,present:[]})],cast.map(()=>room));
    const [cue,next]=screenCaptions(v);
    const cam=at(v,cue).active;
    const shot=paintShot({room:cam.room},cam.room,0,cue,900);
    const input=cameraInput(shot.room,cam.roster,1200,true,cue);
    assert.equal(input.room,room);
    assert.equal(input.world,world);
    assert.deepEqual(input.people.map(p=>p.name),cast);
    assert.deepEqual(input.npcs.map(p=>p.name),[focus]);
    assert.equal(input.speaker,focus);
    assert.equal(input.progress,.5);
    assert.equal(input.text,cue.text);
    assert.deepEqual(at(v,next).active.roster.cast,[]);
  }
});

test("context is local, previous action survives polling and the current NPC question never exposes its answer",()=>{
  const future=cut("A4",a,"未播的后文。",{intent:"未来目的",chapter:"未来章节",timeLabel:"明天",present:["后来的人"]});
  const v=snapshot([offer,question,answer,future]);
  const lines=screenCaptions(v);
  const context=read(v,lines[1]);
  assert.equal(context.intent,frame.intent);
  assert.equal(context.chapter,frame.chapter);
  assert.equal(context.timeLabel,frame.timeLabel);
  assert.equal(context.previous.key,"A1");
  assert.equal(context.latest.addressedTo,"李鸿瑞");
  assert.equal(context.history.length,2);
  assert.doesNotMatch(JSON.stringify(context),/三十个|未来|未播|后来的人|明天/);
  const idle=oathReading(v,a,lines,3);
  assert.equal(idle.previous.speaker,"马尔斯");
  assert.equal(idle.latest.addressedTo,"马尔斯");
  assert.equal(idle.latest.key,"A3-npc");
  assert.equal(oathReading(v,a,lines,0).history.length,0);
  assert.equal(oathReading(v,a,lines,4,{...lines[1],key:"old-save"}).history.length,0);
});

test("same event caption pages, an NPC reply and hidden payloads stay on their own side of the cursor",()=>{
  const text="李鸿瑞从文件包里拿出了账本，摊在马尔斯面前，用手指着最上面的一行。"+
    "那一行的右上角，有个刚刚被人用钢笔划掉的旧地址。";
  const e=cut("long",a,text,{focus:"李鸿瑞"},"马尔斯，拿放大镜来。");
  const whisper=say("secret",a,0,"私信原文",{intent:"秘密",present:["陌生人"]});
  whisper.payload.kind="private";
  const v=snapshot([e,whisper,{...question,visibility:"main_god_only"},
    {...answer,payload:{...answer.payload,content_hidden:true}}]);
  const lines=screenCaptions(v);
  assert.equal(lines.length,3);
  assert.doesNotMatch(JSON.stringify(read(v,lines[0])),/旧地址|放大镜/);
  assert.doesNotMatch(JSON.stringify(read(v,lines[1])),/放大镜/);
  assert.equal(read(v,lines[1]).previous.text,lines[0].text);
  assert.equal(read(v,lines[2]).previous.text,text);
  const idle=oathReading(v,a,lines.slice(0,2),1);
  assert.equal(idle.latest.text,text);
  assert.equal(idle.history.length,1);
  assert.doesNotMatch(JSON.stringify(lines),/私信|秘密|陌生人|三十个/);
  assert.deepEqual(roomsForFrame(v,v.events.length,roomAtLine(v,4,a)).active.roster.cast.map(p=>p.name),frame.present);
});

test("five players split together, move a witness to just one pane, then reunite with no borrowed speech",()=>{
  const left={cast:team.slice(0,2),present:["女警"],intent:"查档案。"};
  const right={cast:team.slice(2),present:["女警","秘书"],intent:"找秘书。"};
  const events=[cut("open",a,"门开了。",{cast:team}),
    ...team.map((_,i)=>walk("w"+i,i,a,i<2?b:c)),
    say("B",b,0,"女警，能查一下姓名吗？",left),
    cut("C",c,"",{...right,motion:"call",focus:"秘书"},"程诺，签个字。"),
    say("B2",b,1,"我也去找。",{...left,present:[],other:"秘书"}),
    ...team.map((_,i)=>walk("g"+i,i,i<2?b:c,a)),
    cut("end",a,"大家回到了事务所。",{cast:team,present:[]})];
  const v=snapshot(events,team.map(()=>a)),lines=screenCaptions(v);
  const cuts=makeShots(v,0);
  assert.deepEqual(cuts.map(s=>s.travel),["split","gather"]);
  for(const [turn,expected] of [[.4,1],[.6,2]]){
    const end=cameraEnd(v,cuts[0],turn,2);
    assert.equal(roomsForFrame(v,end,roomAtLine(v,end,a),undefined,false,true).visible.length,expected);
  }
  const atLeft=at(v,lines[1]),atRight=at(v,lines[2]);
  assert.deepEqual(atLeft.visible.map(c=>c.room.people.length),[2,3]);
  assert.deepEqual(atLeft.visible.map(c=>c.roster.cast.map(p=>p.name)),[["女警"],[]]);
  assert.deepEqual(atRight.visible.map(c=>c.roster.cast.map(p=>p.name)),[[],right.present]);
  assert.equal(lines[2].addressedTo,"程诺");
  assert.equal(lines[3].addressedTo,undefined);
  assert.equal(read(v,lines[3]).previous,undefined);
  assert.deepEqual(read(v,lines[3]).history.map(c=>c.key),["B","B2"]);
  assert.equal(read(v,lines[2]).intent,right.intent);
  assert.equal(at(v,lines[4]).visible.length,1);
  assert.deepEqual(read(v,lines[4]).history.map(c=>c.key),["end"]);
});

test("unrelated actions do not become a question, and private parents never create an address",()=>{
  const a1=cut("desk",a,"马尔斯拉开抽屉。",{focus:"马尔斯"});
  const a2=say("word",a,0,"那边下雨了。");
  a2.parent_event_id="hidden";
  const v=snapshot([a1,{...question,event_id:"hidden",visibility:"private"},a2]);
  const last=screenCaptions(v)[1];
  assert.equal(last.addressedTo,undefined);
  assert.equal(read(v,last).previous,undefined);
  assert.deepEqual(read(v,last).history.map(c=>c.key),["desk","word"]);
});

test("speech and AI lines stay silent. Narration, clue and replay use one clock, including a slow voice and a poll",async()=>{
  const clue=event("fact",{scene_id:a,scope:"discovered",field_note:"章上的日期是周五。"},"WorldFactChanged");
  const v=snapshot([cut("n",a,"墙上的钟指向09:00。李鸿瑞说：“这是我的。”"),question,
    {...say("ai",a,1,"走吧。"),source:"ai_intent"},clue,clue]);
  const spoken=[],shown=[];
  let finish,now=100;
  const player=new CaptionPlayer({speakLine:item=>{spoken.push(item);return new Promise(resolve=>{finish=resolve})},
    setPlaybackBusy(){},cancelVoice(){},pauseVoice(){}},line=>{if(line)shown.push(line.key)});
  const tick=count=>{for(let t=0;t<count;t++)player.tick(now+=100,1,null,false)};
  player.accept(v,screenCaptions(v),false);
  tick(180);
  assert.equal(player.active.key,"n");
  assert.equal(spoken.length,1);
  assert.doesNotMatch(spoken[0].text,/这是我的/);
  assert.match(spoken[0].text,/09点00分/);
  finish();await Promise.resolve();
  tick(4);
  assert.equal(player.active.key,"A2-npc");
  player.setPaused(true);
  const held=player.elapsed;
  player.accept(structuredClone(v),screenCaptions(v),false);
  tick(100);assert.equal(player.elapsed,held);
  player.setPaused(false);
  for(let step=0;step<60 && player.active.key!=="ai";step++)tick(1);
  assert.equal(player.active.key,"ai");
  tick(24);assert.equal(player.active.key,"ai");
  tick(12);assert.equal(player.active.key,"fact");
  assert.deepEqual(spoken.map(line=>line.speaker),["旁白","线索"]);
  finish();await Promise.resolve();tick(80);
  assert.equal(player.pending,false);
  assert.deepEqual(shown,["n","A2-npc","ai","fact"]);
  player.rewind(1);tick(1);
  assert.equal(player.active.key,"n");
  assert.equal(read(v,player.active).history.length,1);
  player.dispose();
});

test("chapter notes and the roll belong to one public cut, including zero counts and equal rolls",()=>{
  const roll={skill:"查账",who:"沈九",roll:55,target:55};
  const first=cut("test",a,"他翻开了账本。",{sanity:{"沈九":0,"大孟":87,"不在现场":60},
    check:roll,vials:0,hits:0});
  const next=cut("fail",a,"他放下了账本。",{check:{...roll,roll:56},vials:1,hits:3});
  const v=snapshot([first,next,question]);
  const [one,two,three]=screenCaptions(v);
  const detail=read(v,one);
  assert.deepEqual(detail.check,roll);
  assert.deepEqual(detail.sanity,[["沈九",0],["大孟",87]]);
  assert.equal(detail.hits,0);
  assert.equal(detail.vials,0);
  assert.equal(read(v,two).check.roll,56);
  assert.equal(oathReading(v,a,screenCaptions(v),2).check,undefined);
  for(const key of ["vials","hits","sanity","check"])assert.equal(read(v,three)[key],undefined);
});

test("a question addressed to a room can carry into a response without assigning a listener",()=>{
  const q=cut("q",a,"",{motion:"call"},"有人在吗？");
  const r=cut("r",a,"",{motion:"call",focus:"马尔斯"},"进来吧。");
  const v=snapshot([q,r]);
  const line=screenCaptions(v)[1];
  assert.equal(line.addressedTo,undefined);
  assert.equal(read(v,line).previous.key,"q-npc");
});

test("a mid-speech call, response and a conflicting addressee use the public room only",()=>{
  const ask=say("ask",a,0,"这边听不见。马尔斯，你能听见我吗？");
  const reply={...cut("reply",a,"",{motion:"call",focus:"马尔斯"},"能听到。"),parent_event_id:ask.event_id};
  const other=say("other",a,1,"你过来一下。");
  other.payload.npc_to="从未出场的名字";
  assert.deepEqual(screenCaptions(snapshot([ask,reply,other])).map(c=>c.addressedTo),["马尔斯","沈九",undefined]);
});

test("simultaneous casualties and a reunion only reveal their outcomes on their own shots",()=>{
  const events=[
    cut("edge",a,"沈九摔了一跤，大孟伸手去拉他。",{focus:"沈九",other:"大孟"}),
    ...["R01","R02"].map(id=>event("hit"+id,{},"CharacterDied",id)),
    ...["R01","R02"].map(id=>event("warn"+id,{decision_id:id},"InterventionPrompted",id)),
    event("save",{hp_after:1},"InterventionUsed","R02"),
    cut("still",a,"沈九没了呼吸。",{focus:"沈九",motion:"still",cast:["大孟"]}),
    cut("breath",a,"大孟睁开眼。",{focus:"大孟",motion:"breath",cast:["大孟"]}),
    walk("after",1,a,b),
    cut("walk",b,"大孟进了门。",{focus:"大孟",cast:["大孟"],present:[]})
  ];
  const v=snapshot(events,[a,b]);v.characters[0].alive=false;
  const [edge,still,breath,after]=screenCaptions(v);
  const party=line=>at(v,line).active.room.people.map(p=>p.downed?"waiting":p.alive?"alive":"lost");
  assert.deepEqual(party(edge),["alive","alive"]);
  assert.deepEqual(party(still),["lost","waiting"]);
  assert.deepEqual(party(breath),["lost","alive"]);
  assert.deepEqual(party(after),["alive"]);
  assert.equal(at(v,after).visible.length,1);
  assert.doesNotMatch(JSON.stringify(read(v,edge)),/睁开眼|没了呼吸/);
});

test("unrelated motion names do not replay old sound cues",()=>{
  for(const motion of ["blackout","drive","knock","call"])assert.equal(effectFor({motion},world),undefined);
  assert.equal(effectFor({motion:"pulse"},world),"glass");
  assert.equal(effectFor({motion:"blast"},world),"impact");
  assert.equal(effectFor({motion:"call",sfx:"blast"},world),undefined);
});

test("phone harbour crowd keeps names out of occupied rows and the dialogue bubble",()=>{
  const occupied=[{x:22,y:0,w:303,h:32}];
  for(const w of [24,26,25,26,24,40,40,40,40]){
    const badge=placeBadge({x:178,y:68,w,h:16},361,84,occupied,[],true);
    assert.ok(badge.x>=0 && badge.x+w<=361 && badge.y>=0 && badge.y+16<=84);
    assert.ok(!occupied.some(b=>badge.x<b.x+b.w && b.x<badge.x+w &&
      badge.y<b.y+b.h && b.y<badge.y+badge.h));
    occupied.push(badge);
  }
});

test("harbour cameras keep their last local stock. A later volley cannot consume it early",()=>{
  const ship="运输船",bank="岸防阵地";
  const aboard={cast:["沈九"],vials:2,charges:6,hits:5};
  const ashore={cast:["大孟"],vials:1,charges:0,hits:7};
  const v=snapshot([cut("load",ship,"船员装好药筒。",aboard),
    cut("launch",bank,"岸边最后一炮打中了。",ashore),
    cut("more",ship,"还有两次。",{...aboard,charges:2,hits:8})],[ship,bank]);
  const [first,second,third]=screenCaptions(v);
  const stocks=c=>at(v,c).visible.map(cam=>localCharges(cam.room.hunt));
  assert.deepEqual(stocks(first),[6,undefined]);
  assert.deepEqual(stocks(second),[6,0]);
  assert.deepEqual(stocks(third),[2,0]);
  assert.equal(read(v,second).vials,undefined);
  assert.equal(read(v,second).charges,0);
  assert.equal(read(v,first).hits,5);
  assert.equal(read(v,third).hits,8);
});
