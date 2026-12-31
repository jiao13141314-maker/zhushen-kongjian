// Party creation page + API for the new "choose N -> random N -> reroll/edit -> per-role AI" flow.
// The Rust engine reads all data/characters/*.json dynamically (patched), and
// session.rs already supports per-role API providers through ai_config.json.
import fs from "node:fs";
import path from "node:path";

export const PROVIDERS = [
  { id: "deepseek", name: "DeepSeek", base_url: "https://api.deepseek.com/v1", model: "deepseek-chat" },
  { id: "openai", name: "OpenAI", base_url: "https://api.openai.com/v1", model: "gpt-4.1-mini" },
  { id: "openrouter", name: "OpenRouter", base_url: "https://openrouter.ai/api/v1", model: "openai/gpt-4o-mini" },
  { id: "moonshot", name: "Moonshot / Kimi", base_url: "https://api.moonshot.cn/v1", model: "moonshot-v1-8k" },
  { id: "siliconflow", name: "硅基流动", base_url: "https://api.siliconflow.cn/v1", model: "deepseek-ai/DeepSeek-V3" },
  { id: "qwen", name: "阿里云百炼", base_url: "https://dashscope.aliyuncs.com/compatible-mode/v1", model: "qwen-plus" },
  { id: "zhipu", name: "智谱 GLM", base_url: "https://open.bigmodel.cn/api/paas/v4", model: "glm-4-flash" },
  { id: "ollama", name: "Ollama（本机）", base_url: "http://127.0.0.1:11434/v1", model: "qwen3:8b" },
  { id: "custom", name: "自定义 OpenAI 兼容", base_url: "", model: "" },
];
export const AVATARS = [
  ["a1", "#263c5b", "#e8bd78", "赤霞"], ["a2", "#274c4a", "#8de0c1", "青岚"],
  ["a3", "#4b335d", "#f1bdda", "霜紫"], ["a4", "#573d2f", "#f1c99a", "暮金"],
  ["a5", "#2f4d69", "#9fd3e8", "海雾"], ["a6", "#59403c", "#ffbca8", "砂红"],
  ["a7", "#39513e", "#cce5a4", "苔绿"], ["a8", "#4f4b2e", "#f1e29e", "夜灯"],
  ["a9", "#3a405f", "#c7d0ff", "星靛"], ["a10", "#4a4255", "#e4d7cf", "素银"],
];

const readJson = (file, fallback) => {
  try { return JSON.parse(fs.readFileSync(file, "utf8").replace(/^\uFEFF/, "")); } catch { return fallback; }
};
const templatesFile = root => path.join(root, "data", "roster_templates.json");
function readTemplates(root) {
  let arr = readJson(templatesFile(root), null);
  if (!Array.isArray(arr) || !arr.length) {
    // First run: remember the shipped starter cards before the first overwrite.
    const dir = path.join(root, "data", "characters");
    arr = fs.readdirSync(dir).filter(n => n.endsWith(".json")).sort()
      .map(n => readJson(path.join(dir, n), null)).filter(x => x && x.id);
    fs.writeFileSync(templatesFile(root), JSON.stringify(arr, null, 2), "utf8");
  }
  return arr;
}

export function avatarSvg(id) {
  const def = AVATARS.find(a => a[0] === "a" + id) || AVATARS[0];
  const [, bg, fg] = def;
  // Ten original geometric "badge" portraits: same canvas size/style, different colour + motif.
  const e = Number(id) % 5;
  const motif = [
    `<circle cx="48" cy="34" r="17" fill="${fg}"/><path d="M12 96c2-26 18-37 36-37s34 11 36 37" fill="${fg}"/>`,
    `<path d="M48 13 83 30 76 69 48 87 20 69 13 30Z" fill="${fg}"/><circle cx="48" cy="43" r="13" fill="${bg}"/>`,
    `<path d="M15 48c0-22 14-35 33-35s33 13 33 35c0 17-12 30-33 30S15 65 15 48Z" fill="${fg}"/><rect x="27" y="42" width="13" height="5" rx="2" fill="${bg}"/><rect x="56" y="42" width="13" height="5" rx="2" fill="${bg}"/>`,
    `<path d="M17 82c0-31 12-51 31-51s31 20 31 51c0 9-13 14-31 14s-31-5-31-14Z" fill="${fg}"/><path d="M48 19 62 43 48 57 34 43Z" fill="${bg}"/>`,
    `<circle cx="48" cy="48" r="32" fill="${fg}"/><path d="M48 16a32 32 0 0 0 0 64Z" fill="${bg}"/><circle cx="48" cy="41" r="11" fill="${bg}"/><path d="M29 88c3-17 11-26 19-26s16 9 19 26" fill="${bg}"/>`,
  ][e];
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 96 96" width="96" height="96"><defs><linearGradient id="g" x2="0" y2="1"><stop stop-color="${bg}"/><stop offset="1" stop-color="#0b0f17"/></linearGradient></defs><rect width="96" height="96" rx="18" fill="url(#g)"/>${motif}<rect x="1" y="1" width="94" height="94" rx="17" fill="none" stroke="${fg}" stroke-opacity=".45"/></svg>`;
}

