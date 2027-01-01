// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! Tauri 2 原生入口：桌面端直接链接 maingodspace-engine，
//! 与 Engine 同进程直连，不另起子进程、不走本地回环服务（验收 27）；
//! UI 只调用合法 Engine 接口（验收 17）。
#![windows_subsystem = "windows"]

mod session;
mod caption_voice;

#[tauri::command]
async fn read_caption(line: caption_voice::Caption) -> Result<tauri::ipc::Response, String> {
    tauri::async_runtime::spawn_blocking(move || line.wave().map(tauri::ipc::Response::new))
        .await.map_err(|e| format!("朗读任务中断：{e}"))?
}

use maingodspace_engine::intervention::InterventionChoice;
use maingodspace_engine::manual_save::ManualSaveInfo;
use maingodspace_engine::player_intervention::{PlayerCommand, UiView};
use maingodspace_engine::progression::{ProgressionCommand, ProgressionOutcome};
use maingodspace_engine::CommandOutcome;
use session::{ScenarioOption, SessionState, StartOptions, SubmitOutcome};
use tauri::{Manager, State};

#[tauri::command]
async fn start_session(state: State<'_, SessionState>, options: StartOptions) -> Result<(), String> {
    let session = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || session.start(options))
        .await
        .map_err(|e| format!("会话任务中断：{e}"))?
}

#[tauri::command]
async fn poll_session(state: State<'_, SessionState>, known: Option<u64>) -> Result<session::SessionPoll, String> {
    let session = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || session.poll_session(known))
        .await
        .map_err(|e| format!("读取会话中断：{e}"))?
}

/// 只读投影：全部数值来自 Engine 落盘快照与复盘日志。
#[tauri::command]
fn ui_view(state: State<'_, SessionState>) -> Result<UiView, String> {
    state.ui_view()
}

#[tauri::command]
fn roster_preview(state: State<'_, SessionState>) -> Result<Vec<serde_json::Value>, String> {
    state.roster_preview()
}

#[tauri::command]
fn scenario_preview(state: State<'_, SessionState>) -> Result<Vec<ScenarioOption>, String> {
    state.scenario_preview()
}

#[tauri::command]
fn autosave_info(state: State<'_, SessionState>, save_dir: Option<String>) -> Result<Option<ManualSaveInfo>, String> {
    state.autosave_info(save_dir)
}

#[tauri::command]
fn has_ai_config(state: State<'_, SessionState>) -> bool {
    state.has_ai_config()
}

#[tauri::command]
fn set_playback_busy(state: State<'_, SessionState>, busy: bool) -> Result<(), String> {
    state.set_playback_busy(busy)
}

#[tauri::command]
fn skip_playback(state: State<'_, SessionState>) -> Result<(), String> {
    state.skip_playback()
}

#[tauri::command]
fn set_observation_delay(state: State<'_, SessionState>, delay_ms: u64) -> Result<(), String> {
    state.set_observation_delay(delay_ms)
}

#[tauri::command]
fn manual_save_info(
    state: State<'_, SessionState>,
    save_dir: Option<String>,
) -> Result<Option<ManualSaveInfo>, String> {
    state.manual_save_info(save_dir)
}

#[tauri::command]
fn manual_save(state: State<'_, SessionState>) -> Result<ManualSaveInfo, String> {
    state.manual_save()
}

#[tauri::command]
fn manual_slots(
    state: State<'_, SessionState>,
    save_dir: Option<String>,
) -> Result<Vec<Option<ManualSaveInfo>>, String> {
    state.manual_slots(save_dir)
}

#[tauri::command]
async fn manual_save_slot(state: State<'_, SessionState>, slot: u32) -> Result<ManualSaveInfo, String> {
    let session = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || session.manual_save_slot(slot))
        .await
        .map_err(|e| format!("会话任务中断：{e}"))?
}

#[tauri::command]
async fn delete_manual_slot(state: State<'_, SessionState>, slot: u32, save_dir: Option<String>) -> Result<(), String> {
    let session = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || session.delete_manual_slot(save_dir, slot))
        .await
        .map_err(|e| format!("会话任务中断：{e}"))?
}

