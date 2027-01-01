//! 同一组骰值下验证先天天赋、出战范围、重掷，以及在行动之间恢复的幂等性。
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use maingodspace_core::innate::{InnateCatalog, InnateId, InnateTalent};
use maingodspace_core::model::{Phase, SaveSnapshot};
use maingodspace_core::progression::generate_recruit_candidates;
use maingodspace_core::schema::{load_data_dir, validate_event};
use maingodspace_engine::command::{ActionIntent, FixtureDecisionSource};
use maingodspace_engine::events::EventBuilder;
use maingodspace_engine::persistence::{data_version_lock, load_snapshot, save_snapshot};
use maingodspace_engine::progression::{apply_progression_command, load_progression_config, ProgressionCommand};
use maingodspace_engine::schedule::VirtualClock;
use maingodspace_engine::state::EngineState;
use maingodspace_engine::{
    project_ui, run_world_with_options, PlayerCommand, PlayerInterventionHook, RerollContext,
    RunOptions, RunReport, RunRequest,
};
use serde_json::{json, Value};

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data")
}

struct Temp(PathBuf);

impl Temp {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!("mgs_innate_{}_{}",
            std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir(&root).unwrap();
        Self(root)
    }
}

impl Drop for Temp {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

fn start() -> EngineState {
    let data = load_data_dir(&data_dir()).unwrap();
    let world = data.worlds.into_iter().find(|w| w.world_id == "无光的灯塔").unwrap();
    let mut state = EngineState::new(data.constants, data.rules, world, data.characters);
    state.progression = load_progression_config(&data_dir()).unwrap();
    state.seed = 5;
    state
}

fn talent(state: &EngineState, id: &str) -> InnateTalent {
    state.character(id).unwrap().innate_talent.clone().unwrap()
}

fn snapshot_at_resolve(state: &mut EngineState, dir: &Path, actions: &[(&str, &str)]) {
    // 用真实的执行游标与合法行动，仅收束这一轮，避免依赖离线剧本的选路。
    state.phase = Phase::Resolve;
    state.player_aborted = true;
    state.pending_action_intents = actions.iter().map(|(id, action)| ActionIntent {
        character_id: (*id).into(), action_id: (*action).into(), target: None, intent_text: "尝试".into(),
    }).collect();
    let lock = data_version_lock(&data_dir(), &state.world.world_id).unwrap();
    save_snapshot(dir, &state.to_snapshot(), &state.rules, &lock).unwrap();
}

fn resume(dir: &Path, hook: Option<Box<dyn PlayerInterventionHook>>) -> RunReport {
    run_world_with_options(RunRequest {
        world_id: "无光的灯塔".into(), seed: 5, data_dir: data_dir(),
        clock: Arc::new(VirtualClock::new()), strict: true,
        source: Box::new(FixtureDecisionSource::default().with_default_skip()),
    }, RunOptions {
        save_dir: Some(dir.to_owned()), resume: true, player_intervention: hook, ..Default::default()
    }).unwrap()
}

fn run(mut state: EngineState, actions: &[(&str, &str)]) -> RunReport {
    let dir = Temp::new();
    snapshot_at_resolve(&mut state, &dir.0, actions);
    resume(&dir.0, None)
}

fn triggered(report: &RunReport) -> Vec<&Value> {
    report.events.entries.iter().filter(|e| e.event_type == "TalentTriggered" && e.payload["kind"] == "innate")
        .map(|e| {
            assert!(validate_event(e).is_empty());
            assert_eq!((e.visibility.as_str(), e.source.as_str()), ("public", "program"));
            &e.payload
        }).collect()
}

#[test]
fn same_dice_change_real_clue_and_the_view_shows_only_actual_benefits() {
    let state = start();
    let mut born = state.clone();
    for c in &mut born.characters { c.innate_talent = None; }
    let mut old = born.clone();
    for c in &mut old.characters { c.inborn_talent = None; }
    let actions = [("R01", "检查小艇"), ("R02", "检查小艇"), ("R03", "检查小艇")];
    let (with, without) = (run(state, &actions), run(old, &actions));
    let personal = run(born, &actions);
    let roll = |r: &RunReport| r.events.entries.iter()
        .find(|e| e.event_type == "CheckResolved" && e.actor_id.as_deref() == Some("R01"))
        .unwrap().payload.clone();
    assert_eq!(roll(&with)["rolls"], roll(&without)["rolls"]);
    assert_eq!(roll(&without)["total"], 13);
    assert_eq!(roll(&personal)["rolls"], roll(&without)["rolls"]);
    assert_eq!(roll(&personal)["total"], 14);
    assert_eq!(roll(&with)["total"], 15);
    let inborn = with.events.entries.iter().find(|e| e.event_type == "TalentTriggered"
        && e.payload["kind"] == "inborn" && e.actor_id.as_deref() == Some("R01")).unwrap();
    assert_eq!(inborn.payload["name"], "过目留影");
    assert_eq!(inborn.payload["turned_failure"], true);
    assert!(validate_event(inborn).is_empty());
    assert!(without.final_state.clues["R01"].is_empty());
    assert_eq!(with.final_state.clues["R01"], ["小艇名册"]);
    let view = project_ui(&with.final_state, &with.events);
    let trace = &view.characters.iter().find(|v| v["id"] == "R01").unwrap()["innate_talent"];
    assert_eq!(trace["name"], "见微知著");
    assert_eq!(trace["status"], "本局结束");
    assert_eq!(trace["history"][0]["amount"], 1);
    assert_eq!(trace["history"][0]["turned_failure"], false);
    assert_eq!(trace["history"][0]["before"], 14);
    assert!(triggered(&with).iter().any(|p| p["name"] == "定心"));
    assert!(triggered(&without).is_empty());
}

#[test]
fn clue_scales_in_next_room_and_body_check_uses_own_talent() {
    let mut state = start();
    state.clues.get_mut("R01").unwrap().push("小艇名册".into());
    for scene in state.scene_by_character.values_mut() { *scene = "守望屋".into(); }
    let result = run(state, &[("R01", "读值班日志"), ("R02", "合上电闸")]);
    let triggers = triggered(&result);
    assert_eq!(triggers.len(), 2);
    assert_eq!(triggers[0]["name"], "一力破局");
    assert_eq!(triggers[1]["name"], "见微知著");
    assert!(triggers.iter().all(|p| p["amount"] == 2 && p["scene_id"] == "守望屋"));
    assert!(result.final_state.characters.iter().all(|c| c.personal_talents.is_empty()));
}

#[test]
fn cap_does_not_consume_talent_and_partial_room_is_reported_honestly() {
    let mut state = start();
    state.scene_by_character.insert("R02".into(), "守望屋".into());
    state.growth.active_talents.insert("T_CHECK_PLUS1".into(), "R02".into());
    let partial = run(state.clone(), &[("R02", "合上电闸")]);
    assert_eq!(triggered(&partial)[0]["amount"], 1);
    state.character_mut("R02").unwrap().personal_talents.push("PT_HUNTER_EYE".into());
    let capped = run(state, &[("R02", "合上电闸")]);
    assert!(triggered(&capped).is_empty());
    assert!(talent(&capped.final_state, "R02").used.is_empty());
}

#[test]
fn rally_support_requires_a_living_witness_in_the_same_room() {
    let mut state = start();
    state.character_mut("R03").unwrap().innate_talent.as_mut().unwrap().rallied.insert("滩头".into());
    let actions = [("R02", "检查小艇")];
    let result = run(state.clone(), &actions);
    assert_eq!(talent(&result.final_state, "R03").used["滩头"][0].target_id, "R02");
    for case in ["bench", "away", "dead"] {
        let mut other = state.clone();
        match case {
            "bench" => other.set_lineup(vec!["R02".into()]).unwrap(),
            "away" => { other.scene_by_character.insert("R03".into(), "守望屋".into()); }
            _ => { other.character_mut("R03").unwrap().alive = false; }
        }
        assert!(triggered(&run(other, &actions)).is_empty(), "{case}");
    }
}

struct Capture {
    source: PathBuf,
    before_rally: PathBuf,
    after_rally: PathBuf,
}

impl PlayerInterventionHook for Capture {
    fn reroll_decision(&mut self, ctx: &RerollContext) -> Option<PlayerCommand> {
        // 重掷窗口打开时，磁盘还是上一位角色的完整 checkpoint。
        let dest = match ctx.character_id.as_str() {
            "R03" => &self.before_rally,
            "R01" => &self.after_rally,
            _ => return None,
        };
        for file in fs::read_dir(&self.source).unwrap() {
            let file = file.unwrap();
            if file.file_type().unwrap().is_file() {
                fs::copy(file.path(), dest.join(file.file_name())).unwrap();
            }
        }
        None
    }
}

#[test]
fn restart_between_actions_keeps_primed_and_spent_charges_without_duplicate_events() {
    let mut state = start();
    let (dir, before, after) = (Temp::new(), Temp::new(), Temp::new());
    snapshot_at_resolve(&mut state, &dir.0, &[
        ("R01", "检查小艇"), ("R02", "检查小艇"), ("R03", "检查小艇"),
    ]);
    let expected = resume(&dir.0, Some(Box::new(Capture {
        source: dir.0.clone(), before_rally: before.0.clone(), after_rally: after.0.clone(),
    })));
    let lock = data_version_lock(&data_dir(), "无光的灯塔").unwrap();
    for (step, copy) in [(1, &before), (2, &after)] {
        let saved = load_snapshot(&copy.0, &state.rules, &lock).unwrap().snapshot;
        assert_eq!(saved.phase, Phase::Resolve);
        assert_eq!(saved.resolve_cursor.len(), step);
        let rally = saved.characters.iter().find(|c| c.id == "R03").unwrap().innate_talent.as_ref().unwrap();
        assert_eq!(rally.rallied.contains("滩头"), step == 1);
        assert_eq!(rally.used.contains_key("滩头"), step == 2);
        let resumed = resume(&copy.0, None);
        assert_eq!(resumed.events.hash(), expected.events.hash());
        assert_eq!(resumed.final_state.to_snapshot(), expected.final_state.to_snapshot());
        assert_eq!(triggered(&resumed).len(), 2);
    }
}

struct Reroll;
impl PlayerInterventionHook for Reroll {
    fn reroll_decision(&mut self, ctx: &RerollContext) -> Option<PlayerCommand> {
        Some(PlayerCommand::Reroll {
            character_id: ctx.character_id.clone(), check_id: ctx.check_id.clone(), action_id: ctx.action_id.clone(),
        })
    }
}

#[test]
fn reroll_uses_one_charge_and_rally_only_tracks_the_final_outcome() {
    let dir = Temp::new();
    let mut state = start();
    snapshot_at_resolve(&mut state, &dir.0, &[("R01", "检查小艇")]);
    let report = resume(&dir.0, Some(Box::new(Reroll)));
    let rolls: Vec<_> = report.events.entries.iter()
        .filter(|e| e.event_type == "CheckResolved").map(|e| &e.payload).collect();
    assert_eq!(rolls.len(), 2);
    assert_eq!(rolls[0]["modifier"], rolls[1]["modifier"]);
    assert_eq!(triggered(&report).len(), 1);
    assert_eq!(triggered(&report)[0]["total_after"], rolls[1]["total"]);
    assert_eq!(talent(&report.final_state, "R03").rallied.contains("滩头"), rolls[1]["success"] == false);
}

#[test]
fn legacy_snapshot_stays_unchanged_until_new_world_and_scene_charges_reset() {
    let state = start();
    let mut old = json!(state.to_snapshot());
    for card in old["characters"].as_array_mut().unwrap() {
        for key in ["innate_talent", "inborn_talent", "personal_talent_ranks"] {
            card.as_object_mut().unwrap().remove(key);
        }
    }
    let snapshot: SaveSnapshot = serde_json::from_value(old).unwrap();
    let mut loaded = EngineState::from_snapshot(
        &snapshot, state.constants.clone(), state.rules.clone(), state.world.clone(),
    ).unwrap();
    assert!(loaded.characters.iter().all(|c| c.innate_talent.is_none() && c.inborn_talent.is_none()
        && c.personal_talent_ranks.is_empty()));
    loaded.reset_for_next_cycle(&state.characters);
    for card in &loaded.characters {
        assert_eq!(card.inborn_talent, state.character(&card.id).unwrap().inborn_talent);
    }
    assert_eq!(talent(&loaded, "R01"), talent(&state, "R01"));
    let mut played = run(loaded, &[("R01", "检查小艇")]).final_state;
    assert_eq!(talent(&played, "R01").used.len(), 1);
    played.reset_for_next_cycle(&state.characters);
    assert_eq!(talent(&played, "R01"), talent(&state, "R01"));
    assert!(talent(&played, "R03").rallied.is_empty());
}

#[test]
fn recruitment_is_deterministic_distinct_and_persists_through_refresh_hire_and_reset() {
    let mut state = start();
    let original = state.characters.clone();
    let mut seen = BTreeSet::new();
    for kind in ["cautious", "aggressive", "empathetic"] {
        for seed in 0..32 {
            let roll = || generate_recruit_candidates(
                &state.progression, kind, seed, 7, 1, &BTreeSet::new(),
            ).unwrap();
            let cards = roll();
            assert_eq!(cards, roll());
            let types: BTreeSet<_> = cards.iter()
                .map(|c| c.innate_talent.as_ref().unwrap().def.talent_id).collect();
            assert_eq!(types.len(), cards.len());
            seen.extend(types);
        }
    }
    assert_eq!(seen.len(), state.progression.innate.as_ref().unwrap().talents.len());
    state.growth.space_level = 2;
    let mut events = EventBuilder::default();
    for cmd in [ProgressionCommand::Recruit { tendency: "cautious".into() },
        ProgressionCommand::RefreshCandidates { tendency: "empathetic".into() }] {
        assert!(apply_progression_command(&mut state, &mut events, &cmd, "talent").accepted);
        let view = project_ui(&state, &events);
        for c in view.growth.recruit_candidates {
            assert!(c["innate_talent"]["name"].is_string());
            assert!(!c["innate_talent"]["description"].as_str().unwrap().contains("{bonus}"));
        }
    }
    let hire = state.recruit_candidates[1].clone();
    let cmd = ProgressionCommand::HireCandidate { candidate_id: hire.id.clone() };
    assert!(apply_progression_command(&mut state, &mut events, &cmd, "talent").accepted);
    state.reset_for_next_cycle(&original);
    assert_eq!(state.character(&hire.id).unwrap().innate_talent, hire.innate_talent);
    assert!(state.character(&hire.id).unwrap().personal_talents.is_empty());
    state.lineup = vec![hire.id.clone()];
    let mut events = end(&mut state, "world_cleared");
    let mut returned = reload(&state);
    let pending = talent(&returned, &hire.id);
    assert!(pending.pending());
    assert_eq!((pending.rank, pending.marks, pending.clears), (InnateRank::D, 3, 1));
    assert!(decide(&mut returned, &mut events));
    assert!(!decide(&mut returned, &mut events));
    let next = reload(&returned);
    let settled = talent(&next, &hire.id);
    let d = settled.decision.unwrap();
    assert_eq!((d.before, d.after), (3, 3 - d.spent));
    assert_eq!(settled.marks, d.after);
    assert_eq!(next.character(&hire.id).unwrap().inborn_talent, hire.inborn_talent);
    assert_eq!(events.entries.iter().filter(|e| e.event_type == "InnateDecision").count(), 1);
}

#[test]
fn bad_catalog_is_rejected_and_absent_legacy_catalog_is_supported() {
    let raw: Value = serde_json::from_str(include_str!("../../../data/talents/innate.json")).unwrap();
    for (path, bad) in [("/starters/R01", json!("INVALID")), ("/talents/0/bonus", json!(17)),
        ("/recruits/cautious", json!(["IT_TRACE","IT_TRACE"]))] {
        let mut invalid = raw.clone();
        *invalid.pointer_mut(path).unwrap() = bad;
        assert!(InnateCatalog::parse(&invalid.to_string()).is_err());
    }
    let legacy = load_data_dir(&data_dir().join("../testdata/legacy_data")).unwrap();
    assert!(legacy.characters.iter().all(|c| c.innate_talent.is_none()));
}

fn equip_medic(state: &mut EngineState) {
    let catalog = state.progression.innate.as_ref().unwrap();
    let medic = catalog.grant(InnateId::ItFirstAid).unwrap();
    state.character_mut("R03").unwrap().innate_talent = Some(medic);
}

#[test]
fn field_aid_caps_at_full_hp_only_once_and_never_revives() {
    let mut state = start();
    equip_medic(&mut state);
    let mut events = EventBuilder::default();
    let mut lethal = state.clone();
    lethal.apply_effect("damage:10", "R01", &mut events, "fatal");
    assert!(!lethal.character("R01").unwrap().alive);
    assert!(talent(&lethal, "R03").used.is_empty());
    assert_eq!(lethal.deaths_this_world, 1);
    state.apply_effect("damage:0", "R01", &mut events, "none");
    assert!(talent(&state, "R03").used.is_empty());
    state.apply_effect("damage:1", "R01", &mut events, "light");
    assert_eq!(state.character("R01").unwrap().status.hp, 10);
    assert_eq!(talent(&state, "R03").used["滩头"][0].amount, 1);
    state.apply_effect("damage:3", "R01", &mut events, "again");
    assert_eq!(state.character("R01").unwrap().status.hp, 7);
    assert_eq!(events.entries.iter().filter(|e| e.event_type == "TalentTriggered").count(), 1);
    state.scene_by_character.insert("R01".into(), "守望屋".into());
    state.apply_effect("damage:1", "R01", &mut events, "split");
    assert_eq!(state.character("R01").unwrap().status.hp, 6);
    state.scene_by_character.insert("R03".into(), "守望屋".into());
    state.apply_effect("damage:3", "R01", &mut events, "reunited");
    assert_eq!(state.character("R01").unwrap().status.hp, 5);
    assert_eq!(events.entries.last().unwrap().payload["hp_after"], 5);
}

#[test]
fn counterattack_stays_deterministic_and_shares_the_scene_aid_limit() {
    use maingodspace_engine::combat::{resolve_strike, EnemyDef};
    let mut state = start();
    equip_medic(&mut state);
    let mut events = EventBuilder::default();
    state.combat_catalog.enemies.push(EnemyDef {
        enemy_id: "test".into(), name: "哨兵".into(), description: String::new(),
        world_id: state.world.world_id.clone(), scene_id: "滩头".into(),
        max_hp: 24, attack: 6, defense: 2,
        ..Default::default()
    });
    resolve_strike(&mut state, &mut events, "R02", "test", "strike").unwrap();
    assert_eq!(state.character("R02").unwrap().status.hp, 11);
    assert_eq!(events.entries[1].payload["damage"], 3);
    assert_eq!(events.entries[1].payload["rolls"], json!([]));
    assert_eq!(events.entries[2].payload["effect"], "heal");
    state.apply_effect("damage:3", "R01", &mut events, "hazard");
    assert_eq!(state.character("R01").unwrap().status.hp, 7);
}

// ===== 个人天赋、神赐、通用天赋与主神空间的完整规则 =====
use maingodspace_core::innate::{Benefit, InnateChoice, InnateRank};
use maingodspace_engine::progression::{apply_progression_command_to_save, apply_world_end_progression};
use maingodspace_engine::state::WorldEndRecord;

fn end(state: &mut EngineState, reason: &str) -> EventBuilder {
    let mut events = EventBuilder::default();
    state.phase = Phase::WorldEnd;
    state.world_ended = Some(WorldEndRecord {
        reason: reason.into(), round: state.round, dropped_reasons: vec![],
    });
    apply_world_end_progression(state, &mut events, "end");
    events
}

fn decide(state: &mut EngineState, events: &mut EventBuilder) -> bool {
    apply_progression_command(state, events, &ProgressionCommand::ResolveInnateChoices, "space").accepted
}

fn gift<'a>(state: &'a mut EngineState, id: &str) -> &'a mut InnateTalent {
    state.character_mut(id).unwrap().innate_talent.as_mut().unwrap()
}

