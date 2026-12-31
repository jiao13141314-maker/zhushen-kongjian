import { Pixel, black, navy, white, gold, steel } from "./pixel";
import { blinds, cabinet, folders, laptop, plant, sheet } from "./props";

function leather(p:Pixel,x:number,y:number,w:number,h:number) {
  p.bevel(x,y,w,h,0x4a2130,0xa3523e);
  p.bevel(x+2,y+3,w-4,h-6,0x833833,0xbc6142,0x63292b);
  p.b(x+3,y+h-6,w-6,3,0x622632);
  for(let u=x+8;u<x+w-6;u+=10){
    p.b(u,y+8,2,2,0x4b1c28);p.b(u,y+10,2,1,0xbb5a3e);
  }
}

function desk(p:Pixel){
  const {b,bevel,l,oval,glow}=p;
  p.shadow(158,90,168,40);
  leather(p,221,63,38,35);
  b(158,99,166,30,black);b(161,101,160,26,0x502934);
  bevel(193,108,97,18,0x653436,0x965442);
  p.frame(197,111,89,12,0x925336);
  for(const x of [161,291])for(let i=0;i<2;i++){
    const y=109+9*i;
    bevel(x,y,30,10,0x754036,0xb77145);b(x+11,y+4,8,3,black);
    b(x+12,y+4,6,1,gold);
  }
  bevel(154,84,173,26,0x8d4935,0xffbe76);
  b(156,85,169,21,0xbe7645);p.dust(156,86,165,19,136,0x794238,.65);
  b(156,106,169,2,0xe7a45b);
  bevel(201,88,75,17,0x15423c,0x58302d);
  p.frame(203,90,71,13,0x45826c);
  sheet(p,212,91);sheet(p,216,92,true);sheet(p,287,91);sheet(p,292,89,true);
  // A brass lamp and an ashtray. The incoming cheque is carried by the cast.
  oval(171,98,11,4,0x643d27);oval(171,97,9,3,gold);
  b(170,80,3,17,0x946133);b(170,80,1,17,white);
  bevel(157,72,29,11,0x0d7960,0x52da84);b(159,74,23,2,0x42bc7f);
  b(158,82,27,2,white);glow(171,86,30,18,0xffbc3d,.76);
  oval(191,101,7,3,0x6e342e);oval(191,100,7,3,0xc29150);
  oval(191,100,5,2,navy);
  l(187,99,196,96,0xb5532d);l(187,100,196,97,0x613835);
  p.ring(313,93,4,3,white);b(303,87,9,10,0xcc9e6f);
  oval(307,87,5,2,white);oval(307,87,3,1,0x46212c);
  l(259,94,266,98,black);b(264,97,2,1,gold);
}

