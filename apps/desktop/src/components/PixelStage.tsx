import { useEffect, useMemo, useRef, useState } from "react";
import type { CharacterView, UiView } from "../types";

// 像素直播舞台：纯前端投影，只读取 UiView 中已有的事件与角色快照，不修改任何规则与数据。
const STAGE_W = 320;
const STAGE_H = 112;
const GROUND_Y = 84; // 墙面与地面分界
const FEET_Y = 100; // 像素小人脚底基线
const SPRITE_H = 21;

type SceneKind = "hall" | "corridor" | "storage" | "lobby" | "ward" | "pharmacy";

const SCENE_KINDS: Record<string, SceneKind> = {
  S01: "hall",
  S02: "corridor",
  S03: "storage",
  S11: "lobby",
  S12: "ward",
  S13: "pharmacy",
};

function sceneKind(sceneId: string): SceneKind {
  const known = SCENE_KINDS[sceneId];
  if (known) return known;
  const last = sceneId.slice(-1);
  if (last === "1") return "hall";
  if (last === "2") return "corridor";
  return "storage";
}

// 16x21 像素小人：h 头发 / s 肤色 / e 眼睛 / c 外衣 / d 外衣暗部 / p 下装 / b 鞋
const SPRITE_ROWS = [
  ".....hhhhhh.....",
  "....hhhhhhhh....",
  "...hhhhhhhhhh...",
  "...hhsssssshh...",
  "...hssssssssh...",
  "...hseesseesh...",
  "...hssssssssh...",
  "....ssssssss....",
  ".....ssssss.....",
  "...cccccccccc...",
  "..cccccccccccc..",
  "..ccdccccccdcc..",
  "..sccccccccccs..",
  "..sccccccccccs..",
  "...cccccccccc...",
  "...dddddddddd...",
  "...pppppppppp...",
  "...pppppppppp...",
  "...ppp....ppp...",
  "...ppp....ppp...",
  "...bbbb...bbbb..",
];

interface Palette {
  h: string;
  s: string;
  e: string;
  c: string;
  d: string;
  p: string;
  b: string;
}

const PALETTES: Palette[] = [
  { h: "#3a2a1e", s: "#f0c49a", e: "#1b1410", c: "#c9723c", d: "#8f4f27", p: "#353b47", b: "#201812" }, // 沈九
  { h: "#1e1a16", s: "#e8b98c", e: "#14100c", c: "#3f7fbf", d: "#2b5a8c", p: "#2c3340", b: "#161d26" }, // 大孟
  { h: "#4a2b55", s: "#f2c9a6", e: "#1a1220", c: "#3f9c8f", d: "#2a6f66", p: "#3a3247", b: "#1d1726" }, // 阿岚
  { h: "#2e2a4a", s: "#e6c1a1", e: "#14121c", c: "#9a5fb5", d: "#6d3f86", p: "#333044", b: "#191624" },
  { h: "#3a3320", s: "#efc9a4", e: "#1a160e", c: "#b5564f", d: "#843b36", p: "#363a40", b: "#1c1a18" },
];
const CHAR_PALETTE: Record<string, number> = { R01: 0, R02: 1, R03: 2 };
const DEAD_PALETTE: Palette = { h: "#3b3f45", s: "#9aa0a6", e: "#16191d", c: "#565b63", d: "#3f4349", p: "#3a3d42", b: "#22252a" };

function paletteFor(id: string, order: number): Palette {
  const fixed = CHAR_PALETTE[id];
  if (fixed !== undefined) return PALETTES[fixed];
  return PALETTES[3 + (Math.abs(order) % 2)];
}

const spriteCache = new Map<string, HTMLCanvasElement>();

