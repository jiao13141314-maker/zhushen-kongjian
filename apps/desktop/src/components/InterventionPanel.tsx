import { useState } from "react";
import type { CommandOutcome, PlayerCommand, RewardKind, UiView } from "../types";

interface Props {
  view: UiView | null;
  outcomes: CommandOutcome[];
  notice: string;
  onSubmit: (command: PlayerCommand) => void;
  onFreeText: (text: string) => void;
}

interface ConfirmState {
  command: PlayerCommand;
  label: string;
  price: number | null;
  detail: string;
}

const REWARD_LABELS: Record<RewardKind, string> = {
  attribute_plus1: "属性 +1",
  skill_plus1: "技能 +1",
  bloodline: "血统赐福",
};

export function InterventionPanel({ view, outcomes, notice, onSubmit, onFreeText }: Props) {
  const [active, setActive] = useState<string>("");
  const [itemId, setItemId] = useState("I05");
  const [dropTarget, setDropTarget] = useState("");
  const [sceneId, setSceneId] = useState("S02");
  const [factId, setFactId] = useState("F03");
  const [factValue, setFactValue] = useState("unlocked");
  const [rerollChar, setRerollChar] = useState("R01");
  const [rerollAction, setRerollAction] = useState("");
  const [rerollCheck, setRerollCheck] = useState("");
  const [rewardChar, setRewardChar] = useState("R01");
  const [rewardKind, setRewardKind] = useState<RewardKind>("attribute_plus1");
  const [abortReason, setAbortReason] = useState("玩家中止");
  const [freeText, setFreeText] = useState("");
  const [confirm, setConfirm] = useState<ConfirmState | null>(null);

  const entries = view?.intervention_entries ?? [];
  const entry = (kind: string) => entries.find((e) => e.kind === kind);
  const greyed =
    !view ||
    view.interventions_remaining <= 0 ||
    view.phase === "world_end" ||
    view.phase === "awaiting_intervention" ||
    view.prompt !== null;
  const canUse = (kind: string) => !greyed && (entry(kind)?.enabled ?? false);
  const chars = view?.characters ?? [];

  const toggle = (kind: string) => setActive((prev) => (prev === kind ? "" : kind));

  const rewardPrice = (kind: string) => entry(`reward_${kind}`)?.price ?? 0;

  const submitReward = () => {
    const price = rewardPrice(rewardKind);
    setConfirm({
      command: { type: "reward", character_id: rewardChar, reward: rewardKind, confirmed: false },
      label: `奖励 · ${rewardChar} ${REWARD_LABELS[rewardKind]}`,
      price,
      detail: `内容：${rewardChar} 获得 ${REWARD_LABELS[rewardKind]}；代价：${price} 神力与 1 次干预额度；世界中留下可见异常痕迹，不暴露主神来源。`,
    });
  };

  const submitAbort = () => {
    setConfirm({
      command: { type: "abort_world", reason: abortReason },
      label: "中止世界",
      price: 0,
      detail: `内容：立即结束当前世界（原因：${abortReason}）；代价：不扣神力，占用 1 次干预额度；进入世界结算。`,
    });
  };

  return (
    <aside className="pane pane-right">
      <div className="pane-head">
        <h2>主神干预台</h2>
        <span className={`badge ${greyed ? "badge-off" : ""}`}>
          剩余 {view?.interventions_remaining ?? 0} 次
        </span>
      </div>

      {view && (
        <>
          <section className="block">
            <h3>神力（金库 / 本局可用 / 本局已花）</h3>
            <div className="treasury">
              <div className="t-cell">
                <span>金库余额</span>
                <b>{view.treasury.vault_balance}</b>
              </div>
              <div className="t-cell">
                <span>本局可用</span>
                <b>{view.treasury.run_available}</b>
              </div>
              <div className="t-cell">
                <span>本局已花</span>
                <b>{view.treasury.run_spent}</b>
              </div>
            </div>
            <div className="kv">
              <span>总干预</span>
              <b>
                已用 {view.interventions_used} / 剩余 {view.interventions_remaining}
              </b>
            </div>
            <div className="kv">
              <span>免死（仅死亡判定节点弹出）</span>
              <b>
                已用 {view.death_override_used} / 剩余 {view.death_override_remaining}
              </b>
            </div>
            {greyed && (
              <div className="notice warn">
                干预入口已置灰：次数用尽、免死弹窗待答或世界已结束，不提供超限按钮。
              </div>
            )}
          </section>

          <section className="block">
            <h3>干预操作</h3>
            <div className="intervention-list">
              {entries.map((e) => {
                const enabled = canUse(e.kind);
                const isReward = e.kind.startsWith("reward_");
                const isAbort = e.kind === "abort_world";
                return (
                  <div className={`intervention ${enabled ? "" : "disabled"}`} key={e.kind}>
                    <button
                      className="intervention-head"
                      disabled={!enabled}
                      onClick={() => toggle(e.kind)}
                    >
                      <span className="label">{e.label}</span>
                      <span className="price">{e.price > 0 ? `${e.price} 神力` : "不扣神力"}</span>
                      <span className="quota">剩余额度 {e.remaining_quota}</span>
                    </button>
                    <div className="muted small consequence">{e.consequence}</div>
                    {active === e.kind && enabled && (
                      <div className="form">
                        {e.kind === "air_drop" && (
                          <>
                            <label>
                              物品 ID（须存在于数据表）
                              <input value={itemId} onChange={(ev) => setItemId(ev.target.value)} />
                            </label>
                            <label>
                              指定角色（可选，留空投向当前场景）
                              <select value={dropTarget} onChange={(ev) => setDropTarget(ev.target.value)}>
                                <option value="">当前场景</option>
                                {chars.map((c) => (
                                  <option key={c.id} value={c.id}>
                                    {c.id} · {c.name}
                                  </option>
                                ))}
                              </select>
                            </label>
                            <button
                              className="primary"
                              onClick={() => {
                                onSubmit({
                                  type: "air_drop",
                                  item_id: itemId.trim(),
                                  target_character_id: dropTarget || null,
                                });
                                setActive("");
                              }}
                            >
                              提交空投（{e.price} 神力）
                            </button>
                          </>
                        )}
                        {e.kind === "rewrite_fact" && (
                          <>
                            <label>
                              场景 ID
                              <input value={sceneId} onChange={(ev) => setSceneId(ev.target.value)} />
                            </label>
                            <label>
                              事实 ID（仅 mutable:true 白名单且已发现）
                              <input value={factId} onChange={(ev) => setFactId(ev.target.value)} />
                            </label>
                            <label>
                              新值（JSON 或字符串）
                              <input value={factValue} onChange={(ev) => setFactValue(ev.target.value)} />
                            </label>
                            <button
                              className="primary"
                              onClick={() => {
                                let value: unknown = factValue;
                                try {
                                  value = JSON.parse(factValue);
                                } catch {
                                  // 由 Engine 做值域校验
                                }
                                onSubmit({
                                  type: "rewrite_fact",
                                  scene_id: sceneId.trim(),
                                  fact_id: factId.trim(),
                                  new_value: value,
                                });
                                setActive("");
                              }}
                            >
                              提交改写（{e.price} 神力）
                            </button>
                          </>
                        )}
                        {e.kind === "reroll" && (
                          <>
                            <label>
                              角色 ID
                              <select value={rerollChar} onChange={(ev) => setRerollChar(ev.target.value)}>
                                {chars.map((c) => (
                                  <option key={c.id} value={c.id}>
                                    {c.id} · {c.name}
                                  </option>
                                ))}
                              </select>
                            </label>
                            <label>
                              行动 ID
                              <input value={rerollAction} onChange={(ev) => setRerollAction(ev.target.value)} />
                            </label>
                            <label>
                              检定 ID
                              <input value={rerollCheck} onChange={(ev) => setRerollCheck(ev.target.value)} />
                            </label>
                            <button
                              className="primary"
                              onClick={() => {
                                onSubmit({
                                  type: "reroll",
                                  character_id: rerollChar,
                                  action_id: rerollAction.trim(),
                                  check_id: rerollCheck.trim(),
                                });
                                setActive("");
                              }}
                            >
                              提交重掷（{e.price} 神力）
                            </button>
                          </>
                        )}
                        {isReward && (
                          <>
                            <label>
                              角色
                              <select value={rewardChar} onChange={(ev) => setRewardChar(ev.target.value)}>
                                {chars.map((c) => (
                                  <option key={c.id} value={c.id}>
                                    {c.id} · {c.name}
                                  </option>
                                ))}
                              </select>
                            </label>
                            <label>
                              奖励类型
                              <select
                                value={rewardKind}
                                onChange={(ev) => setRewardKind(ev.target.value as RewardKind)}
                              >
                                <option value="attribute_plus1">属性 +1</option>
                                <option value="skill_plus1">技能 +1</option>
                                <option value="bloodline">血统赐福</option>
                              </select>
                            </label>
                            <button className="primary" onClick={submitReward}>
                              查看代价并二次确认
                            </button>
                          </>
                        )}
                        {isAbort && (
                          <>
                            <label>
                              中止原因
                              <input value={abortReason} onChange={(ev) => setAbortReason(ev.target.value)} />
                            </label>
                            <button className="primary danger-btn" onClick={submitAbort}>
                              二次确认中止世界
                            </button>
                          </>
                        )}
                      </div>
                    )}
                  </div>
                );
              })}
              <div className="intervention static">
                <div className="intervention-head">
                  <span className="label">免死（自动触发）</span>
                  <span className="price">100 神力</span>
                  <span className="quota">剩余 {view.death_override_remaining} 次</span>
                </div>
                <div className="muted small consequence">
                  仅在角色即将死亡时弹窗，只提供「干预」与「不干预」；计入总干预额度。
                </div>
              </div>
            </div>
          </section>

          <section className="block">
            <h3>自由输入映射</h3>
            <textarea
              rows={2}
              placeholder="例如：空投 I05 给 R01 / 改写 S02:F03 为 unlocked / 重掷 R01 a1 c1 / 奖励 R01 属性 / 中止世界"
              value={freeText}
              onChange={(ev) => setFreeText(ev.target.value)}
            />
            <button
              className="secondary"
              disabled={greyed || !freeText.trim()}
              onClick={() => {
                onFreeText(freeText);
                setFreeText("");
              }}
            >
              尝试映射并提交
            </button>
            <div className="muted small">无法映射或违反规则时明确拒绝，不悄悄执行非法效果。</div>
          </section>

          <section className="block">
            <h3>裁定反馈</h3>
            {notice && <div className="notice">{notice}</div>}
            {outcomes.length === 0 ? (
              <div className="muted small">暂无裁定反馈。</div>
            ) : (
              <ul className="outcomes">
                {outcomes.slice(-8).reverse().map((o, i) => (
                  <li key={i} className={`outcome ${o.status === "Rejected" ? "reject" : ""}`}>
                    <b>{o.status}</b> · {o.message}
                    {o.price !== null ? `（${o.price} 神力）` : ""}
                  </li>
                ))}
              </ul>
            )}
          </section>
        </>
      )}

      {confirm && (
        <div className="confirm-mask">
          <div className="confirm-box">
            <h3>二次确认 · {confirm.label}</h3>
            <p>{confirm.detail}</p>
            <p className="muted small">神力代价：{confirm.price === 0 ? "不扣神力" : `${confirm.price} 神力`} · 占用 1 次干预额度</p>
            <div className="confirm-actions">
              <button
                className="primary"
                onClick={() => {
                  const cmd = confirm.command;
                  setConfirm(null);
                  if (cmd.type === "reward") onSubmit({ ...cmd, confirmed: true });
                  else onSubmit(cmd);
                }}
              >
                确认执行
              </button>
              <button className="secondary" onClick={() => setConfirm(null)}>
                取消
              </button>
            </div>
          </div>
        </div>
      )}
    </aside>
  );
}
