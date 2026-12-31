import { Pixel, black, navy, steel, ice, white, gold } from "./pixel";
import { river } from "./river";

// The chase is horizontal. The full road between y=129 and y=236 is clear.
// Span members stay behind the far guardrail, below the closer rail at bottom.
export function bridge(p:Pixel) {
  const {b,bevel,l,glow,n}=p;
  river(p,"night",65,-180,320);
  for(let x=0;x<480;x+=26){
    const color=p.pick([0x82e0f7,0xe05775,0xffc75f,0x308ad0]);
    for(let j=0;j<23;j++)b(x+n(20),75+n(42),2+n(10),1,color,.4);
  }
  // Trussed steel arch, with individually plated, riveted connections.
  const rib=(x:number,y:number,u:number,v:number,w:number)=>{
    const d=Math.hypot(v-y,u-x)||1;
    for(let i=-w;i<=w;i++){
      const dx=(v-y)*i/d,dy=-(u-x)*i/d;
      const c=i===w||i===-w?black:i===w-1?0x6492b5:i===1?0x42396a:0x14223f;
      l(x+dx,y+dy,u+dx,v+dy,c);
      l(x+dx,y+dy+.49,u+dx,v+dy+.49,c);
    }
  };
  for(const sign of [-1,1]){
    const x=240+sign*197;
    for(let j=0;j<3;j++){
      const v=111-47*j;
      rib(x-20,v,x+20,v-47,3);rib(x+20,v,x-20,v-47,3);
      bevel(x-25,v-4,51,10,navy,steel);
    }
    for(const u of [x-23,x+16]){
      bevel(u,-2,10,120,0x24395a,steel);
      b(u+2,0,2,115,0x739ace);b(u+7,0,2,115,0x111832);
      for(let k=0;k<12;k++)b(u+4,k*10,2,2,0x6b7590);
    }
    for(let j=0;j<3;j++){
      const y=j*47+10;
      bevel(x-29,y,59,8,0x171f37,steel);b(x-26,y+1,53,1,0x418dc2);
      b(x-17,y+6,34,2,0x48ffff);glow(x,y+8,37,16,0x149efc,.72);
    }
    const point=(u:number)=>Math.round(215-Math.sqrt(Math.max(0,231*231-u*u)));
    for(let j=0;j<10;j++) {
      const a=j*17,c=a+17;
      const u=240+a*sign,v=240+c*sign,y=point(a),h=point(c);
      rib(u,y,v,h,5);
      if(j%2===1){
        b(v-2,h,5,111-h,black);b(v-1,h,1,111-h,0x698ea9);
        for(const k of [0,1])b(v-2,h+6+k*44,5,3,0x32304d);
      }
      l(u,y+3,v,h+3,0x9d68cd);
      if(h>0){b(v-1,h-3,3,2,0xffc896);glow(v,h,9,9,0xd561da,.54);}
    }
  }
  // Sodium lights illuminate only the edges, leaving space for headlights.
  for(const x of [103,337]){
    bevel(x,43,5,79,navy,steel);
    l(x,51,x+27,36,steel);l(x,52,x+27,37,black);
    bevel(x+19,34,27,6,steel,white);b(x+21,39,23,2,white);
    glow(x+32,41,38,30,0xff9f47,.72);
  }
  // Off-ramp marker, with the downward route to the university.
  bevel(187,40,107,8,navy,steel);
  for(const x of [196,279])bevel(x,42,5,74,navy,steel);
  bevel(184,46,113,37,0x0b574f,0x93d5b6);p.frame(187,49,107,31,ice);
  p.text("UNIVERSITY",225,56,white);p.text("EXIT",225,68,white,1,4);
  for(let i=0;i<3;i++)l(263+i,56,279+i,72,white);
  b(269,70,13,3,white);b(279,60,3,13,white);
  b(0,108,480,3,black);b(0,108,480,1,steel);
  for(let x=4;x<480;x+=24)bevel(x,103,5,20,navy,steel);
  bevel(-1,115,482,14,0x354666,steel);b(0,119,480,3,navy);
  for(let x=0;x<480;x+=24){
    b(x,116,1,12,black);b(x+7,123,10,2,0xffc16b);
  }
  p.ramp(0,129,480,108,0x14223d,0x283250,7);
  for(const x of [45,440])glow(x,133,58,33,0x2489ff,.44);
  for(const x of [134,366])glow(x,136,86,86,0xff8940,.3);
  for(const y of [151,212])for(let j=0;j<3;j++)b(0,y+5*j,480,3,black,.115);
  for(const x of [16,413])for(let j=0;j<32;j++)l(x+j,129,x+44+j,236,black,.3);
  for(let x=0;x<480;x+=60)b(x,182,33,3,0xdfd6bd,.88);
  for(const y of [134,231])b(0,y,480,2,gold);
  for(const x of [61,329])for(const y of [157,210]){
    b(x,y-1,32,3,0xa9bec6,.56);
    for(let i=-7;i<=7;i++)b(x+28,y+i,12-Math.abs(i)*1.6,1,0xa9bec6,.61);
  }
  p.dust(0,130,480,105,2150,black,.2);
  p.dust(0,130,480,105,1500,0x8490b7,.13);
  for(const u of [187,190,193])l(u,129,u+17,236,black,.53);
  b(0,237,480,33,black);b(0,241,480,10,0x122747);
  bevel(-1,236,482,8,0x475878,0x8fc2d7);
  for(let x=0;x<480;x+=30){
    bevel(x,243,6,23,0x263d54,steel);b(x+15,239,9,2,0xff7138);glow(x+19,239,14,7,0xff4930,.48);
    rib(x+3,264,x+29,249,2);
  }
  bevel(-1,260,482,13,navy,steel);b(0,263,480,1,0x547eb5);
}
