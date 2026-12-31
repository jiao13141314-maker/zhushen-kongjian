import { Cel, ink, ivory, round, ease } from "./pixel";
import { tentacle } from "./tendril";

const { sin, cos } = Math;
const abyss = 0x10152c, teal = 0x174051, cold = 0x358184, sheen = 0x68c7b9;
const bile = 0x84ed78, acid = 0xdbfb70, ochre = 0xf8a63c;
type Eye = [number, number, number];

// Closed surfaces get a dark lip, an offset upper dome and a broken wet rim.
function lobe(p: Cel, x: number, y: number, w: number, h: number) {
  p.oval(ink, x, y, w + 1, h + 1);
  p.oval(0x222742, x, y, w, h);
  p.oval(teal, x, y - 2, w - 1, h - 2);
  p.oval(abyss, x + 1, y + 1, w - 2, h - 2);
  p.oval(0x0c1024, x + 2, y + 2, w - 4, h - 4);
  for (let i = -w + 2; i < w - 1; i++) {
    const j = round(h * Math.sqrt(1 - (i / w) ** 2));
    if ((i + 3 * w) % 11 < 8) p.box(cold, x + i, y - j, 1, 2);
    if (i < 2 && (i + w) % 14 < 5) p.box(sheen, x + i, y - j);
  }
  if (w >= 9) {
    p.box(sheen, x - round(w * .52), y - h + 3, 3);
    p.box(cold, x - round(w * .52) - 2, y - h + 5, 2);
  }
}

function eye(p: Cel, x: number, y: number, r: number, seq: number, t: number, awaken: number) {
  const cycle = (t * 1.13 + (seq * 17 % 37) * .19 + .011 * y + (seq === 0 ? 5.86 : 1.35)) % 7.5;
  const span = seq === 0 ? .59 : .32;
  const blink = cycle < span ? Math.abs(1 - 2 * cycle / span) : 1;
  const open = seq === 0 ? Math.max(.22, blink) : blink * (.79 + awaken * .21);
  const half = round(r * .76 * open);
  const warm = seq % 7 === 0;
  const gaze = round(Math.min(3, r * .44) * sin(1.57 * t + .18 * seq));
  if (r <= 2) {
    p.oval(ink, x, y, r + 1, r);
    p.box(r === 1 ? teal : cold, x - r, y - 1, r * 2 + 1);
    if (blink > .37) {
      p.box(warm ? ochre : bile, x - r + 1, y, 2 * r - 1, 2);
      if (r === 2) p.box(ink, x, y, 1, 2);
      p.box(ivory, x - r + 1, y);
    }
    return;
  }
  const k = round(r * .79);
  p.oval(ink, x, y, r + 2, k + 2);
  p.oval(0x313050, x, y, r + 1, k + 1);
  p.oval(ink, x, y, r + 1, k);
  p.line(cold, [x - r + 1, y - k + 1], [x - 1, y - k - 1]);
  if (half < 1) { p.box(teal, x - r, y, 2 * r + 1); return; }
  for (let i = -half; i <= half; i++) {
    const span = round(r * (1 - (i / (half + .38)) ** 2 * .77));
    p.box(warm ? 0xbb5f34 : 0x2e987b, x - span, y + i, span * 2 + 1);
    if (i === -half || i === half) continue;
    const width = Math.max(1, span - 1);
    p.box(warm ? ochre : bile, x - width, y + i, 2 * width + 1);
    const iris = Math.min(width, Math.max(1, round(r * .57)));
    const center = Math.max(-width + iris, Math.min(width - iris, gaze));
    p.box(warm ? acid : 0x21aa7e, x + center - iris, y + i, iris * 2 + 1);
    if (r > 5) {
      const inner = Math.max(1, iris - 2);
      p.box(warm ? 0x96da50 : 0x097366, x + center - inner, y + i, inner * 2 + 1);
      if (i % 3 === 0) p.box(warm ? ivory : 0xbefdc4, x + center - iris, y + i, 2);
      p.box(warm ? 0xcf6440 : teal, x - span, y + i);
    }
    const slit = round((1 - Math.abs(i) / (half + .1)) * Math.max(.56, r * .19));
    p.box(ink, x + center - slit, y + i, slit * 2 + 1);
  }
  p.box(ivory, x - Math.max(1, round(r * .43)), y - Math.max(1, round(half * .41)), r > 7 ? 3 : 1, r > 7 ? 2 : 1);
  if (r > 6) {
    p.box(0xfcffdd, x - 1, y - round(half * .46) - 1, 2);
    p.box(0xfffcdd, x + 1, y - round(half * .46));
    p.box(0xffde88, x + round(r * .61), y + 1, 2);
    p.box(cold, x - 1, y + k + 2, 4);
  }
}

