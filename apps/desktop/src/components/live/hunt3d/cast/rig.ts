import { Bone, Matrix4, Object3D, Quaternion, Vector3 } from "three";
import { ground, voxelSkin } from "./mesh";
import { outfitModel, type Outfit } from "./costume";

const V = () => new Vector3();
const sides = [-1, 1] as const;
function targets() {
  return {
    foot: V(), toe: 0, turn: 0,
    hand: V(), palm: 0, pitch: 0, elbow: V(), knee: V(), kneel: 0,
  };
}

export function rig(outfit: Outfit) {
  const skin = voxelSkin();
  const { part, floor } = skin;
  const hip = part("hips"), chest = part("chest"), head = part("head");
  const trim = part("trim"), jaw = part("mouth"), lids = part("eyelids");
  const limbs = sides.map(sign => {
    const side = sign > 0 ? "left" : "right";
    const grip = new Object3D();
    grip.name = side + "Hand";
    const hand = part(side + "Glove");
    hand.add(grip);
    return {
      sign, grip, hand, arm: part(side + "Arm"), fore: part(side + "Forearm"),
      thigh: part(side + "Thigh"), shin: part(side + "Shin"), foot: part(side + "Foot"),
    };
  });
  outfitModel(skin, outfit, { hip, chest, head, trim, jaw, lids, limbs });
  const mesh = skin.build();
  mesh.scale.setScalar(.952 * outfit.height);
  const frame = {
    hip: V(), lean: 0, turn: 0, roll: 0, look: 0, nod: 0, tilt: 0, swing: 0,
    still: false, eyes: 0, bank: 0, temples: 0, role: outfit.role, sides: sides.map(targets),
  };
  const axis = V(), normal = V(), bend = V(), joint = V(), up = V(), along = V(), across = V();
  const matrix = new Matrix4();

  // The long axis of each piece is -Y. Use one hinge plane for both
  // halves, even at full extension, so cuffs never spin around a wrist.
  function segment(bone: Bone, start: Vector3, end: Vector3, length: number) {
    bone.position.copy(start);
    up.subVectors(start, end);
    const size = Math.max(.001, up.length());
    up.divideScalar(size);
    bone.scale.y = size / length;
    along.crossVectors(normal, up);
    bone.quaternion.setFromRotationMatrix(matrix.makeBasis(normal, up, along));
  }

  function solvePair(a: Bone, b: Bone, start: Vector3, end: Vector3, pole: Vector3,
    length: number, clearance: number, planted = 0) {
    axis.subVectors(end, start);
    const half = Math.max(.001, axis.length()) * .5;
    axis.multiplyScalar(.5 / half);
    normal.crossVectors(pole, axis);
    if (normal.lengthSq() < .00001) normal.set(1, 0, 0).projectOnPlane(axis);
    normal.normalize();
    bend.crossVectors(axis, normal);
    joint.lerpVectors(start, end, .5)
      .addScaledVector(bend, Math.sqrt(Math.max(0, length * length - half * half)));
    const settle = Math.max(0, planted * 3 - 2);
    joint.y = Math.max(clearance, joint.y + (clearance - joint.y) * settle);
    // Rebuild the hinge after ground contact pushes the knee up.
    across.subVectors(joint, start).cross(axis);
    if (across.lengthSq() > .000001) normal.copy(across).normalize();
    segment(a, start, joint, length);
    segment(b, joint, end, length);
    if (start.y < .65) ground(floor, a);
    if (joint.y < .48 || end.y < .36) ground(floor, b);
  }

  const start = V(), sole = V(), wrist = V();
  function solve(t: number, seed: number, talking: boolean) {
    const f = frame, time = t + seed * 127;
    hip.position.copy(f.hip);
    hip.rotation.set(f.lean * .7, f.turn * .56, f.roll * .6, "YXZ");
    if (hip.position.y < .34) ground(floor, hip);
    chest.position.copy(f.hip);
    chest.rotation.set(f.lean, f.turn, f.roll, "YXZ");
    if (f.bank) chest.rotateY(f.bank);
    if (chest.position.y < .52) ground(floor, chest);
    head.position.set(0, .55, .018).applyQuaternion(chest.quaternion).add(chest.position);
    const voice = talking && !f.still ? Math.sin(time * .018) * .5 + Math.sin(time * .031) * .5 : 0;
    head.rotation.set(f.nod + voice * .064, f.turn + f.look, f.tilt + f.roll * .68, "YXZ");
    head.position.add(start.set(0, .338, .013).applyQuaternion(head.quaternion));
    if (head.position.y < .72) ground(floor, head);
    const closed = f.still || time % 3860 < 105;
    jaw.position.copy(head.position);
    jaw.quaternion.copy(head.quaternion);
    lids.position.copy(head.position);
    lids.quaternion.copy(head.quaternion);
    jaw.translateY(-.116);
    jaw.scale.y = 1 + Math.max(0, voice) * 2.2;
    if (!closed) lids.translateZ(-.124 * (1 - f.eyes));
    lids.translateY(.008);
    lids.scale.y = closed ? 1 : Math.max(.02, f.eyes);
    if (head.position.y < .64) {
      ground(floor, jaw);
      ground(floor, lids);
    }
    const tail = outfit.tail;
    const parent = tail ? head : chest;
    const ghost = outfit.kit === "double";
    trim.position.set(ghost ? 0 : tail ? .049 : -.197, tail ? .212 : .51, tail ? -.443 : -.25)
      .applyQuaternion(parent.quaternion).add(parent.position);
    trim.rotation.set(.32 + f.swing * .69 + Math.max(0, f.lean) * .36, f.turn, (tail ? .69 : ghost ? 0 : -.47) + f.roll * .4, "YXZ");
    ground(floor, trim);

    for (let i = 0; i < 2; i++) {
      const { sign: s, thigh, shin, foot, arm, fore, hand } = limbs[i], a = f.sides[i];
      const pitch = a.toe;
      foot.rotation.set(pitch, a.turn, 0, "YXZ");
      // Input is sole clearance; keep the toe (or heel) on the ground as the ankle rolls.
      foot.position.copy(a.foot);
      foot.position.y = 0;
      ground(floor, foot);
      foot.position.y += a.foot.y;
      sole.copy(foot.position);
      start.set(s * .139 * outfit.width, 0, 0).applyQuaternion(hip.quaternion).add(hip.position);
      solvePair(thigh, shin, start, sole, a.knee, .366, .14, a.kneel);

      start.set(s * .322 * outfit.width, .463, .006).applyQuaternion(chest.quaternion).add(chest.position);
      wrist.copy(a.hand);
      // Let both hands follow a pitching head through the shock and slump.
      if (f.temples) {
        along.set(s * .426, -.016, .037).applyQuaternion(head.quaternion).add(head.position);
        wrist.lerp(along, f.temples);
      }
      // During a swing the shoulder stops driving just before the fist.
      // A planted palm retains its height even if the reach is too long.
      wrist.sub(start);
      if (a.palm && wrist.lengthSq() > .72 * .72) {
        const reach = Math.sqrt(Math.max(0, .72 * .72 - wrist.y * wrist.y));
        const ratio = reach / Math.max(.001, Math.hypot(wrist.x, wrist.z));
        wrist.x *= ratio;
        wrist.z *= ratio;
      } else wrist.clampLength(0, .72);
      wrist.add(start);
      solvePair(arm, fore, start, wrist, a.elbow, .356, .133);
      hand.position.copy(wrist);
      hand.quaternion.copy(fore.quaternion);
      hand.rotateX(Math.PI / 2);
      if (a.palm) hand.quaternion.slerp(matrixPalm, a.palm);
      if (a.pitch) hand.rotateX(a.pitch);
      if (hand.position.y < .46) ground(floor, hand);
    }
  }
  const matrixPalm = new Quaternion();
  return { mesh, frame, solve, chest, leftHand: limbs[1].grip, rightHand: limbs[0].grip };
}
export type Frame = ReturnType<typeof rig>["frame"];
