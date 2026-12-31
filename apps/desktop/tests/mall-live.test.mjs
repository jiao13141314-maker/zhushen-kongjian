import test from "node:test";
import assert from "node:assert/strict";
import { backdrop } from "../src/components/live/backdrops.ts";
import { scene07, mall, lineup07 } from "../src/components/live/scene07.ts";
import { captionsFor, screenCaptions, CaptionPlayer } from "../src/components/live/captions.ts";
import { conversation, throughCaption, handovers, makeFeed } from "../src/components/live/conversation.ts";
import { dialoguePages, guestAt } from "../src/components/live/speakers.ts";
import { currentRoom, liveView, makeShots, roomAtLine } from "../src/components/live/sequence.ts";
import { Director } from "../src/components/live/director.ts";

const rooms=["保安岗","中庭","监控室","员工通道","卸货口"];
const event=(id,type,payload,actor_id="keeper",parent_event_id=null,round_id=1)=>({
  event_id:id, event_type:type, payload, actor_id, parent_event_id, round_id, visibility:"public"
});
const beat=(id,room,name,extra={})=>event(id,"KeeperBeatPlayed",{
  scene_id:room,beat_id:id,npc_name:name,npc_line:name?"我听到了。":undefined,narration:"灯晃了一下。",...extra
});
function view(events=[],room=rooms[0],n=3,round=1){
  const characters=["沈九","大孟","阿岚","梁成","江叶","苏宁"].slice(0,n).map((name,i)=>({
    id:"r"+i,name,alive:true,scene_id:room
  }));
  return {world_id:mall,scene_id:room,characters,events,round,save_seq:events.length,growth:{world_ended:false}};
}
function frame(v,id=v.events.at(-1)?.event_id){
  const end=v.events.findIndex(e=>e.event_id===id)+1;
  const cue=captionsFor(v).filter(c=>c.end===end).at(-1);
  return scene07(v,currentRoom(v),end,cue);
}
const listed=m=>m.cast.map(c=>c.name);

test("a voice copying the captain does not remove him or move his actual reply to the radio",()=>{
  const dock=rooms[4];
  const v=view([beat("E10",dock,"韩队长",{
    narration:"对讲机里传来韩队长的声音。“两个都报。”真正的韩队长就站在旁边。他把交班簿递给队员。",
    npc_line:"刚才说话的可不是我。"
  })],dock,2);
  const last=captionsFor(v).at(-1);
  assert.equal(guestAt(v,dock,1,last).source,"npc");
  assert(listed(frame(v)).includes("韩队长"));
  assert.equal(frame(v).talking,"韩队长");
  assert.equal(frame(v).night.source,undefined);
  assert(listed(scene07(v,currentRoom(v),1)).includes("韩队长"));
});

test("a quiet action turn does not signal Sol fallback, even next to a genuine timeout",()=>{
  const skipped=event("quiet","AIRequestCancelled",{stage:"action",reason:"no_interaction",fallback:"script"},"r0");
  const offline=event("offline","AIRequestTimedOut",{stage:"action",error:"timeout",fallback:"script"},"r1");
  const v=view([skipped]);
  assert.deepEqual(handovers(v,1),[]);
  assert.deepEqual(makeFeed(v,"判定",()=>null),[]);
  v.events.push(offline);
  assert.deepEqual(handovers(v,1),["大孟"]);
  assert.deepEqual(makeFeed(v,"判定",()=>null).map(r=>r.key),["offline"]);
});

