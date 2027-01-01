import { useEffect, useMemo, useRef, useState } from "react";
import { narrateEvent } from "../narrative";
import { makeFeed } from "./live/conversation";
import { CheckRoll } from "./live/CheckRoll";
import { hotelNotes } from "./live/hotelNotes";
import { cycleStart } from "./live/sequence";
import "./live/conversation.css";
import { OnTheScene } from "./live/OnTheScene";
import type { UiView } from "../types";
import { Icon, Portrait } from "./Interface";
import { case08, edition08 } from "../scenarioInfo";
import { Novel, StoryReader } from "./live/Novel";

// 视觉小说模式的世界名单：内置自定义剧本 + localStorage 扩展（mgs-novel-worlds）。
const novelWorlds=()=>{
  const ids=["雾栖镇的春天","GLM"];
  try{
    const extra=JSON.parse(localStorage.getItem("mgs-novel-worlds")||"[]");
    if(Array.isArray(extra))for(const id of extra)if(typeof id==="string")ids.push(id);
  }catch{/* 名单损坏时只用内置 */}
  return new Set(ids);
};

export function ObjectiveProgress({ view }: { view: UiView }) {
  const goals=view.public_objectives??[],done=goals.filter(goal=>goal.completed).length;
  return <section className="objectives" aria-label="公开目标">
    <div className="panel-head"><h2><Icon name="target"/>公开目标</h2><span>{done} / {goals.length}</span></div>
    {!goals.length&&<p className="muted">暂无公开目标，留意剧情中的新线索。</p>}
    {goals.map((goal,i)=><div key={i} className={goal.completed?"objective done":"objective"}>
      <span aria-label={goal.completed?"已完成":"待完成"}>{goal.completed?<Icon name="check" size={13}/>:i+1}</span>
      {goal.description}
    </div>)}
  </section>;
}

