// Original pixel art for the non-commercial adaptation of SimonNisk's
// 《誓约之血》. CC BY-NC-SA 4.0 · https://creativecommons.org/licenses/by-nc-sa/4.0/
export type Point = [number, number];
export const ink = "#0a0d21", shade = "#171830", navy = "#273257", steel = "#687d96";
export const ice = "#86e8e1", gold = "#ffbf54", milk = "#fff2cb", red = "#fa5044";

// Local coordinates are integer pixels. No path stroking, interpolation,
// subpixel transforms, compositing filters or intermediate image textures.
export class Pen {
  private last = "";
  constructor(private g: CanvasRenderingContext2D, private x: number, private y: number, private dir: 1 | -1) { }
  box(c: string, x: number, y: number, w = 1, h = 1) {
    if (this.last !== c) this.g.fillStyle = this.last = c;
    this.g.fillRect(this.x + (this.dir === 1 ? x : -x - w), this.y + y, w, h);
  }
  // A stepped pixel strand, including its endpoints. Use the larger
  // dimension for the loop so diagonal outlines stay connected.
  line(c: string, a: Point, b: Point, d = 1) {
    const dx = b[0] - a[0], dy = b[1] - a[1], n = Math.max(Math.abs(dx), Math.abs(dy), 1);
    const half = d >> 1;
    for (let k = 0; k <= n; k++) {
      this.box(c, a[0] + Math.round(dx * k / n) - half, a[1] + Math.round(dy * k / n) - half, d, d);
    }
  }
  stamp(rows: string[], colors: Record<string, string>, x: number, y: number) {
    for (let j = 0; j < rows.length; j++) {
      const row = rows[j];
      for (let i = 0; i < row.length;) {
        const key = row[i], start = i++;
        while (row[i] === key) i++;
        if (key !== ".") this.box(colors[key], x + start, y + j, i - start);
      }
    }
  }
}
export const at = (a: Point, x: number, y: number): Point => [a[0] + x, a[1] + y];
export const mid = (a: Point, b: Point, x = 0, y = 0): Point => [
  Math.round((a[0] + b[0]) / 2) + x, Math.round((a[1] + b[1]) / 2) + y
];
