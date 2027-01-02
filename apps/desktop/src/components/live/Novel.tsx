import { Fragment, useEffect, useMemo, useRef, useState } from "react";
import type { UiView } from "../../types";
import { scenarioInfo } from "../../scenarioInfo";
import { Icon, Dialog } from "../Interface";
import type { FeedLine } from "./conversation";
import { CheckRoll } from "./CheckRoll";
import { OnTheScene } from "./OnTheScene";
import { StoryPicture } from "./StoryPicture";
import "./novel.css";

const names=["#f7c784","#9bcaff","#83debc","#efac99","#cfbcfc","#ace3eb"];
const terminal=/[。！？…“”」』.!?]$/;
const speak=(s:string)=>/^“.*”$/s.test(s)?s:"“"+s+"”";

type Page = { title:string; room:string; entries:FeedLine[]; id:string; multi:boolean };
// Start a new paragraph at a camera cut. Never infer "B replies to A" by adjacency.
export function chapters(view:UiView, rows:readonly FeedLine[]):Page[] {
  const cues = new Map(view.events.map(e=>[e.event_id,e]));
  const result:Page[]=[];
  let currentChapter="";
  for(const row of rows) {
    if (!row.text.trim()) continue;
    const event=cues.get(row.key.replace(/-npc$/,""));
    const explicit = row.chapter || (event?.visibility==="public" && event.payload.content_hidden!==true &&
      !row.key.endsWith("-npc") && typeof event.payload.chapter==="string" ? event.payload.chapter : "");
    // 同一章只在开头出现一次；换章（通常是换场景）才另起一节。
    const chapterCut=!!explicit && explicit!==currentChapter;
    if(chapterCut)currentChapter=explicit;
    let last=result[result.length-1];
    const room=row.room || last?.room || "";
    // 原开篇没有地点标注、后续同一场景的旁白补上地点：并入原节而不是另起一节。
    if(last && !last.room && room && !chapterCut && !(row.split!=null && last.multi!==!!row.split)) last.room=room;
    else if(!last || chapterCut || (room!==last.room && room) || (row.split!=null && last.multi!==!!row.split)){
      last={id:row.key, title:chapterCut?explicit:"",room,entries:[],multi:!!row.split};
      result.push(last);
    }
    last.entries.push(row);
  }
  return result;
}

function Words({row,view,pause,fresh}:{row:FeedLine;view:UiView;pause:()=>void;fresh?:boolean}) {
  if(row.kind==="判定" && row.check) return <CheckRoll row={row} fresh={fresh}/>;
  if(row.kind==="转场") return <div className="novel-transit">
    <div className="transit-route">
      <span>{row.transition?.from||""}</span><i>→</i><span className="transit-to">{row.transition?.to||""}</span>
    </div>
    <p className="transit-detail">{row.speaker&&<strong>{row.speaker}　</strong>}{row.text}</p>
  </div>;
  if(row.kind==="决策") return <p className="novel-meta">{row.text}</p>;
  const speech=row.kind==="台词",acting=row.kind==="行动",mail=row.kind==="私聊";
  // 结算类事件是次级信息：伤害用小号浅色条，击倒/倒下用强调色。
  const settle=row.tone==="DamageApplied"||row.tone==="EnemyDamaged";
  const fell=row.tone==="EnemyDefeated"||row.tone==="CharacterDied";
  const order=view.characters.findIndex(c=>c.id===row.person);
  const person=row.speaker || (order>=0?view.characters[order].name:"");
  if(mail) return <p className="novel-hush"><Icon name="eye" size={13}/>{person}{row.text}</p>;
  if(speech) return <><p className="novel-speech">
    <strong style={{color:order<0?"#d9b98a":names[order%names.length]}}>{person}</strong>
    {speak(row.text)}
  </p>{row.sight&&<OnTheScene value={row.sight} speaker={person||"队员"} onRead={pause}/>}</>;
  const lines=row.text.split(/\n+/).map(s=>s.trim()).filter(Boolean);
  return <>{lines.map((p,i)=><p key={i} className={acting?"novel-move":settle?"novel-settle":fell?"novel-fell":
    row.kind==="线索"?"novel-evidence":!row.kind?"novel-entry":undefined}>
    {acting && !i && person && !p.startsWith(person) ? <strong style={{color:order<0?"#8ed6d2":names[order%names.length]}}>{person}</strong>:null}
    {p}{acting&&!terminal.test(p)?"。":""}
  </p>)}</>;
}