test("all five public rooms have different art and an unknown mall scene stays inside this world",()=>{
  const looks=rooms.map(id=>backdrop(mall,id));
  assert.equal(new Set(looks.map(v=>v.join("/"))).size,5);
  for(const [atlas] of [...looks,backdrop(mall,"")])assert.match(atlas,/^s07-(mall|annex)$/);
  for(const room of rooms)for(const n of [2,3,6]){
    const v=view([],room,n), team=currentRoom(v);
    const x=team.people.map((_,i)=>lineup07(team,i)).concat(frame(v).cast.map(c=>c.x)).sort((a,b)=>a-b);
    assert(x.every((p,i)=>p>=22 && p<=330 && (!i || p-x[i-1]>=30)));
  }
});
test("the public cursor alone switches the ad and the guard, including on a rewind",()=>{
  const v=view([
    beat("A01",rooms[0],"方师傅"),beat("B07",rooms[1],"韩队长"),beat("B10a",rooms[1]),
    beat("B11b",rooms[1]),beat("B12b",rooms[1]),beat("B13",rooms[1],"韩队长"),
    beat("C01",rooms[2],"方师傅"),beat("D01",rooms[3],"韩队长"),beat("E01",rooms[4],"韩队长")
  ]);
  const first=frame(v,"A01");
  assert.deepEqual(listed(first),["韩队长","小康"]);
  assert.equal(first.night.source,"phone");
  v.scene_id=rooms[1];v.characters.forEach(c=>c.scene_id=rooms[1]);
  const before=frame(v,"B07");
  assert.deepEqual(listed(before),["小康"]);
  assert.equal(before.night.source,"phone");
  assert.equal(before.night.adOff,false);
  assert.equal(frame(v,"B10a").night.adOff,true);
  assert.equal(frame(v,"B11b").night.guard,"down");
  assert.equal(frame(v,"B12b").night.guard,"dead");
  assert(listed(frame(v,"B13")).includes("韩队长"));
  assert.deepEqual(frame(v,"B07"),before);
  for(const room of rooms.slice(2)){
    const next=view(v.events,room);
    const id=next.events.find(e=>e.payload.scene_id===room).event_id;
    assert.deepEqual(listed(frame(next,id)),["韩队长"]);
    if(room===rooms[2])assert.equal(frame(next,id).night.source,"recording");
    const survived=view([beat("B11a",rooms[1]),{...beat("B12b",rooms[1]),visibility:"private"},
      beat("hidden",room,"小满",{content_hidden:true,stage_present:["小满"]}),beat(id,room,"韩队长")],room);
    assert.deepEqual(listed(frame(survived,id)),["韩队长","小康"]);
  }
});
test("an explicit roster, exits and remote source override incidental mentions",()=>{
  const room=rooms[3];
  const v=view([beat("D01",room,"赵霞",{stage_present:["小满","赵霞","小康","韩队长"]}),
    beat("D02",room,"方师傅",{stage_exit:["小康"],stage_voice:"phone"}),
    beat("D03",room,"小满",{stage_present:["小满","赵霞","小康","方师傅","韩队长"]})],room,6);
  const a=frame(v,"D01"),b=frame(v,"D02"),c=frame(v,"D03");
  const cleaners=a.cast.filter(n=>n.costume==="cleaner");
  assert.equal(cleaners.length,2);
  assert.notEqual(cleaners[0].style,cleaners[1].style);
  assert.equal(b.night.source,"phone");
  assert(!listed(b).includes("方师傅")&&!listed(b).includes("小康"));
  assert.equal(listed(c).length,4);
  assert(listed(c).includes(c.talking));
  const xs=c.cast.map(n=>n.x);
  assert.equal(new Set(xs).size,4);
});

test("only the woman introduced at the lift travels to the dock, through blackout, departure and replay",()=>{
  for(const alive of [true,false])for(const route of ["a","b"]){
    const name=route==="a"?"小满":"赵霞",other=route==="b"?"小满":"赵霞";
    const events=[
      ...(alive?[beat("B11a",rooms[1],"小康")]:[beat("B11b",rooms[1]),beat("B12b",rooms[1])]),
      beat("C12a",rooms[2],null,{narration:"画面上有赵霞和小满。"}),
      beat("D11",rooms[3],"韩队长"),
      beat("D12"+route,rooms[3],name,{narration:name+"走了出来。"}),
      beat("D14"+route,rooms[3],name),beat("E01",rooms[4],"韩队长"),
      beat("E02a",rooms[4],"韩队长"),beat("E13",rooms[4],"韩队长"),beat("E14",rooms[4]),
      event("street","WorldAdvanced",{story_action:true,scene_id:rooms[4],action_id:"在街对面交班",action_name:"交班"},"r0"),
      beat(alive?"N2":"N3",undefined,alive?"小康":"韩队长",{epilogue:true})
    ];
    const passage=view(events,rooms[3],6),dock=view(events,rooms[4],6);
    const expected=alive?["韩队长","小康"]:["韩队长"];
    assert.deepEqual(listed(frame(passage,"D11")),expected);
    const v=events.findIndex(e=>e.event_id==="D12"+route)+1;
    const heading=captionsFor(passage).find(c=>c.end===v);
    assert.deepEqual(listed(scene07(passage,currentRoom(passage),v,heading)),[...expected,name]);
    const speaker=frame(passage,"D14"+route);
    assert.equal(speaker.talking,name);
    assert(!listed(speaker).includes(other));
    assert.deepEqual(listed(frame(dock,"E01")),[...expected,name]);
    assert.equal(frame(dock,"E01").night.outage,true);
    assert.equal(frame(dock,"E02a").night.outage,false);
    assert.equal(frame(dock,"E02a").night.shutter,"closed");
    assert.equal(frame(dock,"E13").night.shutter,"opening");
    assert.deepEqual(listed(frame(dock,"E14")),[]);
    assert.equal(frame(dock,"street").night.street,true);
    assert.deepEqual(listed(frame(dock)),[alive?"小康":"韩队长"]);
    assert.deepEqual(listed(scene07(dock,currentRoom(dock),events.length)),[]);
    assert.deepEqual(listed(frame(dock,"E01")),[...expected,name]);
  }
});

