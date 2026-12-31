import { Pixel, black, navy, steel, ice, white, gold, blend } from "./pixel";

function foliage(p:Pixel,x:number,y:number,r:number,dark:number,light:number) {
  const {b,n,oval}=p;
  for(let j=0;j<19;j++){
    const dx=n(2*r)-r,dy=n(r)-r*.4;
    const u=x+dx,v=y+dy+Math.abs(dx)*.25;
    oval(u,v,5+n(9),4+n(6),dark);
    for(let k=0;k<9;k++) {
      const h=v-n(8),a=u+n(17)-9;
      b(a,h,4+n(5),2,light,.22+n(5)*.11);
      b(a+n(5),h-2,2,4,light,.36);
    }
  }
}

function eucalyptus(p:Pixel,x:number,y:number,w:number,lean:number) {
  const {b,l,n}=p;
  const side=lean<0?-1:1;
  for(let i=0;i<=y;i++){
    const u=x+i*lean+Math.sin(i*.076)*1.8;
    const r=Math.max(3,w-i*.066)+Math.max(0,17-i);
    b(u-r,y-i,r*2,1,0x141528);
    b(u-r*.71,y-i,r*.85,1,0x282437);b(u-r*.48,y-i,r*.31,1,0x343143);
    b(u+side*(r-3),y-i,2,1,0x3f5260);
    if(n(5)===1)b(u+n(w)-w*.5,y-i,3,1,0x654550);
  }
  for(let j=0;j<4;j++) {
    const u=x+lean*48,v=y-48;
    for(let k=-3;k<=3;k++){
      l(u,v+k,u+side*31,y-53-j*7+k,0x1a1a2d);
      l(u+side*31,y-53-j*7+k,u+side*54,y-88-j*8+k,0x181727);
    }
  }
  for(let j=0;j<3;j++)l(x-w+j,y,x-8+j,y-25,0x45323c);
}

function fern(p:Pixel,x:number,y:number,lit:boolean) {
  const {l,n}=p;
  for(let i=0;i<7;i++){
    const u=x+(i-3)*(2+n(5)),v=y-n(14)-5;
    const c=lit?p.pick([0x368371,0x357360,0x638158,0x467953]):p.pick([0x0c1929,0x122433,0x101d28]);
    l(x,y,u,v,c);l(x+1,y,u+1,v,c);l(x,y-1,u+1,v+4,c);
  }
}

function fence(p:Pixel,x:number,y:number,width:number) {
  const {b,bevel}=p;
  for(let i=x;i<x+width;i+=9){
    bevel(i,y-58,4,58,0x182438,0x698a8e);
    for(let j=0;j<5;j++)b(i+1-j*.48,y-61+j,j+1,1,0x314157);
  }
  for(const h of [12,46])bevel(x-3,y-h,width+5,5,0x2a394c,0x617c82);
  for(const u of [x-4,x+width-3]){
    bevel(u,y-65,8,67,navy,steel);bevel(u-2,y-68,12,6,0x29374b,steel);
  }
}

function mud(p:Pixel) {
  const {b,n,oval}=p;
  p.ramp(0,99,480,171,0x183742,0x0a1423,9);
  for(let i=0;i<1240;i++){
    const x=n(480),y=100+n(170);
    b(x,y,3+n(11),1+n(3),n(2)?0x102432:0x1d433e,.64);
  }
  for(let j=0;j<148;j++){
    const v=107+j,x=219+Math.sin(j*.057)*25;
    const w=114+Math.sin(j*.093)*17+j*.79+n(23);
    b(x-w,v,2*w,1,0x363346);b(x-w+4,v,w*1.27,1,0x42404b);
  }
  for(let i=0;i<175;i++){
    const x=60+n(360),y=119+n(121);
    oval(x,y,2+n(17),n(4),p.pick([0x513e45,0x272d40,0x313446]),.61);
  }
  for(const x of [125,214,338]){
    const y=157+n(63);
    for(let j=0;j<23;j++)b(x+n(42)-20,y+n(8),7+n(24),1,j%3?0x1a293c:0x385571);
  }
  for(let i=0;i<440;i++){
    const x=51+n(377),y=116+n(152),c=p.pick([0x2f323a,0x988154,0x5b6451]);
    b(x,y,1+n(4),1,c,.56);
    if(n(2))b(x+2,y+1,1,1,c);
  }
}

