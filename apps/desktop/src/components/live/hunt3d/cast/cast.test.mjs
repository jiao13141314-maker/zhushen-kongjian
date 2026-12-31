// node --test src/components/live/hunt3d/cast/cast.test.mjs
// Bundle in memory using Vite's esbuild. No development server, WebGL
// context, save directory or model provider is needed.
import { test } from "node:test";
import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { buildSync } from "esbuild";
import { Object3D, Vector3 } from "three";

const result = buildSync({
  entryPoints: [fileURLToPath(new URL("../cast.ts", import.meta.url))],
  write: false, platform: "node", bundle: true, format: "esm",
});
const { makeActor } = await import("data:text/javascript;base64," +
  Buffer.from(result.outputFiles[0].contents).toString("base64"));
const names = ["沈九", "大孟", "阿岚", "小康", "韩队长", "老刘", "补员", "小军"];
const actions = [
  "idle", "run", "fear", "pull", "reach", "shove", "strike", "brace", "kneel", "stumble", "drag", "fall",
  "down", "rise", "climb", "swim", "hang", "creep", "pounce", "point", "crouch", "cut", "lift", "crawl",
  "teeth", "catch", "rub", "tear", "delay", "brake", "jam", "cut_collar",
];
function actor(i) {
  return makeActor(names[i], i === 7 ? "ghost" : i < 3 || i === 6 ? "player" : "npc", i);
}
function sample(a, action, u, t, talking = false) {
  a.pose(action, u, t, talking);
  a.root.updateMatrixWorld(true);
  const mesh = a.root.children[0];
  mesh.skeleton.update();
  return mesh;
}

test("every sampled pose clears the floor and has valid attachment matrices", () => {
  const v = new Vector3();
  for (let i = 0; i < names.length; i++) {
    const a = actor(i);
    const mesh = sample(a, "idle", 0, 485);
    assert.ok(mesh.isSkinnedMesh && !Array.isArray(mesh.material));
    assert.equal(a.root.children.length, 1);
    assert.ok(mesh.geometry.index.count <= 3 * 1600);
    const attr = mesh.geometry.attributes;
    const joints = mesh.skeleton.bones;
    for (const action of actions) for (let n = 0; n <= 32; n++) {
      sample(a, action, n / 32, n * 41, (n % 2) === 1);
      const label = names[i] + " " + action + " " + n;
      for (const grip of [a.rightHand, a.leftHand]) {
        assert.ok(grip.matrixWorld.elements.every(Number.isFinite), label);
      }
      let floor = Infinity, top = -Infinity, palm = Infinity;
      // For each box the +/-X faces contain all eight distinct corners.
      for (let j = 0; j < attr.position.count; j += 24) {
        const bone = joints[attr.skinIndex.getX(j)];
        for (let k = j; k < j + 8; k++) {
          mesh.applyBoneTransform(k, v.fromBufferAttribute(attr.position, k)).applyMatrix4(mesh.matrixWorld);
          floor = Math.min(floor, v.y);
          top = Math.max(top, v.y);
          if (bone.name === "rightGlove") palm = Math.min(palm, v.y);
        }
      }
      assert.ok(floor >= -1e-5 && top < 3.1, label + " floor " + floor + " top " + top);
      if (action === "idle") assert.ok(floor < 1e-5 && top > 1.85 && top < 2.22, label);
      if (action === "kneel" || action === "down") assert.ok(palm < .004, label + " right palm " + palm);
      if (action === "down") assert.ok(top < 1.06, label);
    }
    a.dispose();
  }
});

test("the knees do not invert when an actor falls or struggles to stand", () => {
  const a = actor(1);
  const mesh = sample(a, "fall", 0, 0);
  const joints = mesh.skeleton.bones.filter(b => /Shin|Forearm/.test(b.name));
  for (const action of ["fall", "rise", "catch", "crawl"]) {
    sample(a, action, 0, 0);
    const last = joints.map(b => b.position.clone());
    for (let i = 1; i <= 120; i++) {
      sample(a, action, i / 120, i * 10);
      joints.forEach((b, j) => {
        assert.ok(b.position.distanceTo(last[j]) < .095, action + " " + b.name + " " + i);
        last[j].copy(b.position);
      });
    }
  }
  a.dispose();
});

test("a replay seek reproduces the grip and pose, with the stage transform untouched", () => {
  const a = actor(2);
  const tool = new Object3D();
  a.rightHand.add(tool);
  a.root.position.set(2, 1, 3);
  a.root.rotation.y = 1.24;
  const take = () => Array.from(sample(a, "pull", .4, 1007, true).skeleton.boneMatrices);
  const before = take(), grip = tool.matrixWorld.clone();
  sample(a, "rise", .67, 2190);
  assert.ok(!grip.equals(tool.matrixWorld));
  assert.deepEqual(take(), before);
  assert.ok(grip.equals(tool.matrixWorld));
  assert.deepEqual(a.root.position.toArray(), [2, 1, 3]);
  assert.equal(a.root.rotation.y, 1.24);
  const mesh = a.root.children[0];
  let released = 0;
  mesh.geometry.addEventListener("dispose", () => released++);
  mesh.material.addEventListener("dispose", () => released++);
  a.dispose();
  a.dispose();
  assert.equal(released, 2);
});

