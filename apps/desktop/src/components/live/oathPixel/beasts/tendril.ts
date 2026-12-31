import { Cel, ink, night, rim, ivory, round, ease, type Point } from "./pixel";

const fold = 0x242340, skin = 0x393356, wet = 0x625682, blue = 0x648eac;
const { sin, cos } = Math;

// The control polygon is placed in the scene's own pixel coordinates.
// Arc-length spacing keeps suckers from bunching up as the tip curls.
export function tentacle(p: Cel, path: Point[], radius: number, depth = 1, suckers = true) {
  const curve: [number, number, number, number][] = [];
  let arc = 0;
  for (let j = 0; j + 3 < path.length; j += 3) {
    const a = path[j], b = path[j + 1], c = path[j + 2], d = path[j + 3];
    const steps = Math.ceil((Math.hypot(a[0] - b[0], a[1] - b[1]) + Math.hypot(c[0] - b[0], c[1] - b[1]) +
      Math.hypot(c[0] - d[0], c[1] - d[1])) * .83);
    for (let i = 0; i <= steps; i++) {
      const u = i / steps, v = 1 - u;
      const x = round(a[0] * v * v * v + 3 * b[0] * v * v * u + 3 * c[0] * v * u * u + d[0] * u * u * u);
      const y = round(a[1] * v * v * v + 3 * b[1] * v * v * u + 3 * c[1] * v * u * u + d[1] * u * u * u);
      const prev = curve[curve.length - 1];
      if (prev && prev[0] === x && prev[1] === y) continue;
      if (prev) arc += Math.hypot(x - prev[0], y - prev[1]);
      curve.push([x, y, arc, 0]);
    }
  }
  const under = depth === 0 ? night : fold, body = depth === 0 ? fold : skin;
  for (const v of curve) {
    const k = v[2] / arc;
    v[3] = Math.max(0, round(radius * (1 - k) ** .71 + .34 * cos(v[2] * .31)));
    p.oval(ink, v[0], v[1], v[3] + 1);
  }
  for (const [x, y, , r] of curve) p.oval(under, x, y, r);
  for (const [x, y, , r] of curve) if (r > 0) p.oval(body, x, y - 1, r - 1);
  // Draw the shadow and the reflected sky along the moving cross-section,
  // rather than shifting a second copy vertically. Vertical coils need
  // highlights on their edges too.
  for (let i = 0; i < curve.length; i++) {
    const [x, y, k, r] = curve[i];
    if (r < 2) continue;
    const ahead = curve[Math.min(i + 3, curve.length - 1)], behind = curve[Math.max(i - 3, 0)];
    const dx = ahead[0] - behind[0], dy = ahead[1] - behind[1], size = Math.max(1, Math.hypot(dx, dy));
    const nx = dy / size, ny = -dx / size, light = -.58 * nx - ny;
    const d = Math.max(-1, Math.min(1, light * 2.2));
    const px = nx * d, py = ny * d;
    p.oval(depth ? 0x211933 : night, x - px * r * .65, y - py * r * .65, Math.floor(r * .34));
    p.oval(depth ? 0x4f4874 : 0x333151, x + px * r * .48, y + py * r * .48, Math.max(0, Math.floor(.34 * r)));
    if (k % 14 < 10) p.box(depth ? 0x8c7299 : 0x51476b, x + px * r * .7, y + py * r * .7);
    if (r >= 5 && k % 10 < 2) p.box(depth ? 0x585685 : 0x3a3963, x - px, y - py, 2);
  }
  let next = radius * .72;
  for (let i = 0; i < curve.length; i++) {
    const [x, y, k, r] = curve[i];
    const ahead = curve[Math.min(i + 2, curve.length - 1)], behind = curve[Math.max(i - 2, 0)];
    const dx = ahead[0] - behind[0], dy = ahead[1] - behind[1], size = Math.max(1, Math.hypot(dx, dy));
    // Rim catches the cold top light. Keep a single side lit around a curl.
    const side = dx - dy * .32 < 0 ? -1 : 1, nx = side * dy / size, ny = -side * dx / size;
    if (k % 21 < 17) p.box(depth ? wet : 0x3b4165, x + nx * r, y + ny * r, r > 3 ? 2 : 1);
    if (depth && k % 19 < 7) p.box(depth === 2 ? rim : blue, x + nx * r, y + ny * r);
    if (!suckers || k < next || r < 2) continue;
    const cx = round(x - nx * r * .54), cy = round(y - ny * r * .54), a = r >= 5 ? 2 : 1;
    p.oval(ink, cx, cy, a + 1);
    p.oval(depth ? 0xce6479 : 0x804766, cx, cy, a);
    p.box(0x421838, cx, cy, a, a);
    p.box(depth === 2 ? ivory : 0xe99993, cx - 1, cy - a, a);
    next = k + (r >= 5 ? 8 : 5);
  }
}

export function whip(p: Cel, u: number, t: number) {
  const wind = ease(u, 0, .27) - ease(u, .27, .475);
  const snap = ease(u, .24, .47) - ease(u, .68, 1);
  const lash = ease(u, .315, .64);
  const tipX = round(40 + 42 * snap - 6 * wind);
  const tipY = round((lash - .5) * 31 - 10 * wind + 3 * sin(t * 5));
  const lift = round(-25 * wind + 17 * (lash - .5) + 3 * cos(t * 4));
  // Base moves first. The barb follows the wrist through the reversal.
  tentacle(p, [[0, 0], [12, lift], [25, lift], [round(tipX * .49), round(lift * .56)],
  [tipX - 7, round(-32 + 59 * lash - 8 * wind)], [tipX + 8, round(tipY + 16 - 23 * lash)], [tipX, tipY]], 7, 2);
}
