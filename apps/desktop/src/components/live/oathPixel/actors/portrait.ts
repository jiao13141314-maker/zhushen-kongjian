import type { Look } from "./cast";
import { Pen, ink, ice, red, gold, milk, shade, navy, type Point } from "./pixel";

// The eyes and the mouth have separate cels. The cheek and ear are
// deliberately asymmetric so a mirrored sprite still looks three-quarter.
const face = [
  "....############....",
  "..##hbbbbbbbbbbb##..",
  ".#ahhhhhhhbbbbbbbh#.",
  ".#ahhhhhhhttttttth#.",
  "#ahhhhhhhtssssssst#.",
  "#bhhhhhhtssssssssst#",
  "#bhhhhhtsssssssssss#",
  "#bhhhhhtsssssffssfs#",
  "#bhhtbbtsssssssssss#",
  ".#htstbtsssssssssss#",
  ".#htttbtsssssssssst#",
  "..#htbttsssssssssst#",
  "...#h#tttsssssssst#.",
  "....###rtttssssst#..",
  ".......##rrttttt#...",
  ".........#######...."
];
const spikes = [
  ".....##..###..##....",
  "...##hh##llh##lh#...",
  "..#ahhhglhhhhhhhl#..",
  ".#agglhhllllhhhhhh#.",
  "..#lhhhggglhhhhhlhh#",
  ".#ahlgghhhhhhlhhhh##",
  "#ahhhhhhhlhh#hh#hh#.",
  ".#bhhhh#hh#t.#tt#...",
  "..#hhh#.#t..........",
  "....#h#.............",
];
const wave = [
  ".......########.....",
  "....###llllllll##...",
  "..##hlgggggllllll#..",
  ".#algglllllhhhhlll#.",
  ".#alllhhhhhhh#hhllh#",
  "#ahhlhhhlll#tt##hhh#",
  "#bhhhlllh#tt....###.",
  ".#hhhhhh#t..........",
  "..#bhhh#............",
  "....#hh#............",
];
const crop = [
  "......#########.....",
  "....##lggggggll##...",
  "...#agllllllllllh#..",
  "..#alhhhhhhhhhhhlh#.",
  "..#hlhhhh########h#.",
  ".#alhh###tttttttt#..",
  ".#hhhh#t............",
  "..#bhh#............."
];
const curls = [
  ".....###...###......",
  "...##ggg###gll##....",
  "..#aglllggglgglg##..",
  ".#allhllhllghlllhg#.",
  "#allgllhhlllhhlllhl#",
  ".#lllhhh#hhh##hh#h#.",
  "#alhlhh#t###tt##.#..",
  ".#lllh#t............",
  "..#hhh#............."
];

const hats = new Set(["女警", "守卫", "哈珀", "操作员", "看护员"]);
function cap(p: Pen, c: Look, x: number, y: number) {
  const guard = c.name === "守卫", port = c.name === "操作员", nurse = c.name === "看护员", chief = c.name === "哈珀";
  const { coat, seam, flash } = c;
  p.box(ink, x - 8, y - 16, 15, 2);
  p.box(ink, x - 10, y - 15, 19, 5);
  p.box(ink, x - 11, y - 13, 21, 4);
  p.box(seam, x - 10, y - 13, 19, 3);
  p.box(coat, x - 8, y - 14, 16, 3);
  p.box(coat, x - 6, y - 15, 12);
  p.box(ice, x - 9, y - 14, 2);
  p.box(flash, x - 6, y - 15, 7);
  p.box(flash, x - 9, y - 11, 18);
  if (nurse) {
    p.box(milk, x - 1, y - 14, 6, 4);
    p.box(seam, x + 1, y - 14, 2, 4);
    p.box(seam, x, y - 13, 4, 2);
    p.box(ice, x - 2, y - 4, 10, 3);
    p.box(milk, x - 2, y - 4, 10);
    p.box(seam, x - 1, y - 2, 7);
    p.box(ice, x - 6, y - 6, 3);
    p.box(ice, x - 4, y - 5, 3);
    return;
  }
  p.box(ink, x - 5, y - 10, 16, 2);
  p.box(seam, x - 3, y - 10, 12);
  if (port || guard) {
    p.box(flash, x, y - 15, 2, 5);
    p.box(ink, x - 11, y - 10, 6, 7);
    p.box(seam, x - 10, y - 9, 4, 5);
    p.box(coat, x - 10, y - 8, 3, 3);
    p.box(flash, x - 10, y - 9, 2);
    if (port) {
      p.box(ink, x - 8, y - 4, 5, 1); p.box(ink, x - 4, y - 4, 2, 2);
    } else {
      p.box(ink, x - 4, y - 8, 14, 5);
      p.box("#aca85b", x - 3, y - 7, 12, 2);
      p.box(milk, x - 2, y - 7, 4); p.box(gold, x + 5, y - 6, 3);
      p.box(shade, x - 3, y - 3, 10, 2); p.box(ink, x - 1, y - 2, 7, 2);
    }
    return;
  }
  if (!chief) for (let i = -7; i <= 7; i += 2)p.box(ink, x + i, y - 11);
  p.box(ink, x + 1, y - 14, 5, 4);
  p.box(chief ? gold : ice, x + 2, y - 13, 3, 2);
  p.box(milk, x + 3, y - 13);
  if (chief) {
    p.box(gold, x - 2, y - 12, 2); p.box(gold, x + 7, y - 12, 2);
    p.box(c.gloss, x - 2, y - 4, 5);
  }
}