const players = ["沈九", "大孟", "阿岚", "程诺", "老贺"];
const company = ["李鸿瑞", "马尔斯", "胖子", "黑水仙", "大师兄", "黄亚健", "拉里", "执行官", "埃德加", "市长", "女警", "秘书", "威廉", "守卫", "看护员", "哈珀", "操作员", "深潜者"];
const newActions = ["handover", "inspect", "aim", "shoot", "cover", "glide", "rappel", "drive", "tend", "restrain", "horror", "use"];

function accessories(a) {
  const items = [];
  a.root.traverseVisible(b => { if (b.name.startsWith("cast-")) items.push(b.name); });
  return items;
}
test("Oath outfits follow names at different seat numbers and retain different palettes", () => {
  const looks = new Set();
  for (const name of [...players, ...company]) {
    const type = players.includes(name) ? "player" : "npc";
    const first = makeActor(name, type, 0), second = makeActor(name, type, 4);
    const colors = a => a.root.children[0].geometry.attributes.color.array;
    assert.deepEqual(colors(first), colors(second), name);
    looks.add(Buffer.from(colors(first).buffer).toString("base64"));
    first.dispose(); second.dispose();
  }
  assert.equal(looks.size, players.length + company.length);
});

test("Oath poses and visible equipment clear the floor for all 23 actors", () => {
  const v = new Vector3();
  for (const name of [...players, ...company]) {
    const a = makeActor(name, players.includes(name) ? "player" : "npc", 0);
    const moved = new Set();
    for (const action of [...actions, ...newActions]) {
      for (let i = 0; i <= 32; i++) {
        const label = [name, action, i].join(" ");
        const mesh = sample(a, action, i / 32, i * 41, !!(i % 2));
        if (i === 14 && newActions.includes(action)) {
          moved.add(mesh.skeleton.boneMatrices.join(","));
        }
        let low = Infinity;
        a.root.traverseVisible(part => {
          if (!part.isMesh) return;
          const attr = part.geometry.attributes;
          for (let b = 0; b < attr.position.count; b += 24)for (let j = 0; j < 8; j++) {
            v.fromBufferAttribute(attr.position, b + j);
            if (part.isSkinnedMesh) part.applyBoneTransform(b + j, v);
            v.applyMatrix4(part.matrixWorld);
            low = Math.min(low, v.y);
          }
        });
        assert.ok(Number.isFinite(low) && low > -1e-5, label + " floor " + low);
        if (action === "glide" || action === "rappel") assert.ok(low > .035, label);
        if (action === "rappel") {
          const l = a.leftHand.getWorldPosition(new Vector3()), r = a.rightHand.getWorldPosition(new Vector3());
          assert.ok(l.y > r.y + .31 && Math.hypot(l.x - r.x, l.z - r.z) < .01, label);
        }
      }
    }
    assert.equal(moved.size, newActions.length, name + " missing action");
    a.dispose();
  }
});

test("a second pistol follows only the second wrist and external props take precedence", () => {
  const a = makeActor("大师兄", "npc", 3);
  sample(a, "aim", 1, 0);
  assert.deepEqual(accessories(a), ["cast-sidearm", "cast-second"]);
  const kick = u => {
    sample(a, "shoot", u, 300);
    return [a.rightHand, a.leftHand].map(hand => hand.getWorldDirection(new Vector3()).y);
  };
  const before = kick(0), first = kick(.339), last = kick(.65);
  assert.ok(first[0] > before[0] + .25 && first[1] < .01);
  assert.ok(last[1] > before[1] + .25 && last[0] < .01);
  sample(a, "inspect", .5, 1320);
  assert.deepEqual(accessories(a), ["cast-paper"]);
  const custom = new Object3D();
  a.rightHand.add(custom);
  sample(a, "handover", .5, 1320);
  assert.deepEqual(accessories(a), []);
  sample(a, "shoot", .33, 320);
  assert.deepEqual(accessories(a), ["cast-second"]);
  sample(a, "down", 1, 820);
  assert.deepEqual(accessories(a), []);
  a.dispose();
  assert.equal(custom.parent, a.rightHand);
});

test("glide to aid to glide is reversible; cached props are disposed once", () => {
  const a = makeActor("程诺", "player", 4);
  const glide = () => Array.from(sample(a, "glide", .44, 735).skeleton.boneMatrices);
  const first = glide();
  const wing = a.root.getObjectByName("cast-wings");
  let freed = 0;
  wing.geometry.addEventListener("dispose", () => freed++);
  wing.material.addEventListener("dispose", () => freed++);
  sample(a, "tend", .5, 1437);
  assert.equal(wing.visible, false);
  assert.deepEqual(glide(), first);
  assert.equal(wing.visible, true);
  a.dispose(); a.dispose();
  assert.equal(freed, 2);
});
