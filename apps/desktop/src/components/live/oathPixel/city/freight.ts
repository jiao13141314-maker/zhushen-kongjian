import { Pixel, black, navy, steel, white, blend } from "./pixel";
import { river } from "./river";

function crane(p:Pixel,x:number,y:number,k:number) {
  const {l,b}=p,edge=0x673941;
  for(let i=0;i<4;i++){
    l(x-21+i,y+39,x-5+i,y,edge);l(x+18+i,y+39,x+3+i,y,edge);
  }
  b(x-10,y+4,20,9,edge);b(x-7,y+5,12,5,0x3a5970);
  b(x-36,y,88,4,edge);b(x-36,y,88,1,0xff8056);
  b(x-2,y-15,4,18,edge);l(x-29,y,x,y-15,edge);l(x+47,y,x,y-15,edge);
  for(let i=0;i<2;i++)b(x+k+i*3,y+2,1,16,edge);
  b(x+k-1,y+17,6,3,0xffbe4f);
}

export function inbound(p:Pixel) {
  const {b,l,bevel,n}=p;
  river(p,"day",72,-180,-72);
  for(let x=0;x<480;x+=55){
    // Early light on silos along the port, across the water.
    const y=51+n(14);
    for(let j=0;j<2;j++){
      const u=x+12*j;
      b(u,y,12,74-y,0x526079);b(u+2,y,6,74-y,0xb69487);b(u+8,y,3,74-y,0xe4c4a0);
      b(u+2,y-2,8,2,0x384c65);
    }
  }
  crane(p,273,33,19);crane(p,339,40,32);crane(p,26,36,19);
  b(0,1,480,94,0xffb983,.09);
  for(let j=0;j<3;j++){
    const u=87+j*154;
    b(u,2,3,116,navy);l(u,7,u+40,0,steel);
    for(let i=0;i<6;i++)l(u+1,7,u+77,89+i,0x445675);
    for(let i=0;i<6;i++)l(u+1,7,u-74,89+i,i===5?0x938686:0x30405b);
    bevel(u-6,75,15,46,0x4b5160,0x949ba9);
  }
  bevel(-2,85,484,9,0x354b66,0xac9b7f);
  for(let x=0;x<480;x+=18)bevel(x,95,4,20,0x404455,0x8c9294);
  bevel(-2,109,484,20,0x706f74,0xd5c6ad);
  b(0,115,480,5,0x434b5f);b(0,121,480,2,0xb3a295);
  for(let x=0;x<480;x+=38){b(x,110,2,18,navy);b(x+5,116,15,3,white);}
  // Port approach, not the night-time university exit. The three signals
  // start dark so the intervention can turn all of them green.
  for(const x of [56,209,411]){
    bevel(x-4,29,9,88,0x303b52,steel);bevel(x-7,104,15,14,0x363c4d,steel);
  }
  bevel(41,26,179,11,0x3b5362,white);
  bevel(66,19,134,46,0x125749,white);p.frame(69,22,128,40,0xb9debd);
  p.text("PORT",145,28,white,2,3);p.text("INDUSTRIAL",145,48,0xc8e6ba,1,2);
  b(82,33,4,13,white);b(83,33,12,4,white);
  for(let j=0;j<4;j++)l(85,34+j,101,50+j,white);
  bevel(324,30,105,7,0x213149,steel);
  for(const x of [341,367,393]){
    bevel(x-7,32,15,39,navy,steel);
    for(let i=0;i<3;i++){
      p.oval(x,40+i*11,5,5,black);p.oval(x,40+i*11,4,4,[0x5e2433,0x76552f,0x155346][i]);
    }
  }
  p.ramp(0,129,480,108,0x897d82,0xb8a490,7);
  for(let x=0;x<480;x+=68){
    b(x,129,1,107,0x6a5b61);b(x+1,129,1,107,0xd3c0a3);
    b(x+11,181,39,4,0xffedd1);
  }
  for(const y of [134,230])b(0,y,480,3,0xffcc64);
  for(const y of [150,206])for(let j=0;j<6;j++)b(0,y+j*3,480,2,0x423448,.095);
  for(const x of [44,209,411])for(let j=0;j<16;j++)l(x+j,129,x-92+j,236,0x3e354c,.32);
  for(const x of [124,337]){
    for(let j=0;j<4;j++)l(x+26,161+j,x,147+j,white);
    b(x,147,16,3,white);b(x,147,3,11,white);
    b(x,211,33,4,white);for(let j=-7;j<=7;j++)b(x+30,213+j,11-Math.abs(j),1,white);
  }
  p.dust(0,130,480,105,2300,0x3b2933,.25);
  p.dust(0,130,480,104,1300,white,.28);
  // Daylight truss casts a long diagonal shadow across the concrete deck.
  for(let j=0;j<11;j++)l(175+j,129,291+j,236,0x302e48,.29);
  b(0,237,480,33,navy);bevel(-1,237,482,12,0x7b7b82,0xcfc7ad);
  for(let x=0;x<480;x+=40){
    bevel(x,248,10,24,0x575866,0x9b9180);b(x+12,240,14,3,0xdf6329);
    l(x+10,266,x+40,249,0x949ca0);
  }
  bevel(-1,262,482,9,0x373f58,steel);
}

