# 《主神空间》项目交接文档（HANDOFF.md）

> 交接日期：2026-12-27｜版本：0.4.4（待发布）｜上一发布：v0.4.0
> 仓库：`https://github.com/jiao13141314-maker/zhushen-kongjian.git`
> 原始规格：`主神空间_v1.4_最终开发规格.txt`（v1.4；开发纪律见 14.1.1，禁改清单见 14.10）

---

## 1. 一句话现状

P1–P8 与 D-001～D-018 全部完成（v0.4.0 已发布，v0.4.2 / v0.4.3 / v0.4.4 已构建待发布），包含两个可玩世界（`W01 封锁的旧站`、`W02 断线的诊疗舱`）、可复跑模拟游玩剧本、三栏桌面 UI、永久成长与跨周目携带、世界结算收入（S/A/B/C 评级）、中栏像素小人直播舞台（气泡对话 + 检定骰子/战斗表现）与应用内自动更新。**97 个断网测试全绿；Windows 安装包 `MainGodSpace_0.4.4_x64-setup.exe` 已在本机打出并实测可玩（内置 `data/`、默认存档 `%APPDATA%/MainGodSpace/save`、像素画风升级）。**

---

## 2. 核心原则与禁改清单

**AI 决定意图，程序决定事实**：AI 只提交行动意图与私聊内容，检定、伤害、物品、事实、事件、结算与存档全部由确定性程序裁定；公开日志不包含私聊正文与密钥（主神复盘全文单独存 `review.jsonl`）。

以下项目**未经用户确认不得修改；确需修改时须先在 `docs/DECISIONS.md` 登记决策编号、原因、影响与替代方案**（规格 14.10）：

- 模块边界与依赖方向（2.2 / 2.3）；AI 不得裁定结果（0 章、5.3）
- 私聊正文不对第三方可见（7.2 / 7.3）；任何测试不得依赖真实 API 才能通过（6.5）
- 价格与数字全部来自 `data/constants.json`（10.4）
- 五阶段回合顺序与「先通讯后行动」（3.4 / 7.2）；同回合冲突排序（5.6）
- `phase` 枚举与转移（3.4）；骰子与先攻派生方式（5.6.1）
- 调用预算双计数器与上限公式（6.6）；`fixture` 的 hard key / soft key 分层（6.5）
- 改写事实白名单（9.2）；免死计入总干预额度（9.1）
- 续跑三字段与决策幂等（3.4）；结束判定时点、优先级与锁存（3.5）
- 资产状态单文件、`save_seq` 与「状态重建只读存档」（12.1）

另外，`data/constants.json`、`data/prompts/system_v1.md`、`system_prompt_version`、`fixture_epoch` 与既有确定性日志哈希（见第 7 节）是回归基线，改动会牵动大量断言。

---

## 3. 仓库结构与技术栈

| 路径 | 职责 |
|---|---|
| `packages/core/` | 纯规则核心：检定、排序、骰子派生、价格、预算与事件链审计纯函数、schema 校验、永久成长与招募/继承纯函数 |
| `apps/engine/` | 回合引擎库与确定性 CLI：五阶段循环、并发调度、隐私/底线强校验、双槽持久化、主神干预裁定、成长投影与局间裁定 |
| `packages/ai/` | AI 网关：live/fixture 双模式、五段提示词、上下文裁剪、结构化输出有限纠错、脱敏录制与 refixture |
| `apps/desktop/` | Tauri 2 桌面壳 + React/TS 三栏 UI、只读复盘抽屉、免死弹窗队列、干预台、永久成长抽屉、应用内自动更新 |
| `apps/desktop/src-tauri/` | 桌面 Rust 层，直接链接 `maingodspace-engine` 同进程直连（不起第二个进程、不走本地回环服务）；已排除出根 workspace |
| `data/` | 可编辑 JSON 数据、system prompt 与 JSON Schema；含 `worlds/W01.json`、`worlds/W02.json`、`progression.json` |
| `tools/playthrough/` | 模拟游玩回归工具，独立 crate（根 `Cargo.toml` 中 `exclude`），`#[path]` 直链桌面会话层 |
| `scripts/` | PowerShell 脚本与同名 `.cmd` 包装，以及 `playthrough.sh` / `playthrough.ps1` |
| `docs/` | `SPEC.md` / `RULES.md` / `AI_PROTOCOL.md` / `DATA_SCHEMA.md` / `ACCEPTANCE.md` / `DECISIONS.md` / 本文件 |

