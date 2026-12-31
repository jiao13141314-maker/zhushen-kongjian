import { useLayoutEffect, useRef, useState } from "react";
import type { HuntFrame } from "./huntPlayback";
import type { OathReading } from "./oathLines";
import { type cliffReadings, roomWounds } from "./cliffReadings";
import "./cliffLive.css";

export function CliffWounds({frame}:{frame?:HuntFrame}){
  const list=roomWounds(frame);
  if(!list.length)return null;
  return <div className="cl-wounds" aria-label="本房伤势">
    <span>伤口</span>
    {list.map(([name,n])=><span key={name} data-wound={n}>{name} <b>{n}</b></span>)}
  </div>;
}

export function CliffContext({current,reading,frame,place,round,status,split,blocked,freeze}:{
  current:ReturnType<typeof cliffReadings>; reading:OathReading; frame?:HuntFrame;
  place:string;round:number;status:string;split:boolean;blocked:boolean;freeze:(held:boolean)=>void;
}){
  const {chapter,timeLabel,isDay,clues,countdown}=current;
  const [open,setOpen]=useState(false);
  const box=useRef<HTMLDivElement>(null);
  const trigger=useRef<HTMLButtonElement>(null);
  const inspecting=open && !blocked && !!clues.length;
  useLayoutEffect(()=>{
    if(!inspecting){setOpen(false);return}
    const leave=(e:PointerEvent)=>{
      if(!box.current?.contains(e.target as Node))setOpen(false);
    };
    const escape=(e:KeyboardEvent)=>{
      if(e.key==="Escape"){
        e.preventDefault();
        setOpen(false);
        trigger.current?.focus();
      }
    };
    freeze(true);
    document.addEventListener("pointerdown",leave,true);
    document.addEventListener("keydown",escape,true);
    return ()=>{
      freeze(false);
      document.removeEventListener("pointerdown",leave,true);
      document.removeEventListener("keydown",escape,true);
    };
  },[inspecting,freeze,place]);
  return <div className="ol-scene cl-scene" data-day={isDay} data-dark={frame?.dark===true}>
    <div className="ol-location">
      {timeLabel && <time>{timeLabel}</time>}
      <strong>{place}</strong>
      {chapter && <span>{chapter}</span>}
      {countdown!=null && <b className="cl-lift">电梯还开 {countdown} 回合</b>}
      <small>第 {round} 回合 · {status}</small>
    </div>
    {reading.intent && <p>{reading.intent}</p>}
    {(!split || !!clues.length) && <div className="cl-details">
      {!split && <CliffWounds frame={frame}/>}
      {!!clues.length && <div className="cl-notes" ref={box}
        onBlur={e=>{if(e.relatedTarget && !e.currentTarget.contains(e.relatedTarget))setOpen(false)}}
        onPointerEnter={e=>{if(e.pointerType==="mouse" && !blocked)setOpen(true)}}
        onPointerLeave={e=>{if(e.pointerType==="mouse")setOpen(false)}}>
        <button type="button" disabled={blocked} aria-expanded={inspecting} ref={trigger}
          onClick={e=>{if(e.detail===0 || !open || !matchMedia("(hover:hover)").matches)setOpen(!open)}}>
          <b>已验证 {clues.length}</b><span>{clues[clues.length-1]}</span>
        </button>
        {inspecting && <section aria-label="已验证的线索" className="cl-list">
          <header>已验证的线索 <small>画面已暂停</small></header>
          <ol>{clues.map(text=><li key={text}>{text}</li>)}</ol>
          <button type="button" onClick={()=>setOpen(false)}>收起</button>
        </section>}
      </div>}
    </div>}
  </div>;
}
