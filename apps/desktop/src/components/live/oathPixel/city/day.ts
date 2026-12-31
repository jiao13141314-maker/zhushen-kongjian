import { Pixel, black, white, navy, gold, ice } from "./pixel";
import { plant, sheet } from "./props";
import { faculty } from "./institute";
import { river } from "./river";

function tree(p:Pixel,x:number,y:number) {
  const {b,l,n,oval}=p;
  oval(x+9,y,43,9,0x211535,.53);
  for(let j=0;j<11;j++){
    l(x+j-7,y,x+j-17,y-33,0x41283a);
    l(x+j-17,y-33,x+j+4,y-78,0x41283a);
  }
  for(const sign of [-1,1]){
    for(let j=0;j<6;j++){
      l(x+j-10,y-25,x+j+27*sign,y-50,0x553035);
      l(x+j+27*sign,y-50,x+j+43*sign,y-71,0x48273c);
    }
    l(x-7,y-26,x+27*sign,y-51,0xaa6747);
    l(x-7,y-26,x+2*sign,y-4,0x996345);
    l(x-1,y-6,x+sign*11,y-1,0x57313b);
  }
  for(let j=0;j<76;j++){
    const u=x+n(95)-47,v=y-64-n(25)-Math.round(Math.cos((u-x)/29)*16);
    oval(u,v,10+n(10),9+n(7),0x37295a);
    oval(u,v-4,11,9,0x623980);
  }
  for(let j=0;j<490;j++){
    const u=x+n(108)-54,v=y-66-n(41)-Math.round(Math.cos((u-x)/29)*16);
    const color=p.pick([0x7e53ac,0xab68cc,0x75419e,0x9f76d6,0xd793ef]);
    b(u,v,6+n(5),3,color);b(u+2,v-2,4,6,color);
    b(u+4,v+3,2,3,color);b(u,v-1,2,1,0xeab5ed);
  }
}

function bench(p:Pixel,x:number,y:number){
  p.shadow(x,y-4,63,6);
  for(const u of [x+6,x+53])p.bevel(u,y-24,5,25,0x21403b,0x427972);
  for(let j=0;j<5;j++)p.bevel(x,y-23+j*4,63,5,0x884131,0xe28e42,0x4f2b29);
}

function arch(p:Pixel,x:number,y:number) {
  const {b,oval,bevel,l}=p;
  oval(x,y,28,28,0x88462f);
  b(x-28,y,57,45,0x8d573b);
  oval(x,y,24,24,0x633630);b(x-24,y,49,45,0x633630);
  oval(x,y,21,21,0x142738);b(x-21,y,43,45,0x142738);
  for(let j=0;j<11;j++){
    const a=j*Math.PI/10;
    l(x-28*Math.cos(a),y-28*Math.sin(a),x-23*Math.cos(a),y-23*Math.sin(a),0xffd89d);
    if(j%2===1)l(x,y,x-21*Math.cos(a),y-21*Math.sin(a),0x926643);
  }
  for(let r=25;r<=27;r++)for(let i=0;i<122;i++){
    const a=i*Math.PI/121;
    b(x-r*Math.cos(a),y-r*Math.sin(a),1,1,r===25?0xf9c881:0xd59560);
  }
  for(let j=-2;j<=2;j++){
    const u=x+j*8;
    p.ramp(u-3,y+3,7,39,0x31586b,0x152138,5);
    b(u-3,y+3,1,39,0x518184);b(u-3,y+13,7,1,0xd0bc83);
  }
  bevel(x-3,y-30,7,8,0xd3864d,white,0x8b5038);
  for(const u of [x-27,x+27]){
    bevel(u-3,y,7,45,0xe2a464,0xffd38b,0x905339);
    bevel(u-6,y,13,5,0xca804b,0xffe4a5,0x925039);
    bevel(u-6,y+38,13,7,0xc3844b,0xfeca81,0x954c32);
  }
}

