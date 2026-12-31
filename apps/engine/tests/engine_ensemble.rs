//! 正式剧情的路径回归。所有行动和干预由 Engine 结算，无 API、无正式存档。
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;

use maingodspace_core::schema::load_data_dir;
use maingodspace_core::progression::generate_recruit_candidates;
use maingodspace_engine::{
    apply_player_command, compute_settlement, project_ui, run_world_with_options,
    command::{default_script_for_world, CallType, DecisionSource, RoleContext, ScriptPayload},
    events::EventBuilder, keeper::{context_for, load_keeper_catalog},
    persistence::{data_version_lock, save_snapshot}, progression::load_progression_config,
    schedule::VirtualClock, state::EngineState,
    CommandStatus, PlayerCommand, PlayerCommandSink, RunOptions, RunReport, RunRequest,
};
use serde_json::json;

const SNOW: &str = "雪线来电";
const PAPER: &str = "纸人开席";
const RING: &str = "锈海擂台";
const HOTEL: &str = "零点退房";
const SCHOOL: &str = "请勿替人答到";
const GAME: &str = "存档点失火了";
const FILM: &str = "替身先杀青";
const METRO: &str = "沉城第九站";
const STORIES: [&str; 8] = [SNOW, PAPER, RING, HOTEL, SCHOOL, GAME, FILM, METRO];
const ALL: &[&str] = &["R01", "R02", "R03"];

fn data() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data")
}

fn request(world: &str, seed: u64, clock: Arc<VirtualClock>) -> RunRequest {
    RunRequest {
        world_id: world.into(), seed, data_dir: data(),
        source: Box::new(default_script_for_world(world)), strict: true, clock,
    }
}

fn rewrite(scene: &str, fact: &str, value: &str) -> PlayerCommand {
    PlayerCommand::RewriteFact {
        scene_id: scene.into(), fact_id: fact.into(), new_value: json!(value),
    }
}

#[derive(Default)]
struct Audience {
    round: u32,
    plan: Vec<(u32, PlayerCommand)>,
    stop: Option<u32>,
    reading_clock: Option<Arc<VirtualClock>>,
}

impl PlayerCommandSink for Audience {
    fn before_round_end(&mut self) {
        self.round += 1;
        // 只限制测试，断路时给出失败，避免超时挂死 CI。
        assert!(self.round < 55, "没有走到结局，请检查动作和旁白的触发条件");
        if let Some(clock) = &self.reading_clock { clock.advance_ms(120_000); }
    }

    fn next_command(&mut self) -> Option<PlayerCommand> {
        self.plan.iter().position(|(n, _)| *n == self.round)
            .map(|i| self.plan.remove(i).1)
    }

    fn should_suspend(&mut self) -> bool { self.stop == Some(self.round) }
}

type Cue<'a> = (u32, &'a str, &'a str, &'a str);

