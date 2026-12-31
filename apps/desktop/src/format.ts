// 名册投影中的底线与装备是结构化对象数组（与 Engine/Core 数据模型一致），
// 不得直接用 Array.join 渲染，否则会显示 [object Object]。

function asRecord(value: unknown): Record<string, unknown> | null {
  return typeof value === "object" && value !== null && !Array.isArray(value)
    ? (value as Record<string, unknown>)
    : null;
}

function text(value: unknown): string {
  if (value === null || value === undefined) return "";
  if (typeof value === "string") return value;
  if (typeof value === "number" || typeof value === "boolean") return String(value);
  return JSON.stringify(value);
}

const PHASE_LABELS: Record<string, string> = {
  broadcast: "世界广播",
  communication: "公开通讯",
  private_reply: "私聊回应",
  action: "行动提交",
  resolve: "行动裁定",
  awaiting_intervention: "等待主神",
  round_end: "回合结束",
  world_end: "世界结算",
};

export function phaseLabel(phase: string): string {
  return PHASE_LABELS[phase] ?? phase;
}

const boundaryNames: Record<string,string> = {
  trade_no_exit: "在没有退路时交易",
  shield_other: "无偿替他人挡伤害",
  sacrifice_as_tool: "被当成诱饵牺牲",
  follow_hidden_lead: "跟随隐瞒危险的人",
  enter_forbidden_area: "闯入明确禁止的区域",
  abandon_living_ally: "丢下仍活着的队友",
};

export function formatBoundaries(value: unknown): string {
  if (!Array.isArray(value) || value.length === 0) return "—";
  return value.map((item) => {
    const record = asRecord(item);
    if (!record) return text(item) || "—";
    const action = text(record.forbidden_action);
    const severity = text(record.severity);
    const id = text(record.boundary_id);
    const name = boundaryNames[action] || action || id;
    if (name && severity === "absolute") return "绝不" + name;
    if (name && severity === "strong") return "通常拒绝" + name;
    if (name) return name;
    return text(record.trigger) || id || "—";
  }).join("。");
}

export function formatEquipment(value: unknown): string {
  if (!Array.isArray(value) || value.length === 0) return "—";
  return value.map((item) => {
    const record = asRecord(item);
    if (!record) return text(item) || "—";
    const name = text(record.name);
    const id = text(record.id);
    return name || id || "—";
  }).join("、");
}
