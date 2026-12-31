import type { Frame } from "./rig";

const { sin, PI } = Math;
function ramp(x: number, a: number, b: number) {
  const v = Math.min(1, Math.max(0, (x - a) / (b - a)));
  return v * v * (3 - 2 * v);
}

export function work(f: Frame, action: string, u: number, t: number) {
  const [r, l] = f.sides;
  const effort = sin(t * .024) * .014, breath = sin(t * .004) * .033;
  const strike = action === "strike" || action === "attack";
  const cut = action === "cut", shove = action === "shove", hit = strike || cut || shove;
  const reach = action === "reach" || action === "grab" || action === "rescue";
  const lift = action === "lift", pull = action === "pull" || action === "pry";
  const point = action === "point" || action === "light";
  const brace = action === "brace";
  if (!hit && !reach && !lift && !pull && !point && !brace && action !== "knock") return false;
  f.look *= .4;
  f.turn = -.16;
  f.hip.y = .692 + breath * .33;
  r.foot.set(-.265, 0, -.265);
  l.foot.set(.237, 0, .315);
  l.turn = .03;
  r.turn = -.44;
  l.elbow.set(.95, -.73, -.55);
  r.elbow.set(-.96, -.66, -.62);

  if (pull || brace) {
    // Stagger the fists along a single rope and haul hand over hand.
    const cycle = u * 2, first = sin(PI * ramp(cycle, .055, .93));
    const second = sin(PI * ramp(cycle, 1.02, 1.94));
    const load = brace ? .71 + .125 * sin(t * .009) : .17 + .77 * (first + second);
    const lead = brace ? 1 : 1 - 2 * ramp(cycle, .85, 1.13);
    f.hip.y -= load * .079;
    f.hip.z = -.164 * load;
    f.lean = .41 - .94 * load;
    f.roll = -.085 * lead;
    f.turn = -.23 * lead;
    f.look = -f.turn;
    f.nod = -.07 + load * .113 + effort;
    f.swing = -.23 * load;
    const z = .828 - .767 * load, y = .93 + .131 * load + effort * load;
    r.hand.set(-.103, y - .028, z + .117 * lead);
    l.hand.set(.106, y + .028, z - .117 * lead);
  } else if (hit) {
    const windup = ramp(u, .01, .34), drive = ramp(u, .331, .526), returnToGuard = ramp(u, .59, .985);
    const wind = windup - drive, blow = drive - returnToGuard;
    const contact = sin(PI * ramp(u, .481, .626));
    const arc = sin(PI * drive);
    f.hip.y -= .097 * wind + .04 * blow;
    f.hip.z = -.127 * wind + .175 * blow - .042 * contact;
    f.lean = .136 - .289 * wind + .32 * blow;
    f.turn = shove ? -.083 : -.195 - .69 * wind + .81 * blow;
    f.roll = -.053 * wind + .174 * blow;
    f.look = -f.turn * .78;
    f.nod = -.147 + .196 * blow;
    f.swing = .83 * blow;
    r.toe = .62 * blow;
    if (shove) {
      for (let i = 0; i < 2; i++) {
        const s = i * 2 - 1;
        f.sides[i].hand.set(s * (.284 + .126 * wind), 1.136 + .072 * blow, .42 - .317 * wind + .632 * blow);
      }
    } else {
      // Draw back high, pass outside the temple, drive across the body.
      const h = cut ? .788 : 1.225;
      r.hand.set(-.444 - .258 * wind + .534 * blow - .143 * arc,
        h + .596 * wind + .267 * arc - (cut ? .18 : .039) * blow, .391 - .564 * wind + .732 * blow + .236 * arc);
      l.hand.set(.285 + .24 * blow, 1.101 + .121 * wind, .389 + .39 * wind - .314 * blow);
    }
  } else if (lift) {
    const dip = ramp(u, 0, .285), stand = ramp(u, .34, .865), low = dip - stand;
    f.lean = .23 + .746 * low - .36 * stand;
    f.hip.set(0, .745 - .32 * low, -.115 * low);
    f.nod = -.215 + .705 * low + .163 * stand;
    f.turn = .067;
    f.swing = .66 * low;
    for (let i = 0; i < 2; i++) f.sides[i].hand.set((i * 2 - 1) * .267,
      .71 - .581 * low + .5 * stand + stand * effort, .472 + .223 * low + .022 * stand);
  } else {
    const out = ramp(u, 0, .325) * (1 - .21 * ramp(u, .79, 1));
    const knock = action === "knock" ? .207 * sin(PI * ((u * 4) % 1)) : 0;
    f.hip.z = .095 * out;
    f.lean = point ? .12 : .436 * out;
    f.turn = .325 * out;
    f.look = -.346 * out;
    f.nod = (point ? -.19 : .02) + breath;
    r.hand.set(-.319 + .185 * out, (point ? 1.325 : 1.055) + breath, .42 + .641 * out - knock);
    l.hand.set(.466, .748 + .169 * out, .112 + (reach ? .571 : 0) * out);
  }
  return true;
}
