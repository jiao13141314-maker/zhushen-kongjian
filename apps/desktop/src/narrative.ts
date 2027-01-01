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

const INTERVENTION_TEXT: Record<string,string> = {
  air_drop:"投放物品", rewrite_fact:"改写现场条件", reroll:"重新检定", reward:"奖励队员",
  reward_attribute_plus1:"提升属性", reward_skill_plus1:"提升技能", reward_bloodline:"赐予血统",
  abort_world:"中止世界", death_override:"免死救援"
};

const END_TEXT: Record<string, string> = {
  world_cleared: "世界通关，开始结算。",
  player_aborted: "主神中止了这个世界。",
  all_dead: "所有轮回者都倒下了。",
  world_failed: "世界判定失败。",
  round_limit_reached: "回合耗尽，世界结束。",
};

/** 从事件流收集 action_id→中文名映射（WorldAdvanced/ActionSubmitted 都带 action_name）。 */
export function actionNames(view: UiView): Map<string, string> {
  const map = new Map<string, string>();
  for (const e of view.events) {
    const p = e.payload ?? {};
    const id = typeof p.action_id === "string" ? p.action_id : null;
    const nm = typeof p.action_name === "string" ? p.action_name : null;
    if (id && nm && !map.has(id)) map.set(id, nm);
  }
  return map;
}

/** 优先用事件流里的中文名，找不到再退回内置标签或原始 id。 */
function labelFor(view: UiView, id: string | null): string {
  if (!id) return "行动";
  return actionNames(view).get(id) ?? actionLabel(id);
}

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
  // The engine emits a separate public placeholder for private exchanges.
  if (e.visibility !== "public") return null;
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
    case "TalentTriggered":
      if (p.kind === "innate" || p.kind === "inborn") line = str(p, "text") ?? null;
      break;
    case "CharacterRecruited":
    case "InnateDecision":
      line = str(p, "text") ?? null;
      break;
    case "CommunicationSent": {
      const kind = str(p, "kind");
      if (kind === "private") line = `${name} 与 ${target} 私聊了几句（内容不公开）。`;
      else if (kind === "public" && !p.content_hidden && str(p, "body")) line = `${name}：“${str(p, "body")}”`;
      break;
    }
    case "ActionSubmitted":
      line = `${name}决定「${str(p, "action_name") || labelFor(view, str(p, "action_id") ?? null)}」。`;
      break;
    case "CheckResolved": {
      const rolls = Array.isArray(p.rolls) ? p.rolls.filter((v): v is number => typeof v === "number") : [];
      const modifier = typeof p.modifier === "number" ? p.modifier : 0;
      const total = typeof p.total === "number" ? p.total : 0;
      const target = typeof p.target === "number" ? p.target : 0;
      const ok = p.success === true;
      line = `${name}${labelFor(view, str(p, "action_id") ?? null)}检定${ok ? "成功" : "失败"}：${total}/${target}（${rolls.join("+")}${modifier >= 0 ? "+" : "−"}${Math.abs(modifier)}）。`;
      break;
    }
    case "DamageApplied": {
      const isRetaliation = str(p, "source") === "enemy_retaliation";
      const amount = typeof p.amount === "number" ? p.amount : "?";
      const formula = isRetaliation && typeof p.attack === "number"
        ? `（${str(p, "enemy_name") ?? "敌人"}反击）`
        : "";
      line = `${name}受伤 −${amount}${formula}${
        typeof p.hp_after === "number" ? `，生命剩 ${p.hp_after}` : ""
      }。`;
      break;
    }
    case "EnemyDamaged": {
      const enemy = str(p, "enemy_name") ?? target;
      line = `${name}击中${enemy} −${typeof p.damage === "number" ? p.damage : "?"}${
        typeof p.hp_after === "number" && typeof p.hp_before === "number"
          ? `（剩 ${p.hp_after}/${p.hp_before}）` : ""
      }。`;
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
    case "WorldFactChanged": {
      const fact = str(p, "fact_id");
      if (p.story_clue === true) {
        const observed = str(p,"field_note");
        if (!observed) return null;
        line = name+"留意到，"+observed;
      }
      else if (str(p,"clue_id")) line = `${name}发现了线索「${str(p,"clue_id")}」。`;
      else if (fact && /[\u4e00-\u9fff]/.test(fact)) {
        const value = p.new ?? p.new_value;
        const change = value === true ? "已开启" : value === false ? "已关闭" : "的状态发生了变化";
        line = `${fact}${change}。`;
      } else line = "现场情报发生了变化。";
      break;
    }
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
    case "InterventionUsed": {
      const kind=str(p,"kind");
      const cost=typeof p.cost==="number"&&p.cost>0?`，消耗 ${p.cost} 神力`:"";
      const entry=view.intervention_entries?.find(item=>item.kind===kind);
      const description = p.hp_after===1 && e.actor_id && e.actor_id!=="main_god"
        ? `救下${name}，保留 1 点生命`
        : entry?.label ?? INTERVENTION_TEXT[kind || ""] ?? "干预生效";
      line = `主神干预 · ${description}${cost}。`;
      break;
    }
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
  // Live captions follow the current world only. The full record stays in ReviewDrawer.
  let start = view.events.length - 1;
  for (; start>=0; start--) {
    const event=view.events[start];
    if(event.visibility!=="public") continue;
    if(event.event_type==="WorldStarted") break;
    if(event.event_type==="CycleStarted"){start++;break;}
  }
  // Read backwards from the current party. Attribute speech to the place
  // where it happened, even when the speaker has since crossed a door.
  const at=new Map(view.characters.filter(c=>c.in_lineup!==false).map(c=>[c.id,c.scene_id]));
  // The map/replay captions show committed public actions, never proposed orders.
  for(let i=view.events.length-1;i>=Math.max(0,start)&&out.length<limit;i--){
    const e=view.events[i];
    if(e.visibility!=="public"||e.payload.content_hidden===true||e.event_type==="ActionSubmitted"||e.event_type==="ActionIntent")continue;
    const p=e.payload;
    if(e.event_type==="WorldAdvanced"&&e.actor_id&&at.has(e.actor_id)&&str(p,"scene_from")&&str(p,"scene_to")){
      at.set(e.actor_id,str(p,"scene_from")!);
    }
    if(e.event_type==="WorldAdvanced"&&p.exit_unlocked&&!p.scene_to&&!p.story_action)continue;
    const label=e.event_type==="WorldAdvanced"&&p.story_action===true&&e.actor_id&&!p.scene_to&&str(p,"action_name");
    const line=label?{key:e.event_id,round:e.round_id,tone:e.event_type,text:nameOf(view,e.actor_id)+" · "+label}:narrateEvent(view,e);
    const here=str(p,"scene_id")||(e.actor_id&&at.get(e.actor_id));
    if(line&&here&&new Set(at.values()).size>1&&
        (label||e.event_type==="CommunicationSent"||e.event_type==="KeeperBeatPlayed"||p.story_clue===true)){
      line.text="【"+here+"】"+line.text;
    }
    if(line)out.push(line);
  }
  return out.reverse();
}