type Props={view:UiView;rows:readonly FeedLine[];pause:()=>void;full?:boolean;fresh?:ReadonlySet<string>};
export function Novel({view,rows,pause,full,fresh}:Props){
  const sections=useMemo(()=>chapters(view,rows),[view,rows]);
  let lastIllustration="";
  return <>{sections.map((group,index)=>
    <li key={group.id} className="novel-section" data-location={group.room}>
      {(group.title||group.room)&& <div className={"novel-cut"+(group.multi?" is-parallel":"")}>
        {group.title&&<span>{group.title}</span>}
        {group.room&&<span><Icon name="target" size={12}/>{group.room}</span>}
        <small>第 {group.entries[0].round} 回合</small>
      </div>}
      {group.entries.map((row,i)=>{
        const illustration=row.image&&row.image!==lastIllustration?row.image:"";
        if(row.image)lastIllustration=row.image;
        return <Fragment key={row.key}>
          {illustration&&<StoryPicture image={illustration}/>}
          <div data-kind={row.kind} data-round={row.round}
            className={"novel-paragraph"+(!full&&index===sections.length-1&&i===group.entries.length-1?" active-para":"")}>
            <Words row={row} view={view} pause={pause} fresh={!!fresh?.has(row.key)}/>
          </div>
        </Fragment>;
      })}
    </li>)}</>;
}

// Snapshot on entry. No server request and no later script, omniscient review or private payload.
export function StoryReader({view,rows,onClose}:{view:UiView;rows:FeedLine[];onClose:()=>void}) {
  const intro=scenarioInfo(view.world_id);
  const article=useRef<HTMLOListElement>(null);
  const [size,setSize]=useState(18);
  const [serif,setSerif]=useState(true);
  const [percent,setPercent]=useState(0);
  const page=useMemo(()=>chapters(view,rows),[view,rows]);
  const jumps=page.map((p,i)=>({i,title:p.title})).filter(p=>p.title);
  const go=(i:number)=>{
    const reader=article.current;
    if(!reader)return;
    const section=reader.querySelectorAll<HTMLElement>(".novel-section")[i];
    if(i<0)reader.scrollTop=0;
    else if(!section)reader.scrollTop=reader.scrollHeight;
    else reader.scrollTop+=section.getBoundingClientRect().top-reader.getBoundingClientRect().top-15;
  };
  const track=()=>{
    const el=article.current;
    if(el)setPercent(el.scrollHeight<=el.clientHeight?100:Math.min(100,Math.round(100*el.scrollTop/(el.scrollHeight-el.clientHeight))));
  };
  useEffect(()=>{track()},[size,serif]);
  return <Dialog title={view.world_id+" · 连读"} onClose={onClose} className="novel-dialog">
    <div className="novel-tools">
      <select aria-label="跳到已播章节" value="" onChange={e=>{if(e.target.value)go(Number(e.target.value))}}>
        <option value="" disabled>已播章节</option><option value={-1}>序章</option>
        {jumps.map(j=><option key={j.i} value={j.i}>{j.title}</option>)}
        <option value={page.length}>读到最新</option>
      </select>
      <button className="link" onClick={()=>setSerif(!serif)}>{serif?"宋体":"黑体"}</button>
      <button className="link" aria-label="减小字号" onClick={()=>setSize(s=>Math.max(15,s-1))} disabled={size<=15}>A−</button>
      <button className="link" aria-label="增大字号" onClick={()=>setSize(s=>Math.min(26,s+1))} disabled={size>=26}>A+</button>
      <span>{percent}%</span>
    </div>
    <div className="novel-progress"><i style={{width:percent+"%"}}/></div>
    <ol ref={article} onScroll={track} aria-label="已播故事正文" tabIndex={0}
      className={"story-feed novel-roll full-novel"+(serif?" novel-serif":"")} style={{fontSize:size}}>
      <li className="novel-opening">
        <small>序章　·　{intro.subtitle}</small>
        {intro.acts.map(a=><div key={a.title}>{a.body.split(/\n+/).map((p,i)=><p key={i}>{p}</p>)}</div>)}
        <aside><span>主神的嘱咐　·　仅轮回者可见</span>{intro.question}</aside>
      </li>
      <Novel view={view} rows={rows} pause={()=>undefined} full/>
      <li className="novel-tail">已读至打开时的进度　·　第 {rows[rows.length-1]?.round??view.round} 回合</li>
    </ol>
  </Dialog>;
}
