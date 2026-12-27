import { Fragment, useEffect, useMemo, useRef } from "react";
import { phaseLabel } from "../format";
import type { CharacterView, EventEntry, UiView } from "../types";
import { DEAD_PALETTE, getSprite, paletteFor, sceneKind } from "./PixelStage";

// 战术地图是 UiView 的只读投影：不产生事件、不改动存档。
// 地形/POI 只是两个已有世界的表现层布局；规则仍由 Engine 与 data/* 决定。
const W = 320;
const H = 128;
const TILE = 14;
const COLS = 22;
const ROWS = 9;
const OX = 6;
const OY = 1;

type Slot = readonly [number, number];

interface RoomMeta {
  id: string;
  name: string;
  short: string;
}

const WORLD_ROOMS: Record<string, RoomMeta[]> = {
  W01: [
    { id: "S01", name: "旧站大厅", short: "大厅" },
    { id: "S02", name: "转运走廊", short: "走廊" },
    { id: "S03", name: "封锁库房", short: "库房" },
  ],
  W02: [
    { id: "S11", name: "接收前厅", short: "前厅" },
    { id: "S12", name: "隔离病区", short: "病区" },
    { id: "S13", name: "封存药库", short: "药库" },
  ],
};

const SCENE_HAZARDS: Record<string, { x: number; y: number; label: string }> = {
  S02: { x: 19, y: 4, label: "湿滑地面" },
  S03: { x: 2, y: 4, label: "落物风险" },
  S12: { x: 19, y: 4, label: "湿滑地面" },
  S13: { x: 2, y: 4, label: "低温结霜" },
};

const SCENE_POI: Record<string, { x: number; y: number; label: string }> = {
  S01: { x: 17, y: 1, label: "站点平面图" },
  S02: { x: 18, y: 1, label: "库房门" },
  S03: { x: 16, y: 1, label: "对讲机" },
  S11: { x: 18, y: 1, label: "门禁读数屏" },
  S12: { x: 10, y: 1, label: "护理记录" },
  S13: { x: 17, y: 1, label: "隔离日志芯片" },
};

const ACTION_LABELS: Record<string, string> = {
  wait: "等待",
  observe: "观察",
  survey_room: "勘查大厅",
  move_to_corridor: "前往走廊",
  move_to_hall: "返回大厅",
  force_door: "撬开库房门",
  enter_forbidden_area: "进入禁区",
  leave_vault: "离开库房",
  take_radio: "取走对讲机",
  inspect_panel: "检查门禁读数屏",
  toggle_relay: "合上供电继电器",
  move_to_ward: "前往隔离病区",
  read_chart: "核对护理记录",
  reroute_power: "改接病区配电箱",
  return_to_lobby: "返回接收前厅",
  break_seal: "解开铅封",
  take_log_chip: "取走隔离日志芯片",
  leave_store: "离开封存药库",
};

interface KindStyle {
  floorA: string;
  floorB: string;
  wall: string;
  wallTop: string;
  ghost: string;
}

const KIND_STYLE: Record<ReturnType<typeof sceneKind>, KindStyle> = {
  hall: { floorA: "#2a2a30", floorB: "#25252c", wall: "#10151d", wallTop: "#4a5361", ghost: "#c9955d" },
  corridor: { floorA: "#253039", floorB: "#202a33", wall: "#0f161e", wallTop: "#526a7c", ghost: "#61b8ce" },
  storage: { floorA: "#27322d", floorB: "#222c28", wall: "#101914", wallTop: "#46604e", ghost: "#8bbd76" },
  lobby: { floorA: "#223235", floorB: "#1e2c2f", wall: "#0d181a", wallTop: "#4f7375", ghost: "#54c8be" },
  ward: { floorA: "#202e3d", floorB: "#1c2835", wall: "#0c1621", wallTop: "#4f7692", ghost: "#69b9e1" },
  pharmacy: { floorA: "#2b2635", floorB: "#26212e", wall: "#140f1c", wallTop: "#6b527c", ghost: "#d58bc4" },
};

function str(p: Record<string, unknown>, key: string): string | undefined {
  const value = p[key];
  return typeof value === "string" ? value : undefined;
}

function actionLabel(id: string): string {
  return ACTION_LABELS[id] ?? id ?? "检定";
}