export function locks(p: Pen, c: Look, [x, y]: Point, swing: number) {
  const { name: n, hair, lock, gloss } = c;
  if (n === "程诺") {
    p.box(ink, x - 10, y - 17, 8, 5); p.box(ink, x - 9, y - 18, 6, 7);
    p.box(hair, x - 9, y - 16, 6, 4); p.box(lock, x - 8, y - 17, 4, 2);
    p.box(gloss, x - 8, y - 17, 3); p.box(red, x - 9, y - 14, 7, 2);
  }
  if (n === "阿岚" || n === "黑水仙" || n === "女警") {
    const len = n === "黑水仙" ? 13 : n === "阿岚" ? 11 : 8;
    const x1 = x - 11 - Math.abs(swing);
    p.line(ink, [x - 7, y - 12], [x1, y - 9], 6);
    p.line(ink, [x1, y - 9], [x1 + swing, y - 13 + len], 5);
    p.line(hair, [x - 7, y - 12], [x1, y - 9], 4);
    p.line(hair, [x1, y - 9], [x1 + swing, y - 13 + len], 3);
    p.line(lock, [x1 - 1, y - 10], [x1 - 1 + swing, y - 15 + len], 1);
    p.box(gloss, x1 - 1, y - 11, 2);
    p.box(c.flash, x - 10, y - 13, 2, 4);
    p.box(milk, x - 10, y - 13, 2);
  }
  if (n === "秘书") {
    p.box(ink, x - 10, y - 10, 11, 10); p.box(hair, x - 9, y - 10, 9, 9);
    p.box(lock, x - 9, y - 7, 2, 5); p.box(gloss, x - 9, y - 8);
  }
}

