// Original pixel creatures for the private CC BY-NC-SA 4.0 adaptation
// of SimonNisk's 《誓约之血》. All artwork lives on the game's integer grid.
export type Point = [number, number];
export const ink = 0x080a1c, night = 0x11132c, steel = 0x495078, rim = 0x86e8e1, ivory = 0xffefbf;
export const round = Math.round;
export const plus = ([x, y]: Point, a: number, b: number): Point => [x + a, y + b];
export function ease(u: number, a: number, b: number) {
  const p = Math.max(0, Math.min(1, (u - a) / (b - a)));
  return p * p * (3 - 2 * p);
}
const css = new Map<number, string>();
function tint(rgb: number) {
  let color = css.get(rgb);
  if (!color) { color = "#" + rgb.toString(16).padStart(6, "0"); css.set(rgb, color); }
  return color;
}

// Software sprite surface. A distant creature has many overlapping folds;
// flatten them here before issuing Canvas commands. 0 means transparent.
export class Cel {
  private data: Uint32Array;
  private tile?: OffscreenCanvas;
  private ctx?: OffscreenCanvasRenderingContext2D;
  private image?: ImageData;
  private dirty = true;
  constructor(readonly width: number, readonly height: number, readonly left: number, readonly top: number) {
    this.data = new Uint32Array(width * height);
  }
  clear() { this.data.fill(0); this.dirty = true; }
  box(color: number, x: number, y: number, w = 1, h = 1) {
    const i = round(x) - this.left, j = round(y) - this.top;
    const a = Math.max(0, i), b = Math.min(this.width, i + w);
    if (a >= b) return;
    for (let k = Math.max(0, j); k < Math.min(this.height, j + h); k++) {
      const start = k * this.width;
      if (a + 1 === b) this.data[start + a] = color;
      else this.data.fill(color, start + a, start + b);
    }
  }
  oval(c: number, x: number, y: number, rx: number, ry = rx) {
    for (let v = -ry; v <= ry; v++) {
      const span = round(rx * Math.sqrt(Math.max(0, 1 - v * v / ((ry + .2) * (ry + .2)))));
      this.box(c, x - span, y + v, span * 2 + 1);
    }
  }
  line(c: number, a: Point, b: Point, w = 1) {
    const dx = b[0] - a[0], dy = b[1] - a[1], n = Math.max(1, Math.abs(dx), Math.abs(dy));
    const r = w >> 1;
    for (let i = 0; i <= n; i++)this.box(c, a[0] + round(dx * i / n) - r, a[1] + round(dy * i / n) - r, w, w);
  }
  path(c: number, points: Point[], w = 1) {
    for (let i = 1; i < points.length; i++)this.line(c, points[i - 1], points[i], w);
  }
  stamp(x: number, y: number, rows: string[], palette: Record<string, number>) {
    for (let j = 0; j < rows.length; j++)for (let i = 0; i < rows[j].length; i++) {
      const c = palette[rows[j][i]];
      if (c) this.box(c, x + i, y + j);
    }
  }
  paint(g: CanvasRenderingContext2D, x: number, y: number, face: number) {
    const { width: w, height: h, left, top, data } = this;
    if (typeof OffscreenCanvas !== "undefined" && g.drawImage) {
      if (!this.tile) {
        this.tile = new OffscreenCanvas(w, h);
        this.ctx = this.tile.getContext("2d") ?? undefined;
        this.image = this.ctx?.createImageData(w, h);
      }
      if (this.ctx && this.image) {
        if (this.dirty) {
          const buf = this.image.data;
          for (let i = 0; i < data.length; i++) {
            const c = data[i];
            buf[i * 4] = c >> 16; buf[i * 4 + 1] = c >> 8 & 255;
            buf[i * 4 + 2] = c & 255; buf[i * 4 + 3] = c ? 255 : 0;
          }
          this.ctx.putImageData(this.image, 0, 0);
          this.dirty = false;
        }
        g.save();
        g.imageSmoothingEnabled = false;
        g.translate(x, y);
        if (face < 0) g.scale(-1, 1);
        g.drawImage(this.tile, left, top);
        g.restore();
        return;
      }
    }
    const style = g.fillStyle;
    for (let j = 0; j < h; j++) {
      for (let i = 0; i < w;) {
        const start = i, c = data[j * w + i++];
        while (i < w && data[j * w + i] === c) i++;
        if (!c) continue;
        g.fillStyle = tint(c);
        g.fillRect(x + (face > 0 ? left + start : -left - i), y + top + j, i - start, 1);
      }
    }
    g.fillStyle = style;
  }
}
