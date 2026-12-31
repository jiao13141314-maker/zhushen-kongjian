// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! Engine CLI：脱离 UI 独立跑完一局并输出结构化日志（验收 2 / 2.4）。
//! 用法：run-engine --world W02 --seed 42 --provider fixture --out logs/run_42.jsonl

use std::env;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use maingodspace_engine::command::{default_script_for_world, DecisionSource};
use maingodspace_engine::schedule::{ParallelDecisionSource, RequestClock, VirtualClock, WallClock};
use maingodspace_engine::{run_world_with_options, RunOptions, RunRequest};

fn arg_value(args: &[String], flag: &str) -> Option<String> {
    args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).cloned()
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let world_id = arg_value(&args, "--world").unwrap_or_else(|| "W01".into());
    let seed = arg_value(&args, "--seed").and_then(|s| s.parse::<u64>().ok()).unwrap_or(42);
    let provider = arg_value(&args, "--provider").unwrap_or_else(|| "fixture".into());
    let out = arg_value(&args, "--out");
    let strict = args.iter().any(|a| a == "--strict");
    let data_dir = arg_value(&args, "--data-dir")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data"));

    if provider != "fixture" {
        eprintln!("错误：当前 Engine CLI 仅支持 fixture provider；live 经 packages/ai 的 AiGateway 使用");
        std::process::exit(2);
    }
    let save_dir = arg_value(&args, "--save-dir").map(PathBuf::from);
    let resume = args.iter().any(|a| a == "--resume");
    let wall_clock = args.iter().any(|a| a == "--wall-clock");
    let clock: Arc<dyn RequestClock> = if wall_clock {
        Arc::new(WallClock)
    } else {
        Arc::new(VirtualClock::new())
    };

    let source: Box<dyn maingodspace_engine::command::DecisionSource> = if wall_clock {
        let fixture = Arc::new(Mutex::new(default_script_for_world(&world_id)));
        Box::new(ParallelDecisionSource::new(clock.clone(), move |ctx| {
            fixture.lock().expect("fixture 锁 poisoned").decide(ctx)
        }))
    } else {
        Box::new(default_script_for_world(&world_id))
    };
    let request = RunRequest {
        world_id,
        seed,
        data_dir,
        source,
        strict,
        clock,
    };
    let options = RunOptions {
        save_dir: save_dir.clone(),
        intervention: None,
        resume,
        player_intervention: None,
        player_commands: None,
        progression_commands: None,

                initial_lineup: None,};
    match run_world_with_options(request, options) {
        Ok(report) => {
            let jsonl = report.events.to_jsonl();
            if let Some(path) = out.as_ref() {
                if let Some(parent) = PathBuf::from(path).parent() {
                    if !parent.as_os_str().is_empty() {
                        fs::create_dir_all(parent).expect("创建日志目录失败");
                    }
                }
                fs::write(path, &jsonl).expect("写入日志失败");
            }
            let end = report.final_state.world_ended.as_ref();
            println!("world_id={} seed={} provider=fixture", report.final_state.world.world_id, seed);
            println!("round={} phase={}", report.final_state.round, report.final_state.phase.as_str());
            println!("world_end_reason={}", end.map(|e| e.reason.as_str()).unwrap_or("none"));
            println!("dropped_reasons={:?}", end.map(|e| e.dropped_reasons.clone()).unwrap_or_default());
            println!("events={} log_sha256={}", report.events.entries.len(), report.events.hash());
            println!("logical_calls={} request_attempts={} rejected_actions={}",
                report.final_state.logical_calls, report.final_state.request_attempts, report.rejected_actions);
            println!("input_tokens={} output_tokens={} late_drops={} timed_out={} cancelled={}",
                report.final_state.input_tokens, report.final_state.output_tokens,
                report.late_drops.len(), report.timed_out_requests, report.cancelled_requests);
            let max_span = report.stage_dispatches.iter().map(|d| d.dispatch_span_ms).max().unwrap_or(0);
            println!("max_dispatch_span_ms={}", max_span);
            if let Some(dir) = save_dir {
                let last = report.save_receipts.last();
                println!("save_dir={} save_writes={} active_slot={} save_seq={}",
                    dir.display(), report.save_receipts.len(),
                    last.map(|r| r.slot.as_str()).unwrap_or("none"),
                    last.map(|r| r.save_seq).unwrap_or(0));
            }
            if let Some(path) = out {
                println!("log_file={}", path);
            }
        }
        Err(errs) => {
            for e in errs {
                eprintln!("Engine 错误：{}", e);
            }
            std::process::exit(1);
        }
    }
}
