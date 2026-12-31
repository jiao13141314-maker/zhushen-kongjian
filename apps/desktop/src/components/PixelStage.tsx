import { useEffect, useMemo, useRef, useState } from "react";
import type { CharacterView, UiView } from "../types";
import { journey, placeName } from "../journey";
import { backdrop } from "./live/backdrops";
import { storyAction } from "./live/sequence";
import "./journey.css";

// 像素直播舞台：纯前端投影，只读取 UiView 中已有的事件与角色快照，不修改任何规则与数据。
const STAGE_W = 320;
const STAGE_H = 128;
const GROUND_Y = 88; // 墙面与地面分界
const FEET_Y = 114; // 像素小人脚底基线
const SPRITE_W = 22;
const SPRITE_H = 30;

type SceneKind = "hall" | "corridor" | "storage" | "lobby" | "ward" | "pharmacy";

const SCENE_KINDS: Record<string, SceneKind> = {
  S01: "hall",
  S02: "corridor",
  S03: "storage",
  S11: "lobby",
  S12: "ward",
  S13: "pharmacy",
};

export function sceneKind(sceneId: string): SceneKind {
  const known = SCENE_KINDS[sceneId];
  if (known) return known;
  const last = sceneId.slice(-1);
  if (last === "1") return "hall";
  if (last === "2") return "corridor";
  return "storage";
}

// 22x30 像素小人（1px 外轮廓 + 三档明暗）：
// o 轮廓 / h 头发 / H 头发亮 / s 肤 / S 肤暗 / e 眼 / w 眼白 / r 腮红
// c 外衣 / C 外衣亮 / d 外衣暗 / P 下装 / B 鞋 / k 鞋亮
const SPRITE_ROWS = [
  "......oooooooooo......",
  "....ooHHHHHHHHHHoo....",
  "...oHHHHHHHHHHHHHHo...",
  "..oHHHHHHHHHHHHHHHHo..",
  "..oHHHHhhhhhhhhHHHHo..",
  "..oHHhhhhhhhhhhhhHHo..",
  "..ohhhhhhhhhhhhhhhho..",
  "..ohhsssssssssssshho..",
  "..ohhsssssssssssshho..",
  "..ohhsswesssswesshho..",
  "..ohhsrssssssssrshho..",
  "..ohhsssssssssssshho..",
  "....ohSSSSSSSSSSho....",
  "........osssso........",
  "...oCCccccccccccCCo...",
  "..osccccccccccccccso..",
  "..osccccccccccccccso..",
  "..oSccccccccccccccSo..",
  "..odccccccccccccccdo..",
  "...oddddddddddddddo...",
  "....oPPPPPooPPPPPo....",
  "....oPPPPPooPPPPPo....",
  "....oPPPPPooPPPPPo....",
  "....oPPPPPooPPPPPo....",
  ".....oPPPPooPPPPo.....",
  ".....oPPPPooPPPPo.....",
  ".....oPPPPooPPPPo.....",
  "....oBBBBBooBBBBBo....",
  "....oBkkkBooBkkkBo....",
  "....oooooooooooooo....",
];

export interface Palette {
  o: string;
  h: string;
  H: string;
  s: string;
  S: string;
  e: string;
  w: string;
  r: string;
  c: string;
  C: string;
  d: string;
  P: string;
  B: string;
  k: string;
}

const PALETTES: Palette[] = [
  // 沈九：锈橙外套 + 深棕发
  {
    o: "#1a1310", h: "#3a2a1e", H: "#5c4430", s: "#f4caa2", S: "#d49f77",
    e: "#1b1410", w: "#ffffff", r: "#e2877a", c: "#d07a3e", C: "#eda25c",
    d: "#96521f", P: "#353b47", B: "#201812", k: "#3a2c20",
  },
  // 大孟：蓝色外套 + 黑发
  {
    o: "#10141a", h: "#1e1a16", H: "#3a322a", s: "#eec096", S: "#cf9a6e",
    e: "#14100c", w: "#ffffff", r: "#d98d80", c: "#3f7fbf", C: "#5fa4e0",
    d: "#2a5a8c", P: "#2c3340", B: "#141a22", k: "#2a3340",
  },
  // 阿岚：青绿外套 + 紫发
  {
    o: "#15121c", h: "#4a2b55", H: "#70448a", s: "#f4cda9", S: "#d6a37e",
    e: "#1a1220", w: "#ffffff", r: "#e08fa5", c: "#3f9c8f", C: "#5fc2b3",
    d: "#2a6f66", P: "#3a3247", B: "#1a1622", k: "#322b3d",
  },
  // 备用：紫衣
  {
    o: "#14121a", h: "#2e2a4a", H: "#464070", s: "#e8c3a3", S: "#c99b79",
    e: "#14121c", w: "#ffffff", r: "#d78b9e", c: "#9a5fb5", C: "#bb82d6",
    d: "#6d3f86", P: "#333044", B: "#191624", k: "#2e2a3e",
  },
  // 备用：赭红衣
  {
    o: "#1a1414", h: "#3a3320", H: "#5a4f30", s: "#f1cba5", S: "#d3a47d",
    e: "#1a160e", w: "#ffffff", r: "#dd9282", c: "#b5564f", C: "#d97a72",
    d: "#843b36", P: "#363a40", B: "#1c1a18", k: "#332d28",
  },
];
const CHAR_PALETTE: Record<string, number> = { R01: 0, R02: 1, R03: 2 };
export const DEAD_PALETTE: Palette = {
  o: "#0e1013", h: "#3b3f45", H: "#4f545b", s: "#9aa0a6", S: "#82888e",
  e: "#16191d", w: "#c9ced3", r: "#7d8388", c: "#565b63", C: "#646a73",
  d: "#3f4349", P: "#3a3d42", B: "#22252a", k: "#2f3338",
};

export function paletteFor(id: string, order: number): Palette {
  const fixed = CHAR_PALETTE[id];
  if (fixed !== undefined) return PALETTES[fixed];
  return PALETTES[3 + (Math.abs(order) % 2)];
}

const spriteCache = new Map<string, HTMLCanvasElement>();

export function getSprite(palette: Palette, white = false): HTMLCanvasElement {
  const key = white ? "white" : palette.c;
  const hit = spriteCache.get(key);
  if (hit) return hit;
  const cv = document.createElement("canvas");
  cv.width = SPRITE_W;
  cv.height = SPRITE_H;
  const g = cv.getContext("2d");
  if (g) {
    for (let r = 0; r < SPRITE_ROWS.length; r++) {
      const row = SPRITE_ROWS[r];
      for (let c = 0; c < SPRITE_W; c++) {
        const ch = row[c] ?? ".";
        if (ch === ".") continue;
        const color = white ? "#ffffff" : palette[ch as keyof Palette];
        if (!color) continue;
        g.fillStyle = color;
        g.fillRect(c, r, 1, 1);
      }
    }
  }
  spriteCache.set(key, cv);
  return cv;
}

