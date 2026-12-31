import { test } from "node:test";
import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { buildSync } from "esbuild";

const bundle = buildSync({
  entryPoints: [fileURLToPath(new URL("../beasts.ts", import.meta.url))],
  platform: "node", bundle: true, write: false, format: "esm"
});
const { drawBeast } = await import(
  "data:text/javascript;base64," + Buffer.from(bundle.outputFiles[0].contents).toString("base64")
);
const motions = ["fish", "fishAttack", "roo", "spider", "slime", "big", "whip"];
const W = 240, H = 180, X = W / 2, Y = 127;

// Unmirror each output onto the same grid before comparing the pixels.
function sample(motion, u, t, face = 1) {
  const pixels = new Uint32Array(W * H);
  let left = W, right = -W, top = H, bottom = -H;
  const g = {
    fillStyle: "#123456",
    fillRect(x, y, w, h) {
      if (![x, y, w].every(Number.isInteger) || h !== 1 || x < 0 || x + w > W || y < 0 || y >= H)
        throw new Error([motion, x, y, w, h].join(" "));
      const l = face === 1 ? x : W - x - w;
      left = Math.min(l - X, left);
      right = Math.max(l - X + w - 1, right);
      top = Math.min(y - Y, top);
      bottom = Math.max(y - Y, bottom);
      pixels.fill(parseInt(this.fillStyle.slice(1), 16), y * W + l, y * W + l + w);
    }
  };
  drawBeast(g, motion, X + .13, Y - .24, u, t, face);
  assert.equal(g.fillStyle, "#123456");
  return { pixels, left, right, top, bottom };
}

for (const motion of motions) {
  test(motion + " · mirror, animation, stage bounds and replay", () => {
    const still = sample(motion, 0, 0);
    let changed = 0, reach = 0;
    for (let i = 0; i <= 64; ++i) {
      const frame = sample(motion, i / 64, i / 15);
      const { left, right, top, bottom } = frame;
      assert.ok(left < 0 && right > 0 && bottom > top);
      if (motion !== "whip") assert.ok(bottom <= 0);
      if (motion === "big") assert.ok(top >= -110 && top <= -95 && left >= -100 && right < 100);
      if (motion === "fish") assert.ok(-top >= 49 && -top <= 53);
      if (motion === "spider") assert.ok(right - left >= 60 && right - left < 80);
      reach = Math.max(reach, right);
      assert.deepEqual(sample(motion, i / 64, i / 15, -1), frame);
      if (frame.pixels.some((v, p) => v !== still.pixels[p])) changed++;
    }
    assert.ok(changed > 20);
    if (motion === "fishAttack") assert.ok(reach >= still.right + 15);
    if (motion === "whip") assert.ok(reach >= 78 && reach <= 90);
    assert.deepEqual(sample(motion, 0, 0), still);
    assert.deepEqual(sample(motion, -1, -1), still);
    assert.deepEqual(sample(motion, 2, 1), sample(motion, 1, 1));
  });
}

test("offscreen upload preserves colors, alpha and Canvas state during pauses", (t) => {
  let uploads = 0;
  const previous = Object.getOwnPropertyDescriptor(globalThis, "OffscreenCanvas");
  t.after(() => {
    if (previous) Object.defineProperty(globalThis, "OffscreenCanvas", previous);
    else delete globalThis.OffscreenCanvas;
  });
  globalThis.OffscreenCanvas = class {
    constructor(w, h) { this.width = w; this.height = h; }
    getContext() {
      return {
        createImageData: (w, h) => ({ data: new Uint8ClampedArray(w * h * 4) }),
        putImageData: (image) => { uploads++; this.buf = image.data; }
      };
    }
  };
  for (const motion of motions) {
    const expected = sample(motion, .5, 2).pixels;
    let depth = 0, mirrored = false, draws = 0;
    const g = {
      save() { depth++; },
      restore() { depth--; },
      translate(x, y) { assert.equal(x, X); assert.equal(y, Y); },
      scale(x, y) { assert.equal(x, -1); assert.equal(y, 1); mirrored = true; },
      drawImage(tile, x, y) {
        assert.equal(depth, 1);
        assert.equal(this.imageSmoothingEnabled, false);
        assert.equal(mirrored, draws === 1);
        const pixels = new Uint32Array(W * H);
        for (let j = 0; j < tile.height; j++) for (let i = 0; i < tile.width; i++) {
          const offset = (j * tile.width + i) * 4, d = tile.buf;
          assert.ok(d[offset + 3] === 0 || d[offset + 3] === 255);
          if (d[offset + 3]) pixels[(Y + y + j) * W + X + x + i] =
            (d[offset] << 16) | (d[offset + 1] << 8) | d[offset + 2];
        }
        assert.deepEqual(pixels, expected);
        draws++;
      }
    };
    const before = uploads;
    drawBeast(g, motion, X, Y, .5, 2, 1);
    drawBeast(g, motion, X, Y, .5, 2, -1);
    assert.equal(uploads, before + 1);
    assert.equal(depth, 0);
    assert.equal(draws, 2);
  }
});

test("unknown cues do not paint a fallback creature", () => {
  for (const cue of ["", "missing", "constructor", "__proto__"])
    drawBeast(null, cue, 0, 0, .5, 1, 1);
});
