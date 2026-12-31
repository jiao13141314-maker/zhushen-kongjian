import type { HuntFrame } from "./huntPlayback";
import { isCliffWorld, isOath } from "./sequence.ts";

type Effect="gate"|"snap"|"knock"|"splash"|"impact"|"glass"|"ratchet"|"stuck";
const length={gate:.62,snap:.26,knock:.54,splash:.53,impact:.33,glass:.57,ratchet:.74,stuck:.18};

// Contact within a shot, not a timeout tied to system time. A later action
// in the same room can have the same motion but always has its own token.
const mallContacts:ReadonlyMap<string,[Effect,number]>=new Map([
  ["teeth",["ratchet",.09]], ["catch",["impact",.42]], ["brake",["gate",.56]],
  ["jam",["stuck",.28]], ["cut_collar",["snap",.57]], ["tear",["snap",.59]],
  ["swallow",["impact",.37]], ["kit_in",["impact",.12]], ["ram",["impact",.64]],
  ["axe",["impact",.81]], ["pour",["splash",.36]], ["spill",["splash",.68]],
  ["turn_water",["splash",.62]], ["tray",["splash",.73]], ["fold",["splash",.69]],
  ["wedged",["impact",.59]], ["pin",["impact",.61]], ["closing",["ratchet",.32]],
  ["crush",["gate",.68]], ["rack_crush",["impact",.61]],
  ["blackout",["gate",.32]], ["reverse",["ratchet",.13]], ["meet",["gate",.09]],
  ["fracture",["glass",.09]], ["drop",["glass",.79]], ["bridge_pull",["snap",.12]],
  ["smash",["glass",.35]], ["lever",["glass",.76]], ["shove",["impact",.25]],
  ["kick",["gate",.17]], ["chain_pull",["ratchet",.18]], ["dent",["gate",.42]],
  ["crash",["gate",.45]], ["stop_lift",["impact",.46]], ["drive",["splash",.74]],
  ["glass_hit",["glass",.46]], ["chain_drop",["ratchet",.51]], ["slope",["impact",.15]],
  ["slip",["impact",.54]], ["drain_loss",["impact",.11]], ["roll",["gate",.76]],
  ["shutter",["gate",.47]]
]);

// Explicit sound cues win. Never infer a crash from narration, testimony
// or a player's guess that something is about to break.
export function effectFor(frame:HuntFrame,world?:string):Effect|undefined{
  if(frame.motion==="call" || frame.hush===true)return;
  if(isCliffWorld(world??"") && !frame.sfx)return;
  // The same motion keys have different props in this story. In particular,
  // a departing car isn't a splash and a blackout isn't a falling shutter.
  if(isOath(world??"") && !frame.sfx){
    if(frame.motion==="pulse")return "glass";
    if(frame.motion==="blast")return "impact";
    if(frame.motion==="splash")return "splash";
    return;
  }
  const key=typeof frame.sfx==="string"?frame.sfx:frame.motion;
  const timed=mallContacts.get(key);
  if(timed)return timed[0];
  if(key==="glass" || key==="ratchet" || key==="stuck")return key;
  if(/^(gate|gate_drop|gate_slam|shutter|shutter_drop|slam|crush)$/i.test(key))return "gate";
  if(/^(snap|rope_snap|rope_break|cord_snap|cut_rope|tear)$/i.test(key))return "snap";
  if(/^(knock|hull_knock|knock_hull|pound|bang)$/i.test(key))return "knock";
  if(/^(splash|overboard|plunge|fall_water|dive)$/i.test(key))return "splash";
  if(/^(impact|hit|tackle|strike|smash|fall|crash|slip)$/i.test(key))return "impact";
}

