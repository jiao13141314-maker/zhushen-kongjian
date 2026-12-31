# 主神空间 v0.16.2 · 网页源码版（开局编队 / AI 接入）

这是 v0.16.2 桌面安装包对应的修改源码快照。

## 这一版包含

- 任意人数开局（1–32），按所选人数随机生成角色
- 每名角色可单独重新随机；可改名字、四维（1–5）、性格、说话风格、先天天赋、神赐天赋
- 10 个内置头像 + 上传头像
- 每名队员独立 API；旁白 / 环境独立 API；未配置者走本地策略
- 「测试连接」成功后可保存这组 API 配置；同一角色可保存多组（不同 Key / 模型），下次自动填入
- 已移除独立「本地版」入口（每个角色仍可选择「本地策略」）
- 所有旧剧本已清空：`data/worlds/` 为空，把同名格式的剧本 JSON 放进去即可识别
- 桌面壳 `apps/desktop-shell` 恢复了「游戏设置 → 检查更新」，从 GitHub Releases 的 `latest.json` 检查 / 下载 / 安装更新（签名由 Tauri updater 校验）

## 目录

- `apps/desktop/`：React 网页前端源码（`src/App.tsx`、`src/updater.ts`、`components/UpdatePanel.tsx` 等）
- `apps/web/`：本机网页服务 `server.mjs`、版本选择入口 `choose.mjs`、开局编队页 `party_setup.mjs`、`open.mjs`
- `apps/engine/`、`packages/`、`tools/playthrough/`：Rust 引擎与 `web_session` 入口
- `apps/desktop-shell/src-tauri/`：v0.16.2 桌面壳源码（Tauri，带 updater 插件与远端 localhost 权限）
- `data/`：清理后的数据，不含旧剧本 / 赛季内容
- `docs/`、`scripts/`、`testdata/`：上游资料，部分旧脚本仅对应旧版构建流程

## 构建提示

1. 前端：在 `apps/desktop` 下执行 `npm ci`，`node node_modules/typescript/bin/tsc --noEmit`，再 `node node_modules/vite/bin/vite.js build --outDir <输出>/dist`
2. Rust：`cargo build --offline --locked --release --manifest-path tools/playthrough/Cargo.toml --target-dir target --bin web_session`
3. 便携目录组成：`dist/`、清理后的 `data/`、`server.mjs`、`open.mjs`、`party_setup.mjs`、`choose.mjs`、`web_session.exe`、`runtime/node.exe`、`01-开始游戏.cmd`
4. 桌面壳：把便携目录放到仓库根目录 `portable/`，在 `apps/desktop-shell` 下运行 `npx tauri build --bundles nsis`；签名私钥不入库，用环境变量 `TAURI_SIGNING_PRIVATE_KEY` 提供
5. `apps/desktop-shell/tauri.conf.json` 的 updater 公钥和 GitHub Releases 地址已配置；发布前把版本号同步到 `apps/desktop-shell` 的 `tauri.conf.json` / `Cargo.toml` / `package.json`（如有）并更新 `latest.json`

`apps/desktop/src-tauri/` 是上游原始桌面工程源码（其中 `session.rs` 被 `tools/playthrough` 引用）；正式 0.16.1 桌面壳使用 `apps/desktop-shell`。

## 更新镜像

v0.16.2 起 `tauri.conf.json` 的 updater endpoints 使用六个由 MirrorHub 验证的免费 GitHub 镜像节点，最后回退 GitHub 直连；每个节点对应一个独立的 `latest-mN.json` 清单和镜像下载地址。节点由 MirrorHub 提供（https://mihsian77.github.io/MirrorHub/）。