function latestCheck(view: UiView): EventEntry | null {
  for (let i = view.events.length - 1; i >= 0; i--) {
    const e = view.events[i];
    if (e.event_type === "CheckResolved" && e.visibility === "public") return e;
  }
  return null;
}

interface Signal {
  actorId: string | null;
  text: string;
  kind: "speak" | "act";
}

function latestSignal(view: UiView): Signal | null {
  for (let i = view.events.length - 1; i >= 0; i--) {
    const e = view.events[i];
    if (e.visibility !== "public") continue;
    const p = e.payload ?? {};
    if (e.event_type === "CommunicationSent" && str(p, "kind") === "public") {
      const text = str(p, "body");
      if (text) return { actorId: e.actor_id, text, kind: "speak" };
    }
    if (e.event_type === "ActionSubmitted") {
      const text = str(p, "intent") || str(p, "action_id");
      if (text) return { actorId: e.actor_id, text, kind: "act" };
    }
  }
  return null;
}

function visitedScenes(view: UiView): Set<string> {
  const set = new Set<string>([view.scene_id]);
  for (const c of view.characters) set.add(c.scene_id);
  for (const e of view.events) {
    if (e.event_type !== "WorldAdvanced") continue;
    const p = e.payload ?? {};
    const from = str(p, "scene_from");
    const to = str(p, "scene_to");
    if (from) set.add(from);
    if (to) set.add(to);
  }
  return set;
}

function roomsFor(view: UiView): RoomMeta[] {
  return WORLD_ROOMS[view.world_id] ?? [{ id: view.scene_id, name: view.scene_name, short: view.scene_name }];
}

function spawnSlots(count: number): Slot[] {
  if (count <= 0) return [];
  if (count === 1) return [[10, 6]];
  if (count <= 4) {
    const fixed: Slot[] = [
      [4, 6],
      [8, 6],
      [12, 6],
      [16, 6],
    ];
    return fixed.slice(0, count);
  }
  const left = 2;
  const right = 16;
  return Array.from({ length: count }, (_, i) => [
    Math.round(left + ((right - left) * i) / (count - 1)),
    6,
  ] as Slot);
}

function initiativeOf(c: CharacterView): number {
  const a = c.attributes ?? {};
  return 2 * Number(a["体魄"] ?? 0) + Number(a["观察"] ?? 0);
}

// ---------- 地图绘制 ----------

function pctX(tx: number): number {
  return ((OX + tx * TILE) / W) * 100;
}

function pctY(ty: number): number {
  return ((OY + ty * TILE) / H) * 100;
}

function box(
  ctx: CanvasRenderingContext2D,
  tx: number,
  ty: number,
  tw: number,
  th: number,
  fill: string,
  top: string,
  edge = "#060a0f",
): void {
  const x = OX + tx * TILE;
  const y = OY + ty * TILE;
  const w = tw * TILE;
  const h = th * TILE;
  ctx.fillStyle = edge;
  ctx.fillRect(x - 1, y - 1, w + 2, h + 2);
  ctx.fillStyle = fill;
  ctx.fillRect(x, y, w, h);
  ctx.fillStyle = top;
  ctx.fillRect(x + 1, y + 1, w - 2, 1);
  ctx.fillStyle = "rgba(0,0,0,0.32)";
  ctx.fillRect(x + 1, y + h - 2, w - 2, 1);
}

function line(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number,
  color: string,
): void {
  ctx.fillStyle = color;
  ctx.fillRect(x, y, w, h);
}

