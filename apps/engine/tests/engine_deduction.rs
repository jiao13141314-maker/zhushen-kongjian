//! 《雾钟公馆》端到端断网回归。写盘只用本进程独享的临时目录。
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use maingodspace_core::{
    progression::generate_recruit_candidates,
    schema::{load_data_dir, validate_event},
};
use maingodspace_engine::{
    apply_player_command, command::{DecisionSource, RoleContext, ScriptPayload},
    deduction::{project, step}, events::EventBuilder, persistence::{data_version_lock, save_snapshot},
    progression::load_progression_config, project_ui, run_world_with_options, schedule::VirtualClock,
    state::EngineState, CommandOutcome, CommandStatus, PlayerCommand, PlayerCommandSink,
    RunOptions, RunReport, RunRequest,
};
use serde_json::{json, Value};

const WORLD: &str = "雾钟公馆";
const ROOM: &str = "听证厅";
fn data() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data") }

fn cast(size: usize, seed: u64) -> EngineState {
    static TEMPLATES: OnceLock<Vec<EngineState>> = OnceLock::new();
    let templates = TEMPLATES.get_or_init(|| {
        let d = load_data_dir(&data()).unwrap();
        let cfg = load_progression_config(&data()).unwrap();
        let world = d.worlds.into_iter().find(|w| w.world_id == WORLD).unwrap();
        let mut crew = d.characters;
        (3..=5).map(|n| {
            if n > 3 {
                let ids = crew.iter().map(|c| c.id.clone()).collect();
                let kind = if n == 4 { "empathetic" } else { "aggressive" };
                let recruit = generate_recruit_candidates(&cfg, kind, 1209, 1, n as u64, &ids).unwrap().remove(0);
                crew.push(recruit);
            }
            let mut state = EngineState::new(d.constants.clone(), d.rules.clone(), world.clone(), crew.clone());
            state.progression = cfg.clone();
            state.growth.space_level = 3;
            state.scenarios_played.push(WORLD.into());
            state
        }).collect()
    });
    let mut state = templates[size - 3].clone();
    state.seed = seed;
    state
}

fn tick(s: &mut EngineState, e: &mut EventBuilder) {
    let phase = s.phase;
    step(s, e).unwrap();
    assert_eq!(s.phase, phase);
    assert!(s.world_ended.is_none(), "剧本不自行锁存或结算");
    assert!(s.round < 70, "听证未收束，seed={} 座次={:?}", s.seed, s.lineup);
}

fn run_steps(mut s: EngineState) -> (EngineState, EventBuilder) {
    let mut e = EventBuilder::default();
    loop {
        tick(&mut s, &mut e);
        if s.decide_world_end().is_some() { return (s, e) }
        s.round += 1;
    }
}

fn rewrite(s: &mut EngineState, e: &mut EventBuilder, key: &str, value: &str) -> CommandOutcome {
    apply_player_command(s, e, &PlayerCommand::RewriteFact {
        scene_id: ROOM.into(), fact_id: key.into(), new_value: json!(value),
    }, "fog-test")
}

