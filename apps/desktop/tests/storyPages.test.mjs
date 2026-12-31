import test from "node:test";
import assert from "node:assert/strict";
import {buildLedger} from "../src/components/storyPages.ts";
import {throughCaption} from "../src/components/live/conversation.ts";
import {captionsFor} from "../src/components/live/captions.ts";
let serial=0;
const event=(event_type,payload={},actor_id="R01",round_id=1,visibility="public",x={})=>({
  event_type,payload,actor_id,round_id,visibility,event_id:"e"+(++serial),...x,
});
const view=(events,world_id="零点退房")=>({events,world_id,characters:[
  {id:"R01",name:"沈九"},{id:"R02",name:"大孟"}]});
const opening=event("KeeperBeatPlayed",{beat_id:"宿_开门",chapter:"一 · 已经搬走的行李",scene_id:"夜班前台",
  npc_name:"于灯",npc_line:"哪来的箱子？",narration:"司机招手。茶盘在滴水。\n于灯：“哪来的箱子？”",field_note:"盘里多了一片茶叶。"},"keeper");
const question=event("CommunicationSent",{kind:"public",body:"石满，什么手势？"});
const answer=event("KeeperBeatPlayed",{story_turn:"answer",beat_id:"宿_问手势",scene_id:"夜班前台",npc_name:"石满",
  npc_line:"我不敢再喊。",narration:"纱门外有人。\n石满：“我不敢再喊。”"},"keeper",1,"public",{parent_event_id:question.event_id});
test("book reveals the shown part of a caption, without its later answer or field note",()=>{
  const v=view([opening,question,answer]);
  const l=buildLedger(throughCaption(v,0,{...captionsFor(v)[0],text:"司机招手。"}));
  assert.deepEqual(l.leaves.map(x=>x.text),["司机招手。"]);
  assert.deepEqual(l.chapters.map(c=>c.title),["一 · 已经搬走的行李"]);
  const tail=buildLedger(v).leaves.at(-1);
  assert.deepEqual([tail.speaker,tail.question,tail.relation],["石满",question.payload.body,"回复 沈九"]);
  assert.equal(tail.room,"夜班前台");
  assert.equal(buildLedger(v).highlights[0].text,"盘里多了一片茶叶。");
});
test("journal drops past cycles, private mail, silent roles, hidden intentions and rejected actions",()=>{
 const v=view([opening,question,event("CycleStarted"),answer,
   event("CommunicationSent",{kind:"private",body:"密报甲"},"R01",1,"private"),
   event("CommunicationSent",{kind:"private",content_hidden:true,body:"密报乙"}),
   event("CommunicationSent",{kind:"private_reply",body:"密报丙"}),
   event("ActionSubmitted",{intent:"心里话"}),event("ActionRejected",{action_id:"还没动手"}),
   event("KeeperBeatPlayed",{content_hidden:true,narration:"未播旁白",field_note:"未播场记"}),
   event("TalentTriggered",{kind:"fleeting_impression",text:"未说出口"},"R01",1,"main_god_only")]);
 const ledger=buildLedger(v);
 assert(!/密报|手势|心里话|还没动手|未说出口|未播|茶叶|箱子/.test(JSON.stringify(ledger)));
 assert.equal(ledger.leaves.at(-1).question,undefined);
});
test("chapters retain the right room when parallel narrators cut back and forth",()=>{
 const place=(p,id,r=1)=>event("WorldAdvanced",{scene_id:id,broadcast:["附近"]},p,r);
 const line=(id,text,r=1)=>event("CommunicationSent",{kind:"public",body:text},id,r);
 const scene=(room,chapter,r)=>event("KeeperBeatPlayed",{chapter,scene_id:room,narration:room+"灯亮了。"},"keeper",r);
 const s="朝南客厅",n="北楼梯",join="夹层小院";
 const v=view([place("R01",s),place("R02",n),scene(s,"一 · 两面",1),scene(n,"一 · 两面",1),
   line("R01","剪子不见了。"),line("R02","我听不见。"),place("R02",join,3),place("R01",join,3),
   scene(join,"二 · 碰面",3),line("R01","这回看清了。",3)],"闹鬼屋");
 const l=buildLedger(v);
 assert.deepEqual(l.chapters.map(c=>c.rooms),[[s,n],[join]]);
 assert.deepEqual(l.leaves.filter(x=>x.kind==="台词").map(x=>x.room),[s,n,join]);
 assert.equal(l.chapters[1].first,3);
});
test("only the last result of a reroll is attached to its committed action",()=>{
 const corr={correlation_id:"r6-action-R02"};
 const act=event("WorldAdvanced",{story_action:true,scene_id:"桥下",action_id:"抬门",action_name:"抬门"},"R02",6,"public",corr);
 const check=success=>event("CheckResolved",{success},"R02",6,"public",corr);
 const l=buildLedger(view([act,check(false),check(true)]));
 assert.deepEqual(l.leaves.map(x=>[x.speaker,x.text]),[["大孟","抬门"],["大孟","抬门，检定通过。"]]);
});
test("meter updates are location receipts and later outcomes cannot modify a frozen copy",()=>{
 const meter=event("WorldFactChanged",{scope:"discovered",fact_type:"meter",scene_id:"屋顶邮局",
   field_note:"同行灯油从三格变为四格。"},"R02",2);
 const late=event("KeeperBeatPlayed",{chapter:"尾声 · 晨光",epilogue:true,narration:"见到清早。"},"keeper",54);
 const v=view([meter,late],"沉城第九站");
 const first=buildLedger(throughCaption(v,1));
 assert.deepEqual(first.highlights.map(x=>[x.room,x.speaker]),[["屋顶邮局","大孟"]]);
 assert(!JSON.stringify(first).includes("晨光"));
 assert.deepEqual(buildLedger(v).chapters.map(c=>c.last),[2,54]);
});