function box(p:Pixel,x:number,y:number,w:number,h:number,c:number,id:string){
  const {b,bevel}=p,shade=blend(c,black,.58),sun=blend(c,white,.34);
  bevel(x,y,w,h,c,sun);
  for(let j=5;j<w-6;j+=6){
    b(x+j,y+4,3,h-9,shade,.76);b(x+j+3,y+4,1,h-9,sun);
  }
  for(const u of [x+1,x+w-5]){
    b(u,y+2,4,h-4,sun);b(u+1,y+3,2,2,black);b(u+1,y+h-5,2,2,black);
  }
  b(x+7,y+7,id.length*6+4,11,shade);p.text(id,x+9+id.length*3,y+9,white);
  b(x+w-21,y+h-16,13,8,0xe6bd78);b(x+w-19,y+h-14,9,1,black);
  b(x+2,y+h-3,w-4,2,shade);
  p.dust(x+5,y+4,w-12,h-9,Math.floor(w/2),0x672532,.36);
}

export function freight(p:Pixel) {
  const {b,l,n,bevel}=p;
  p.ramp(0,0,480,124,0xf6b17f,0xffeda9,8);
  for(let x=0;x<480;x++){
    const y=33+9*Math.cos(x*.047)+6*Math.sin(x*.091)+n(3);
    b(x,y,1,74,0xb07d78);b(x,y+12+Math.cos(x*.04)*13,1,70,0x5b5668);
  }
  crane(p,147,39,29);crane(p,346,28,27);
  p.ramp(0,100,480,170,0xa5816b,0x6b5e60,9);
  for(let y=103;y<270;y+=34)for(let x=0;x<480;x+=60){
    p.frame(x,y,60,34,0x332637,.51);b(x+1,y+1,58,1,0xc79a7a);
  }
  for(let x=91;x<420;x+=29)bevel(x,62,4,43,0x344055,steel);
  for(let i=0;i<6;i++)b(91,65+i*6,311,1,0x363343);
  for(let i=0;i<50;i++){
    const x=88+i*6;
    for(const j of [-1,1])l(x,65,x+j*16,100,0x4b4650);
  }
  for(const x of [105,366])b(x,110,4,155,0xdba846);
  for(let j=0;j<35;j++){
    l(0,124+j,176,183+j,0x392a3d,.29);l(480,96+j,401,152+j,black,.29);
  }
  for(let j=0;j<7;j++)l(118+j,131,9+j,228,0x4b3336,.68);
  p.dust(10,111,455,157,2895,black,.23);
  for(const x of [0,383]){
    box(p,x,17,98,45,x===0?0x24516c:0xb34931,x===0?"N-20":"T-73");
    box(p,x,61,98,50,x===0?0xc45e36:0x2e5e66,x===0?"J-64":"T-91");
  }
  bevel(361,12,14,106,0xc0562f,0xffbf63);bevel(111,10,14,108,0xad432d,0xe59a49);
  bevel(83,4,315,13,0xba4529,0xffc673);
  for(let j=0;j<26;j++)l(90+j*11,7,99+j*11,14,0x5a2c36);
  // Suspended empty container and the shadow under the hoist.
  for(const x of [184,292])for(const i of [-3,3])b(x+i,0,2,36,black);
  bevel(171,26,136,9,0xeba237,white);
  for(let i=0;i<13;i++)for(let j=0;j<4;j++)l(174+j+i*10,28,179+j+i*10,33,black);
  box(p,163,34,152,48,0x25617f,"F-40");
  bevel(161,81,156,9,navy,steel);
  for(let i=0;i<21;i++)b(166+7*i,83,4,5,0x283447);
  b(150,137,159,39,0x261b34,.33);b(155,139,148,34,0x261b34,.15);
  for(const x of [0,410]){
    bevel(x,119,71,27,0x56627a,0xa6a79e);
    for(let j=0;j<8;j++)b(x+1,120+j*3,69,1,0x243048);
    box(p,x,144,71,76,x?0x813344:0x334468,x?"N-12":"J-51");
    for(const u of [x+10,x+28,x+44,x+60]){
      bevel(u,163,4,53,steel,white);
      b(u-3,195,11,3,navy);
    }
  }
  for(let x=0;x<480;x+=7)bevel(x,231,8,16,black,steel);
  for(const y of [230,238,247])b(0,y,480,2,0x222335);
  p.glow(237,92,120,23,0xffb045,.23);
}