#[test]
fn seeded_lineups_reach_both_endings_and_use_real_evidence_and_legal_votes() {
    let mut ties = 0;
    let mut final_ties = 0;
    let mut forged = 0;
    let mut real = 0;
    let mut bluffs = 0;
    let mut genuine = 0;
    let mut npc_ballots = 0;
    let count = std::env::var("MGS_FOG_SWEEP_SEEDS").ok()
        .and_then(|s| s.parse::<u64>().ok()).unwrap_or(32).max(32);
    for size in 3..=5 {
        let mut wins = BTreeMap::new();
        let mut maximum = 0;
        let mut most_days = 0;
        let mut first_nights = BTreeSet::new();
        for seed in 0..count {
            let start = cast(size, seed);
            let original = start.characters.clone();
            let (s, e) = run_steps(start);
            let (reason, _) = s.decide_world_end().unwrap();
            let view = project(&s);
            let players = view["players"].as_array().unwrap();
            let total = if size == 3 { 7 } else { 8 };
            assert_eq!(players.len(), total);
            assert_eq!(players.iter().filter(|p| p["npc"] == true).count(), total - size);
            assert_eq!(players.iter().filter(|p| p["role"] == "剪声人").count(), 2);
            assert!(players.iter().all(|p| p["role"].is_string()));
            let living = players.iter().filter(|p| p["alive"] == true).count();
            let enemies = players.iter().filter(|p| p["role"] == "剪声人" && p["alive"] == true).count();
            match reason.as_str() {
                "world_cleared" => {
                    assert_eq!(enemies, 0);
                    assert_eq!(view["winner"], "守钟方");
                    assert!(s.objectives_completed.iter().any(|o| o == "O02"));
                    assert!(!s.objectives_impossible);
                }
                "world_failed" => {
                    assert!(enemies * 2 >= living);
                    assert_eq!(view["winner"], "剪声方");
                    assert!(s.objectives_impossible);
                }
                _ => panic!("非阵营结束 {reason}"),
            }
            *wins.entry(reason).or_insert(0_usize) += 1;
            assert_eq!(original, s.characters, "失声不能改本体状态");
            let t = &s.scenario_state["table"];
            maximum = maximum.max(s.round);
            most_days = most_days.max(t["day"].as_u64().unwrap());
            first_nights.insert(t["attacked"][0].as_u64().unwrap());
            for trace in t["traces"].as_array().unwrap() {
                let i = trace["seat"].as_u64().unwrap() as usize;
                if players[i]["role"] == "剪声人" { real += 1 } else { forged += 1 }
            }
            for claim in t["claims"].as_array().unwrap() {
                if claim["kind"] != "Dark" && claim["kind"] != "Clear" { continue }
                let i = claim["actor"].as_u64().unwrap() as usize;
                let j = claim["about"].as_u64().unwrap() as usize;
                if players[i]["role"] == "验音师" {
                    genuine += 1;
                    assert_eq!(players[j]["role"] == "剪声人", claim["kind"] == "Dark");
                } else {
                    assert_eq!(players[i]["role"], "剪声人");
                    bluffs += 1;
                }
            }
            let mut tied = BTreeSet::new();
            for poll in t["polls"].as_array().unwrap() {
                let votes = poll["votes"].as_array().unwrap();
                let mut scores = vec![0; total];
                for (i, v) in votes.iter().enumerate() {
                    let Some(x) = v.as_u64().map(|k| k as usize) else { continue };
                    assert_ne!(x, i);
                    if poll["runoff"] == true { assert!(tied.contains(&x)) }
                    if players[i]["npc"] == true { npc_ballots += 1 }
                    scores[x] += 1;
                }
                let win = *scores.iter().max().unwrap();
                assert!(win > 0);
                tied = poll["leaders"].as_array().unwrap().iter()
                    .map(|i| i.as_u64().unwrap() as usize).collect();
                assert_eq!(tied, (0..total).filter(|&i| scores[i] == win).collect());
                if tied.len() > 1 {
                    if poll["runoff"] == true { final_ties += 1 } else { ties += 1 }
                }
            }
            assert!(e.entries.iter().any(|event| event.event_type == "CommunicationSent"
                && players.iter().any(|p| p["npc"] == true && p["id"] == event.actor_id.as_deref().unwrap())));
        }
        eprintln!("雾钟公馆 {size}人 {count}局 {wins:?} 最长{maximum}回合 {most_days}天 首夜目标{}种", first_nights.len());
        assert_eq!(wins.len(), 2, "身份与票型必须影响胜负");
        assert!(first_nights.len() >= 4);
    }
    eprintln!("首轮平票{ties} 再平{final_ties} 伪蜡印{forged} 真蜡印{real} 冒认{bluffs} 真验词{genuine} NPC投票{npc_ballots}");
    assert!(ties > 0 && real > 0 && forged > 0 && bluffs > 0 && genuine > 0 && npc_ballots > 0);
}

