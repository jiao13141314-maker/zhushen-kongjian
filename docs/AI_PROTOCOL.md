# AI 协议（AI_PROTOCOL.md）

对应 `docs/SPEC.md` 第 6 章，P4 实现。

- **五段提示词顺序固定**：system（`data/prompts/system_v1.md`）→ 角色卡 → 本回合可见信息 → 本回合时序包 → 任务与输出 schema。
- **结构化输出**：只输出一个 JSON 对象，字段 `internal_reasoning_summary`（可选）、`communication`、`action`、`emotion_or_attitude`（可选）、`confidence_or_uncertainty`（可选）；不要求隐藏思维链。
- **fixture 分层**：hard key 7 个（role_id、world_id、round、call_type、call_seq、fixture_epoch、character_card_version）全对才命中；soft key 6 个不一致只警告 `fixture_stale`，`--strict` 才判红；hard 未命中报 `FixtureMiss`，绝不回退 live API。
- **隐私**：公开对话最近 2 回合、每条 200 字；私聊正文仅双方与主神复盘可见；单次输入上限 3000 tokens，角色卡 / 动作集 / 本回合可见信息 / 本回合私聊原文永不裁。
