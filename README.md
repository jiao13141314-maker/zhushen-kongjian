# 《主神空间》（MainGodSpace）

Windows 单机桌面游戏：**AI 决定意图，程序决定事实**。玩家扮演主神，AI 扮演自主轮回者；世界、场景、动作、检定、伤害、物品与结算全部由确定性程序规则控制。

> 当前进度：**P3（Engine 回合循环与终端）已完成**。包含数据结构、schema、Core 纯规则、预算与事件链审计、Engine 五阶段回合循环、确定性 CLI 与 44 个断网测试；AI 网关（P4）、多角色隐私（P5）、存档双槽（P6）、桌面 UI（P7）尚未实现。Windows Tauri 2 打包与 PowerShell 实跑在 Linux 沙箱中为 `not_verified`（见 `docs/DECISIONS.md`）。

## 目录结构

```text
apps/desktop/       Tauri 2 桌面壳 + React/TS 界面（P1 骨架，P7 实现）
apps/engine/        回合引擎库 + CLI 入口（P3 已实现五阶段循环与 fixture CLI）
packages/core/      纯规则核心：检定、排序、骰子派生、价格、schema 校验
packages/ai/        AI 网关 live / fixture（P1 骨架，P4 实现）
data/               可编辑 JSON 数据、system prompt、JSON Schema
docs/               SPEC.md / RULES.md / AI_PROTOCOL.md / DATA_SCHEMA.md / ACCEPTANCE.md / DECISIONS.md
recordings/         模型响应录制与 fixture（P4 起填充）
scripts/            PowerShell 脚本与同名 .cmd 包装
```

## 环境要求

- Rust 1.99+（cargo / rustc）
- Windows 桌面打包（待 P7 验证）：MSVC、WebView2、Node.js、Tauri CLI
- 自动化测试不需要网络，也不需要任何 API Key

## 运行测试

```bash
# 断网运行全部 workspace 测试（P3：44 passed，0 failed，0 warning）
cargo test --workspace --offline

# 仅 Core 纯规则与数据校验
cargo test -p maingodspace-core --offline

# Engine 独立跑完一局并输出 JSONL 事件日志（fixture，不调用 API）
cargo run --offline -q -p maingodspace-engine -- --world W01 --seed 5 --provider fixture --out logs/run_W01_5.jsonl
```

Windows 下可双击 `scripts/test-all.cmd`、`scripts/test-core.cmd`，或运行 `scripts/run-engine.ps1 --provider fixture`（`.cmd` 包装绕过默认 Restricted 执行策略；PowerShell 实跑在 Windows 环境下仍为 `not_verified`）。

## 配置 API

复制 `config.example.json` 为本地配置，密钥**不要写进文件**，通过环境变量 `MGS_AI_API_KEY` 提供。自动化测试默认使用 fixture 模式，不调用真实 API、不产生费用。

## 存档位置

Windows 默认 `%APPDATA%/MainGodSpace/`，采用双槽 `slot_A / slot_B` + `manifest` + 事件日志；所有可变资产状态在同一份快照内。P1 尚未实现落盘逻辑，P6 实现。

## 常见故障

| 现象 | 处理 |
|---|---|
| `cargo test` 提示离线缺依赖 | 先联网执行一次 `cargo test --workspace` 拉取依赖，之后即可 `--offline` |
| Windows 双击 `.ps1` 被拦 | 改用同名 `.cmd` 包装（已随附） |
| 数据加载报 schema 错误 | 按错误清单修改 `data/` 对应 JSON；不猜字段自动迁移 |
| Tauri Windows 打包失败 | 当前为 `not_verified`，需在 Windows 环境安装 MSVC + WebView2 后按 2.5 记录证据，不得据此切栈 |

## 开发纪律

按 `docs/SPEC.md` 第 14.1.1 节 P1–P8 分阶段推进，每次只做一个 P，完成并汇报、经用户确认后再进入下一个。禁改清单见 `docs/SPEC.md` 14.10。
