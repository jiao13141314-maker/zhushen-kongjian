import { Pixel, black, navy, steel, ice, gold, white } from "./pixel";
import { plant } from "./props";

function rows(p:Pixel,x:number,y:number,count:number) {
  for(let i=0;i<count;i++){
    const u=x+6*i;
    p.b(u,y,3,3,0xfe8b25);p.b(u+1,y,1,2,white);
    if(i%3===1)p.glow(u,y,8,6,0xffac3e,.34);
  }
}

function diamond(p:Pixel,x:number,y:number,r:number,c:number){
  for(const side of [-1,1]){
    p.l(x,y-r,x+r*.8*side,y,c);p.l(x+r*.8*side,y,x,y+r,c);
  }
}

function velvet(p:Pixel){
  const {b}=p;
  p.ramp(0,89,480,181,0x651a37,0x280f2b,7);
  for(let j=0;j<13;j++)for(let i=0;i<25;i++){
    const x=i*20+(j%2)*10,y=96+j*14;
    diamond(p,x,y,10,0x6f2540);diamond(p,x,y,5,0x65233c);b(x,y,2,2,0x884131);
  }
  for(let j=0;j<3;j++)for(const x of [82+j*4,397-j*4])b(x,94,1,176,j===0?gold:0xbe633c);
}

function wingedPrize(p:Pixel,x:number,y:number) {
  const {b,l,oval,bevel,glow}=p;
  oval(x,y+2,53,8,black,.62);
  bevel(x-37,y-11,75,14,0x71412f,gold);
  bevel(x-32,y-17,65,8,0xbf7030,white);
  for(const side of [-1,1]){
    for(let j=0;j<6;j++){
      const u=x+side*(58-5*j),v=y-93+10*j;
      for(let k=0;k<10;k++){
        l(x+side*4,y-46+3*j+k,u-side*k,v+k*2,[0xfff2bc,0xffc15c,0xf2a440,0xb4502a][Math.floor(k*.4)]);
      }
      for(let k=0;k<3;k++)l(x+side*9,y-43+3*j+k,u-side*3,v+5+k,0xffdf82);
      l(x+side*7,y-38+3*j,u-side*6,v+13,0x873b2a);
    }
    for(let j=0;j<5;j++){
      l(x+side*(9+j),y-17,x+side*5,y-44,j<3?0xffcf68:0x913d27);
      l(x+side*5,y-44,x+side*(23+j),y-58,j<3?0xffeb96:0xc27b33);
    }
    const u=x+side*32;
    glow(u,y-62,18,14,0xffca39,.77);b(u-5,y-62,11,1,white);b(u,y-67,1,11,white);
  }
  for(let j=0;j<9;j++)diamond(p,x,y-44,16-j,0xc7792c);
  diamond(p,x,y-44,16,white);diamond(p,x,y-44,11,0xffc869);
  for(let i=0;i<7;i++)diamond(p,x,y-44,7-i,i<3?0x8f1d38:0xff4352);
  oval(x,y-63,8,8,0xc5752c);oval(x-1,y-65,6,6,0xffd567);
  for(const k of [-6,0,6])b(x+k-1,y-76,3,6,white);
  b(x-7,y-71,15,3,gold);
  glow(x,y-55,47,76,0xff9828,.23);
}

function door(p:Pixel,x:number,label:string,style:number){
  const {b,bevel,l}=p;
  bevel(x-31,18,63,80,0x713140,gold);
  bevel(x-26,21,53,78,0x200f2a,0x9e4f36);
  if(style===1){
    bevel(x-23,24,47,72,0x293a4b,steel);
    for(let i=0;i<5;i++)b(x-14,49+3*i,29,2,black);
    b(x-17,71,13,3,steel);bevel(x-39,58,8,17,navy,steel);b(x-37,62,4,4,0x743348);
  }else{
    for(const sign of [-1,1]){
      const a=x+sign*12-11;
      bevel(a,25,23,71,0x471833,gold);
      p.frame(a+3,30,17,62,0x843f37);b(x+sign*4,58,2,18,gold);
      l(a+4,59,a+17,45,0xab6054);
    }
  }
  bevel(x-30,19,61,20,0x351729,gold);
  p.text(label,x,style===2?22:26,white,style===2?2:1,2);
  if(style!==1){b(x-23,96,47,2,white);p.glow(x,96,32,12,0xf78326,.49);}
}

