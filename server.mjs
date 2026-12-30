// Same-origin, local only. Only compiled front-end assets are served.
// Rules, archives, private roles and decisions remain in the Rust session.
import http from "node:http";
import { spawn, execFile } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import os from "node:os";
import readline from "node:readline";
import { fileURLToPath } from "node:url";
import { AI_CONFIG_PATH, usableAiConfig } from "./ai_config.mjs";

const root=path.resolve(process.env.MGS_WEB_ROOT || path.dirname(fileURLToPath(import.meta.url)));
const addr="127.0.0.1";
// Only an explicit launcher can opt into role calls. The regular launcher
// always stays offline even if the parent process uses a model.
const sol=process.argv.slice(2).includes("--sol");
if(sol && process.env.MGS_OFFLINE==="1") throw new Error("当前已强制离线，Sol 未启动。");
if(sol && !usableAiConfig()) throw new Error("Sol 版尚未配置 AI API：请从选择版本页进入「AI 接入设置」。");
const port=Number(process.env.MGS_WEB_PORT || (sol?5273:5272));
const host=addr+":"+port, origin="http://"+host;
const save=path.resolve(process.env.MGS_WEB_SAVE_DIR || path.join(process.env.APPDATA || os.tmpdir(),"MainGodSpaceWebTrial",sol?"save061-share-sol":"save061-share"));
const binary=path.join(root,process.platform==="win32"?"web_session.exe":"web_session");
const dist=path.join(root,"dist");
const index=fs.readFileSync(path.join(dist,"index.html"),"utf8")
 .replace("<head>",'<head><meta name="mgs-edition" content="v0.16.0"><meta name="mgs-platform" content="local-web"><meta name="mgs-roles" content="'+(sol?"codex-sol":"local")+'">')
 .replace(/<title>.*?<\/title>/,'<title>主神空间 · 网页试玩版 v0.16.0'+(sol?' · Sol':' · 本地')+'</title>');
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
 delete env.MGS_AI_CONFIG;
  if(sol){
    delete env.MGS_OFFLINE;
    env.MGS_ROLE_AI="codex-sol";
    env.CODEX_APP_RUNTIME_CLI_PATH=path.join(root,"ai_bridge","codex.exe");
    env.MGS_AI_BRIDGE_CONFIG=AI_CONFIG_PATH;
  }else{
    env.MGS_OFFLINE="1";
    delete env.MGS_ROLE_AI;
    delete env.CODEX_APP_RUNTIME_CLI_PATH;
    delete env.MGS_AI_BRIDGE_CONFIG;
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
 if(url==="/midnight/"||url==="/city/"){r.writeHead(302,{Location:url.slice(0,-1)});r.end();return}
 if(url==="/"||url==="/index.html"||url==="/midnight"||url==="/city"){
   r.writeHead(200,{"Content-Type":"text/html; charset=utf-8"});r.end(q.method==="HEAD"?undefined:index);return;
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
server.listen(port,addr,()=>console.log("主神空间 · "+(sol?"Sol 角色版":"本地剧情版")+"  "+origin+"/"));
function stop(){server.close();worker?.stdin.end();server.closeIdleConnections();}
process.once("SIGINT",stop);process.once("SIGTERM",stop);
