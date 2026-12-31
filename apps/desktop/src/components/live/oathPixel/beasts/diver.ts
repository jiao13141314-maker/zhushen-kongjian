import { Cel, ink, night, ivory, rim, round, ease, plus, type Point } from "./pixel";

const deep = 0x143747, sea = 0x226064, moss = 0x329786, foam = 0x7ce7b4;
const uniform = 0x253452, folds = 0x40597b, gold = 0xffbc47;
const crest = [
  "....#..##...#............",
  "....##.#a#.##....##......",
  "....#m#ha##m#...#h#......",
  ".....#maahma####ah#......",
  ".##..#haaaamhhamh####....",
  ".#a###hhaaaaaaahmmmhh#...",
  "..#hhmmhaaaammmmhhlmmh#..",
  "...#ahmmmmmhhhlhhaaaamh#.",
  "####hammhhlhhmmmaaaaaaah#",
  "#hamhmmlhhhmaaaaammmmmmh#",
  ".##hamhllhmammmmmhhhhhhl#",
  "...#hhlhhlmmhhlll#ggg#hl#",
  ".##ahmhhllhlllhll#ywyy#l#",
  "..#hmhllhlllmmhl#gyy#y#l#",
  "...#hllhhllmhhlhl#gyyy#l#",
  "....##llhhlllhhhhl###hlh#",
  "......#llhhhlmmaammmmahm#",
  ".......##lllhlhhhhhhll##.",
  ".........#############..."
];
const faceColors = { "#": ink, l: deep, h: sea, m: moss, a: foam, y: 0xffde45, g: 0xd1742a, w: 0xfffbd0 };

function forelimb(p: Cel, shoulder: Point, elbow: Point, palm: Point, near: boolean, grab: number) {
  const path = [shoulder, elbow, palm];
  p.path(ink, path, 8); p.path(deep, path, 6);
  p.line(near ? uniform : night, shoulder, elbow, 7);
  p.line(near ? folds : deep, plus(shoulder, -1, -2), plus(elbow, -1, -2), 3);
  p.line(near ? moss : sea, plus(elbow, 0, -1), plus(palm, 0, -1), 4);
  p.line(near ? foam : moss, plus(elbow, 0, -3), plus(palm, 0, -3));
  p.oval(ink, ...shoulder, 6, 5); p.oval(uniform, ...shoulder, 5, 4);
  p.line(folds, plus(shoulder, -4, -1), plus(shoulder, 4, -1), 3);
  p.line(near ? rim : sea, plus(shoulder, -3, -3), plus(shoulder, 2, -3));
  if (near) {
    p.box(gold, shoulder[0] - 2, shoulder[1], 4, 2);
    p.box(0x995328, shoulder[0] - 1, shoulder[1] + 2, 2);
  }
  p.oval(ink, ...palm, 4, 3);
  p.oval(near ? sea : deep, ...palm, 3, 2);
  for (let i = 0; i < 3; i++) {
    const end = plus(palm, 3 + i * 3, 5 - i * 2 - grab);
    const hook = plus(end, 0, 2 + grab);
    const knuckle = plus(palm, 1 + i * 2, 1 - i * 2);
    p.path(ink, [knuckle, end, hook], 3);
    p.line(near ? foam : moss, knuckle, end);
    p.line(near ? ivory : foam, end, hook);
  }
}

