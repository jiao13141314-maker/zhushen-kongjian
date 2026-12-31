import {test} from "node:test";
import assert from "node:assert/strict";
import {captionsFor,screenCaptions,chapterAt,CaptionPlayer} from "../src/components/live/captions.ts";
import {liveView,makeShots,roomAtLine,subtitleEnd} from "../src/components/live/sequence.ts";
import {dialoguePages,guestAt,lineRoom,speakerId} from "../src/components/live/speakers.ts";
import {makeFeed,throughCaption,conversation} from "../src/components/live/conversation.ts";
import {hotelNotes} from "../src/components/live/hotelNotes.ts";
import {matchAt} from "../src/components/live/match.ts";
import {backdrop} from "../src/components/live/backdrops.ts";

let count=0;
const event=(event_type,payload,actor_id="R01",round_id=1)=>({
  event_id:"live"+(++count),event_type,actor_id,payload,visibility:"public",round_id
});
const talk=(body,who="R01")=>event("CommunicationSent",{kind:"public",body},who);
const keeper=(scene_id,npc_name,extra={})=>event("KeeperBeatPlayed",{
  scene_id,npc_name,beat_id:"宿_试",npc_line:"我留在这里。",narration:"雨点落在瓦上。\n"+npc_name+"：“我留在这里。”",...extra
},"keeper");
const action=(name,actor,walking=false)=>event("WorldAdvanced",{
  story_action:true,action_id:name,action_name:name,action_description:"把珠扣塞在皮筋前面。",scene_id:"行李房",walking
},actor);
const move=(actor,scene_from="行李房",scene_to="布草间")=>event("WorldAdvanced",{scene_from,scene_to},actor);
const scene=(events,world_id="零点退房")=>({
  events,world_id,scene_id:"行李房",round:1,save_seq:events.length,growth:{world_ended:false},
  characters:["沈九","大孟"].map((name,i)=>({id:"R0"+(i+1),name,scene_id:"行李房",alive:true}))
});

test("the transcript never reveals the answer or chapter ahead of the camera",()=>{
  const q=talk("你能守住这里吗？");
  const a={...keeper("行李房","骆琴",{chapter:"二 · 隔帘",story_turn:"answer"}),parent_event_id:q.event_id};
  const b=keeper("十七号柜","于河",{chapter:"三 · 来客",story_turn:"initiative"});
  const v=scene([q,a,b]);
  const [question,opening,answer]=screenCaptions(v);
  const visible=throughCaption(v,opening.end-1,opening);
  assert.equal(chapterAt(v,0),"");
  assert.equal(chapterAt(v,opening.end),"二 · 隔帘");
  assert(!JSON.stringify(visible.events).includes("我留在这里"));
  assert.equal(guestAt(v,"行李房",opening.end,opening),undefined);
  assert.equal(guestAt(v,"行李房",answer.end,answer).name,"骆琴");
  assert.equal(conversation(v)[2].question,question.text);
  assert.equal(conversation(v)[2].relation,"回复 沈九");
  assert.equal(hotelNotes(visible).length,0);
  assert.equal(hotelNotes(throughCaption(v,answer.end))[0].relation,"证词");
});

test("new evidence uses the public field note once per source and round; only narrator and evidence have voices",async()=>{
  const note={field_note:"衣领的针脚全朝里倒。",scope:"discovered",story_clue:true,clue_id:"未发布标签"};
  const v=scene([keeper("行李房","柜里的人"),talk("不要念这一句。"),action("换扣子","R01"),
    event("WorldFactChanged",note),event("WorldFactChanged",note,"R02"),
    event("WorldFactChanged",{...note,scope:"internal",field_note:"隐藏"}),
    event("WorldFactChanged",{...note,content_hidden:true,field_note:"隐藏"}),
    event("WorldFactChanged",note,"R02",2)]);
  const cues=screenCaptions(v);
  assert.deepEqual(cues.map(c=>c.kind),["旁白","台词","台词","行动","线索","线索"]);
  assert(!JSON.stringify(cues).includes("未发布标签"));
  assert.equal(hotelNotes(v).at(-1).relation,"现场记录");
  const calls=[],busy=[];
  const player=new CaptionPlayer({speakLine:async line=>{calls.push([line.speaker,line.text])},
    setPlaybackBusy:v=>busy.push(v),pauseVoice(){},cancelVoice(){}},()=>{});
  player.accept(v,cues,false);
  for(let now=10;now<100000&&player.pending;now+=100){player.tick(now,1,null,false);await Promise.resolve();}
  assert.deepEqual(calls,[["旁白","雨点落在瓦上。"],["线索",note.field_note],["线索",note.field_note]]);
  assert.deepEqual(busy,[true,false]);
});