技术基线：Rust 1.99+（edition 2021）、Tauri 2、`tauri-plugin-updater 2.14.1`、`@tauri-apps/plugin-updater 2.14.1`、`@tauri-apps/plugin-process 2.4.0`、React 18 + TypeScript + Vite 5。根 `Cargo.toml` 的 workspace 成员为 `packages/core`、`apps/engine`、`packages/ai`，`exclude = ["apps/desktop/src-tauri", "tools/playthrough"]`。

---

## 4. 环境要求与首次搭建

### Linux（当前沙箱环境，已实测）

- Rust 1.99+、Node.js、Tauri 2 前置库：`libwebkit2gtk-4.1-dev`、`libappindicator3-dev`、`librsvg2-dev`、`patchelf`、`libssl-dev`、`libgtk-3-dev`、`libayatana-appindicator3-dev`（D-010 已在 Ubuntu 环境装齐）
- 桌面原生壳：`cd apps/desktop/src-tauri && cargo check --offline`
- 签名 AppImage：`cd apps/desktop && TAURI_SIGNING_PRIVATE_KEY="$HOME/.tauri/maingodspace.key" npx tauri build --bundles appimage`

### Windows（目标发布环境，尚未实跑）

- Rust MSVC toolchain、Visual Studio C++ 生成工具、WebView2 Runtime、Node.js、`cargo install tauri-cli --version ^2`
- 自动化测试不需要网络与 API Key；桌面打包与发布才需要签名密钥

### 换机后第一步

```bash
git clone https://github.com/jiao13141314-maker/zhushen-kongjian.git
cd zhushen-kongjian
cargo test --workspace --offline
```

若离线缺依赖，先联网执行一次 `cargo test --workspace` 拉取依赖，之后即可 `--offline`。

---

## 5. 常用命令速查

```bash
# 全量回归（95 passed / 0 failed）与静态检查（0 warning）
cargo test --workspace --offline
cargo clippy --workspace --all-targets --offline -- -D warnings

# 前端类型检查与构建（46 modules）
cd apps/desktop && npm install --allow-remote=all && npm run build

# 桌面壳检查
cd apps/desktop/src-tauri && cargo check --offline

# 两世界确定性 CLI（fixture，seed 5，不调用 API）
cargo run --offline -q -p maingodspace-engine -- --world W01 --seed 5 --provider fixture --out logs/run_W01_5.jsonl
cargo run --offline -q -p maingodspace-engine -- --world W02 --seed 5 --provider fixture --out logs/run_W02_5.jsonl

# 双槽存档与断点续跑
cargo run --offline -q -p maingodspace-engine -- --world W01 --seed 5 --provider fixture --save-dir .mgs-save --out logs/run.jsonl
cargo run --offline -q -p maingodspace-engine -- --world W01 --seed 5 --provider fixture --save-dir .mgs-save --resume --out logs/resume.jsonl

# 模拟游玩回归剧本（直连桌面会话层，双周目跨世界，双向）
bash scripts/playthrough.sh W01 W02 5
bash scripts/playthrough.sh W02 W01 5

# 桌面开发模式（需对应平台 WebView 环境）
cd apps/desktop && npm run tauri dev
```

Windows 下另有 `scripts/test-all.cmd`、`scripts/test-core.cmd`、`scripts/run-engine.ps1`、`scripts/playthrough.ps1` 等入口；`.cmd` 包装用于绕过默认 Restricted 执行策略。

---

## 6. 安装、构建与发布（当前最重要的一段）

