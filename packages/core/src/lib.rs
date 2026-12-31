// Windows 构建未验证（Linux 沙箱，见 docs/DECISIONS.md D-001）。
//! 《主神空间》纯规则核心：无 IO、无 UI、无网络、无系统随机源。
//! 随机数由 Engine 通过 5.6.1 确定性派生函数注入。

pub mod budget;
pub mod check;
pub mod conflict;
pub mod damage;
pub mod dice;
pub mod event;
pub mod innate;
pub mod model;
pub mod price;
pub mod progression;
pub mod schema;
pub mod talents;
