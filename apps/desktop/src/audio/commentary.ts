import {useSyncExternalStore} from "react";
import {api,isTauri,localWeb} from "../api";
import {plainCaption} from "./plainCaption";

type Line = {key:string; text:string; speaker?:string; rate?:number};
type Preferences={enabled:boolean; volume:number; speaking:boolean; blocked:boolean};
const settingsKey="mgs.subtitles.voice.1";
const clamp=(v:number,min=0,max=1)=>Math.max(min,Math.min(max,v));
function initial():Preferences {
  let enabled=true,volume=.88;
  try{
    const old=JSON.parse(localStorage.getItem(settingsKey)??"{}");
    if(typeof old.enabled==="boolean")enabled=old.enabled;
    if(Number.isFinite(old.volume))volume=clamp(old.volume);
  }catch{/* Private mode can disable storage. */}
  return {enabled,volume,speaking:false,blocked:false};
}
let state=initial();
const listeners=new Set<()=>void>();
function change(patch:Partial<Preferences>){
  state={...state,...patch};
  if(patch.enabled!=null || patch.volume!=null){
    try{localStorage.setItem(settingsKey,JSON.stringify({enabled:state.enabled,volume:state.volume}))}catch{}
  }
  for(const notify of listeners)notify();
}
function subscribe(notify:()=>void){listeners.add(notify);return ()=>{listeners.delete(notify)}}
const read=()=>state;
let failed:Line|undefined;
let suspended=false;
let busy=false;
let keep:number|undefined;
type Job={
  line:Line; promise:Promise<void>; resolve:()=>void; stop:AbortController;
  audio?:HTMLAudioElement; url?:string; utterance?:SpeechSynthesisUtterance;
  guard?:number; timer?:number; done?:boolean;
};
let active:Job|undefined;
const memory=new Map<string,Blob>();
let bytes=0;

function finish(job:Job,failedToPlay=false) {
  if(job.done)return;
  job.done=true;
  job.stop.abort();
  clearTimeout(job.guard);clearInterval(job.timer);
  if(job.audio){
    job.audio.onended=job.audio.onerror=null;
    job.audio.pause();
    job.audio.removeAttribute("src");
  }
  if(job.url)URL.revokeObjectURL(job.url);
  if(job.utterance){
    job.utterance.onend=job.utterance.onerror=null;
    window.speechSynthesis.cancel();
  }
  if(job===active){
    active=undefined;
    if(failedToPlay)failed=job.line;
    change({speaking:false,blocked:failedToPlay});
  }
  job.resolve();
}

export function cancelVoice(key?:string) {
  if(active && (key===undefined || active.line.key===key))finish(active);
  if(!key || key===failed?.key)failed=undefined;
}

function playAudio(job:Job){
  if(job.done || suspended || !job.audio)return;
  void job.audio.play().then(()=>{
    if(job===active&&!suspended)change({speaking:true,blocked:false});
  },()=>{
    if(!job.done&&!suspended)finish(job,true);
  });
}

export function pauseVoice(paused:boolean){
  if(suspended===paused)return;
  suspended=paused;
  const job=active;
  if(!job)return;
  if(job.utterance){
    if(paused)window.speechSynthesis.pause();
    else if(window.speechSynthesis.paused)window.speechSynthesis.resume();
    else if(!window.speechSynthesis.speaking)window.speechSynthesis.speak(job.utterance);
    change({speaking:!paused});
  }else if(job.audio) {
    if(paused){job.audio.pause();change({speaking:false})}
    else playAudio(job);
  }
}

function setEnabled(enabled:boolean){
  if(!enabled)cancelVoice();
  change({enabled,blocked:false,...(enabled&&state.volume===0?{volume:.88}:{})});
}
function setVolume(v:number){
  const volume=clamp(v);
  if(active?.audio)active.audio.volume=volume;
  if(!volume)cancelVoice();
  change({volume});
}
function retry(){
  const line=failed;
  setEnabled(true);
  if(line)void speakLine(line);
}
export function useVoice(){
  const values=useSyncExternalStore(subscribe,read,read);
  return {...values,setEnabled,setVolume,retry};
}

async function loadAudio(job:Job, speaker:string,text:string,rate:number){
  const cacheKey=speaker+"\n"+text;
  let blob=memory.get(cacheKey);
  if(!blob){
    blob=await api.readCaption(speaker,text,job.stop.signal);
    if(job.done)return;
    if(!blob || blob.size<44)throw new Error("字幕音频为空");
    memory.set(cacheKey,blob);bytes+=blob.size;
    while(memory.size>1 && bytes>16_000_000){
      const first=memory.entries().next().value;
      if(!first)break;
      bytes-=first[1].size;
      memory.delete(first[0]);
    }
  }
  if(job.done)return;
  clearTimeout(job.guard);
  const voice=job.audio=new Audio();
  job.url=URL.createObjectURL(blob);
  voice.volume=state.volume;
  voice.onended=()=>finish(job);
  voice.onerror=()=>finish(job,true);
  voice.src=job.url;
  voice.playbackRate=rate;
  playAudio(job);
}

// 无本机配音桥的浏览器只选择已安装的普通话语音，不把台词送到在线服务。
function localReader(job:Job,text:string,rate:number){
  clearTimeout(job.guard);
  if(job.done)return;
  const engine=window.speechSynthesis;
  const voice=engine?.getVoices().find(v=>v.localService && /^zh[-_](CN|Hans)/i.test(v.lang));
  if(!voice){finish(job,true);return}
  const utterance=job.utterance=new SpeechSynthesisUtterance(text);
  utterance.voice=voice;utterance.lang=voice.lang;
  utterance.volume=state.volume;utterance.rate=rate*.92;
  utterance.onend=()=>finish(job);
  utterance.onerror=()=>finish(job,true);
  utterance.onstart=()=>{if(job===active)change({speaking:true,blocked:false})};
  if(!suspended)engine.speak(utterance);
}

export function speakLine(line:Line):Promise<void>{
  const text=plainCaption(line.speaker,line.text);
  if(!state.enabled || state.volume<=0 || !text || typeof window==="undefined")return Promise.resolve();
  if(active?.line.key===line.key && active.line.text===line.text)return active.promise;
  cancelVoice();
  let resolve!:()=>void;
  const promise=new Promise<void>(done=>{resolve=done});
  const job:Job={line,promise,resolve,stop:new AbortController()};
  active=job;
  const rate=clamp(line.rate??1,.84,1.28);
  let left=20_000+text.length*700;
  job.timer=window.setInterval(()=>{
    if(!suspended&&((left-=1000)<=0))finish(job,true);
  },1000);
  job.guard=window.setTimeout(()=>finish(job,true),14000);
  void loadAudio(job,line.speaker!,text,rate).catch(()=>localReader(job,text,rate));
  return promise;
}

// 正常速度按播放进度续约。跳转、关闭、网络异常都不会永久冻结引擎。
export function setPlaybackBusy(value:boolean) {
  if(typeof window==="undefined"||(!localWeb&&!isTauri())||busy===value)return;
  busy=value;
  clearInterval(keep);
  const notify=()=>{void api.playbackBusy(busy).catch(()=>{})};
  notify();
  if(busy)keep=window.setInterval(notify,2000);
}