fn reload(state: &EngineState) -> EngineState {
    let snapshot = serde_json::from_value(json!(state.to_snapshot())).unwrap();
    EngineState::from_snapshot(&snapshot, state.constants.clone(), state.rules.clone(), state.world.clone()).unwrap()
}

#[test]
fn inborn_has_no_rank_and_stays_exclusive_even_after_refresh_death_and_pool_exhaustion() {
    let mut s = start();
    let mut ids = BTreeSet::new();
    let mut names = BTreeSet::new();
    for c in &s.characters {
        let v = maingodspace_engine::innate::inborn_preview(c).unwrap();
        assert!(v.get("rank").is_none() && v.get("path").is_none());
        assert!(ids.insert(v["talent_id"].as_str().unwrap().to_string()));
        assert!(names.insert(v["name"].as_str().unwrap().to_string()));
    }
    let mut events = EventBuilder::default();
    s.growth.space_level = 2;
    let templates = s.characters.clone();
    let mut last: Option<String> = None;
    for n in 0..45 {
        s.treasury.vault_balance = 1000;
        s.treasury.run_available = 1000;
        s.growth.recruitment_refreshes = 0;
        let mut former = BTreeSet::new();
        for cmd in [ProgressionCommand::Recruit { tendency: "cautious".into() },
            ProgressionCommand::RefreshCandidates { tendency: "cautious".into() }]
        {
            let result = apply_progression_command(&mut s, &mut events, &cmd, "birth");
            assert!(result.accepted, "{n} {}", result.message);
            for c in &s.recruit_candidates {
                let birth = c.inborn_talent.as_ref().unwrap();
                assert!(!ids.contains(&birth.talent_id) && !names.contains(&birth.name));
                assert!(former.insert(birth.talent_id.clone()));
                for extra in &birth.alternatives {
                    assert_ne!(birth.rule.when, extra.when);
                    assert!(!extra.attrs.iter().any(|attr| birth.rule.attrs.contains(attr)));
                }
                assert_eq!(c.innate_talent.as_ref().unwrap().rank, InnateRank::D);
            }
        }
        let candidate = s.recruit_candidates[0].clone();
        let birth = candidate.inborn_talent.as_ref().unwrap();
        assert!(ids.insert(birth.talent_id.clone()));
        assert!(names.insert(birth.name.clone()));
        let cmd = ProgressionCommand::HireCandidate { candidate_id: candidate.id.clone() };
        assert!(apply_progression_command(&mut s, &mut events, &cmd, "hire").accepted);
        s.reset_for_next_cycle(&templates);
        let loaded = reload(&s);
        assert_eq!(loaded.character(&candidate.id).unwrap().inborn_talent, candidate.inborn_talent);
        if let Some(ref id) = last {
            assert!(!loaded.character(id).unwrap().alive);
        }
        let c = s.character_mut(&candidate.id).unwrap();
        c.status.hp = 0;
        c.alive = false;
        last = Some(candidate.id);
    }
    assert_eq!(ids.len(), 48);
}

