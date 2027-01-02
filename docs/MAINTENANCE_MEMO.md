# 主神空间 · 成品现状与维护备忘录

> 基线：**v0.17.2**，release tag `v0.17.2` / 源码 commit `cbace179d90c60fd27a436dfc575496ede8b5b6a`，2027-01-02 按成品源码、安装包和本机实际安装核对。
>
> 给后续维护者 / AI：**动手前先读第 0、4、6、7 节**。这个仓库是「成品源码快照 + 本机运行时」，不是从零开始的新项目。以前多次出现的功能缺失，都是少搬了一个二进制、漏改一处版本号、或删掉了看起来没用但其实在链路里的文件。

## 0. 先看：不能弄丢的红线

1. **当前基线是 v0.17.2，不要把旧 tag 当最新。** `v0.17.1` 的 commit 是 `6be014e5963653b13c37fb7eaefdc04cafac0c06`；`v0.17.2` 是 `cbace179d90c60fd27a436dfc575496ede8b5b6a`。不要移动已经发布的 tag；要改就升版本、打新 tag。
2. **`data/` 只保留当前这一部 `雾栖镇的春天`（world_id `GLM`）和它用到的数据。**旧赛季、旧剧本是故意清掉的，不要从旧版把 `cliff11.json` / `night09.json` 等整套恢复回来。源码里仍有很多旧分支，不要把旧分支当成本版本的功能，也不要因为“看起来没人用”就整块删除公共代码。
3. **正式桌面壳是 `apps/desktop-shell`。**`apps/desktop/src-tauri` 是上游原始桌面工程（其中 `session.rs` 还被 `tools/playthrough` 引用，不能随手删）；正式安装包不是从 `apps/desktop/src-tauri` 构建的。
4. **修改 Rust 引擎后必须重新编译 `web_session.exe` 并放进 `portable/`，再打包。**只重建前端不会更新引擎；v0.17.0 就曾出现安装包里的旧引擎仍硬性要求 R03 的事故。`portable/` 是构建时组装的运行目录，不在 git 里。
5. **改版本号必须整条上下文替换，不要无脑 `s/0.17.1/0.17.2/g`。**`apps/desktop-shell/src-tauri/Cargo.lock` 里有依赖包 `ring 0.17.14`；初版 v0.17.2 的批量替换把它误改成 `0.17.24`，导致离线构建找不到依赖。还要同步：`SERVER` 注入的 `mgs-edition` 与 `choose.mjs` / `open.mjs` 的精确检查值——不一致时 `choose.isReady()` 会直接判定“没有启动成功”。
6. **升级/验证前先备份用户数据。**用户数据在 `%APPDATA%\MainGodSpaceWebTrial`（存档、AI 配置、编队）和 `%LOCALAPPDATA%\MainGodSpace\portable\data`（角色/世界数据，可能被安装包内自带的 `data` 覆盖）。不要清空、不要提交、不要打包用户自己的 `ai_config.json`（里面有 API Key 和用户角色）。
7. **人数是动态的 1–32。**不要再写死 R01/R02/R03 或“三人队才能开始”。`roster_preview`、`start_session`、选择世界等入口都要按用户保存的出战名单工作。
8. **插图的链路是完整的 5 段，少哪一段都会“图片资源在但前端看不到”：**
   `data 的 image_key` → Rust `Scene` / `KeeperBeat` 字段解析 → 事件 payload（`KeeperBeatPlayed.image_key`、`WorldAdvanced.scene_image_key`）→ 前端 `Caption` / `FeedLine.image` → `Novel` 中的 `StoryPicture` + `storyArt.ts` 的 Vite 资源映射 + `server.mjs` 的 `.webp` MIME。
9. **更新清单和签名必须一起更新。**发布资产是 10 个：安装包、`.sig`、`latest.json`、`latest-direct.json`、`latest-m1..m6.json`。六个镜像各有自己的 URL 和清单，不能全部写成同一个直连 URL；签名必须是**这次安装包**的 `.sig`。
10. **更新是用户触发的，不是静默安装。**主菜单的「检查更新」或设置面板里“检查更新”；Tauri 用内置公钥验签，下载完需点「安装并重启」。不要把 `requireSignedVersion` / 签名校验删掉来“方便测试”。
11. **旧文档不全是当前版本。**`README.md` 是当前版本的主要说明；但 `docs/BGM.md`、`apps/web/玩法与启动.txt`、`scripts/season11/` 等仍有旧版端口/旧赛季内容，不能拿来当当前事实。**本文件优先于旧文档。**
12. **验收要用真实安装目录看 UI。**构建成功 ≠ 安装后生效：可能跑的是旧 `portable/dist`、旧 `web_session.exe`，或上一个没退干净的 5273 服务。改完一轮要确认窗口标题、meta 版本、端口和实际画面。

## 1. 项目身份与当前发布物

