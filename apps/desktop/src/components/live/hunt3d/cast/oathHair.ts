import type { Bone } from "three";
import type { Skin } from "./mesh";
import type { Outfit } from "./costume";

const ink = 0x131929, gold = 0xffca52, ice = 0xb8eeeb;
export function oathHair(box: Skin["box"], o: Outfit, h: Bone, skin: number) {
  const { role: r, hair, shine, coat, dark, light } = o;
  const sides = [-1, 1];
  if (r === "程诺") {
    box(h, hair, 0, 7.17, -.9, 14.77, 2.67, 12.53);
    box(h, shine, 4.37, 7.72, .59, 3.46, 1.93, 9.57);
    box(h, hair, -2.11, 5.12, 6.32, 9.47, 3.92, 3.48);
    box(h, hair, -4.87, 3.53, 6.26, 3.88, 3.91, 3.56);
    box(h, coat, .04, 7.53, -6.25, 8.98, 2.54, 7.26);
    box(h, hair, .16, 9.81, -6.33, 8.42, 4.24, 7.86);
    box(h, shine, .31, 11.86, -6.18, 6.21, .93, 5.73);
    for (const s of sides) box(h, light, 7.16 * s, -1.64, 3.47, 1.54, 1.76, 1.64);
    return;
  }
  if (r === "老贺") {
    for (const s of sides) {
      box(h, hair, 3.71 * s, 7.31, -.67, 7.14, 2.26, 11.5);
      box(h, shine, 6.86 * s, 6.11, .66, 3.26, 4.81, 10.18);
      box(h, shine, 7.91 * s, 2.42, 3.17, 1.16, 4.29, 4.91);
      box(h, hair, 3.67 * s, 5.47, 6.1, 5.17, 2.34, 3.17);
    }
    box(h, hair, 0, -2.28, 6.87, 5.41, .86, .72);
    return;
  }
  const tech = r === "胖子", scoped = r === "黑水仙", pilot = r === "李鸿瑞", medic = r === "看护员";
  const armored = r === "守卫", operator = r === "操作员", officer = r === "女警", harper = r === "哈珀";
  if (armored || operator || officer || harper || medic) {
    const brim = armored ? 0x262e34 : operator ? 0xe2a93e : dark;
    const crown = armored ? 0x59604c : operator ? 0xebba4d : medic ? 0x81cabe : coat;
    const band = harper ? gold : light;
    box(h, brim, 0, 5.69, -.51, 18.71, 4.21, 15.86);
    box(h, crown, 0, 7.78, -.57, harper ? 19.67 : 17.56, 3.22, 15.44);
    box(h, crown, 0, 9.51, -.46, 14.46, 1.23, 12.34);
    box(h, band, 0, 5.94, -.45, 18.78, .99, 16.45);
    if (medic) {
      box(h, ice, 0, 6.51, 7.77, 7.62, 3.86, .74);
      box(h, 0x246761, 0, 6.51, 8.29, 4.78, 1.45, .44);
      for (const s of sides) box(h, ice, s * 7.79, -.19, -.41, 1.49, 1.52, 14.42);
      box(h, 0xcaf1ec, 0, -3.88, 6.74, 12.09, 4.19, 1.58);
      box(h, 0x68a599, 0, -3.49, 7.63, 8.69, .71, .31);
    } else if (armored || operator) {
      box(h, brim, 0, 4.62, 6.85, 16.37, 1.83, 4.65);
      box(h, band, 0, 9.97, -.52, 3.03, 1.49, 13.51);
      for (const s of sides) {
        box(h, ink, s * 8.81, 1.53, .04, 2.99, 7.84, 7.13);
        box(h, brim, s * 9.69, 1.26, .19, 1.83, 5.89, 5.27);
      }
      if (armored) {
        box(h, ink, 0, .83, 7.66, 16.44, 5.25, 1.87);
        box(h, 0x959e62, 0, .91, 8.73, 13.81, 2.37, .54);
        box(h, 0xeed677, -3.39, 1.26, 9.07, 4.87, 1.12, .45);
        box(h, ink, 0, -3.73, 6.65, 11.71, 4.47, 2);
      } else {
        box(h, ink, -8.82, -.08, 4.89, 1.12, 1.62, 8.21);
        box(h, ink, -6.29, -.53, 8.62, 5.28, 1.45, 1.42);
      }
    } else {
      box(h, ink, 0, 4.07, 7.41, 15.72, 1.46, 5.33);
      box(h, band, 0, 7.19, 7.88, 3.89, 3.41, .66);
      if (officer) {
        for (let k = -3; k <= 3; k++) box(h, ice, k * 2.3, 6.85 + Math.abs(k % 2), 7.98, 2.08, 1.48, .49);
        box(h, hair, .73, 5, -8.12, 6.47, 6.69, 4.17);
      } else {
        for (const s of sides) box(h, gold, s * 4.41, 7.17, 7.68, 3.23, .93, .9);
        box(h, shine, 0, -2.17, 7.1, 6.42, 1.32, .45);
        box(h, shine, 0, -5.91, 6.49, 5.6, 1.42, .85);
      }
    }
    return;
  }

  if (r === "深潜者") {
    // The uniform survives the change. A fin and gills alter the silhouette.
    box(h, 0x318785, 0, 7.02, -1.02, 14.4, 3.27, 12.87);
    for (let i = 0; i < 4; i++)box(h, light, 0, 8.41, -5.4 + 3 * i, 2.32, 4.31 - i * .87, 3.03);
    for (const s of sides) {
      box(h, 0x277d81, s * 8.47, 1.38, -2.5, 4.47, 5.14, 7.61);
      box(h, light, s * 10.3, 2.21, -4.45, 2.25, 4.37, 5.9);
      for (let i = 0; i < 3; i++)box(h, dark, s * 8.61, 1.27 - i * 1.52, 2.7, 2.85, .89, 2.57);
      box(h, ink, s * 4.91, .62, 7.56, 4.71, 4.51, 1.66);
      box(h, 0xf9db47, s * 5, .71, 8.65, 2.86, 3.26, .65, 1.62);
      box(h, ink, s * 5, .62, 9.11, .85, 2.62, .65);
    }
    box(h, 0x447777, 0, -3.93, 7.26, 11.8, 3.41, 1.93);
    box(h, ink, 0, -3.55, 8.32, 7.96, .91, .55);
    return;
  }
  if (r === "马尔斯") {
    // A receding fringe and a white streak at each temple.
    box(h, skin, 0, 5.38, 1.96, 11.66, 4.67, 11.16);
    box(h, hair, 0, 7.67, -4.34, 14.84, 2.44, 5.97);
    for (const s of sides) {
      box(h, hair, 6.19 * s, 6.47, .04, 3.69, 2.97, 10.35);
      box(h, shine, 7.95 * s, 2.51, 1.75, 1.61, 3.71, 6.84);
      box(h, ink, 2.76 * s, 1.68, 7.42, 2.36, .96, .61);
      box(h, hair, 1.46 * s, -2.29, 7.11, 2.91, 1.03, .78);
    }
    return;
  }

  box(h, hair, -.27, 7.46, -.82, 14.83, 2.74, 12.82);
  if (tech || pilot) {
    for (let n = 0; n < 4; n++) {
      box(h, n % 2 ? shine : hair, 4.91 - 3.45 * n, 8.17, 1.48, 3.94, 2.32 + n % 2, 8.31);
      box(h, hair, 4.76 - 3.42 * n, 4.73, 6.74, 3.56, 3.81 + n % 2, 2.49);
    }
    if (tech) {
      box(h, ink, 0, 9.58, -1.86, 17.33, 1.73, 3.21);
      box(h, light, 0, 10.47, -1.89, 15.17, .66, 1.2);
      for (const s of sides) {
        box(h, ink, 8.39 * s, 4.97, -1.86, 1.76, 9.58, 3.13);
        box(h, ink, 8.63 * s, 1.07, -.22, 3.62, 7.35, 7.32);
        box(h, light, 9.98 * s, 1.16, -.03, 1.58, 4.41, 4.41);
        box(h, hair, 4.67 * s, -4.88, 6.42, 3.58, 2.51, .95);
      }
      box(h, hair, 0, -5.75, 6.78, 8.64, 1.89, .69);
    } else {
      box(h, dark, 0, 5.96, 0, 17.2, 2.62, 15.44);
      for (const s of sides) {
        box(h, ink, 4.09 * s, 6.79, 7.46, 7.61, 4.89, 3.14);
        box(h, 0x2b909b, 4.09 * s, 6.92, 9.1, 5.47, 3.17, .88);
        box(h, ice, 4.09 * s - 1, 7.54, 9.63, 2.65, 1.04, .53, 1.3);
      }
      box(h, gold, 0, 6.85, 8.27, 2.32, 1.41, 1.46);
    }
  } else if (scoped || r === "秘书") {
    for (const s of sides) box(h, hair, s * 7.2, .65, -.48, 3.12, 12.41, 12.65);
    for (let i = 0; i < 4; i++) {
      box(h, i === 0 ? shine : hair, -5.21 + 3.16 * i, 6.87, -.23, 3.58, 5.51 - i * .39, 13.68);
      box(h, hair, -5 + 3.14 * i, 4.78, 6.83, 3.58, 5.76 - i * 1.3, 2.65);
    }
    if (scoped) {
      box(h, hair, .78, 6.27, -7.66, 8.47, 7.32, 5.95);
      box(h, light, .91, 5.48, -9.94, 6.15, 4.28, 3.74);
      for (const s of sides) box(h, light, 7.81 * s, -2.31, 5.1, .96, 2.37, 1.25);
      box(h, light, 5.65, 5.99, 7.22, 3.51, .83, 1.01);
    } else {
      box(h, hair, 0, -3.47, -4.87, 16.42, 5.79, 6.06);
      box(h, gold, -6.24, 3.93, 8.34, 2.72, 1.14, .63);
    }
  } else if (r === "埃德加" || r === "拉里") {
    const lab = r === "埃德加";
    for (let i = 0; i < 4; i++) {
      const x = 5.38 - i * 3.55;
      box(h, i % 2 ? shine : hair, x, 8.03, -2.8 + i, 4.21, 3.18 + i % 2, 8.32);
      box(h, hair, x, 4.96, 6.66, 3.81, 4.68 - i % 2, 2.69);
      box(h, shine, x, 6.26, 5.25, 3.92, 3.42, 3.51);
    }
    for (const s of sides) {
      box(h, hair, 7.72 * s, 4.36, -1.3, 3.73, 6.12, 10.32);
      box(h, shine, 8.21 * s, 2.35, 3.21, 2.35, 6.72, 4.77);
      box(h, hair, s * 4.81, -4.92, 6.39, 3.44, 2.42, .8);
    }
    box(h, lab ? shine : hair, 0, -5.97, 6.51, 6.4, 2.28, .94);
  } else {
    // Parted hair, quiff or shaved sides put the main read on top.
    const gun = r === "大师兄", brother = r === "威廉", palace = r === "市长";
    for (let i = 0; i < 3; i++) {
      const x = 3.26 - i * 3.7;
      box(h, i === 2 && palace ? shine : hair, x, 8.36 - i * .36, -.18, 4.32, 3.55, 12.35);
      box(h, shine, x - 1.26, 9.91 - i * .36, gun ? 3.19 : -1.23, 1.49, 1.18, gun ? 5.17 : 9.41);
    }
    if (gun) {
      box(h, hair, 3.29, 8.66, 4.77, 7.19, 4.42, 5.82);
      box(h, 0xb29c91, 4.86, 9.57, 5.22, 1.91, 3.59, 5.86);
      for (const s of sides) {
        box(h, hair, 2.91 * s, 1.87, 7.28, 3.79, 1.27, .49);
        box(h, shine, 8.22 * s, 3.26, -.59, .83, 1.42, 10.58);
      }
    } else if (brother) {
      box(h, shine, -5.24, 5.58, 6.31, 3.43, 5.37, 3.64);
      box(h, shine, -5.26, 9.63, 1.18, 3.41, 1.64, 10.73);
    } else if (r === "执行官") {
      box(h, hair, 3.1, 4.63, 6.79, 5.04, 4.36, 2.52);
      box(h, ink, 0, 2, 7.97, 16.53, 1.39, 1.06);
    } else if (r === "黄亚健") {
      box(h, shine, 0, 7.62, -4.11, 16, 1.07, 4.42);
      box(h, hair, 0, 5.51, 6.91, 13.85, 3.16, 2.08);
    }
  }
}
