// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 回合引擎：CLI 与桌面端调用同一套函数（规格 2.5）。

pub mod ai_source;
pub mod command;
pub mod events;
pub mod intervention;
pub mod persistence;
pub mod schedule;
pub mod state;
pub mod turn;

pub use maingodspace_core as core;
pub use turn::{run_world, run_world_with_options, RunOptions, RunReport, RunRequest, StageDeadlineRecord};