### 6.1 当前发行状态

- GitHub Releases：**v0.4.0 已发布**（`MainGodSpace_0.4.0_x64-setup.exe` + `.sig` + `latest.json`，3 个资产）。
- **v0.4.2 已构建并实机验证可玩**（`MainGodSpace_0.4.2_x64-setup.exe`），修复安装版缺 `data/` 无法开局（D-016），待发布；v0.4.1 作废不发布。
- **v0.4.3 已构建并实机验证**（`MainGodSpace_0.4.3_x64-setup.exe`）：中栏新增像素小人直播舞台 + 气泡对话 + 检定骰子/战斗特效（D-017），待发布。
- **v0.4.4 已构建并实机验证**（`MainGodSpace_0.4.4_x64-setup.exe`）：像素画风整体升级——22×30 像素小人、描边高光背景、粗描边气泡 + 名字牌 + 阶梯尖角（D-018），待发布。

### 6.2 Windows 本机打出安装包

1. 安装第 4 节列出的 Windows 前置环境。
2. 生成**自己的**更新签名密钥，并把 `<key>.pub` 全文（base64 封装内容，不是裸 `RW...` 字符串）替换进 `apps/desktop/src-tauri/tauri.conf.json` 的 `plugins.updater.pubkey`。当前配置中的公钥对应沙箱本地测试密钥，仅用于本地验签链路验证，首次正式发布前必须更换；**私钥丢失后无法再发布更新，且不可入库或写入 `.env`**。
   ```powershell
   cd apps/desktop
   npm run tauri signer generate -- -w "$HOME\.tauri\maingodspace.key"
   ```
3. 通过进程环境变量提供私钥并执行打包脚本：
   ```powershell
   $env:TAURI_SIGNING_PRIVATE_KEY = "$HOME\.tauri\maingodspace.key"
   # 若生成密钥时设置了密码，再设置 $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD
   scripts/build-windows.ps1 -Version 0.4.4
   ```
   脚本会依次执行 workspace 检查、私钥检查、前端构建与 `tauri build --bundles nsis`，并核对 `.sig` 产物。注意 `tauri build` 只认 `TAURI_SIGNING_PRIVATE_KEY`（密钥内容或文件路径），`TAURI_SIGNING_PRIVATE_KEY_PATH` 仅用于 `tauri signer sign`。
4. 安装包位于 `apps\desktop\src-tauri\target\release\bundle\nsis\MainGodSpace_<版本>_x64-setup.exe`，双击即装；同名 `.sig` 是更新签名。Tauri 2 的 Windows 更新产物就是该 NSIS 安装包本身，不再生成 `.zip`。
   - D-012 交接时已修正脚本路径：原脚本误找仓库根 `target\release\bundle`，现统一指向 `apps\desktop\src-tauri\target\release\bundle`（与 Tauri 2 实际输出一致）。该路径修正已在 Windows 实机验证（见 D-014）。
5. 生成发布清单并上传 Release `v0.4.4`（v0.4.2 / v0.4.3 资产已构建，可按同法先发）：
   ```powershell
   scripts/generate-latest-json.ps1 -Version 0.4.4 -BundleUrl "https://github.com/jiao13141314-maker/zhushen-kongjian/releases/download/v0.4.4"
   ```
   把 `latest.json` 与 `MainGodSpace_<版本>_x64-setup.exe` + 同名 `.sig` 一并上传到该 Release。更新端点已固定为 `https://github.com/jiao13141314-maker/zhushen-kongjian/releases/latest/download/latest.json`，`requireSignedVersion: true` 会校验签名 trusted comment 中的版本号，防止旧包配新版本号的降级攻击；手工重新签名时须传 `--app-version 0.4.4`。

### 6.3 应用内更新链路（D-009 / D-010 已实测）

桌面端启动 2 秒后自动检查更新，顶栏可手动检查；发现新版本时展示版本、发布日期、更新说明与下载进度；安装前先写回免死弹窗倒计时与存档时钟，再由 Tauri 验签安装并重启。检查失败只提示、不阻塞游戏，也可从面板跳转 Releases 手动下载（双槽存档保留）。Windows 安装器配置为 `installMode: passive`。

