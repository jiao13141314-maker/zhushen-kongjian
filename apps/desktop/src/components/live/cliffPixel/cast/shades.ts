import type { Pen } from "../../oathPixel/actors/pixel";

// Reconstructed fallback for the missing original shade artwork. It keeps the
// same call signature used by cast.ts: feet anchor, phase/tick animation.
export function apparition(p: Pen, kind: string, phase: number, tick: number): void {
  const bob = Math.round(Math.sin(tick * 2.2 + kind.length) * 1.5);
  const pulse = 0.55 + 0.3 * Math.sin(tick * 4 + phase * 3);
  const eye = pulse > 0.55 ? "#d7f8ff" : "#79b9c7";
  p.box("#101a2e", -7, -20 + bob, 14, 18);
  p.box("#1d3046", -5, -17 + bob, 10, 12);
  p.box(eye, -4, -12 + bob, 3, 2);
  p.box(eye, 2, -12 + bob, 3, 2);
  p.box("#101a2e", -4, -3 + bob, 3, 4);
  p.box("#101a2e", 2, -3 + bob, 3, 4);
  if (kind.includes("eye")) p.box(eye, -3, -15 + bob, 7, 1);
}
