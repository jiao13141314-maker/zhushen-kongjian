//! 将教学用的满血、获救两种快照交给真实的角色决策，输出静态网页使用的回放。
//! 运行 cargo run -q -p maingodspace-engine --example teaching_returns。
use maingodspace_core::{model::Phase, schema::load_data_dir};
use maingodspace_engine::{
    events::EventBuilder, innate, progression::{apply_world_end_progression, load_progression_config},
    shop::{load_shop_catalog, resolve_shopping}, state::{EngineState, WorldEndRecord},
};
use serde_json::json;
use std::path::PathBuf;

fn main() {
    let dir=PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let simulate=|hurt:bool| {
        let data=load_data_dir(&dir).unwrap();
        let world=data.worlds.into_iter().find(|w| w.world_id=="无光的灯塔").unwrap();
        let mut state=EngineState::new(data.constants,data.rules,world,data.characters);
        state.progression=load_progression_config(&dir).unwrap();
        state.shop_catalog=load_shop_catalog(&dir).unwrap();
        state.phase=Phase::WorldEnd;
        state.round=5;
        state.objectives_completed=state.world.objectives.iter().map(|o| o.objective_id.clone()).collect();
        state.world_ended=Some(WorldEndRecord{round:5,reason:"world_cleared".into(),dropped_reasons:vec![]});
        let mut events=EventBuilder::default();
        if hurt { for c in &mut state.characters { c.status.hp=1; } }
        apply_world_end_progression(&mut state,&mut events,"training");
        // 教学只用固定的 A 级点数，避免救援选项改变识读账单的难度。
        for c in &mut state.characters { c.personal_points=state.shop_catalog.personal_points_by_grade["A"]; }
        let decisions=resolve_shopping(&mut state,&mut events,"training").unwrap();
        decisions.into_iter().map(|bill|{
            let c=state.character(&bill.character_id).unwrap();
            json!({"bill":bill, "talent":innate::project(&state,c),"hp":c.status.hp, "max_hp":c.status.max_hp,
                "skills":c.skills,"attributes":c.attributes,"personal_talents":c.personal_talents,
                "bloodline":c.bloodline,"equipment":c.equipment})
        }).collect::<Vec<_>>()
    };
    println!("{}", serde_json::to_string_pretty(&json!({"healthy":simulate(false),"hurt":simulate(true)})).unwrap());
}
