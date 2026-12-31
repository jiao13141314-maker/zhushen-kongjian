import type { PixelActor } from "../../oathPixel/types";
import { keyframe, type Frame } from "../../oathPixel/actors/poses";
import { Pen, type Point, ink, shade, milk, ice, gold, navy, at, mid, steel } from "../../oathPixel/actors/pixel";
import { leg, arm, fingers, coat } from "../../oathPixel/actors/body";
import { handProp } from "../../oathPixel/actors/items";
import { head, patient, type Patient } from "./faces";

const r=Math.round;
function ease(t:number,a:number,b:number){ const k=Math.max(0,Math.min(1,(t-a)/(b-a))); return k*k*(3-2*k); }
const pt=(x:number,y:number):Point=>[r(x),r(y)];
const easeInOut=(u:number)=>ease(u,.04,.39)-ease(u,.77,.99);

function blocking(a:PixelActor,c:Patient) {
  const {pose,tick:t,phase:u}=a;
  const f=keyframe(a,c.name);
  const h=easeInOut(u), lift=r(11*h);
  const beat=r(Math.sin(t*4));
  switch(pose){
    case "sit": case "wake":{
      const s=pose==="sit"?1:ease(u,0,.62);
      f.hip=[-3,-7];f.neck=pt(-13+10*s,-9-8*s);f.chin=pt(-16+14*s,-8-9*s);
      f.front=[8,0];f.back=[12,-3];f.knee=[4,-6];f.rearKnee=[6,-9];
      f.right=pt(-8-6*(1-s),-4);f.left=pt(-1+8*s,-8);
      f.elbow=pt(-10-7*(1-s),-9);f.closed=s<.25;break;
    }
    case "phone":case "call":case "photo":{
      const call=pose==="call",photo=pose==="photo",up=ease(u,.03,.38);
      const height=photo?(c.name==="张宇"?14:11):call?13:4;
      f.chin=pt(photo?2:call?-1:3,(call||photo?-20:-18)+.5*beat);
      f.neck=pt(call?-1:1,-20);f.right=pt(call?-3-4*up:5+(photo?8:3)*up,-11-height*up);
      f.elbow=pt(call?-11:-3+(photo?7:0)*up,-11-up*(call?5:photo?6:0));
      if(!call){f.left=at(f.right,5,photo?-2:0);f.rearElbow=[10,-14];}
      break;
    }
    case "glasses": case "shush":{
      const hush=pose==="shush";
      f.right=pt(-4+h*(hush?8:9),-10-(hush?10:14)*h);
      f.elbow=pt(-8+h*4,-11-h*4);
      f.chin=pt(1,-20-h);break;
    }
    case "closeEyes":case "blind":
      f.closed=u>.17;f.blink=false;f.chin=pt(1,-20+ease(u,.2,.74)*2);
      if(pose==="blind"){
        f.right=at(f.chin,-1,-5);f.left=at(f.chin,6,-5);f.elbow=[-9,-13];f.rearElbow=[10,-14];
      }break;
    case "axe":{
      const up=ease(u,.01,.3)-ease(u,.33,.58),hit=ease(u,.32,.54)-ease(u,.67,.96);
      f.right=pt(6-11*up+9*hit,-14-15*up+6*hit);
      f.elbow=pt(-4-6*up+10*hit,-11-11*up+2*hit);
      f.neck=pt(-3*up+5*hit,-19+4*hit);f.chin=at(f.neck,2,1);
      f.hip=pt(2*hit,-10+2*hit);f.back=[8,0];f.front=[-7,0];f.left=at(f.right,2,1);
      break;
    }
    case "thrall":{
      // The heels stay down. The weight moves a fraction before the
      // trailing foot and the hands never counter-swing like a normal walk.
      const drag=r(4*Math.sin(4*t)),tilt=Number(Math.floor(3*t)%11===3);
      f.front=[-4+drag,0];f.back=[4-drag,0];f.neck=[2,-20];f.chin=[5+tilt,-18+beat];
      f.left=[12,-11+beat];f.right=[-5,-6+beat];f.elbow=[-6,-11];f.blink=false;break;
    }
    case "pull": case "push": case "reach":{
      const bent=pose==="pull"?ease(u,.33,.76):1-h;
      f.front=[-7,0];f.back=[6,0];f.neck=pt(4-8*bent,-19);f.chin=at(f.neck,1,1);
      f.right=pt(13-12*bent,-15+2*bent);f.left=at(f.right,4,-2);f.elbow=pt(2-10*bent,-12);break;
    }
    case "idle":
      if(c.name==="李拓"){f.right=[-2,-11];f.elbow=[-9,-14];}
      if(c.name==="程诗蕾"){f.right=[0,-14];f.left=[5,-15];}
      if(c.name==="王鹭")f.left=[7,-14+beat];
      if(c.name==="俞新杰")f.right=[2,-14];
      if(c.job==="elder"){f.neck=[2,-19];f.chin=[5,-18];}
      break;
  }
  if(a.pose==="horror"){ f.closed=false; f.blink=false; }
  if(a.pose==="glasses"&&lift===11)f.blink=false;
  return f;
}