test("the lift answers through the door and the public roster cannot expose the next identity",()=>{
  const room=rooms[3];
  for(const [id,gesture] of [["Tpm01","hand"],["Tpd02","knock"]]){
    const hidden=beat(id,room,"门里的女人",{narration:gesture==="hand"?"她伸出左手。":"门响了。",npc_to:"沈九"});
    const later=beat("D12b",room,"赵霞");
    const v=view([hidden,later],room,6);
    const f=frame(v,id);
    assert.equal(f.night.source,"lift");
    assert.equal(f.night.lift,gesture);
    assert.equal(f.talking,"门里的女人");
    assert.deepEqual(listed(f),["韩队长","小康"]);
    assert.equal(frame(v).night.lift,"open");
    assert.deepEqual(listed(frame(v)),["韩队长","小康","赵霞"]);
    assert.deepEqual(frame(v,id),f);
  }
});

test("only a matching public question can accompany a keeper reply, never an unseen identity",()=>{
  const line=event("q","CommunicationSent",{kind:"public",body:"小康，钥匙在哪儿？",npc_to:"小康",scene_id:rooms[0]},"r0");
  const answer={...beat("a",rooms[0],"小康",{story_turn:"answer",npc_to:"沈九",
    narration:"他摸了摸口袋。\n小康：“在我这儿。”",npc_line:"在我这儿。"}),parent_event_id:"q"};
  const v=view([line,answer]);
  const cues=captionsFor(v);
  assert.deepEqual(cues.map(c=>c.kind),["台词","旁白","台词"]);
  assert.deepEqual(cues.map(c=>c.voice),[undefined,"旁白",undefined]);
  assert.deepEqual(cues[2].reply,{speaker:"沈九",text:line.payload.body,separated:true});
  assert.equal(cues[2].addressedTo,"沈九");
  assert.equal(conversation(v).at(-1).question,cues[0].text);
  const partial=throughCaption(v,1,cues[1]);
  assert.equal(partial.events[1].payload.npc_to,undefined);
  assert(!JSON.stringify(partial).includes(answer.payload.npc_line));
  for(const patch of [{kind:"private"},{content_hidden:true},{body:""},{npc_to:"韩队长"},{scene_id:rooms[1]}]){
    const changed={...line,payload:{...line.payload,...patch}};
    const visible=liveView(view([changed,answer]));
    assert.equal(captionsFor(visible).at(-1).reply,undefined);
    if(patch.kind || patch.content_hidden)assert(!JSON.stringify(visible).includes(line.payload.body));
  }
  const orphan={...answer,parent_event_id:null};
  assert.equal(captionsFor(view([orphan])).at(-1).addressedTo,"沈九");
  assert.equal(captionsFor(view([{...orphan,payload:{...orphan.payload,npc_to:"大家"}}])).at(-1).addressedTo,undefined);
});

