# AI 协议（AI_PROTOCOL.md）

对应 `docs/SPEC.md` 第 6 章与第 7 章；P4 已实现于 `packages/ai`，Engine 接入点为 `apps/engine/src/ai_source.rs`。

## 五段提示词（6.7，顺序固定）

1. **system**：固定从 `data/prompts/system_v1.md` 读取，代码中绝不内联；版本由 `GatewayConfig.system_prompt_version` 绑定（默认 `system_v1`）。
2. **角色卡**：4.1 全字段（含 `boundaries` 结构化字段与 `speech_style`）。
3. **本回合可见信息**：Engine 生成的场景、可见人物公开状态、已知事实与记忆摘要。
4. **本回合时序包**：最近 2 回合公开通讯摘要 → 本回合该角色参与的私聊原文 → 程序生成的「XX 与 YY 私聊（内容不可见）」行。
5. **任务与输出 schema**：按阶段声明本次提交（communication / private_reply / action），附合法 `action_id` 列表、每个动作的 `target_type` 与 `check_attr`，以及 JSON 输出格式。

`prompt_hash` = SHA-256(规范化后的五段实际请求内容)，确定性、无系统随机源。

## 上下文裁剪与输入预算（6.1）

- 公开对话只带最近 `recent_public_rounds`（2）回合，每条截断 `public_message_max_chars`（200）字符；省略处写「…（省略 N 条）」。
- 私聊只带本回合内该角色参与的一问一答原文，跨回合不重复带；原文不裁。
- 记忆摘要每条 ≤ `memory_max_chars`（80）字、总数 ≤ `memory_max_items`（10）条，超出按时间淘汰最旧。
- 单次输入 token 上限 `input_token_limit`（3000）；超限按「更早的公开对话 → 更早的记忆 → 更早的事件」裁，角色卡、当前动作集、本回合可见信息、本回合私聊原文永不裁。
- token 估算为纯函数（中文/全角 1 字 1 token、ASCII 4 字符 1 token，确定性），累计输入/输出 token 与裁剪次数在 `AiGateway` 统计，P6 接入存档与结算页。

## 结构化输出与有限纠错（6.2 / 6.3）

- 只输出一个 JSON 对象，字段 `internal_reasoning_summary`（可选）、`communication`、`action`、`emotion_or_attitude`（可选）、`confidence_or_uncertainty`（可选）；不要求隐藏思维链。
- 校验 JSON 格式、必需字段、通讯次数（单个对象或 null）、私聊目标合法性、`action_id` ∈ 当前动作集、目标/参数、角色存活与行动能力、模型拒绝、长度截断、结果声明禁语。
- 不合法时由 Engine 的 `run_call_stage` 与 `AiGateway::call_with_validation` 走有限纠错，最多 `structure_retries_max`（2）次纠正/重试尝试；每次纠正递增 `call_seq` 且计入 `request_attempts`，不增加 `logical_calls`；仍失败记录原始输出与错误类别，只隔离该角色。
- 失败分类：鉴权失败、限流、网络错误、单次超时、整回合截止、结构化输出错误、fixture 未命中、stale（严格模式）、模型拒绝、预算耗尽。

## fixture 分层匹配与录制（6.5）

- hard key 7 个：`role_id`、`world_id`、`round`、`call_type`、`call_seq`、`fixture_epoch`、`character_card_version`；全对才命中。
- soft key 6 个：`prompt_hash`、`world_data_version`、`rules_version`、`system_prompt_version`、`model_name`、`model_parameters`；任一不一致记 `fixture_stale` 与过期清单（变化字段 + fixture id），默认只警告，`--strict` 判红。
- 未命中或重复命中立即 `FixtureMiss`，**绝不回退 live API**。
- live 模式每次调用把请求摘要与响应原文追加写入 `recordings/<role_id>-<world_id>.jsonl`；密钥、Authorization 头、本地绝对路径、私聊正文均不入录；私聊记录标 `visibility="private"`，`FixtureStore::entries_for_role` 过滤第三方可见内容。
- 重录：`scripts/refixture.ps1 --from-live --confirm --requests <待重录请求.jsonl> [--bump-epoch]`，需显式双参数确认并提示费用；`scripts/refixture.ps1 --from-live` 单独执行拒绝运行（退出码 2）。
- 换模型或大改提示词时整批 `fixture_epoch +1`，并在 `docs/DECISIONS.md` 记一行。

## live 传输与隐私（6.4 / 7.2 / 7.3）

- `Transport` trait 隔离传输；默认 `CurlTransport` 调用本机 curl 发送 OpenAI-compatible `chat/completions`，密钥通过 `--config -` 的 stdin 传入，不出现在 argv 或录制文件；不新增第三方 crate，保证 `cargo test --offline` 可编译。
- `EventBuilder::to_jsonl()` 只输出公开日志（绝不含私聊正文）；`review_jsonl()` 为主神复盘只读视图，含私聊全文；`entries_for_role(role_id)` 保证第三方上下文与公开日志看不到 `PRIVATE_SECRET_92831`。
