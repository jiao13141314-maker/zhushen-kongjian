import test from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {huntAccess,canEnterHunt} from "../src/huntAccess.ts";

test("10 loads native pixel art for the title, cover and five member portraits",()=>{
  const dir=new URL("../src/components/",import.meta.url);
  const css=readFileSync(new URL("oath.css",dir),"utf8");
  for(const [file,width,height] of [["oath-pixel.png",480,270],["oath-lettering.png",119,32],["oath-crew.png",160,32]]){
    const bytes=readFileSync(new URL(file,dir));
    assert.equal(bytes.toString("ascii",1,4),"PNG");
    assert.equal(bytes.readUInt32BE(16),width);
    assert.equal(bytes.readUInt32BE(20),height);
    assert.ok(css.includes(file));
  }
  assert.doesNotMatch(css,/oath-city\.svg/);
});

test("10 accepts only Oath and selects two living members from the five available",async()=>{
  const before=globalThis.document;
  globalThis.document={querySelector:selector=>selector==='meta[name="mgs-edition"]'?{content:"10"}:null};
  try{
    const info=await import("../src/scenarioInfo.ts?edition=10");
    const {oathId:id}=info;
    assert.equal(info.edition10,true);
    assert.equal(info.edition09,false);
    assert.equal(info.huntEdition,true);
    assert.equal(info.huntId,id);
    assert.equal(info.entry08("/oath/"),id);
    for(const path of ["/mall","/ferry","/stage"])assert.equal(info.entry08(path),"");
    const worlds=info.worlds08(["偷天换日",id,"末班渡船"].map(world_id=>({world_id})));
    assert.deepEqual(worlds.map(w=>w.world_id),["誓约之血"]);
    const [world]=worlds;
    assert.deepEqual(world.party,{min:2,max:5,recommended:2});
    const crew=Array.from({length:5},(_,i)=>({id:"R0"+(i+1),hp:10}));
    assert.deepEqual(info.recommendedCrew(world,crew),["R01","R02"]);
    crew[0].alive=false;crew[1].hp=0;crew[2].hp=0;
    assert.deepEqual(info.recommendedCrew(world,crew),["R04","R05"]);
    crew[3].hp=0;
    assert.deepEqual(info.recommendedCrew(world,crew),[]);
    const data=JSON.parse(readFileSync(new URL("../../../data/season10/intros/誓约之血.json",import.meta.url),"utf8"));
    const intro=info.parseIntro(data);
    assert.equal(info.ready08(world,intro),true);
    assert.match(intro.credit,/SimonNisk.*CC BY-NC-SA 4\.0/);
    assert.match(intro.question,/李鸿瑞.*布里斯班/);
    assert.equal(info.ready08(world,{...intro,question:""}),false);
    assert.equal(info.case08(id).place,"残梦事务所");
    assert.equal(huntAccess({world_id:id,phase:"round_end"},id),"resume");
    assert.equal(canEnterHunt(huntAccess({world_id:"偷天换日",phase:"world_end"},id)),false);
    assert.equal(canEnterHunt(huntAccess({world_id:id,phase:"world_end"},id)),true);
  }finally{
    if(before===undefined)delete globalThis.document;
    else globalThis.document=before;
  }
});