// ---------- 事件 → 舞台分镜 ----------

type BeatKind =
  | "speak"
  | "narration"
  | "whisper"
  | "act"
  | "check"
  | "damage"
  | "die"
  | "heal"
  | "item"
  | "fact"
  | "move"
  | "end"
  | "intervene";

interface CharState {
  id: string;
  name: string;
  hp: number;
  maxHp: number;
  alive: boolean;
}

interface CheckDetail {
  actionId: string;
  rolls: number[];
  modifier: number;
  total: number;
  target: number;
  success: boolean;
}

interface Beat {
  key: string;
  kind: BeatKind;
  round: number;
  actor: string | null;
  target: string | null;
  text: string;
  sceneId: string;
  positions: Record<string, string>;
  chars: CharState[];
  check?: CheckDetail;
  amount?: number;
}

const DURATION: Record<BeatKind, number> = {
  speak: 1700,
  narration: 2800,
  whisper: 1200,
  act: 1400,
  check: 1600,
  damage: 900,
  die: 1700,
  heal: 900,
  item: 1000,
  fact: 1000,
  move: 1100,
  end: 2400,
  intervene: 1500,
};

function beatDuration(beat:Beat):number{
  return Math.max(DURATION[beat.kind],Math.min(9500,900+beat.text.length*105));
}

function str(p: Record<string, unknown>, k: string): string | undefined {
  const v = p[k];
  return typeof v === "string" ? v : undefined;
}

const INTERVENTION_LABELS: Record<string, string> = {
  air_drop: "空投物资",
  rewrite_fact: "改写事实",
  reroll: "重掷检定",
  reward_attribute_plus1: "奖励·属性 +1",
  reward_skill_plus1: "奖励·技能 +1",
  reward_bloodline: "奖励·血统赐福",
  abort_world: "中止世界",
};

function buildBeats(view: UiView): Beat[] {
  const {people,events,initial,walks}=journey(view);
  const pos=Object.fromEntries(initial);
  const origin=people.length?pos[people[0].id]:view.scene_id;
  const names: Record<string, string> = {};
  const state: Record<string, CharState> = {};
  for (const c of people) {
    names[c.id] = c.name;
    state[c.id] = { id: c.id, name: c.name, hp: c.max_hp, maxHp: c.max_hp, alive: true };
  }
  const nameOf = (id: string | null): string => (id ? names[id] ?? id : "某人");
  const beats: Beat[] = [];
  let settlementSummary = "";
  let endBeatIndex = -1;

  const snapshot = () => ({
    positions: { ...pos },
    chars: people.map((c) => ({ ...state[c.id] })),
  });

  for (const e of events) {
    const p = e.payload;
    const actor = e.actor_id;
    const walk=walks.get(e.event_id);

    // 先推进本分镜的状态（位置 / 生命 / 存活），再拍快照。
    if (e.event_type === "WorldAdvanced") {
      const to = str(p, "scene_to");
      if(to){
        if(!walk || actor!==walk.actors[walk.actors.length-1])continue;
        for(const id of walk.actors)pos[id]=to;
      }
      if (actor && state[actor] && typeof p.hp_after === "number") state[actor].hp = p.hp_after;
    } else if(actor && state[actor] && (e.event_type==="CharacterRevived" ||
      (e.event_type==="InterventionUsed" && typeof p.hp_after==="number"))){
      state[actor].alive=true;
      state[actor].hp=typeof p.hp_after==="number"?p.hp_after:1;
    } else if (e.event_type === "DamageApplied") {
      if (actor && state[actor] && typeof p.hp_after === "number") state[actor].hp = p.hp_after;
    } else if (e.event_type === "CharacterDied") {
      if (actor && state[actor]) {
        state[actor].alive = false;
        state[actor].hp = 0;
      }
    }

    let kind: BeatKind | null = null;
    let text = "";
    let check: CheckDetail | undefined;
    let amount: number | undefined;

    switch (e.event_type) {
      case "KeeperBeatPlayed": {
        const line=str(p,"narration");
        if(!line)continue;
        kind="narration";
        text=line;
        break;
      }
      case "CommunicationSent": {
        const k = str(p, "kind");
        if (k === "public") {
          kind = "speak";
          text = str(p, "body") ?? "";
        } else if (k === "private") {
          kind = "whisper";
          text = `对 ${nameOf(e.target_id)} 耳语了几句`;
        }
        break;
      }

      case "CheckResolved": {
        kind = "check";
        const rolls = Array.isArray(p.rolls) ? p.rolls.filter((x): x is number => typeof x === "number") : [];
        check = {
          actionId: str(p, "action_id") ?? "",
          rolls,
          modifier: typeof p.modifier === "number" ? p.modifier : 0,
          total: typeof p.total === "number" ? p.total : 0,
          target: typeof p.target === "number" ? p.target : 0,
          success: p.success === true,
        };
        break;
      }
      case "DamageApplied": {
        kind = "damage";
        amount = typeof p.amount === "number" ? p.amount : 0;
        text = `${nameOf(actor)} 受到 ${amount} 点伤害`;
        break;
      }
      case "CharacterDied": {
        kind = "die";
        text = `${nameOf(actor)} 倒下了`;
        break;
      }
      case "WorldFactChanged": {
        kind = "fact";
        if(p.story_clue===true){
          if(!str(p,"field_note"))continue;
          text=str(p,"field_note")!;
        } else if (typeof p.fact_type === "string") {
          text = `场景变化：${p.fact_type} → ${String(p.new ?? "")}`;
        } else if (typeof p.clue_id === "string") {
          text = `发现线索：${p.clue_id}`;
        } else {
          text = "场景事实发生变化";
        }
        break;
      }
      case "ItemGranted": {
        kind = "item";
        text = `${nameOf(actor)} 获得物品 ${str(p, "item_id") ?? ""}`;
        break;
      }
      case "WorldAdvanced": {
        const to = str(p, "scene_to");
        if (to && walk) {
          kind = "move";
          const company=walk.actors.map(nameOf).join("、");
          text=company+" 抵达"+placeName(view,to)+(walk.met.length?"，与"+walk.met.map(nameOf).join("、")+"会合":"");
        } else if(storyAction(e)&&actor&&initial.has(actor)){
          kind="act";
          text=str(p,"action_name")!;
        } else if (typeof p.exit_unlocked === "string") {
          kind = "fact";
          text = "出口已开启";
        } else if (typeof p.heal === "number") {
          kind = "heal";
          amount = p.heal;
          text = `${nameOf(actor)} 恢复 ${p.heal} 点生命`;
        }
        break;
      }
      case "InterventionUsed": {
        kind = "intervene";
        const ik = str(p, "kind");
        const label =
          (ik && INTERVENTION_LABELS[ik]) ?? (typeof p.hp_after === "number" ? "免死生效" : "神力已生效");
        text = `主神干预：${label}`;
        break;
      }
      case "WorldEnded": {
        kind = "end";
        const reason = str(p, "reason") ?? "";
        text =
          reason === "world_cleared"
            ? "世界通关 · 正在结算"
            : reason === "player_aborted"
              ? "主神中止了本世界"
              : `世界结束：${reason}`;
        break;
      }
      case "ProgressCounterUpdated": {
        if (typeof p.summary === "string" && p.settlement !== undefined) settlementSummary = p.summary;
        break;
      }
      case "WorldStarted": {
        kind = "fact";
        text = "世界开始 · 轮回者入场";
        break;
      }
      default:
        break;
    }
    if (!kind) continue;
    const sceneId = walk?.room || str(p,"scene_id") || (actor && pos[actor]) || pos[people[0]?.id] || origin;
    const snap = snapshot();
    if (kind === "end") endBeatIndex = beats.length;
    beats.push({
      key: e.event_id,
      kind,
      round: e.round_id,
      actor,
      target: e.target_id,
      text,
      sceneId,
      positions: snap.positions,
      chars: snap.chars,
      check,
      amount,
    });
  }

  if (endBeatIndex >= 0 && settlementSummary) {
    beats[endBeatIndex] = {
      ...beats[endBeatIndex],
      text: `${beats[endBeatIndex].text} · ${settlementSummary}`,
    };
  }
  return beats;
}