// Larger sockets set the focal pattern. Place tiny eyes once in the gaps,
// with a local deterministic sequence independent of game decisions/time.
function cluster(big: boolean): Eye[] {
  const list: Eye[] = big ?
    [[1, -55, 12], [-23, -64, 7], [22, -48, 6], [9, -81, 7], [-13, -31, 6], [5, -16, 8],
    [33, -28, 5], [-34, -37, 5], [-9, -89, 4], [40, -13, 4]] :
    [[3, -27, 7], [-10, -38, 4], [-12, -15, 4], [12, -11, 3]];
  let seed = big ? 117 : 31;
  const r = () => { seed = (Math.imul(1664525, seed) + 1013904223) >>> 0; return seed / 4294967296; };
  const target = big ? 100 : 17;
  for (let tries = 0; list.length < target && tries < 3000; tries++) {
    const y = -round(6 + r() * (big ? 88 : 37));
    const max = (big ? 46 : 21) * Math.sqrt(1 - (y / (big ? 101 : 49)) ** 2);
    const x = round((r() * 2 - 1) * max);
    const size = list.length < (big ? 25 : 6) ? 3 : list.length < (big ? 62 : 13) ? 2 : 1;
    if (list.every(([a, b, c]) => (x - a) ** 2 + (y - b) ** 2 > (size + c + 2) ** 2)) list.push([x, y, size]);
  }
  return list;
}
const swarm = cluster(true), nest = cluster(false);

function watch(p: Cel, eyes: Eye[], t: number, dx: number, dy: number, flare: number) {
  for (let i = eyes.length - 1; i >= 0; i--) {
    const [x, y, r] = eyes[i];
    const shift = round(1.32 * sin(t * 2 - y * .082));
    const bob = round(1.06 * cos(t * 2 + x * .063));
    eye(p, x + dx + shift, y + dy + bob, r, i, t, flare);
  }
}

// The ceiling mass has roots drawn against its upper silhouette. It can
// hang behind a lintel or settle on a floor without a cast shadow here.
export function slime(p: Cel, u: number, t: number) {
  const pulse = ease(u, .16, .47) - ease(u, .6, .94);
  const a = round(4 * sin(3.36 * t)), b = round(4 * cos(3.6 * t));
  const x = round(sin(2.4 * t) * 2 + pulse * 3), y = round(cos(2.9 * t) * 2 - pulse * 2);
  tentacle(p, [[-7, -24], [-42, -14], [-27, -46], [-39, -45], [-50, -45], [-46, -27 + a], [-38, -36 + b]], 5, 1);
  tentacle(p, [[3, -25], [12, -57], [23, -38], [33, -50], [39, -55 + a], [27, -60], [25, -53]], 5, 0);
  tentacle(p, [[9, -10], [41, -12], [25, -38], [43, -35], [52, -32], [45, -23 + b], [42, -28]], 5, 1);
  lobe(p, -23, -10, 15, 9); lobe(p, 15, -10, 17, 11);
  lobe(p, -8 + x, -40 + y, 14, 14); lobe(p, 12 + x, -29 + y, 12, 13);
  lobe(p, x, -21 + y, 23, 18);
  // A film of green mucus clings to the crown, then pulls into long
  // threads between the eyes. The drops fall free at different times.
  for (let i = -12; i <= 12; i++) {
    const xx = x - 8 + i, yy = y - 40 - round(Math.sqrt(196 - i * i));
    const stream = Math.max(0, 3 - Math.abs(i + 8)) * 3 + Math.max(0, 2 - Math.abs(i - 1)) * 3;
    const depth = 2 + stream + round(1.2 * Math.sin(i * .5 + t * 2));
    p.box(0x155155, xx, yy + 1, 1, depth + 1);
    p.box(0x269275, xx, yy, 1, depth);
    if (i < 4) p.box(i % 4 ? 0x77e0a2 : ivory, xx, yy, 1, 2);
  }
  tentacle(p, [[-15, -27], [-39, -28], [-19, -2], [-40, -3], [-52, -4], [-45, -22], [-39 + a, -17]], 5, 2);
  tentacle(p, [[6, -6], [17, -12], [31, -2], [39, -5], [48, -8], [47, -16], [38 + b, -12]], 4, 2);
  watch(p, nest, t, x, y, pulse);
  for (const [i, xx, yy] of [[0, -32, -19], [1, 25, -20], [2, -7 + x, -9]]) {
    const f = (Math.floor(t * 15) + i * 11) % 29;
    const len = round(6 * Math.min(f / 18, Math.max(0, (23 - f) / 5)));
    p.oval(0x166568, xx, yy, 2, 1);
    p.box(0x37b89b, xx - 1, yy, 2, len + 1);
    const tip = yy + (f > 18 ? 6 + round(.17 * (f - 18) ** 2) : len);
    if (tip < -1) {
      p.oval(0x25957b, xx, tip, 1, 1);
      p.box(0xacef92, xx - 1, tip - 1, 1, 2);
    }
  }
}

