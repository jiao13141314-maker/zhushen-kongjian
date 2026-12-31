import { portrait } from "./portrait";
import { oathDress, oathUniform } from "./oath";
import type { Bone } from "three";
import type { Skin } from "./mesh";

type Kit = "scout" | "heavy" | "medic" | "guard" | "chief" | "senior" | "double" | "traveller" | "oath";
function dye(kit: Kit, coat: number, dark: number, light: number, hair: number, shine: number,
  width = 1, height = 1, tail = false, glasses = false) {
  return { kit, coat, dark, light, hair, shine, width, height, tail, glasses };
}
export type Outfit = ReturnType<typeof dye> & { role?: string };
const named: Record<string, Outfit> = {
  沈九: dye("scout", 0xd46a26, 0x71332b, 0xffc44e, 0x31202b, 0x92553a, .97, 1, false, true),
  大孟: dye("heavy", 0x367dd2, 0x1d386a, 0x86d7ff, 0x151e30, 0x455b79, 1.13, 1.044),
  阿岚: dye("medic", 0x219682, 0x124955, 0x86f5c6, 0x202137, 0x52627c, .95, .98, true),
  小康: dye("guard", 0x345b7a, 0x18283e, 0x84d7f8, 0x151f2f, 0x364864, .98),
  韩队长: dye("chief", 0x28415c, 0x18263a, 0xf8c954, 0x222738, 0x747a8a, 1.06, 1.02),
  小军: dye("double", 0x374654, 0x1b2636, 0x94bcbb, 0x222738, 0x707789, 1.06, 1.02),
  老刘: dye("senior", 0x488479, 0x284e4b, 0xedf19e, 0x393139, 0xb7b0a1, 1.08, .98),
};
const standIns = [
  dye("traveller", 0x9359c1, 0x472d68, 0xe8c3ff, 0x372739, 0x9e6885),
  dye("traveller", 0xc1455f, 0x622541, 0xffb894, 0x432730, 0xa85447, 1, .98, true),
  dye("traveller", 0x3e70a2, 0x27375b, 0x99edff, 0xab874e, 0xfcdca0, 1.012, 1.015, false, true),
  dye("traveller", 0x688c4e, 0x2c3b32, 0xd9f193, 0x382d39, 0x9c6658, 1.04),
  dye("traveller", 0x6e7c91, 0x343d5b, 0xfad69a, 0x9b9eaa, 0xdce3ef, .98),
  dye("traveller", 0xc37554, 0x66303d, 0xffdeae, 0x542730, 0xb96d4d, 1.015, .985, true),
];
export function dress(name: string, kind: string, index: number) {
  const guest = oathDress(name);
  if (guest) return guest;
  // The mirror initially copies a living person's uniform exactly.
  if (name === "韩军") return named.小军;
  if (Object.prototype.hasOwnProperty.call(named, name)) return named[name];
  if (kind === "ghost") return named.小军;
  return standIns[Math.abs(Math.trunc(index)) % standIns.length] ?? standIns[0];
}