function drinks(p:Pixel,x:number,y:number,count:number) {
  const {b,n}=p;
  for(let i=0;i<count;i++){
    const u=x+7*i,h=6+n(6),c=p.pick([0x1c8c79,0xd5843a,0x99507d,0x345483]);
    b(u,y-h,5,h,c);b(u+1,y-h-4,3,5,c);
    b(u+1,y-h-5,3,1,white);b(u,y-5,5,3,gold);b(u+1,y-h,1,4,ice);
  }
}

export function casino(p:Pixel) {
  const {b,bevel,ring,oval}=p;
  velvet(p);
  p.ramp(0,0,480,98,0x2d0e2b,0x88213f,7);
  for(let x=0;x<480;x+=12)bevel(x,0,13,95,0x441433,0x924332);
  for(let j=0;j<3;j++)bevel(0,3+j*5,480,6,0x862c33,gold);
  rows(p,1,5,80);
  door(p,68,"MAIN",0);door(p,299,"5",2);door(p,375,"STAFF",1);
  // Staff access and the inspection ladder lead to separate openings.
  bevel(419,0,51,108,0x273149,steel);bevel(425,5,39,25,navy,steel);
  for(let i=0;i<5;i++)b(427,9+i*4,35,2,steel);
  for(let i=0;i<12;i++)bevel(430,30+i*7,29,4,0x616888,0xa4b6bf);
  for(const x of [428,457])bevel(x,27,5,87,0x865143,0xffcc71);
  for(const x of [11,115,253]){
    bevel(x,-1,12,109,0xa94e2c,white);b(x+4,20,3,75,0xf6aa47);
    for(const y of [16,92])bevel(x-4,y,20,9,0x713337,gold);
  }
  bevel(126,1,127,22,0x321632,0xf29631);
  p.text("DIAMOND",189,5,white,2,4);p.glow(188,11,73,19,0xf35f17,.33);
  wingedPrize(p,189,122);
  for(const x of [24,103])for(const y of [110,127]){
    oval(x,y,4,2,black);b(x-1,y-13,3,13,gold);oval(x,y-14,3,3,white);
  }
  // Green felt and chip stacks. The dice faces are drawn only on the actual roll.
  p.shadow(0,150,78,41);
  bevel(-4,150,81,42,0x743233,gold);bevel(-2,140,79,40,0x166252,0xf3a646);
  p.frame(4,144,68,32,0xa8b86c);ring(38,160,19,9,0xa7c47a);
  for(let i=0;i<4;i++)for(let j=0;j<i+1;j++)oval(11+i*10,173-j*2,4,2,i%2?0xcf3943:white);
  for(const x of [21,58]){oval(x,208,14,6,black);b(x-2,190,5,18,gold);oval(x,193,14,7,0xaf3943);ring(x,192,14,7,gold);}
  bevel(402,133,79,86,0x73233b,gold);bevel(405,134,75,59,0x96523a,white);
  drinks(p,410,143,9);
  for(let i=0;i<2;i++)for(let j=0;j<2;j++){
    const x=422+i*36,y=158+22*j;
    oval(x,y,15,8,0x1e263d);oval(x,y-2,14,7,0xd8aa78);
    if(j===1){oval(x,y-4,12,8,steel);b(x-1,y-13,3,3,white);oval(x-3,y-8,6,2,ice);}
    else for(let k=0;k<10;k++)b(x+p.n(17)-9,y+p.n(7)-6,4,3,i?0xc8562b:ice);
  }
  for(let i=0;i<3;i++)b(0,230+5*i,480,2,gold,.51);
  for(let x=2;x<480;x+=24)diamond(p,x,256,11,0xb96237);
}

