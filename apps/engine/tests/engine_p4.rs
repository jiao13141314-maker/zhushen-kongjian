// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! P4 Engine 集成测试（断网）：验收 33（录制→回放哈希一致）、32（不回退 live）、14（有限纠错与隔离）。

use std::cell::RefCell;
use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use maingodspace_ai::fixture::FixtureStore;
use maingodspace_ai::gateway::{AiGateway, GatewayConfig};
use maingodspace_ai::live::{LiveRequest, LiveResponse, Transport, TransportError};
use maingodspace_ai::ProviderKind;
use maingodspace_engine::ai_source::AiDecisionSource;
use maingodspace_engine::schedule::VirtualClock;
use maingodspace_engine::{
    run_world_with_options, CommandOutcome, PlayerCommand, PlayerCommandSink, RunOptions, RunRequest,
};

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/legacy_data")
}

fn tmp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("mgs_engine_p4_{}_{}", tag, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn config(recordings: &Path, provider: ProviderKind, recording_enabled: bool) -> GatewayConfig {
    let mut cfg = GatewayConfig::from_constants(&data_dir().join("constants.json")).unwrap();
    cfg.provider = provider;
    cfg.recording_enabled = recording_enabled;
    cfg.recordings_dir = recordings.to_path_buf();
    cfg.api_key = "sk-TEST-KEY".into();
    cfg
}

/// 按阶段与角色确定性地返回结构化 JSON（断网、无系统随机源）。
struct W01ScriptTransport {
    responses: RefCell<VecDeque<String>>,
}

impl W01ScriptTransport {
    fn new() -> Self {
        Self { responses: RefCell::new(VecDeque::new()) }
    }
    fn push_front(&self, text: &str) {
        self.responses.borrow_mut().push_front(text.to_string());
    }
}

impl Transport for W01ScriptTransport {
    fn send(&self, req: &LiveRequest) -> Result<LiveResponse, TransportError> {
        if let Some(text) = self.responses.borrow_mut().pop_front() {
            return Ok(LiveResponse { text, ..Default::default() });
        }
        let prompt = &req.user_prompt;
        let role = if prompt.contains("\"id\": \"R01\"") {
            "R01"
        } else if prompt.contains("\"id\": \"R02\"") {
            "R02"
        } else {
            "R03"
        };
        // 用请求的阶段标识分派离线应答，提示词改标题时仍能实际验证私聊隔离。
        let stage = req.request_id.rsplit('-').nth(1);
        let text = if stage == Some("communication") {
            if role == "R02" {
                r#"{"communication":{"channel":"private","target_id":"R03","body":"走廊有拖拽痕迹 PRIVATE_SECRET_92831，一起去看看"},"action":null}"#
            } else {
                r#"{"communication":null,"action":null}"#
            }
        } else if stage == Some("private_reply") {
            r#"{"communication":{"channel":"private","target_id":"R02","body":"收到，我先观察"},"action":null}"#
        } else {
            r#"{"communication":null,"action":{"action_id":"wait","target_id":null,"params":{},"intent":"保持警戒并等待"}}"#
        };
        Ok(LiveResponse {
            text: text.into(),
            truncated: false,
            input_tokens: 0,
            output_tokens: 0,
        })
    }
}

struct PanicTransport;
impl Transport for PanicTransport {
    fn send(&self, _req: &LiveRequest) -> Result<LiveResponse, TransportError> {
        panic!("fixture 未命中时绝不允许调用 live API");
    }
}

/// D-027 后无限回合；P4 这些网关测试仍只需要旧 12 回合窗口，测试自己收束。
struct StopAfter12 { calls: u32 }

impl PlayerCommandSink for StopAfter12 {
    fn next_command(&mut self) -> Option<PlayerCommand> {
        self.calls += 1;
        if self.calls == 24 {
            Some(PlayerCommand::AbortWorld { reason: "test only: old 12-round window".into() })
        } else { None }
    }
    fn report(&mut self, _outcome: &CommandOutcome) {}
}

fn run_with_gateway(gateway: AiGateway, seed: u64, strict: bool) -> maingodspace_engine::RunReport {
    let source = AiDecisionSource { gateway, data_dir: data_dir() };
    run_world_with_options(
        RunRequest {
            world_id: "W01".into(),
            seed,
            data_dir: data_dir(),
            source: Box::new(source),
            strict,
            clock: Arc::new(VirtualClock::new()),
        },
        RunOptions {
            player_commands: Some(Box::new(StopAfter12 { calls: 0 })),
            ..RunOptions::default()
        },
    ).unwrap_or_else(|errs| panic!("run_world 失败：{}", errs.join("；")))
}

#[test]
fn p4_acceptance_33_record_live_then_fixture_replay_determinism() {
    let recordings = tmp_dir("replay");
    let live_cfg = config(&recordings, ProviderKind::Live, true);
    let live_gw = AiGateway::new(live_cfg, Box::new(W01ScriptTransport::new())).unwrap();
    let recorded = run_with_gateway(live_gw, 5, false);
    let recorded_snapshot = serde_json::to_value(recorded.final_state.to_snapshot()).unwrap();
    let recorded_hash = recorded.events.hash();
    assert!(recorded.final_state.request_attempts > 0);
    assert!(recorded.final_state.logical_calls > 0);
    assert!(!FixtureStore::load(&recordings).unwrap().records.is_empty(), "live 调用应被录制");

    // 同一份 fixture + 存档 + 种子 + 版本快照连续回放两次。
    let mut hashes = Vec::new();
    let mut snapshots = Vec::new();
    let mut attempts = Vec::new();
    for _ in 0..2 {
        let fixture_cfg = config(&recordings, ProviderKind::Fixture, false);
        let gw = AiGateway::new(fixture_cfg, Box::new(PanicTransport)).unwrap();
        let report = run_with_gateway(gw, 5, false);
        assert_eq!(report.final_state.world_ended.as_ref().map(|w| w.reason.as_str()),
            recorded.final_state.world_ended.as_ref().map(|w| w.reason.as_str()));
        hashes.push(report.events.hash());
        snapshots.push(serde_json::to_value(report.final_state.to_snapshot()).unwrap());
        attempts.push(report.final_state.request_attempts);
    }
    assert_eq!(hashes[0], hashes[1], "两次回放事件日志哈希必须一致");
    assert_eq!(snapshots[0], snapshots[1], "两次回放世界状态必须一致");
    assert_eq!(hashes[0], recorded_hash, "回放与录制世界必须一致");
    assert_eq!(snapshots[0], recorded_snapshot);
    assert_eq!(attempts[0], attempts[1]);

    // 私聊隔离：PRIVATE_SECRET_92831 仅双方与复盘可见，公开日志与第三方不可见。
    let public = recorded.events.to_jsonl();
    assert!(!public.contains("PRIVATE_SECRET_92831"), "公开日志不得出现私聊正文");
    assert!(recorded.events.review_jsonl().contains("PRIVATE_SECRET_92831"), "主神复盘可见私聊全文");
    assert!(!recorded.events.entries_for_role("R01").iter()
        .any(|e| serde_json::to_string(e).unwrap().contains("PRIVATE_SECRET_92831")));
    assert!(recorded.events.review_entries().iter()
        .any(|e| serde_json::to_string(e).unwrap().contains("PRIVATE_SECRET_92831")));
}

#[test]
fn p4_acceptance_32_engine_fixture_miss_never_calls_live() {
    let recordings = tmp_dir("miss");
    let gw = AiGateway::new(config(&recordings, ProviderKind::Fixture, false), Box::new(PanicTransport)).unwrap();
    let report = run_with_gateway(gw, 5, false);
    let jsonl = report.events.to_jsonl();
    assert!(jsonl.contains("fixture_miss"), "fixture 未命中必须记录错误类别");
    assert!(!jsonl.contains("PRIVATE_SECRET_92831"));
}

#[test]
fn p4_acceptance_14_engine_invalid_output_correction_then_safe_reject() {
    let recordings = tmp_dir("bad_out");
    let transport = W01ScriptTransport::new();
    // R01 第 1 回合通讯阶段连续 3 次坏 JSON（首次 + 2 次纠正），耗尽纠错额度。
    transport.push_front("not json 3");
    transport.push_front("not json 2");
    transport.push_front("not json 1");
    let gw = AiGateway::new(config(&recordings, ProviderKind::Live, false), Box::new(transport)).unwrap();
    let report = run_with_gateway(gw, 5, false);
    let jsonl = report.events.to_jsonl();
    assert!(jsonl.contains("structured_output_error"), "非法输出应记录错误类别");
    assert!(report.final_state.request_attempts >= 3, "纠错请求也应计入 request_attempts");
    // 单角色输出错误不得阻塞其他角色继续行动与结算。
    assert!(report.final_state.logical_calls > 0);
    let world_ended: Vec<_> = report.events.review_entries().into_iter()
        .filter(|e| e.event_type == "WorldEnded")
        .collect();
    assert!(!world_ended.is_empty(), "世界仍应正常结算");
}
