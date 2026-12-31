import { Pixel, black, navy, steel, gold, white, ice } from "./pixel";
import { cabinet, laptop, plant, sheet } from "./props";
import { river } from "./river";

function glazing(p:Pixel,width:number,back:number) {
  const {b,l}=p;
  b(0,0,width,back,0x2367ac,.19);
  for(let x=0;x<width;x+=54){
    b(x,0,5,back,black);b(x+1,0,1,back,0x4175a1);
    b(x+5,0,1,back,0x66c8d6,.55);
    if(x%108===0)for(const offset of [0,1,2,3,4,7,8,17])
      l(x+35+offset,0,x+9+offset,back-1,0xa7f4fc,.14);
  }
  b(0,back-14,width,2,navy);b(0,back-15,width,1,0x76a8b7);
  p.bevel(-1,back-4,width+2,7,navy,0x6eb8e2);
  b(0,back-2,width,1,0x3687ae);
}

function painting(p:Pixel,x:number,y:number) {
  const {b,l,ring,oval,glow}=p;
  p.bevel(x-29,y-34,59,69,0xb2753e,white);
  p.frame(x-26,y-31,53,63,0x533229);
  p.frame(x-25,y-30,51,61,gold);
  b(x-23,y-28,47,57,0x22152d);
  glow(x,y-2,23,27,0xf28c40,.6);
  ring(x,y-4,19,19,0xffca6a);ring(x,y-4,21,21,0x905339);
  for(let j=0;j<18;j++){
    const a=j*Math.PI/9;
    l(x+Math.cos(a)*13,y-4+Math.sin(a)*13,x+Math.cos(a)*16,y-4+Math.sin(a)*16,0xdc8b55);
  }
  for(let i=0;i<17;i++){
    const r=Math.round((i<11?i*.68:7*Math.sqrt(1-((i-11)/6)**2)));
    b(x-r,y-15+i,1+r*2,1,0xff6042);
    b(x-r+1,y-15+i,r*2-1,1,0xb31528);
  }
  oval(x,y-2,6,5,0xb51524);l(x-2,y-10,x-4,y-4,white);
  for(const side of [-1,1]){
    for(let i=0;i<23;i++){
      const u=x+side*i,v=y+17+Math.round(i*.443);
      b(u,v,1,y+29-v,0x733f2e);
      for(let j=0;j<2;j++){
        const t=y+12+9*j+Math.round(2.4*Math.cos(i/2))-Math.floor(i*.28);
        b(u,t,1,3,0x737e3a);
        if(i%5===2){oval(u,t-1,2,2,0x779440);b(u,t-4,2,3,0xbeba53);}
      }
    }
  }
}

function trolley(p:Pixel,x:number,y:number) {
  const {b,bevel}=p;
  p.shadow(x,y-10,59,11);
  for(const u of [x+2,x+51]){
    p.oval(u+2,y-1,4,3,black);b(u,y-3,3,3,steel);
    bevel(u,y-27,4,24,0x4e5970,0x949ca6);
  }
  for(const v of [y-8,y-25])bevel(x,v,58,5,0x46556e,0x8a9aa1);
  bevel(x+8,y-20,41,12,0x795338,0xd2a063);
  b(x+21,y-17,13,4,0x362035);
  bevel(x,y-34,58,10,0x586584,0x94a7aa);
  for(let j=0;j<3;j++)sheet(p,x+4+j,y-36-j*2);
  sheet(p,x+32,y-36,true);
}

export function archive(p:Pixel) {
  const {b,n,bevel,glow}=p;
  river(p,"night",67,104,188);
  p.ramp(0,91,480,179,0x253858,0x111832);
  for(let y=91;y<270;y+=19)for(let x=0;x<480;x+=25){
    b(x,y,24,18,n(2)?steel:black,.046);
    if(n(2))for(let i=1;i<18;i+=4)b(x+1,y+i,23,1,steel,.046);
  }
  p.dust(0,93,480,177,3600,0xaabddd,.073);
  // Slant the city light across the carpet. No overhead lights in this room.
  for(let y=0;y<169;y++)for(let j=0;j<4;j++){
    const x=j*54+Math.floor(y*.62)+5;
    b(x,91+y,48,1,0x56baff,.225*(1-y/169));
    if(y<60)b(x,91+y,2,1,ice,.15*(1-y/60));
  }
  glazing(p,220,92);
  b(219,0,261,97,0x1b2943);b(219,96,261,4,black);
  for(const x of [219,293,377,456])bevel(x,-2,5,100,navy,steel);
  painting(p,258,44);
  // Frosted glass lets the corridor light through without baking in a guard.
  bevel(302,9,71,92,0x33465c,steel);
  bevel(306,13,63,85,0x192539,0x92a0ae);
  p.ramp(310,17,55,66,0xd2aa74,0x67515b,6);
  p.dust(310,17,54,66,850,white,.138);
  for(let j=0;j<9;j++)b(310,19+j*7,55,1,white,.16);
  bevel(320,34,35,22,navy,gold);p.text("78",337,38,white,2);
  for(const y of [26,78])b(305,y,3,8,0xb5956b);
  bevel(358,62,6,16,0x3a2932,white);b(350,67,14,3,gold);
  b(308,96,59,2,white);glow(337,98,55,18,0xffac55,.61);
  for(let i=0;i<56;i++)b(308-i*.17,98+i,59+i*.41,1,0xeaa458,.18*(1-i/56));
  for(let j=0;j<3;j++)cabinet(p,382+j*33,111,5,3-j);
  for(const x of [4,408]){
    for(let j=0;j<2;j++){
      const u=x+j*33;
      cabinet(p,u,169,4,2+j);
      cabinet(p,u,238,3,j);
      bevel(u+3,77,28,13,0x825849,0xb79777);
      bevel(u+2,74,30,5,0x9e8067,0xbba982);b(u+12,81,9,4,black);
    }
    b(x,90,66,153,0x080e25,.17);
  }
  trolley(p,139,127);
  for(let x=-12;x<480;x+=34)cabinet(p,x,306,3,2);
  b(0,242,480,28,0x090c1f,.62);
  glow(134,97,103,44,0x39bfff,.21);
  glow(246,41,40,39,0xf08d59,.12);
}