export function campus(p:Pixel) {
  const {b,l,n,bevel,oval}=p;
  river(p,"day",72,106,86);
  b(0,91,480,179,0xb28d74);
  for(let j=0;j<12;j++)for(let i=-1;i<15;i++){
    const x=i*36+(j%2)*18,y=91+j*16;
    b(x,y,35,15,p.pick([0xd6b78b,0xdeb887,0xd3ad84,0xdab98a]));
    b(x,y,35,1,0xfadea2);b(x,y,1,15,0xedc88f);
    p.dust(x,y,34,15,5,0x895759,.22);
  }
  for(const y of [128,222])for(const j of [0,4])b(0,y+j,480,2,0x965d4d);
  for(let j=0;j<4;j++)for(const x of [101,363])b(x+j*5,91,1,179,0xac7059,.5);
  b(0,91,480,22,black,.22);
  for(let i=0;i<6;i++){
    bevel(i*32,78,7,18,0xc68455,white);
    bevel(i*32-2,76,11,5,0xd38d60,white);
  }
  b(0,83,169,3,0x68393b);b(0,83,169,1,white);
  // Sunlit sandstone quadrangle and the main library steps.
  b(157,0,323,100,0xb27048);
  for(let j=0;j<12;j++)for(let i=0;i<17;i++){
    const x=157+20*i,y=j*9;
    b(x,y,19,8,p.pick([0xcb844c,0xd3975d,0xdfa267]));
    b(x,y,19,1,0xf1bb76);
  }
  bevel(154,2,330,7,0xa96042,white);bevel(156,12,329,5,0xb2784a,0xffd793);
  b(157,17,323,6,0x733638,.46);
  for(let i=0;i<5;i++)arch(p,192+62*i,52);
  b(227,52,54,46,0x221f31);
  for(const x of [229,254]){
    bevel(x,53,25,44,0x77412d,0xe4aa5f);
    bevel(x+3,57,19,26,0x244658,0x955137);
    b(x+5,59,2,21,0x467580);b(x+4,68,17,2,black);
  }
  for(const x of [249,257])b(x,77,2,9,gold);
  bevel(197,18,114,23,0x6f402f,white);
  bevel(200,20,108,19,0x113d45,0xe5a354);
  p.text("LIBRARY",254,22,white,2,3);
  for(let j=0;j<4;j++)bevel(201-j*6,96+j*5,106+j*12,6,0xba794d,0xfadb93,0x8b5443);
  for(const x of [338,400]){
    b(x-3,19,24,54,0x744033,.62);b(x,18,20,49,0x165553);b(x-3,17,26,3,0xae6530);
    p.frame(x+1,20,18,46,gold);p.text("U",10+x,29,white,2);
    for(let j=-9;j<=9;j++)b(x+10+j,67,1,10-Math.abs(j),0x165553);
  }
  for(const x of [14,420])for(let i=0;i<28;i++){
    const u=x+n(46),v=90+n(25);oval(u,v,9,7,0x296046);oval(u,v-4,7,4,0x79a851);
  }
  bench(p,106,120);bench(p,339,119);
  for(const x of [108,143])bevel(x,60,4,42,navy,0xa16b36);
  faculty(p,126,64);
  bevel(8,112,74,23,0xa56445,0xf6c58a);
  b(11,114,68,12,0x664339);tree(p,43,122);
  plant(p,445,132,true);
  for(const x of [418,452])bevel(x,148,4,38,0x614139,gold);
  bevel(409,144,54,27,0x114851,white);p.text("RIVER",436,150,white);
  l(454,164,418,164,gold);l(418,164,424,161,gold);l(418,164,424,167,gold);
  for(let i=0;i<165;i++){
    const x=n(171),y=116+n(129);
    b(x,y,n(3)+1,1,i%2?0x9455ae:0xc886d9);
  }
  for(const x of [0,365]){
    for(let j=0;j<40;j++){
      const u=x+n(118),v=246+n(32);
      oval(u,v,12,8,0x22544b);oval(u,v-4,8,5,0x588744);
      b(u,v-9,6,2,0x97bc51);
    }
  }
  p.glow(155,39,69,53,0xffd777,.35);
}