function couch(p:Pixel,x:number,y:number,w:number) {
  p.shadow(x,y,w,41);
  p.bevel(x,y,w,40,0x142633,0x629497);
  const count=Math.floor(w/30),dx=Math.floor((w-10)/count);
  for(let i=0;i<count;i++){
    const u=x+5+i*dx;
    p.bevel(u,y+2,dx,19,0x236069,0x72a58c);
    p.bevel(u,y+20,dx,15,0x1c434e,0x497d70);
    for(let j=0;j<3;j++)p.b(u+5+j*9,y+10,2,2,0x102c38);
  }
  for(const u of [x,x+w-9])p.bevel(u,y+9,9,26,0x553235,gold);
}

export function booth(p:Pixel) {
  const {b,bevel,oval,ring}=p;
  velvet(p);
  for(let i=0;i<20;i++)bevel(24*i,-1,25,107,0x38162c,0x693341);
  bevel(106,4,261,60,0x13152a,gold);
  p.ramp(109,8,255,51,0x0c1328,0x423151,6);
  for(let j=0;j<3;j++){
    const x=150+j*84;
    for(const r of [15,18,22])diamond(p,x,32,r,0xd98940);
    diamond(p,x,32,11,0xf3c580);
    p.glow(x,32,24,20,0xfb965e,.32);
  }
  for(const x of [99,362,465]){
    bevel(x,6,9,83,0x47243a,gold);b(x+3,14,3,43,white);p.glow(x+4,37,21,47,0xffad41,.62);
  }
  door(p,48,"5",2);
  couch(p,121,51,226);couch(p,5,148,70);couch(p,404,148,70);
  bevel(382,6,76,102,0x3c2037,gold);
  for(let j=0;j<3;j++){
    const y=29+22*j;
    b(385,y-17,70,18,navy);drinks(p,388,y,9);b(385,y,70,2,gold);
  }
  for(const x of [387,419])bevel(x,78,32,28,0x683237,0x915338);
  plant(p,438,145,true);
  for(let j=0;j<3;j++)p.frame(105+j*4,115+j*4,270-j*8,117-j*8,0xa25e43,.7);
  // Recessed walnut table for the meeting and loose evidence.
  oval(235,122,92,9,black,.56);
  bevel(165,107,140,19,0x5d2532,gold);
  for(let j=0;j<3;j++){
    const y=102-j*3,c=[black,gold,0x844537][j];
    for(const x of [168,302])oval(x,y,24,17,c);
    b(168,y-17,135,35,c);
  }
  p.dust(167,81,135,30,154,0xe49b66,.22);
  bevel(190,85,87,22,0x282034,gold);
  drinks(p,165,94,2);
  for(const x of [284,302]){
    oval(x,100,5,2,gold);b(x,90,1,11,white);ring(x,90,5,4,white);b(x-4,90,9,2,0xa22538);
  }
  // A strip of light under door 5 leaves the path of the badge unobstructed.
  b(25,97,47,2,white);
  for(let j=0;j<42;j++)b(25+j*.375,99+j,47,1,0xffbc6d,.29-j*.006);
  for(let x=0;x<480;x+=24)bevel(x,247,25,26,0x261625,0x67343e);
  for(const x of [44,438])plant(p,x,260,true);
}