test("approved physical action precedes its result; submission, movement and checks don't repeat it",()=>{
  const start=action("改动外袋","R01");
  const v=scene([event("ActionSubmitted",{action_id:"不成立的意向",intent:"隐藏"},"R02"),
    start,event("CheckResolved",{action_id:"改动外袋",success:true}),
    event("WorldFactChanged",{scope:"discovered",field_note:"扣子落在地上。" }),
    action("顺线走","R01",true),move("R01"),action("顺线走","R02",true),move("R02")]);
  v.characters.forEach(c=>c.scene_id="布草间");
  const [first,walk,...extra]=makeShots(v,0);
  assert.equal(extra.length,0);
  assert.equal(first.key,start.event_id);
  assert.equal(first.success,true);
  assert.equal(subtitleEnd(v,first,false),2);
  assert.equal(subtitleEnd(v,first,true),4);
  assert.deepEqual(walk.actors,["R01","R02"]);
  const cues=captionsFor(v);
  assert.deepEqual(cues.map(c=>c.kind),["行动","线索","行动"]);
  assert.equal(cues[2].speaker,"沈九、大孟");
  assert.equal(cues[2].end,subtitleEnd(v,walk,false));
  assert.deepEqual(makeFeed(v,"剧情",()=>null).map(l=>l.text),cues.map(c=>c.text));
  assert.equal(makeFeed(v,"对话",()=>null).length,0);
});

test("a split party is reconstructed at the speaker's turn before a later reunion",()=>{
  const v=scene([keeper("朝南客厅","梅姨"),keeper("北楼梯","安宁"),talk("我在楼下。","R02"),talk("我看见门口了。"),
    move("R02","北楼梯","夹层小院"),move("R01","朝南客厅","夹层小院")],"闹鬼屋");
  v.characters.forEach(c=>c.scene_id="夹层小院");
  const lines=captionsFor(v).filter(c=>c.kind==="台词");
  assert.deepEqual(lines.map(c=>lineRoom(v,c)),["朝南客厅","北楼梯","北楼梯","朝南客厅"]);
  for(const c of lines.slice(2))assert.equal(roomAtLine(v,c.end,lineRoom(v,c)).people[0].id,speakerId(v,c));
});

test("wardrobe and sound source follow the current public room, not the final scene",()=>{
  for(const [world,room,who,source] of [
    ["零点退房","行李房","柜里的人","curtain"],["零点退房","十七号柜","于河","cabinet"],
    ["零点退房","廊下公话","于河","phone"],["零点退房","廊下公话","穿雨衣的客人","window"],
    ["零点退房","发车雨棚","于河","npc"],["闹鬼屋","北楼梯","门外的人","intercom"],
    ["无光的灯塔","旧报务室","小满","radio"],["无光的灯塔","卸货栈桥","棠姐","radio"],
    ["锈海擂台","双角拳台","白仔","pipe"],["锈海擂台","浮筒坡道","白仔","npc"],
    ["沉城第九站","天台晾场","绒婆","quilt"],
    ["沉城第九站","天台晾场","杜婶","pipe"],["沉城第九站","午市站","杜婶","npc"],
    ["沉城第九站","学堂站","宋禾","pipe"],["沉城第九站","第九站","宋禾","npc"],
    ["沉城第九站","白杨站","许姨","phone"],["沉城第九站","屋顶邮局","许姨","npc"],
    ["沉城第九站","煤渣站","许姨","phone"],["沉城第九站","日出街","许姨","phone"],
    ["雪线来电","雪场话务棚","邵蝉","phone"],["雪线来电","隔音廊","邵蝉","npc"],
    ["雪线来电","封道岗","许有根","npc"],["雪线来电","隔音廊","许有根","phone"],
  ]){
    const v=scene([keeper(room,who)],world);
    assert.equal(guestAt(v,room,1,captionsFor(v)[1]).source,source,room+who);
    assert(!guestAt(v,"尚未抵达",1));
  }
  const v=scene([keeper("岸上","甲"),keeper("岸上","乙"),keeper("岸上","甲")],"陌生世界");
  assert.notEqual(guestAt(v,"岸上",1).style,guestAt(v,"岸上",2).style);
  assert.equal(guestAt(v,"岸上",1).style,guestAt(v,"岸上",3).style);
});

test("private content cannot leak through another seat, the raw stream or a hover description",()=>{
  const v=scene([{...talk("不公开"),visibility:"private"},event("CommunicationSent",{kind:"private",body:"不公开"}),
    event("CommunicationSent",{kind:"public",body:"不公开",content_hidden:true}),
    event("ActionSubmitted",{action_id:"拿取",intent:"不公开"}),talk("客厅没开灯。","R02")]);
  v.match_view={players:[{id:"R01",name:"沈九",speech:"不公开"},{id:"R02",name:"大孟",speech:"客厅没开灯。"}]};
  const clean=liveView(v);
  assert(!JSON.stringify(clean).includes("不公开"));
  assert.equal(matchAt(clean,clean.match_view,1).players[1].speech,undefined);
  assert.equal(matchAt(clean,clean.match_view,clean.events.length).players[1].speech,"客厅没开灯。");
});

