import { Pixel, black, navy, steel, white, ice, gold } from "./pixel";
import { plant, sheet, folders } from "./props";

function lift(p:Pixel,x:number,y:number,middle=false) {
  const {b,bevel,l}=p;
  bevel(x-40,y-87,81,88,0x36445b,0xb9d8dc);
  bevel(x-37,y-84,75,85,navy,steel);
  for(const i of [-1,1]){
    const u=x+i*17-16;
    p.ramp(u,y-81,33,81,0x253653,0x627486,6);
    b(u,y-27,33,2,0x26384e);b(u+2,y-76,1,73,0xa7c9c7,.44);
    for(const j of [0,1,2,5,6])l(u+24+j,y-80,u+3+j,y-1,0x87b9d1,.22);
    b(u+29,y-81,3,81,black,.29);
  }
  bevel(x-15,y-99,31,12,black,steel);p.text("1",x,y-96,0xffb759);
  for(let i=0;i<4;i++)b(x+6+i,y-93+i,7-2*i,1,0xe98545);
  bevel(x+42,y-49,10,24,navy,steel);
  for(const dy of [-45,-39])p.oval(x+47,y+dy,2,2,steel);
  if(middle){
    b(x+43,y-35,8,7,black);b(x+44,y-33,6,1,ice);p.glow(x+47,y-33,9,7,0x56ffd2,.48);
  }
  b(x-37,y,75,1,0xbadedf);b(x-37,y+2,75,1,black);
}

// The same brass frame is visible in the public arcade and the lift lobby.
export function faculty(p:Pixel,x:number,y:number) {
  const {b,bevel}=p;
  bevel(x-26,y-23,53,46,0x6a4236,gold);
  bevel(x-23,y-20,47,40,0x233947,0xd09652);
  p.text("FACULTY",x,y-16,white);
  for(let i=0;i<4;i++){
    const u=x-20+i*10;
    b(u,y-6,9,12,i===2?0xe1b974:0x9b9083);b(u+1,y-5,7,8,0x544452);
    b(u+2,y-4,5,3,i===2?white:0x84745a);
    b(u+2,y+3,5,1,0x6c5445);
  }
  for(let i=0;i<3;i++)b(x-17+12*i,y+8,9,6,i===0?0xefba74:0xad9c7b);
}

export function lobby(p:Pixel) {
  const {b,bevel,glow,ring}=p;
  p.ramp(0,0,480,270,0x111d38,0x080f25);
  for(let x=0;x<480;x+=40)for(let y=107;y<270;y+=21){
    b(x+1,y+1,39,20,p.pick([0x1c2c49,0x23314b,0x1d2940]));
    b(x+1,y+1,39,1,0x485275);
  }
  for(let x=0;x<480;x+=24)bevel(x,-1,25,109,0x24243b,0x353954);
  bevel(0,90,480,16,0x282032,0x60413f);
  for(const x of [130,240,350]){
    lift(p,x,105,x===240);
    for(let j=0;j<109;j++){
      const u=x+(x-240)*j*.0015;
      b(u-33,108+j,66,1,0x78b4d5,.19*(1-j/109));
      b(u-2,108+j,3,1,0x121529,.28*(1-j/109));
    }
    glow(x,13,70,67,0x43b9cd,.24);
    bevel(x-32,-1,64,8,0x2b4155,steel);b(x-29,4,58,2,0xb8f9ff);
    glow(x,7,63,19,0x79ecff,.53);glow(x,111,53,19,0x4e94ce,.41);
  }
  faculty(p,40,55);
  plant(p,43,126,true);
  bevel(405,15,69,95,0x553747,0x967051);
  bevel(409,18,61,91,0x322435,0x704c42);
  bevel(417,27,45,36,0x153448,steel);
  for(let j=0;j<8;j++)b(419,30+j*4,41,1,0x5e8792);
  bevel(418,65,43,14,navy,gold);p.text("STORE",439,69,white);
  b(449,83,13,3,gold);
  for(const x of [37,441]){
    p.shadow(x-29,176,57,36);
    for(const u of [x-20,x+17])b(u,169,5,44,black);
    for(let j=0;j<6;j++)bevel(x-30,161+6*j,61,7,0x673b38,0xa57450);
    for(const u of [x-27,x+24])bevel(u,181,5,16,0x34475a,steel);
  }
  for(const r of [44,46])ring(240,176,r,Math.round(r*.5),0x69818c,.5);
  for(let j=0;j<3;j++)b(0,232+4*j,480,1,0x7d6969);
  p.glow(240,146,167,55,0x4599c6,.13);
}