#[test]
fn sealed_night_and_private_notes_never_reach_the_match_view_or_log() {
    let mut s = cast(5, 789);
    let mut e = EventBuilder::default();
    assert!(project(&s).is_null());
    let mut voices = BTreeSet::new();
    let mut last_guard: Option<u64> = None;
    loop {
        let at = e.entries.len();
        tick(&mut s, &mut e);
        let view = project(&s);
        let snap = s.scenario_state.clone();
        let public = project_ui(&s, &e);
        assert_eq!(public.match_view, view);
        assert_eq!(view["mode"], "deduction");
        for field in ["minds", "notes", "attacker", "partner", "authentic", "salt", "last_ward"] {
            assert!(!view.to_string().contains(&format!("\"{field}\"")));
        }
        let players = view["players"].as_array().unwrap();
        let table = &snap["table"];
        for (i, p) in players.iter().enumerate() {
            if view["winner"].is_null() {
                assert_eq!(p["role"].is_string(), table["seats"][i]["shown"].is_string());
                if p["alive"] == true { assert!(p.get("role").is_none()) }
            }
        }
        let night = &snap["night"];
        if !night.is_null() {
            let attacker = night["attacker"].as_u64().unwrap() as usize;
            let victim = night["victim"].as_u64().unwrap() as usize;
            assert_eq!(snap["minds"][attacker]["role"], "Cutter");
            assert_ne!(snap["minds"][victim]["role"], "Cutter");
            assert!(players[attacker]["alive"] == true && players[victim]["alive"] == true);
            if let Some(w) = night["ward"].as_u64() {
                assert_ne!(Some(w), last_guard);
                last_guard = Some(w);
            }
            // 仅更改密封种子，整张公开投影逐字不变。
            s.scenario_state["minds"][0]["salt"] = json!(u64::MAX);
            assert_eq!(project(&s), view);
            s.scenario_state = snap.clone();
        }
        for event in &e.entries[at..] {
            assert_eq!(event.visibility, "public");
            assert!(validate_event(event).is_empty());
            if event.event_type == "CommunicationSent" {
                let id = event.actor_id.as_deref().unwrap();
                assert!(players.iter().any(|p| p["id"] == id && p["alive"] == true));
                voices.insert(id.to_owned());
            }
        }
        let len = e.entries.len();
        tick(&mut s, &mut e);
        assert_eq!(s.scenario_state, snap);
        assert_eq!(e.entries.len(), len, "同回合恢复不可重发证词或重放夜袭");
        if s.decide_world_end().is_some() { break }
        s.round += 1;
    }
    assert_eq!(voices.len(), 8);
    let log = e.to_jsonl();
    for key in ["partner", "night", "notes", "attacker", "minds", "last_ward"] {
        assert!(!log.contains(&format!("\"{key}\"")));
    }
}

#[test]
fn paid_light_can_save_a_night_or_a_ballot_without_spending_twice() {
    let mut guarded = false;
    let mut rescued = false;
    for seed in 0..64 {
        let mut s = cast(3, seed);
        let mut e = EventBuilder::default();
        tick(&mut s, &mut e);
        s.round += 1;
        tick(&mut s, &mut e);
        let before = s.treasury.vault_balance;
        let price = s.constants.interventions.rewrite_fact;
        let plan = &s.scenario_state["night"];
        let protected = plan["victim"] == plan["ward"];
        let victim = plan["victim"].as_u64().unwrap() as usize;
        let mut reference = s.clone();
        reference.round += 1;
        tick(&mut reference, &mut EventBuilder::default());
        assert_eq!(project(&reference)["players"][victim]["alive"], protected);
        assert_eq!(rewrite(&mut s, &mut e, "回声灯", "护下次夜袭").status, CommandStatus::Applied);
        s.round += 1;
        tick(&mut s, &mut e);
        assert_eq!(project(&s)["players"][victim]["alive"], true);
        if protected {
            guarded = true;
            assert_eq!(s.fact_value(ROOM, "回声灯").unwrap(), "护下次夜袭");
        } else {
            rescued = true;
            assert_eq!(s.fact_value(ROOM, "回声灯").unwrap(), "熄灭");
        }
        assert_eq!(s.treasury.vault_balance, before - price);
        assert_eq!(s.treasury.run_spent, price);
        assert_eq!(s.interventions_used, 1);
        if guarded && rescued { break }
    }
    assert!(guarded && rescued);
    let mut s = cast(4, 5);
    let mut e = EventBuilder::default();
    while s.scenario_state["next"] != "Verdict" {
        tick(&mut s, &mut e);
        s.round += 1;
    }
    let target = s.scenario_state["nominee"].as_u64().unwrap() as usize;
    let mut without_light = s.clone();
    tick(&mut without_light, &mut EventBuilder::default());
    assert_eq!(project(&without_light)["players"][target]["alive"], false);
    assert_eq!(rewrite(&mut s, &mut e, "回声灯", "护下次放逐").status, CommandStatus::Applied);
    tick(&mut s, &mut e);
    let view = project(&s);
    assert_eq!(view["players"][target]["alive"], true);
    assert!(view["players"][target].get("role").is_none());
    assert_eq!(s.fact_value(ROOM, "回声灯").unwrap(), "熄灭");
    assert_eq!(s.interventions_used, 1);
    assert_eq!(e.entries.iter().filter(|v| v.event_type == "InterventionUsed").count(), 1);
    s.round += 1;
    let (end, _) = run_steps(s);
    assert!(end.decide_world_end().is_some());
}

