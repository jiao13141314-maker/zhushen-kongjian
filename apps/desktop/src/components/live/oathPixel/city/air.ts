import { Pixel, black, navy, white, ice, gold, steel } from "./pixel";
import { river } from "./river";

function lamp(p:Pixel,x:number,y:number,red:boolean) {
  const t=red?0xff3138:0x0bffdf;
  p.oval(x,y+3,9,3,black,.67);
  p.bevel(x-5,y-1,11,6,0x262538,steel);
  p.b(x-3,y-4,7,6,0x421d2d);
  p.b(x-2,y-4,5,5,t);p.b(x-1,y-5,3,3,white);
  p.glow(x,y,16,13,t,.81);p.glow(x,y+8,19,6,t,.24);
}

function pad(p:Pixel,roof:boolean) {
  const {b,l,n,ring,dust}=p;
  const edge=roof?0xe2aa59:0xe4a45b;
  p.ramp(0,99,480,171,roof?0x263857:0x514058,roof?0x171c35:0x342a3c);
  for(let y=101;y<270;y+=25)for(let x=0;x<480;x+=48){
    b(x,y,47,24,n(2)?ice:black,.023+n(6)*.012);
    p.frame(x,y,48,25,black,.45);b(x+1,y+1,46,1,0x77899c,.37);
    for(const u of [3,44])for(const v of [3,21])b(x+u,y+v,1,1,black,.7);
  }
  for(const side of [-1,1]){
    const x=239+side*156;
    b(x-6,110,13,119,black);
    for(let j=0;j<14;j++)for(let i=0;i<4;i++)l(x-5,111+j*8+i,x+5,115+j*8+i,edge);
    b(x+8*side,110,1,119,edge);
    for(let j=0;j<8;j++)b(x-11*side,115+j*15,1,7,0x7791ad);
  }
  // A foreshortened painted circle around the landing point (240,153).
  for(let j=0;j<4;j++)ring(240,159,100-j,51-j*.56,edge,.9);
  ring(240,159,92,46,edge,.75);
  for(let i=0;i<24;i++){
    const a=i*Math.PI/12,r=i%6?79:71;
    for(let j=-1;j<=1;j++)l(240+Math.cos(a)*r+j,159+Math.sin(a)*r/2,
      240+Math.cos(a)*86+j,159+Math.sin(a)*43,0xffeab5,.64);
  }
  const c=roof?0xb9c8c9:0xd5bd97;
  b(206,133,13,52,c,.78);b(261,133,13,52,c,.78);b(219,154,42,10,c,.78);
  for(const x of [117,361]){
    for(const y of [114,211]){
      b(x-8,y,17,2,c);b(x-1,y-4,3,10,c);
    }
  }
  dust(0,104,480,133,2137,black,.32);
  dust(0,105,480,133,1250,0xe0c5af,.097);
  if(roof)p.text("42",326,198,edge,2);
  else p.text("R-06",323,198,edge,2);
}

function chiller(p:Pixel,x:number) {
  const {b,bevel,oval,l,ring}=p;
  p.shadow(x-30,124,60,61);
  bevel(x-29,110,59,74,0x29344d,steel);
  for(let y=164;y<181;y+=3){
    b(x-25,y,50,2,black);b(x-25,y+2,50,1,steel);
  }
  bevel(x-31,108,62,53,0x586681,0x97c2cf);
  for(const y of [122,146]){
    oval(x,y,22,12,navy);oval(x,y,18,10,black);
    for(let j=0;j<6;j++){
      const a=j*Math.PI/3;
      for(let d=0;d<5;d++)l(x,y,x+Math.cos(a+d*.093)*16,y+Math.sin(a+d*.093)*8,0x49546c);
    }
    for(let j=0;j<3;j++)ring(x,y,7+6*j,4+3*j,0x718295);
    for(let i=-14;i<=14;i+=7)b(x+i,y-9,1,19,black,.65);
    oval(x,y,4,2,steel);
  }
  for(let i=-1;i<=1;i++){
    const u=x+i*13;
    b(u-5,184,11,41,black);b(u-4,184,9,39,0x35435b);b(u-2,184,3,39,0x748399);
    for(const y of [189,212])bevel(u-6,y,13,5,0x2d394c,steel);
  }
}