#[test]
fn settlement_only_credits_survivors_and_space_never_double_spends() {
    let mut s = start();
    let mut events = EventBuilder::default();
    let unchanged = s.characters.clone();
    assert!(!decide(&mut s, &mut events));
    assert_eq!(s.characters, unchanged);
    for reason in ["player_aborted", "all_dead", "round_limit"] {
        let mut copy = s.clone();
        let mut log = end(&mut copy, reason);
        assert!(!decide(&mut copy, &mut log));
        assert!(copy.characters.iter().all(|c| c.innate_talent.as_ref().unwrap().marks == 0));
    }
    s.lineup = vec!["R01".into(), "R02".into()];
    s.character_mut("R01").unwrap().alive = false;
    s.character_mut("R01").unwrap().status.hp = 0;
    let mut events = end(&mut s, "world_cleared");
    assert_eq!(talent(&s, "R01").marks, 0);
    assert_eq!(talent(&s, "R03").marks, 0);
    let t = talent(&s, "R02");
    assert!(t.pending() && t.decision.is_none());
    assert_eq!((t.earned, t.marks, t.clears, t.rank), (3, 3, 1, InnateRank::D));
    let balance = s.treasury.clone();
    let points = s.character("R02").unwrap().personal_points;
    apply_world_end_progression(&mut s, &mut events, "again");
    assert_eq!(talent(&s, "R02"), t);
    let mut in_world = s.clone();
    in_world.phase = Phase::Resolve;
    assert!(!decide(&mut in_world, &mut events));
    assert_eq!(talent(&in_world, "R02"), t);
    let mut reloaded = reload(&s);
    assert!(decide(&mut reloaded, &mut events));
    let d = talent(&reloaded, "R02").decision.unwrap();
    assert_eq!((d.choice, d.spent, d.after, d.rank_after), (InnateChoice::Promote, 1, 2, InnateRank::C));
    assert_eq!(d.talent_id.as_deref(), Some("IT_BREACH"));
    assert_eq!(reloaded.treasury, balance);
    assert_eq!(reloaded.character("R02").unwrap().personal_points, points);
    let mut copy = reload(&reloaded);
    assert!(!decide(&mut copy, &mut events));
    assert_eq!(reloaded.characters, copy.characters);
    let decisions: Vec<_> = events.entries.iter().filter(|e| e.event_type == "InnateDecision").collect();
    assert_eq!(decisions.len(), 1);
    assert!(validate_event(decisions[0]).is_empty());
    assert!(serde_json::from_value::<ProgressionCommand>(json!({"type":"promote","rank":"S"})).is_err());
    assert!(serde_json::from_value::<ProgressionCommand>(json!({"type":"resolve_innate_choices"})).is_ok());
}

