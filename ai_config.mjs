// Local-only AI provider settings. The API key stays on this computer.
import fs from "node:fs";
import path from "node:path";
import os from "node:os";

export const AI_CONFIG_PATH = process.env.MGS_AI_BRIDGE_CONFIG?.trim() || path.join(
  process.env.APPDATA || os.tmpdir(),
  "MainGodSpaceWebTrial",
  "ai_config.json",
);

// OpenAI-compatible /chat/completions providers. Model names are examples;
// the UI always lets the user type another model or fetch the provider's list.
export const PROVIDERS = [
  { id: "deepseek", name: "DeepSeek", base_url: "https://api.deepseek.com/v1", model: "deepseek-chat", note: "官方 OpenAI 兼容接口" },
  { id: "openai", name: "OpenAI", base_url: "https://api.openai.com/v1", model: "gpt-4.1-mini", note: "官方 API" },
  { id: "openrouter", name: "OpenRouter", base_url: "https://openrouter.ai/api/v1", model: "openai/gpt-4o-mini", note: "一个 Key 可选多家模型" },
  { id: "moonshot", name: "Moonshot / Kimi", base_url: "https://api.moonshot.cn/v1", model: "moonshot-v1-8k", note: "月之暗面 OpenAI 兼容接口" },
  { id: "siliconflow", name: "硅基流动", base_url: "https://api.siliconflow.cn/v1", model: "deepseek-ai/DeepSeek-V3", note: "聚合模型平台" },
  { id: "qwen", name: "阿里云百炼", base_url: "https://dashscope.aliyuncs.com/compatible-mode/v1", model: "qwen-plus", note: "通义千问兼容模式" },
  { id: "zhipu", name: "智谱 GLM", base_url: "https://open.bigmodel.cn/api/paas/v4", model: "glm-4-flash", note: "智谱开放平台" },
  { id: "ollama", name: "Ollama（本机）", base_url: "http://127.0.0.1:11434/v1", model: "qwen3:8b", note: "本机模型，通常不需要 Key" },
  { id: "custom", name: "自定义 OpenAI 兼容", base_url: "", model: "", note: "填写支持 /chat/completions 的地址" },
];

function parseNumber(value, min, max, fallback) {
  const n = Number(value);
  if (!Number.isFinite(n)) return fallback;
  return Math.min(max, Math.max(min, n));
}

function validBaseUrl(baseUrl) {
  try {
    const u = new URL(baseUrl);
    return (u.protocol === "http:" || u.protocol === "https:") && !!u.hostname;
  } catch { return false; }
}

function isLocalHost(baseUrl) {
  try {
    const h = new URL(baseUrl).hostname.toLowerCase();
    return h === "127.0.0.1" || h === "localhost" || h === "::1";
  } catch { return false; }
}

export function loadAiConfig() {
  try {
    return JSON.parse(fs.readFileSync(AI_CONFIG_PATH, "utf8"));
  } catch { return null; }
}

export function usableAiConfig(cfg = loadAiConfig()) {
  return !!(
    cfg && typeof cfg.base_url === "string" && validBaseUrl(cfg.base_url.trim()) &&
    typeof cfg.model === "string" && cfg.model.trim() &&
    (typeof cfg.api_key === "string" && cfg.api_key.trim() || isLocalHost(cfg.base_url))
  );
}

export function publicAiConfig(cfg = loadAiConfig()) {
  if (!cfg) return null;
  return {
    provider: cfg.provider || "custom",
    base_url: cfg.base_url || "",
    model: cfg.model || "",
    has_key: !!(cfg.api_key && cfg.api_key.trim()),
    temperature: cfg.temperature ?? 0.55,
    max_tokens: cfg.max_tokens ?? 1800,
    timeout_seconds: cfg.timeout_seconds ?? 60,
    updated_at: cfg.updated_at || null,
  };
}

export function normalizeAiConfig(input, prior = loadAiConfig()) {
  if (!input || typeof input !== "object") throw Error("配置格式无效。");
  const base_url = String(input.base_url || "").trim().replace(/\/+$/, "");
  const model = String(input.model || "").trim();
  if (!validBaseUrl(base_url)) throw Error("接口地址无效：需要 http:// 或 https:// 开头的完整地址。");
  if (!model) throw Error("请填写模型 ID。");
  let api_key = typeof input.api_key === "string" ? input.api_key.trim() : "";
  if (!api_key && prior && prior.api_key && prior.base_url === base_url) api_key = prior.api_key;
  if (!api_key && !isLocalHost(base_url)) throw Error("请填写 API Key。");
  const provider = PROVIDERS.some(p => p.id === input.provider) ? input.provider : "custom";
  return {
    version: 1,
    provider,
    base_url,
    model,
    api_key,
    temperature: parseNumber(input.temperature, 0, 2, 0.55),
    max_tokens: Math.round(parseNumber(input.max_tokens, 64, 8192, 1800)),
    timeout_seconds: Math.round(parseNumber(input.timeout_seconds, 10, 300, 60)),
    updated_at: new Date().toISOString(),
  };
}