export function club(p:Pixel) {
  const {b,bevel,l,oval,ring,n,glow}=p;
  p.ramp(0,0,480,270,0x170c28,0x0e1433);
  const colors=[0x122456,0x244077,0x1e4674,0x522c64,0x4f2058,0x392062,0x175172];
  for(let i=0;i<17;i++)for(let j=0;j<9;j++){
    const x=i*29-6,y=105+j*19,c=p.pick(colors);
    b(x,y,28,18,c);p.frame(x,y,28,18,n(3)?0x829fed:0xff71ba,.26);
    b(x+2,y+2,24,1,ice,.13);
  }
  for(let i=0;i<48;i++) {
    const h=n(59)+14,x=i*10;
    for(let k=0;k<h;k+=5)b(x,80-k,8,3,k>49?0xd056a8:k>35?0x893ab5:0x2354a0,.58);
  }
  // Stage and the master sound deck.
  for(let j=0;j<4;j++){
    const y=99+j*7;
    bevel(134-j*6,y,202+j*12,9,0x301942,0xbb4c99);
    b(138-j*6,y+1,194+j*12,1,j%2?0x36e6ed:0xfd328d);
  }
  for(const x of [140,292]){
    bevel(x,36,39,65,0x242347,0x8470a6);
    for(const [y,r] of [[50,9],[80,15]]){
      oval(x+19,y,r,r,black);ring(x+19,y,r,r,0xa2409f);ring(x+19,y,r-3,r-3,0x535692);
      oval(x+19,y,r-6,r-6,0x332349);
    }
  }
  bevel(184,65,102,36,0x261530,0xff5c96);
  bevel(181,60,108,20,0x393356,0x918bbd);
  for(const x of [203,267]){oval(x,69,16,8,black);ring(x,69,13,6,0x49c5cd);oval(x,69,4,2,0xf98b43);}
  for(let i=0;i<7;i++){b(221+i*4,64,2,13,black);b(221+i*4,65+n(10),2,3,ice);}
  p.text("PULSE",235,84,0xff7eca,1,4);
  for(const side of [-1,1])for(let i=0;i<145;i++){
    const w=3+i*.27;
    b(235+side*(110-i*.69)-w,11+i,w*2,1,side<0?0xcb25ef:0x17e6fd,.25*(1-i/159));
  }
  b(234,0,2,10,steel);oval(235,29,21,21,0x192550);
  for(let j=-5;j<=5;j++)for(let i=-5;i<=5;i++)if(i*i+j*j<=25){
    b(234+i*4,28+j*4,3,3,p.pick([0x408dc8,0xd881f9,0x8853bd,ice,white]));
  }
  glow(234,29,50,48,0x77a4ff,.47);
  for(const x of [51,418]){
    for(let i=0;i<5;i++)l(x-33,9+i*4,x+32,9+i*4,0x4a3965);
  }
  bevel(1,25,101,86,0x371336,0xff5478);
  for(let i=0;i<3;i++){
    const y=46+i*20;
    b(3,y-18,97,18,0x170e29);drinks(p,5,y,13);b(3,y,96,2,0xff62a9);
  }
  bevel(2,100,113,30,0x381e40,0xfe9a41);bevel(0,93,118,15,0x884354,0xff8e6a);
  for(let i=0;i<6;i++)b(8+18*i,109,2,18,0x9c3a69);
  for(const y of [147,171,195]){
    oval(39,y,15,7,black);b(37,y-15,4,14,steel);oval(39,y-15,14,7,0xb33762);
  }
  // Staff door with a reader. No lit evacuation route until the actual cue.
  bevel(369,22,81,86,0x39274e,steel);bevel(375,30,69,76,0x192539,0x516b81);
  bevel(384,39,50,17,0x13343c,0x327965);p.text("EXIT",409,44,0x619187);
  b(379,78,60,4,steel);bevel(450,60,11,22,navy,steel);b(452,64,7,3,0xe33248);
  glow(64,88,66,63,0xef2252,.26);glow(319,157,117,69,0x1cbeff,.21);
  for(let i=0;i<37;i++)b(n(480),135+n(119),2,1,i%2?0xae91f3:ice,.68);
}