export function roof(p:Pixel){
  const {b,l,bevel}=p;
  river(p,"night",74,206,311);
  pad(p,true);
  b(0,97,480,9,black);b(0,97,480,2,steel);b(0,100,480,1,ice);
  for(let i=0;i<8;i++)lamp(p,16+i*64,99,i===0||i===7||i===2||i===5);
  for(const x of [35,445]){
    chiller(p,x);lamp(p,x,222,true);
  }
  // Antenna mast and bracing at the far corner.
  for(let j=0;j<2;j++){
    const x=28+j*9;
    b(x,30,2,75,black);b(x,36,1,69,steel);
    for(let i=0;i<6;i++)l(x,39+i*10,x+9,49+i*10,0x51627e);
  }
  for(const y of [34,49,64]){
    b(22,y,31,3,black);b(22,y,31,1,0x8192ae);
  }
  lamp(p,34,29,true);
  // Bright lip of the tower, then the storey below, seen through blue glass.
  bevel(-2,230,484,11,navy,steel);b(0,232,480,2,0x40d9f5);
  for(let x=0;x<480;x+=30){
    p.ramp(x,241,30,29,0x112037,0x214767,5);
    b(x,241,3,29,black);b(x+3,241,1,29,0x53a7c0);
    for(let i=0;i<5;i++)l(x+19+i,241,x+7+i,269,ice,.16);
    b(x+5,258,25,2,navy);
  }
  for(const side of [-1,1])for(let j=0;j<3;j++){
    const x=240+side*(60+j*21);
    bevel(x-8,220,17,11,0x3c4352,gold);b(x-5,223,11,5,black);
    bevel(x-5,215,11,10,0x8f6342,white);b(x-2,219,5,5,navy);
  }
  p.glow(240,233,195,17,0x18cdea,.17);
}

function crate(p:Pixel,x:number,y:number,w:number,h:number) {
  p.shadow(x,y,w,h);
  p.bevel(x,y,w,h,0x81493e,0xe49352);
  p.b(x+1,y+1,w-2,10,0xc1844a);
  for(let j=12;j<h;j+=5)p.b(x+1,y+j,w-2,1,0x512e30);
  for(const u of [x+5,x+w-8])p.b(u,y,3,h,navy);
  p.b(x+10,y+14,10,6,0xf2c684);p.b(x+11,y+15,8,1,black);
}

export function yard(p:Pixel){
  const {b,l,bevel}=p;
  river(p,"dusk",74,291,383);
  pad(p,false);
  for(let i=0;i<10;i++){
    const x=132+i*40;
    b(x,72,3,34,navy);b(x,72,1,32,steel);
  }
  for(const y of [77,88,96])b(130,y,350,2,navy);
  b(0,24,153,86,0x282439);
  for(let x=2;x<152;x+=5)bevel(x,29,6,77,0x584858,0x997066);
  bevel(-4,17,163,12,0x803535,0xf8884a);b(0,28,155,5,black,.54);
  bevel(17,45,117,65,0xb67249,0xf9a05a);b(20,47,111,62,black);
  for(let y=47;y<84;y+=4)bevel(21,y,110,5,0x514357,0x9e7267);
  b(22,86,108,2,0xffca6a);p.glow(74,86,77,19,0xf77033,.68);
  bevel(21,27,109,23,0x352039,0xffbc5a);
  p.text("RHINO",75,31,0xffbc4f,2,5);
  for(const x of [166,401]){
    b(x-2,34,4,76,black);b(x,34,1,74,steel);
    bevel(x-13,29,27,12,navy,steel);
    for(let i=-2;i<=2;i++)b(x+5*i-1,32,3,6,white);
    p.glow(x,34,34,21,0xffc068,.67);
  }
  // A striped windsock silhouetted against the dusk.
  b(252,33,3,75,black);b(252,32,1,76,white);
  l(253,34,264,31,black);l(253,34,264,45,black);
  for(let i=0;i<43;i++){
    const dy=Math.floor(i*i/237);
    b(264+i,31+dy+Math.floor(i/7),1,15-Math.floor(i/5),Math.floor(i/8)%2?white:0xed5030);
  }
  for(const x of [27,59,91])crate(p,x,89,28,24);
  for(let j=0;j<2;j++){
    const y=83+j*25;
    bevel(410,y,73,28,0x982c30,0xff7247);
    for(let x=413;x<480;x+=7)bevel(x,y+3,6,22,0x9b4038,0xdf5b3a);
  }
  crate(p,4,119,57,41);crate(p,19,166,49,37);crate(p,407,185,61,39);
  for(let i=0;i<3;i++)for(let j=0;j<=2-i;j++){
    const x=422+19*j+9*i,y=172-11*i;
    p.bevel(x-9,y-38,19,39,0x676777,0xad9a81);b(x-6,y-36,3,33,0xa8a292);
    p.oval(x,y,9,7,0xa09885);p.oval(x,y,7,5,black);
  }
  for(const x of [80,400])for(const y of [115,225])lamp(p,x,y,false);
  for(let x=0;x<480;x+=16){
    b(x,243,13,3,0xb67b4d);b(x,250,13,1,0xae7340);
  }
  p.glow(268,103,153,44,0xff8244,.19);
}
