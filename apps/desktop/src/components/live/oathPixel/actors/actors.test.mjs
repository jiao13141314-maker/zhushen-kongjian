// node --test src/components/live/oathPixel/actors/actors.test.mjs
// Replay the same integer drawing commands into an unscaled pixel grid.
// No DOM, game service, renderer, model request or save directory required.
import assert from "node:assert/strict";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { buildSync } from "esbuild";

const bundle = buildSync({ entryPoints: [fileURLToPath(new URL("../actors.ts", import.meta.url))], format: "esm", bundle: true, write: false });
const { drawActor } = await import("data:text/javascript;base64," + Buffer.from(bundle.outputFiles[0].contents).toString("base64"));
const names = ["李鸿瑞", "马尔斯", "胖子", "黑水仙", "大师兄", "黄亚健", "拉里", "执行官", "埃德加", "市长", "女警", "秘书", "威廉", "守卫", "看护员", "哈珀", "操作员", "深潜者", "程诺", "老贺", "沈九", "大孟", "阿岚", "补员"];
const poses = ["idle", "walk", "run", "talk", "handover", "inspect", "aim", "shoot", "cover", "glide", "rappel", "drive", "tend", "restrain", "horror", "use", "hit", "fall", "dead", "kneel", "fight"];
const palette = new Map();
function take(name, pose, phase, tick, dir = 1, talk = false, index = names.indexOf(name)) {
  const pixels = Buffer.alloc(64 * 48);
  let top = 0, bottom = -99;
  const brush = {
    fillStyle: "#ff00ee",
    fillRect(x, y, w, h) {
      if (![x, y, w, h].every(Number.isInteger) || x < 0 || y < 0 || x + w > 64 || y + h > 46 || w <= 0 || h <= 0) {
        throw new Error([name, pose, phase, tick, x, y, w, h].join(" "));
      }
      const color = this.fillStyle;
      if (!palette.has(color)) {
        assert.match(color, /^#[0-9a-f]{6}$/i);
        palette.set(color, palette.size + 1);
      }
      top = Math.min(top, y - 46); bottom = Math.max(bottom, y + h - 46);
      const token = palette.get(color);
      const left = dir === 1 ? x : 64 - x - w;
      for (let row = y; row < y + h; row++)pixels.fill(token, row * 64 + left, row * 64 + left + w);
    }
  };
  drawActor(brush, { name, kind: index >= 18 ? "role" : "npc", index, x: 32.21, y: 45.9, facing: dir, pose, phase, tick, talk });
  assert.equal(brush.fillStyle, "#ff00ee");
  return { pixels, top, bottom };
}

test("all poses are pixel aligned, above ground and mirror exactly", () => {
  for (const n of names) for (const pose of poses) for (let frame = 0; frame <= 24; frame++) {
    const right = take(n, pose, frame / 24, frame / 12, 1, frame % 2 === 1);
    const left = take(n, pose, frame / 24, frame / 12, -1, frame % 2 === 1);
    assert.ok(left.pixels.equals(right.pixels), n + " " + pose);
    if (pose === "idle") {
      assert.ok(right.top <= -35 && right.top >= -40, n + " height " + (-right.top));
      assert.equal(right.bottom, 0);
    }
    if (pose === "dead") assert.equal(right.bottom, 0);
  }
});

test("names retain their looks in other team slots", () => {
  const unique = new Set();
  for (const n of names.slice(0, 23)) {
    const a = take(n, "idle", 0, .02, 1, false, 0).pixels;
    const b = take(n, "idle", 0, .02, 1, false, 1).pixels;
    assert.ok(a.equals(b), n);
    unique.add(a.toString("base64"));
  }
  assert.equal(unique.size, 23);
});

test("ten contact frames, timed speech, pause and static final fall", () => {
  for (const pose of ["run", "walk"]) {
    const hz = pose === "run" ? 17 : 11;
    const sequence = Array.from({ length: 10 }, (_, k) => take("沈九", pose, .5, (k + .1) / hz).pixels.toString("base64"));
    assert.equal(new Set(sequence).size, 10);
  }
  assert.ok(!take("沈九", "idle", .5, .1).pixels.equals(take("沈九", "idle", .5, .1, 1, true).pixels));
  const still = take("大师兄", "shoot", .34, 12);
  take("李鸿瑞", "glide", .27, 17.3);
  assert.ok(still.pixels.equals(take("大师兄", "shoot", .34, 12).pixels));
  for (const n of names) {
    const down = take(n, "dead", 1, 123, 1, true);
    assert.ok(down.pixels.equals(take(n, "fall", 1, 0).pixels), n);
  }
});
