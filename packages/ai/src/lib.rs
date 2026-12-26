// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! AI 网关骨架。P4 实现 live / fixture 双 provider 与结构化输出校验。

pub use maingodspace_core as core;

/// AI 网关 provider 类型（规格 6.5）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderKind {
    Live,
    Fixture,
}
