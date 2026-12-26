# 验收索引（ACCEPTANCE.md）

完整 54 条原文见 `docs/CHECKLIST_54.md`（规格第 16 章）；阶段归属见规格 14.1.1。

## P1 已覆盖（自动化，断网）

| 项 | 测法 | 状态 |
|---|---|---|
| 3 部分 / 18 / 19 | `data/` 全量 schema 校验；Core 断网单测；价格表来自外部 `constants.json` | 已通过（19 tests） |
| 21（部分） | `attr_modifier_table_matches_spec_5_2`、`attr_modifier_table_and_check_3d6` | 已通过 |
| 22（部分） | `conflict_order_is_deterministic_100_repeats` | 已通过 |
| 43（部分） | `dice_derivation_is_independent_of_arrival_order` | 已通过 |

## 后续阶段

P2–P8 逐项验收在对应阶段实际运行后填写原始输出，未运行不得标「已通过」。
