import { Pen, ink, shade, navy, steel, ice, red, milk, gold, at, type Point } from "./pixel";
import type { Frame } from "./poses";
import type { Look } from "./cast";

export function backGear(p: Pen, f: Frame, c: Look) {
  if (f.equipment === "wings") {
    const [x, y] = f.neck;
    for (let i = 0; i < 12; i++) {
      const length = 15 - i;
      for (const s of [-1, 1]) {
        const row = y + s * i;
        p.box(ink, x - length - 1, row, length + 3);
        p.box(c.seam, x - length, row, length + 1);
        p.box(c.coat, x - length + 1, row, 3);
        p.box(c.flash, x - length, row);
      }
    }
  } else if (f.equipment === "ascender") {
    const [x, y] = f.left;
    // Only the segment between the two grips belongs to the actor.
    p.line(ink, [x, y - 3], at(f.right, 0, 3), 3); p.line(gold, [x, y - 3], at(f.right, 0, 3));
    p.line(ink, at(f.hip, 0, 1), f.right, 4);
    p.line(steel, at(f.hip, 0, 1), f.right, 2);
    p.box(gold, x - 2, f.right[1] - 3, 4, 3);
  }
}

export function weapon(p: Pen, f: Frame, far: boolean) {
  const [x, y] = far ? f.left : f.right;
  const kick = f.swing === (far ? 2 : 1);
  const z = y - 3 - Number(kick);
  p.box(ink, x - 1, y - 3, 3, 6);
  p.box(ink, x - 2, z - 1, 10, 4);
  p.box(shade, x - 1, z + 1, 8, 1); p.box(steel, x - 1, z, 8);
  p.box(milk, x, z, 4); p.box(steel, x + 1, z + 1, 2, 2);
  p.box(ink, x + 5, z - 2, 2, 1); p.box(red, x + 5, z - 1);
  if (f.muzzle === (far ? 2 : 1)) {
    p.stamp(["..o...", "oooy.o", "yymmy.", "mwwmmy", "yymm..", ".oyoo.", "..o..."],
      { o: "#ff6326", y: gold, m: milk, w: "#ffffff" }, x + 8, z - 3);
  }
}

export function handProp(p: Pen, f: Frame) {
  const [x, y] = f.right;
  switch (f.equipment) {
    case "belt":
      p.box(ink, x - 2, y - 2, 8, 4); p.box("#996043", x - 2, y - 1, 8, 2); p.box(gold, x + 1, y - 1, 2, 2);
      break;
    case "file":
    case "card": {
      const card = f.equipment === "card";
      const left = x + 1, top = y - (card ? 3 : 6);
      const h = card ? 5 : 8;
      p.box(ink, left - 1, top - 1, 10, h + 2);
      p.box("#be935c", left, top, 8, h);
      p.box(milk, left, top, 8, h - 1);
      p.box(steel, left + 1, top + 1, 5);
      if (!card) p.box(steel, left + 1, top + 3, 3);
      p.box("#b33d42", left + 5, top + h - 3, 2, 2); p.box(milk, x + 1, y - 1);
      break;
    }
    case "wrap":
      p.box(ink, x - 1, y - 1, 8, 4); p.box(milk, x, y, 6, 2); p.box(ice, x + 4, y, 2);
      break;
    case "wheel":
      p.stamp(["...#####..", "..#ssstt#.", ".#s#####s#", ".#s..#..t#", ".#t##s##t#", ".#t.sss.t#", "..##.t.##.", "...#####.."],
        { "#": ink, s: steel, t: navy }, 4, -17);
      break;
  }
}

export function proneHead(p: Pen, c: Look, [x, y]: Point) {
  const hat = ["守卫", "女警", "哈珀", "看护员", "操作员"].includes(c.name);
  p.stamp([
    "....##########...",
    "..##lgggllllll##.",
    ".#alhhhhhhhhllhh#",
    "#ahhhttthhhhhhhl#",
    "#bhhhtssthhhhhhl#",
    "#bhhtssssthhhhlh#",
    "#bhttsssstthhhlh#",
    ".#ttss##ssttthhb#",
    ".#tsssssssstthb#.",
    "..#tsrrsssthtth#.",
    "...#ttttttttth#..",
    "....##########..."
  ], { "#": ink, a: ice, b: shade, g: hat ? c.flash : c.gloss, h: hat ? c.coat : c.hair, l: hat ? c.seam : c.lock, t: c.cheek, s: c.skin, r: c.low }, x - 4, y - 6);
  if (c.name === "沈九" || c.name === "埃德加" || c.name === "老贺" || c.name === "执行官") {
    p.box(ink, x + 1, y - 2, 5, 1); p.box(ink, x + 4, y - 2, 1, 6); p.box(ice, x + 3, y - 1);
  }
}
