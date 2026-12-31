// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! P4 验收测试（断网）：14、32、47 及失败分类、脱敏录制、五段提示词。

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};

use maingodspace_ai::context::{trim_context, ContextEvent, ContextInput, MemoryItem, PrivateMessage, PublicMessage};
use maingodspace_ai::fixture::{
    canonical_json, request_summary, FixtureIdentity, FixtureLookupError,
    FixtureRecord, FixtureStore, EXPECTED_HARD_KEY, EXPECTED_SOFT_KEY,
};
use maingodspace_ai::gateway::{AiGateway, AiRequest, GatewayConfig, IdentitySeed};
use maingodspace_ai::live::{LiveRequest, LiveResponse, Transport, TransportError};
use maingodspace_ai::output::{validate_output, CommunicationChannel, FailureCategory, OutputSpec};
use maingodspace_ai::prompt::{
    build_prompt, load_system_prompt, protected_tokens, ActionSpec, CallType, PromptSpec, SectionKind,
    DEFAULT_SYSTEM_PROMPT_VERSION,
};
use maingodspace_ai::ProviderKind;
use maingodspace_core::model::FixtureKeys;
use serde_json::Value;

struct ScriptTransport {
    responses: RefCell<VecDeque<Result<LiveResponse, TransportError>>>,
    calls: Cell<usize>,
}

impl ScriptTransport {
    fn new(responses: Vec<Result<LiveResponse, TransportError>>) -> Self {
        Self { responses: RefCell::new(responses.into()), calls: Cell::new(0) }
    }
}

impl Transport for ScriptTransport {
    fn send(&self, _req: &LiveRequest) -> Result<LiveResponse, TransportError> {
        self.calls.set(self.calls.get() + 1);
        self.responses.borrow_mut().pop_front()
            .unwrap_or_else(|| Err(TransportError {
                category: FailureCategory::NetworkError,
                message: "mock 响应耗尽".into(),
            }))
    }
}

struct PanicTransport;
impl Transport for PanicTransport {
    fn send(&self, _req: &LiveRequest) -> Result<LiveResponse, TransportError> {
        panic!("fixture 未命中时绝不允许调用 live API");
    }
}

fn tmp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("mgs_p4_{}_{}", tag, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/legacy_data")
}

fn fixture_keys() -> FixtureKeys {
    let text = fs::read_to_string(data_dir().join("constants.json")).unwrap();
    let value: Value = serde_json::from_str(&text).unwrap();
    serde_json::from_value(value.get("fixture").cloned().unwrap()).unwrap()
}

fn identity() -> FixtureIdentity {
    FixtureIdentity {
        role_id: "R01".into(),
        world_id: "W01".into(),
        round: 1,
        call_type: CallType::Communication,
        call_seq: 0,
        fixture_epoch: 1,
        character_card_version: "1.0".into(),
        prompt_hash: "hash_initial".into(),
        world_data_version: "1.0".into(),
        rules_version: "1.0".into(),
        system_prompt_version: "system_v1".into(),
        model_name: "m".into(),
        model_parameters: canonical_json(&serde_json::json!({"temperature": 0.7})),
    }
}

fn config(dir: &Path) -> GatewayConfig {
    GatewayConfig {
        provider: ProviderKind::Fixture,
        strict: false,
        recording_enabled: false,
        recordings_dir: dir.to_path_buf(),
        fixture_epoch: 1,
        system_prompt_version: "system_v1".into(),
        model_name: "m".into(),
        model_parameters: serde_json::json!({"temperature": 0.7}),
        max_tokens: 800,
        timeout_seconds: 20,
        network_retries: 0,
        structure_retries_max: 2,
        api_key: String::new(),
        base_url: "https://api.example.com/v1".into(),
        fixture_keys: fixture_keys(),
        context_budget: serde_json::from_value(serde_json::json!({
            "recent_public_rounds": 2,
            "public_message_max_chars": 200,
            "memory_max_chars": 80,
            "memory_max_items": 10,
            "input_token_limit": 3000
        })).unwrap(),
    }
}

fn seed(id: &FixtureIdentity) -> IdentitySeed {
    IdentitySeed {
        role_id: id.role_id.clone(),
        world_id: id.world_id.clone(),
        round: id.round,
        call_type: id.call_type,
        call_seq: id.call_seq,
        character_card_version: id.character_card_version.clone(),
        prompt_hash: id.prompt_hash.clone(),
        world_data_version: id.world_data_version.clone(),
        rules_version: id.rules_version.clone(),
    }
}

