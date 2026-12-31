import type { Look } from "./cast";
import type { Frame } from "./poses";
import { Pen, ink, navy, ice, steel, shade, milk, red, gold, mid, at, type Point } from "./pixel";

export function leg(p: Pen, f: Frame, far: boolean, c: Look) {
  const flat = f.flat || f.dive;
  const shoe = far ? f.back : f.front;
  const [x, y] = shoe;
  const ankle = at(shoe, flat ? 1 : -1, -3);
  const hip = at(f.hip, far ? 2 : -2, flat ? 0 : -1);
  const knee = (far ? f.rearKnee : f.knee) ?? mid(hip, ankle, 1, 0);
  const edge = far ? shade : navy;
  const lit = far ? "#39496c" : "#546583";
  p.line(ink, hip, knee, 6); p.line(ink, knee, ankle, 5);
  p.line(edge, hip, knee, 4); p.line(edge, knee, ankle, 3);
  p.line(lit, at(hip, 1, 0), at(knee, 1, 0));
  if (!far) p.line("#313960", at(knee, -1, 0), at(ankle, -1, 0), 2);
  p.box(lit, knee[0] - 1, knee[1], 3);
  p.box(ink, x - 3, y - 4, 5, 4);
  p.box(ink, x - 2, y - 3, 6, 3);
  p.box(far ? shade : "#4d3946", x - 2, y - 3, 4, 2);
  p.box(far ? steel : "#b67959", x + 1, y - 2, 2);
  p.box(far ? navy : steel, x - 2, y - 2, 2);
  if (!far) p.box(c.flash, x - 1, y - 3, 2);
}