export function TextLive({ view }: { view: UiView }) {
  const ref=useRef<HTMLOListElement>(null);
  // 零点退房保留查证笔记切换；其余世界剧情、对话、判定合并成一条时间线。
  const [notes,setNotes]=useState(false);
  const canNotes=view.world_id==="零点退房";
  const [frozen,setFrozen]=useState<UiView|null>(null);
  const visible=frozen??view;
  const [reading,setReading]=useState<UiView|null>(null);
  const asNovel=((edition08&&!!case08(view.world_id))||novelWorlds().has(view.world_id))&&!notes;
  const bookRows=useMemo(()=>reading?makeFeed(reading,"综合",narrateEvent):[],[reading]);
  const rows=useMemo(()=>notes?hotelNotes(visible):makeFeed(visible,"综合",narrateEvent),[visible,notes]);
  const cycle=useMemo(()=>view.events[cycleStart(view.events)-1]?.event_id,[view]);
  useEffect(()=>{setFrozen(null);setReading(null);setNotes(false)},[view.world_id,cycle]);
  useEffect(()=>{
    const list=ref.current;
    if(list&&!frozen)list.scrollTop=list.scrollHeight;
  },[rows,frozen]);
  // 只给实时新到的判定播掷骰动画：旧存档/回看里的判定直接是静态骰面。
  const [fresh,setFresh]=useState<Set<string>>(new Set());
  const seen=useRef<Set<string>|null>(null);
  const freshTimer=useRef<number|null>(null);
  useEffect(()=>{
    const keys=rows.filter(r=>r.kind==="判定").map(r=>r.key);
    if(seen.current===null){seen.current=new Set(keys);return;}
    const added=keys.filter(k=>!seen.current!.has(k));
    for(const k of keys)seen.current.add(k);
    if(!added.length)return;
    setFresh(prev=>{const next=new Set(prev);for(const k of added)next.add(k);return next;});
    if(freshTimer.current)window.clearTimeout(freshTimer.current);
    freshTimer.current=window.setTimeout(()=>{setFresh(new Set());freshTimer.current=null;},2200);
  },[rows]);
  useEffect(()=>()=>{if(freshTimer.current)window.clearTimeout(freshTimer.current)},[]);
  const threats=(view.enemies??[]).filter(e=>e.scene_id===view.scene_id&&e.hp>0);
  return <section className="text-live" aria-label="文字直播">
    {threats.length>0&&<div className="danger-line"><Icon name="alert"/>威胁 × {threats.length} {threats.map(e=><span key={e.enemy_id}>{e.name} · 生命 {e.hp}/{e.max_hp} · 攻 {e.attack} / 防 {e.defense}</span>)}</div>}
    <div className="feed-caption">
      {canNotes&&<div className="feed-filters" role="group" aria-label="直播内容">
        <button aria-pressed={!notes} onClick={()=>{setNotes(false);setFrozen(null)}}>剧情</button>
        <button aria-pressed={notes} onClick={()=>{setNotes(true);setFrozen(null)}}>查证笔记</button>
      </div>}
      {asNovel&&<button className="link novel-expand" title="从序章连读到已播进度，游戏仍会推进" onClick={()=>setReading(visible)}><Icon name="book" size={14}/>连读</button>}
      <button className="link follow-toggle" onClick={()=>setFrozen(frozen?null:view)}
        title="仅停止文字滚动，游戏仍会推进">
        <Icon name={frozen?"down":"pause"} size={14}/>{frozen?"回到最新":"暂停跟随"}
      </button>
    </div>
    {reading&&<StoryReader view={reading} rows={bookRows} onClose={()=>setReading(null)}/>}
    <ol ref={ref} className={"story-feed"+(asNovel?" novel-roll":"")} aria-live={frozen?"off":"polite"} aria-relevant="additions" tabIndex={0} aria-label="直播字幕"
      onWheel={e=>{if(e.deltaY<0&&!frozen)setFrozen(view)}}
      onKeyDown={e=>{if(["PageUp","Home","ArrowUp"].includes(e.key)&&!frozen)setFrozen(view)}}
      onTouchMove={()=>{if(!frozen)setFrozen(view)}}>
      {!rows.length&&<li className="story-blank">{notes?"听完前台的说法，第一条证词会记在这里。":"小队正在调查，留意下一条线索。"}</li>}
      {asNovel?<Novel view={visible} rows={rows} pause={()=>{if(!frozen)setFrozen(view)}} fresh={fresh}/>:rows.map((line,i)=>{
        const who=line.person&&visible.characters.find(c=>c.id===line.person);
        const speaking=line.kind==="台词";
        const narration=line.kind==="旁白";
        const judging=line.kind==="判定"&&!!line.check;
        const crossing=line.kind==="转场";
        const icon=narration?"book":speaking?"team":line.kind==="私聊"?"eye":line.kind==="线索"?"note":
          judging?"target":crossing?"compass":line.tone==="InterventionUsed"?"power":"compass";
        return <li key={line.key} data-kind={line.kind}
          className={(narration?"narrator ":speaking?"speaker ":"")+(line.kind==="决策"?"meta-row ":"")+(i===rows.length-1?"current":"")}>
          <span className="turn-id">第 {line.round} 回合</span>
          {who?<Portrait person={who}/>:<span className="story-icon"><Icon name={icon} size={17}/></span>}
          <div className="feed-words">{line.speaker&&!judging&&<b>{line.speaker}
            {crossing&&<span className="feed-address">转场</span>}
            {line.relation&&<span className="feed-address">{line.relation}</span>}
            {speaking&&!line.relation&&line.person===undefined&&<span className="feed-address">剧中人</span>}</b>}
            {judging?<CheckRoll row={line} fresh={fresh.has(line.key)}/>:<>
              {line.question&&<details className="feed-question"><summary>前一句</summary>{line.question}</details>}
              <p>{line.text}</p>
              {line.sight&&<OnTheScene value={line.sight} speaker={line.speaker||"队员"}
                onRead={()=>{if(!frozen)setFrozen(view)}}/>}
            </>}
          </div>
        </li>;
      })}
    </ol>
  </section>;
}
