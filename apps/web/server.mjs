// Same-origin, local only. Only compiled front-end assets are served.
// Rules, archives, private roles and decisions remain in the Rust session.
import http from "node:http";
import { spawn, execFile } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import os from "node:os";
import readline from "node:readline";
import { fileURLToPath } from "node:url";
import { getSetupOptions, saveSetup, testProvider, saveProviderConfig, renderSetupPage, avatarSvg } from "./party_setup.mjs";

const root=path.resolve(process.env.MGS_WEB_ROOT || path.dirname(fileURLToPath(import.meta.url)));
const cliff=fs.existsSync(path.join(root,"cliff11.json"));
const oath=fs.existsSync(path.join(root,"oath10.json"));
const hunt=fs.existsSync(path.join(root,"night09.json"));
const survival=hunt&&JSON.parse(fs.readFileSync(path.join(root,"night09.json"),"utf8")).revision==="survival";
const episode=hunt||fs.existsSync(path.join(root,"night07.json"));
const edition=cliff?"11":oath?"10":hunt?"09":episode?"07":"06.1";
const addr="127.0.0.1";
// Only an explicit launcher can opt into role calls. The regular launcher
// always stays offline even if the parent process uses a model.
const sol=process.argv.slice(2).includes("--sol");
const revised=!hunt && episode && sol && JSON.parse(fs.readFileSync(path.join(root,"night07.json"),"utf8")).revision==="sol-r1";
if(sol && process.env.MGS_OFFLINE==="1") throw new Error("当前已强制离线，Sol 未启动。");
const port=Number(process.env.MGS_WEB_PORT || (cliff?(sol?5260:5261):oath?(sol?5250:5251):survival?(sol?5242:5243):hunt?(sol?5241:5240):revised?5233:episode?(sol?5231:5230):(sol?5210:5209)));
const host=addr+":"+port, origin="http://"+host;
const save=path.resolve(process.env.MGS_WEB_SAVE_DIR || path.join(process.env.APPDATA || os.tmpdir(),"MainGodSpaceWebTrial",cliff?(sol?"save11-cliff-sol":"save11-cliff"):oath?(sol?"save10-oath-sol":"save10-oath"):survival?(sol?"save09-survival-sol":"save09-survival"):hunt?(sol?"save09-sol":"save09"):revised?"save07-sol-r1":episode?(sol?"save07-sol":"save07"):sol?"save061-sol":"save061"));
const binary=path.join(root,process.platform==="win32"?"web_session.exe":"web_session");
const aiConfigPath=path.join(process.env.APPDATA || os.tmpdir(),"MainGodSpaceWebTrial","ai_config.json");
const rosterMetaPath=path.join(path.dirname(aiConfigPath),"roster_meta.json");
const homePath=cliff?"/cliff":oath?"/oath":"/";
const appVersion="v0.16.1";
const dist=path.join(root,"dist");
const index=fs.readFileSync(path.join(dist,"index.html"),"utf8")
 .replace("<head>",'<head>'+(survival?'<meta name="mgs-revision" content="survival">':revised?'<meta name="mgs-revision" content="sol-r1">':'')+'<meta name="mgs-edition" content="'+appVersion+'"><meta name="mgs-platform" content="local-web"><meta name="mgs-roles" content="'+(sol?"codex-sol":"local")+'">')
 .replace(/<title>.*?<\/title>/,'<title>主神空间 · 网页试玩版 '+appVersion+(sol?' · Sol':' · 本地')+'</title>');
