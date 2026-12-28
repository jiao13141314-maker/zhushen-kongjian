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

## D-004 P6 双槽 manifest + 校验和、单文件资产与续跑恢复（P6）

- **日期**：2026-12-26
- **状态**：已实施
- **持久化策略**：`apps/engine/src/persistence.rs` 实现唯一临时文件（`.json.tmp` + `flush` + `sync_all` + `rename`）原子写，`slot_A / slot_B` 轮换，新槽写完先做 JSON/首字段 schema_version/校验和/save_seq/phase 枚举验证，验证通过才原子更新 `manifest.json`。manifest 记录 `active_slot`、各槽 `save_seq`/`sha256`/`phase` 与开局锁定的 `data_version_lock`（三版本字符串 + 核心 data 文件哈希 + `snapshot_hash`）。加载校验顺序固定为 schema_version → manifest 指向槽 → 快照 JSON 与校验和 → save_seq → phase 枚举 → 数据版本锁；active 槽损坏时不静默重置或覆盖备份，返回坏文件路径、错误类型与 `recoverable_slot`，由 `recover_slot()` 显式恢复。
- **单文件资产与状态重建**：金库/本局可用/本局已花/干预次数/永久成长/记忆体/继承/进度计数器、续跑三字段（`resolve_cursor` / `pending_prompts` / `handled_decision_ids`）、双时钟、出口解锁状态与待续算意图全在一份 `SaveSnapshot` 内；状态重建只读快照，事件日志仅作审计，加载时按 `save_seq` 截断尾部并记 `LogTailTruncated`。日志分 `events.jsonl`（公开，不含私聊正文）与 `review.jsonl`（主神复盘全文）；恢复从复盘日志读完整审计事件，再经 `to_jsonl()` 过滤导出公开日志。
- **免死弹窗与幂等**：`apps/engine/src/intervention.rs` 实现按 `character_id` 排序的弹窗队列、`InterventionSource` 决策源、`DuplicateDecisionIgnored` 幂等与 60 秒超时。弹窗触发点为伤害结算后 HP 归 0 那一刻（此时 `alive` 可能已被伤害效果置 false，入队期间暂置存活以免提前判 `all_dead`）。`CrashAfterSave` 响应用于断网验收模拟玩家决策落盘后强杀进程，重启经 `RunOptions::resume` 从快照恢复，绝不重算已结算行动或重复扣费。
- **版本影响**：`SaveSnapshot` 顶层字段未变，`data/schema/save_manifest.schema.json` 新增 manifest 契约；`data/prompts/system_v1.md`、`data/constants.json` 价格表、`system_prompt_version` 与 `fixture_epoch` 均未改，无需重录 fixture；无 `save_dir` / `intervention` 时 `run_world()` 与 P3–P5 行为一致（61 个既有测试全绿）。

## D-005 P7 桌面三栏 UI、主神干预指令与同进程直连（P7）

- **日期**：2026-12-26
- **状态**：已实施
- **架构决策**：桌面端 `apps/desktop/src-tauri` 直接链接 `maingodspace-engine` Rust 库，在同一进程内启动后台会话线程；不另起子进程、不走本地回环服务（验收 27）。`main.rs` 注册 7 个 Tauri command：`start_session`、`ui_view`、`submit_command`、`submit_death_choice`、`recent_outcomes`、`last_error`、`save_remaining_clock`；窗口 `CloseRequested` 时先写回免死弹窗剩余秒数（9.5）。
- **只读投影**：`ui_view()` 从 P6 双槽快照 + `review.jsonl` 只读重建 `UiView`，UI 不合并状态、不缓存推断值、不直接修改生命/神力/物品/世界状态。三栏分工为左栏名册与世界、中栏公开直播流、右栏干预台；顶栏「复盘」抽屉只读并支持「全部 / 仅公开 / 含私聊」三档，关闭再打开保留滚动位置，世界结束默认在 `world_end` 展开。
- **指令边界**：新增 `PlayerCommand` / `CommandOutcome` 与 `PlayerCommandSink`，UI 只提交意图，Engine 在阶段边界统一校验、扣费并落盘；重掷通过 `PlayerInterventionHook` 仅在 `resolve` 的 `CheckResolved` 之后、下游结算落盘前消费。`RewardKind` 与 `InterventionChoice` 补 serde 派生供跨边界传递。
- **白名单与置灰**：`packages/core/src/schema.rs` 新增 `MUTABLE_FACT_TYPES` 与启动期 `check_mutable_field_whitelist()`，非 `scenes[].facts[]` 字段标 `mutable: true` 直接拒绝加载；总干预额度用尽时连免死窗口也不再弹出，所有干预入口置灰且不提供超限按钮。
- **价格与版本影响**：`data/constants.json` 全部价格、额度与倒计时未改；`data/prompts/system_v1.md`、`system_prompt_version`、`fixture_epoch` 均未改，无需重录 fixture；P1–P6 的 67 个既有测试全绿。
- **未验证项**：Tauri 2 Windows 构建、EXE 启动与 WebView2 依赖、PowerShell 实跑仍标 `not_verified`（Linux 沙箱缺 `javascriptcoregtk-4.1`；按 D-001 不切栈）。

## D-006 P8 独立成长配置、版本锁保护与跨周目携带（P8）

- **日期**：2026-12-26
- **状态**：已实施
- **配置决策**：新增独立 `data/progression.json` 与 `data/schema/progression.schema.json`，承载空间等级 1～5、永久天赋池、记忆体上限、继承规则、招募区间与刷新限制、成就阈值与世界难度档。规格 11.6 提到「阈值写在 constants.json」，但 `data_version_lock()` 按哈希锁定 `constants.json` 等既有文件；把 P8 阈值写进 `constants.json` 会改变 P1–P7 全部存档的版本锁指纹，因此改为独立配置并在 schema 中锁定硬约束（`copies_per_inheritance: 1`、`require_memory_body: true`、`required_boundary_severity: "absolute"`、`attribute_cap: 5`）。`data/constants.json` 的价格、额度与倒计时一字未改，`data/prompts/system_v1.md`、`system_prompt_version`、`fixture_epoch` 均未改，无需重录 fixture。
- **纯函数与编排分层**：`packages/core/src/progression.rs` 为无 IO 纯函数层（配置校验、成就阈值判定、升级条件、行为化性格与底线校验、确定性招募候选生成、记忆体冻结、继承计划与角色卡改写）；`apps/engine/src/progression.rs` 负责加载配置、阶段边界 `ProgressionCommandSink` 裁定、事件留痕、结算计数器更新、天赋触发与跨周目 `ProgressionCarry`。
- **新增事件类型**：`ALLOWED_EVENT_TYPES` 与 `data/schema/event.schema.json` 同步新增 `SpaceLevelUp`、`TalentActivated`、`TalentTriggered`、`AchievementUnlocked`、`ProgressCounterUpdated`、`ProgressionCommandRejected`、`CycleStarted`（27→34），复用已有 `CharacterRecruited`、`MemoryCreated`、`InheritanceApplied`。所有事件仅含公开元信息，记忆体冻结不写入私聊正文。
- **存档兼容**：`SaveSnapshot` 顶层字段未变，P8 数据写入 `permanent_growth`、`memory_bodies`、`inheritance_records` 与 `progress.counters / achievements / recruit_salt / recruit_candidates`；P6/P7 旧快照缺少这些字段时按默认值恢复，保证既有验收无损。世界结算通过 `ProgressCounterUpdated` 事件与回合号去重，续跑不重复累计计数器。
- **范围边界**：按 15 章「V0.4（P8）不阻塞试玩闭环」，P8 正式交付先实现 Engine/Core 成长能力与可自动化验收，未新增桌面端成长面板，也未回改 P1–P7 规则与验收。随后经用户「继续」授权，在同一 P8 内补齐桌面端成长入口（见 D-007）。

## D-007 P8 桌面成长抽屉与局间裁定通道（P8 桌面补强）

- **日期**：2026-12-26
- **状态**：已实施
- **只读投影**：新增 `apps/engine/src/growth_view.rs` 的 `GrowthView`，作为 `UiView.growth` 增量字段（P7 既有字段全部保留）；涵盖空间等级、天赋槽与天赋池、记忆体、继承记录、成就、进度计数器、招募候选与成本、当前等级可选世界、世界结束标记。升级是否足够由 Engine 的 `can_upgrade_space` 计算为 `upgrade.ready` 与 `upgrade.blockers`，UI 不自行判断「够不够升」，也不缓存推断值。
- **指令通道**：`apps/desktop/src-tauri/src/session.rs` 新增 `DesktopProgression` 实现 `ProgressionCommandSink`，`RunOptions.progression_commands` 从 `None` 接入队列；`main.rs` 注册 `submit_progression_command` 与 `recent_progression_outcomes`（Tauri command 由 7 个增至 9 个）。运行中指令由阶段边界裁定，世界结束后由 `apply_progression_command_to_save()` 复用同一个 `apply_progression_command()` 裁定并走 12.1 双槽原子写盘；`turn.rs` 在世界循环结束后额外消费一次队列，避免结束瞬间提交的指令丢失。
- **UI 布局**：`GrowthPanel.tsx` 以右侧抽屉挂在顶栏「永久成长」按钮下，不改变 P7 三栏布局；分 11.1 空间等级与周目选择、11.2 永久天赋、11.5 招募与候选、11.3/11.4 记忆体与继承、11.6 成就与计数器、成长裁定反馈六块，所有按钮只提交 `ProgressionCommand` 意图，拒绝与成功均写入事件并可复盘。
- **隐私与版本影响**：记忆体投影只含公开经历与角色自身冻结片段，不含私聊正文；`data/constants.json`、`data/progression.json`、`data/prompts/system_v1.md`、`system_prompt_version`、`fixture_epoch` 均未改，P1–P7 规则与验收无损。桌面壳版本随 V0.4 升为 `0.4.0`；Tauri 2 Windows 构建仍 `not_verified`（沿用 D-001）。

## D-008 当前工具链有符号饱和减法异常与预算扣减防御（模拟游玩回归）

- **日期**：2026-12-27
- **状态**：已实施
- **发现**：按真实玩家路径模拟游玩（seed 5：启动 → 空投/改写/非法干预 → 提前成长指令拒绝 → 通关 → 升级 2 级 → 招募）时，升级扣 600 后快照为 `vault_balance=320 / run_available=20 / run_spent=80`，再提交招募（成本 100）抛出 `Err("拒绝写入非法快照：snapshot: 神力三栏不得为负")`，绕过 `ProgressionOutcome` 裁定通道且未写 `ProgressionCommandRejected`。
- **根因（工具链级）**：本沙箱 `rustc 1.99.1` 下**有符号整数**的 `saturating_sub` / `checked_sub` 行为异常：`20i32.saturating_sub(100) == -80`、`20i32.checked_sub(100) == Some(-80)`（独立最小程序复现）；无符号 `u32::saturating_sub` 与 `saturating_add` 正常。经全量检索，项目内仅 `apps/engine/src/progression.rs` 的 3 处 `run_available`（`i32`）扣减命中该异常；其余 `saturating_sub` 均为 `u32`/`u64`，不受影响。
- **修复**：新增 `deduct_run_available(available, cost)`，以显式分支判断保证下限 0，不依赖有符号 `saturating_sub`；`UpgradeSpaceLevel` / `Recruit` / `RefreshCandidates` 三条扣费分支统一前置校验 `vault_balance >= cost && run_available >= cost`，不足时走 `reject()` 写 `ProgressionCommandRejected` 并返回 `ProgressionOutcome { accepted: false }`，与 `ApplyInheritance` 裁定纪律一致。新增回归测试 `p8_progression_never_writes_negative_treasury_on_insufficient_run_available` 覆盖内存与局间落盘两条路径。
- **约束**：不改 `data/constants.json`、成长配置、价格、额度与 P1–P7 规则；所有既有验收无损。