Linux 本地端到端实测方式：起本地 HTTP 服务提供 `latest.json` 与签名产物，用 0.3.0 旧版客户端检查 0.4.0 版本，完成 `check → download → 验签 → install → relaunch`。注意沙箱 overlayfs 下普通文件与目录 `st_dev` 不一致会触发 `TempDirNotOnSameMountPoint`，需在 `/dev/shm` 这类 tmpfs 上运行。

---

## 7. 关键架构与数据契约

### 7.1 确定性与回归基线

- 检定：3D6 + 属性/技能/装备修正，总修正 `+6/-3`；属性映射 `1→-1 … 5→+3`；难度 `11/14/17`；先攻 `2×体魄+观察`；冲突排序 `priority → initiative → character_id → action_id`。
- 骰子派生：`SHA-256(seed, round, action_order, character_id, check_id, re_roll_index)`，不依赖并发返回顺序。
- 固定基线日志哈希（fixture，seed 5）：
  - `W01`：`world_cleared` 第 4 回合，85 events，`3fe93ad77574ec1ce9cba33d24e371e6aa1545830f21c4742a2d4e838cc40421`
  - `W02`：`world_cleared` 第 7 回合，143 events，`8b4667ce9f26432dae15f2f8db1b8fd2bbc46bb0f580b70594c194ba8410d22e`

### 7.2 存档与续跑（P6）

- 双槽 `slot_A.json` / `slot_B.json` + `manifest.json`；唯一临时文件经 `flush → sync_all → rename` 原子写，新槽校验和通过后才更新 manifest；损坏时指出坏文件、错误类型与可恢复槽位。
- 加载校验顺序：`schema_version → manifest → 快照 JSON/校验和 → save_seq → phase 枚举 → 数据版本锁`；并截断 `save_seq` 大于存档的日志尾部。
- 所有可变资产状态与续跑三字段（`resolve_cursor`、`pending_prompts`、`handled_decision_ids`）在同一份快照内；公开日志 `events.jsonl` 与主神复盘全文 `review.jsonl` 分离。
- 数据版本锁：`data_version_lock(data_dir, world_id)` 按 `worlds/{world_id}.json` 哈希。切换世界时由 `apply_progression_command_to_save()` 重算目标世界锁、替换 `state.world` 并调用 `reset_for_next_cycle()`，再以新锁写 manifest 与快照；`persistence::active_world_id()` 仅用于选择当前活动槽对应世界的锁，`load_snapshot()` 仍执行完整校验。

### 7.3 桌面直连与干预（P7）

- 桌面 Rust 层直链 `maingodspace-engine`，`PlayerCommand` 在 Engine 阶段边界统一裁定；改写事实走白名单；重掷窗口限定在 `CheckResolved` 之后、下游结算之前。
- 免死计入每世界 3 次总干预额度，其中免死最多 2 次；免死弹窗 60 秒为独立的「等待玩家」钟，与 AI 调用钟分开存储。

### 7.4 永久成长与多周目（P8 / D-006 / D-007）

- 独立配置 `data/progression.json` 与 `data/schema/progression.schema.json`，不改 `data/constants.json`，以保护版本锁与既有价格断言。
- 空间等级 1～5、永久天赋池、记忆体与死亡记忆体、每次继承只复制 1 项属性或技能且属性上限 5、程序生成招募与有限刷新、成就与进度计数器、跨周目携带。
- 桌面 `GrowthView` 为只读投影，`GrowthPanel.tsx` 只提交 `ProgressionCommand` 意图；运行中由阶段边界裁定，世界结束后由 `apply_progression_command_to_save()` 裁定并双槽原子落盘。
- 当前工具链 `rustc 1.99.1` 下有符号 `saturating_sub` / `checked_sub` 异常（实测 `20i32.saturating_sub(100) == -80`），预算扣减统一由 `deduct_run_available()` 显式下限钳制防御（D-008）。