function trouser(p:Pen,f:Frame,c:Patient,far:boolean) {
  const shoe=far?f.back:f.front;
  const hip=at(f.hip,far?2:-2,0),ankle=at(shoe,-1,-3);
  const knee=(far?f.rearKnee:f.knee)??mid(hip,ankle,1);
  const tint=far?c.seam:"#7ca3bd";
  p.line(ink,hip,knee,6);p.line(ink,knee,ankle,6);
  p.line(tint,hip,knee,4);p.line(tint,knee,ankle,4);
  p.line(far?"#355074":c.seam,at(knee,-1,0),at(ankle,-1,0));
  p.line(far?"#7194af":c.coat,knee,ankle);p.box(c.flash,knee[0],knee[1],2);
  const [x,y]=shoe;
  p.box(ink,x-3,y-3,7,3);p.box(far?navy:"#35566b",x-2,y-2,5);
  p.box(far?c.seam:ice,x-2,y-3,4);p.box(c.cheek,x+2,y-3,2);
}

// A loose shirt follows the shoulder and hip independently. Its stripes
// bend into the fold at the waist instead of moving as a rigid rectangle.
function gown(p:Pen,f:Frame,c:Patient){
  const [x,y]=f.neck,[hx,hy]=f.hip;
  if(f.flat || f.dive){
    coat(p,f,c);
    for(const i of [-2,1])p.line(c.flash,at(f.hip,0,i),at(f.neck,1,i));
    return;
  }
  const w=c.name==="大孟"?7:6,n=hy-y+1;
  p.line(ink,at(f.chin,-1,-2),[x,y+2],7);
  for(let i=0;i<=n;i++){
    const cx=x+r((hx-x)*i/n), k=w-Number(i===0||i===n);
    p.box(ink,cx-k-1,y+i,2*k+2);
    if(i===n)continue;
    p.box(c.seam,cx-k,y+i,2*k);
    p.box(c.coat,cx-k+3,y+i,2*k-4);
    for(let j=-k+1;j<k;j+=3)p.box(j< -2?"#84acc1":c.flash,cx+j,y+i);
    p.box("#507b96",cx+1,y+i,1);
    if(i%3===1)p.box(milk,cx+1,y+i);
  }
  p.line(c.seam,[x-3,y],[x+1,y+4],2);p.line(c.seam,[x+1,y+4],[x+4,y]);
  p.line(milk,[x-3,y],[x,y+3]);p.line(milk,[x+1,y+3],[x+4,y]);
  p.box(c.seam,x+2,y+5,4,3);p.box(c.flash,x+2,y+5,4);
  p.box(c.band,x+3,y+6,2);p.box(c.coat,hx-4,hy-1,3);
}

function visitor(p:Pen,f:Frame,c:Patient) {
  coat(p,f,c);
  if(f.flat)return;
  const [x,y]=f.neck,[i,j]=f.hip;
  if(c.job==="watch"){
    p.box(navy,x-5,y+2,10,5);
    p.box(c.flash,x-5,y+2,10);p.box(steel,x-2,y+3,1,5);
    p.box(gold,x+2,y+4,3,2);p.box(milk,x+3,y+4);
    p.box(ink,i-6,j-1,13,2);p.box(steel,i+1,j-1,3,2);
    p.box(ink,i-7,j-5,4,6);p.box(ink,i-7,j-8,1,4);
    p.box("#6ee7ae",i-6,j-4,2);
  }else if(c.job==="visitor"){
    p.box(milk,x-1,y+1,5,4);p.line(c.seam,[x-3,y],[x+1,y+6],2);
    p.box("#9b3044",x+1,y+2,2,6);p.box(gold,x+1,y+5,2);
    // Small belt amplifier, with a grille and a brass volume wheel.
    p.box(ink,i-3,j-4,9,6);p.box(steel,i-2,j-3,7,4);
    for(let k=0;k<3;k++)p.box(shade,i-2+2*k,j-3,1,3);
    p.box(gold,i+4,j-3);
  }else if(c.job==="doctor"||c.job==="nurse"){
    p.box(ink,i-6,j-1,12,5);p.box(c.seam,i-5,j-2,10,5);p.box(c.coat,i-2,j-4,7,7);
    p.box(c.seam,i+1,j-4,1,7);p.box(milk,x+2,y+3,4,4);p.box(c.band,x+2,y+3,4);
    p.box(navy,x+3,y+5,2);p.line(c.seam,[x-3,y],[x+1,y+6]);p.line(c.seam,[x+4,y],[x+1,y+6]);
  }else{
    p.box(c.flash,x-5,y+1,10,2);p.box("#824740",x-4,y+3,9,2);
    p.box(c.flash,x-1,y+3,2,5);
  }
}