// Layered gums along the river. Keep the canopy high enough for an overhead
// threat and the ground clear for the animals and the moving patrol sign.
export function woods(p:Pixel) {
  const {b,n,l,oval,glow,bevel}=p;
  p.ramp(0,0,480,125,0x0b1d40,0x468690,10);
  p.dust(0,0,480,56,102,0xd7e5ec,.39);
  oval(348,43,13,13,0xb1e8dd);glow(348,43,62,44,0x90e4fc,.62);
  for(let j=0;j<3;j++)for(let i=0;i<44;i++){
    const x=n(480),y=67+13*j+n(9);
    const c=[0x2d586f,0x1b3951,0x0e2937][j];
    if(x>317&&x<397)continue;
    b(x,y-68,2+n(4),83,c);
    for(let k=0;k<7;k++)l(x,y-31,x+n(45)-22,y-48-n(28),c);
    oval(x,y-60-n(11),n(16)+11,9+n(6),c);
    oval(x,y+6,n(18)+11,3+n(7),c);
  }
  for(let j=0;j<65;j++)b(n(480),60+n(32),36+n(105),1+n(3),0x65acae,.08);
  for(let j=0;j<3;j++)for(let i=0;i<108;i++){
    b(238+14*j-i*.54,i+26,9+8*j,1,0x91e3f7,.06);
  }
  mud(p);
  // The river bends around the walkable bank, never across it.
  for(let j=0;j<172;j++){
    const y=82+j,u=222+196*(1-Math.exp(-j*.044))+8*Math.sin(j*.147);
    for(let i=0;i<6;i++){
      const a=u-n(20);
      b(a,y,5+n(15),1,0x2b6759,.26);
    }
    b(u,y,480-u,1,blend(0x275175,0x102d45,j/175));
    for(let i=0;i<8;i++){
      const v=u+n(480-u);
      b(v,y,n(7)+1,1,Math.abs(v-360-j*.73)<20?0xa4fffe:0x65b7d7,n(8)*.068);
    }
  }
  for(let j=0;j<62;j++)b(315+n(64),83+n(22),3+n(11),1,0xbbffe9,.45);
  for(let j=0;j<23;j++){
    const v=116+n(119),u=418+n(36);
    oval(u,v,5+n(8),4,0x101f2f);oval(u,v-2,4+n(4),2,0x415568);
  }
  fence(p,46,111,121);
  for(let k=0;k<6;k++)l(104,55+k,104,110,0x14212d);
  bevel(96,77,17,11,0x78523c,gold);b(103,80,3,5,black);
  eucalyptus(p,22,168,19,.11);eucalyptus(p,183,108,11,.28);
  eucalyptus(p,459,107,18,-.27);
  for(const x of [6,62,106,183,232,368,426,472])foliage(p,x,x===232?-16:4,35,0x0d2432,0x29615a);
  for(const x of [29,81,171,198,438,459]){
    for(let i=0;i<7;i++){
      const u=x+n(41)-18;const y=n(27)+9;
      l(u,0,u-4,y,0x143335);
      for(let j=0;j<10;j++)b(u-n(5),n(y),2,5,0x193734);
    }
  }
  for(let j=0;j<10;j++){
    const x=105+n(73);
    l(x,9,x+n(43)-21,n(46)+18,0xadc6ea,.32);
  }
  for(let i=0;i<5;i++)fern(p,9+n(54),123+n(103),true);
  for(let i=0;i<20;i++)fern(p,51+n(145),113+n(13),true);
  for(let i=0;i<7;i++)fern(p,416+n(49),100+n(37),true);
  // The dropped sign can be replaced by an upright one over this short post.
  for(let j=0;j<6;j++)l(340+j,121,379+j,108,0x533824);
  for(let j=0;j<27;j++){
    const v=118-j*.36;
    b(366+j,v,1,12,0x77482e);b(366+j,v,1,1,0xd5934b);
    b(366+j,v+3,1,2,0x2e5748);
  }
  glow(280,98,80,38,0x558eb6,.25);
  for(let x=0;x<480;x+=7)fern(p,x,254+n(22),false);
  for(const x of [12,49,400,462])foliage(p,x,251,39,0x091522,0x1b3d3d);
}

