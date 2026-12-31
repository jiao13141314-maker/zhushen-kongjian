import { useState } from "react";
import { formatBoundaries } from "../format";
import { InbornTalent, InnateTalent } from "./InnateTalent";
import { InnateAscension } from "./InnateAscension";
import type { ProgressionCommand, ProgressionOutcome, ScenarioOption, UiView } from "../types";

import {artKey, Dialog, Icon} from "./Interface";
import {partyFor,partyLabel} from "../party";
import {edition07, edition09, edition10, edition11, huntEdition, huntId} from "../scenarioInfo";
import {Market} from "./Market";

interface Props {
  hasAI:boolean;
  paceControls?: React.ReactNode;
  view: UiView | null;
  outcomes: ProgressionOutcome[];
  notice: string;
  busy: boolean;
  scenarios: ScenarioOption[];
  open: boolean;
  onClose: () => void;
  onMenu?: () => void;
  onSubmit: (command: ProgressionCommand | {type:"vote";participant_ids:string[]}) => void;
}

const TENDENCY_LABELS: Record<string, string> = {
  cautious: "谨慎",
  aggressive: "激进",
  empathetic: "共情",
};

function formatMap(map: Record<string, number> | undefined): string {
  const entries = Object.entries(map ?? {});
  return entries.length === 0 ? "无" : entries.map(([k, v]) => `${k} ${v}`).join(" · ");
}

