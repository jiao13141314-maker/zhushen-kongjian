import type { Person } from "./sequence";
import { spriteParts } from "./sprites";

export type Point = { x:number; y:number };
export type JointPose = {
  dir:number;
  // Distance is measured along the floor, never from wall time. A stop
  // while passing a prop cannot keep the actor walking in place.
  distance?:number; stride?:number;
  lean?:number; lower?:number; nod?:number; recoil?:number;
  palm?:Point; free?:Point; reach?:number;
  speech?:number; gaze?:number; weight?:number;
};
type Paint=CanvasRenderingContext2D;
const ink="#0a101d", skin="#ffd09b", shade="#c77c57", tau=2*Math.PI;
const pt=(x:number,y:number):Point=>({x:Math.round(x),y:Math.round(y)});
const mix=(a:number,b:number,u:number)=>a+(b-a)*u;
const towards=(a:Point,b:Point,u:number)=>pt(mix(a.x,b.x,u),mix(a.y,b.y,u));
const length=(a:Point,b:Point)=>Math.hypot(b.x-a.x,b.y-a.y);

// Two-link inverse kinematics. Clamp the grip when an object is outside
// reach. Shoulders and hips move first, the elbow and knee follow.
export function solveLimb(root:Point,to:Point,a:number,b:number,side:number){
  const r=length(root,to);
  if(r<.01)return {joint:pt(root.x+side*a,root.y),end:root};
  const dx=(to.x-root.x)/r, dy=(to.y-root.y)/r;
  const d=Math.max(Math.abs(a-b)+.01,Math.min(a+b-.01,r));
  const along=(d*d+a*a-b*b)/(2*d);
  const across=side*Math.sqrt(Math.max(0,a*a-along*along));
  return {joint:pt(root.x+along*dx-dy*across,root.y+along*dy+dx*across),
    end:pt(root.x+dx*d,root.y+dy*d)};
}

function tile(g:Paint,x:number,y:number,w:number,h:number,color:string){
  g.fillStyle=color;g.fillRect(Math.round(x),Math.round(y),w,h);
}
export function thread(g:Paint,a:Point,b:Point,width:number,color:string){
  const n=Math.max(1,Math.ceil(Math.abs(b.x-a.x)),Math.ceil(Math.abs(b.y-a.y)));
  g.fillStyle=color;
  for(let i=0;i<=n;i++)
    g.fillRect(Math.round(mix(a.x,b.x,i/n))-(width>>1),Math.round(mix(a.y,b.y,i/n))-(width>>1),width,width);
}
function bend(g:Paint,a:Point,j:Point,b:Point,size:number,top:string,bottom=top) {
  for(const d of [2,0]){
    thread(g,a,j,size+d,d?ink:top);
    thread(g,j,b,size+d,d?ink:bottom);
  }
}

// Sole stays fixed in world coordinates for the entire stance phase.
// The other sole clears the ground and arrives heel-first. Each leg's
// contact phase begins half a stride after the other.
export function plantedFoot(distance:number,side:number,walk:number,drop:number){
  const u=(distance/20+(side>0?.5:0))%1, swing=Math.max(0,(u-.5)*2);
  const step=5-u*20+20*swing*swing*(3-2*swing);
  const lift=4*Math.sin(Math.PI*swing);
  return pt(mix(side*(3+drop*.47),step,walk),-2-walk*lift);
}

