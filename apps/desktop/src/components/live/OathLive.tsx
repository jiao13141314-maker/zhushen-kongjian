import { useLayoutEffect, useRef, useState } from "react";
import type { Caption } from "./captions";
import type { OathReading } from "./oathLines";
import { LiveCaption } from "./LiveCaptions";
import "./oathLive.css";

export function OathContext({reading,place,round,status,split}:{
  reading:OathReading;place:string;round:number;status:string;split:boolean;
}){
  const {sanity,check,vials,hits}=reading;
  const stock=split?undefined:reading.charges;
  const success=check && check.roll<=check.target;
  return <div className="ol-scene">
    <div className="ol-location">
      <strong>{place}</strong>
      {reading.chapter && <span>{reading.chapter}</span>}
      {reading.timeLabel && <time>{reading.timeLabel}</time>}
      <small>第 {round} 回合 · {status}</small>
    </div>
    {reading.intent && <p>{reading.intent}</p>}
    {(!!sanity?.length || check || vials!=null || hits!=null || stock!=null) &&
      <div className="ol-readings">
        {check && <span className="ol-check" data-pass={success}>
          {check.who} · {check.skill} {check.roll}{success?" ≤ ":" > "}{check.target}　{success?"成功":"失败"}
        </span>}
        {hits!=null && <span className="ol-hits" data-pass={hits>=7}>命中 <b>{hits}/7</b>{hits>=7 && " · 成功"}</span>}
        {stock!=null && <span className="ol-stock">余 {stock} 次</span>}
        {vials!=null && <span>药瓶 <b>{vials}</b></span>}
        {!!sanity?.length && <span className="ol-sanity">理智
          {sanity.map(([name,n])=><span key={name}>{name} <b>{n}</b></span>)}
        </span>}
      </div>}
  </div>;
}

function Quote({line}:{line:Caption}){
  return <>
    <b>{line.speaker}{line.addressedTo && " → "+line.addressedTo}</b>
    {line.kind==="台词"?"“"+line.text+"”":line.text}
  </>;
}

// A held line is plain text. It never re-enters the player's queue, the
// speech service or the screen reader's status region.
export function OathCaptions({reading,caption,travel}:{
  reading:OathReading;caption?:Caption;travel?:string;
}){
  const {previous,latest}=reading;
  return <div className="ol-lines">
    {previous && !travel && <div className="ol-before" key={previous.key}>
      <span>刚才</span><div><Quote line={previous}/></div>
    </div>}
    {caption?<LiveCaption line={caption}/>:
      <div className="ol-last" data-kind={latest?.kind}>
        {travel || (latest?<Quote line={latest}/>:"等待现场消息")}
      </div>}
  </div>;
}

type Recent={room:string;history:Caption[];resume:boolean};

export function OathRecent({reading,room,held,hold,blocked}:{
  reading:OathReading;room:string;held:boolean;hold:(value:boolean)=>void;blocked:boolean;
}){
  const dialog=useRef<HTMLDialogElement>(null);
  const log=useRef<HTMLDivElement>(null);
  const [recent,setRecent]=useState<Recent>();
  const dismiss=()=>{
    dialog.current?.close();
    if(recent?.resume)hold(false);
    setRecent(undefined);
  };
  useLayoutEffect(()=>{
    if(!recent)return;
    const modal=dialog.current!;
    const last=recent.history[recent.history.length-1];
    if(blocked || recent.room!==room || !held || !reading.history.some(c=>c.key===last.key)){
      modal.close();
      return;
    }
    if(modal.open)return;
    modal.showModal();
    if(log.current)log.current.scrollTop=log.current.scrollHeight;
  },[recent,room,blocked,held,reading]);
  return <>
    <button className="ol-recent" type="button" disabled={blocked || !reading.history.length}
      title="暂停并查看这里刚才发生的事" aria-haspopup="dialog" onClick={()=>{
        setRecent({room,history:reading.history,resume:!held});
        hold(true);
      }}>看前文</button>
    <dialog className="ol-dialog" ref={dialog} aria-label="当前地点的前文"
      onClick={e=>{if(e.target===e.currentTarget)dismiss()}}
      onClose={()=>{if(recent && !dialog.current?.open)dismiss()}}>
      {recent && <section>
        <header><strong>{recent.room} · 刚才的经过</strong>
          <button type="button" onClick={dismiss}>返回直播</button>
        </header>
        <div ref={log} className="ol-log">
          {recent.history.map(c=><p key={c.key} data-kind={c.kind}><Quote line={c}/></p>)}
        </div>
      </section>}
    </dialog>
  </>;
}