function tool(p:Pen,a:PixelActor,f:Frame,c:Patient){
  const [x,y]=f.right;
  if(a.pose==="photo"||a.pose==="phone"||a.pose==="call"){
    const call=a.pose==="call",photo=a.pose==="photo";
    const px=x+(call?-3:0),py=y-7;
    p.box(ink,px-1,py-1,7,11);p.box("#4a5c73",px,py,5,9);p.box("#141829",px,py+1,5,7);
    if(photo||call){
      p.box("#64768a",px,py,3,3);p.box(ink,px+1,py+1);
      p.box(ice,px+2,py);p.box(steel,px+2,py+4);
      if(photo&&Math.abs(a.phase-.56)<.045){
        p.box(milk,px,py-3,1,7);p.box(milk,px-3,py,7);p.box("#ffffff",px-1,py-1,3,3);
      }
    }else{
      for(let k=0;k<2;k++)p.box("#ff5350",px,py+2+k*2,4-k);
      p.box(ice,px+2,py+7);
      p.box("#f28f7f",f.chin[0]+6,f.chin[1]-4,2);
    }
  }else if(a.pose==="axe"){
    const angle=-.45-ease(a.phase,.01,.3)*1.22+ease(a.phase,.31,.56)*2.83-ease(a.phase,.68,.99)*1.61;
    const point=(d:number,n=0):Point=>pt(x+d*Math.sin(angle)+n*Math.cos(angle),y-d*Math.cos(angle)+n*Math.sin(angle));
    p.line(ink,point(-6),point(15),4);p.line("#a24d33",point(-5),point(15),2);p.line("#efac5d",point(-5,1),point(15,1));
    p.line(ink,point(13,-4),point(13,5),7);p.line("#a22d35",point(13,-4),point(13,5),5);
    p.line("#ff724f",point(15,-4),point(15,5));p.line(ink,point(9,6),point(17,6),3);
    p.line(milk,point(9,6),point(17,6));p.line(ice,point(10,5),point(16,5));
  }else if(a.pose==="shush"||a.pose==="glasses"){
    const dy=r(4*easeInOut(a.phase));p.box(ink,x-1,y-dy-1,3,dy+1);p.box(c.skin,x,y-dy,1,dy+1);
  }else handProp(p,f);
}

export function person(p:Pen,a:PixelActor,borrowed=false){
  const c=patient(a.name,a.index), f=blocking(a,c);
  const bed=c.job==="bed",thrall=a.pose==="thrall";
  const outfit=bed?{...c,name:"病人"}:c;
  const quiet=f.closed||f.flat||a.pose==="shush";
  const mouth=quiet?0:a.talk||a.pose==="talk"?[1,2,1,0,1,0,2,1][Math.floor(a.tick*13)%8]:f.flinch?2:0;
  const look=(Math.floor(a.tick*2)+c.name.charCodeAt(0))%13===3?-1:0;
  for(const far of [true,false]){
    if(bed)trouser(p,f,c,far);
    else leg(p,f,far,c);
  }
  arm(p,f,outfit,true);fingers(p,outfit,f.left,false);
  if(bed)gown(p,f,c);else visitor(p,f,c);
  if(!borrowed)head(p,c,f,mouth,look,thrall,Number(a.pose==="glasses"&&easeInOut(a.phase)>.8));
  if(f.equipment==="file"||a.pose==="horror"||a.pose==="tend"||a.pose==="blind"||a.pose==="photo")fingers(p,outfit,f.left,false);
  arm(p,f,outfit,false);
  if(bed){
    const shoulder=at(f.neck,-5,3),elbow=f.elbow??mid(shoulder,f.right,-2,1);
    p.line(c.flash,shoulder,elbow);p.line(c.coat,elbow,f.right);
    const cuff=mid(elbow,f.right);
    p.box(ink,cuff[0]-2,cuff[1]-1,5,3);
    p.box(c.band,cuff[0]-2,cuff[1]-1,4,2);p.box(milk,cuff[0]-1,cuff[1]-1);
  }
  tool(p,a,f,c);
  fingers(p,outfit,f.right,["talk","use","handover","blind","reach"].includes(a.pose));
  return f;
}
