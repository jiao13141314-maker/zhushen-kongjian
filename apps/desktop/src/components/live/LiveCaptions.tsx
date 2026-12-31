import { useLayoutEffect, useMemo, useRef, useState } from "react";
import { cancelVoice, pauseVoice, setPlaybackBusy, speakLine, useVoice } from "../../audio/commentary";
import { silenceChannel } from "../../audio/liveSilence";
import type { UiView } from "../../types";
import { Icon } from "../Interface";
import { CaptionPlayer, chapterAt, screenCaptions, type Caption } from "./captions";
import "./captions.css";

export type SubtitleUpdate = (end:number|null, pending?:Caption) => void;

export function useLiveCaptions(view:UiView, onSubtitle:SubtitleUpdate|undefined, moving:()=>boolean) {
  const [line,setLine] = useState<Caption>();
  const [cursor,setCursor] = useState<number|null>(0);
  const [held,hold] = useState(false);
  const [busy,setBusy] = useState(false);
  const voice = useVoice();
  const update = useRef(onSubtitle);
  const motion = useRef(moving);
  update.current = onSubtitle;
  motion.current = moving;
  const [player] = useState(()=>new CaptionPlayer({cancelVoice,pauseVoice,speakLine,setHush:silenceChannel(),
    setPlaybackBusy:value=>{setPlaybackBusy(value);setBusy(value);}
  },(cue,end)=>{
    setLine(cue);
    setCursor(end);
    update.current?.(end,cue?.beforeReply?cue.transcript??cue:undefined);
  }));
  const lines = useMemo(()=>screenCaptions(view),[view]);

  useLayoutEffect(()=>()=>player.dispose(),[player]);
  useLayoutEffect(()=>{
    player.accept(view,lines,motion.current());
    if (view.prompt) hold(false);
  },[player,view,lines]);
  useLayoutEffect(()=>player.setAudible(voice.enabled && voice.volume>0),[player,voice.enabled,voice.volume]);
  const chapter=useMemo(()=>chapterAt(view,line?.end??cursor),[view,line,cursor]);
  return {line,lines,player,held,hold,voice,busy,chapter,cursor};
}

type Playback = ReturnType<typeof useLiveCaptions>;

export function LiveCaption({line}:{line:Caption}) {
  const body = useRef<HTMLSpanElement>(null);
  useLayoutEffect(()=>{ if (body.current) body.current.scrollTop=0; },[line]);
  return <span ref={body} className="lc-line" role="status" data-kind={line.kind} data-caption={line.key}>
    <b>{line.kind==="行动"?"行动 · ":""}{line.speaker}{line.addressedTo && " → "+line.addressedTo}</b>
    {line.kind==="台词" ? "“"+line.text+"”" : line.text}
  </span>;
}

function VoiceIcon({muted}:{muted:boolean}) {
  return <svg width="17" height="17" viewBox="0 0 20 20" fill="none" strokeWidth="1.65"
    stroke="currentColor" strokeLinecap="round" aria-hidden="true">
    <path d="M2 8v4m4-8v12m4-14v16m4-12v8m4-6v4"/>
    {muted && <path d="M2 2l16 16" strokeWidth="2.2"/>}
  </svg>;
}

export function VoiceControl({playback,paused}:{playback:Playback; paused:boolean}) {
  const { voice,held,hold,player,line } = playback;
  const dialog = useRef<HTMLDialogElement>(null);
  const value = Math.round(voice.volume*100);
  const audible = voice.enabled && value>0;
  const toggle = () => {
    if (!audible && !value) voice.setVolume(.8);
    voice.setEnabled(!audible);
  };
  const blocked = audible && voice.blocked;
  const status = held || paused ? "已暂停" : !audible ? "已关闭" :
    blocked ? "待启用" : voice.speaking ? "朗读中" : "已开启";
  return <>
    <button className="lc-trigger" type="button" data-status={status} aria-label="直播配音设置"
      title={"直播配音 · " + status} aria-haspopup="dialog" onClick={()=>dialog.current?.showModal()}>
      <VoiceIcon muted={!audible}/><span>配音</span>{blocked && <i>!</i>}
    </button>
    <dialog ref={dialog} aria-label="直播配音" className="lc-dialog"
      onClick={e=>{if(e.target===e.currentTarget)dialog.current?.close();}}>
      <div className="lc-settings">
        <header><strong>直播配音</strong><button type="button" aria-label="关闭配音设置"
          onClick={()=>dialog.current?.close()}><Icon name="close" size={18}/></button></header>
        <div className="lc-setting"><span>旁白与线索</span>
          <button type="button" role="switch" aria-checked={audible} aria-label="旁白与线索配音"
            onClick={toggle}><VoiceIcon muted={!audible}/>{audible?"开启":"关闭"}</button></div>
        <label>配音音量 <output>{value}%</output>
          <input type="range" min="0" max="100" step="1" value={value} aria-label="配音音量"
            onChange={e=>{ const v=Number(e.target.value)/100; voice.setVolume(v); if(v&&!voice.enabled)voice.setEnabled(true); }}/>
        </label>
        <p>人物对话只显示字幕。关闭配音后，字幕仍按字数停留。</p>
        {blocked && <button type="button" className="lc-enable" onClick={()=>{
          voice.setEnabled(true);
          if (line?.voice) player.restart();
          dialog.current?.close();
        }}>重新启用配音</button>}
        <div className="lc-actions">
          <button type="button" disabled={paused} onClick={()=>{hold(!held);dialog.current?.close();}}>
            <Icon name={held?"play":"pause"} size={15}/>{held?"继续直播":"暂停直播"}</button>
          <button type="button" disabled={!line && !player.last || paused} onClick={()=>{
            hold(false);player.restart();dialog.current?.close();}}>
            <Icon name="reset" size={15}/>重看这句</button>
        </div>
      </div>
    </dialog>
  </>;
}