function bookcase(p:Pixel,x:number) {
  const {b,n,bevel}=p;
  bevel(x,0,94,100,0x45262a,0x986345);
  for(let j=0;j<4;j++){
    const y=24+j*23;
    b(x+4,y-19,86,19,0x191425);
    let u=x+6;
    while(u<x+84){
      const w=3+n(5),h=11+n(8),c=p.pick([0x784334,0x424555,0x704132,0x345853,0x8c6449,0x613447]);
      b(u,y-h,w,h,c);b(u+1,y-h,1,h,white,.26);b(u,y-4,w,1,gold,.62);
      if(n(3)===0)b(u+1,y-h+2,w-2,4,0xc29964);
      u+=w+1;
    }
    bevel(x+2,y,90,4,0x5e3228,0xbe7e48);
  }
}

function reels(p:Pixel,x:number,y:number) {
  const {b,l,oval,ring,bevel}=p;
  bevel(x-25,y-16,51,33,0x603634,0xc69c64);
  bevel(x-23,y-15,47,27,0x48535b,0xd6b388);
  for(const side of [-1,1]){
    const u=x+side*11;
    oval(u,y-4,10,9,black);oval(u,y-4,9,8,0x9a9c8a);
    ring(u,y-4,7,6,0x664232);
    for(let j=0;j<3;j++){
      const a=j*2.094;
      oval(u+4*Math.cos(a),y-4+4*Math.sin(a),2,2,navy);
    }
    b(u-1,y-5,3,3,white);l(u+side*7,y,u,y+7,black);
  }
  b(x-11,y+7,23,1,black);b(x-6,y+5,13,4,navy);
  for(let j=0;j<7;j++)b(x-18+j*5,y+12,4,3,j===2?0xde5039:0xdcc092);
  b(x+16,y+12,3,2,ice);
}

