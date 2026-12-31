import { Cel } from "./beasts/pixel";
import { diver } from "./beasts/diver";
import { kangaroo, spider } from "./beasts/forest";
import { slime, colossus } from "./beasts/abyss";
import { whip } from "./beasts/tendril";

// One reusable, transparent pixel surface per animation. The stage owns
// contact shadows, splashes, sky, scene lighting, effects and captions.
const frames = new Map<string, { cel: Cel; key: number }>();
const bounds: Record<string, [number, number, number, number]> = {
  fish: [64, 59, -30, -59], fishAttack: [88, 60, -30, -60], roo: [100, 69, -54, -69],
  spider: [88, 46, -44, -46], slime: [116, 72, -58, -72], big: [208, 122, -104, -122], whip: [104, 100, -12, -50]
};

/** phase is local 0…1 progress, tick is the pausable scene clock in seconds.
 * big anchors at the waterline. whip anchors at the root of the tentacle. */
export function drawBeast(g: CanvasRenderingContext2D, motion: string, x: number, y: number,
  phase: number, tick: number, face: 1 | -1): void {
  if (!Object.prototype.hasOwnProperty.call(bounds, motion)) return;
  let frame = frames.get(motion);
  if (!frame) {
    frame = { cel: new Cel(...bounds[motion]), key: -1 };
    frames.set(motion, frame);
  }
  const step = Math.floor(Math.max(0, tick) * 15);
  const stage = Math.round(Math.max(0, Math.min(1, phase)) * 32);
  const key = step * 33 + stage;
  const p = frame.cel;
  if (frame.key !== key) {
    p.clear(); frame.key = key;
    const u = stage / 32, t = step / 15;
    switch (motion) {
      case "fish": case "fishAttack": diver(p, u, t, motion === "fishAttack"); break;
      case "roo": kangaroo(p, u, t); break;
      case "spider": spider(p, u, t); break;
      case "slime": slime(p, u, t); break;
      case "big": colossus(p, u, t); break;
      case "whip": whip(p, u, t); break;
    }
  }
  p.paint(g, Math.round(x), Math.round(y), face);
}