export function colossus(p: Cel, u: number, t: number) {
  const pulse = ease(u, 0, .48) - ease(u, .55, .98);
  const a = round(5 * sin(2.12 * t)), b = round(5 * cos(1.81 * t));
  const c = round(5 * sin(2.74 * t + 1.42)), sw = round(5 * pulse);
  const x = round(2 * sin(t * 1.44)), y = round(2 * cos(t * 1.92)) - round(pulse * 2);

  // Rear silhouettes carry through the open sky between the main arms.
  tentacle(p, [[-15, -54], [-46, -75], [-29, -95], [-44, -99],
  [-57, -103 + a], [-67, -90], [-53, -84 + b]], 7, 0);
  tentacle(p, [[23, -38], [66, -67], [28, -94], [58, -96],
  [75, -96 + b], [73, -76], [60 + a, -79]], 8, 0);
  tentacle(p, [[0, -14], [-51, -19], [-55, -73], [-78, -69],
  [-93, -67], [-94, -40 + c], [-78, -42], [-69, -43], [-76 + a, -57], [-82, -51]], 9, 1);
  tentacle(p, [[12, -5], [55, -72], [96, -19], [89, -55],
  [85, -77], [62 + b, -66], [77, -56 + a]], 8, 1);

  // Asymmetrical banks of overlapping tissue grow out of the waterline.
  lobe(p, -32, -10, 28, 18); lobe(p, 39, -9, 27, 19);
  lobe(p, -26 + x, -50 + y, 21, 31); lobe(p, 28 + x, -38 + y, 24, 29);
  lobe(p, 13 + x, -73 + y, 18, 26); lobe(p, -6 + x, -82 + y, 21, 22);
  lobe(p, -10 + x, -53 + y, 30, 32);
  lobe(p, x, -31 + y, 43, 34);
  lobe(p, x + 20, -8, 27, 23); lobe(p, -18, -15, 24, 19);
  watch(p, swarm, t, x, y, pulse);
  // Side hooks hesitate before snapping down. Keep the centre visible.
  tentacle(p, [[-34, -12], [-72, -37], [-35, -83], [-63 - a, -84 + sw],
  [-82, -85 + sw], [-75, -61 + c], [-66 + b, -71]], 7, 2);
  tentacle(p, [[30, -9], [72, -19], [44, -69], [61, -73],
  [89, -80 - a], [79, -98 + c], [66 - b, -92]], 7, 2);
  tentacle(p, [[-22, -3], [-64, -4], [-54, -36 - c], [-74, -29 + sw],
  [-92, -25], [-81, -9 + b], [-70 + a, -16]], 9, 2);
  tentacle(p, [[17, -4], [55, -18], [59, -3], [73, -9],
  [91, -16 - sw], [78 + a, -38 - b], [72, -25]], 8, 2);
  // Break the silhouette only at the waterline. The wave itself belongs
  // to the stage and can pass in front of these wet, exposed ridges.
  for (let i = -60; i < 60; i++) {
    const edge = round(1.6 + 1.1 * sin(i * .28 + t * 3.3) + .6 * sin(i * .53 - 3 * t));
    if (edge > 0) p.box(0, i, -edge, 1, edge);
    p.box(i % 17 === 3 ? 0x9de3de : i % 7 === 4 ? cold : teal, i, -1 - edge);
  }
  for (let i = 0; i < 16; i++) {
    const k = (i * 13 + round(t * 17)) % 24;
    const xx = (i % 2 ? 1 : -1) * (37 + (17 * i) % 40), yy = -28 - k - (i % 4) * 7;
    if (k < 19) {
      p.box(ink, xx - 1, yy - 1, 3, 3);
      p.box(i % 3 ? cold : bile, xx, yy);
    }
  }
}