export function getSetupOptions(root, aiConfigPath, metaPath) {
  const templates = readTemplates(root);
  const inbornFile = readJson(path.join(root, "data", "talents", "inborn.json"), {});
  const innateFile = readJson(path.join(root, "data", "talents", "innate.json"), {});
  const inborn = (inbornFile.talents || []).map(t => ({ id: t.talent_id, name: t.name, description: t.description || "" }));
  const innate = (innateFile.talents || []).map(t => ({ id: t.talent_id, name: t.name, description: t.description || "" }));
  const meta = readJson(metaPath, null);
  const ai = readJson(aiConfigPath, null);
  const oldPlayers = (ai && ai.players) || {};
  const players = {};
  for (const [id, v] of Object.entries(oldPlayers)) players[id] = publicProvider(v);
  const kp = ai && ai.kp ? publicProvider(ai.kp) : null;
  const savedRoot = ai && ai._saved && typeof ai._saved === "object" ? ai._saved : {};
  const saved = { players: savedRoot.players && typeof savedRoot.players === "object" ? savedRoot.players : {}, kp: Array.isArray(savedRoot.kp) ? savedRoot.kp : [] };
  const slimTemplates = templates.map(t => ({ id: t.id, name: t.name, personality: t.personality, speech_style: t.speech_style }));
  return {
    ok: true,
    templates: slimTemplates,
    inborn, innate,
    avatars: AVATARS.map(a => ({ id: a[0], label: a[3] })),
    people: meta && Array.isArray(meta.people) ? meta.people : null,
    ai: { players, kp, saved },
  };
}
function publicProvider(v) {
  const base = String(v.base_url || "");
  const def = PROVIDERS.find(p => p.base_url && p.base_url === base);
  return { provider: def ? def.id : "custom", base_url: base, model: v.model || "", api_key: v.api_key || "", has_key: !!(v.api_key && v.api_key.trim()) };
}

// Chrome/Edge-style remembered credentials: several different keys/URLs/models
// can be remembered for one role. The most recent entry is offered first.
function rememberCred(list, cred) {
  const base_url = String(cred.base_url || "").trim().replace(/\/+$/, "");
  const model = String(cred.model || "").trim();
  const api_key = String(cred.api_key || "").trim();
  const provider = String(cred.provider || "custom");
  if (!base_url || !model) return Array.isArray(list) ? list : [];
  const def = PROVIDERS.find(x => x.id === provider);
  const label = (def ? def.name : "自定义") + " · " + model + " · " + (api_key ? ("Key 尾号 " + api_key.slice(-4)) : "无 Key");
  const entry = { provider, base_url, model, api_key, label, saved_at: new Date().toISOString() };
  return [entry, ...(Array.isArray(list) ? list : []).filter(x =>
    !(String(x.base_url || "").replace(/\/+$/, "") === base_url && String(x.model || "") === model && String(x.api_key || "") === api_key)
  )].slice(0, 16);
}

// Save just one role's API credential after a successful connection test.
// It becomes the active provider for the next team save and is remembered
// for automatic form fill like a browser password manager entry.
export function saveProviderConfig(body, aiConfigPath) {
  const role = String(body?.role || "");
  const api = body?.api || {};
  if (role !== "kp" && !/^R\d{2,}$/.test(role)) throw Error("角色 ID 有误");
  if (!api.provider || api.provider === "local") throw Error("本地策略不需要保存 API");
  const base_url = String(api.base_url || "").trim().replace(/\/+$/, "");
  const model = String(api.model || "").trim();
  if (!base_url || !model) throw Error("接口地址或模型未填完整");
  const oldAi = readJson(aiConfigPath, {});
  const oldCfg = role === "kp" ? oldAi.kp : oldAi.players?.[role];
  let api_key = String(api.api_key || "").trim();
  if (!api_key && oldCfg && String(oldCfg.base_url || "").replace(/\/+$/, "") === base_url) api_key = String(oldCfg.api_key || "").trim();
  if (!api_key && !/^https?:\/\/(127\.0\.0\.1|localhost)(:|\/|$)/i.test(base_url)) throw Error("API Key 为空");
  const oldSaved = oldAi._saved && typeof oldAi._saved === "object" ? oldAi._saved : {};
  const next = { ...oldAi, players: { ...(oldAi.players || {}) }, kp: oldAi.kp ?? null,
    max_tokens: oldAi.max_tokens ?? 1800, timeout_seconds: oldAi.timeout_seconds ?? 60, temperature: oldAi.temperature ?? 0.55,
    _saved: { players: { ...(oldSaved.players || {}) }, kp: Array.isArray(oldSaved.kp) ? oldSaved.kp.slice() : [] } };
  const cred = { provider: api.provider, base_url, model, api_key };
  if (role === "kp") {
    next.kp = { base_url, model, api_key };
    next._saved.kp = rememberCred(next._saved.kp, cred);
  } else {
    next.players[role] = { base_url, model, api_key };
    next._saved.players[role] = rememberCred(next._saved.players[role] || [], cred);
  }
  fs.mkdirSync(path.dirname(aiConfigPath), { recursive: true });
  fs.writeFileSync(aiConfigPath, JSON.stringify(next, null, 2), "utf8");
  return { ok: true, savedCount: (role === "kp" ? next._saved.kp.length : (next._saved.players[role] || []).length) };
}

