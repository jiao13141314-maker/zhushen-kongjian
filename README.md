# 《主神空间》（MainGodSpace）

Windows 单机桌面游戏：**AI 决定意图，程序决定事实**。玩家扮演主神，AI 扮演自主轮回者；世界、场景、动作、检定、伤害、物品与结算全部由确定性程序规则控制。

> 当前进度：**P8（永久成长与多周目）已完成，并接入两个可玩世界与模拟游玩回归剧本（D-012）**。包含数据结构、schema、Core 纯规则、预算与事件链审计、Engine 五阶段回合循环与确定性 CLI、AI 网关 live/fixture 双模式、五段提示词、上下文裁剪、结构化输出有限纠错、fixture 分层匹配与脱敏录制、阶段内并发发出与原子预占、硬超时与迟到响应丢弃、token 硬顶、私聊额度隔离与 absolute 底线强校验、双槽原子写与断点续跑、三栏桌面 UI、只读复盘抽屉、免死弹窗队列、空投/改写事实/重掷/奖励/中止世界干预台与同进程直连 Engine，以及空间等级、永久天赋池、死亡记忆体、属性/技能继承、程序生成招募、成就与进度计数器、跨周目携带与桌面永久成长抽屉，并补齐应用内自动更新（版本检查、下载进度、验签安装与重启），共 **95 个断网测试**。可玩世界为 `W01 封锁的旧站` 与 `W02 断线的诊疗舱`（2 级解锁），模拟游玩剧本已入库为可复跑回归工具；Linux 下 Tauri 原生壳编译、AppImage 签名打包与 updater「检查→下载→验签→安装→重启」全链路已实测通过（D-010），真实桌面窗口的多周目与 UI 显示缺陷也已修复并复测（D-011）；Windows MSVC + WebView2 下的 MSI/NSIS 打包、EXE 启动与 PowerShell 实跑仍为 `not_verified`（见 `docs/DECISIONS.md` D-001 / D-005 / D-006 / D-007 / D-009 / D-010 / D-011 / D-012）。

> **v0.5.0（D-019）· 战术格盘地图**：中栏默认「战场地图」——三房世界链路、22×9 俯视格子、像素轮回者与血条、最近检定目标线/骰子条、POI 目标格、data hazards 危害格、先攻序 `2×体魄+观察`（规则推算）、发言/行动气泡。可切回「剧情回放」保留原逐幕玩法。它仍是 UiView 的只读投影，Engine、`data/*`、事件与存档零改动。

![v0.5.0 战术地图预览（离线 UiView 样本截图）](docs/assets/v0.5-tactical-map.png)

> **v0.7.0（D-022）· 主神模拟器2式沉浸直播**：地图扩大到 320×176 / 22×12 格，占主屏更大画幅；地图下方改为最近 5 条自然语言直播字幕（`narrative.ts`，最新一条高亮）；原始事件卡收进默认闭合的「原始事件记录」。保留主神视角 LIVE、像素轮回者、气泡、检定/先攻、剧情回放；无角色 HUD、地图无血条，队员血量只在左栏名册。仍是 `UiView` 只读投影，不改 Engine / data / 事件 / 存档。

![v0.7.0 主神模拟器2式沉浸直播预览](docs/assets/v0.7-live-feed.png)

> **v0.8.0（D-023）· 专注直播模式**：默认收起控制台——左上只有 116px 的轮回者窄条（头像/姓名/生命数值），中栏只留世界地图 + 5 条叙事字幕；页签、检定条、先攻条、场景卡与原始事件全部折叠。顶栏「主神干预」展开原三栏，点「专注直播」再收起。

![v0.8.0 专注直播模式预览](docs/assets/v0.8-focus-live.png)

> **v0.9.0（D-024）· 文字版直播**：专注直播默认改成纯文字——章节标题、现场一行公开信息、最近 14 条直播字幕（最新高亮、底部自动滚动）。像素地图和剧情回放不默认出现，仍保留在点「主神干预」展开的完整三栏里，等以后要再改战斗画面。

![v0.9.0 文字版直播预览](docs/assets/v0.9-text-live.png)

> **v0.10.0（D-025）· 轮回者经济**：主神在开局/每周目前从轮回者池里勾选出战名单；世界结束按评级给**出战者**发个人点数（S100/A80/B60/C40，与主神神力分开）；局间商店有 4 件装备 + 1 件消耗品，买到就进入检定修正/最大生命；AI 按性格、目标与属性，或主神选的策略与预算自动消费。选世界后会直接开始下一周目。

![v0.10.0 局间商店与出战名单预览](docs/assets/v0.10-shop-lineup.png)

