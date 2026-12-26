# 《主神空间》单机游戏项目开发规格（索引与 v1.4 变更要点）

- 版本：1.4（整合修订版）
- 文档用途：项目总需求、架构约束、开发计划与验收标准的索引
- 目标平台：Windows 桌面；产品形态：单机、独立窗口、可离线运行（模型 API 调用除外）
- 完整 v1.4 原文（1452 行）由项目需求方以附件提供，本仓库不重复粘贴全文；其余文档按主题拆分：
  - `docs/RULES.md`：规则与关键数字速查
  - `docs/DATA_SCHEMA.md`：数据格式、枚举与 schema 校验规则
  - `docs/AI_PROTOCOL.md`：提示词骨架、结构化输出与 fixture 分层
  - `docs/CHECKLIST_54.md`：第 16 章 54 条最终验收标准原文照录
  - `docs/ACCEPTANCE.md`：54 条验收索引与 P1–P4 实测结果
  - `docs/DECISIONS.md`：技术栈与架构决策记录

## 核心设计原则

「AI 决定意图，程序决定事实。」任何 AI 文本都不能直接改变游戏世界的客观状态。

## v1.4 变更记录（相对 v1.3 的四处缺口修补）

v1.4 只补「中断续跑、结束裁决、并发预算、重掷时点」四处缺口，不改玩法、不改 v1.3 已定的数字（25/25/35、90 秒兜底、5 次额度、价格表）。

1. **中断续跑与幂等（3.4 / 9.5 / 12.1）**：新增 `resolve_cursor`、`pending_prompts`、`handled_decision_ids`；一个行动的整组结果落盘后才推进游标；恢复顺序为「校验游标与 phase 一致 → 续弹窗 → 续结算」；重复 `decision_id` 记 `DuplicateDecisionIgnored`。
2. **世界结束的裁决（3.5）**：只在 resolve 全部完成且弹窗队列清空后判一次；优先级 `player_aborted > all_dead > world_failed > world_cleared > round_limit_reached`，只取第一条，其余写 `WorldEnded.dropped_reasons`；`WorldEnded` 只写一次并锁存。
3. **预算与并发（6.6）**：请求发出前原子预占 `request_attempts` 位，失败/取消不退；阶段或整回合截止后到达的响应丢弃并记 `AIRequestLate`；单局 token 硬顶 `input_tokens_per_run` / `output_tokens_per_run`（默认 null）；2 次余量由结构纠错与网络重试共用，网络重试默认 0。
4. **重掷的时点（5.6.1 / 9.2）**：骰子派生增加第六个字段 `re_roll_index`（初掷 0、重掷 1）；同一检定最多重掷 1 次；只在本回合 resolve 内、`CheckResolved` 之后、下游伤害/资源结算尚未落盘时可用。
5. **一致性与存档（2.2 / 12.1 / 12.2）**：Engine 内部四模块分文件（不新增 crate/进程）；所有可变资产状态写在同一份存档快照；新增 `save_seq`，事件日志每行带之，加载时截断尾部并记 `LogTailTruncated`；状态重建只读存档、不读日志；加载校验顺序 `schema_version → manifest → 快照校验和 → save_seq → phase 枚举`。
6. **验收与排期（14.1.1 / 15 / 16 / 18）**：新增 51～54 条验收；V0.4（P8）可延后到 v1.4 里程碑，不阻塞 V0.3 试玩闭环。
7. **未采纳（保留原样）**：不改事件溯源、不引入全局 commit_id/事务表、不砍「改写事实」与「重掷」、不改 25/25/35 与 90 秒兜底及 `calls_per_role_per_round = 5`。

## 执行纪律

按 14.1.1 的 P1–P8 分阶段推进，每次只做一个 P，完成并汇报、经用户确认后再进入下一个；禁改清单见原规格 14.10。
