import { useEffect, useRef, useState } from "react";
import type { EventEntry, UiView } from "../types";
import { narrateEvent } from "../narrative";
import { Dialog, Icon } from "./Interface";

export type ReviewFilter = "all" | "public" | "private";

interface Props {
  view: UiView | null;
  open: boolean;
  filter: ReviewFilter;
  onFilter: (filter: ReviewFilter) => void;
  onClose: () => void;
  scrollTop: number;
  onScrollChange: (top: number) => void;
}

const FILTER_LABELS: Record<ReviewFilter, string> = {
  all: "主神记录",
  public: "仅公开",
  private: "含私聊",
};

const eventNames: Record<string,string> = {
  WorldStarted:"世界开启", WorldAdvanced:"现场进展", WorldEnded:"世界结算", RoundStarted:"回合开始", RoundEnded:"回合结束",
  ActionSubmitted:"提交行动", ActionOrdered:"行动顺序", ActionResolved:"行动结果", ActionRejected:"行动未通过",
  CheckResolved:"检定结果", CommunicationSent:"队员交谈", CharacterDied:"队员阵亡", CharacterRevived:"队员复活",
  MemoryCreated:"记忆形成", WorldFactChanged:"现场变化", InterventionPrompted:"免死机会", InterventionDecided:"救援决定",
  InterventionTimedOut:"救援超时", InterventionUsed:"主神干预", PersonalPointsAwarded:"点数结算", ShopPurchase:"购买物品",
  AutoShopCompleted:"自动采购", CycleStarted:"进入新剧本", EnemyDamaged:"命中敌人", EnemyDefeated:"击倒敌人",
  KeeperBeatPlayed:"旁白", KeeperBeatRejected:"旁白未采纳", TalentTriggered:"天赋生效", DamageApplied:"受到伤害",
  AIRequestDispatched:"队员决策", ProgressCounterUpdated:"目标进度", AchievementUnlocked:"解锁成就", ItemGranted:"获得物品",
  LogTailTruncated:"记录已截短"
};
const visibilityNames = {public:"公开",private:"私聊",main_god_only:"仅主神可见"};

function summary(view:UiView,e:EventEntry) {
  const line=narrateEvent(view,e)?.text;
  if(line)return line;
  const raw=[e.payload?.text,e.payload?.summary,e.payload?.message,e.payload?.body].find(v=>typeof v==="string"&&v.trim());
  const who=view.characters.find(c=>c.id===e.actor_id)?.name;
  if(typeof raw==="string")return who?who+" · "+raw:raw;
  if(e.event_type==="AIRequestDispatched"&&who)return who+"正在决定下一步行动。";
  if(e.event_type==="ActionOrdered")return "已确定本回合的行动顺序。";
  return null;
}

export function ReviewDrawer({
  view,
  open,
  filter,
  onFilter,
  onClose,
  scrollTop,
  onScrollChange,
}: Props) {
  const listRef = useRef<HTMLDivElement | null>(null);
  const [expanded, setExpanded] = useState<Set<string>>(new Set());
  const prevEnded = useRef(false);

  // 第一次查阅结算时直接定位到最新结果。底层事件数据由玩家自行展开。
  useEffect(() => {
    const ended = !!view?.world_ended;
    if (!ended) prevEnded.current=false;
    if (!open || !ended || prevEnded.current) return;
    const frame = requestAnimationFrame(() => {
      const el=listRef.current;
      if (el) {
        el.scrollTop=el.scrollHeight;
        onScrollChange(el.scrollTop);
        prevEnded.current=true;
      }
    });
    return ()=>cancelAnimationFrame(frame);
  }, [open, !!view?.world_ended, onScrollChange]);

  // 关闭再打开停在上次位置。
  useEffect(() => {
    if (open && listRef.current) {
      listRef.current.scrollTop = scrollTop;
    }
  }, [open, scrollTop]);

  const all = view?.events ?? [];
  const events: EventEntry[] = all.filter((e) => {
    if (filter === "public") return e.visibility === "public";
    if (filter === "private") return true;
    return e.visibility !== "private";
  });

  const toggle = (id: string) => {
    setExpanded((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };

  if (!open || !view) return null;

  return (
    <Dialog title="主神复盘" onClose={onClose} className="review-panel wide-dialog">
        <div className="growth-info">只读记录 · 查看不会改变检定结果，游戏运行时仍会继续。</div>
        <div className="page-tabs">
          {(["all", "public", "private"] as const).map((key) => (
            <button
              key={key}
              aria-pressed={filter===key}
              onClick={() => {onFilter(key);onScrollChange(0);setExpanded(new Set())}}
            >
              {FILTER_LABELS[key]}
            </button>
          ))}
          <span className="muted small">共 {events.length} 条</span>
        </div>
        <div
          className="drawer-body"
          ref={listRef}
          onScroll={(ev) => onScrollChange(ev.currentTarget.scrollTop)}
        >
          {events.length === 0 ? (
            <div className="empty">当前档位无事件。</div>
          ) : (
            events.map((e) => {
              const isPrivate = e.visibility === "private";
              const openDetail = expanded.has(e.event_id);
              const description = summary(view,e);
              return (
                <div className={`review-row ${isPrivate ? "private-row" : ""}`} key={e.event_id}>
                  <div className="review-row-head">
                    <span className="source-tag">第 {e.round_id} 回合</span>
                    <b>{eventNames[e.event_type]||"事件记录"}</b>
                    <span className="muted small">{visibilityNames[e.visibility]}</span>
                    <button className="link" aria-expanded={openDetail} onClick={() => toggle(e.event_id)}>
                      {openDetail ? "收起" : "详情"}
                    </button>
                  </div>
                  {description&&<div className="review-row-body">{description}</div>}
                  {openDetail && <pre className="json-box">{JSON.stringify(e, null, 2)}</pre>}
                </div>
              );
            })
          )}
        </div>
      <div className="shop-footer">
        <button className="link" onClick={()=>listRef.current?.scrollTo({top:0})}>回到开头</button>
        <button className="secondary" onClick={()=>listRef.current?.scrollTo({top:listRef.current.scrollHeight})}>查看最新<Icon name="down" size={15}/></button>
        <button className="primary" onClick={onClose}>关闭复盘</button>
      </div>
    </Dialog>
  );
}
