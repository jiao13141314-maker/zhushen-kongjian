import { useLayoutEffect, useMemo, useRef, useState } from "react";
import { createPortal } from "react-dom";
import type { MatchPlayer, MatchView, UiView } from "../../types";
import { Icon } from "../Interface";
import { actionText, armor, beatKey, countVotes, currentIncident, describePlayer, hasEcho, incidentLabels, matchAt, moveOf, publicName, publicRole, team } from "./match";
import { drawMatchPlayer } from "./matchArt";
import { showSpeech, SpeechBubble, SpeechControls } from "./SpeechBubble";
import { speakerId, type SpeakerPoint } from "./speakers";
import { LiveCaption, VoiceControl, useLiveCaptions, type SubtitleUpdate } from "./LiveCaptions";
import "./match.css";

type Props = { match: MatchView; view: UiView; paused?: boolean; onSubtitle?: SubtitleUpdate };
type Focus = { selected: string; choose: (id: string) => void };

function Score({ name, value, goal, won }: { name: string; value: number; goal?: number; won: boolean }) {
  return <div className="ml-score">
    {won ? <Icon name="award" size={17}/> : <i/>}<b>{name}</b>
    <div className="ml-progress">{!!goal && <span style={{width: Math.max(0,Math.min(100,100 * value / goal)) + "%"}}/>}</div>
    <span><strong>{value}</strong>{!!goal && " / " + goal}</span>
  </div>;
}

function Player({ p, match, selected, choose, votes }: Focus & { p: MatchPlayer; match: MatchView; votes?: number }) {
  const who = describePlayer(p, match);
  const isSeat = match.mode === "deduction";
  const isSolo = match.mode === "free";
  const pct = armor(p);
  const idx = match.players.indexOf(p);
  const won = match.winner === p.name || match.winner === p.id;
  const playerName = isSeat ? (idx + 1) + " " + p.name : p.name;
  const action = actionText(p, match);
  const targetAt = action.indexOf("→");
  const blocked = targetAt > 0 && action.endsWith(" · 被挡");
  return <button className={"ml-player" + (p.alive ? "" : " is-out")} type="button" aria-pressed={selected === p.id}
    aria-label={who} data-player={p.id} data-move={moveOf(p,match.mode)} title={who} onClick={() => choose(p.id)}>
    {isSolo && <Score name={p.name} value={p.score ?? 0} goal={match.goal} won={won}/>}
    <div className="ml-figure">
      <canvas data-index={idx} aria-hidden="true" width={90} height={64}/>
      {hasEcho(match,p.id) && <span className="ml-echo" title="回声席" aria-label="回声席">
        <svg viewBox="0 0 16 14" width="15" height="13" stroke="currentColor" strokeWidth="1.8" fill="none" aria-hidden="true">
          <path d="M2 5v4m3-7v10M8 0v14m3-11v8m3-6v4"/>
        </svg>
      </span>}
    </div>
    <div className="ml-label">
      {!isSolo && <b>{playerName}</b>}
      {isSeat ? <span className="ml-vote">{!!votes && <em>{votes}票</em>}{action}</span> :
        <>
          <span className="ml-action">{targetAt < 0 ? action :
            <>{action.slice(0,targetAt)}<span>{action.slice(targetAt, blocked ? -5 : undefined)}</span>
              {blocked && <span className="ml-blocked">被挡</span>}</>}</span>
          {pct != null && <div className="ml-armor" aria-label={"竞技护甲 " + p.hp + "/" + p.max_hp}>
            <i style={{width:pct+"%"}} className={pct<=30 ? "low" : ""}/>
          </div>}
        </>}
    </div>
  </button>;
}

function Teams({ match,...focus }: Focus & {match: MatchView}) {
  return <>
    {["青队","赤队"].map((side,i) => {
      const {roster,score} = team(match.players,side);
      return <section key={side} className={"ml-pane " + (i ? "ml-red" : "ml-blue")} aria-label={side}>
        <Score name={side} value={score} goal={match.goal} won={match.winner===side}/>
        <div className="ml-lineup">
          {roster.map(p => <Player key={p.id} p={p} match={match} {...focus}/>)}
        </div>
      </section>;
    })}
  </>;
}

function Arena({match,...focus}: Focus & {match:MatchView}) {
  const players = match.players.slice(0,4);
  return <>
    {players.map(p => <section key={p.id} className="ml-pane ml-star" aria-label={p.name+"的视角"}>
      <Player p={p} match={match} {...focus}/>
    </section>)}
    {players.length === 3 && <aside className="ml-ranking">
      <b><Icon name="award" size={16}/>碎片排名</b>
      {[...players].sort((a,b)=>(b.score??0)-(a.score??0)).map(p =>
        <span key={p.id}><span>{p.name}</span><strong>{p.score ?? 0}</strong></span>)}
    </aside>}
  </>;
}

