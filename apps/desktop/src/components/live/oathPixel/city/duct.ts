import { Pixel, black, navy, steel, ice, white, gold } from "./pixel";

function elbow(p:Pixel,x:number,y:number,w:number,oxidized:boolean) {
  const {b,bevel}=p,metal=oxidized?0x695051:0x315366;
  for(let j=0;j<16;j++){
    const c=j===0||j===15?black:j<3?0x152239:j<5?0x43677b:j===5?0x97adb3:metal;
    b(x+j,0,1,y-j-3,c);b(x+20,y-16+j,w,1,c);
    for(let i=0;i<42;i++){
      const a=i*Math.PI/82,r=19-j;
      b(x+20-r*Math.cos(a),y-19+r*Math.sin(a),2,2,c);
    }
  }
  bevel(x-3,y-35,22,7,0x293948,steel);
  for(let i=x+29;i<x+w+9;i+=46){
    bevel(i,y-19,7,22,0x253648,steel);b(i+3,y-17,1,17,0x8a8277);
  }
}

export function duct(p:Pixel) {
  const {b,n,l,ring,bevel,glow,oval}=p;
  p.ramp(0,0,480,270,0x0f1728,0x132232);
  for(let y=1;y<122;y+=11)for(let x=-12;x<480;x+=24){
    const u=x+(y%2)*12;
    b(u,y,23,10,p.pick([0x1b3043,0x213447,0x25384a]));
    b(u+2,y+1,20,1,0x416073);p.dust(u+1,y,20,10,4,black,.34);
  }
  for(let j=0;j<36;j++){
    const x=n(480);b(x,0,3+n(13),16+n(76),0x335749,.24);
  }
  elbow(p,3,44,54,true);elbow(p,79,21,157,false);elbow(p,374,37,97,false);
  for(const x of [3,20,42,379,395,422,443,466]){
    bevel(x,32,10,94,0x364759,0x86a4a1);b(x+3,33,2,91,0x617680);
    for(const v of [55,89,113])bevel(x-1,v,12,6,navy,steel);
  }
  // Shutter recessed over eleven rungs. The seventh is exactly at y=59.
  bevel(269,1,100,19,0x282e38,0x75888b);
  for(let u=275;u<363;u+=8)b(u,4,4,13,black);
  b(272,17,94,2,gold);
  for(const u of [288,345]){
    bevel(u,14,6,115,0x9f6040,0xf8bd60);b(u+1,15,1,110,0xebb669);
  }
  for(let j=0;j<11;j++){
    const y=113-9*j;
    bevel(291,y,58,5,0x7b563b,0xe8ae57);
    b(297,y+1,46,1,0xf6c77d);
  }
  for(const u of [285,347])for(const v of [38,99])bevel(u,v,9,8,steel,0xbb8552);
  glow(320,23,61,29,0xe39237,.38);
  b(263,9,6,39,0x141223);
  // Painted direction arrow at the base of the service tunnel.
  bevel(367,50,50,49,navy,steel);p.text("B2",392,57,white,2,4);
  b(381,81,28,4,white);for(let j=-7;j<=7;j++)b(373+Math.abs(j),83+j,11-Math.abs(j),1,white);
  // Deep water behind reinforced glass. The tank is empty until the cue.
  bevel(63,20,203,102,0x344c5b,0x82a6b3);
  bevel(68,25,193,92,navy,0x79abaf);
  p.ramp(74,30,181,81,0x1da3b4,0x073951,9);
  for(let j=0;j<83;j++){
    const x=75+n(175),h=n(70);
    b(x,31,1+n(3),h,0x72ebce,.045);
  }
  for(let j=0;j<8;j++){
    const u=78+n(156);
    for(let i=0;i<5;i++)l(u+i,31,Math.min(254,u+23+i),103,ice,.08);
  }
  for(let i=0;i<33;i++){
    const x=77+n(174),y=34+n(74);
    ring(x,y,1+n(2),1+n(2),0x90efe4,.45);b(x,y-1,1,1,ice);
  }
  for(let k=0;k<149;k++){
    const x=75+n(170);
    b(x,30+n(7),1+n(10),1,ice,.54);
  }
  for(const x of [71,129,196,254]){
    bevel(x-2,27,6,88,0x224153,0x7fb3bf);
    for(let y=31;y<111;y+=13)b(x,y,2,2,0x72b6bc);
  }
  for(const x of [113,178,246])for(const i of [0,1,2,6])l(x+i,32,x-32+i,108,ice,.28);
  b(71,23,185,2,ice);glow(161,32,87,24,0x00ffec,.52);
  bevel(209,76,39,31,0xb76c3e,white);
  b(212,79,33,25,0xd6b568);b(214,81,29,4,0x962432);
  for(let i=0;i<4;i++)b(215,88+i*4,18+n(9),2,0x654238);
  // Half-submerged runnels and overlapping lines of reflected light.
  p.ramp(0,122,480,148,0x102f47,0x0b1a30);
  for(let y=0;y<145;y++){
    const w=178+y*.28;
    b(163-w/2+Math.sin(y*.07)*7,122+y,w,1,0x21c2d5,.39*(1-y/145));
    for(let j=0;j<6;j++){
      const u=75+n(177);
      b(u,122+y,2+n(16),1,ice,n(8)*.05*(1-y/145));
    }
    b(290+n(8),122+y,47+n(18),1,0xff8c35,n(9)*.028*(1-y/145));
  }
  for(let j=0;j<3020;j++){
    const x=n(480),y=121+n(149);
    b(x,y,1+n(14),1,j%4===1?0x4082a3:0x070e29,.21);
  }
  for(const [x,y] of [[120,145],[343,179],[240,218],[151,246],[394,235]]){
    for(const r of [6,16,23])ring(x,y,r,Math.round(r*.26),0x59c7d8,.29);
  }
  for(const side of [-1,1]){
    const x=side===-1?0:418;
    p.shadow(x,121,62,147);
    bevel(x,116,62,154,navy,steel);
    for(let y=121;y<269;y+=7)bevel(x+1,y,59,8,0x223748,steel);
    for(let i=0;i<6;i++)b(x+5+i*10,118,3,150,black);
    for(const u of [x+1,x+58])b(u,118,3,150,0x835340);
    for(const v of [146,192,236]){
      b(x-1,v,65,4,0x283844);b(x,v,63,1,0x938265);
    }
    const u=x+30;
    bevel(u-6,77,14,83,0x633d3a,steel);oval(u,149,13,9,0x354453);
    oval(u,149,10,7,black);ring(u,95,14,14,0xc94430);ring(u,95,12,12,0x833e39);
    for(let j=0;j<5;j++){
      const t=j*Math.PI*.4;
      l(u,95,u+13*Math.cos(t),95+13*Math.sin(t),0xc46543);
    }
    oval(u,95,3,3,0xf38b55);
  }
  glow(168,115,115,36,0x0ae6f7,.29);
}
