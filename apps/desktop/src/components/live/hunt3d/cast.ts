import { Group, Object3D } from "three";
import { dress } from "./cast/costume";
import { rig } from "./cast/rig";
import { move } from "./cast/motion";
import { equipment } from "./cast/gear";

export type Actor3D = {
  root: Group;
  leftHand: Object3D;
  rightHand: Object3D;
  pose: (action: string, u: number, t: number, talking?: boolean) => void;
  dispose: () => void;
};

/** Y up, facing +Z. Left is the character's own left (+X). Tools may
 * be parented to the grip sockets. Their local +Z points out of the fist.
 * The stage owns root transforms and the lifetime of its attached props.
 * Attach a prop before pose() to suppress that hand's default equipment.
 * The high rappel grip is leftHand, the handover grip is rightHand.
 * The glide pose already pitches the torso. Translate root along the path. */
export function makeActor(name: string, kind: "player" | "npc" | "ghost", index: number): Actor3D {
  const root = new Group();
  root.name = name;
  const outfit = dress(name, kind, index);
  const { mesh, leftHand, rightHand, chest, frame, solve } = rig(outfit);
  const props = equipment(outfit, chest, rightHand, leftHand);
  root.add(mesh);
  const seed = (Math.abs(index) * 37 + name.charCodeAt(0) % 29 || 0) % 97;
  const ghost = outfit.kit === "double";
  function pose(action: string, u: number, t: number, talking = false) {
    if (disposed) return;
    move(frame, action, Math.max(0, Math.min(1, u)), t, seed, ghost);
    solve(t, seed, talking && action !== "down" && action !== "still");
    props.sync(action);
  }

  let disposed = false;
  function dispose() {
    if (disposed) return;
    disposed = true;
    props.dispose();
    root.removeFromParent();
    mesh.skeleton.dispose();
    mesh.geometry.dispose();
    mesh.material.dispose();
  }
  pose("idle", 0, 0);
  return { root, leftHand, rightHand, pose, dispose };
}
