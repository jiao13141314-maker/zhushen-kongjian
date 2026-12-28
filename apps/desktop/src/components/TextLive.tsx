import { useEffect, useMemo, useRef } from "react";
import { phaseLabel } from "../format";
import { buildStory } from "../narrative";
import type { UiView } from "../types";

/**
 * 文字版世界直播：专注模式的主体，不显示像素地图与战斗 HUD。
 * 只把 UiView 中已公开的事件投影成可读的现场转播；不改规则、不写状态。
 */
export function TextLive({ view }: { view: UiView }) {
  const lines = useMemo(() => buildStory(view, 14), [view]);
  const feedRef = useRef<HTMLOListElement>(null);
  const threats = (view.enemies ?? []).filter(
    (e) => e.scene_id === view.scene_id && e.hp > 0,
  );

  useEffect(() => {
    const feed = feedRef.current;
    if (feed) feed.scrollTop = feed.scrollHeight;
  }, [lines]);

  return (
    <section className="text-live" aria-label="文字直播">
      <header className="text-live-head">
        <div>
          <div className="text-live-kicker">世界直播 · 主神视角</div>
          <h2>
            {view.world_name} <span>·</span> {view.scene_name}
          </h2>
        </div>
        <div className="text-live-meta">
          第 {view.round}/{view.max_rounds} 回合 · {phaseLabel(view.phase)}
        </div>
      </header>

      <div className="text-live-scene">
        <span className="text-live-tag">现场</span>
        <span>
          {view.visible_information.length > 0
            ? view.visible_information.join(" · ")
            : "四周一片安静，暂时没有新的公开信息。"}
        </span>
      </div>

      {threats.length > 0 && (
        <div className="text-live-enemies">
          <span className="text-live-tag danger">威胁</span>
          {threats.map((e) => (
            <span key={e.enemy_id}>
              {e.name} · 生命 {e.hp}/{e.max_hp} · 攻 {e.attack} / 防 {e.defense}
            </span>
          ))}
        </div>
      )}

      <div className="text-live-caption">直播字幕</div>
      <ol className="text-live-feed" aria-live="polite" ref={feedRef}>
        {lines.length === 0 ? (
          <li className="current">世界刚刚开始，等待轮回者们行动。</li>
        ) : (
          lines.map((line, i) => (
            <li key={line.key} className={i === lines.length - 1 ? "current" : ""}>
              <span className="text-live-round">R{line.round}</span>
              <p>{line.text}</p>
            </li>
          ))
        )}
      </ol>
    </section>
  );
}
