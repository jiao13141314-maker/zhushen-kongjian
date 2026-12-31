// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 回合引擎：CLI 与桌面端调用同一套函数（规格 2.5）。

pub mod ai_source;
pub mod arena;
pub mod deduction;
mod classic;
mod drama;
mod hunt;
mod night_shift;
pub mod command;
mod ensemble;
pub mod combat;
pub mod events;
pub mod growth_view;
pub mod innate;
pub mod insight;
mod common_talents;
mod innate_space;
pub mod intervention;
pub mod keeper;
pub mod manual_save;
pub mod party;
pub mod persistence;
pub mod player_intervention;
pub mod progression;
pub mod schedule;
pub mod shop;
pub mod state;
pub mod turn;

pub use maingodspace_core as core;
pub use player_intervention::{
    apply_player_command, apply_settlement_income, intervention_available, price_of, project_ui,
    CommandOutcome, CommandStatus, InterventionEntryView, InterventionPromptView, PlayerCommand,
    PlayerCommandSink, PlayerInterventionHook, RerollContext, RewardKind, UiView,
};
pub use progression::{compute_settlement, SettlementIncome};
pub use turn::{run_world, run_world_with_options, RunOptions, RunReport, RunRequest, StageDeadlineRecord};
