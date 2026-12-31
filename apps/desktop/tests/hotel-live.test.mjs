import test from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {screenCaptions, captionsFor, CaptionPlayer} from "../src/components/live/captions.ts";
import {hotelAt, hotelSpeaker} from "../src/components/live/hotel.ts";
import {throughCaption, conversation} from "../src/components/live/conversation.ts";
import {Director} from "../src/components/live/director.ts";
import {makeShots, subtitleEnd} from "../src/components/live/sequence.ts";

const hotel=JSON.parse(readFileSync(new URL("../../../data/keeper.json",import.meta.url),"utf8").replace(/^\uFEFF/,"")).worlds.零点退房;
let serial=0;
function event(event_type,payload,actor_id="R01",visibility="public") {
  return {event_type,payload,actor_id,visibility,event_id:"e"+(++serial),round_id:1};
}
function keeper(beat_id,scene_id) {
  const {fallback_narration,title,npc}=hotel.beats.find(b=>b.beat_id===beat_id);
  return event("KeeperBeatPlayed",{beat_id,title,scene_id,source:"script_fallback",
    narration:fallback_narration+(npc?"\n"+npc.name+"：“"+npc.line+"”":""),
    npc_name:npc?.name,npc_line:npc?.line},"keeper");
}
function view(events,scene_id="长明前台"){
  return {events,scene_id,world_id:"零点退房",round:1,save_seq:events.length,growth:{world_ended:false},
    characters:[{id:"R01",name:"沈九",alive:true,scene_id}]};
}

test("checkout captions grow in place without exposing the next sentence or the NPC",()=>{
  const beat=keeper("旅_围巾","长明前台"), v=view([beat]);
  const first=captionsFor(v)[0], cards=screenCaptions(v);
  assert(cards.length>2);
  assert.equal(cards.at(-1).text,beat.payload.npc_line);
  assert.equal(cards.at(-1).speaker,"于灯");
  assert.equal(cards.at(-1).voice,undefined);
  let shown="";
  for(const c of cards.slice(0,-1)){
    assert(c.beforeReply);shown+=c.text;
    assert.equal(c.voice,"旁白");
    const shownNow=conversation(throughCaption(v,0,c.transcript??c));
    assert.equal(shownNow.length,1);
    assert.equal(shownNow[0].text,shown);
    assert(!shown.includes(beat.payload.npc_line));
  }
  assert.equal(shown,first.text);
  const improvised=event("KeeperBeatPlayed",{...beat.payload,source:"keeper",narration:"客人回答：“绝不能说出口。”"+beat.payload.narration},"keeper");
  assert(!screenCaptions(view([improvised])).some(c=>c.voice));
  for(const id of ["旅_早一分钟","旅_残字","旅_旧字"]){
    const cards=screenCaptions(view([keeper(id,"长明前台")]));
    assert(cards.filter(c=>c.kind==="旁白").every(c=>c.voice==="旁白"),id);
    assert(cards.filter(c=>c.kind==="台词").every(c=>!c.voice),id);
  }
});