## D-009 应用内下载、安装与自动更新（V0.4 桌面交付补强）

- **日期**：2026-12-27
- **状态**：已实施（Windows 原生打包与 updater 实跑仍 `not_verified`，见 D-001）
- **版本对齐**：`apps/desktop/src-tauri/tauri.conf.json` 的 `version` 由 `0.1.0` 对齐为 `0.4.0`，与 `Cargo.toml` / `package.json` 一致；开启 `bundle.createUpdaterArtifacts: true`，配置 `plugins.updater.endpoints` 指向 `jiao13141314-maker/zhushen-kongjian` 的 `releases/latest/download/latest.json`，Windows 安装模式 `passive`，并启用 `requireSignedVersion: true`（签名 trusted comment 中的版本号必须与发布清单一致，防止旧包配新版本号的降级攻击）。
- **依赖与权限**：原生接入 `tauri-plugin-updater = "2.14.1"`，`main.rs` 注册 `tauri_plugin_updater::Builder::new().build()`；前端接入 `@tauri-apps/plugin-updater ^2.14.1` 与 `@tauri-apps/plugin-process ^2.4.0`；新增 `apps/desktop/src-tauri/capabilities/default.json` 授予 `core:default` 与 `updater:default`（含 `allow-check` / `allow-download` / `allow-install` / `allow-download-and-install`）。
- **签名与私钥纪律**：Tauri 2 updater 的 minisign 签名不可关闭。`pubkey` 必须填 `tauri signer generate` 产出的 `.pub` 全文（base64 封装的 minisign 公钥），而非裸 minisign 公钥字符串；签名由 `tauri build` 自动完成，私钥只经 `TAURI_SIGNING_PRIVATE_KEY` / `TAURI_SIGNING_PRIVATE_KEY_PATH` 与 `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` 进程环境变量注入，禁止写入仓库或 `.env`。随配置附带的公钥仅用于完成本地签名验签链路验证；**正式发布前须自行生成密钥对并替换 `pubkey`，否则无法用自有私钥发布更新**。
- **更新交互**：`apps/desktop/src/updater.ts` 的 `useUpdater(native)` 在桌面端启动 2 秒后延迟自动检查一次，顶栏增加「检查更新 / 有新版本」入口与 `UpdatePanel.tsx` 抽屉，展示当前版本、目标版本、发布日期、更新说明、下载进度（Started/Progress/Finished）与手动下载 Releases 兜底链接。用户确认后先调用 `api.saveRemainingClock()` 写回免死弹窗倒计时与存档时钟，再 `download` → `install`；Windows 由安装器自动重启，其他平台调用 `relaunch()`。检查失败只在更新面板提示，不阻塞 Engine 会话，也不让 UI 参与任何游戏规则裁定。
- **构建与发布**：`scripts/build-windows.ps1` 从 P1 骨架改为真实流程（断网 workspace 检查 → 强制校验签名私钥环境变量 → 前端构建 → `npm run tauri build` → 校验 `.sig` 产物）；新增 `scripts/generate-latest-json.ps1` / `.cmd` 从带 `.sig` 的 `.zip` 产物生成 `version / notes / pub_date / platforms` 的 `latest.json`。
- **版本锁与规则保护**：`data/constants.json`、`data/progression.json`、`data/prompts/system_v1.md`、`system_prompt_version`、`fixture_epoch` 均未改；P1–P8 规则、存档版本锁与全部断网测试不受影响。

## D-010 桌面原生壳真实编译与自动更新端到端实测修复（V0.4 验证补强）

- **日期**：2026-12-27
- **状态**：已实施；Linux 原生壳编译、签名打包与 updater 全链路实测通过，Windows MSI/NSIS 实跑仍 `not_verified`
- **触发**：用户要求「找办法去测试」。查明 Ubuntu 24.04 的 apt 源提供 `libwebkit2gtk-4.1-dev` 等 Tauri 2 Linux 前置库，安装后首次真正编译桌面壳与打包 updater 产物，暴露出此前因 `not_verified` 未发现的 5 个真实缺陷并逐一修复：
  1. `apps/desktop/src-tauri/src/session.rs` 引用 `maingodspace_core::schema::load_data_dir`，但 `Cargo.toml` 漏了 `maingodspace-core` 依赖 → 补 `maingodspace-core = { path = "../../../packages/core" }`。
  2. 缺少 `icons/icon.png` 导致 `tauri::generate_context!()` 编译期报错；AppImage 打包还要求 512×512 方形图标 → 生成桌面图标集并在 `tauri.conf.json` 的 `bundle.icon` 中显式包含 `icons/icon.png`。
  3. `tauri build / bundle` 只读取 `TAURI_SIGNING_PRIVATE_KEY`（可为密钥内容或文件路径），`TAURI_SIGNING_PRIVATE_KEY_PATH` 仅用于 `signer sign` → 修正 `scripts/build-windows.ps1` 在仅提供 PATH 时读入并注入 `TAURI_SIGNING_PRIVATE_KEY`，同步修正 README 与故障表。
  4. `updater.ts` 在非 Windows 平台调用 `relaunch()`，但原生侧未注册 `tauri-plugin-process` 且 `capabilities/default.json` 未授 `process:default`，实测报 `Command plugin:process|restart not allowed by ACL` → 补 `tauri-plugin-process = "2.4.0"` 依赖、`main.rs` 注册 `tauri_plugin_process::init()` 与 `process:default` 权限。
- **端到端实测**：按照 Tauri 官方推荐的本地更新服务器方法（本地 HTTP `latest.json` + 0.3.0 旧版客户端 + 0.4.0 签名产物），在 Xvfb 虚拟显示中驱动真实 Tauri 应用完成 `check()` → `download()` → 公钥验签（含 `requireSignedVersion`）→ `install()` → `relaunch()`，重启后新程序输出标记字符串。另用真实 80.16 MiB 签名 AppImage 验证了完整下载与验签。
- **沙箱文件系统说明**：本沙箱 overlayfs 下普通文件与目录的 `st_dev` 分别为 61 / 60（同一 `st_mnt_id`），导致 Tauri 的 `TempDirNotOnSameMountPoint` 保护误触发；在 `/dev/shm` tmpfs 下文件与目录 `st_dev` 一致，安装与重启环节通过。该现象属沙箱文件系统特性，非项目代码或 Tauri 通用缺陷。
- **版本锁与规则**：`data/constants.json`、`data/progression.json`、提示词与 `fixture_epoch` 均未改；P1–P8 规则与全部断网测试无损。

## D-011 模拟游玩修复：多周目初始化、升级判定一致性与桌面 UI 显示（V0.4 实测补强）

- **日期**：2026-12-27
- **状态**：已实施（4 项实测缺陷已修复并回归）；另发现 1 项涉及规则口径的缺口需决策，见下文
- **触发**：用户「你去模拟游玩一下，顺便看看有没有什么问题」。在桌面会话层按真实玩家路径跑 seed 5，并在 Xvfb 中启动真实 Tauri 桌面窗口逐项点击验证。
- **修复 1｜多周目流程死锁（上次登记项落地）**：`SelectWorld` 原先只写 `CycleStarted` 并持久化永久成长，不清零单局状态，导致恢复时因 `phase=world_end` 直接返回终局快照（0.04s），玩家无法进入下一周目。现由 `EngineState::reset_for_next_cycle(&data.characters)` 在局间落盘路径统一重置 `round / phase / world_ended / objectives / resolve_cursor / pending_prompts / handled_decision_ids / interventions_used / death_override_used / facts / scene_by_character / inventory / clues / recruit_candidates`，按 `floor(vault_balance × constants.treasury.run_budget_ratio)` 刷新 `run_available` 并归零 `run_spent`；角色卡保留已继承的属性/技能与已招募成员，装备与底线回到数据模板，永久成长/记忆体/继承记录/进度计数器原样携带。同步修正 `apply_world_end_progression` 的 `ProgressCounterUpdated` 去重条件：增加 `e.save_seq == state.save_seq`，避免新周目重回同一回合时被旧日志误判为已结算。新增回归测试 `p8_select_world_resets_run_state_and_carries_permanent_growth`。
- **修复 2｜升级条件投影与 Engine 判定不一致**：`can_upgrade_space` 原先只校验金库余额，UI 可能显示「条件已满足」而 Engine 以「本局可用神力不足」拒绝。现统一加入 `run_available` 参数，`GrowthView` 与 `UpgradeSpaceLevel` 共用同一判定函数。
- **修复 3｜底线与装备显示 `[object Object]`**：`types.ts` 把 `CharacterView.boundaries / equipment` 误声明为 `string[]`，实际 Rust 投影为结构化对象数组，导致 `RosterPanel` 与 `GrowthPanel` 用 `Array.join` 渲染出 `[object Object]`。现修正类型声明并新增 `apps/desktop/src/format.ts` 的 `formatBoundaries / formatEquipment`，展示 `trade_no_exit（absolute）`、`卷尺（I01）` 等可读文本。
- **修复 4｜启动瞬间误导性「存档损坏」告警**：会话刚启动时 `ui_view()` 尚未读到首份存档，错误被写入 `notice` 且成功刷新后未清除。现仅在已有一次成功投影后才显示读取错误，成功刷新时自动清除陈旧 Engine 读取错误。
- **需决策项｜结算收入未接入（经济死锁）**（该口径已由 D-015 落地实施）：`data/constants.json` 已配置 `settlement.grade_rewards`（S200/A150/B100/C50）、`all_alive_bonus=50`、`zero_death_bonus=80`，且 `apply_settlement_income()` 已实现，但全项目无调用点，世界结算从不发放神力收入。结果是金库只出不进：升级 2 级扣 600、干预扣 80 后金库仅剩 320，后续周目再怎么通关也攒不到 3 级所需的 800。规格 10.4.1 未给 S/A/B/C 的客观评级算法，且现有 P6/P7/P8 多处确定性测试断言了结算后固定金库数值，故本轮不擅自接入；建议按「通关按全员存活+零死亡判定 S/A/B，失败/全死保底 C 且无加成，中止不发」补入 `apply_world_end_progression`，并同步更新受影响的确定性断言后再实施。
- **版本锁与规则保护**：`data/constants.json`、`data/progression.json`、提示词与 `fixture_epoch` 均未改；P1–P7 规则与全部断网测试无损。

## D-012 模拟游玩剧本入库与可玩世界 W02 全链路接入（V0.4）

