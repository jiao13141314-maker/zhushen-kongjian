// Geometry is built in metres. The fixed scenery of each room is baked into
// one coloured shell per motion group. The action and the camera remain 3D.
import * as T from "three";
const TAU=Math.PI*2;
export const half=Math.PI/2;
export type Point=[number,number];
type RGB=number|string;
type Zone={x:number;z:number;w:number;d:number};
export type Dressing={kind:string,group:T.Group,base:T.Vector3,data?:number};
const cube=new T.BoxGeometry(1,1,1).toNonIndexed();
const drum=new T.CylinderGeometry(.5,.5,1,10).toNonIndexed();
const ball=new T.IcosahedronGeometry(.5,0);
const plane=new T.PlaneGeometry(1,1);
const a=new T.Vector3(),v=new T.Vector3(),c=new T.Color(),angles=new T.Euler(),mat=new T.Matrix4(),q=new T.Quaternion();
type Batch={pos:number[],normal:number[],color:number[]};
const maps=new Map<string,T.CanvasTexture>();
const map=(key:string,w:number,h:number,fn:(g:CanvasRenderingContext2D)=>void)=>{
  let m=maps.get(key);if(m)return m;
  const cn=document.createElement("canvas");cn.width=w;cn.height=h;
  fn(cn.getContext("2d")!);
  m=new T.CanvasTexture(cn);m.colorSpace=T.SRGBColorSpace;
  m.magFilter=T.LinearFilter;m.minFilter=T.LinearMipMapLinearFilter;
  maps.set(key,m);return m;
};
export const clearMaps=()=>{for(const m of maps.values())m.dispose();maps.clear()};
export function salt(s:string) {
  let i=17;for(const ch of s)i=(Math.imul(i,33)+ch.charCodeAt(0))>>>0;
  return ()=>((i=Math.imul(i,1664525)+1013904223)>>>0)/4294967296;
}
export function halo(texture="halo",flat=false) {
  return map(texture,128,128,g=>{
    const gl=g.createRadialGradient(64,64,0,64,64,64);
    gl.addColorStop(0,"#ffffffff");gl.addColorStop(flat?.64:.25,flat?"#ffffffdc":"#ffffff81");gl.addColorStop(.86,"#ffffff15");
    gl.addColorStop(1,"#ffffff00");g.fillStyle=gl;g.fillRect(0,0,128,128);
  })
}
export function spot(color:RGB,size:number,opacity:number,zStretch=1,add=true) {
  const material=new T.MeshBasicMaterial({map:halo(add?"halo":"foot",!add),color,transparent:true,
    opacity,depthWrite:false,side:T.DoubleSide,blending:add?T.AdditiveBlending:T.NormalBlending});
  const o=new T.Mesh(plane,material);o.rotation.x=-half;o.scale.set(size,size*zStretch,1);
  o.renderOrder=add?2:1;return o
}
export class Set3D {
  root=new T.Group();
  things:Dressing[]=[];
  walls:Zone[]=[];
  batches=new Map<T.Group,Batch>();
  materials=new Set<T.Material>();
  geos=new Set<T.BufferGeometry>();
  parent=this.root;
  rand:()=>number;
  color=0x9ac6df;
  tone=1;
  zoom=17.4;
  center:Point=[0,.35];
  height=15;
  yaw=.135;
  constructor(public room:string){this.rand=salt(room)}
  track(kind:string,x:number,y:number,z:number,fn:()=>void,data?:number){
    const prev=this.parent,o=new T.Group();o.position.set(x,y,z);o.name=kind;prev.add(o);this.parent=o;
    fn();this.parent=prev;this.things.push({kind,group:o,base:o.position.clone(),data});return o;
  }
  private solid(geo:T.BufferGeometry,x:number,y:number,z:number,w:number,h:number,d:number,col:RGB,
      yaw=0,rx=0,rz=0){
    let batch=this.batches.get(this.parent);
    if(!batch){batch={pos:[],normal:[],color:[]};this.batches.set(this.parent,batch)}
    q.setFromEuler(angles.set(rx,yaw,rz,"YXZ"));
    mat.compose(v.set(x,y,z),q,a.set(w,h,d));c.set(col);
    const {position:p,normal:n}=geo.attributes;
    const {pos,normal,color}=batch;
    for(let i=0;i<p.count;i++){
      a.fromBufferAttribute(p,i).applyMatrix4(mat);
      pos.push(a.x,a.y,a.z);v.fromBufferAttribute(n,i).applyQuaternion(q);
      normal.push(v.x,v.y,v.z);
      const f=v.y<-.5?.6:v.y>.5?1.07:v.x>.4?.83:.97;
      color.push(c.r*f,c.g*f,c.b*f);
    }
  }
  b=(x:number,y:number,z:number,w:number,h:number,d:number,col:RGB,yaw=0,rx=0,rz=0)=>
    this.solid(cube,x,y,z,w,h,d,col,yaw,rx,rz);
  drum=(x:number,y:number,z:number,w:number,h:number,col:RGB,rx=0,rz=0)=>
    this.solid(drum,x,y,z,w,h,w,col,0,rx,rz);
  gem=(x:number,y:number,z:number,w:number,h:number,d:number,col:RGB,yaw=0)=>
    this.solid(ball,x,y,z,w,h,d,col,yaw);
  along=(p:T.Vector3,end:T.Vector3,r:number,col:RGB)=>{
    const len=p.distanceTo(end),mid=p.clone().lerp(end,.5);
    const z=end.clone().sub(p).normalize();
    this.b(mid.x,mid.y,mid.z,r,r,len,col,Math.atan2(z.x,z.z),-Math.asin(z.y));
  };
  bake(){
    const m=new T.MeshLambertMaterial({vertexColors:true});
    this.materials.add(m);
    for(const [g,b] of this.batches){
      const geo=new T.BufferGeometry();
      this.geos.add(geo);
      for(const [name,array] of [["position",b.pos],["normal",b.normal],["color",b.color]] as const)
        geo.setAttribute(name,new T.Float32BufferAttribute(array,3));
      geo.computeBoundingSphere();
      const obj=new T.Mesh(geo,m);obj.receiveShadow=true;obj.castShadow=true;g.add(obj);
    }
    this.batches.clear();
    return this;
  }
  dispose(){this.root.removeFromParent();this.materials.forEach(m=>m.dispose());this.geos.forEach(g=>g.dispose());}
  glow=(x:number,y:number,z:number,size:number,c:RGB,alpha=.35,stretch=.7,flat=true)=>{
    const o=spot(c,size,alpha,stretch,true);o.position.set(x,y,z);
    if(!flat)o.rotation.x=0;this.materials.add(o.material);this.parent.add(o);return o;
  }
  ao=(x:number,z:number,w:number,d:number,y=.017,opacity=.54)=>{
    const o=spot(0x100e19,w,opacity,d/w,false);o.position.set(x,y,z);
    this.materials.add(o.material);this.parent.add(o);return o
  }
  surface=(x:number,y:number,z:number,w:number,h:number,color:RGB,opacity=1,
      tilt=0,yaw=0,tex?:T.Texture,lit=false)=>{
    const opts={map:tex??null,color,transparent:opacity<1,opacity,depthWrite:opacity>=1,side:T.DoubleSide};
    const m=lit?new T.MeshLambertMaterial(opts):new T.MeshBasicMaterial(opts);
    const o=new T.Mesh(plane,m);o.position.set(x,y,z);o.scale.set(w,h,1);o.rotation.set(tilt,yaw,0,"YXZ");
    o.receiveShadow=lit;
    this.materials.add(m);this.parent.add(o);return o;
  }
  sign=(label:string,x:number,y:number,z:number,w:number,h:number,paper:string,ink:string,tilt=-.12,yaw=0)=>{
    const wide=Math.max(64,Math.round(w/h*96));
    const tex=map(label+paper+ink+wide,wide,96,g=>{
      g.fillStyle=paper;g.fillRect(0,0,wide,96);
      const size=Math.min(70,Math.round(wide/(label.length*.95+1)));
      g.textAlign="center";g.textBaseline="middle";g.fillStyle=ink;
      g.font='bold '+size+'px "Microsoft YaHei",sans-serif';
      g.fillText(label,wide/2,51,wide-8);
      g.strokeStyle=ink;g.globalAlpha=.4;g.lineWidth=2;
      g.strokeRect(4,4,wide-8,88)
    });
    return this.surface(x,y,z,w,h,0xffffff,1,tilt,yaw,tex);
  }
  tiles=(w=26,d=18,base=0x607788,pitch=1.32,trim=0x41576b)=>{
    const {b,rand}=this;
    b(0,-.155,0,w+.12,.22,d+.12,trim);
    const colour=new T.Color(base);
    const nx=Math.round(w/pitch),nz=Math.round(d/pitch);
    for(let i=0;i<nx;i++)for(let j=0;j<nz;j++){
      const x=(i+.5-nx/2)*w/nx,z=(j+.5-nz/2)*d/nz;
      const factor=(.89+.18*rand())*((i+j)%2===0?.97:1)*(1-.21*Math.pow(x/(w*.5),4));
      const alt=colour.clone().multiplyScalar(factor);
      b(x,-.033,z,w/nx-.016,.066,d/nz-.016,alt.getHex());
      if(rand()<.32)b(x-.22,.002,z+.2,.18+rand()*.4,.005,.012,alt.multiplyScalar(.74).getHex(),-.18);
    }
  }
  wall=(col=0x465463,cap=0x203045,z=-5.35,h=3.7)=>{
    const {b}=this;
    b(0,h/2,z,25,h,.49,col);b(0,h+.04,z,25,.15,.6,cap);
    b(0,.17,z+.26,25,.34,.08,cap);
    for(const x of [-11.4,11.4])b(x,h*.36,z+6.4,.35,h*.72,14,col);
  }
  light=(x:number,y:number,z:number,color:RGB,strength:number,range:number)=>{
    const l=new T.PointLight(color,strength,range,1.85);l.position.set(x,y,z);this.parent.add(l);return l;
  }
  stripe=(x:number,z:number,w:number,col=0xecad48)=>{
    const {b}=this;
    b(x,.012,z,w,.018,.34,0x28313d);
    for(let i=-w*.5+.16;i<w*.5-.05;i+=.48)b(x+i,.03,z,.21,.018,.355,col,-.38)
  }
  bin=(x:number,z:number)=>{
    const {b,drum}=this;
    this.ao(x,z,1.1,.92);drum(x,.47,z,.67,.92,0x364855);
    drum(x,1,z,.73,.14,0xb09f78);drum(x,1.08,z,.5,.04,0x101823);
    b(x,.48,z+.324,.38,.63,.025,0x405664);
  }
  plant=(x:number,z:number,r=.9)=>{
    const {rand,drum,gem}=this;
    this.ao(x,z,r*1.85,r*1.1);
    drum(x,.37*r,z,.76*r,.78*r,0x883e30);drum(x,.76*r,z,r,.2*r,0xc57a51);
    drum(x,.86*r,z,.82*r,.03,0x2a2826);
    for(let i=0;i<14;i++){
      const angle=(i/14)*TAU,u=x+Math.cos(angle)*r*.48,v=z+Math.sin(angle)*r*.48;
      gem(u,.94*r+rand()*.58*r,v,.7*r,(.36+rand()*.8)*r,.45*r,[0x195554,0x32735c,0x548755,0x799b50][i%4],angle)
    }
  }
}
