import type { EventEntry, UiView } from "./types";
import { actionLabel, roomsFor } from "./components/TacticalBoard";

export interface StoryLine {
  key: string;
  round: number;
  tone: string;
  text: string;
}

function str(p: Record<string, unknown>, key: string): string | undefined {
  const value = p[key];
  return typeof value === "string" ? value : undefined;
}

const EFFECT_TEXT: Record<string, string> = {
  reveal_visible_information: "仔细看过四周，新的线索浮了出来。",
  noise_alert: "一声异响在空荡的走廊里回荡，似乎惊动了什么。",
  no_clue: "翻找了一阵，没有找到有用的线索。",
  no_item: "手伸空了，什么也没拿到。",
};

const END_TEXT: Record<string, string> = {
  world_cleared: "世界通关，开始结算。",
  player_aborted: "主神中止了这个世界。",
  all_dead: "所有轮回者都倒下了。",
  world_failed: "世界判定失败。",
  round_limit_reached: "回合耗尽，世界结束。",
};

function nameOf(view: UiView, id: string | null, fallback = "某人"): string {
  return (id && view.characters.find((c) => c.id === id)?.name) || id || fallback;
}

function sceneName(view: UiView, id: string | undefined): string {
  if (!id) return "未知地点";
  return roomsFor(view).find((r) => r.id === id)?.name ?? id;
}

/**
 * 把一条公开事件转成自然语气的直播字幕。只读 UiView，不改动状态。
 * 返回 null 的事件（调度、提示词预算等）不进入观众可见的剧情流。
 */
export function narrateEvent(view: UiView, e: EventEntry): StoryLine | null {
  const p = e.payload ?? {};
  const round = e.round_id;
  const name = nameOf(view, e.actor_id);
  const target = nameOf(view, e.target_id);
  const text = str(p, "text") ?? str(p, "summary") ?? str(p, "message") ?? str(p, "reason") ?? "";

  let line: string | null = null;
  switch (e.event_type) {
    case "WorldStarted":
      line = "世界开启，轮回者入场。";
      break;
    case "KeeperBeatPlayed":
      line = str(p, "narration") ?? null;
      break;
    case "CommunicationSent": {
      const kind = str(p, "kind");
      if (kind === "private") line = `${name} 与 ${target} 私聊了几句（内容不公开）。`;
      else if (str(p, "body")) line = `${name}：“${str(p, "body")}”`;
      break;
    }
    case "ActionSubmitted":
      line = `${name}：${str(p, "intent") || actionLabel(str(p, "action_id") ?? "行动")}`;
      break;
    case "CheckResolved": {
      const rolls = Array.isArray(p.rolls) ? p.rolls.filter((v): v is number => typeof v === "number") : [];
      const modifier = typeof p.modifier === "number" ? p.modifier : 0;
      const total = typeof p.total === "number" ? p.total : 0;
      const target = typeof p.target === "number" ? p.target : 0;
      const ok = p.success === true;
      line = `检定${ok ? "成功" : "失败"} · ${actionLabel(str(p, "action_id") ?? "检定")}：${rolls.join("+")} ${
        modifier >= 0 ? "+ " : "- "
      }${Math.abs(modifier)} = ${total}，目标 ${target}。`;
      break;
    }
    case "DamageApplied": {
      const isRetaliation = str(p, "source") === "enemy_retaliation";
      const formula = isRetaliation && typeof p.attack === "number"
        ? `（${str(p, "enemy_name") ?? "敌人"}反击：${p.attack} − ${p.defense}）`
        : "";
      line = `${name} 受到了 ${typeof p.amount === "number" ? p.amount : "?"} 点伤害${formula}${
        typeof p.hp_after === "number" ? `，生命 ${p.hp_after}` : ""
      }。`;
      break;
    }
    case "EnemyDamaged": {
      const enemy = str(p, "enemy_name") ?? target;
      line = `${name} 击中 ${enemy}：攻击 ${typeof p.attack === "number" ? p.attack : "?"} − 防御 ${
        typeof p.defense === "number" ? p.defense : "?"
      } = ${typeof p.damage === "number" ? p.damage : "?"} 点伤害（剩余 ${
        typeof p.hp_after === "number" ? p.hp_after : "?"
      }/${typeof p.hp_before === "number" ? p.hp_before : "?"}）。`;
      break;
    }
    case "EnemyDefeated":
      line = `${name} 击倒了 ${str(p, "enemy_name") ?? target}。`;
      break;
    case "CharacterDied":
      line = `${name} 倒下了。`;
      break;
    case "ItemGranted":
      line = `${name} 拿到了 ${str(p, "item_id") ?? "一件物品"}。`;
      break;
    case "WorldFactChanged":
      if (str(p, "clue_id")) line = `${name} 发现了一条新线索。`;
      else if (str(p, "fact_type")) line = `现场发生了变化：${str(p, "fact_type")}。`;
      else line = "现场情报发生了变化。";
      break;
    case "WorldAdvanced":
      if (str(p, "scene_to")) {
        line = `${name} 前往${sceneName(view, str(p, "scene_to"))}。`;
      } else if (str(p, "exit_unlocked")) {
        line = `通往${sceneName(view, str(p, "exit_unlocked"))}的门开了。`;
      } else if (typeof p.heal === "number") {
        line = `${name} 恢复了 ${p.heal} 点生命。`;
      } else if (str(p, "effect")) {
        line = EFFECT_TEXT[str(p, "effect") ?? ""] ?? null;
      }
      break;
    case "InterventionUsed":
      line = `主神出手：${str(p, "kind") ?? "干预生效"}。`;
      break;
    case "WorldEnded":
      line = END_TEXT[str(p, "reason") ?? ""] ?? "世界结束。";
      break;
    case "PersonalPointsAwarded":
      line = `${name} 获得 ${typeof p.amount === "number" ? p.amount : 0} 个人点数（余额 ${
        typeof p.balance === "number" ? p.balance : 0
      }）。`;
      break;
    case "ShopPurchase":
      line = `${name} 花 ${typeof p.price === "number" ? p.price : 0} 个人点数买了「${
        str(p, "name") ?? str(p, "item_id") ?? "道具"
      }」。`;
      break;
    case "CycleStarted": {
      const nextWorld = str(p, "next_world_id");
      if (nextWorld) line = `主神开启了下一周目（${nextWorld}）。`;
      break;
    }
    case "ProgressCounterUpdated":
      if (str(p, "summary")) line = str(p, "summary")!;
      break;
    case "ActionRejected":
      line = `行动被驳回${text ? `：${text}` : "。"}`;
      break;
    case "CharacterRevived":
      line = `${name} 被主神拉了回来。`;
      break;
    default:
      break;
  }
  if (!line) return null;
  return { key: e.event_id, round, tone: e.event_type, text: line };
}

/** 最近几条公开直播字幕；包括行为、发言、检定、移动、伤亡和主神干预。 */
export function buildStory(view: UiView, limit = 5): StoryLine[] {
  const out: StoryLine[] = [];
  for (const e of view.events) {
    if (e.visibility !== "public" && e.visibility !== "private") continue;
    const line = narrateEvent(view, e);
    if (line) out.push(line);
  }
  return out.slice(-limit);
}
