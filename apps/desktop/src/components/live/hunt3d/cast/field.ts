import type { Frame } from "./rig";
import { floorWork } from "./floor";

const { sin, cos, PI } = Math;
const tau = 2 * PI;
function ease(u: number, from: number, to: number) {
  const x = Math.min(1, Math.max(0, (u - from) / (to - from)));
  return x * x * (3 - 2 * x);
}
function recoil(u: number, when: number) {
  return ease(u, when - .034, when + .024) - ease(u, when + .024, when + .258);
}

// Hold the same upper-body line across a cut from aim to shoot.
// Recoil is visual only. No hit, damage, ammunition or outcome is inferred.
function sights(f: Frame, u: number, t: number, shoot: boolean, dual: boolean) {
  const raise = shoot ? 1 : ease(u, .01, .49);
  const primary = shoot ? recoil(u, .32) : 0, second = shoot && dual ? recoil(u, .634) : 0;
  const force = primary + second;
  const [r, l] = f.sides;
  f.hip.set(.022 * second - .025 * primary, .693, -.039 * force);
  f.lean = .235 - .202 * force;
  f.nod = -.155 - .042 * force;
  f.roll = .043 * (primary - second);
  f.turn = (dual ? .024 : .152) + .167 * (second - primary);
  f.look = -f.turn + .042 * sin(t * .0037);
  f.tilt = dual ? 0 : .11;
  f.swing = .282 + .255 * force;
  r.foot.set(-.277, 0, -.223);
  l.foot.set(.244, 0, .27);
  r.turn = -.37;
  l.turn = .064;
  const h = .956 + .338 * raise + .009 * sin(.006 * t);
  const z = .425 + .404 * raise;
  r.hand.set(dual ? -.369 : -.159, h + .143 * primary, z - .212 * primary);
  l.hand.set(dual ? .369 : .018, h - (dual ? .056 : .109) + .151 * (dual ? second : primary),
    z - (dual ? .064 : .082) - .191 * (dual ? second : primary));
  r.elbow.set(-.85, -.83, -.18);
  l.elbow.set(.88, -.92, -.22);
  r.palm = l.palm = 1;
  r.pitch = .41 * (1 - raise) - .408 * primary;
  l.pitch = .41 * (1 - raise) - .408 * (dual ? second : primary);
}

function flight(f: Frame, action: string, u: number, t: number) {
  const [r, l] = f.sides;
  if (action === "glide") {
    // Boot tips trail the pelvis. Hands bank with the wing leading edge.
    const turn = sin(t * .0034) * .171 + .184 * sin(tau * u);
    const dive = .22 * sin(PI * u);
    f.lean = 1.452 + dive;
    f.roll = .04 * cos(t * .0029);
    f.turn = .046 * sin(t * .003);
    f.hip.set(0, .89 + .062 * cos(t * .004), 0);
    f.nod = .132 + .29 * dive;
    f.look = -turn * .76;
    f.tilt = turn;
    f.swing = 1.24;
    f.bank = turn;
    for (let i = 0; i < 2; i++) {
      const s = i * 2 - 1, a = f.sides[i];
      a.hand.set(.969 * s, .89 + .49 * cos(f.lean) - turn * s, .277);
      a.elbow.set(s, .6, -.56);
      a.foot.set(.324 * s, .59 + .061 * sin(.007 * t + s) + .271 * dive - .35 * turn * s, -.641);
      a.toe = 1.34;
      a.knee.set(.16 * s, -1, .26);
    }
  } else {
    // Descent is applied by the stage. The upper grip keeps the same X/Z
    // as the brake hand while a boot reaches out for the next wall plant.
    const cycle = t * .0078, drop = sin(tau * ease(u, .05, .88));
    f.hip.set(0, .744 + .045 * drop, -.146);
    f.lean = -.454 + .126 * drop;
    f.nod = .178 + .131 * sin(cycle);
    f.roll = .066 * cos(cycle);
    f.turn = .073;
    f.swing = -.28;
    r.hand.set(.024, .894 + .115 * drop, .115);
    l.hand.set(.024, 1.386 + .088 * drop, .115);
    r.elbow.set(-1, -.14, -.66);
    l.elbow.set(.78, -.3, -.56);
    for (let i = 0; i < 2; i++) {
      const s = i * 2 - 1, a = f.sides[i];
      a.foot.set(.248 * s, .325 + .075 * s * sin(cycle), .353 + .119 * cos(cycle) * s);
      a.toe = -.655;
      a.knee.set(.38 * s, 1, .61);
    }
  }
}