test("page boundaries preserve a long message through manual seek, pause and polling",()=>{
  const text="雨下大了。你先别动，等一等！🛎".repeat(8);
  const v=scene([talk(text)]);
  const pages=dialoguePages(text,20);
  assert.equal(pages.map(p=>p.text).join(""),text);
  assert(pages.every(p=>p.start<p.end&&Array.from(p.text).length<=20));
  const player=new CaptionPlayer({speakLine:()=>assert.fail(),setPlaybackBusy(){},cancelVoice(){},pauseVoice(){}},()=>{});
  player.accept(v,captionsFor(v),false);player.tick(1,.5,null,false);
  player.setPaused(true);player.seekDialogue(pages[3].start);
  player.accept(structuredClone(v),captionsFor(v),false);player.tick(10000,2,null,false);
  assert(Math.abs(player.readingProgress-pages[3].start)<1e-6);
  player.skip();assert(!player.pending);assert(!player.presented);
});

test("current chapters resolve to a stage without mutating archived scenes",()=>{
  const scenes={
    零点退房:["夜班前台","行李房","布草间","十七号柜","廊下公话","发车雨棚","末班车"],
    无光的灯塔:["卸货栈桥","旧报务室","空灯室"],
    闹鬼屋:["朝南客厅","北楼梯","夹层小院","防盗门"],
    锈海擂台:["验气台","双角拳台","看台底舱","岸吊驾驶室","浮筒坡道"],
    沉城第九站:["屋顶邮局","煤渣站","午市站","断桥站","玻璃站","倒挂站","学堂站","白杨站","城根站","天台晾场","第九站","日出街"]
  };
  for(const [world,rooms] of Object.entries(scenes)){
    const distinct=new Set(rooms.map(room=>backdrop(world,room).join("/")));
    assert.equal(distinct.size,rooms.length);
    assert(!distinct.has("other/3"));
  }
  assert.deepEqual(backdrop("零点退房","长明前台"),["checkout",0]);
  assert.deepEqual(backdrop("零点退房","夜班前台"),["rain-house",0]);
});

test("an apparent exchange across two floors never gets an automatic reply tag",()=>{
  const a=talk("你那里有声音吗？"),b=talk("我在看窗户。","R02");
  a.payload.addressed_to="R02";b.payload.addressed_to="R01";b.round_id=2;b.parent_event_id=a.event_id;
  const v=scene([event("WorldAdvanced",{broadcast:["一"],scene_id:"朝南客厅"},"R01"),
    event("WorldAdvanced",{broadcast:["二"],scene_id:"北楼梯"},"R02"),a,b],"闹鬼屋");
  assert.deepEqual(conversation(v).map(c=>c.relation),["朝南客厅","北楼梯"]);
  assert(!conversation(v)[1].question);
});

test("only the addressed, audible first wave can receive a same-round answer",()=>{
  const a=talk("大孟，邮车会自己走吗？"),b=talk("我试了一下。","R02");
  Object.assign(a.payload,{addressed_to:"R02",dialogue_opening:true});
  b.payload.addressed_to="R01";b.parent_event_id=a.event_id;
  const both=["R01","R02"].map(id=>event("WorldAdvanced",{scene_id:"屋顶邮局"},id));
  const v=scene([...both,a,b],"沉城第九站");
  assert.deepEqual(makeShots(v,0).filter(s=>s.speech).map(s=>s.listener),["R02","R01"]);
  assert.deepEqual(captionsFor(v).map(c=>c.addressedTo),["大孟","沈九"]);
  for(const channel of ["剧情","对话"]){
    const answer=makeFeed(v,channel,()=>null).at(-1);
    assert.equal(answer.relation,"回复 沈九");
    assert.equal(answer.question,a.payload.body);
  }
  assert.equal(conversation(throughCaption(v,3)).length,1);
  assert(!captionsFor(v).some(c=>c.voice));
  for(const patch of [{dialogue_opening:false},{dialogue_opening:"true"},{addressed_to:"R01"},
    {kind:"private"},{content_hidden:true},{body:"邮车走了。"}]){
    const events=[...both,{...a,payload:{...a.payload,...patch}},b];
    assert.equal(conversation(scene(events)).at(-1).question,undefined);
  }
  for(const answer of [{...b,parent_event_id:"other"},{...b,round_id:3},
    {...b,payload:{...b.payload,scene_id:"煤渣站"}},{...b,payload:{...b.payload,addressed_to:"R02"}}]){
    assert.equal(conversation(scene([...both,a,answer])).at(-1).question,undefined);
  }
  const floors=[event("WorldAdvanced",{scene_id:"朝南客厅"}),event("WorldAdvanced",{scene_id:"北楼梯"},"R02")];
  const split=scene([...floors,a,b],"闹鬼屋");
  split.characters[0].scene_id="朝南客厅";
  split.characters[1].scene_id="北楼梯";
  assert(!captionsFor(split).some(c=>c.addressedTo));
  assert(!makeShots(split,0).some(s=>s.listener));
  assert.deepEqual(conversation(split).map(c=>c.relation),["朝南客厅","北楼梯"]);
  assert.equal(conversation(split).at(-1).question,undefined);
});