> **v0.11.0（D-026）· 血统、天赋与确定性伤害**：参考[主神模拟器2 的 E–A 血统/装备分层](https://www.taptap.cn/moment/759947297034340573?group_id=332299)和 [Into the Breach 的固定伤害设计](https://giantbomb.com/user-reviews/uid/8831/into-the-breach-a-gem-of-constrained-design)，商店扩到 23 件——6 件装备、1 件消耗品、6 条 E–A 血统、6 个个人天赋、4 项属性训练（`data/shop.json` v2）。个人天赋 2 格、血统一条，主神可指定采购，AI 自动消费也会考虑血统/天赋/训练。
> 战斗里 3D6 只用来决定命中；命中后伤害 = `max(1, 攻击 − 防御)`，不再掷骰。攻击 = `2 + 体魄 + 强袭等级 + 装备/血统/天赋伤害`，防御 = `1 + floor(体魄/2) + 护甲`。W01 库房、W02 隔离病区各有一个可选敌人和 `strike` 近战动作：命中后敌人若还活着就按同一公式固定反击，击杀当次不反击。文字直播显示威胁 HP/攻防与算式。

![v0.11.0 战斗与确定性伤害预览](docs/assets/v0.11-combat.png)
![v0.11.0 血统与个人天赋商店预览](docs/assets/v0.11-shop-traits.png)

> **v0.12.0（D-027）· 取消回合上限，演到剧本结算**：文字版不再在第 12 回合强制结束；只由目标达成/失败、全员倒下或主神中止收束。旧的 `max_rounds` 字段保留兼容但不再参与结束判定和 AI 调用预算，UI 只显示「第 N 回合」。数据文件未改，v0.11 存档可继续读。场景数从来没有引擎硬限制——原装/改编跑团剧本可以按需要展开多地点。下一步的 AI-KP 是受约束的 `KeeperDecision`：只允许从剧本当前可用 beat 里选择并给旁白，engine 校验后才应用 effect。

> **v0.13.1（D-028）· 受约束 AI-KP**：每回合广播前，只把已解锁且未播出的剧本 beat 交给 KP；KP 只能回 `beat_id + narration`，不能改 HP/物品/事实/位置。Engine 校验 beat_id 后才记 `keeper_fired`、发 `KeeperBeatPlayed`；非法输出拒绝并回退第一条候选的 fallback 旁白。支持 `round_gte:`、`clue:`、`fact:`、`enemy_defeated:`、`keeper_beat:` 等触发；fixture 可用 `insert_keeper` 指定选择，AiDecisionSource 也接入了同一 `KeeperChoice` 契约。`data/keeper.json` 先是空骨架，尚未绑定具体世界；下一步填《无光的灯塔》的 beats。v0.13.1 修正：公开的 KP 旁白会作为 `KP` 的公开消息进入每个角色 AI 的上下文（与公开通讯共用裁剪），主神私密的拒绝记录不会。


> **v0.14.0（D-029 / D-030）· 剧本库自动读取 + 手动存档**：`data/worlds/` 里的所有 `*.json` 在启动时全量扫描、校验并进入「起始世界」下拉（README 等非 JSON 忽略；新文件放进去重启即出现，不必改代码）。存档除自动双槽外新增 `<save_dir>/manual/` 手动存档位：顶栏可「手动存档」，起始页/世界结束后可「读取手动存档」；读取会把手动存档恢复为自动进度并继续，手动存档本身不被自动覆盖。当前新剧本仍需要动作/目标数据及脚本，默认脚本只对 W01/W02 有专门实现。


> **v0.14.1（D-031）· 多 AI 实机试跑**：三个真实 provider 跑 W01——R01 官方 DeepSeek、R02 WorkBuddy 的 DeepSeek、KP 官方 DeepSeek；第 9 回合 S 级通关，R01/R02 各 100 点，36 次调用，3 条 KP 旁白全由 AI 选择。实跑暴露出 prompt 阶段示例矛盾、AI 看不到公开目标/动作说明；已修：通讯/行动输出示例分开，`ActionSpec` 带 `description`，`visible_info` 带世界/场景描述和公开目标。W01 新增 3 个 keeper beat。证据在 `docs/evidence/live-multi-ai-2026-12-28/`。工具：`tools/playthrough/src/bin/live_multi.rs`（live、不在断网测试内）。


> **v0.15.0（D-032）· 剧本库重制（部分完成）**：正式剧本改为中文名《无光的灯塔》《闹鬼屋》各 4 场景，W01/W02 已从生产 data 删除（只在 `testdata/legacy_data` 作为回归 fixture）。每个存档按小队记录 `scenarios_played`，已跑过的剧本不可再选；全灭后等下一支有活人的新队选中下一本时才重置。`default_script_for_world` 已适配两个新名字。尚未完成：AI 买完东西后自动选剧本、桌面 live 接线、鼠标实机重跑。

## 目录结构

```text
apps/desktop/       Tauri 2 桌面壳 + React/TS 三栏 UI（P7：直连 Engine、只读复盘抽屉、免死弹窗、干预台；P8：永久成长抽屉与局间裁定通道；D-009：应用内自动更新与验签安装）
apps/engine/        回合引擎库 + CLI 入口（P3 五阶段循环与 fixture CLI；P4 接入 ai_source；P5 并发调度与隐私/底线强校验；P6 双槽持久化与断点续跑；P7 主神干预指令、重掷窗口与 UI 只读投影；P8 成长指令裁定、成长只读投影、局间裁定、结算计数器与跨周目携带）
packages/core/      纯规则核心：检定、排序、骰子派生、价格、事件链审计与预算纯函数、schema 校验、永久成长与招募/继承纯函数
packages/ai/        AI 网关（P4）：live/fixture、提示词、上下文裁剪、结构化输出、录制与 refixture
data/               可编辑 JSON 数据、system prompt、JSON Schema
docs/               SPEC.md / RULES.md / AI_PROTOCOL.md / DATA_SCHEMA.md / ACCEPTANCE.md / DECISIONS.md
recordings/         模型响应录制与 fixture（live 录制写入，自动化测试用临时目录）
scripts/            PowerShell 脚本与同名 .cmd 包装（含 playthrough.sh / playthrough.ps1）
tools/playthrough/  模拟游玩剧本回归工具（直连桌面会话层，双周目跨世界路径）
```

## 环境要求

- Rust 1.99+（cargo / rustc）
- Windows 桌面打包（已接入 auto updater，Windows 构建 `not_verified`）：MSVC、WebView2、Node.js、Tauri CLI、minisign 签名密钥（仅经环境变量提供，不入库）
- 自动化测试不需要网络，也不需要任何 API Key

## 运行测试

```bash
# 断网运行全部 workspace 测试（D-012：95 passed，0 failed，0 warning）
cargo test --workspace --offline

# 断网静态检查（D-012 终态：0 warning / 0 error）
cargo clippy --workspace --all-targets --offline -- -D warnings

# 桌面前端类型检查与构建（三栏 UI + 永久成长抽屉 + 应用内自动更新；Windows 原生打包另需 MSVC + WebView2）
cd apps/desktop && npm install --allow-remote=all && npm run build

# 仅 Core 纯规则与数据校验 / 仅 AI 网关与 fixture 回放
cargo test -p maingodspace-core --offline
cargo test -p maingodspace-ai --offline

# Engine 独立跑完一局并输出公开 JSONL 事件日志（fixture，不调用 API）
cargo run --offline -q -p maingodspace-engine -- --world W01 --seed 5 --provider fixture --out logs/run_W01_5.jsonl
cargo run --offline -q -p maingodspace-engine -- --world W02 --seed 5 --provider fixture --out logs/run_W02_5.jsonl

# 模拟游玩回归剧本（直连桌面会话层，双周目跨世界；W01→W02 与 W02→W01 双向）
bash scripts/playthrough.sh W01 W02 5
bash scripts/playthrough.sh W02 W01 5

# v0.11 新存档全流程：选人→W01→个人点数采购→升级→W02→自动消费→换人再选世界
cargo run --offline -q --manifest-path tools/playthrough/Cargo.toml --bin flow_v011

# 使用真实墙钟与并发调度发出阶段内请求（验收 24 日志时间戳差 < 2 秒）
cargo run --offline -q -p maingodspace-engine -- --world W01 --seed 5 --provider fixture --wall-clock --out logs/run_W01_5_wall.jsonl

# 双槽存档落盘（slot_A / slot_B + manifest + 公开/复盘日志）与断点续跑
cargo run --offline -q -p maingodspace-engine -- --world W01 --seed 5 --provider fixture --save-dir .mgs-save --out logs/run.jsonl
cargo run --offline -q -p maingodspace-engine -- --world W01 --seed 5 --provider fixture --save-dir .mgs-save --resume --out logs/resume.jsonl

# Linux 原生壳编译与签名 AppImage 打包（需 libwebkit2gtk-4.1-dev 等前置库；D-010 已实测）
cd apps/desktop/src-tauri && cargo check --offline
cd apps/desktop && TAURI_SIGNING_PRIVATE_KEY="$HOME/.tauri/maingodspace.key" npx tauri build --bundles appimage
```

Windows 下可双击 `scripts/test-all.cmd`、`scripts/test-core.cmd`，或运行 `scripts/run-engine.ps1 --provider fixture`（`.cmd` 包装绕过默认 Restricted 执行策略；PowerShell 实跑在 Windows 环境下仍为 `not_verified`）。

## 配置 API

复制 `config.example.json` 为本地配置，密钥**不要写进文件**，通过环境变量 `MGS_AI_API_KEY` 提供。自动化测试默认使用 fixture 模式，不调用真实 API、不产生费用。

live 重录需显式确认且会产生费用：`scripts/refixture.ps1 --from-live --confirm --requests <待重录请求.jsonl> [--bump-epoch]`；仅传 `--from-live` 会拒绝执行（退出码 2）。录制文件只含请求摘要与响应原文，密钥、Authorization 头、本地绝对路径与私聊正文均不入录。

## 存档位置

Windows 默认 `%APPDATA%/MainGodSpace/`，采用双槽 `slot_A / slot_B` + `manifest.json` + `events.jsonl`（公开）+ `review.jsonl`（主神复盘）；所有可变资产状态、续跑三字段与双时钟在同一份快照内。唯一临时文件 `flush/sync_all/rename` 原子写，新槽校验和验证通过后才更新 manifest；损坏时指出坏文件、错误类型与可恢复槽位，不静默重置。加载按 `schema_version → manifest → 槽 JSON/校验和 → save_seq → phase → 数据版本锁` 顺序校验，并截断 `save_seq` 大于存档的日志尾部。

## 自动更新与发布（D-009）

桌面端启动 2 秒后自动检查更新，顶栏「检查更新 / 有新版本」可随时手动检查；发现新版本时展示版本、发布日期、更新说明与下载进度，安装前先写回免死弹窗倒计时与存档时钟，再由 Tauri 验签安装并重启。检查失败只提示、不阻塞游戏，也可从面板跳转 GitHub Releases 手动下载安装包（双槽存档保留）。

默认更新端点为 `https://github.com/jiao13141314-maker/zhushen-kongjian/releases/latest/download/latest.json`。**首次发布前必须换用自己的签名密钥**（随配置附带的公钥仅用于本地验签链路验证）：

```powershell
cd apps/desktop
npm run tauri signer generate -- -w "$HOME\.tauri\maingodspace.key"
# 把生成的 <key>.pub 全文（base64 封装内容，不是裸 RW... 字符串）写入
# apps/desktop/src-tauri/tauri.conf.json 的 plugins.updater.pubkey
```

Windows 打包与发布清单（私钥只经环境变量提供，**禁止入库或写进 `.env`**；Tauri 签名不可关闭，丢失私钥后无法再发布更新）：

```powershell
$env:TAURI_SIGNING_PRIVATE_KEY = "$HOME\.tauri\maingodspace.key"
# 若生成密钥时设置了密码，再设置 $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD
scripts/build-windows.ps1 -Version 0.15.5
scripts/generate-latest-json.ps1 -Version 0.15.5 -BundleUrl "https://github.com/jiao13141314-maker/zhushen-kongjian/releases/download/v0.15.5"
```

把 `latest.json` 与 `apps/desktop/src-tauri/target/release/bundle/nsis` 下的 `MainGodSpace_<版本>_x64-setup.exe` 及其同名 `.sig` 一并上传到对应 GitHub Release（`bundle.resources` 会把仓库 `data/` 一并装入安装目录，安装版依赖它加载世界、角色与提示词数据，勿删）（Tauri 2 的 Windows 更新产物就是 NSIS 安装包本身，不再生成 `.zip`）。`plugins.updater.requireSignedVersion: true` 会校验签名 trusted comment 中的版本号与清单一致，防止旧包配新版本号的降级攻击；手工重新签名时须传 `--app-version <版本>`（`tauri build` 会自动设置）。

## 常见故障

| 现象 | 处理 |
|---|---|
| `cargo test` 提示离线缺依赖 | 先联网执行一次 `cargo test --workspace` 拉取依赖，之后即可 `--offline` |
| Windows 双击 `.ps1` 被拦 | 改用同名 `.cmd` 包装（已随附） |
| 数据加载报 schema 错误 | 按错误清单修改 `data/` 对应 JSON；不猜字段自动迁移 |
| Tauri Windows 打包失败 | 当前为 `not_verified`，需在 Windows 环境安装 MSVC + WebView2 后按 2.5 记录证据，不得据此切栈 |
| 打包报缺少签名私钥 | updater 签名不可关闭；`tauri build` 需设置 `TAURI_SIGNING_PRIVATE_KEY`（密钥内容或文件路径），`TAURI_SIGNING_PRIVATE_KEY_PATH` 仅用于 `signer sign`；`.env` 无效，私钥不入库 |
| 客户端提示更新验签失败 | 核对 `plugins.updater.pubkey` 与发布所用私钥是否一对；`pubkey` 必须是 `signer generate` 产出的 `.pub` 全文（base64），不是裸 `RW...` 字符串；`latest.json` 的 `signature` 为 `.sig` 文件内容 |

## 开发纪律

按 `docs/SPEC.md` 第 14.1.1 节 P1–P8 分阶段推进，每次只做一个 P，完成并汇报、经用户确认后再进入下一个。禁改清单见 `docs/SPEC.md` 14.10。
