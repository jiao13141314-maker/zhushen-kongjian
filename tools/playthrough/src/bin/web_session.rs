//! 《主神空间》本机网页版的单局进程。仅通过父进程的 JSON 行管道通信。
//! 不读取网页指定的路径。仅 --sol 专用入口可启用角色模型，与桌面端复用 SessionState。
#![allow(dead_code)]
#[path = "../../../../apps/desktop/src-tauri/src/session.rs"]
mod session;
#[path = "../../../../apps/desktop/src-tauri/src/caption_voice.rs"]
mod caption_voice;

use serde::{de::DeserializeOwned, Serialize};
use serde_json::{json, Value};
use session::{SessionState, StartOptions};
use std::io::{self, BufRead, Write};

fn value<T: Serialize>(v: T) -> Result<Value, String> {
    serde_json::to_value(v).map_err(|e| e.to_string())
}

fn read<T: DeserializeOwned>(v: &Value, field: &str) -> Result<T, String> {
    serde_json::from_value(v[field].clone()).map_err(|e| format!("参数 {field} 有误：{e}"))
}

fn call(s: &SessionState, save: &str, request: &Value) -> Result<Value, String> {
    let args = &request["args"];
    match request["method"].as_str().unwrap_or_default() {
        "start_session" => {
            let mut options: StartOptions = read(args, "options")?;
            options.save_dir = save.to_owned();
            s.start(options)?;
            Ok(Value::Null)
        }
        "roster_preview" => value(s.roster_preview()?),
        "scenario_preview" => value(s.scenario_preview()?),
        "has_ai_config" => Ok(Value::Bool(s.has_ai_config())),
        "autosave_info" => value(s.autosave_info(Some(save.into()))?),
        "manual_slots" => value(s.manual_slots(Some(save.into()))?),
        "manual_save_slot" => value(s.manual_save_slot(read(args, "slot")?)?),
        "delete_manual_slot" => value(s.delete_manual_slot(Some(save.into()), read(args, "slot")?)?),
        "delete_autosave" => value(s.delete_autosave(Some(save.into()))?),
        "reload_autosave" => value(s.reload_autosave()?),
        "reset_for_new_game" => value(s.reset_for_new_game_at(Some(std::path::Path::new(save)))?),
        "set_playback_busy" => value(s.set_playback_busy(read(args, "busy")?)?),
        "skip_playback" => value(s.skip_playback()?),
        "set_observation_delay" => value(s.set_observation_delay(read(args, "delayMs")?)?),
        "set_paused" => value(s.set_paused(read(args, "paused")?)?),
        "submit_command" => value(s.submit_command(read(args, "command")?)?),
        "submit_death_choice" => value(s.submit_death_choice(
            read(args, "decisionId")?, read(args, "characterId")?, read(args, "choice")?,
        )?),
        "submit_progression_command" => value(s.submit_progression_command(read(args, "command")?)?),
        "ai_select_next_world" => value(s.vote_for_lineup(read(args, "participantIds")?)?),
        "save_remaining_clock" => value(s.save_remaining_clock()?),
        "poll_session" => value(s.poll_session(read(args, "known")?)?),
        "last_error" => value(s.last_error()),
        "web_status" => {
            let i = s.inner.lock().map_err(|e| e.to_string())?;
            Ok(json!({"running":i.running, "paused":i.paused, "delay":i.observation_delay_ms}))
        }
        "web_leave" => {
            let _ = s.set_paused(true);
            value(s.save_remaining_clock()?)
        }
        _ => Err("不支持的网页操作".into()),
    }
}

fn main() -> io::Result<()> {
    if std::env::args().nth(1).as_deref() == Some("--caption-voice") {
        let line: caption_voice::Caption = serde_json::from_reader(io::stdin().lock())?;
        let wave = line.wave().map_err(io::Error::other)?;
        return io::stdout().lock().write_all(&wave);
    }
    let sol = std::env::args().nth(1).as_deref() == Some("--sol")
        && std::env::var("MGS_ROLE_AI").as_deref() == Ok("codex-sol")
        && std::env::var("MGS_OFFLINE").as_deref() != Ok("1");
    // D-033 desktop API routing is also available to the web session. The
    // local server sets MGS_AI_CONFIG to the per-character ai_config.json;
    // leaving it unset/keeping MGS_OFFLINE=1 gives the old pure-local mode.
    let api = !sol
        && std::env::var("MGS_OFFLINE").as_deref() != Ok("1")
        && std::env::var("MGS_AI_CONFIG").ok().is_some_and(|p| !p.trim().is_empty());
    if !sol && !api {
        std::env::set_var("MGS_OFFLINE", "1");
        std::env::remove_var("MGS_ROLE_AI");
    }
    let save = std::env::var("MGS_WEB_SAVE_DIR").expect("请通过本机网页服务启动");
    assert!(std::path::Path::new(&save).is_absolute());
    let s = SessionState::default();
    s.set_observation_delay(18000).unwrap();
    let mut output = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let Ok(request) = serde_json::from_str::<Value>(&line?) else { continue; };
        let id = &request["id"];
        let response = match call(&s, &save, &request) {
            Ok(v) => json!({"id":id,"result":v}),
            Err(e) => json!({"id":id,"error":e}),
        };
        writeln!(output, "{response}")?;
        output.flush()?;
    }
    let _ = s.save_remaining_clock();
    Ok(())
}
