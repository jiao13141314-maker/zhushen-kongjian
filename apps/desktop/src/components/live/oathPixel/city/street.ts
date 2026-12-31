import { Pixel, black, navy, steel, gold, white, ice } from "./pixel";

function asphalt(p:Pixel) {
  const {b,n,l,glow}=p;
  p.ramp(0,117,480,153,0x09132a,0x28233d,9);
  // Reflections break into shorter highlights in the wheel tracks.
  for(const [x,c,w] of [[36,0xff5344,33],[97,0x1de0eb,24],[147,0xbb2e6a,14],
    [176,0xff9232,20],[237,0xffae3e,64],[301,0xe75445,24],[369,0xe63785,26],
    [424,0x27bcea,42],[473,0xff7450,19]]){
    glow(x,124,w*2,83,c,.41);
    for(let j=0;j<620;j++){
      const h=n(130),u=x+(n(w)-n(w))*(1+h*.004)+(x-240)*h*.0006;
      const alpha=(130-h)/130*(h%33>24?.081:.26);
      b(u,126+h,1+n(7),1,c,alpha);
    }
    for(let i=0;i<6;i++)b(x+n(w)-.6*w,131+n(12),4+n(8),1,white,.28);
  }
  for(let j=0;j<5;j++){
    const x=86+j*14;
    for(let y=0;y<104;y++)b(x-y*.136,134+y,8,1,0xa2c3ce,.47+(j%2)*.086);
  }
  for(const x of [161,164])l(x,134,x-15,238,0xaab4bf,.61);
  for(let x=-8;x<480;x+=56)if(x>140||x<39)b(x,183,28,2,0xefdfaf,.68);
  for(const y of [131,239])b(0,y,480,2,0xdea449,.68);
  for(let i=0;i<2;i++){
    const u=i?328:292,v=i?213:157,k=i?-1:1;
    b(u-20,v-2,40,5,0xcfd4cc,.48);
    for(let j=-7;j<=7;j++)b(u+k*17-(k<0?11-Math.abs(j):0),v+j,11-Math.abs(j),1,0xcfd4cc,.51);
  }
  p.dust(0,129,480,109,2602,black,.32);
  p.dust(0,129,480,109,1051,steel,.17);
  p.oval(409,200,15,8,black);p.ring(409,200,13,7,steel);
  for(let i=-3;i<=3;i++)b(400,200+i,19,1,i%2?0x28354e:0x182236);
  for(const y of [101,244]){
    for(let j=0;j<2;j++)for(let i=-1;i<21;i++){
      const x=i*24-(j%2)*12;
      p.bevel(x,y+j*11,25,12,p.pick([0x353243,0x44384d,0x30334d]),0x62556a);
    }
  }
  p.bevel(-1,120,482,8,0x625464,0xa38d7d);b(0,127,480,2,black);
  for(let j=0;j<20;j++)b(j*24,121,1,6,0x2e2843);
  for(const x of [19,197,343,412]){
    p.bevel(x,124,21,7,black,steel);
    for(let j=0;j<7;j++)b(x+1+3*j,126,1,4,0x4d5165);
  }
}

function cafe(p:Pixel){
  const {b,bevel,glow}=p;
  b(0,0,143,104,0x402035);
  for(let y=0;y<105;y+=5)for(let x=-(y%2)*6;x<137;x+=13)b(x,y,12,4,p.pick([0x693043,0x56203c,0x652940]));
  for(let x=7;x<138;x+=32){
    bevel(x,3,26,29,0x242037,0x914634);
    p.ramp(x+2,7,22,20,0x53223e,0xde6851);b(x+12,6,2,23,black);b(x,18,26,2,black);
  }
  for(let x=2;x<134;x+=28){
    bevel(x,54,28,49,0x172338,0x723345);
    p.ramp(x+3,61,22,31,0xffb963,0x903f45,6);
    for(let j=0;j<4;j++){
      const u=x+5+j*4,h=4+p.n(7);
      b(u,88-h,3,h,0x4a2a39);b(u+1,86-h,1,3,0x4a2a39);
    }
    b(x+2,88,24,3,black);
    b(x+3,74,22,1,0x83463f);b(x+13,62,1,32,0x9b5f54);
    glow(x+14,72,13,10,0xff8226,.36);
  }
  for(let i=0;i<18;i++){
    const x=i*8;
    b(x,48,8,15,i%2?0xb22843:0xffae6a);
    b(x,56,8,7,0x4f1938,.43);
    p.oval(x+4,63,4,2,i%2?0xac2739:0xf69f60);
  }
  bevel(24,25,91,24,0x202136,0xc2434d);
  p.frame(26,27,87,20,0xff7161);p.text("CAFE",79,30,0xffbf81,2,3);
  b(32,35,12,7,0xf76954);p.ring(45,38,3,2,white);
  b(34,33,1,2,white);b(38,30,1,4,white);b(42,31,1,3,white);b(31,43,16,1,white);
  glow(74,37,68,19,0xff3058,.36);
  for(const x of [36,83]){
    for(const k of [-1,1]){
      bevel(x+15*k-4,95,10,17,0x733134,0xf3a162);
      b(x+15*k-5,112,2,4,black);b(x+15*k+3,112,2,4,black);
    }
    p.oval(x,113,8,3,black);b(x-1,99,3,16,0xb8754a);
    p.oval(x,102,13,5,black);p.oval(x,100,13,5,0xd78d49);b(x-3,95,5,5,white);
  }
}