#[test]
fn ai_can_decline_an_affordable_promotion_for_training_saving_or_health() {
    let mut s = start();
    s.character_mut("R02").unwrap().status.hp = 2;
    let mut events = end(&mut s, "world_cleared");
    let before = s.characters.clone();
    assert!(before.iter().all(|c| c.innate_talent.as_ref().unwrap().can_promote()));
    assert!(decide(&mut s, &mut events));
    for (id, choice) in [("R01", InnateChoice::Reserve), ("R02", InnateChoice::Reinforce),
        ("R03", InnateChoice::Train)]
    {
        let t = talent(&s, id);
        let d = t.decision.unwrap();
        assert_eq!(d.choice, choice);
        assert_eq!(d.before - d.after, d.spent);
        assert!(!d.reason.is_empty() && !d.effect.is_empty());
        assert_eq!(d.rank_before, d.rank_after);
        assert_eq!(t.marks, if choice == InnateChoice::Reserve { 3 } else { 1 });
    }
    assert_eq!(s.character("R02").unwrap().status.max_hp, 13);
    assert_eq!(s.character("R03").unwrap().attributes.will, 3);
    assert_eq!(s.character("R01").unwrap().attributes, before[0].attributes);
    for (current, prev) in s.characters.iter().zip(&before) {
        assert_eq!(current.inborn_talent, prev.inborn_talent);
    }
}

