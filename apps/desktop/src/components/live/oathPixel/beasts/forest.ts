import { Cel, ink, night, steel, ivory, rim, round, plus, ease, type Point } from "./pixel";

const hide = 0x673044, fur = 0xb34f31, rust = 0x793438, sand = 0xed9551, cream = 0xffd390;
const crimson = 0xff2f36;
const skull = [
  "..######............",
  ".#agoooo###.........",
  "#aaooooohho#........",
  "#gbboooohhoo#.......",
  "#bboohh##bhoo#......",
  "#boobb#ww###oo##....",
  ".#obb#rwyrr#oogg###.",
  "..#hbb#rrr#bggggoo##",
  "...#hob###bgggggb###",
  "...#hhohbbggggbb###.",
  "....#hhho###b###....",
  ".....#hb##.##.......",
];
const colors = { "#": ink, b: 0x301a32, h: hide, o: fur, g: sand, a: cream, r: crimson, y: 0xffb741, w: 0xfffad2 };

function ear(p: Cel, base: Point, tip: Point, back: boolean) {
  const joint: Point = [round((base[0] + tip[0]) * .5), round((base[1] + tip[1]) * .5)];
  p.line(ink, base, joint, 6); p.line(ink, joint, tip, 4);
  p.line(back ? rust : fur, base, joint, 4); p.line(back ? hide : fur, joint, tip, 2);
  p.line(back ? fur : sand, plus(base, -2, 0), plus(joint, -2, 0));
  p.line(0x401832, base, plus(tip, 0, 2), 2);
  p.box(back ? steel : rim, tip[0] - 1, tip[1] - 1, 2);
}
function paw(p: Cel, shoulder: Point, elbow: Point, hand: Point, near: boolean) {
  p.line(ink, shoulder, elbow, 9); p.line(ink, elbow, hand, 7);
  p.line(near ? fur : hide, shoulder, elbow, 7);
  p.line(near ? rust : 0x462035, elbow, hand, 5);
  p.line(near ? sand : fur, plus(elbow, -1, -2), plus(hand, 0, -2));
  p.oval(ink, ...hand, 4, 4); p.oval(hide, ...hand, 3, 3);
  for (let i = 0; i < 3; i++) {
    const finger = plus(hand, 3 * i - 2, 1 - i);
    p.line(ink, finger, plus(finger, 1, 5), 3);
    p.line(near ? ivory : sand, finger, plus(finger, 1, 3));
  }
}
export function kangaroo(p: Cel, u: number, t: number) {
  // Store weight over the tail, open both claws, then spring forward.
  const hit = ease(u, .24, .468) - ease(u, .57, .89);
  const rear = ease(u, .012, .209) - ease(u, .208, .38);
  const flex = round(Math.sin(t * 4.4));
  const shift = round(hit * 7 - rear * 3);
  const hip: Point = [-6 + round(shift * .4), -18 + flex + round(2 * hit)];
  const chest: Point = [2 + shift, -32 + flex + round(hit * 4 - rear * 2)];
  const tail: Point[] = [hip, plus(hip, -8, 6), [-26, -7], [-33, -6], [-40, -7 + flex], [-47, -11 + 3 * flex]];
  for (let k = 1; k < tail.length; k++)p.line(ink, tail[k - 1], tail[k], 13 - k * 2);
  for (let k = 1; k < tail.length; k++) {
    const a = tail[k - 1], b = tail[k], width = 11 - k * 2;
    p.line(k === 5 ? ink : rust, a, b, width);
    if (k < 5) p.line(fur, plus(a, 0, -1), plus(b, 0, -1), Math.max(1, width - 3));
    p.line(k === 5 ? steel : sand, plus(a, 0, -(width >> 1)), plus(b, 0, -(width >> 1)));
  }
  // A long hock and a ground-hugging foot give the distinctive profile.
  for (const far of [true, false]) {
    const knee: Point = far ? [10 + round(4 * hit), -15] : [0, -12];
    const heel: Point = far ? [1, -4] : [-13, -4];
    p.line(ink, knee, heel, 7); p.line(far ? hide : rust, knee, heel, 5);
    p.line(far ? fur : sand, plus(knee, 0, -2), plus(heel, -1, -1), 2);
    p.line(ink, hip, knee, 13); p.line(far ? rust : fur, hip, knee, 10);
    p.line(far ? hide : rust, plus(hip, 0, 3), plus(knee, 0, 3), 4);
    p.oval(far ? fur : sand, ...plus(knee, 1, -2), 3, 2);
    const x = heel[0];
    p.box(ink, x - 3, -5, 19, 5); p.box(night, x - 2, -4, 14, 3);
    p.box(far ? rust : fur, x - 1, -4, 10, 2); p.box(far ? hide : sand, x - 2, -4, 8);
    p.box(ivory, x + 11, -3, 3); p.box(sand, x + 14, -2);
  }
  const far = plus(chest, 6, 1);
  paw(p, far, plus(far, 4, 9), plus(far, 12 + round(3 * hit), 6 - round(5 * hit)), false);
  p.line(ink, hip, chest, 18);
  p.line(rust, hip, chest, 16);
  p.line(fur, plus(hip, -2, 0), plus(chest, -1, 0), 13);
  p.line(sand, plus(hip, -6, 0), plus(chest, -6, -2), 2);
  p.line(cream, plus(hip, 7, 1), plus(chest, 6, 1), 5);
  p.oval(ink, ...plus(hip, -2, 1), 9, 9); p.oval(fur, ...plus(hip, -2, 1), 8, 8);
  p.oval(rust, ...plus(hip, -3, 3), 6, 5); p.oval(sand, ...plus(hip, 0, -3), 4, 3);
  p.line(cream, plus(hip, -6, -4), plus(hip, -2, -6));
  for (let i = 0; i < 3; i++) {
    const root = plus(chest, -5, 1 + i * 3);
    p.line(ink, root, plus(root, -6, -6 + i), 3);
    p.line(i === 0 ? rim : sand, root, plus(root, -5, -5 + i));
  }
  p.oval(ink, ...plus(chest, -3, 1), 7, 6);
  p.oval(fur, ...plus(chest, -3, 1), 6, 5);
  p.line(cream, plus(chest, -7, -2), plus(chest, -2, -3), 2);
  const snout = plus(chest, -3, -12);
  const twitch = round(2 * Math.sin(2.9 * t));
  ear(p, plus(snout, 6, 3), plus(snout, 6 + twitch, -10), true);
  ear(p, plus(snout, 3, 4), plus(snout, -6, -9 + twitch + round(hit * 4)), false);
  const [x, y] = snout, gape = round(4 * hit) + flex;
  p.oval(ink, x + 10, y + 11, 7, 3 + round(gape * .5));
  p.box(0x6d1933, x + 7, y + 10, 8, 3 + gape);
  p.line(sand, [x + 6, y + 12], [x + 14, y + 14 + gape], 2);
  for (let i = 0; i < 3; i++) {
    p.box(ivory, x + 9 + 2 * i, y + 12 + gape, 1, 2);
    p.box(ivory, x + 10 + 2 * i, y + 10, 1, 2);
  }
  p.box(ivory, x + 15, y + 9, 2, 4);
  p.stamp(x, y, skull, colors);
  const near = plus(chest, -5, 4);
  paw(p, near, plus(near, -1 + round(5 * hit), 9), plus(near, 9 + round(11 * hit), 8 - round(5 * hit)), true);
}

