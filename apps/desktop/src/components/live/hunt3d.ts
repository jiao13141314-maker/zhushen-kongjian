import * as T from "three";
import type {HuntCameraInput,HuntProjection,HuntPoint} from "./huntCamera";
import {makeActor,type Actor3D} from "./hunt3d/cast";
import {buildRoom} from "./hunt3d/rooms";
import {Set3D,spot} from "./hunt3d/kit";
import {direct,ease,type Play,type Body,type Rope} from "./hunt3d/blocking";
const W=960,H=540;
const V=T.Vector3;
type Person={doll:Actor3D;shadow:ReturnType<typeof spot>;feet:T.Mesh<T.RingGeometry,T.MeshBasicMaterial>};
class Floor{
  scene=new T.Scene();
  cast=new Map<string,Person>();
  pipes:T.Mesh<T.CylinderGeometry,T.MeshLambertMaterial>[]=[];
  set:Set3D;
  hemi=new T.HemisphereLight(0xc3e1ff,0xc19e9e,1.22);
  key=new T.DirectionalLight(0xffe1af,1.71);
  rim=new T.DirectionalLight(0x89ccff,1.05);
  camera=new T.OrthographicCamera(-10,10,6,-6,.15,100);
  constructor(room:string,shadow:boolean){
    const s=this.set=buildRoom(room);
    this.scene.background=new T.Color(0x0a121b);
    this.scene.fog=new T.Fog(0x172338,27,45);
    this.hemi.intensity*=s.tone;
    this.key.position.set(-5.3,11.4,5.2);this.rim.position.set(5.67,6,-7.4);
    this.key.castShadow=shadow;
    if(shadow){
      Object.assign(this.key.shadow.camera,{left:-12,right:12,top:10,bottom:-10,near:.5,far:35});
      this.key.shadow.mapSize.set(1024,1024);
      this.key.shadow.normalBias=.032;this.key.shadow.bias=-.00042;
    }
    this.scene.add(this.key,this.rim,this.hemi,s.root)
  }
  add(f:Body){
    const doll=makeActor(f.name,f.kind,f.index);
    const shadow=spot(0x15101d,1.69,.65,.67,false);
    const feet=new T.Mesh(new T.RingGeometry(.52,.567,32,1),
      new T.MeshBasicMaterial({depthWrite:false,transparent:true,opacity:.88,color:0x8ff3ed}));
    feet.rotation.x=-Math.PI*.5;feet.renderOrder=4;
    this.scene.add(doll.root,shadow,feet);
    const p={doll,shadow,feet};this.cast.set(f.key,p);return p;
  }
  dispose(){
    for(const x of this.cast.values()){
      x.doll.dispose();x.shadow.material.dispose();x.feet.geometry.dispose();x.feet.material.dispose();
    }
    for(const x of this.pipes){x.geometry.dispose();x.material.dispose()}
    this.set.dispose();this.key.shadow.dispose();this.scene.clear();
  }
  pipe(r:Rope,id:number){
    let p=this.pipes[id];
    if(!p){
      p=new T.Mesh(new T.CylinderGeometry(1,1,1,7),new T.MeshLambertMaterial());
      this.pipes[id]=p;this.scene.add(p);p.castShadow=true;
    }
    const to=(u:Rope["a"])=>{
      if(typeof u==="string"){
        const [key,hand]=u.split("@");const doll=this.cast.get(key)?.doll;
        if(!doll?.root.visible)return;
        return (hand==="l"?doll.leftHand:doll.rightHand).getWorldPosition(new V())
      }
      return new V(...u)
    };
    const a=to(r.a),b=to(r.b);if(!a||!b)return;
    p.visible=true;p.position.copy(a).lerp(b,.5);
    p.material.color.set(r.color);p.scale.set(r.radius,a.distanceTo(b),r.radius);
    p.quaternion.setFromUnitVectors(new V(0,1,0),b.clone().sub(a).normalize());
  }
  // Keep marks through a spoken aside. Move the feet between two adjacent
  // setups in this room only. A seek, a resumed save or a cut elsewhere is
  // an immediate cut and will not borrow a pose from a different future.
  private lastTake=0;
  private lastProgress=0;
  private marks=new Map<string,Body>();
  private from=new Map<string,Body>();
  private transition(play:Play,input:HuntCameraInput){
    const h=input.hunt;
    const take=Number(h?.take)||0;
    const progress=input.progress;
    if(!h||!take||input.walking){
      this.lastTake=0;this.from.clear();this.marks.clear();return
    }
    if(this.lastTake!==take||progress+.1<this.lastProgress){
      const adjoining=this.lastTake>0 && take===this.lastTake+1;
      this.from=adjoining&&this.lastProgress>.46 ? this.marks : new Map();
      this.lastTake=take;this.marks=new Map();
    }
    this.lastProgress=progress;
    const angle=(a:number,b:number,t:number)=>a+Math.atan2(Math.sin(b-a),Math.cos(b-a))*t;
    for(const [key,p] of play.bodies){
      const before=this.from.get(key);
      if(before?.visible&&p.visible&&!p.reflection&&!before.reflection){
        if(h.motion==="call"&&!h.lastAction)Object.assign(p,before);
        else if(h.motion!=="call"&&progress<.32){
          const dx=p.x-before.x,dz=p.z-before.z;
          const length=Math.hypot(dx,dz);
          const fromFloor=Math.abs(p.y-before.y)<.45&&Math.abs(before.y)<.51;
          // Gravity, restraint and rescue have their own travel curves.
          const moving=fromFloor&&length>.3&&length<5.85&&
            !["hang","still","drag","down","fall","teeth","crawl"].includes(before.action)&&
            !["hang","still","drag","down","fall","catch","teeth","crawl","pounce"].includes(p.action);
          if(moving){
            const t=ease(progress,.002,Math.min(.3,.105+length*.046));
            p.x=before.x+dx*t;p.z=before.z+dz*t;
            p.y=before.y+(p.y-before.y)*t;
            const face=Math.atan2(dx,dz);
            p.yaw=angle(angle(before.yaw,face,ease(t,0,.22)),p.yaw,ease(t,.61,1));
            if(t<.76&&length>.62){p.action="run";p.u=t}
          }
        }
      }
      this.marks.set(key,p);
    }
  }
  update(play:Play,input:HuntCameraInput){
    this.transition(play,input);
    const s=this.set,cam=this.camera;
    const hw=play.span/2,hh=hw*H/W;
    Object.assign(cam,{left:-hw,right:hw,top:hh,bottom:-hh});
    const [x,z]=play.aim;
    const yaw=s.yaw+play.twist;
    cam.position.set(x+15*Math.sin(yaw),s.height+play.lift,z+15*Math.cos(yaw));
    cam.lookAt(x,.77,z);
    cam.updateProjectionMatrix();cam.updateMatrixWorld();
    const [bright,red]=[play.light,play.red];
    this.hemi.intensity=s.tone*1.35*bright;
    this.rim.intensity=1.12*bright;
    this.key.color.set(0xffdfbd).lerp(new T.Color(0xff4231),red*.88);
    this.key.intensity=1.8*bright;
    for(const el of this.cast.values())el.doll.root.visible=el.shadow.visible=el.feet.visible=false;
    for(const p of this.pipes)p.visible=false;
    const project=(v:T.Vector3)=>{
      v.project(cam);return {x:W*(v.x+1)*.5,y:H*(1-v.y)*.5}
    };
    const points:HuntPoint[]=[];
    for(const f of play.bodies.values()){
      if(!f.visible)continue;
      const actor=this.cast.get(f.key)??this.add(f);
      const {doll,shadow,feet}=actor;
      doll.root.visible=true;doll.root.position.set(f.x,f.y,f.z);
      doll.root.rotation.set(f.pitch,f.yaw,f.tilt,"YXZ");
      doll.root.scale.setScalar(f.scale);
      const speaks=input.speaker===f.name&&f.label;
      doll.pose(f.action,f.u,input.time,speaks);
      doll.root.updateMatrixWorld(true);
      const flat=["down","drag","still","crawl"].includes(f.action);
      shadow.visible=f.y>-.15&&f.y<.6&&!f.reflection;
      shadow.position.set(f.x,.072+Math.max(f.y,0),f.z);
      shadow.scale.set(flat?2.43:1.68,flat?1.58:1.26,1);
      feet.visible=(f.kind==="player"||speaks)&&shadow.visible&&f.label&&!flat&&f.action!=="fall";
      feet.position.set(f.x,shadow.position.y+.012,f.z);
      const accent=[0x56efda,0xffb445,0x8ec2ff,0xdf91ff,0xf0ea77,0xff8394][f.index%6];
      feet.material.color.set(speaks?0xfff8bd:accent);
      feet.scale.setScalar(speaks?.996+.09*Math.sin(input.time*.007):.98);
      if(f.label) {
        const pos=project(new V(f.x,f.y+.013,f.z));
        const head=project(new V(f.x,f.y+f.scale*(flat?.93:f.action==="kneel"?1.72:2.18),f.z));
        points.push({name:f.name,x:pos.x,y:pos.y,headX:head.x,headY:head.y,
          visible:pos.x>=-5&&pos.x<=W+5&&head.y>-15&&pos.y<H-4});
      }
    }
    play.ropes.forEach((r,i)=>this.pipe(r,i));
    return points;
  }
}
const floors=new Map<string,Floor>();
let renderer:T.WebGLRenderer|undefined;
let vignette:HTMLCanvasElement|undefined;
function shade(){
  if(vignette)return vignette;
  const c=document.createElement("canvas");c.width=W;c.height=H;
  const g=c.getContext("2d")!;
  g.translate(W*.5,H*.5);g.scale(1,.65);
  const fill=g.createRadialGradient(0,0,127,0,0,606);
  fill.addColorStop(0,"rgba(0,8,18,0)");
  fill.addColorStop(.61,"rgba(3,9,24,.13)");
  fill.addColorStop(1,"rgba(0,5,14,.78)");
  g.fillStyle=fill;g.fillRect(-W,-H,W*2,H*2);
  return vignette=c;
}
function boot(){
  const r=new T.WebGLRenderer({alpha:false,antialias:false,powerPreference:"high-performance",stencil:false});
  r.setPixelRatio(1);r.setSize(W,H,false);
  r.shadowMap.enabled=true;r.shadowMap.type=T.PCFShadowMap;
  r.domElement.addEventListener("webglcontextrestored",()=>{for(const f of floors.values())f.dispose();floors.clear()});
  return r
}
export function paintHunt3D(g:CanvasRenderingContext2D,input:HuntCameraInput):HuntProjection|undefined{
  if(input.world!=="偷天换日")return;
  const r=renderer??(renderer=boot());
  if(r.getContext().isContextLost())return;
  const room=input.room || "中庭扶梯";
  let f=floors.get(room);
  if(!f){
    if(floors.size>=4){
      const [key,prev]=floors.entries().next().value!;prev.dispose();floors.delete(key);
    }
    f=new Floor(room,r.shadowMap.enabled);
  }
  floors.delete(room);floors.set(room,f);
  const play=direct(f.set,input);
  const points=f.update(play,input);
  r.render(f.scene,f.camera);
  g.drawImage(r.domElement,0,0,W,H);g.drawImage(shade(),0,0);
  if(play.flash>.01){g.fillStyle="rgba(255,215,180,"+play.flash+")";g.fillRect(0,0,W,H)}
  if(play.red>.01){g.fillStyle="rgba(202,29,12,"+(play.red*.15)+")";g.fillRect(0,0,W,H)}
  return {points};
}