export function saveAiConfig(input) {
  const cfg = normalizeAiConfig(input);
  fs.mkdirSync(path.dirname(AI_CONFIG_PATH), { recursive: true });
  const tmp = AI_CONFIG_PATH + ".tmp";
  fs.writeFileSync(tmp, JSON.stringify(cfg, null, 2) + "\n", { encoding: "utf8", mode: 0o600 });
  fs.renameSync(tmp, AI_CONFIG_PATH);
  return cfg;
}

export function chatCompletionsUrl(baseUrl) {
  let u = String(baseUrl || "").trim().replace(/\/+$/, "");
  if (!/\/chat\/completions$/i.test(u)) u += "/chat/completions";
  return u;
}

export function modelsUrl(baseUrl) {
  let u = String(baseUrl || "").trim().replace(/\/+$/, "");
  u = u.replace(/\/chat\/completions$/i, "");
  return u + "/models";
}

function authHeaders(cfg) {
  const h = { "Content-Type": "application/json", "Accept": "application/json" };
  if (cfg.api_key) h.Authorization = "Bearer " + cfg.api_key;
  return h;
}

function friendlyError(error) {
  const msg = String(error && error.message || error);
  if (/abort|timeout/i.test(msg)) return "连接超时，请检查接口地址、网络或超时设置。";
  if (/fetch failed|ENOTFOUND|ECONNREFUSED|getaddrinfo/i.test(msg)) return "连接失败，请检查接口地址和网络。";
  return msg;
}

async function errorText(res) {
  let body = "";
  try { body = await res.text(); } catch {}
  let detail = body;
  try {
    const j = JSON.parse(body);
    detail = j.error?.message || j.message || j.error || body;
  } catch {}
  if (typeof detail !== "string") detail = JSON.stringify(detail);
  detail = detail.trim().slice(0, 260);
  if (res.status === 401) return "401 鉴权失败：请检查 API Key 是否正确、是否填给了对应的服务商。";
  if (res.status === 403) return "403 无权限：请检查 API Key 的权限或余额。";
  if (res.status === 404) return "404 接口不存在：请检查 Base URL 是否应带 /v1 等版本路径。";
  if (res.status === 429) return "429 请求过多或额度不足：" + detail;
  return `HTTP ${res.status}` + (detail ? "：" + detail : "");
}

function messageText(data) {
  const msg = data && data.choices && data.choices[0] && data.choices[0].message;
  if (!msg) return "";
  if (typeof msg.content === "string") return msg.content;
  if (Array.isArray(msg.content)) return msg.content.map(p => p.text || p.content || "").join("");
  return "";
}

export async function testAiProvider(cfg) {
  const started = Date.now();
  const timeout = Math.min(Number(cfg.timeout_seconds) || 60, 30) * 1000;
  let res;
  try {
    res = await fetch(chatCompletionsUrl(cfg.base_url), {
      method: "POST",
      headers: authHeaders(cfg),
      body: JSON.stringify({
        model: cfg.model,
        messages: [{ role: "user", content: "只回复：连接成功" }],
        max_tokens: 32,
        temperature: 0.1,
        stream: false,
      }),
      signal: AbortSignal.timeout(timeout),
    });
  } catch (e) { return { ok: false, message: friendlyError(e) }; }
  if (!res.ok) return { ok: false, message: await errorText(res) };
  let data;
  try { data = await res.json(); } catch { return { ok: false, message: "接口返回了非 JSON 响应，请检查 Base URL。" }; }
  const text = messageText(data).trim();
  if (!text) return { ok: false, message: "接口响应里没有 choices[0].message.content，可能不是兼容接口。" };
  return { ok: true, message: "连接成功 · 用时 " + ((Date.now() - started) / 1000).toFixed(1) + " 秒 · 回复：" + text.replace(/\s+/g, " ").slice(0, 80) };
}

export async function fetchModels(cfg) {
  let res;
  try {
    res = await fetch(modelsUrl(cfg.base_url), {
      headers: authHeaders(cfg),
      signal: AbortSignal.timeout(Math.min(Number(cfg.timeout_seconds) || 60, 20) * 1000),
    });
  } catch (e) { throw Error(friendlyError(e)); }
  if (!res.ok) throw Error(await errorText(res));
  let data;
  try { data = await res.json(); } catch { throw Error("模型列表返回了非 JSON 响应。"); }
  const list = Array.isArray(data && data.data) ? data.data : Array.isArray(data) ? data : [];
  const ids = [...new Set(list.map(x => x && (typeof x === "string" ? x : x.id)).filter(Boolean))].slice(0, 200);
  if (!ids.length) throw Error("接口没有返回可用模型 ID。");
  return ids;
}