export function saveSetup(body, root, aiConfigPath, metaPath) {
  const localOnly = !!body.localOnly;
  const input = Array.isArray(body?.people) ? body.people : [];
  if (input.length < 1) throw Error("至少要有 1 名角色。");
  if (input.length > 32) throw Error("当前界面最多支持 32 人。");
  const templates = readTemplates(root);
  const inbornFile = readJson(path.join(root, "data", "talents", "inborn.json"), {});
  const innateFile = readJson(path.join(root, "data", "talents", "innate.json"), {});
  const inbornIds = new Set((inbornFile.talents || []).map(t => t.talent_id));
  const innateIds = new Set((innateFile.talents || []).map(t => t.talent_id));
  const charsDir = path.join(root, "data", "characters");
  const oldAi = readJson(aiConfigPath, { players: {}, kp: null });
  const oldPlayers = oldAi.players || {};
  const oldSavedRoot = oldAi._saved && typeof oldAi._saved === "object" ? oldAi._saved : {};
  const oldSavedPlayers = oldSavedRoot.players && typeof oldSavedRoot.players === "object" ? oldSavedRoot.players : {};
  const oldSavedKp = Array.isArray(oldSavedRoot.kp) ? oldSavedRoot.kp : [];
  const nextAi = { players: {}, kp: null, max_tokens: oldAi.max_tokens ?? 1800, timeout_seconds: oldAi.timeout_seconds ?? 60, temperature: oldAi.temperature ?? 0.55,
    _saved: { players: { ...oldSavedPlayers }, kp: oldSavedKp.slice() } };
  const newChars = [];
  const metaPeople = [];
  const startersInborn = {}, startersInnate = {};
  for (let i = 0; i < input.length; i++) {
    const p = input[i] || {};
    const id = "R" + String(i + 1).padStart(2, "0");
    const tmpl = templates.find(t => t.id === p.templateId) || templates[i % templates.length];
    const name = String(p.name || "").trim().slice(0, 24);
    if (!name) throw Error(`第 ${i + 1} 名角色缺名字。`);
    const attrs = {};
    for (const k of ["体魄", "观察", "交际", "意志"]) {
      const v = Number(p.attributes?.[k]);
      if (!Number.isInteger(v) || v < 1 || v > 5) throw Error(`${name} 的${k}必须是 1–5 的整数。`);
      attrs[k] = v;
    }
    const inbornId = String(p.inbornId || "");
    const innateId = String(p.innateId || "");
    if (!inbornIds.has(inbornId)) throw Error(`${name} 的先天天赋不在现有天赋池里。`);
    if (!innateIds.has(innateId)) throw Error(`${name} 的神赐天赋不在现有天赋池里。`);
    const c = JSON.parse(JSON.stringify(tmpl));
    c.id = id; c.name = name; c.card_version = "1.0.0";
    c.attributes = attrs;
    c.personality = String(p.personality ?? tmpl.personality ?? "").slice(0, 400) || tmpl.personality;
    c.speech_style = String(p.speech_style ?? tmpl.speech_style ?? "").slice(0, 200) || tmpl.speech_style;
    c.background = tmpl.background || ""; c.motivation = tmpl.motivation || c.motivation || "";
    c.values = tmpl.values || []; c.current_goal = tmpl.current_goal || "";
    c.risk_preference = tmpl.risk_preference || ""; c.trust_tendency = tmpl.trust_tendency || "";
    c.boundaries = (tmpl.boundaries || []).map((b, j) => ({ ...b, boundary_id: `${id}-B${String(j + 1).padStart(2, "0")}` }));
    c.memories = []; c.relationships = {}; c.cognition = []; c.personal_points = 0; c.alive = true;
    c.skills = tmpl.skills || {}; c.equipment = tmpl.equipment || []; c.bloodline = tmpl.bloodline ?? null;
    c.status = tmpl.status || { hp: 10, max_hp: 10, conditions: [] };
    newChars.push(c);
    startersInborn[id] = inbornId; startersInnate[id] = innateId;
    const avatar = typeof p.avatar === "string" && (AVATARS.some(a => a[0] === p.avatar) || p.avatar.startsWith("data:image/")) ? p.avatar : AVATARS[i % AVATARS.length][0];
    if (avatar.startsWith("data:") && avatar.length > 1_200_000) throw Error(`${name} 的上传头像太大，请换一张小图。`);
    metaPeople.push({ id, templateId: tmpl.id, name, attributes: attrs, personality: c.personality, speech_style: c.speech_style, inbornId, innateId, avatar });
    // Only include configured players; absent role -> local script fallback in RoutedAiSource.
    if (p.api && p.api.provider && p.api.provider !== "local") {
      const old = oldPlayers[id] || {};
      const base_url = String(p.api.base_url || "").trim().replace(/\/+$/, "");
      const model = String(p.api.model || "").trim();
      let api_key = String(p.api.api_key || "").trim();
      if (!api_key && old.api_key && (old.base_url || "").replace(/\/+$/, "") === base_url) api_key = old.api_key;
      if (!base_url || !model) throw Error(`${name} 的 API 地址或模型未填完整。`);
      if (!api_key && !/^https?:\/\/(127\.0\.0\.1|localhost)(:|\/|$)/i.test(base_url)) throw Error(`${name} 的 API Key 为空；可以填 Key，或把这一位改回本地策略。`);
      nextAi.players[id] = { base_url, model, api_key };
      nextAi._saved.players[id] = rememberCred(nextAi._saved.players[id] || [], { provider: p.api.provider, base_url, model, api_key });
    }
  }
  // KP / narrator is independent from all player providers.
  if (body.kp && body.kp.provider && body.kp.provider !== "local") {
    const old = oldAi.kp || {};
    const base_url = String(body.kp.base_url || "").trim().replace(/\/+$/, "");
    const model = String(body.kp.model || "").trim();
    let api_key = String(body.kp.api_key || "").trim();
    if (!api_key && old.api_key && (old.base_url || "").replace(/\/+$/, "") === base_url) api_key = old.api_key;
    if (!base_url || !model) throw Error("旁白 API 地址或模型未填完整。");
    if (!api_key && !/^https?:\/\/(127\.0\.0\.1|localhost)(:|\/|$)/i.test(base_url)) throw Error("旁白 API Key 为空；可以填 Key，或把旁白改回本地剧本。");
    nextAi.kp = { base_url, model, api_key };
    nextAi._saved.kp = rememberCred(nextAi._saved.kp, { provider: body.kp.provider, base_url, model, api_key });
  } else nextAi.kp = null;

  fs.mkdirSync(charsDir, { recursive: true });
  for (const f of fs.readdirSync(charsDir)) if (f.endsWith(".json")) fs.unlinkSync(path.join(charsDir, f));
  for (const c of newChars) fs.writeFileSync(path.join(charsDir, c.id + ".json"), JSON.stringify(c, null, 2), "utf8");
  inbornFile.starters = startersInborn;
  innateFile.starters = startersInnate;
  fs.writeFileSync(path.join(root, "data", "talents", "inborn.json"), JSON.stringify(inbornFile, null, 2), "utf8");
  fs.writeFileSync(path.join(root, "data", "talents", "innate.json"), JSON.stringify(innateFile, null, 2), "utf8");
  // The 本地版 never touches Sol's saved per-character API config.
  if (!localOnly) {
    fs.mkdirSync(path.dirname(aiConfigPath), { recursive: true });
    fs.writeFileSync(aiConfigPath, JSON.stringify(nextAi, null, 2), "utf8");
  }
  fs.writeFileSync(metaPath, JSON.stringify({ version: 1, people: metaPeople }, null, 2), "utf8");
  return { ok: true, count: newChars.length, aiConfigured: localOnly ? 0 : Object.keys(nextAi.players).length + (nextAi.kp ? 1 : 0) };
}

