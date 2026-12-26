# 决策记录（DECISIONS.md）

> 按规格 2.5、14.9、14.10 记录。核心机制的变更必须先在此登记。

## D-001 技术栈选择：首选 Rust + Tauri 2（P1）

- **日期**：2026-12-26
- **状态**：选定首选方案 A，Windows 桌面构建 `not_verified`
- **环境检查原始命令与结果**：

```text
$ rustc --version
rustc 1.99.1 (58cf8f9c3 2026-10-13)
$ cargo --version
cargo 1.99.1 (5f94df478 2026-08-27)
$ node --version
v22.22.3
$ npm --version
12.2.1
$ pnpm --version
12.16.1
$ uname -a
Linux cubebox- 6.6.69-cube.guest.3.3.1.2-gb0027f4cd117 #1 SMP PREEMPT_DYNAMIC Thu Nov 19 20:00:00 CST 2026 x86_64 x86_64 x86_64 GNU/Linux
$ curl -sS -m 10 -o /dev/null -w "%{http_code}\n" https://index.crates.io/config.json
200
```

- **判断**：Rust 工具链与 crates.io 均可用，当前环境是 Linux 沙箱，没有 Windows / MSVC / WebView2，因此无法验证 Tauri 2 的 Windows 打包。按 2.5 的明确规定，「环境限制不构成切栈证据」，记录为 `not_verified` 并继续按首选栈编写代码，**不切换到 Electron / TypeScript**。
- **影响范围**：`packages/core`、`apps/engine`、`packages/ai` 为 Rust workspace crate；`apps/desktop/src-tauri` 为 Tauri 2 壳骨架，Windows EXE 构建需在 Windows 环境执行并验证（本轮不宣称已验证）。
- **未验证项**：Tauri 2 Windows 构建、EXE 双击启动、WebView2 依赖、Windows 原子写盘与目标文件系统行为。

## D-002 P4 公开日志与复盘日志分离、live 传输实现（P4）

- **日期**：2026-12-26
- **状态**：已实施
- **改动**：`EventBuilder::to_jsonl()` 原输出含 `private` 事件，违反规格 7.2「公开日志不得出现私聊正文」；现改为只输出 `public_entries()`，另增 `review_jsonl()` 供主神复盘只读视图（含私聊全文），`hash()` 仍基于全部事件以保持审计完整性。
- **live 传输**：`packages/ai/src/live.rs` 用 `Transport` trait 抽象，默认 `CurlTransport` 调本机 curl 发送 OpenAI-compatible `chat/completions`，密钥经 `--config -` 的 stdin 传入；不新增第三方 crate，保证 `cargo test --offline` 可编译，自动化测试注入 mock transport。
- **版本影响**：未改 `data/prompts/system_v1.md`、`data/constants.json` 价格表、`system_prompt_version` 与 `fixture_epoch`（仍为 1），故无需整批重录 fixture。

## D-003 P5 阶段内并发调度、AIRequestDispatched 与默认脚本底线一致性（P5）

- **日期**：2026-12-26
- **状态**：已实施
- **并发调度**：`apps/engine/src/schedule.rs` 新增 `RequestClock` / `VirtualClock` / `WallClock`、`DispatchResult`、`StageDispatchRecord`、`LateDropRecord` 与 `ParallelDecisionSource`（`std::thread::scope` 真并发）；`DecisionSource::decide_batch` 默认串行以兼容 P3/P4 测试。所有并发请求发出前一次性原子预占 `request_attempts`，失败/超时/取消不退位。
- **新增事件类型**：`AIRequestDispatched`（`packages/core/src/schema.rs` 白名单 26→27、`data/schema/event.schema.json` 同步），payload 含 `request_id`、`stage`、`call_seq`、`dispatched_at_ms`、`effective_timeout_seconds`；用于验收 24「同一回合 3 路并发发出、日志时间戳差 < 2 秒」与验收 52 的 `AIRequestLate` 关联。该事件只含公开元信息，不含提示词或私聊正文。
- **默认脚本与 absolute 底线一致性**：P5 实现 4.1.2 / 9.2 的 absolute 底线强校验后，R03 的 `R03-B01`（`forbidden_action = enter_forbidden_area`，`severity = absolute`）在 S02/S03 的 `forbidden_sign=true` 场景下会拦截原默认脚本中 R03 进入库房的动作。为尊重角色底线，默认脚本改为 R02 撬门、R01 进入库房并取对讲机、R03 守住走廊；P3 验收 36 的动态前置条件重验对象同步由 R03 改为 R01。因此 seed 5 CLI 事件数与日志哈希较 P4 变化（82 events，round=4，`world_cleared`），核心规则、隐私边界与确定性回放不变。
- **版本影响**：未改 `data/prompts/system_v1.md`、`data/constants.json` 价格表、`system_prompt_version` 与 `fixture_epoch`（仍为 1），无需重录 fixture；`event.schema.json` 与 `ALLOWED_EVENT_TYPES` 新增 1 个事件类型。

## 待登记项

后续如修改价格数字、prompt 文案、system prompt 版本、fixture_epoch 或核心机制，须在此追加一行并写明改了什么。
