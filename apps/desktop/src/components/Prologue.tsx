import { useEffect, useId, useRef, useState, type KeyboardEvent } from "react";
import { scenarioInfo, mallId, collectionEdition, edition09, edition10, edition11, huntEdition, case08, identity08, type ScenarioInfo } from "../scenarioInfo";
import { artKey, Icon, Portrait } from "./Interface";
import "./prologue.css";
import { CliffArrival } from "./CliffArrival";

export interface PrologueProps {
  worldId: string;
  members: readonly {id:string; name:string; motivation?:string}[];
  onBack: () => void;
  onStart: () => void | Promise<void>;
  solWeb?: boolean;
  hasAI?: boolean;
  busy?: boolean;
  error?: string;
}

export function Prologue(props:PrologueProps){
  if(edition11)return <CliffArrival key={props.worldId} {...props}/>;
  return <Reading key={props.worldId} {...props}/>;
}

const two=(n:number)=>String(n).padStart(2,"0");

// Mark the first mention in a paragraph without substituting names or injecting markup.
function storyLine(text:string,cast:ScenarioInfo["cast"]){
  const mentions=cast.map(person=>({...person,at:text.indexOf(person.name)}))
    .filter(m=>m.at>=0).sort((a,b)=>a.at-b.at||b.name.length-a.name.length);
  const parts=[];
  let cursor=0;
  for(const {at,name,role} of mentions){
    if(at<cursor)continue;
    parts.push(text.slice(cursor,at),<strong key={at} title={role||undefined}>{name}</strong>);
    cursor=at+name.length;
  }
  return [...parts,text.slice(cursor)];
}