// ---------- 布局 ----------

function slotXs(n: number): number[] {
  if (n <= 0) return [];
  if (n === 1) return [STAGE_W / 2];
  const span = Math.min(196, 54 * (n - 1));
  const start = (STAGE_W - span) / 2;
  return Array.from({ length: n }, (_, i) => start + (span * i) / (n - 1));
}

interface StageChar extends CharState {
  x: number;
}

interface StageLayout {
  sceneId: string;
  sceneName: string;
  chars: StageChar[];
}

function liveChars(view: UiView): CharState[] {
  return view.characters.filter(c=>c.in_lineup!==false).map((c: CharacterView) => ({
    id: c.id,
    name: c.name,
    hp: c.hp,
    maxHp: c.max_hp,
    alive: c.alive,
  }));
}

function livePositions(view: UiView): Record<string, string> {
  const m: Record<string, string> = {};
  for (const c of view.characters) if(c.in_lineup!==false)m[c.id] = c.scene_id || view.scene_id;
  return m;
}

function layoutOf(view: UiView, beat: Beat | null): StageLayout {
  const sceneId = beat ? beat.sceneId : view.scene_id;
  const positions = beat ? beat.positions : livePositions(view);
  const all = beat ? beat.chars : liveChars(view);
  const list = all.filter((c) => positions[c.id] === sceneId);
  list.sort((a, b) => a.id.localeCompare(b.id));
  const xs = slotXs(list.length);
  return {
    sceneId,
    sceneName: sceneId === view.scene_id ? view.scene_name : sceneId,
    chars: list.map((c, i) => ({ ...c, x: xs[i] })),
  };
}

// ---------- 场景背景（程序化像素画，带描边与高光） ----------

function R(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, color: string): void {
  ctx.fillStyle = color;
  ctx.fillRect(x, y, w, h);
}

// 像素方块：可选 1px 外轮廓与顶部 1px 高光
function box(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number,
  fill: string,
  outline?: string,
  hi?: string,
): void {
  if (outline) {
    R(ctx, x, y, w, h, outline);
    R(ctx, x + 1, y + 1, w - 2, h - 2, fill);
    if (hi && h > 2) R(ctx, x + 1, y + 1, w - 2, 1, hi);
  } else {
    R(ctx, x, y, w, h, fill);
    if (hi && h > 1) R(ctx, x, y, w, 1, hi);
  }
}

function drawHall(ctx: CanvasRenderingContext2D, t: number): void {
  // 墙面
  R(ctx, 0, 0, STAGE_W, GROUND_Y, "#243646");
  R(ctx, 0, 0, STAGE_W, 16, "#1c2c3a");
  R(ctx, 0, 16, STAGE_W, 2, "#31485c");
  for (let x = 0; x < STAGE_W; x += 32) {
    R(ctx, x, 18, 1, GROUND_Y - 18, "#1f2f3e");
    R(ctx, x + 1, 18, 1, GROUND_Y - 18, "#2b3f51");
  }
  R(ctx, 0, GROUND_Y - 4, STAGE_W, 4, "#182632");
  // 顶部管道
  R(ctx, 0, 8, STAGE_W, 5, "#0f181f");
  R(ctx, 0, 9, STAGE_W, 3, "#22323f");
  R(ctx, 0, 9, STAGE_W, 1, "#32485b");
  for (let x = 24; x < STAGE_W; x += 64) R(ctx, x, 7, 4, 7, "#3a4f62");
  // 顶灯
  const off = Math.floor(t / 150) % 11 === 0;
  R(ctx, 146, 3, 28, 3, "#0e161d");
  R(ctx, 150, 4, 20, 2, off ? "#6b5a36" : "#ffe2a0");
  if (!off) {
    R(ctx, 152, 6, 16, 3, "rgba(255,214,132,0.26)");
    R(ctx, 146, 9, 28, 4, "rgba(255,214,132,0.14)");
    R(ctx, 140, 13, 40, 5, "rgba(255,214,132,0.07)");
  }
  // 售票窗口
  box(ctx, 18, 30, 66, 36, "#3d5164", "#0c141b", "#5a7389");
  R(ctx, 22, 35, 58, 22, "#0c151d");
  R(ctx, 24, 37, 24, 2, "#1d2f3e");
  R(ctx, 24, 41, 40, 2, "#152533");
  R(ctx, 36, 51, 30, 2, "#223644");
  R(ctx, 26, 35, 2, 22, "#16242f");
  R(ctx, 72, 35, 2, 22, "#16242f");
  box(ctx, 16, 64, 70, 6, "#4f6578", "#0f181f", "#7089a0");
  // 站点平面图
  box(ctx, 104, 22, 54, 34, "#d9d2b6", "#4c4a3c", "#ebe4c8");
  R(ctx, 108, 28, 24, 2, "#6c6a58");
  R(ctx, 108, 33, 40, 2, "#9a9480");
  R(ctx, 108, 38, 18, 2, "#9a9480");
  R(ctx, 108, 43, 30, 2, "#9a9480");
  R(ctx, 136, 30, 12, 10, "#b65a4a");
  R(ctx, 137, 31, 10, 8, "#c97463");
  R(ctx, 108, 26, 2, 2, "#a54a3f");
  // 半掩铁门
  box(ctx, 238, 24, 54, 64, "#3a4d5d", "#0b1118", "#536c83");
  R(ctx, 242, 28, 18, 62, "#0b1117");
  R(ctx, 260, 28, 28, 62, "#2b3c4a");
  R(ctx, 260, 28, 28, 2, "#3f5468");
  R(ctx, 264, 42, 20, 2, "#33475a");
  R(ctx, 264, 56, 20, 2, "#33475a");
  R(ctx, 264, 70, 20, 2, "#33475a");
  R(ctx, 258, 34, 3, 12, "#8aa2b6");
  R(ctx, 258, 34, 1, 12, "#b8cbd9");
  // 地面
  R(ctx, 0, GROUND_Y, STAGE_W, STAGE_H - GROUND_Y, "#1a2935");
  R(ctx, 0, GROUND_Y, STAGE_W, 2, "#30475b");
  for (let y = GROUND_Y + 10; y < STAGE_H; y += 10) R(ctx, 0, y, STAGE_W, 1, "#14212b");
  for (let x = 8; x < STAGE_W; x += 40) R(ctx, x, GROUND_Y + 2, 1, STAGE_H - GROUND_Y - 2, "#14212b");
  for (let x = 28; x < STAGE_W; x += 40) R(ctx, x, GROUND_Y + 2, 1, STAGE_H - GROUND_Y - 2, "#223543");
}

