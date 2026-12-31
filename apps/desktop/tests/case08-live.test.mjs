import test from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {backdrop,backdropY} from "../src/components/live/backdrops.ts";
import {screenCaptions} from "../src/components/live/captions.ts";
import {scene07,identity07,lineup07} from "../src/components/live/scene07.ts";
import {ferry,theatre,revealedAt} from "../src/components/live/caseCast.ts";
import {roomAtLine} from "../src/components/live/sequence.ts";
import {roomsForFrame} from "../src/components/live/roomFeed.ts";

const mall="偷天换日", south="南岸码头", north="北岸码头", pier="江心趸船", old="下游老渡口";
const script=(event_id,scene_id,more={})=>({event_id,actor_id:"keeper",visibility:"public",event_type:"KeeperBeatPlayed",
  payload:{scene_id,beat_id:event_id,...more},round_id:1});
function view(world_id,locations,events=[]){
  return {world_id,scene_id:locations[0],round:1,events,characters:locations.map((scene_id,i)=>({
    scene_id,id:"p"+i,name:"队员"+i,alive:true
  }))};
}
function frame(v,room,cue,end=cue?.end??v.events.length){
  return scene07(v,roomAtLine(v,end,room),end,cue);
}
const cast=f=>f.cast.map(c=>c.name).sort();

test("nine local pixel backdrops keep the native canvas dimensions and have distinct addresses",()=>{
  const worlds=[[theatre,"theatre",["台口","道具间","放映间","舞台"]],[ferry,"ferry",[south,north,pier,old]],
    [mall,"repair",["修鞋摊背后"]]];
  const refs=new Set();
  for(const [id,atlas,rooms] of worlds){
    const name="s08-"+atlas;
    const src=readFileSync(new URL("../src/components/live/"+name+".webp",import.meta.url));
    assert.equal(src.toString("ascii",12,16),"VP8L");
    const dims=src.readUInt32LE(21);
    assert.equal((dims&16383)+1,352);
    assert.equal(((dims>>>14)&16383)+1,132*rooms.length);
    rooms.forEach((room,i)=>{
      const address=backdrop(id,room);
      assert.deepEqual(address,[name,i]);refs.add(address.join("/"));
      assert.equal(backdropY(...address),i*100/3+"%");
    });
  }
  assert.equal(refs.size,9);
  assert.deepEqual(backdrop(mall,"中庭"),["s07-mall",0]);
  assert.notEqual(backdrop(theatre,"")[0],"other");assert.notEqual(backdrop(ferry,"")[0],"other");
});

test("revealed beats are scoped to the room, public cycle and completed part of this shot",()=>{
  for(const [world,room] of [[mall,"中庭"],[ferry,south],[theatre,"舞台"]]){
    const earlier=script("earlier",room);
    const beat=script("answer",room,{npc_name:"剧中人",npc_line:"请进。",narration:"门响了。"});
    const events=[earlier,{...earlier,event_id:"reset",event_type:"WorldStarted"},
      script("welcome",room),script("far","另一边"),script("hidden",room,{content_hidden:true}),
      {...script("private",room),visibility:"private"},script("void",undefined),beat,script("future",room)];
    const v=view(world,[room],events),[before,now]=screenCaptions(v).filter(c=>c.end===8);
    assert.deepEqual(frame(v,room,before).revealed,["welcome"]);
    assert.deepEqual(frame(v,room,now).revealed,["welcome","answer"]);
    assert.deepEqual(frame(v,room).revealed,["welcome","answer","future"]);
    assert.deepEqual(frame(v,room,before).revealed,["welcome"]);
  }
  assert.equal(revealedAt(view("旧档",["门"]), "门",0),undefined);
});

test("the assistant first speaks from the cabinet. Photographs, a misleading list and a future exit do not uncover her",()=>{
  const intro=script("one","台口",{narration:"寻人启事上的姑娘叫唐梨。",npc_name:"唐梨",npc_line:"能听见我吗？",
    stage_present:["杜衡","唐梨"],stage_voice:"cabinet"});
  const end=script("exit","舞台",{narration:"唐梨从柜子里走出来。",npc_name:"唐梨",npc_line:"谢谢。"});
  const v=view(theatre,["台口"],[intro,end]);
  const lines=screenCaptions(v);
  const a=frame(v,"台口",lines[1]);
  assert.deepEqual(cast(a),["杜衡"]);assert.equal(a.voice.source,"cabinet");
  assert.equal(a.talking,"唐梨");
  assert(!frame(v,"台口",lines[0]).voice);
  const b=frame(v,"舞台",lines.at(-1));
  assert.deepEqual(cast(b),["唐梨"]);assert(!b.voice);
  assert.deepEqual(frame(v,"台口",lines[1]),a);
});