function conference(p:Pixel) {
  const {bevel,b,oval,glow}=p;
  for(let j=0;j<5;j++){
    const x=136+j*49,y=j===2?54:62;
    bevel(x-16,y,33,35,0x2e1e2a,0xa56245);
    bevel(x-14,y+3,29,23,0x452835,0x745045);
    b(x-12,y+5,2,18,0x9e5d41);
    for(const u of [x-8,x,x+8])b(u,y+11,2,2,black);
    for(const u of [x-20,x+16])bevel(u,y+18,5,11,0x8d6336,gold);
  }
  p.shadow(95,99,279,28);
  bevel(112,101,245,25,0x442530,0x824236);
  for(let i=0;i<38;i++)b(120+i*6,112,2,11,0x8d5035);
  for(const [y,c] of [[93,black],[91,0x5b2f2e],[88,gold],[86,0x9a553e]]){
    for(const x of [127,341])oval(x,y+7,36,17,c);
    b(127,y-10,215,35,c);
  }
  b(123,80,219,27,0x793e32);
  p.dust(121,80,219,27,350,0xf7a752,.22);
  b(117,93,234,3,0x462734);b(117,93,234,1,gold);
  for(let j=0;j<5;j++){
    const x=136+j*49;
    bevel(x-17,80,35,12,0x352334,0x995332);
    if(j===1||j===4)sheet(p,x-8,81);
    if(j!==2){
      oval(x+10,92,3,1,black);p.l(x+10,91,x+14,85,black);b(x+13,84,4,2,navy);
      b(x-14,79,4,9,0x76a8bd);b(x-13,77,2,2,gold);b(x-13,80,1,5,ice);
    }
    bevel(x-14,97,29,10,0x4a282b,0x8a5238);
    b(x-4,103,10,1,gold);
  }
  laptop(p,234,91);sheet(p,272,96);
  for(const u of [134,334]){
    bevel(u-15,112,31,10,0x4c2932,gold);b(u-7,116,15,2,gold);
  }
  glow(234,89,35,20,0x138dbe,.18);
}

export function board(p:Pixel) {
  const {b,bevel,glow,l,ring}=p;
  river(p,"night",67,224,325);
  p.ramp(0,89,480,181,0x37546c,0x14172e);
  for(let x=0;x<480;x+=40)for(let y=92;y<270;y+=20){
    p.frame(x,y,40,20,black,.4);b(x+1,y+1,38,1,0x85a7af,.24);
  }
  glazing(p,480,89);
  // Brass-inlaid carpet and surrounding polished stone.
  b(85,102,310,130,0x252238);
  for(let j=0;j<4;j++)p.frame(87+j*3,104+j*3,306-j*6,126-j*6,j===1?gold:0x8f5839);
  for(let i=0;i<35;i++)for(let j=0;j<12;j++){
    const x=104+i*8,y=121+j*9;
    l(x-4,y,x,y+4,0x534052,.37);l(x+4,y,x,y+4,0x534052,.37);
  }
  for(let j=0;j<5;j++)ring(240,171,70+5*j,36+2*j,0x845c48,.55);
  for(let j=0;j<9;j++)for(let y=0;y<139;y++){
    const x=j*54+(j-4)*y*.12;
    b(x,92+y,48,1,j%3?0x48bffd:0xfba45c,(1-y/139)*.125);
  }
  for(const x of [0,398]){
    b(x,0,82,107,0x321e31);
    for(let j=0;j<14;j++)bevel(x+j*6,-1,6,102,0x583035,0x9b5b39);
    bevel(x,98,82,9,0x382131,gold);
    for(const u of [x+5,x+72]){
      bevel(u,22,5,55,0xc18f58,white);b(u+1,26,3,42,white);glow(u,48,13,52,0xfca635,.65);
    }
    plant(p,x+(x===0?15:52),159,true);
    bevel(x+6,187,70,35,0x342030,gold);bevel(x+4,182,74,22,0x874832,0xffb959);
    for(const u of [x+20,x+37,x+54])sheet(p,u-4,188);
  }
  for(const u of [14,41]){
    bevel(u,17,28,89,0x4d282b,gold);bevel(u+3,20,22,78,0x713633,0x98513e);
  }
  for(const x of [36,45])b(x,55,2,25,gold);
  b(15,104,53,2,white);glow(42,106,36,18,0xfea948,.43);
  // A blank screen. Call participants and any change of state belong to the scene.
  for(const x of [385,445])bevel(x,78,5,43,navy,steel);
  bevel(369,18,92,67,navy,steel);
  p.ramp(372,21,86,61,0x416488,0x152d4e,7);
  for(let j=0;j<3;j++)ring(415+6*Math.sin(j*2.094),51+6*Math.cos(j*2.094),9,9,0xa4dcf4);
  for(const y of [17,84])bevel(366,y,98,4,0x785239,gold);
  glow(414,55,46,32,0x38b5ff,.28);
  conference(p);
  for(let x=0;x<480;x+=24)bevel(x,253,25,20,0x23192b,0x633933);
  bevel(0,244,480,11,0x50292c,0xb97742);
}