function drawProps(ctx: CanvasRenderingContext2D, kind: ReturnType<typeof sceneKind>): void {
  const x = (t: number) => OX + t * TILE;
  const y = (t: number) => OY + t * TILE;

  if (kind === "hall") {
    box(ctx, 2, 1, 5, 2, "#3a2b22", "#806449", "#1b120d");
    for (let i = 0; i < 4; i++) {
      line(ctx, x(2) + 3 + i * 16, y(1) + 5, 12, 17, "#12202a");
      line(ctx, x(2) + 4 + i * 16, y(1) + 6, 10, 2, "#6a9cb3");
    }
    box(ctx, 15, 1, 4, 2, "#172c3a", "#618ca3", "#0c1720");
    line(ctx, x(16) + 2, y(1) + 6, 16, 1, "#7fb1c4");
    line(ctx, x(17) + 4, y(1) + 10, 20, 1, "#7fb1c4");
    line(ctx, x(16) + 8, y(1) + 15, 24, 1, "#7fb1c4");
    box(ctx, 2, 4, 4, 1, "#2a3642", "#607789", "#0d1319");
    for (let i = 0; i < 3; i++) line(ctx, x(2) + 3 + i * 17, y(4) + 3, 13, 7, "#1b252e");
    box(ctx, 10, 4, 1, 2, "#1d2833", "#667985", "#0c1118");
    box(ctx, 13, 4, 2, 1, "#322937", "#6d5565", "#120c13");
  } else if (kind === "corridor") {
    for (let i = 1; i < 20; i += 4) {
      line(ctx, x(i), y(1) + 2, 28, 2, "#405868");
      line(ctx, x(i), y(1) + 9, 22, 1, "#1a2530");
      line(ctx, x(i), y(1) + 13, 16, 1, "#567688");
    }
    box(ctx, 1, 3, 2, 2, "#293141", "#60778d", "#0e131b");
    line(ctx, x(1) + 4, y(3) + 15, 18, 2, "#0f1821");
    box(ctx, 16, 2, 2, 1, "#3a2d27", "#765947", "#17100c");
    for (let i = 0; i < 3; i++) line(ctx, x(20) - 3, y(4) + i * 5, 3, 2, "#805d31");
    box(ctx, 20, 4, 1, 2, "#3b2d18", "#b08345", "#1a1208");
  } else if (kind === "storage") {
    for (const bx of [1, 7, 15]) {
      const bw = bx === 15 ? 5 : 4;
      box(ctx, bx, 1, bw, 3, "#22342c", "#59735c", "#0e1812");
      for (let r = 0; r < 3; r++) {
        line(ctx, x(bx) + 2, y(1) + 5 + r * 12, bw * TILE - 4, 2, "#0d1712");
        for (let c = 0; c < bw * 2 - 1; c++) {
          line(ctx, x(bx) + 3 + c * 14, y(1) + 8 + r * 12, 10, 7, c % 2 ? "#496452" : "#38513f");
        }
      }
    }
    box(ctx, 2, 4, 1, 1, "#483a29", "#926e43", "#1b130d");
    box(ctx, 8, 4, 2, 1, "#3e3428", "#85683f", "#1b130d");
  } else if (kind === "lobby") {
    box(ctx, 1, 2, 6, 2, "#233c3d", "#588387", "#0d1b1c");
    for (let i = 0; i < 3; i++) line(ctx, x(1) + 5 + i * 26, y(2) + 8, 20, 11, "#13292b");
    for (let i = 0; i < 4; i++) line(ctx, x(1) + 5 + i * 26, y(2) + 8, 20, 2, "#62b9b4");
    box(ctx, 16, 1, 4, 2, "#183138", "#5caeb1", "#0b1a1d");
    for (let i = 0; i < 3; i++) line(ctx, x(16) + 5 + i * 16, y(1) + 6, 11, 4, "#8bd4cd");
    box(ctx, 3, 4, 3, 1, "#28363a", "#5e8283", "#101a1b");
    box(ctx, 15, 4, 1, 2, "#1c2d31", "#58777a", "#0c1416");
  } else if (kind === "ward") {
    for (const bx of [1, 8]) {
      box(ctx, bx, 1, 5, 2, "#1c3441", "#5e8e9f", "#0b1922");
      line(ctx, x(bx) + 3, y(1) + 3, 28, 8, "#263e4b");
      line(ctx, x(bx) + 3, y(1) + 3, 28, 2, "#b6d5dc");
      line(ctx, x(bx) + 4, y(1) + 22, 12, 2, "#0a151c");
    }
    box(ctx, 14, 3, 2, 1, "#233846", "#648d9c", "#0d141c");
    box(ctx, 15, 1, 3, 2, "#152d38", "#55808f", "#0b151d");
    line(ctx, x(15) + 6, y(1) + 5, 30, 1, "#88bac8");
    line(ctx, x(15) + 2, y(1) + 11, 26, 1, "#88bac8");
  } else {
    for (const bx of [1, 7, 15]) {
      const bw = bx === 15 ? 5 : 4;
      box(ctx, bx, 1, bw, 3, "#30243a", "#765b83", "#130d19");
      for (let r = 0; r < 2; r++) {
        line(ctx, x(bx) + 2, y(1) + 5 + r * 18, bw * TILE - 4, 2, "#160e1c");
        for (let c = 0; c < bw * 2 - 1; c++) {
          line(ctx, x(bx) + 3 + c * 13, y(1) + 8 + r * 18, 9, 12, c % 2 ? "#5d476d" : "#473457");
        }
      }
    }
    box(ctx, 2, 4, 1, 1, "#592f52", "#b673a8", "#21121c");
  }
}

