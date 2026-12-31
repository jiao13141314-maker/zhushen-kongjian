import type { PixelActor } from "../types";
import { at, type Point } from "./pixel";

type Gear = "file" | "card" | "pistol" | "pair" | "wings" | "belt" | "wrap" | "wheel" | "ascender" | "button" | "";
export type Frame = {
  hip: Point; neck: Point; chin: Point;
  back: Point; front: Point; left: Point; right: Point;
  rearKnee?: Point; knee?: Point; elbow?: Point; rearElbow?: Point;
  equipment: Gear; flat: boolean; dive: boolean; blink: boolean; flinch: boolean;
  closed: boolean; hair: number; muzzle: number; swing: number;
};
const wave = [0, 1, 2, 2, 1, 0, -1, -2, -2, -1];
const clamp = (x: number) => Math.min(1, Math.max(0, x));
function ease(x: number, a: number, b: number) {
  const u = clamp((x - a) / (b - a));
  return u * u * (3 - 2 * u);
}
const round = Math.round;
const lerp = (a: number, b: number, t: number) => a + round((b - a) * t);
const pt = (x: number, y: number): Point => [round(x), round(y)];
// Heel, toe-off, flight and contact. Each entry gives the shoe and
// bent knee of one leg, plus the opposed arm swing.
const run = [
  [8, 0, 3, -5, -7], [4, 0, 3, -5, -6], [-2, 0, 1, -5, -2], [-7, 0, -1, -6, 4],
  [-10, -3, -2, -6, 8], [-10, -6, -1, -6, 10], [-7, -7, 2, -6, 9], [-1, -5, 5, -6, 5],
  [6, -3, 7, -6, 0], [10, -1, 6, -5, -5]
];
const walk = [
  [5, 0, 3, -5, -4], [3, 0, 2, -5, -3], [0, 0, 1, -5, -1], [-3, 0, -1, -5, 1],
  [-5, 0, -2, -5, 4], [-5, -1, -2, -6, 4], [-3, -3, 0, -6, 3], [1, -2, 3, -6, 1],
  [4, -1, 4, -5, 0], [6, 0, 4, -5, -3]
];
function lower(f: Frame) {
  f.hip = [-2, -6]; f.neck = [1, -16]; f.chin = [3, -15];
  f.front = [-8, 0]; f.back = [6, 0]; f.rearKnee = [6, -7]; f.knee = [0, -3];
  f.right = [5, -3]; f.left = [11, -7]; f.elbow = [-3, -7];
}

