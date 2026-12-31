// 《誓约之血》 · SimonNisk, CC BY-NC-SA 4.0.
// Original voxel costumes for the local non-commercial adaptation.
// https://creativecommons.org/licenses/by-nc-sa/4.0/
import type { Outfit, Bones } from "./costume";
import type { Skin } from "./mesh";

type Oath = Outfit & { role: string };
function look(role: string, coat: number, dark: number, light: number, hair: number, shine: number,
  width = 1, height = 1, glasses = false, tail = false): Oath {
  return { kit: "oath", role, coat, dark, light, hair, shine, width, height, glasses, tail };
}

const oath = [
  look("程诺", 0xdf4033, 0x252c4b, 0xf4ff9b, 0x321e2b, 0xaa5742, .96, .997),
  look("老贺", 0xa07742, 0x4d3b37, 0xf3d194, 0x46434a, 0xb0a598, 1.021, 1.002, true),
  look("李鸿瑞", 0xc2582d, 0x603037, 0xffdb79, 0x221b2a, 0x79514b, 1.02, 1.01),
  look("马尔斯", 0x55243a, 0x27182b, 0xe6bd84, 0x372738, 0x897068, 1.035, .955),
  look("胖子", 0x356d8f, 0x1d3055, 0x6de4df, 0x6f3825, 0xda8150, 1.245, .96, true),
  look("黑水仙", 0x412957, 0x241d3a, 0xeaa5f4, 0x451d48, 0x98588b, .93, 1.01, false, true),
  look("大师兄", 0x343948, 0x161a2a, 0xe36446, 0x291e2c, 0x9c6e52, 1.08, 1.046),
  look("黄亚健", 0x466b69, 0x193c41, 0xdabe81, 0x1a2229, 0x3b484d, .955, .984),
  look("拉里", 0x945a47, 0x572f35, 0xffc98a, 0xb58548, 0xffde9d, 1.035, .999),
  look("执行官", 0x557697, 0x303956, 0x9bd6f2, 0x704730, 0xc68852, .922, .97, true),
  look("埃德加", 0xd1ddd7, 0x6d8294, 0xc0f9ed, 0x88919f, 0xe5f1ed, 1.014, .965, true),
  look("市长", 0x383d78, 0x241e45, 0xffd057, 0x624537, 0xd7a865, 1.047, .985, true),
  look("女警", 0x3366a0, 0x1b2e52, 0xb4ddfa, 0x1c1d2b, 0x484461, .963, .912, false, true),
  look("秘书", 0xf3e3d1, 0x533354, 0xf0a995, 0x792b36, 0xd66156, .943, .975),
  look("威廉", 0x422237, 0x1a1726, 0xcf7967, 0x353348, 0xadadbe, 1.01, 1.044),
  look("守卫", 0x465241, 0x212e33, 0xcebf8d, 0x20212a, 0x7a865a, 1.118, 1.016),
  look("看护员", 0x54a19c, 0x205665, 0xd7f1d2, 0x5f362d, 0xaa7264, .958, .957),
  look("哈珀", 0x243757, 0x161e34, 0xf1c15c, 0x73778b, 0xcfd0cb, 1.085, 1.019),
  look("操作员", 0xc28d36, 0x69432a, 0xffdc73, 0x372838, 0xc78749, 1.02, .994),
  look("深潜者", 0x215662, 0x17283e, 0x64e6be, 0x246766, 0x85d7ab, 1.033, .963),
];
const names = new Map(oath.map(o => [o.role, o]));
const aliases: Record<string, string> = {
  "马尔斯·贝鲁奇": "马尔斯", "托尼·黄": "黄亚健", "里昂·斯威克": "大师兄",
  "凯文·威尔逊": "胖子", "艾妮·斯塔罗福斯": "黑水仙", "拉里·科什罗尔": "拉里",
  "首席执行官": "执行官", "埃德加·沙格": "埃德加", "市长秘书": "秘书",
  "威廉·沙格": "威廉", "哈珀局长": "哈珀", "马多里克·哈珀": "哈珀", "深潜者警官": "深潜者",
};
// Only a revealed name determines a look. No hidden role, personal
// knowledge or upcoming transformation can alter a civilian's portrait.
export function oathDress(name: string) {
  const key = name.trim().replace(/^(守卫|看护员|操作员|深潜者)[ ·#]?[甲乙丙丁一二三四五六0-9]+$/u, "$1");
  return names.get(key) ?? names.get(aliases[key]);
}

const ink = 0x111829, paper = 0xffedd4, ruby = 0xd53439, brass = 0xffc452;
type Paint = Skin["box"];

export function oathUniform(box: Paint, o: Outfit, b: Bones) {
  const { chest: c, limbs, trim } = b;
  const { role: r, coat, dark, light, width: w } = o;
  const pair = [-1, 1];
  if (r === "程诺") {
    box(c, dark, 0, 5.26, .05, 12.46, 7.64, 9.33);
    box(c, coat, 0, 9.41, .13, 12.75, 5.16, 9.78);
    for (const s of pair) {
      box(c, light, 0, 4.03, 5.05 * s, 12.55, 1.65, .69);
      box(c, light, 4.27 * s, 9, 0, 1.61, 8.17, 10.44);
      box(c, paper, 0, 9.39, s * 5.33, 5.35, 1.73, .61);
      box(c, paper, 0, 9.39, s * 5.33, 1.73, 5.35, .63);
    }
    for (const a of limbs) box(a.arm, light, 0, -5.51, 0, 5.61, 1.89, 6.17);
    return;
  }
  if (r === "老贺") {
    box(c, 0x354545, 0, 7.62, 4.67, 6.47, 9.12, .53);
    for (const s of pair) box(c, light, s * 3.78, 10.74, 5.07, 2.77, 5.47, .84);
    box(c, 0xb78c5e, 0, 2.34, -4.47, 12.56, 12.23, 1.12);
    for (let i = 0; i < 7; i++) {
      box(c, dark, 5.64 - 1.96 * i, 12.58 - 1.73 * i, 5.66, 2.42, 2.55, .78);
      box(c, dark, 5.64 - 1.96 * i, 12.58 - 1.73 * i, -5.26, 2.42, 2.55, .68);
    }
    box(c, 0x583125, -4.52, 2.34, 5.75, 7.62, 5.93, 2.69);
    box(c, 0x955332, -4.47, 3.72, 7.21, 7.72, 2.9, .61);
    box(c, brass, -4.52, 2.32, 7.67, 1.73, 1.66, .64);
    return;
  }
  const suit = r === "马尔斯" || r === "黄亚健" || r === "市长" || r === "威廉" || r === "执行官" || r === "埃德加";
  if (suit) {
    const lapel = r === "埃德加" ? 0xf2f7e8 : dark;
    const tie = r === "执行官" ? 0x418d9b : r === "威廉" ? 0xc4bcd4 : r === "埃德加" ? 0x266568 : ruby;
    box(c, r === "威廉" || r === "埃德加" ? ink : paper, 0, 8.7, 4.76, 8, 8, .81);
    box(c, tie, 0, 8.58, 5.38, 1.63, 7.43, .68);
    box(c, tie, 0, 11.71, 5.5, 2.57, 2.32, .61);
    for (const s of pair) {
      box(c, lapel, s * 4.69, 10.86, 5.17, 3.74, 4.86, 1.1);
      box(c, lapel, s * 3.21, 7.8, 5.19, 3.42, 3.66, 1.23);
      box(c, lapel, s * 2.04, 5.28, 5.28, 2.89, 2.37, 1.15);
      box(c, coat, s * 3.21 * w, 2.15, 4.71, 6.15 * w, 5.61, 1.08);
    }
    box(c, light, 0, 2.92, 5.61, 1.28, 1.34, .74);
    box(c, light, 0, 12.26, -4.77, 6.13, 1.71, .47);
    if (r === "马尔斯") {
      for (const s of pair) box(c, ink, 1.39 * s, 11.56, 6.04, 2.74, 2.08, .78);
      box(c, ruby, -4.63, 9.1, 6.16, 2.61, 2.67, 1.3);
      box(c, 0xff7964, -5.07, 9.71, 6.93, 1.19, 1.22, .4);
    } else if (r === "执行官" || r === "埃德加") {
      box(c, 0x97cccf, 4, 8.35, 6, 3.48, 3.71, .71);
      box(c, paper, 4, 8.94, 6.45, 3.54, 1.82, .4);
      box(c, dark, 3.47, 8.91, 6.76, 1.02, 1.41, .42);
      if (r === "埃德加") {
        box(c, coat, 0, 3, -4.32, 12.44, 13.45, 1.83);
        box(c, 0xc8d6cd, 0, 2.24, 5.16, 12.51, 6.76, 1.23);
        for (const s of pair) box(c, 0xf4f1d8, s * 4.21, 2.42, 5.96, 3.66, 2.96, .51);
      }
    } else if (r === "市长") {
      for (const s of pair) for (let i = 0; i < 3; i++)
        box(c, brass, s * (5.33 - 1.77 * i), 11.92 - 1.93 * i, 6.12, 1.88, 2.12, .64);
      box(c, brass, 0, 6.71, 6.41, 3.49, 3.7, 1.13);
      box(c, 0x3584a2, 0, 6.75, 7.07, 1.98, 1.89, .57);
    } else if (r === "威廉") {
      box(c, 0x862b4d, 0, 12, -4.11, 15, 5.15, 2.61);
      box(c, 0xcc3e59, 0, 10, 6.01, 2.73, 2.62, .69);
    } else {
      box(c, brass, -4.86, 9, 6.42, 1.85, 1.85, .69);
      box(c, light, 3.82, 7.18, 6, 3.39, 1.1, .57);
    }
    return;
  }
  if (r === "拉里" || r === "秘书") {
    const stripes = r === "秘书";
    box(c, coat, 0, 6.44, .01, 12.67 * w, 12.02, 9.51);
    for (const s of pair) {
      for (let k = 0; k < 3; k++)box(c, stripes ? 0x79557d : 0xf1a976, 0, 3.25 + 3.02 * k, s * 4.86, 12.63 * w, stripes ? .87 : .54, .43);
      if (!stripes) box(c, dark, 3.61 * s, 6.39, 4.96, .86, 11.82, .53);
      box(c, stripes ? dark : 0xf1bf81, s * 1.67, 11.95, 5.06, 3.13, 2.11, .92);
    }
    if (stripes) {
      box(c, 0xae4156, 0, 10.93, 5.38, 3.19, 2.4, .84);
      box(c, 0xd0605d, 1.75, 8.63, 5.3, 1.79, 3.43, .65);
    } else box(c, dark, 0, 9.88, 5.27, 2.17, 5.4, .48);
    return;
  }
  const tech = r === "胖子", sniper = r === "黑水仙", duel = r === "大师兄", medic = r === "看护员";
  if (tech || sniper || duel || r === "李鸿瑞") {
    if (tech) {
      box(c, coat, 0, 5.32, .12, 16.28, 9.41, 11.42);
      box(c, dark, 0, 3.64, 6.02, 10.42, 3.61, .82);
      box(c, 0x517a94, 0, 4.77, 6.54, 8.61, 1.44, .4);
      box(c, dark, 0, 10.6, -5.3, 14.69, 6.46, 4.68);
      box(c, 0x5688ad, 0, 12, -6.56, 12.74, 3.27, 2.93);
    }
    if (sniper || tech) {
      // Matching little piano-key patches, legible from both sides.
      for (const s of pair) {
        const z = tech ? (s === 1 ? 6.12 : -6.04) : 5.28 * s;
        const y = tech ? 7.42 : 8.09;
        box(c, ink, 0, y, z, 7.91, 3.81, .7);
        for (let n = -1; n <= 1; n++) box(c, paper, n * 2.07, y, z + .48 * s, 1.57, 2.21, .38);
        box(c, 0xff7982, 3.57, y + 1.73, z + .48 * s, 1.23, 1.27, .51);
      }
    }
    if (sniper) {
      box(trim, o.hair, .57, -4.63, 0, 6.88, 11.32, 5.98);
      box(trim, o.shine, -.91, -6.3, -2.82, 1.71, 7.44, 1.11);
      box(trim, o.hair, 1.63, -11, -.45, 5.27, 6.59, 4.05);
      box(trim, light, 0, .05, 0, 6.82, 2.14, 6.14);
    }
    if (duel || r === "李鸿瑞") {
      for (const s of pair) {
        box(c, duel ? 0x8b4939 : 0x5b392d, 3.78 * s, 8.73, .05, 2.61, 9.34, 10.45);
        box(c, duel ? 0xcec6a4 : brass, 3.78 * s, 7.67, 5.58, 2.68, 1.73, .66);
        if (duel) {
          box(c, ink, s * 6.42, 1.84, .66, 3.75, 6.57, 5.83);
          box(c, 0x98b5c6, s * 6.46, 5.14, .78, 2.68, 1.66, 3.06);
        }
      }
      if (duel) {
        box(c, ruby, 0, 12.06, 0, 14.05, 2.91, 10.69);
        box(trim, 0xa3242d, 0, -3.34, .1, 4.53, 8.04, 1.57);
        box(trim, ruby, -1.17, -7.02, 0, 2.54, 2.07, 1);
      } else {
        box(c, 0xf0d8b6, 0, 12.86, 0, 14.28, 2.97, 10.67);
        box(c, 0xad3f27, 0, 7.48, -5.72, 9.25, 8.96, 3.41);
        box(c, light, 0, 8.59, -7.69, 7.44, 1.67, .7);
      }
    }
    return;
  }

  // Port, laboratory and police crew have different shoulder and back markings.
  const guard = r === "守卫", operator = r === "操作员", police = r === "女警";
  const vest = medic ? 0xd1eee3 : guard ? 0x303838 : operator ? 0x4e5357 : dark;
  box(c, vest, 0, 7.18, 0, 12.44 * w, 10.23, 10.39);
  for (const s of pair) {
    const arm = limbs[s === 1 ? 1 : 0].arm;
    box(arm, dark, 0, .29, .11, 6.36, 3.22, 6.79);
    box(arm, light, 0, 1.64, .14, 4.27, 1.09, 5.97);
    box(c, light, 0, guard ? 8.57 : 9.52, s * 5.34, 11.42, operator ? 1.82 : .99, .63);
    if (medic) {
      box(c, 0x20746c, 0, 6.88, s * 5.57, 2.22, 6.45, .62);
      box(c, 0x20746c, 0, 6.88, s * 5.55, 6.45, 2.22, .63);
    } else if (police) {
      box(c, ink, s * 4.48, 8.92, 6, 3.04, 5.16, 1.9);
      box(c, ink, s * 5.44, 12.68, 6, .57, 3.74, .81);
      box(c, light, s * 4.38, 10.05, 7.14, 1.86, .81, .47);
      box(c, s === 1 ? 0x4fc6ff : 0xff4253, s * 1.75, 5.03, 5.91, 3.42, 1.66, .81, 2.6);
    } else {
      box(c, r === "哈珀" ? brass : coat, s * 3.47, 7.09, 5.79, 4.58, 2.8, .85);
      if (guard || operator) box(c, ink, s * 2.09, 3.34, 6.04, 3.74, 4.52, 1.68);
    }
  }
}