test("approved actions use the display verb, six guards crossing a door share one shot",()=>{
  const action=event("act","WorldAdvanced",{story_action:true,scene_id:rooms[0],action_id:"A_032",action_name:"查看手机"},"r0");
  const moves=Array.from({length:6},(_,i)=>[
    event("walk"+i,"WorldAdvanced",{story_action:true,walking:true,action_name:"走进中庭",action_id:"A_040",scene_id:rooms[0]},"r"+i),
    event("at"+i,"WorldAdvanced",{scene_from:rooms[0],scene_to:rooms[1]},"r"+i)
  ]).flat();
  const v=view([event("idea","ActionSubmitted",{action_id:"X",intent:"SECRET"},"r0"),action,...moves],rooms[1],6);
  const submitted=view(v.events.slice(0,1));
  assert.deepEqual(makeShots(submitted,0),[]);
  assert.deepEqual(screenCaptions(submitted),[]);
  const shots=makeShots(v,0);
  assert.deepEqual(shots.map(s=>s.pose),["use","walk"]);
  assert.equal(shots[1].actors.length,6);
  assert.equal(roomAtLine(v,2,rooms[0]).people.length,6);
  const lines=screenCaptions(v);
  assert.equal(lines.length,2);
  assert(lines.every(c=>c.kind==="行动"&&!c.voice));
  assert.equal(lines[1].speaker.split("、").length,6);
  assert(!JSON.stringify(lines).includes("SECRET"));
  for(const [title,pose] of [["仰头辨认","look"],["回头看","turn"],["查看值班证","use"]]){
    const e={...action,payload:{...action.payload,action_name:title}};
    assert.equal(makeShots(view([e]),0)[0].pose,pose);
  }
});
test("replaying an NPC-only round cannot borrow a character shot from the previous one",()=>{
  const a=event("one","CommunicationSent",{kind:"public",body:"小康，你的手机呢？"},"r0");
  const b={...beat("A02",rooms[0],"小康"),round_id:2};
  const v=view([a,b],rooms[0],3,2);
  const player=new CaptionPlayer({setPlaybackBusy(){},cancelVoice(){},pauseVoice(){}},()=>{});
  const director=new Director(v);
  player.setAudible(false);
  player.accept(v,screenCaptions(v),false);
  director.replay(player.latestRound);
  player.rewind(player.latestRound);
  player.tick(100,1,null,director.busy);
  assert.equal(player.active.key,"A02");
  assert(player.replaying);
  assert.equal(director.shot.pose,"watch");
  assert.equal(director.shot.round,2);
});
test("dialogue stays intact; pause and polling during replay retain all new arrivals",()=>{
  const text="值班室的门关了，能帮我叫一下队长吗？我敲了好一会儿，里头一直没人应声。".repeat(3);
  const parts=dialoguePages(text,22);
  assert.equal(parts.map(p=>p.text).join(""),text);
  assert(parts.every(p=>p.text.length<=22&&!/^[，。？！]/u.test(p.text)));
  assert.equal(parts[0].start,0);assert.equal(parts.at(-1).end,1);
  const line=event("one","CommunicationSent",{kind:"public",body:text},"r0");
  const next=event("two","CommunicationSent",{kind:"public",body:"好，我去看看。"},"r1",null,2);
  const v=view([line]), later=view([line,next],rooms[0],3,2);
  const seen=[],busy=[];
  const player=new CaptionPlayer({setPlaybackBusy:v=>busy.push(v),pauseVoice(){},cancelVoice(){}},c=>{if(c)seen.push(c.key)});
  const d=new Director(v);
  player.accept(v,screenCaptions(v),d.busy);player.skip();d.follow();
  d.replay();player.rewind(1);
  player.tick(100,1,null,true);player.seekDialogue(parts[1].start);
  player.setPaused(true);
  d.accept(later);player.accept(later,screenCaptions(later),true);
  player.tick(5000,1,null,true);
  assert.equal(player.active.key,"one");
  assert(Math.abs(player.readingProgress-parts[1].start)<.00001);
  assert(player.replaying && d.replaying);
  player.setPaused(false);
  for(let t=5100;t<60000 && (d.busy||player.pending);t+=100){
    const reading=player.tick(t,1,null,d.busy);
    d.tick(t,false,1,reading&&player.active?.key===d.shot.key);
  }
  player.tick(61000,1,null,d.busy);
  assert.deepEqual(seen,["one","two"]);
  assert.equal(d.busy||player.pending||busy.at(-1),false);
});
test("dubbing waits for completion, never reads dialogue, and deduplicates the same field note",async()=>{
  const clue={scope:"discovered",field_note:"门闩上挂着一把小锁。",clue_id:"clue",scene_id:rooms[0]};
  const v=view([beat("A01",rooms[0],"小康"),event("p","CommunicationSent",{kind:"public",body:"我知道了。"},"r1"),
    event("c","WorldFactChanged",clue),event("cc","WorldFactChanged",clue),
    event("h","WorldFactChanged",{...clue,clue_id:"h",content_hidden:true})]);
  const heard=[],seen=[];
  let finish;
  const player=new CaptionPlayer({setPlaybackBusy(){},pauseVoice(){},cancelVoice(){},speakLine:line=>{
    heard.push(line);return new Promise(resolve=>{finish=resolve});
  }},c=>{if(c)seen.push(c.key)});
  player.accept(v,screenCaptions(v),false);
  for(let i=100;i<20000;i+=100)player.tick(i,2,null,false);
  assert.deepEqual(seen,["A01"]);
  finish();await Promise.resolve();
  for(let i=20000;i<45000;i+=100)player.tick(i,2,null,false);
  assert.deepEqual(seen,["A01","A01-npc","p","c"]);
  assert.deepEqual(heard.map(l=>l.speaker),["旁白","线索"]);
  assert.equal(heard.at(-1).text,clue.field_note);
  assert(player.pending);
  finish();await Promise.resolve();
  for(let i=45000;i<46000;i+=100)player.tick(i,2,null,false);
  assert(!player.pending);
});
