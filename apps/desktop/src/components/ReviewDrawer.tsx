import { useEffect, useRef, useState } from "react";
import type { EventEntry, UiView } from "../types";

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
  all: "全部",
  public: "仅公开",
  private: "含私聊",
};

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

  // 世界结束时默认在 world_end 事件处展开。
  useEffect(() => {
    const ended = view?.world_ended !== null && view?.world_ended !== undefined;
    if (ended && !prevEnded.current) {
      const endEvent = [...(view?.events ?? [])]
        .reverse()
        .find((e) => e.event_type === "WorldEnded");
      if (endEvent) {
        setExpanded((prev) => new Set(prev).add(endEvent.event_id));
      }
      requestAnimationFrame(() => {
        const el = listRef.current;
        if (el) {
          el.scrollTop = el.scrollHeight;
          onScrollChange(el.scrollTop);
        }
      });
    }
    prevEnded.current = ended;
  }, [view?.world_ended, view?.events, onScrollChange]);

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

  if (!open) return null;

  return (
    <div className="drawer-mask">
      <div className="drawer">
        <div className="drawer-head">
          <div>
            <h2>主神复盘（只读）</h2>
            <div className="muted small">
              事件时间轴 · 仅主神可见 · 不能改状态、不能重跑检定、不能重发请求
            </div>
          </div>
          <button className="secondary" onClick={onClose}>
            关闭复盘
          </button>
        </div>
        <div className="drawer-tabs">
          {(["all", "public", "private"] as const).map((key) => (
            <button
              key={key}
              className={filter === key ? "tab active" : "tab"}
              onClick={() => onFilter(key)}
            >
              {FILTER_LABELS[key]}
            </button>
          ))}
          <span className="muted small">显示 {events.length} / {all.length} 条</span>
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
              return (
                <div className={`review-row ${isPrivate ? "private-row" : ""}`} key={e.event_id}>
                  <div className="review-row-head">
                    <span className="source-tag">{e.source}</span>
                    <b>{e.event_type}</b>
                    <span className="muted small">R{e.round_id}</span>
                    <span className="muted small">{e.visibility}</span>
                    <span className="muted small">seq {e.save_seq}</span>
                    <button className="link" onClick={() => toggle(e.event_id)}>
                      {openDetail ? "收起" : "详情"}
                    </button>
                  </div>
                  <div className="review-row-body">
                    {isPrivate && filter === "all"
                      ? `${e.actor_id ?? "某角色"} 与 ${e.target_id ?? "某角色"} 私聊（内容不可见；切到「含私聊」查看正文）`
                      : typeof e.payload?.text === "string"
                        ? e.payload.text
                        : e.event_type}
                  </div>
                  {openDetail && <pre className="json-box">{JSON.stringify(e, null, 2)}</pre>}
                </div>
              );
            })
          )}
        </div>
      </div>
    </div>
  );
}
