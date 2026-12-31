// Start one local game, or reconnect to this edition if it is already open.
import {spawn,execFileSync} from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import {setTimeout as wait} from "node:timers/promises";
const flags=process.argv.slice(2), sol=flags.includes("--sol");
const cliff=fs.existsSync(new URL("./cliff11.json",import.meta.url));
const oath=fs.existsSync(new URL("./oath10.json",import.meta.url));
const hunt=fs.existsSync(new URL("./night09.json",import.meta.url));
const survival=hunt&&JSON.parse(fs.readFileSync(new URL("./night09.json",import.meta.url),"utf8")).revision==="survival";
const editionFile=new URL("./night07.json",import.meta.url);
const episode=hunt||fs.existsSync(editionFile);
const revised=!hunt && episode && sol && JSON.parse(fs.readFileSync(editionFile,"utf8")).revision==="sol-r1";
const edition=cliff?"11":oath?"10":hunt?"09":episode?"07":"06.1";
const port=Number(process.env.MGS_WEB_PORT||(cliff?(sol?5260:5261):oath?(sol?5250:5251):survival?(sol?5242:5243):hunt?(sol?5241:5240):revised?5233:episode?(sol?5231:5230):(sol?5210:5209)));
if(!Number.isInteger(port)||port<1024||port>65535) throw Error("游戏端口有误");
const url="http://127.0.0.1:"+port+(cliff?"/cliff":oath?"/oath":episode?(hunt||flags.includes("--mall")?"/mall":"/"):flags.includes("--city")?"/city":flags.includes("--midnight")?"/midnight":"/");
const setupUrl="http://127.0.0.1:"+port+"/setup";
const profile=sol?"codex-sol":"local";
async function running(){
  let res;
  try{res=await fetch(url,{redirect:"manual",signal:AbortSignal.timeout(2000)})}
  catch(e){if(e?.cause?.code==="ECONNREFUSED")return false;throw Error("本机游戏端口正忙，请稍后再试。")}
  const html=await res.text();
  if(res.status!==200||survival!==html.includes('name="mgs-revision" content="survival"')||revised!==html.includes('name="mgs-revision" content="sol-r1"')||!html.includes('name="mgs-edition" content="v0.16.1"')||
      !html.includes('name="mgs-roles" content="'+profile+'"'))throw Error("该端口已有其他程序，请保留原窗口，检查游戏版本。");
  return true;
}
function locateCodex(){
  if(process.platform!=="win32"||fs.existsSync(process.env.CODEX_APP_RUNTIME_CLI_PATH||""))return;
  try{
    const shell=path.join(process.env.SystemRoot||"C:\\Windows","System32","WindowsPowerShell","v1.0","powershell.exe");
    const app=execFileSync(shell,["-NoProfile","-NonInteractive","-Command",
      "(Get-AppxPackage -Name OpenAI.Codex | Select-Object -First 1).InstallLocation"],{
        windowsHide:true,encoding:"utf8",timeout:12000,stdio:["ignore","pipe","ignore"]}).trim();
    const cli=path.join(app,"app","resources","codex.exe");
    if(path.isAbsolute(app)&&fs.existsSync(cli))process.env.CODEX_APP_RUNTIME_CLI_PATH=cli;
  }catch{/* The engine can also find codex.exe on PATH. */}
}
try{
  if(!await running()){
    if(sol)locateCodex();
    await import("./server.mjs");
    for(let i=0;i<40;i++){
      if(await running())break;
      if(i===39)throw Error("本地服务没有启动。");
      await wait(125);
    }
    console.log("游戏中请保留此窗口。存好进度、退出游戏后可关闭。");
  }
  console.log(url);
  console.log("开局编队: "+setupUrl);
  if(!flags.includes("--no-open")&&process.platform==="win32"){
    const open=spawn("explorer.exe",[setupUrl],{windowsHide:true,detached:true,stdio:"ignore"});
    open.on("error",()=>console.log("请在浏览器中打开上方网址。"));open.unref();
  }
}catch(error){
  console.error(error.message||"打开失败。请检查文件是否已全部解压。");
  process.exitCode=1;
}