#[test]
fn all_divine_grades_are_reachable_one_at_a_time_and_costs_rise() {
    let templates = start().characters;
    let mut s = start();
    let mut earned = 0;
    let mut spent = 0;
    for (i, rank) in InnateRank::ALL.iter().copied().enumerate() {
        let t = talent(&s, "R02");
        assert_eq!(t.rank, rank);
        if rank == InnateRank::S {
            assert!(t.next_stage().is_none() && !t.can_promote());
            assert!(maingodspace_engine::innate::preview(s.character("R02").unwrap()).unwrap()["next"].is_null());
        } else {
            let next = t.next_stage().unwrap();
            assert_eq!(next.required_clears, (i + 1) as u32);
            assert_eq!(next.cost, [1, 2, 4, 7][i]);
        }
        // 用可核查的真实检定获得表现奖励。
        let mut played = s.clone();
        played.scene_by_character.insert("R02".into(), "守望屋".into());
        let report = run(played, &[("R02", "合上电闸")]);
        assert_eq!(triggered(&report)[0]["rank"], json!(rank));
        gift(&mut s, "R02").used = talent(&report.final_state, "R02").used;
        let mut events = end(&mut s, "world_cleared");
        assert_eq!(talent(&s, "R02").rank, rank);
        assert_eq!(talent(&s, "R02").earned, 4);
        earned += 4;
        assert!(decide(&mut s, &mut events));
        let after = talent(&s, "R02");
        let d = after.decision.as_ref().unwrap();
        if rank != InnateRank::S {
            assert_eq!(d.choice, InnateChoice::Promote);
            assert_eq!(after.rank, rank.next().unwrap());
            assert_eq!(d.spent, [1, 2, 4, 7][i]);
        } else {
            assert_eq!(after.rank, InnateRank::S);
            assert_ne!(d.choice, InnateChoice::Promote);
        }
        spent += d.spent;
        assert_eq!(after.marks, earned - spent);
        let v = maingodspace_engine::innate::project(&s, s.character("R02").unwrap()).unwrap();
        assert_eq!(v["history"][0]["rank"], json!(rank));
        assert_eq!(v["rank"], json!(after.rank));
        s = reload(&s);
        s.reset_for_next_cycle(&templates);
        assert!(talent(&s, "R02").used.is_empty());
    }
}

