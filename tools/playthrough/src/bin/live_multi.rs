//! 多 AI 实机试跑：R01 / R02 各自走不同的真实 provider，KP 单独走一个 provider。
//! 只做一次性的 live 试跑工具；不进 cargo test，不写默认存档。

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use maingodspace_ai::gateway::GatewayConfig;
use maingodspace_ai::ProviderKind;
use maingodspace_engine::ai_source::AiDecisionSource;
use maingodspace_engine::command::{DecisionSource, RoleContext, ScriptPayload};
use maingodspace_engine::keeper::{KeeperChoice, KeeperContext};
use maingodspace_engine::schedule::VirtualClock;
use maingodspace_engine::{
    run_world_with_options, CommandOutcome, PlayerCommand, PlayerCommandSink, RunOptions,
    RunRequest,
};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Debug, Deserialize)]
struct ProviderSpec {
    base_url: String,
    model: String,
    api_key: String,
}

#[derive(Debug, Deserialize)]
struct MultiConfig {
    r01: ProviderSpec,
    r02: ProviderSpec,
    kp: ProviderSpec,
    #[serde(default)]
    max_tokens: Option<u32>,
    #[serde(default)]
    timeout_seconds: Option<u32>,
    #[serde(default)]
    temperature: Option<f64>,
}

struct RoutedSource {
    role_sources: BTreeMap<String, AiDecisionSource>,
    keeper: AiDecisionSource,
}

impl DecisionSource for RoutedSource {
    fn decide(&mut self, ctx: &RoleContext<'_>) -> Result<ScriptPayload, String> {
        self.role_sources.get_mut(ctx.character_id)
            .ok_or_else(|| format!("没有为角色 {} 配置 AI provider", ctx.character_id))?
            .decide(ctx)
    }

    fn decide_keeper(&mut self, ctx: &KeeperContext) -> Result<Option<KeeperChoice>, String> {
        self.keeper.decide_keeper(ctx)
    }
}

struct AbortAfterBoundary { calls: u32, at: u32 }

impl PlayerCommandSink for AbortAfterBoundary {
    fn next_command(&mut self) -> Option<PlayerCommand> {
        self.calls += 1;
        if self.calls == self.at {
            Some(PlayerCommand::AbortWorld { reason: "live playtest watchdog reached".into() })
        } else { None }
    }
    fn report(&mut self, _outcome: &CommandOutcome) {}
}

fn arg_value(args: &[String], flag: &str) -> Option<String> {
    args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).cloned()
}

fn build_source(data_dir: &Path, spec: &ProviderSpec, cfg: &MultiConfig) -> Result<AiDecisionSource, String> {
    let mut gateway = GatewayConfig::from_constants(&data_dir.join("constants.json"))?;
    gateway.provider = ProviderKind::Live;
    gateway.strict = false;
    gateway.recording_enabled = false;
    gateway.api_key = spec.api_key.clone();
    gateway.base_url = spec.base_url.clone();
    gateway.model_name = spec.model.clone();
    gateway.max_tokens = cfg.max_tokens.unwrap_or(2000);
    gateway.timeout_seconds = cfg.timeout_seconds.unwrap_or(45);
    gateway.model_parameters = json!({"temperature": cfg.temperature.unwrap_or(0.55)});
    AiDecisionSource::new(data_dir.to_path_buf(), gateway)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let data_dir = PathBuf::from(arg_value(&args, "--data").unwrap_or_else(|| "data".into()));
    let config_path = PathBuf::from(arg_value(&args, "--config").expect("--config <multi-ai.json>"));
    let out_dir = PathBuf::from(arg_value(&args, "--out").expect("--out <dir>"));
    let seed: u64 = arg_value(&args, "--seed").and_then(|s| s.parse().ok()).unwrap_or(5);
    let world_id = arg_value(&args, "--world").unwrap_or_else(|| "W01".into());
    let max_rounds: u32 = arg_value(&args, "--max-rounds").and_then(|s| s.parse().ok()).unwrap_or(18);
    let lineup = vec!["R01".to_string(), "R02".to_string()];
    let cfg: MultiConfig = serde_json::from_str(&std::fs::read_to_string(&config_path).expect("read config"))
        .expect("parse config");
    let r01 = build_source(&data_dir, &cfg.r01, &cfg).expect("R01 provider");
    let r02 = build_source(&data_dir, &cfg.r02, &cfg).expect("R02 provider");
    let kp = build_source(&data_dir, &cfg.kp, &cfg).expect("KP provider");
    let source = RoutedSource {
        role_sources: BTreeMap::from([("R01".to_string(), r01), ("R02".to_string(), r02)]),
        keeper: kp,
    };
    std::fs::create_dir_all(&out_dir).unwrap();
    let save_dir = out_dir.join("save");
    let request = RunRequest {
        world_id: world_id.clone(), seed, data_dir: data_dir.clone(),
        source: Box::new(source), strict: false, clock: Arc::new(VirtualClock::new()),
    };
    let options = RunOptions {
        save_dir: Some(save_dir),
        initial_lineup: Some(lineup.clone()),
        player_commands: Some(Box::new(AbortAfterBoundary { calls: 0, at: max_rounds * 2 })),
        ..RunOptions::default()
    };
    let report = match run_world_with_options(request, options) {
        Ok(r) => r,
        Err(errs) => { eprintln!("LIVE_RUN_FAILED {}", errs.join("；")); std::process::exit(1); }
    };
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for e in &report.events.entries {
        *counts.entry(e.event_type.clone()).or_default() += 1;
    }
    let summary = json!({
        "world_id": report.final_state.world.world_id,
        "seed": seed,
        "lineup": lineup,
        "round": report.final_state.round,
        "world_ended": report.final_state.world_ended,
        "phase": report.final_state.phase,
        "logical_calls": report.final_state.logical_calls,
        "request_attempts": report.final_state.request_attempts,
        "input_tokens_state": report.final_state.input_tokens,
        "output_tokens_state": report.final_state.output_tokens,
        "timed_out": report.timed_out_requests,
        "late_drops": report.late_drops.len(),
        "rejected_actions": report.rejected_actions,
        "event_counts": counts,
    });
    std::fs::write(out_dir.join("summary.json"), serde_json::to_string_pretty(&summary).unwrap()).unwrap();
    let public = report.events.to_jsonl();
    std::fs::write(out_dir.join("events.jsonl"), &public).unwrap();
    println!("{}", serde_json::to_string_pretty(&summary).unwrap());
    println!("\nEVENTS tail:");
    for e in report.events.entries.iter().rev().take(20).rev() {
        let p = serde_json::to_string(&e.payload).unwrap_or_default();
        println!("r{} {} {}", e.round_id, e.event_type, p.chars().take(260).collect::<String>());
    }
}
