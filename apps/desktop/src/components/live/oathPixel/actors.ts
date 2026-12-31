import type { PixelActor } from "./types";
import { Pen } from "./actors/pixel";
import { costume } from "./actors/cast";
import { portrait, locks } from "./actors/portrait";
import { keyframe } from "./actors/poses";
import { arm, behind, coat, fingers, leg } from "./actors/body";
import { backGear, handProp, proneHead, weapon } from "./actors/items";

/** Paint a sprite on the scene's 480 × 270 grid. Feet are anchored at
 * (x,y). Only the actor and its immediate equipment belong to this layer. */
export function drawActor(g: CanvasRenderingContext2D, a: PixelActor): void {
  const p = new Pen(g, Math.round(a.x), Math.round(a.y), a.facing);
  const c = costume(a.name, a.index);
  const f = keyframe(a, c.name);
  const canSpeak = !f.closed && !f.flat;
  const mouth = canSpeak && (a.talk || a.pose === "talk") ?
    [1, 2, 1, 0, 1, 0, 2, 1][Math.floor(a.tick * 13) % 8] : f.flinch ? 2 : 0;
  const glance = (Math.floor(a.tick * 2) + c.name.charCodeAt(0)) % 13 === 3 ? -1 : 0;
  const style = g.fillStyle;
  // Painter's order is part of the animation: back limbs can pass under
  // the jaw, while the grasp, knuckles and near elbow read over the coat.
  backGear(p, f, c);
  leg(p, f, true, c);
  leg(p, f, false, c);
  behind(p, f, c);
  arm(p, f, c, true);
  if (f.equipment === "pair") weapon(p, f, true);
  fingers(p, c, f.left, false);
  coat(p, f, c);
  if (f.flat) proneHead(p, c, f.chin);
  else {
    locks(p, c, f.chin, f.hair);
    portrait(p, c, f.chin, f.blink || f.closed, mouth, glance, f.flinch);
  }
  if (f.equipment === "file" || f.equipment === "belt" || a.pose === "horror" || a.pose === "tend") {
    fingers(p, c, f.left, false);
  }
  arm(p, f, c, false);
  if (f.equipment === "pair" || f.equipment === "pistol") weapon(p, f, false);
  handProp(p, f);
  if (f.equipment === "wheel") fingers(p, c, f.left, false);
  fingers(p, c, f.right, a.pose === "use" || a.pose === "talk" || a.pose === "handover");
  g.fillStyle = style;
}