export function fieldAction(f: Frame, action: string, u: number, t: number, dual: boolean) {
  const [r, l] = f.sides;
  const breathe = sin(t * .0038);
  switch (action) {
    case "aim": case "shoot":
      sights(f, u, t, action === "shoot", dual);
      break;
    case "handover": {
      const extend = ease(u, .057, .605), give = ease(u, .73, .96);
      f.lean = .065 + .224 * extend;
      f.turn = .252 * extend;
      f.nod = .183 - .367 * extend;
      f.look = -f.turn;
      f.hip.z = .068 * extend;
      l.foot.z = .207;
      r.hand.set(-.138, 1.016 + .116 * extend - .062 * give, .41 + .521 * extend);
      l.hand.set(.122 + .259 * extend, .957 - .239 * extend, .333 - .159 * extend);
      r.palm = 1;
      r.pitch = -.217 + .28 * extend;
      break;
    }
    case "inspect": {
      const raise = ease(u, .03, .435), scan = sin(ease(u, .29, .926) * tau);
      f.lean = .16;
      f.nod = .22 + .187 * raise - .092 * scan;
      f.look = .148 * scan;
      f.tilt = .089 * breathe;
      f.hip.y = .768;
      r.hand.set(-.177, .814 + .243 * raise, .626 + .087 * raise);
      l.hand.set(.174, .81 + .241 * raise, .625 + .084 * raise);
      r.palm = l.palm = 1;
      r.pitch = -.152 - .147 * raise;
      break;
    }
    case "cover": {
      const hide = ease(u, 0, .28), peek = sin(PI * ease(u, .444, .949));
      f.hip.set(-.151 * peek, .711 - .284 * hide + .073 * peek, -.107);
      f.lean = .196 + .671 * hide - .26 * peek;
      f.turn = -.286 * peek;
      f.roll = .218 * peek;
      f.nod = .369 * hide - .422 * peek;
      f.look = -.34 * peek;
      f.swing = .495 * hide;
      r.foot.set(-.326, 0, -.19);
      r.toe = .928 * hide;
      l.foot.set(.267, 0, .183);
      r.knee.set(-.48, -.42 * hide, 1);
      l.knee.set(.54, 0, 1);
      r.hand.set(-.358, .64 - .526 * hide, .305 + .194 * hide);
      r.palm = hide;
      l.hand.set(.352 - .134 * hide, .959 - .089 * hide, .417 + .294 * hide);
      break;
    }
    case "glide": case "rappel":
      flight(f, action, u, t);
      break;
    case "drive": {
      const steer = .431 * sin(.004 * t) + .146 * sin(tau * u);
      f.hip.set(0, .509, -.19);
      f.lean = .118 + .014 * breathe;
      f.nod = -.209;
      f.turn = .165 * steer;
      f.look = steer * .271;
      f.roll = -.13 * steer;
      for (let i = 0; i < 2; i++) {
        const s = i * 2 - 1, a = f.sides[i];
        a.foot.set(.163 * s, .027, .293 + .044 * s);
        a.knee.set(.09 * s, .871, .69);
        a.hand.set(s * .286 * cos(steer), .914 + s * .286 * sin(steer), .428 - .052 * s * sin(steer));
        a.elbow.set(.82 * s, -1, -.075);
      }
      break;
    }
    case "tend": {
      floorWork(f, "kneel", u, t);
      const press = sin(PI * ((3 * u) % 1)) ** 2;
      f.hip.x = 0;
      f.lean = .975 + .163 * press;
      f.turn = .015;
      f.nod = .683 + .181 * press;
      f.roll = -.033 + .047 * press;
      r.palm = l.palm = 1;
      r.hand.set(-.11, .251 - .124 * press, .664);
      l.hand.set(.1, .297 - .124 * press, .596);
      break;
    }
    case "restrain": {
      const jerk = sin(t * .018) * (.18 + .82 * sin(PI * u)), strain = sin(PI * u);
      f.hip.set(.037 * jerk, .657 - .062 * strain, -.049);
      f.turn = .272 * jerk;
      f.lean = .274 - .52 * strain + .139 * jerk;
      f.roll = .168 * jerk;
      f.nod = -.155 + .368 * jerk;
      f.tilt = -.237 * jerk;
      f.eyes = .28 * strain;
      r.foot.x = -.273;
      l.foot.x = .257;
      r.hand.set(-.105 + .084 * jerk, .81 + .129 * strain, .442 - .186 * strain);
      l.hand.set(.105 + .084 * jerk, .823 + .129 * strain, .442 - .186 * strain);
      r.palm = l.palm = 1;
      break;
    }
    case "horror": {
      const start = ease(u, .02, .215), crumple = ease(u, .27, .77);
      const tremor = sin(t * .042) * .055 * start;
      f.hip.set(tremor, .775 - .294 * crumple, -.097);
      f.lean = -.334 * start + 1.213 * crumple;
      f.nod = -.525 * start + .998 * crumple + tremor;
      f.tilt = tremor * 1.87;
      f.eyes = .85 * crumple;
      f.temples = ease(u, .075, .284);
      f.roll = -.142 * start + .269 * crumple + tremor;
      for (let i = 0; i < 2; i++) {
        const s = i * 2 - 1, a = f.sides[i];
        a.foot.set(s * .225, 0, s * .161);
        a.toe = i ? 0 : crumple * .82;
        a.hand.set(s * (.425 + tremor), .726 + .675 * start - .672 * crumple, .216 - .42 * start + .864 * crumple);
        a.elbow.set(s, -.75, -.13);
      }
      break;
    }
    case "use": {
      const reach = ease(u, .03, .435) - ease(u, .78, 1);
      const press = sin(PI * ease(u, .341, .669));
      f.turn = .287 * reach;
      f.look = -f.turn;
      f.lean = .069 + .191 * reach;
      f.nod = .138 + .097 * press;
      r.hand.set(-.17, .823 + .29 * reach - .144 * press, .349 + .351 * reach + .191 * press);
      r.palm = 1;
      r.pitch = .366 * (1 - reach);
      l.hand.set(.447, .736 + .111 * reach, .205 + .208 * reach);
      break;
    }
    default: return false;
  }
  return true;
}