function Reading({worldId,members,onBack,onStart,solWeb,hasAI,busy,error}:PrologueProps){
  const info=scenarioInfo(worldId);
  const episode=collectionEdition?case08(worldId):undefined;
  const story=worldId===mallId||!!episode;
  const names=members.map(m=>m.name).join("、");
  const castLabel=edition10?"委托人和事务所的人":story?"故事里的人":"现场人物";
  const [page,setPage]=useState(0);
  const [failure,setFailure]=useState(false);
  const dialog=useRef<HTMLDialogElement>(null);
  const content=useRef<HTMLDivElement>(null);
  const lock=useRef(false);
  const costId=useId();
  const acts=info.acts.length?info.acts:[{title:worldId,body:info.synopsis}];
  const last=acts.length;
  const final=page===last;
  const current=acts[page];
  const textSoFar=[story?"":info.synopsis,...acts.slice(0,page+1).map(a=>a.title+" "+a.body)].join("\n");
  const people=final?info.cast:info.cast.filter(c=>textSoFar.includes(c.name)||edition10&&c.name==="李鸿瑞");
  const [pending,setPending]=useState(false);
  const [more,setMore]=useState(false);
  const [canConfirm,setCanConfirm]=useState(false);
  useEffect(()=>{
    if(!final)return;
    // Prevent a double click on "查看任务" from opening a paid session.
    const timer=window.setTimeout(()=>setCanConfirm(true),450);
    return ()=>{window.clearTimeout(timer);setCanConfirm(false)};
  },[final]);
  const blocked=busy||pending;
  useEffect(()=>{
    const el=dialog.current!;
    el.showModal();
    return ()=>el.close();
  },[]);
  function measure(){
    const el=content.current;
    if(el)setMore(el.scrollHeight-el.scrollTop>el.clientHeight+5);
  }
  useEffect(()=>{
    const el=content.current!;
    el.scrollTop=0;
    measure();
    const observer=new ResizeObserver(measure);
    observer.observe(el);
    observer.observe(el.firstElementChild!);
    return ()=>observer.disconnect();
  },[page]);


  function move(offset:number){
    if(!blocked)setPage(p=>Math.min(last,Math.max(0,p+offset)));
  }
  function keys(event:KeyboardEvent<HTMLDialogElement>){
    if(event.ctrlKey||event.altKey||event.metaKey)return;
    if(event.repeat&&["Enter"," ","ArrowLeft","ArrowRight"].includes(event.key))event.preventDefault();
    if(event.defaultPrevented)return;
    if(event.key==="ArrowLeft"||event.key==="ArrowRight"){
      event.preventDefault();
      move(event.key==="ArrowLeft"?-1:1);
    }
  }
  async function start(){
    if(!final||!canConfirm||blocked||lock.current||!members.length)return;
    lock.current=true;
    setPending(true);
    setFailure(false);
    try{await onStart()}
    catch{setFailure(true)}
    finally{setPending(false);lock.current=false}
  }

  return <dialog ref={dialog} aria-label={worldId+" · 入场序章"} onKeyDown={keys}
    onCancel={e=>{e.preventDefault();if(!blocked)onBack()}}
    className={"arrival-stage "+artKey(worldId)+(story?" issue-intro":"")+(final?" ready":"")}>
    <div className="arrival-light" aria-hidden="true"/>
    <header className="arrival-nav">
      <button disabled={blocked} type="button" onClick={onBack}><Icon name="left" size={16}/>返回组队</button>
      <div className="arrival-title"><i aria-hidden="true"/>{worldId}<i aria-hidden="true"/></div>
      <span className="arrival-state"><Icon name="book" size={16}/>{edition10?"序章 · 残梦事务所":"序章 · 小队视角"}</span>
    </header>
    <div className="arrival-scroll" ref={content} onScroll={measure} tabIndex={0} aria-label="序章内容">
      <div className="arrival-spread" key={page}>
        <article aria-live="polite" aria-atomic="true">
          <div className="arrival-kicker"><span className="ornament"/>{episode?(final?"主神下达 · 仅轮回者可见":edition10?"布里斯班 · 残梦事务所":identity08(worldId)):final?"行动之前":story?"百货大楼　·　临时保安":info.subtitle||info.genre}</div>
          <h1>{final?(episode?"本次任务":story?"今晚的任务":"此行的任务"):current.title}</h1>
          {edition10&&!final&&page===0&&<p className="oath-cast"><strong>你是主神。</strong>这次你派了{names}。他们会自己行动，遇险时你可以暂停，用神力帮忙。</p>}
          {!story&&!final&&page===0&&current.body!==info.synopsis&&<p className="arrival-context">{info.synopsis}</p>}
          {final?<div className="arrival-question"><Icon name="target" size={23}/><p>{info.question||"带队进入现场，查看公开目标。"}</p></div>:
            <div className="arrival-prose">{current.body.split(/\n+/).map((p,i)=><p key={i}>{storyLine(p,people)}</p>)}</div>}
          {edition10&&page===0&&!final&&<p className="oath-hook">星期五早上九点，李鸿瑞把一张十万澳元的支票摊在老板面前。他想雇人杀掉自己的大学院长。</p>}
          {final&&episode&&<p className="case-orders">{edition10?"这项任务只有你和"+names+"知道。当地人只知道他们在帮派「残梦」做事，没人知道主神的存在。":edition09?"只有出战的轮回者收到了这项任务。现场的人不知道他们的真实身份。":"主神空间把任务发给了出战的轮回者。现场的人并不知情。"}</p>}
          {final&&huntEdition&&<p className="hunt-warning"><strong>主任务失败，所有出战队员都会被抹杀。</strong>只有任务还能继续时，才可以用免死救人。开局后可以暂停，只有通关或全队阵亡才能结束本局。</p>}
          {final&&<section className="arrival-party" aria-label="出战队员">
            <h2><Icon name="team" size={18}/>{episode?"出战的轮回者":"同行的人"} <small>{members.length} 人</small></h2>
            {!members.length&&<p role="alert">还没有出战队员，请返回组队。</p>}
            {members.map(m=><div className="arrival-member" key={m.id}>
              <Portrait person={m}/><div><b>{m.name}</b><p>{m.motivation?.trim()||"尚未说明来意"}</p></div>
            </div>)}
          </section>}
        </article>
        <aside className="arrival-margin">
          {!!people.length&&<section className="arrival-witnesses" aria-label={castLabel}>
            <h2><span/>{castLabel}</h2>
            {people.map((c,i)=><div key={c.name+i}><b>{c.name}</b>{c.role&&c.role!==c.name&&<small>{c.role}</small>}
              {final&&c.note&&<p>{c.note}</p>}</div>)}
          </section>}
          {!final&&!!members.length&&<div className="arrival-roll">
            <div>{members.map(m=><Portrait key={m.id} person={m}/>)}</div>
            <span><small>{edition10?"你派出的队员":"出战小队"}</small>{names}</span>
          </div>}
        </aside>
      </div>
    </div>
    <footer className="arrival-controls">
      <div className="arrival-track" aria-label={"第 "+(page+1)+" 页，共 "+(last+1)+" 页"}>
        <span><b>{two(page+1)}</b> / {two(last+1)}</span>
        <div aria-hidden="true">{Array.from({length:last+1},(_,i)=><i key={i} className={i<page?"past":i===page?"present":""}/>)}</div>
      </div>
      {more&&<button type="button" className="arrival-more" aria-label="查看本页下方内容"
        onClick={()=>content.current?.scrollBy({top:Math.max(100,content.current.clientHeight-60)})}>
        <Icon name="down" size={16}/><span>往下看</span>
      </button>}
      <div className="arrival-help" id={costId}>
        {error||failure?<p role="alert">{error||"未能开局，请重试。"}</p>:
          final?(solWeb?(huntEdition?"开局后只能续本局，每回合会调用已配置的 API。":"每回合会调用已配置的 API。"):hasAI?"开始后可能产生模型调用费用。":edition10?"本地试玩，进度自动保存。开局后只能继续本局。":"确认后，小队将自行行动。"):
          (solWeb?"读序章不消耗额度。":hasAI?"读序章不收费。":edition10?"本地试玩，读完序章再决定是否出发。":"可以来回翻页，剧情尚未开始。")}
      </div>
      <div className="arrival-buttons">
        <button className="secondary" type="button" disabled={!page||blocked} onClick={()=>move(-1)}>
          <Icon name="left" size={15}/>上一页</button>
        {final?<button className="primary" type="button" disabled={!canConfirm||blocked||!members.length} key="confirm"
          aria-describedby={costId} onClick={e=>{if(e.detail<2)void start()}}>
          <Icon name="play" size={17}/>{blocked?"正在进入…":"开始行动"}</button>:
          <button className="primary" type="button" key="read" disabled={blocked} onClick={()=>move(1)}>
            {page===last-1?"查看任务":"下一页"}<Icon name="right" size={16}/></button>}
      </div>
    </footer>
  </dialog>;
}