function getSprite(palette: Palette, white = false): HTMLCanvasElement {
  const key = white ? "white" : palette.c;
  const hit = spriteCache.get(key);
  if (hit) return hit;
  const cv = document.createElement("canvas");
  cv.width = 16;
  cv.height = SPRITE_H;
  const g = cv.getContext("2d");
  if (g) {
    for (let r = 0; r < SPRITE_ROWS.length; r++) {
      const row = SPRITE_ROWS[r];
      for (let c = 0; c < 16; c++) {
        const ch = row[c] ?? ".";
        let color = "";
        if (ch === "h") color = palette.h;
        else if (ch === "s") color = palette.s;
        else if (ch === "e") color = palette.e;
        else if (ch === "c") color = palette.c;
        else if (ch === "d") color = palette.d;
        else if (ch === "p") color = palette.p;
        else if (ch === "b") color = palette.b;
        else if (ch === "w") color = "#ffffff";
        if (white && ch !== ".") color = "#ffffff";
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

function beatDuration(beat: Beat, backlog: number): number {
  const scale = backlog > 9 ? 0.35 : backlog > 4 ? 0.6 : 1;
  return Math.round(DURATION[beat.kind] * scale);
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

function inferStartScene(view: UiView): string {
  let firstFrom = "";
  for (const e of view.events) {
    if (e.visibility !== "public") continue;
    const p = e.payload ?? {};
    if (e.event_type === "WorldAdvanced") {
      if (typeof p.scene_id === "string") return p.scene_id;
      if (!firstFrom && typeof p.scene_from === "string") firstFrom = p.scene_from;
    }
  }
  return firstFrom || view.scene_id;
}

function buildBeats(view: UiView): Beat[] {
  const names: Record<string, string> = {};
  const state: Record<string, CharState> = {};
  for (const c of view.characters) {
    names[c.id] = c.name;
    state[c.id] = { id: c.id, name: c.name, hp: c.max_hp, maxHp: c.max_hp, alive: true };
  }
  const pos: Record<string, string> = {};
  const startScene = inferStartScene(view);
  for (const c of view.characters) pos[c.id] = startScene;

  const nameOf = (id: string | null): string => (id ? names[id] ?? id : "某人");
  const beats: Beat[] = [];
  let settlementSummary = "";
  let endBeatIndex = -1;

  const snapshot = () => ({
    positions: { ...pos },
    chars: view.characters.map((c) => ({ ...state[c.id] })),
  });

  for (const e of view.events) {
    if (e.visibility !== "public") continue;
    const p = e.payload ?? {};
    const actor = e.actor_id;

    // 先推进本分镜的状态（位置 / 生命 / 存活），再拍快照。
    if (e.event_type === "WorldAdvanced") {
      const to = str(p, "scene_to");
      if (to && actor && pos[actor] !== undefined) pos[actor] = to;
      if (actor && state[actor] && typeof p.hp_after === "number") state[actor].hp = p.hp_after;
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
      case "ActionSubmitted": {
        kind = "act";
        const intent = str(p, "intent") ?? "";
        const actionId = str(p, "action_id") ?? "";
        text = intent || actionId;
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
        if (typeof p.fact_type === "string") {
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
        if (to) {
          kind = "move";
          text = `${nameOf(actor)} 转移到 ${to}`;
        } else if (typeof p.exit_unlocked === "string") {
          kind = "fact";
          text = `出口开启：通往 ${p.exit_unlocked}`;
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
    const sceneId = str(p, "scene_id") ?? (actor && pos[actor] ? pos[actor] : view.scene_id);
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
  return view.characters.map((c: CharacterView) => ({
    id: c.id,
    name: c.name,
    hp: c.hp,
    maxHp: c.max_hp,
    alive: c.alive,
  }));
}

function livePositions(view: UiView): Record<string, string> {
  const m: Record<string, string> = {};
  for (const c of view.characters) m[c.id] = c.scene_id;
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

// ---------- 场景背景（程序化像素画） ----------

function R(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, color: string): void {
  ctx.fillStyle = color;
  ctx.fillRect(x, y, w, h);
}

function drawHall(ctx: CanvasRenderingContext2D, t: number): void {
  R(ctx, 0, 0, STAGE_W, GROUND_Y, "#17232e");
  R(ctx, 0, 0, STAGE_W, 5, "#0d151c");
  for (let x = 0; x < STAGE_W; x += 32) R(ctx, x, 5, 1, GROUND_Y - 5, "#1e2d3a");
  const off = Math.floor(t / 150) % 11 === 0;
  R(ctx, 146, 5, 28, 3, "#2a3a48");
  R(ctx, 150, 8, 20, 3, off ? "#7a5a24" : "#ffc15a");
  ctx.fillStyle = `rgba(255,190,90,${off ? 0.02 : 0.07})`;
  ctx.fillRect(118, 10, 84, 44);
  // 售票窗口
  R(ctx, 18, 34, 66, 30, "#3c4d5e");
  R(ctx, 22, 38, 58, 22, "#0b131a");
  R(ctx, 26, 42, 22, 2, "#2b3d4c");
  R(ctx, 36, 50, 30, 2, "#22323f");
  R(ctx, 16, 64, 70, 5, "#4a5d70");
  // 站点平面图
  R(ctx, 104, 24, 52, 30, "#c9c2a6");
  R(ctx, 106, 26, 48, 26, "#d8d2b8");
  R(ctx, 110, 30, 26, 2, "#6c6a58");
  R(ctx, 110, 35, 38, 2, "#8a8672");
  R(ctx, 110, 40, 20, 2, "#8a8672");
  R(ctx, 138, 32, 10, 10, "#b65a4a");
  // 半掩铁门
  R(ctx, 238, 26, 52, 58, "#3a4a59");
  R(ctx, 242, 30, 18, 54, "#0e161d");
  R(ctx, 258, 30, 28, 54, "#253340");
  R(ctx, 262, 44, 20, 2, "#33475a");
  R(ctx, 262, 56, 20, 2, "#33475a");
  R(ctx, 256, 36, 3, 12, "#5b7085");
  // 管道
  R(ctx, 0, 14, STAGE_W, 2, "#22323f");
  R(ctx, 0, 18, STAGE_W, 1, "#1b2833");
  // 地面
  R(ctx, 0, GROUND_Y, STAGE_W, STAGE_H - GROUND_Y, "#0e161d");
  for (let y = GROUND_Y + 8; y < STAGE_H; y += 10) R(ctx, 0, y, STAGE_W, 1, "#18242f");
  for (let x = 10; x < STAGE_W; x += 40) R(ctx, x, GROUND_Y, 1, STAGE_H - GROUND_Y, "#141e28");
  R(ctx, 0, GROUND_Y, STAGE_W, 2, "#223240");
}

function drawCorridor(ctx: CanvasRenderingContext2D, t: number): void {
  R(ctx, 0, 0, STAGE_W, GROUND_Y, "#121a22");
  ctx.fillStyle = "#1b2833";
  ctx.beginPath();
  ctx.moveTo(0, 0);
  ctx.lineTo(118, 26);
  ctx.lineTo(118, 72);
  ctx.lineTo(0, GROUND_Y);
  ctx.closePath();
  ctx.fill();
  ctx.beginPath();
  ctx.moveTo(STAGE_W, 0);
  ctx.lineTo(202, 26);
  ctx.lineTo(202, 72);
  ctx.lineTo(STAGE_W, GROUND_Y);
  ctx.closePath();
  ctx.fill();
  R(ctx, 118, 26, 84, 46, "#0e151c");
  R(ctx, 118, 72, 84, 12, "#0b1116");
  // 尽头铁门 + 禁止入内标牌
  R(ctx, 134, 32, 52, 52, "#3b4a58");
  R(ctx, 138, 36, 44, 48, "#26343f");
  R(ctx, 142, 38, 36, 7, "#b5453a");
  for (let i = 0; i < 5; i++) R(ctx, 145 + i * 7, 40, 4, 3, "#f3e7d0");
  R(ctx, 146, 54, 28, 2, "#34475a");
  R(ctx, 146, 62, 28, 2, "#34475a");
  R(ctx, 186, 56, 3, 9, "#61788e");
  // 顶灯
  const off = Math.floor(t / 200) % 9 === 0;
  R(ctx, 150, 8, 20, 2, off ? "#5c5440" : "#e8d9a8");
  R(ctx, 150, 10, 20, 1, "#8c8363");
  ctx.fillStyle = `rgba(232,217,168,${off ? 0.01 : 0.05})`;
  ctx.fillRect(120, 12, 80, 30);
  // 透视地面
  R(ctx, 0, GROUND_Y, STAGE_W, STAGE_H - GROUND_Y, "#0d141a");
  ctx.strokeStyle = "#1d2b36";
  ctx.lineWidth = 1;
  for (let i = 0; i <= 6; i++) {
    ctx.beginPath();
    ctx.moveTo((i * STAGE_W) / 6, STAGE_H - 1);
    ctx.lineTo(118 + (i * 84) / 6, GROUND_Y + 2);
    ctx.stroke();
  }
  R(ctx, 0, GROUND_Y - 2, STAGE_W, 3, "#223240");
}

function drawStorage(ctx: CanvasRenderingContext2D, t: number): void {
  R(ctx, 0, 0, STAGE_W, GROUND_Y, "#1a232b");
  R(ctx, 0, 0, STAGE_W, 5, "#0f161c");
  for (let x = 0; x < STAGE_W; x += 40) R(ctx, x, 5, 1, GROUND_Y - 5, "#23313c");
  const shelf = (x0: number) => {
    R(ctx, x0, 20, 100, 64, "#1f2a33");
    for (let row = 0; row < 3; row++) {
      const y = 24 + row * 20;
      R(ctx, x0 + 3, y + 15, 94, 2, "#3a4c5c");
      for (let c = 0; c < 4; c++) {
        const bx = x0 + 6 + c * 23;
        const cols = ["#6d5a3f", "#5d6b4f", "#74524a", "#55606e"];
        R(ctx, bx, y + 2, 19, 13, cols[(row * 4 + c) % 4]);
        R(ctx, bx, y + 2, 19, 1, "#8c8674");
        R(ctx, bx + 3, y + 6, 13, 1, "#262626");
        R(ctx, bx + 3, y + 9, 8, 1, "#262626");
      }
    }
  };
  shelf(12);
  shelf(208);
  // 墙上告示
  R(ctx, 126, 20, 68, 26, "#2b3a45");
  R(ctx, 130, 24, 60, 18, "#3c4a3a");
  R(ctx, 134, 28, 30, 2, "#c9c2a6");
  R(ctx, 134, 33, 44, 2, "#8f9a86");
  // 木箱上的对讲机
  R(ctx, 138, 62, 44, 22, "#4a3b2c");
  R(ctx, 138, 62, 44, 2, "#6b5640");
  R(ctx, 150, 48, 16, 14, "#26323c");
  R(ctx, 154, 43, 2, 6, "#4a5d70");
  const blink = Math.floor(t / 400) % 2 === 0;
  R(ctx, 153, 52, 10, 5, blink ? "#7ab08a" : "#2c4a3a");
  R(ctx, 153, 59, 4, 1, "#5b7085");
  // 地面
  R(ctx, 0, GROUND_Y, STAGE_W, STAGE_H - GROUND_Y, "#10171d");
  for (let y = GROUND_Y + 9; y < STAGE_H; y += 9) R(ctx, 0, y, STAGE_W, 1, "#19242d");
  R(ctx, 0, GROUND_Y, STAGE_W, 2, "#243440");
}

function drawLobby(ctx: CanvasRenderingContext2D, t: number): void {
  R(ctx, 0, 0, STAGE_W, GROUND_Y, "#5f7671");
  R(ctx, 0, 0, STAGE_W, 6, "#3d4c49");
  R(ctx, 60, 14, 26, 18, "#6f8062");
  R(ctx, 86, 20, 12, 10, "#69795d");
  R(ctx, 250, 10, 30, 22, "#6f8062");
  for (let x = 0; x < STAGE_W; x += 40) R(ctx, x, 6, 1, GROUND_Y - 6, "#536863");
  // 门禁读数屏（待供电）
  R(ctx, 124, 22, 72, 28, "#1c2830");
  R(ctx, 128, 26, 64, 20, "#0c1a1e");
  const on = Math.floor(t / 500) % 2 === 0;
  R(ctx, 132, 30, 22, 2, on ? "#5fd3c2" : "#2f5f58");
  R(ctx, 132, 35, 34, 2, "#3f8f85");
  R(ctx, 132, 40, 14, 2, "#3f8f85");
  R(ctx, 180, 30, 8, 4, "#c25246");
  // 接待台
  R(ctx, 14, 60, 70, 24, "#4e625d");
  R(ctx, 14, 60, 70, 3, "#738b84");
  R(ctx, 28, 52, 18, 8, "#2a3532");
  // 内侧通道
  R(ctx, 244, 28, 48, 56, "#465a55");
  R(ctx, 248, 32, 40, 52, "#16211f");
  R(ctx, 252, 34, 4, 3, "#d5b25a");
  R(ctx, 262, 56, 20, 2, "#2b3a37");
  // 地面
  R(ctx, 0, GROUND_Y, STAGE_W, STAGE_H - GROUND_Y, "#3b4a46");
  for (let y = GROUND_Y + 9; y < STAGE_H; y += 9) R(ctx, 0, y, STAGE_W, 1, "#33423e");
  for (let x = 12; x < STAGE_W; x += 44) R(ctx, x, GROUND_Y, 1, STAGE_H - GROUND_Y, "#35443f");
  R(ctx, 0, GROUND_Y, STAGE_W, 2, "#546964");
}

function drawWard(ctx: CanvasRenderingContext2D, t: number): void {
  R(ctx, 0, 0, STAGE_W, GROUND_Y, "#4f6561");
  R(ctx, 0, 0, STAGE_W, 5, "#2e3d3a");
  // 隔帘
  R(ctx, 0, 8, STAGE_W, 1, "#8aa39c");
  for (let i = 0; i < 6; i++) R(ctx, 10 + i * 54, 9, 34, 26, i % 2 ? "#5f7f78" : "#57756e");
  for (let i = 0; i < 6; i++) R(ctx, 10 + i * 54, 9, 1, 26, "#3f5a54");
  // 病床
  const bed = (x: number) => {
    R(ctx, x, 64, 78, 20, "#7c948d");
    R(ctx, x, 64, 78, 2, "#a9bdb6");
    R(ctx, x + 4, 58, 20, 8, "#dde6e1");
    R(ctx, x + 26, 60, 50, 8, "#86b3a9");
    R(ctx, x + 6, 84, 4, 10, "#3d4c49");
    R(ctx, x + 68, 84, 4, 10, "#3d4c49");
  };
  bed(12);
  bed(230);
  // 护理记录
  R(ctx, 150, 34, 22, 16, "#c9cfc0");
  R(ctx, 153, 38, 16, 1, "#6c7468");
  R(ctx, 153, 42, 10, 1, "#6c7468");
  // 暗淡顶灯
  const off = Math.floor(t / 160) % 9 === 0;
  R(ctx, 146, 5, 26, 3, off ? "#44524e" : "#b7c9c0");
  ctx.fillStyle = `rgba(180,210,200,${off ? 0.02 : 0.06})`;
  ctx.fillRect(110, 8, 100, 40);
  // 地面
  R(ctx, 0, GROUND_Y, STAGE_W, STAGE_H - GROUND_Y, "#2f3d3a");
  for (let y = GROUND_Y + 9; y < STAGE_H; y += 9) R(ctx, 0, y, STAGE_W, 1, "#293633");
  R(ctx, 0, GROUND_Y, STAGE_W, 2, "#435853");
}

function drawPharmacy(ctx: CanvasRenderingContext2D, t: number): void {
  R(ctx, 0, 0, STAGE_W, GROUND_Y, "#45595a");
  R(ctx, 0, 0, STAGE_W, 5, "#26343a");
  for (let x = 0; x < STAGE_W; x += 40) R(ctx, x, 5, 1, GROUND_Y - 5, "#3a4e4e");
  const cabinet = (x: number) => {
    R(ctx, x, 22, 92, 62, "#2c3e44");
    R(ctx, x + 4, 26, 40, 54, "#1d3136");
    R(ctx, x + 48, 26, 40, 54, "#1d3136");
    for (let r = 0; r < 3; r++) {
      const y = 30 + r * 17;
      R(ctx, x + 6, y + 12, 36, 1, "#31505a");
      R(ctx, x + 50, y + 12, 36, 1, "#31505a");
      R(ctx, x + 8, y, 12, 10, "#3f5f66");
      R(ctx, x + 24, y + 2, 10, 8, "#557a80");
      R(ctx, x + 52, y, 14, 10, "#3f5f66");
      R(ctx, x + 70, y + 2, 10, 8, "#557a80");
    }
    R(ctx, x + 4, 22, 86, 3, "#c25246");
  };
  cabinet(14);
  cabinet(214);
  // 中央封存箱
  R(ctx, 146, 64, 30, 20, "#6a5a44");
  R(ctx, 146, 64, 30, 2, "#8a7658");
  R(ctx, 154, 64, 4, 20, "#c25246");
  R(ctx, 160, 58, 2, 6, "#8a7658");
  // 日志芯片面板
  R(ctx, 140, 22, 42, 26, "#223238");
  R(ctx, 144, 26, 34, 18, "#0e1c20");
  const on = Math.floor(t / 520) % 2 === 0;
  R(ctx, 148, 30, 20, 2, on ? "#5fd3c2" : "#2f5f58");
  R(ctx, 148, 35, 26, 2, "#2f8a80");
  // 地面
  R(ctx, 0, GROUND_Y, STAGE_W, STAGE_H - GROUND_Y, "#27353a");
  for (let y = GROUND_Y + 9; y < STAGE_H; y += 9) R(ctx, 0, y, STAGE_W, 1, "#202d31");
  R(ctx, 0, GROUND_Y, STAGE_W, 2, "#3a4f54");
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
  ctx.fillStyle = "#0b1016";
  ctx.fillRect(0, 0, STAGE_W, STAGE_H);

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
  drawBackdrop(ctx, kind, now);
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
    const px = Math.round(c.x - 8) + lunge;
    const py = FEET_Y - SPRITE_H + bob;

    ctx.fillStyle = "rgba(0,0,0,0.35)";
    ctx.fillRect(cx - 6, FEET_Y - 1, 12, 2);

    if (alive) {
      ctx.drawImage(spr, px, py);
    } else {
      ctx.globalAlpha = 0.8;
      ctx.drawImage(spr, px, py);
      ctx.globalAlpha = 1;
      drawSkull(ctx, px + 10, py + 1);
    }
    if (flash) {
      ctx.globalAlpha = Math.max(0, 0.85 * (1 - elapsed / 430));
      ctx.drawImage(getSprite(palette, true), px, py);
      ctx.globalAlpha = 1;
    }

    // 血条
    const bw = 18;
    const hx = cx - bw / 2;
    const hy = FEET_Y - SPRITE_H - 5;
    ctx.fillStyle = "rgba(0,0,0,0.65)";
    ctx.fillRect(hx - 1, hy - 1, bw + 2, 4);
    ctx.fillStyle = !alive ? "#55606c" : c.hp / c.maxHp <= 0.34 ? "#e0554f" : "#48c76a";
    ctx.fillRect(hx, hy, Math.max(0, Math.round((bw * c.hp) / c.maxHp)), 2);
  }

  if (beat && (beat.kind === "check" || beat.kind === "damage" || beat.kind === "die") && elapsed < 560) {
    const actorChar = lay.chars.find((c) => c.id === beat.actor);
    if (actorChar) {
      const dir = actorChar.x < STAGE_W / 2 ? 1 : -1;
      const bx = actorChar.x + dir * 16;
      const by = FEET_Y - 14;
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
    const runKey = beats.length > 0 ? beats[0].key : "";
    const prev = prevRunRef.current;
    if (!prev.init) {
      prevRunRef.current = { runKey, init: true };
      setIdx(beats.length);
      return;
    }
    if (runKey !== prev.runKey) {
      prevRunRef.current = { runKey, init: true };
      setIdx(0);
      return;
    }
    setIdx((i) => (i > beats.length ? beats.length : i));
  }, [view, beats]);

  useEffect(() => {
    if (idx >= len) return;
    const b = beatsRef.current[idx];
    if (!b) return;
    const delay = beatDuration(b, len - idx);
    const timer = window.setTimeout(() => {
      setIdx((i) => (i === idx ? i + 1 : i));
    }, delay);
    return () => window.clearTimeout(timer);
  }, [idx, len]);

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

  let bubbleBeat: Beat | null = null;
  if (current) {
    if (current.kind === "speak" || current.kind === "whisper" || current.kind === "act") bubbleBeat = current;
  } else {
    for (let i = beats.length - 1; i >= 0; i--) {
      const b = beats[i];
      if (b.kind === "speak" || b.kind === "whisper" || b.kind === "act") {
        bubbleBeat = b;
        break;
      }
    }
  }
  const bubbleChar = bubbleBeat ? lay.chars.find((c) => c.id === bubbleBeat!.actor) : undefined;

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
        <canvas ref={canvasRef} width={STAGE_W} height={STAGE_H} className="pixel-canvas" />
        <div className="px-hud">
          第 {round}/{view.max_rounds} 回合 · {lay.sceneName}
        </div>
        <div className={`px-live ${playing ? "on" : ""}`}>
          <i className="px-dot" />
          {playing ? "回放中" : "已同步"}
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
            <span className="px-bubble-text">
              {bubbleBeat.kind === "act" && <span className="px-bubble-tag">行动</span>}
              {bubbleBeat.kind === "whisper" && <span className="px-bubble-tag">私聊</span>}
              {bubbleBeat.text}
            </span>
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

      <div className="px-bar">
        <span className="muted">
          {playing ? `像素直播回放 ${idx + 1} / ${len}` : len > 0 ? `共 ${len} 幕 · 已同步最新` : "等待事件"}
        </span>
        <span className="px-grow" />
        <button className="px-btn" onClick={() => setIdx(0)} disabled={len === 0}>
          重播本局
        </button>
        <button className="px-btn" onClick={() => setIdx(len)} disabled={!playing}>
          跳到最新
        </button>
      </div>
    </section>
  );
}
