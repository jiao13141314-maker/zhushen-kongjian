// node --test tests/practice.test.mjs   (Node 22.18+)
import test from "node:test";
import assert from "node:assert/strict";
import { advancePractice, exercises, practiceRoster, practiceRules, practiceView } from "../src/practice.ts";
import { formatBoundaries } from "../src/format.ts";

const all = practiceRoster.map(c=>c.id);
const start = (world = 0, ids = all) => ({guided:true, world, ids, stage:0, changed:false, returned:false});
const member = (view,id) => view.characters.find(c=>c.id===id);

test("the guided exercise starts with the advertised party, public switch and prices", () => {
  const initial=practiceView(start());
  assert.equal(initial.world_id,"无光的灯塔");
  assert.deepEqual(all,["R01","R02","R03"]);
  assert.equal(initial.treasury.run_available,practiceRules.budget);
  assert.equal(initial.intervention_entries[0].enabled,false);
  const reached=advancePractice(start());
  const room=practiceView(reached);
  assert.equal(room.scene_name,"守望屋");
  assert.deepEqual(room.editable_facts,[{fact_id:"电闸",value:false,allowed_values:[false,true]}]);
  assert.equal(room.public_objectives.filter(g=>g.completed).length,1);
  const changed=practiceView({...reached,changed:true});
  assert.equal(changed.intervention_entries[0].enabled,false);
  assert.equal(changed.treasury.run_available,initial.treasury.run_available-practiceRules.rewrite);
  assert.equal(changed.interventions_remaining,initial.interventions_remaining-1);
  assert.deepEqual(practiceView(start()),initial);
});

test("the whole guided party returns safely, settles and shops exactly once",()=>{
  const arrival=advancePractice({...advancePractice(start()),changed:true});
  const final=advancePractice(advancePractice(arrival));
  const before=practiceView(final);
  assert.ok(before.public_objectives.every(g=>g.completed));
  assert.equal(before.growth.world_ended,true);
  assert.equal(advancePractice(final),final);
  assert.equal(before.treasury.run_spent,practiceRules.rewrite);
  assert.equal(before.interventions_used,1);
  assert.equal(before.events.filter(e=>e.event_type==="PersonalPointsAwarded").length,all.length);
  const bought=practiceView({...final,returned:true});
  const bills=bought.growth.shop_decisions;
  assert.deepEqual(bills.map(b=>b.character_id),all);
  assert.ok(bills.every(b=>b.reason&&b.after>=0&&b.before-b.after===b.purchases.reduce((n,x)=>n+x.price,0)));
  assert.ok(bills.every(b=>member(bought,b.character_id).personal_points===b.after));
  assert.equal(member(bought,"R01").personal_points,practiceRules.points-practiceRules.scope);
  assert.ok(member(bought,"R01").equipment.some(e=>e.id==="SHOP_SCOPE"));
  assert.deepEqual(practiceView({...final,returned:true}),bought);
  assert.deepEqual(bought.treasury,before.treasury);
  assert.equal(member(practiceView(start()),"R01").personal_points,0);
});

test("every solo lineup can finish each exercise without a zero-health survivor",()=>{
  exercises.forEach((_,world)=>all.forEach(id=>{
    let state=start(world,[id]);
    for (const expected of [0,1,3,4]) {
      const view=practiceView(state);
      assert.equal(state.stage,expected);
      assert.equal(view.prompt,null);
      assert.equal(view.characters.filter(c=>c.in_lineup).length,1);
      assert.ok(member(view,id).hp>0);
      assert.ok(view.events.every(e=>!e.actor_id||e.actor_id===id));
      state=advancePractice(state);
    }
  }));
});

test("the starting roster uses readable descriptions instead of rule IDs",()=>{
  for(const c of practiceRoster){
    assert.doesNotMatch(formatBoundaries(c.boundaries),/absolute|strong|_/);
    assert.match(formatBoundaries(c.boundaries),/绝不|通常拒绝/);
  }
});

for(const guided of [true,false])test((guided?"guided":"free")+" practice keeps all lineups safe without a rescue prompt",()=>{
  exercises.forEach((_,world)=>{
    for(let mask=1;mask<1<<all.length;mask++){
      const ids=all.filter((_,i)=>mask&(1<<i));
      for(const changed of [true,false]){
        let state={...start(world,ids),guided};
        for(let n=0;n<=5;n++){
          if(state.stage===1)state.changed=changed;
          const v=practiceView(state);
          assert.equal(v.prompt,null);
          assert.ok(v.characters.filter(c=>c.in_lineup).every(c=>c.alive&&c.hp===c.max_hp));
          assert.equal(v.death_override_used,0);
          assert.ok(v.events.every(e=>!e.actor_id||e.actor_id==="main_god"||ids.includes(e.actor_id)));
          assert.ok(v.events.every(e=>e.payload.kind!=="death_override"));
          assert.equal(v.treasury.run_spent,state.changed?practiceRules.rewrite:0);
          assert.ok(!v.events.some(e=>["DamageApplied","CharacterDied","CharacterRevived"].includes(e.event_type)));
          if(v.growth.world_ended)break;
          state=advancePractice(state);
        }
        assert.equal(state.stage,4);
        const final=practiceView({...state,returned:true});
        assert.equal(final.growth.shop_decisions.length,ids.length);
        assert.equal(final.treasury.run_spent,changed?practiceRules.rewrite:0);
      }
    }
  });
});