| 项 | 当前值 |
| --- | --- |
| 仓库 | https://github.com/jiao13141314-maker/zhushen-kongjian |
| 最新 Release | https://github.com/jiao13141314-maker/zhushen-kongjian/releases/tag/v0.17.2 |
| 源码 tag / 源码分支 | `v0.17.2` / `source-v0.17.2` |
| 发布 commit | `cbace179d90c60fd27a436dfc575496ede8b5b6a` |
| 产品名 / 标识 | MainGodSpace / `com.maingodspace.desktop` |
| 当前版本 | 0.17.2（前端、桌面壳、`web_session`、窗口标题全部一致） |
| 安装包 | `MainGodSpace_0.17.2_x64-setup.exe`（44,611,802 字节） |
| 本地安装位置 | `%LOCALAPPDATA%\MainGodSpace\`；主程序 `maingodspace-desktop.exe`，运行目录 `portable\` |
| 用户存档 / 配置 | `%APPDATA%\MainGodSpaceWebTrial\`；当前桌面存档目录是 `save061-sol\` |
| 当前内置世界 | 只有《雾栖镇的春天》（world_id `GLM`，world_data_version `2.1.0`） |
| 当前世界规模 | 13 个场景 / 13 章 / 15 个 KeeperBeat / 14 张剧情插图 |
| 本地端口 | 5271 选择页（gate），5273 实际游戏服务；只监听 `127.0.0.1` |
| 更新配置 | `apps/desktop-shell/src-tauri/tauri.conf.json`，七个 endpoint（六镜像 + 直连） |

> 本备忘录本身提交后，`main` 可能比 tag 多一个“仅文档”的提交；**发布代码基线仍是 tag 指向的 commit**。如果 `main` 与 `source-v0.17.2` 被同时更新为文档提交，tag 不应移动。

## 2. 用户可见功能清单（不能丢）

### 2.1 启动与主菜单

- 启动先进入主菜单（`MainMenu`；若旧的 5273 服务仍有运行中的会话，`webStatus.running` 可能让它恢复直播，应先清掉残留服务再验证“进主菜单”）。
- 当前实机可见入口：**开始新手关**、**开启新轮回**、**天赋图鉴**、**存档管理**、**玩法手册**、**游戏设置**、**检查更新**、音乐按钮、**⚙ AI 与编队设置**。
- 页面右下角注入「AI 与编队设置」链接（`server.mjs` 的 `setupLink`，指向 `/setup`）。
- 标题栏 / 浏览器标题：`主神空间 v0.17.2`；桌面窗口标题在 `src-tauri/src/main.rs` 的 `.title(...)`，浏览器标题在 `apps/desktop/src/App.tsx` 和 `server.mjs` 的 `<title>` 替换中。
- 「检查更新」在主界面工具栏可见，也在设置弹窗中。**不要退回“只能进设置里找更新”的旧布局**。
- 游戏设置面板包含：检查更新、玩法手册、音乐音量、存档管理、重头开始等入口；`重头开始` 会先确认再清自动进度。

### 2.2 AI 与编队设置（`apps/web/party_setup.mjs`）

- 独立的本地设置页 `/setup`，由 `party_setup.mjs` 提供；同时服务 `/api/setup/...` 和头像上传 `/api/setup/avatar/...`。
- **人数 1–32 人**。`setCount` 把人数夹在 `Math.max(1, Math.min(32, n))`，保存时也校验；人数变化会自动增删角色。
- 角色字段包含：名字、内置头像或上传头像、性格、六维属性（交际/体魄/意志/观察/急救/驾驶）、先天天赋、神赐天赋等；性格文本框有 400 字上限。可以先随机/捏人，再编辑。
- **每人独立 API + 旁白单独 API**：可给每个角色设独立 provider / base_url / model / key，也可留「本地策略」；旁白/环境 (KP) 另有独立配置。默认 `max_tokens 1800`、`timeout 60s`、`temperature 0.55`。
- Provider 列表（`PROVIDERS`）：DeepSeek、OpenAI、OpenRouter、Moonshot/Kimi、硅基流动、阿里云百炼、智谱 GLM、Ollama（本机）、自定义 OpenAI 兼容。默认 URL 仅作预填，用户可改自定义。
- 「测试连接」会请求 `/chat/completions` 发 `Connection test. Reply with OK.`（`max_tokens:8`、`temperature:0`）；成功后可保存该角色的凭据。`ai_config.json` 的 `_saved.players` / `_saved.kp` 保存历史配置，`has_key` 只回显“有没有 key”，不把 key 暴露给页面。
- 默认/最近配置存在 `%APPDATA%\MainGodSpaceWebTrial\ai_config.json`；用户当前出战名单存在同目录 `roster_meta.json`（含 `version`, `people`）。不要打印、提交或打包这些文件。
- 角色模板的数据流：`data/characters/*.json`（引擎读角色卡）→ `data/roster_templates.json`（**可写**的设置页模板快照；缺失时 `party_setup.readTemplates` 会从 characters 生成）→ `roster_meta.json`（用户当前队伍）。当前源里 `roster_templates.json` 有 5 条预设（R01–R05），`data/characters/` 有 R01–R03；不要只改一处就以为默认队会变。
- 现有队伍/用户自定义名称（如实机里的两人队）不得被新包默认值覆盖。**会话启动时只允许用户明确选择的 participant_ids 进入游戏。**

### 2.3 开局与流程

- 主菜单 →「开启新轮回」：选场景 + 编队 → 进入序章（`Prologue`）→ 点「开始行动」后才开始现场回合。序章与教学不消耗正式行动。
- 「开始新手关」是保留入口（`Practice` / 教程）；不要把主菜单顺序或入口删掉。
- 游戏入口支持 `scenario_preview`（当前只有《雾栖镇的春天》）、`roster_preview`（只读角色卡，不再解析剧本）和动态人数选择。
- 开始新局时会提示会替换当前自动进度，**手动存档保留**；`start_session` 支持从自动档恢复（`resume`）或从手动槽读取。
- 开局前可选择起始世界/队伍；所有身份和状态都来自 `UiView`，UI 不缓存规则推断值（`api.ts` 注释：“所有写操作只提交意图给 Engine”）。

### 2.4 文字直播 / 核心玩法

- 文字直播是单一「综合」时间线：剧情、对话、行动、判定合并；判定在时间线里以骰子卡出现（`live/CheckRoll.tsx`、`conversation.ts`）。
- 章节提示、章节分节与转场：从哪来 → 到哪去 + 章节名；`WorldAdvanced` 事件驱动。视觉小说按章分节（`Novel.tsx` 的 `chapters`）。
- 「连读」`StoryReader`：从序章连读到当前可见进度，复用同一个 `Novel` 组件（插图也会出现）。
- 回合控制：暂停/继续（`set_paused`）、跳过文字播放（`skip_playback`）、重播/回看、`ReviewDrawer` 回顾；`playbackBusy` 告知引擎播放状态。暂停后当前在途 AI 请求可能需要等结束。
- 信息/可见性：公开事件才进直播；`WorldFactChanged` 的 `scope:discovered` 线索卡、含剧透目标、敌人的血条/攻防需被动观察（观察检定）后才揭示；敌人有回合、残党可溃逃（见 README 和 `player_intervention.rs`/`turn.rs`）。
- 行动：`submit_command` 提交意图，引擎负责合法动作映射（自由意图 → action id）；行动重试/自动映射是该版不可回退的修复，避免输出格式被整条拒绝导致空转。
- KP 混合调度（`apps/engine/src/keeper.rs`）：单候选+本地正文直接播；多候选/可推迟才问 KP；`KeeperBeatPlayed` 的本地正文优先于模型改写；`kp_decide` 的 `none` 是合法“本回合不播”；手写正文为空才请模型补旁白。
- 主神干预（`player_intervention.rs` / `InterventionPanel`）：空投、改写事实（只允许 `mutable:true` 的白名单与开放窗口）、重掷（仅结算窗口，每次检定最多 1 次）、奖励（属性 +1 / 技能 +1 / 血统赐福，需二次确认）、中止世界（占用额度、不扣神力）、免死/死亡干预（`DeathOverrideModal`）。额度、价格、次数来自世界配置/状态，不要在前端写死。
- 结算：声明了 `objective_rules` 的世界需目标条件满足；尾声只在终幕收束后触发；有永久成长 / `GrowthPanel`、`InnateAscension`、`TalentCodex`、`Handbook` 等 UI 入口——它们保留在主菜单/局内，不应被删除。 
- 天赋图鉴、玩法手册、档案、关系/记忆记录等入口：`components/TalentCodex.tsx`、`Handbook.tsx`、`StoryLedger.tsx`、`RosterPanel.tsx` 等，继续可打开。
- 数据里 13 个场景按 `S01..S13`（第一章·抵达 → 终章·迎春之晨），15 个 KeeperBeat；world_data_version 是 `2.1.0`。改世界内容时不要无故改版本锁；旧存档会被版本锁拒绝。

### 2.5 存档与读档（高风险区域）

- 主菜单「存档管理」：自动档（自动进度）+ **手动槽 1/2/3**，支持手动保存、读取、删除；自动档删除只在**主界面**允许（进行中不允许误删）。
- 自动档是双槽轮换：`slot_A.json` / `slot_B.json`，`manifest.json` 指向当前有效槽；写入时写另一个槽，保留上一份为备份；同时有 `events.jsonl`、`review.jsonl`（以及 manifest 元数据）。**不要绕过 `with_save_files` 的原子写/序列号校验。**
- 手动存档目录：`<save>/manual/manual_1..manual_3`（`manual_save.rs`，`MANUAL_SLOTS=3`）；手动档复用同一套双槽快照、manifest、版本锁和日志格式。
- 读手动档会替换当前自动进度，手动档本身保留；读取自动档恢复暂停前进度；读/写前有确认和提示。删除自动档只清自动档，**不得影响手动槽和角色配置**（v0.17.2 修复点）。
- 存档位置随模式：当前桌面走 Sol，默认 `%APPDATA%\MainGodSpaceWebTrial\save061-sol`；`server.mjs` 里还有旧分支 `save061` 等，不要用旧分支名字当当前目录。
- 版本锁：`persistence.rs` 检查 schema、world_data_version、save_seq、phase 等。旧版本档或手工改坏可能被拒绝载入，UI 会报“读档失败”；不要绕过锁去硬读。备份请复制整个存档目录，不要只替换单个 slot。
- 任何改动存档格式/字段后要做：新建→自动保存→退出→重进→载入手动槽→删除单槽→确认另一槽仍在。当前 UI 还有“写入剩余倒计时”等逻辑（更新前会写回免死弹窗时钟），别省略。

### 2.6 更新

- `tauri-plugin-updater` + `tauri-plugin-process`；状态机在 `apps/desktop/src/updater.ts`（checking/available/downloading/ready/installing/restarted/up_to_date/error 等）；`UpdatePanel.tsx` 显示当前版本、新版本、说明、下载进度、安装按钮。
- 发现更新流程：用户点检查 → `checkForUpdate()`（启动后 2 秒也会后台检查一次，用户点击仍可）→ 下载 → 「安装并重启」。没有静默安装；不要改回自动安装。
- Tauri updater 配置：`plugins.updater.endpoints` 共 7 条，六条镜像 `latest-m1..m6.json` + 一条 `latest-direct.json`；`requireSignedVersion: true`；`windows.installMode: "passive"`。内置公钥在 `tauri.conf.json` 的 `pubkey`（私钥不在仓库）。
- 每个 `latest*.json`：顶层 `version`、`notes`、`pub_date`、`platforms.windows-x86_64.url`、`signature`（就是 `.sig` 去空白）。镜像 URL 形状：
  `https://<mirror>/https://github.com/jiao13141314-maker/zhushen-kongjian/releases/download/v0.17.2/MainGodSpace_0.17.2_x64-setup.exe`
- 当前 6 个镜像：`gh-proxy.gdpicp.top`、`github.cnxiaobai.com`、`ghproxy.stevenzxs.cn`、`gh.sixyin.com`、`ghproxy.mirror.skybyte.me`、`ghproxy.net`；直连是 `github.com`。
- 更新下载失败/镜像慢时 UI 有“去 GitHub 手动下载”的兜底链接；不要删除这个链接或签名说明。
- 发布时：上传新资产 → 确认 `releases/latest` 已指向新版本（`make_latest:true`）→ 确认 10 个资产齐全。旧版本 tag/asset 保留，不要复用版本号。
- 曾遇到 `gh release create` 偶发 500；可以重试，或直接用 GitHub REST `/releases` + `gh release upload --clobber`。最终以 API 看到 10 个资产为准。

### 2.7 背景音乐与朗读

- 三条 BGM（`apps/desktop/src/audio/tracks/`）：主菜单/大厅 `atrium.mp3`、探索 `passage.mp3`、危机 `alarm.mp3`。默认开 32%；首次交互后才启动 AudioContext；失焦/隐藏/暂停淡出，恢复淡入；独立于画面倍速。
- 默认使用 `GameMusic`（`src/main.tsx` portal 到菜单 `.realm-menu` / 顶栏 `.masthead > .head-tools` / 设置面板）；`LiveStream` 写 `data-bgm` 场景；危机回落到探索多保持 2.2s 防频繁换曲；设置存 `localStorage.mgs_music_v1`。
- 旁白朗读走 `/api/voice`（Windows `Media.SpeechSynthesis` 在 Rust 侧生成 WAV）；只朗读旁白/线索，不读角色和剧中人的对话；停止只停朗读，不影响音乐；配音期间音乐降到 37%。无语音设备时游戏仍能进行。不要删 `caption_voice` / `/api/voice`。
- 旧说明的细节以 `README` + 代码为准。注意 `docs/BGM.md` 提到旧版 390px 测试、单文件 HTML 方案等，未必是当前 Tauri 发行路径。

### 2.8 剧情插图（v0.17.2 新增）

- 资源目录：`apps/desktop/src/art/story/*.webp`（14 张，统一 1024×640，约 44–123 KB）；`credit.json` 记录生成来源（ComfyUI/SDXL、seed、source_png 标签）。**运行时不需要 ComfyUI；不要引入对 `C:\AI\ComfyUI` 的依赖。**
- 14 个 key：`s01_station`、`s01_raiders`、`s02_manor`、`s03_church_square`、`s04_morgue`、`s05_police`、`s06_alley`、`s07_apartment`、`s08_restaurant`、`s09_camp`、`s10_office`、`s11_dinner`、`s12_plaza`、`s13_dawn`。是 13 个场景主图 + **`s01_raiders` 袭击者特写**；不是“14 个场景”。`s01_station` 被 B01/B01R 共用，`s12_plaza` 被 B11/B12 共用；`s05_police`、`s13_dawn` **没有** beat 的 image_key，只从场景转场显示。
- 数据：`data/worlds/雾栖镇的春天.json` 的 `scenes[].image_key` 13 个；`data/keeper.json` 的 `worlds.GLM.beats[].image_key` 14 条（去重 12 个 beat key，其中 `KP_FILL` 无图）。`image_hint` 只是给作者/生图用，目前运行时不读。
- Rust：`packages/core/src/model.rs` 的 `Scene` 有 `#[serde(default, skip_serializing_if = "String::is_empty")] image_key / image_hint`；`apps/engine/src/keeper.rs` 的 `KeeperBeat` 有 `image_key`。`apply_choice` 的 `KeeperBeatPlayed` payload 及 `play_epilogue` 会带 `image_key`；`apps/engine/src/state.rs` 的 `WorldAdvanced` payload 会带 `scene_image_key`（来自目标场景）。**不要删任何一个必填路径，或只改 scene 不改 keeper。**
- 前端：`captions.ts` 的旁白 caption 带 `image`（来自 `payload.image_key`）；`conversation.ts` 的 `FeedLine.image` 和转场 `WorldAdvanced` 的 `scene_image_key` 进入 `row.image`；`Novel.tsx` 在每一段旁白/转场行前调用 `StoryPicture`，并把连续相同的 `lastIllustration` 去重。
- 资源映射：`storyArt.ts` 用 `import.meta.glob<string>("../../art/story/*.webp", {eager:true,query:"?url",import:"default"})`，按 **basename 去扩展名** 建 `key -> 带哈希 asset URL` Map；`StoryPicture.tsx` 未知 key 返回 `null`。`novel.css` 的 `.novel-illustration` 给 12px 圆角、8/5 比例。`server.mjs` 的 MIME allowlist 必须有 `.webp`。
- 渲染开关：`TextLive.tsx` 的 `novelWorlds()` 含 `雾栖镇的春天`、`GLM`，还读取 `localStorage.mgs-novel-worlds` 扩展名单；`asNovel` 才走 `Novel`（普通时间线不会渲染插图）。重命名 world_id / 改显示名时，记得同时修这个名单；`StoryReader` 复用 `Novel`，也会显示。
- 不想让旧版本世界受影响：移除 key/未知 key 都是安全 no-op；不要为了“确保显示”把所有图硬编码在页面。
- 已验证的验收信号（v0.17.2 实际测过）：`tsc --noEmit`、Vite 构建均通过；构建产物出现 14 个带哈希的 `s0*/s1* webp`；离线临时 session 启动后 `KeeperBeatPlayed B01` 的 `payload.image_key="s01_station"`，DOM 中 `.novel-illustration img` 的 `naturalWidth=1024`，截图显示在第一章标题下。

### 2.9 其它保留入口

- 天赋图鉴（`TalentCodex`）、玩法手册（`Handbook`）、存档管理、角色档案/RosterPanel、关系与记忆记录、世界目标（`SceneObjectives`）、永久成长（`GrowthPanel`）、`InnateTalent` / `InnateAscension`、`JourneyMap`、`StoryLedger`。
- 旧赛季的 `collection08`、`hunt09`、`CliffArrival`、`oath`、`Market` 等组件仍在源码中；当前 data 没加载旧世界。不要因为“这些文件存在”就重新引入旧世界数据，也不要无验证地删除共享依赖。

## 3. 运行时架构与入口链

```
%LOCALAPPDATA%\MainGodSpace\maingodspace-desktop.exe   (Tauri 2, apps/desktop-shell)
  └─ spawn: portable\runtime\node.exe portable\choose.mjs --no-open   [127.0.0.1:5271 gate]
       └─ gate / → /sol → spawn open.mjs --no-open --sol
            └─ server.mjs [127.0.0.1:5273]  (MGS_WEB_ROOT=portable, MGS_WEB_PORT=5273)
                 ├─ 静态: portable\dist\* (index.html + assets/*.js/css/webp/mp3)
                 ├─ /api/session (HTTP JSON) → stdin/stdout JSONL → portable\web_session.exe (Rust)
                 ├─ /setup → party_setup.mjs; /api/setup/avatar/*
                 └─ /api/voice → caption_voice (Windows speech)
```

- Tauri `spawn_portable_server` 只启动 `choose.mjs`；窗口载入 `http://127.0.0.1:5271/`。Tauri 的 `tauri.conf.json` 把仓库根 `portable/` 作为 resource 打进安装包（`../../../portable/` → `portable/`）。
- `choose.mjs` 只有 **`sol` 模式**（名称「Sol 版（接 AI）」）在当前成品里：条件判断用 HTML meta `mgs-edition` 和 `mgs-roles=codex-sol`，等待 5273 起来后 302 跳过去。**没有旧版本那种 5209/5210 本地网页入口**；`open.mjs` 的旧分支默认端口不是当前桌面路径。
- `server.mjs`：`appVersion="v0.17.2"`；读取 `dist/index.html` 后注入 meta：`mgs-edition`, `mgs-platform=local-web`, `mgs-roles`；追加右下角“AI 与编队设置”链接；启动时扫描 `dist/assets` 的允许 MIME 文件列表（`.webp` 已加入）；用 `--sol` 启动 `web_session.exe` 并设 `MGS_AI_CONFIG=...\ai_config.json`；非 sol 才会 `MGS_OFFLINE=1`。
- `web_session.exe`：`tools/playthrough/src/bin/web_session.rs`；stdin 一行 JSON `{id,method,args}`，stdout 一行 JSON 回包。方法清单见该文件与 `api.ts`：`start_session`, `poll_session`, `web_status`, `web_leave`, `submit_command`, `submit_death_choice`, `submit_progression_command`, `manual_save_slot`, `manual_slots`, `delete_manual_slot`, `delete_autosave`, `reload_autosave`, `reset_for_new_game`, `roster_preview`, `scenario_preview`, `set_paused`, `set_playback_busy`, `skip_playback`, `set_observation_delay`, `save_remaining_clock` 等。新增/改名时两端必须同步。
- `apps/desktop/src/api.ts`：UI 与引擎之间唯一的桥；`localWeb` 时一律 `POST /api/session`；`solWeb` 表示 `mgs-roles=codex-sol`。UI **不持有规则或推断值**，只提交意图，所有状态以 `UiView` 为准。
- `apps/desktop/src/components/live/`：`conversation.ts` 做 FeedLine 投影，`captions.ts` 做 Caption 投影，`Novel.tsx` 做分章/插图/文字，`StoryPicture.tsx`+`storyArt.ts` 做插图；`TextLive.tsx` 决定是否 `asNovel`。
- `apps/engine/src/`：`state.rs`（状态/场景移动/事件）、`keeper.rs`（KeeperBeat 候选与播放）、`turn.rs`（回合/请求）、`player_intervention.rs`（UiView 投影/干预）、`persistence.rs`+`manual_save.rs`（双槽/手动存档）、`progression.rs` / `intervention.rs` / `combat.rs` / `party.rs` 等；`packages/core` 是模型与 schema，`packages/ai` 是模型接入/本地策略。
- UI 代码里本地的 `App.tsx` 很大（主菜单、设置、存档、启动等状态都在这），但 `MainMenu.tsx`、`Lobby.tsx`、`TextLive.tsx` 是入口组件；改样式/入口时不要只改其中一处。

## 4. 数据、事件与配置契约

- `data/worlds/雾栖镇的春天.json`：`schema_version:1`、`world_data_version:"2.1.0"`、`world_id:"GLM"`、13 scenes、objectives、world_rules、ending_conditions、rewards；`data/keeper.json`：`worlds.GLM.beats` 15 个。
- `Scene` 字段（`packages/core/src/model.rs`）除玩法字段外还有 `chapter`、`image_key`、`image_hint`；`KeeperBeat`（`apps/engine/src/keeper.rs`）除触发/正文外有 `chapter`、`image_key`。新增字段要 `#[serde(default)]`，旧 JSON 才能继续载入。
- 事件是公共事实源：`UiView.events` 的可见事件进 `FeedLine`；`visibility`/`content_hidden` 隐私过滤不能绕过。
  - `KeeperBeatPlayed` payload：`beat_id,title,narration,source,chapter,image_key(可选),npc…`。
  - `WorldAdvanced` payload：`scene_from,scene_to,scene_from_name,scene_to_name,scene_chapter,scene_image_key(可选)`。
- 世界数据修改后如果要保留旧存档，需处理版本锁/迁移；当前没有自动迁移。当前 `world_data_version` 不要随手改。
- `UiView` 里包含 `world_id, round, phase, scene_id, scene_name, visible_information, characters, enemies, treasury, objectives, interventions..., events, save_seq` 等；TS 类型在 `apps/desktop/src/types.ts`。改 Rust `UiView` 或事件字段时同步类型。
- 存盘目录中：`save061-sol/manifest.json`, `slot_A.json`, `slot_B.json`, `events.jsonl`, `review.jsonl`, `manual/manual_1..3/`；`ai_config.json`, `roster_meta.json` 在上一级。
- `server.mjs` 环境变量：`MGS_WEB_ROOT`（portable）、`MGS_WEB_PORT`（5273）、`MGS_WEB_SAVE_DIR`、`MGS_DATA_DIR`、`MGS_AI_CONFIG`、`MGS_WEB_GATE_PORT`。离线测试可以设 `MGS_OFFLINE=1` 与独立 `MGS_WEB_SAVE_DIR`；**不要动真实用户 save 目录**。
- `notes` 说 `start_session` 的 `save_dir` 由 server 覆盖为当前 `MGS_WEB_SAVE_DIR`；直接对 `web_session.exe` 做自测要自己设 `MGS_WEB_SAVE_DIR`、`MGS_DATA_DIR`，不要指向用户的 save/数据目录（可复制 temp data）。
- “旧数据字段/旧世界” 不应使当前 UI 崩；新增可选字段必须默认空值（本轮 `image_key` 就是这么做的）。

## 5. 构建与发布（按顺序做）

### 5.1 版本号同步清单

每次新版本（本次示例 `0.17.1 → 0.17.2`）至少查这些：
- `README.md`（版本/说明）
- `apps/desktop-shell/src-tauri/tauri.conf.json`（`version`，且 updater endpoints 保持）
- `apps/desktop-shell/src-tauri/Cargo.toml` + `Cargo.lock` 中 `maingodspace-desktop` 的 package 版本
- `apps/desktop-shell/src-tauri/src/main.rs`（窗口 `.title("主神空间 vX.Y.Z")` 和 `.expect("启动主神空间 vX.Y.Z 失败")` **两处**）
- `apps/desktop-shell/dist/index.html`（Tauri build 用占位页标题）
- `apps/desktop/package.json`, `apps/desktop/package-lock.json`
- `apps/desktop/src/App.tsx`（浏览器标题里的 `vX.Y.Z`）
- `apps/web/choose.mjs`, `apps/web/open.mjs`, `apps/web/server.mjs`（版本字串；`choose.mjs isReady`/`open.mjs running` 的 meta 精确匹配）
- `README.md` 的标题和“这一版”说明

用 `git grep -n '0\.17\.1'` 一类做**行级**检查；不要把 `0.17.14` 这样的依赖版本误替换（见第7节）。改完看 `git diff --stat` 是否只含预期文件。

### 5.2 前端

在 `apps/desktop`：
```powershell
npm ci                              # 或复用已有且版本匹配的 node_modules
node node_modules/typescript/bin/tsc --noEmit
node node_modules/vite/bin/vite.js build
```
（实际产物在 `apps/desktop/dist/`；确认里面出现带哈希的 14 张 `s0*/s1* .webp`，且 CSS/JS 中仍有 `.novel-illustration`、`storyArt` 相关代码。）

### 5.3 Rust `web_session`

```powershell
$env:CARGO_TARGET_DIR = 'C:\mgs_0172_target'   # 短路径，避开 Windows 路径长度导致的 LNK1104
cargo build --offline --release --manifest-path tools\playthrough\Cargo.toml --target-dir $env:CARGO_TARGET_DIR --bin web_session
```
- 生成 `...\release\web_session.exe`。**必须**复制到 `portable\web_session.exe` 再打包；改完引擎只更新代码没重编译，等于没改。
- 空闲时可用 `--offline`；若依赖 lock 不在 cache，先确认 cache/网络，不要乱改 `Cargo.lock`。
- `cargo build` 可能更新 root `Cargo.lock`（版本/依赖）；检查 diff，不要把无关依赖变更带进去。

### 5.4 组装 `portable/`

`portable/` 是 gitignored，必须自己组装（通常放在源码根）：
```
portable/
  data/                 ← 仓库 data/
  dist/                 ← apps/desktop/dist/
  runtime/              ← node.exe（此前工作树的 runtime 或可用的 Node 22+ 运行时）
  server.mjs, party_setup.mjs, choose.mjs, open.mjs  ← apps/web/
  web_session.exe       ← 上面 Rust 构建
  01-开始游戏.cmd        ← 可选便携启动
  README.md             ← 可选便携说明
```
- 组装后确认 `portable/data/rules.json`、`portable/dist/index.html`、`web_session.exe` 存在，否则 `server.mjs` 会报“游戏目录不完整”。
- `apps/desktop-shell/src-tauri/tauri.conf.json` 的 `bundle.resources` 是 `../../../portable/`（相对 tauri.conf 所在目录），也就是说**从 `apps/desktop-shell` 的 `src-tauri` 向外数三层就是仓库根的 portable**；位置不对，Tauri 可能打空或打旧目录。 
- `apps/desktop-shell/dist/index.html` 只是 Tauri 构建占位；真正 UI 在 `portable/dist`。不要把两者混淆。

### 5.5 Tauri / NSIS / 签名

在 `apps/desktop-shell`：
```powershell
$env:TAURI_SIGNING_PRIVATE_KEY = 'C:\Users\jiao\.tauri\maingodspace.key'
$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = ''   # 当前 key 空密码；空字符串要明确设置
$env:CARGO_TARGET_DIR = 'C:\mgs_0172_target'   # 或任意短目录
npx tauri build --bundles nsis                 # 实际也可用现成 tauri-cli 的 JS 入口
```
- 产物：`...\release\bundle\nsis\MainGodSpace_0.17.2_x64-setup.exe` 和 `.sig`（`createUpdaterArtifacts:true`）。
- 私钥不入库；签名私钥/密码不要写进源码或发布说明。公钥在 `tauri.conf.json`。
- 没有空密码时可省略 `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`，但当前本机 key 是空密码；不要让缺失密码导致未签名。
- 当前实测环境需 `CARGO_NET_OFFLINE=true` 才能走缓存；若在线索引报版本找不到，先查是否有误改的 lock（如 ring 版本）。
- 如果 Tauri 构建报找不到资源/路径过长：目标路径用短目录、确认 portable 正确，再排查；不要删除签名步骤。

### 5.6 更新清单、上传、验证

1. 重新生成/覆盖根目录 `latest.json`、`latest-direct.json`、`latest-m1.json` … `latest-m6.json`：`version=0.17.2`，`pub_date=UTC`，notes；`platforms.windows-x86_64.signature` = 新 `.sig` 全文去空白；URL 指向新 tag 的安装包。
2. 上传 assets（10 个）：`MainGodSpace_0.17.2_x64-setup.exe`, `.sig`, `latest.json`, `latest-direct.json`, `latest-m1..m6.json`。`gh release upload ... --clobber` 或 REST 上传均可；有 500 时重试。
3. 创建/确保 release `v0.17.2` 的 `target_commitish` 与源码提交一致；`make_latest:true`。
4. 验证：
   - 10 个 assets 名字/尺寸正确；
   - `releases/latest` = v0.17.2；
   - tag `v0.17.2` -> 源码 commit；`main`/`source-v0.17.2` 保持同一发布代码基线（仅文档提交可领先）；
   - 镜像清单能解析出 `version 0.17.2` 且签名 URL 指向新安装包；
   - 本机安装后窗口标题、`getVersion()`、`mgs-edition` meta 都是 0.17.2，主菜单能打开，第一章插图可见。

## 6. 验收 / 回归测试清单（改完至少做这些）

- [ ] `tsc --noEmit` 0 错、`vite build` 0 错；14 张图全部在 `dist/assets/`；本地 `.novel-illustration` CSS/JS 存在。
- [ ] 启动桌面程序：主菜单先出现；标题 `主神空间 v0.17.2`；菜单中仍有 7 个入口 + 音乐按钮。
- [ ] 打开 `AI 与编队设置`：能设 1–32 人（尤其 2 人队不能报 R03）；能改名、随机、选天赋、上传头像、测试连接、保存；退出重开设置仍在。
- [ ] 开始新局（离线可先 `MGS_OFFLINE=1` 单独测）：第一章 `KeeperBeatPlayed B01` 带 `image_key=s01_station`，DOM 里出现 `<figure class="novel-illustration"><img ...>`，`naturalWidth=1024`，显示在章节标题下面。
- [ ] 打完一段有下一条 `image_key` 的拍/换场景（`WorldAdvanced` 带 `scene_image_key`）后图片换新；连续相同 key 不重复；`s05_police` / `s13_dawn` 只能经场景转场出现，要特别检查。
- [ ] 点「连读」`StoryReader` 仍显示插图；关闭/重开页面不报错；旧的无 image_key 世界不崩（`StoryPicture` 返回 null）。
- [ ] 自动档双槽文件存在且 manifest 指向有效；手动槽 1/2/3 能存/能读/能删；删自动档不影响手动档和角色配置；退出重进可恢复。
- [ ] 过一回合、暂停/继续、主神干预、免死弹窗、世界结算、永久成长入口不崩（至少 smoke）。
- [ ] 音乐切换/静音、旁白朗读、系统中文语音失败回退；`/api/voice` 仍工作。
- [ ] 更新：`检查更新` 能读到最新 0.17.2/最新，签名验证通过；下载、安装重启流程可达（可用测试构建/等价测试，不拿用户 API 额度）。
- [ ] 关掉窗口后确认残留的 Node / `web_session` 进程；必要时用短局测试的 PID 清理，再用真实安装重启。

## 7. 已踩过的坑（不要再踩）

| 现象 | 原因 / 证据 | 正确做法 |
| --- | --- | --- |
| 2 人队无法开局、报 R03 缺失 | 0.17.0 装的是旧版 `web_session.exe`（硬编码 R03），源码里的动态人数修复没进二进制 | 改 Rust 后重建并复制 `web_session.exe`；用 2 人队实测 `start_session` / `roster_preview` |
| 更新后版本还是旧 / 检查更新失败 | `App.tsx` / `main.rs` / `server.mjs` / `choose.mjs` / `open.mjs` / package / tauri 版本不一致；`choose.isReady` 还要求 meta `mgs-edition` 精确等于 `v0.17.2` | 按 5.1 清单全部同步，重启验证窗口标题和 meta |
| 离线 Tauri build 报 `ring 0.17.24` 不可得 | 初版批量 `replace('0.17.1','0.17.2')` 把 `ring 0.17.14` 改成 `0.17.24` | 只做上下文精确替换；若构建报错，检查 `Cargo.lock` 中不相关依赖 |
| 换了前端但页面没变 | server 启动时一次性读取 `dist` 列表和 `index.html`；旧 5273 Node 残留；安装包读取的是 `portable/dist` 不是仓库 `apps/desktop/dist` | kill 旧服务/重启应用；打包前把新 dist 放进 portable；浏览器/WebView 重新载入 |
| 界面正常但图片不出现 | 只加了图片或只加了 `image_key`；漏事件 payload / `Caption.image` / `FeedLine.image` / `storyArt` / `.webp` MIME 中任一段 | 按 2.8 的链逐段查；先看 `view.events` 有没有 `image_key`，再看 DOM `.novel-illustration img` |
| S05/S13 图片永远不显示 | 它们没有 beat 的 `image_key`，只靠 `WorldAdvanced.scene_image_key` | 不要删 `state.rs` 转场 payload 和 `conversation.ts` 的转场 image |
| 一启动就进了旧对局 | 上次未退的 5273 server 仍 `running` | 关掉旧 app 后检查端口、杀残留，再启动 |
| 存档被新安装覆盖 / 角色名字变回默认 | Tauri 资源包含 `portable/data`，安装/升级可能覆盖当前 data；用户自定义在 AppData | 升级前备份两处；本机验证用复制数据，不直接清用户目录；安装后恢复并核对 |
| 看旧文档就配错端口 | `apps/web/玩法与启动.txt` 仍写 06.1 的 5209/5210；`docs/BGM.md` 有旧测试；`scripts/season11` 是旧赛季 | 以本文件、README、当前 `choose/server` 代码为准 |
| 关闭窗口后仍占端口 | Tauri 只 kill 它直接 spawn 的 `choose.mjs`；它再 spawn 的 `server.mjs` / `web_session` 不保证跟着退 | 验证前查 5271/5273；必要时按 PID 清理（不要按命令文本模糊杀到自己） |
| Windows 链接报 LNK1104 / 路径错误 | source 或 target 路径过长 | `CARGO_TARGET_DIR` 用短路径；别把目标放深目录 |

## 8. “看起来可以清理，但其实不能删”的清单

- `apps/desktop/src/art/story/*.webp`、`credit.json`、`storyArt.ts`、`StoryPicture.tsx`、`novel.css` 的 `.novel-illustration`。
- `packages/core/src/model.rs` 里 `Scene.image_key/image_hint`，`apps/engine/src/keeper.rs` 里 `KeeperBeat.image_key`，`state.rs` 的 `scene_image_key`，`keeper.rs` 的 `payload.image_key`（apply_choice 和 epilogue 两处）。
- `captions.ts` 的 `image` 字段、`conversation.ts` 的 `FeedLine.image` 和转场 image、`Novel.tsx` 的 `StoryPicture` 与去重变量、`TextLive.tsx` 的 `novelWorlds()` 名单。
- `apps/desktop/src/audio/tracks/` 三个 mp3、`GameMusic`/`player.ts`/`score.ts` 所有相关逻辑；`/api/voice` 和 `caption_voice`。
- `apps/desktop/src-tauri/` 整个上游目录（含 `session.rs`，被 tools/playthrough 引用；正式桌面用 desktop-shell，但不要当垃圾删）。
- `apps/web/runtime/node.exe`（在 portable 的 runtime 中；仓库里没有二进制，别把它加到 gitignore 的同时忘了打包）。
- `data/roster_templates.json`（设置页的可写模板；首次会从 characters 生成）、`roster_meta.json` / `ai_config.json`（用户数据）。
- `apps/desktop-shell/src-tauri/tauri.conf.json` 的 upstream 签名公钥、endpoints、requireSignedVersion、installMode；`latest*.json` 六个镜像的 **各自** URL。
- `README.md` 的“v0.17.2 修复”说明和版本说明；本文件。

## 9. 已知限制 / 未覆盖

- 当前只有一个正式世界（雾栖镇）；旧赛季、旧场景、旧存档的数据未随本版分发。旧存档如果 world_data_version 不匹配会被拒绝，不是“功能缺失”。
- `docs/BGM.md` 与旧 `玩法与启动.txt` 存在与当前桌面链不一致的旧端口/旧角色说明；只能参考代码。`scripts/season11`、`collection08` 等是遗留上游代码，未经本版验证。
- 语音依赖系统中文语音包与 `Media.SpeechSynthesis`；没有语音时仅朗读功能降级，不影响游戏。
- 更新镜像依赖第三方镜像节点；镜像失效时自动走下一个/直连，直连也可能慢。不要因此删掉本地手动下载链接。
- 本文件只覆盖本机可验证的成品路径；未在干净机器上重新跑完整安装覆盖测试，也未逐个试过所有 15 个 Beat 的图片。下次发版至少补一轮“全新安装 + 升级安装 + 完整过第一章”。

## 10. 改动前 60 秒检查表

1. 打开本文件 + `README.md`，确认当前基线（tag / commit / 版本）。
2. `git status`、`git diff` 干净；确认没有用户数据文件被纳入。
3. 备份 `%APPDATA%\MainGodSpaceWebTrial` 与 `%LOCALAPPDATA%\MainGodSpace\portable\data`。
4. 明确改的是哪一层：前端 / Rust / 数据 / 打包 / 更新清单；**跨层改就全链路验收**。
5. 改完先 `tsc`、再 `vite build`；改 Rust 再 `cargo build`；两者都过才组装 portable。
6. 只改版本用途的字串，不误伤依赖版本。
7. 发布前检查 10 个资产、签名、latest 版本、tag/commit 一致；安装后用真实窗口检查主菜单和 `KeeperBeatPlayed` 图。
8. 收尾：杀掉自己启动的测试服务与临时进程；删临时目录前先确认不是用户数据；把本文件的要求同步给下一位维护者。
