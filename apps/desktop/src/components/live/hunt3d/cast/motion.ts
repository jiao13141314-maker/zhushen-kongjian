import { escalator, floorWork } from "./floor";
import { work } from "./interaction";
import { fieldAction, rest } from "./field";
import type { Frame } from "./rig";

const { sin, cos, PI, max } = Math;
const tau = 2 * PI;
const groundActions = new Set(["drag", "fall", "kneel", "down", "still", "crawl", "rise", "breath"]);
const closeUps = new Set(["teeth", "catch", "rub", "tear", "delay", "brake", "jam", "cut_collar"]);
const clamp = (n: number) => Math.min(1, max(0, n));
function ramp(x: number, a: number, b: number) {
  const v = clamp((x - a) / (b - a));
  return v * v * (3 - 2 * v);
}

/** Absolute samples. Seeking a caption, pausing and switching cameras all
 * give the same pose, with no reliance on previous frames or a wall clock. */
export function move(f: Frame, action: string, u: number, t: number, seed: number, ghost: boolean) {
  const breath = sin(.0029 * t + seed);
  const wave = sin(.0017 * t + seed);
  f.hip.set(0, .813 + .009 * breath, 0);
  f.lean = .034;
  f.roll = 0;
  f.turn = wave * .046;
  f.look = sin(t * .00134 + seed) * .117;
  f.tilt = .026 * wave;
  f.nod = -.224 + .022 * breath;
  f.swing = .07 * wave;
  f.still = false;
  f.eyes = 0;
  f.bank = 0;
  f.temples = 0;
  for (let i = 0; i < 2; i++) {
    const s = i * 2 - 1, a = f.sides[i];
    a.foot.set(s * .173, 0, s * .054);
    a.turn = s * .127;
    a.toe = a.palm = a.kneel = a.pitch = 0;
    a.knee.set(s * .26, 0, 1);
    a.hand.set(s * (.389 + .009 * wave), .652 + .016 * breath, .17 + .06 * s);
    a.elbow.set(s * .32, -.36, -1);
  }

  if (f.role && action === "idle") return rest(f, t, breath);
  if (fieldAction(f, action, u, t, f.role === "大师兄")) return;
  if (closeUps.has(action)) return escalator(f, action, u, t);
  if (groundActions.has(action)) {
    floorWork(f, action, u, t);
    return;
  }
  if (work(f, action, u, t)) return;
  if (action === "run" || action === "creep" || action === "escape") {
    const low = action === "creep";
    const cycle = t / (low ? 1110 : 548) + seed / 97;
    const pulse = sin(cycle * tau);
    const step = cos(cycle * tau * 2);
    f.hip.set(.043 * pulse, (low ? .625 : .767) - step * .049, 0);
    f.lean = (low ? .55 : .38) + .037 * step;
    f.turn = -.21 * cos(cycle * tau);
    f.roll = pulse * .083;
    f.nod = low ? -.08 : -.19;
    f.look = -.62 * f.turn;
    f.swing = (low ? .45 : 1) + .18 * step;
    for (let i = 0; i < 2; i++) {
      const s = i * 2 - 1, a = f.sides[i];
      const p = (cycle + i * .5) % 1, stance = low ? .6 : .399;
      const swing = clamp((p - stance) / (1 - stance));
      const reach = low ? .23 : .366;
      const z = reach * (p < stance ? 1 - 2 * p / stance : -cos(PI * swing));
      const lift = sin(PI * swing);
      a.foot.set(.135 * s, (low ? .091 : .315) * lift * (1 + .32 * sin(tau * swing)), z);
      a.toe = low ? .17 * lift : .9 * lift * (1 - swing);
      const armSwing = reach * cos(tau * (p + .05));
      a.hand.set(s * .377 + .045 * pulse, f.hip.y + .105 + 1.12 * max(0, -armSwing),
        (low ? .452 : .332) - 1.19 * armSwing);
      a.elbow.set(s * .49, -.68, -.93);
    }
  } else evasive(f, action, u, t, ghost);
}