export function GrowthPanel({ view, outcomes, notice, busy, scenarios, open, onClose, onMenu, onSubmit, hasAI, paceControls }: Props) {
  const [talentId, setTalentId] = useState("T_CHECK_PLUS1");
  const [talentHolder, setTalentHolder] = useState("R01");
  const [tendency, setTendency] = useState("cautious");
  const [memId, setMemId] = useState("");
  const [inheritTarget, setInheritTarget] = useState("R01");
  const [inheritKind, setInheritKind] = useState<"attribute" | "skill">("attribute");
  const [inheritName, setInheritName] = useState("体魄");
  const [worldId, setWorldId] = useState("");
  const [lineupChoice, setLineupChoice] = useState<string[] | null>(null);
  const [tab,setTab]=useState<"shop"|"lineup"|"growth"|"record"|"innate"|"recruit">(view?.growth.world_ended?"shop":"growth");

  if (!open || !view) return null;
  const g = view.growth;
  const chars = view.characters;
  // The single case ends here, even if a team wipe would unlock a repeat in a campaign.
  const finale = (edition07 || huntEdition) && view.world_id === huntId && g.world_ended;
  const fallen = finale ? chars.filter(c=>!c.alive && c.in_lineup!==false) : [];
  const living = chars.filter(c=>c.alive&&c.hp>0);
  const freeSlots = g.recruitment.free_slots??0;
  const availableMemories = g.memory_bodies.filter((m) => !m.consumed);
  const selectedMem = availableMemories.find((m) => m.memory_id === memId) ?? availableMemories[0];
  const activeTalents = g.talents.filter((t) => t.holder).length;

  // 视图来自 Engine 投影，表单默认值在选项失效时回退，避免提交不存在的 ID 或空名称。
  // D-032 与桌面投票一致，按剧本目录列出候选。目录读取失败时保留成长投影。
  const catalog = scenarios.length ? scenarios.map(({ world_id, name }) => ({
    world_id, name, unlocked: g.worlds.find((w) => w.world_id === world_id)?.unlocked ?? true,
  })) : g.worlds;
  const available = catalog.filter((w) => w.unlocked &&
    (view.team_wipe_pending || !view.scenarios_played?.includes(w.world_id)));
  const canField = (id:string) => partyFor(scenarios.find(w=>w.world_id===id)).min<=living.length;
  const selectedWorld = available.some(w=>w.world_id===worldId)
    ? worldId : (available.find(w=>canField(w.world_id))?.world_id??available[0]?.world_id??"");
  const nextScenario = scenarios.find(w => w.world_id === selectedWorld);
  const selectedTalentId = g.talents.some((t) => t.talent_id === talentId)
    ? talentId
    : (g.talents[0]?.talent_id ?? "");
  const selectedTalentHolder = living.some((c) => c.id === talentHolder)
    ? talentHolder
    : (living[0]?.id ?? "");
  const selectedTendency = g.recruitment.tendencies.includes(tendency)
    ? tendency
    : (g.recruitment.tendencies[0] ?? "");
  const selectedInheritTarget = living.some((c) => c.id === inheritTarget)
    ? inheritTarget
    : (living[0]?.id ?? "");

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
  const bounds=partyFor(nextScenario);
  const capacity=Math.min(bounds.max,g.character_slots);
  const defaultLineup=[...living.filter(c=>c.in_lineup!==false),...living.filter(c=>c.in_lineup===false)]
    .slice(0,Math.min(bounds.recommended,capacity)).map(c=>c.id);
  const lineup=lineupChoice===null?defaultLineup:lineupChoice.filter(id=>living.some(c=>c.id===id));
  const changed=lineup.length!==defaultLineup.length||lineup.some(id=>!defaultLineup.includes(id));
  const needsRecruit=living.length<bounds.min;
  const enough=lineup.length>=bounds.min&&lineup.length<=capacity;
  const canVote=g.world_ended&&available.some(w=>{
    const limits=partyFor(scenarios.find(s=>s.world_id===w.world_id));
    return lineup.length>=limits.min&&lineup.length<=limits.max;
  });
  const toggleLineup = (id: string) => {
    const next = lineup.includes(id) ? lineup.filter((x) => x !== id) : [...lineup, id];
    setLineupChoice(next);
  };
  const shopItems = g.shop_items ?? [];

  const panel=finale && (tab==="lineup"||tab==="recruit") ? "shop" :
    (!g.world_ended&&(tab==="shop"||tab==="lineup"||tab==="innate"))?"growth":tab;
  const title = finale ? "《"+huntId+"》"+(view.world_ended?.reason==="world_cleared"?"已通关":(edition11||edition10)&&view.world_ended?.reason==="all_dead"?"全队阵亡":edition11?"未通关":"本局结束")
    : g.world_ended?"主神空间":"永久成长";
  return (
    <Dialog title={title} className="growth-drawer wide-dialog" onClose={onClose}>
      <div className="growth-info"><span>空间 {g.space_level} 级 · {g.space_title}</span><span>金库 {view.treasury.vault_balance} 神力</span>{edition11||edition10?<span>出战 {chars.filter(c=>c.in_lineup!==false).length} 人{g.world_ended&&" · 生还 "+living.filter(c=>c.in_lineup!==false).length+" 人"}</span>:<span>队员上限 {g.character_slots} 人</span>}</div>
      <div className="page-tabs">
        {g.world_ended&&<button aria-pressed={panel==="shop"} onClick={()=>setTab("shop")}>{finale?"本局结算":"局间商店"}</button>}
        {g.world_ended&&!finale&&<>
        <button aria-pressed={panel==="lineup"} onClick={()=>setTab("lineup")}>下一剧本</button>
        <button aria-pressed={panel==="recruit"} onClick={()=>setTab("recruit")}>招募补员{freeSlots>0?" · "+freeSlots:""}</button></>}
        {g.world_ended&&<button className="innate-tab" aria-pressed={panel==="innate"} onClick={()=>setTab("innate")}>天赋成长</button>}
        <button aria-pressed={panel==="growth"} onClick={()=>setTab("growth")}>空间成长</button>
        <button aria-pressed={panel==="record"} onClick={()=>setTab("record")}>操作记录</button>
      </div>
      {notice&&<div className="session-status" role="status">{notice}</div>}
      {huntEdition&&!g.world_ended&&<p className="muted small">本局进行中。结算后可以在主神空间提升能力。</p>}
      <fieldset key={panel} className="drawer-body" disabled={busy||huntEdition&&!g.world_ended} aria-busy={busy}>
        {panel==="innate"&&<InnateAscension team={chars}/>}
        {panel==="shop"&&finale&&<section className="growth-section">
          <div className="takeaways">
            <p>{edition11?(view.world_ended?.reason==="world_cleared"?"小队破解了手机上的两条规则。":"这次小队没能通关。")+"回到主菜单可以重新组队。":edition10?(view.world_ended?.reason==="world_cleared"?"小队完成了李鸿瑞的委托，布里斯班得救了。":"这次行动失败了，没有保底奖励。")+"回到主菜单可以重新组队。":edition09?"这趟夜班结束了。回主菜单可以重新组队，再进一次商场。":"本次试玩只有这一个剧本。回主菜单点「重新组队开局」就能再玩一次。新一局的案情可能不同。"}</p>
            {!!fallen.length&&<p>{fallen.map(c=>c.name).join("、")}没能活着回来。</p>}
          </div>
        </section>}
        {panel==="shop"&&(!finale||living.some(c=>c.in_lineup!==false))&&<Market team={finale?living:chars} items={shopItems} decisions={g.shop_decisions} busy={busy}
          onRetry={()=>onSubmit({type:"resolve_shopping"})}/>}
        {panel==="lineup"&&<>
          <section className="growth-section">
            <div className="chapter-prep">
              <label>手动选择剧本
                <select value={selectedWorld} onChange={(e)=>{setWorldId(e.target.value);setLineupChoice(null)}}>
                  {!selectedWorld && <option value="">暂无可选剧本</option>}
                  {catalog.map((w) => (
                    <option key={w.world_id} value={w.world_id} disabled={!available.includes(w)}>
                      {w.name || w.world_id} · {partyLabel(scenarios.find(s=>s.world_id===w.world_id))}{!w.unlocked ? "（未解锁）" : !available.includes(w) ? "（本队已挑战）" : ""}
                    </option>
                  ))}
                </select>
              </label>
              {paceControls}
            </div>
            {nextScenario&&<div className={"next-scene "+artKey(selectedWorld)}>
              <h3>{nextScenario.name}</h3>
              <p>{nextScenario.description}</p>
            </div>}
            <div className="subhead">本剧本 {partyLabel(nextScenario)}　·　已选 {lineup.length} 人　·　存活 {living.length} 人</div>
            <div className="lineup-picker">
              {living.map(c=>{
                const on=lineup.includes(c.id);
                return <label key={c.id} className={"lineup-choice "+(on?"on":"")}>
                  <input type="checkbox" checked={on} disabled={!on&&lineup.length>=capacity} onChange={()=>toggleLineup(c.id)}/>
                  <span>{c.name}</span><small>{c.in_lineup===false?"待命 · ":""}{c.personal_points??0} 点</small>
                </label>;
              })}
            </div>
            {chars.some(c=>!c.alive)&&<p className="muted small">阵亡归档 · {chars.filter(c=>!c.alive).map(c=>c.name).join("、")}</p>}
            <div className="muted small">
              {!selectedWorld?"本队暂无可选剧本。全灭后组成新队才会重置记录。":needsRecruit?"人数不足，再补充 "+(bounds.min-living.length)+" 名队员才能出发。":
                !enough?"请按本剧本的人数要求调整队伍。":view.team_wipe_pending?"原出战队伍全灭，新队出发后将重新开放已挑战剧本。":"可以换上待命队员。同一支队伍不能重复进入已挑战剧本。"}
              {changed&&<button className="link" onClick={()=>setLineupChoice(null)}>推荐阵容</button>}
              {(needsRecruit||freeSlots>0)&&<button className="link" onClick={()=>setTab("recruit")}>{freeSlots?"去免费补员":"去招募"}</button>}
            </div>
            <button className="primary launch-team" disabled={!selectedWorld||!enough||!g.world_ended||g.shop_decisions==null}
              onClick={()=>onSubmit({type:"select_world",world_id:selectedWorld,participant_ids:lineup})}>
              查看下一个剧本的序章<Icon name="arrow"/>
            </button>
          </section>
          {hasAI&&<section className="growth-section">
            <h3>让队员投票选择</h3>
            <p className="muted">仅从未挑战且符合勾选人数的剧本中投票。投票会调用模型。选中后先读序章，确认行动后出发。</p>
            <button className="secondary" disabled={!canVote||g.shop_decisions==null}
              onClick={()=>onSubmit({type:"vote",participant_ids:lineup})}>投票选本</button>
          </section>}
        </>}
        {panel==="recruit"&&<>
          <section className="growth-section">
            <h3>{freeSlots?"免费补员 · 还可录用 "+freeSlots+" 人":"招募队员 · "+g.recruitment.cost+" 神力"}</h3>
            <p className="muted">{freeSlots?"阵亡者已归档，空缺不占名额。补齐初始三人之前，招募不花神力，刷新仍按原价收费。":living.length>=g.character_slots?"存活队员已满，升级空间可扩大名册。":g.space_level<2?"常规招募需要空间 2 级。阵亡后存活不足三人，可免费补员。":"录用后会进入待命名单，可以在出发前勾选。"}</p>
            <div className="muted small">
              每次 {g.recruitment.candidates_per_recruit} 名候选 · 本局刷新 {g.recruitment.refreshes_used}/
              {g.recruitment.refreshes_max}
            </div>
            <div className="form inline-form">
              <label>
                倾向
                <select value={selectedTendency} onChange={(e) => setTendency(e.target.value)}>
                  {g.recruitment.tendencies.map((t) => (
                    <option key={t} value={t}>
                      {TENDENCY_LABELS[t] ?? t}
                    </option>
                  ))}
                </select>
              </label>
              <button
                className="primary"
                disabled={!selectedTendency||!!g.recruit_candidates.length||living.length>=g.character_slots||(!freeSlots&&g.space_level<2)}
                onClick={() => onSubmit({ type: "recruit", tendency: selectedTendency })}
              >
                {freeSlots?"免费招募 · 三选一":"生成候选"}
              </button>
              <button
                className="secondary"
                disabled={!selectedTendency||!g.recruit_candidates.length||g.recruitment.refreshes_used>=g.recruitment.refreshes_max}
                onClick={() => onSubmit({ type: "refresh_candidates", tendency: selectedTendency })}
              >
                刷新 · {g.recruitment.cost} 神力
              </button>
            </div>
            {g.recruit_candidates.length === 0 ? (
              <div className="muted small">当前无待录用候选。</div>
            ) : (
              <div className="growth-list">
                {g.recruit_candidates.map((c) => (
                  <div className="growth-card" key={c.id}>
                    <div className="kv">
                      <span>{c.name}</span>
                      <button
                        className="primary"
                        onClick={() => {setLineupChoice(null);onSubmit({ type: "hire_candidate", candidate_id: c.id })}}
                      >
                        录用
                      </button>
                    </div>
                    <InbornTalent talent={c.inborn_talent} />
                    <InnateTalent talent={c.innate_talent} />
                    <div className="muted small">属性：{formatMap(c.attributes)}</div>
                    <div className="muted small">技能：{formatMap(c.skills)}</div>
                    <div className="muted small">性格：{c.personality}</div>
                    <div className="muted small">底线：{formatBoundaries(c.boundaries)}</div>
                  </div>
                ))}
              </div>
            )}
          </section>

          <button className="primary" disabled={!living.length} onClick={()=>setTab("lineup")}>编入下一剧本<Icon name="arrow"/></button>
        </>}
        {panel==="growth"&&<>
          <section className="growth-section"><h3>主神空间</h3>
            {g.upgrade ? (
              <div className="growth-card">
                <div className="kv">
                  <span>
                    下一等级　{g.upgrade.next_level} 级 · {g.upgrade.title}（角色槽 {g.upgrade.character_slots}）
                  </span>
                  <b className={g.upgrade.ready ? "ok-text" : ""}>
                    {g.upgrade.ready ? "可以升级" : "条件未满足"}
                  </b>
                </div>
                <div className="muted small">解锁：{g.upgrade.unlock} · 消耗：{g.upgrade.cost} 神力</div>
                {g.upgrade.blockers.length > 0 && (
                  <div className="muted small">未满足原因：{g.upgrade.blockers.join("；")}</div>
                )}
                <button
                  className="primary" disabled={!g.upgrade.ready}
                  onClick={() => onSubmit({ type: "upgrade_space_level" })}
                >
                  升级主神空间
                </button>
              </div>
            ) : (
              <div className="muted small">空间已达最高等级。</div>
            )}

          </section>
          <section className="growth-section">
            <h3>空间权能（已激活 {activeTalents} / {g.talent_slots} 槽）</h3>
            <div className="growth-list">
              {g.talents.map((t) => (
                <div className="growth-card" key={t.talent_id}>
                  <div className="kv">
                    <span>
                      {t.name} <span className="muted">(空间 {t.min_space_level} 级)</span>
                    </span>
                    <b>{t.holder ? `已绑定 ${t.holder}` : `需空间 ${t.min_space_level} 级`}</b>
                  </div>
                  <div className="muted small">
                    {t.talent_id==="T_CHECK_PLUS1"?"检定加 1。":t.talent_id==="T_FIRST_DEATH_EXEMPTION"?"首次濒死时保留 1 点生命。":""}{t.limit}
                  </div>
                </div>
              ))}
            </div>
            <div className="form inline-form">
              <label>
                  权能
                <select value={selectedTalentId} onChange={(e) => setTalentId(e.target.value)}>
                  {g.talents.map((t) => (
                    <option key={t.talent_id} value={t.talent_id}>
                      {t.name}
                    </option>
                  ))}
                </select>
              </label>
              <label>
                绑定角色
                <select value={selectedTalentHolder} onChange={(e) => setTalentHolder(e.target.value)}>
                  {living.map((c) => (
                    <option key={c.id} value={c.id}>
                      {c.name}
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
                绑定权能
              </button>
            </div>
          </section>

          <section className="growth-section">
            <h3>记忆体与继承</h3>
            <div className="muted small">
              每次只复制 {g.inheritance_rules.copies_per_inheritance} 项（1 点属性或 1 级技能）·
              属性上限 {g.inheritance_rules.attribute_cap} · 每角色最多继承 {g.inheritance_rules.max_per_character} 次 ·
              成本 {g.inheritance_rules.cost} 神力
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
                    {living.map((c) => (
                      <option key={c.id} value={c.id}>
                        {c.name}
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
                  确认继承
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
            <h3>成就与进度计数器</h3>
            <div className="growth-list">
              {g.achievements.map((a) => (
                <div className="kv" key={a.key}>
                  <span>
                    {a.label}
                  </span>
                  <b className={a.unlocked ? "ok-text" : ""}>
                    {a.current} / {a.threshold} {a.unlocked ? "已解锁" : "未解锁"}
                  </b>
                </div>
              ))}
            </div>
            <details className="advanced"><summary>详细进度</summary>{formatMap(g.counters)}</details>
          </section>


        </>}
        {panel==="record"&&<>
          <h3>最近的操作</h3>
          {!outcomes.length?<div className="empty">还没有成长或购物记录。</div>:<ul className="outcomes">
            {outcomes.slice(-12).reverse().map((o,i)=><li className={"outcome "+(o.accepted?"":"reject")} key={i}>{o.accepted?"完成":"未完成"} · {o.message}</li>)}
          </ul>}
        </>}
      </fieldset>
      {finale?<div className="shop-footer">
        {onMenu?<><button type="button" className="secondary" onClick={onClose}>返回结算</button>
          <button type="button" className="primary" disabled={busy} onClick={onMenu}><Icon name="home"/>回主菜单</button></>:
          <><span>{huntEdition?"结算完成后，可以回主菜单。":"回到结算画面，点「返回大厅」就能回主菜单。"}</span>
            <button type="button" className="primary" onClick={onClose}>返回结算</button></>}
      </div>:panel==="shop"&&<div className="shop-footer"><span>未花完的点数由队员保留。</span><button className="primary" onClick={()=>setTab("lineup")}>选择下一剧本<Icon name="arrow"/></button></div>}
    </Dialog>
  );
}
