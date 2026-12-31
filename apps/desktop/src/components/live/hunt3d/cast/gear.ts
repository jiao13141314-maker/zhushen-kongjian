import type { Object3D } from "three";
import type { Outfit } from "./costume";
import { voxelSkin } from "./mesh";

type Gear = "sidearm" | "second" | "paper" | "wings" | "strap";
function sculpt(type: Gear, o: Outfit) {
  const part = voxelSkin();
  const b = part.part(type), box = part.box, ink = 0x151d2f;
  if (type === "sidearm" || type === "second") {
    const pair = o.role === "大师兄";
    const metal = pair ? 0xc4d6df : 0x78889c;
    box(b, ink, 0, 1.88, 3.59, 2.85, 3.37, 10.72);
    box(b, metal, 0, 3.24, 3.78, 2.93, 1.46, 11.31);
    box(b, ink, 0, 3.96, 8.22, .96, 1.37, 1.13);
    box(b, 0x202435, 0, 2.43, 9.33, 2.89, 2.49, 1.03);
    box(b, 0x090f1a, 0, 2.38, 9.93, 1.21, 1.44, .38);
    box(b, 0x48343d, 0, -1.7, -.38, 2.44, 3.29, 2.86);
    if (pair) {
      box(b, 0x46556e, 0, 1.64, 2.35, 4.09, 3.63, 4.62);
      box(b, 0xe3ad66, 0, 1.6, 1.53, 4.22, 3.72, .96);
    }
  } else if (type === "paper") {
    box(b, 0xa58557, 0, 1.36, 4.47, 9.54, .78, 8.12);
    box(b, 0xfff2cb, 0, 1.94, 4.56, 9.21, .57, 7.78);
    box(b, 0x5c6681, -.57, 2.34, 6.96, 6.21, .35, .91);
    box(b, 0x878380, -1.44, 2.35, 5.28, 4.55, .37, .59);
    box(b, 0x913a37, 2.46, 2.37, 3.46, 2.71, .36, 2.11);
  } else if (type === "wings") {
    // Local XY is the plane of the banked chest. The leading edge
    // reaches the sleeve and the trailing edge narrows at the boot.
    for (const s of [-1, 1]) {
      for (let n = 0; n < 7; n++) {
        const y = 9.27 - 3.12 * n, width = 17.96 - 2.29 * n;
        box(b, n === 0 || n === 6 ? o.coat : 0x253653, s * (4.34 + .5 * width), y, .55, width, 3.26, 1.04);
        box(b, n < 3 ? o.light : o.coat, s * (4.28 + width), y, .55, 1.89, 3.27, 1.41);
      }
      box(b, o.coat, s * 6.21, -10.66, 0, 3.28, 5.51, 1.93);
    }
    box(b, 0x344658, 0, -6.22, .11, 9.83, 12.11, .88);
    box(b, o.light, 0, -8.86, -.43, 8.91, 1.23, .75);
  } else {
    box(b, 0x584433, 2.64, 0, 0, 10.75, 2.41, 5.61);
    box(b, 0x9e7753, 2.64, 0, .01, 1.54, 2.61, 5.73);
    box(b, 0xcab886, 2.64, 0, 2.91, 2.09, 2.13, .61);
  }
  const mesh = part.accessory();
  mesh.name = "cast-" + type;
  return mesh;
}

// The stage may attach a specific prop to a grip at any time. Defaults
// sit on its parent to leave the public sockets exclusively to the caller.
export function equipment(o: Outfit, torso: Object3D, right: Object3D, left: Object3D) {
  const items = new Map<Gear, ReturnType<typeof sculpt>>();
  function show(key: Gear, parent: Object3D) {
    let prop = items.get(key);
    if (!prop) {
      prop = sculpt(key, o);
      items.set(key, prop);
      parent.add(prop);
    }
    prop.visible = true;
    return prop;
  }
  function sync(action: string) {
    for (const item of items.values()) item.visible = false;
    const freeR = !right.children.length, freeL = !left.children.length;
    if (action === "aim" || action === "shoot") {
      if (freeR) show("sidearm", right.parent!);
      if (o.role === "大师兄" && freeL) show("second", left.parent!);
    } else if (action === "glide") {
      show("wings", torso);
    } else if ((action === "handover" || action === "inspect") && freeR && freeL) {
      const paper = show("paper", right.parent!);
      paper.position.x = action === "inspect" ? .169 : .058;
    } else if (action === "restrain" && freeR && freeL) {
      show("strap", right.parent!);
    }
  }
  function dispose() {
    for (const item of items.values()) {
      item.removeFromParent();
      item.geometry.dispose();
      item.material.dispose();
    }
    items.clear();
  }
  return { sync, dispose };
}