test("a clip or a quotation on stage cannot release the assistant from the cabinet",()=>{
  const v=view(theatre,["舞台"],[
    script("film","舞台",{narration:"录像里唐梨从柜子里走出来。"}),
    script("memory","舞台",{narration:"他指着幕布说：“唐梨从柜子里走出来了。”"}),
    script("hidden","舞台",{narration:"唐梨从柜子里走出来。",content_hidden:true}),
    script("call","舞台",{npc_name:"唐梨",npc_line:"听得到吗？"})
  ]);
  for(const cue of screenCaptions(v))assert(!cast(frame(v,"舞台",cue)).includes("唐梨"));
  assert.equal(frame(v,"舞台",screenCaptions(v).at(-1)).voice?.source,"cabinet");
});

const theatreFile=new URL("../../../data/season08/keeper/"+theatre+".json",import.meta.url);
const theatreBook=JSON.parse(readFileSync(theatreFile,"utf8"));
function theatreEvent(id){
  const item=theatreBook.beats.find(b=>b.beat_id===id);
  const {stage_present,stage_voice,npc,fallback_narration:narration}=item;
  return script(id,item.trigger.find(t=>t.startsWith("at_scene:")).slice(9),{
    source:"script_fallback",stage_present,stage_voice,narration,npc_name:npc?.name,npc_line:npc?.line
  });
}

test("during all five parallel scenes a film never populates the projection room",()=>{
  const workshop="道具间",booth="放映间",stage="舞台";
  const scenes=["W1","F1","W2","F2","W3","F3","W4a","F4a","W5","F5"].map(theatreEvent);
  const walk=(id,scene_from)=>({event_id:"go"+id,actor_id:id,event_type:"WorldAdvanced",visibility:"public",
    round_id:11,payload:{scene_from,scene_to:stage}});
  const v=view(theatre,[stage,stage],[...scenes,walk("p1",booth),walk("p0",workshop),theatreEvent("C1")]);
  const lines=screenCaptions(v);
  for(const c of [...lines,...lines.slice().reverse()]){
    const feed=roomsForFrame(v,c.end,roomAtLine(v,c.end,c.room),c);
    assert.equal(feed.active.room.id,c.room);
    if(c.room===stage){
      assert.equal(feed.visible.length,1);
      assert.deepEqual(cast(feed.active.roster),["杜衡","何师傅"].sort());
      continue;
    }
    assert.deepEqual(feed.visible.map(cam=>cam.room.id),[workshop,booth]);
    assert.deepEqual(feed.visible.map(cam=>cast(cam.roster)),[["何师傅"],[]]);
    assert.deepEqual(feed.visible.map(cam=>cam.room.people.map(p=>p.id)),[["p0"],["p1"]]);
    for(const cam of feed.visible)assert(cam.roster.revealed.every(id=>id.startsWith(cam.room.id===booth?"F":"W")));
  }
});

test("in both theatre rescues the public cast joins at the exit sentence, even after a rewind",()=>{
  for(const release of ["R1","R2"]){
    const v=view(theatre,["舞台","舞台"],["A1","C1","C4","D3",release,"R3"].map(theatreEvent));
    const lines=screenCaptions(v);
    const arrival=lines.findIndex(c=>c.end===5 && c.kind==="旁白" && /唐梨.*(?:爬|钻|走).*出/.test(c.text));
    assert(arrival>lines.findIndex(c=>c.end===5));
    for(const [i,c] of lines.entries()){
      const stage=frame(v,c.room,c);
      assert.equal(cast(stage).includes("唐梨"),i>=arrival,c.key);
      if(c.kind==="台词" && c.speaker==="唐梨")
        assert.equal(stage.voice?.source,i<arrival?"cabinet":undefined,c.key);
    }
    assert(!cast(frame(v,"舞台",lines[arrival-1])).includes("唐梨"));
  }
});

test("an attributed shout does not silence the rest of the scene or read either voice",()=>{
  const prose=["台口的灯亮了。有人在门外喊：“里面有人吗？”","她按住了门。柜里有人应声。“还没走。”","铁门响了。"];
  const scene=narration=>view(theatre,["舞台"],[script("R3","舞台",{
    narration,source:"script_fallback",npc_name:"唐梨",npc_line:"我听见了。"
  })]);
  const lines=screenCaptions(scene(prose.join("\n")));
  const spoken=lines.filter(c=>c.voice).map(c=>c.reading??c.text).join("");
  assert.equal(spoken,"台口的灯亮了。有人在门外喊。她按住了门。柜里有人应声。铁门响了。");
  assert(lines.some(c=>c.text.includes("里面有人吗？")));
  assert(!screenCaptions(scene("有人在门外喊：“里面有人吗？")).some(c=>c.voice));
});

test("one witness cannot move from a waiting room to the other camera before their line",()=>{
  const v=view(theatre,["台口","放映间"],[script("film","放映间",{narration:"放映机停下来了。",npc_name:"杜衡",npc_line:"灯亮了。" })]);
  const [n,t]=screenCaptions(v);
  const cams=cue=>roomsForFrame(v,1,roomAtLine(v,1,"放映间"),cue).visible.map(c=>cast(c.roster));
  assert.deepEqual(cams(n),[["杜衡"],[]]);
  assert.deepEqual(cams(t),[[],["杜衡"]]);
  assert.deepEqual(cams(n),[["杜衡"],[]]);
});