// One tiny, real chat-completions request. This verifies URL + key + model
// rather than merely saying "a config exists". It works before the team is
// saved; if the key is left blank on a saved config, reuse the stored key.
export async function testProvider(body, aiConfigPath) {
  const base = String(body?.base_url || "").trim().replace(/\/+$/, "");
  const model = String(body?.model || "").trim();
  let key = String(body?.api_key || "").trim();
  if (!base) return { ok: false, message: "请先填接口地址 BASE URL" };
  if (!model) return { ok: false, message: "请先填模型 ID" };
  if (!key && body?.keyRef) {
    const old = readJson(aiConfigPath, {});
    const saved = body.keyRef === "kp" ? old.kp : old.players?.[body.keyRef];
    if (saved && String(saved.base_url || "").trim().replace(/\/+$/, "") === base) key = String(saved.api_key || "").trim();
  }
  if (!key && !/^https?:\/\/(127\.0\.0\.1|localhost)(:|\/|$)/i.test(base)) {
    return { ok: false, message: "还没填 API Key" };
  }
  const started = Date.now();
  try {
    const headers = { "Content-Type": "application/json" };
    if (key) headers.Authorization = "Bearer " + key;
    const res = await fetch(base + "/chat/completions", {
      method: "POST", headers,
      body: JSON.stringify({ model, messages: [{ role: "user", content: "Connection test. Reply with OK." }], max_tokens: 8, temperature: 0, stream: false }),
      signal: AbortSignal.timeout(20000),
    });
    const text = await res.text();
    let data = null;
    try { data = JSON.parse(text); } catch {}
    const seconds = ((Date.now() - started) / 1000).toFixed(1);
    if (!res.ok) {
      const detail = String(data?.error?.message || data?.message || text.replace(/\s+/g, " ").trim()).slice(0, 220);
      return { ok: false, message: "HTTP " + res.status + (detail ? "：" + detail : "") };
    }
    if (data && Array.isArray(data.choices) && data.choices.length) {
      const reply = String(data.choices[0]?.message?.content || "").trim().slice(0, 40);
      return { ok: true, message: "连接成功（" + seconds + " 秒）· 模型 " + (data.model || model) + (reply ? " · 回复 " + reply : "") };
    }
    return { ok: false, message: "返回不是 chat/completions 格式，请检查 Base URL 是否应该以 /v1 结尾" };
  } catch (error) {
    const raw = String(error?.message || error);
    const due = error?.name === "TimeoutError" || raw.includes("aborted") || raw.includes("timeout");
    return { ok: false, message: due ? "连接超时（20 秒）" : "连接失败：" + (error?.cause?.message || raw).slice(0, 240) };
  }
}