test("a player may open an arena round before its first score or narration",()=>{
  const battle={...view([],"双城夺灯"),scene_id:"风桥",scene_name:"雨线下的浮桥",
    match_view:{mode:"teams",players:[],headline:"未播的结果"}};
  const events=[event("KeeperBeatPlayed",{arena:true,title:"检修梯",narration:"梯子晃了一下。"}),
    event("CommunicationSent",{kind:"public",body:"有人在敲铁。"},"R02",2),
    event("KeeperBeatPlayed",{arena:true,title:"私下打算",narration:"看不到。"},"system",2,"private"),
    event("KeeperBeatPlayed",{arena:true,title:"暗号",content_hidden:true,narration:"看不到。"},"system",2),
    event("KeeperBeatPlayed",{arena:true,title:"桥下灯影",narration:"一只手伸了出来。"},"system",2),
    event("KeeperBeatPlayed",{arena:true,title:"桥下灯影",narration:"有人把那只手拉了上来。"},"system",3)];
  const partial=buildLedger({...battle,events:events.slice(0,4)});
  assert.deepEqual(partial.chapters.map(c=>c.title),["检修梯","现场发言"]);
  assert.equal(partial.chapters[1].leaves[0].speaker,"大孟");
  const full=buildLedger({...battle,events});
  assert.deepEqual(full.chapters.map(c=>[c.title,c.first,c.last,c.leaves.length]),
    [["检修梯",1,1,1],["桥下灯影",2,2,2],["桥下灯影",3,3,1]]);
  assert.ok(full.leaves.every(l=>l.room==="雨线下的浮桥"));
});
test("manor journal uses public room names while other rooms keep their own identity",()=>{
  const v={...view([event("KeeperBeatPlayed",{scene_id:"听证厅",title:"十二份夜饭",narration:"饭还热着。"}),
    event("CommunicationSent",{scene_id:"听证厅",kind:"public",body:"工票在谁手里？"}),
    event("KeeperBeatPlayed",{scene_id:"井口",narration:"底下敲了几声。"})],"雾钟公馆"),
    scene_id:"听证厅",scene_name:"发薪厅",match_view:{mode:"deduction",players:[]}};
  const l=buildLedger(v);
  assert.deepEqual(l.chapters[0].rooms,["发薪厅","井口"]);
  assert.deepEqual(l.leaves.map(l=>l.room),["发薪厅","发薪厅","井口"]);
});

test("speech sight uses the speaker's earlier public receipts, never the rest of a split party",()=>{
  const room=(who,where,what,round=1)=>event("WorldAdvanced",{scene_id:where,broadcast:[what,what,null,{x:"档案"}]},who,round);
  const found=(who,where,note,round=1,overrides={},visibility="public")=>event("WorldFactChanged",{
    scene_id:where,field_note:note,scope:"discovered",story_clue:true,...overrides},who,round,visibility);
  const ask=(actor,round)=>event("CommunicationSent",{kind:"public",body:"有线索吗？"},actor,round);
  const v=view([room("R01","朝南客厅","门上有线"),room("R02","北楼梯","蛋糕还在"),
    ask("R01",1),found("R01","朝南客厅","回形针夹住线"),
    found("R02","北楼梯","线盒关着"),found("R01","北楼梯","不能挪用别的地点"),
    found("R01","朝南客厅","私下备注",1,{},"private"),
    found("R01","朝南客厅","隐藏备注",1,{content_hidden:true}),
    event("TalentTriggered",{text:"心里片语"},"R01"),event("CommunicationSent",{kind:"private",body:"私下暗号"},"R01"),
    room("R01","夹层小院","小窗开着",2),ask("R01",2),
    found("R01","夹层小院","尚未发现",2),ask("R02",2)],"闹鬼屋");
  const lines=buildLedger(v).leaves.filter(l=>l.kind==="台词");
  assert.equal(lines.length,3);
  assert.deepEqual(lines[0].sight,{room:"朝南客厅",facts:["门上有线"],discoveries:[]});
  assert.deepEqual(lines[1].sight,{room:"夹层小院",facts:["小窗开着"],
    discoveries:[{round:1,room:"朝南客厅",text:"回形针夹住线"}]});
  assert.equal(lines[2].sight,undefined);
});
test("a room change, new cycle or sealed contest never borrows the old point of view",()=>{
  const seen=event("WorldAdvanced",{scene_id:"夜班前台",broadcast:["姓名牌"]});
  const line=()=>event("CommunicationSent",{kind:"public",body:"看见了。"});
  const v=view([seen,event("WorldAdvanced",{scene_from:"夜班前台",scene_to:"行李房"}),line()]);
  assert.equal(buildLedger(v).leaves.at(-1).sight,undefined);
  assert.equal(buildLedger(view([seen,event("CycleStarted"),line()])).leaves.at(-1).sight,undefined);
  assert.equal(buildLedger({...view([seen,line()]),match_view:{mode:"deduction",players:[]}}).leaves.at(-1).sight,undefined);
});