#[test]
fn six_common_talents_use_their_current_grade_and_only_new_health_is_applied() {
    use maingodspace_engine::combat::character_combat_stats;
    use maingodspace_engine::shop::buy_item;
    let base = start();
    let catalog = base.progression.common.as_ref().unwrap();
    assert_eq!(catalog.talents.len(), 6);
    for def in &catalog.talents {
        let mut s = base.clone();
        gift(&mut s, "R02").rank = InnateRank::S;
        gift(&mut s, "R02").marks = 15;
        let stats = |s: &EngineState, id| character_combat_stats(s, s.character(id).unwrap());
        let before = stats(&s, "R02");
        let ally = stats(&s, "R01");
        let hp = s.character("R02").unwrap().status.max_hp;
        let id = &def.talent_id;
        let entry = s.shop_catalog.items.iter().find(|i| &i.item_id == id).unwrap();
        let d = &def.path[0];
        assert_eq!((entry.max_hp_bonus, entry.armor_bonus, entry.damage_bonus, entry.check_bonus),
            (d.max_hp_bonus, d.armor_bonus, d.damage_bonus, d.check_bonus));
        s.character_mut("R02").unwrap().personal_points = 500;
        let mut events = EventBuilder::default();
        buy_item(&mut s, &mut events, "R02", id, "shop").unwrap();
        assert!(buy_item(&mut s, &mut events, "R02", id, "repeat").is_err());
        let mut old = json!(s.to_snapshot());
        for c in old["characters"].as_array_mut().unwrap() {
            c.as_object_mut().unwrap().remove("personal_talent_ranks");
        }
        s = EngineState::from_snapshot(&serde_json::from_value(old).unwrap(),
            s.constants.clone(), s.rules.clone(), s.world.clone()).unwrap();
        for stage in &def.path {
            let actor = s.character("R02").unwrap();
            assert_eq!(actor.personal_talents, [id.clone()]);
            let hero = stats(&s, "R02");
            let friend = stats(&s, "R01");
            assert_eq!(actor.status.max_hp, hp + stage.max_hp_bonus);
            assert_eq!(actor.status.hp, actor.status.max_hp);
            assert_eq!(hero.attack - before.attack, stage.damage_bonus);
            assert_eq!(hero.defense - before.defense, stage.armor_bonus);
            assert_eq!(hero.check_bonus - before.check_bonus, stage.check_bonus);
            assert_eq!(friend.attack - ally.attack, stage.ally_attack);
            assert_eq!(friend.defense - ally.defense, stage.ally_armor);
            let view = project_ui(&s, &events);
            let p = view.characters.iter().find(|c| c["id"] == "R02").unwrap();
            assert_eq!(p["personal_talent_names"][0], stage.name);
            assert_eq!(p["personal_talent_views"][0]["rank"], json!(stage.rank));
            assert_eq!(p["personal_talent_views"][0]["description"], stage.description);
            assert_eq!(p["personal_talent_views"][0]["next"].is_null(), stage.rank == InnateRank::S);
            if stage.rank == InnateRank::S { break; }
            events = end(&mut s, "world_cleared");
            let points = s.character("R02").unwrap().personal_points;
            assert!(decide(&mut s, &mut events));
            let d = talent(&s, "R02").decision.unwrap();
            assert_eq!(d.talent_id.as_ref(), Some(id), "{id} {d:?}");
            assert_eq!(d.rank_before, stage.rank);
            assert_eq!(d.rank_after, stage.rank.next().unwrap());
            assert_eq!(d.spent, def.path[d.rank_after as usize].cost);
            assert_eq!(points, s.character("R02").unwrap().personal_points);
            assert_eq!(talent(&s, "R02").rank, InnateRank::S);
            let mut copy = reload(&s);
            assert!(!decide(&mut copy, &mut events));
            assert_eq!(copy.characters, s.characters);
            s = reload(&copy);
            s.reset_for_next_cycle(&base.characters);
        }
    }
}

#[test]
fn one_budget_and_one_choice_even_when_two_slots_and_the_divine_gift_qualify() {
    use maingodspace_engine::shop::buy_item;
    let mut s = start();
    s.character_mut("R02").unwrap().personal_points = 500;
    let mut e = EventBuilder::default();
    for id in ["PT_IRON_BONES", "PT_RAGE"] {
        buy_item(&mut s, &mut e, "R02", id, "learn").unwrap();
    }
    assert!(buy_item(&mut s, &mut e, "R02", "PT_HUNTER_EYE", "overflow").is_err());
    let mut log = end(&mut s, "world_cleared");
    let before = s.character("R02").unwrap().personal_points;
    assert!(talent(&s, "R02").can_promote());
    assert!(decide(&mut s, &mut log));
    let t = talent(&s, "R02");
    assert_eq!(t.rank, InnateRank::D);
    let d = t.decision.unwrap();
    assert_eq!(d.talent_id.as_deref(), Some("PT_RAGE"));
    assert_eq!(d.spent, 1);
    assert_eq!(t.marks, 2);
    let c = s.character("R02").unwrap();
    assert_eq!(c.personal_points, before);
    assert_eq!(c.personal_talent_ranks.len(), 1);
    assert_eq!(c.personal_talent_ranks["PT_RAGE"], InnateRank::C);
    assert!(!decide(&mut s, &mut log));
}

#[test]
fn checkpoints_preserve_pending_and_committed_ai_decisions_and_the_next_world() {
    use maingodspace_engine::command::default_script_for_world;
    let dir = Temp::new();
    let world = "无光的灯塔";
    let run = run_world_with_options(RunRequest {
        world_id: world.into(), seed: 5, data_dir: data_dir(),
        clock: Arc::new(VirtualClock::new()), strict: false,
        source: Box::new(default_script_for_world(world)),
    }, RunOptions { save_dir: Some(dir.0.clone()), ..Default::default() }).unwrap();
    assert_eq!(run.final_state.world_ended.as_ref().unwrap().reason, "world_cleared");
    assert!(run.final_state.characters.iter().all(|c| c.innate_talent.as_ref().unwrap().pending()));
    assert!(!run.events.entries.iter().any(|e| e.event_type == "InnateDecision"));
    let load = |id: &str| {
        let lock = data_version_lock(&data_dir(), id).unwrap();
        load_snapshot(&dir.0, &run.final_state.rules, &lock).unwrap().snapshot
    };
    let command = |cmd| apply_progression_command_to_save(&dir.0, &data_dir(), world, &cmd).unwrap();
    let before = load(world);
    assert_eq!(before.characters, run.final_state.characters);
    let outcome = command(ProgressionCommand::ResolveInnateChoices);
    assert!(outcome.accepted);
    let decided = load(world);
    assert_eq!(outcome.details["decisions"].as_object().unwrap().len(), 3);
    for (old, new) in before.characters.iter().zip(&decided.characters) {
        let t = new.innate_talent.as_ref().unwrap();
        let d = t.decision.as_ref().unwrap();
        assert_eq!(old.inborn_talent, new.inborn_talent);
        assert_eq!(old.personal_points, new.personal_points);
        assert_eq!(d.before - d.spent, t.marks);
        assert!(!t.pending());
    }
    assert!(!command(ProgressionCommand::ResolveInnateChoices).accepted);
    assert_eq!(decided, load(world));
    assert!(command(ProgressionCommand::SelectWorld {
        world_id: "闹鬼屋".into(), participant_ids: None,
    }).accepted);
    let next = load("闹鬼屋");
    for (old, new) in decided.characters.iter().zip(&next.characters) {
        let (x, y) = (old.innate_talent.as_ref().unwrap(), new.innate_talent.as_ref().unwrap());
        assert_eq!((x.marks, x.rank, x.clears), (y.marks, y.rank, y.clears));
        assert_eq!(old.inborn_talent, new.inborn_talent);
        assert!(y.used.is_empty() && y.earned == 0 && !y.pending());
    }
}

