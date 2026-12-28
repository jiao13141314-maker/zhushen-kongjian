import { formatBoundaries, formatEquipment, phaseLabel } from "../format";
import type { CharacterView, UiView } from "../types";

interface Props {
  view: UiView | null;
  selectedId: string | null;
  onSelect: (id: string) => void;
  compact?: boolean;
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

export function RosterPanel({ view, selectedId, onSelect, compact = false }: Props) {
  const characters = view?.characters ?? [];
  const selected: CharacterView | undefined =
    characters.find((c) => c.id === selectedId) ?? characters[0];

  if (compact) {
    return (
      <aside className="pane pane-left focus-roster" aria-label="轮回者名册">
        <div className="focus-roster-head">
          <span>轮回者</span>
          <b>{characters.length}</b>
        </div>
        {characters.length === 0 ? (
          <div className="focus-roster-empty">等待轮回者。</div>
        ) : (
          <ul className="focus-roster-list">
            {characters.map((c) => {
              const ratio = c.max_hp > 0 ? Math.max(0, Math.min(100, (c.hp / c.max_hp) * 100)) : 0;
              return (
                <li key={c.id}>
                  <button
                    type="button"
                    className={`focus-roster-item ${selected?.id === c.id ? "active" : ""} ${
                      c.alive ? "" : "dead"
                    }`}
                    onClick={() => onSelect(c.id)}
                    title={`${c.name} · 生命 ${c.hp}/${c.max_hp}`}
                  >
                    <span className="focus-roster-avatar" aria-hidden="true">
                      {c.name.slice(0, 1)}
                    </span>
                    <span className="focus-roster-name">{c.name}</span>
                    <span className="focus-roster-hp">
                      {c.alive ? "生命" : "倒下"} {c.hp}/{c.max_hp}
                    </span>
                    <span className="focus-roster-points">个人 {c.personal_points ?? 0} 点</span>
                    <span className="focus-roster-bar" aria-hidden="true">
                      <i style={{ width: `${ratio}%` }} />
                    </span>
                  </button>
                </li>
              );
            })}
          </ul>
        )}
        {view && <div className="focus-roster-world">{view.world_name}</div>}
      </aside>
    );
  }

  return (
    <aside className="pane pane-left">
      <div className="pane-head">
        <h2>名册与世界</h2>
        <span className="badge">{characters.length} 名轮回者</span>
      </div>

      <section className="block">
        <h3>当前世界</h3>
        {view ? (
          <div className="world-card">
            <div className="world-title">{view.world_name}</div>
            <div className="muted">
              {view.world_id} · {view.scene_name}（{view.scene_id}）
            </div>
            <div className="muted">
          第 {view.round} / {view.max_rounds} 回合 · 阶段：{phaseLabel(view.phase)}
            </div>
            <div className="muted">存档序列：{view.save_seq}</div>
            <div className="muted">世界列表：{view.world_name}（当前唯一世界）</div>
          </div>
        ) : (
          <div className="empty">尚未载入世界状态。</div>
        )}
      </section>

      <section className="block">
        <h3>轮回者名册</h3>
        {characters.length === 0 ? (
          <div className="empty">名册为空，去招募。</div>
        ) : (
          <ul className="roster">
            {characters.map((c) => {
              const summary = Object.entries(c.attributes ?? {})
                .slice(0, 3)
                .map(([k, v]) => `${attrLabel(k)} ${v}`)
                .join(" · ");
              return (
                <li key={c.id}>
                  <button
                    className={`roster-item ${selected?.id === c.id ? "active" : ""} ${c.alive ? "" : "dead"} ${c.in_lineup === false ? "standby" : ""}`}
                    onClick={() => onSelect(c.id)}
                  >
                    <span className="avatar">{c.name.slice(0, 1)}</span>
                    <span className="roster-main">
                      <span className="roster-name">
                        {c.name} <small>{c.id}</small>
                      </span>
                      <span className={`hp ${c.hp <= 0 ? "danger" : ""}`}>
                        生命 {c.hp}/{c.max_hp} · {c.alive ? "存活" : "死亡"}
                      </span>
                      <span className="muted small">
                        个人点数 {c.personal_points ?? 0} · {c.in_lineup === false ? "候补待命" : "本局出战"}
                      </span>
                      <span className="muted small">{summary}</span>
                    </span>
                  </button>
                </li>
              );
            })}
          </ul>
        )}
      </section>

      {selected && (
        <section className="block detail">
          <h3>角色详情 · {selected.name}</h3>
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
          <div className="subhead">关键属性 / 技能</div>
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
          <div className="subhead">血统 / 个人天赋</div>
          <div className="muted">
            血统：{selected.bloodline_name || selected.bloodline || "无"} · 个人天赋：
            {selected.personal_talent_names?.join("、") || "无"}
          </div>
          <div className="subhead">战斗派生</div>
          <div className="chips">
            <span className="chip">攻击 {selected.combat?.attack ?? "—"}</span>
            <span className="chip">防御 {selected.combat?.defense ?? "—"}</span>
            <span className="chip alt">先攻 {selected.combat?.initiative ?? "—"}</span>
            <span className="chip alt">检定加成 +{selected.combat?.check_bonus ?? 0}</span>
          </div>
          <div className="muted small">
            命中仍由 3D6 检定决定；命中后伤害 = max(1, 攻击 − 目标防御)，不掷伤害骰。
          </div>
          <div className="subhead">装备</div>
          <div className="muted">{formatEquipment(selected.equipment)}</div>
          <div className="subhead">关系</div>
          <pre className="json-box">{JSON.stringify(selected.relationships ?? {}, null, 2)}</pre>
          <div className="subhead">记忆体</div>
          <pre className="json-box">{JSON.stringify(selected.memories ?? [], null, 2)}</pre>
        </section>
      )}
    </aside>
  );
}
