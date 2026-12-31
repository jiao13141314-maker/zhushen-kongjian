import type { InbornTalentView, InnateRank, InnateTalentView } from "../types";
import "./innateTalent.css";

export function Rank({ rank = "D" }: { rank?: InnateRank }) {
  return <span className="talent-rank" data-rank={rank} aria-label={rank + " 级"}>{rank}</span>;
}

export function InnatePath({ talent: t }: { talent: InnateTalentView }) {
  if (!t.path || t.path.length < 2) return null;
  const next = t.next;
  const source = t.talent_id.startsWith("PT_") ? "商店学习" : "主神赐予";
  return (
    <details className="innate-route">
      <summary>
        {next ? <>上位 {next.rank} · {next.name}　{next.cost} 枚印记 · 通关 {next.required_clears} 次</> : "已达 S 级 · 查看晋升路线"}
      </summary>
      <p className="innate-progress">存活通关 {t.clears ?? 0} 次 · {t.marks ?? 0} 枚印记
        {next && <> · {t.can_promote ? "已达门槛，仅在返回主神空间时自主决定" : t.blocker || "返回主神空间后自主决定"}</>}
      </p>
      <ol>
        {t.path.map(s => (
          <li key={s.rank} aria-current={s.rank === t.rank ? "step" : undefined}>
            <Rank rank={s.rank}/>
            <div>
              <b>{s.name}{s.rank === t.rank && " · 当前"}</b>
              <small>{s.cost ? `${s.cost} 枚印记 · 存活通关 ${s.required_clears} 次` : source}</small>
              <p>{s.description}</p>
            </div>
          </li>
        ))}
      </ol>
    </details>
  );
}

export function InbornTalent({ talent }: { talent?: InbornTalentView | null }) {
  if (!talent) return null;
  return (
    <section className="innate-talent inborn-fixed" aria-label={"个人天赋 " + talent.name}>
      <div className="innate-title"><small>个人天赋</small><b>{talent.name}</b></div>
      <p>{talent.description}</p>
      <details>
        <summary>独有 · 天生固定，无法升级
          {!!talent.history?.length && <strong>本局 {talent.history.length} 次</strong>}
        </summary>
        {talent.history?.map((entry, index) => (
          <div className="innate-record" key={index}>
            <span>第 {entry.round} 回合 · {entry.action}</span>
            <div>{entry.before} → {entry.after} / {entry.difficulty_target}
              {entry.turned_failure && <strong>转为成功</strong>}
            </div>
          </div>
        ))}
        <q>{talent.motto}</q>
      </details>
    </section>
  );
}

/** 神赐与商店通用天赋共用阶位组件，个人天赋没有阶位。 */
export function InnateTalent({ talent, common = false }: { talent?: InnateTalentView | null; common?: boolean }) {
  if (!talent) return null;
  const history = talent.history ?? [];
  const label = common ? "通用天赋" : "神赐";
  return (
    <section className={"innate-talent " + (common ? "common-talent" : "divine-gift")} aria-label={label + " " + talent.name}>
      <div className="innate-title">
        <small>{label}</small>
        <Rank rank={talent.rank} />
        <b>{talent.name}</b>
        {talent.status && <span className="innate-status">{talent.status}</span>}
      </div>
      <p>{talent.description}</p>
      <InnatePath talent={talent} />
      {!common && <details>
        <summary>{talent.marks ?? 0} 枚个人印记{history.length > 0 && <strong>本局 {history.length} 条记录</strong>}</summary>
        {history.map((entry, i) => (
          <div className="innate-record" key={i}>
            <span>第 {entry.round} 回合 · {entry.scene}{entry.name && " · " + entry.name}</span>
            <div>{entry.target} · {entry.heal ? "生命" : entry.action} {entry.effect === "armor" || entry.effect === "guard" ? "−" : "+"}{entry.amount}</div>
            <div>{entry.before} → {entry.after}{entry.difficulty_target != null && " / " + entry.difficulty_target}
              {entry.turned_failure && <strong>转为成功</strong>}
            </div>
          </div>
        ))}
        <p className="innate-note">每处次数在下个世界重置。常驻攻防每次生效，每处只记录首次收益。</p>
        <q>{talent.motto}</q>
      </details>}
    </section>
  );
}
