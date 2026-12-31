// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 6.5 重录工具：scripts/refixture.ps1 --from-live 调用本程序。
//! 必须显式 --from-live 与 --confirm；调用真实 API 会产生费用。

use std::fs;
use std::path::PathBuf;

use maingodspace_ai::fixture::{append_recording, canonical_json, FixtureIdentity, FixtureRecord};
use maingodspace_ai::gateway::{AiGateway, AiRequest, GatewayConfig, IdentitySeed};
use maingodspace_ai::{CallType, ProviderKind};
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Deserialize)]
struct RefixtureRequest {
    identity: FixtureIdentity,
    system_prompt: String,
    user_prompt: String,
    #[serde(default = "default_visibility")]
    visibility: String,
}

fn default_visibility() -> String {
    "private".into()
}

fn arg_value(args: &[String], key: &str) -> Result<Option<String>, String> {
    let mut i = 0;
    while i < args.len() {
        if args[i] == key {
            return args.get(i + 1).cloned().map(Some)
                .ok_or_else(|| format!("{} 缺少参数值", key));
        }
        i += 1;
    }
    Ok(None)
}

fn has_flag(args: &[String], key: &str) -> bool {
    args.iter().any(|a| a == key)
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let from_live = has_flag(&args, "--from-live");
    let confirm = has_flag(&args, "--confirm");
    if !from_live || !confirm {
        return Err("必须同时显式传入 --from-live 与 --confirm 才会重录（会产生 API 费用）".into());
    }
    let recordings = PathBuf::from(arg_value(&args, "--recordings")?.unwrap_or_else(|| "recordings".into()));
    let constants = PathBuf::from(arg_value(&args, "--constants")?.unwrap_or_else(|| "data/constants.json".into()));
    let config_path = PathBuf::from(arg_value(&args, "--config")?.unwrap_or_else(|| "config.example.json".into()));
    let requests_path = PathBuf::from(arg_value(&args, "--requests")?
        .ok_or_else(|| "缺少 --requests <待重录请求 JSONL>".to_string())?);
    let bump_epoch = has_flag(&args, "--bump-epoch");

    let mut cfg = GatewayConfig::from_constants(&constants)?;
    cfg.provider = ProviderKind::Live;
    cfg.recording_enabled = true;
    cfg.recordings_dir = recordings.clone();
    let config_json: Value = serde_json::from_str(&fs::read_to_string(&config_path)
        .map_err(|e| format!("读取配置失败：{}", e))?)
        .map_err(|e| format!("解析配置失败：{}", e))?;
    let api = config_json.get("api").ok_or_else(|| "配置缺少 api 段".to_string())?;
    cfg.model_name = api.get("model").and_then(Value::as_str)
        .ok_or_else(|| "配置缺少 api.model".to_string())?.to_string();
    cfg.base_url = api.get("base_url").and_then(Value::as_str)
        .ok_or_else(|| "配置缺少 api.base_url".to_string())?.to_string();
    cfg.model_parameters = api.get("model_parameters").cloned().unwrap_or_else(|| serde_json::json!({}));
    cfg.max_tokens = api.get("max_tokens").and_then(Value::as_u64).unwrap_or(cfg.max_tokens as u64) as u32;
    cfg.timeout_seconds = api.get("timeout_seconds").and_then(Value::as_u64).unwrap_or(cfg.timeout_seconds as u64) as u32;
    cfg.api_key = std::env::var(api.get("api_key_env").and_then(Value::as_str)
        .unwrap_or("MGS_AI_API_KEY")).unwrap_or_default();
    if bump_epoch {
        cfg.fixture_epoch = cfg.fixture_epoch.saturating_add(1);
    }

    let requests_text = fs::read_to_string(&requests_path)
        .map_err(|e| format!("读取待重录请求失败：{}", e))?;
    let mut requests: Vec<RefixtureRequest> = Vec::new();
    for (idx, line) in requests_text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() { continue; }
        let req: RefixtureRequest = serde_json::from_str(line)
            .map_err(|e| format!("请求 {} 解析失败：{}", idx + 1, e))?;
        requests.push(req);
    }
    if requests.is_empty() {
        return Err("待重录请求列表为空".into());
    }

    eprintln!("警告：即将向 {} 发起 {} 次真实 API 调用，会产生费用。", cfg.base_url, requests.len());
    let mut gateway = AiGateway::with_default_transport(cfg.clone())?;

    // 覆盖同 hard key 的旧记录（按身份删除，保留其他未过期记录）。
    let replace_keys: Vec<(String, String, u32, CallType, u32)> = requests.iter()
        .map(|r| (
            r.identity.role_id.clone(),
            r.identity.world_id.clone(),
            r.identity.round,
            r.identity.call_type,
            r.identity.call_seq,
        ))
        .collect();
    for file in fs::read_dir(&recordings).map_err(|e| e.to_string())?.flatten() {
        let path = file.path();
        if path.extension().and_then(|s| s.to_str()) != Some("jsonl") { continue; }
        let kept: Vec<String> = fs::read_to_string(&path).map_err(|e| e.to_string())?
            .lines()
            .filter(|line| {
                let parsed: Result<FixtureRecord, _> = serde_json::from_str(line);
                match parsed {
                    Ok(rec) => !replace_keys.iter().any(|k| {
                        k.0 == rec.identity.role_id
                            && k.1 == rec.identity.world_id
                            && k.2 == rec.identity.round
                            && k.3 == rec.identity.call_type
                            && k.4 == rec.identity.call_seq
                    }),
                    Err(_) => false,
                }
            })
            .map(str::to_string)
            .collect();
        fs::write(&path, format!("{}\n", kept.join("\n"))).map_err(|e| e.to_string())?;
    }
    for (idx, r) in requests.iter().enumerate() {
        let mut identity = r.identity.clone();
        identity.fixture_epoch = cfg.fixture_epoch;
        identity.model_name = cfg.model_name.clone();
        identity.model_parameters = canonical_json(&cfg.model_parameters);
        identity.system_prompt_version = cfg.system_prompt_version.clone();
        // prompt_hash 由请求生成方按 build_prompt 实际五段内容计算后随 identity 传入，
        // 重录工具不自行拼装提示词，避免录制出错误哈希。
        let seed = IdentitySeed {
            role_id: identity.role_id.clone(),
            world_id: identity.world_id.clone(),
            round: identity.round,
            call_type: identity.call_type,
            call_seq: identity.call_seq,
            character_card_version: identity.character_card_version.clone(),
            prompt_hash: identity.prompt_hash.clone(),
            world_data_version: identity.world_data_version.clone(),
            rules_version: identity.rules_version.clone(),
        };
        let req = AiRequest {
            seed,
            system_prompt: r.system_prompt.clone(),
            user_prompt: r.user_prompt.clone(),
            visibility: r.visibility.clone(),
            timeout_seconds: cfg.timeout_seconds,
            request_id: format!("refixture-{}-{}", idx, identity.role_id),
        };
        let outcome = gateway.call(&req);
        if let Some(f) = outcome.failure {
            return Err(format!("重录第 {} 条失败：{}", idx + 1, f.message));
        }
        let record = FixtureRecord {
            id: outcome.request_id.clone(),
            identity,
            visibility: if r.visibility == "public" { "public" } else { "private" }.into(),
            request_summary: maingodspace_ai::fixture::request_summary(
                &gateway.identity(&req.seed), cfg.max_tokens),
            response_text: outcome.response_text,
            created_at: "from_live".into(),
        };
        append_recording(&recordings, &record)?;
        println!("已重录 {}（{}）", record.id, record.identity.call_type.as_str());
    }
    println!("重录完成：{} 条；fixture_epoch={}", requests.len(), cfg.fixture_epoch);
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("refixture 失败：{}", e);
        std::process::exit(2);
    }
}