#[test]
fn oracle_verifies_exactly_one_unconfirmed_trace_or_claim_and_changes_real_votes() {
    for (mode, field, source) in [("复核蜡印","authentic","traces"), ("复核验词","verified","claims")] {
        let mut outcomes = BTreeSet::new();
        let mut changed = false;
        for seed in 0..48 {
            let start = cast(3, seed);
            let mut aided = start.clone();
            let mut e = EventBuilder::default();
            let invalid = rewrite(&mut aided, &mut e, "原声针", "展示全部身份");
            assert_eq!(invalid.status, CommandStatus::Rejected);
            assert_eq!(aided.interventions_used, 0);
            assert_eq!(rewrite(&mut aided, &mut e, "原声针", mode).status, CommandStatus::Applied);
            let (aided, _) = run_steps(aided);
            let table = &aided.scenario_state["table"];
            let checked: Vec<_> = table[source].as_array().unwrap().iter().filter(|v| v[field].is_boolean()).collect();
            assert!(checked.len() <= 1);
            if let Some(x) = checked.first() {
                assert_eq!(aided.fact_value(ROOM, "原声针").unwrap(), "收起");
                let i = x[if source == "traces" { "seat" } else { "about" }].as_u64().unwrap() as usize;
                let dark = aided.scenario_state["minds"][i]["role"] == "Cutter";
                let truth = if source == "traces" { dark } else { (x["kind"] == "Dark") == dark };
                assert_eq!(x[field], truth);
                outcomes.insert(truth);
                let (plain, _) = run_steps(start);
                changed |= table["polls"] != plain.scenario_state["table"]["polls"];
            } else {
                assert_eq!(aided.fact_value(ROOM, "原声针").unwrap(), mode);
            }
            assert_eq!(aided.interventions_used, 1);
            if outcomes.len() == 2 && changed { break }
        }
        assert_eq!(outcomes.len(), 2, "{mode}");
        assert!(changed, "公证结果要真正影响住客推理和票型");
    }
}

struct SealedSource;
impl DecisionSource for SealedSource {
    fn decide(&mut self, _: &RoleContext<'_>) -> Result<ScriptPayload, String> {
        panic!("听证桌不能通过普通角色网关发送身份和夜间决定")
    }
}

struct PauseAfter { rounds: u32, stop: Option<u32> }

impl PlayerCommandSink for PauseAfter {
    fn before_round_end(&mut self) {
        self.rounds += 1;
        assert!(self.rounds <= 70);
    }
    fn should_suspend(&mut self) -> bool { self.stop == Some(self.rounds) }
    fn next_command(&mut self) -> Option<PlayerCommand> { None }
}

fn run(seed: u64, dir: Option<PathBuf>, resume: bool, stop: Option<u32>) -> RunReport {
    run_world_with_options(RunRequest {
        world_id: WORLD.into(), seed, data_dir: data(), clock: Arc::new(VirtualClock::new()),
        source: Box::new(SealedSource), strict: true,
    }, RunOptions {
        save_dir: dir, resume,
        player_commands: Some(Box::new(PauseAfter { rounds: 0, stop })),
        ..Default::default()
    }).unwrap()
}