#[tauri::command]
async fn delete_autosave(state: State<'_, SessionState>, save_dir: Option<String>) -> Result<(), String> {
    let session = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || session.delete_autosave(save_dir))
        .await
        .map_err(|e| format!("会话任务中断：{e}"))?
}

#[tauri::command]
async fn ai_select_next_world(state: State<'_, SessionState>, participant_ids: Option<Vec<String>>) -> Result<String, String> {
    // 玩家投票使用同步网关，避免阻塞 WebView 的消息循环。
    let session = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || session.vote_for_lineup(participant_ids))
        .await
        .map_err(|err| format!("AI 选本任务中断：{err}"))?
}

#[tauri::command]
fn set_paused(state: State<'_, SessionState>, paused: bool) -> Result<bool, String> {
    state.set_paused(paused)
}

#[tauri::command]
async fn reload_autosave(state: State<'_, SessionState>) -> Result<(), String> {
    let session = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || session.reload_autosave())
        .await
        .map_err(|e| format!("会话任务中断：{e}"))?
}

#[tauri::command]
async fn reset_for_new_game(state: State<'_, SessionState>) -> Result<(), String> {
    let session = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || session.reset_for_new_game())
        .await
        .map_err(|e| format!("会话任务中断：{e}"))?
}

/// 提交干预意图，由 Engine 在阶段边界统一裁定、扣费并落盘。
#[tauri::command]
fn submit_command(
    state: State<'_, SessionState>,
    command: PlayerCommand,
) -> Result<SubmitOutcome, String> {
    state.submit_command(command)
}

/// 免死弹窗只接受「干预」与「不干预」两种明确选择。
#[tauri::command]
fn submit_death_choice(
    state: State<'_, SessionState>,
    decision_id: String,
    character_id: String,
    choice: InterventionChoice,
) -> Result<SubmitOutcome, String> {
    state.submit_death_choice(decision_id, character_id, choice)
}

/// 提交永久成长意图，由 Engine 在阶段边界或局间统一裁定（11.1～11.6）。
#[tauri::command]
async fn submit_progression_command(
    state: State<'_, SessionState>,
    command: ProgressionCommand,
) -> Result<SubmitOutcome, String> {
    let session = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || session.submit_progression_command(command))
        .await
        .map_err(|e| format!("会话任务中断：{e}"))?
}

#[tauri::command]
fn recent_outcomes(state: State<'_, SessionState>) -> Vec<CommandOutcome> {
    state.recent_outcomes()
}

#[tauri::command]
fn recent_progression_outcomes(state: State<'_, SessionState>) -> Vec<ProgressionOutcome> {
    state.recent_progression_outcomes()
}

#[tauri::command]
fn last_error(state: State<'_, SessionState>) -> Option<String> {
    state.last_error()
}

/// 9.5 正常关闭窗口：保存 awaiting_intervention 与剩余倒计时。
#[tauri::command]
fn save_remaining_clock(state: State<'_, SessionState>) -> Result<(), String> {
    state.save_remaining_clock()
}

fn main() {
    tauri::Builder::default()
        // 应用内自动更新：签名校验由 tauri-plugin-updater 用 tauri.conf.json 的 pubkey 强制执行。
        .plugin(tauri_plugin_updater::Builder::new().build())
        // 安装更新后重启应用（process:default 权限对应此插件）。
        .plugin(tauri_plugin_process::init())
        .manage(SessionState::default())
        .invoke_handler(tauri::generate_handler![
            start_session,
            ui_view,
            poll_session,
            read_caption,
            roster_preview,
            scenario_preview,
            autosave_info,
            has_ai_config,
            set_observation_delay,
            set_playback_busy,
            skip_playback,
            manual_save_info,
            manual_save,
            manual_slots,
            manual_save_slot,
            delete_manual_slot,
            delete_autosave,
            ai_select_next_world,
            set_paused,
            reload_autosave,
            reset_for_new_game,
            submit_command,
            submit_death_choice,
            submit_progression_command,
            recent_outcomes,
            recent_progression_outcomes,
            last_error,
            save_remaining_clock,
        ])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                if let Some(state) = window.try_state::<SessionState>() {
                    let _ = state.save_remaining_clock();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("启动主神空间桌面端失败");
}