- **日期**：2026-12-27
- **状态**：已实施并回归通过；Windows MSI/NSIS 实跑仍 `not_verified`
- **触发**：用户「写一个个剧本接进去」，并明确选择「两者都接进去」（模拟游玩剧本正式接入仓库 + 新增可玩世界剧本 W02 全链路接入）。
- **主线 1｜模拟游玩剧本入库**：将临时 harness 迁入 `tools/playthrough/`（独立 crate，根 `Cargo.toml` 中 `exclude`），直接 `#[path]` 链接 `apps/desktop/src-tauri/src/session.rs`，支持 `--world / --next-world / --seed / --save-dir`，内置确定性断言（合法/非法干预、提前成长拒绝、通关、局间升级与天赋、跨世界重锁、恢复后第二周目通关、永久成长累计）。附 `scripts/playthrough.sh` / `.ps1`，覆盖 `W01 → W02` 与 `W02 → W01` 双向路径。
- **主线 2｜W02「断线的诊疗舱」**：新增 `data/worlds/W02.json`（`world_tier=2`、3 场景 `S11 接收前厅 / S12 隔离病区 / S13 封存药库`、独立事实/动作/物品 `I21`、线索 `c21/c22`、隐藏目标 `O02`），并扩展 `data/schema/world.schema.json` 与 `WorldData` 的可选 `objective_rules` 字段。`EngineState::refresh_objectives()` 改为：世界声明 `objective_rules` 时按数据驱动谓词（`clue:` / `item:` / `fact:<scene>:<fact_type>=<value>` / `all_alive`）求值，未声明时沿用 W01 兼容推导，**W01 数据与 seed 5 日志哈希零变化**。
- **关键设计｜跨世界数据版本锁（D-012 核心）**：`data_version_lock()` 按 `world_id` 哈希 `worlds/{world_id}.json`，而 `check_version_lock()` 禁止换版。故 `SelectWorld` 成功时不再沿用旧世界锁：`apply_progression_command_to_save()` 加载目标世界数据、重算目标世界锁、替换 `state.world` 并调用 `reset_for_next_cycle()`，以新锁写 manifest 与快照；新增 `persistence::active_world_id()` 从当前活动槽读取 `world_id`，仅用于选择对应世界的锁，随后 `load_snapshot()` 仍完整校验，不构成绕过。桌面 `session.rs` 的 `StartOptions` 增加 `world_id: Option<String>`（续跑省略时从活动槽自动判定），`ui_view / save_remaining_clock / submit_progression_command` 全部按当前世界取锁；CLI `--world` 与 `default_script_for_world()` 同步支持 W02。
- **配置与 UI**：`data/progression.json` 在 2～5 级解锁 `W02`（1 级仍为「基础试玩与 1 个世界」），不改任何成本、计数器阈值与 `constants.json`；`WorldOptionView` 增 `name`，桌面启动面板增加起始世界选择，成长抽屉显示世界中文名。
- **0 非法动作与绝对底线**：W02 默认 fixture 在 seed 5 下第 7 回合 `world_cleared`、0 `rejected_actions`、目标 `O01/O02` 均完成；R03 的 `R03-B01`（`forbidden_sign=true` 禁入 `enter_forbidden_area`）在 W02 中同样由 `validate_boundary` 强校验，并以单测覆盖。
- **版本锁与规则保护**：`data/constants.json`、`data/prompts/system_v1.md`、`system_prompt_version`、`fixture_epoch` 未改；W01 数据与默认脚本未改，P1–P11 全部断网测试无损；D-011 登记的「结算收入未接入」仍待用户决策，本轮未擅自接入。

## D-014 Windows 实机打包与发布链路修复（V0.4 首发）

- **日期**：2026-12-27
- **状态**：已实施；Windows 11 实机装齐 Rust 1.101（MSVC）+ VS Build Tools 2022 后，`build-windows.ps1` → NSIS 安装包 → 静默安装 → 启动 → `generate-latest-json.ps1` 全链路实测通过
- **触发**：用户要求「打出可下载安装的 Windows 安装包」，并规定每次只推一个小版本、推送前先列改动清单。
- **实机暴露并修复的缺陷**：
  1. **全部 `.ps1` 无 UTF-8 BOM**：Windows 自带 5.1 按 ANSI 读带中文的脚本，`build-windows.ps1` 直接语法报错（`意外的标记")"`）。为 `scripts/*.ps1` 共 9 个文件补 UTF-8 BOM，逐个用解析器校验 0 错误；`.cmd` 包装无中文无需改。
  2. **Tauri 2 的 Windows 更新产物不是 `.zip`**：实际产物为 `bundle\nsis\MainGodSpace_<版本>_x64-setup.exe` 与同名 `.sig`（签名 trusted comment 含 `file:` 与 `version:`）。`generate-latest-json.ps1` 原先只扫 `*.zip` 会报「未找到带有效 .sig 的更新包」；改为优先扫描 `*-setup.exe` + `.sig`（保留 `.zip` 兼容），实测生成 `windows-x86_64` 条目，URL 指向 `releases/download/v0.4.0/...setup.exe`，signature 为完整 `.sig` 文本。
  3. **MSI 与 NSIS 同一轮打包时后一个包会带错 `__TAURI_BUNDLE_TYPE`**：首轮 `tauri build`（`targets: all`）先 patched 为 MSI，再给 NSIS 打包时警告 `__TAURI_BUNDLE_TYPE variable not found`，装出来的程序更新时会认错安装方式。`build-windows.ps1` 改为只打 `--bundles nsis`；实测干净重建后目标 exe 标记为 UNK，打包后安装目录内 exe 标记为 `__TAURI_BUNDLE_TYPE_VAR_NSS`，无警告。
  4. **npm 传参吞 `--bundles`**：`npm run tauri -- build --bundles nsis` 实际执行成 `tauri build nsis`，cargo 报 `unexpected argument 'nsis'`。脚本改为直接调用 `apps/desktop/node_modules/.bin/tauri.cmd build --bundles nsis`。
  5. **交互终端下 tauri 弹 `Password:` 卡住脚本**：tauri-cli 见 stdin 是终端就提示输入私钥口令（无口令需回车）。脚本以空的管道 stdin 运行 `tauri.cmd`，使其走「no password provided, assume empty」分支，非交互完成签名。
- **工具缓存**：Tauri 的 NSIS 3.13 / `nsis_tauri_utils 0.6.1` / WiX 3.14.1 缓存在 `%LOCALAPPDATA%\tauri`；本机直连 GitHub Releases 下载仅 ~1 KB/s，改由镜像站取回并按源码常量校验 SHA1/SHA256 与 dll 哈希后解压入缓存（缓存不入库）。
- **实测证据**：`build-windows.ps1` 退出码 0，`MainGodSpace_0.4.0_x64-setup.exe`（3.45 MiB）+ `.sig` 生成；`MainGodSpace_0.4.0_x64-setup.exe /S` 静默安装到 `%LOCALAPPDATA%\MainGodSpace`，文件齐全；启动后进程存活、窗口标题「主神空间」。`generate-latest-json.ps1` 退出码 0，`latest.json` 字段与 URL 核对无误。
- **版本锁与规则保护**：本轮只动 `scripts/` 与文档，`data/*`、提示词、`constants.json` 与全部业务规则零改动；95 个断网测试与 W01/W02 日志哈希不受影响（未改 Rust 代码）。
## D-015 结算收入接入与 S/A/B/C 评级口径（V0.4.1）

- **日期**：2026-12-27
- **状态**：已实施并回归通过（`cargo test --workspace` **97 passed / 0 failed**）
- **触发**：用户确认 v0.4.0 已上传后指令「继续推进」；落实 D-011 登记的待决策项（结算收入未接入导致的经济死锁）。
- **评级口径（只看程序事实，AI 文本不参与）**：
  - 世界结束（`world_ended` 已锁存）时由 `apply_world_end_progression` 调用 `compute_settlement` 计算，并走既有 `apply_settlement_income` 入账；`settlement_paid` 保证每个世界只发一次，续跑不重复返还。
  - 全员存活 = 结算时所有角色均 `alive`；零死亡 = 全员存活且本局未出现任何 `CharacterDied`（新增状态字段 `deaths_this_world`：伤害致死、免死额度耗尽、拒答致死、超时致死均计数；新周目清零；随快照 `progress.deaths_this_world` 持久化，旧存档缺省按 0 读入）；全部目标 = 世界声明的 `objectives` 全部在 `objectives_completed` 中。
  - 评级：`player_aborted` → `none`（不结算）；`world_cleared` → **S**（全部目标 + 全员存活 + 零死亡）/ **A**（全部目标 + 全员存活，但本局有死亡记录）/ **B**（通关且「全部目标」或「全员存活」至少满足其一）/ **C**（其余通关情形）；未通关（`world_failed` / `all_dead` / `round_limit_reached`）→ 取 `constants.settlement.failed_or_all_dead_grade`（C）。
  - 金额：`grade_rewards[grade] + (通关且全员存活 ? all_alive_bonus : 0) + (通关且零死亡 ? zero_death_bonus : 0)`。按现行 `constants.json`：S 330（200+50+80）；A 200（150+50）；B 230（仅主目标且零死亡：100+50+80）/ 150（仅主目标且全员存活但有死亡记录）/ 100（全部目标但有人死亡）；通关 C 50；未通关只发保底 C=50、不发任何奖金。
  - 经济校验：完美通关 S 每次 +330；按 D-011 记录的「升级 2 级扣 600 + 干预扣 80 后金库 320」，再通关 2 次即 320+660=980 ≥ 3 级升级成本 800，经济死锁解除。
- **留痕**：`ProgressCounterUpdated`（`reason=world_end`）payload 增加 `summary`（中文结算说明，直播流可直接显示）、`settlement_income` 与 `settlement{grade,base,all_alive_bonus,zero_death_bonus,amount,paid,all_objectives,all_alive,zero_death}`；不新增事件类型，`event.schema.json` 与 `ALLOWED_EVENT_TYPES` 不变。
- **改动文件**：`apps/engine/src/progression.rs`（`SettlementIncome` + `compute_settlement` + 结算入账与事件字段）、`apps/engine/src/state.rs`（`deaths_this_world` 字段/快照/新周目清零/伤害致死计数）、`apps/engine/src/intervention.rs`（3 处致死计数）、`apps/engine/src/lib.rs`（导出 `compute_settlement` / `SettlementIncome`）、`apps/engine/tests/engine_p8.rs`（新增 2 项：评级/奖金/保底/中止/幂等矩阵 + 真实 W01 seed 5 S 级端到端）、`apps/engine/tests/engine_p6.rs` / `engine_p7.rs` / `engine_p8.rs`（受结算影响的终局金库断言按新口径更新）；版本 0.4.1（`tauri.conf.json` / `Cargo.toml` / `package.json` / 更新面板默认显示 / 打包脚本默认参数）；`README.md` 与 docs。
- **验证**：`cargo test --workspace` **97 passed / 0 failed**；`apps/desktop/src-tauri` `cargo check` **0 error**；`scripts/build-windows.ps1 -Version 0.4.1` 退出码 0 并产出 `MainGodSpace_0.4.1_x64-setup.exe` + `.sig`；`scripts/generate-latest-json.ps1 -Version 0.4.1` 退出码 0；本机静默安装 0.4.1 后启动存活。
- **版本锁与规则保护**：`data/*`（`constants.json` / `rules.json` / `worlds` / `prompts` / `progression.json`）零改动；W01/W02 数据与默认脚本不变；确定性测试仍为「同 seed 两次日志哈希一致」的相对断言，事件日志哈希因 `ProgressCounterUpdated` 新增 payload 字段而变化，但可复现。

## D-016 安装包内置 data 资源与默认存档目录（V0.4.2 可玩性修复）