fn req(id: &FixtureIdentity) -> AiRequest {
    AiRequest {
        seed: seed(id),
        system_prompt: "system".into(),
        user_prompt: "user".into(),
        visibility: "public".into(),
        timeout_seconds: 20,
        request_id: "test-req".into(),
    }
}

fn output_spec() -> OutputSpec {
    OutputSpec {
        call_type: CallType::Communication,
        role_id: "R01".into(),
        alive: true,
        can_act: true,
        legal_action_ids: vec!["wait".into(), "observe".into()],
        legal_targets: Default::default(),
        known_roles: vec!["R01".into(), "R02".into(), "R03".into()],
    }
}

fn write_record(dir: &Path, rec: &FixtureRecord) {
    let path = dir.join(format!("{}-{}.jsonl", rec.identity.role_id, rec.identity.world_id));
    let mut s = fs::read_to_string(&path).unwrap_or_default();
    s.push_str(&serde_json::to_string(rec).unwrap());
    s.push('\n');
    fs::write(&path, s).unwrap();
}

fn make_record(id: FixtureIdentity, response: &str) -> FixtureRecord {
    FixtureRecord {
        id: "fx-1".into(),
        request_summary: request_summary(&id, 800),
        identity: id,
        visibility: "public".into(),
        response_text: response.into(),
        created_at: "test".into(),
    }
}

#[test]
fn p4_acceptance_32_fixture_identity_mismatch_never_calls_live() {
    let keys = fixture_keys();
    assert_eq!(keys.hard_key.len(), EXPECTED_HARD_KEY.len());
    assert_eq!(keys.soft_key.len(), EXPECTED_SOFT_KEY.len());
    let dir = tmp_dir("fixture_identity");
    let id = identity();
    let good = r#"{"communication":{"channel":"public","target_id":null,"body":"先勘查"},"action":null}"#;
    write_record(&dir, &make_record(id.clone(), good));

    // 全匹配：命中且绝不调 live。
    let mut gw = AiGateway::with_default_transport(config(&dir)).unwrap();
    let out = gw.call(&req(&id));
    assert_eq!(out.failure, None);
    assert_eq!(out.response_text, good);
    assert_eq!(out.fixture_id.as_deref(), Some("fx-1"));

    // 改 soft key：默认仅警告 fixture_stale，不判红。
    for soft in EXPECTED_SOFT_KEY {
        let mut changed = id.clone();
        match soft {
            "prompt_hash" => changed.prompt_hash = "new_hash".into(),
            "world_data_version" => changed.world_data_version = "2.0".into(),
            "rules_version" => changed.rules_version = "2.0".into(),
            "system_prompt_version" => changed.system_prompt_version = "system_v2".into(),
            "model_name" => changed.model_name = "other".into(),
            "model_parameters" => changed.model_parameters = canonical_json(&serde_json::json!({"temperature": 0.1})),
            _ => unreachable!(),
        }
        let mut c = config(&dir);
        if soft == "system_prompt_version" { c.system_prompt_version = "system_v2".into(); }
        if soft == "model_name" { c.model_name = "other".into(); }
        if soft == "model_parameters" { c.model_parameters = serde_json::json!({"temperature": 0.1}); }
        let mut gw = AiGateway::new(c.clone(), Box::new(PanicTransport)).unwrap();
        let out = gw.call(&req(&changed));
        assert_eq!(out.failure, None, "soft key {} 默认应只警告", soft);
        assert_eq!(out.stale_fields, vec![soft.to_string()]);
        assert_eq!(gw.stale_summary().len(), 1);
        c.strict = true;
        let mut strict_gw = AiGateway::new(c, Box::new(PanicTransport)).unwrap();
        let out = strict_gw.call(&req(&changed));
        assert_eq!(out.failure.as_ref().unwrap().category, FailureCategory::FixtureStale);
    }

    // 改 hard key：FixtureMiss，绝不回退 live。
    for hard in EXPECTED_HARD_KEY {
        let mut changed = id.clone();
        match hard {
            "role_id" => changed.role_id = "R99".into(),
            "world_id" => changed.world_id = "W99".into(),
            "round" => changed.round = 2,
            "call_type" => changed.call_type = CallType::Action,
            "call_seq" => changed.call_seq = 1,
            "fixture_epoch" => changed.fixture_epoch = 2,
            "character_card_version" => changed.character_card_version = "2.0".into(),
            _ => unreachable!(),
        }
        let mut c = config(&dir);
        if hard == "fixture_epoch" { c.fixture_epoch = 2; }
        let mut gw = AiGateway::new(c, Box::new(PanicTransport)).unwrap();
        let out = gw.call(&req(&changed));
        assert_eq!(out.failure.as_ref().unwrap().category, FailureCategory::FixtureMiss, "hard key {}", hard);
    }

    // 重复 hard key：FixtureMiss（重复命中）。
    write_record(&dir, &make_record(id.clone(), good));
    let mut gw = AiGateway::new(config(&dir), Box::new(PanicTransport)).unwrap();
    let out = gw.call(&req(&id));
    assert_eq!(out.failure.as_ref().unwrap().code, "fixture_duplicate");
    assert_eq!(out.failure.unwrap().category, FailureCategory::FixtureMiss);

    // 直接调用 store.lookup 确认 Miss 类型。
    let store = FixtureStore::load(&dir).unwrap();
    let mut changed = id.clone();
    changed.call_seq = 9;
    assert!(matches!(store.lookup(&changed, &keys), Err(FixtureLookupError::Miss { .. })));
    assert!(matches!(store.lookup(&id, &keys), Err(FixtureLookupError::Duplicate { .. })));
}

