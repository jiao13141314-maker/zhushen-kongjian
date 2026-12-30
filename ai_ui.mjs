// The AI provider settings page served ONLY on 127.0.0.1:5271 by choose.mjs.
// Style follows the game's dark navy / warm gold palette.
export function renderAiPage(providers, configPath) {
  const chips = providers.map(p =>
    `<button type="button" class="chip" data-id="${p.id}" data-base="${p.base_url}" data-model="${p.model}" data-note="${p.note}">${p.name}</button>`
  ).join("");
  return `<!doctype html>
<html lang="zh-CN"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>主神空间 · AI 接入设置</title>
<style>
:root{--bg:#0b0f17;--panel:#131b28;--panel2:#182231;--line:#2c3a4d;--gold:#e8bd78;--gold2:#c89348;--text:#f4ead8;--muted:#9aa8bb;--good:#8bd6ad;--bad:#ffad9f}
*{box-sizing:border-box}html,body{margin:0;background:var(--bg);color:var(--text)}body{font-family:"Microsoft YaHei","Noto Sans SC",system-ui,sans-serif;min-height:100vh;background:radial-gradient(1100px 520px at 78% -8%,rgba(215,158,78,.17),transparent 60%),linear-gradient(180deg,#080b11,#0d131d 55%,#0a0e15)}
main{width:min(880px,100%);margin:0 auto;padding:34px 22px 48px}
a{color:var(--gold)}.topline{display:flex;justify-content:space-between;align-items:center;gap:16px}.back{color:var(--muted);text-decoration:none;font-size:14px}.back:hover{color:var(--gold)}
.brand{font-size:12px;letter-spacing:3px;color:var(--gold2);margin-top:30px}h1{font-family:"KaiTi","STKaiti","Noto Serif SC",serif;font-weight:500;font-size:44px;letter-spacing:3px;color:var(--gold);margin:8px 0 10px;text-shadow:0 0 30px rgba(232,189,120,.18)}
.lead{color:var(--muted);line-height:1.8;margin:0 0 22px}.panel{background:linear-gradient(180deg,rgba(25,35,50,.94),rgba(16,24,36,.96));border:1px solid var(--line);border-radius:14px;padding:24px 24px 20px;box-shadow:0 18px 50px rgba(0,0,0,.28);position:relative;overflow:hidden}
.panel:before{content:"";position:absolute;left:0;top:0;bottom:0;width:2px;background:linear-gradient(180deg,var(--gold),transparent)}.fieldTitle{font-size:13px;color:var(--gold);letter-spacing:.5px;margin:0 0 10px}
.chips{display:flex;flex-wrap:wrap;gap:8px}.chip{font:inherit;font-size:13px;color:var(--text);background:#101822;border:1px solid var(--line);border-radius:999px;padding:7px 13px;cursor:pointer;transition:.15s}
.chip:hover,.chip.on{border-color:var(--gold);color:var(--gold);background:rgba(232,189,120,.09)}
.note{color:var(--muted);font-size:12px;margin:9px 0 22px;min-height:18px}
.field{display:block;margin:0 0 16px}.label{display:flex;justify-content:space-between;font-size:13px;margin-bottom:6px;color:var(--text)}
.label span{font-size:11px;color:var(--muted);letter-spacing:.6px}
input[type=text],input[type=password],input[type=number],input[type=url]{width:100%;border:1px solid var(--line);border-radius:9px;background:#0d1620;color:var(--text);font:inherit;font-size:15px;padding:11px 13px;outline:none}
input:focus{border-color:var(--gold);box-shadow:0 0 0 3px rgba(232,189,120,.1)}input::placeholder{color:#67778c}
.small{color:var(--muted);font-size:12px;margin:5px 0 0;line-height:1.6}
.keyrow{display:flex;gap:8px}.keyrow input{flex:1}.eye{border:1px solid var(--line);background:#101822;color:var(--muted);border-radius:9px;padding:0 14px;font:inherit;font-size:13px;cursor:pointer}.eye:hover{color:var(--gold);border-color:var(--gold)}
.row{display:flex;align-items:center;gap:10px;flex-wrap:wrap;margin-top:6px}.mini{font:inherit;font-size:12px;color:var(--gold);background:transparent;border:1px solid #5b4933;border-radius:7px;padding:6px 11px;cursor:pointer}.mini:hover{border-color:var(--gold);background:rgba(232,189,120,.08)}
details.adv{margin:4px 0 8px;border-top:1px dashed var(--line);padding-top:14px}details.adv summary{cursor:pointer;color:var(--gold);font-size:13px;padding:3px 0 6px}
.grid3{display:grid;grid-template-columns:repeat(3,1fr);gap:12px;margin-top:10px}.grid3 label{margin:0}.grid3 input{font-size:14px;padding:9px 10px}
.actions{display:flex;justify-content:flex-end;align-items:center;gap:10px;margin-top:18px;flex-wrap:wrap}.btn{font:inherit;font-size:15px;border-radius:9px;padding:12px 24px;cursor:pointer;border:1px solid var(--line)}
.btn.ghost{background:#111924;color:var(--text)}.btn.ghost:hover{border-color:var(--gold)}.btn.primary{background:linear-gradient(180deg,#f1cd8f,#d39a50);color:#20150a;border-color:#e8bd78;font-weight:700;box-shadow:0 6px 20px rgba(232,189,120,.15)}.btn.primary:hover{filter:brightness(1.08)}.btn:disabled{opacity:.55;cursor:wait}
.status{min-height:24px;margin-top:12px;font-size:13px;line-height:1.7}.status.ok{color:var(--good)}.status.bad{color:var(--bad)}.status.info{color:var(--muted)}.hint{color:var(--muted);font-size:12px;line-height:1.8;margin:18px 0 0}.hint code{color:#c9d6e8;background:#101a26;border:1px solid var(--line);border-radius:5px;padding:1px 5px;font-size:11px;word-break:break-all}
.help{margin-top:18px;border-top:1px solid var(--line);padding-top:12px;color:var(--muted);font-size:12px;line-height:1.8}.help summary{color:var(--muted);cursor:pointer}.help strong{color:#d8c6a7;font-weight:500}
@media(max-width:650px){h1{font-size:35px}.panel{padding:19px 16px}.grid3{grid-template-columns:1fr}.actions .btn{flex:1}.topline{align-items:flex-start}}
</style></head>
<body><main>
<div class="topline"><a class="back" href="/">← 返回版本选择</a><span class="brand">MAIN GOD SPACE · v0.16.0</span></div>
<div class="brand">SOL 版 · 接 AI</div><h1>AI 接入设置</h1>
<p class="lead">选择一家 OpenAI 兼容服务商，填入接口地址、模型和 API Key。保存后进入 Sol 版：<strong style="color:#e8d4b2;font-weight:500">三名队员分别独立请求模型</strong>，由游戏引擎裁定结果。</p>
<form id="form" autocomplete="off">
<section class="panel">
<div class="fieldTitle">① 服务商</div><div class="chips" id="chips">${chips}</div><div class="note" id="providerNote">点选常用服务商会自动填入接口地址和示例模型，仍可手动修改。</div>

<label class="field" for="base_url"><div class="label">接口地址 <span>BASE URL</span></div>
<input id="base_url" type="url" placeholder="https://api.deepseek.com/v1" spellcheck="false"><div class="small">需要支持 OpenAI Chat Completions（/chat/completions）。一般要保留末尾的 /v1、/v4 等版本路径。</div></label>

<label class="field" for="api_key"><div class="label">API Key <span>只保存在本机</span></div>
<div class="keyrow"><input id="api_key" type="password" placeholder="sk-…" spellcheck="false" autocomplete="new-password"><button class="eye" type="button" id="eye">显示</button></div>
<div class="small" id="keyHint">密钥写入本机用户目录，不会上传 GitHub；请不要截图分享。Ollama 等本机服务可留空。</div></label>

<label class="field" for="model"><div class="label">模型 ID <span>MODEL</span></div>
<input id="model" type="text" placeholder="deepseek-chat" spellcheck="false" list="models"><datalist id="models"></datalist></label>
<div class="row"><button class="mini" type="button" id="fetchModels">读取模型列表</button><span class="small" id="modelMsg" style="margin:0"></span></div>

<details class="adv"><summary>高级设置（可选）</summary><div class="grid3">
<label class="field" for="temperature"><div class="label">温度 <span>0 – 2</span></div><input id="temperature" type="number" min="0" max="2" step="0.05" value="0.55"></label>
<label class="field" for="max_tokens"><div class="label">最大输出 tokens</div><input id="max_tokens" type="number" min="64" max="8192" step="1" value="1800"></label>
<label class="field" for="timeout_seconds"><div class="label">单次超时（秒）</div><input id="timeout_seconds" type="number" min="10" max="300" step="1" value="60"></label>
</div><p class="small">默认值即可。角色回复必须是一个 JSON 对象；温度过高或 token 太少可能让 JSON 不完整。</p></details>
</section>
<div class="actions"><button class="btn ghost" type="button" id="test">测试连接</button><button class="btn primary" type="submit" id="save">保存并进入 Sol 版 →</button></div>
<div class="status info" id="status" role="status"></div>
<p class="hint">配置仅由本机选择页保存到 <code>${escapeHtml(configPath)}</code>，通过 127.0.0.1 调用服务商，不经过本游戏作者的服务器。<br>进入 Sol 后，当前角色的游戏视角和对话会发给所选服务商；请勿在角色资料里填写真实个人隐私。模型收费与额度以服务商为准。</p>
<details class="help"><summary>不知道填什么？</summary><p><strong>第一步</strong> 选服务商（如 DeepSeek、OpenAI 或 Ollama），打开该服务商的 API 控制台创建 Key。<strong>第二步</strong> 把 Key 贴到上面的 API Key 栏，模型可点「读取模型列表」选择。第三方中转通常也兼容，选择「自定义」并填它们给的 Base URL、模型和 Key。<strong>第三步</strong> 点「测试连接」，再「保存并进入 Sol 版」。<br>本地版不需要这里的配置，完全离线运行。</p></details>
</form></main>
<script>
(function(){
 var providers = ['deepseek','openai','openrouter','moonshot','siliconflow','qwen','zhipu','ollama','custom'];
 var el = function(id){return document.getElementById(id)};
 var statusEl = el('status'); var saved = null;
 function setStatus(text,kind){ statusEl.textContent = text; statusEl.className = 'status ' + (kind||'info'); }
 function fill(c){
   if(!c) return;
   el('base_url').value = c.base_url || ''; el('model').value = c.model || '';
   el('temperature').value = c.temperature == null ? 0.55 : c.temperature;
   el('max_tokens').value = c.max_tokens == null ? 1800 : c.max_tokens;
   el('timeout_seconds').value = c.timeout_seconds == null ? 60 : c.timeout_seconds;
   el('api_key').value = ''; el('api_key').placeholder = c.has_key ? '已保存，留空保持不变' : 'sk-…';
   setProvider(c.provider || 'custom'); updateNote();
 }
 function setProvider(id){ var found=false; document.querySelectorAll('.chip').forEach(function(b){var on=b.dataset.id===id;b.classList.toggle('on',on);found=found||on}); if(!found) document.querySelectorAll('.chip').forEach(function(b){b.classList.toggle('on',b.dataset.id==='custom')}) }
 function updateNote(){ var b=document.querySelector('.chip.on'); el('providerNote').textContent = b ? (b.dataset.note || '') : ''; }
 var presetMap = {}; document.querySelectorAll('.chip').forEach(function(b){presetMap[b.dataset.id]={base:b.dataset.base,model:b.dataset.model}; b.addEventListener('click',function(){ setProvider(b.dataset.id); el('base_url').value=b.dataset.base; el('model').value=b.dataset.model; updateNote(); if(b.dataset.id==='ollama') setStatus('Ollama 使用本机模型，不需要 API Key（只要本机服务已启动）。','info'); }) });
 function payload(){ return {provider:(document.querySelector('.chip.on')||{}).dataset ? document.querySelector('.chip.on').dataset.id : 'custom', base_url:el('base_url').value.trim(), model:el('model').value.trim(), api_key:el('api_key').value, temperature:el('temperature').value, max_tokens:el('max_tokens').value, timeout_seconds:el('timeout_seconds').value }; }
 function busy(on){ el('test').disabled=on; el('save').disabled=on; el('fetchModels').disabled=on; }
 function post(url,data){ return fetch(url,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(data),cache:'no-store'}).then(function(r){return r.json().catch(function(){return {ok:false,message:'本地服务返回了异常响应。'}})}) }
 el('eye').addEventListener('click',function(){ var i=el('api_key'); var show=i.type==='password'; i.type=show?'text':'password'; el('eye').textContent=show?'隐藏':'显示'; });
 el('fetchModels').addEventListener('click',function(){ busy(true); setStatus('正在读取模型列表…','info'); post('/api/ai-models',payload()).then(function(d){ if(!d.ok){setStatus(d.message||'读取失败','bad');return} var dl=el('models'); dl.innerHTML=''; d.models.forEach(function(id){var o=document.createElement('option');o.value=id;dl.appendChild(o)}); setStatus('读取到 '+d.models.length+' 个模型，可在输入框下拉选择。','ok'); }).catch(function(e){setStatus('读取模型失败：'+e.message,'bad')}).finally(function(){busy(false)}); });
 el('test').addEventListener('click',function(){ busy(true); setStatus('正在测试连接…','info'); post('/api/ai-test',payload()).then(function(d){ setStatus((d.ok?'✓ ':'✗ ')+(d.message||(d.ok?'连接成功':'连接失败')),d.ok?'ok':'bad'); }).catch(function(e){setStatus('测试连接失败：'+e.message,'bad')}).finally(function(){busy(false)}); });
 el('form').addEventListener('submit',function(ev){ ev.preventDefault(); busy(true); setStatus('正在保存配置…','info'); post('/api/ai-config',payload()).then(function(d){ if(!d.ok){setStatus(d.message||'保存失败','bad');return} setStatus('✓ 已保存，本机配置只在 127.0.0.1。正在启动 Sol 版…','ok'); setTimeout(function(){ location.href = '/sol'; },250); }).catch(function(e){setStatus('保存失败：'+e.message,'bad')}).finally(function(){busy(false)}); });
 fetch('/api/ai-config',{cache:'no-store'}).then(function(r){return r.json()}).then(function(d){ saved=d; if(d.config){fill(d.config); setStatus(d.config.has_key?'已加载保存的配置。API Key 不会显示；留空表示保持不变。':'已加载配置，请填写 API Key。','info');} else { setProvider('deepseek'); document.querySelector('.chip[data-id="deepseek"]').click(); setStatus('还没有保存 AI 配置。填写后点「测试连接」或「保存并进入 Sol 版」。','info'); } }).catch(function(){ setStatus('读取本机配置失败，请刷新重试。','bad'); });
})();
</script></body></html>`;
}

function escapeHtml(value) {
  return String(value).replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;");
}