function drawCorridor(ctx: CanvasRenderingContext2D, t: number): void {
  R(ctx, 0, 0, STAGE_W, GROUND_Y, "#16222d");
  // 两侧透视墙
  R(ctx, 0, 0, 118, GROUND_Y, "#2a3c4d");
  for (let y = 14; y < GROUND_Y; y += 18) R(ctx, 0, y, 118, 2, "#223342");
  for (let y = 12; y < GROUND_Y; y += 18) R(ctx, 0, y + 2, 118, 1, "#33495d");
  box(ctx, 30, 30, 12, 16, "#3c5164", "#0f181f", "#59738a");
  R(ctx, 34, 36, 4, 4, "#c25246");
  R(ctx, 202, 0, 118, GROUND_Y, "#2a3c4d");
  for (let y = 14; y < GROUND_Y; y += 18) R(ctx, 202, y, 118, 2, "#223342");
  for (let y = 12; y < GROUND_Y; y += 18) R(ctx, 202, y + 2, 118, 1, "#33495d");
  box(ctx, 276, 32, 14, 18, "#3c5164", "#0f181f", "#59738a");
  R(ctx, 280, 38, 6, 2, "#e8d9a8");
  R(ctx, 280, 42, 6, 2, "#8f8462");
  // 尽头墙
  R(ctx, 118, 0, 84, GROUND_Y, "#17242f");
  R(ctx, 118, 0, 84, 20, "#111b24");
  R(ctx, 118, 20, 84, 2, "#273a4b");
  // 尽头铁门
  box(ctx, 134, 32, 52, 56, "#3b4f60", "#0a1017", "#5a748c");
  R(ctx, 138, 36, 44, 48, "#26384a");
  // 禁止入内标牌
  box(ctx, 141, 40, 38, 9, "#b5453a", "#3a1412");
  for (let i = 0; i < 5; i++) R(ctx, 144 + i * 7, 43, 4, 3, "#f3e7d0");
  R(ctx, 146, 56, 28, 2, "#3a5064");
  R(ctx, 146, 64, 28, 2, "#3a5064");
  R(ctx, 146, 72, 28, 2, "#3a5064");
  R(ctx, 186, 60, 4, 10, "#8aa2b6");
  R(ctx, 186, 60, 1, 10, "#c2d4e0");
  // 顶灯
  const off = Math.floor(t / 200) % 9 === 0;
  R(ctx, 150, 7, 20, 3, "#0c141b");
  R(ctx, 152, 8, 16, 2, off ? "#6b5a36" : "#ffe8b0");
  if (!off) {
    R(ctx, 153, 10, 14, 3, "rgba(255,224,152,0.26)");
    R(ctx, 147, 13, 26, 4, "rgba(255,224,152,0.14)");
    R(ctx, 141, 17, 38, 5, "rgba(255,224,152,0.07)");
  }
  // 透视地面
  R(ctx, 0, GROUND_Y, STAGE_W, STAGE_H - GROUND_Y, "#1a2833");
  R(ctx, 0, GROUND_Y, STAGE_W, 2, "#33495c");
  ctx.strokeStyle = "#2c4153";
  ctx.lineWidth = 1;
  for (let i = 0; i <= 6; i++) {
    ctx.beginPath();
    ctx.moveTo((i * STAGE_W) / 6, STAGE_H - 1);
    ctx.lineTo(118 + (i * 84) / 6, GROUND_Y + 2);
    ctx.stroke();
  }
  for (let k = 1; k <= 3; k++) {
    const y = GROUND_Y + 2 + k * k * 3;
    if (y < STAGE_H) R(ctx, 118 - k * 12, y, 84 + k * 24, 1, "#2c4153");
  }
}