function plan(p:Pixel) {
  const {b,bevel,n}=p;
  bevel(123,1,234,77,0x6c4233,white);
  bevel(126,4,228,71,0x123647,gold);
  for(let j=0;j<34;j++)for(let y=7;y<67;y++){
    const u=130+j*8+(y-7)*.39,v=84+j*8+(57-y)*1.31;
    if(u<351)b(u,y,1,1,0x438182,.45);
    if(v>128&&v<351)b(v,y,1,1,0x568a88,.37);
  }
  for(let j=0;j<218;j++){
    const y=39+12*Math.sin((j+14)/22)+7*Math.cos(j/11);
    b(131+j,y,1,10,0x99cfc0);b(131+j,y+1,1,8,0x227e99);
    if(j%46===0)b(131+j,y-2,3,14,gold);
  }
  b(133,9,81,14,0x123647);p.text("BRISBANE",174,12,white,1,4);
  bevel(96,91,288,38,0x15333d,gold);
  p.frame(99,107,282,19,0xaf7a42);
  for(let x=104;x<380;x+=5)b(x,109,2,15,0x785239);
  bevel(155,111,170,13,0x0c2c36,0xecc269);p.text("RIVER CITY  -  04",240,113,white,1,3);
  bevel(93,73,294,35,0xb67c46,white);b(96,75,288,29,0xe2bd7b);
  for(let i=0;i<284;i++){
    const v=84+5*Math.sin(i/17);
    b(98+i,v,1,9,0x194c64);b(98+i,v+1,1,7,0x21b8c9);
    if(i%3===1)b(98+i,v+2,2,1,ice);
    if(i%48===0)b(98+i,v-1,4,11,0x925639);
  }
  for(let j=0;j<35;j++){
    const x=101+j*8,base=82+5*Math.sin(j*8/17);
    for(const side of [0,1]){
      const y=side?100+n(3):base;
      const h=side?4+n(6):7+n(10)+(j>10&&j<22?n(22):0);
      b(x,y-h,6,h,0x906045);b(x,y-h,4,h,0xffdb92);
      b(x,y-h,6,2,white);
      for(let k=3;k<h;k+=3)b(x,y-h+k,3,1,0x98967e);
    }
  }
  b(99,106,282,1,ice);p.glow(240,109,160,18,0x54ffe9,.19);p.glow(237,129,178,37,0x1bbebb,.24);
}

export function hall(p:Pixel,time?:"day"|"night"){
  const {b,l,ring,bevel}=p;
  p.ramp(0,0,480,270,0x345567,0x172437);
  for(let x=0;x<480;x+=40)for(let y=90;y<270;y+=20){
    p.frame(x,y,40,20,0x0b1e35,.56);b(x+1,y+1,38,1,0x709095,.43);
    p.dust(x+2,y+2,38,19,9,0xbcd6be,.077);
  }
  for(const x of [82,397,89,390])b(x,83,1,187,gold,.67);
  for(const r of [61,66,78])ring(240,182,r,r*.52,0xcd8d4b,.64);
  for(let j=0;j<32;j++){
    const a=j*Math.PI/16,r=j%4?56:36;
    l(240+Math.cos(a)*r,182+Math.sin(a)*r*.52,240+Math.cos(a)*61,182+Math.sin(a)*32,gold,.52);
  }
  b(0,0,480,94,0x203234);
  for(let i=0;i<64;i++)bevel(i*8,0,7,92,0x624036,0xc38042);
  bevel(0,87,480,8,0x753732,0xf0b464);
  for(const x of [59,421]){
    bevel(x-31,-4,63,91,0x144344,0xcb9048);
    p.frame(x-27,0,55,84,0xd29951);
    for(const r of [19,21,24])ring(x,38,r,r,gold);
    for(let i=0;i<12;i++){
      const a=i*Math.PI/6;
      l(x+Math.cos(a)*15,38+Math.sin(a)*15,x+Math.cos(a)*19,38+Math.sin(a)*19,white);
    }
    if(x<240){l(x-9,29,x,38,white);l(x,38,x+13,34,white);b(x-1,37,3,3,gold);}
    else p.text("B",x,31,white,2);
    for(const side of [-1,1]){
      const u=x+side*41;
      bevel(u-10,-2,21,105,0xc19064,white,0x674530);
      for(let j=-7;j<9;j+=4)b(u+j,2,2,90,0xeac684);
      for(const v of [0,88])bevel(u-14,v,29,9,0x956338,white);
      p.glow(u,99,14,31,0xffc36a,.55);
    }
    const u=x<240?42:437;
    p.shadow(u-25,121,50,51);
    bevel(u-24,115,49,54,0x6b422f,white);bevel(u-26,110,53,46,0xc18449,white);
    bevel(u-23,112,47,41,0x143f49,gold);
    for(let i=0;i<3;i++){sheet(p,u-18,115+i*12);sheet(p,u+2,115+i*12);}
    plant(p,u,209,true);
  }
  plan(p);
  if(time==="night"){
    b(0,0,480,270,0x060d29,.47);
    for(const x of [42,437])p.glow(x,127,59,64,0xffb963,.57);
    p.glow(240,87,161,50,0x59fdec,.53);
    for(let j=0;j<128;j++)b(97+j*.35,110+j,286-j*.7,1,0x59c7d9,(128-j)*.0013);
  }
  for(let j=0;j<4;j++)b(0,242+j*7,480,7,black,.16*j);
}