test("two banks stay independent during a public call and the landing keeps only arrivals",()=>{
  const phone=script("call",south,{npc_name:"许川",stage_voice:"phone",npc_line:"我还在北岸。"});
  const v=view(ferry,[south,north],[phone,script("pier",pier),script("finish",old,{stage_present:["陈松"]})]);
  const cue=screenCaptions(v)[0];
  const feed=roomsForFrame(v,1,roomAtLine(v,1,south),cue);
  assert.deepEqual(feed.visible.map(c=>cast(c.roster)),[["邵姨"],["许川"]]);
  assert.equal(feed.active.roster.voice.source,"phone");
  assert.equal(feed.visible[1].roster.talking,undefined);
  assert.deepEqual(cast(frame(v,pier,undefined,2)),["陆师傅"]);
  assert.deepEqual(cast(frame(v,pier)),["陆师傅"]);
  assert.deepEqual(cast(frame(v,old)),["陈松"]);
});

test("the passenger is missing until found, and the younger sailor has his own place and speaking role",()=>{
  const v=view(ferry,[pier,pier],[
    script("P1",pier,{stage_present:["陆师傅"],narration:"两人到处找陈松。"}),
    script("heard",pier,{npc_name:"陈松",npc_line:"有人吗？"}),
    script("son",pier,{stage_present:["小陆"],npc_name:"小陆",npc_line:"我在这边。"}),
    script("before",pier,{stage_present:["陆师傅"],npc_name:"小陆",stage_voice:"radio",npc_line:"听得到吗？"}),
    script("secret",pier,{content_hidden:true,stage_present:["陈松"]}),
    script("P8",pier,{stage_present:["陆师傅","陈松"],npc_name:"陈松",npc_line:"拉我一把。"}),
    script("landing",old,{stage_present:["许川","陈松"],narration:"船到了。"})
  ]);
  const cue=id=>screenCaptions(v).find(c=>v.events[c.end-1].event_id===id);
  const onPier=id=>frame(v,pier,cue(id));
  assert.deepEqual(cast(frame(v,pier,undefined,0)),["陆师傅"]);
  assert.deepEqual(cast(onPier("P1")),["陆师傅"]);
  assert.equal(onPier("heard").voice.source,"offscreen");
  assert.deepEqual(cast(onPier("heard")),["陆师傅"]);
  assert.deepEqual(cast(onPier("son")),["小陆"]);
  assert.equal(onPier("son").talking,"小陆");
  assert.equal(onPier("son").cast[0].role,"水手");
  assert.deepEqual(cast(onPier("before")),["陆师傅"]);
  assert.equal(onPier("before").voice.source,"radio");
  assert.deepEqual(cast(frame(v,pier,undefined,5)),["陆师傅"]);
  assert.deepEqual(cast(onPier("P8")),["陈松","陆师傅"].sort());
  assert(!onPier("P8").voice);
  assert.deepEqual(cast(frame(v,old)),["许川","陈松"].sort());
  assert.deepEqual(cast(frame(v,pier)),["陆师傅"]);
  assert.deepEqual(cast(onPier("P1")),["陆师傅"]);
});

test("a reply from the other bank stays on the phone until an explicit arrival",()=>{
  const v=view(ferry,[south,north],[
    script("one",north,{npc_name:"邵姨",npc_line:"我看到了。"}),
    script("two",south,{npc_name:"许川",npc_line:"您说什么？"}),
    script("local",south,{npc_name:"许川",stage_present:["许川","邵姨"],npc_line:"我来了。"})
  ]);
  const cues=screenCaptions(v);
  for(const c of cues.slice(0,2)){
    assert.deepEqual(cast(frame(v,south,c)),["邵姨"]);
    assert.deepEqual(cast(frame(v,north,c)),["许川"]);
    assert.equal(frame(v,c.room,c).voice.source,"phone");
  }
  assert.deepEqual(cast(frame(v,south,cues[2])),["许川","邵姨"].sort());
  assert(!frame(v,south,cues[2]).voice);
  assert.deepEqual(cast(frame(v,north,cues[2])),[]);
});

test("distinct styles fit the four-player stage, including the third local witness",()=>{
  const costumes=new Set(),styles=new Set();
  for(const [world,room,names] of [[theatre,"舞台",["杜衡","何师傅","唐梨"]],[ferry,pier,["陈松","陆师傅","小陆"]],
    [ferry,south,["邵姨"]],[ferry,north,["许川"]]]){
    for(const name of names){
      const p=identity07(world,name);
      assert(p && p.role);costumes.add(p.costume);styles.add(p.style);
    }
    for(let n=1;n<=4;n++){
      const v=view(world,Array(n).fill(room),[script("arrival",room,{stage_present:names})]);
      const r=roomAtLine(v,1,room),a=frame(v,room);
      assert.deepEqual(cast(a),[...names].sort());
      const xs=[...r.people.map((_,i)=>lineup07(r,i)),...a.cast.map(c=>c.x)].sort((a,b)=>a-b);
      assert(xs.every((x,i)=>x>=22&&x<=330&&(!i||x-xs[i-1]>=29)));
    }
  }
  assert.equal(costumes.size,8);assert.equal(styles.size,8);
});
