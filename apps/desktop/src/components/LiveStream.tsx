import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import type { Caption } from "./live/captions";
import { TranscriptPlayer } from "./live/TranscriptPlayer";
import { throughCaption } from "./live/conversation";
import { phaseLabel } from "../format";
import { buildStory } from "../narrative";
import { artKey, Icon } from "./Interface";
import type { EventEntry, UiView } from "../types";
import { PixelStage } from "./PixelStage";
import { TacticalBoard } from "./TacticalBoard";
import { TextLive } from "./TextLive";
import { PixelLive } from "./live/PixelLive";
import { MatchLive } from "./live/MatchLive";
import { matchFeed } from "./live/match";
import { liveView } from "./live/sequence";
import { boardScore } from "../audio/score";
import { edition09 } from "../scenarioInfo";

interface Props {
  view: UiView;
  onReview:()=>void;
  paused?:boolean;
}

const DANGER_TYPES = new Set([
  "CharacterDied",
  "WorldEnded",
  "InterventionTimedOut",
  "ActionFailed",
  "CheckFailed",
]);

const TYPE_LABELS: Record<string, string> = {
  WorldStarted: "世界开始",
  WorldAdvanced: "世界推进",
  WorldEnded: "世界结束",
  RoundStarted: "回合开始",
  RoundEnded: "回合结束",
  ActionIntent: "行动意图",
  ActionResolved: "行动裁定",
  CheckResolved: "检定结果",
  CommunicationSent: "角色通讯",
  CharacterDied: "角色死亡",
  MemoryCreated: "记忆体形成",
  WorldFactChanged: "场景事实变化",
  InterventionPrompted: "免死弹窗",
  InterventionDecided: "免死裁定",
  InterventionTimedOut: "免死超时",
  InterventionUsed: "主神干预",
  PersonalPointsAwarded: "个人点数",
  ShopPurchase: "个人商店",
  AutoShopCompleted: "局间购物",
  CycleStarted: "下一周目",
  EnemyDamaged: "敌人受击",
  EnemyDefeated: "敌人被击倒",
  KeeperBeatPlayed: "KP 旁白",
  KeeperBeatRejected: "KP 输出被拒",
  LogTailTruncated: "日志截断",
};

function sourceLabel(source: string): string {
  if (source === "ai_intent") return "AI 意图";
  if (source === "program") return "程序判定";
  if (source === "player_intervention") return "主神干预";
  return "最终状态";
}

function privateLine(event: EventEntry): string {
  const a = event.actor_id ?? "某角色";
  const b = event.target_id ?? "某角色";
  return `${a} 与 ${b} 私聊（内容不可见）`;
}

function describe(event: EventEntry): string {
  const p = event.payload ?? {};
  const text = p.text ?? p.summary ?? p.message ?? p.reason ?? p.name ?? p.action_id;
  if (typeof text === "string" && text.length > 0) return text;
  if (p.cost !== undefined) return `消耗神力 ${p.cost}`;
  if (p.damage !== undefined) return `伤害 ${p.damage}`;
  return event.event_type;
}