test("each actual hotel NPC has a location only on their own screen and stays silent",()=>{
  const locations={
    长明前台:["旅_围巾","旅_旧字","旅_残字"],送洗口:["旅_铁皮鸭","旅_值夜人"],
    值夜柜:["旅_母子","旅_卡索","旅_钥匙"],
    旋转门:["旅_铃舌","旅_交班","旅_客人放行","旅_终长途电话","旅_终早点两份","旅_尾声","旅_终一夜"],
  };
  for(const [room,beats] of Object.entries(locations))for(const id of beats){
    const e=keeper(id,room), v=view([e],room), lines=screenCaptions(v);
    const spoken=e.payload.npc_line??"早。您睡得不太好吧？";
    const replies=lines.filter(l=>l.kind==="台词");
    assert.equal(replies.length,1,id);
    const reply=replies[0];
    assert.equal(reply.text,spoken);assert(!reply.voice);
    assert(!lines.some(c=>c.voice&&(c.reading??c.text).includes(spoken)));
    const frame={...hotelAt(v,1),age:1000,speaker:reply.speaker};
    const xy=hotelSpeaker(room,frame);
    assert(xy && xy.x>0 && xy.x<352 && xy.y>0 && xy.y<132,id);
    assert.equal(hotelSpeaker(room==="长明前台"?"送洗口":"长明前台",frame),undefined);
    assert.equal(hotelSpeaker(room,{...frame,speaker:"旁白"}),undefined);
    if(id==="旅_客人放行")assert.equal(reply.speaker,"孟冬");
    if(id==="旅_终一夜"){
      assert.equal(reply.speaker,"代班的你");
      assert.deepEqual(lines.map(c=>c.kind),["旁白","台词","旁白"]);
      assert.equal(lines.filter(c=>c.voice).length,2);
    }
  }
});

test("the key and stamps cannot cross the public cursor, a hidden fact or a new cycle",()=>{
  const v=view([keeper("旅_分线","送洗口"),event("WorldFactChanged",{scope:"discovered",clue_id:"白联回店"},"R01","private"),
    event("WorldFactChanged",{scope:"hidden",clue_id:"旧工牌"}),event("WorldFactChanged",{scope:"discovered",clue_id:"黄联出门"}),
    event("WorldFactChanged",{scope:"discovered",clue_id:"总钥匙在手"})],"送洗口");
  assert.deepEqual([...hotelAt(v,3).facts],[]);
  assert.deepEqual([...hotelAt(v,4).facts],["黄联出门"]);
  assert.deepEqual([...hotelAt(v,5).facts],["黄联出门","总钥匙在手"]);
  assert.equal(hotelAt({...v,world_id:"闹鬼屋"},4),undefined);
  v.events.push(event("CycleStarted",{}));
  assert.deepEqual([...hotelAt(v,6).facts],[]);
});

test("the squad waits for the NPC to finish before approaching the exit",()=>{
  const v=view([keeper("旅_残字","长明前台"),
    event("ActionSubmitted",{action_id:"走到送洗口"}),event("WorldAdvanced",{scene_from:"长明前台",scene_to:"送洗口"})],"送洗口");
  const d=new Director(v);
  const c=new CaptionPlayer({speakLine:async()=>{},pauseVoice(){},cancelVoice(){},setPlaybackBusy(){}},()=>{});
  c.setAudible(false);c.accept(v,screenCaptions(v),true);
  let spoke=false,walked=false;
  for(let now=10;now<60000;now+=50){
    const waiting=c.tick(now,1,subtitleEnd(v,d.shot,d.progress>=.47),d.busy);
    d.tick(now,false,1,waiting,d.beforeAction(c.active?.key));
    if(c.active){assert.equal(d.progress,0);if(c.active.speaker==="孟冬")spoke=true;}
    else if(d.progress>0){assert(spoke);walked=true;}
  }
  assert(walked);assert.equal(d.busy,false);assert.equal(c.pending,false);assert.equal(d.shot.room.id,"送洗口");
});

test("a hotel receipt never masquerades as a new clue, and real stamps form one card",()=>{
  const facts=["鸭子上弦","鸭子出发","白联回店","验过退联","旧工牌","白联代班是实情"];
  const v=view([event("ActionSubmitted",{action_id:"解下旧工牌"}),
    ...facts.map(clue_id=>event("WorldFactChanged",{scope:"discovered",clue_id}))],"送洗口");
  const shots=makeShots(v,0), clues=screenCaptions(v);
  assert.equal(shots.length,1);assert.equal(shots[0].pose,"loot");
  assert.doesNotMatch(shots[0].result,/发现/);
  assert.equal(clues.length,1);assert.equal(clues[0].voice,"线索");assert.match(clues[0].text,/白联.*代班/);
});