const setupLink='<div style="position:fixed;right:16px;bottom:16px;z-index:99999;display:flex;gap:8px;align-items:center"><a href="/setup" style="padding:9px 14px;border-radius:10px;border:1px solid #d9a85e;background:#121c2b;color:#e8bd78;text-decoration:none;font:14px Microsoft YaHei,sans-serif;box-shadow:0 4px 16px #0008">⚙ AI 与编队设置</a></div>';
const pageHtml=index.replace("</body>",setupLink+"</body>");
const files=new Map();
const mime={".mp3":"audio/mpeg",".js":"text/javascript; charset=utf-8",".css":"text/css; charset=utf-8",".webp":"image/webp",".svg":"image/svg+xml",".png":"image/png",".jpg":"image/jpeg",".woff2":"font/woff2"};
for(const entry of fs.readdirSync(path.join(dist,"assets"),{withFileTypes:true})){
 const type=mime[path.extname(entry.name)];
 if(entry.isFile() && type) files.set("/assets/"+encodeURIComponent(entry.name),{type,filename:path.join(dist,"assets",entry.name)});
}
if(!fs.existsSync(binary)||!fs.existsSync(path.join(root,"data","rules.json")))throw new Error("游戏目录不完整，请先解压全部文件。");
let worker, next=0;
const pending=new Map();
function engine(){
 if(worker) return worker;
  const env={...process.env,MGS_DATA_DIR:path.join(root,"data"),MGS_WEB_SAVE_DIR:save};
  // Local entry stays fully offline. Sol entry uses the per-character
  // ai_config.json written by /setup (players + optional KP). A missing
  // member/provider falls back to the local script per role.
  if(sol){
    delete env.MGS_OFFLINE;
    delete env.MGS_ROLE_AI;
    env.MGS_AI_CONFIG=aiConfigPath;
  }else{
    env.MGS_OFFLINE="1";
    delete env.MGS_ROLE_AI;
    delete env.MGS_AI_CONFIG;
  }
  const p=spawn(binary,sol?["--sol"]:[],{cwd:root,windowsHide:true,env,stdio:["pipe","pipe","inherit"]});
 worker=p;
 const line=readline.createInterface({input:p.stdout,crlfDelay:Infinity});
 line.on("line",data=>{
  let reply;
  try {reply=JSON.parse(data)}catch{return}
  const job=pending.get(reply.id);
  if(job && job.child===p) {pending.delete(reply.id);clearTimeout(job.timer);job.done(reply)}
 });
 const disconnected=()=>{
   if(worker===p)worker=null;
   for(const [id,job] of pending) if(job.child===p){
     clearTimeout(job.timer);job.done({error:"游戏会话已停止，请重新打开网页读取自动档。"});pending.delete(id)
   }
 };
 p.on("error",disconnected); p.on("exit",disconnected);p.stdin.on("error",disconnected);
 return p;
}
function call({method,args}){
 return new Promise(done=>{
   const child=engine(),id=++next;
   const timer=setTimeout(()=>{pending.delete(id);done({error:"等待本机引擎超时，请先核对自动进度。"})},80000);
   pending.set(id,{done,timer,child});
   child.stdin.write(JSON.stringify({id,method,args})+"\n");
 });
}

// pagehide cannot fire after a crashed tab. Stop requesting decisions if
// even poll_session disappears. Reading menus alone never starts a session.
let lastPlay=0;
function attached(request,reply) {
 if(!sol||reply.error)return;
 const {method:m,args:a}=request;
 if(m==="web_leave"||m==="reset_for_new_game"||(m==="set_paused"&&a.paused)){
   lastPlay=0;
 }else if(m==="poll_session"){
   lastPlay=reply.result?.running&&!reply.result?.paused?Date.now():0;
 }else if(["start_session","reload_autosave","set_paused"].includes(m)){
   lastPlay=Date.now();
 }
}
if(sol)setInterval(()=>{
 if(!lastPlay||Date.now()-lastPlay<18000||!worker)return;
 lastPlay=0;
 void call({method:"web_leave",args:{}});
},3000).unref();

