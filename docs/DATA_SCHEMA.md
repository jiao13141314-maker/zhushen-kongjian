# 数据格式定义（DATA_SCHEMA.md）

本文件对应规格第 13 章与 12.1 / 12.2。机器可读的 JSON Schema 位于 `data/schema/`：

| 文件 | 约束对象 |
|---|---|
| `data/schema/character.schema.json` | 角色卡（4.1 / 4.1.2 结构化底线） |
| `data/schema/world.schema.json` | 世界、场景、动作、facts、mutable 白名单 |
| `data/schema/save.schema.json` | 存档快照（12.1，含续跑三字段与 save_seq） |
| `data/schema/event.schema.json` | 事件日志行（12.2，含 save_seq 与新增事件类型） |

## 版本锁定

每个世界实例创建时锁定 `world_data_version`、`rules_version`、`constants_version` 与文件哈希，写入存档 `data_version_lock`。运行中只读锁定版本，修改 `data/` 不得改变旧世界；缺失锁定版本必须明确报错。

## 关键枚举

- `phase`（8 值）：`broadcast` / `communication` / `private_reply` / `action` / `resolve` / `awaiting_intervention` / `round_end` / `world_end`
- `priority`（6 值）：`lethal` > `restrain` > `acquire` > `move` > `recon` > `wait`
- `check_attr`（4 值）：`体魄` / `观察` / `交际` / `意志`
- `severity`（底线）：`absolute` / `strong` / `soft`
- `world_end_reason`（5 值，优先级固定）：`player_aborted` > `all_dead` > `world_failed` > `world_cleared` > `round_limit_reached`

## 存档快照必须包含

- 首个字段 `schema_version`；`save_seq` 正整数，每次落盘 +1，与 manifest 一致。
- `phase` 只取 8 个枚举值；`resolve_cursor`、`pending_prompts`、`handled_decision_ids` 与 `phase` 同快照。
- 所有可变资产状态（金库、本局可用、已花、干预次数、永久成长、记忆体、继承、进度计数器）在同一份快照内，禁止拆文件。
- 两个时钟分开存：`clocks.intervention_clock_remaining` 与 `clocks.ai_clock_remaining`。
- 双槽 `slot_A` / `slot_B` + `manifest`；加载校验顺序：`schema_version` → `manifest` → 快照 JSON 与校验和 → `save_seq` → `phase` 枚举。
- 事件日志每行带 `save_seq`；加载时丢弃 `save_seq > 存档.save_seq` 的行并记 `LogTailTruncated`；状态重建只读存档。

## 数据校验规则（P1 已实现于 maingodspace-core::schema）

- 加载校验阶段上限之和 ≤ 90 秒、单次超时 < 所在阶段上限、`calls_per_role_per_round ≥ 5`、token 硬顶（若配置）≥ 单次上限（输入 3000 / 输出 800）。
- 每个场景 `legal_actions` 必须包含 `wait` 与 `observe`，且不可为空。
- 每个 `fact` 的 `initial_value` 必须落在 `allowed_values` 内；仅 `mutable: true` 的项可被「改写事实」干预。
- 每张角色卡至少一条 `absolute` 底线，且 `trigger`、`forbidden_action`、`refusal_behavior` 非空。
- 属性范围 1～5，技能等级 0～3，装备修正 0～2。
