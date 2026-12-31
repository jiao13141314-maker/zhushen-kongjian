import { salt, type Set3D } from "../kit";
import { arc, line, mural, tau, V, wash, type Brush } from "./finish";

type Time = "morning" | "dusk" | "night";

// South Bank and the river are the far view. The last riverfront towers,
// truss and reflected curtain wall are separate layers at different depths.
function bank(g: Brush, time: Time) {
  const rand = salt("Brisbane / north bank");
  const night = time === "night", day = time === "morning";
  const { width: w, height: h } = g.canvas;
  const sky = g.createLinearGradient(0,0,0,210);
  const palette = day ? ["#488bad","#94d1de","#fff0c0"] :
    night ? ["#0b1033","#322859","#df6972"] : ["#292857","#a55272","#ffbe75"];
  palette.forEach((c,i)=>sky.addColorStop(i*.5,c));
  g.fillStyle = sky;
  g.fillRect(0,0,w,h);
  wash(g,695,183,450,145,day?"#fff7cd":night?"#f5666744":"#ff865d");
  for (let i=0;i<580;i++) {
    g.fillStyle = day ? "#ffffff34" : "#edccc541";
    g.fillRect(rand()*w,rand()*140,1,1);
  }
  for (let i=0;i<62;i++) {
    const x = rand()*w, y = 52 + 87*rand();
    wash(g,x,y,40+rand()*170,1+rand()*6,day?"#fffee367":night?"#6d4e7e53":"#fab38b66");
  }
  for (let j=0; j<2; j++) {
    g.beginPath();
    g.moveTo(0,203);
    for(let x=0; x<=w+10; x+=10) {
      g.lineTo(x,132+j*20+Math.sin(x*.023)*6+Math.cos(x*.009)*13+rand()*4);
    }
    g.lineTo(w,205);
    g.fillStyle=day?(j?"#7097a4":"#97b9b7"):(j?"#433956":"#775171");
    g.fill();
  }
  const lit=["#ffdf9c","#ffb378","#d5ecff","#9ddbf6","#70a3d2"];
  const tower=(x:number,base:number,b:number,a:number,far:boolean,outline:string)=>{
    const y=base-a;
    g.fillStyle=day?(far?"#8cb5c5":"#4b758e"):(far?"#373857":"#101d39");
    g.fillRect(x,y,b,a);
    g.fillStyle=day?"#e5dcc0":far?"#624963":"#284260";
    g.fillRect(x,y,b*.19,a);
    g.fillStyle=day?"#c5e4ea":"#11203b";
    g.fillRect(x+b*.19,y-4,b*.68,4);
    const dx = far?3:4, dy = far?3:5;
    for(let j=y+4;j<base-2;j+=dy) {
      const floor = rand();
      for(let i=x+2;i<x+b-1;i+=dx) {
        if(rand() > .22+floor*.38) continue;
        g.fillStyle = day ? "#d0e5e9" : lit[Math.floor(rand()*lit.length)];
        g.globalAlpha = far?.36: .42+rand()*.55;
        g.fillRect(i,j,dx-1.2,far?1:1.9);
      }
    }
    g.globalAlpha=1;
    if(far) return;
    if(outline){
      line(g,outline,1.25,x,y+a*.75,x,y,x+b,y,x+b,y+a*.74);
      wash(g,x+b/2,y,b,4,outline+"72");
    }
    if(a>72){
      line(g,day?"#486785":"#8393ad",1.5,x+b*.42,y,x+b*.42,y-13);
      wash(g,x+b*.42,y-13,5,5,"#ff462d");
      g.fillStyle="#ffd3a0";g.fillRect(x+b*.42-1,y-14,2,2);
    }
  };
  for(let i=0;i<195;i++)tower(rand()*w,174+rand()*14,8+rand()*17,14+rand()*50,true,"");
  for(const offset of [0,810]){
    for (let x=0;x<833;x+=18+15*rand()) {
      const X = offset+x;
      const cluster = .46+.54*Math.cos((X-603)*.014);
      tower(X,186+rand()*4,18+rand()*18,16+rand()*(34+cluster*50),false,"");
    }
  }
  for(const [x,b,a,color] of [
    [486,34,111,"#cf81dd"],[589,45,104,"#98bada"],[637,36,124,"#48cffa"],
    [689,31,71,"#ff9077"],[763,30,61,"#6ee1fc"],[970,28,88,"#fdaaae"],
    [1007,42,112,"#97c8f1"],[1066,32,64,"#d89bfd"],[1278,34,122,"#67cdff"],
    [1319,45,90,"#ffbb93"],[1422,38,72,"#b2eefe"],
  ] as const) tower(x,188,b,a,false,day?"#e4f3fa":color);
  // Wheel on the far bank, with a pair of splayed steel supports.
  const wheel = day?"#e6f3f6":"#ffe5d3";
  line(g,wheel,3,1148,196,1162,151,1176,196);
  for(const r of [40,43])arc(g,1162,151,r,1.6,wheel);
  for(let i=0;i<28;i++){
    const u=1162+43*Math.cos(i*tau/28),v=151+43*Math.sin(i*tau/28);
    line(g,wheel+"89",.7,1162,151,u,v);
    g.fillStyle=wheel;g.fillRect(u-2,v-1,4,3);
    if(!day)wash(g,u,v,5,5,"#ffc79a8b");
  }
  const river=g.createLinearGradient(0,185,0,385);
  river.addColorStop(0,day?"#77a7b1":"#19243d");
  river.addColorStop(.34,day?"#4899ac":"#194361");
  river.addColorStop(1,day?"#356e83":"#090f27");
  g.fillStyle=river;g.fillRect(0,189,w,h-189);
  for(let i=0;i<420;i++){
    const x=rand()*w, y=187+rand()*5, color=lit[i%lit.length];
    g.fillStyle=day?"#c4e4e0":color;
    g.fillRect(x,y,rand()*4+1,1.7);
    if(i%3===0)wash(g,x,y,14,6,color+"8a");
    g.fillStyle=color;
    for(let j=0;j<18;j++){
      const d=rand()*rand();
      g.globalAlpha=(1-d)*rand()*.54;
      g.fillRect(x+(rand()-.5)*(9+d*30),195+d*139,rand()*10,1.3);
    }
    g.globalAlpha=1;
  }
  for(let i=0;i<7;i++){
    const x=rand()*w,y=207+rand()*72;
    line(g,"#accfd39c",1,x-70,y+7,x,y,x-75,y-2);
    g.fillStyle="#b3c7cd";g.fillRect(x-13,y-3,17,4);
    g.fillStyle="#fbebc6";g.fillRect(x-9,y-6,10,3);
  }
  g.fillStyle=day?"#345961":"#0b162a";
  g.beginPath();g.moveTo(0,h);
  for(let x=0;x<=w+8;x+=8)g.lineTo(x,307+Math.sin(x*.009)*19+rand()*6);
  g.lineTo(w,h);g.fill();
  for(let i=0;i<66;i++)tower(rand()*w,h,24+45*rand(),150+rand()*240,false,"");
}

