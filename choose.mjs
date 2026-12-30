// One entry point: ask 本地版 / Sol 版 in the browser, then launch the chosen profile.
import http from "node:http";
import { spawn } from "node:child_process";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { setTimeout as wait } from "node:timers/promises";
import {
  AI_CONFIG_PATH, PROVIDERS, publicAiConfig, normalizeAiConfig,
  saveAiConfig, usableAiConfig, testAiProvider, fetchModels,
} from "./ai_config.mjs";
import { renderAiPage } from "./ai_ui.mjs";

const root = path.dirname(fileURLToPath(import.meta.url));
const gatePort = Number(process.env.MGS_WEB_GATE_PORT || 5271);
if (!Number.isInteger(gatePort) || gatePort < 1024 || gatePort > 65535) throw Error("选择页端口有误");
const noOpen = process.argv.includes("--no-open");
const gateUrl = `http://127.0.0.1:${gatePort}/`;
const gateOrigin = gateUrl.slice(0, -1);
const modes = {
  local: { port: 5272, name: "本地版", note: "本地剧本与规则，不调用线上模型，也不需要登录。" },
  sol: { port: 5273, name: "Sol 版（接 AI）", note: "三名队员分别通过你配置的 API 独立请求模型，请先在「AI 接入设置」填写服务商、模型和 Key。" },
};
const starting = new Map();
const children = [];

function page(error = "") {
  const cards = Object.entries(modes).map(([key, m]) => `
    <a class="card ${key}" href="/${key}">
      <span class="tag">${key === "local" ? "离线 / 免登录" : "AI / OpenAI 兼容 API"}</span>
      <strong>${m.name}</strong>
      <p>${m.note}</p>
      <b>进入 ${m.name} →</b>
    </a>`).join("");
  return `<!doctype html>
<html lang="zh-CN"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>主神空间 v0.16.0 · 选择版本</title>
<style>
*{box-sizing:border-box}body{margin:0;min-height:100vh;display:grid;place-items:center;background:#0d1118;color:#f4ead8;font-family:"Microsoft YaHei",system-ui,sans-serif}
main{width:min(880px,94vw);padding:38px 26px}h1{margin:0 0 6px;font-size:34px;color:#e8bd78;letter-spacing:2px}
.lead{color:#aab4c3;margin:0 0 24px}.grid{display:grid;grid-template-columns:1fr 1fr;gap:18px}
.card{display:block;padding:24px;border:1px solid #334056;border-radius:14px;background:#151d29;color:inherit;text-decoration:none;transition:.15s transform,.15s border-color}
.card:hover{transform:translateY(-2px);border-color:#d9a85e}.tag{font-size:12px;color:#d9a85e;letter-spacing:1px}
.card strong{display:block;font-size:24px;margin:12px 0 10px}.card p{min-height:72px;color:#aab4c3;line-height:1.65}.card b{color:#e8bd78}
.sol{background:#1b1820}.err{color:#ffb4a8;white-space:pre-wrap}footer{margin-top:20px;color:#758090;font-size:12px}
.ai-link{display:inline-block;margin-top:14px;color:#e8bd78;text-decoration:none;border-bottom:1px dotted #6f5a3c}.ai-link:hover{color:#ffe1a6}
@media(max-width:650px){.grid{grid-template-columns:1fr}}
</style></head><body><main><h1>主神空间 <small style="font-size:16px;color:#758090">v0.16.0</small></h1>
<p class="lead">请选择进入哪个版本。两个版本的存档互相独立。</p>
${error ? `<div class="err">${error.replaceAll("&","&amp;").replaceAll("<","&lt;").replaceAll(">","&gt;")}</div>` : ""}
<div class="grid">${cards}</div>
<p><a class="ai-link" href="/ai">⚙ AI 接入设置（Sol 版的服务商 / API Key / 模型）→</a></p>
<footer>本地版不联网；Sol 版只经 127.0.0.1 调用你在本机配置的 OpenAI 兼容 API。配置和存档都在本机。</footer></main></body></html>`;
}

async function isReady(mode) {
  try {
    const res = await fetch(`http://127.0.0.1:${modes[mode].port}/`, {
      redirect: "manual", signal: AbortSignal.timeout(2000),
    });
    if (res.status !== 200) return false;
    const html = await res.text();
    return html.includes('name="mgs-edition" content="v0.16.0"');
  } catch { return false; }
}

async function ensureServer(mode) {
  const target = `http://127.0.0.1:${modes[mode].port}/`;
  if (await isReady(mode)) return target;
  if (!starting.has(mode)) {
    starting.set(mode, (async () => {
      const env = { ...process.env };
      delete env.MGS_WEB_PORT;
      delete env.MGS_WEB_ROOT;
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
      throw Error(mode === "sol"
        ? "Sol 版没有启动成功：请查看启动窗口的报错，并确认「AI 接入设置」已经保存。"
        : "本地版没有启动成功，请检查 5272 端口是否被占用。");
    })());
  }
  try { return await starting.get(mode); }
  catch (error) { starting.delete(mode); throw error; }
}