fn scratch(tag: &str) -> PathBuf {
    let suffix = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("mgs-fog-{tag}-{}-{suffix}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    dir
}

#[test]
fn real_turn_loop_restores_a_sealed_night_and_never_redraws_roles_or_replays_statements() {
    let seed = 9;
    let regular = run(seed, None, false, None);
    let dir = scratch("night");
    let pause = run(seed, Some(dir.clone()), false, Some(2));
    assert!(pause.final_state.world_ended.is_none());
    assert_eq!(pause.final_state.scenario_state["next"], "Dawn");
    assert!(pause.final_state.scenario_state["night"].is_object());
    // 新的启动参数不应改变已落盘种子。
    let resumed = run(1234567, Some(dir.clone()), true, None);
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(regular.final_state.scenario_state, resumed.final_state.scenario_state);
    assert_eq!(regular.final_state.objectives_completed, resumed.final_state.objectives_completed);
    assert_eq!(regular.final_state.world_ended, resumed.final_state.world_ended);
    let transcript = |r: &RunReport| -> Vec<_> {
        r.events.entries.iter().filter(|e| matches!(e.event_type.as_str(), "KeeperBeatPlayed" | "CommunicationSent"))
            .map(|e| (e.round_id, e.actor_id.clone(), e.payload.clone())).collect()
    };
    assert_eq!(transcript(&regular), transcript(&resumed));
    assert_eq!(resumed.events.entries.iter().filter(|e| e.event_type == "WorldEnded").count(), 1);
    assert_eq!(resumed.final_state.request_attempts, 0);
    assert!(resumed.final_state.settlement_paid);
    assert_eq!(project_ui(&resumed.final_state, &resumed.events).match_view, project(&regular.final_state));
}

#[test]
fn snapshot_after_recruitment_and_paid_protection_preserves_eight_seats_and_one_bill() {
    let mut s = cast(5, 31);
    let mut events = EventBuilder::default();
    let ids: Vec<_> = s.characters.iter().map(|c| c.id.clone()).collect();
    s.set_lineup(ids.clone()).unwrap();
    tick(&mut s, &mut events);
    s.round += 1;
    tick(&mut s, &mut events);
    assert_eq!(rewrite(&mut s, &mut events, "回声灯", "护下次夜袭").status, CommandStatus::Applied);
    s.round += 1;
    let (reference, _) = run_steps(s.clone());
    let dir = scratch("recruits");
    let lock = data_version_lock(&data(), WORLD).unwrap();
    save_snapshot(&dir, &s.to_snapshot(), &s.rules, &lock).unwrap();
    let report = run(0, Some(dir.clone()), true, None);
    std::fs::remove_dir_all(dir).unwrap();
    let result = report.final_state;
    assert_eq!(result.scenario_state, reference.scenario_state);
    assert_eq!(result.treasury.run_spent, s.constants.interventions.rewrite_fact);
    assert_eq!(result.interventions_used, 1);
    assert_eq!(result.lineup, ids);
    let p = project(&result);
    assert_eq!(p["players"].as_array().unwrap().len(), 8);
    assert_eq!(p["players"].as_array().unwrap().iter().filter(|g| g["npc"] == true).count(), 3);
}

#[test]
fn invalid_roster_or_corrupt_record_does_not_deal_a_new_hand() {
    let mut s = cast(3, 1);
    let mut e = EventBuilder::default();
    assert!(s.set_lineup(vec!["R01".into(), "R02".into()]).is_err());
    s.characters[2].alive = false;
    assert!(step(&mut s, &mut e).is_err());
    assert!(s.scenario_state.is_null() && e.entries.is_empty());
    s.characters[2].alive = true;
    tick(&mut s, &mut e);
    s.round += 1;
    s.scenario_state["minds"][0]["role"] = Value::from("wrong");
    let before = s.scenario_state.clone();
    let len = e.entries.len();
    assert!(step(&mut s, &mut e).is_err());
    assert!(project(&s).is_null());
    assert_eq!(s.scenario_state, before);
    assert_eq!(e.entries.len(), len);
}

#[test]
fn paired_seeds_measure_the_effect_of_intervening_before_first_night() {
    let choices = [
        ("原声针", "复核蜡印"), ("原声针", "复核验词"),
        ("回声灯", "护下次夜袭"), ("回声灯", "护下次放逐"),
    ];
    let count = std::env::var("MGS_FOG_COMPARE_SEEDS").ok()
        .and_then(|s| s.parse::<u64>().ok()).unwrap_or(8).max(8);
    let mut changed = [false; 4];
    for size in 3..=5 {
        let mut baseline = 0;
        let mut results = [(0, 0, 0, 0); 4];
        for seed in 0..count {
            let start = cast(size, seed);
            let (plain, log) = run_steps(start.clone());
            if size == 3 && std::env::var("MGS_FOG_SAMPLE").ok() == Some(seed.to_string()) {
                for entry in log.entries {
                    if let Some(text) = entry.payload["narration"].as_str().or_else(|| entry.payload["body"].as_str()) {
                        eprintln!("R{} {} {text}", entry.round_id, entry.actor_id.as_deref().unwrap_or(""));
                    }
                }
            }
            let win = !plain.objectives_impossible;
            if win { baseline += 1 }
            for (index, &(key, option)) in choices.iter().enumerate() {
                let mut s = start.clone();
                let receipt = rewrite(&mut s, &mut EventBuilder::default(), key, option);
                assert_eq!(receipt.status, CommandStatus::Applied);
                let (s, _) = run_steps(s);
                let aided = !s.objectives_impossible;
                let (wins, helped, hurt, pending) = &mut results[index];
                if aided { *wins += 1 }
                if !win && aided { *helped += 1 }
                if win && !aided { *hurt += 1 }
                if s.fact_value(ROOM, key).unwrap() == option { *pending += 1 }
                changed[index] |= plain.scenario_state["table"]["polls"] != s.scenario_state["table"]["polls"];
                assert_eq!(s.treasury.run_spent, s.constants.interventions.rewrite_fact);
                assert_eq!(s.interventions_used, 1);
            }
        }
        eprintln!("配对 {size}人 {count}局 无干预胜{baseline}，各选项（胜、逆转、反败、未触发）{results:?}");
    }
    assert!(changed.into_iter().all(|v| v));
}

#[test]
fn every_public_ballot_names_an_active_unique_seat_and_second_ties_follow_the_announced_dial() {
    let mut first_ties = 0;
    let mut repeat_ties = 0;
    for size in [3, 5] {
        for seed in 0..32 {
            let mut s = cast(size, seed);
            if size == 5 {
                s.characters[3].name = "司雨".into();
                s.characters[4].name = "司雨".into();
            }
            let mut events = EventBuilder::default();
            let mut first_attacker = None;
            loop {
                let previous = s.scenario_state["next"].as_str().unwrap_or("Opening").to_owned();
                let at = events.entries.len();
                tick(&mut s, &mut events);
                let t = &s.scenario_state["table"];
                let view = project(&s);
                let players = view["players"].as_array().unwrap();
                let names: BTreeSet<_> = players.iter().map(|p| p["name"].as_str().unwrap()).collect();
                assert_eq!(names.len(), players.len());
                if previous == "Night" && t["day"] == 1 {
                    first_attacker = s.scenario_state["night"]["attacker"].as_u64();
                    assert!(view.get("echo_seats").is_none());
                }
                if previous == "Dawn" && t["day"] == 1 {
                    if size == 3 {
                        let echo = view["echo_seats"].as_array().unwrap();
                        assert_eq!(echo.len(), 3);
                        assert!(echo.contains(&players[first_attacker.unwrap() as usize]["id"]));
                    } else { assert!(view.get("echo_seats").is_none()) }
                }
                if previous == "Opening" || previous == "Statements" {
                    let mut spoken = BTreeSet::new();
                    for event in events.entries[at..].iter().filter(|e| e.event_type == "CommunicationSent") {
                        let text = event.payload["body"].as_str().unwrap();
                        assert!(spoken.insert(text), "同一轮发言不应逐字重复，{size}人种子{seed} {text}");
                    }
                    assert_eq!(spoken.len(), players.iter().filter(|p| p["alive"] == true).count());
                }
                if previous == "Ballot" || previous == "Runoff" {
                    let polls = t["polls"].as_array().unwrap();
                    let poll = polls.last().unwrap();
                    let leaders = poll["leaders"].as_array().unwrap();
                    let active = players.iter().filter(|p| p["alive"] == true).count();
                    for (i, player) in players.iter().enumerate() {
                        let voting = if previous == "Runoff" {
                            let old = polls[polls.len()-2]["leaders"].as_array().unwrap();
                            player["alive"] == true && (old.len() == active || !old.contains(&json!(i)))
                        } else { player["alive"] == true };
                        assert_eq!(player.get("vote").is_some(), voting);
                        if voting {
                            let target = poll["votes"][i].as_u64().unwrap() as usize;
                            assert_eq!(players[target]["alive"], true);
                            assert_eq!(player["vote"], players[target]["id"]);
                            assert_ne!(player["vote"], player["id"]);
                        }
                    }
                    if leaders.len() > 1 && previous == "Ballot" {
                        first_ties += 1;
                        assert_eq!(s.scenario_state["next"], "Runoff");
                    } else {
                        if leaders.len() > 1 { repeat_ties += 1 }
                        let dial = t["dial"].as_u64().unwrap() as usize;
                        let expected = (0..players.len()).map(|offset| (dial + offset) % players.len())
                            .find(|i| leaders.contains(&json!(i))).unwrap();
                        assert_eq!(s.scenario_state["nominee"], expected);
                        assert_eq!(s.scenario_state["next"], "Verdict");
                    }
                }
                if s.decide_world_end().is_some() {
                    let spent = s.treasury.run_spent;
                    assert_eq!(rewrite(&mut s, &mut events, "回声灯", "护下次放逐").status, CommandStatus::Rejected);
                    assert_eq!(s.treasury.run_spent, spent);
                    break;
                }
                s.round += 1;
            }
        }
    }
    assert!(first_ties > 0 && repeat_ties > 0);
}

#[test]
fn changing_one_private_notebook_can_change_only_its_owners_sealed_vote() {
    let mut changed = BTreeSet::new();
    for seed in 0..64 {
        let mut s = cast(4, seed);
        let mut e = EventBuilder::default();
        while s.scenario_state["next"] != "Ballot" {
            tick(&mut s, &mut e);
            s.round += 1;
        }
        let mut full = s.clone();
        tick(&mut full, &mut EventBuilder::default());
        let full_votes = full.scenario_state["table"]["polls"][0]["votes"].as_array().unwrap();
        for (i, mind) in s.scenario_state["minds"].as_array().unwrap().iter().enumerate() {
            if full_votes[i].is_null() || mind["notes"].as_array().unwrap().is_empty() { continue }
            // 只遮掉这一席的私人观察，保持实际阵营、已公开证词、质询、投票规则都相同。
            let mut masked = s.clone();
            masked.scenario_state["minds"][i]["notes"] = json!([]);
            assert_eq!(project(&masked), project(&s));
            tick(&mut masked, &mut EventBuilder::default());
            let masked_votes = masked.scenario_state["table"]["polls"][0]["votes"].as_array().unwrap();
            for j in 0..full_votes.len() {
                if i != j {
                    assert_eq!(full_votes[j], masked_votes[j], "第{j}席不应看见第{i}席的私人手记");
                } else if full_votes[i] != masked_votes[i] {
                    changed.insert(mind["role"].as_str().unwrap().to_string());
                }
            }
        }
        if changed.len() == 2 { break }
    }
    assert!(changed.contains("Auditor") && changed.contains("Witness"), "{changed:?}");
}

#[test]
fn a_complete_tie_gives_everyone_a_second_vote_and_never_opens_a_third_poll() {
    let mut s = cast(3, 8);
    let mut e = EventBuilder::default();
    while s.scenario_state["table"]["polls"].as_array().is_none_or(|p| p.is_empty()) {
        tick(&mut s, &mut e);
        s.round += 1;
    }
    // 构造罕见但合法的全员各得一票。测试之后仍由真实角色自主申辩并重新选人。
    let t = &mut s.scenario_state["table"];
    let seated = t["seats"].as_array().unwrap();
    let mut order: Vec<_> = (0..seated.len()).filter(|&i| seated[i]["alive"] == true).collect();
    let dial = t["dial"].as_u64().unwrap() as usize;
    order.sort_by_key(|&i| (seated.len() + i - dial) % seated.len());
    let mut votes = vec![Value::Null; seated.len()];
    for (k, &i) in order.iter().enumerate() {
        votes[i] = json!(order[(k+1) % order.len()]);
        t["seats"][i]["vote"] = votes[i].clone();
    }
    t["polls"][0]["votes"] = json!(votes);
    t["polls"][0]["leaders"] = json!(order);
    s.scenario_state["nominee"] = Value::Null;
    s.scenario_state["next"] = json!("Runoff");
    tick(&mut s, &mut e);
    let t = &s.scenario_state["table"];
    assert_eq!(t["polls"].as_array().unwrap().len(), 2);
    let retry = &t["polls"][1];
    assert_eq!(retry["runoff"], true);
    for i in order {
        let v = retry["votes"][i].as_u64().unwrap() as usize;
        assert_ne!(v, i);
        assert_eq!(t["seats"][v]["alive"], true);
    }
    assert_eq!(s.scenario_state["next"], "Verdict");
    assert_eq!(s.scenario_state["nominee"], retry["leaders"][0]);
}

#[test]
fn fully_recruited_cast_with_identical_names_keeps_reserves_off_the_table_and_out_of_evidence() {
    let template = cast(3, 81);
    let mut cards = template.characters.clone();
    let mut recruits = vec![];
    for index in 0..5 {
        let existing = cards.iter().map(|c| c.id.clone()).collect();
        let mut c = generate_recruit_candidates(&template.progression, "aggressive", 81, 1, 401 + index,
            &existing).unwrap().remove(0);
        c.name = "海员".into();
        recruits.push(c.id.clone());
        cards.push(c);
    }
    for n in 3..=5 {
        let mut base = EngineState::new(template.constants.clone(), template.rules.clone(),
            template.world.clone(), cards.clone());
        base.progression = template.progression.clone();
        base.growth.space_level = 5;
        base.set_lineup(recruits[..n].to_vec()).unwrap();
        let mut victory = false;
        for seed in 0..24 {
            let mut start = base.clone();
            start.seed = seed;
            let (s, log) = run_steps(start);
            let view = project(&s);
            let people = view["players"].as_array().unwrap();
            let active: Vec<_> = people.iter().filter(|p| p["npc"] == false)
                .map(|p| p["id"].as_str().unwrap()).collect();
            assert_eq!(active, recruits[..n]);
            assert_eq!(people.iter().map(|g| g["name"].as_str().unwrap()).collect::<BTreeSet<_>>().len(), people.len());
            for bench in cards.iter().filter(|c| !s.in_lineup(&c.id)) {
                assert!(s.clues[&bench.id].is_empty());
                assert!(!log.entries.iter().any(|e| e.actor_id.as_ref() == Some(&bench.id)));
            }
            if !s.objectives_impossible {
                victory = true;
                assert!(s.clues[&recruits[0]].iter().any(|c| c == "公馆胜印"));
                break;
            }
        }
        assert!(victory, "全员招募的 {n} 人阵容也应能胜出");
    }
}

#[test]
fn a_hearing_pairs_questions_and_answers_in_public_order_and_clears_stale_speech() {
    let mut seen=BTreeSet::new();
    let mut pairs=0;
    for seed in 0..96 {
        let mut s=cast(3+seed as usize%3,seed);
        let mut e=EventBuilder::default();
        loop {
            let start=e.entries.len();
            let stage=s.scenario_state["next"].as_str().unwrap_or("Opening").to_string();
            tick(&mut s,&mut e);
            let view=project(&s);
            let players=view["players"].as_array().unwrap();
            let lines:Vec<_>=e.entries[start..].iter().filter(|x|x.event_type=="CommunicationSent").collect();
            assert_eq!(players.iter().filter(|p|p.get("speech").is_some()).count(),lines.len(),"{stage}");
            for (index,line) in lines.iter().enumerate() {
                assert_eq!(line.payload["speech_order"],index+1);
                let player=players.iter().find(|p|p["id"]==line.actor_id.as_deref().unwrap()).unwrap();
                assert_eq!(player["speech"],line.payload["body"]);
                assert_eq!(player["speech_order"],index+1);
                assert!(line.target_id.is_none());
            }
            if stage=="Hearing" {
                assert_eq!(lines.len()%2,0);
                for pair in lines.chunks_exact(2) {
                    let (q,a)=(pair[0],pair[1]);
                    pairs+=1;
                    assert_eq!(q.payload["dialogue_kind"],"question");
                    assert_eq!(a.payload["dialogue_kind"],"answer");
                    assert_eq!(a.parent_event_id.as_ref(),Some(&q.event_id));
                    for (line,to) in [(q,a),(a,q)] {
                        assert_eq!(line.payload["addressed_to"],to.actor_id.as_deref().unwrap());
                        assert!(line.payload["body"].as_str().unwrap().starts_with(
                            &format!("{}，",to.payload["name"].as_str().unwrap())));
                    }
                    let question=q.payload["body"].as_str().unwrap();
                    let answer=a.payload["body"].as_str().unwrap();
                    assert!(question.ends_with('？') && !answer.ends_with('？'));
                    for (topic,response) in [("脚步","认不出"),("很静","不敢保证"),("铃纹","愿意"),
                        ("敢让原声针","敢。"),("愿意拿原声针","愿意")] {
                        if question.contains(topic) {
                            assert!(answer.contains(response),"{question} {answer}");
                            seen.insert(topic);
                        }
                    }
                }
            }
            if s.decide_world_end().is_some() { break }
            s.round+=1;
        }
    }
    assert!(pairs>200 && seen.len()==5,"{pairs} {seen:?}");
    eprintln!("实测{pairs}组当庭问答，抽检{}种明确语义。",seen.len());
}