// These are habitual stances, not reactions to off-screen events.
export function rest(f: Frame, t: number, breath: number) {
  const [r, l] = f.sides;
  const shift = .017 * breath;
  switch (f.role) {
    case "李鸿瑞":
      f.turn += .119;
      f.hip.x = .043;
      r.hand.set(-.19, 1.123 + shift, .306);
      break;
    case "马尔斯":
    case "哈珀":
      f.nod -= .097;
      f.look *= .63;
      r.hand.set(.149, 1.014 + shift, .345);
      l.hand.set(-.114, 1.11 + shift, .244);
      break;
    case "胖子":
      f.lean += .104;
      f.hip.z = -.044;
      f.nod += .056;
      r.foot.x = -.255;
      l.foot.x = .254;
      r.hand.set(-.31, .91 + shift, .365);
      l.hand.set(.446, .71 + shift, .21);
      break;
    case "黑水仙":
      f.turn -= .26;
      f.look += .238;
      f.roll = .095;
      f.hip.x = .071;
      l.hand.set(.324, .924 + shift, .047);
      break;
    case "大师兄":
    case "守卫":
      r.foot.set(-.234, 0, -.174);
      l.foot.set(.238, 0, .164);
      f.hip.y -= .064;
      f.lean += .103;
      f.turn += .126;
      r.hand.set(-.361, .821 + shift, .206);
      l.hand.set(.365, .876 - shift, .21);
      break;
    case "黄亚健":
    case "威廉":
      f.turn -= .12;
      f.nod -= .078;
      l.hand.set(.122, .842 + shift, -.335);
      r.hand.set(-.09, .785, -.338);
      break;
    case "执行官":
      f.tilt -= .122;
      f.lean += .167;
      f.look += .11 * sin(t * .0065);
      r.hand.set(-.109, 1.098 + .017 * sin(.03 * t), .431);
      break;
    case "埃德加":
    case "老贺":
      f.lean += .107;
      r.hand.set(-.146, .919 + shift, .376);
      f.look += .068;
      break;
    case "秘书":
    case "市长":
      r.hand.set(-.046, .932 + shift, .345);
      l.hand.set(.073, .813 + shift, .321);
      break;
    case "深潜者":
      f.lean += .26;
      f.nod -= .129;
      f.tilt += .174;
      f.hip.y -= .13;
      r.hand.set(-.41, .678 + shift, .594);
      l.hand.set(.406, .781 - shift, .49);
      break;
    case "女警":
    case "程诺":
      f.lean += .053;
      f.turn -= .091;
      l.hand.set(.229, 1.165 + shift, .319);
      break;
    case "操作员":
    case "看护员":
      f.lean += .071;
      f.look *= 1.75;
      f.nod += .112;
      break;
    case "拉里":
      f.roll -= .07;
      f.hip.x = -.061;
      f.lean += .034;
      break;
  }
}
