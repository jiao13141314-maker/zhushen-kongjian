# 《主神空间》（MainGodSpace）

Windows 单机桌面游戏：**AI 决定意图，程序决定事实**。玩家扮演主神，AI 扮演自主轮回者；世界、场景、动作、检定、伤害、物品与结算全部由确定性程序规则控制。

> 当前进度：**P8（永久成长与多周目）已完成**。包含数据结构、schema、Core 纯规则、预算与事件链审计、Engine 五阶段回合循环与确定性 CLI、AI 网关 live/fixture 双模式、五段提示词、上下文裁剪、结构化输出有限纠错、fixture 分层匹配与脱敏录制、阶段内并发发出与原子预占、硬超时与迟到响应丢弃、token 硬顶、私聊额度隔离与 absolute 底线强校验、双槽原子写与断点续跑、三栏桌面 UI、只读复盘抽屉、免死弹窗队列、空投/改写事实/重掷/奖励/中止世界干预台与同进程直连 Engine，以及空间等级、永久天赋池、死亡记忆体、属性/技能继承、程序生成招募、成就与进度计数器、跨周目携带与桌面永久成长抽屉，共 **88 个断网测试**。Windows Tauri 2 打包、EXE 启动与 PowerShell 实跑在 Linux 沙箱中为 `not_verified`（见 `docs/DECISIONS.md` D-001 / D-005 / D-006 / D-007）。

## 目录结构

```text
apps/desktop/       Tauri 2 桌面壳 + React/TS 三栏 UI（P7：直连 Engine、只读复盘抽屉、免死弹窗、干预台；P8：永久成长抽屉与局间裁定通道）
apps/engine/        回合引擎库 + CLI 入口（P3 五阶段循环与 fixture CLI；P4 接入 ai_source；P5 并发调度与隐私/底线强校验；P6 双槽持久化与断点续跑；P7 主神干预指令、重掷窗口与 UI 只读投影；P8 成长指令裁定、成长只读投影、局间裁定、结算计数器与跨周目携带）
packages/core/      纯规则核心：检定、排序、骰子派生、价格、事件链审计与预算纯函数、schema 校验、永久成长与招募/继承纯函数
packages/ai/        AI 网关（P4）：live/fixture、提示词、上下文裁剪、结构化输出、录制与 refixture
data/               可编辑 JSON 数据、system prompt、JSON Schema
docs/               SPEC.md / RULES.md / AI_PROTOCOL.md / DATA_SCHEMA.md / ACCEPTANCE.md / DECISIONS.md
recordings/         模型响应录制与 fixture（live 录制写入，自动化测试用临时目录）
scripts/            PowerShell 脚本与同名 .cmd 包装
```

## 环境要求

- Rust 1.99+（cargo / rustc）
- Windows 桌面打包（P7 已实现，Windows 构建 `not_verified`）：MSVC、WebView2、Node.js、Tauri CLI
- 自动化测试不需要网络，也不需要任何 API Key

## 运行测试

```bash
# 断网运行全部 workspace 测试（P8：88 passed，0 failed，0 warning）
cargo test --workspace --offline

# 断网静态检查（P8 终态：0 warning / 0 error）
cargo clippy --workspace --all-targets --offline -- -D warnings

# 桌面前端类型检查与构建（P8 三栏 UI + 永久成长抽屉；Windows 原生打包另需 MSVC + WebView2）
cd apps/desktop && npm install --allow-remote=all && npm run build

# 仅 Core 纯规则与数据校验 / 仅 AI 网关与 fixture 回放
cargo test -p maingodspace-core --offline
cargo test -p maingodspace-ai --offline

# Engine 独立跑完一局并输出公开 JSONL 事件日志（fixture，不调用 API）
cargo run --offline -q -p maingodspace-engine -- --world W01 --seed 5 --provider fixture --out logs/run_W01_5.jsonl

# 使用真实墙钟与并发调度发出阶段内请求（验收 24 日志时间戳差 < 2 秒）
cargo run --offline -q -p maingodspace-engine -- --world W01 --seed 5 --provider fixture --wall-clock --out logs/run_W01_5_wall.jsonl

# 双槽存档落盘（slot_A / slot_B + manifest + 公开/复盘日志）与断点续跑
cargo run --offline -q -p maingodspace-engine -- --world W01 --seed 5 --provider fixture --save-dir .mgs-save --out logs/run.jsonl
cargo run --offline -q -p maingodspace-engine -- --world W01 --seed 5 --provider fixture --save-dir .mgs-save --resume --out logs/resume.jsonl
```

Windows 下可双击 `scripts/test-all.cmd`、`scripts/test-core.cmd`，或运行 `scripts/run-engine.ps1 --provider fixture`（`.cmd` 包装绕过默认 Restricted 执行策略；PowerShell 实跑在 Windows 环境下仍为 `not_verified`）。

## 配置 API

复制 `config.example.json` 为本地配置，密钥**不要写进文件**，通过环境变量 `MGS_AI_API_KEY` 提供。自动化测试默认使用 fixture 模式，不调用真实 API、不产生费用。

live 重录需显式确认且会产生费用：`scripts/refixture.ps1 --from-live --confirm --requests <待重录请求.jsonl> [--bump-epoch]`；仅传 `--from-live` 会拒绝执行（退出码 2）。录制文件只含请求摘要与响应原文，密钥、Authorization 头、本地绝对路径与私聊正文均不入录。

## 存档位置

Windows 默认 `%APPDATA%/MainGodSpace/`，采用双槽 `slot_A / slot_B` + `manifest.json` + `events.jsonl`（公开）+ `review.jsonl`（主神复盘）；所有可变资产状态、续跑三字段与双时钟在同一份快照内。唯一临时文件 `flush/sync_all/rename` 原子写，新槽校验和验证通过后才更新 manifest；损坏时指出坏文件、错误类型与可恢复槽位，不静默重置。加载按 `schema_version → manifest → 槽 JSON/校验和 → save_seq → phase → 数据版本锁` 顺序校验，并截断 `save_seq` 大于存档的日志尾部。

## 常见故障

| 现象 | 处理 |
|---|---|
| `cargo test` 提示离线缺依赖 | 先联网执行一次 `cargo test --workspace` 拉取依赖，之后即可 `--offline` |
| Windows 双击 `.ps1` 被拦 | 改用同名 `.cmd` 包装（已随附） |
| 数据加载报 schema 错误 | 按错误清单修改 `data/` 对应 JSON；不猜字段自动迁移 |
| Tauri Windows 打包失败 | 当前为 `not_verified`，需在 Windows 环境安装 MSVC + WebView2 后按 2.5 记录证据，不得据此切栈 |

## 开发纪律

按 `docs/SPEC.md` 第 14.1.1 节 P1–P8 分阶段推进，每次只做一个 P，完成并汇报、经用户确认后再进入下一个。禁改清单见 `docs/SPEC.md` 14.10。
