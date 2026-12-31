import { useEffect, useMemo, useRef, useState } from "react";
import type { UiView } from "../types";
import { scenarioInfo } from "../scenarioInfo";
import { Dialog, Icon, Portrait } from "./Interface";
import { buildLedger, type Leaf } from "./storyPages";
import "./storyLedger.css";
import { OnTheScene } from "./live/OnTheScene";

const filters=["要点","原文","对话","行动与线索"] as const;
type Filter=typeof filters[number];
type Props={view:UiView;resume:boolean;onClose:()=>void};
const range=(a:number,b:number)=>a===b?"第 "+a+" 回合":"第 "+a+"–"+b+" 回合";
export function StoryLedger({view,resume,onClose}:Props){
  const info=useMemo(()=>scenarioInfo(view.world_id),[view.world_id]);
  const {chapters,leaves,highlights}=useMemo(()=>buildLedger(view),[view]);
  const [scope,changeScope]=useState<number|"all"|"start">(leaves.length?"all":"start");
  const [filter,changeFilter]=useState<Filter>("要点");
  const [query,changeQuery]=useState("");
  const [speaker,changeSpeaker]=useState("");
  const speakers=useMemo(()=>Array.from(new Set(leaves.filter(l=>l.kind==="台词" &&
    (typeof scope!=="number"||scope===l.chapter)).map(l=>l.speaker).filter(Boolean))),[leaves,scope]);
  const pane=useRef<HTMLDivElement>(null), target=useRef<string|null>(null);
  const select=(index:typeof scope)=>{
    target.current=null;
    changeScope(index);changeSpeaker("");changeQuery("");changeFilter(index==="all"?"要点":"原文");
    if(pane.current)pane.current.scrollTop=0;
  };
  const focus=(l:Leaf)=>{
    target.current=l.key;
    changeScope(l.chapter);changeSpeaker("");changeFilter("原文");changeQuery("");
  };
  const needle=query.trim().toLowerCase();
  const preview=scope==="all"&&filter==="要点"&&!needle;
  const content=(preview?highlights:leaves).filter(l=>{
    if(typeof scope==="number"&&scope!==l.chapter)return false;
    if(!needle&&filter==="要点"&&scope!=="all"&&!highlights.includes(l))return false;
    if(filter==="对话"&&(l.kind!=="台词"||speaker&&l.speaker!==speaker))return false;
    if(filter==="行动与线索"&&l.kind!=="行动"&&l.kind!=="线索"&&l.kind!=="结果"&&l.kind!=="现场记录")return false;
    return !needle||[l.speaker,l.relation,l.text,l.title,l.room,l.question,chapters[l.chapter]?.title]
      .some(val=>val?.toLowerCase().includes(needle));
  });
  const byChapter=new Map<number,Leaf[]>();
  for(const l of content){
    if(!byChapter.has(l.chapter))byChapter.set(l.chapter,[]);
    byChapter.get(l.chapter)!.push(l);
  }
  const blocks=[...byChapter];
  if(preview)blocks.reverse();
  useEffect(()=>{
    const scroll=pane.current;
    if(!scroll)return;
    const item=target.current?Array.from(scroll.querySelectorAll<HTMLElement>("[data-record]"))
      .find(row=>row.dataset.record===target.current):undefined;
    if(item){
      scroll.scrollTop+=item.getBoundingClientRect().top-scroll.getBoundingClientRect().top-Math.min(126,scroll.clientHeight*.26);
      item.focus({preventScroll:true});
    }else scroll.scrollTop=0;
    target.current=null;
  },[scope,query,filter,speaker]);
  const visible=leaves[leaves.length-1]?.round;
  const end=!!view.world_ended||view.growth.world_ended;
  return <Dialog className="journal" title="剧情回顾" onClose={onClose}>
    <div className="journal-layout">
      <nav className="journal-index" aria-label="已播章节">
        <div className="jr-book"><strong>{view.world_name||view.world_id}</strong><small>{info.subtitle}</small></div>
        <button type="button" aria-current={scope==="start"} onClick={()=>select("start")}><Icon name="book" size={16}/>序章与人物</button>
        <button type="button" aria-current={scope==="all"} onClick={()=>select("all")}><Icon name="log" size={16}/>本局前情</button>
        {chapters.length>0&&<select className="jr-pick" aria-label="跳转到已播章节"
          value={typeof scope==="number"?String(scope):""}
          onChange={e=>{if(e.target.value!=="")select(Number(e.target.value))}}>
          <option disabled value="">选章节</option>
          {chapters.map((c,i)=><option value={i} key={i}>{c.title}　{range(c.first,c.last)}</option>)}
        </select>}
        {chapters.map((c,i)=><button className="jr-chapter" type="button" key={i} aria-current={scope===i} onClick={()=>select(i)}>
          <span>{c.title}</span><small>{range(c.first,c.last)}</small>
        </button>)}
      </nav>
      <section className="journal-reader">
        {scope!=="start"&&<div className="jr-tools">
          <div role="group" aria-label="记录类型">{filters.map(f=><button type="button" aria-pressed={filter===f} key={f}
            onClick={()=>{changeFilter(f);changeSpeaker("");if(f==="要点")changeQuery("")}}>{f}</button>)}</div>
          {filter==="对话"&&speakers.length>0&&<select className="jr-speakers" aria-label="按发言人查看" value={speaker}
            onChange={e=>changeSpeaker(e.target.value)}>
            <option value="">所有发言人</option>
            {speakers.map(n=><option key={n} value={n}>{n}</option>)}
          </select>}
          <input type="search" value={query} aria-label="查找已播剧情" placeholder="查人名、物品、地点" onChange={e=>{
            if(e.target.value&&filter==="要点")changeFilter("原文");changeQuery(e.target.value);
          }}/>
        </div>}
        <div className="journal-pages" ref={pane} tabIndex={0} aria-label={scope==="start"?"序章与人物":"已播记录"}>
          {scope==="start"?<article className="jr-prologue">
            <small>序章　/　{info.genre}</small>
            <h3>{view.world_name} · {info.subtitle}</h3>
            <p className="jr-lead">{info.synopsis}</p>
            {info.acts.map((a,i)=><section key={i}><h4>{a.title}</h4><p>{a.body}</p></section>)}
            {!!info.cast.length&&<h4>开场人物</h4>}
            {info.cast.map(c=><div key={c.name} className="jr-cast"><strong>{c.name}</strong><span>{c.role}</span><p>{c.note}</p></div>)}
            <p className="jr-lead">{info.question}</p>
          </article>:<>
            {preview&&<p className="jr-hint">最近一幕排在最前。点「看现场」可查当时的原话和行动。</p>}
            {blocks.map(([n,items])=>{
              const c=chapters[n];
              return <article key={n}>
                <header className="jr-title"><div><small>{range(c.first,c.last)}　{c.rooms.join(" / ")}</small>
                  <h3>{c.title}</h3></div>
                  {scope==="all"&&<button type="button" onClick={()=>select(n)}>整幕<Icon name="right" size={14}/></button>}
                </header>
                {items.map((l,i)=>{
                  const actor=l.person?view.characters.find(p=>p.id===l.person):null;
                  const showRoom=i===0 || l.room!==items[i-1]?.room || l.round!==items[i-1]?.round;
                  return <div key={l.key} data-when={l.round} data-record={l.key} tabIndex={-1} className={"jr-line jr-"+l.kind}>
                    {showRoom&&<div className="jr-when"><span>第 {l.round} 回合</span>{l.room&&<span><Icon name="pin" size={13}/>{l.room}</span>}</div>}
                    <div className="jr-item">
                      <div className="jr-who">
                        {actor?<Portrait person={actor}/>:<Icon name={l.kind==="台词"?"team":l.kind==="行动"?"arrow":l.kind==="结果"?"check":l.kind==="旁白"?"book":"note"} size={16}/>}
                        <b>{l.speaker}</b>
                        {l.relation&&<em>{l.relation}</em>}
                        {l.kind==="线索"&&l.speaker!=="线索"&&<em>发现线索</em>}
                        {l.title&&<span>{l.title}</span>}
                        {filter!=="原文"||needle?<button type="button" onClick={()=>focus(l)}>看现场</button>:null}
                      </div>
                      {l.question&&<blockquote>{l.question}</blockquote>}
                      <p>{l.text}</p>
                      {l.sight&&<OnTheScene value={l.sight} speaker={l.speaker}/>}
                    </div>
                  </div>;
                })}
              </article>;
            })}
            {!content.length&&<div className="jr-zero"><Icon name="book" size={28}/>
              <p>{needle?"这段已播剧情里没有找到相关记录。":!leaves.length?"尚无已播记录。可以先读一遍序章。":"这段剧情里还没有此类记录。"}</p>
              <button type="button" onClick={()=>select(!leaves.length?"start":"all")}>{leaves.length?"查看本局前情":"阅读序章"}</button>
            </div>}
          </>}
        </div>
      </section>
    </div>
    <footer className="jr-foot">
      <span>{end?"本局已结束":resume?"回顾时已暂停":"保留暂停"}{visible?" · 已播至第 "+visible+" 回合":""}</span>
      <button type="button" className="primary" onClick={onClose}><Icon name={resume?"play":"left"} size={16}/>{resume?"继续观看":end?"返回结算":"返回直播"}</button>
    </footer>
  </Dialog>;
}

