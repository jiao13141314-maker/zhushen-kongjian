# 主神空间 v0.17.2 · 本地程序版（雾栖镇的春天）

这是 v0.17.2 桌面安装包（NSIS）对应的修改源码快照。

> **维护前必读：** [项目现状与维护备忘录](docs/MAINTENANCE_MEMO.md) — v0.17.2 成品功能、架构、构建发布流程与不能回退的事项。

## 这一版包含

- 内置可玩世界「雾栖镇的春天」（13 个场景 / 13 章：第一章·抵达 → 终章·迎春之晨），数据在 `data/worlds/`
- 文字直播合并为单一时间线：剧情 / 对话 / 判定不再分频道，判定以金色骰子卡内嵌在时间线里（新判定只播一次约 1 秒掷骰动画，之后保留静态骰面）
- 章节与转场：一幕一景，场景切换时给出「从哪来 → 到哪去」与章节提示，视觉小说按章分节
- 信息总线（serial）：队伍公开信息走共享总线，敌人血条/攻防需被动察觉（观察检定）后才揭示；敌人有回合，残党可溃逃
- KP 混合调度：单候选 + 本地正文直接播，多候选 / 可推迟才问 KP；KP 可全剧本翻阅并回应队员对话
- 队友行动重试与自动映射（自由意图 → 合法动作 id），不再出现因输出格式被整条拒绝的空转
- 修复世界结算：声明了 `objective_rules` 的世界需全部目标达成才结算，尾声只在终幕收束后触发
- 任意人数开局（1–32）、按人独立 API / 本地策略、桌面壳检查更新（多镜像 latest.json）
- `data/` 已清空旧剧本与赛季内容，只保留本版所需数据与「雾栖镇的春天」

## 目录

- `apps/desktop/`：React 网页前端源码（文字直播 `components/TextLive.tsx`、`components/live/CheckRoll.tsx`、`components/live/conversation.ts`、`components/live/Novel.tsx` 等）
- `apps/web/`：本机网页服务 `server.mjs`、入口 `choose.mjs`、开局编队页 `party_setup.mjs`、`open.mjs`
- `apps/engine/`、`packages/`、`tools/playthrough/`：Rust 引擎与 `web_session` 入口
- `apps/desktop-shell/src-tauri/`：桌面壳源码（Tauri 2，带 updater 插件，启动时拉起 `portable/` 本地服务）
- `data/`：本版数据（角色、天赋、剧本、keeper 拍、schema、提示词）
- `docs/`、`scripts/`、`testdata/`：上游资料，部分旧脚本仅对应旧版构建流程

## 构建提示

1. 前端：在 `apps/desktop` 下执行 `npm ci`，`node node_modules/typescript/bin/tsc --noEmit`，再 `node node_modules/vite/bin/vite.js build`
2. Rust：`cargo build --offline --release --manifest-path tools/playthrough/Cargo.toml --target-dir target --bin web_session`
3. 便携目录 `portable/` 组成：`apps/desktop/dist` → `dist/`、`data/`、`server.mjs`、`open.mjs`、`party_setup.mjs`、`choose.mjs`、`target/release/web_session.exe`、`runtime/node.exe`、`01-开始游戏.cmd`
4. 桌面壳：在 `apps/desktop-shell` 下运行 `npx tauri build --bundles nsis`，产物为 `src-tauri/target/release/bundle/nsis/MainGodSpace_0.17.2_x64-setup.exe` 与 `.sig`；签名私钥不入库，用环境变量 `TAURI_SIGNING_PRIVATE_KEY` 提供
5. `apps/desktop-shell/src-tauri/tauri.conf.json` 的 updater 公钥和 GitHub Releases 地址已配置；发布前同步版本号到 `tauri.conf.json` / `Cargo.toml` / `apps/desktop/package.json` / `apps/web/*.mjs`，并更新 `latest.json`

`apps/desktop/src-tauri/` 是上游原始桌面工程源码（其中 `session.rs` 被 `tools/playthrough` 引用）；正式桌面版使用 `apps/desktop-shell`。

## 更新镜像

`tauri.conf.json` 的 updater endpoints 使用六个由 MirrorHub 验证的免费 GitHub 镜像节点，最后回退 GitHub 直连；每个节点对应一个独立的 `latest-mN.json` 清单和镜像下载地址。节点由 MirrorHub 提供（https://mihsian77.github.io/MirrorHub/）。


## v0.17.2 修复

- 启动先进入主界面；主界面工具栏可直接点「检查更新」。
- 存档管理支持删除自动档（仅主界面）与手动槽 1/2/3，删除只影响所选存档。
- 修复 0.17.0 安装包旧引擎仍硬性要求 R03 的问题：源码里的动态人数校验/版本锁修复已重新编进 `web_session.exe`。
- `roster_preview` 改为只读角色卡与天赋，不再解析剧本；出战小队与剧本加载失败互不拖累。
- 不改角色卡和剧本数据，改名/2 人队/四人队都保留。


## v0.17.2 剧情插图

- `scenes[].image_key` / `keeper.beats[].image_key` 现在会进入 `UiView` 事件：`KeeperBeatPlayed` 带 `image_key`，`WorldAdvanced` 带 `scene_image_key`。
- 前端 `Novel` / 连读阅读器会在对应旁白前显示插图（同图连续只显示一次，未配置的旧世界不受影响）。
- 14 张《雾栖镇的春天》插图位于 `apps/desktop/src/art/story/*.webp`，由本地 ComfyUI SDXL 生成，来源/种子见 `credit.json`。