#[test]
fn p4_acceptance_47_context_trim_budget_and_never_trim_protected() {
    let data = data_dir();
    let character: maingodspace_core::model::CharacterCard =
        serde_json::from_str(&fs::read_to_string(data.join("characters/R01.json")).unwrap()).unwrap();
    let budget: maingodspace_core::model::ContextBudget =
        serde_json::from_value(serde_json::from_str::<Value>(
            &fs::read_to_string(data.join("constants.json")).unwrap()
        ).unwrap().get("context").cloned().unwrap()).unwrap();

    let mut public_messages = Vec::new();
    for round in 1..=5 {
        for i in 0..4 {
            public_messages.push(PublicMessage {
                round,
                speaker: "R02".into(),
                body: format!("第{}回合长消息{}：{}", round, i, "公开信息内容".repeat(60)),
            });
        }
    }
    let memories: Vec<MemoryItem> = (1..=15)
        .map(|i| MemoryItem { round: i, text: format!("旧记忆{}：{}", i, "细节".repeat(60)) })
        .collect();
    let events: Vec<ContextEvent> = (1..=20)
        .map(|i| ContextEvent { round: i, text: format!("事件{}：{}", i, "细节".repeat(60)) })
        .collect();
    let private = PrivateMessage {
        round: 5,
        from: "R02".into(),
        to: "R01".into(),
        body: "PRIVATE_SECRET_92831 本回合私聊原文不得裁剪".into(),
    };
    let notice = "R02 与 R03 私聊（内容不可见）".to_string();
    let input = ContextInput {
        current_round: 5,
        public_messages,
        private_messages: vec![private.clone(), PrivateMessage {
            round: 3, from: "R02".into(), to: "R01".into(), body: "跨回合私聊不得重复带".into(),
        }],
        memories,
        events,
        public_notices: vec![notice.clone()],
    };

    let spec = PromptSpec {
        data_dir: data.clone(),
        system_prompt_version: DEFAULT_SYSTEM_PROMPT_VERSION.into(),
        call_type: CallType::Action,
        role_id: "R01".into(),
        character_card: character.clone(),
        visible_info: "当前场景：S01；可见信息：大厅平面图".into(),
        memory_lines: Vec::new(),
        public_lines: Vec::new(),
        private_lines: Vec::new(),
        notice_lines: vec![notice.clone()],
        legal_actions: vec![ActionSpec {
            action_id: "wait".into(), name: "等待".into(), description: "不做任何事，观察局势变化。".into(), target_type: "none".into(),
            check_attr: "观察".into(), priority: "low".into(),
        }],
        available_resources: "物品：无；技能：观察 2".into(),
    };
    let trimmed = trim_context(&input, &budget, protected_tokens(&spec));
    assert!(trimmed.within_limit(&budget), "tokens={}", trimmed.estimated_tokens);
    assert!(trimmed.estimated_tokens <= 3000);
    assert!(trimmed.public_lines.len() <= 9, "最近 2 回合 × 4 条 + 省略提示");
    for line in &trimmed.public_lines {
        if line.starts_with("…（") { continue; }
        let body = line.split("：").nth(2).unwrap_or(line);
        assert!(body.chars().count() <= 200, "公开每条 ≤200 字符");
        assert!(!line.contains("第3回合") && !line.contains("第2回合") && !line.contains("第1回合"));
    }
    assert!(trimmed.public_lines.iter().any(|l| l.starts_with("…（省略 ")));
    assert!(trimmed.memory_lines.len() <= 11, "≤10 条 + 省略提示");
    for line in &trimmed.memory_lines {
        if line.starts_with("…（") { continue; }
        let body = line.split_once("] ").map(|(_, b)| b).unwrap_or(line);
        assert!(body.chars().count() <= 80, "记忆每条 ≤80 字");
    }
    assert_eq!(trimmed.private_lines.len(), 1, "只带本回合参与的一问一答");
    assert!(trimmed.private_lines[0].contains(&private.body));
    assert!(!trimmed.private_lines.iter().any(|l| l.contains("跨回合私聊")));
    assert_eq!(trimmed.notice_lines, vec![notice]);

    let final_spec = PromptSpec {
        memory_lines: trimmed.memory_lines.clone(),
        public_lines: trimmed.public_lines.clone(),
        private_lines: trimmed.private_lines.clone(),
        ..spec
    };
    let bundle = build_prompt(&final_spec).unwrap();
    assert_eq!(bundle.sections.len(), 5);
    assert_eq!(
        bundle.sections.iter().map(|s| s.kind).collect::<Vec<_>>(),
        vec![
            SectionKind::System, SectionKind::CharacterCard, SectionKind::VisibleInfo,
            SectionKind::SequencePack, SectionKind::TaskSchema,
        ]
    );
    assert_eq!(bundle.sections[0].body, load_system_prompt(&data).unwrap());
    assert!(bundle.sections[1].body.contains("boundaries"));
    assert!(bundle.sections[4].body.contains("wait"));
    assert!(bundle.sections[4].body.contains("check_attr"));
    assert_eq!(bundle.prompt_hash.len(), 64);
}

