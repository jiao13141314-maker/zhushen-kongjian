import type { Frame } from "./rig";

const { sin, cos, PI } = Math;
function ease(x: number, a: number, b: number) {
  const v = Math.max(0, Math.min(1, (x - a) / (b - a)));
  return v * v * (3 - 2 * v);
}

// Blend full contact targets instead of blending joint angles. Right hand
// stays planted through the weight transfer even if an elbow must flex.
function sink(f: Frame, w: number) {
  if (!w) return;
  f.hip.x += (-.035 - f.hip.x) * w;
  f.hip.y += (.384 - f.hip.y) * w;
  f.hip.z += (-.049 - f.hip.z) * w;
  f.lean += (.825 - f.lean) * w;
  f.turn += (.105 - f.turn) * w;
  f.roll += (.107 - f.roll) * w;
  f.nod += (.42 - f.nod) * w;
  f.look += (-.12 - f.look) * w;
  f.tilt += (-.14 - f.tilt) * w;
  f.swing += (.73 - f.swing) * w;
  for (let i = 0; i < 2; i++) {
    const s = i * 2 - 1, a = f.sides[i];
    // Right knee takes the impact. The other boot comes under the body.
    a.foot.x += (s * (i ? .29 : .20) - a.foot.x) * w;
    a.foot.z += ((i ? .21 : -.25) - a.foot.z) * w;
    a.toe += ((i ? 0 : 1.36) - a.toe) * w;
    a.turn += (s * .2 - a.turn) * w;
    a.knee.set(s * (.26 - .04 * w), -.8 * w, 1);
    a.kneel = i ? 0 : w;
    a.hand.x += ((i ? .19 : -.47) - a.hand.x) * w;
    a.hand.y += ((i ? .65 : .092) - a.hand.y) * w;
    a.hand.z += ((i ? .43 : .588) - a.hand.z) * w;
    a.palm = i ? 0 : w;
    a.elbow.set(s * (.32 + .55 * w), -.36 + .06 * w, -1 + .03 * w);
  }
}

function prone(f: Frame, w: number) {
  if (!w) return;
  f.hip.x *= 1 - w;
  f.hip.y += (.188 - f.hip.y) * w;
  f.hip.z *= 1 - w;
  f.lean += (1.53 - f.lean) * w;
  f.turn += (-.085 - f.turn) * w;
  f.roll += (.19 - f.roll) * w;
  f.nod += (1.34 - f.nod) * w;
  f.look += (.97 - f.look) * w;
  f.tilt += (.02 - f.tilt) * w;
  f.swing += (1.23 - f.swing) * w;
  f.eyes = w;
  for (let i = 0; i < 2; i++) {
    const s = i * 2 - 1, a = f.sides[i];
    a.foot.x += (s * (i ? .394 : .24) - a.foot.x) * w;
    a.foot.z += ((i ? -.57 : -.71) - a.foot.z) * w;
    a.toe += ((i ? .79 : 1.34) - a.toe) * w;
    a.turn += (s * .662 - a.turn) * w;
    a.knee.x += (s * .86 - a.knee.x) * w;
    a.knee.y += (-.83 - a.knee.y) * w;
    a.knee.z += (.16 - a.knee.z) * w;
    a.kneel += (1 - a.kneel) * w;
    a.hand.x += ((i ? .464 : -.642) - a.hand.x) * w;
    a.hand.y += (.092 - a.hand.y) * w;
    a.hand.z += ((i ? .952 : .295) - a.hand.z) * w;
    a.palm += (1 - a.palm) * w;
    a.elbow.x += (s - a.elbow.x) * w;
    a.elbow.y += (-.67 - a.elbow.y) * w;
    a.elbow.z += (-.37 - a.elbow.z) * w;
  }
}

