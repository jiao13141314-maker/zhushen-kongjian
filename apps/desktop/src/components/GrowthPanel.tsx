import { useState } from "react";
import { formatBoundaries } from "../format";
import type { ProgressionCommand, ProgressionOutcome, ShopItemView, UiView } from "../types";

interface Props {
  view: UiView | null;
  outcomes: ProgressionOutcome[];
  notice: string;
  open: boolean;
  onClose: () => void;
  onSubmit: (command: ProgressionCommand) => void;
}

const TENDENCY_LABELS: Record<string, string> = {
  cautious: "谨慎",
  aggressive: "激进",
  empathetic: "共情",
};

const SHOP_KIND_LABELS: Record<string, string> = {
  equipment: "装备",
  consumable: "消耗品",
  bloodline: "血统",
  talent: "个人天赋",
  training: "属性训练",
};

function shopEffectText(item: ShopItemView): string {
  const parts: string[] = [];
  if (item.kind === "training") return `${item.attribute} +1（上限 5）`;
  if (item.kind === "equipment" && item.modifier > 0) {
    parts.push(`适用检定 +${item.modifier}：${item.applicable_actions.join("、") || "无"}`);
  }
  if (item.kind === "consumable") return `立即生效：最大生命 +${item.max_hp_bonus}`;
  if (item.max_hp_bonus > 0) parts.push(`最大生命 +${item.max_hp_bonus}`);
  if (item.damage_bonus) parts.push(`伤害 +${item.damage_bonus}`);
  if (item.armor_bonus) parts.push(`护甲 +${item.armor_bonus}`);
  if (item.check_bonus) parts.push(`全部检定 +${item.check_bonus}`);
  return parts.join(" · ") || "无直接效果";
}

function formatMap(map: Record<string, number> | undefined): string {
  const entries = Object.entries(map ?? {});
  return entries.length === 0 ? "无" : entries.map(([k, v]) => `${k} ${v}`).join(" · ");
}

