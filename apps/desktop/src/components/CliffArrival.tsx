import { useEffect, useRef, useState } from "react";
import { Icon, Portrait } from "./Interface";
import { scenarioInfo, wardMates } from "../scenarioInfo";
import type { PrologueProps } from "./Prologue";

export function CliffArrival({worldId,members,onBack,onStart,busy,solWeb,hasAI,error}:PrologueProps){
  const intro=scenarioInfo(worldId);
  const mates=wardMates(intro.cast,members.length);
  const dialog=useRef<HTMLDialogElement>(null);
  const body=useRef<HTMLDivElement>(null);
  const [page,setPage]=useState(0);
  const [ready,setReady]=useState(false);
  const [pending,setPending]=useState(false);
  const [failure,setFailure]=useState(false);
  const locked=useRef(false);
  const last=page===intro.acts.length-1;
  const blocked=busy||pending;
  const current=intro.acts[page];
  const names=members.map(c=>c.name).join("、");
  useEffect(()=>{
    const element=dialog.current!;
    element.showModal();
    return ()=>element.close();
  },[]);
  useEffect(()=>{
    body.current?.scrollTo(0,0);
    if(!last)return;
    const timer=window.setTimeout(()=>setReady(true),450);
    return ()=>{window.clearTimeout(timer);setReady(false)};
  },[page,last]);
  const turn=(direction:number)=>{
    if(!blocked)setPage(i=>Math.min(intro.acts.length-1,Math.max(0,i+direction)));
  };
  async function enter(){
    if(!last||blocked||!ready||locked.current||members.length+mates.length!==6)return;
    locked.current=true;
    setFailure(false);setPending(true);
    try{await onStart()}catch{setFailure(true)}
    finally{setPending(false);locked.current=false}
  }
  return <dialog className="cliff-arrival cliff-ward" ref={dialog} aria-label="长夜有崖 · 入场序章"
    onCancel={e=>{e.preventDefault();if(!blocked)onBack()}}
    onKeyDown={e=>{
      if(e.metaKey||e.altKey||e.ctrlKey)return;
      if(e.repeat&&["ArrowLeft","ArrowRight","Enter"," "].includes(e.key))e.preventDefault();
      if(!e.defaultPrevented&&(e.key==="ArrowLeft"||e.key==="ArrowRight")){
        e.preventDefault();turn(e.key==="ArrowLeft"?-1:1);
      }
    }}>
    <header>
      <button type="button" disabled={blocked} onClick={onBack}><Icon name="left"/>返回组队</button>
      <strong>{worldId}</strong><span>序章　0{page+1} / 0{intro.acts.length}</span>
    </header>
    <div className="ward-scroll" ref={body} tabIndex={0}>
      <div className="ward-page" key={page}>
        <article aria-live="polite" aria-atomic="true">
          <div className="cliff-locator"><i/>{members[0]?.name}的视角</div>
          <h1>{current.title}</h1>
          {current.body.split(/\n+/).map((line,i)=><p key={i}>{line}</p>)}
          {last&&<p className="ward-guide"><b>你是主神。</b>你派出的队员会自己调查。想帮忙时，点「主神干预」暂停，确认后才会消耗神力。</p>}
        </article>
        {page===0?<section className="ward-roll" aria-label="501 病房的六个人">
          <h2>你派出的队员</h2>
          <div>{members.map(c=><div className="ward-person" key={c.id}><Portrait person={c}/><b>{c.name}</b></div>)}</div>
          <h2>同病房的人</h2>
          <div>{mates.map(c=><div className="ward-person" key={c.name}>
            <Portrait person={{id:"ward-"+c.name,name:c.name}}/><span><b>{c.name}</b><small>{c.role}</small></span>
          </div>)}</div>
        </section>:<section className="ward-phone" aria-label="手机屏幕"><p>{intro.question}</p></section>}
      </div>
    </div>
    <footer>
      <p role="status">{error||(failure?"暂时没能进入病房，请重试。":last?
        (solWeb?"点「开始行动」后会调用已配置的 API。":hasAI?"行动时可能产生模型调用费用。":"本地试玩，进度自动保存。"):"你派出的队员　"+names)}</p>
      <button className="secondary" disabled={blocked||!page} onClick={()=>turn(-1)}>上一页</button>
      {last?<button key="enter" className="primary" disabled={blocked||!ready||members.length+mates.length!==6}
          onClick={e=>{if(e.detail<2)void enter()}}><Icon name="play"/>{blocked?"正在进入…":"开始行动"}</button>:
        <button key="next" className="primary" disabled={blocked} onClick={()=>turn(1)}>{page===0?"查看手机":"看向门外"}<Icon name="right"/></button>}
    </footer>
  </dialog>;
}
