import test from "node:test";
import assert from "node:assert/strict";
import { conversation, makeFeed, handovers, throughCaption } from "../src/components/live/conversation.ts";
import { captionsFor } from "../src/components/live/captions.ts";
import { hotelNotes } from "../src/components/live/hotelNotes.ts";
let serial=0;
const event=(event_type,payload={},actor_id="R01",round_id=1,visibility="public")=>({
  event_type,payload,actor_id,round_id,visibility,event_id:"e"+(++serial),
});
const view=events=>({world_id:"零点退房",events,characters:[{id:"R01",name:"沈九"},{id:"R02",name:"大孟"}]});
const ask=event("CommunicationSent",{kind:"public",addressed_to:"R02",body:"大孟，小鸭去哪里了？"});
const reply={...event("CommunicationSent",{kind:"public",addressed_to:"R01",body:"沈九，鸭子回来了。"},"R02",2),parent_event_id:ask.event_id};
const npc=event("KeeperBeatPlayed",{beat_id:"旅_围巾",npc_name:"于灯",npc_line:"看白联。",narration:"镜子上搭着围巾。\n于灯：“看白联。”"},"keeper");
test("the same event reveals narration and only later an NPC statement",()=>{
 const v=view([npc,ask,reply]);
 const before=throughCaption(v,0,captionsFor(v)[0]);
 assert.deepEqual(conversation(before).map(c=>c.text),["镜子上搭着围巾。"]);
 assert.deepEqual(hotelNotes(before),[]);
 assert.deepEqual(hotelNotes(throughCaption(v,1)).map(x=>x.text),["看白联。"]);
 assert.equal(v.events[0].payload.npc_name,"于灯");
});
test("dialogue links only a public question actually present in the same cycle",()=>{
 const v=view([npc,ask,reply]);
 const words=makeFeed(v,"对话",()=>null);
 assert.deepEqual(words.map(c=>c.speaker),["于灯","沈九","大孟"]);
 assert.equal(words[2].question,ask.payload.body);
 assert.equal(words[2].relation,"回复 沈九");
 for(const events of [[ask,event("CycleStarted"),reply],[{...ask,visibility:"private"},reply],
  [{...ask,payload:{...ask.payload,content_hidden:true}},reply],[ask,{...reply,round_id:1}]]){
  assert.equal(conversation(view(events)).at(-1).question,undefined);
 }
});
test("private words, thoughts and checks do not become lines in the story",()=>{
 const v=view([event("ActionSubmitted",{intent:"心事"}),event("CheckResolved",{success:true}),
   event("CommunicationSent",{kind:"private",content_hidden:true,body:"暗号"}),event("CommunicationSent",{kind:"private_reply",body:"密信"},"R02",1,"private"),
   event("TalentTriggered",{kind:"fleeting_impression",text:"未发言"},"R02",1,"private"),
   event("AIRequestCancelled",{reason:"provider_backoff",fallback:"script"},"R01",1),ask]);
 const story=makeFeed(v,"剧情",()=>null);
 assert.equal(story.length,2);
 assert(!/心事|暗号|密信|未发言/.test(JSON.stringify(story)));
 assert.deepEqual(makeFeed(v,"对话",()=>null).map(c=>c.text),[ask.payload.body]);
 assert.deepEqual(handovers(v,1),["沈九"]);
});
test("evidence resets at a new cycle and keeps only the observed branch",()=>{
 const old=event("KeeperBeatPlayed",{beat_id:"旅_回店",narration:"白联盖了代班章，叼着工牌。"});
 const observed=event("KeeperBeatPlayed",{beat_id:"旅_上街",narration:"黄联放行，拿到钥匙。"});
 assert.deepEqual(hotelNotes(view([old,event("CycleStarted"),observed])).map(n=>n.speaker),["黄联试验"]);
 assert.deepEqual(hotelNotes(view([{...old,visibility:"private"},{...observed,payload:{beat_id:"旅_上街",narration:"没有看清"}}])),[]);
 assert.deepEqual(hotelNotes({...view([old,observed]),world_id:"无光的灯塔"}),[]);
});