export function GrowthPanel({ view, outcomes, notice, open, onClose, onSubmit }: Props) {
  const [talentId, setTalentId] = useState("T_CHECK_PLUS1");
  const [talentHolder, setTalentHolder] = useState("R01");
  const [tendency, setTendency] = useState("cautious");
  const [memId, setMemId] = useState("");
  const [inheritTarget, setInheritTarget] = useState("R01");
  const [inheritKind, setInheritKind] = useState<"attribute" | "skill">("attribute");
  const [inheritName, setInheritName] = useState("体魄");
  const [worldId, setWorldId] = useState("W01");
  const [lineupChoice, setLineupChoice] = useState<string[] | null>(null);
  const [shopStrategy, setShopStrategy] = useState("profile");
  const [shopBudget, setShopBudget] = useState(100);
  const [buyerId, setBuyerId] = useState("R01");
  const [buyItemId, setBuyItemId] = useState("");

  if (!open || !view) return null;
  const g = view.growth;
  const chars = view.characters;
  const availableMemories = g.memory_bodies.filter((m) => !m.consumed);
  const selectedMem = availableMemories.find((m) => m.memory_id === memId) ?? availableMemories[0];
  const activeTalents = g.talents.filter((t) => t.holder).length;

  // 视图来自 Engine 投影，表单默认值在选项失效时回退，避免提交不存在的 ID 或空名称。
  const selectedWorld = g.worlds.some((w) => w.world_id === worldId)
    ? worldId
    : (g.worlds[0]?.world_id ?? "");
  const selectedTalentId = g.talents.some((t) => t.talent_id === talentId)
    ? talentId
    : (g.talents[0]?.talent_id ?? "");
  const selectedTalentHolder = chars.some((c) => c.id === talentHolder)
    ? talentHolder
    : (chars[0]?.id ?? "");
  const selectedTendency = g.recruitment.tendencies.includes(tendency)
    ? tendency
    : (g.recruitment.tendencies[0] ?? "");
  const selectedInheritTarget = chars.some((c) => c.id === inheritTarget)
    ? inheritTarget
    : (chars[0]?.id ?? "");

  const targetCard = chars.find((c) => c.id === selectedInheritTarget);
  const nameOptions = Array.from(
    new Set(
      Object.keys(
        inheritKind === "attribute"
          ? { ...(selectedMem?.attributes ?? {}), ...(targetCard?.attributes ?? {}) }
          : { ...(selectedMem?.skills ?? {}), ...(targetCard?.skills ?? {}) },
      ),
    ),
  );
  const selectedInheritName = nameOptions.includes(inheritName)
    ? inheritName
    : (nameOptions[0] ?? "");
  const defaultLineup = chars.filter((c) => c.in_lineup !== false).map((c) => c.id);
  const lineup = lineupChoice === null
    ? defaultLineup
    : lineupChoice.filter((id) => chars.some((c) => c.id === id));
  const toggleLineup = (id: string) => {
    const next = lineup.includes(id) ? lineup.filter((x) => x !== id) : [...lineup, id];
    setLineupChoice(next);
  };
  const shopItems = g.shop_items ?? [];
  const selectedBuyer = chars.some((c) => c.id === buyerId) ? buyerId : (chars[0]?.id ?? "");
  const selectedBuyItem = shopItems.some((i) => i.item_id === buyItemId)
    ? buyItemId
    : (shopItems[0]?.item_id ?? "");

  return (
    <div className="drawer-mask" onClick={onClose}>
      <div className="drawer growth-drawer" onClick={(e) => e.stopPropagation()}>
        <div className="drawer-head">
          <div>
            <h2>永久成长与多周目</h2>
            <div className="muted small">
              空间 {g.space_level} 级 · {g.space_title} · 角色槽 {g.character_slots} · 世界层级 {g.world_tier}
            </div>
          </div>
          <button className="secondary" onClick={onClose}>
            关闭
          </button>
        </div>

        <div className="drawer-body">
          <div className="notice small">
            所有升级条件、价格与裁定均由 Engine 计算并写入事件；本面板只展示只读投影与提交意图。
          </div>
          {notice && <div className="notice">{notice}</div>}

          <section className="growth-section">
            <h3>11.1 空间等级与周目选择</h3>
            <div className="kv">
              <span>可用世界</span>
              <b>{g.worlds.map((w) => (w.name ? `${w.world_id} · ${w.name}` : w.world_id)).join("、") || "无"}</b>
            </div>
            {g.upgrade ? (
              <div className="growth-card">
                <div className="kv">
                  <span>
                    下一级：{g.upgrade.next_level} 级 · {g.upgrade.title}（角色槽 {g.upgrade.character_slots}）
                  </span>
                  <b className={g.upgrade.ready ? "ok-text" : ""}>
                    {g.upgrade.ready ? "Engine 判定：条件已满足" : "Engine 判定：条件未满足"}
                  </b>
                </div>
                <div className="muted small">解锁：{g.upgrade.unlock} · 消耗：{g.upgrade.cost} 神力</div>
                {g.upgrade.blockers.length > 0 && (
                  <div className="muted small">未满足原因：{g.upgrade.blockers.join("；")}</div>
                )}
                <button
                  className="primary"
                  onClick={() => onSubmit({ type: "upgrade_space_level" })}
                >
                  提交升级指令（由 Engine 裁定）
                </button>
              </div>
            ) : (
              <div className="muted small">空间已达最高等级。</div>
            )}
            <div className="form inline-form">
              <label>
                周目世界
                <select value={selectedWorld} onChange={(e) => setWorldId(e.target.value)}>
                  {g.worlds.map((w) => (
                    <option key={w.world_id} value={w.world_id}>
                      {w.name ? `${w.world_id} · ${w.name}` : w.world_id}
                    </option>
                  ))}
                </select>
              </label>
              <button
                className="secondary"
                disabled={!selectedWorld || lineup.length === 0 || !g.world_ended}
                onClick={() =>
                  onSubmit({
                    type: "select_world",
                    world_id: selectedWorld,
                    participant_ids: lineup,
                  })
                }
              >
                提交下一周目世界
              </button>
              <div className="muted small">仅周目结束后由 Engine 受理。</div>
            </div>
            <div className="subhead">本局出战名单（主神指定，可在轮回者池里勾选）</div>
            <div className="lineup-picker">
              {chars.map((c) => {
                const on = lineup.includes(c.id);
                return (
                  <label key={c.id} className={`lineup-choice ${on ? "on" : ""}`}>
                    <input
                      type="checkbox"
                      checked={on}
                      onChange={() => toggleLineup(c.id)}
                    />
                    <span>{c.name}</span>
                    <small>点 {c.personal_points ?? 0}</small>
                  </label>
                );
              })}
            </div>
            <div className="muted small">
              当前在册 {chars.length} 人 · 最多 {g.character_slots} 人出战；未勾选的留在候选池待命。
            </div>
          </section>

          <section className="growth-section">
            <h3>局间商店 · 个人点数（轮回者自己的钱）</h3>
            <div className="muted small">
              世界结算后，出战者按评级获得个人点数；与主神的神力金库完全分开。
              个人点数发放：S {g.personal_points_by_grade?.S ?? 0} / A {g.personal_points_by_grade?.A ?? 0} /
              B {g.personal_points_by_grade?.B ?? 0} / C {g.personal_points_by_grade?.C ?? 0}。
            </div>
            <div className="shop-grid">
              {shopItems.map((item) => (
                <div className={`growth-card shop-item ${item.kind}`} key={item.item_id}>
                  <div className="shop-item-head">
                    <b>{item.name}</b>
                    <span className="chip">{SHOP_KIND_LABELS[item.kind] ?? item.kind}</span>
                    {item.grade && <span className="chip alt">{item.grade} 级</span>}
                    <em>{item.price} 点</em>
                  </div>
                  <div>{item.description}</div>
                  <div className="muted small">{shopEffectText(item)}</div>
                </div>
              ))}
            </div>
            <div className="shop-points">
              {chars.filter((c) => c.in_lineup !== false).map((c) => (
                <span className="chip" key={c.id}>
                  {c.name} · {c.personal_points ?? 0} 点
                </span>
              ))}
              {chars.every((c) => c.in_lineup === false) && <span className="muted small">暂无出战者</span>}
            </div>
            <div className="form inline-form">
              <label>
                主神指定采购 · 轮回者
                <select value={selectedBuyer} onChange={(e) => setBuyerId(e.target.value)}>
                  {chars.map((c) => (
                    <option key={c.id} value={c.id}>
                      {c.name} · {c.personal_points ?? 0} 点
                    </option>
                  ))}
                </select>
              </label>
              <label>
                商品
                <select value={selectedBuyItem} onChange={(e) => setBuyItemId(e.target.value)}>
                  {shopItems.map((item) => (
                    <option key={item.item_id} value={item.item_id}>
                      {item.name} · {item.price} 点
                    </option>
                  ))}
                </select>
              </label>
              <button
                type="button"
                className="secondary"
                disabled={!g.world_ended || !selectedBuyer || !selectedBuyItem}
                onClick={() =>
                  onSubmit({
                    type: "buy_shop_item",
                    character_id: selectedBuyer,
                    item_id: selectedBuyItem,
                  })
                }
              >
                用 TA 的点数购买
              </button>
            </div>
            <div className="form inline-form">
              <label>
                轮回者消费策略
                <select value={shopStrategy} onChange={(e) => setShopStrategy(e.target.value)}>
                  <option value="profile">按性格 / 目标</option>
                  <option value="balanced">均衡（便宜优先）</option>
                  <option value="survival">保命优先</option>
                  <option value="equipment">装备优先</option>
                </select>
              </label>
              <label>
                每人预算
                <select value={shopBudget} onChange={(e) => setShopBudget(Number(e.target.value))}>
                  <option value={100}>全部个人点数</option>
                  <option value={50}>一半个人点数</option>
                  <option value={25}>四分之一</option>
                  <option value={0}>这次不买</option>
                </select>
              </label>
              <button
                type="button"
                className="secondary"
                disabled={!g.world_ended}
                onClick={() => onSubmit({ type: "auto_shop", strategy: shopStrategy, budget_percent: shopBudget })}
              >
                让轮回者自己买
              </button>
            </div>
            <div className="muted small">
              仅世界结束后可用。一个人只能有一条血统、最多两个个人天赋；属性训练每项最高 5。
              AI 按性格/目标 + 属性自动选品；血统/天赋直接加伤害、护甲或检定，装备进入 3D6 修正，最大生命永久保留。
            </div>
          </section>

          <section className="growth-section">
            <h3>11.2 永久天赋池（已激活 {activeTalents} / {g.talent_slots} 槽）</h3>
            <div className="growth-list">
              {g.talents.map((t) => (
                <div className="growth-card" key={t.talent_id}>
                  <div className="kv">
                    <span>
                      {t.name} <span className="muted">({t.talent_id} · {t.trigger})</span>
                    </span>
                    <b>{t.holder ? `已绑定 ${t.holder}` : `需空间 ${t.min_space_level} 级`}</b>
                  </div>
                  <div className="muted small">
                    效果：{JSON.stringify(t.effect)} · 限制：{t.limit}
                  </div>
                </div>
              ))}
            </div>
            <div className="form inline-form">
              <label>
                天赋
                <select value={selectedTalentId} onChange={(e) => setTalentId(e.target.value)}>
                  {g.talents.map((t) => (
                    <option key={t.talent_id} value={t.talent_id}>
                      {t.name} {t.talent_id}
                    </option>
                  ))}
                </select>
              </label>
              <label>
                绑定角色
                <select value={selectedTalentHolder} onChange={(e) => setTalentHolder(e.target.value)}>
                  {chars.map((c) => (
                    <option key={c.id} value={c.id}>
                      {c.id} · {c.name}
                    </option>
                  ))}
                </select>
              </label>
              <button
                className="primary"
                disabled={!selectedTalentId || !selectedTalentHolder}
                onClick={() =>
                  onSubmit({
                    type: "activate_talent",
                    talent_id: selectedTalentId,
                    character_id: selectedTalentHolder,
                  })
                }
              >
                提交激活
              </button>
            </div>
          </section>

          <section className="growth-section">
            <h3>11.5 招募与成长（成本 {g.recruitment.cost} 神力）</h3>
            <div className="muted small">
              每次 {g.recruitment.candidates_per_recruit} 名候选 · 本局刷新 {g.recruitment.refreshes_used}/
              {g.recruitment.refreshes_max} · 行为化性格须含 {g.recruitment.required_boundary_severity} 底线
            </div>
            <div className="form inline-form">
              <label>
                倾向
                <select value={selectedTendency} onChange={(e) => setTendency(e.target.value)}>
                  {g.recruitment.tendencies.map((t) => (
                    <option key={t} value={t}>
                      {TENDENCY_LABELS[t] ?? t} ({t})
                    </option>
                  ))}
                </select>
              </label>
              <button
                className="primary"
                disabled={!selectedTendency}
                onClick={() => onSubmit({ type: "recruit", tendency: selectedTendency })}
              >
                生成候选
              </button>
              <button
                className="secondary"
                disabled={!selectedTendency}
                onClick={() => onSubmit({ type: "refresh_candidates", tendency: selectedTendency })}
              >
                刷新候选
              </button>
            </div>
            {g.recruit_candidates.length === 0 ? (
              <div className="muted small">当前无待录用候选。</div>
            ) : (
              <div className="growth-list">
                {g.recruit_candidates.map((c) => (
                  <div className="growth-card" key={c.id}>
                    <div className="kv">
                      <span>{c.id} · {c.name}</span>
                      <button
                        className="primary"
                        onClick={() => onSubmit({ type: "hire_candidate", candidate_id: c.id })}
                      >
                        录用
                      </button>
                    </div>
                    <div className="muted small">属性：{formatMap(c.attributes)}</div>
                    <div className="muted small">技能：{formatMap(c.skills)}</div>
                    <div className="muted small">性格：{c.personality}</div>
                    <div className="muted small">底线：{formatBoundaries(c.boundaries)}</div>
                  </div>
                ))}
              </div>
            )}
          </section>

          <section className="growth-section">
            <h3>11.3 / 11.4 记忆体与继承（非复活）</h3>
            <div className="muted small">
              每次只复制 {g.inheritance_rules.copies_per_inheritance} 项（1 点属性或 1 级技能）·
              属性上限 {g.inheritance_rules.attribute_cap} · 每角色最多继承 {g.inheritance_rules.max_per_character} 次 ·
              成本 {g.inheritance_rules.cost} 神力 · 写 InheritanceApplied 留痕
            </div>
            {availableMemories.length === 0 ? (
              <div className="muted small">暂无可用记忆体（角色死亡后在世界结算时冻结）。</div>
            ) : (
              <div className="growth-list">
                {availableMemories.map((m) => (
                  <div className="growth-card" key={m.memory_id}>
                    <div className="kv">
                      <span>
                        {m.memory_id} · {m.character_name} ({m.world_id} 第 {m.round} 回合)
                      </span>
                      <b className={selectedMem?.memory_id === m.memory_id ? "ok-text" : ""}>
                        可继承
                      </b>
                    </div>
                    <div className="muted small">
                      属性片段：{formatMap(m.attributes)} · 技能片段：{formatMap(m.skills)}
                    </div>
                    <div className="muted small">关键记忆：{m.key_memories.join("；") || "无"}</div>
                  </div>
                ))}
              </div>
            )}
            {selectedMem && (
              <div className="form inline-form">
                <label>
                  来源记忆体
                  <select value={selectedMem.memory_id} onChange={(e) => setMemId(e.target.value)}>
                    {availableMemories.map((m) => (
                      <option key={m.memory_id} value={m.memory_id}>
                        {m.memory_id} · {m.character_name}
                      </option>
                    ))}
                  </select>
                </label>
                <label>
                  目标角色
                  <select
                    value={selectedInheritTarget}
                    onChange={(e) => setInheritTarget(e.target.value)}
                  >
                    {chars.map((c) => (
                      <option key={c.id} value={c.id}>
                        {c.id} · {c.name}
                      </option>
                    ))}
                  </select>
                </label>
                <label>
                  类型
                  <select
                    value={inheritKind}
                    onChange={(e) => setInheritKind(e.target.value as "attribute" | "skill")}
                  >
                    <option value="attribute">属性</option>
                    <option value="skill">技能</option>
                  </select>
                </label>
                <label>
                  名称
                  <select
                    value={selectedInheritName}
                    onChange={(e) => setInheritName(e.target.value)}
                  >
                    {nameOptions.map((name) => (
                      <option key={name} value={name}>
                        {name}
                      </option>
                    ))}
                  </select>
                </label>
                <button
                  className="primary"
                  disabled={!selectedInheritName || !selectedInheritTarget}
                  onClick={() =>
                    onSubmit({
                      type: "apply_inheritance",
                      memory_id: selectedMem.memory_id,
                      target_character_id: selectedInheritTarget,
                      kind: inheritKind,
                      name: selectedInheritName,
                    })
                  }
                >
                  提交继承
                </button>
              </div>
            )}
            {g.inheritance_records.length > 0 && (
              <div className="growth-list">
                <div className="muted small">继承留痕：</div>
                {g.inheritance_records.map((r, idx) => (
                  <div className="muted small" key={idx}>
                    {JSON.stringify(r)}
                  </div>
                ))}
              </div>
            )}
          </section>

          <section className="growth-section">
            <h3>11.6 成就与进度计数器</h3>
            <div className="growth-list">
              {g.achievements.map((a) => (
                <div className="kv" key={a.key}>
                  <span>
                    {a.label} ({a.key})
                  </span>
                  <b className={a.unlocked ? "ok-text" : ""}>
                    {a.current} / {a.threshold} {a.unlocked ? "已解锁" : "未解锁"}
                  </b>
                </div>
              ))}
            </div>
            <div className="muted small">全部计数器：{JSON.stringify(g.counters)}</div>
          </section>

          <section className="growth-section">
            <h3>成长裁定反馈</h3>
            {outcomes.length === 0 ? (
              <div className="muted small">暂无成长裁定反馈。</div>
            ) : (
              <ul className="outcomes">
                {outcomes.slice(-8).reverse().map((o, i) => (
                  <li key={i} className={`outcome ${o.accepted ? "" : "reject"}`}>
                    <b>{o.accepted ? "已裁定" : "已拒绝"}</b> · {o.message}
                    {o.event_id ? `（${o.event_id}）` : ""}
                  </li>
                ))}
              </ul>
            )}
          </section>
        </div>
      </div>
    </div>
  );
}
