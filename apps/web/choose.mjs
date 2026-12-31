// v0.16.1 single entry: ask 本地版 / Sol 版, start the chosen profile on its
// own port and continue to the new party / per-character API setup page.
import http from "node:http";
import { spawn } from "node:child_process";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { setTimeout as wait } from "node:timers/promises";

const root = path.dirname(fileURLToPath(import.meta.url));
const gatePort = Number(process.env.MGS_WEB_GATE_PORT || 5271);
if (!Number.isInteger(gatePort) || gatePort < 1024 || gatePort > 65535) throw Error("选择页端口有误");
const noOpen = process.argv.includes("--no-open");
const gateUrl = `http://127.0.0.1:${gatePort}/`;
const modes = {
  sol: { name: "Sol 版（接 AI）", port: 5273, note: "每名队员单独选择服务商和模型，也可留本地策略；旁白/环境单独配置 API。" },
};
const starting = new Map();
const children = [];

function page(error = "") {
  const cards = Object.entries(modes).map(([key, m]) => `
    <a class="card ${key}" href="/${key}">
      <span class="tag">AI / OpenAI 兼容 API</span>
      <strong>${m.name}</strong>
      <p>${m.note}</p>
      <b>进入 ${m.name} →</b>
    </a>`).join("");
  return `<!doctype html>
<html lang="zh-CN"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>主神空间 v0.16.1</title>
<style>
*{box-sizing:border-box}body{margin:0;min-height:100vh;display:grid;place-items:center;background:#0d1118;color:#f4ead8;font-family:"Microsoft YaHei",system-ui,sans-serif}
main{width:min(880px,94vw);padding:38px 26px}h1{margin:0 0 6px;font-size:34px;color:#e8bd78;letter-spacing:2px}
.lead{color:#aab4c3;margin:0 0 24px}.grid{display:grid;grid-template-columns:1fr 1fr;gap:18px}
.card{display:block;padding:24px;border:1px solid #334056;border-radius:14px;background:#151d29;color:inherit;text-decoration:none;transition:.15s transform,.15s border-color}
.card:hover{transform:translateY(-2px);border-color:#d9a85e}.tag{font-size:12px;color:#d9a85e;letter-spacing:1px}
.card strong{display:block;font-size:24px;margin:12px 0 10px}.card p{min-height:72px;color:#aab4c3;line-height:1.65}.card b{color:#e8bd78}
.sol{background:#1b1820}.err{color:#ffb4a8;white-space:pre-wrap}footer{margin-top:20px;color:#758090;font-size:12px}
@media(max-width:650px){.grid{grid-template-columns:1fr}}
</style></head><body><main><h1>主神空间 <small style="font-size:16px;color:#758090">v0.16.1</small></h1>
<p class="lead">先进入「开局编队」选人数、随机/捏人；可以在每位队员和旁白处单独配置 API，不配的走本地策略。</p>
${error ? `<div class="err">${error.replaceAll("&","&amp;").replaceAll("<","&lt;").replaceAll(">","&gt;")}</div>` : ""}
<div class="grid">${cards}</div>
<footer>可给每名队员和旁白分别配置 OpenAI 兼容 API；不配则走本地策略。配置和存档都在本机。</footer></main></body></html>`;
}

async function isReady(mode) {
  try {
    const res = await fetch(`http://127.0.0.1:${modes[mode].port}/`, {
      redirect: "manual", signal: AbortSignal.timeout(2000),
    });
    if (res.status !== 200) return false;
    const html = await res.text();
    return html.includes('name="mgs-edition" content="v0.16.1"') &&
      html.includes('name="mgs-roles" content="' + (mode === "sol" ? "codex-sol" : "local") + '"');
  } catch { return false; }
}

async function ensureServer(mode) {
  const target = `http://127.0.0.1:${modes[mode].port}/`;
  if (await isReady(mode)) return target;
  if (!starting.has(mode)) {
    starting.set(mode, (async () => {
      const env = { ...process.env };
      env.MGS_WEB_PORT = String(modes[mode].port);
      env.MGS_WEB_ROOT = root;
      delete env.MGS_OFFLINE;
      const args = [path.join(root, "open.mjs"), "--no-open"];
      if (mode === "sol") args.push("--sol");
      const child = spawn(process.execPath, args, { cwd: root, env, stdio: "inherit" });
      children.push(child);
      child.on("error", error => console.error(error));
      for (let i = 0; i < 150; i++) {
        await wait(200);
        if (await isReady(mode)) return target;
        if (child.exitCode !== null) break;
      }
      throw Error("没有启动成功：请查看启动窗口的报错。");
    })());
  }
  try { return await starting.get(mode); }
  catch (error) { starting.delete(mode); throw error; }
}

const server = http.createServer(async (req, res) => {
  try {
    const pathname = new URL(req.url, "http://127.0.0.1").pathname;
    if (req.method !== "GET") { res.writeHead(405); res.end(); return; }
    if (pathname === "/") {
      res.writeHead(302, { Location: "/sol" });
      res.end();
      return;
    }
    const mode = pathname.slice(1);
    if (!Object.hasOwn(modes, mode)) { res.writeHead(404); res.end(); return; }
    try {
      const target = await ensureServer(mode);
      res.writeHead(302, { Location: target + "setup" });
      res.end();
    } catch (error) {
      res.writeHead(200, { "Content-Type": "text/html; charset=utf-8", "Cache-Control": "no-store" });
      res.end(page(String(error.message || error)));
    }
  } catch (error) {
    if (!res.headersSent) res.writeHead(500, { "Content-Type": "text/plain; charset=utf-8" });
    res.end(String(error.message || error));
  }
});
server.on("error", error => {
  console.error(error.code === "EADDRINUSE" ? "入口端口已被占用，请稍后再试。" : error.message);
  process.exitCode = 1;
});
server.listen(gatePort, "127.0.0.1", () => {
  console.log(`主神空间 v0.16.1 入口  ${gateUrl}`);
  console.log("正在进入 Sol / AI 编队入口。保留此窗口；关闭它即停止。");
  if (!noOpen && process.platform === "win32") {
    const open = spawn("explorer.exe", [gateUrl], { windowsHide: true, detached: true, stdio: "ignore" });
    open.on("error", () => console.log("请在浏览器打开 " + gateUrl));
    open.unref();
  }
});
function stop() { for (const child of children) try { child.kill(); } catch {} server.close(); server.closeIdleConnections(); }
process.once("SIGINT", stop);
process.once("SIGTERM", stop);