export function keyframe(a: PixelActor, name: string): Frame {
  const time = Math.max(0, a.tick), q = Math.floor(time * 12), u = round(clamp(a.phase) * 24) / 24;
  const beat = (name.charCodeAt(name.length - 1) + name.length * 5) % 31;
  const j = (q + beat * 3) % 10, flutter = wave[j];
  const breathe = Number((q + beat * 7) % 37 >= 21);
  const broad = name === "胖子" || name === "大孟" || name === "守卫";
  const dh = (name === "女警" || name === "胖子" || name === "马尔斯" ? 1 : name === "大师兄" || name === "大孟" ? -1 : 0) + breathe;
  const f: Frame = {
    hip: [0, -10], neck: [0, -21 + dh], chin: [1, -21 + dh], back: [4, 0], front: [-4, 0],
    left: [8, -11 + dh], right: [broad ? -9 : -7, -10 + dh],
    blink: (q + beat * 13) % 48 === 29, closed: false, flinch: false, hair: flutter > 1 ? 1 : 0,
    flat: false, dive: false, equipment: "", muzzle: 0, swing: 0
  };
  switch (a.pose) {
    case "walk": case "run": {
      const fast = a.pose === "run", cycle = fast ? run : walk;
      const i = (Math.floor(time * (fast ? 17 : 11)) + a.index * 2) % 10;
      const [x, y, k, h, s] = cycle[i], [xx, yy, kk, hh, ss] = cycle[(i + 5) % 10];
      const lift = (fast ? [1, 2, 1, 0, -1] : [0, 1, 0, -1, -1])[i % 5];
      const lead = fast ? 4 : 1;
      f.front = [x - 2, y]; f.back = [xx + 2, yy];
      f.knee = [k - 2, h]; f.rearKnee = [kk + 2, hh];
      f.hip = [0, -10 + lift]; f.neck = [lead, -20 + lift]; f.chin = [lead + 2, -20 + lift];
      f.right = [s - 2 + lead, -10 - round(Math.abs(s) * (fast ? .72 : .35)) + lift];
      f.left = [ss + 4 + lead, -11 - round(Math.abs(ss) * (fast ? .72 : .35)) + lift];
      f.elbow = [lead - 7 + round(s * .71), -13 + lift];
      f.rearElbow = [lead + 2 + round(ss * .76), -14 + lift];
      f.hair = (fast ? -4 : -2) + lift;
      break;
    }
    case "talk":
      f.chin = at(f.chin, flutter === 2 ? 1 : 0, flutter < 0 ? 0 : -1);
      f.right = [4, -14 + flutter]; f.elbow = [-5, -11];
      if (j < 5) f.left = [11, -17 + flutter];
      break;
    case "handover": case "inspect": {
      const read = a.pose === "inspect", reach = ease(u, .04, .62), give = ease(u, .7, 1);
      f.equipment = read ? "file" : "card";
      f.neck = [1, -20]; f.chin = [read ? 3 : 2, read ? (-19 + Number(flutter === 2)) : -21];
      f.right = read ? pt(5, -10 - 4 * reach) : pt(2 + 11 * reach, -12 - 4 * reach + give);
      f.left = read ? at(f.right, 8, -1) : pt(10, -14 + 4 * reach);
      f.elbow = read ? [-3, -10] : pt(-4 + 9 * reach, -10 - 3 * reach);
      break;
    }
    case "aim": case "shoot": {
      const fire = a.pose === "shoot", two = name === "大师兄", up = fire ? 1 : ease(u, 0, .48);
      const recoil = (when: number) => fire ? Math.max(0, 1 - Math.abs(u - when) * 7) : 0;
      const kick = recoil(8 / 24), second = two ? recoil(15 / 24) : 0;
      f.equipment = two ? "pair" : "pistol"; f.muzzle = kick > .68 ? 1 : second > .68 ? 2 : 0;
      f.back = [6, 0]; f.front = [-6, 0]; f.hip = [0, -9]; f.neck = pt(1 - 3 * (kick + second), -20);
      f.chin = at(f.neck, 1, 0);
      f.right = pt(6 + 5 * up - 3 * kick, -11 - 6 * up - 2 * kick + (two ? 3 : 0));
      f.elbow = pt(-3 + 5 * up - 3 * kick, -12 - 3 * up);
      f.left = two ? pt(11 + 5 * up - 3 * second, -15 - 6 * up - 3 * second) : at(f.right, 2, 1);
      f.swing = kick > .22 ? 1 : second > .22 ? 2 : 0;
      break;
    }
    case "cover": {
      lower(f);
      const peek = round(4 * Math.sin(Math.PI * ease(u, .46, .94)));
      f.neck = [0, -13 - peek]; f.chin = [2 + peek, -12 - peek]; f.left = [10, -10]; f.right = [4, -4];
      f.elbow = [-4, -5]; f.hair = 2;
      break;
    }
    case "glide": {
      const roll = round(flutter * .5);
      f.dive = true; f.hair = -3; f.equipment = "wings";
      f.hip = [-6, -12]; f.neck = [4, -15 + roll]; f.chin = [13, -13 + roll];
      f.front = [-16, -8]; f.back = [-18, -14]; f.knee = [-11, -10]; f.rearKnee = [-12, -13];
      f.left = [5, -29 + roll]; f.right = [7, -5 + roll]; f.elbow = [5, -8 + roll]; f.rearElbow = [4, -22 + roll]; break;
    }
    case "rappel": {
      f.hip = [-4, -10 + flutter]; f.neck = [-8, -20 + flutter]; f.chin = [-7, -21 + flutter];
      f.back = [7, -6 - flutter]; f.front = [5, -3 + flutter];
      f.knee = [2, -9]; f.rearKnee = [0, -11]; f.equipment = "ascender";
      f.left = [5, -24]; f.right = [5, -10 - flutter]; f.elbow = [-7, -10]; break;
    }
    case "drive": {
      f.hip = [-4, -8]; f.neck = [-4, -19]; f.chin = [-2, -19 + breathe];
      f.knee = [2, -7]; f.rearKnee = [5, -9]; f.front = [6, 0]; f.back = [9, -2];
      f.right = [5, -13 + flutter]; f.left = [12, -14 - flutter]; f.equipment = "wheel"; break;
    }
    case "tend": case "kneel": {
      lower(f); const aid = a.pose === "tend";
      if (aid) {
        const press = [0, 0, 1, 3, 4, 4, 2, 1][round(u * 24) % 8];
        f.equipment = "wrap"; f.chin = [5, -14 + round(press / 2)];
        f.neck = [3, -15 + round(press / 2)]; f.right = [10, -7 + press]; f.left = [13, -8 + press]; f.elbow = [1, -7];
      } else f.right = [-4, -3];
      break;
    }
    case "restrain": {
      const k = round(flutter * Math.sin(u * Math.PI));
      f.neck = [k, -19]; f.chin = [k + 2, -19 + k]; f.hip = [-1, -9];
      f.equipment = "belt"; f.right = [2 + k, -12 - k]; f.left = at(f.right, 4, -1);
      f.elbow = [-7, -12]; f.back = [6, 0]; f.front = [-6, 0]; break;
    }
    case "horror": {
      const shock = ease(u, 0, .22), knees = ease(u, .29, .83);
      if (knees > .55) lower(f);
      f.flinch = true; f.closed = knees > .56;
      f.neck = pt(-4 * shock + 7 * knees + flutter, -20 + 7 * knees);
      f.chin = at(f.neck, 1, round(knees));
      f.right = pt(-7 + f.chin[0], lerp(-10, f.chin[1] - 6, shock));
      f.left = pt(9 + f.chin[0], lerp(-10, f.chin[1] - 5, shock));
      f.elbow = at(f.neck, -11, 3); f.hair = -2; break;
    }
    case "use": {
      const extend = ease(u, 0, .33) - ease(u, .72, 1);
      f.equipment = "button"; f.right = pt(1 + 13 * extend, -12 - 5 * extend + 2 * Number(u > .4 && u < .7));
      f.elbow = pt(-3 + 7 * extend, -11 - 2 * extend); f.chin = [3, -20]; break;
    }
    case "hit": {
      const r = round(7 * (ease(u, 0, .21) - ease(u, .41, .94)));
      f.neck = [-r, -20 + round(r / 3)]; f.chin = at(f.neck, 1, 0); f.closed = r > 3;
      f.right = [1 - r, -14]; f.left = [9, -12 - r]; f.front = [-7, 0]; f.hair = round(r / 2); break;
    }
    case "fall": case "dead": {
      const d = a.pose === "dead" ? 1 : u;
      if (d < .32) {
        f.neck = [-round(10 * d), -20 + round(9 * d)]; f.chin = at(f.neck, 1, 0);
        f.right = [-9, -10]; f.left = [9, -17];
      } else if (d < .66) {
        lower(f); f.chin = pt(2 + (d - .32) * 17, -16 + (d - .32) * 18);
        f.neck = at(f.chin, -3, 0); f.right = [7, -3]; f.left = [12, -4];
      } else {
        const drop = round(5 * (1 - ease(d, .66, .94)));
        f.flat = true; f.chin = [8, -6 - drop]; f.neck = [6, -5 - drop];
        f.hip = [-4, -5]; f.front = [-14, 0]; f.back = [-17, -4];
        f.knee = [-9, -3]; f.rearKnee = [-10, -6]; f.right = [2, -3]; f.left = [17, -4];
        f.elbow = [-3, -3]; f.rearElbow = [13, -8]; f.hair = 0;
      }
      f.closed = true; break;
    }
    case "fight": {
      const wind = ease(u, 0, .28) - ease(u, .28, .45), hit = ease(u, .29, .48) - ease(u, .57, .89);
      f.hip = pt(-2 * wind + 2 * hit, -9);
      f.neck = pt(-3 * wind + 5 * hit, -20 + 2 * hit); f.chin = at(f.neck, 2, 0);
      f.front = [-7, 0]; f.back = [7, 0];
      f.right = pt(2 - 9 * wind + 17 * hit, -17 + 4 * wind - 2 * hit);
      f.elbow = pt(-7 - 3 * wind + 15 * hit, -12 - 5 * hit); f.left = pt(10 + 3 * wind, -19 + 5 * hit);
      f.hair = -round(5 * hit); break;
    }
    default:
      if (name === "马尔斯" || name === "哈珀") { f.right = [5, -14]; f.left = [-1, -17]; f.elbow = [-6, -12]; }
      if (name === "执行官" || name === "女警" || name === "李鸿瑞") f.right = [-1, -17 + breathe];
      if (name === "秘书" || name === "市长") { f.right = [2, -12]; f.left = [5, -13]; }
      if (name === "胖子") f.right = [-5, -12];
      if (name === "黑水仙") { f.right = [-5, -12]; f.elbow = [-10, -13]; f.chin = [2, -21 + dh]; }
      if (name === "老贺" || name === "埃德加") f.right = [1, -11];
      if (name === "深潜者") { f.neck = [1, -19]; f.chin = [4, -19 + round(flutter * .5)]; f.right = [-5, -8]; }
  }
  return f;
}