#[test]
fn p4_acceptance_14_bad_json_twice_is_safely_rejected() {
    let dir = tmp_dir("bad_json");
    let transport = ScriptTransport::new(vec![
        Ok(LiveResponse { text: "{not json".into(), ..Default::default() }),
        Ok(LiveResponse { text: "prefix {\"communication\":null}".into(), ..Default::default() }),
        Ok(LiveResponse { text: "still bad json".into(), ..Default::default() }),
    ]);
    let mut cfg = config(&dir);
    cfg.provider = ProviderKind::Live;
    cfg.api_key = "sk-TESTSECRET".into();
    let mut gw = AiGateway::new(cfg, Box::new(transport)).unwrap();
    let result = gw.call_with_validation(&req(&identity()), &output_spec());
    let failure = result.unwrap_err();
    assert_eq!(failure.category, FailureCategory::StructuredOutputError);
    assert_eq!(failure.code, "invalid_json");
    assert!(failure.raw_output.as_deref() == Some("still bad json"));
    assert_eq!(gw.total_request_attempts, 3, "首次 + 最多 2 次纠正尝试");

    // 第二次尝试即合法输出：应在有限纠错内成功。
    let transport = ScriptTransport::new(vec![
        Ok(LiveResponse { text: "bad".into(), ..Default::default() }),
        Ok(LiveResponse { text: r#"{"communication":{"channel":"public","target_id":null,"body":"我先观察"},"action":null}"#.into(), ..Default::default() }),
    ]);
    let mut cfg = config(&dir);
    cfg.provider = ProviderKind::Live;
    cfg.api_key = "sk-TESTSECRET".into();
    let mut gw = AiGateway::new(cfg, Box::new(transport)).unwrap();
    let ok = gw.call_with_validation(&req(&identity()), &output_spec()).unwrap();
    assert_eq!(ok.communication.unwrap().body, "我先观察");
    assert_eq!(gw.total_request_attempts, 2);
}

#[test]
fn p4_failure_categories_and_recording_redaction() {
    let dir = tmp_dir("redaction");
    let cases = [
        (401, FailureCategory::AuthFailure),
        (429, FailureCategory::RateLimited),
        (500, FailureCategory::NetworkError),
    ];
    for (status, expected) in cases {
        let mut cfg = config(&dir);
        cfg.provider = ProviderKind::Live;
        cfg.api_key = "sk-SECRET123".into();
        let mut gw = AiGateway::new(cfg, Box::new(ScriptTransport::new(vec![
            Err(TransportError { category: expected, message: "HTTP 模拟错误 sk-SECRET123".into() }),
        ]))).unwrap();
        let outcome = gw.call(&req(&identity()));
        assert_eq!(outcome.failure.unwrap().category, expected);
        let _ = status;
    }

    // 录制脱敏：密钥、Authorization、本地绝对路径不得入录；私聊标记 visibility。
    let mut cfg = config(&dir);
    cfg.provider = ProviderKind::Live;
    cfg.recording_enabled = true;
    cfg.api_key = "sk-SECRET123".into();
    let mut r = req(&identity());
    r.visibility = "private".into();
    r.user_prompt = "私聊原文 PRIVATE_SECRET_92831 位于 /root/private/notes.txt".into();
    let mut gw = AiGateway::new(cfg, Box::new(ScriptTransport::new(vec![
        Ok(LiveResponse { text: r#"{"communication":{"channel":"private","target_id":"R02","body":"收到"},"action":null}"#.into(), ..Default::default() }),
    ]))).unwrap();
    let outcome = gw.call(&r);
    let path = outcome.recorded_path.unwrap();
    let content = fs::read_to_string(&path).unwrap();
    assert!(!content.contains("sk-SECRET123"));
    assert!(!content.contains("Authorization"));
    assert!(!content.contains("/root/"));
    assert!(!content.contains("PRIVATE_SECRET_92831"), "请求摘要不含私聊正文");
    assert!(content.contains("\"visibility\":\"private\""));
    let store = FixtureStore::load(&dir).unwrap();
    assert!(store.entries_for_role("R01").iter().any(|x| x.response_text.contains("收到")));
    assert!(store.entries_for_role("R03").iter().all(|x| !x.response_text.contains("收到")));
}

#[test]
fn p4_output_validation_categories() {
    let base = r#"{"communication":null,"action":{"action_id":"wait","target_id":null,"params":{},"intent":"保持警戒"}}"#;
    let action_spec = OutputSpec { call_type: CallType::Action, ..output_spec() };
    assert!(validate_output(base, &action_spec, false).is_ok());
    assert_eq!(
        validate_output("{\"communication\":null,\"action\":", &output_spec(), true).unwrap_err().code,
        "truncated_response"
    );
    let bad_action = r#"{"communication":null,"action":{"action_id":"fly","target_id":null,"params":{},"intent":"飞走"}}"#;
    assert_eq!(validate_output(bad_action, &action_spec, false).unwrap_err().code, "invalid_action_id");
    let bad_target = r#"{"communication":{"channel":"private","target_id":"R99","body":"hi"},"action":null}"#;
    assert_eq!(validate_output(bad_target, &output_spec(), false).unwrap_err().code, "invalid_private_target");
    let array_comm = r#"{"communication":[{"channel":"public","body":"a"},{"channel":"public","body":"b"}],"action":null}"#;
    assert_eq!(validate_output(array_comm, &output_spec(), false).unwrap_err().code, "communication_count_exceeded");
    let mut dead = action_spec.clone();
    dead.alive = false;
    assert_eq!(validate_output(base, &dead, false).unwrap_err().code, "character_incapable");
    let claim = r#"{"communication":null,"action":{"action_id":"wait","target_id":null,"params":{},"intent":"检定成功，我打开了门"}}"#;
    assert_eq!(validate_output(claim, &action_spec, false).unwrap_err().code, "result_claim_forbidden");
    let refusal = r#"{"refusal":"I cannot assist with that"}"#;
    assert_eq!(
        validate_output(refusal, &output_spec(), false).unwrap_err().category,
        FailureCategory::ModelRefusal
    );
    let channel = CommunicationChannel::Private;
    assert_eq!(serde_json::to_string(&channel).unwrap(), "\"private\"");
}