#[test]
fn guard_heal_and_passive_limits_are_separate_and_never_help_dead_or_remote_actors() {
    use maingodspace_engine::combat::character_combat_stats;
    let mut s = start();
    s.character_mut("R03").unwrap().innate_talent = s.progression.innate.as_ref().unwrap().grant(InnateId::ItShelter);
    gift(&mut s, "R03").rank = InnateRank::S;
    let mut events = EventBuilder::default();
    let armor = |s: &EngineState| character_combat_stats(s, s.character("R01").unwrap()).defense;
    let protected = armor(&s);
    s.apply_effect("damage:2", "R01", &mut events, "blocked");
    assert_eq!(s.character("R01").unwrap().status.hp, 10);
    assert_eq!(talent(&s, "R03").count("滩头", Benefit::Heal), 0);
    s.apply_effect("damage:5", "R01", &mut events, "wound");
    assert_eq!(s.character("R01").unwrap().status.hp, 9);
    assert_eq!(talent(&s, "R03").count("滩头", Benefit::Guard), 2);
    assert_eq!(talent(&s, "R03").count("滩头", Benefit::Heal), 1);
    let mut copy = reload(&s);
    copy.apply_effect("damage:5", "R01", &mut events, "last");
    copy.apply_effect("damage:2", "R01", &mut events, "empty");
    assert_eq!(copy.character("R01").unwrap().status.hp, 5);
    assert_eq!(talent(&copy, "R03").count("滩头", Benefit::Guard), 3);
    for kind in ["remote", "dead", "bench"] {
        let mut denied = s.clone();
        match kind {
            "remote" => { denied.scene_by_character.insert("R03".into(), "守望屋".into()); }
            "dead" => { denied.character_mut("R03").unwrap().alive = false; }
            _ => denied.lineup = vec!["R01".into(), "R02".into()],
        }
        assert_eq!(protected - armor(&denied), 2);
        denied.apply_effect("damage:3", "R01", &mut events, "no-aid");
        assert_eq!(denied.character("R01").unwrap().status.hp, 6);
    }
}

#[test]
fn a_single_use_d_grade_legacy_card_keeps_scene_history_and_restores_the_path() {
    let s = start();
    let mut raw = json!(s.to_snapshot());
    let old = raw["characters"].as_array_mut().unwrap().iter_mut()
        .find(|c| c["id"] == "R01").unwrap();
    let grant = &mut old["innate_talent"];
    grant["def"].as_object_mut().unwrap().remove("path");
    for field in ["rank", "marks", "clears", "earned", "decision", "rallied"] {
        grant.as_object_mut().unwrap().remove(field);
    }
    grant["used"] = json!({
        "滩头": { "round": 1, "target_id": "R01", "action_id": "检查小艇",
                  "amount": 1, "before": 13, "difficulty_target": 14 }
    });
    let snap = serde_json::from_value(raw).unwrap();
    let restored = EngineState::from_snapshot(&snap, s.constants, s.rules, s.world).unwrap();
    let t = talent(&restored, "R01");
    assert_eq!((t.rank, t.marks, t.earned, t.clears, t.pending()), (InnateRank::D, 0, 0, 0, false));
    assert_eq!(t.next_stage().unwrap().name, "明察秋毫");
    assert_eq!(t.count("滩头", Benefit::Check), 1);
    assert!(t.used["滩头"][0].turned_failure());
    assert_eq!(t, talent(&reload(&restored), "R01"));
}

#[test]
fn earlier_preview_prices_and_tiers_cannot_charge_or_skip_a_rank_on_return() {
    let mut s = start();
    s.lineup = vec!["R02".into()];
    let mut log = end(&mut s, "world_cleared");
    let stage = &mut gift(&mut s, "R02").def.path[1];
    stage.rank = InnateRank::S;
    stage.cost = 0;
    let mut restored = reload(&s);
    assert!(decide(&mut restored, &mut log));
    let t = talent(&restored, "R02");
    let d = t.decision.as_ref().unwrap();
    assert_eq!((d.rank_before, d.rank_after, t.rank), (InnateRank::D, InnateRank::C, InnateRank::C));
    assert_eq!((t.stage().unwrap().cost, d.spent, t.marks), (1, 1, 2));
    assert!(!decide(&mut restored, &mut log));
    assert_eq!(t, talent(&restored, "R02"));
}