fn play(world: &str, seed: u64, team: &[&str], cues: &[Cue<'_>]) -> RunReport {
    play_with_plan(world, seed, team,
        cues.iter().map(|&(r, s, f, v)| (r, rewrite(s, f, v))).collect())
}

fn play_with_plan(world: &str, seed: u64, team: &[&str], plan: Vec<(u32, PlayerCommand)>) -> RunReport {
    let count = plan.len();
    let label = format!("{world} seed={seed} {team:?} {plan:?}");
    let clock = Arc::new(VirtualClock::new());
    let sink = Audience {
        plan,
        reading_clock: Some(clock.clone()), ..Default::default()
    };
    let report = run_world_with_options(request(world, seed, clock), RunOptions {
        initial_lineup: Some(team.iter().map(|id| id.to_string()).collect()),
        player_commands: Some(Box::new(sink)), ..Default::default()
    }).unwrap();
    let state = &report.final_state;
    let events = &report.events.entries;
    assert_eq!(report.cancelled_requests, 0, "每回合阅读两分钟不应耗尽下一回合的时间 {label}");
    assert_eq!(state.interventions_used as usize, count, "{label}");
    assert!(events.iter().all(|e| !e.event_type.ends_with("Rejected")), "{label}");
    assert_eq!(events.iter().filter(|e| e.event_type=="WorldEnded").count(), 1, "{label}");
    assert_eq!(events.iter().filter(|e| e.event_type=="PersonalPointsAwarded").count(), team.len());
    assert!(events.iter().filter(|e| matches!(e.event_type.as_str(), "CommunicationSent" | "ActionSubmitted"))
        .all(|e| team.contains(&e.actor_id.as_deref().unwrap())), "未出战的人不应表演 {label}");
    let shots: Vec<_> = events.iter().filter(|e| e.event_type == "KeeperBeatPlayed").collect();
    assert_eq!(shots.len(), state.keeper_fired.len());
    assert_eq!(shots.len(), state.keeper_fired.iter().collect::<BTreeSet<_>>().len(), "不重复播报 {label}");
    assert!(!events.iter().any(|e| e.event_type=="KeeperBeatRejected"));
    assert_eq!(state.world_ended.as_ref().unwrap().reason, "world_cleared", "{label}");
    for o in state.world.objectives.iter().filter(|o| !o.hidden) {
        assert!(state.objectives_completed.contains(&o.objective_id), "{label} {o:?}");
    }
    assert_eq!(shots.iter().filter(|e| e.payload["title"].as_str().unwrap().starts_with("终幕")).count(), 1);
    assert_eq!(shots.last().unwrap().round_id, state.round, "交卷前必须播出尾声 {label}");
    report
}

#[test]
fn every_lineup_and_multiple_seeds_finish_without_help() {
    for world in STORIES {
        let mut failed_checks = 0;
        let mut endings = BTreeSet::new();
        for mask in 1..8 {
            let team: Vec<_> = ALL.iter().enumerate()
                .filter_map(|(i, &r)| (mask & (1 << i) != 0).then_some(r)).collect();
            for seed in [1, 5, 16, 17] {
                let report = play(world, seed, &team, &[]);
                check_speech(&report);
                assert_eq!(report.final_state.keeper_fired.len(), report.final_state.round as usize);
                failed_checks += report.events.entries.iter()
                    .filter(|e| e.event_type == "CheckResolved" && e.payload["success"]==false).count();
                endings.insert(ending(&report).to_owned());
            }
        }
        assert!(failed_checks > 0 && endings.len() > 1, "应覆盖失败和自然分歧 {world}");
    }
}

/// 只测进入场景后的自动推进。人数准入属于选本逻辑，已经开局的队伍可能减员。
/// 用程序实际生成的人物卡写一份独立快照，绝不假借 R01/R02/R03 的身份。
fn check_new_recruits(w: &str) {
    let cfg = load_progression_config(&data()).unwrap();
    let mut cases = match w {
        HOTEL => vec![(1, 17, false), (2, 5, false), (3, 5, false)],
        SCHOOL | GAME | FILM => vec![(2, 16, false), (4, 1, true)],
        METRO => vec![(1, 17, false), (4, 4, false), (6, 9, false), (6, 2, true)],
        _ => vec![(1, 17, false), (2, 16, false), (3, 5, false),
            (4, 4, false), (4, 1, true)],
    };
    if w == RING {
        cases.extend([(5, 9, false), (5, 2, true)]);
    }
    for (size, seed, mixed) in cases {
        let d = load_data_dir(&data()).unwrap();
        let world = d.worlds.into_iter().find(|world| world.world_id == w).unwrap();
        let mut cast = if mixed { d.characters } else { Vec::new() };
        for i in cast.len()..size {
            let ids = cast.iter().map(|c| c.id.clone()).collect();
            let kind = ["cautious", "aggressive", "empathetic"][i % 3];
            let card = generate_recruit_candidates(&cfg, kind, seed, 1, i as u64 + 1, &ids)
                .unwrap().remove(0);
            assert!(!ALL.contains(&card.id.as_str()));
            cast.push(card);
        }
        let mut scene = EngineState::new(d.constants, d.rules, world, cast);
        scene.growth.space_level = (size as u32).saturating_sub(2).max(2);
        scene.seed = seed;
        scene.scenarios_played.push(w.into());
        let dir = std::env::temp_dir().join(format!("mgs_rec_{}_{}_{}",
            std::process::id(), size,
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir(&dir).unwrap();
        let lock = data_version_lock(&data(), w).unwrap();
        save_snapshot(&dir, &scene.to_snapshot(), &scene.rules, &lock).unwrap();
        let run = run_world_with_options(request(w, seed, Arc::new(VirtualClock::new())), RunOptions {
            resume: true, save_dir: Some(dir.clone()),
            player_commands: Some(Box::new(Audience::default())), ..Default::default()
        });
        std::fs::remove_dir_all(&dir).unwrap();
        let report = run.unwrap();
        let label = format!("{w} x{size} mixed={mixed}");
        let state = &report.final_state;
        assert_eq!(state.world_ended.as_ref().unwrap().reason, "world_cleared", "{label}");
        assert_eq!(state.interventions_used, 0);
        assert_eq!(state.lineup, scene.lineup);
        assert_eq!(report.rejected_actions, 0, "{label}");
        let events = &report.events.entries;
        assert_eq!(events.iter().filter(|e| e.event_type=="WorldEnded").count(), 1);
        let actors: BTreeSet<_> = events.iter().filter(|e| e.event_type=="ActionSubmitted")
            .map(|e| e.actor_id.as_deref().unwrap()).collect();
        assert_eq!(actors, scene.lineup.iter().map(String::as_str).collect(), "{label}");
        let mut lines = BTreeSet::new();
        for e in events.iter().filter(|e| e.event_type=="CommunicationSent") {
            assert!(scene.lineup.contains(e.actor_id.as_ref().unwrap()), "{label}");
            assert!(lines.insert((e.round_id, e.payload["body"].as_str().unwrap())), "{label}");
        }
        assert!(!lines.is_empty(), "整队新人也应该说话 {label}");
        check_speech(&report);
    }
}

#[test]
fn new_recruits_snow() { check_new_recruits(SNOW); }

#[test]
fn new_recruits_paper() { check_new_recruits(PAPER); }

#[test]
fn new_recruits_ring() { check_new_recruits(RING); }

#[test]
fn new_recruits_rules() { check_new_recruits(HOTEL); check_new_recruits(SCHOOL); }

#[test]
fn new_recruits_other_worlds() { check_new_recruits(GAME); check_new_recruits(FILM); }

#[test]
fn new_recruits_long_expedition() { check_new_recruits(METRO); }

fn check_speech(report: &RunReport) {
    let state = &report.final_state;
    let story = &state.keeper_catalog.worlds[&state.world.world_id];
    let mut lines = std::collections::BTreeMap::new();
    let mut beats = std::collections::BTreeMap::new();
    let mut exchanges = 0;
    for e in &report.events.entries {
        let r = e.round_id;
        if e.event_type == "KeeperBeatPlayed" {
            let id = e.payload["beat_id"].as_str().unwrap();
            let b = story.beats.iter().find(|b| b.beat_id == id).unwrap();
            assert!(beats.insert(r, b).is_none());
            if let Some(npc) = &b.npc {
                let shown = e.payload["npc_line"].as_str().unwrap();
                assert_eq!(e.payload["npc_name"], npc.name);
                let text = e.payload["narration"].as_str().unwrap();
                assert_eq!(text.matches(shown).count(), 1);
                assert!(e.payload.get("replies").is_none());
                for alt in &npc.replies {
                    if shown != alt.line { assert!(!text.contains(&alt.line)); }
                }
            }
        }
        if e.event_type != "CommunicationSent" { continue; }
        assert!(beats.contains_key(&r), "先听主持，再开口");
        assert_eq!(e.payload["kind"], "public");
        let speaker = state.character(e.actor_id.as_deref().unwrap()).unwrap();
        let body = e.payload["body"].as_str().unwrap();
        assert!(lines.insert(r, (speaker, body)).is_none(), "并发频道不演先问后答");
        for c in state.characters.iter().filter(|c| !state.in_lineup(&c.id)) {
            assert!(!body.starts_with(&format!("{}，", c.name)), "点到未出战角色 {body}");
        }
    }
    for (r, b) in &beats {
        let Some(q) = &b.exchange else { continue };
        let (asker, line) = lines[r];
        if state.lineup.len() == 1 {
            assert_eq!(line, b.dialogue.values().next().unwrap(), "独行台词不能点名队友");
            continue;
        }
        let next = r + 1;
        let (listener, reply) = lines[&next];
        let expected = &q.answers[&beats[&next].beat_id];
        assert_ne!(asker.id, listener.id);
        let name = |id: &str, text: &str| {
            if state.active_characters().filter(|c| c.name == text).count() == 1 {
                return text.to_string();
            }
            let slot = state.lineup.iter().position(|s| s == id).unwrap() + 1;
            format!("{slot}号位的{text}")
        };
        assert_eq!(line, format!("{}，{}", name(&listener.id, &listener.name), q.ask));
        assert_eq!(reply, format!("{}，{}", name(&asker.id, &asker.name), expected));
        exchanges += 1;
    }
    if state.lineup.len() >= 2 { assert!(exchanges >= 1); }
}

#[test]
fn replies_require_the_actual_public_question_and_present_speakers() {
    let d = load_data_dir(&data()).unwrap();
    let w = d.worlds.into_iter().find(|w| w.world_id == SNOW).unwrap();
    let mut s = EngineState::new(d.constants, d.rules, w, d.characters);
    s.keeper_catalog = load_keeper_catalog(&data()).unwrap();
    s.round = 2;
    let early = &s.keeper_catalog.worlds[SNOW].beats;
    let question = early[0].exchange.as_ref().unwrap().ask.clone();
    let answer = early[0].exchange.as_ref().unwrap().answers[&early[1].beat_id].clone();
    let alone = early[1].dialogue["R01"].clone();
    let ask = |s: &EngineState, visibility, kind: &str, body: &str, anchored: bool| {
        let mut events = EventBuilder::default();
        for (i, b) in s.keeper_catalog.worlds[SNOW].beats.iter().take(2).enumerate() {
            let narration = if anchored || i == 0 { b.fallback_narration.as_str() } else { "风雪未停。" };
            events.push("KeeperBeatPlayed", Some("keeper"), None,
                json!({"beat_id":b.beat_id,"narration":narration}),
                "public", "program", i as u32 + 1, "cue", 1);
            if i == 0 {
                events.push("CommunicationSent", Some("R03"), None,
                    json!({"kind":kind,"body":body}), visibility, "ai_intent", 1, "say", 1);
            }
        }
        let ctx = RoleContext::from_events(s, "R01", CallType::Communication, 0, events.current_cycle());
        match default_script_for_world(SNOW).decide(&ctx).unwrap() {
            ScriptPayload::Communication(c) => c.body,
            ScriptPayload::Skip => String::new(),
            _ => unreachable!(),
        }
    };
    let q = format!("沈九，{question}");
    assert_eq!(ask(&s, "public", "public", &q, true), format!("阿岚，{answer}"));
    assert_eq!(ask(&s, "public", "private", &q, true), alone);
    assert_eq!(ask(&s, "private", "public", &q, true), alone);
    assert_eq!(ask(&s, "public", "public", "别的话", true), alone);
    assert_eq!(ask(&s, "public", "public", &q, false), "");
    s.character_mut("R03").unwrap().alive = false;
    assert_eq!(ask(&s, "public", "public", &q, true), alone);
}

fn ending(report: &RunReport) -> &str {
    report.events.entries.iter().filter(|e| e.event_type == "KeeperBeatPlayed")
        .find_map(|e| e.payload["title"].as_str()?.strip_prefix("终幕 · ")).unwrap()
}

#[test]
fn classic_scripts_have_a_single_coda_before_settlement_and_no_extra_turn() {
    for (world, seed, team, round, scene, fact, new_value, normal, altered) in [
        ("无光的灯塔", 1, ALL, 1, "滩头", "潮位", json!(1), "交给我", "接我"),
        ("无光的灯塔", 5, ALL, 1, "滩头", "潮位", json!(1), "风里的一双手", "五下"),
        ("闹鬼屋", 1, &ALL[..2], 7, "地窖", "仪式已封", json!(true), "伞带了吗", "伞里下雨"),
        ("闹鬼屋", 2, &ALL[1..], 9, "地窖", "仪式已封", json!(true), "无人签收", "搬家"),
    ] {
        let command = PlayerCommand::RewriteFact {
            scene_id: scene.into(), fact_id: fact.into(), new_value,
        };
        for (plan, expected) in [(vec![], normal), (vec![(round, command)], altered)] {
            let report = play_with_plan(world, seed, team, plan);
            assert_eq!(ending(&report), expected);
            let events = &report.events.entries;
            let end = events.iter().position(|e| e.event_type == "WorldEnded").unwrap();
            let coda = &events[end-1];
            assert_eq!(coda.event_type, "KeeperBeatPlayed");
            assert_eq!(coda.round_id, events[end].round_id);
            assert!(coda.payload["title"].as_str().unwrap().starts_with("终幕 · "));
            assert!(events[..end-1].iter().any(|e| e.payload["npc_name"].is_string()));
        }
    }
}

#[test]
fn twelve_distinct_epilogues_and_real_tradeoffs() {
    let cases: &[(&str, u64, &[&str], &[Cue<'_>], &str)] = &[
        (SNOW, 1, ALL, &[], "口红借条"),
        (SNOW, 1, ALL, &[(10, "制动廊", "回车闸", "回送空厢")], "临时车票"),
        (SNOW, 15, ALL, &[], "左手代签"),
        (SNOW, 17, &["R03"], &[], "无人接听"),
        (PAPER, 1, ALL, &[], "小东家"),
        (PAPER, 1, ALL, &[(10, "花桥", "剪刀尖", "指向红鞋")], "不放桂花"),
        (PAPER, 1, ALL, &[(10, "花桥", "剪刀尖", "指向白鞋")], "布底鞋"),
        (PAPER, 16, ALL, &[(10, "花桥", "剪刀尖", "挑新郎结")], "劫亲人的饭钱"),
        (RING, 1, ALL, &[], "一条船"),
        (RING, 1, ALL, &[(10, "授奖台", "验牌槽", "短工七号")], "七号靠岸"),
        (RING, 1, ALL, &[(4, "中场台", "供电拨杆", "接通吊车")], "无声的游行"),
        (RING, 4, ALL, &[(10, "授奖台", "验牌槽", "第三拖轮")], "还差七盏"),
    ];
    for &(w, seed, team, cues, expected) in cases {
        let actual = play(w, seed, team, cues);
        assert_eq!(ending(&actual), expected, "{w} {seed} {cues:?}");
    }
    let save = play(SNOW, 17, &["R03"],
        &[(4,"救援台","绞盘挂钩","先提检修篮"),(10,"制动廊","回车闸","锁死")]);
    assert_eq!(ending(&save), "口红借条");
    assert_eq!(compute_settlement(&save.final_state).grade, "S");
    let find = play(PAPER, 16, ALL, &[(4, "许家后厨", "茶壶嘴", "矮桌")]);
    assert_eq!(ending(&find), "小东家");
    let fight = play(RING, 1, ALL, &[]);
    let lift = play(RING, 1, ALL, &[(4,"中场台","供电拨杆","接通吊车")]);
    let hits = |r: &RunReport| r.events.entries.iter().any(|e| e.event_type=="EnemyDamaged"
        && e.payload["enemy_id"]=="锈海八足");
    assert!(hits(&fight) && !hits(&lift));
}

fn testimony<'a>(report: &'a RunReport, beat: &str, name: &str) -> &'a str {
    let p = &report.events.entries.iter().find(|e| e.event_type == "KeeperBeatPlayed"
        && e.payload["beat_id"] == beat).unwrap().payload;
    assert_eq!(p["npc_name"], name);
    p["npc_line"].as_str().unwrap()
}

#[test]
fn checkout_pair_speaks_only_after_the_evidence_is_in_view() {
    let team = &ALL[..2];
    let r = play(HOTEL, 5, team, &[]);
    check_speech(&r);
    let events = &r.events.entries;
    let text = |round, kind: &str, field: &str| {
        let event = events.iter().find(|e| e.round_id == round && e.event_type == kind).unwrap();
        event.payload[field].as_str().unwrap().to_owned()
    };
    let narration = |n| text(n, "KeeperBeatPlayed", "narration");
    let line = |n| text(n, "CommunicationSent", "body");
    assert!(narration(1).contains("方糖") && narration(1).contains("缺口"));
    assert!(narration(1).contains("白联出门") && !narration(1).contains("黄联出门"));
    assert!(line(1).starts_with("大孟，") && line(1).contains("盯镜子"));
    assert!(narration(2).contains("秒针") && narration(2).contains("黄联出门"));
    assert!(line(2).starts_with("沈九，") && line(2).contains("一圈"));
    assert!(narration(3).contains("铜章") && narration(4).contains("正联"));
    assert!(narration(6).contains("工牌") && line(6).contains("工牌"));
    assert!(!line(8).contains("于灯") && narration(9).contains("经手人") && line(9).contains("于灯"));
    assert!(line(11).contains("递单") && line(12).contains("真钥匙"));
    assert!(narration(2).contains("六点叫早") && narration(15).contains("十七号房"));
    assert_eq!(r.final_state.round, 15);
    assert_eq!(ending(&r), "长途电话");
    let alternate = play(HOTEL, 5, team, &[(4, "送洗口", "试纸夹", "试黄联")]);
    check_speech(&alternate);
    let reply = alternate.events.entries.iter()
        .find(|e| e.round_id == 6 && e.event_type == "CommunicationSent").unwrap();
    assert!(reply.payload["body"].as_str().unwrap().contains("回筒"));
    assert_eq!(ending(&alternate), "早点两份");
}

#[test]
fn checkout_both_last_chances_have_the_announced_costs() {
    let team = &ALL[..2];
    for (trial, choice, expected, injury) in [
        (false, "签白联", "一夜", 3),
        (false, "两联包钥匙", "十八厘米", 4),
        (true, "只交黄联", "长途电话", 0),
        (true, "两联包钥匙", "早点两份", 0),
    ] {
        let mut plan = vec![];
        if trial { plan.push((4, "送洗口", "试纸夹", "试黄联")); }
        plan.push((11, "旋转门", "递单缝", choice));
        let report = play(HOTEL, 5, team, &plan);
        check_speech(&report);
        assert_eq!(ending(&report), expected);
        let damage: u64 = report.events.entries.iter()
            .filter(|e| e.round_id >= 12 && e.event_type == "DamageApplied")
            .map(|e| e.payload["amount"].as_u64().unwrap()).sum();
        assert_eq!(damage, injury);
        assert_eq!(report.final_state.objectives_completed.iter().any(|id| id == "O04"),
            expected == "早点两份");
    }
}

#[test]
fn checkout_late_orders_neither_rebill_nor_change_the_result() {
    // Audience 在当回合动作已经结完之后下令。第 5、12 回合末都已太迟。
    let plan = vec![
        (5, rewrite("送洗口", "试纸夹", "试黄联")),
        (12, rewrite("旋转门", "递单缝", "签白联")),
    ];
    let r = run_world_with_options(request(HOTEL, 5, Arc::new(VirtualClock::new())),
        RunOptions {
            initial_lineup: Some(vec!["R01".into(), "R02".into()]),
            player_commands: Some(Box::new(Audience {plan, ..Default::default()})),
            ..Default::default()
        }).unwrap();
    let rejected: Vec<_> = r.events.entries.iter().filter(|e| {
        e.event_type == "ActionRejected" && e.payload["stage"] == "intervention"
    }).map(|e| e.round_id).collect();
    assert_eq!(rejected, [5, 12]);
    assert_eq!(r.final_state.interventions_used, 0);
    assert_eq!(r.final_state.treasury.run_spent, 0);
    assert_eq!(ending(&r), "长途电话");
}

#[test]
fn rules_are_testable_and_false_advice_has_a_price() {
    let white = play(HOTEL, 5, ALL, &[]);
    let yellow = play(HOTEL, 5, ALL, &[(4, "送洗口", "试纸夹", "试黄联")]);
    let false_key = play(HOTEL, 5, ALL, &[(11, "旋转门", "递单缝", "两联包钥匙")]);
    let cover = play(HOTEL, 5, ALL, &[(11, "旋转门", "递单缝", "签白联")]);
    assert!(testimony(&white, "旅_值夜人", "于灯").contains("白联是给人的"));
    assert!(testimony(&yellow, "旅_值夜人", "于灯").contains("钥匙"));
    assert_eq!(ending(&white), "长途电话");
    assert_eq!(ending(&yellow), "早点两份");
    assert_eq!(ending(&false_key), "十八厘米");
    assert_eq!(ending(&cover), "一夜");
    let standard = play(SCHOOL, 1, ALL, &[]);
    let tested = play(SCHOOL, 1, ALL, &[(4, "听写角", "监听插头", "粉笔轨")]);
    let lost = play(SCHOOL, 1, ALL, &[(12, "毕业课", "签退红笔", "替葛琴答到")]);
    assert_ne!(testimony(&standard, "课_饭票", "乔砚"), testimony(&tested, "课_饭票", "乔砚"));
    assert_eq!(ending(&standard), "优秀班长");
    assert_eq!(ending(&tested), "从乔念起");
    assert_eq!(ending(&lost), "旁听证");
    assert!(lost.events.entries.iter().all(|e| e.round_id < 14 || e.event_type != "CommunicationSent"));
    for bad in [&cover, &false_key, &lost] {
        assert!(bad.events.entries.iter().any(|e| e.event_type == "DamageApplied"));
    }
    for r in [&white, &yellow, &standard, &tested, &lost] { check_speech(r); }
}

#[test]
fn travel_worlds_change_the_rules_of_fighting_and_credits() {
    let pot = play(GAME, 1, ALL, &[]);
    let cart = play(GAME, 1, ALL, &[(4, "一格市集", "空装备栏", "装上推车")]);
    let hits = |r: &RunReport| r.events.entries.iter().any(|e| e.event_type == "EnemyDamaged");
    assert!(hits(&pot) && !hits(&cart));
    assert_ne!(testimony(&pot, "格_再来", "茶勺"), testimony(&cart, "格_再来", "茶勺"));
    let register = play(GAME, 5, &ALL[..1], &[
        (4, "一格市集", "空装备栏", "装上推车"), (11, "地图边缘", "存档指针", "写进村民栏"),
    ]);
    assert_eq!(ending(&register), "头一次认识");
    let film = play(FILM, 16, ALL, &[]);
    let proof = play(FILM, 16, ALL, &[(4, "轨道机位", "摄影机朝向", "反拍导演")]);
    let single = play(FILM, 1, ALL, &[(11, "杀青席", "最后一条", "一镜到底")]);
    let face = play(FILM, 1, ALL, &[
        (4, "轨道机位", "摄影机朝向", "给严禾正脸"), (11, "杀青席", "最后一条", "一镜到底"),
    ]);
    assert_eq!(ending(&film), "穿帮");
    assert_eq!(ending(&proof), "主演严禾");
    assert_eq!(ending(&single), "听得见");
    assert_eq!(ending(&face), "路人甲乙丙丁");
    assert!(testimony(&proof, "片_替", "曹隽").contains("别洗那卷"));
    assert!(!testimony(&film, "片_替", "曹隽").contains("别洗那卷"));
    for r in [&cart, &register, &film, &proof, &single, &face] { check_speech(r); }
}

#[test]
fn metro_four_decisions_six_endings_and_one_dangerous_override() {
    let well = (5, "断口车门", "搭板方向", "先接检修井");
    let deal = (11, "救援总机", "总机插线", "只接曲伯年");
    let leave = (19, "折返岔口", "回车指示", "先送这批人");
    let viaduct = (29, "脱钩台", "尾车去向", "整列上高架");
    for (plan, end) in [
        (vec![], "有站可停"), (vec![deal], "误报站名"), (vec![viaduct], "屋顶开市"),
        (vec![leave], "下水的六十张票"), (vec![well, leave], "第三十六声"),
        (vec![leave, viaduct], "还有灯"),
    ] {
        let r = play(METRO, 1, ALL, &plan);
        assert_eq!(ending(&r), end);
        assert!((25..=40).contains(&r.final_state.round));
        assert_eq!(r.final_state.keeper_fired.contains(&"沉_私线".into()), plan.contains(&deal));
        assert_eq!(r.final_state.keeper_fired.contains(&"沉_公放".into()), !plan.contains(&deal));
        check_speech(&r);
    }
    let sink = Audience { plan: vec![(30, rewrite("脱钩台", "尾车去向", "一定要分车"))],
        ..Default::default() };
    let r = run_world_with_options(request(METRO, 1, Arc::new(VirtualClock::new())),
        RunOptions { initial_lineup: Some(vec!["R01".into()]), player_commands: Some(Box::new(sink)),
            ..Default::default() }).unwrap();
    assert_eq!(r.final_state.interventions_used, 1);
    assert_eq!(r.final_state.world_ended.unwrap().reason, "all_dead");
    assert!(!r.events.entries.iter().any(|e| e.event_type == "KeeperBeatPlayed"
        && e.payload["title"].as_str().unwrap().starts_with("终幕")));
}

#[test]
fn late_or_duplicate_rewrites_are_free_and_control_disappears() {
    let d = load_data_dir(&data()).unwrap();
    let w = d.worlds.into_iter().find(|w| w.name == SNOW).unwrap();
    let mut state = EngineState::new(d.constants, d.rules, w, d.characters);
    state.keeper_catalog = load_keeper_catalog(&data()).unwrap();
    let mut events = EventBuilder::default();
    let cmd = rewrite("救援台", "绞盘挂钩", "先提检修篮");
    assert_eq!(apply_player_command(&mut state, &mut events, &cmd, "early").status, CommandStatus::Rejected);
    assert_eq!(state.treasury.run_spent, 0);
    state.scene_by_character.insert("R01".into(), "救援台".into());
    assert_eq!(project_ui(&state, &events).editable_facts.len(), 1);
    assert_eq!(apply_player_command(&mut state, &mut events, &cmd, "valid").status, CommandStatus::Applied);
    assert_eq!(apply_player_command(&mut state, &mut events, &cmd, "duplicate").status, CommandStatus::Rejected);
    assert!(state.apply_effect("gain_clue:绞盘已动", "R01", &mut events, "turn").is_empty());
    assert!(project_ui(&state, &events).editable_facts.is_empty());
    let late = rewrite("救援台", "绞盘挂钩", "先收客厢");
    assert_eq!(apply_player_command(&mut state, &mut events, &late, "late").status, CommandStatus::Rejected);
    assert_eq!(state.interventions_used, 1);
    assert_eq!(state.treasury.run_spent, state.constants.interventions.rewrite_fact);
}

#[test]
fn suspended_branch_restores_cues_and_does_not_replay_the_decision() {
    let dir = std::env::temp_dir().join(format!("mgs_ensemble_{}_{}", std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    std::fs::create_dir(&dir).unwrap();
    let run = |resume, plan, stop| run_world_with_options(
        request(PAPER, 16, Arc::new(VirtualClock::new())),
        RunOptions { resume, save_dir: Some(dir.clone()),
            player_commands: Some(Box::new(Audience { plan, stop, ..Default::default() })),
            ..Default::default()
        }).unwrap();
    let paused = run(false, vec![(4, rewrite("许家后厨","茶壶嘴","矮桌"))], Some(7));
    assert!(paused.final_state.world_ended.is_none());
    let done = run(true, vec![], None);
    let reference = play(PAPER, 16, ALL, &[(4,"许家后厨","茶壶嘴","矮桌")]);
    assert_eq!(ending(&done), "小东家");
    assert_eq!(done.final_state.keeper_fired, reference.final_state.keeper_fired);
    assert_eq!(done.final_state.clues, reference.final_state.clues);
    assert_eq!(done.final_state.interventions_used, 1);
    assert_eq!(done.events.entries.iter().filter(|e| e.event_type == "WorldEnded").count(), 1);
    assert_eq!(done.events.entries.iter().filter(|e| e.event_type == "KeeperBeatPlayed").count(),
        done.final_state.keeper_fired.len());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn no_endings_in_the_opening_and_no_global_save_lock() {
    let catalog = load_keeper_catalog(&data()).unwrap();
    for w in STORIES {
        let d = load_data_dir(&data()).unwrap();
        let world = d.worlds.into_iter().find(|world| world.world_id == w).unwrap();
        let mut state = EngineState::new(d.constants, d.rules, world, d.characters);
        state.keeper_catalog = catalog.clone();
        let reveal = context_for(&state).unwrap();
        assert_eq!(reveal.candidates.len(), 1);
        let public = serde_json::to_string(&reveal).unwrap();
        for beat in &catalog.worlds[w].beats {
            if let Some(person) = &beat.npc {
                for reply in &person.replies { assert!(!public.contains(&reply.line)); }
            }
            if let Some(exchange) = &beat.exchange {
                assert!(!public.contains(&exchange.ask));
                for reply in exchange.answers.values() { assert!(!public.contains(reply)); }
            }
        }
        let view = project_ui(&state, &EventBuilder::default());
        assert_eq!(view.public_objectives.len(), 3);
        assert!(view.editable_facts.is_empty());
        for finale in catalog.worlds[w].beats.iter().filter(|b| b.title.starts_with("终幕")) {
            assert!(!public.contains(&finale.beat_id));
            assert!(!public.contains(&finale.fallback_narration));
        }
    }
    for old in ["无光的灯塔","闹鬼屋"] {
        let lock = data_version_lock(&data(), old).unwrap();
        let hashes = lock["data_hashes"].as_object().unwrap();
        assert!(hashes.contains_key(&format!("worlds/{old}.json")));
        assert!(!hashes.contains_key("keeper.json") && !hashes.contains_key("combat.json"));
        for w in STORIES {
            assert!(!hashes.contains_key(&format!("worlds/{w}.json")));
        }
    }
}

#[test]
fn reunion_belongs_to_the_current_team_and_is_not_a_keeper_spoiler() {
    use maingodspace_engine::keeper::apply_choice;
    for (world, clue) in [(SNOW, "值班簿已交回"), (PAPER, "喜席已撤"), (RING, "船票已交")] {
        let d = load_data_dir(&data()).unwrap();
        let w = d.worlds.into_iter().find(|w| w.world_id == world).unwrap();
        let mut base = EngineState::new(d.constants, d.rules, w, d.characters);
        base.keeper_catalog = load_keeper_catalog(&data()).unwrap();
        let text = base.keeper_catalog.worlds[world].beats.iter()
            .find_map(|b| b.reunion.as_ref()).unwrap().text.clone();
        base.round = 20;
        base.clues.get_mut("R01").unwrap().push(clue.into());
        let others: Vec<_> = [SNOW, PAPER, RING].into_iter().filter(|w| *w != world).collect();
        for order in [[others[0], others[1]], [others[1], others[0]]] {
            for count in 0..=2 {
                let mut s = base.clone();
                s.scenarios_played = order[..count].iter().map(|id| id.to_string()).collect();
                s.scenarios_played.push(world.into());
                let ctx = context_for(&s).unwrap();
                assert_eq!(ctx.candidates.len(), 1);
                assert!(!ctx.candidates[0].instruction.contains(&text));
                let mut events = EventBuilder::default();
                assert!(apply_choice(&mut s, &mut events, &ctx, Ok(None), "reunion"));
                let narration = events.entries[0].payload["narration"].as_str().unwrap();
                assert_eq!(narration.contains(&text), count == 2);
                assert!(context_for(&s).is_none());
            }
        }
    }
}
