import { useState } from "react";
import { formatBoundaries, formatEquipment } from "../format";
import type { CharacterView, UiView } from "../types";

import { Health, Icon, Portrait } from "./Interface";
import { InbornTalent, InnateTalent } from "./InnateTalent";

interface Props {
  view: UiView | null;
  selectedId: string | null;
  onSelect: (id: string) => void;
  guide?: boolean;
}

const ATTR_LABELS: Record<string, string> = {
  body: "体魄",
  perception: "观察",
  intellect: "智识",
  will: "意志",
  social: "交际",
  luck: "运势",
};

function attrLabel(key: string): string {
  return ATTR_LABELS[key] ?? key;
}

function renderValue(value: unknown): string {
  if (value === null || value === undefined) return "—";
  if (typeof value === "string") return value;
  if (typeof value === "number" || typeof value === "boolean") return String(value);
  return JSON.stringify(value);
}

export function RosterPanel({ view, selectedId, onSelect, guide }: Props) {
  const characters = view?.characters ?? [];
  const [expandedId, setExpandedId] = useState<string | null>(null);
  const selected: CharacterView | undefined =
    characters.find((c) => c.id === selectedId) ?? characters.find(c=>c.in_lineup!==false) ?? characters[0];

  const active=characters.filter(c=>c.in_lineup!==false);
  const inactive=characters.filter(c=>c.in_lineup===false);
  const profile=(id:string)=>{setExpandedId(null);onSelect(id)};
  return (
    <aside className="team-pane board-panel">
      <div className="panel-head"><h2><Icon name="team"/>小队状态</h2><span>{active.filter(c=>c.alive).length} / {active.length} 存活</span></div>
      <div className={"active-roster "+(active.length>3?"large-party":"")} data-count={active.length}>
        {active.map(c=><button key={c.id}
          className={"team-row "+(guide&&c.id==="R01"?"guide-target ":"")+(c.alive?"":"fallen")}
          aria-pressed={!guide&&c.id===selected?.id} onClick={()=>profile(c.id)}>
          <Portrait person={c}/><span className="member-copy"><span className="member-title">{c.name}<small>{Object.keys(c.skills??{})[0]||"出战"}</small></span>
          <Health hp={c.hp} max={c.max_hp} alive={c.alive}/></span>
        </button>)}
      </div>
      {inactive.length>0&&<details className="bench-roster" onToggle={event=>{
        if(!event.currentTarget.open&&selected?.in_lineup===false&&active[0])profile(active[0].id);
      }}>
        <summary>未出战队员 · {inactive.length} 人</summary>
        <div>{inactive.map(c=><button key={c.id} aria-pressed={c.id===selected?.id}
          onClick={()=>profile(c.id)}><Portrait person={c}/>{c.name}
          <small>{c.alive?"待命":"阵亡"}</small>
        </button>)}</div>
      </details>}
      {guide ? <p className="pick-profile"><Icon name="info" size={16}/>点选队员可查看个人档案</p> : selected && <>
        <div className="compact-profile">
          <span><b>{selected.name}</b> · {selected.in_lineup===false?"未出战 · ":""}{Object.keys(selected.skills??{}).join("、") || "轮回者"}</span>
          <button className="link" aria-controls="profile-details" aria-expanded={expandedId===selected.id}
            onClick={()=>setExpandedId(expandedId===selected.id?null:selected.id)}>{expandedId===selected.id?"收起档案":"完整档案"}<Icon name="down" size={15}/></button>
          <p>目标　{renderValue(selected.current_goal)}</p>
        </div>
        <section id="profile-details" className={"block detail "+(expandedId===selected.id?"expanded":"")}>
          <h3>{selected.name}的档案{selected.in_lineup===false?" · 未出战":""}</h3>
          <InbornTalent key={"birth-" + selected.id} talent={selected.inborn_talent} />
          <InnateTalent key={selected.id} talent={selected.innate_talent} />
          {(selected.personal_talent_views ?? []).map(t =>
            <InnateTalent key={selected.id + t.talent_id} common talent={t} />)}
          <div className="kv">
            <span>生命状态</span>
            <b className={selected.alive ? "" : "danger"}>
              {selected.hp}/{selected.max_hp}（{selected.alive ? "存活" : "死亡"}）
            </b>
          </div>
          <div className="kv">
            <span>当前目标</span>
            <b>{renderValue(selected.current_goal)}</b>
          </div>
          <div className="kv">
            <span>动机</span>
            <b>{renderValue(selected.motivation)}</b>
          </div>
          <div className="kv">
            <span>性格</span>
            <b>{renderValue(selected.personality)}</b>
          </div>
          <div className="kv">
            <span>底线</span>
            <b>{formatBoundaries(selected.boundaries)}</b>
          </div>
          <div className="subhead">属性与技能</div>
          <div className="chips">
            {Object.entries(selected.attributes ?? {}).map(([k, v]) => (
              <span className="chip" key={`a-${k}`}>
                {attrLabel(k)} {v}
              </span>
            ))}
            {Object.entries(selected.skills ?? {}).map(([k, v]) => (
              <span className="chip alt" key={`s-${k}`}>
                {k} {renderValue(v)}
              </span>
            ))}
          </div>
          <div className="subhead">血统与通用天赋槽</div>
          <div className="muted">
            {selected.bloodline_name || selected.bloodline || "尚无血统"} · 通用天赋 {selected.personal_talents?.length ?? 0}/2
            {!selected.personal_talent_views?.length && selected.personal_talent_names?.length ? " · " + selected.personal_talent_names.join("、") : ""}
          </div>
          <div className="subhead">战斗能力</div>
          <div className="chips">
            <span className="chip">攻击 {selected.combat?.attack ?? "—"}</span>
            <span className="chip">防御 {selected.combat?.defense ?? "—"}</span>
            <span className="chip alt">先攻 {selected.combat?.initiative ?? "—"}</span>
            <span className="chip alt">检定加成 +{selected.combat?.check_bonus ?? 0}</span>
          </div>
          <div className="muted small">
            掷三颗六面骰判定是否命中。命中后，用攻击减去目标防御计算伤害，最低为 1 点。
          </div>
          <div className="subhead">装备</div>
          <div className="muted">{formatEquipment(selected.equipment)}</div>
          <details className="advanced"><summary>关系与记忆记录</summary><div className="subhead">关系</div>
          <pre className="json-box">{JSON.stringify(selected.relationships ?? {}, null, 2)}</pre>
          <div className="subhead">记忆体</div>
          <pre className="json-box">{JSON.stringify(selected.memories ?? [], null, 2)}</pre></details>
        </section>
      </>}
    </aside>
  );
}