export function portrait(p: Pen, c: Look, [x, y]: Point, closed: boolean, mouth: number, look: number, fear: boolean) {
  const { name: n, hair: h, lock: l, gloss: g, skin: s, cheek: t, low: r } = c;
  const colors = { "#": ink, h, l, g, a: ice, b: shade, s, t, r, f: milk };
  p.stamp(face, colors, x - 10, y - 16);
  const wild = n === "沈九" || n === "李鸿瑞" || n === "大师兄" || n === "威廉" || n === "旅客";
  const soft = n === "埃德加" || n === "拉里" || n === "胖子";
  if (n === "马尔斯") {
    p.box(t, x - 4, y - 14, 9, 7); p.box(s, x - 3, y - 14, 7, 7);
    p.box(s, x - 4, y - 11, 11, 5); p.box(milk, x - 2, y - 13, 4);
    p.box(g, x - 6, y - 12, 2, 4); p.box(g, x + 6, y - 12, 2, 3);
  } else if (n === "深潜者") {
    p.box(h, x - 7, y - 13, 14, 5); p.box(l, x - 7, y - 13, 13, 3);
    p.box(ink, x - 3, y - 18, 5, 4); p.box(g, x - 2, y - 17, 3, 5); p.box(l, x - 1, y - 17, 2, 3);
    for (let i = 0; i < 3; i++) {
      p.box(ink, x - 12 + i, y - 11 + 2 * i, 6, 3); p.box(l, x - 11 + i, y - 11 + 2 * i, 5, 2); p.box(g, x - 11 + i, y - 11 + 2 * i, 3);
    }
  } else if (!hats.has(n)) {
    const cel = wild ? spikes : soft ? curls : n === "大孟" || n === "黄亚健" || n === "老贺" ? crop : wave;
    p.stamp(cel, colors, x - 10, y - 16);
  }
  if (n === "老贺" || n === "黄亚健") {
    p.box(g, x - 6, y - 12, n === "老贺" ? 3 : 1, 4);
    p.box(l, x - 4, y - 11, 4);
    p.box(g, x + 6, y - 12, 1, 3);
  }
  if (n === "黑水仙" || n === "秘书" || n === "阿岚") {
    p.box(n === "秘书" ? gold : c.flash, x - 5, y - 10, 3);
    p.box(n === "秘书" ? gold : c.flash, x - 6, y - 9, 3);
    p.box(milk, x - 6, y - 5);
  }
  if (n === "李鸿瑞" || n === "胖子") {
    p.box(ink, x - 10, y - 12, 18, 2);
    if (n === "李鸿瑞") {
      for (const k of [-4, 3]) {
        p.box(ink, x + k, y - 14, 6, 5); p.box("#268195", x + k + 1, y - 13, 4, 3);
        p.box(ice, x + k + 1, y - 13, 3); p.box(milk, x + k + 1, y - 12);
      }
    } else {
      p.box(ink, x - 8, y - 16, 10, 2); p.box(ice, x - 7, y - 16, 7);
      p.box(ink, x - 10, y - 14, 3, 9);
      p.box(ink, x - 11, y - 10, 6, 7); p.box(navy, x - 10, y - 9, 4, 5);
      p.box(ice, x - 10, y - 8, 3, 3); p.box("#346398", x - 9, y - 7);
    }
  }
  if (n === "威廉" || n === "大师兄") {
    p.box(g, x + 1, y - 14, 3, 2); p.box(g, x + 3, y - 12, 3, 2); p.box(milk, x + 4, y - 11, 2);
  }
  if (n === "大孟" || n === "拉里" || n === "胖子" || n === "埃德加") {
    const beard = n === "大孟" ? r : l;
    p.box(beard, x - 3, y - 4, 2, 2); p.box(beard, x - 1, y - 2, 2);
    p.box(beard, x + 1, y - 2, 5, 2); p.box(beard, x + 6, y - 3, 1, 2);
    if (n !== "大孟") p.box(g, x + 2, y - 2, 3);
  }
  // Look, blink, surprise and speech animate independently of posture.
  const stern = n === "大师兄" || n === "马尔斯" || n === "哈珀" || n === "大孟" || n === "黄亚健";
  const glasses = ["沈九", "胖子", "老贺", "埃德加", "市长", "执行官"].includes(n);
  for (const k of [-2, 5]) {
    const ex = x + k, ey = y - 6;
    if (n === "深潜者") {
      p.box(ink, ex - 1, ey - 2, 5, 5); p.box(gold, ex, ey - 1, 3, 3);
      p.box(ink, ex + 1, ey - 1, 1, 3); p.box(milk, ex, ey - 1);
    } else if (closed) {
      p.box(ink, ex, ey + 1, 3);
    } else {
      p.box(ink, ex, ey - 1, 3); p.box(milk, ex, ey, 3, fear ? 3 : 2);
      p.box(ink, ex + 1 + look, ey, fear ? 1 : 2, 2);
      p.box("#665064", ex + 1 + look, ey + 1);
      if (!glasses) {
        p.box(stern ? h : r, ex, ey - (fear ? 4 : 3), 3);
        if (stern) p.box(h, ex + (k < 0 ? 2 : 0), ey - 2, 1, 2);
        if (n === "黑水仙" || n === "秘书" || n === "阿岚") p.box(h, ex - 1, ey - 2);
      }
    }
  }
  if (n === "马尔斯" || n === "老贺") p.box(h, x + 1, y - 4, 5);
  if (n === "黑水仙" || n === "阿岚" || n === "秘书") p.box("#ea7863", x - 3, y - 4, 2);
  if (glasses) {
    const rim = n === "市长" ? gold : n === "埃德加" || n === "老贺" ? navy : ink;
    p.box(rim, x - 6, y - 8, 16);
    for (const k of [-3, 4]) {
      p.box(n === "市长" ? "#efd19d" : "#b2c8ce", x + k + 1, y - 7, 4, 3);
      if (!closed) {
        p.box(milk, x + k + 1, y - 6, 3, 2);
        p.box(ink, x + k + 3 + look, y - 6, 1, 2);
      } else p.box(ink, x + k + 1, y - 5, 3);
      p.box(rim, x + k, y - 8, 1, 5); p.box(rim, x + k + 5, y - 8, 1, 5);
      p.box(rim, x + k, y - 4, 6); p.box(n === "市长" ? milk : ice, x + k + 1, y - 7);
    }
    if (n === "执行官") p.box(ink, x - 4, y - 9, 14);
    if (n === "沈九") p.box("#648da3", x - 5, y - 8, 5);
  }
  if (n !== "深潜者") p.box(t, x + 4, y - 5, 1, 1);
  if (mouth) {
    p.box("#65273b", x + 2, y - 3, 3, mouth); p.box("#ff987f", x + 3, y - 2);
    if (mouth === 2) p.box(milk, x + 2, y - 3, 2);
  } else p.box(n === "黑水仙" ? "#c8425f" : r, x + 2, y - 3, 3);
  if (hats.has(n)) cap(p, c, x, y);
}