#[test]
fn unfinished_legacy_recruitment_previews_match_hires_and_preserve_earlier_ownership() {
    let mut s = start();
    let starters = s.characters.clone();
    s.growth.space_level = 2;
    let mut log = EventBuilder::default();
    let recruit = ProgressionCommand::Recruit { tendency: "aggressive".into() };
    assert!(apply_progression_command(&mut s, &mut log, &recruit, "old").accepted);
    s.recruit_candidates[0].inborn_talent = None;
    s.recruit_candidates[0].innate_talent = None;
    s.recruit_candidates[1].inborn_talent = starters[0].inborn_talent.clone();
    let last = s.recruit_candidates[2].clone();
    let mut migrated = reload(&s);
    assert_eq!(migrated.recruit_candidates, reload(&migrated).recruit_candidates);
    assert_eq!(migrated.characters, starters);
    assert_eq!(migrated.recruit_candidates[2], last);
    let ids: BTreeSet<_> = migrated.characters.iter().chain(&migrated.recruit_candidates)
        .map(|c| c.inborn_talent.as_ref().unwrap().talent_id.clone()).collect();
    assert_eq!(ids.len(), 6);
    let first = migrated.recruit_candidates[0].clone();
    assert_eq!(first.innate_talent.as_ref().unwrap().rank, InnateRank::D);
    let hire = ProgressionCommand::HireCandidate { candidate_id: first.id.clone() };
    assert!(apply_progression_command(&mut migrated, &mut log, &hire, "old").accepted);
    migrated.reset_for_next_cycle(&starters);
    let c = migrated.character(&first.id).unwrap();
    assert_eq!(c.inborn_talent, first.inborn_talent);
    assert_eq!(c.innate_talent, first.innate_talent);

    // 早期测试档可能有重名个人天赋。保留当前局和最早持有者，下局只补后加入的人。
    migrated.character_mut(&first.id).unwrap().inborn_talent = starters[0].inborn_talent.clone();
    let mut before = reload(&migrated);
    assert_eq!(before.characters, migrated.characters);
    before.reset_for_next_cycle(&starters);
    assert_eq!(before.characters[0].inborn_talent, starters[0].inborn_talent);
    assert_ne!(before.character(&first.id).unwrap().inborn_talent, starters[0].inborn_talent);
    let fixed = before.characters.clone();
    before.reset_for_next_cycle(&starters);
    assert_eq!(before.characters, fixed);
}

#[test]
fn only_two_gift_paths_allow_fragments_and_a_saved_number_cannot_give_another_actor_access() {
    let mut s = start();
    let catalog = s.progression.innate.as_ref().unwrap().clone();
    let mut enabled = 0;
    assert_eq!(catalog.talents.len(), 30);
    for def in &catalog.talents {
        let hears = matches!(def.talent_id, InnateId::ItLookout | InnateId::ItComposure);
        for stage in &def.path {
            let expected = if !hears { 0 } else if matches!(stage.rank, InnateRank::A | InnateRank::S) { 2 } else { 1 };
            let mut grant = catalog.grant(def.talent_id).unwrap();
            grant.rank = stage.rank;
            assert_eq!(stage.whispers, expected);
            assert_eq!(grant.whisper_limit(), expected);
            assert_eq!(stage.description.contains("片语"), hears);
            if hears {
                enabled += 1;
                assert!(stage.description.contains("同场他人公开发言或完成可见检定后"));
                assert!(stage.description.contains(&format!("仅自己可闻，每个剧本最多 {expected} 次")));
            }
            grant.def.path[stage.rank as usize].whispers = 99;
            assert_eq!(grant.whisper_limit(), expected);
        }
    }
    assert_eq!(enabled, 10);
    let mut spoofed = json!(catalog);
    spoofed["talents"][0]["path"][0]["whispers"] = json!(1);
    assert!(InnateCatalog::parse(&spoofed.to_string()).is_err());

    s.character_mut("R02").unwrap().innate_talent = catalog.grant(InnateId::ItComposure);
    gift(&mut s, "R02").rank = InnateRank::A;
    gift(&mut s, "R02").marks = 6;
    let mut old = json!(s.to_snapshot());
    for c in old["characters"].as_array_mut().unwrap() {
        for stage in c["innate_talent"]["def"]["path"].as_array_mut().unwrap() {
            stage.as_object_mut().unwrap().remove("whispers");
        }
    }
    let snap = serde_json::from_value(old).unwrap();
    let restored = EngineState::from_snapshot(&snap, s.constants, s.rules, s.world).unwrap();
    let t = talent(&restored, "R02");
    assert_eq!((t.rank, t.marks, t.whisper_limit()), (InnateRank::A, 6, 2));
    assert_eq!(t.stage().unwrap().whispers, 2);
    assert_eq!(talent(&restored, "R01").whisper_limit(), 0);
    let card = maingodspace_engine::innate::project(&restored, restored.character("R02").unwrap()).unwrap();
    assert_eq!(card["whispers"], 2);
    assert!(card["history"].as_array().unwrap().is_empty());
}

#[test]
fn a_live_check_only_delivers_the_short_impression_to_its_owner_across_a_disk_restart() {
    use maingodspace_engine::insight::heard;
    for id in [InnateId::ItLookout, InnateId::ItComposure] {
        let mut s = start();
        s.character_mut("R03").unwrap().innate_talent = s.progression.innate.as_ref().unwrap().grant(id);
        let other = s.character_mut("R01").unwrap();
        other.current_goal = "不应听见的真实目标".into();
        other.motivation = "不应听见的身份".into();
        other.memories.push(json!("不应听见的私下约定"));
        let secret = "不应听见";
        let dir = Temp::new();
        snapshot_at_resolve(&mut s, &dir.0, &[("R01", "检查小艇")]);
        let run = resume(&dir.0, None);
        let lock = data_version_lock(&data_dir(), &s.world.world_id).unwrap();
        let snap = load_snapshot(&dir.0, &s.rules, &lock).unwrap().snapshot;
        let resumed = EngineState::from_snapshot(&snap, s.constants, s.rules, s.world).unwrap();
        let fragments = heard(&resumed, "R03");
        assert_eq!(fragments, heard(&run.final_state, "R03"));
        assert_eq!(fragments.len(), 1);
        assert!(heard(&resumed, "R01").is_empty());
        assert!(heard(&resumed, "R02").is_empty());
        assert!(!fragments[0].contains(secret));
        let word = fragments[0].split('「').nth(1).unwrap().split('」').next().unwrap();
        assert!((1..=8).contains(&word.chars().count()));
        assert!(!run.events.to_jsonl().contains(word));
        assert!(!run.events.review_jsonl().contains(word));
        assert!(!json!(project_ui(&resumed, &run.events)).to_string().contains(word));
        let note = run.events.entries.iter().find(|e| e.payload["kind"] == "fleeting_impression").unwrap();
        assert_eq!(note.visibility, "private");
        assert_eq!(note.actor_id.as_deref(), Some("R03"));
        assert!(validate_event(note).is_empty());
        assert!(!run.events.entries_for_role("R02").contains(&note));
    }
}
