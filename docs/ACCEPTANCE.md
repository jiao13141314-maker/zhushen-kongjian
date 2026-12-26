# 验收索引（ACCEPTANCE.md）

完整 54 条原文见 `docs/CHECKLIST_54.md`（规格第 16 章）；阶段归属见规格 14.1.1。

## P1 已覆盖（自动化，断网）

| 项 | 测法 | 状态 |
|---|---|---|
| 3 部分 / 18 / 19 | `data/` 全量 schema 校验；Core 断网单测；价格表来自外部 `constants.json` | 已通过（19 tests，P1 实测） |
| 21（部分） | `attr_modifier_table_matches_spec_5_2`、`attr_modifier_table_and_check_3d6` | 已通过 |
| 22（部分） | `conflict_order_is_deterministic_100_repeats` | 已通过 |
| 43（部分） | `dice_derivation_is_independent_of_arrival_order` | 已通过 |

## P2 已覆盖（自动化，断网）

命令：`cargo test --workspace --offline`（Core 18 个单元测试 + 13 个集成测试 = 31 passed，0 failed）。

| 项 | 对应测试 / 纯函数 | 状态 |
|---|---|---|
| 3（Core 规则单测） | `p2_acceptance_3_price_table_and_check_chain_deterministic`、`check::tests::*`、`price::tests::*` | 已通过 |
| 20（Core 事件链完整性） | `p2_acceptance_20_event_chain_is_replayable`、`event::audit_action_chain` | 已通过（Engine 端日志回放待 P3） |
| 21（5.2 修正映射与边界） | `p2_acceptance_21_attr_skill_equipment_bounds_and_caps` | 已通过 |
| 22（5.6 冲突排序） | `p2_acceptance_22_conflict_order_same_door_100_repeats` | 已通过 |
| 42（阶段时限纯计算） | `p2_acceptance_42_stage_deadlines_and_timeout_truncation`、`budget::effective_request_timeout` | 已通过（Engine 端实际超时收尾待 P3） |
| 43（5.6.1 骰子派生） | `p2_acceptance_43_dice_derivation_100_repeats_and_check_id_separation` | 已通过 |
| 44（预算计算与计数分离） | `p2_acceptance_44_budget_logical_vs_request_attempts`、`budget::reserve_attempt` | 已通过（Engine 端实际并发预占待 P3/P5） |

P2 行内依赖 Engine 运行时的验收（2 `run-engine.ps1 --provider fixture`、7 `narration_rejected`、20 `log_replay`、42 `stage_deadline`、44 `call_budget_split`）在 P3 实现 Engine 后按行实跑，未运行不标「已通过」。

## 后续阶段

P3–P8 其余逐项验收在对应阶段实际运行后填写原始输出，未运行不得标「已通过」。
