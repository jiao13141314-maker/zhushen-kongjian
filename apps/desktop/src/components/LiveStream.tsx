import { useState } from "react";
import { phaseLabel } from "../format";
import type { EventEntry, UiView } from "../types";
import { PixelStage } from "./PixelStage";
import { TacticalBoard } from "./TacticalBoard";

interface Props {
  view: UiView | null;
  selectedId?: string | null;
  onSelect?: (id: string) => void;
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

export function LiveStream({ view, selectedId, onSelect }: Props) {
  const [expanded, setExpanded] = useState<Set<string>>(new Set());
  const [stageMode, setStageMode] = useState<"tactical" | "cinematic">("tactical");
  const toggle = (id: string) => {
    setExpanded((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };

  // 中栏只呈现公开信息；私聊仅显示占位行，主神复盘全文在只读抽屉。
  const stream = (view?.events ?? []).filter(
    (e) => e.visibility === "public" || e.visibility === "private",
  );

  return (
    <main className="pane pane-center">
      <div className="pane-head">
        <h2>世界直播流</h2>
        {view && (
          <span className="badge">
            第 {view.round}/{view.max_rounds} 回合 · {phaseLabel(view.phase)}
          </span>
        )}
      </div>

      {view ? (
        <>
          <div className="stage-switch" role="tablist" aria-label="直播视图">
            <button
              role="tab"
              aria-selected={stageMode === "tactical"}
              className={`stage-tab ${stageMode === "tactical" ? "active" : ""}`}
              onClick={() => setStageMode("tactical")}
            >
              战场地图
            </button>
            <button
              role="tab"
              aria-selected={stageMode === "cinematic"}
              className={`stage-tab ${stageMode === "cinematic" ? "active" : ""}`}
              onClick={() => setStageMode("cinematic")}
            >
              剧情回放
            </button>
            <span className="stage-switch-note">
              地牢像素战斗 HUD · 像素轮回者 · 气泡对话 · 规则判定
            </span>
          </div>
          {stageMode === "tactical" ? (
            <TacticalBoard
              view={view}
              selectedId={selectedId}
              onSelect={onSelect}
              onReplay={() => setStageMode("cinematic")}
            />
          ) : (
            <PixelStage view={view} />
          )}
          <section className="scene-card">
            <div className="scene-title">
              {view.world_name} · {view.scene_name}
            </div>
            <div className="muted">当前场景：{view.scene_id}</div>
            <div className="subhead">场景描述与已公开信息</div>
            {view.visible_information.length === 0 ? (
              <div className="muted">暂无公开信息。</div>
            ) : (
              <ul className="info-list">
                {view.visible_information.map((line, i) => (
                  <li key={i}>{line}</li>
                ))}
              </ul>
            )}
          </section>

          <div className="stream-note">
            公开信息流 · 角色通讯私聊正文不可见 · 主神复盘全文请打开顶栏「复盘」
          </div>

          <section className="stream">
            {stream.length === 0 ? (
              <div className="empty">尚无事件，启动会话后在此观察世界。</div>
            ) : (
              stream.map((e) => {
                const isPrivate = e.visibility === "private";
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
                      {isPrivate ? privateLine(e) : describe(e)}
                    </div>
                    {open && (
                      <pre className="json-box">
                        {JSON.stringify(
                          isPrivate ? { visibility: e.visibility, note: "正文不可见" } : e,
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
        </>
      ) : (
        <div className="empty">尚未启动会话。</div>
      )}
    </main>
  );
}