function drawHazard(ctx: CanvasRenderingContext2D, hz: { x: number; y: number }): void {
  const x = OX + hz.x * TILE;
  const y = OY + hz.y * TILE;
  ctx.fillStyle = "rgba(255,164,79,0.18)";
  ctx.fillRect(x, y, TILE, TILE);
  ctx.fillStyle = "#f0a14a";
  for (let i = -TILE; i < TILE; i += 6) {
    ctx.beginPath();
    ctx.moveTo(x + Math.max(0, i), y + Math.max(0, -i));
    ctx.lineTo(x + Math.min(TILE, i + 3), y + Math.min(TILE, 3 - i));
    ctx.lineTo(x + Math.min(TILE, i + 6), y + Math.min(TILE, 3 - i));
    ctx.lineTo(x + Math.min(TILE, i + 3), y + Math.max(0, -i));
    ctx.closePath();
    ctx.fill();
  }
  ctx.strokeStyle = "#ffbc62";
  ctx.lineWidth = 1;
  ctx.strokeRect(x + 0.5, y + 0.5, TILE - 1, TILE - 1);
}

function drawTelegraph(
  ctx: CanvasRenderingContext2D,
  from: Slot,
  poi: { x: number; y: number },
  ok: boolean,
  now: number,
): void {
  const sx = OX + (from[0] + 0.5) * TILE;
  const sy = OY + from[1] * TILE + 2;
  const tx = OX + (poi.x + 0.5) * TILE;
  const ty = OY + (poi.y + 0.6) * TILE;
  ctx.save();
  ctx.strokeStyle = ok ? "rgba(255,215,130,0.9)" : "rgba(255,112,102,0.9)";
  ctx.lineWidth = 1;
  ctx.setLineDash([3, 3]);
  ctx.lineDashOffset = -((now / 90) % 6);
  ctx.beginPath();
  ctx.moveTo(sx, sy - 22);
  ctx.lineTo(tx, ty);
  ctx.stroke();
  ctx.setLineDash([]);
  ctx.beginPath();
  ctx.moveTo(tx, ty);
  ctx.lineTo(tx - 5, ty - 5);
  ctx.lineTo(tx + 5, ty - 5);
  ctx.closePath();
  ctx.fillStyle = ok ? "#ffd782" : "#ff7066";
  ctx.fill();
  ctx.strokeStyle = ok ? "#fff0c2" : "#ffd0c6";
  ctx.globalAlpha = 0.45 + 0.35 * Math.sin(now / 220);
  ctx.strokeRect(OX + poi.x * TILE + 0.5, OY + poi.y * TILE + 0.5, TILE - 1, TILE - 1);
  ctx.restore();
}

function drawDoor(ctx: CanvasRenderingContext2D, side: "left" | "right", now: number): void {
  const x = side === "left" ? OX : OX + (COLS - 1) * TILE;
  const y = OY + 3 * TILE;
  const h = TILE * 2;
  ctx.fillStyle = "#04080d";
  ctx.fillRect(x, y, TILE, h);
  ctx.strokeStyle = "#c7984b";
  ctx.lineWidth = 1;
  ctx.strokeRect(x + 0.5, y + 0.5, TILE - 1, h - 1);
  ctx.fillStyle = "#b9883d";
  ctx.fillRect(x, y, 2, h);
  ctx.fillRect(x + TILE - 2, y, 2, h);
  ctx.fillStyle = "#ffe29a";
  ctx.fillRect(x + 2, y + 2, TILE - 4, 1);
  // 门里呼吸的暖光，像地牢房间的入口
  const glow = 0.35 + 0.2 * Math.sin(now / 350);
  ctx.fillStyle = `rgba(255,195,92,${glow.toFixed(2)})`;
  const dir = side === "left" ? 1 : -1;
  ctx.beginPath();
  ctx.moveTo(x + TILE / 2 - 3 * dir, y + h / 2 - 3);
  ctx.lineTo(x + TILE / 2 + 3 * dir, y + h / 2);
  ctx.lineTo(x + TILE / 2 - 3 * dir, y + h / 2 + 3);
  ctx.closePath();
  ctx.fill();
}