function arcade(p:Pixel) {
  const {b,bevel,l,glow}=p;
  b(139,0,201,105,0x442039);
  for(let j=0;j<9;j++){
    const u=145+j*21;
    bevel(u,-4,21,47,0x85503f,0xfbb76c);
    bevel(u+4,0,13,42,0x20182d,0xca7247);
    b(u+9,0,2,40,0xffad48);b(u+9,0,1,40,white);
  }
  for(let x=162;x<308;x+=24){
    bevel(x,55,24,47,0x152135,0xffbc6c);
    p.ramp(x+3,63,18,33,0x471a44,0xe39452,9);
    b(x+4,63,3,29,0xfee296,.44);b(x,84,24,2,0x8c3b40);b(x+13,78,1,9,white);
  }
  for(const side of [-1,1]){
    const x=side<0?139:307;
    bevel(x,45,33,60,0x2d1832,0xe3a954);
    bevel(x+5,64,23,34,0x9e263a,0xfca848);
    for(let j=0;j<8;j++)l(x+7,93,x+25,67+j,0xffbb57);
    b(x+10,68,14,3,white);b(x+10,90,12,2,0x142037);
  }
  for(let j=0;j<3;j++)bevel(169-j*6,99+4*j,141+j*12,5,0x60323a,0xd68854);
  for(let j=0;j<4;j++)bevel(135+j*3,33+j*6,210-6*j,8,0x762039,0xe88345);
  for(let i=0;i<3;i++)for(let x=141+i*4;x<340-i*4;x+=6){
    b(x,36+i*6,3,3,0xff962c);b(x+1,36+i*6,1,2,white);
  }
  for(let j=0;j<3;j++)bevel(182+j*7,20-j*7,116-14*j,30,0x441936,gold);
  bevel(178,18,124,28,0x44102a,0xffcb6c);
  p.frame(181,21,118,22,0xff6531);p.text("ARCADE",240,25,white,2,6);
  for(let x=154;x<329;x+=12)b(x,57,4,2,white);
  glow(238,35,113,45,0xff6227,.28);glow(240,102,122,27,0xf58538,.32);
}

function hotel(p:Pixel) {
  const {b,bevel,glow,l}=p;
  b(340,0,140,104,0x122136);
  for(let x=343;x<480;x+=17){
    for(let y=-6;y<50;y+=17){
      bevel(x,y,17,17,0x185d7a,steel);
      if(p.n(3))b(x+3,y+3,10,10,p.pick([0x359dba,0xeb9866,0x2494b1]));
      b(x+4,y+3,1,11,ice,.51);
    }
  }
  for(let x=349;x<480;x+=30){
    bevel(x,54,30,50,0x193456,0x2a91b8);
    p.ramp(x+3,58,24,42,0x151d40,0x338ea8);
    for(let j=0;j<6;j++)l(x+6+j,92,x+20+j,64,ice,.13);
    b(x+3,90,24,2,0x0f263c);
  }
  for(let j=0;j<3;j++)bevel(339+j*4,45+j*6,150,7,0x214467,ice);
  bevel(355,2,24,88,0x2e1441,0xff6689);
  p.frame(357,4,20,84,0xcc295f);
  for(let j=0;j<5;j++)p.text("HOTEL"[j],367,6+16*j,0xffb6ac,2);
  glow(367,42,22,60,0xff267e,.49);
  glow(430,54,74,30,0x1dfafa,.31);
  bevel(397,94,58,16,0x243651,0x956465);
  for(let j=0;j<23;j++){
    const u=402+p.n(48),v=89+p.n(10);
    p.oval(u,v,6,4,0x102b39);b(u-4,v-4,6,2,0x2c655b);
  }
}

function lantern(p:Pixel,x:number,y:number) {
  const {b,bevel,glow}=p;
  p.oval(x,y,10,3,black,.68);bevel(x-5,y-15,11,15,navy,steel);
  b(x-2,y-61,5,48,black);b(x-1,y-60,1,45,steel);
  bevel(x-8,y-64,17,7,0x203550,gold);
  for(const k of [-1,1]){
    const u=x+10*k;
    b(u-3,y-71,7,13,navy);p.oval(u,y-74,6,7,white);
    glow(u,y-75,20,23,0xffb552,.68);
  }
}

export function street(p:Pixel) {
  asphalt(p);
  cafe(p);arcade(p);hotel(p);
  lantern(p,131,118);lantern(p,464,118);
  p.bevel(95,67,71,16,0x115354,ice);p.text("QUEEN ST",130,72,white,1,2);
  p.glow(130,73,44,17,0x15ecff,.29);
  for(let j=0;j<4;j++){
    const x=372+j*18;
    p.oval(x,118,6,2,black);p.bevel(x-3,103,7,16,0x25334b,steel);
    p.b(x-2,106,5,3,white);
  }
  for(const x of [19,452])lantern(p,x,267);
  for(let j=0;j<2;j++){
    const x=j?356:0;
    for(let i=0;i<57;i++){
      const u=x+p.n(125),y=254+p.n(26);
      p.oval(u,y,7,6,0x0e1328);p.b(u-5,y-5,7,3,j?0x1c5a60:0x474157);
    }
  }
}