function drawStorage(ctx: CanvasRenderingContext2D, t: number): void {
  R(ctx, 0, 0, STAGE_W, GROUND_Y, "#28394a");
  R(ctx, 0, 0, STAGE_W, 16, "#1d2b39");
  R(ctx, 0, 16, STAGE_W, 2, "#3b5268");
  for (let x = 0; x < STAGE_W; x += 40) {
    R(ctx, x, 18, 1, GROUND_Y - 18, "#223243");
    R(ctx, x + 1, 18, 1, GROUND_Y - 18, "#314658");
  }
  R(ctx, 0, GROUND_Y - 4, STAGE_W, 4, "#192733");
  const shelf = (x0: number) => {
    box(ctx, x0, 22, 100, 64, "#2f4355", "#0d151c", "#4a647b");
    for (let row = 0; row < 3; row++) {
      const y = 26 + row * 20;
      R(ctx, x0 + 3, y + 15, 94, 3, "#1a2733");
      R(ctx, x0 + 3, y + 15, 94, 1, "#4b647b");
      for (let c = 0; c < 4; c++) {
        const bx = x0 + 6 + c * 23;
        const body = ["#7c6747", "#6c7b5b", "#855e55", "#606c7c"][(row * 4 + c) % 4];
        const line = ["#4f4029", "#46523a", "#573a34", "#3e4854"][(row * 4 + c) % 4];
        box(ctx, bx, y + 2, 19, 13, body, line, "#a5977a");
        R(ctx, bx + 3, y + 6, 13, 1, "#2b2a26");
        R(ctx, bx + 3, y + 9, 9, 1, "#2b2a26");
        R(ctx, bx + 12, y + 3, 3, 2, "#d9c9a0");
      }
    }
  };
  shelf(12);
  shelf(208);
  // 墙上告示
  box(ctx, 126, 20, 68, 28, "#3a4f42", "#0c141a", "#57705f");
  R(ctx, 130, 24, 60, 20, "#c9c2a6");
  R(ctx, 134, 28, 30, 2, "#6c6a58");
  R(ctx, 134, 33, 46, 2, "#8f8a74");
  R(ctx, 134, 38, 22, 2, "#8f8a74");
  R(ctx, 150, 26, 6, 6, "#a54a3f");
  // 木箱 + 对讲机
  box(ctx, 138, 64, 44, 24, "#5c4835", "#1a130d", "#866647");
  R(ctx, 150, 64, 2, 24, "#3e3021");
  R(ctx, 170, 64, 2, 24, "#3e3021");
  box(ctx, 150, 46, 18, 18, "#2c3a46", "#0a1014", "#4a6072");
  R(ctx, 156, 40, 2, 7, "#748c9e");
  const blink = Math.floor(t / 400) % 2 === 0;
  R(ctx, 153, 50, 12, 5, blink ? "#7ab08a" : "#2c4a3a");
  R(ctx, 153, 52, 8, 1, blink ? "#b8e0c4" : "#3e6450");
  R(ctx, 153, 58, 4, 1, "#8aa0b0");
  R(ctx, 162, 57, 3, 3, "#c25246");
  // 地面
  R(ctx, 0, GROUND_Y, STAGE_W, STAGE_H - GROUND_Y, "#1d2c38");
  R(ctx, 0, GROUND_Y, STAGE_W, 2, "#344c60");
  for (let y = GROUND_Y + 10; y < STAGE_H; y += 10) R(ctx, 0, y, STAGE_W, 1, "#17242e");
  for (let x = 16; x < STAGE_W; x += 40) R(ctx, x, GROUND_Y + 2, 1, STAGE_H - GROUND_Y - 2, "#17242e");
  for (let x = 36; x < STAGE_W; x += 40) R(ctx, x, GROUND_Y + 2, 1, STAGE_H - GROUND_Y - 2, "#273b4a");
}

function drawLobby(ctx: CanvasRenderingContext2D, t: number): void {
  R(ctx, 0, 0, STAGE_W, GROUND_Y, "#6f8a84");
  R(ctx, 0, 0, STAGE_W, 16, "#3d4c49");
  R(ctx, 0, 16, STAGE_W, 2, "#8aa59e");
  for (let x = 0; x < STAGE_W; x += 40) {
    R(ctx, x, 18, 1, GROUND_Y - 18, "#5b736e");
    R(ctx, x + 1, 18, 1, GROUND_Y - 18, "#7d9992");
  }
  R(ctx, 0, GROUND_Y - 4, STAGE_W, 4, "#3e514c");
  // 墙面植物
  const plant = (x: number, y: number) => {
    box(ctx, x, y, 26, 16, "#6f8062", "#35422e", "#91a67c");
    box(ctx, x + 26, y + 6, 14, 10, "#69795d", "#35422e", "#8a9c73");
  };
  plant(52, 18);
  plant(248, 14);
  // 门禁读数屏
  box(ctx, 124, 26, 72, 32, "#26363f", "#0c141a", "#4a616c");
  R(ctx, 128, 30, 64, 24, "#0b171c");
  const on = Math.floor(t / 500) % 2 === 0;
  R(ctx, 132, 34, 22, 3, on ? "#5fd3c2" : "#2f5f58");
  R(ctx, 132, 40, 38, 2, "#3f8f85");
  R(ctx, 132, 46, 16, 2, "#3f8f85");
  R(ctx, 178, 34, 10, 6, "#c25246");
  R(ctx, 179, 35, 8, 2, "#e0786c");
  // 接待台
  box(ctx, 14, 62, 72, 26, "#4e625d", "#1d2b28", "#78938c");
  box(ctx, 26, 54, 22, 8, "#2a3532", "#0d1513", "#4a5955");
  R(ctx, 30, 56, 8, 2, "#7fbfb2");
  // 内侧通道
  box(ctx, 244, 24, 50, 64, "#465a55", "#17221f", "#6a837c");
  R(ctx, 248, 28, 42, 60, "#141f1d");
  R(ctx, 248, 28, 42, 2, "#2c3f3b");
  R(ctx, 252, 32, 5, 4, "#e2bd58");
  R(ctx, 262, 58, 26, 2, "#30433f");
  R(ctx, 262, 46, 26, 2, "#30433f");
  // 地面
  R(ctx, 0, GROUND_Y, STAGE_W, STAGE_H - GROUND_Y, "#465a56");
  R(ctx, 0, GROUND_Y, STAGE_W, 2, "#6c857f");
  for (let y = GROUND_Y + 10; y < STAGE_H; y += 10) R(ctx, 0, y, STAGE_W, 1, "#3a4d49");
  for (let x = 12; x < STAGE_W; x += 44) R(ctx, x, GROUND_Y + 2, 1, STAGE_H - GROUND_Y - 2, "#3a4d49");
  for (let x = 34; x < STAGE_W; x += 44) R(ctx, x, GROUND_Y + 2, 1, STAGE_H - GROUND_Y - 2, "#576d68");
}