export function puppet(g:Paint,c:Person,x:number,y:number,t:number,m:JointPose,uniform?:number,costume=""){
  const {index:i,colors:o,portrait}=spriteParts(c,uniform);
  const dir=m.dir<0?-1:1, walk=m.stride??0, dist=m.distance??0;
  const phase=dist*tau/20;
  const breath=Math.sin(t/(533+(i*17)%120)+i*1.92);
  const speech=m.speech??0, talk=Math.sin(t/117+i)*.5+.5;
  const weight=m.weight??0, reach=m.reach??0;
  const bob=walk*Math.abs(Math.sin(phase))*1.8+(1-walk)*breath*.74;
  const lower=m.lower??0, bendX=(m.lean??0)-(m.recoil??0)+walk*1.55;
  const broad=i===1||i===22?1:0;
  const hip=pt(weight-lower*.19,-10+Math.min(5.5,lower*.66)-bob*.7);
  const shoulder=pt(hip.x+bendX,-19+lower-broad-bob+Math.min(2.5,Math.abs(bendX)*.23));
  const hx=shoulder.x,hy=shoulder.y;
  const collar=pt(hx+Math.min(2,bendX*.23),hy-1);
  const tileHere=(xx:number,yy:number,w:number,h:number,color:string)=>tile(g,xx,yy,w,h,color);
  const anchor=(p:Point)=>pt(x+p.x*dir,y+p.y);
  const local=(p:Point)=>pt((p.x-x)*dir,p.y-y);
  g.save(); g.translate(Math.round(x),Math.round(y)); g.scale(dir,1);
  tileHere(-14,-1,28,3,"#04091782");tileHere(-10,0,21,2,"#071022aa");
  for(const side of [1,-1]){
    const thigh=pt(hip.x+side*2,hip.y);
    const sole=plantedFoot(dist,side,walk,lower);
    const leg=solveLimb(thigh,sole,5.6,5.6,side===1?-1:lower>3?1:-1);
    bend(g,thigh,leg.joint,sole,4,side===1?"#1c2c44":"#314059",side===1?"#23314a":"#43516b");
    tileHere(sole.x-3,sole.y-2,8,5,ink);tileHere(sole.x-2,sole.y-1,5,2,"#65544b");
    tileHere(sole.x+1,sole.y,3,1,"#ada697");
  }
  function arm(near:boolean) {
    const side=near?-1:1, base=pt(hx+side*(near?4+broad:3),hy+(near?1:0));
    const swing=walk*side*Math.cos(phase)*5;
    const target=near?m.free:m.palm;
    const rest=pt(base.x+3+swing+speech*(6+talk*2),hy+8-Math.abs(swing)*.58-speech*(6+talk*3));
    const hand=target?towards(rest,local(target),reach):rest;
    const limb=solveLimb(base,hand,near?7.5:7,near?8:7,1);
    bend(g,base,limb.joint,limb.end,4,near?o.coat:o.dark,near?o.coat:o.dark);
    const cuff=towards(limb.joint,limb.end,.56);
    tileHere(cuff.x-1,cuff.y-1,3,2,near?o.light:o.coat);
    tileHere(limb.end.x-2,limb.end.y-1,4,4,shade);
    tileHere(limb.end.x-1,limb.end.y-1,3,3,skin);
    tileHere(limb.end.x-2,limb.end.y-2,2,2,skin);
    return anchor(limb.end);
  }
  const hand=arm(false);
  // Row by row shear, so a bent coat still joins the pelvis and collar.
  const height=Math.max(7,hip.y+3-hy);
  for(let row=0;row<height+2;row++){
    const dx=Math.round(mix(hx,hip.x,row/(height+1)));
    const yy=hy+row-1;
    tileHere(dx-8-broad,yy,16+2*broad,1,ink);
    if(row===0||row===height+1)continue;
    tileHere(dx-7-broad,yy,14+2*broad,1,o.dark);
    tileHere(dx-4,yy,10+broad,1,o.coat);
    tileHere(dx+3,yy,1,1,o.light);
  }
  tileHere(hip.x-7,hip.y-2,14,2,"#202336");
  tileHere(hip.x+2,hip.y-2,3,2,"#cc9c5c");
  if(uniform===undefined){
    tileHere(hx-10-broad,hy,5,7,ink);tileHere(hx-9-broad,hy,4,6,"#734735");
    tileHere(hx-9-broad,hy+1,4,2,"#cfad73");
    tileHere(hx+1,hy+2,5,6,"#162132");
    tileHere(hx+2,hy+3,3,4,"#ffeebd");tileHere(hx+2,hy+3,3,1,"#3b998f");
  }
  if(i===0){
    const flap=pt(hx-15-3*walk,hy+3+breath-walk*2);
    bend(g,pt(hx-5,hy),pt(hx-10,hy+1),flap,3,"#b84d21","#f79433");
    tileHere(flap.x-1,flap.y,3,2,"#ffca63");
    tileHere(hx-9,hy-2,16,4,"#a34822");tileHere(hx-7,hy-2,14,2,"#ffb749");
  }else if(i===1){
    tileHere(hx-7,hy-3,15,2,"#88bef2");tileHere(hx-8,hy+2,6,2,"#ff7c44");
  }else if(i===2){
    bend(g,pt(hx-8,hy-12),pt(hx-12,hy-9),pt(hx-12-walk*4,hy+1-bob),4,o.hair);
    tileHere(hx-13,hy-11,4,2,"#9df2c3");
  }
  const guard=costume==="chief"||costume==="guard", chief=costume==="chief";
  if(guard){
    tileHere(hx-5,hy,11,1,"#96b3bb");tileHere(hx+2,hy+2,4,2,chief?"#ffc260":"#86daf7");
    tileHere(hx-9,hy-2,4,8,ink);tileHere(hx-9,hy,4,1,"#457395");tileHere(hx-9,hy-6,1,6,ink);
    tileHere(hx-8,hy+2,1,1,"#bff66e");
  }else if(costume==="cleaner"){
    tileHere(hx-7,hy,14,2,"#ecf1bc");tileHere(hip.x-6,hip.y-4,13,2,"#bad1a4");
    tileHere(hx+1,hy+2,4,3,"#f8efc6");
  }
  if(c.name==="杜衡"){
    tileHere(hx-6,hy-2,14,3,"#eee8ce");tileHere(hx+1,hy-1,6,2,"#843143");
    for(let n=0;n<7;n++)tileHere(hx-4+n%3*3,hy+2+n,1,1,(t/126+n*5)%13<1?"#fff8b0":"#d19966");
  }
  if(c.name==="陆师傅" || c.name==="许川"){
    tileHere(hx-7,hy+2,14,2,"#ffefa4");tileHere(hip.x-7,hip.y-3,14,2,"#c4e9da");
  }
  g.save();g.translate(collar.x,collar.y);
  // The profile turns a beat ahead of the shoulders. Keep the hat pinned
  // to the skull even when the wearer bends over the counter.
  if(m.gaze && m.gaze!==dir)g.scale(-1,1);
  g.rotate((m.nod??0)+speech*(talk-.55)*.13);
  g.drawImage(portrait,-10,-16);
  if((t+881*i)%4100<118){
    const yy=i%3===0?-6:-5;
    tileHere(-1,yy,3,2,skin);tileHere(6,yy,2,2,skin);tileHere(-1,yy,3,1,ink);tileHere(6,yy,2,1,ink);
  }
  if(speech>.1 && Math.sin(t/68+i)+Math.sin(t/122)>.04){
    tileHere(3,-3,4,2,"#783431");tileHere(4,-2,2,1,"#eb9973");
  }
  if(guard){
    tileHere(-9,-21,17,7,ink);tileHere(-11,-19,21,5,ink);
    tileHere(-9,-19,18,4,"#345471");tileHere(-8,-20,15,1,"#537391");
    tileHere(-9,-15,18,1,chief?"#ffcb77":"#91e7ef");tileHere(2,-14,11,2,ink);
    tileHere(3,-19,3,3,chief?"#ffcb77":"#aac2cb");tileHere(4,-16,1,1,"#fef5cb");
  }else if(costume==="cleaner"){
    tileHere(-14,-13,6,7,ink);tileHere(-13,-12,4,5,o.hair);
    if(i===31){tileHere(-7,-12,2,2,"#dfc8ac");tileHere(-4,-6,3,1,"#d9a171");}
    else{tileHere(-14,-10,4,10,ink);tileHere(-13,-10,2,9,"#443548");tileHere(-13,-11,4,2,"#ffcb77");}
  }
  if(c.name==="何师傅"||c.name==="邵姨"){
    tileHere(-9,-12,15,1,"#17212e");tileHere(-2,-11,5,2,"#93c9c7");tileHere(5,-11,4,2,"#b9ddda");
  }
  if(c.name==="陆师傅"){
    tileHere(-9,-17,14,3,"#f6f1d0");tileHere(-10,-15,5,14,"#c2cfc6");
    tileHere(-11,-15,22,2,"#eff2e5");
  }
  g.restore();
  const second=arm(true);
  tileHere(hx-7-broad,hy,4,2,o.light);
  if(i===2||c.name==="许川"){
    tileHere(hx-7,hy+2,5,1,"#f3fff3");tileHere(hx-5,hy,1,5,"#f3fff3");
  }
  g.restore();
  return {hand,second,head:anchor(pt(collar.x,collar.y-(guard?21:16))),shoulder:anchor(shoulder)};
}