function drawMap(
  ctx: CanvasRenderingContext2D,
  view: UiView,
  units: CharacterView[],
  slots: Record<string, Slot>,
  check: EventEntry | null,
  now: number,
  focusedId: string | null,
): void {
  const kind = sceneKind(view.scene_id);
  const style = KIND_STYLE[kind];
  const order = view.characters.map((c) => c.id);
  ctx.imageSmoothingEnabled = false;
  ctx.fillStyle = "#070c12";
  ctx.fillRect(0, 0, W, H);

  // 外墙
  ctx.fillStyle = style.wall;
  ctx.fillRect(OX, OY, COLS * TILE, TILE);
  ctx.fillRect(OX, OY + (ROWS - 1) * TILE, COLS * TILE, TILE);
  ctx.fillRect(OX, OY + TILE, TILE, (ROWS - 2) * TILE);
  ctx.fillRect(OX + (COLS - 1) * TILE, OY + TILE, TILE, (ROWS - 2) * TILE);
  ctx.fillStyle = style.wallTop;
  ctx.fillRect(OX + TILE, OY + TILE - 1, (COLS - 2) * TILE, 1);
  ctx.fillStyle = "rgba(0,0,0,0.35)";
  for (let i = 1; i < COLS; i += 3) {
    ctx.fillRect(OX + i * TILE, OY + 3, 2, 9);
  }

  // 地板
  for (let ty = 1; ty < ROWS - 1; ty++) {
    for (let tx = 1; tx < COLS - 1; tx++) {
      const n = (tx * 37 + ty * 71 + tx * ty * 5 + view.scene_id.charCodeAt(view.scene_id.length - 1)) & 7;
      ctx.fillStyle = (tx + ty + n) % 2 ? style.floorA : style.floorB;
      ctx.fillRect(OX + tx * TILE, OY + ty * TILE, TILE, TILE);
      if (n === 0) {
        ctx.fillStyle = "rgba(255,255,255,0.05)";
        ctx.fillRect(OX + tx * TILE + 3, OY + ty * TILE + 4, 5, 1);
      }
    }
  }
  ctx.fillStyle = "rgba(255,255,255,0.055)";
  for (let tx = 2; tx < COLS - 1; tx++) ctx.fillRect(OX + tx * TILE, OY + TILE, 1, (ROWS - 2) * TILE);
  for (let ty = 2; ty < ROWS - 1; ty++) ctx.fillRect(OX + TILE, OY + ty * TILE, (COLS - 2) * TILE, 1);

  const roomIndex = roomsFor(view).findIndex((r) => r.id === view.scene_id);
  if (roomIndex > 0) drawDoor(ctx, "left", now);
  if (roomIndex >= 0 && roomIndex < roomsFor(view).length - 1) drawDoor(ctx, "right", now);

  drawProps(ctx, kind);
  const hazard = SCENE_HAZARDS[view.scene_id];
  if (hazard) drawHazard(ctx, hazard);

  // 目标格（只标当前场景已公开的 POI）与最近一次检定的引导线
  const poi = SCENE_POI[view.scene_id];
  if (poi) {
    const px = OX + poi.x * TILE;
    const py = OY + poi.y * TILE;
    ctx.strokeStyle = "rgba(255,220,140,0.55)";
    ctx.lineWidth = 1;
    ctx.strokeRect(px + 1.5, py + 1.5, TILE - 3, TILE - 3);
    ctx.fillStyle = "rgba(255,220,140,0.8)";
    ctx.fillRect(px + TILE - 4, py + 2, 2, 2);
  }
  if (check && check.actor_id && slots[check.actor_id] && poi) {
    const total = Number(check.payload?.total ?? 0);
    const target = Number(check.payload?.target ?? 0);
    drawTelegraph(ctx, slots[check.actor_id], poi, total >= target, now);
  }

  // 小人、血条、行动者箭头
  for (let i = 0; i < units.length; i++) {
    const c = units[i];
    const slot = slots[c.id];
    if (!slot) continue;
    const cx = OX + (slot[0] + 0.5) * TILE;
    const bottom = OY + (slot[1] + 1) * TILE - 2;
    const px = Math.round(cx - 11);
    const py = bottom - 30 + Math.round(Math.sin(now / 520 + i) * 0.6);
    const palette = c.alive ? paletteFor(c.id, Math.max(0, order.indexOf(c.id))) : DEAD_PALETTE;
    if (focusedId === c.id) {
      ctx.fillStyle = "rgba(255,220,145,0.2)";
      ctx.fillRect(OX + slot[0] * TILE, OY + slot[1] * TILE, TILE, TILE);
      ctx.strokeStyle = "#ffe09a";
      ctx.lineWidth = 1;
      ctx.strokeRect(OX + slot[0] * TILE + 0.5, OY + slot[1] * TILE + 0.5, TILE - 1, TILE - 1);
    }
    ctx.fillStyle = "rgba(0,0,0,0.45)";
    ctx.fillRect(cx - 8, bottom - 1, 16, 2);
    ctx.fillRect(cx - 6, bottom + 1, 12, 1);
    ctx.globalAlpha = c.alive ? 1 : 0.62;
    ctx.drawImage(getSprite(palette), px, py);
    ctx.globalAlpha = 1;
    if (c.alive) {
      const ratio = c.max_hp > 0 ? c.hp / c.max_hp : 0;
      const bw = 22;
      const bx = Math.round(cx - bw / 2);
      const by = bottom - 35;
      ctx.fillStyle = "#070b10";
      ctx.fillRect(bx - 1, by - 1, bw + 2, 4);
      ctx.fillStyle = "#2a3542";
      ctx.fillRect(bx, by, bw, 2);
      ctx.fillStyle = ratio <= 0.34 ? "#ef625b" : ratio <= 0.67 ? "#e7ad45" : "#54d571";
      ctx.fillRect(bx, by, Math.round(bw * ratio), 2);
      if (check && check.actor_id === c.id) {
        ctx.fillStyle = "#ffe08a";
        ctx.fillRect(cx - 2, py - 8, 4, 1);
        ctx.fillRect(cx - 1, py - 9, 2, 1);
      }
    }
  }
}