### 7.5 可玩世界与目标规则（D-012）

- `W01`「封锁的旧站」：1 级解锁，3 场景 `S01/S02/S03`，目标 `O01/O02`，物品 `I05`。
- `W02`「断线的诊疗舱」：2 级解锁，`world_tier=2`，3 场景 `S11 接收前厅 / S12 隔离病区 / S13 封存药库`，物品 `I21`，线索 `c21/c22`，隐藏目标 `O02`。
- `WorldData` 的可选 `objective_rules` 由 `EngineState::refresh_objectives()` 数据驱动求值，支持谓词 `clue:<id>`、`item:<id>`、`fact:<scene_id>:<fact_type>=<value>`、`all_alive`，只认程序事实，不解析 AI 文本；未声明 `objective_rules` 的世界沿用 W01 兼容推导，保证 W01 哈希不变。
- W02 中影响出口开关的事实统一用布尔语义（`switch` / `mechanism`，允许值 `[false, true]`），因为 `apply_effect()` 只有新值为 `true` 或字符串 `"unlocked"` 时才同步解锁当前场景的锁定出口。

---

## 8. 决策与验收索引

完整决策见 `docs/DECISIONS.md`，验收证据见 `docs/ACCEPTANCE.md`。

| 编号 | 决策要点 |
|---|---|
| D-001 | 首选 Rust + Tauri 2；Windows 构建在 Linux 沙箱为 `not_verified` |
| D-002 | P4 公开日志与复盘日志分离、live 传输实现 |
| D-003 | P5 阶段内并发调度、审计事件与默认脚本底线一致性 |
| D-004 | P6 双槽 manifest + 校验和、单文件资产与续跑恢复 |
| D-005 | P7 三栏 UI、主神干预指令与同进程直连 |
| D-006 | P8 独立成长配置、版本锁保护与跨周目携带 |
| D-007 | P8 桌面成长抽屉与局间裁定通道 |
| D-008 | 有符号饱和减法异常与预算扣减防御 |
| D-009 | 应用内下载、安装与自动更新 |
| D-010 | Linux 原生壳真实编译、签名 AppImage 与 updater 端到端实测修复 |
| D-011 | 多周目初始化死锁、升级判定一致性、底线/装备格式化与启动告警修复 |
| D-012 | 模拟游玩剧本入库与可玩世界 W02 全链路接入 |

D-012 最终验收：`cargo test --workspace --offline` **95 passed / 0 failed**；`cargo clippy --workspace --all-targets --offline -- -D warnings` **0 warning**；`cd apps/desktop && npm run build` **46 modules**；`cd apps/desktop/src-tauri && cargo check --offline` **0 error / 0 warning**；`bash scripts/playthrough.sh W01 W02 5` 与 `W02 W01 5` 双向退出码 0、`last_error=None`。

---

## 9. 遗留问题与接手注意事项

