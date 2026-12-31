import type { PixelActor } from "../oathPixel/types";
import { Pen } from "../oathPixel/actors/pixel";
import { person } from "./cast/ward";
import { apparition } from "./cast/shades";

/** All sprites are painted on the 480 × 270 stage grid. The scene owns the
 * backdrop, shadows, labels, positional movement and visibility of a cue. */
export function drawPatient(g: CanvasRenderingContext2D, a: PixelActor): void {
  const style=g.fillStyle;
  const p=new Pen(g,Math.round(a.x),Math.round(a.y),a.facing);
  person(p,{...a,phase:Math.min(1,Math.max(0,a.phase)),tick:Math.max(0,a.tick),index:Math.abs(Math.floor(a.index))});
  g.fillStyle=style;
}

/** Feet at (x,y), except for eye which anchors at the pupil. tick is the
 * paused scene time in seconds. phase drives the local performance. */
export function drawShade(g: CanvasRenderingContext2D, kind:string,x:number,y:number,
  phase:number,tick:number,facing:1|-1):void {
  const style=g.fillStyle;
  const p=new Pen(g,Math.round(x),Math.round(y),facing);
  apparition(p,kind,Math.min(1,Math.max(0,phase)),Math.floor(Math.max(0,tick)*15)/15);
  g.fillStyle=style;
}
