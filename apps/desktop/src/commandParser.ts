import type { PlayerCommand, RewardKind } from "./types";

export type ParseResult =
  | { ok: true; command: PlayerCommand; requireConfirm: boolean }
  | { ok: false; message: string };

// 自由输入只尝试映射到合法干预类型；无法映射或违反规则时明确拒绝，不悄悄执行。
export function parseFreeCommand(input: string): ParseResult {
  const text = input.trim();
  if (!text) {
    return { ok: false, message: "指令为空，未执行任何操作。" };
  }

  const drop = text.match(/^空投\s+([A-Za-z0-9_\u3400-\u9fff-]+)(?:\s+(?:给|到)\s+([A-Za-z0-9_\u3400-\u9fff-]+))?$/);
  if (drop) {
    return {
      ok: true,
      requireConfirm: false,
      command: {
        type: "air_drop",
        item_id: drop[1],
        target_character_id: drop[2] ?? null,
      },
    };
  }

  const rewrite = text.match(
    /^改写\s+([A-Za-z0-9_\u3400-\u9fff-]+)[:：]([A-Za-z0-9_\u3400-\u9fff-]+)\s+(?:为|改为|=)\s*(.+)$/,
  );
  if (rewrite) {
    const raw = rewrite[3].trim();
    let value: unknown = raw;
    try {
      value = JSON.parse(raw);
    } catch {
      // 非 JSON 文本按字符串处理，交由 Engine 白名单校验。
    }
    return {
      ok: true,
      requireConfirm: false,
      command: {
        type: "rewrite_fact",
        scene_id: rewrite[1],
        fact_id: rewrite[2],
        new_value: value,
      },
    };
  }

  const reroll = text.match(/^重掷\s+([A-Za-z0-9_\u3400-\u9fff-]+)\s+([A-Za-z0-9_\u3400-\u9fff-]+)\s+([A-Za-z0-9_\u3400-\u9fff-]+)$/);
  if (reroll) {
    return {
      ok: true,
      requireConfirm: false,
      command: {
        type: "reroll",
        character_id: reroll[1],
        action_id: reroll[2],
        check_id: reroll[3],
      },
    };
  }

  const reward = text.match(/^奖励\s+([A-Za-z0-9_\u3400-\u9fff-]+)\s+(属性|技能|血统)/);
  if (reward) {
    const kind: RewardKind =
      reward[2] === "属性" ? "attribute_plus1" : reward[2] === "技能" ? "skill_plus1" : "bloodline";
    return {
      ok: true,
      requireConfirm: true,
      command: { type: "reward", character_id: reward[1], reward: kind, confirmed: false },
    };
  }

  if (/^中止世界/.test(text)) {
    const reason = text.replace(/^中止世界\s*(?:原因[:：]\s*)?/, "").trim() || "玩家中止";
    return {
      ok: true,
      requireConfirm: true,
      command: { type: "abort_world", reason },
    };
  }

  return {
    ok: false,
    message: "没读懂这条指令。请检查格式，或使用上方的干预按钮。",
  };
}