export function study(p:Pixel) {
  const {b,bevel,n,oval,ring,l,glow}=p;
  p.ramp(0,0,480,270,0x2b2533,0x0d121e);
  for(let j=0;j<15;j++)for(let x=-j%3*30;x<480;x+=90){
    const y=94+12*j;
    b(x,y,89,11,p.pick([0x503033,0x472d30,0x593135]));b(x,y,89,1,0x895343);
    for(let k=0;k<6;k++)b(x+n(61),y+1+n(10),n(26),1,black,.18);
  }
  b(90,112,273,127,0x133638);
  for(let i=0;i<5;i++)p.frame(92+i*3,114+i*3,269-i*6,123-i*6,i%2?0xab784a:0x37635b);
  for(let i=0;i<13;i++)for(let j=0;j<5;j++){
    const x=115+i*18,y=139+j*18;
    l(x-8,y,x,y-7,0x254644);l(x,y-7,x+8,y,0x254644);
    l(x-8,y,x,y+7,0x254644);l(x,y+7,x+8,y,0x254644);
    b(x-1,y-1,3,2,0x675339);
  }
  for(let x=0;x<480;x+=16)bevel(x,0,17,93,0x312836,0x4b3a37);
  for(const x of [0,180,274])bookcase(p,x);
  lift(p,136,101);
  bevel(373,4,106,82,0x4b2d31,gold);
  bevel(376,7,100,76,0x1d222d,0x70422c);
  for(let i=0;i<3;i++)for(let j=0;j<2;j++){
    const x=382+i*30,y=12+j*33;
    bevel(x,y,26,31,0x724839,0xd3a368);
    b(x+3,y+3,20,22,0xc39765);b(x+6,y+17,14,8,0x4d3033);
    oval(x+13,y+12,5,7,0x593940);b(x+5,y+27,16,1,white);
  }
  // The single cot and its threadbare, almost transparent pillowcase.
  p.shadow(8,129,66,87);
  for(const x of [8,70])bevel(x,92,5,128,navy,steel);
  bevel(8,99,67,7,navy,steel);bevel(12,107,59,101,0x968770,0xe6d2a4);
  bevel(17,111,50,26,0xb4a382,0xd6c29c);b(21,115,41,17,0xc7b697);
  p.dust(21,116,41,16,64,0x674d48,.27);
  p.ramp(12,139,59,67,0x576a60,0x1c3940);
  for(let i=0;i<9;i++)b(14+6*i,144,1,55,0x92987e,.44);
  b(12,139,59,5,0x97a085);bevel(8,199,67,7,navy,steel);
  // Lamplit work surface. The case stays shut until the tape is played.
  p.shadow(166,85,210,41);bevel(165,90,209,37,0x68312e,0x9e6040);
  for(const x of [169,327])for(let j=0;j<2;j++){
    bevel(x,106+j*10,43,10,0x66342c,0x9d6141);b(x+15,109+j*10,14,2,gold);
  }
  bevel(160,77,218,31,0xa6673d,0xffc877);p.dust(163,79,209,25,256,0x652d2a,.41);
  bevel(231,80,76,24,0x29352e,gold);
  sheet(p,235,87);sheet(p,250,87,true);
  bevel(269,84,31,15,0x5b2425,0xba7e45);p.frame(271,86,27,11,gold);
  reels(p,199,87);
  bevel(317,75,54,29,0x303f45,0x91aba8);bevel(317,75,54,16,0x4c635c,0xb9bc9d);
  for(const x of [325,357])b(x,88,5,6,0xc7a458);
  bevel(335,94,18,6,black,steel);
  for(const x of [410,442]){
    for(let i=0;i<3;i++){
      const y=136+22*i;
      oval(x,y,15,8,black);oval(x,y-3,15,8,steel);ring(x,y-3,12,6,navy);
      oval(x,y-3,4,2,0x241b2a);b(x-4,y-9,8,3,0xccad77);
    }
  }
  bevel(406,202,65,23,0x352131,0xae6941);folders(p,410,203,11);
  b(255,0,2,38,black);
  for(let i=0;i<11;i++)b(249-i,32+i,15+i*2,1,i===10?white:0x183d3c);
  oval(256,44,14,2,white);
  for(let i=0;i<62;i++)b(241-i*.81,45+i,30+i*1.62,1,0xffac46,.18-i*.002);
  glow(256,48,54,33,0xffb044,.81);glow(254,93,94,55,0xffaa3d,.39);
  for(let i=0;i<46;i++)b(218+n(83),48+n(42),1,1,white,.49);
  for(let j=0;j<9;j++)b(0,234+4*j,480,4,black,.045*j);
}

