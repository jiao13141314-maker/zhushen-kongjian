// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 回合引擎骨架。P1 仅建立包与对 Core 的依赖，不实现回合循环（P3）。

pub use maingodspace_core as core;

/// Engine 对外查询入口的占位类型（P3 起实现真实状态查询）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineStatus {
    pub phase: Option<String>,
    pub round: u32,
}