function emblem(p:Pixel,x:number,y:number){
  const {b,l,ring}=p;
  p.oval(x,y,15,15,0x293c51);ring(x,y,14,14,gold);
  for(let j=0;j<10;j++)b(x-j*.5,y-10+j,j+1,1,0xe14f40);
  p.oval(x,y,5,4,0xcc282b);
  for(const side of [-1,1]){
    l(x,y+7,x+side*10,y+4,0xb5bd65);l(x+side*6,y+6,x+side*8,y+2,0xb5bd65);
  }
  b(x-2,y-3,1,3,white);
}

export function towerGate(p:Pixel){
  const {b,bevel,l,n,glow}=p;
  p.ramp(0,0,480,270,0x0b1734,0x22394b);
  for(let i=0;i<37;i++){
    const x=n(480);b(x,0,3+n(8),125,0x0f1928);foliage(p,x,n(63),25,0x0c2031,0x194339);
  }
  for(let y=107;y<270;y+=32)for(let x=0;x<480;x+=54){
    bevel(x,y,55,33,p.pick([0x43566b,0x374d61,0x465265]),0x5b7384,0x293649);
  }
  for(const x of [161,301])b(x,118,3,151,0xd9984b);
  p.dust(0,113,480,156,2053,black,.24);
  // Featureless white cylindrical shell. All windows belong to the detached
  // guard booth on the left, never to the tower itself.
  for(let x=59;x<=441;x++){
    const a=(x-250)/191,dy=Math.round(42*Math.sqrt(1-a*a));
    const color=blend(0x334862,0xd5e0e3,Math.max(0,1-Math.abs(a+.13)**1.7));
    b(x,0,1,73+dy,color);
    for(const t of [-27,3,49,68])b(x,t+dy,1,2,0x425567,.53);
    if(x%32===0)b(x,0,1,dy+68,0x4e7285,.53);
    b(x,70+dy,1,7,0x1c2e43);b(x,70+dy,1,1,0x6fc4dd);
  }
  emblem(p,238,18);
  bevel(173,34,131,91,0x536773,0xe9e1cc);
  bevel(183,42,111,81,0x0c1629,0x96b8cd);
  for(const x of [187,239]){
    bevel(x,46,52,74,0x2b455a,steel);
    for(let j=0;j<9;j++)b(x+4,49+7*j,44,2,0x405769);
  }
  b(186,44,106,3,ice);glow(239,45,72,18,0x73eeff,.55);
  for(const x of [180,296]){
    b(x,44,2,77,0xb2fafb);
    glow(x,76,11,53,0x58f8ff,.62);
  }
  bevel(163,79,15,46,navy,steel);bevel(161,75,19,24,0x20344a,0xb0ccd6);
  b(164,81,13,8,black);b(166,84,9,2,0x69eaf2);b(165,92,11,3,gold);
  // Independent guard booth and paper sign-in list.
  bevel(14,41,127,86,0x334156,steel);
  bevel(9,33,137,13,navy,0x8baab6);
  p.ramp(20,49,115,47,0xf6ac60,0x824249,6);
  for(let i=0;i<6;i++)b(21,52+i*4,113,2,0x623936,.48);
  for(const x of [56,97])b(x,47,4,50,navy);
  bevel(20,74,31,21,0x172336,steel);b(24,77,23,14,0x42648a);
  bevel(7,92,140,14,0x5f676b,0x96a19d);
  b(106,94,25,9,white);for(let i=0;i<3;i++)b(108,95+i*2,20,1,0x634432);
  glow(77,80,68,49,0xffb355,.37);
  fence(p,333,112,135);bevel(352,55,76,20,0x7d2b33,0xd28048);
  p.text("KEEP OUT",390,62,white,1,2);
  for(const x of [42,433]){
    for(let j=0;j<4;j++){
      const y=139+j*30;
      p.oval(x,y,13,4,black,.74);bevel(x-5,y-20,11,21,0x202636,steel);
      b(x-4,y-16,9,4,0xeda844);b(x-3,y-5,2,4,0x52616b);
    }
  }
  for(let j=0;j<4;j++)l(124,228+j,366,228+j,0x9b7944);
  for(let k=0;k<87;k++)b(186-k*.37,124+k,106+k*.69,1,0x78bdfb,.21-k*.0023);
  glow(238,123,107,33,0x4beafc,.39);
  for(let i=0;i<20;i++)fern(p,n(2)?n(80):400+n(79),251+n(30),false);
}