export function coat(p: Pen, f: Frame, c: Look) {
  const { name: n, seam: s, coat: b, flash: l } = c;
  const [x, y] = f.neck, [hx, hy] = f.hip;
  const broad = n === "胖子" || n === "大孟" || n === "守卫";
  const w = broad ? 8 : 6;
  if (f.flat || f.dive) {
    p.line(ink, f.hip, at(f.neck, 1, 0), 10);
    p.line(s, f.hip, at(f.neck, 1, 0), 8);
    p.line(b, at(f.hip, 0, -2), at(f.neck, 1, -2), 4);
    p.box(ink, hx - 3, hy - 5, 2, 9); p.box(l, hx - 2, hy - 4, 1, 2);
    p.box(l, x - 3, y - 4, 2, 5);
    p.line(ink, [x, y], at(f.chin, -1, -2), 6);
    p.line(s, [x, y], at(f.chin, -1, -2), 4);
    return;
  }
  // The base of the skull moves ahead of the shoulder line on a stride.
  // Bridge both centres before painting the lower edge of the face.
  const nape = at(f.chin, -1, -2);
  p.line(ink, [x, y + 2], nape, 8);
  p.line(s, [x, y + 2], nape, 6);
  p.line(c.low, [x + 2, y], nape, 4);
  p.box(b, x - 4, y, 10, 2); p.box(l, x - 3, y, 8);
  p.box(s, x - 6, y + 1, 5, 3);
  // Upper body is drawn in individual rows. The chest can lead the
  // pelvis by several pixels while the belt follows the planted foot.
  for (let i = 0; i <= hy - y; i++) {
    const u = i / (hy - y), center = x + Math.round((hx - x) * u);
    const r = w - Number(i === 0 || i === hy - y);
    p.box(ink, center - r - 1, y + i, r * 2 + 2);
    p.box(s, center - r, y + i, 2 * r);
    p.box(b, center - 2, y + i, r + 1);
    if (i < 4) p.box(l, center + r - 2, y + i);
  }
  p.box(ink, hx - w, hy - 1, 2 * w, 2); p.box(steel, hx, hy - 1, 3); p.box(milk, hx + 1, hy - 1);
  p.box(ink, hx - w, hy - 3, 4, 4); p.box(s, hx - w + 1, hy - 2, 2, 2);
  p.box(ice, hx - w + 1, hy - 3);
  const a = x + 2, d = y + 2;
  const suit = ["马尔斯", "黄亚健", "市长", "执行官", "埃德加", "威廉", "老贺"].includes(n);
  if (suit) {
    p.box(n === "威廉" || n === "老贺" ? navy : milk, a - 2, d, 5, 4);
    p.box(n === "市长" ? gold : n === "埃德加" ? s : red, a, d + 1, 2, 5);
    p.box(s, a - 4, d, 2, 3); p.box(s, a - 3, d + 2, 2, 2); p.box(s, a - 2, d + 4, 2, 2);
    p.box(s, a + 2, d + 3, 2, 2);
    p.box(l, a - 4, d, 1, 2); p.box(l, a - 3, d + 2);
    if (n === "马尔斯") { p.box(ink, a - 1, d, 4, 2); p.box(red, a - 4, d + 2, 2, 2); p.box("#ff9286", a - 4, d + 2); }
    if (n === "市长") { p.box(gold, a - 1, d + 4, 4, 3); p.box(ice, a, d + 5, 2); }
    if (n === "威廉") { p.box("#971d3e", a - 3, d, 6, 2); p.box(milk, a, d + 1); }
    if (n === "执行官" || n === "埃德加") {
      p.box(ice, a - 4, d + 2, 3, 4); p.box(milk, a - 4, d + 3, 3, 2); p.box(navy, a - 3, d + 3);
      if (n === "埃德加") { p.box(s, hx - 5, hy - 1, 10, 4); p.box(b, hx - 2, hy - 1, 7, 3); p.box(navy, hx + 1, hy - 1, 1, 3); }
    }
    if (n === "黄亚健") p.box(gold, a + 3, d + 2, 2, 1);
    if (n === "老贺") {
      p.line("#503137", [a + 3, d], [hx - 5, hy - 1], 2);
      p.box(ink, hx - 6, hy - 4, 8, 6); p.box("#88452f", hx - 5, hy - 3, 6, 4);
      p.box("#e09558", hx - 5, hy - 3, 6); p.box(gold, hx - 3, hy - 2, 2, 2);
    }
  } else if (n === "黑水仙" || n === "胖子") {
    p.box(ink, a - 4, d, 7, 5);
    for (let k = 0; k < 3; k++)p.box(milk, a - 3 + k * 2, d + 1, 1, 3);
    p.box("#ff5c8d", a + 3, d, 2, 2); p.box(l, a - 5, d + 6, 8);
  } else if (n === "拉里" || n === "秘书") {
    for (let i = 0; i < 3; i++)p.box(n === "秘书" ? s : l, a - 5, d + 1 + 2 * i, 9);
    if (n === "秘书") { p.box("#a32747", a - 2, d, 4, 2); p.box(red, a, d + 1, 1, 3); }
    else p.box(s, a - 1, d, 2, 7);
  } else if (n === "阿岚" || n === "程诺" || n === "看护员") {
    const cross = n === "看护员" ? s : milk;
    p.box(cross, a - 1, d, 2, 6); p.box(cross, a - 3, d + 2, 6, 2);
    p.box(l, hx - w + 1, hy - 3, 2 * w - 2, 1);
    if (n === "程诺") { p.box(l, x - 4, d, 1, 5); p.box(l, x + 5, d, 1, 5); }
  } else if (n === "女警" || n === "哈珀" || n === "守卫" || n === "操作员" || n === "深潜者") {
    p.box(s, a - 5, d, 9, 6); p.box(l, a - 5, d, 9);
    if (n === "女警") {
      for (const k of [-4, 2]) {
        p.box(ink, a + k, d + 2, 3, 4); p.box(ink, a + k, d, 1, 2); p.box(k < 0 ? red : "#68beff", a + k, d + 3, 2);
      }
    } else if (n === "哈珀") {
      p.box(gold, a - 3, d + 2, 3, 2); p.box(gold, a - 2, d + 4); p.box(l, a + 1, d + 2, 3);
    } else for (let i = 0; i < 3; i++)p.box(ink, a - 4 + 3 * i, d + 2, 2, 4);
  } else {
    p.box(ink, a - 1, d, 1, 6); p.box(l, a, d, 1, 5);
    if (n === "沈九" || n === "大师兄") {
      p.box("#a62c28", x - 6, y + 1, 13, 3); p.box(n === "沈九" ? "#ff9a35" : red, x - 5, y + 1, 12, 2);
      p.box(n === "沈九" ? gold : "#ff8b53", x - 1, y + 2, 6);
      p.box(n === "沈九" ? "#f35f26" : ink, hx - 3, hy - 5, 3, 4);
    }
    if (n === "大孟") {
      p.box(l, x - 6, d, 12, 2); p.box(s, x + 3, d + 2, 3, 4); p.box(l, x + 3, d + 2, 3);
      p.box(red, x - 2, d + 2, 3, 2); p.box(gold, x - 2, d + 2, 2);
    }
    if (n === "李鸿瑞") {
      p.box(milk, x - 5, d - 1, 11, 2);
      for (const k of [-3, 4]) { p.box(s, x + k, d + 1, 2, 5); p.box(gold, x + k, d + 3, 2); }
    }
  }
}

