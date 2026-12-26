# 规则速查（RULES.md）

摘录自 `docs/SPEC.md`，机器可读数值位于 `data/constants.json` 与 `data/rules.json`。

- **检定**：3D6 + 属性修正(属性−2) + 技能修正(等级) + 装备修正(适用装备合计 ≤ +2) + 其他修正(≤ +2)，总计封顶 +6 / −3；难度 简单 11 / 普通 14 / 困难 17；`check_attr` 决定属性，不叠加。
- **骰子派生**：`SHA-256(seed, round, action_order, character_id, check_id, re_roll_index)` → 3 个 d6；先排序取 `action_order` 再派生；`re_roll_index` 初掷 0、重掷 1，同一检定最多重掷 1 次。
- **先攻**：`initiative = 2 × 体魄 + 观察`，不掷骰。
- **冲突排序**：`priority(致命>限制>获取>移动>侦察>等待) → initiative → character_id`，纯函数。
- **回合阶段**：`broadcast → communication → private_reply → action → resolve → round_end → (broadcast | world_end)`，`resolve` 可插入 `awaiting_intervention`。
- **结束判定优先级**：`player_aborted > all_dead > world_failed > world_cleared > round_limit_reached`，只写一条 `WorldEnded`，其余进 `dropped_reasons`。
- **AI 预算**：阶段上限 25/25/35 秒，单次超时 20 秒，整回合兜底 90 秒；`calls_per_role_per_round = 5`（3 合法 + 2 纠错余量）；请求发出前原子预占 `request_attempts`，迟到响应丢弃记 `AIRequestLate`。
- **神力**：开局本局可用 = floor(金库 × 0.70)；消费同时扣金库与本局可用；未用额度不扣不返。