function drawWard(ctx: CanvasRenderingContext2D, t: number): void {
  R(ctx, 0, 0, STAGE_W, GROUND_Y, "#5c7873");
  R(ctx, 0, 0, STAGE_W, 16, "#33443f");
  R(ctx, 0, 16, STAGE_W, 2, "#7f9c95");
  R(ctx, 0, GROUND_Y - 4, STAGE_W, 4, "#334541");
  // 隔帘
  R(ctx, 0, 20, STAGE_W, 2, "#b3c8c1");
  for (let i = 0; i < 6; i++) {
    const x = 8 + i * 52;
    box(ctx, x, 22, 42, 32, i % 2 ? "#6f8f88" : "#62837c", "#3a524d", i % 2 ? "#8aa9a2" : "#7b9a93");
    for (let k = 1; k < 4; k++) R(ctx, x + 3 + k * 9, 24, 1, 28, i % 2 ? "#587771" : "#4f6c66");
    R(ctx, x + 1, 52, 40, 2, "#4a6560");
  }
  // 病床
  const bed = (x: number) => {
    box(ctx, x, 66, 78, 20, "#7f9891", "#1c2a27", "#aec3bc");
    box(ctx, x + 4, 60, 20, 8, "#e2ebe6", "#2a3a36", "#f5faf6");
    box(ctx, x + 26, 62, 48, 8, "#89b6ac", "#2a3a36", "#a7cdc4");
    R(ctx, x + 8, 86, 4, 10, "#3d4c49");
    R(ctx, x + 66, 86, 4, 10, "#3d4c49");
    R(ctx, x + 12, 86, 52, 3, "rgba(0,0,0,0.18)");
  };
  bed(12);
  bed(230);
  // 护理记录
  box(ctx, 152, 38, 24, 18, "#e2e6d8", "#2c3a36", "#f2f5ea");
  R(ctx, 155, 42, 16, 2, "#6c7468");
  R(ctx, 155, 47, 10, 2, "#6c7468");
  // 顶灯
  const off = Math.floor(t / 160) % 9 === 0;
  R(ctx, 146, 4, 26, 3, "#22302d");
  R(ctx, 149, 5, 20, 2, off ? "#5a6a64" : "#d9ece4");
  if (!off) {
    R(ctx, 151, 7, 16, 3, "rgba(214,240,230,0.26)");
    R(ctx, 145, 10, 28, 4, "rgba(214,240,230,0.14)");
    R(ctx, 139, 14, 40, 5, "rgba(214,240,230,0.07)");
  }
  // 地面
  R(ctx, 0, GROUND_Y, STAGE_W, STAGE_H - GROUND_Y, "#3c504c");
  R(ctx, 0, GROUND_Y, STAGE_W, 2, "#5d7873");
  for (let y = GROUND_Y + 10; y < STAGE_H; y += 10) R(ctx, 0, y, STAGE_W, 1, "#314440");
  for (let x = 18; x < STAGE_W; x += 48) R(ctx, x, GROUND_Y + 2, 1, STAGE_H - GROUND_Y - 2, "#314440");
  for (let x = 42; x < STAGE_W; x += 48) R(ctx, x, GROUND_Y + 2, 1, STAGE_H - GROUND_Y - 2, "#4c635e");
}

function drawPharmacy(ctx: CanvasRenderingContext2D, t: number): void {
  R(ctx, 0, 0, STAGE_W, GROUND_Y, "#557072");
  R(ctx, 0, 0, STAGE_W, 16, "#27363b");
  R(ctx, 0, 16, STAGE_W, 2, "#789597");
  for (let x = 0; x < STAGE_W; x += 40) {
    R(ctx, x, 18, 1, GROUND_Y - 18, "#445c60");
    R(ctx, x + 1, 18, 1, GROUND_Y - 18, "#647f82");
  }
  R(ctx, 0, GROUND_Y - 4, STAGE_W, 4, "#344b4f");
  const cabinet = (x: number) => {
    box(ctx, x, 22, 92, 64, "#31464f", "#0f191d", "#54737c");
    R(ctx, x + 4, 22, 84, 3, "#c25246");
    R(ctx, x + 4, 22, 84, 1, "#e0786c");
    box(ctx, x + 4, 27, 40, 54, "#1d3138", "#0b1317", "#2d4a52");
    box(ctx, x + 48, 27, 40, 54, "#1d3138", "#0b1317", "#2d4a52");
    for (let r = 0; r < 3; r++) {
      const y = 32 + r * 17;
      R(ctx, x + 6, y + 11, 36, 1, "#3d5c65");
      R(ctx, x + 50, y + 11, 36, 1, "#3d5c65");
      box(ctx, x + 8, y + 2, 12, 9, "#5c848d", "#152428", "#8fb5bd");
      R(ctx, x + 11, y, 6, 2, "#c25246");
      box(ctx, x + 25, y + 3, 10, 8, "#7ba8b1", "#152428", "#a8cdd4");
      R(ctx, x + 28, y + 1, 4, 2, "#8fa9ae");
      box(ctx, x + 53, y + 2, 12, 9, "#5c848d", "#152428", "#8fb5bd");
      R(ctx, x + 56, y, 6, 2, "#c25246");
      box(ctx, x + 70, y + 3, 10, 8, "#7ba8b1", "#152428", "#a8cdd4");
      R(ctx, x + 73, y + 1, 4, 2, "#8fa9ae");
    }
  };
  cabinet(14);
  cabinet(214);
  // 中央封存箱
  box(ctx, 146, 66, 30, 24, "#6a5a44", "#1c140c", "#8f7450");
  R(ctx, 154, 66, 4, 24, "#c25246");
  R(ctx, 160, 60, 2, 6, "#a58a5e");
  R(ctx, 148, 76, 26, 1, "#4a3d2c");
  // 日志芯片面板
  box(ctx, 138, 24, 44, 28, "#2a3a42", "#0c1418", "#4c6470");
  R(ctx, 142, 28, 36, 20, "#0c1a1f");
  const on = Math.floor(t / 520) % 2 === 0;
  R(ctx, 146, 32, 20, 2, on ? "#5fd3c2" : "#2f5f58");
  R(ctx, 146, 37, 26, 2, "#2f8a80");
  R(ctx, 146, 42, 12, 2, "#2f8a80");
  R(ctx, 170, 32, 4, 4, on ? "#e3b34c" : "#6a5a2c");
  // 地面
  R(ctx, 0, GROUND_Y, STAGE_W, STAGE_H - GROUND_Y, "#32464b");
  R(ctx, 0, GROUND_Y, STAGE_W, 2, "#506c70");
  for (let y = GROUND_Y + 10; y < STAGE_H; y += 10) R(ctx, 0, y, STAGE_W, 1, "#293b3f");
  for (let x = 14; x < STAGE_W; x += 42) R(ctx, x, GROUND_Y + 2, 1, STAGE_H - GROUND_Y - 2, "#293b3f");
  for (let x = 36; x < STAGE_W; x += 42) R(ctx, x, GROUND_Y + 2, 1, STAGE_H - GROUND_Y - 2, "#405a5e");
}

function drawBackdrop(ctx: CanvasRenderingContext2D, kind: SceneKind, t: number): void {
  if (kind === "hall") drawHall(ctx, t);
  else if (kind === "corridor") drawCorridor(ctx, t);
  else if (kind === "storage") drawStorage(ctx, t);
  else if (kind === "lobby") drawLobby(ctx, t);
  else if (kind === "ward") drawWard(ctx, t);
  else drawPharmacy(ctx, t);
}

// ---------- 像素小人绘制 ----------

function drawSkull(ctx: CanvasRenderingContext2D, x: number, y: number): void {
  const rows = [".www.", "wewew", "wwwww", ".www.", ".w.w."];
  for (let r = 0; r < rows.length; r++) {
    for (let c = 0; c < rows[r].length; c++) {
      const ch = rows[r][c];
      if (ch === "w") {
        ctx.fillStyle = "#d5dde4";
        ctx.fillRect(x + c, y + r, 1, 1);
      } else if (ch === "e") {
        ctx.fillStyle = "#1a2026";
        ctx.fillRect(x + c, y + r, 1, 1);
      }
    }
  }
}

