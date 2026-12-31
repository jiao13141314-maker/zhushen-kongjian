import { CanvasTexture, Color, SRGBColorSpace, Vector3 } from "three";
import { half, salt, type Set3D } from "../kit";

export type Brush = CanvasRenderingContext2D;
export const V = (x: number, y: number, z: number) => new Vector3(x, y, z);
export const tau = 2 * Math.PI;
export const alloy = 0x637c8c, iron = 0x192837, brass = 0xc49355, walnut = 0x69392b;

export function lens(s: Set3D, width: number, height: number, yaw: number, tone: number, z = 0) {
  s.zoom = width;
  s.height = height;
  s.yaw = yaw;
  s.tone = tone;
  s.center = [0, z];
}

// The stage drops rooms from an LRU. These maps belong to this particular
// surface, unlike the kit's shared sign textures and spot sprites.
export function mural(s: Set3D, x: number, y: number, z: number, w: number, h: number,
  pixels: [number, number], paint: (g: Brush) => void, tilt = 0, yaw = 0, lit = false, alpha = 1) {
  const c = document.createElement("canvas");
  [c.width, c.height] = pixels;
  paint(c.getContext("2d")!);
  const texture = new CanvasTexture(c);
  texture.colorSpace = SRGBColorSpace;
  const panel = s.surface(x, y, z, w, h, 0xffffff, alpha, tilt, yaw, texture, lit);
  panel.material.addEventListener("dispose", () => texture.dispose());
  return panel;
}

export function line(g: Brush, color: string, width: number, ...xy: number[]) {
  g.beginPath();
  g.moveTo(xy[0], xy[1]);
  for (let i = 2; i < xy.length; i += 2) g.lineTo(xy[i], xy[i + 1]);
  g.lineWidth = width;
  g.strokeStyle = color;
  g.stroke();
}

export function wash(g: Brush, x: number, y: number, rx: number, ry: number, color: string) {
  g.save();
  g.translate(x,y);
  g.scale(rx,ry);
  const gradient = g.createRadialGradient(0,0,0,0,0,1);
  gradient.addColorStop(0,color);
  gradient.addColorStop(1,"transparent");
  g.fillStyle = gradient;
  g.fillRect(-1,-1,2,2);
  g.restore();
}

export function ink(g: Brush, text: string, x: number, y: number, size: number,
  color: string, face = "Arial, sans-serif") {
  g.fillStyle = color;
  g.textBaseline = "middle";
  g.textAlign = "center";
  g.font = "bold " + size + "px " + face;
  g.fillText(text, x, y);
}

export function arc(g: Brush, x: number, y: number, radius: number, w: number, color: string) {
  g.beginPath();
  g.arc(x, y, radius, 0, tau);
  g.strokeStyle = color;
  g.lineWidth = w;
  g.stroke();
}

