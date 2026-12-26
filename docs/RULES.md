# 规则速查（RULES.md）

摘录自 `docs/SPEC.md`，机器可读数值位于 `data/constants.json` 与 `data/rules.json`。

- **检定**：3D6 + 属性修正(属性−2) + 技能修正(等级) + 装备修正(适用装备合计 ≤ +2) + 其他修正(≤ +2)，总计封顶 +6 / −3；难度 简单 11 / 普通 14 / 困难 17；`check_attr` 决定属性，不叠加。
- **骰子派生**：`SHA-256(seed, round, action_order, character_id, check_id, re_roll_index)` → 3 个 d6；先排序取 `action_order` 再派生；`re_roll_index` 初掷 0、重掷 1，同一检定最多重掷 1 次。
- **先攻**：`initiative = 2 × 体魄 + 观察`，不掷骰。
- **冲突排序**：`priority(致命>限制>获取>移动>侦察>等待) → initiative → character_id`，纯函数。
- **回合阶段**：`broadcast → communication → private_reply → action → resolve → round_end → (broadcast | world_end)`，`resolve` 可插入 `awaiting_intervention`。
- **结束判定优先级**：`player_aborted > all_dead > world_failed > world_cleared > round_limit_reached`，只写一条 `WorldEnded`，其余进 `dropped_reasons`。
- **AI 预算**：阶段上限 25/25/35 秒，单次超时 20 秒，整回合兜底 90 秒；`calls_per_role_per_round = 5`（3 合法 + 2 纠错余量）；同一阶段内并发发出、阶段间按序等待；请求发出前原子预占 `request_attempts`，失败/超时/取消不退位；截止后到达的响应丢弃记 `AIRequestLate`（计入 token 与 `request_attempts`，不计 `logical_calls`）；`input_tokens_per_run` / `output_tokens_per_run` 默认 null，配置时 ≥ 3000 / 800，触顶走同一条降级路径。
- **通讯与隐私**：每角色每回合最多主动发起 1 次通讯、最多回应 1 次私聊（额度互不占用）；收到多条私聊自选 1 条回应，其余记「已读未回应」且不通知发送方；发起方 + 回应方最多 2 条消息；私聊正文仅双方与主神复盘可见，公开日志只见「谁与谁私聊」。
- **底线执行**：`severity = absolute` 由 Engine 在动作提交校验时按结构化 `forbidden_action` / `trigger` 强拦截，写 `BoundaryViolation` / `ActionRejected`，允许一次替代行动，仍无效落 `wait`；`strong` / `soft` 由 AI 自主权衡；`exception` 按配置生效并写日志。
- **神力**：开局本局可用 = floor(金库 × 0.70)；消费同时扣金库与本局可用；未用额度不扣不返。
