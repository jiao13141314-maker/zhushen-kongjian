import type { Bone } from "three";
import type { Skin } from "./mesh";
import type { Outfit } from "./costume";
import { oathHair } from "./oathHair";

const ink = 0x111424, gold = 0xffbe54, ivory = 0xfff7df;
export function portrait(box: Skin["box"], o: Outfit, head: Bone, jaw: Bone,
  lids: Bone, skin: number, shadow: number) {
  const { kit, hair, shine, light, dark, glasses, tail } = o;
  const ghost = kit === "double", chief = kit === "chief" || ghost, cap = kit === "guard";
  const old = kit === "senior", big = kit === "heavy";
  // Hollow temples, a stepped chin and visible ears keep a profile at 45°.
  box(head, shadow, 0, -.71, -.35, 14.7, 10.8, 11.85);
  box(head, skin, 0, -.6, .67, 14.4, 9.5, 12.15);
  box(head, skin, 0, -5, .95, 12, 2.35, 10.94);
  box(head, shadow, 0, -6.12, .53, 9, .88, 9.85);
  for (const s of [-1, 1]) {
    box(head, skin, s * 7.35, -1, .55, 2.15, 3.85, 3.15);
    box(head, shadow, s * 7.87, -1, .92, 1.35, 2.02, 1.78);
    if (ghost) {
      box(head, ink, s * 3.41, .1, 6.83, 4.08, 2.64, .58);
      box(head, 0xc0fffa, s * 3.41, .06, 7.2, 1.45, 1.45, .3, 3.4);
      box(head, 0x618186, s * 4.12, -2.15, 6.79, .96, 3.6, .49);
      box(head, hair, s * 3.55, 2.15, 6.85, 3.82, .81, .58);
      continue;
    }
    const x = s * 3.56;
    box(head, ivory, x, -.04, 6.81, 3, 2.51, .4);
    box(head, ink, x - .26 * s, .057, 7.09, 2.12, 3.17, .38);
    box(head, ivory, x - .5, .86, 7.33, .99, .95, .18, 1.58);
    box(lids, skin, x, 0, 7.48, 3.29, 3.61, .2);
    box(lids, ink, x, -.81, 7.68, 3.03, .63, .21);
    box(head, hair, x, 2.25, 6.88, 3.51, chief || big ? 1.06 : .76, .58);
    if (big || chief) box(head, hair, x - 1.46 * s, 1.67, 6.9, 1.27, .84, .57);
    if (tail || cap) box(head, 0xf18770, s * 5.33, -1.86, 6.84, 2.17, .88, .48);
    if (tail) box(head, hair, x + s * 1.49, 1.34, 7.22, 1.5, .67, .42);
    if (big || old) {
      box(head, shadow, s * 4.45, -4.54, 6.6, 2.41, 1.22, .48);
      box(head, shadow, s * 2.74, -5.44, 6.5, 2.27, 1.12, .35);
    }
  }
  if (old) {
    box(head, hair, 0, -2.34, 6.9, 5.96, .84, .47);
    box(head, shine, -1.24, -2.36, 7.21, 2.2, .72, .23);
  }
  box(jaw, ghost ? 0x1f2537 : 0x793640, 0, 0, 6.86, ghost ? 3.7 : 2.45, ghost ? .84 : .77, .47);
  if (o.role === "市长" || o.role === "老贺") {
    const gold = o.role === "老贺" ? 0x593e38 : 0xffbe54;
    box(head, gold, 0, .34, 7.93, 3.63, .75, .69);
    for (const s of [-1, 1]) {
      for (const k of [-1, 1]) {
        box(head, gold, s * 3.65, .12 + k * 2.11, 8.09, 4.53, .68, .67);
        box(head, gold, s * 3.65 + 2.32 * k, .11, 8.08, .66, 3.57, .61);
      }
      box(head, gold, s * 7.2, 1.02, 4.65, .8, .74, 7.03);
    }
  } else if (glasses) {
    box(head, ink, 0, 1.88, 7.72, 15.6, .88, .67);
    box(head, ink, 0, .39, 7.75, 1.8, .8, .44);
    for (const s of [-1, 1]) {
      box(head, ink, s * 3.56, -1.82, 7.78, 6.5, .76, .66);
      for (const x of [.74, 6.5]) box(head, ink, s * x, .05, 7.73, .74, 4, .67);
      box(head, ink, s * 7.5, 1.04, 4, 1.1, .9, 7.9);
      box(head, 0xa9f2ff, s * 3.63 - 1.37, .97, 8.14, 1.52, .7, .4, 1.3);
    }
  }

  // Asymmetric stepped locks and colored rim pixels are legible from above.
  box(head, hair, 0, .98, -4.63, 15.57, 10.48, 5.51);
  box(head, hair, 0, 4.9, -.19, 16.55, 4.83, 14.46);
  for (const s of [-1, 1]) {
    box(head, hair, s * 7.19, 2.34, -.53, 2.46, 6.4, 10.71);
    box(head, hair, s * 7.1, 1.14, 4.84, 1.6, tail ? 6.41 : 4.23, 2.83);
    box(head, old || chief ? shine : hair, s * 7.77, 1.01, -2.59, 1.04, 4.12, 4.45);
  }
  if (o.role) return oathHair(box, o, head, skin);
  if (cap || chief) {
    const rim = chief && !ghost ? gold : light;
    box(head, ink, 0, 6.4, -.25, 18.42, 2.83, 15.59);
    box(head, dark, 0, 8.2, -.43, chief ? 19.14 : 17.44, 2.71, 15);
    box(head, chief ? 0x3e5675 : 0x4b7598, 0, 9.46, -.59, 15.35, .81, 12.21);
    box(head, rim, 0, 6.36, -.04, 18.68, .77, 15.91);
    box(head, ink, 0, 5.13, 7.34, 15, .97, 5.16);
    box(head, dark, 0, 5.41, 8.37, 12.63, .75, 3.92);
    box(head, rim, 0, 7.79, 7.89, chief ? 3.48 : 2.45, 2.97, .78, 1.28);
    box(head, ivory, -.22, 8.26, 8.38, 1.08, 1.41, .27, 1.8);
    if (chief) {
      box(head, 0x334964, 0, 9.97, -.49, 11.54, .58, 11.32);
      for (const s of [-1, 1]) box(head, rim, s * 3.55, 7.62, 7.53, 2.18, .79, .7);
    } else {
      box(head, light, 0, 9.93, 0, 1.9, .73, 2.04);
      box(head, 0x41688b, 0, 9.88, -.02, .77, .32, 11);
    }
  } else if (big || old) {
    box(head, hair, 0, 7.08, -.13, 15, 2, 12.6);
    box(head, shine, -1, 7.98, -2, 11.5, .66, 5.1);
    for (const s of [-1, 1]) {
      box(head, shine, s * 7.89, 4.82, -.74, 1.24, 1.36, 8.2);
      box(head, hair, s * 5.64, 2.56, 6.88, 3.77, 2.06, 1.53);
    }
    if (old) {
      box(head, shine, 1.75, 7.78, 4.26, 9.3, 1.45, 4.6);
      box(head, 0xb3ad9e, 6, 5.73, 6.34, 3.6, 3.3, 2.64);
      box(head, hair, -3.61, 8.01, .1, 6.15, 1.75, 9.2);
    } else {
      box(head, 0x24314b, 0, 7.85, .04, 12.41, .99, 8.32);
      box(head, shine, -4.68, 8.46, 2.42, 3.9, .72, 2.38);
    }
  } else {
    box(head, hair, -.35, 7.25, -.65, 14.7, 2.2, 12.8);
    for (let i = 0; i < 5; i++) {
      const x = (i - 2) * 3.08, y = [2.52, 3.77, 1.91, 3.29, 3.83][i];
      box(head, hair, x, 4.49 + y * .24, 6.55, 3.38, 9.16 - y, 2.92);
    }
    box(head, shine, -4.21, 7.96, 2.72, 5.59, 1.27, 4.11);
    box(head, shine, .43, 8.13, .61, 4.73, 1.35, 4.35);
    box(head, hair, 3.15, 8.28, -3.67, 6.61, 2.46, 6.19);
    box(head, shine, 4.38, 9.54, -3.24, 3.35, .65, 4.09);
    box(head, hair, -3.92, 8.33, -3.13, 4.17, 2.04, 3.37);
    if (tail) {
      box(head, light, -6.66, 4.71, 7.97, 1.1, 3.44, .77);
      box(head, light, -4.81, 5.49, 7.96, 1.1, 3.46, .74);
      box(head, hair, 0, 5.99, -7.48, 7.9, 6.93, 5.87);
      box(head, light, 0, 5.14, -9.81, 6.18, 4.97, 2.67);
    } else {
      box(head, hair, -6.3, 5.63, 2.98, 6.71, 4.1, 6.23);
      box(head, shine, -7.73, 7.51, 2.44, 3.18, .89, 3.72);
      box(head, hair, .41, 8.9, 3.38, 4.26, 3.32, 3.35);
    }
  }
}