// Short, non-looping friction and impact sounds made entirely from noise.
// Limit both the duration and amplitude to leave room for narration.
export function transient(kind:Effect,rate:number) {
  const pcm=new Float32Array(Math.ceil(length[kind]*rate));
  let seed=1177,slow=0,fast=0;
  for(let i=0;i<pcm.length;i++){
    const t=i/rate;
    seed=(Math.imul(seed,1664525)+1013904223)>>>0;
    const white=seed/2147483648-1;
    slow+=(white-slow)*Math.min(1,1250/rate);
    fast+=(white-fast)*Math.min(1,10600/rate);
    const thud=slow*5,metal=fast-slow,sharp=white-fast;
    const decay=(start:number,life:number)=>t>=start?Math.exp((start-t)/life):0;
    let sample=0;
    switch(kind){
      case "gate":
        sample=(thud+.8*metal)*decay(0,.13)+metal*(decay(.041,.011)+decay(.086,.016)+decay(.157,.028)+decay(.29,.047));
        break;
      case "snap":
        sample=(sharp+metal)*decay(0,.023)+.6*sharp*decay(.034,.014)+.33*thud*decay(.046,.04);
        break;
      case "knock":
        sample=(thud+.43*metal)*(decay(0,.048)+.82*decay(.17,.046)+.9*decay(.325,.055));
        break;
      case "splash":
        sample=thud*decay(0,.065)+(.66*metal+.19*sharp)*Math.min(1,t*25)*decay(0,.19);
        break;
      case "impact":
        sample=(thud+.38*metal)*decay(0,.068)+.32*metal*decay(.034,.043);
        break;
      case "glass":
        sample=(.67*thud+sharp)*decay(0,.046)+(.55*metal+.58*sharp)*
          (decay(.025,.026)+decay(.098,.039)+decay(.165,.027)+decay(.294,.047)+.45*decay(.421,.03));
        break;
      case "ratchet":
        sample=(.8*metal+.52*thud)*Math.exp(-(t%.087)/.021)*Math.min(1,(.74-t)*4)+.12*metal;
        break;
      case "stuck":
        sample=(.83*thud+.45*metal+.17*sharp)*decay(0,.032);
    }
    pcm[i]=Math.tanh(sample)*.19*Math.min(1,t*1000,(pcm.length-i)/(rate*.018));
  }
  return pcm;
}

export class HuntSounds{
  private ctx?:AudioContext;
  private source?:AudioBufferSourceNode;
  private token?:string;
  private buffers=new Map<Effect,AudioBuffer>();

  // Opening a device requires an interaction. Never queue old sounds for
  // the next click or attempt to unlock audio in the background.
  unlock(){
    if(document.hidden || !document.hasFocus() || typeof AudioContext==="undefined")return;
    try {
      this.ctx??=new AudioContext();
      if(this.ctx.state==="suspended")void this.ctx.resume().catch(()=>{});
    }catch{ /* Visuals and subtitles remain available without a device. */ }
  }
  hush(){
    this.source?.stop();
    this.source=undefined;
  }
  tick(frame:HuntFrame|undefined,token:string|undefined,enabled:boolean,world?:string){
    if(frame?.hush===true){this.hush();return}
    if(!enabled || !token || !frame)this.hush();
    if(!token || !frame)return;
    // The second strike follows the second hand movement, including after
    // a change in speed or a pause between the two attempts.
    if(frame.motion==="jam" && !frame.sfx && frame.sfx_progress==null && frame.progress>=.78)
      token+="/second";
    if(token===this.token)return;
    const kind=effectFor(frame,world);
    if(!kind)return;
    const contact=typeof frame.sfx_progress==="number"?Math.min(1,Math.max(0,frame.sfx_progress)):
      mallContacts.get(frame.motion)?.[1]??.34;
    if(frame.progress<contact)return;
    this.token=token;
    const ctx=this.ctx;
    if(!enabled || !ctx || ctx.state!=="running" || document.hidden || !document.hasFocus())return;
    this.hush();
    let buffer=this.buffers.get(kind);
    if(!buffer){
      const pcm=transient(kind,ctx.sampleRate);
      buffer=ctx.createBuffer(1,pcm.length,ctx.sampleRate);
      buffer.getChannelData(0).set(pcm);
      this.buffers.set(kind,buffer);
    }
    const source=ctx.createBufferSource();
    source.buffer=buffer;
    source.connect(ctx.destination);
    source.onended=()=>{source.disconnect();if(this.source===source)this.source=undefined};
    source.start();
    this.source=source;
  }
  dispose(){
    this.hush();
    this.buffers.clear();
    if(this.ctx)void this.ctx.close().catch(()=>{});
    this.ctx=undefined;
  }
}
