// Local bridge: speaks the minimal Codex app-server JSON-line protocol used
// by web_session, but sends each role decision to the user's configured
// OpenAI-compatible /chat/completions API.
//
// The real Codex app-server is not bundled. Keep this file private: prompts
// contain each role's private view of the game.

import readline from "node:readline";
import { randomUUID } from "node:crypto";
import { loadAiConfig, chatCompletionsUrl } from "./ai_config.mjs";

const argv = process.argv.slice(2);
if (argv[0] === "login") {
  // web_session only uses this as a readiness probe before Sol mode.
  // The settings page performs the real connection test before launching.
  console.log("Logged in using ChatGPT");
  process.exit(0);
}
if (argv[0] !== "app-server") {
  console.error("usage: codex_bridge.exe app-server | login status");
  process.exit(2);
}

const write = obj => process.stdout.write(JSON.stringify(obj) + "\n");
const rpc = (id, result) => write({ id, result });
const notify = (method, params) => write({ method, params });
let thread = null;
let turnQueue = Promise.resolve();
let turnSeq = 0;

function configOrThrow() {
  const cfg = loadAiConfig();
  if (!cfg || !cfg.base_url || !cfg.model) throw Error("尚未配置 AI API：请关闭游戏，在选择版本页打开「AI 接入设置」，填写服务商、模型和 API Key。");
  return cfg;
}

function responseText(data) {
  const msg = data?.choices?.[0]?.message;
  if (!msg) return "";
  if (typeof msg.content === "string") return msg.content;
  if (Array.isArray(msg.content)) return msg.content.map(p => typeof p === "string" ? p : (p.text || p.content || "")).join("");
  return "";
}

function cleanDecision(text) {
  let s = String(text || "").trim();
  const fence = s.match(/^```(?:json)?\s*([\s\S]*?)\s*```$/i);
  if (fence) s = fence[1].trim();
  try { JSON.parse(s); return s; } catch {}
  const a = s.indexOf("{"), b = s.lastIndexOf("}");
  if (a >= 0 && b > a) {
    const candidate = s.slice(a, b + 1);
    try { JSON.parse(candidate); return candidate; } catch {}
  }
  return s;
}

async function askProvider(cfg, systemPrompt, userPrompt) {
  const messages = [];
  if (systemPrompt.trim()) messages.push({ role: "system", content: systemPrompt });
  messages.push({ role: "user", content: userPrompt });
  const body = {
    model: cfg.model,
    messages,
    stream: false,
    temperature: Number.isFinite(Number(cfg.temperature)) ? Number(cfg.temperature) : 0.55,
    max_tokens: Math.round(Number(cfg.max_tokens) || 1800),
  };
  const controller = new AbortController();
  const timeoutMs = Math.max(10, Math.min(300, Number(cfg.timeout_seconds) || 60)) * 1000;
  const timer = setTimeout(() => controller.abort(), timeoutMs);
  let res;
  try {
    res = await fetch(chatCompletionsUrl(cfg.base_url), {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
        Accept: "application/json",
        ...(cfg.api_key ? { Authorization: "Bearer " + cfg.api_key } : {}),
      },
      body: JSON.stringify(body),
      signal: controller.signal,
    });
  } catch (e) {
    clearTimeout(timer);
    if (e && (e.name === "AbortError" || e.name === "TimeoutError")) throw Error("AI 接口请求超时（" + Math.round(timeoutMs / 1000) + " 秒）。");
    throw Error("AI 接口连接失败：" + String(e.message || e));
  }
  clearTimeout(timer);
  if (!res.ok) {
    let detail = "";
    try { const raw = await res.text(); try { const j = JSON.parse(raw); detail = j.error?.message || j.message || raw; } catch { detail = raw; } } catch {}
    throw Error("AI 接口返回 HTTP " + res.status + (detail ? "：" + String(detail).slice(0, 300) : ""));
  }
  let data;
  try { data = await res.json(); } catch { throw Error("AI 接口返回的不是 JSON。请检查 Base URL 是否为 OpenAI 兼容接口。"); }
  const text = responseText(data);
  if (!text.trim()) throw Error("AI 没有返回 choices[0].message.content。请检查模型 ID 或服务商。");
  return cleanDecision(text);
}

async function runTurn(threadId, turnId, input) {
  const userText = (Array.isArray(input) ? input : [])
    .map(part => typeof part === "string" ? part : part?.text || "")
    .filter(Boolean).join("\n\n");
  try {
    const cfg = configOrThrow();
    const system = [thread.baseInstructions || "", thread.developerInstructions || ""].filter(Boolean).join("\n\n");
    const text = await askProvider(cfg, system, userText);
    notify("item/completed", {
      threadId, turnId,
      item: { id: "msg-" + turnId, type: "agentMessage", text, phase: "final_answer" },
    });
    notify("turn/completed", { threadId, turn: { id: turnId, status: "completed", items: [] } });
  } catch (error) {
    // Send a terminal failure event; web_session records the provider error
    // and may take over with the local fallback according to its own rules.
    notify("turn/completed", {
      threadId,
      turn: { id: turnId, status: "failed", items: [], error: { message: String(error.message || error) } },
    });
  }
}

const rl = readline.createInterface({ input: process.stdin, crlfDelay: Infinity });
rl.on("line", line => {
  if (!line.trim()) return;
  let msg;
  try { msg = JSON.parse(line); } catch { return; }
  const { id, method, params } = msg || {};
  if (method === "initialize") {
    rpc(id, { userAgent: "mgs-api-bridge/1.0", codexHome: process.cwd(), platformFamily: "windows", platformOs: "windows" });
  } else if (method === "thread/start") {
    thread = { baseInstructions: params?.baseInstructions || "", developerInstructions: params?.developerInstructions || "" };
    const threadId = randomUUID(), now = Math.floor(Date.now() / 1000);
    const cwd = process.cwd();
    // Full ThreadStartResponse shape expected by the Sol adapter.
    rpc(id, {
      approvalPolicy: "never",
      approvalsReviewer: "user",
      cwd,
      model: "gpt-6.2-sol",
      modelProvider: "openai",
      sandbox: { type: "readOnly", networkAccess: false },
      serviceTier: null,
      isolatedDynamicTools: true,
      ephemeral: true,
      instructionSources: [],
      thread: {
        cliVersion: "0.174.0", createdAt: now, cwd, ephemeral: true, id: threadId,
        model: "gpt-6.2-sol", modelProvider: "openai", preview: "", projectId: null,
        sessionId: threadId, source: "appServer", status: { type: "idle" }, turns: [], updatedAt: now,
      },
    });
  } else if (method === "turn/start") {
    const threadId = params?.threadId || "";
    const turnId = randomUUID();
    rpc(id, { turn: { id: turnId, status: "inProgress", items: [] } });
    notify("turn/started", { threadId, turnId, turn: { id: turnId } });
    turnQueue = turnQueue.then(() => runTurn(threadId, turnId, params?.input || [])).catch(error => {
      console.error("ai bridge turn error:", String(error.message || error));
    });
  } else if (method === "turn/interrupt" && id != null) {
    rpc(id, {});
  } else if (id != null) {
    write({ id, error: { code: -32601, message: "method not supported by local API bridge: " + method } });
  }
});
rl.on("close", () => { turnQueue.finally(() => process.exit(0)); });