export function outside(p:Pixel) {
  const {b,bevel,l,n,glow}=p;
  p.ramp(0,0,480,270,0x16203c,0x614569);
  p.dust(137,0,206,85,90,white,.4);
  for(let i=0;i<32;i++){
    const x=131+n(220);
    foliage(p,x,70+n(32),20,0x172436,0x28514b);
  }
  // Overhead high-voltage span framed by the open gate.
  for(const x of [167,319]){
    for(const sign of [-1,1])for(let i=0;i<3;i++)l(x+i,31,x+i+sign*14,112,0x111b29);
    for(let j=0;j<5;j++){
      const y=38+j*14;
      l(x-(4+j*2),y,x+6+j*2,y+14,black);l(x+4+j*2,y,x-6-j*2,y+14,black);
    }
    b(x-19,43,39,3,black);b(x-23,54,47,2,black);
  }
  for(let i=0;i<152;i++)for(const y of [44,54])b(167+i,y+7*Math.sin(i*Math.PI/152),1,1,black);
  p.ramp(0,95,480,175,0x314354,0x182636,8);
  for(let j=0;j<7;j++)for(let i=0;i<11;i++){
    const x=i*48,y=j*26+96;
    p.frame(x,y,48,26,navy);b(x+1,y+1,46,1,steel);
  }
  for(let i=0;i<5;i++){
    const x=178+i*30;
    for(const u of [x,x+6])l(u,95,u+2,270,0x131d34,.6);
  }
  p.dust(0,97,480,172,1748,black,.25);
  for(const x of [0,350]){
    bevel(x,-4,131,121,0x34465b,steel);
    for(let i=0;i<13;i++)b(x+i*10,0,4,107,navy);
    for(const y of [15,71,94])bevel(x,y,130,6,0x243249,steel);
    bevel(x+16,32,97,30,0x121f33,steel);
    b(x+21,37,87,2,0xff533f);glow(x+64,39,44,19,0xff1834,.61);
    for(let j=0;j<11;j++)for(let k=0;k<4;k++)l(x+21+7*j+k,45,x+26+7*j+k,55,gold);
  }
  for(const x of [115,341]){
    bevel(x,-2,25,128,0x354356,0xa8acb5);
    for(let j=0;j<7;j++){
      bevel(x+3,17*j,19,15,0x1a283e,steel);b(x+9,17*j+5,6,4,0x3f5670);
    }
    b(x+10,1,2,121,0xfe754a);glow(x+11,75,27,101,0xff4a27,.41);
  }
  bevel(130,-1,220,28,0x182435,0x617990);
  for(let j=0;j<3;j++)b(133,4+j*7,214,2,steel);
  bevel(174,1,132,23,0x471329,0xff5f43);p.text("EXIT",240,5,white,2,7);
  emblem(p,79,65);
  bevel(356,65,27,36,0x243942,0xb0a994);p.oval(369,81,9,9,black);
  p.oval(369,81,6,6,0xd92e35);b(366,77,5,2,0xffac6d);glow(369,81,16,14,0xff2b24,.58);
  for(const j of [0,1]){
    const x=j===0?20:403;
    bevel(x,115,59,89,0x334457,steel);
    for(let i=0;i<10;i++)b(x+5,122+i*7,49,4,navy);
    for(let i=0;i<5;i++)l(x+3+i,126,x+46+i,195,0x657176);
    glow(x+21,108,63,40,0xff4824,.56);
  }
  for(let i=0;i<19;i++)for(let j=0;j<5;j++)l(139+i*10+j,116,145+i*10+j,122,gold);
  for(const x of [96,383])for(let y=132;y<260;y+=17)b(x,y,3,10,gold,.63);
  for(let x=0;x<480;x+=6)bevel(x,244,7,21,black,steel);
  b(0,247,480,2,black);b(0,261,480,1,black);
}