function drawBurst(ctx: CanvasRenderingContext2D, cx: number, cy: number, p: number, color: string): void {
  const r = 2 + p * 10;
  ctx.globalAlpha = 1 - p * 0.6;
  ctx.fillStyle = color;
  for (let i = 0; i < 8; i++) {
    const a = (Math.PI * 2 * i) / 8;
    const x = Math.round(cx + Math.cos(a) * r);
    const y = Math.round(cy + Math.sin(a) * r * 0.8);
    const s = p < 0.6 ? 2 : 1;
    ctx.fillRect(x - (s >> 1), y - (s >> 1), s, s);
  }
  if (p < 0.5) ctx.fillRect(Math.round(cx) - 2, Math.round(cy) - 2, 4, 4);
  ctx.globalAlpha = 1;
}

function renderStage(
  ctx: CanvasRenderingContext2D,
  view: UiView,
  beat: Beat | null,
  elapsed: number,
  now: number,
): void {
  ctx.imageSmoothingEnabled = false;
  ctx.clearRect(0,0,STAGE_W,STAGE_H);

  const lay = layoutOf(view, beat);
  const kind = sceneKind(lay.sceneId);
  const order = view.characters.map((c) => c.id);

  let shake = 0;
  if (beat && elapsed < 320) {
    if (beat.kind === "damage" || beat.kind === "die") shake = Math.floor(elapsed / 45) % 2 === 0 ? 1 : -1;
    else if (beat.kind === "check" && elapsed > 250) shake = Math.floor(elapsed / 45) % 2 === 0 ? 1 : -1;
  }

  ctx.save();
  if (shake) ctx.translate(shake, 0);
  if(view.world_id==="W01"||view.world_id==="W02")drawBackdrop(ctx, kind, now);
  ctx.restore();

  for (const c of lay.chars) {
    const idx = order.indexOf(c.id);
    const alive = c.alive;
    const palette = alive ? paletteFor(c.id, idx) : DEAD_PALETTE;
    const spr = getSprite(palette);
    const isActor = beat !== null && beat.actor === c.id;
    const dir = c.x < STAGE_W / 2 ? 1 : -1;
    let lunge = 0;
    let bob = 0;
    let flash = false;

    if (isActor && beat) {
      if (beat.kind === "speak" || beat.kind === "whisper") {
        bob = Math.round(Math.sin(elapsed * 0.012));
      } else if (beat.kind === "act") {
        lunge = Math.round(Math.min(1, elapsed / 150) * 8) * dir;
        bob = Math.round(Math.sin(elapsed * 0.01));
      } else if (beat.kind === "check") {
        lunge = Math.round(Math.min(1, elapsed / 180) * 10) * dir;
        flash = elapsed > 250 && elapsed < 430;
      } else if (beat.kind === "damage" || beat.kind === "die") {
        flash = elapsed < 230;
      } else if (beat.kind === "heal") {
        bob = -Math.round(Math.abs(Math.sin(elapsed * 0.008)) * 2);
      } else if (beat.kind === "move") {
        const p = Math.min(1, elapsed / 480);
        lunge = Math.round((1 - p) * 36 * dir);
        bob = Math.round(Math.abs(Math.sin(elapsed * 0.02)) * (1 - p));
      }
    } else {
      bob = Math.round(Math.sin(now * 0.003 + idx * 1.7));
    }

    const cx = Math.round(c.x);
    const px = Math.round(c.x - SPRITE_W / 2) + lunge;
    const py = FEET_Y - SPRITE_H + bob;

    // 像素椭圆阴影（两层）
    ctx.fillStyle = "rgba(0,0,0,0.38)";
    ctx.fillRect(cx - 8, FEET_Y - 1, 16, 2);
    ctx.fillRect(cx - 6, FEET_Y + 1, 12, 1);

    if (alive) {
      ctx.drawImage(spr, px, py);
    } else {
      ctx.globalAlpha = 0.8;
      ctx.drawImage(spr, px, py);
      ctx.globalAlpha = 1;
      drawSkull(ctx, px + 9, py + 2);
    }
    if (flash) {
      ctx.globalAlpha = Math.max(0, 0.85 * (1 - elapsed / 430));
      ctx.drawImage(getSprite(palette, true), px, py);
      ctx.globalAlpha = 1;
    }

    // 血量只在左栏名册展示；舞台保留小人、名牌与战斗动效，不再重复血条。
  }

  if (beat && (beat.kind === "check" || beat.kind === "damage" || beat.kind === "die") && elapsed < 560) {
    const actorChar = lay.chars.find((c) => c.id === beat.actor);
    if (actorChar) {
      const dir = actorChar.x < STAGE_W / 2 ? 1 : -1;
      const bx = actorChar.x + dir * 18;
      const by = FEET_Y - 16;
      const ok = beat.kind === "check" ? Boolean(beat.check?.success) : beat.kind !== "damage" && beat.kind !== "die";
      const color =
        beat.kind === "damage" || beat.kind === "die" ? "#ff7a5c" : ok ? "#ffe08a" : "#9fb4c8";
      drawBurst(ctx, bx, by, Math.min(1, elapsed / 520), color);
    }
  }
}

// ---------- 组件 ----------

const TAG_BOTTOM = `${((STAGE_H - (FEET_Y + 2)) / STAGE_H) * 100}%`;
const BUBBLE_BOTTOM = `${((STAGE_H - (FEET_Y - SPRITE_H - 2)) / STAGE_H) * 100}%`;

function fmtModifier(m: number): string {
  if (m === 0) return "";
  return m > 0 ? ` +${m}` : ` ${m}`;
}