export function mayor(p:Pixel) {
  const {b,bevel,l,ring,oval,glow}=p;
  p.ramp(0,0,480,270,0x58312f,0x362033);
  for(let i=0;i<41;i++)for(let j=0;j<8;j++){
    const x=i*12,y=93+j*25;
    for(let k=0;k<3;k++)l(x,y+k*8,x+12,y+8+k*8,0xa26844,.55);
  }
  b(84,103,312,137,0x104045);
  for(const i of [0,3,9,11])p.frame(85+i,104+i,310-2*i,135-2*i,i===3?gold:0x8d6b45);
  for(let i=0;i<8;i++)ring(240,170,77-i*2,40-i,0x39605b);
  for(let i=0;i<24;i++){
    const a=i*Math.PI/12;
    l(240+Math.cos(a)*18,170+Math.sin(a)*9,240+Math.cos(a)*55,170+Math.sin(a)*28,0x2a5555);
  }
  for(let j=0;j<15;j++){
    const x=j*32;
    bevel(x,0,33,97,0x41232b,0xb0753f);p.frame(x+4,4,25,59,0x835234);
    p.frame(x+4,68,25,23,0x633229);
  }
  // Council crest above the mayor's chair.
  bevel(152,1,118,88,0x213a3b,gold);
  for(const r of [23,26,31])ring(211,35,r,r,gold);
  for(let j=0;j<5;j++)bevel(194+j*7,32,6,16,0xb47437,white);
  for(let i=0;i<10;i++)b(211-2*i,19+i,1+4*i,1,i%2?0xeac065:0xb77931);
  b(191,48,41,3,white);b(189,52,45,2,gold);
  for(const x of [118,291]){
    b(x,7,3,93,gold);oval(x+1,6,3,3,white);
    for(let j=0;j<26;j++)b(x+3+j,12,1,48-Math.abs(j-13)/2,j%7<3?0x234265:0x18264c);
    for(let j=0;j<6;j++)b(x+6+p.n(18),16+p.n(24),2,2,white);
  }
  bevel(15,9,82,94,0x68322b,0xce9751);
  for(const x of [19,56]){
    bevel(x,13,37,88,0x542231,gold);p.frame(x+4,18,29,74,0x8c533a);
  }
  for(const x of [49,60])b(x,50,3,23,gold);
  b(21,100,71,2,white);glow(57,101,44,16,0xffb542,.53);
  // Heavy drawn curtains with narrow light leaks. Wind and the broken sash
  // are overlaid by the director rather than fixed into the initial room.
  bevel(330,0,138,94,0x291425,0xa76638);
  for(let j=0;j<16;j++){
    const x=336+8*j;
    const y=80+p.n(7);
    b(x,5,8,y,0x691e35);b(x+1,5,3,y,0x9b3140);b(x+4,5,2,y,0xa94a44);
  }
  for(const x of [334,399,465]){
    b(x,9,2,80,white);glow(x,49,17,60,0xffba45,.49);
    for(let i=0;i<127;i++)b(x-i*.55,95+i,2+i*.068,1,0xffd273,.29*(1-i/127));
  }
  bevel(329,1,141,8,0x613232,gold);bevel(326,89,147,7,0xa67853,white);
  bevel(191,55,41,36,0x321a23,gold);
  p.shadow(116,94,187,31);bevel(115,90,192,34,0x5a2529,gold);
  for(let i=0;i<3;i++)bevel(119+i*62,100,60,21,0x753528,0xa75d35);
  bevel(111,78,200,23,0x985239,0xf7b263);
  bevel(166,81,84,17,0x143535,gold);sheet(p,183,84);sheet(p,200,84,true);
  bevel(146,101,128,16,0x1e2b2d,gold);p.text("CITY  HALL",210,106,white,1,3);
  // Secretary's wax seal, blotter and cup on a distinct return desk.
  p.shadow(326,101,97,23);bevel(327,97,98,28,0x56212a,gold);
  bevel(324,92,104,18,0x935034,0xd68b4e);
  sheet(p,343,95);oval(360,102,4,3,0xaf2632);b(359,100,3,1,0xff8545);
  ring(403,98,4,3,white);b(391,93,10,11,0xd8ad76);oval(396,93,5,2,white);oval(396,93,3,1,0x422133);
  folders(p,367,104,4);
  for(const x of [42,442]){
    plant(p,x===42?21:x,158,true);bevel(x-29,197,60,40,0x3a191e,gold);
    for(const u of [x-26,x+1])bevel(u,198,26,30,0x702530,0xae4142);
  }
}