export type Bones = {
  hip: Bone; chest: Bone; head: Bone; trim: Bone; jaw: Bone; lids: Bone;
  limbs: { sign: number; arm: Bone; fore: Bone; hand: Bone; thigh: Bone; shin: Bone; foot: Bone }[];
};
const ink = 0x111427, cream = 0xfff3cc;
export function outfitModel({ box }: Skin, o: Outfit, bones: Bones) {
  const { hip, chest, head, jaw, lids, trim, limbs } = bones;
  const { kit, coat, dark, light, hair, shine, width: w } = o;
  const ghost = kit === "double";
  const fish = o.role === "深潜者", officer = o.role === "女警";
  const skin = fish ? 0x70b9a9 : officer ? 0xc4805b : ghost ? 0xb5d5c8 : kit === "heavy" ? 0xeaa173 : 0xffc994;
  const shadow = fish ? 0x36676d : officer ? 0x84443b : ghost ? 0x557d85 : 0xb3604c;
  const pants = ghost ? 0x263144 : 0x293045;
  const uniform = kit === "guard" || kit === "chief" || ghost;
  box(hip, pants, 0, 0, 0, 11 * w, 5, 7.5);
  box(chest, dark, 0, 5, 0, 12 * w, 12, 8.5);
  box(chest, coat, 0, 8.9, 0, 13 * w, 8, 9);
  box(chest, ink, 0, 1, 0, 12.6 * w, 2.1, 9);
  box(chest, light, 0, 1, 4.6, 2.5, 1.5, .7);
  box(chest, shadow, 0, 14, 0, 6, 4, 6);
  box(chest, light, 0, 12.5, 0, 12 * w, 1.6, 9.6);

  for (const { sign: s, arm, fore, hand, thigh, shin, foot } of limbs) {
    box(arm, coat, 0, -3.85, 0, 5.35, 10.4, 6);
    box(arm, light, 0, -1, 0, 5.6, 1.4, 6.3);
    box(fore, dark, 0, -4, 0, 5, 9.4, 5.2);
    box(fore, light, 0, -6.6, 0, 5.1, 1.2, 5.4);
    const glove = kit === "senior" ? 0xffbd42 : kit === "heavy" ? 0x1d293e : skin;
    box(hand, glove, 0, 0, 0, 4.55, 4.6, 4.95);
    box(hand, kit === "senior" ? 0xe77321 : shadow, -s * 1.91, .61, .25, 1.62, 2.79, 2.54);
    if (kit === "heavy") {
      box(arm, dark, 0, -.18, 0, 6.69, 4.87, 7.41);
      box(arm, light, 0, .83, 0, 6.77, 1.39, 7.5);
      box(fore, 0x1c2a44, 0, -3.51, 0, 5.73, 5.44, 6.48);
    }
    if (ghost) {
      box(fore, coat, 0, -5.7, .01, 5.28, 2, 5.47);
      box(fore, dark, s * 1.66, -7.54, 1.66, 1.45, 2.42, 1.67);
      box(fore, 0x49696c, -s * .68, -6.42, 2.29, 1.52, 3.95, 1.16);
      box(hand, shadow, s * 1.43, -.21, 1.29, .78, 3.92, 2.89);
    }
    box(thigh, pants, 0, -4.15, 0, 5.4, 10, 6.2);
    box(shin, 0x1e2439, 0, -4.2, 0, 5, 10, 5.4);
    box(shin, ink, 0, -6.5, 0, 5.5, 5, 6.15);
    if (ghost) {
      box(shin, 0x162333, 0, -4.15, 0, 5.83, 1.58, 6.32);
      box(shin, shadow, 0, -7.77, 0, 4.43, 4.46, 4.51);
      box(foot, skin, 0, -1, 1.03, 4.94, 4, 7.82);
      box(foot, shadow, 0, -2.6, 1.18, 5.03, .8, 7.92);
      for (let k = 0; k < 3; k++) box(foot, skin, (k - 1) * 1.74 * s, -1.8, 5.18 - .36 * k, 1.58, 2.4, 1.54);
      continue;
    }
    if (kit === "guard" && s === 1) {
      box(foot, 0xc2bfab, 0, -1.04, 1.21, 5.23, 3.92, 8.49);
      box(foot, 0x6b7279, 0, -1.13, 4.57, 5.24, 3.69, 1.92);
      continue;
    }
    box(foot, ink, 0, -2.25, 1.5, 5.9, 1.5, 9);
    box(foot, 0x473744, 0, -.15, 1.4, 5.6, 2.9, 8.65);
    box(foot, 0x816254, 0, 1, .3, 5, 1, 4);
  }

  portrait(box, o, head, jaw, lids, skin, shadow);
  if (o.role) return oathUniform(box, o, bones);

  box(chest, dark, 0, 7.4, 4.66, 2.8, 9.9, .77);
  box(chest, light, 0, 6.96, 5.11, .47, 9, .4);
  for (const s of [-1, 1]) {
    box(chest, dark, 3.47 * s, 7.32, 4.64, 3.76, 3.42, .7);
    box(chest, coat, 3.47 * s, 8.29, 5.1, 3.79, 1.48, .72);
    box(chest, light, 3.47 * s, 8.2, 5.56, 1.07, .69, .38);
    box(chest, dark, s * 5.86 * w, 1.01, .21, 2.38, 3.3, 5.61);
  }
  if (kit === "scout") {
    box(chest, 0xaf3223, 0, 12.33, -.22, 14.31, 3.78, 10.62);
    box(chest, 0xff8426, 0, 13.3, .04, 14.54, 2.43, 10.51);
    box(chest, 0xffd266, 0, 12.74, .14, 14.67, .81, 10.68);
    box(chest, 0xd44422, -2.41, 10.68, 5.32, 6.25, 2.5, 1.85);
    box(chest, 0xfb6b21, -3.4, 9.71, 6.3, 3.8, 1.91, .44);
    box(trim, 0xc63722, 0, -5.94, 0, 4.51, 13.61, 1.72);
    box(trim, 0xff871c, .94, -6.45, -.9, 3.51, 11.48, 1.2);
    box(trim, light, .56, -10.59, -1.1, 4.59, 1.26, 1.29);
    box(trim, 0xda4528, 1.37, -12.58, 0, 2.2, 2.96, 1.5);
    for (let i = 0; i < 6; i++) box(chest, 0x4d2b2b, 4.96 - i * 1.31, 10.73 - 1.67 * i, 5.73, 2.24, 2.55, .61);
    box(chest, light, 2.36, 7.14, 6.22, 2.66, 2.19, .54);
    box(chest, 0x65382d, -2.77, 2.05, 5.85, 6.01, 4.61, 2.06);
    box(chest, 0xb9682d, -2.78, 3.24, 6.97, 6.25, 2.22, .53);
    box(chest, light, -2.78, 2.15, 7.37, 1.36, 1.62, .44);
  } else if (kit === "heavy") {
    box(chest, dark, 0, 7.14, 5.1, 10.87, 10.18, 1.48);
    for (const s of [-1, 1]) {
      box(chest, coat, s * 3.53, 7.15, 5.94, 4.71, 9.8, 1.57);
      box(chest, light, s * 3.64, 9.53, 6.89, 4.31, 1.6, .6);
      box(chest, 0x183462, s * 5.68, 9.43, 6.99, 1.46, 6.37, .86);
    }
    box(chest, 0xf55821, -2.68, 10.21, 7.27, 3.03, 2.66, .58);
    box(chest, 0xffb245, -2.68, 10.68, 7.62, 2.88, .78, .42);
    box(chest, 0x192848, 0, 8.47, -5.04, 12.1, 11.23, 3.83);
    box(chest, coat, 0, 8.43, -6.39, 10.73, 8.96, 3.61);
    box(chest, light, 0, 10.83, -8.42, 10.29, 2.07, .67);
    box(chest, 0xff792f, 0, 4.26, -8.33, 4.32, 1.68, .58);
  } else if (kit === "medic" || o.tail) {
    box(trim, hair, 0, -4.95, 0, 5.98, 11.6, 5.52);
    box(trim, hair, 1.34, -10.16, -.45, 4.95, 5.38, 4.03);
    box(trim, shine, -1.59, -5.39, -2.66, 1.59, 6.89, 1.08);
    box(trim, light, 0, 0, 0, 6.19, 2.06, 5.64);
    box(chest, cream, 0, 12.26, 5, 6.53, 2.8, 1.33);
    box(chest, light, 0, 2.74, 0, 12.56, 1.24, 9.48);
    box(chest, dark, 0, 6.36, -5.08, 10.78, 8.72, 2.33);
    if (kit === "medic") {
      for (const s of [-1, 1]) {
        const b = limbs[s === 1 ? 1 : 0].arm;
        box(b, dark, 0, -3.78, 0, 5.58, 4.04, 6.27);
        box(b, cream, s * 2.85, -3.78, 0, .71, 1.4, 4.25);
        box(b, cream, s * 2.86, -3.78, 0, .72, 4.38, 1.39);
      }
      for (const s of [-1, 1]) {
        const x = s > 0 ? 3.59 : 0, y = s > 0 ? 8.61 : 6.28, z = s > 0 ? 5.79 : -6.5;
        box(chest, cream, x, y, z, 1.6, 5.09, .52);
        box(chest, cream, x, y, z, 4.98, 1.58, .54);
      }
    }
  } else if (uniform) {
    if (!ghost) {
      box(chest, ink, -4.36, 9.3, 5.65, 3.35, 5.66, 2.46);
      box(chest, ink, -5.44, 14.03, 5.72, .66, 6.33, .74);
      box(chest, 0x86fa9d, -4.53, 10.51, 7.04, 1.79, .85, .57, 2);
    }
    box(chest, light, 3.31, 9.52, 5.96, 3.6, 1.51, .43);
    box(chest, 0x192939, 0, 8, -4.83, 10.77, 6, 1.36);
    for (const s of [-1, 1]) {
      const a = limbs[s === 1 ? 1 : 0].arm;
      box(a, dark, 0, 1.19, .05, 4.54, 1.34, 5.67);
      box(a, light, 0, 1.83, .01, 1.49, .78, 5.38);
      box(chest, light, 2.52 * s, 8.22, -5.59, 3.61, 1.8, .66);
    }
    if (ghost) {
      box(chest, dark, -1.36, 8.03, 5.91, 3.26, 7.46, 1.55);
      box(chest, 0x233541, 1.71, 4.28, 5.52, 1.28, 6.96, 1.41);
      box(chest, 0x517379, -2.42, 3.13, 5.86, 1.56, 5.16, 1.29);
      box(trim, 0x203342, -3.26, -2.64, 0, 4.51, 9.9, 1);
      box(trim, 0x31515b, .74, -1.24, 0, 3.52, 8, 1);
    }
    if (kit === "chief") {
      for (const s of [-1, 1]) {
        box(chest, 0xb77826, s * 1.98, 1.05, 5.31, .67, 4.17, .61);
        box(chest, cream, s * 1.98, -.16, 5.84, 2.88, 3.61, .67);
        box(chest, 0x4985a9, s * 1.98, .37, 6.28, 2.55, 1.3, .41);
      }
    }
  } else if (kit === "senior") {
    box(chest, 0x224842, 0, 4.35, 5.33, 10.61, 14.02, 1.89);
    box(chest, coat, 0, 4.94, 6.3, 9.19, 4.26, .54);
    box(chest, light, 0, 9.14, 6.43, 10.07, 1.84, .54);
    box(chest, light, 0, 9.21, -4.89, 12.86, 1.76, .91);
    box(chest, 0xeee5be, 3.71, 4.62, 6.74, 2.96, 5.27, .51);
    for (const s of [-1, 1]) box(chest, 0x25443e, s * 3.22, 11.93, 0, 1.73, 3.73, 10.75);
  }
}
