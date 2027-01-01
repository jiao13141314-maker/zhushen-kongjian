//! 只读本项目剧本，不读用户 AI 配置和默认存档。
use super::*;
use maingodspace_engine::command::{CallType, RoleContext, ScriptPayload};
use serde_json::json;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../data")
}

#[test]
fn empty_or_incomplete_configuration_stays_offline() {
    for value in [
        json!({}),
        json!({"players":{}, "kp":null}),
        json!({"players":{"R02":{"base_url":"http://127.0.0.1:1","model":"test",
            "api_key_env":"MGS_NO_KEY_FOR_OFFLINE_TEST_3182"}}}),
        json!({"players":{"R01":{"base_url":"invalid","model":"test","api_key":"fake"}}}),
    ] {
        let cfg: DesktopAiFile = serde_json::from_value(value).unwrap();
        assert!(desktop_ai_from_config(&data_dir(), "闹鬼屋", &cfg).is_none());
    }
}

#[test]
fn partial_configuration_keeps_other_players_and_uses_script_for_unconfigured_role() {
    let cfg: DesktopAiFile = serde_json::from_value(json!({
        "players": {
            "R01": {"base_url":"http://127.0.0.1:1/v1","model":"test"},
            "R02": {"base_url":"http://127.0.0.1:1/v1","model":"test","api_key":"fake"}
        },
        "timeout_seconds":60
    })).unwrap();
    let data = load_data_dir(&data_dir()).unwrap();
    let world = data.worlds.into_iter().find(|w| w.world_id == "无光的灯塔").unwrap();
    let mut state = EngineState::new(data.constants, data.rules, world, data.characters);
    state.round = 2;
    let live = build_gateway_source(&data_dir(), &cfg.players["R02"], &cfg).unwrap();
    assert_eq!(live.gateway.config.timeout_seconds, state.constants.ai_budget.request_timeout_seconds);
    let mut route = desktop_ai_from_config(&data_dir(), "无光的灯塔", &cfg).unwrap();
    let live = RoleContext::from_events(&state, "R02", CallType::Action, 0, &[]);
    assert!(route.local_decision(&live, None).is_none());
    for id in ["R01", "R03"] {
        let ctx = RoleContext::from_events(&state, id, CallType::Action, 0, &[]);
        let local = route.local_decision(&ctx, None).unwrap();
        assert_eq!(local.reason, "provider_unconfigured");
        assert!(matches!(local.payload, ScriptPayload::Action(a) if a.action_id == "走上海堤"));
    }
    let ctx = KeeperContext {
        world_id: "无光的灯塔".into(), world_data_version: String::new(),
        rules_version: String::new(), round: 2, summary: String::new(), mode: "opening".into(), script_brief: String::new(),
recent: Vec::new(), candidates: Vec::new(),
    };
    assert!(route.decide_keeper(&ctx).unwrap().is_none());
}