1. **像素画风整体升级（D-018，v0.4.4）**：画布 320×128、像素小人 22×30（1px 外轮廓 + 头发高光/眼白/腮红/衣亮部/裤腿缝/鞋高光）、6 个场景背景全部加描边与高光暗部并把顶灯光晕改为阶梯像素光；气泡改 3px 粗描边 + 硬投影 + 像素阶梯尖角 + 上沿名字牌（`名` / `名 · 行动` / `名 · 私聊`）；脚下名牌改米色像素小牌；血条 24×3 带描边高光；HUD/骰子卡/横幅/按钮统一直角像素边。纯前端表现层，`data/*` 与引擎零改动，版式与左栏名册未改。实机 0.4.4 重播抓帧核对气泡/场景切换/回放进度正常。
2. **像素直播舞台已上线（D-017，v0.4.3）**：中栏顶部新增 320×112 像素舞台（6 个场景程序化背景 + 16×21 像素小人 + 血条/名牌 + 气泡对话 + 检定骰子卡/冲击星爆/受击飘字/倒地骷髅/结算横幅），事件流按分镜回放，支持「重播本局 / 跳到最新」。纯前端投影，引擎、事件与 `data/*` 零改动；左栏名册面板按用户要求暂不改。现有 W01/W02 数据没有攻击扣血动作，战斗暂以检定呈现，`DamageApplied`/`CharacterDied` 事件已有对应表现。
3. **安装版可玩性已修复（D-016，v0.4.2）**：`tauri.conf.json` 增加 `bundle.resources` 把 `data/` 打进 NSIS 安装包（装后 exe 旁有 `data/`），默认存档目录改为 `%APPDATA%/MainGodSpace/save`。Windows 实机验证 0.4.2：启动→点「启动」→世界推进至 4/12 `world_end`、3 名轮回者、金库 1330（S 级）、存档 38；「永久成长」提交升级成功（空间 2 级、金库 730）；重启勾选「从双槽存档恢复」回到同一状态。
4. **结算收入已接入（D-015，v0.4.1）**：`apply_world_end_progression` 在每个世界结束时按 `compute_settlement` 结算一次（`settlement_paid` 幂等）。口径：中止不发；未通关保底 C=50 且无奖金；通关按目标/存活/零死亡评 S/A/B/C 并发全员存活（+50）与零死亡（+80）奖金，完美 S 单次 +330；`deaths_this_world` 记录本局死亡次数并随快照持久化。原 D-011 的「升级 2 级后攒不到 3 级 800」死锁已解除；相关 P6/P7/P8 终局金库断言已按新口径更新，97 个断网测试全绿。
5. **Windows 发行包与 CI**：v0.4.0 已发布（D-014）；v0.4.2（D-016）、v0.4.3（D-017）与 v0.4.4（D-018）已构建并实机验证，待按「一版一版」节奏推送各自提交并发布 Release（v0.4.1 作废不发布）。仓库仍无 `.github/workflows`，云端自动构建尚未建立。
6. **签名密钥与 Release**：`tauri.conf.json` 的公钥已换成自有密钥（D-014）；发布时上传 `latest.json` 与 `MainGodSpace_<版本>_x64-setup.exe` + 同名 `.sig`，否则应用内更新不可用。
7. **无 CI 工作流**：仓库不存在 `.github/workflows`，目前没有云端自动构建 Windows 安装包的流水线。
8. **开发纪律**：按规格 14.1.1 每次只做一个阶段/决策项，完成、测试、上传并逐文件 SHA 核对后汇报，等待用户「继续」；直接读写 `/workspace` 沙箱本地路径，不另存副本。

---

## 10. 远端一致性核对方法

每次推送后用以下命令核对本地 `HEAD` 与远端 tree 的每个文件 blob SHA：

```bash
source /root/.codebuddy/skills/github-connector/scripts/get_token.sh github >/dev/null 2>&1
python3 - <<'PY'
import json, os, subprocess, urllib.request
url = "https://api.github.com/repos/jiao13141314-maker/zhushen-kongjian/git/trees/main?recursive=1"
req = urllib.request.Request(url, headers={
    "Authorization": "Bearer " + os.environ["GITHUB_TOKEN"],
    "Accept": "application/vnd.github+json", "User-Agent": "mgs-verify",
})
with urllib.request.urlopen(req, timeout=30) as r:
    remote = {e["path"]: e["sha"] for e in json.load(r)["tree"] if e["type"] == "blob"}
out = subprocess.check_output(["git", "ls-tree", "-r", "HEAD"], text=True)
local = {path: meta.split()[2] for meta, path in (line.split("\t", 1) for line in out.splitlines())}
print("local:", len(local), "remote:", len(remote))
print("only_local:", sorted(set(local) - set(remote)))
print("only_remote:", sorted(set(remote) - set(local)))
print("sha_mismatch:", sorted(p for p in set(local) & set(remote) if local[p] != remote[p]))
PY
```

预期输出：`local: 141 remote: 141`，三组差异列表均为空。