function plain(res, status, obj) {
  res.writeHead(status, { "Content-Type": "application/json; charset=utf-8", "Cache-Control": "no-store" });
  res.end(JSON.stringify(obj));
}
function html(res, status, body) {
  res.writeHead(status, { "Content-Type": "text/html; charset=utf-8", "Cache-Control": "no-store" });
  res.end(body);
}
async function readJson(req, limit = 32768) {
  let bytes = 0;
  const parts = [];
  for await (const chunk of req) {
    bytes += chunk.length;
    if (bytes > limit) throw Error("请求内容过大。");
    parts.push(chunk);
  }
  try { return JSON.parse(Buffer.concat(parts).toString("utf8")); }
  catch { throw Error("请求不是有效的 JSON。"); }
}
function sameOriginApi(req) {
  return req.headers.origin === gateOrigin && req.headers["content-type"] === "application/json";
}

const server = http.createServer(async (req, res) => {
  try {
    const pathname = new URL(req.url, "http://127.0.0.1").pathname;
    if (pathname.startsWith("/api/")) {
      if (req.method === "GET" && pathname === "/api/ai-config") {
        plain(res, 200, {
          ok: true, config: publicAiConfig(), configPath: AI_CONFIG_PATH,
          providers: PROVIDERS,
        });
        return;
      }
      if (req.method === "POST" && ["/api/ai-config", "/api/ai-test", "/api/ai-models"].includes(pathname)) {
        if (!sameOriginApi(req)) { plain(res, 403, { ok: false, message: "只接受来自本机设置页的请求。" }); return; }
        let body;
        try { body = await readJson(req); }
        catch (error) { plain(res, 400, { ok: false, message: error.message }); return; }
        if (pathname === "/api/ai-config") {
          try {
            saveAiConfig(body);
            plain(res, 200, { ok: true, message: "已保存到本机。" });
          } catch (error) { plain(res, 400, { ok: false, message: String(error.message || error) }); }
          return;
        }
        let cfg;
        try { cfg = normalizeAiConfig(body); }
        catch (error) { plain(res, 400, { ok: false, message: String(error.message || error) }); return; }
        if (pathname === "/api/ai-test") {
          try { plain(res, 200, await testAiProvider(cfg)); }
          catch (error) { plain(res, 200, { ok: false, message: String(error.message || error) }); }
          return;
        }
        try { plain(res, 200, { ok: true, models: await fetchModels(cfg) }); }
        catch (error) { plain(res, 200, { ok: false, message: String(error.message || error) }); }
        return;
      }
      plain(res, 404, { ok: false, message: "未找到这个本地接口。" });
      return;
    }
    if (req.method !== "GET") { res.writeHead(405); res.end(); return; }
    if (pathname === "/") { html(res, 200, page()); return; }
    if (pathname === "/ai") { html(res, 200, renderAiPage(PROVIDERS, AI_CONFIG_PATH)); return; }
    const mode = pathname.slice(1);
    if (!Object.hasOwn(modes, mode)) { res.writeHead(404); res.end(); return; }
    if (mode === "sol" && !usableAiConfig()) {
      res.writeHead(302, { Location: "/ai" });
      res.end();
      return;
    }
    res.writeHead(200, { "Content-Type": "text/html; charset=utf-8", "Cache-Control": "no-store" });
    res.write("<!doctype html><meta charset='utf-8'><title>正在启动…</title><p>正在启动版本，请稍候…</p>");
    try {
      const target = await ensureServer(mode);
      res.end(`<meta http-equiv="refresh" content="0;url=${target}"><p>正在进入… <a href="${target}">${target}</a></p>`);
    } catch (error) {
      res.end(page(String(error.message || error)));
    }
  } catch (error) {
    if (!res.headersSent) res.writeHead(500, { "Content-Type": "text/plain; charset=utf-8" });
    res.end(String(error.message || error));
  }
});
server.on("error", error => {
  console.error(error.code === "EADDRINUSE" ? "选择页端口已被占用，请稍后再试。" : error.message);
  process.exitCode = 1;
});
server.listen(gatePort, "127.0.0.1", () => {
  console.log(`主神空间 v0.16.0 选择页  ${gateUrl}`);
  console.log("请选择「本地版」或「Sol 版（接 AI）」。保留此窗口；关闭它即停止入口。");
  if (!noOpen && process.platform === "win32") {
    const open = spawn("explorer.exe", [gateUrl], { windowsHide: true, detached: true, stdio: "ignore" });
    open.on("error", () => console.log("请在浏览器打开 " + gateUrl));
    open.unref();
  }
});
function stop() { for (const child of children) try { child.kill(); } catch {} server.close(); server.closeIdleConnections(); }
process.once("SIGINT", stop);
process.once("SIGTERM", stop);