export function office(p:Pixel){
  const {b,n,l,bevel,oval,frame,glow}=p;
  b(0,0,480,270,0x402533);
  for(let j=0;j<20;j++)for(let x=-(j%3)*29;x<480;x+=87){
    const y=82+j*10;
    b(x,y,86,9,p.pick([0x7d473b,0x764139,0x683735,0x6a3935]));
    b(x,y,86,1,0x9b6044);b(x+2,y+5,1,1,0x44202b);
    for(let k=0;k<5;k++)b(x+2+n(53),y+1+n(8),7+n(21),1,n(2)?black:0xf79451,.14);
  }
  p.shadow(116,111,248,110);b(116,111,248,110,0x432733);
  for(const dx of [2,6,13,16])frame(116+dx,111+dx,248-2*dx,110-2*dx,0xbd7644,.79);
  b(134,129,212,74,0x352637);
  for(let j=0;j<7;j++)for(let i=0;i<15;i++){
    const x=142+i*14,y=136+j*10;
    l(x-7,y,x,y-5,0x61404b);l(x,y-5,x+7,y,0x61404b);
    l(x+7,y,x,y+5,0x61404b);l(x,y+5,x-7,y,0x61404b);
    b(x-1,y-1,3,2,0x764046);
  }
  for(let i=0;i<21;i++)for(const y of [119,213]){
    const x=120+12*i;
    oval(x,y,3,2,0xb3703d);b(x-1,y,3,1,0x512933);
  }
  // Slats and window mullions cast separate tapering stripes onto the boards.
  for(let i=0;i<15;i++){
    const y=88+i*8;
    for(let k=0;k<4;k++)for(let j=0;j<2;j++)
      b(167+j*76-5*i-k,y+k,70,1,0xffbd62,.31-i*.018);
  }
  p.ramp(0,0,480,84,0x1a2938,0x40514d,7);
  for(let x=12;x<480;x+=17)b(x,0,1,65,black,.25);
  for(let x=0;x<480;x+=12)bevel(x,61,13,24,0x4e2b30,0x673734);
  bevel(-1,59,482,5,0x4d2a29,0xab6343);
  b(0,84,480,4,0x211629);b(0,88,480,4,black,.33);
  // Hall door and bell at the left.
  bevel(37,7,71,82,0x512e2c,0xaa7047);
  bevel(42,11,61,76,0x723f35,0xb3724c);
  for(const y of [16,55])bevel(47,y,51,26,0x5a2b2b,0x9b5b40,0x48242a);
  bevel(49,22,47,15,navy,gold);
  p.text("DREAM",72,26,white);
  b(70,45,4,3,black);b(71,45,2,1,gold);
  bevel(92,50,6,12,0x361e22,gold);oval(94,54,3,2,gold);
  bevel(111,39,9,14,0x8a6a55,white);oval(115,46,2,2,0xea6833);
  b(43,85,59,2,white);glow(72,86,44,8,0xffbd61,.68);
  for(const x of [166,242])blinds(p,x,4,72);
  // Pinboard, photos, clipped files and a line connecting the pushpins.
  bevel(343,9,91,47,0x85563d,0xc68a54);
  frame(346,12,85,41,0x5b3630);
  for(let i=0;i<4;i++)for(let j=0;j<2;j++){
    const x=350+20*i+n(3),y=14+18*j+n(3);
    if((i+j)%3)sheet(p,x,y);
    else {b(x,y,13,15,0xdbb47d);b(x+1,y+1,11,10,0x2f4051);b(x+4,y+4,5,6,0x517376);}
    b(x+6,y,2,2,0xb52d2b);
  }
  l(356,16,393,36,0x9b2e31);l(393,36,415,17,0x9b2e31);
  for(const x of [336,369])cabinet(p,x,101,2);
  folders(p,341,57,5);
  plant(p,136,99,true);
  // Fan, worn couch, side table, and the team's second work station.
  oval(422,97,12,4,black);b(420,67,4,30,steel);
  oval(422,69,15,14,navy);
  for(let i=0;i<10;i++){
    const t=i*Math.PI*.2;
    l(422,69,422+Math.cos(t)*15,69+Math.sin(t)*14,steel);
  }
  p.ring(422,69,15,14,0xb0ac89);p.ring(422,69,12,11,steel);oval(422,69,3,3,gold);
  p.shadow(405,113,62,88);leather(p,405,108,60,87);
  for(let i=0;i<3;i++)leather(p,407,116+24*i,40,25);
  leather(p,446,108,18,85);
  for(const y of [109,185])leather(p,402,y,60,13);
  plant(p,429,231,true);
  p.shadow(5,120,68,49);bevel(3,113,69,52,0x50282c,0xbf7345);bevel(1,109,74,33,0x935333,0xf3ae64);
  laptop(p,45,132);sheet(p,9,122);
  leather(p,19,156,36,29);leather(p,17,173,40,18);
  cabinet(p,3,109,4,3);plant(p,46,232);
  desk(p);
  for(const x of [0,468])bevel(x,-1,12,272,0x192033,0x715249);
  glow(213,59,133,81,0xffab54,.24);
  for(let j=0;j<49;j++)b(133+n(171),n(105),1,1,white,.67);
  for(let i=0;i<9;i++)b(0,222+6*i,480,6,black,i*.045);
}