export function diver(p: Cel, u: number, t: number, attacking: boolean) {
  const crouch = attacking ? ease(u, .02, .23) - ease(u, .23, .405) : 0;
  const lunge = attacking ? ease(u, .218, .488) - ease(u, .57, .97) : 0;
  const heave = round(Math.sin(t * 3.6));
  const dx = round(13 * lunge - 4 * crouch);
  const dy = round(7 * crouch + 2 * lunge) + heave;
  const hip: Point = [-3 + round(dx * .55), -14 + round(dy * .4)];
  const shoulder: Point = [-3 + dx, -29 + dy];
  for (const side of [1, -1]) {
    const knee: Point = [side > 0 ? 9 + round(8 * lunge) : -7, -9 + round(crouch * 2)];
    const foot: Point = [side > 0 ? 5 + round(10 * lunge) : -10, -4];
    p.path(ink, [hip, knee, foot], 8);
    p.path(night, [hip, knee, foot], 6);
    p.line(uniform, plus(hip, 0, -1), plus(knee, 0, -1), 5);
    p.line(folds, plus(hip, 1, -3), plus(knee, 1, -3));
    p.box(deep, foot[0] - 3, -6, 6, 4);
    p.box(ink, foot[0] - 4, -4, 13, 4);
    for (let k = 0; k < 3; k++) {
      p.box(k === 0 ? sea : moss, foot[0] - 3 + k * 4, -3, 4, 2);
      p.box(foam, foot[0] + k * 4, -3, 2);
    }
  }

  const far = plus(shoulder, 10, 2);
  forelimb(p, far, plus(far, 5 + round(lunge * 4), 8), plus(far, 9 + round(lunge * 8), 11 - round(lunge * 15 + crouch * 2)), false, round(lunge * 2));
  p.line(ink, hip, plus(shoulder, 0, 4), 20); p.line(uniform, hip, plus(shoulder, 0, 4), 18);
  p.oval(ink, ...shoulder, 10, 8); p.oval(uniform, ...shoulder, 9, 7);
  p.line(folds, plus(shoulder, -8, -4), plus(shoulder, -4, -6), 2);
  p.line(moss, plus(shoulder, -5, -3), plus(shoulder, -1, -5));
  p.line(folds, plus(hip, 6, -1), plus(shoulder, 6, 2), 5);
  p.line(night, plus(hip, 3, 0), plus(shoulder, 3, 3), 2);
  p.line(0x638398, plus(hip, 7, -2), plus(shoulder, 8, 4), 1);
  p.box(ink, hip[0] - 10, hip[1], 19, 3); p.box(gold, hip[0] + 1, hip[1], 4, 2);
  p.box(ink, hip[0] - 8, hip[1] - 2, 6, 6); p.box(folds, hip[0] - 7, hip[1] - 1, 4, 2);
  p.box(gold, shoulder[0] + 4, shoulder[1] + 7, 4, 1);

  const hx = shoulder[0] - 6 + round(4 * lunge), hy = shoulder[1] - 22 + round(4 * lunge);
  // The jaw drops behind the upper lip. The gill fan stays on the skull.
  const gape = round(1 + (1 + heave) * .5 + 5 * lunge);
  p.oval(ink, hx + 17, hy + 17, 7, 4 + gape);
  p.box(0x541942, hx + 12, hy + 17, 11, 2 + gape);
  p.box(0x963251, hx + 14, hy + 18 + gape, 7, 2);
  p.line(moss, [hx + 12, hy + 20 + gape], [hx + 21, hy + 20 + gape], 2);
  for (let i = 0; i < 4; i++) {
    p.box(ivory, hx + 14 + 2 * i, hy + 18 + gape, 1, 2);
    p.box(ivory, hx + 15 + 2 * i, hy + 18, 1, i === 3 ? 3 : 2);
  }
  p.stamp(hx, hy, crest, faceColors);
  if (Math.floor(t * 12) % 43 === 38 && !attacking) p.box(deep, hx + 17, hy + 11, 6, 4);
  for (let k = 0; k < 3; k++) {
    p.line(foam, [hx + 6 + k * 2, hy + 10], [hx + 5 + k * 2, hy + 12 + k], 1);
  }
  const close = plus(shoulder, -6, 2);
  forelimb(p, close, plus(close, -3 + round(lunge * 10), 10),
    plus(close, 5 + round(lunge * 21), 15 - round(lunge * 9 + crouch * 5)), true, round(3 * lunge));
}