const lacquer = 0x27213e, violet = 0x594473, blue = 0x778ac1;
function joint(p: Cel, a: Point, b: Point, x: Point, z: Point, near: boolean) {
  const leg = [a, b, x, z];
  p.path(ink, leg, 5);
  p.path(lacquer, leg, 3);
  p.line(near ? blue : steel, plus(a, 0, -1), plus(b, 0, -1));
  p.line(near ? violet : steel, plus(b, 1, 0), plus(x, 1, 0), 2);
  p.line(near ? blue : steel, plus(x, 0, -1), plus(z, 0, -1));
  p.oval(ink, ...b, 3); p.oval(near ? violet : lacquer, ...b, 2);
  p.box(near ? rim : blue, b[0] - 1, b[1] - 2, 3);
  p.box(near ? crimson : 0x8d264f, b[0] - 1, b[1] + 1, 2);
  const hook = z[0] > 0 ? -1 : 1;
  p.line(ink, z, plus(z, hook * 3, -2), 3);
  p.line(near ? ivory : blue, z, plus(z, hook * 3, -2));
  p.box(ink, x[0] - 2, x[1] - 2, 5, 4); p.box(violet, x[0] - 1, x[1] - 1, 3, 2);
}
export function spider(p: Cel, u: number, t: number) {
  const charge = ease(u, .21, .458) - ease(u, .53, .88);
  const step = round(Math.sin(t * 5));
  const rise = round(4 * charge) + step, dx = round(4 * charge);
  const base: Point = [dx, -14 + rise];
  for (let k = 0; k < 8; k++) {
    if (k === 4) {
      const x = dx - 8, y = -21 + rise;
      p.oval(ink, x, y, 14, 12);
      p.oval(lacquer, x - 1, y - 1, 12, 10);
      p.oval(violet, x - 3, y - 4, 9, 6);
      p.oval(night, x + 1, y, 11, 8);
      p.line(blue, [x - 11, y - 6], [x - 6, y - 10], 2); p.box(rim, x - 9, y - 9, 3);
      p.stamp(x - 9, y - 11, [
        "..rrrooorrr..", "...roooyyr...", "....rroor....", "......ror....",
        "......ror....", ".....rooor...", "....rrooyor..", "...rrooooor..", "..rrrrrrrrrr."
      ], { r: 0x981938, o: crimson, y: 0xff9348 });
      p.oval(ink, ...plus(base, 7, -1), 10, 8); p.oval(lacquer, ...plus(base, 7, -2), 9, 6);
      p.oval(violet, ...plus(base, 6, -4), 6, 3);
    }
    const near = k >= 4, i = k % 4, s = i < 2 ? -1 : 1, out = i === 0 || i === 3;
    const offset = t * 6 + (k % 2) * Math.PI + (near ? Math.PI : 0) + i * .39;
    const walk = round(2 * Math.sin(offset));
    const up = round(4 * Math.max(0, Math.cos(offset)));
    const a = plus(base, s * 4, near ? 0 : -6);
    const b: Point = [s * (out ? 23 : 12) + dx + walk, (near ? -19 : -28) + rise - up];
    const c: Point = [s * (out ? 29 : 17) + walk, (near ? -11 : -20) + rise - up];
    const d: Point = [s * (out ? 31 : 22) + walk, (near ? -3 : -11) - up];
    joint(p, a, b, c, d, near);
  }

  const face = plus(base, 9, -2);
  p.oval(ink, ...face, 8, 6); p.oval(lacquer, ...face, 7, 5);
  p.line(blue, plus(face, -4, -4), plus(face, 3, -4));
  for (let n = 0; n < 4; n++) {
    const eye = plus(face, n * 3 - 4, -1 + (n % 2));
    p.oval(ink, ...eye, 2); p.oval(crimson, ...eye, 1); p.box(ivory, ...plus(eye, 0, -1));
  }
  for (let n = 0; n < 2; n++) {
    const a = plus(face, n ? 4 : -3, 3), b = plus(a, n ? 1 : -1, 3);
    p.line(ink, a, b, 5); p.line(blue, a, b, 2); p.line(ivory, b, plus(b, n ? -2 : 2, 3));
  }
}
