import {bump, ease, mix, type Cut} from "./stage"

export type Paint=CanvasRenderingContext2D
const colors=new Map<number,string>()
const hex=(n:number)=>{
  let s=colors.get(n)
  if(!s){s="#"+n.toString(16).padStart(6,"0");colors.set(n,s)}
  return s
}
const d=0x0e1221, n=0x202e46, w=0xffedc4, r=0xff614c, o=0xf3aa51, t=0x70d7d9, i=0x576784
export function brush(g:Paint){
  function b(x:number,y:number,s:number,h:number,c:number,alpha=1){
    const a=g.globalAlpha;g.globalAlpha=a*alpha;g.fillStyle=hex(c)
    g.fillRect(Math.round(x),Math.round(y),Math.round(s),Math.round(h));g.globalAlpha=a
  }
  function l(x:number,y:number,u:number,v:number,c:number,alpha=1){
    const k=Math.ceil(Math.max(Math.abs(x-u),Math.abs(y-v)))||1
    for(let j=0;j<=k;j++)b(mix(x,u,j/k),mix(y,v,j/k),1,1,c,alpha)
  }
  function oval(x:number,y:number,rx:number,ry:number,c:number,alpha=1){
    for(let j=-Math.floor(ry);j<=ry;j++){
      const v=Math.round(rx*Math.sqrt(1-(j/(ry+.3))**2))
      b(x-v,y+j,v*2+1,1,c,alpha)
    }
  }
  function shine(x:number,y:number,rad:number,c:number,z=.52){
    for(let k=6;k>0;k--)oval(x,y,rad*k/6,rad*k/6,c,z*(7-k)/21)
  }
  return {b,l,oval,shine}
}
export type Ink=ReturnType<typeof brush>
function car(p:Ink,x:number,y:number,skin:number,police:boolean,clock:number,dir=1,size=1){
  const b=(u:number,v:number,a:number,h:number,c:number,k=1)=>p.b(x+size*(dir>0?u:-u-a),y+v*size,a*size,h*size,c,k)
  const circle=(u:number,v:number,s:number,h:number,c:number,k=1)=>p.oval(x+dir*u*size,y+v*size,s*size,h*size,c,k)
  circle(-3,0,51,6,0x090f20,.72)
  const shine=(u:number,v:number,k:number,c:number)=>p.shine(x+u*dir*size,y+v*size,k*size,c)
  b(-48,-22,97,19,d);b(-46,-25,83,4,d);b(-34,-30,57,6,d);b(-27,-36,44,8,d)
  b(-25,-37,39,1,i);b(-43,-24,78,11,skin);b(-46,-21,92,13,skin)
  for(let j=0;j<11;j++){
    b(-27-j,-35+j,44+j*2,1,skin)
    b(14+j,-34+j,6,1,0x5c88a4)
  }
  b(-43,-23,79,2,0xd9d9bc,.66)
  b(-45,-19,92,3,d,.44);b(-45,-11,92,5,n)
  b(-24,-33,18,11,d);b(-3,-33,19,11,d)
  b(-22,-32,14,9,n);b(-1,-32,15,9,n)
  b(-21,-32,9,2,t,.42);b(0,-32,11,1,t,.54)
  for(let j=0;j<7;j++)b(8-j,-31+j,2,1,t,.49)
  b(-33,-18,2,7,i);b(-6,-22,1,13,d,.7);b(-17,-20,4,1,d);b(2,-20,5,1,d)
  b(28,-21,17,1,w);b(23,-23,10,1,w);b(43,-18,6,4,w);b(-47,-19,4,5,r)
  b(44,-9,7,3,i);b(-50,-8,7,3,i)
  for(const u of [-29,30]){
    circle(u,-6,10,8,d);circle(u,-6,7,7,0x10141e);circle(u,-6,4,4,i)
    const f=clock*18
    b(u+3*Math.cos(f),-6+3*Math.sin(f),2,1,w)
    circle(u,-6,2,2,n)
  }
  shine(46,-16,9,w)
  for(let q=0;q<14;q++)b(48+q*4,-18-q*.17,4,4+q*.91,w,.22-.011*q)
  if(police){
    const blink=Math.floor(clock*5)%2===0
    b(-16,-40,22,4,d);b(-15,-40,9,3,r);b(-4,-40,9,3,0x598eff)
    shine(blink?-11:0,-39,19,blink?r:0x56aff9);b(-13,-17,26,8,0xe9ddd0)
    b(-8,-16,4,6,0x4765bd);b(1,-16,4,6,0x4765bd)
  }
}
export function chopper(p:Ink,x:number,y:number,clock:number,scale=1,blades=true){
  const b=(a:number,t:number,w:number,h:number,c:number,k=1)=>p.b(x+scale*a,y+scale*t,w*scale,h*scale,c,k)
  const body=(a:number,t:number,w:number,h:number,c:number,k=1)=>p.oval(x+scale*a,y+scale*t,w*scale,h*scale,c,k)
  if(blades){
    body(-6,-51,76,3,0xd1b888,.19);const wing=Math.round(75*Math.cos(clock*24))
    b(-6-Math.abs(wing),-51,Math.abs(wing)*2,2,0x92928d)
    b(-6+wing,-51,7,1,w)
  }
  b(-8,-51,5,13,d);b(-17,-44,26,6,d)
  b(-18,-42,22,4,i);b(-4,-49,1,7,t)
  b(-82,-33,65,7,d);b(-81,-32,60,4,i);b(-79,-31,44,1,0xb6ada2)
  b(-83,-43,5,22,d);b(-81,-43,4,13,r);b(-79,-32,2,11,n)
  body(-80,-31,10,10,t,.13)
  for(let j=-10;j<11;j++)b(-81+j*Math.cos(clock*23),-31+j*Math.sin(clock*23),2,1,cream)
  body(1,-25,41,18,d);body(4,-25,37,16,i)
  body(6,-21,32,12,n);b(-24,-38,32,21,0x344c58)
  b(-25,-35,28,22,d);b(-22,-33,22,20,0x222e3f)
  b(-15,-32,13,11,0x3b5668);b(-15,-31,8,2,t)
  body(21,-29,16,10,0x1b263c);body(22,-31,13,7,0x396985)
  b(22,-37,6,2,0x92bbc4);b(21,-40,2,20,d)
  b(-34,-18,69,3,0xc25438);b(28,-19,7,1,w)
  b(-17,-10,3,9,d);b(20,-10,3,9,d);b(-28,-2,61,2,d);b(-22,-2,50,1,i)
  b(31,-4,6,2,d);b(-81,-45,4,2,r);b(30,-16,4,2,whiteL)
}
const cream=0xe2af71,whiteL=0xffefce
// A line from inside a moving vehicle follows its roof while its occupants are hidden.
export function driverPosition(c:Cut){
  const {room,m,tick,u}=c
  if(c.car){
    const skid=m==="skid"?bump(u,.27,.77):0
    const road=room==="跨河大桥"
    const x=road?306+22*Math.sin(tick)-36*skid:room==="出城公路"?231:mix(206,c.talking?349:557,ease(u,.56,1))
    const y=road?186+11*Math.cos(tick*2)+32*skid:194
    return {x,y,skid}
  }
  if(m==="lift_off"&&room==="犀牛停机坪"){
    const f=ease(u,.4,.95)*(c.talking?.43:1)
    return {x:243+107*f,y:143-176*f+Math.sin(tick*7),skid:f}
  }
  return undefined
}
export function motors(p:Ink,c:Cut){
  const {room,m,tick,u}=c
  if(c.car){
    const jam=room==="出城公路"
    const road=room==="跨河大桥"
    const patrol=m==="drive"&&jam
    if(jam){
      for(let i=0;i<6;i++)car(p,45+75*i,120+[6,0,15][i%3],[0x526e82,0x5b323a,0x4d5e6d][i%3],false,0,1,.75)
    }
    for(let i=0;i<29;i++){
      const x=480-((tick*370+i*47)%511),y=134+(i*47)%91
      if(road&&!jam)p.b(x,y,9+(i*17)%22,1,i%3===0?0x9fb8db:0x647795,.2)
    }
    const {x:lead,y,skid}=driverPosition(c)!
    if(road&&m==="wreck")car(p,361,150,0x3e4654,false,0)
    if(road&&m!=="trail"){
      const chase=116+24*Math.sin(3*tick)+44*skid-(m==="skid"?185*ease(u,.67,.96):0)
      car(p,chase,149,0xd9d1be,true,tick)
      car(p,chase+58,216,0xddcdbb,true,tick+.2)
    }
    car(p,lead,y,patrol?0xdee0d2:0x915040,patrol,tick)
    if(skid>0)for(let j=0;j<14;j++)p.l(lead-26,y-5,lead-26-j*2*skid,y-8+(j%3)*7,o,skid)
  }
  if(room==="女王大街"&&!c.car){
    car(p,(tick*118+320)%609-67,157,0x567c8c,false,tick)
    car(p,583-(tick*163+50)%680,221,0x8d4a52,false,tick,-1)
  }
  if(room==="出城公路"&&!c.car)for(let i=0;i<5;i++)car(p,45+i*104,125,0x74495d,i===0,0,1,.81)
  if(room==="后院车库"&&!c.car)car(p,72,125,0x89423c,false,0,1,.94)
  if(room==="犀牛停机坪"){
    const vehicle=driverPosition(c)
    const f=vehicle?.skid??(m==="glide"?1:0)
    p.oval(241,140,72-40*f,8,d,.48*(1-f))
    chopper(p,vehicle?.x??(243+107*f),vehicle?.y??(143-176*f+Math.sin(tick*7)),tick,1.38)
  }
  if(room==="运输船"){
    if(m==="flight")chopper(p,112+140*ease(u),144-132*ease(u),tick,1-.75*ease(u))
    else if(!["watch","news","epilogue","flight","horn"].includes(m))chopper(p,115,139,tick,.73,m==="rotor")
  }
}

