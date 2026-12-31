//! 走桌面端同一条批量提交、纠错和本地接管路径，传输全部为内存桩，不连接外部服务。

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use maingodspace_ai::{
    AiGateway, FailureCategory, GatewayConfig, LiveRequest, LiveResponse,
    ProviderKind, Transport, TransportError,
};
use maingodspace_core::schema::load_data_dir;
use maingodspace_engine::ai_source::{AiDecisionSource, RoutedAiSource};
use maingodspace_engine::command::{CallType, DecisionSource, RoleContext, ScriptPayload};
use maingodspace_engine::schedule::VirtualClock;
use maingodspace_engine::state::EngineState;
use maingodspace_engine::{
    run_world_with_options, CommandOutcome, PlayerCommand, PlayerCommandSink, RunOptions, RunReport,
    RunRequest,
};
use serde_json::json;

const WORLDS: [&str; 10] = ["无光的灯塔", "闹鬼屋", "纸人开席", "雪线来电", "锈海擂台",
    "零点退房", "存档点失火了", "请勿替人答到", "替身先杀青", "沉城第九站"];
const CREW: [&str; 3] = ["R01", "R02", "R03"];

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data")
}

type Response = Result<LiveResponse, TransportError>;
struct Stub<F>(F);
impl<F: Fn(&LiveRequest) -> Response + Send> Transport for Stub<F> {
    fn send(&self, req: &LiveRequest) -> Response { self.0(req) }
}

fn source(worker: impl Fn(&LiveRequest) -> Response + Send + 'static) -> AiDecisionSource {
    let data_dir = data_dir();
    let mut config = GatewayConfig::from_constants(&data_dir.join("constants.json")).unwrap();
    config.provider = ProviderKind::Live;
    config.api_key = "unused-test-key".into();
    config.base_url = "http://127.0.0.1:1".into();
    config.timeout_seconds = 60;
    let gateway = AiGateway::new(config, Box::new(Stub(worker))).unwrap();
    AiDecisionSource { data_dir, gateway }
}

fn output(text: impl Into<String>) -> Response {
    Ok(LiveResponse { text: text.into(), truncated: false, input_tokens: 137, output_tokens: 19 })
}

fn outage(category: FailureCategory) -> Response {
    Err(TransportError { category, message: "PRIVATE_ERROR_SENTINEL sk-fake-key".into() })
}