function evasive(f: Frame, action: string, u: number, t: number, ghost: boolean) {
  const r = f.sides[0], l = f.sides[1];
  if (action === "crouch" || action === "hide") {
    f.hip.set(0, .453 + .015 * cos(t * .006), -.122);
    f.lean = .68;
    f.nod = .032;
    f.look = .41 * sin(t * .003);
    f.swing = .63;
    r.knee.set(-.66, 0, 1);
    l.knee.set(.66, 0, 1);
    r.foot.set(-.269, 0, -.165);
    r.toe = .535;
    l.foot.set(.256, 0, .18);
    r.hand.set(-.497, .14, .259);
    r.palm = .88;
    l.hand.set(.312, .768, .566);
  } else if (action === "stumble") {
    const hit = ramp(u, .0, .17), flinch = hit - ramp(u, .19, .53);
    const reel = hit - ramp(u, .48, 1), buckle = sin(PI * ramp(u, .17, .86));
    f.hip.set(-.15 * flinch, .81 - .265 * buckle, -.16 * reel);
    f.lean = -.286 * flinch + .61 * buckle;
    f.turn = -.7 * reel;
    f.roll = .31 * reel;
    f.look = .51 * reel;
    f.eyes = .94 * flinch;
    f.nod = -.173 - .37 * flinch + .56 * buckle;
    f.swing = .574 * reel;
    r.foot.z -= .35 * ramp(u, .13, .47) * (1 - ramp(u, .66, 1));
    r.foot.y = .207 * sin(PI * ramp(u, .13, .47)) + .08 * sin(PI * ramp(u, .66, 1));
    l.foot.y = .107 * sin(PI * ramp(u, .51, .83));
    l.foot.z -= .142 * ramp(u, .51, .83);
    r.hand.set(-.451 - .26 * flinch, .694 + .488 * flinch - .325 * buckle, .31 + .19 * flinch);
    l.hand.set(.329 - .26 * buckle, .694 + .522 * hit - .284 * buckle, .329 + .148 * buckle);
  } else if (action === "pounce") {
    const fold = ramp(u, 0, .205) - ramp(u, .2, .42);
    const dive = sin(PI * ramp(u, .222, .743)), land = sin(PI * ramp(u, .654, 1));
    const lunge = ramp(u, .21, .43) - ramp(u, .754, 1);
    f.hip.set(0, .748 - .313 * fold + .304 * dive - .254 * land, .12 * lunge);
    f.lean = .26 + .38 * fold + .632 * lunge + .43 * land;
    f.roll = .133 * lunge;
    f.nod = -.18 + .365 * fold + .272 * land;
    f.look = .07;
    f.swing = .96 * lunge;
    for (let i = 0; i < 2; i++) {
      const a = f.sides[i], s = i * 2 - 1;
      a.foot.set(s * (.18 + .123 * land), .628 * dive, s * .24 - .323 * dive);
      a.toe = dive;
      a.hand.set(s * (.352 + .238 * fold + .186 * land + .161 * sin(PI * lunge)), 1.02 - .52 * fold + .47 * dive - .786 * land,
        .324 - .608 * fold + .85 * lunge + .142 * land);
      a.elbow.set(s, -.12, -1);
      a.palm = land;
    }
  } else if (action === "swim") {
    const phase = t * .0069;
    f.hip.set(0, .397 + .065 * sin(phase * 2), 0);
    f.lean = 1.484;
    f.roll = .52 * sin(phase);
    f.nod = .27 + .293 * sin(phase);
    f.look = .826 * cos(phase);
    f.swing = 1.518;
    for (let i = 0; i < 2; i++) {
      const s = i * 2 - 1, a = f.sides[i], stroke = phase + PI * i;
      a.hand.set(s * (.468 + .14 * cos(stroke)), .406 + .358 * sin(stroke), .461 + .68 * cos(stroke));
      a.elbow.set(s, .22 * sin(stroke), -.29);
      a.foot.set(s * .168, .144 + .129 * sin(phase * 2 + PI * i), -.656);
      a.toe = 1.31;
      a.knee.set(s * .1, -1, .25);
    }
  } else if (action === "hang" || action === "climb") {
    const climbing = action === "climb", cycle = t / (climbing ? 983 : 1702);
    const swing = sin(cycle * tau);
    f.hip.set(.087 * swing, .846 + .046 * cos(cycle * tau * 2), -.09);
    f.lean = .127;
    f.nod = -.515;
    f.roll = .095 * swing;
    f.look = .155 * swing;
    for (let i = 0; i < 2; i++) {
      const s = i * 2 - 1, a = f.sides[i], p = (cycle + i * .5) % 1;
      const step = p < .6 ? 1 - p / .3 : -cos(PI * (p - .6) / .4);
      const away = sin(PI * clamp((p - .6) / .4));
      a.hand.set(s * .381, climbing ? 1.629 + .196 * step : 1.936, climbing ? .371 - .144 * away : .208);
      a.elbow.set(s * .782, .32, -1);
      a.foot.set(.182 * s, climbing ? .302 - .213 * step : .041 + .038 * s * swing, climbing ? .199 - .133 * away : -.135 + .134 * s * swing);
      a.toe = climbing ? .117 : .947;
    }
  } else if (action === "fear" || ghost) {
    const shock = sin(PI * ramp(u, 0, .58)), shakes = sin(t * .043);
    f.nod = ghost ? -.376 + .091 * sin(.004 * t) : -.282 - .074 * shock;
    f.lean = ghost ? .173 + .073 * cos(t * .003) : -.12 - .166 * shock;
    f.roll = ghost ? .13 * sin(t * .005) : .046 * shakes;
    f.tilt = ghost ? .24 + .157 * cos(.002 * t) : .085;
    f.hip.y -= ghost ? .05 : .127 * shock;
    if (ghost) f.swing = .41;
    for (let i = 0; i < 2; i++) {
      const a = f.sides[i], s = i * 2 - 1;
      if (ghost) a.hand.set(.387 * s, .692 + .071 * sin(.005 * t) * s, .35 + .186 * s);
      else a.hand.set(.342 * s + .024 * shakes, 1.343 + .091 * s + .026 * shakes, .39 - .121 * shock);
    }
  }
}