let readers=0;
function narrate(line,r) {
 if(!["旁白","线索"].includes(line?.speaker) || typeof line.text!=="string" || line.text.length>450){
   r.writeHead(400);r.end();return;
 }
 if(readers>=3){r.writeHead(429);r.end();return}
 readers++;
 const task=execFile(binary,["--caption-voice"],{
   cwd:root,windowsHide:true,encoding:"buffer",maxBuffer:12_000_000,timeout:12_000,
 },(error,data)=>{
   readers--;
   if(r.destroyed)return;
   if(error||data?.subarray(0,4).toString()!=="RIFF"){r.writeHead(422);r.end();return}
   r.writeHead(200,{"Content-Type":"audio/wav","Content-Length":data.length});
   r.end(data);
 });
 task.stdin.on("error",()=>{});
 task.stdin.end(JSON.stringify({speaker:line.speaker,text:line.text}));
}
const server=http.createServer(async(q,r)=>{
 const reject=(code)=>{r.writeHead(code);r.end()};
 try{
 r.setHeader("Cache-Control","no-store");
 r.setHeader("X-Content-Type-Options","nosniff");
 r.setHeader("Referrer-Policy","no-referrer");
 r.setHeader("Cross-Origin-Resource-Policy","same-origin");
 r.setHeader("Content-Security-Policy","default-src 'self'; connect-src 'self'; img-src 'self' data: blob:; media-src 'self' data: blob:; style-src 'self' 'unsafe-inline'; font-src 'self' data:; frame-ancestors 'none'; base-uri 'none'; object-src 'none'");
  const url=q.url.split("?")[0];
  if(q.headers.host!==host)return reject(403);
  if(q.method==="GET" && (url==="/setup" || url==="/setup/")){
    r.setHeader("Content-Security-Policy","default-src 'self'; script-src 'self' 'unsafe-inline'; connect-src 'self'; img-src 'self' data: blob:; media-src 'self' data: blob:; style-src 'self' 'unsafe-inline'; font-src 'self' data:; frame-ancestors 'none'; base-uri 'none'; object-src 'none'");
    r.writeHead(200,{"Content-Type":"text/html; charset=utf-8"});r.end(renderSetupPage(homePath,!sol));return;
  }
  if(q.method==="GET" && url==="/api/setup/options"){
    try{
      r.writeHead(200,{"Content-Type":"application/json; charset=utf-8"});
      r.end(JSON.stringify(getSetupOptions(root,aiConfigPath,rosterMetaPath)));
    }catch(error){r.writeHead(500,{"Content-Type":"application/json; charset=utf-8"});r.end(JSON.stringify({ok:false,message:String(error.message||error)}))}
    return;
  }
  if(q.method==="GET" && url.startsWith("/api/setup/avatar/")){
    const m=url.match(/^\/api\/setup\/avatar\/(\d+)\/?$/);
    if(!m)return reject(404);
    r.writeHead(200,{"Content-Type":"image/svg+xml; charset=utf-8","Cache-Control":"public, max-age=3600"});r.end(avatarSvg(m[1]));return;
  }
  if(q.method==="POST" && url==="/api/setup/test"){
      if(q.headers.origin!==origin || (q.headers["sec-fetch-site"] && q.headers["sec-fetch-site"]!=="same-origin") || q.headers["content-type"]!=="application/json")return reject(403);
      const parts=[]; let bytes=0;
      for await(const chunk of q){bytes+=chunk.length;if(bytes>65536)return reject(413);parts.push(chunk)}
      let body;
      try{body=JSON.parse(Buffer.concat(parts).toString("utf8"))}catch{return reject(400)}
      try{
        const out=await testProvider(body,aiConfigPath);
        r.writeHead(200,{"Content-Type":"application/json; charset=utf-8"});r.end(JSON.stringify(out));
      }catch(error){
        r.writeHead(200,{"Content-Type":"application/json; charset=utf-8"});r.end(JSON.stringify({ok:false,message:String(error.message||error)}));
      }
      return;
    }
  if(q.method==="POST" && url==="/api/setup/save-ai"){
    if(q.headers.origin!==origin || (q.headers["sec-fetch-site"] && q.headers["sec-fetch-site"]!=="same-origin") || q.headers["content-type"]!=="application/json")return reject(403);
    const parts=[]; let bytes=0;
    for await(const chunk of q){bytes+=chunk.length;if(bytes>65536)return reject(413);parts.push(chunk)}
    let body;
    try{body=JSON.parse(Buffer.concat(parts).toString("utf8"))}catch{return reject(400)}
    try{
      if(!sol) body.localOnly=true;
      const out=saveProviderConfig(body,aiConfigPath);
      r.writeHead(200,{"Content-Type":"application/json; charset=utf-8"});r.end(JSON.stringify(out));
    }catch(error){
      r.writeHead(400,{"Content-Type":"application/json; charset=utf-8"});r.end(JSON.stringify({ok:false,message:String(error.message||error)}));
    }
    return;
  }
      if(q.method==="POST" && url==="/api/setup/save"){
    if(q.headers.origin!==origin || (q.headers["sec-fetch-site"] && q.headers["sec-fetch-site"]!=="same-origin") || q.headers["content-type"]!=="application/json")return reject(403);
    const parts=[]; let bytes=0;
    for await(const chunk of q){bytes+=chunk.length;if(bytes>12000000)return reject(413);parts.push(chunk)}
    let body;
    try{body=JSON.parse(Buffer.concat(parts).toString("utf8"))}catch{return reject(400)}
    try{
      if(!sol && body && typeof body==="object") body.localOnly=true;
      const out=saveSetup(body,root,aiConfigPath,rosterMetaPath);
      r.writeHead(200,{"Content-Type":"application/json; charset=utf-8"});r.end(JSON.stringify(out));
    }catch(error){
      r.writeHead(400,{"Content-Type":"application/json; charset=utf-8"});r.end(JSON.stringify({ok:false,message:String(error.message||error)}));
    }
    return;
  }
  if(q.method==="POST" && (url==="/api/session" || url==="/api/voice")){
  if(q.headers.origin!==origin || (q.headers["sec-fetch-site"] && q.headers["sec-fetch-site"]!=="same-origin") || q.headers["content-type"]!=="application/json")return reject(403);
  if(pending.size>=32)return reject(429);
  const parts=[]; let bytes=0;
  for await(const chunk of q){bytes+=chunk.length;if(bytes>32768)return reject(413);parts.push(chunk)}
  let req;
  try{req=JSON.parse(Buffer.concat(parts).toString("utf8"))}catch{return reject(400)}
  if(url==="/api/voice")return narrate(req,r);
  if(!req||typeof req.method!=="string" || !req.args || typeof req.args!=="object")return reject(400);
  if(sol && req.method==="start_session" && req.args.allowSol!==true)return reject(403);
  const packet=await call(req);
  attached(req,packet);
  r.writeHead(200,{"Content-Type":"application/json; charset=utf-8"});r.end(JSON.stringify(packet));return;
 }
 if(!["GET","HEAD"].includes(q.method))return reject(405);
 if(cliff?url==="/cliff/":oath?url==="/oath/":episode?url==="/mall/":url==="/midnight/"||url==="/city/"){r.writeHead(302,{Location:url.slice(0,-1)});r.end();return}
 if(url==="/"||url==="/index.html"||(cliff?url==="/cliff":oath?url==="/oath":episode?url==="/mall":url==="/midnight"||url==="/city")){
    r.writeHead(200,{"Content-Type":"text/html; charset=utf-8"});r.end(q.method==="HEAD"?undefined:pageHtml);return;
 }
 if(url==="/favicon.ico")return reject(204);
 const file=files.get(url);
 if(!file)return reject(404);
 const {size}=fs.statSync(file.filename);
 let start=0,end=size-1,status=200;
 const headers={"Content-Type":file.type,"Accept-Ranges":"bytes","Cache-Control":"private, max-age=31536000, immutable"};
 const match=q.headers.range?.match(/^bytes=(\d+)-(\d*)$/);
 if(match){
   start=Number(match[1]);end=match[2]?Math.min(end,Number(match[2])):end;
   if(start>end)return reject(416);
   status=206;headers["Content-Range"]="bytes "+start+"-"+end+"/"+size;
 }
 r.writeHead(status,{...headers,"Content-Length":end-start+1});
 if(q.method==="HEAD"){r.end();return}
 const stream=fs.createReadStream(file.filename,{start,end});
 stream.on("error",()=>r.destroy());r.on("close",()=>stream.destroy());stream.pipe(r);
 }catch{if(r.headersSent)r.destroy();else reject(500)}
});
server.on("error",e=>{console.error(e.code==="EADDRINUSE"?"端口已占用，请查看已打开的游戏窗口。":e.message);process.exitCode=1});
server.listen(port,addr,()=>console.log("主神空间 · "+(sol?"Sol 角色版":"本地剧情版")+"  "+origin+(cliff?"/cliff":oath?"/oath":hunt?"/mall":"/")));
function stop(){server.close();worker?.stdin.end();server.closeIdleConnections();}
process.once("SIGINT",stop);process.once("SIGTERM",stop);