function Manor({match,speaker,...focus}: Focus & {match:MatchView; speaker?:MatchPlayer}) {
  const votes = countVotes(match.players);
  const half = Math.ceil(match.players.length/2);
  const choice = match.players.find(p=>p.id===focus.selected) ?? speaker;
  const role = choice && publicRole(choice);
  const bench = (list: MatchPlayer[]) => <div className="ml-bench">
    {list.map(p => <Player p={p} key={p.id} match={match} votes={votes.get(p.id)} {...focus}/>)}
  </div>;
  const words = choice?.speech || (choice ? actionText(choice,match) : match.headline);
  return <>
    {bench(match.players.slice(0,half))}
    <div className="ml-table" title={words}>
      <b>{choice?.name ?? match.phase}{role && " · " + role}</b>
      <span>{words}</span>
    </div>
    {bench(match.players.slice(half))}
  </>;
}

export function MatchLive({match:snapshot,view,paused=false,onSubtitle}:Props) {
  const [wide,setWide] = useState(false);
  const [rate,setRate] = useState(1);
  const [selected,select] = useState("");
  const [speakerIndex,setSpeaker] = useState(0);
  const [replaying,setReplay] = useState(false);
  const [expanded,expand] = useState(false);
  const screen = useRef<HTMLDivElement>(null);
  const speech = useRef<HTMLDivElement>(null);
  const dialog = useRef<HTMLDialogElement>(null);
  const clock = useRef({ elapsed:0, manual:false });
  const key = beatKey(snapshot,view.round);
  useLayoutEffect(() => {
    clock.current = { elapsed:0, manual:false };
    setSpeaker(0); setReplay(false); select(""); expand(false);
  },[key]);
  const playback = useLiveCaptions(view,onSubtitle,()=>clock.current.elapsed<3100);
  const {player:captions,held,line:caption} = playback;
  const match=useMemo(()=>matchAt(view,snapshot,playback.cursor),[view,snapshot,playback.cursor]);
  const {hold} = playback;
  useLayoutEffect(()=>{
    const skip=()=>{
      clock.current.elapsed=Math.max(clock.current.elapsed,3100);
      clock.current.manual=false;
      captions.skip();
      setReplay(false);
      hold(false);
    };
    window.addEventListener("mgs-next-round",skip);
    return ()=>window.removeEventListener("mgs-next-round",skip);
  },[captions,hold]);
  const speaking = match.players.filter(p => p.speech);
  const speaker = caption ? (caption.kind==="台词" ? match.players.find(p=>p.id===speakerId(view,caption)) : undefined)
    : speaking[speakerIndex % Math.max(1,speaking.length)];
  const player = match.players.find(p=>p.id===selected);
  const focus = { selected, choose: (id:string) => { select(id===selected ? "" : id); expand(id!==selected); } };
  const ended = !!match.winner || view.growth.world_ended;
  const winner = publicName(match.players,match.winner);
  const headline = player ? describePlayer(player,match) : match.headline;
  const phase = held ? "直播暂停" : paused && !replaying ? "已暂停" : replaying ? "回看中" : match.phase;
  const count = match.players.length;
  const incident = currentIncident(match, view.round);

  useLayoutEffect(() => {
    const el=dialog.current;
    if (view.prompt && wide) { el?.close(); setWide(false); }
    else if (wide && el && !el.open) el.showModal();
  },[view.prompt,wide]);

  useLayoutEffect(() => {
    const root = screen.current;
    if (!root) return;
    const seats = match.mode==="deduction";
    const figures = Array.from(root.querySelectorAll("canvas[data-index]")).flatMap(canvas=>{
      const c = canvas as HTMLCanvasElement;
      const ctx=c.getContext("2d");
      const index=Number(c.dataset.index);
      return ctx && match.players[index] ? [{ctx, index, p:match.players[index]}] : [];
    });
    const resize = () => {
      for (const {ctx:{canvas:c}} of figures) {
        const h = seats ? 47 : 64;
        c.width = Math.max(seats ? 48 : 60, Math.round(h * c.clientWidth / Math.max(1,c.clientHeight)));
        c.height = h;
      }
    };
    const time = clock.current;
    const draw = () => {
      const id=speakerId(view,captions.presented);
      let anchor:SpeakerPoint|undefined;
      for (const {ctx,index,p} of figures) {
        const head=drawMatchPlayer(ctx,p,match,index,time.elapsed,id ? id===p.id : selected ? p.id===selected : seats && speaker?.id===p.id);
        if(p.id!==id || !head || !speech.current)continue;
        const row=seats?index>=Math.ceil(match.players.length/2):match.mode==="free" && index>=2;
        speech.current.dataset.row=row?"bottom":"top";
        const c=ctx.canvas, board=root.getBoundingClientRect(), box=c.getBoundingClientRect();
        const scale=Math.min(box.width/c.width,box.height/c.height);
        anchor={x:(box.left-board.left+box.width/2+(head.x-c.width/2)*scale)/board.width,
          y:(box.bottom-board.top-(c.height-head.y)*scale)/board.height,source:"person"};
      }
      showSpeech(speech.current,captions,anchor);
    };
    const observer = new ResizeObserver(()=>{resize();draw();});
    observer.observe(root);
    resize(); draw();
    const frozen = held || (paused && !time.manual && !captions.replaying);
    captions.setPaused(frozen);
    if (frozen) return () => observer.disconnect();
    captions.tick(performance.now(),rate,null,time.elapsed<3100);
    let last=performance.now(), handle=0, line=Math.floor(time.elapsed/5000);
    const tick = (now:number) => {
      handle=requestAnimationFrame(tick);
      if (now-last < (time.elapsed<3100 ? 32 : 75)) return;
      time.elapsed+=Math.min(120,now-last)*rate*.72; last=now;
      const reading=captions.tick(now,rate,null,time.elapsed<3100);
      draw();
      if (seats && !reading && speaking.length>1 && Math.floor(time.elapsed/5000)!==line) {
        line=Math.floor(time.elapsed/5000);
        setSpeaker(line%speaking.length);
      }
      if (time.manual && time.elapsed>=3100 && !reading) {
        time.manual=false;
        setReplay(false);
      }
    };
    handle=requestAnimationFrame(tick);
    return ()=>{cancelAnimationFrame(handle);observer.disconnect();};
  },[key,match,rate,paused,held,captions,wide,selected,speaker?.id,speaking.length,replaying,view]);

  const replay = () => {
    playback.hold(false);
    captions.rewind(view.round);
    clock.current.elapsed=0;clock.current.manual=true;
    setSpeaker(0);setReplay(true);
  };

  const stage=<section className="match-live" aria-label="像素对局直播" data-mode={match.mode}
    data-playing={playback.busy} data-held={held}>
    <div className="ml-toolbar">
      <strong>{view.world_name||view.world_id}</strong>
      {playback.chapter && <span className="lv-chapter" title={playback.chapter}>{playback.chapter}</span>}
      <span title={phase}>{/^第\s*\d+\s*(拍|日|夜)/.test(phase) ? phase : "第 " + view.round + " 回合" + (phase ? " · " + phase : "")}</span>
      <div className="ml-tools">
        <SpeechControls node={speech} player={captions} hold={hold} held={held} paused={paused && !replaying}/>
        <VoiceControl playback={playback} paused={paused && !replaying}/>
        <button type="button" aria-label="重看本回合" disabled={!!view.prompt} onClick={replay} title="重看本回合动作">
          <Icon name="reset" size={15}/><span>重看</span>
        </button>
        <button type="button" aria-label={"画面速度 " + rate + " 倍"} title="画面速度"
          onClick={()=>setRate(rate===1 ? 2 : rate===2 ? .5 : 1)}>{rate}×</button>
        <button type="button" aria-label={wide ? "退出放大" : "放大画面"} disabled={!!view.prompt}
          title={wide ? "退出放大 (Esc)" : "放大画面"} onClick={()=>wide ? dialog.current?.close() : setWide(true)}>
          <svg width="16" height="16" fill="none" stroke="currentColor" strokeWidth="1.6" viewBox="0 0 20 20" aria-hidden="true">
            <path d={wide ? "M2 7h5V2m6 0v5h5m0 6h-5v5M7 18v-5H2" : "M2 7V2h5m6 0h5v5m0 6v5h-5M7 18H2v-5"}/>
          </svg>
        </button>
      </div>
    </div>
    <div ref={screen} className={"ml-field ml-"+match.mode} data-count={count}>
      {match.mode==="teams" ? <Teams match={match} {...focus}/> : match.mode==="free"
        ? <Arena match={match} {...focus}/> : <Manor match={match} speaker={speaker} {...focus}/>}
      <SpeechBubble node={speech}/>
    </div>
    {incident && <aside key={incident.round+"-"+incident.status} role="status" className="ml-signal"
      aria-atomic="true" data-incident={incident.status}>
      <span><Icon size={15} name={incident.status==="omen" ? "eye" : incident.status==="struck" ? "power" : "info"}/>
        {incidentLabels[incident.status]}</span>
      <b>{incident.title}</b>
      <span>{incident.detail}</span>
    </aside>}
    {caption && <div className="lc-match-line"><LiveCaption line={caption}/></div>}
    <button type="button" className="ml-summary" aria-expanded={expanded} onClick={()=>{if (expanded) select("");expand(!expanded);}}
      title={headline}>
      <b>{ended && winner ? winner+"胜" : player ? "选手" : match.mode==="deduction" ? "公馆" : "战况"}</b>
      <span>{headline || (match.mode==="deduction" ? "等待公开发言" : "等待选手行动")}</span>
      <Icon name={expanded ? "close" : "down"} size={15}/>
    </button>
  </section>;

  return <>
    <dialog className="ml-wide" aria-label="放大对局直播" ref={dialog} onClose={()=>setWide(false)}/>
    {wide && dialog.current ? createPortal(stage, dialog.current) : stage}
  </>;
}
