import {
  Bone, BoxGeometry, BufferGeometry, Color, Float32BufferAttribute, Mesh, MeshLambertMaterial,
  Skeleton, SkinnedMesh, Sphere, Uint16BufferAttribute, Vector3,
} from "three";

// ONE indexed mesh, one joint per vertex. Hard edges don't bend when the
// elbows flex. All bind matrices are identity in actor space.
export function voxelSkin() {
  const cube = new BoxGeometry();
  const positions: number[] = [], normals: number[] = [], colors: number[] = [];
  const indices: number[] = [], joints: number[] = [], weights: number[] = [];
  const bones: Bone[] = [];
  const floor = new Map<Bone, number[]>();
  const rgb = new Color();

  function part(name: string) {
    const b = new Bone();
    b.name = name;
    bones.push(b);
    floor.set(b, []);
    return b;
  }

  // Pixel grid in units of 4cm. Centers and extents may use half-pixels
  // for very thin edges, reflected light, stitching and other surface details.
  function box(b: Bone, color: number, x: number, y: number, z: number,
    w: number, h: number, d: number, light = 1) {
    const joint = bones.indexOf(b), base = positions.length / 3;
    floor.get(b)!.push(x * .04, y * .04, z * .04, w * .02, h * .02, d * .02);
    const { position: p, normal: n } = cube.attributes;
    rgb.setHex(color);
    for (let i = 0; i < p.count; i++) {
      positions.push((x + p.getX(i) * w) * .04, (y + p.getY(i) * h) * .04, (z + p.getZ(i) * d) * .04);
      normals.push(n.getX(i), n.getY(i), n.getZ(i));
      const shade = light * (n.getY(i) > 0 ? 1.06 : n.getY(i) < 0 ? .53 : n.getX(i) ? .81 : 1);
      colors.push(rgb.r * shade, rgb.g * shade, rgb.b * shade);
      joints.push(joint, 0, 0, 0);
      weights.push(1, 0, 0, 0);
    }
    const ix = cube.index!;
    for (let i = 0; i < ix.count; i++) indices.push(base + ix.getX(i));
  }

  function surface() {
    cube.dispose();
    const geo = new BufferGeometry();
    geo.setIndex(indices);
    geo.setAttribute("position", new Float32BufferAttribute(positions, 3));
    geo.setAttribute("normal", new Float32BufferAttribute(normals, 3));
    geo.setAttribute("color", new Float32BufferAttribute(colors, 3));
    const material = new MeshLambertMaterial({ vertexColors: true, emissive: 0x070915 });
    return { geo, material };
  }

  function accessory() {
    const { geo, material } = surface();
    const mesh = new Mesh(geo, material);
    mesh.castShadow = true;
    mesh.receiveShadow = true;
    return mesh;
  }

  function build() {
    const { geo, material } = surface();
    geo.setAttribute("skinIndex", new Uint16BufferAttribute(joints, 4));
    geo.setAttribute("skinWeight", new Float32BufferAttribute(weights, 4));
    const mesh = new SkinnedMesh(geo, material);
    mesh.name = "costume";
    mesh.add(...bones);
    mesh.bind(new Skeleton(bones));
    // Culling must include raised hands, lunges and prone legs at any time.
    mesh.boundingSphere = new Sphere(new Vector3(0, .93, 0), 2.25);
    mesh.castShadow = mesh.receiveShadow = true;
    return mesh;
  }
  return { part, box, build, accessory, floor };
}
export type Skin = ReturnType<typeof voxelSkin>;

// Project each local box's lowest corner onto actor Y. Unlike a single
// capsule this accounts for backpacks, a protruding visor, the shoe toe
// and the exact thickness of the planted glove. Never lift the root.
export function ground(floor: Skin["floor"], bone: Bone) {
  const bounds = floor.get(bone)!;
  const { x, y, z, w } = bone.quaternion;
  const a = 2 * (x * y + z * w) * bone.scale.x;
  const b = (1 - 2 * (x * x + z * z)) * bone.scale.y;
  const c = 2 * (y * z - x * w) * bone.scale.z;
  const dx = Math.abs(a), dy = Math.abs(b), dz = Math.abs(c);
  let min = bone.position.y;
  for (let i = 0; i < bounds.length; i += 6) {
    const extent = dx * bounds[i + 3] + dy * bounds[i + 4] + dz * bounds[i + 5];
    min = Math.max(min, extent - a * bounds[i] - b * bounds[i + 1] - c * bounds[i + 2]);
  }
  bone.position.y = min;
}