export function floorWork(f: Frame, action: string, u: number, t: number) {
  const p = t * .012, tremor = sin(p * 2.25);
  if (action === "fall") {
    const catchSelf = ease(u, .08, .57);
    const impact = sin(PI * ease(u, .45, .79));
    sink(f, catchSelf);
    f.hip.z -= .106 * sin(PI * catchSelf);
    f.lean += .245 * sin(PI * catchSelf);
    f.sides[1].hand.set(.49, .65 + .389 * sin(PI * catchSelf) - .558 * impact, .43 + .285 * catchSelf);
    f.sides[1].palm = impact;
    prone(f, ease(u, .54, .922));
    f.nod -= .16 * sin(PI * ease(u, .90, 1));
  } else if (action === "kneel") {
    sink(f, 1);
    f.hip.y += .009 * sin(p * .37);
    f.lean += .037 * cos(p * .37);
    f.nod += .047 * sin(p * .37);
    f.sides[1].hand.y += .018 * tremor;
  } else if (action === "rise" || action === "breath") {
    // A short failed press precedes getting one foot under the pelvis.
    const press = sin(PI * ease(u, 0, .305));
    const brace = ease(u, .24, .59);
    const stand = ease(u, .62, 1);
    sink(f, 1 - stand);
    prone(f, 1 - brace);
    f.lean -= .24 * press;
    f.nod -= .39 * press;
    f.eyes *= 1 - ease(u, .05, .265);
    f.hip.x += .118 * sin(PI * stand);
    f.lean += .195 * sin(PI * stand);
    f.nod += .23 * sin(PI * stand);
    f.roll += .065 * tremor * brace * (1 - stand);
    const injured = f.sides[1].hand;
    injured.x += (.13 - injured.x) * stand;
    injured.y += (1.027 - injured.y) * stand;
    injured.z += (.274 - injured.z) * stand;
  } else if (action === "drag" || action === "crawl") {
    const dragging = action === "drag";
    const phase = dragging ? p * 1.29 : p * .72;
    prone(f, 1);
    f.eyes = .24;
    f.lean = (dragging ? 1.358 : 1.115) + .079 * cos(phase * 2);
    f.hip.y = (dragging ? .209 : .345) + .019 * sin(phase * 2);
    f.roll = sin(phase) * .226;
    f.turn = cos(phase) * .154;
    f.nod = (dragging ? .8 : .145) + .22 * sin(phase * 2);
    f.look = .275 * sin(phase - .66);
    f.swing = 1.11 + .196 * sin(phase * 2);
    for (let i = 0; i < 2; i++) {
      const a = f.sides[i], s = i * 2 - 1;
      const step = phase + i * PI;
      const lift = Math.max(0, cos(step));
      const advance = (dragging ? -1 : 1) * sin(step);
      a.hand.set(.458 * s, .092 + lift * (dragging ? .134 : .173), .759 + .282 * advance);
      a.elbow.set(s, -.6, -.48);
      a.foot.set(.226 * s, dragging ? .054 + .05 * sin(step) : .038 * lift,
        dragging ? -.618 - s * .074 : -.427 - .188 * advance);
      a.knee.set(s * .25, -1, .49);
      a.kneel = dragging ? 1 : 1 - .28 * Math.max(0, -cos(step));
    }
  } else {
    prone(f, 1);
    f.still = true;
  }
}

/** Optional close-ups for the escalator. The caller can also play the
 * ordinary kneel / pull / cut actions independently on the other cast. */
export function escalator(f: Frame, action: string, u: number, t: number) {
  const [r, l] = f.sides;
  if (action === "teeth") {
    prone(f, 1);
    const gasp = sin(t * .018);
    f.eyes = .4 + .21 * gasp;
    f.nod = .81 + .135 * gasp;
    f.look = .54 + .083 * gasp;
    f.lean = 1.367 + .034 * gasp;
    r.hand.set(-.184, .251, .705);
    r.palm = 0;
    l.hand.set(.419, .092, .861 + .06 * gasp);
    return;
  }

  const caught = action === "catch";
  const grip = caught ? ease(u, .03, .49) : 1;
  sink(f, grip);
  if (caught || action === "tear" || action === "delay") {
    // Both knees strike the landing. Arms close around the shoulders
    // and the rescuer leans back with his weight on his heels.
    const yank = action === "tear" ? ease(u, .29, .63) : .286 * ease(u, .55, .93);
    const impact = sin(PI * ease(u, .39, .61));
    f.hip.y -= .075 * impact;
    f.hip.z -= .093 * yank;
    f.lean += .208 * grip - .827 * yank;
    f.nod += .117 * impact - .36 * yank;
    f.roll = .044 * cos(t * .017);
    f.look = -.23 * grip;
    l.foot.z -= .46 * grip;
    l.toe = 1.33 * grip;
    l.kneel = grip;
    for (let i = 0; i < 2; i++) {
      const s = i * 2 - 1, a = f.sides[i];
      const squeeze = ease(u, .39, .72);
      const width = caught ? .498 - .284 * squeeze : .196;
      a.hand.set(s * width, .676 - .421 * grip + .381 * yank, .24 + .446 * grip - .238 * yank);
      a.elbow.set(s, -.405, -.455);
      a.palm = .42;
    }
  } else if (action === "rub") {
    const pulse = sin(t * .014);
    f.lean = .321; f.nod = .356; f.look = -.103;
    r.hand.set(-.058, .742 + .022 * pulse, .496);
    l.hand.set(.032, .591 + .019 * pulse, .409);
    r.palm = .21;
  } else {
    // The wrist travels down to the switch; on a jam the second blow
    // is distinct and ends on the button instead of passing through it.
    const jam = action === "jam", blade = action === "cut_collar";
    const p = jam ? (u <= .5 ? 2 * u : 2 * u - 1) : u;
    const wind = sin(PI * ease(p, 0, .524)), hit = ease(p, .284, .579);
    const slide = blade ? ease(p, .385, .742) : 0;
    f.turn = .182 - .362 * slide;
    f.lean = .866 - .31 * wind + .155 * hit * (jam ? 1 - ease(p, .71, 1) : 1);
    f.nod = .48 + .152 * hit;
    r.hand.set(-.258 + .475 * slide, .116 + .426 * wind + (blade ? .23 : 0), .74 - .166 * wind);
    r.palm = blade ? 0 : 1;
    l.hand.set(.437, .092, .533);
    l.palm = 1;
  }
}