interface TacticalBoardProps {
  view: UiView | null;
  selectedId?: string | null;
  onSelect?: (id: string) => void;
  onReplay?: () => void;
}

export function TacticalBoard({ view, selectedId, onSelect, onReplay }: TacticalBoardProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const units = useMemo(() => {
    if (!view) return [];
    return view.characters.filter((c) => c.scene_id === view.scene_id).sort((a, b) => a.id.localeCompare(b.id));
  }, [view]);
  const slots = useMemo(() => {
    const out: Record<string, Slot> = {};
    const list = spawnSlots(units.length);
    units.forEach((c, i) => (out[c.id] = list[i]));
    return out;
  }, [units]);
  const check = useMemo(() => (view ? latestCheck(view) : null), [view]);
  const signal = useMemo(() => (view ? latestSignal(view) : null), [view]);
  const visited = useMemo(() => (view ? visitedScenes(view) : new Set<string>()), [view]);
  const rooms = useMemo(() => (view ? roomsFor(view) : []), [view]);
  const focused =
    view?.characters.find((c) => c.id === selectedId) ??
    view?.characters.find((c) => c.alive && c.scene_id === view.scene_id) ??
    view?.characters.find((c) => c.alive) ??
    view?.characters[0] ??
    null;
  const focusedId = focused?.id ?? null;

  useEffect(() => {
    if (!view) return;
    const canvas = canvasRef.current;
    const ctx = canvas?.getContext("2d");
    if (!canvas || !ctx) return;
    let raf = 0;
    const tick = (now: number) => {
      drawMap(ctx, view, units, slots, check, now, focusedId);
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, [view, units, slots, check, focusedId]);

  if (!view) return null;

  const active = rooms.find((r) => r.id === view.scene_id);
  const hazard = SCENE_HAZARDS[view.scene_id];
  const poi = SCENE_POI[view.scene_id];
  const alive = view.characters.filter((c) => c.alive).length;
  const init = [...view.characters].sort(
    (a, b) => initiativeOf(b) - initiativeOf(a) || a.id.localeCompare(b.id),
  );
  const ck = check?.payload ?? {};
  const rolls = Array.isArray(ck.rolls) ? ck.rolls.filter((v): v is number => typeof v === "number") : [];
  const total = typeof ck.total === "number" ? ck.total : 0;
  const target = typeof ck.target === "number" ? ck.target : 0;
  const modifier = typeof ck.modifier === "number" ? ck.modifier : 0;
  const success = ck.success === true;
  const signalSlot = signal?.actorId ? slots[signal.actorId] : undefined;
  const bubbleBottom = signalSlot
    ? 100 - ((OY + (signalSlot[1] + 1) * TILE - 36) / H) * 100
    : 0;
  const nameOf = (id: string | null) =>
    view.characters.find((c) => c.id === id)?.name ?? id ?? "未知";
  const focusedOrder = focused ? Math.max(0, view.characters.findIndex((c) => c.id === focused.id)) : 0;
  const portraitSrc = focused
    ? getSprite(focused.alive ? paletteFor(focused.id, focusedOrder) : DEAD_PALETTE).toDataURL()
    : "";
  const will = focused ? Number(focused.attributes["意志"] ?? 0) : 0;
  const switchFocus = () => {
    if (!onSelect) return;
    const pool = view.characters.filter((c) => c.alive);
    if (pool.length === 0) return;
    const at = pool.findIndex((c) => c.id === focusedId);
    onSelect(pool[(at + 1) % pool.length].id);
  };

  return (
    <section className="tac-board" aria-label="战术地图">
      <div className="tac-world" aria-label="世界地图">
        {rooms.map((room, i) => {
          const here = room.id === view.scene_id;
          const seen = visited.has(room.id);
          const residents = view.characters.filter((c) => c.scene_id === room.id);
          return (
            <Fragment key={room.id}>
              {i > 0 && <span className="tac-world-link" aria-hidden="true">▸</span>}
              <div className={`tac-room ${here ? "current" : seen ? "seen" : "unseen"}`} title={room.name}>
                <span className="tac-room-code">{String.fromCharCode(65 + i)}</span>
                <div className="tac-room-main">
                  <span className="tac-room-name">{room.name}</span>
                  <span className="tac-room-state">{here ? "● 当前" : seen ? "已探索" : "未探索"}</span>
                </div>
                <span className="tac-pips">
                  {residents.map((c) => (
                    <i
                      key={c.id}
                      title={c.name}
                      className={c.alive ? "" : "dead"}
                      style={{
                        background: c.alive
                          ? paletteFor(c.id, view.characters.findIndex((x) => x.id === c.id)).c
                          : "#4b5563",
                      }}
                    />
                  ))}
                </span>
              </div>
            </Fragment>
          );
        })}
      </div>

      <div className="tac-viewport">
        <canvas ref={canvasRef} width={W} height={H} className="tac-canvas" aria-hidden="true" />
        <div className="sk-vitals">
          <div className="sk-portrait">
            <img src={portraitSrc} alt="" draggable={false} />
          </div>
          <div className="sk-vitals-main">
            <div className="sk-vitals-line">
              <b>{focused?.name ?? "无角色"}</b>
              <small>先攻 {focused ? initiativeOf(focused) : 0}</small>
            </div>
            <div className="sk-hearts" aria-label={`生命 ${focused?.hp ?? 0}/${focused?.max_hp ?? 0}`}>
              {Array.from({ length: Math.min(24, focused?.max_hp ?? 0) }, (_, i) => (
                <span
                  key={i}
                  className={`sk-heart ${i < (focused?.hp ?? 0) ? "on" : ""}`}
                  aria-hidden="true"
                >
                  ♥
                </span>
              ))}
              <em>
                {focused?.hp ?? 0}/{focused?.max_hp ?? 0}
              </em>
            </div>
            <div className="sk-energy" title={`意志属性 ${will}（满值按 5 显示）`}>
              <i style={{ width: `${Math.max(0, Math.min(100, (will / 5) * 100))}%` }} />
              <span>意志 {will}</span>
            </div>
          </div>
        </div>
        <div className="sk-roomtag">
          第 {view.round}/{view.max_rounds} 回合 · {phaseLabel(view.phase)} · {active?.name ?? view.scene_name}
        </div>
        <div className="sk-wallet">
          <b>◆</b> {view.treasury.run_available}
          <small>神力</small>
        </div>

        {units.map((c) => {
          const slot = slots[c.id];
          if (!slot) return null;
          return (
            <button
              key={c.id}
              type="button"
              className={`tac-name ${c.alive ? "" : "dead"} ${c.id === focusedId ? "selected" : ""}`}
              style={{ left: `${pctX(slot[0]) + (TILE / W) * 50}%`, top: `${pctY(slot[1] + 1)}%` }}
              onClick={() => onSelect?.(c.id)}
              aria-pressed={c.id === focusedId}
              title={`选中 ${c.name} 查看状态`}
            >
              {c.name}
            </button>
          );
        })}

        {signal && signalSlot && (
          <div
            key={signal.text}
            className={`px-bubble tac-bubble ${signal.kind === "act" ? "act" : ""}`}
            style={{
              left: `${Math.min(77, Math.max(23, pctX(signalSlot[0]) + (TILE / W) * 50))}%`,
              bottom: `${bubbleBottom}%`,
            }}
            title={signal.text}
          >
            <span className="px-bubble-name">
              {nameOf(signal.actorId)} · {signal.kind === "act" ? "行动" : "发言"}
            </span>
            <span className="px-bubble-text">{signal.text}</span>
          </div>
        )}

        {poi && (
          <span
            className="tac-poi"
            style={{ left: `${pctX(poi.x) + (TILE / W) * 50}%`, top: `${pctY(poi.y + 1)}%` }}
          >
            ◎ {poi.label}
          </span>
        )}
        {hazard && (
          <span
            className="tac-hazard"
            style={{ left: `${pctX(hazard.x) + (TILE / W) * 50}%`, top: `${pctY(hazard.y + 1)}%` }}
          >
            ⚠ {hazard.label}
          </span>
        )}
        <div className="sk-actions">
          {onSelect && (
            <button
              type="button"
              className="sk-action sk-action-switch"
              onClick={switchFocus}
              title="切换到下一名存活轮回者"
              aria-label="换人"
            >
              ↻
              <span>换人</span>
            </button>
          )}
          {onReplay && (
            <button
              type="button"
              className="sk-action sk-action-play"
              onClick={onReplay}
              title="切到剧情回放"
              aria-label="剧情回放"
            >
              ▶
              <span>回放</span>
            </button>
          )}
        </div>
        <div className="tac-legend">
          {alive}/{view.characters.length} 存活
        </div>
      </div>

      <div className="tac-strip">
        {check ? (
          <>
            <span className={`tac-verdict ${success ? "ok" : "fail"}`}>{success ? "成功" : "失败"}</span>
            <span className="tac-check-name">{actionLabel(String(ck.action_id ?? "检定"))}</span>
            <span className="tac-dice">
              {rolls.map((r, i) => (
                <b key={i} className="px-die">
                  {r}
                </b>
              ))}
              <span className="tac-math">
                {modifier >= 0 ? "+" : ""}
                {modifier} → {total} / 目标 {target}
              </span>
            </span>
          </>
        ) : (
          <span className="muted">尚无行动检定 · 行动会在地图上标出目标线</span>
        )}
      </div>
      <div className="tac-initiative" title="按规则推算：先攻 = 2 × 体魄 + 观察">
        <span className="tac-init-label">先攻序</span>
        {init.map((c, i) => (
          <span key={c.id} className={`tac-init-chip ${c.alive ? "" : "dead"}`}>
            <i>{i + 1}</i>
            {c.name}
            <b>{initiativeOf(c)}</b>
          </span>
        ))}
        <span className="tac-init-rule">规则推算</span>
      </div>
    </section>
  );
}