function truss(s: Set3D, x: number, y: number, z: number, day:boolean) {
  const {b,along}=s;
  const steel=day?0x577377:0x7d7299;
  b(x,y,z,12,.115,.49,0x233344);
  b(x,y+.055,z+.24,12,.047,.052,day?0xcddace:0xffb865);
  for(const u of [-3.4,3.4]){
    b(x+u,y-1.36,z,.26,2.66,.55,0x273651);
    b(x+u,y-.15,z,.45,.26,.68,0x63718c);
  }
  for (const dz of [-.18,.18]){
    const top=(i:number)=>V(x+i*.49,y+.075+.82*Math.max(.1,1-Math.abs(Math.abs(i)-7)/5.8),z+dz);
    for(let i=-12;i<12;i++){
      along(top(i),top(i+1),.038,steel);
      along(top(i),V(x+i*.49,y,z+dz),.025,steel);
      along(top(i),V(x+(i%2 ? i+1 : i-1)*.49,y,z+dz),.022,steel);
    }
  }
  if(!day) {
    s.surface(x,y+.076,z+.268,11.95,.026,0xffcb91);
    for(const u of [-3.4,3.4])s.glow(x+u,y+.72,z+.32,1.6,0xb475ff,.49,.84,false);
  }
}

export function vista(s: Set3D,time: Time, bridgeX=0) {
  const pitch=Math.atan2(s.height-.77,15);
  const depth=-11;
  const h=736/56/Math.cos(pitch);
  const top=.77+(6.1+(depth-s.center[1])*Math.sin(pitch))/Math.cos(pitch);
  const view=mural(s,0,top-h/2,depth,32,h,[1792,736],g=>bank(g,time));
  view.material.fog=false;
  const y=.77+(1.94+(-6.7-s.center[1])*Math.sin(pitch))/Math.cos(pitch);
  truss(s,bridgeX,y,-6.7,time==="morning");
  const { b }=s;
  for(const i of [-1,1]) {
    for(let j=0;j<3;j++) {
      const x=i*(6.25+j*1.52),z=-5.45-(j%2)*2.25;
      const roof=y+.22+(j===1?1.22:0)+s.rand()*.77;
      b(x,roof-4,z,1.26,8,1.43,0x142440);
      b(x,roof+.1,z,.74,.2,.68,0x243756);
      b(x,roof,z,1.36,.062,1.5,0x567593);
      for(let r=0;r<15;r++){
        b(x,roof-.17-r*.26,z+.722,1.28,.046,.03,0x29425e);
        for(let n=0;n<5;n++)if(s.rand()<.43){
          b(x-.49+n*.247,roof-.09-r*.26,z+.729,.16,.09,.032,
            s.rand()>.47?0xffbe88:0x87d7ff);
        }
      }
    }
  }
}

// Faceted floor-to-ceiling curtain wall with reflections on the inside.
// The bays bow away from the actors, as on the rounded ends of level 78.
export function glass(s: Set3D, back: number, left: number, right: number, bays: number, rise=.76) {
  const {b,surface}=s, h=5.4;
  const pt=(i:number)=>({x:left+(right-left)*i/bays,z:back+rise*(2*i/bays-1)**2});
  for(let i=0;i<=bays;i++){
    const a=pt(i);
    b(a.x,h*.5,a.z,.076,h,.12,0x152437);
    b(a.x+.022,h*.5,a.z+.07,.018,h,.018,0x78a8b4);
    if(i===bays)break;
    const q=pt(i+1);
    const angle=-Math.atan2(q.z-a.z,q.x-a.x);
    const w=Math.hypot(q.z-a.z,q.x-a.x),x=(q.x+a.x)/2,z=(q.z+a.z)/2;
    b(x,.095,z,w,.19,.21,0x17232f,angle);
    b(x,.205,z,w,.028,.23,0x8ca4ae,angle);
    surface(x,h*.5,z,w,h,i%2?0x4b86b8:0x337dc5,.12,0,angle);
    if(i%3!==0){
      const sheen=surface(x,h*.49,z+.05,.225,h+.2,0xc2f3ff,.069,0,angle);
      sheen.rotation.z=-.16;
    }
    b(x,.86,z,w,.032,.095,0x476278,angle);
  }
}
