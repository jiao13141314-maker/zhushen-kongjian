// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! Tauri 2 原生入口：桌面端直接链接 maingodspace-engine，
//! 与 Engine 同进程直连，不另起子进程、不走本地回环服务（验收 27）；
//! UI 只调用合法 Engine 接口（验收 17）。
#![windows_subsystem = "windows"]

mod session;

use maingodspace_engine::intervention::InterventionChoice;
use maingodspace_engine::manual_save::ManualSaveInfo;
use maingodspace_engine::player_intervention::{PlayerCommand, UiView};
use maingodspace_engine::progression::{ProgressionCommand, ProgressionOutcome};
use maingodspace_engine::CommandOutcome;
use session::{ScenarioOption, SessionState, StartOptions, SubmitOutcome};
use tauri::{Manager, State};

#[tauri::command]
fn start_session(state: State<'_, SessionState>, options: StartOptions) -> Result<(), String> {
    state.start(options)
}

/// 只读投影：全部数值来自 Engine 落盘快照与复盘日志。
#[tauri::command]
fn ui_view(state: State<'_, SessionState>) -> Result<UiView, String> {
    state.ui_view()
}

#[tauri::command]
fn roster_preview(
    state: State<'_, SessionState>,
    seed: Option<u64>,
) -> Result<Vec<serde_json::Value>, String> {
    state.roster_preview(seed)
}

#[tauri::command]
fn scenario_preview(state: State<'_, SessionState>) -> Result<Vec<ScenarioOption>, String> {
    state.scenario_preview()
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
fn manual_save_slot(state: State<'_, SessionState>, slot: u32) -> Result<ManualSaveInfo, String> {
    state.manual_save_slot(slot)
}

#[tauri::command]
fn ai_select_next_world(state: State<'_, SessionState>) -> Result<String, String> {
    state.ai_select_next_world()
}

#[tauri::command]
fn set_paused(state: State<'_, SessionState>, paused: bool) -> Result<bool, String> {
    state.set_paused(paused)
}

#[tauri::command]
fn reload_autosave(state: State<'_, SessionState>) -> Result<(), String> {
    state.reload_autosave()
}

#[tauri::command]
fn reset_for_new_game(state: State<'_, SessionState>) -> Result<(), String> {
    state.reset_for_new_game()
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
fn submit_progression_command(
    state: State<'_, SessionState>,
    command: ProgressionCommand,
) -> Result<SubmitOutcome, String> {
    state.submit_progression_command(command)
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
            roster_preview,
            scenario_preview,
            manual_save_info,
            manual_save,
            manual_slots,
            manual_save_slot,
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