export function PixelStage({ view }: { view: UiView | null }) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const beats = useMemo(() => (view ? buildBeats(view) : []), [view]);
  const [idx, setIdx] = useState(0);
  const [held,hold]=useState(false);
  const idxRef = useRef(0);
  const beatsRef = useRef<Beat[]>([]);
  const viewRef = useRef<UiView | null>(null);
  const beatStartRef = useRef(0);
  const prevRunRef = useRef({ runKey: "", init: false });

  idxRef.current = idx;
  beatsRef.current = beats;
  viewRef.current = view;

  const hasView = view !== null;
  const len = beats.length;
  const current = idx < len ? beats[idx] : null;
  const currentKey = current ? current.key : "";

  useEffect(() => {
    beatStartRef.current = performance.now();
  }, [currentKey, idx]);

  // 首次载入已有存档时停在最新分镜；换局则从第一幕自动开演。
  useEffect(() => {
    if (!view) return;
    const runKey = view.world_id+"-"+(beats[0]?.key??"");
    const prev = prevRunRef.current;
    if (!prev.init) {
      prevRunRef.current = { runKey, init: true };
      setIdx(beats.length);
      return;
    }
    if (runKey !== prev.runKey) {
      hold(false);
      prevRunRef.current = { runKey, init: true };
      setIdx(0);
      return;
    }
    setIdx((i) => (i > beats.length ? beats.length : i));
  }, [view, beats]);

  useEffect(() => {
    if (held || idx >= len) return;
    const b = beatsRef.current[idx];
    if (!b) return;
    const delay = beatDuration(b);
    const timer = window.setTimeout(() => {
      setIdx((i) => (i === idx ? i + 1 : i));
    }, delay);
    return () => window.clearTimeout(timer);
  }, [idx, currentKey, held]);

  useEffect(() => {
    if (!hasView) return;
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    let raf = 0;
    const draw = () => {
      const v = viewRef.current;
      const bs = beatsRef.current;
      const i = idxRef.current;
      if (v) {
        const beat = i < bs.length ? bs[i] : null;
        const now = performance.now();
        renderStage(ctx, v, beat, now - beatStartRef.current, now);
      }
      raf = requestAnimationFrame(draw);
    };
    raf = requestAnimationFrame(draw);
    return () => cancelAnimationFrame(raf);
  }, [hasView]);

  if (!view) return null;

  const lay = layoutOf(view, current);
  const [art,row]=backdrop(view.world_id,lay.sceneId);
  const locations=current?.positions??livePositions(view);
  const elsewhere=(current?.chars??liveChars(view)).filter(c=>c.alive&&locations[c.id]!==lay.sceneId);

  // Never carry an earlier line across a doorway or replay it at the end of a run.
  const bubbleBeat=current && ["speak","whisper","act"].includes(current.kind)?current:null;
  const bubbleChar = bubbleBeat ? lay.chars.find((c) => c.id === bubbleBeat.actor) : undefined;

  const ticker =
    current && (current.kind === "fact" || current.kind === "item" || current.kind === "move" || current.kind === "heal")
      ? current
      : null;

  let float: { left: number; text: string; tone: string } | null = null;
  if (current && (current.kind === "damage" || current.kind === "heal")) {
    const c = lay.chars.find((x) => x.id === current.actor);
    const amt = current.amount ?? 0;
    if (c) {
      float = {
        left: (c.x / STAGE_W) * 100,
        text: current.kind === "damage" ? `-${amt}` : `+${amt}`,
        tone: current.kind,
      };
    }
  }

  const playing = idx < len;
  const round = current ? current.round : view.round;

  return (
    <section className="pixel-stage">
      <div className="pixel-wrap">
        {view.world_id!=="W01"&&view.world_id!=="W02"&&<div aria-hidden="true" className={"pl-scenery pl-"+art}
          style={{backgroundPositionY:(row*100+1)/3.07+"%"}}/>}
        <canvas ref={canvasRef} width={STAGE_W} height={STAGE_H} className="pixel-canvas" />
        <div className="px-hud">
          第 {round} 回合 · {lay.sceneName}
        </div>
        <div className={`px-live ${playing ? "on" : ""}`}>
          <i className="px-dot" />
          {playing ? held?"回放暂停":"回放中" : "已同步"}
        </div>

        {lay.chars.map((c) => (
          <span
            key={c.id}
            className={`px-tag ${c.alive ? "" : "dead"}`}
            style={{ left: `${(c.x / STAGE_W) * 100}%`, bottom: TAG_BOTTOM }}
          >
            {c.name}
            {c.alive ? "" : "（阵亡）"}
          </span>
        ))}

        {bubbleBeat && bubbleChar && (
          <div
            key={bubbleBeat.key}
            className={`px-bubble ${bubbleBeat.kind}`}
            style={{
              left: `${Math.min(78, Math.max(22, (bubbleChar.x / STAGE_W) * 100))}%`,
              bottom: BUBBLE_BOTTOM,
            }}
            title={bubbleBeat.text}
          >
            <span className="px-bubble-name">
              {bubbleChar.name}
              {bubbleBeat.kind === "act" && " · 行动"}
              {bubbleBeat.kind === "whisper" && " · 私聊"}
            </span>
            <span className="px-bubble-text">{bubbleBeat.text}</span>
          </div>
        )}

        {current && current.check && (
          <div key={current.key} className={`px-dice ${current.check.success ? "ok" : "fail"}`}>
            <span className="px-dice-label">{current.check.actionId || "检定"}</span>
            {current.check.rolls.map((r, i) => (
              <span key={i} className="px-die">
                {r}
              </span>
            ))}
            <span className="px-dice-math">
              {fmtModifier(current.check.modifier)} → {current.check.total} / 目标 {current.check.target}
            </span>
            <b>{current.check.success ? "成功" : "失败"}</b>
          </div>
        )}

        {float && (
          <span
            key={`${current?.key ?? ""}-float`}
            className={`px-float ${float.tone}`}
            style={{ left: `${float.left}%` }}
          >
            {float.text}
          </span>
        )}

        {current && (current.kind === "end" || current.kind === "intervene") && (
          <div key={current.key} className={`px-banner ${current.kind}`}>
            {current.text}
          </div>
        )}

        {ticker && (
          <div key={ticker.key} className="px-ticker">
            {ticker.text}
          </div>
        )}
      </div>

      {current?.text&&<p className="replay-line">{current.kind==="narration"?"旁白　":bubbleChar?bubbleChar.name+"　":""}{current.text}</p>}
      {!!elsewhere.length&&<div className="replay-elsewhere">
        {elsewhere.map(c=><span key={c.id}>{c.name} · {placeName(view,locations[c.id])}</span>)}
      </div>}
      <div className="px-bar">
        <span className="muted">
          {playing ? `像素直播回放 ${idx + 1} / ${len}` : len > 0 ? `共 ${len} 幕 · 已同步最新` : "等待事件"}
        </span>
        <span className="px-grow" />
        <button className="px-btn" onClick={()=>{hold(true);setIdx(i=>Math.max(0,i-1))}} disabled={!idx}>上一幕</button>
        {playing&&<button className="px-btn" onClick={()=>hold(!held)}>{held?"继续回放":"暂停回放"}</button>}
        <button className="px-btn" onClick={()=>{hold(idx+1<len);setIdx(idx+1)}} disabled={!playing}>下一幕</button>
        <button className="px-btn" onClick={() => {hold(false);setIdx(0)}} disabled={len === 0}>
          重播本局
        </button>
        <button className="px-btn" onClick={() => {hold(false);setIdx(len)}} disabled={!playing}>
          跳到最新
        </button>
      </div>
    </section>
  );
}