- **日期**：2026-12-27
- **状态**：已实施并在 Windows 11 实机验证
- **触发**：用户反馈「数值之后慢慢改没关系，关键是能不能正常游玩」。实测 v0.4.0 / v0.4.1 安装版启动窗口正常，但点「启动」后只创建空存档目录，三栏空白，无法进入世界。
- **根因**：`apps/desktop/src-tauri/tauri.conf.json` 的 `bundle` 未配置 `resources`，安装目录（`%LOCALAPPDATA%\MainGodSpace`）只有 `maingodspace-desktop.exe` 与 `uninstall.exe`，没有 `data/`；`SessionState::data_dir()` 只在 `MGS_DATA_DIR`、`cwd/data`、exe 旁 `data` 查找，找不到数据目录，`load_data_dir` 失败，引擎开局线程直接报错退出（错误只写入 `last_error`，界面提示不明显，表现为三栏全空）。
- **修复**：
  1. `tauri.conf.json` 增加 `bundle.resources = { "../../../data/": "data/" }`，把仓库 `data/`（constants/rules/worlds/characters/items/skills/talents/prompts/progression/schema）作为安装资源打进 NSIS 安装包，安装后在 exe 旁生成 `data/`。
  2. 桌面会话默认存档目录改为 `%APPDATA%/MainGodSpace/save`：`StartOptions.save_dir` 为空时后端调用 `default_save_dir()`；前端默认 `saveDir` 置空并给出 placeholder，不再依赖相对 cwd 的 `./.mgs_save`（避免从只读目录启动时创建存档失败）。
- **实测证据（Windows 11，0.4.2 安装包 `MainGodSpace_0.4.2_x64-setup.exe` 3,619,948 B）**：
  - 静默安装后 `%LOCALAPPDATA%\MainGodSpace\data\constants.json` 等全套数据存在。
  - 启动 → 点「启动」→ 默认存档目录 `%APPDATA%\MainGodSpace\save` 生成 `slot_A.json / slot_B.json / manifest.json / events.jsonl / review.jsonl`；界面显示世界「封锁的旧站」、3 名轮回者（沈九/大宝/阿岚）、世界直播流，并自动推进至第 4/12 回合 `world_end`、存档 38、金库 1330（S 级结算 +330 已入账）。
  - 点「永久成长」→「提交升级指令（由 Engine 裁定）」成功：空间 2 级、金库 1330 扣 600 后为 730、存档 38。
  - 结束进程重启 → 勾选「从双槽存档恢复」→ 启动 → 恢复到同一终局状态（4/12 world_end、存档 38、金库 730）。
- **改动文件**：`apps/desktop/src-tauri/tauri.conf.json`（resources + 版本 0.4.2）、`apps/desktop/src-tauri/src/session.rs`（`default_save_dir` 与 `start` 分支）、`apps/desktop/src/App.tsx`（默认存档目录留空 + placeholder）、版本号文件（`Cargo.toml` / `Cargo.lock` / `package.json` / `UpdatePanel.tsx` / `scripts/build-windows.ps1` 默认参数）、文档。
- **版本锁与规则保护**：`data/*` 零改动；未改引擎规则与事件；v0.4.1 的结算口径（D-015）原样带入本版。

## D-017 像素小人直播舞台（V0.4.3 画面表现）

- **日期**：2026-12-27
- **状态**：已实施并在 Windows 11 实机验证
- **触发**：用户提出「战斗画面和剧情能不能变成像素小人那样，对话用气泡框显示，战斗也用像素小人展示」；名册面板（左栏）暂不改动。
- **定位**：纯前端表现层改造，不触碰引擎规则、事件、数据与存档格式；`data/*` 零改动。
- **实现**（新增 `apps/desktop/src/components/PixelStage.tsx`，挂载于中栏「世界直播流」顶部）：
  1. **像素舞台画布**：320×112 逻辑像素画布，CSS `image-rendering: pixelated` 放大。6 个场景各有程序化像素背景（旧站大厅 / 转运走廊 / 封锁库房 / 接收前厅 / 隔离病区 / 封存药库），带应急灯闪烁、顶灯闪断、对讲机指示灯等细节。
  2. **像素小人**：16×21 手写像素格子（头发/肤色/眼睛/外衣/暗部/下装/鞋），R01 沈九（锈橙）、R02 大孟（蓝）、R03 阿岚（青）配色固定，其余角色按序取备用配色；头顶实时血条、脚下名牌；阵亡变灰并显示像素骷髅。
  3. **对话气泡**：`CommunicationSent(public)` → 白色气泡；`ActionSubmitted` → 淡紫「行动」气泡（显示 AI 行动意图原文）；`CommunicationSent(private 占位)` → 深紫斜体「私聊」气泡（只写「对 XX 耳语了几句」，正文不泄露，与公开日志口径一致）。
  4. **战斗/检定表现**：`CheckResolved` → 小人前冲出拳、像素冲击星爆、顶部像素骰子卡（各骰点数、修正、总值 / 目标、成功/失败）；`DamageApplied` → 闪白 + 震屏 + 红色飘字；`CharacterDied` → 倒地骷髅；`WorldAdvanced(heal)` → 绿色 +N；`InterventionUsed` → 金色横幅；`WorldEnded` → 结算横幅（拼上 `ProgressCounterUpdated.summary` 的 S/A/B/C 神力结算）；`WorldAdvanced(scene_to)` → 走入/切场。
  5. **分镜回放**：把事件流投影成「分镜」（speak/whisper/act/check/damage/die/heal/item/fact/move/end/intervene），按事件顺序逐幕播放（积压时自动加速，追平后恢复 1.0×）。首次载入已有存档停在最新一幕；新一局从第一幕自动开演；底部提供「重播本局 / 跳到最新」与进度显示。位置、血量、存活状态按事件逐幕回放还原（含每幕所在场景）。
- **改动文件**：`apps/desktop/src/components/PixelStage.tsx`（新增）、`apps/desktop/src/components/LiveStream.tsx`（中栏顶部挂载）、`apps/desktop/src/styles.css`（舞台/气泡/骰子/横幅样式）、版本号文件（`Cargo.toml` / `Cargo.lock` / `package.json` / `tauri.conf.json` / `UpdatePanel.tsx` / `scripts/build-windows.ps1` 默认参数）、文档。
- **实测证据（Windows 11，0.4.3 安装包）**：
  - 静默安装 0.4.3 → 勾选「从双槽存档恢复」启动，中栏顶部出现像素舞台：S03 封锁库房背景 + 沈九/大孟像素小人 + 血条 + 名牌，底部「共 25 幕 · 已同步最新」。
  - 点「重播本局」逐帧核对：S01 大厅 3 人登场、沈九气泡「先勘查大厅平面图」；S02 走廊铁门 + 大孟检定骰子卡 `force_door 3 6 4 +5 → 18 / 目标 17 成功` + 星爆；阿岚行动气泡「我守住走廊」；S03 库房沈九行动气泡「我取走对讲机」；`take_radio 6 3 1 +4 → 14 / 目标 14 成功`。
  - 当前两个世界数据没有攻击/扣血动作（`damage:` 效果为空），所以「战斗」现阶段以检定骰子 + 冲击特效呈现；受击飘字/震屏/倒地骷髅已按事件实现，等有 `DamageApplied` / `CharacterDied` 事件（免死/超时致死或后续世界加入伤害动作）即自动展示。
  - 回归：`cargo test --workspace --offline` 97 passed / 0 failed；前端 `tsc --noEmit && vite build` 通过（47 modules）；`build-windows.ps1 -Version 0.4.3` 退出码 0。
- **版本锁与规则保护**：`data/*` 零改动；引擎与事件零改动；RosterPanel（左栏名册）未改动。

## D-018 像素画风整体升级（V0.4.4 舞台美术）

- **日期**：2026-12-27
- **状态**：已实施并在 Windows 11 实机验证
- **触发**：用户要求「先上网搜类似参考再改画面」→ 参考 RimTalk（粗描边米色气泡 + 像素头像）、Wagotabi（俯视像素场景 + 头顶气泡）、AI Town（像素场景 + 观察面板）、Pixel VN UI（头像框 + 名字牌 + 选项气泡）、Undertale 风战斗面板后，用户选择「像素画风整体升级」：重绘场景背景 + 描边色阶、小人放大、粗描边气泡 + 尖角 + 名字牌。版式不变（HUD / 底栏 / 回放控制原位），左栏名册与右栏未改。
- **实现**：
  1. 画布 320×112 → 320×128；`GROUND_Y` 84→88；`FEET_Y` 100→114；`SPRITE_W=22 / SPRITE_H=30`。
  2. 像素小人重绘为 22×30（1px 外轮廓 `o` + 多档明暗：`h/H` 发、`s/S` 肤、`e/w` 眼与眼白、`r` 腮红、`c/C/d` 衣、`P` 裤、`B/k` 鞋）；调色板扩为 14 字段（沈九锈橙 / 大孟蓝 / 阿岚青紫，备用紫衣、赭红衣，阵亡灰调 `DEAD_PALETTE`）。
  3. 六个场景背景重写：新增通用 `box(ctx,x,y,w,h,fill,outline,hi)`（1px 描边 + 顶部高光）；大厅/走廊/库房/前厅/病区/药库内全部物件加描边与高光暗部、壁板竖缝明暗双线、地砖亮暗缝、踢脚线；顶灯光晕由大矩形改为三档阶梯像素光。
  4. 气泡：3px 粗描边 + 2px 小圆角 + 硬投影；气泡上沿骑一个 2px 描边名字牌（`{name}` / `{name} · 行动` / `{name} · 私聊`）；行动/私聊用 CSS 变量切四色（底/边/字/牌）；底部像素阶梯尖角；正文 `-webkit-line-clamp: 3`。
  5. 脚下名牌改米色像素小牌（1px 暗边 + 1px 投影），阵亡灰底划线；血条 18×2 → 24×3 加 1px 黑描边 + 内部高光；脚下阴影改双层像素椭圆；骷髅绘制按新宽度居中。
  6. HUD 牌 / 直播牌 / 骰子卡 / 浮字 / 横幅 / 事件条 / 按钮统一为直角像素描边（2-3px）+ 硬投影；骰子块加 2px 描边与内阴影。
- **未动**：`data/*`、引擎、事件、存档格式、Beat 逻辑与回放时序、界面三栏版式；`RosterPanel`（名册）与 `InterventionPanel`（干预台）按此前要求未改。
- **实测证据（Windows 11，0.4.4 安装包 `MainGodSpace_0.4.4_x64-setup.exe`，3,628,900 B，sha256 `896296b9…`）**：
  - 静默安装 → 启动 → 勾选「从双槽存档恢复」→ 中栏像素舞台：S03 封锁库房（两货架各 12 箱 + 告示板 + 对讲机 + 木箱 + 地砖），沈九/大孟 22×30 像素小人带描边、腮红、血条与「沈九 / 大孟」米色名牌。
  - 点「重播本局」抓帧核对：帧 2 起 S01 大厅 3 人 + 白色气泡（名字牌「沈九」）「先勘查大厅平面图」；帧 10/15/19 淡紫行动气泡「沈九 · 行动 / 我穿过铁门前往走廊」「大孟 · 行动 / 我守住走廊」「阿岚 · 行动 / 我取走对讲机」；帧 25 起切到 S02 走廊（只显示在场景内的沈九/大孟）；HUD「第 1/12 回合 · S01」→「第 2/12 回合 · S02」；底栏「像素直播回放 3 / 25 → 11 / 25」。
  - 回归：`cargo test --workspace --offline` 97 passed / 0 failed；前端 `tsc --noEmit && vite build` 47 modules；`build-windows.ps1 -Version 0.4.4` 退出码 0；安装后窗口启动正常。