export function renderSetupPage(homePath = "/", localOnly = false) {
  return `<!doctype html>
<html lang="zh-CN"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>主神空间 · 开局编队</title>
<style>
:root{--bg:#090e17;--p:#121c2b;--p2:#172436;--line:#2b3d53;--gold:#e8bd78;--muted:#99a9bc;--text:#f1e8d8;--ok:#8edcb3;--bad:#ffae9f}
*{box-sizing:border-box}body{margin:0;background:radial-gradient(900px 460px at 80% -6%,rgba(232,189,120,.15),transparent 60%),#090e17;color:var(--text);font-family:"Microsoft YaHei","Noto Sans SC",system-ui,sans-serif}
main{width:min(1160px,100%);margin:auto;padding:28px 20px 60px}a{color:var(--gold)}.top{display:flex;justify-content:space-between;align-items:center;gap:10px}.brand{letter-spacing:2px;color:#b79562;font-size:12px}.back{color:var(--muted);text-decoration:none;font-size:13px}
h1{font-family:"KaiTi","STKaiti",serif;font-weight:500;font-size:42px;color:var(--gold);margin:16px 0 6px;letter-spacing:2px}.lead{margin:0 0 18px;color:var(--muted);line-height:1.75}
.bar{display:flex;align-items:center;flex-wrap:wrap;gap:10px;background:#101927;border:1px solid var(--line);border-radius:12px;padding:12px 15px;position:sticky;top:0;z-index:5}
.bar .count{display:flex;align-items:center;gap:8px;font-size:14px}.num{font-size:22px;color:var(--gold);min-width:32px;text-align:center}.step{width:32px;height:32px;border-radius:50%;border:1px solid var(--line);background:#172436;color:var(--text);font-size:20px;line-height:1;cursor:pointer}.step:hover{border-color:var(--gold);color:var(--gold)}
.btn{font:inherit;border-radius:8px;border:1px solid var(--line);background:#152132;color:var(--text);padding:8px 13px;cursor:pointer;font-size:13px}.btn:hover{border-color:var(--gold)}.btn.gold{background:linear-gradient(180deg,#f1cd8f,#d59a50);color:#21160a;border-color:#e8bd78;font-weight:700}.btn.small{padding:5px 9px;font-size:12px}.grow{flex:1}
.grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:13px;margin-top:16px}.card{background:linear-gradient(180deg,rgba(24,36,53,.97),rgba(15,25,39,.98));border:1px solid var(--line);border-radius:14px;padding:16px;position:relative;overflow:hidden}.card:before{content:"";position:absolute;left:0;top:0;bottom:0;width:2px;background:var(--gold);opacity:.65}
.chead{display:flex;align-items:center;gap:10px;margin-bottom:12px}.idtag{font-size:11px;color:var(--gold);letter-spacing:1px}.avatar{width:72px;height:72px;border-radius:16px;border:1px solid #3d4d61;object-fit:cover;background:#101927;flex:none}
.name{flex:1;min-width:0}.name input{width:100%;font-size:20px;background:transparent;border:1px solid transparent;border-bottom:1px solid var(--line);color:var(--text);padding:2px 0;font-family:inherit}.name input:focus{outline:0;border-color:var(--gold)}
.avrow{display:flex;flex-wrap:wrap;gap:4px;margin:8px 0 14px}.av{width:30px;height:30px;border-radius:8px;border:2px solid transparent;padding:0;background:#101927;cursor:pointer;overflow:hidden}.av img{width:100%;height:100%;object-fit:cover;display:block}.av.on{border-color:var(--gold)}.upload{font-size:11px;padding:4px 7px}.upload input{display:none}
.sect{margin:9px 0}.sect .label{font-size:12px;color:var(--gold);margin-bottom:5px;letter-spacing:.5px}.tiny{font-size:11px;color:var(--muted);line-height:1.65}
.attr{display:grid;grid-template-columns:repeat(4,1fr);gap:6px}.attr label{font-size:11px;color:var(--muted);display:block}.attr input{width:100%;font:inherit;font-size:15px;text-align:center;background:#0c1521;border:1px solid var(--line);border-radius:6px;color:var(--text);padding:5px 2px}
textarea,select,input[type=text],input[type=password],input[type=url]{font:inherit;font-size:13px;background:#0c1521;border:1px solid var(--line);border-radius:6px;color:var(--text);padding:6px 8px;width:100%}textarea{resize:vertical;min-height:44px}select:focus,textarea:focus,input:focus{outline:0;border-color:var(--gold)}
.two{display:grid;grid-template-columns:1fr 1fr;gap:8px}.api{margin-top:12px;border-top:1px dashed var(--line);padding-top:10px}.api summary{cursor:pointer;color:var(--gold);font-size:13px}.api summary b{font-weight:500;color:var(--muted);font-size:11px;margin-left:8px}.apifields{margin-top:10px}.apifields .field{margin-bottom:7px}.apifields .label{font-size:11px;color:var(--muted);margin-bottom:3px}.apiline{display:flex;gap:6px}.savedline{margin:8px 0;display:flex;align-items:center;gap:8px}.savedline select{flex:1}.testline{margin-top:8px;display:flex;align-items:center;gap:8px;flex-wrap:wrap}.testout{font-size:12px;color:var(--muted);line-height:1.5}.testout.ok{color:var(--ok)}.testout.bad{color:var(--bad)}
.kp{margin-top:20px;border:1px solid var(--line);border-radius:14px;background:linear-gradient(180deg,#172131,#101826);padding:18px}.kp h2{margin:0 0 3px;color:var(--gold);font-size:22px;font-family:"KaiTi","STKaiti",serif;font-weight:500}.kp .lead{margin:0 0 14px;font-size:12px}
.footer{display:flex;align-items:center;gap:12px;justify-content:flex-end;margin-top:20px;flex-wrap:wrap}.status{flex:1;min-height:22px;font-size:13px;color:var(--muted)}.status.ok{color:var(--ok)}.status.bad{color:var(--bad)}
.note{margin:10px 0;padding:10px 12px;background:rgba(232,189,120,.07);border:1px solid #4b3d29;border-radius:7px;font-size:12px;color:#cdbd9f;line-height:1.7}
@media(max-width:760px){.grid{grid-template-columns:1fr}.bar{position:static}h1{font-size:35px}}
.local-only #kpBox,.local-only details.api{display:none!important}
</style></head><body><main>
<div class="top"><a class="back" href="${homePath}">← 返回游戏</a><span class="brand">MAIN GOD SPACE · 开局编队</span></div>
<h1>先选几个人，再捏人</h1><p class="lead">选的人数就是这一局的人数。每个人都可以单独重新随机，也可以自己改名字、四维、性格和天赋。<br>不配 API 的人使用本地策略；配了的人用各自的一家 API。旁白与环境单独配。</p>
<div class="bar"><div class="count"><span>这一局</span><button class="step" type="button" id="minus" title="少一人">−</button><span class="num" id="count">2</span><span>人</span><button class="step" type="button" id="plus" title="多一人">＋</button></div><button class="btn small" type="button" id="genAll">重新随机全部</button><span class="grow"></span><span class="tiny">最多 32 人 · 每个人独立</span></div>
<div id="note" class="note" hidden></div>
<div class="grid" id="cards"></div>
<section class="kp" id="kpBox"><h2>旁白 / 环境</h2><p class="lead">这里单独给旁白配 API。不配置 = 使用剧本自带旁白与本地演出，不影响上面任何队员。</p><div id="kpFields"></div></section>
<div class="footer"><div class="status" id="status" role="status">正在读取本机天赋池…</div><button class="btn gold" type="button" id="save">保存队伍并进入游戏 →</button></div>
<p class="tiny">保存会替换当前角色名册，并写入这局每名队员的 API 配置；密钥只写本机 <code>%APPDATA%\\MainGodSpaceWebTrial\\ai_config.json</code>，不会上传 GitHub。</p>
</main>
<script>
(function(){
const PROVS=${JSON.stringify(PROVIDERS)};
const AV=${JSON.stringify(AVATARS.map(a => ({id:a[0],label:a[3]})))};
const NAMES=["沈九","大孟","阿岚","程诺","韩昼","陆见","江雪","周砚","白露","闻舟","苏青","顾南","温辞","季川","叶迟","秦照","许宁","林遥","程砚","宋岚","杜衡","谢临","乔安","夏至","余笙","简言","方遒","洛尘","唐澄","宁远","阮秋","贺深"];
const state={count:2,people:[],kp:{provider:'local',base_url:'',model:'',api_key:'',has_key:false},options:null,saved:{players:{},kp:[]}};
const LOCAL_ONLY=${localOnly ? "true" : "false"};
const $=id=>document.getElementById(id);
const esc=s=>String(s??'').replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;');
function pick(a){return a[Math.floor(Math.random()*a.length)]}
function attr(){return 1+Math.floor(Math.random()*5)}
function avSrc(a){ if(!a) return '/api/setup/avatar/1'; if(a.startsWith('data:image/')) return a; return '/api/setup/avatar/'+a.slice(1); }
function newPerson(){
 const o=state.options, t=pick(o.templates);
 return {id:'R'+String(state.people.length+1).padStart(2,'0'), templateId:t.id, name:pick(NAMES), attributes:{体魄:attr(),观察:attr(),交际:attr(),意志:attr()}, personality:t.personality, speech_style:t.speech_style, inbornId:pick(o.inborn).id, innateId:pick(o.innate).id, avatar:pick(AV).id, api:{provider:'local',base_url:'',model:'',api_key:'',has_key:false}};
}
function renumber(){state.people.forEach((p,i)=>p.id='R'+String(i+1).padStart(2,'0'))}
function setCount(n){n=Math.max(1,Math.min(32,n)); if(n===state.people.length){$('count').textContent=n;return;} while(state.people.length<n) state.people.push(newPerson()); state.people.length=n; state.count=n; renumber(); render();}
function applyPreset(api, providerId){ const p=PROVS.find(x=>x.id===providerId); api.provider=providerId; if(p){api.base_url=p.base_url;api.model=p.model;} else if(providerId==='custom'){api.base_url=api.base_url||'';api.model=api.model||'';} api.api_key=''; api.has_key=false; }
function fieldsHtml(api,prefix){ const on=api.provider!=='local'; const di=prefix[0]==='p'?' data-i="'+prefix.slice(1)+'"':''; const savedList=prefix==='kp'?(state.saved.kp||[]):(((state.saved.players||{})[state.people[Number(prefix.slice(1))]?.id])||[]); const savedHtml=savedList.length?'<div class="savedline"><span class="tiny">已保存配置</span><select data-role="'+prefix+'-saved"'+di+'><option value="">— 选择已保存的配置（自动填入）—</option>'+savedList.map((s,si)=>'<option value="'+si+'">'+esc(s.label||((s.model||'')+' · '+(s.api_key||'').slice(-4)))+'</option>').join('')+'</select></div>':''; let opts='<option value="local">本地策略（不接 API）</option>'+PROVS.map(p=>'<option value="'+p.id+'"'+((api.provider||'custom')===p.id?' selected':'')+'>'+esc(p.name)+'</option>').join(''); return '<select data-role="'+prefix+'-provider"'+di+'>'+opts+'</select>'+savedHtml+'<div class="apifields" >'+
 '<div class="field"><div class="label">接口地址 BASE URL</div><input type="url" data-role="'+prefix+'-base"'+di+' value="'+esc(api.base_url)+'" placeholder="https://api.deepseek.com/v1"></div>'+
 '<div class="field"><div class="label">模型 ID</div><input type="text" data-role="'+prefix+'-model"'+di+' value="'+esc(api.model)+'" placeholder="deepseek-chat"></div>'+
 '<div class="field"><div class="label">API Key '+(api.has_key?'（已保存，自动填入）':'')+'</div><input type="password" data-role="'+prefix+'-key"'+di+' value="'+esc(api.api_key||'')+'" placeholder="sk-…（Ollama 可留空）"></div><div class="testline">'+(on?'<button type="button" class="btn small" data-action="test-api" data-prefix="'+prefix+'">测试连接</button><span class="testout" data-out="'+prefix+'"></span>':'<span class="tiny">本地策略，不需要测试</span>')+'</div></div>'; }
function personHtml(p,i){ let avs=AV.map(a=>'<button class="av'+(p.avatar===a.id?' on':'')+'" type="button" data-action="avatar" data-i="'+i+'" data-av="'+a.id+'" title="'+esc(a.label)+'"><img src="/api/setup/avatar/'+a.id.slice(1)+'" alt=""></button>').join(''); const inb=state.options.inborn.map(t=>'<option value="'+esc(t.id)+'"'+(p.inbornId===t.id?' selected':'')+'>'+esc(t.name)+' — '+esc(t.description)+'</option>').join(''); const inn=state.options.innate.map(t=>'<option value="'+esc(t.id)+'"'+(p.innateId===t.id?' selected':'')+'>'+esc(t.name)+' — '+esc(t.description)+'</option>').join('');
 return '<article class="card" data-card="'+i+'"><div class="chead"><span class="idtag">'+p.id+'</span><img class="avatar" src="'+avSrc(p.avatar)+'" alt="头像"><div class="name"><input data-role="name" data-i="'+i+'" value="'+esc(p.name)+'" maxlength="24" aria-label="名字"><div class="tiny">这是第 '+(i+1)+' 位队员</div></div><button class="btn small" type="button" data-action="reroll" data-i="'+i+'">重新随机</button></div>'+
 '<div class="avrow">'+avs+'<label class="btn small upload">上传头像<input type="file" accept="image/*" data-action="upload" data-i="'+i+'"></label></div>'+
 '<div class="sect"><div class="label">四维 1–5</div><div class="attr">'+['体魄','观察','交际','意志'].map(k=>'<label>'+k+'<input type="number" min="1" max="5" step="1" data-attr="'+k+'" data-i="'+i+'" value="'+p.attributes[k]+'"></label>').join('')+'</div></div>'+
 '<div class="sect"><div class="label">性格</div><textarea data-role="personality" data-i="'+i+'" maxlength="400">'+esc(p.personality)+'</textarea></div>'+
 '<div class="sect"><div class="label">说话风格</div><input type="text" data-role="speech" data-i="'+i+'" value="'+esc(p.speech_style)+'"></div>'+
 '<div class="sect"><div class="label">先天天赋（现有天赋池）</div><select data-role="inborn" data-i="'+i+'">'+inb+'</select></div>'+
 '<div class="sect"><div class="label">神赐天赋（现有天赋池）</div><select data-role="innate" data-i="'+i+'">'+inn+'</select></div>'+
 '<details class="api'+(p.api.provider!=='local'?' on':'')+'"'+(p.api.provider!=='local'?' open':'')+'><summary>AI 接入（点击展开设置）：<b>'+(p.api.provider==='local'?'本地策略':esc((PROVS.find(x=>x.id===p.api.provider)||{}).name||'API'))+'</b></summary><div class="apifields">'+fieldsHtml(p.api,'p'+i)+'</div></details></article>';
}
function render(){ $('count').textContent=state.people.length; $('cards').innerHTML=state.people.map(personHtml).join(''); $('kpFields').innerHTML=fieldsHtml(state.kp,'kp'); }
function loadOptions(d){ state.options=d; const ai=d.ai||{players:{},kp:null}; state.saved=(ai.saved&&typeof ai.saved==='object')?{players:ai.saved.players||{},kp:Array.isArray(ai.saved.kp)?ai.saved.kp:[]}:{players:{},kp:[]}; if(d.people&&d.people.length){ state.people=d.people.slice(0,32).map(p=>({...p, attributes:{...p.attributes}, api:{...(ai.players[p.id]||{provider:'local',base_url:'',model:'',api_key:'',has_key:false})}})); } else { state.people=[]; for(let i=0;i<2;i++) state.people.push(newPerson()); state.people=state.people.map(p=>ai.players&&ai.players[p.id]?{...p, api:{...ai.players[p.id], has_key:!!ai.players[p.id].api_key}}:p); } if(ai.kp) state.kp={...ai.kp}; render(); }
function readFileToAvatar(file,i){ if(!file) return; if(!file.type.startsWith('image/')){setStatus('只能上传图片文件。','bad');return} if(file.size>12*1024*1024){setStatus('图片太大，请选 12MB 以内的图片。','bad');return} const fr=new FileReader(); fr.onload=()=>{const img=new Image(); img.onload=()=>{const c=document.createElement('canvas'); c.width=160;c.height=160; const x=Math.min(img.width,img.height); c.getContext('2d').drawImage(img,(img.width-x)/2,(img.height-x)/2,x,x,0,0,160,160); state.people[i].avatar=c.toDataURL('image/jpeg',.85); render(); setStatus('头像已设置（保存后生效）。','ok');}; img.onerror=()=>setStatus('这张图片无法读取。','bad'); img.src=fr.result;}; fr.readAsDataURL(file); }
function setStatus(t,k){$('status').textContent=t;$('status').className='status '+(k||'')}
$('minus').onclick=()=>setCount(state.people.length-1); $('plus').onclick=()=>setCount(state.people.length+1);
$('genAll').onclick=()=>{ while(state.people.length<2)state.people.push(newPerson()); for(let i=0;i<state.people.length;i++){const keep=state.people[i].api; const p=newPerson(); p.api=keep; state.people[i]=p;} renumber(); render(); };
$('cards').addEventListener('input',e=>{const el=e.target; const i=Number(el.dataset.i); if(!Number.isInteger(i)||!state.people[i])return; const p=state.people[i]; const role=el.dataset.role;
 if(el.dataset.attr){ let v=Number(el.value); if(!Number.isFinite(v))return; p.attributes[el.dataset.attr]=Math.max(1,Math.min(5,Math.round(v))); return; }
 if(role==='name')p.name=el.value; else if(role==='personality')p.personality=el.value; else if(role==='speech')p.speech_style=el.value; else if(role==='inborn')p.inbornId=el.value; else if(role==='innate')p.innateId=el.value;
 else if(role&&role.startsWith('p')&&role.endsWith('-base')) p.api.base_url=el.value; else if(role&&role.startsWith('p')&&role.endsWith('-model')) p.api.model=el.value; else if(role&&role.startsWith('p')&&role.endsWith('-key')) p.api.api_key=el.value;
});
$('cards').addEventListener('change',e=>{const el=e.target; const i=Number(el.dataset.i); const role=el.dataset.role||''; if(el.dataset.action==='upload'){readFileToAvatar(el.files[0],i);el.value='';return} if(role.startsWith('p')&&/^-saved$/.test(role.slice(role.indexOf('-')))){ if(el.value==='')return; const pe=state.people[i]; const sl=((state.saved.players||{})[pe?.id]||[]); const sv=sl[Number(el.value)]; if(sv&&pe){pe.api={...sv,has_key:!!sv.api_key}; render();} return; } if(role.startsWith('p')&&/^-provider$/.test(role.slice(role.indexOf('-')))){ if(!state.people[i])return; applyPreset(state.people[i].api,el.value); render(); return;} });
$('cards').addEventListener('click',e=>{const b=e.target.closest('[data-action]'); if(!b)return; const i=Number(b.dataset.i); if(b.dataset.action==='avatar'){state.people[i].avatar=b.dataset.av; render();return} if(b.dataset.action==='reroll'){const keep=state.people[i].api||{provider:'local'}; const p=newPerson(); p.id=state.people[i].id; p.api=keep; state.people[i]=p; render(); return}});
$('kpFields').addEventListener('input',e=>{const el=e.target; const role=el.dataset.role||''; if(role==='kp-base') state.kp.base_url=el.value; else if(role==='kp-model') state.kp.model=el.value; else if(role==='kp-key') state.kp.api_key=el.value;});
$('kpFields').addEventListener('change',e=>{const el=e.target; if(el.dataset.role==='kp-provider'){applyPreset(state.kp,el.value); $('kpFields').innerHTML=fieldsHtml(state.kp,'kp'); setStatus('');} else if(el.dataset.role==='kp-saved'){ if(el.value==='')return; const sv=(state.saved.kp||[])[Number(el.value)]; if(sv){state.kp={...sv,has_key:!!sv.api_key}; $('kpFields').innerHTML=fieldsHtml(state.kp,'kp'); setStatus('');} }});
document.addEventListener('click',async e=>{ const b=e.target.closest('[data-action]'); if(!b)return; const action=b.dataset.action||''; const prefix=b.dataset.prefix||''; const idx=prefix==='kp'?null:Number(prefix.slice(1)); const out=document.querySelector('.testout[data-out="'+prefix+'"]'); if(action==='dismiss-ai'){ if(out){out.textContent=''; out.className='testout';} return; } if(action==='save-ai'){ if(!out)return; const api=prefix==='kp'?state.kp:(state.people[idx]||{}).api; const role=prefix==='kp'?'kp':((state.people[idx]||{}).id||''); if(!api||!role)return; out.className='testout'; out.textContent='正在保存这组 API 配置…'; try{ const r=await fetch('/api/setup/save-ai',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({role,api})}); const j=await r.json(); if(!j.ok)throw Error(j.message||'保存失败'); api.has_key=!!api.api_key; const d2=await (await fetch('/api/setup/options',{cache:'no-store'})).json(); if(d2&&d2.ok&&d2.ai&&d2.ai.saved)state.saved=d2.ai.saved; render(); setStatus('✓ 已保存这组 API 配置（'+(role==='kp'?'旁白':'该角色')+'已记住 '+j.savedCount+' 组）。下次打开会自动填入，也可从「已保存配置」下拉切换。','ok'); }catch(err){ out.className='testout bad'; out.textContent='✗ 保存配置失败：'+err.message; } return; } if(action!=='test-api'||!out)return; const api=prefix==='kp'?state.kp:(state.people[idx]||{}).api; if(!api||api.provider==='local'){out.className='testout';out.textContent='本地策略，无需测试';return} out.className='testout'; out.textContent='正在请求模型…'; try{ const r=await fetch('/api/setup/test',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({...api,keyRef:prefix==='kp'?'kp':(state.people[idx]||{}).id})}); const j=await r.json(); out.className='testout '+(j.ok?'ok':'bad'); if(j.ok){ out.textContent='✓ '+(j.message||'连接成功')+' — 是否保存这组 API 配置？'; const yes=document.createElement('button'); yes.type='button'; yes.className='btn small'; yes.dataset.action='save-ai'; yes.dataset.prefix=prefix; yes.textContent='保存配置'; const no=document.createElement('button'); no.type='button'; no.className='btn small'; no.dataset.action='dismiss-ai'; no.dataset.prefix=prefix; no.textContent='不保存'; out.append(' ',yes,' ',no); } else out.textContent='✗ '+(j.message||'连接失败'); }catch(err){ out.textContent='✗ 请求测试接口失败：'+err.message; out.className='testout bad'; } });
$('save').onclick=async()=>{ setStatus('正在保存角色和配置…',''); const data={people:state.people.map(p=>({...p,api:{...p.api}})),kp:{...state.kp},localOnly:LOCAL_ONLY}; try{ const r=await fetch('/api/setup/save',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(data)}); const j=await r.json(); if(!j.ok)throw Error(j.message||'保存失败'); const apiNote=LOCAL_ONLY?'（本地版）':(j.aiConfigured?'，AI 接入 '+j.aiConfigured+' 项已保存':'，当前没有配置 API（全员本地）'); setStatus('✓ 已保存 '+j.count+' 名角色'+apiNote+'，正在进入游戏…','ok'); setTimeout(()=>location.href='${homePath}',1200); }catch(err){setStatus('保存失败：'+err.message,'bad')} };
fetch('/api/setup/options',{cache:'no-store'}).then(r=>r.json()).then(d=>{if(!d.ok)throw Error(d.message||'读取失败'); loadOptions(d); if(LOCAL_ONLY){ state.people.forEach(p=>p.api={provider:'local',base_url:'',model:'',api_key:'',has_key:false}); state.kp={provider:'local',base_url:'',model:'',api_key:'',has_key:false}; render(); document.body.classList.add('local-only'); const n=$('note'); n.hidden=false; n.textContent='本地版：只走本地策略，不调用 API；要给每名队员或旁白接 API，请返回入口选择「Sol 版（接 AI）」。'; setStatus('本地版 · 选人数 → 重新随机或自己改 → 保存。',''); } else { const aiN=Object.keys((d.ai&&d.ai.players)||{}).length+((d.ai&&d.ai.kp)?1:0); setStatus(aiN?('已保存 AI 接入 '+aiN+' 项；可逐人点「测试连接」确认，改好后保存。'):'选人数 → 重新随机或自己改 → 每位队员单独配 API（留本地也可以）→ 保存。',''); } }).catch(e=>setStatus('读取失败：'+e.message,'bad'));
})();
</script></body></html>`;
}