fn idle(req: &LiveRequest) -> Response {
    if req.request_id.contains("-communication-") {
        output(r#"{"communication":{"channel":"public","target_id":null,"body":"我再等一下。"},"action":null}"#)
    } else {
        output(r#"{"communication":null,"action":{"action_id":"wait","target_id":null,"params":{},"intent":"等队友信号"}}"#)
    }
}

// 测试保护，不给生产世界设置回合上限。若出现空转，断言应直接报告剧本与现场。
struct Guard(u32);
impl PlayerCommandSink for Guard {
    fn next_command(&mut self) -> Option<PlayerCommand> {
        self.0 += 1;
        (self.0 == 300).then(|| PlayerCommand::AbortWorld { reason: "test watchdog".into() })
    }
    fn report(&mut self, _: &CommandOutcome) {}
}

fn play(world: &str, players: BTreeMap<String, AiDecisionSource>, keeper: Option<AiDecisionSource>) -> RunReport {
    play_seed(world, players, keeper, 5)
}

fn play_seed(
    world: &str, players: BTreeMap<String, AiDecisionSource>, keeper: Option<AiDecisionSource>, seed: u64,
) -> RunReport {
    // 覆盖网络异常和部分托管时，显式派出允许的最大初始队伍，不依赖推荐人数。
    let limit = maingodspace_engine::party::party_size(world).max;
    let lineup = CREW.into_iter().take(limit).map(str::to_owned).collect();
    let request = RunRequest {
        world_id: world.into(), seed, data_dir: data_dir(),
        source: Box::new(RoutedAiSource::new(world, players, keeper)), strict: false,
        clock: Arc::new(VirtualClock::new()),
    };
    let report = run_world_with_options(request, RunOptions {
        player_commands: Some(Box::new(Guard(0))),
        initial_lineup: Some(lineup),
        ..Default::default()
    }).unwrap_or_else(|e| panic!("{world}: {e:?}"));
    let state = &report.final_state;
    assert_eq!(state.world_ended.as_ref().map(|end| end.reason.as_str()), Some("world_cleared"),
        "{world}, round={}, scenes={:?}, objectives={:?}, clues={:?}", state.round,
        state.scene_by_character, state.objectives_completed, state.clues);
    report
}

#[test]
fn missing_player_and_network_outage_have_bounded_requests_in_every_scenario() {
    for world in WORLDS {
        let offline = play(world, BTreeMap::new(), None);
        assert_eq!(offline.final_state.request_attempts, 0);
        let players = BTreeMap::from([
            ("R01".into(), source(|_| outage(FailureCategory::RequestTimeout))),
            ("R02".into(), source(|_| outage(FailureCategory::AuthFailure))),
        ]);
        let report = play(world, players, Some(source(|_| outage(FailureCategory::NetworkError))));
        assert_eq!(report.final_state.round, offline.final_state.round, "{world}");
        assert_eq!(report.final_state.objectives_completed, offline.final_state.objectives_completed);
        assert!(report.timed_out_requests > 0);
        let events = &report.events.entries;
        let requested = |role| events.iter().filter(|e| e.event_type == "AIRequestDispatched"
            && e.actor_id.as_deref() == Some(role)).count();
        assert_eq!(requested("R02"), 1, "无效凭据不反复提交");
        assert_eq!(requested("R03"), 0, "未配置的队友不发送网络请求");
        assert!(requested("R01") < report.final_state.round as usize);
        assert!(events.iter().any(|e| e.payload["reason"] == "provider_backoff"));
        let log = report.events.to_jsonl();
        assert!(!log.contains("PRIVATE_ERROR_SENTINEL") && !log.contains("sk-fake-key"));
        eprintln!("{world} | outage | {} rounds, {} player requests",
            report.final_state.round, report.final_state.request_attempts);
    }
}

#[test]
fn valid_but_stalled_party_recovers_without_forcing_a_world_end() {
    for world in WORLDS {
        let players = CREW.map(|id| (id.to_owned(), source(idle))).into_iter().collect();
        let report = play(world, players, None);
        let state = report.final_state;
        let takeovers = report.events.entries.iter().filter(|e| e.payload["reason"] == "no_progress").count();
        assert!(takeovers > 0, "{world}");
        assert!(state.request_attempts <= 48, "{world} 反复等待时没有及时减少探测请求");
        assert_eq!(state.input_tokens, u64::from(state.request_attempts) * 137);
        assert_eq!(state.output_tokens, u64::from(state.request_attempts) * 19);
        assert!(!state.player_aborted);
        eprintln!("{world} | waiting | {} rounds, {} player requests", state.round, state.request_attempts);
    }
}

#[test]
fn malformed_content_cannot_leak_or_exhaust_other_roles_or_break_the_round_limit() {
    for world in WORLDS {
        let report = play(world, BTreeMap::from([
            ("R01".into(), source(|_| output("not json: PRIVATE_MALFORMED_SENTINEL"))),
            ("R02".into(), source(|_| outage(FailureCategory::RateLimited))),
        ]), None);
        let mut counts = BTreeMap::new();
        for e in &report.events.entries {
            if e.event_type == "AIRequestDispatched" {
                let count = counts.entry((e.round_id, &e.actor_id)).or_insert(0);
                *count += 1;
                assert!(*count <= report.final_state.constants.ai_budget.calls_per_role_per_round);
            }
        }
        let log = report.events.to_jsonl();
        assert!(!log.contains("PRIVATE_MALFORMED_SENTINEL"));
        assert!(log.contains("invalid_json") && log.contains("rate_limited"));
        assert!(!log.contains("fixture_miss"));
        eprintln!("{world} | malformed | {} rounds, {} player requests",
            report.final_state.round, report.final_state.request_attempts);
    }
}

#[test]
fn real_route_dispatches_in_parallel_and_keeps_input_order_and_usage() {
    let data = load_data_dir(&data_dir()).unwrap();
    let world = data.worlds.into_iter().find(|w| w.world_id == WORLDS[0]).unwrap();
    let mut state = EngineState::new(data.constants, data.rules, world, data.characters);
    state.ai_clock_remaining = 7.0;
    let gate = Arc::new((Mutex::new(0), Condvar::new()));
    let players = CREW.map(|id| {
        let gate = gate.clone();
        (id.to_owned(), source(move |req| {
            assert_eq!(req.timeout_seconds, 7);
            let (lock, ready) = &*gate;
            let mut n = lock.lock().unwrap();
            *n += 1;
            ready.notify_all();
            let (arrived, _) = ready.wait_timeout_while(n, Duration::from_secs(3), |n| *n < 3).unwrap();
            if *arrived != 3 { return outage(FailureCategory::RequestTimeout) }
            output(json!({"communication": {"channel":"public", "target_id":null, "body":id},
                "action":null}).to_string())
        }))
    }).into_iter().collect();
    let mut route = RoutedAiSource::new(WORLDS[0], players, None);
    let contexts = ["R03", "R01", "R02"].map(|id|
        RoleContext::from_events(&state, id, CallType::Communication, 0, &[]));
    let results = route.decide_batch(&contexts, &VirtualClock::new());
    assert_eq!(results.len(), 3);
    for (result, ctx) in results.iter().zip(&contexts) {
        assert_eq!(result.role_id, ctx.character_id);
        let Ok(ScriptPayload::Communication(msg)) = &result.outcome else {
            panic!("所有角色必须在首个请求返回前到达桩: {:?}", result.outcome);
        };
        assert_eq!(msg.body, ctx.character_id);
        assert_eq!((result.input_tokens, result.output_tokens), (137, 19));
    }
}

#[test]
fn only_participants_see_the_question_and_reply_and_only_bad_output_is_retried() {
    let prompts = Arc::new(Mutex::new(BTreeMap::new()));
    let players = CREW.map(|role| {
        let prompts = prompts.clone();
        (role.to_string(), source(move |req| {
            if req.request_id.starts_with("r1-") || req.request_id.starts_with("r2-") {
                prompts.lock().unwrap().insert(req.request_id.clone(), req.user_prompt.clone());
            }
            match req.request_id.as_str() {
                "r1-R01-communication-0" => output(r#"{"communication":{"channel":"private","target_id":"R02","body":"QUESTION_PRIVATE"},"action":null}"#),
                "r1-R02-private_reply-0" => output(r#"{"communication":{"channel":"private","target_id":"R03","body":"WRONG_TARGET_PRIVATE"},"action":null}"#),
                "r1-R02-private_reply-1" => output(r#"{"communication":{"channel":"private","target_id":"R01","body":"ANSWER_PRIVATE"},"action":null}"#),
                "r1-R01-action-0" => output(r#"{"communication":null,"action":{"action_id":"点亮灯塔","intent":"越过场景"}} "#),
                "r1-R01-action-1" => output(r#"{"communication":null,"action":{"action_id":"wait","intent":"听到 ANSWER_PRIVATE 后等待"}}"#),
                "r1-R02-action-0" | "r1-R02-action-1" => output("broken ANSWER_PRIVATE"),
                _ => idle(req),
            }
        }))
    }).into_iter().collect();
    let report = play(WORLDS[0], players, None);
    let sent = prompts.lock().unwrap();
    assert!(sent["r1-R02-private_reply-0"].contains("可回复的发信人：R01"));
    assert!(sent["r1-R02-private_reply-1"].contains("第 1 次纠正"));
    assert!(sent["r1-R01-action-1"].contains("逐字复制 action_id"));
    assert!(!sent.contains_key("r1-R03-action-1"));
    assert!(!sent.contains_key("r1-R02-action-2"), "私聊纠错与行动纠错必须共享两次余量");
    for role in ["R01", "R02"] {
        let action = &sent[&format!("r1-{role}-action-0")];
        assert!(action.contains("R01 → R02（私聊原文）：QUESTION_PRIVATE"));
        assert!(action.contains("R02 → R01（私聊原文）：ANSWER_PRIVATE"));
        assert!(!action.contains("R01 与 R02 私聊（内容不可见）"));
    }
    assert!(sent["r1-R03-action-0"].contains("R01 与 R02 私聊（内容不可见）"));
    assert!(!sent["r1-R03-action-0"].contains("_PRIVATE"));
    assert!(!sent.iter().any(|(key, value)| key.starts_with("r2-") && value.contains("_PRIVATE")));
    assert!(!report.events.to_jsonl().contains("_PRIVATE"));
    assert!(report.events.review_jsonl().contains("ANSWER_PRIVATE"));
    assert!(!report.events.review_jsonl().contains("WRONG_TARGET_PRIVATE"));
    let question = report.events.entries.iter().find(|e| e.payload["body"] == "QUESTION_PRIVATE").unwrap();
    let reply = report.events.entries.iter().find(|e| e.payload["body"] == "ANSWER_PRIVATE").unwrap();
    assert_eq!(reply.parent_event_id.as_ref(), Some(&question.event_id));
    assert_eq!(reply.visibility, "private");
}

#[test]
fn transient_network_failure_recovers_and_does_not_suppress_other_players() {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let players = ["R01", "R02"].map(|role| {
        let calls = calls.clone();
        (role.to_string(), source(move |req| {
            calls.lock().unwrap().push(req.request_id.clone());
            if req.request_id == "r1-R01-communication-0" {
                return outage(FailureCategory::NetworkError);
            }
            idle(req)
        }))
    }).into_iter().collect();
    let report = play(WORLDS[1], players, None);
    let ids = calls.lock().unwrap();
    let has = |expected: &str| ids.iter().any(|id| id == expected);
    assert!(!has("r1-R01-communication-1"));
    assert!(!has("r1-R01-action-0") && !has("r2-R01-communication-0"));
    assert!(has("r1-R02-action-0") && has("r1-R02-communication-0"));
    assert!(ids.iter().any(|id| id.contains("R01-action-")), "应重新探测已恢复的角色");
    assert_eq!(report.final_state.request_attempts as usize, ids.len());
    assert_eq!(report.final_state.input_tokens, (ids.len() as u64 - 1) * 137);
}

/// 此桩只能读实际发给角色的文本。没有剧本名、路线、目标答案或共享状态。
fn follow_visible_advice(req: &LiveRequest) -> Response {
    if !req.request_id.contains("-action-") { return idle(req) }
    let role = req.request_id.split('-').nth(1).unwrap();
    let assignments = req.user_prompt.lines().find(|line| line.starts_with("分工建议"));
    let selected = if let Some(line) = assignments {
        let tag = format!("{role} 可负责「");
        line.split_once(&tag).and_then(|(_, tail)| tail.split_once('」')).map(|(id, _)| id)
    } else {
        req.user_prompt.lines().find(|line| line.starts_with("- ") && line.contains("priority=Move"))
            .and_then(|line| line.strip_prefix("- ")).and_then(|line| line.split(['：', '（']).next())
    };
    let id = selected.unwrap_or("wait");
    output(json!({"communication":null, "action":{
        "action_id":id, "intent": format!("准备{id}"), "target_id":null, "params":{}
    }}).to_string())
}

#[test]
fn mixed_party_agrees_on_each_job_even_when_the_second_job_uses_a_different_attribute() {
    for active in 1_u8..7 {
        let players = CREW.iter().enumerate().filter(|(i, _)| active & (1 << i) != 0)
            .map(|(_, id)| (id.to_string(), source(follow_visible_advice))).collect();
        let report = play_seed("无光的灯塔", players, None, 0);
        let mut assignments = BTreeMap::new();
        for event in report.events.entries.iter().filter(|e| e.event_type == "ActionSubmitted") {
            let Some(job @ ("读值班日志" | "合上电闸")) = event.payload["action_id"].as_str() else { continue };
            let actor = event.actor_id.as_deref().unwrap();
            assert!(assignments.insert((event.round_id, job), actor).is_none(),
                "重复分工 {active:b}, r{} {job}", event.round_id);
        }
        let first = assignments.keys().map(|k| k.0).min().expect("到达守望屋");
        assert_eq!(assignments.get(&(first, "读值班日志")), Some(&"R01"));
        assert_eq!(assignments.get(&(first, "合上电闸")), Some(&"R02"));
    }
}

#[test]
fn visible_advice_can_drive_all_scenarios_without_reading_script_internals() {
    for world in WORLDS {
        let players = CREW.map(|id| (id.to_owned(), source(follow_visible_advice))).into_iter().collect();
        let report = play(world, players, None);
        let mut submitted = BTreeMap::new();
        for e in &report.events.entries {
            assert_ne!(e.event_type, "ActionRejected", "{world} r{}: {:?}", e.round_id, e.payload);
            assert_ne!(e.payload["reason"], "no_progress", "{world} r{}", e.round_id);
            if e.event_type == "ActionSubmitted" {
                let role = e.actor_id.as_deref().unwrap();
                assert!(submitted.insert((e.round_id, role), &e.payload["action_id"]).is_none());
            }
        }
        assert!(!submitted.is_empty());
        eprintln!("{world} | coordinated | {} rounds, {} player requests",
            report.final_state.round, report.final_state.request_attempts);
    }
}

struct PauseAtBoundary {
    clock: Arc<VirtualClock>,
    suspend: Arc<AtomicBool>,
    guard: Guard,
}

impl PlayerCommandSink for PauseAtBoundary {
    fn should_suspend(&mut self) -> bool {
        // 用户在每个边界读两分钟，整回合 AI 时限仍然只有 90 秒。
        self.clock.advance_ms(120_000);
        self.suspend.load(Ordering::SeqCst)
    }
    fn next_command(&mut self) -> Option<PlayerCommand> { self.guard.next_command() }
    fn report(&mut self, _: &CommandOutcome) {}
}

#[test]
fn paused_private_exchange_resumes_once_and_user_time_does_not_cancel_actions() {
    let dir = std::env::temp_dir().join(format!("mgs_route_resume_{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let suspend = Arc::new(AtomicBool::new(false));
    let captures = Arc::new(Mutex::new(Vec::new()));
    let world = WORLDS[0];
    let run = |resume| {
        let clock = Arc::new(VirtualClock::new());
        let players = CREW.map(|role| {
            let suspend = suspend.clone();
            let captures = captures.clone();
            (role.to_string(), source(move |req| {
                if req.request_id.starts_with("r1-") {
                    captures.lock().unwrap().push((req.request_id.clone(), req.user_prompt.clone()));
                }
                match req.request_id.as_str() {
                    "r1-R01-communication-0" => output(r#"{"communication":{"channel":"private","target_id":"R02","body":"RESUME_Q"}}"#),
                    "r1-R02-private_reply-0" => {
                        suspend.store(true, Ordering::SeqCst);
                        output(r#"{"communication":{"channel":"private","target_id":"R01","body":"RESUME_A"}}"#)
                    }
                    _ => follow_visible_advice(req),
                }
            }))
        }).into_iter().collect();
        run_world_with_options(RunRequest {
            world_id: world.into(), seed: 5, data_dir: data_dir(), strict: false, clock: clock.clone(),
            source: Box::new(RoutedAiSource::new(world, players, None)),
        }, RunOptions {
            save_dir: Some(dir.clone()), resume,
            player_commands: Some(Box::new(PauseAtBoundary {
                clock, suspend: suspend.clone(), guard: Guard(0),
            })), ..Default::default()
        }).unwrap()
    };
    let first = run(false);
    assert_eq!(first.final_state.phase, maingodspace_core::model::Phase::Action);
    assert!(first.final_state.world_ended.is_none());
    suspend.store(false, Ordering::SeqCst);
    let resumed = run(true);
    assert_eq!(resumed.final_state.world_ended.unwrap().reason, "world_cleared");
    assert!(!resumed.events.entries.iter().any(|e| e.payload["reason"] == "round_deadline_reached"));
    assert!(!resumed.events.to_jsonl().contains("RESUME_"));
    let calls = captures.lock().unwrap();
    assert_eq!(calls.iter().filter(|(id, _)| id.contains("-private_reply-")).count(), 1);
    for role in CREW {
        let prompt = &calls.iter().find(|(id, _)| id == &format!("r1-{role}-action-0")).unwrap().1;
        assert_eq!(prompt.contains("RESUME_Q"), role != "R03");
        assert_eq!(prompt.contains("RESUME_A"), role != "R03");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn token_cap_stops_both_player_and_keeper_requests_but_script_can_finish() {
    fn copy_data(src: &std::path::Path, dst: &std::path::Path) {
        std::fs::create_dir(dst).unwrap();
        for entry in std::fs::read_dir(src).unwrap() {
            let entry = entry.unwrap();
            let out = dst.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy_data(&entry.path(), &out);
            } else {
                std::fs::copy(entry.path(), &out).unwrap();
            }
        }
    }
    let dir = std::env::temp_dir().join(format!("mgs_route_budget_{}", std::process::id()));
    copy_data(&data_dir(), &dir);
    let path = dir.join("constants.json");
    let mut constants: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    constants["ai_budget"]["input_tokens_per_run"] = json!(3000);
    std::fs::write(path, serde_json::to_vec(&constants).unwrap()).unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let kp_counter = calls.clone();
    let keeper = source(move |req| {
        kp_counter.fetch_add(1, Ordering::SeqCst);
        let payload: serde_json::Value = serde_json::from_str(&req.user_prompt).unwrap();
        output(json!({"beat_id":payload["candidates"][0]["beat_id"],"narration":"远处传来回声。"}).to_string())
    });
    let player = source(|req| {
        let mut reply = idle(req)?;
        reply.input_tokens = 3000;
        Ok(reply)
    });
    let world = "纸人开席";
    let first = run_world_with_options(RunRequest {
        world_id: world.into(), seed: 5, data_dir: dir.clone(), strict: false,
        clock: Arc::new(VirtualClock::new()), source: Box::new(RoutedAiSource::new(
            world, BTreeMap::from([("R01".to_string(), player)]), Some(keeper))),
    }, RunOptions { player_commands: Some(Box::new(Guard(0))), ..Default::default() }).unwrap();
    assert_eq!(first.final_state.world_ended.unwrap().reason, "world_cleared");
    assert_eq!(first.final_state.request_attempts, 1);
    assert!(calls.load(Ordering::SeqCst) <= 1);
    assert!(first.events.entries.iter().any(|e| e.payload["reason"] == "token_cap_reached"
        && e.payload["fallback"] == "script"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn two_separate_checkout_roles_receive_public_experiment_but_not_the_others_notebook() {
    let world="零点退房";
    let recordings=Arc::new(Mutex::new(Vec::new()));
    let created=Arc::new(Mutex::new(BTreeMap::new()));
    let prompts=recordings.clone();
    let seats=created.clone();
    let route=RoutedAiSource::with_cast(world,move |id| {
        *seats.lock().unwrap().entry(id.to_owned()).or_insert(0)+=1;
        let owner=id.to_string();
        let shared=prompts.clone();
        Ok(source(move |req| {
            shared.lock().unwrap().push((owner.clone(),req.request_id.clone(),req.user_prompt.clone()));
            follow_visible_advice(req)
        }))
    });
    let report=run_world_with_options(RunRequest{
        world_id:world.into(),data_dir:data_dir(),seed:6,strict:false,
        source:Box::new(route),clock:Arc::new(VirtualClock::new()),
    },RunOptions{initial_lineup:Some(vec!["R01".into(),"R02".into()]),player_commands:Some(Box::new(Guard(0))),
        ..Default::default()}).unwrap();
    assert_eq!(report.final_state.world_ended.as_ref().unwrap().reason,"world_cleared");
    assert_eq!(*created.lock().unwrap(),BTreeMap::from([("R01".to_string(),1),("R02".to_string(),1)]));
    let mut at_door=std::collections::BTreeSet::new();
    let mut during_test=false;
    let live=|beat:&str| report.events.entries.iter().find(|e|e.event_type=="KeeperBeatPlayed"
        && e.payload["beat_id"]==beat).unwrap();
    let published=live("旅_回店").round_id;
    let receipt=live("旅_回店").payload["narration"].as_str().unwrap().split_whitespace().collect::<Vec<_>>().join(" ");
    let note=live("旅_签名").payload["narration"].as_str().unwrap().lines().last().unwrap();
    let stamp=report.events.entries.iter().find(|e|e.event_type=="KeeperBeatPlayed"
        && e.payload["npc_line"].as_str().is_some_and(|l| l.contains("铜章") && l.contains("印文")))
        .unwrap().payload["npc_line"].as_str().unwrap();
    let unplayed=&report.final_state.keeper_catalog.worlds[world].beats.iter().find(|b|b.beat_id=="旅_上街").unwrap().fallback_narration;
    for (who,request,text) in recordings.lock().unwrap().iter() {
        assert!(request.contains(&format!("-{who}-")));
        let round=request[1..].split_once('-').unwrap().0.parse::<u32>().unwrap();
        if round < published { assert!(!text.contains(&receipt),"{request}") }
        if text.contains("当前场景：长明前台") {
            for future in ["旅_上街","欢迎代班","谁把钥匙","交镀金店徽","照章放行","铜章盖过的字无法涂改"] {
                assert!(!text.contains(future),"开局提前泄露 {future}");
            }
        }
        if text.contains("当前场景：送洗口") && text.contains("- 给鸭子试白联：") {
            assert!(!text.contains(&receipt));
            during_test=true;
        }
        if text.contains("当前场景：旋转门") {
            assert!(text.contains(stamp) && text.contains(&receipt) && text.contains(note),"{request}");
            assert!(!text.contains(unplayed));
            if !report.final_state.clues[who].iter().any(|id| id=="白联代班是实情") {
                assert!(!text.contains("白联代班是实情"));
            }
            at_door.insert(who.clone());
        }
    }
    assert!(during_test);
    assert_eq!(at_door.len(),2);
}

#[test]
fn changing_every_other_minds_private_state_does_not_change_an_observers_actual_decision() {
    let data=load_data_dir(&data_dir()).unwrap();
    let world=data.worlds.into_iter().find(|w|w.world_id=="无光的灯塔").unwrap();
    let mut s=EngineState::new(data.constants,data.rules,world,data.characters);
    for room in s.scene_by_character.values_mut(){ *room="守望屋".into(); }
    let captures=Arc::new(Mutex::new(Vec::new()));
    let log=captures.clone();
    let mut player=source(move |req|{
        log.lock().unwrap().push((req.user_prompt.clone(),req.system_prompt.clone()));
        follow_visible_advice(req)
    });
    let act=|s:&EngineState,src:&mut AiDecisionSource| {
        let ctx=RoleContext::from_events(s,"R01",CallType::Action,0,&[]);
        match src.decide(&ctx).unwrap() {
            ScriptPayload::Action(a)=>(a.character_id,a.action_id,a.intent_text,a.target),
            _=>panic!("未给出合法行动"),
        }
    };
    let first=act(&s,&mut player);
    assert_eq!(first.1,"读值班日志");
    for peer in ["R02","R03"] {
        let card=s.character_mut(peer).unwrap();
        card.current_goal="别人自己的选择".into();
        card.motivation="别人自己的动机".into();
        card.cognition.push(json!("没有说出口的判断"));
        card.boundaries.clear();
        card.memories.push(json!("陌生人的回忆"));
        card.personality="疑心".into();
        card.innate_talent=None;
        card.inborn_talent=None;
        s.clues.get_mut(peer).unwrap().push("房间里没人见过".into());
    }
    s.scenario_state=json!({"never":"后台身份牌"});
    assert_eq!(first,act(&s,&mut player));
    let prompts=captures.lock().unwrap();
    assert_eq!(prompts.len(),2);
    assert_eq!(prompts[0],prompts[1]);
}

/// 与桌面 Sol 入口使用同一套按角色建网关的路径。以本地传输检查三种特殊玩法的整局行为。
fn play_sealed(world: &str, mode: &str) -> RunReport {
    let source: Box<dyn DecisionSource> = if mode == "local" {
        Box::new(RoutedAiSource::new(world, BTreeMap::new(), None))
    } else {
        let broken = mode == "broken";
        let outage_one = mode == "mixed";
        Box::new(RoutedAiSource::with_cast(world, move |id| {
            let seat = id.to_owned();
            Ok(source(move |req| {
                assert!(req.request_id.contains(&format!("-{seat}-")));
                assert!(req.request_id.contains("-fog_") || req.request_id.contains("-arena-"));
                assert!(!req.user_prompt.contains("pending_action_intents"));
                if broken { output(r#"{"choice":1,"choice":2}"#) }
                else if outage_one && seat == "R01" { outage(FailureCategory::AuthFailure) }
                else { output(r#"{"choice":1}"#) }
            }))
        }))
    };
    let request = RunRequest {
        world_id: world.into(), seed: 73, data_dir: data_dir(), source, strict: false,
        clock: Arc::new(VirtualClock::new()),
    };
    let lineup = CREW.map(String::from).to_vec();
    let report = run_world_with_options(request, RunOptions {
        player_commands: Some(Box::new(Guard(0))),
        initial_lineup: Some(lineup),
        ..Default::default()
    }).unwrap_or_else(|e| panic!("{world} {mode}: {e:?}"));
    let state = &report.final_state;
    assert!(matches!(state.world_ended.as_ref().map(|x| x.reason.as_str()),
        Some("world_cleared" | "world_failed")), "{world} {mode}: {:?}", state.world_ended);
    assert!(!report.events.review_jsonl().contains("PRIVATE_ERROR_SENTINEL"));
    assert!(report.events.entries.iter().filter(|e| e.event_type.starts_with("AIRequest"))
        .all(|e| e.visibility == "main_god_only"));
    assert!(!report.events.to_jsonl().contains("你的同伙是"));
    assert!(!report.events.to_jsonl().contains("仅你知道的"));
    report
}

#[test]
fn special_modes_reach_a_real_verdict_with_every_seat_and_isolate_failed_seats() {
    for (world, total) in [("雾钟公馆", 7), ("双城夺灯", 6), ("碎星角斗场", 3)] {
        let ok = play_sealed(world, "ok");
        let sent = ok.events.entries.iter().filter(|e| e.event_type == "AIRequestDispatched")
            .collect::<Vec<_>>();
        let first = if world == "雾钟公馆" { 2 } else { 1 };
        assert_eq!(sent.iter().filter(|e| e.round_id == first).count(), total, "{world}");
        assert!(sent.iter().all(|e| e.payload["mode"] == "role_choice" && e.round_id >= first));
        assert!(sent.len() > total);
        assert_eq!(ok.final_state.request_attempts as usize, sent.len());
        assert_eq!(ok.final_state.logical_calls as usize, sent.len());
        assert_eq!(ok.final_state.input_tokens, sent.len() as u64 * 137);
        assert_eq!(ok.final_state.output_tokens, sent.len() as u64 * 19);
        let reasons = ok.events.entries.iter().filter(|e| e.event_type == "AIRequestCancelled")
            .map(|e| &e.payload["reason"]).collect::<Vec<_>>();
        assert!(reasons.is_empty(), "{world}: {reasons:?}");
        let mixed = play_sealed(world, "mixed");
        assert_eq!(mixed.events.entries.iter().filter(|e| e.event_type == "AIRequestDispatched"
            && e.actor_id.as_deref() == Some("R01")).count(), 1);
        assert_eq!(mixed.final_state.request_attempts, mixed.final_state.logical_calls + 1);
        assert!(mixed.final_state.logical_calls as usize >= total - 1);
    }
}

#[test]
fn malformed_sealed_choices_reproduce_offline_play_including_the_public_broadcasts() {
    for world in ["雾钟公馆", "双城夺灯", "碎星角斗场"] {
        let local = play_sealed(world, "local");
        let bad = play_sealed(world, "broken");
        assert_eq!(local.final_state.request_attempts, 0);
        assert!(bad.final_state.request_attempts > 0);
        assert_eq!(bad.final_state.logical_calls, 0);
        assert_eq!(local.final_state.scenario_state, bad.final_state.scenario_state, "{world}");
        assert_eq!(local.final_state.world_ended, bad.final_state.world_ended, "{world}");
        let broadcast = |r: &RunReport| r.events.public_entries().into_iter()
            .map(|e| (e.round_id, e.event_type.clone(), e.actor_id.clone(), e.payload.clone()))
            .collect::<Vec<_>>();
        assert_eq!(broadcast(&local), broadcast(&bad), "{world}");
    }
}

#[test]
fn an_idle_actor_in_another_room_cannot_trigger_or_block_my_recovery() {
    let data = load_data_dir(&data_dir()).unwrap();
    let world = data.worlds.into_iter().find(|w| w.world_id == "无光的灯塔").unwrap();
    let mut state = EngineState::new(data.constants, data.rules, world, data.characters);
    state.set_lineup(vec!["R01".into(), "R02".into()]).unwrap();
    state.scene_by_character.insert("R01".into(), "守望屋".into());
    state.scene_by_character.insert("R02".into(), "灯室".into());
    let mut events = maingodspace_engine::events::EventBuilder::default();
    for round in 1..=2 {
        events.push("ActionSubmitted", Some("R01"), None, json!({"action_id":"wait"}),
            "public", "ai_intent", round, "waiting", 0);
        events.push("CheckResolved", Some("R02"), None, json!({"action_id":"擦净透镜", "success":false}),
            "public", "program", round, "trying", 0);
    }
    for order in [["R01","R02"], ["R02","R01"]] {
        let mut routed = RoutedAiSource::with_cast("无光的灯塔", |_| Ok(source(idle)));
        for round in 2..=3 {
            state.round = round;
            for id in order {
                let role = RoleContext::from_events(&state, id, CallType::Action, 0, &events.entries);
                assert!(role.public_events.iter().all(|e| e.actor_id.as_deref() == Some(id)));
                let decision = routed.local_decision(&role, None);
                let expected = (round == 3 && id == "R01").then_some("no_progress");
                assert_eq!(decision.map(|d| d.reason), expected, "顺序{order:?} 第{round}轮 {id}");
            }
        }
    }
}