- **已知限制**：气泡/名牌仍用系统字体（未引入像素中文字体，避免包体骤增）；战斗仍以检定骰子 + 冲击特效呈现（数据无攻击扣血动作）。


## D-019 战术格盘地图与战斗信息层（V0.5.0，2026-12-28）

- **状态**：已实施；前端 type-check/build 与离线渲染通过。Windows 安装包未在本轮重打/签名。
- **触发**：用户反馈「代码还有 UI，战斗的什么都是还要加强，最重要的就是战斗，本来想的是像素小人 + 气泡框对话 + 地图战斗的，但是做成了现在这样」，并要求广泛搜索类似参考。
- **调研与取舍**：
  - [Darkest Dungeon 的站位式回合战斗](https://www.rockpapershotgun.com/how-darkest-dungeon-found-new-horror-through-its-turn-based-combat#1)：站位、先后手本身就是可读的策略信息，所以把「先攻序」和站位牌面从文字流里提到地图上。
  - [Into the Breach 的可见意图设计](https://www.seeles.ai/resources/blogs/zh/how-to-build-visible-enemy-intentions-for-an-original-game-inspired-by-into-the-breach-with-ai#1)：行动前用高亮格、连线、图标而不是只靠颜色表达「将发生什么」；本轮用手绘目标线、目标格和危害格，颜色之外同时提供文字与形状。
  - [Slay the Spire 的敌方意图/状态/资源同屏研究](https://openresearch-repository.anu.edu.au/bitstreams/2dbb331f-bab7-4936-92e3-25312ba82d31/download#10)：战斗读数要分层但同屏；地图上方放最近检定条，下方放先攻序，不把数值混入对白。
  - [SKYCity AI Tiny World](https://github.com/TianyaSKY/SKYCity) 等像素 AI 小镇：俯视像素场景 + 人物气泡 + 侧栏观察面板；沿用已上线的粗描边气泡，不重做文字系统。
- **实现（只读前端投影，不改 Engine / data / 事件 / 存档）**：
  1. 新增 `apps/desktop/src/components/TacticalBoard.tsx`：320×128 像素画布，22×9 格俯视战场。六个场景各有地板纹理、外墙、照明墙角、家具/货架/病床/配电箱等程序化道具；按 `data/worlds` 的 hazards 标出 `湿滑地面 / 落物风险 / 低温结霜` 危害格。
  2. 顶部「世界地图」列出 3 个房间的链路、已探索/未探索状态、当前房间与在场角色色点；地图与角色位置只从 `UiView.scene_id / characters / events` 推算。
  3. 复用 `PixelStage` 的 22×30 像素小人与血条并放到格盘上；最近一次公开 `CheckResolved` 以目标线连到当前场景 POI，检定条显示骰面、修正、总值/目标、成功失败；目标不可见时只显示当前场景的 POI，不造隐藏信息。
  4. 最近一条公开 `CommunicationSent` 或 `ActionSubmitted` 用原气泡（发言/行动配色）贴到对应角色头顶；原 `PixelStage` 保留为「剧情回放」tab，可切回逐幕后播。
  5. 先攻序按已公开规则 `2 × 体魄 + 观察` 推算并标注「规则推算」；不改变 Engine 的冲突排序或回合流程。阶段名统一为中文（`format.ts::phaseLabel`）。
  6. 版本号升至 `0.5.0`（package / tauri.conf / desktop Cargo+Llock / build 脚本 / UpdatePanel fallback）；`App` 顶栏改为 `V0.5 · 战术地图`。
- **明确未做**：没有新增敌人、攻击动作、伤害数值或新的战斗规则；W01/W02 的 `data/*` 原样保留，当前「战斗」仍是既有检定 + 可选的 DamageApplied/CharacterDied 事件。先攻序是表现层推算，不是 Engine 新裁定；没有把演示性地图当作实际存档状态。
- **验证**：`tsc --noEmit` 通过；`vite build` 48 modules；`cargo test --workspace --offline` 97 passed / 0 failed。把三名角色 + 9 条 UiView mock 事件注入构建后的前端，在 Edge headless (Playwright) 截图核对：默认战场地图显示三房链路、当前 B 房间、三名像素小人、目标线/检定条、先攻序、库房门 POI 与湿滑地面危害格；切回「剧情回放」正常。

## D-020 元气骑士式地牢战斗 HUD（V0.6.0，2026-12-28）

> **已被 D-021 部分撤销**：左上角色头像/心形血量/意志条 HUD、换人/回放圆钮、地图上的血条已撤掉。D-020 只保留过程记录；现行主神视角直播见 D-021。

- **状态**：已实施；`tsc` / `vite build` / 97 个 Rust 测试通过；Playwright 离线渲染验证。Windows 安装包未重打。
- **触发**：用户反馈「战斗界面可以参考元气骑士的，我个人是感觉会挺合适的，继续去改进吧」。
- **参考**：[Soul Knight Wiki HUD](https://soul-knight.fandom.com/wiki/HUD)、[元气骑士游戏界面说明](http://ol.pianwan.com/article/news2945413.shtml)、[新手策划-元气骑士游戏分析](https://www.gameres.com/828193.html)。要点不是把本游戏改成实时弹幕射击，而是借用地牢房间的可读层级：**左上状态（红心血量+蓝条）、右上资源与地牢小地图、中央清空的俯视房间、右下大按钮**。
- **实现**：
  1. 左上 `sk-vitals`：被选中角色的 22×30 像素头像（`getSprite` 同一套 sprite）、`♥` 血格（每个 `max_hp` 一格，当前 hp 亮红、失去的变暗）、蓝条显示公开属性「意志」（按 5 格上限显示，不新增资源）。点击地图上的角色名牌或右下「换人」都会更新 `selectedCharacter`，名册高亮与左栏详情同步。
  2. 右上显示当前可用神力与「第 N/M 回合 · 中文阶段 · 当前场景」；原来 `px-hud / px-live` 占位被替换。房间走廊左右两端绘制带暖光的方向门，按当前房间在 `WORLD_ROOMS` 链中的位置从 `UiView.scene_id` 推导；不读取未公开状态。
  3. 右下新增 `sk-actions`：大圆「回放」（切回原 PixelStage 逐幕回放）与小圆「换人」（循环存活角色）；沿用原「战场地图 / 剧情回放」tab。没有假造攻击键或技能系统。
  4. 角色默认站位从 6/10/14/18 列移到 4/8/12/16 列，为右下 HUD 留出通道；选中的角色脚下格子加金色描边，名牌有选中态和 `aria-pressed`。POI 文字移到目标格下方，避免与右上资源条叠字。
  5. HUD 色板使用地牢蓝灰 + 金色描边，保持原气泡、骰子、先攻序与检定条。没有修改 Engine / `data/*` / 事件 / 存档。
- **验证**：`tsc --noEmit` 通过；`vite build` 48 modules；`cargo test --workspace --offline` 97 passed / 0 failed。Edge headless 注入 3 角色 + 9 事件 mock UiView：截图确认心跳 7/10、意志 3、神力的 HUD，三个角色名牌，左右门与目标线；点击「换人」后 HUD 从沈九→大孟、名册高亮与左栏详情同步。截图 `docs/assets/v0.6-soul-knight-hud.png`。
- **仍缺**：没有真实敌人、命中/伤害数值或行动操作；Soul Knight 的按键是表现与视图切换，不改变「AI 决定意图、程序决定事实」的规则边界。

## D-021 回到主神视角的世界直播（V0.6.1，2026-12-28）

> **D-022 更新**：D-021 的单行 `.god-caption` 已升级成 5 行 `.god-story` 叙事，地图扩大到 320×176、22×12 格；观察者视角修正继续有效。

- **触发**：用户澄清：「我的意思是参考下，看着改。不是说就要那样，因为我是主神，队员的血量显示在左边那一栏就好了。以前 taptap 有个主神模拟器2，你可以看看，最理想的直播其实是那个」。
- **对照参考**：[主神模拟器2 TapTap 页面](https://www.taptap.cn/app/235785/all-info) 的定位是「作为主神/队长，主动运营，或者被动观察轮回者们求生」；[九游截图页](https://www.9game.cn/xiazai/3041100/) 的实机画面是**俯视场景点位 + 下方叙事字幕 + 侧边管理**。本项目的直播区应服务主神观察，不是操控一个「当前角色」。
- **按反馈撤销 D-020 的角色 HUD**：
  1. 删除 `sk-vitals`（像素头像、红心血格、意志蓝条）、`sk-wallet`/`sk-roomtag`、`sk-actions`（回放/换人圆钮）；撤掉 `selectedId/onSelect/onReplay` 透传和点击名牌选中，站位恢复为 6/10/14/18 列。
  2. `TacticalBoard` 与 `PixelStage` 的小人头顶血条都移除；**队员血量只在左栏名册**显示。地图不重复生命值、不显示未定义的能量资源。
  3. 保留地图本身、左右门、POI、目标引导线、骰子条、先攻序、对话气泡与「剧情回放」tab；tab 名称改为「世界直播」。
  4. 顶部改为观察者状态：左上 `主神视角 · 当前场景`，右上 `世界直播 LIVE · 第 n/m 回合 · 中文阶段`。地图下方新增 `.god-caption` 现场字幕：最近一条公开 `CommunicationSent` / `ActionSubmitted`（前面带角色名），没有事件时退回 `visible_information`；不新增状态、不写库。
- **验证**：`tsc --noEmit` 通过；`vite build` 48 modules；`cargo test --workspace --offline` 97 passed / 0 failed；Playwright/Edge 用 3 角色 + 9 条 mock UiView 渲染后，地图内无 `.sk-vitals`、无血条，aria/文本含「主神视角」「世界直播 LIVE」「现场」字幕，截图见 `docs/assets/v0.6.1-god-live.png`。
- **边界**：仍不改 Engine / `data/*` / 事件 / 存档；没有真实敌人/攻击/伤害机制，没有增加角色能量资源或「当前角色」玩法。Windows 安装包仍未在本次重打。

## D-022 主神模拟器2式沉浸直播（V0.7.0，2026-12-28）

- **触发**：用户看图后问「你的这个和那个是不是差的太大了」。对照[主神模拟器2 TapTap](https://www.taptap.cn/app/235785/all-info)与[九游实机截图](https://www.9game.cn/xiazai/3041100/)：差距不只是标签，而是**画面占比与叙事密度**——对方让俯视地图占主要面积，用几行自然语言故事作为直播主体；我们此前仍是三栏仪表盘里塞一张小地图 + 一长列原始事件卡。
- **本轮改动**：
  1. **地图放大成剧场**：`TacticalBoard.tsx` 画布 `320×128 → 320×176`，网格 `22×9 → 22×12`，`OY=4`；场景门移到新高度的中段，角色站位移到第 9 行（仍读 `UiView.scene_id/characters`）。CSS `.tac-viewport` 同步改 `aspect-ratio: 320 / 176`。地图视觉面积从居中约 290px 高增至约 400px。
  2. **新增叙事直播 `narrative.ts`**：`narrateEvent(view,e)` 把公开事件转成观众能读的句子（发言引号、行动意图、`4+5+6 +3=18` 检定、伤害/死亡、物品、移动/场景推进、干预、世界结束等）；`buildStory(view, 5)` 取最近 5 条，私聊仍是占位。`LiveStream` 用 `<section className="god-story" aria-live="polite">` 展示，最新一条高亮、旧条次色。
  3. **原始事件默认收起**：原来的长串「程序判定…展开详情」卡片收进 `<details className="raw-stream">`，默认闭合；点开后仍可逐条展开 JSON。保留 `DANGER_TYPES`、`describe` 与原始数据访问，不删信息。
  4. **保留**：D-021 的主神视角标识、世界直播 LIVE、地图/气泡/POI/目标线/骰子条/先攻序/剧情回放 tab；仍无角色 HUD、地图无血条，血量只读左栏名册。
- **验证**：`tsc --noEmit` 通过；`vite build` 48 modules；`cargo test --workspace --offline` 97 passed / 0 failed。Playwright/Edge 注入 3 角色 + 7 条公开事件 mock UiView：`.god-story` 文本为 5 条自然段（最新为「一声异响…」），`.raw-stream` 无 `open`（默认收起），截图 `docs/assets/v0.7-live-feed.png`。
- **边界**：只改前端表现层。Engine / `data/*` / 事件 / 存档零改动；没有真实敌人、攻击或伤害机制；Windows 安装包未重打。

## D-023 专注直播模式（V0.8.0，2026-12-28）

- **触发**：自评后提出「先做专注直播模式：中间只留大幅世界地图 + 一段场景叙述，把左栏压成窄条、干预台收成按钮，其他统计信息默认折叠」，用户回复「那就去做吧」。
- **实现**：
  1. `App.tsx` 新增 `focusMode`（默认 true）。`columns.focus-mode`；顶栏在专注时只显示「主神干预」按钮，点它 `focusMode=false` 展开原三栏；常规三栏的顶栏显示「专注直播」按钮切回。
  2. `RosterPanel` 新增 `compact`：专注模式左下只保留 116px 窄条，三个卡位显示圆形首字、姓名、生命数值与小血条；点击仍通过原 `onSelect` 做选中，不新增数据。正常模式原名册仍保留。
  3. `LiveStream` 新增 `focus` 属性（class `focus-live`）。专注模式下通过 CSS 隐藏 pane-head、tab 栏、检定条、先攻条、scene-card 与 raw-stream；强制显示 TacticalBoard（不因上次的剧情回放 tab 落空）。内容宽度 clamp、`tac-board` 与 `god-story` max-width 1080px 居中。正常模式恢复原三栏与全部折叠项（场景卡、原始事件、剧情回放）。
  4. 专注模式保留：地图上方的三房世界条、地图本身（含 POI/门/气泡/目标线）、下方 5 条 `.god-story` 叙事字幕；不渲染 `.pane-right`，干预入口就是顶栏「主神干预」。
- **验证**：`tsc --noEmit`、`vite build` 48 modules、`cargo test --workspace --offline` 97 passed。Playwright/Edge mock：初载 `.columns.focus-mode/.focus-live/.focus-roster` 各 1，`.pane-right=0`，`.tac-strip` 不可见、`.raw-stream` 不可见，`.tac-board` 1080×643.78；点「主神干预」→ `.pane-right=1` / `.focus-live=0` / 出现「专注直播」；点回去 → 恢复 focus、右侧面板消失。截图 `docs/assets/v0.8-focus-live.png`。
- **边界**：仍只改前端表现层；Engine / `data/*` / 事件 / 存档零改动；未重打 Windows 安装包。

## D-024 文字版直播（V0.9.0，2026-12-28）

- **触发**：用户看专注直播后问「你的小人是不是太大了，地图是不是太小了，真做不好我们就做个文字版的吧，战斗画面什么的之后再说」。
- **判断**：是。22×30 小人在 14px 格上约占 1.5×2.1 格；地图虽放到 1080px 宽，实际只有三名角色和少量硬编码道具，密度撑不起来。继续调像素不如按用户提议先回到文字直播。
- **实施**：
  1. `LiveStream.tsx` 的 `focus` 分支直接只渲染新组件 `TextLive.tsx`；专注下不挂载 `TacticalBoard` / `PixelStage` / 原始事件 / 场景卡，也不跑画布 RAF。顶栏「主神干预」仍展开原三栏（旧像素地图与剧情回放在完整控制台里保留，战斗画面之后再说）；「专注直播」再回到文字版。
  2. `TextLive.tsx`：世界名·当前场景 + 「世界直播 · 主神视角」kicker + 回合/阶段；一行 `visible_information` 现场信息；「直播字幕」取 `buildStory(view, 14)` 的最近 14 条，最新高亮加粗 16px，旧条暗色 13px；列表最底部自动滚动；内容 max-width 920px，阅读优先。无事件时显示「世界刚刚开始，等待轮回者们行动。」
  3. 保留 116px 窄名册（队员血量只在左栏）与顶栏按钮。TextLive 只读 `UiView`，不写状态。
- **验证**：`tsc --noEmit` 通过；`vite build` 50 modules；`cargo test --workspace --offline` 97 passed / 0 failed。Playwright/Edge mock：启动后 `.focus-mode=1 .text-live=1 .tac-board=0 .pane-right=0`，`.text-live-feed li=7`、最新行「一声异响…」；点「主神干预」→ `.text-live=0 .tac-board=1 .pane-right=1`；点「专注直播」→ `.text-live=1 .tac-board=0`。截图 `docs/assets/v0.9-text-live.png`。
- **边界**：未改 Engine / `data/*` / 事件 / 存档；旧地图/回放代码保留在完整控制台，不再默认露出；没有真实战斗规则；Windows 安装包未重打。

## D-025 轮回者经济：主神选出战名单、个人点数与自动商店（V0.10.0，2026-12-28）

- **触发**：用户纠正了先前的单线流程，明确要实现的是「开局从多个人里挑本次上场的人（主神执行）→ 任务后获得个人点数（AI 的钱，和主神神力分开）→ 装备/消耗品商店买到能生效 → AI 按性格/目标或主神定的预算与策略自动消费 → 下一任务」。
- **名单（主神执行）**：
  1. `EngineState.lineup` + `progress.lineup` 持久化；`state.characters` 仍是完整轮回者池。`alive_character_ids()`、`all_dead`、`all_alive`/零死亡结算、死亡记忆体、`project_ui` 的当前场景与地图对象都改为只认出战名单；旧存档无 lineup 字段时默认全员。
  2. 新开局：App 调新 Tauri 命令 `roster_preview` 读出 `data.characters`，开局面板可勾选本局出战者（至少 1 人），通过 `StartOptions.participant_ids` → `RunOptions.initial_lineup` 传入 Engine。`engine_shop_lineup` 验证 initial lineup 过滤首局。
  3. 周目间：`ProgressionCommand::SelectWorld { world_id, participant_ids }`。GrowthPanel 的「本局出战名单」由主神勾选（角色详情显示个人点数）；`apply_progression_command_to_save` 在 `reset_for_next_cycle` 后写入选定 lineup。成功后 App 自动以 resume 启动下一周目，不再要求手动重开存档。
- **个人点数（AI 的私账）**：`CharacterCard.personal_points`（新增字段，schema + `project_ui` 投影，默认 0）；世界结束按 `data/shop.json::personal_points_by_grade` 发给**出战者**：S 100 / A 80 / B 60 / C 40 / none 0；事件 `PersonalPointsAwarded`。与 `Treasury` 神力完全分开，任何 AI 文本或商店不会读写神力。
- **商店与生效**：新增 `data/shop.json`（`SHOP_SCOPE` 勘测镜、`SHOP_CROWBAR` 战术撬棍、`SHOP_GLOVES` 绝缘手套、`SHOP_CHARM` 幸运护符、`SHOP_STIM` 强心针；价格 30/30/30/55/25）。装备带 `modifier` + `applicable_actions`，直接并入现有 `3D6` 装备修正（单检定 cap 仍 +2）；强心针为 `consumable/max_hp_bonus:2`，购买即永久加最大生命。跨周目 `reset_for_next_cycle` 保留 `SHOP_*` 装备与提升后的 max_hp。
- **AI 自动消费**：新增 `ProgressionCommand::AutoShop { strategy, budget_percent }`，只在 `world_ended.is_some()` 时受理。策略 `profile`（按性格/动机/当前目标关键词 + 相关属性）、`balanced`、`survival`、`equipment`；主神在 GrowthPanel 选择策略与每人预算（100/50/25/0%）。这个是**引擎内确定性规则**，不是新增一次模型调用；每次购买写 `ShopPurchase`、整批写 `AutoShopCompleted`，扣 `personal_points`。
- **验证**：`tsc --noEmit`；`vite build` 50 modules；`cargo test --workspace --offline` **101 passed / 0 failed**（新增 `engine_shop_lineup` 4 项：名单过滤/个人点数 S 级发放、预算自动消费与装备写入、装备修正确实进入 `check::equipment_modifier`、initial_lineup 生效）；Playwright mock：可取消第三名出战，`start_session.options.participant_ids=['R01','R02']`；世界结束后 GrowthPanel 显示五种商品、个人点数、策略/预算与名单，点「让轮回者自己买」提交 `auto_shop`。
- **边界/待做**：未改神力币、世界规则与 AI 文本裁定；自动购物目前是规则选品（非实时 LLM 对话），没有一次性手动买某件商品的按钮；Windows 安装包未重打。

## D-026 天赋、血统、属性训练与确定性伤害（V0.11.0，2026-12-28）

- **触发**：用户要求先上网查同类游戏，再「增加天赋血统等等，完善商店和个人属性，弄一个合适的伤害计算」；并强调「时间用投骰子没有问题，但是战斗之后就不要投骰子……终究不是跑团」。
- **调研结论（参考设计，不抄数值）**：
  - [主神模拟器2 的养成讨论](https://www.taptap.cn/moment/759947297034340573?group_id=332299)把血统、装备、技能按 E–A 分级，把轮回者养成拆成血统、装备、技能、基因锁等多条线；[主2属性讨论](https://www.7723.cn/strategy/496148.html)强调「血量/回复/护盾/伤害减免」比单纯堆攻击更影响生存。
  - [Into the Breach 的设计评论](https://giantbomb.com/user-reviews/uid/8831/into-the-breach-a-gem-of-constrained-design)指出战斗攻击固定伤害、敌我意图可见能降低不稳定；[Slay the Spire 的意图可视化](https://www.rockpapershotgun.com/why-revealing-all-is-the-secret-of-slay-the-spires-success)同样是「先看到会挨多少，再决策」。因此保留 3D6 命中检定与既有先攻 `2×体魄+观察`，**伤害改成可预读的确定性减法**，不加入暴击、闪避或伤害骰。
- **血统 / 天赋 / 训练（个人点数消费）**：
  - `data/shop.json` v2 共 23 件：6 装备（含防弹背心护甲+2、加厚护腕伤害+2，撬棍伤害+1）、1 消耗品、6 血统（E/A 级：余烬之血、夜行血裔、铁骨血裔、龙脉血裔、虚数血裔、涅槃血裔）、6 个人天赋（铁骨、猎手瞳、暴起、回光、临机、战地缝合）、4 属性训练（体魄/观察/交际/意志各 +1，最高 5）。
  - `CharacterCard.personal_talents`（新字段，最多 2 格）；`bloodline` 继续存 ID（`BL_*`），旧「主神赐福」不匹配目录时无效果。`ShopCatalog.attribute_cap=5`、`personal_talent_slots=2`；`Equipment.damage_bonus/armor_bonus` 新字段（schema 同步）。
  - 新增 `ProgressionCommand::BuyShopItem { character_id, item_id }`：主神可指定角色买，仍从该角色个人点数扣。`AutoShop` 改为可消费全部存活轮回者并识别新类型（不会自动覆盖已有血统；血统/天赋/训练/装备都在下一周目保留）。`ShopPurchase` 现在记 `kind/grade/effect` 详情。
- **战斗伤害（确定性，不掷伤害骰）**：
  - 新 `data/combat.json`（真实数据）：`attack = 2 + 体魄 + 强袭等级 + 装备/血统/天赋伤害加成`；`defense = 1 + floor(体魄/2) + 装备护甲 + 血统/天赋护甲`；命中后 `damage = max(1, attack − 目标防御)`。命中仍只走既有 `3D6 + 属性 + 技能 + 装备 + 其他合法修正`（血统/天赋检定加成进入 other_modifiers，受旧 cap 约束）。
  - `strike:ENEMY` 效果：命中的成功事件里先给敌人固定伤害；敌人还活着时按其 `attack` 反向套同一公式（`max(1, enemy.attack − 角色防御)`）；击杀当次不反击。全程无第二次掷骰、无暴击/闪避。`EnemyDamaged` / `EnemyDefeated` 事件与旧 `DamageApplied` 反击事件中带 attack/defense/damage/rolls=[]，可在字幕里看到算式。
  - 两个可选敌人：W01 S03 锈蚀巡检机（10HP/攻3/防1）、W02 S12 隔离区游荡者（12HP/攻4/防2）；各场景新增 `strike` 近战动作，成功效果指向各自敌人。敌人不挡原通关路线，不新增世界/目标；进入场景不强制开战。`enemy_hp` 入快照 `progress`、新周目清空，击杀计数 `counters.enemies_defeated`。
  - 实例（测试断言）：W02 的 R02 = 体魄4 + 强袭2 + 短棍伤害+1 + 基础2 = 攻击9；游荡者防2 → 命中伤害 `max(1, 9−2)=7`（12→5）；R02 防御 `1+floor(4/2)=3`，敌人攻4 → 反击 `max(1,4−3)=1`（12→11）；第二次命中 5→0 并击杀，不再反击。R01 单人该场景只有攻击4，会被反杀。
- **UI**：GrowthPanel 商品卡显示种类/等级/效果（血统/天赋/训练标签）；新增「主神指定采购」对象+商品选择；RosterPanel 展示血统、个人天赋与攻击/防御/先攻/检定加成派生值；TextLive 显示当前场景威胁 HP/攻防；narrative 对 EnemyDamaged/EnemyDefeated 和反击输出算式。
- **验证**：`cargo test --workspace --offline` **105 passed / 0 failed**（`engine_combat_v011` 4 项：确定性伤害/反击、血统天赋训练护甲、trait check bonus、真实 W01 回合内 strike 通过 3D6 命中并触发反击/通关）；`tsc --noEmit`、`vite build` 50 modules；Playwright mock 验证 TextLive 威胁条与战斗字幕、GrowthPanel 的 23 商品 / 血统分类 / 主神指定采购（提交 `buy_shop_item`）。截图 `docs/assets/v0.11-shop-traits.png`、`docs/assets/v0.11-combat.png`。
- **新存档全流程实测（2026-12-28，`tools/playthrough/src/bin/flow_v011.rs`）**：新临时存档 `mgs_flow_v011_fresh`，seed 5：
  1. 首局 W01 只选 R01/R02 出战 → 第 4 回合 clear、S 级、R01/R02 各 100 点，未出战的 R03 为 0。
  2. 局间主神指定采购：R01 观察训练 45（观察 4→5）、勘测镜 30、强心针 25（生命上限 10→12）；R02 余烬之血 60（血统，生命上限 12→14）、加厚护腕 40 → R02 攻击 9→12。两人点数都归 0；事件 ShopPurchase=5。
  3. 花神力升级空间到 2 级；把 W02 的出战名单设为 R01/R02/R03（中间换人、属性/血统保留）。resume 运行 W02 → 第 7 回合 clear、三人各得 100 点。
  4. AI 自动消费 profile/100%：5 件共花 260，余额 40；R01 得到个人天赋「猎手瞳」、R02 得到「铁骨」，R02 血统未被覆盖。
  5. 再次选 W01（R01/R03 出战）：R01 的观察 5、R02 的余烬之血保留；counters.worlds_cleared=2；last_error=None，脚本 `FLOW OK`。
- **说明**：上述全流程用现有 W01/W02 默认确定性脚本，所以没有主动选 strike；回合内 strike 的真实命中/反击由新增的 `engine_combat_v011` 第 4 项单独覆盖（改 W01 第 4 回合 R02 wait 为 strike，遍历 seed 找到命中，校验伤害 8、反击 1、角色 HP 11、世界仍通关）。
- **边界 / 注意**：先攻仍是原规则（不另掷骰）；没有暴击/闪避/状态异常；敌人只在两处场景可打，没有额外奖励或新成就。`data/worlds/W01,W02`、`characters/R02` 哈希变了（world_data_version 1.5.0 / R02 card_version 1.1.0），**v0.10 旧存档会因数据版本锁不匹配而不能续**，需新开一局。Windows 安装包未重打。

## D-027 取消回合上限：文字版一直演到剧本结算（V0.12.0，2026-12-28）

- **触发**：用户指出「为什么一定要限制成 12 回合的世界，现在是文字版本了，剧情上也不用卡死在 12 回合内了，没有到剧本结算一直持续，这样不行吗」，并希望剧本可以接原装/改编跑团剧本，甚至让 AI 像 KP 一样在严格剧本内推进剧情。
- **结论**：12 回合是早期原型为了截短自动回归硬塞的安全阀，不是文字直播的必要条件。改为**事件/目标驱动**：世界只在 `world_cleared`、`world_failed`、`all_dead`、`player_aborted` 时结算；不再有 `round_limit_reached` 自动终局。旧存档里已经锁存的旧 `round_limit_reached` 记录仍可读。
- **代码**：`state.decide_world_end` 不再按 `round >= world.max_rounds` 追加入口；`turn.run_call_stage` 取消 `角色数 × max_rounds × calls_per_role_per_round` 的整局请求次数上限（保留每阶段时限、单次超时、结构重试、token 顶、总干预次数等）；`max_rounds` 字段仍在旧 `data/worlds/W01,W02.json` 与 `WorldData` 中只为旧存档/旧测试兼容，**不再参与结束判定和调用预算**。数据文件未改，因此 v0.11 刚生成的实机存档仍可读。
- **UI**：六处回合显示去掉 `/12` 分母，只显示「第 N 回合」；步进不再有“剩余回合”压力。
- **场景数**：本来就没有引擎硬限制，`scenes` 数由剧本数据决定；此前「压成 3 场景」只是我的改编建议，不是规则。跑团剧本可以保留更多场景/地点。
- **测试**：新增 `engine_unlimited.rs` 2 项：把 W01 取对讲机推迟到第 13 回合仍能 `world_cleared`（旧逻辑会先 `round_limit_reached`）；`round=99` 没有目标达成时 `decide_world_end()==None`。旧 P3/P4/P5/P6/P7/shop 测试里依赖旧 12 回合窗口的用例改为**测试自带的 AbortAtBoundary 边界中止**，不改变产品规则；全套 **107 passed**。
- **AI-KP 方案（已在 D-028 实现）**：把“导演 AI”做成受约束的 `KeeperDecision`，不是自由写故事：
  1. 只把当前已触发的剧本节点、公开事实、允许揭示的下一段交给 KP；未解锁节点、隐藏真相、角色私密不进入 prompt。
  2. KP 只能返回结构化选择：`beat_id`（必须属于当前可用 beat）+ `narration`（公开叙述）；不能直接写数值、HP、物品、事实或判定结果。
  3. `beat` 的触发条件和可应用 effect/台词白名单由 `WorldData` 脚本声明，Engine 校验后才走现有 `apply_effect`/事件/存档；越权输出直接拒绝并回退到下一条无条件确定性 beat。
  4. KP 可在任意回合按剧本提前推进/收尾（如“第 2 回合哨兵提前回来”），不是固定回合表；它只是选择已列出的 beat，不改写剧本事实。
  5. 没有强制 12 回合终止；若长时间无状态进展，只做 KP 催场/提示（可选），不自动结算。

## D-028 受约束 AI-KP：剧本 Beat 由导演 AI 选择（V0.13.0，2026-12-28）

- **触发**：用户指出「剧情的推进也可以让 AI 来，就跟 KP 一样，只要是严格遵守剧本的就行」并要求「去实现修改吧」。
- **数据**：新增 `data/keeper.json`（`worlds` → `beats`），每个 beat 含 `beat_id/title/trigger/instruction/fallback_narration`。当前 `worlds` 为空骨架，**没有改 W01/W02 的行为**；以后接《无光的灯塔》等世界时填进来即可。触发条件支持 `round_gte:<n>`、`round_eq:<n>`、`objective:<id>`、`clue:`、`item:`、`fact:`、`enemy_defeated:`、`keeper_beat:`、`all_alive`。
- **引擎**：新增 `apps/engine/src/keeper.rs`。每回合广播前（且仅当世界有已满足触发条件、尚未播出的 beat）组 `KeeperContext`（只放候选 beat 的 id/title/instruction 和公开进度摘要），调用 `DecisionSource::decide_keeper(&ctx)`。KP 只能返回 `KeeperChoice{beat_id, narration}`；Engine 检查 beat_id 必须属于当前候选，然后只做三件事：把 `keeper_fired` 记入状态、写公开事件 `KeeperBeatPlayed`（含旁白/来源）、调用既有的 `refresh_objectives`/`lock_world_end`。**KP 没有直接修改 HP、物品、事实、位置或检定的 API**。
- **非法/超时**：选不存在的 beat、返回空决定或来源报错 → 写 `KeeperBeatRejected`（`main_god_only`）；若还有候选，取第一条候选的 `fallback_narration`，以 `source=script_fallback` 写 `KeeperBeatPlayed`，剧本不卡死。`None` 也是同一条 fallback 路径。
- **来源接入**：`DecisionSource` 新增默认 `decide_keeper -> Ok(None)`；`FixtureDecisionSource` 新增 `insert_keeper(round, KeeperChoice)` 供离线测试/剧本脚本选 beat；`AiDecisionSource::decide_keeper` 读取 `data/prompts/keeper_v1.md`，经同一 `AiGateway.call` 发 KP 提示（要求只输出 `{beat_id,narration}` JSON），解析失败进入上面的拒绝兜底；token 计数带入 state。没有改动角色 OutputSpec/合法动作集。
- **存档/事件/UI**：`EngineState.keeper_catalog`、`keeper_fired`；`progress.keeper_fired` 随双槽存档，新周目清空；`keeper.json` 加载在 run_world/局间命令两处与 shop/combat 一样。event schema + `ALLOWED_EVENT_TYPES` 加入 `KeeperBeatPlayed/KeeperBeatRejected`（39→41）；text live 的 narrative 直接显示 `KeeperBeatPlayed.narration`，LiveStream 标签补上。
- **验证**：新增 `engine_keeper` 2 项：①候选只出现已满足条件且未播出的 beat，选合法 beat 写 AI 旁白、解锁以 `keeper_beat:K1` 为条件的下一个 beat，无效 beat_id 被拒绝并用 fallback 旁白继续；②临时 data 副本里 W01 的第 1 回合真实回合流程有 KP 调用记录（`source=ai`），每条 beat 只播一次。全套 `cargo test --workspace --offline` 从 107 → **109 passed**；`tsc --noEmit`、`vite build` 50 modules。
- **边界**：本轮只是 KP 引擎/契约/提示词与验证；**还没有把具体跑团剧本的 beat 填进 `data/keeper.json`**（下一步做 W03《无光的灯塔》时再接）。`data/worlds` 与旧存档 hash 未改；当前实机 v0.11 存档可继续。AI-KP 真 live 调用依赖已配置的 AI provider，桌面的默认 fixture source 在没有 `insert_keeper` 时走 fallback，不会访问网络。

- **v0.13.1 修正（旁白对角色 AI 的可见性）**：此前 `KeeperBeatPlayed` 只进了人看的文字直播，`AiDecisionSource::build_request` 抽公众上下文时只处理 `CommunicationSent`，角色 AI 实际看不到 KP 旁白。现在把 `visibility=public` 的 `KeeperBeatPlayed.narration` 也转成 `speaker=KP` 的 `PublicMessage`，与公开通讯一起按 `recent_public_rounds` / `public_message_max_chars` 裁剪后进入每个角色的 prompt。`KeeperBeatRejected` 是 `main_god_only`，不在 `public_entries()` 中，不会漏给角色 AI。新增单测覆盖公开旁白转消息、拒绝事件不入内。

## D-029 剧本文件夹：data/worlds/ 启动时全量扫描（V0.14.0，2026-12-28）

- **触发**：用户要求「专门搞一个文件夹存剧本，这个文件夹里的东西在开启这个程序之后都会读取过来，这个文件夹里的剧本到时候都可以选」。
- **文件夹**：沿用并明确 `data/worlds/` 为剧本文件夹，新增 `data/worlds/README.md` 说明：一份 `*.json` = 一个剧本，`world_id` 在目录内唯一；非 JSON（README 等）忽略；按文件名稳定排序。以后把剧本文件放进去，重启程序/启动新会话即可进入候选。
- **加载**：`packages/core/src/schema.rs` 新增 `world_files/world_source_path/world_source_rel`，`load_data_dir` 不再写死 `["worlds/W01.json","worlds/W02.json"]`，改为扫描目录里所有 `.json` 并逐份校验。空目录/坏 JSON/重复 world_id 报错，不会静默忽略坏剧本。`data_version_lock`/数据版本锁改按 `world_id` 找到的实际文件相对路径哈希；现有 W01/W02 路径和哈希不变，旧存档仍可读。
- **UI 全量候选**：Tauri 新增 `scenario_preview`，`SessionState::scenario_preview` 每次从 `load_data_dir` 返回 world_id/name/description/world_tier；App 挂载时调用，起始世界 `<select>` 改为遍历返回值，不再硬编码 W01/W02。启动状态显示「从 data/worlds/ 自动读取到 N 个剧本」。
- **边界**：动态候选解决“能读取、能选择”。新剧本还要有对应世界动作/目标数据以及默认脚本/AI 调用路径；`default_script_for_world` 目前仍只对 W02 有专门 script，其他世界回退 W01 脚本，不能假设任何新 JSON 一放进去就自动通关。剧本 beat 也仍是 `keeper.json` 另配（下一步接 W03 时处理）。
- **验证**：新增 `engine_scenarios.rs`：复制 data 后写入 `ZZZ_new_story.json`（world_id W99）和非 JSON README，`load_data_dir` 读到 W01/W02/W99 三份，`data_version_lock("W99")` 记录 `worlds/ZZZ_new_story.json`；原 110 → **112 passed**。

## D-030 主动存档 + 读取手动存档（V0.14.0，2026-12-28）

- **触发**：用户要求「存档上除了自动存档以外，应该还有主动存档和读取存档」。
- **数据**：新增 `apps/engine/src/manual_save.rs`。手动存档位于 `<save_dir>/manual/`，与自动双槽（slot_A/B、manifest、事件日志）完全独立；`save()` 从自动存档当前有效快照复制并原子写入手动位（可连同 `clocks.intervention_clock_remaining` 冻结倒计时），`info()` 只读摘要，`restore()` 把手动快照/日志写回自动目录供正常 resume；**读取不会删/改手动位**。
- **UI**：顶栏「手动存档」「读取手动存档」；起始页「读取手动存档」按钮 + 手动存档摘要（世界/回合/存档号），自动槽复选框改名为「读取自动存档（双槽）」。App 启动/改存档目录/启动状态变化时刷新摘要；保存成功后提示并更新摘要。读取时传 `StartOptions.from_manual=true`，后端 `restore` 后按 resume 启动。
- **互斥**：当前 Engine 线程 `running` 时禁止读取手动存档，后端返回「请等本局结束后再读取」；UI 的顶栏读取按钮在运行中禁用（`world_end` 后可用）。主动存档可在运行中调用，从最后落盘检查点复制，不改变自动存档本身。
- **验证**：新增 `engine_manual_save.rs`：W01 跑到结算后手动存，info 正确；删除自动槽/日志后手动位仍在；restore 后 auto 快照与手动快照一致、日志行数一致。Tauri 命令 `manual_save_info/manual_save` 已注册；`cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml` 通过（并修正上版 Cargo.lock 被版本替换误改的 typed-path 0.13.1→0.13.0 回归）；tsc/vite 后续验证。

## D-031 多 AI 实机试跑与提示词修正（V0.14.1，2026-12-28）

- **触发**：用户要求「跑一下你刚刚弄出来的剧本」：两个角色 AI 分别用官方 DeepSeek 和 WorkBuddy 的 DeepSeek，再加一个 KP，实机跑通。
- **口径**：当时 `data/worlds/` 只有 W01/W02，并没有新写的 W03；本次实跑用 W01《封锁的旧站》。不是 fixture：R01=官方 `api.deepseek.com/v1` / `deepseek-chat`，R02=WorkBuddy `copilot.tencent.com/v2` / `deepseek-v4-pro`，KP=官方 deepseek-chat。WorkBuddy 只接受 SSE 流式，实跑时用一次性本机 SSE→非流式适配器（未入库、已停）；没有把任何 API key 写入仓库。
- **第一次实跑发现的问题**：`task_schema_text` 一边说「字段必填」一边给所有阶段通用的 `communication: null 或 {...}` 示例，导致 live AI 把通讯地址填成公开+target 或把 null 当合法；首轮出现 58 次结构化拒绝，12 回合才开库房门。遂把任务模板改成阶段专属 JSON 示例，并明确「公开 target_id 必须 null，私聊 target_id 必须他人 ID；通讯阶段 communication 必须非 null，行动阶段 communication 必须 null」。
- **第二次实跑发现的问题**：零拒绝、12→20 回合仍未通关，因为 AI 看不到公开目标和动作说明，只看到 action_id/名称和当前场景，反复 survey。`PromptSpec` 的 `ActionSpec` 增加 description；`AiDecisionSource::visible_info` 增加世界描述、当前场景描述、公开目标及已完成标记（hidden 目标不写）。同时在 action 阶段提示「不要重复已成功观察，优先能推进目标的动作」。
- **KP 输入约束修正**：`keeper::apply_choice` 的 `Ok(None)` 改为「该来源不启用 KP」直接返回，不写 Rejected/不消耗 beat；只有明确非法选择或来源错误才 fallback。这样普通 fixture 的 W01 行为不受新增 beats 影响。`data/keeper.json` 为 W01 增加 3 个可选 beat：round_eq:1 的 W01_ARRIVAL、fact:S02:F03=unlocked 的 W01_DOOR_ECHO、round_gte:3 的 W01_RADIO_INTERFERENCE；均由 KP 自行选并写旁白。
- **第三次实跑（成功）**：`tools/playthrough/src/bin/live_multi.rs` 直连真实 AI gateway + Engine；R01/R02/KP 分别 3 个 gateway。结果：**第 9 回合 world_cleared，S 级，两名角色各 100 点**；36 次 AIRequestDispatched（R01 18 / R02 18，逻辑调用 36），18 条 ActionSubmitted，18 条 CommunicationSent，3 条 KeeperBeatPlayed（全 source=ai），0 超时/0 迟到，1 次动态前置条件正常拒绝。证据：`docs/evidence/live-multi-ai-2026-12-28/summary.json` + `events.jsonl`。
- **验证**：prompt/visible-info 修正后 `cargo test --workspace --offline` 重新跑（期待仍 **112 passed**）；`tools/playthrough` 的 `live_multi` 为独立 live 工具，不进断网测试。W01/W02 数据文件不改（数据锁不变）；`keeper.json` 不属于 data_version_lock。

## D-032 剧本库重制：按中文名、一次性剧本、全灭换队重置（V0.15.0，2026-12-28，部分完成）

- **触发**：用户要求删除 W01/W02，改按剧本名区分；AI 买完东西后由 AI 从剩余剧本选择；一个剧本只能跑一次，只有全灭后重新组队才重置（另一存档独立）；之后用鼠标重跑。
- **已改｜剧本库**：`data/worlds/` 删掉 W01/W02，正式剧本改为 `无光的灯塔.json`（4 场景：滩头/守望屋/灯室/潮下岩窟）与 `闹鬼屋.json`（4 场景：街道/门厅/书房/地窖），两者的 `world_id`/文件名/界面显示均为中文标题；`progression.json` 的可选剧本改为这两部；旧 W01/W02 与旧数据完整副本移到 `testdata/legacy_data` 仅作断网回归fixture（测试 `data_dir()` 已改指 fixture，不参与正式加载）。`keeper.json` 改为两部新剧本的 AI-KP beats；生产 `combat.json` 去掉旧 W01/W02 敌人。
- **已改｜一次性规则**：`EngineState.scenarios_played` + `team_wipe_pending` 写入 snapshot `progress`，随每个存档独立保存；新开局把当前剧本书名加入 `scenarios_played`，`SelectWorld` 拒绝本小队已跑过的剧本（并去掉旧的等级解锁白名单门槛，任何剩余剧本可选）；`apply_world_end_progression` 在 reason=`all_dead` 时只置 `team_wipe_pending`，下一次 `SelectWorld` 校验到出战名单中有活人（即新队）才清空旧历史并把新剧本书写出。部分死亡不重置。
- **已改｜可玩性**：`default_script_for_world` 会按中文名选 `default_lighthouse_script` / `default_haunting_script`（确定性默认脚本，各有12回合行动计划）；生产数据通过 schema 验证，两个新剧本各有默认脚本可 world_cleared。新增 `engine_named_scenarios` 3 项：只两本中文名、两本默认脚本通关、跨剧本“跑过即禁选/待换队后选择重置”的状态回归。旧 112 项用 legacy fixture 保持；**现 115 passed**。
- **还没做完**：① 用户要求的“AI 买完东西后由 AI 选下一剧本”还没有接进桌面 UI/Engine 命令流；当前 GrowthPanel 仍是人工选剧本按钮（仅改为显示名称，且可选项仍由旧 progression 投影而来）。② “用鼠标跑”这轮尚未做，主窗口仍是旧构建；③ `TacticalBoard` 的地图房间布局仍硬编码旧 W01/W02 场景，新剧本会走 fallback 单房间显示。下一步要补 AI 选本 + 桌面 live 接线，再用 CUA 鼠标走一遍。
## 待登记项

后续如修改价格数字、prompt 文案、system prompt 版本、fixture_epoch 或核心机制，须在此追加一行并写明改了什么。