type Finish = "oak" | "stone" | "slate" | "concrete" | "road" | "carpet";
// Detail painted in metre coordinates on a shadow-receiving slab. Camera
// movement and lighting affect this exactly as they do the solid props.
export function deck(s: Set3D, back: number, style: Finish, color: number,
  detail: (g: Brush) => void, width = 26, front = 10) {
  const depth = front - back;
  s.b(0,-.17,back + depth/2,width,.33,depth,iron);
  const rand = salt(s.room + ":floor");
  mural(s,0,0,back + depth/2,width,depth,[Math.ceil(width*56), Math.ceil(depth*56)],g => {
    g.scale(g.canvas.width/width, g.canvas.height/depth);
    g.translate(width/2,-back);
    const base = new Color(color);
    g.fillStyle = "#" + base.getHexString();
    g.fillRect(-width/2,back,width,depth);
    const [dx,dz] = {oak:[2.55,.24],stone:[1.25,.9],slate:[1.6,1.52],
      road:[0,0],concrete:[3.2,3.2],carpet:[.82,.82]}[style];
    if (dx) {
      for (let row=0; row*dz < depth; row++) {
        const z = back + row*dz;
        for (let i=-1; i*dx<width; i++) {
          const x = i*dx - width/2 + ((style === "oak" || style === "stone") ? (row%3)*dx/3 : 0);
          g.fillStyle = "#" + base.clone().multiplyScalar(.86 + .27*rand()).getHexString();
          g.fillRect(x,z,dx,dz);
          g.strokeStyle = style === "carpet" ? "#0f172425" : "#0b12244a";
          g.lineWidth = .018;
          g.strokeRect(x,z,dx,dz);
          if (style === "oak") {
            for (let k=0; k<6; k++) {
              g.fillStyle = k%2 ? "#eba57024" : "#34191933";
              g.fillRect(x+rand()*.42,z+.03+rand()*.16,.7+rand()*1.42,.011);
            }
          }
          if (style === "concrete") {
            for (const offset of [.08,dx-.08]) {
              g.fillStyle = "#1a203774";
              g.fillRect(x+offset,z+.07,.035,.035);
            }
          }
        }
      }
    }
    detail(g);
    for (let i=0; i<11800; i++) {
      g.fillStyle = i%2 ? "#0607131a" : "#d1c5af13";
      g.fillRect(rand()*width-width/2,back+rand()*depth,.014+rand()*.052,.018);
    }
    const occlusion = g.createLinearGradient(0,back,0,back+.83);
    occlusion.addColorStop(0,"#050713a0");
    occlusion.addColorStop(1,"#05071300");
    g.fillStyle = occlusion;
    g.fillRect(-width/2,back,width,.83);
  },-half,0,true);
}

export function papers(s: Set3D, x: number, y: number, z: number, rows = 3, yaw = 0) {
  for (let i=0; i<rows; i++) {
    s.b(x+.012*i,y+.014*i,z+.012*i,.43,.012,.56,i%2 ? 0xcdb695 : 0xf7e3bf,yaw+.08*i);
  }
  const a=yaw+.08*(rows-1);
  for (let i=0;i<5;i++) {
    const t=i*.066-.17;
    s.b(x+.012*(rows-1)+t*Math.sin(a),y+.014*rows,z+.012*(rows-1)+t*Math.cos(a),
      i===4?.13:.29,.006,i===0?.054:.016,i===0?0x994238:0x837970,a);
  }
}

export function chair(s: Set3D, x: number, z: number, yaw: number, color: number, height=1.28) {
  const { b, drum } = s;
  const dx=Math.sin(yaw), dz=Math.cos(yaw);
  drum(x,.27,z,.125,.5,alloy);
  for (let i=0; i<3; i++) b(x,.081,z,.7,.07,.06,iron,i*Math.PI/3);
  b(x,.52,z,.67,.17,.61,color,yaw);
  b(x-dx*.3,(height+.52)/2,z-dz*.3,.64,height-.52,.14,color,yaw,-.1);
  for (const j of [-1,1]) {
    b(x+j*.33*dz,.72,z-j*.33*dx,.055,.09,.46,alloy,yaw);
    b(x+j*.33*dz,.64,z-j*.33*dx,.035,.15,.035,alloy);
  }
}

export function notebook(s: Set3D, x: number, y: number, z: number, yaw=0) {
  const { b } = s;
  b(x,y+.023,z,.68,.046,.44,alloy,yaw);
  b(x,y+.05,z,.58,.009,.235,iron,yaw);
  const u=x-Math.sin(yaw)*.24, v=z-Math.cos(yaw)*.24;
  b(u,y+.248,v,.68,.43,.05,iron,yaw,-.26);
  s.surface(u+.03*Math.sin(yaw),y+.25,v+.03*Math.cos(yaw),.61,.36,0x5994ad,1,-.26,yaw);
  for(let k=0;k<3;k++) b(u+.04*Math.sin(yaw),y+.25+k*.063,v+.04*Math.cos(yaw)-k*.016,
    .34+k*.08,.017,.016,0xbeddde,yaw);
}