export function behind(p: Pen, f: Frame, c: Look) {
  const [x, y] = f.neck;
  if (!f.flat && (c.name === "沈九" || c.name === "大师兄")) {
    const end: Point = [x - 11 + f.hair, y + 5 + f.hair];
    const tip = at(end, -3, 2 - f.hair);
    p.line(ink, [x - 3, y + 1], end, 5); p.line(ink, end, tip, 4);
    p.line("#bf3425", [x - 3, y + 1], end, 3); p.line(red, end, tip, 2);
    p.line(c.flash, [x - 3, y], end);
  }
  if ((c.name === "大孟" || c.name === "李鸿瑞" || c.name === "阿岚") && !f.flat && !f.dive) {
    p.box(ink, x - 10, y + 1, 8, 10); p.box(c.seam, x - 9, y + 2, 6, 8);
    p.box(c.flash, x - 9, y + 3, 6, 1); p.box(c.coat, x - 9, y + 5, 3, 4);
  }
}

export function arm(p: Pen, f: Frame, c: Look, far: boolean) {
  const hand = far ? f.left : f.right;
  const shoulder = at(f.neck, f.dive ? 0 : far ? 4 : -5, f.flat ? 0 : f.dive ? far ? -2 : 2 : 3);
  const elbow = (far ? f.rearElbow : f.elbow) ?? mid(shoulder, hand, far ? 1 : -2, 1);
  p.line(ink, shoulder, elbow, 6); p.line(ink, elbow, hand, 5);
  p.line(far ? c.seam : c.coat, shoulder, elbow, 4);
  p.line(c.seam, elbow, hand, 3);
  p.box(far ? c.coat : c.flash, shoulder[0] - 2, shoulder[1] - 2, 4);
  if (!far) {
    p.box(ice, shoulder[0] - 2, shoulder[1] - 1);
    p.box(c.seam, shoulder[0] - 2, shoulder[1], 1, 2);
    p.box(c.seam, elbow[0] - 2, elbow[1] - 1, 3, 1);
    if (c.name === "阿岚") {
      p.box(milk, shoulder[0] - 2, shoulder[1] + 1, 4); p.box(milk, shoulder[0] - 1, shoulder[1], 1, 3);
    }
    if (c.name === "程诺") {
      p.box(c.flash, shoulder[0] - 2, shoulder[1] + 1, 4);
    }
    if (c.name === "守卫" || c.name === "大师兄") {
      p.box(steel, shoulder[0] - 2, shoulder[1], 3);
    }
    p.box(c.coat, elbow[0] - 1, elbow[1], 2);
    const cuff = mid(elbow, hand);
    p.box(c.flash, cuff[0] - 1, cuff[1], 3);
  }
}
export function fingers(p: Pen, c: Look, [x, y]: Point, open: boolean) {
  const glove = c.name === "大师兄" || c.name === "守卫" || c.name === "大孟";
  const color = glove ? steel : c.skin, shadow = glove ? navy : c.cheek;
  p.box(ink, x - 2, y - 2, 5, 4); p.box(ink, x - 1, y + 2, 3);
  p.box(shadow, x - 1, y - 1, 3, 3); p.box(color, x - 1, y - 1, 3);
  p.box(color, x - 1, y, 1, 2); p.box(color, x + 1, y);
  p.box(glove ? ice : milk, x - 1, y - 1);
  if (open) {
    p.box(ink, x + 2, y - 2, 3, 3); p.box(color, x + 1, y - 1, 3);
    p.box(shadow, x, y + 1, 2);
  } else { p.box(ink, x + 1, y + 1); p.box(shadow, x, y + 1); }
}
