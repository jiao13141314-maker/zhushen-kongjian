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

export function formatBoundaries(value: unknown): string {
  if (!Array.isArray(value) || value.length === 0) return "—";
  return value.map((item) => {
    const record = asRecord(item);
    if (!record) return text(item) || "—";
    const action = text(record.forbidden_action);
    const severity = text(record.severity);
    const id = text(record.boundary_id);
    if (action && severity) return `${action}（${severity}）`;
    if (action) return action;
    if (id && severity) return `${id}（${severity}）`;
    return text(record.trigger) || id || "—";
  }).join("；");
}

export function formatEquipment(value: unknown): string {
  if (!Array.isArray(value) || value.length === 0) return "—";
  return value.map((item) => {
    const record = asRecord(item);
    if (!record) return text(item) || "—";
    const name = text(record.name);
    const id = text(record.id);
    if (name && id && name !== id) return `${name}（${id}）`;
    return name || id || "—";
  }).join("、");
}