export function LiveStream({view:snapshot,onReview,paused}:Props) {
  const view=useMemo(()=>liveView(snapshot),[snapshot]);
  const [expanded,setExpanded]=useState<Set<string>>(new Set());
  const [mode,setMode]=useState<"live"|"text"|"map"|"replay">("live");
  const [subtitle,showSubtitle]=useState<{end:number|null; pending?:Caption}>({end:0});
  const visible=useRef(subtitle);
  const setSubtitle=useCallback((end:number|null,pending?:Caption)=>{
    if(visible.current.end===end && visible.current.pending===pending)return;
    visible.current={end,pending};
    showSubtitle(visible.current);
  },[]);
  const match = view.match_view;
  const feedView=useMemo(()=>{
    const feed=matchFeed(view);
    return (mode==="live"||mode==="text") && !view.prompt
      ? throughCaption(feed,subtitle.end,subtitle.pending) : feed;
  },[mode,subtitle,view]);
  useEffect(()=>{
    // A stage layout effect may have just shortened the cursor after a poll.
    // Do not broadcast the obsolete, uncut snapshot while React catches up.
    if(visible.current!==subtitle)return;
    window.dispatchEvent(new CustomEvent("mgs-visible-story",{detail:{world:view.world_id,events:feedView.events}}));
  },[feedView,view.world_id,subtitle]);
  const toggle=(id:string)=>setExpanded(prev=>{const next=new Set(prev);if(next.has(id))next.delete(id);else next.add(id);return next});
  const stream=view.events.filter(e=>e.visibility==="public");
  const story=useMemo(()=>buildStory(feedView),[feedView]);
  return <main className="stream-panel board-panel" data-bgm={boardScore(view, paused)}>
    {mode==="live" ? (match?.players.length && ["teams","free","deduction"].includes(match.mode)
      ? <MatchLive key={view.world_id} match={match} view={view} paused={paused} onSubtitle={setSubtitle}/>
      : <PixelLive key={view.world_id} view={view} paused={paused} onSubtitle={setSubtitle}/>) :
    <div className={"scene-heading "+artKey(view.world_id)}>
      <div><span className="scene-world"><Icon name="pin" size={15}/>{view.world_name}</span>
      <h1>{view.scene_name||"未知地点"}</h1>
      <div className="scene-details">{view.visible_information.join("　·　")||"还没有新的公开信息"}</div></div>
      <div className="scene-playback">
        <span className="phase-flag">第 {view.round} 回合 · {view.growth.world_ended?"已结算":paused?"已请求暂停":phaseLabel(view.phase)}</span>
        {mode==="text"&&<TranscriptPlayer key={view.world_id} view={view} paused={!!paused} onSubtitle={setSubtitle}/>}
      </div>
    </div>}
    <div className="stream-tabs" role="group" aria-label="直播视图">
      <button aria-pressed={mode==="live"} onClick={()=>setMode("live")}><Icon name="eye"/>{edition09?"3D 直播":"像素直播"}</button>
      <button aria-pressed={mode==="text"} onClick={()=>setMode("text")}><Icon name="note"/>文字直播</button>
      <button aria-pressed={mode==="map"} onClick={()=>setMode("map")}><Icon name="map"/>战场地图</button>
      <button aria-pressed={mode==="replay"} onClick={()=>setMode("replay")}><Icon name="play"/>剧情回放</button>
      <button onClick={onReview}><Icon name="log"/>复盘</button>
    </div>
    {mode==="live"||mode==="text"?<TextLive view={feedView}/>:<div className="map-scroll">
      {mode==="map"?<TacticalBoard view={view}/>:<PixelStage view={view}/>}
          <section className="god-story" aria-label="现场直播字幕" aria-live="polite">
            <span className="god-story-tag">现场</span>
            <div className="god-story-lines">
              {story.length === 0 ? (
                <p className="muted">尚无公开行动，等待轮回者醒来。</p>
              ) : (
                story.map((line, i) => (
                  <p key={line.key} className={i === story.length - 1 ? "current" : ""}>
                    <span className="god-story-round">R{line.round}</span>
                    {line.text}
                  </p>
                ))
              )}
            </div>
          </section>
          <details className="raw-stream">
            <summary>
              原始事件记录（{stream.length} 条） · 角色通讯私聊正文不可见 · 主神复盘请点上方「复盘」
            </summary>
            <section className="stream">
              {stream.length === 0 ? (
                <div className="empty">尚无事件，启动会话后在此观察世界。</div>
              ) : (
                stream.map((e) => {
                const isPrivate = e.visibility === "private" || e.payload.content_hidden===true ||
                  (e.event_type === "CommunicationSent" && e.payload.kind !== "public");
                const isDanger = DANGER_TYPES.has(e.event_type);
                const open = expanded.has(e.event_id);
                return (
                  <article
                    key={e.event_id}
                    className={`event ${isDanger ? "danger" : ""} ${isPrivate ? "private-line" : ""}`}
                  >
                    <div className="event-head">
                      <span className={`source-tag src-${e.source}`}>
                        {isPrivate ? "私聊占位" : sourceLabel(e.source)}
                      </span>
                      <span className={`event-type ${isDanger ? "danger" : ""}`}>
                        {TYPE_LABELS[e.event_type] ?? e.event_type}
                      </span>
                      <span className="muted small">R{e.round_id}</span>
                      <button className="link" onClick={() => toggle(e.event_id)}>
                        {open ? "收起" : "展开详情"}
                      </button>
                    </div>
                    <div className="event-body">
                      {isPrivate ? e.payload.kind==="private" ? privateLine(e) : "内容不可见" : describe(e)}
                    </div>
                    {open && (
                      <pre className="json-box">
                        {JSON.stringify(
                          isPrivate ? { visibility: e.visibility, note: "正文不可见" } :
                          e.event_type==="ActionSubmitted" ? {...e,payload:{action_id:e.payload.action_id}} : e,
                          null,
                          2,
                        )}
                      </pre>
                    )}
                  </article>
                );
                })
              )}
            </section>
          </details>
    </div>}
  </main>;
}
