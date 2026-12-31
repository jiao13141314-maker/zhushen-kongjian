import { Pixel, black, navy, steel, ice, white, gold } from "./pixel";
import { cabinet, folders, sheet } from "./props";

const cyan=0x33d6eb, amber=0xff9c41;
function tiles(p:Pixel,light:number) {
  const {b,n,frame}=p;
  p.ramp(0,0,480,270,0x0c1021,0x1b2c43);
  for(let y=101;y<270;y+=21)for(let x=0;x<480;x+=30){
    b(x+1,y+1,29,20,p.pick([0x263b51,0x21344a,0x25384f,0x2b4054]));
    frame(x+1,y+1,29,20,0x4b6577,.38);b(x+1,y+20,29,1,navy);
    if(n(6)===0){
      for(const u of [3,26])for(const v of [3,17])b(x+u,y+v,1,1,black);
    }
  }
  p.dust(0,105,480,162,835,ice,.049);
  for(let j=0;j<24;j++)b(0,105+j,480,1,black,(24-j)*.02);
  for(const x of [74,403]) {
    b(x,109,3,156,black);
    for(let j=0;j<8;j++)b(x+1,110+j*20,1,14,light,.55);
  }
  for(let x=0;x<480;x+=21){
    p.bevel(x,242,22,28,0x24334e,steel);
    for(let j=0;j<4;j++)b(x+4+j*4,245,2,19,black);
  }
  p.bevel(-1,235,482,9,navy,steel);
  b(0,237,480,1,light,.65);
  p.glow(240,238,231,21,light,.14);
}

function door(p:Pixel,x:number,w:number,label:string,color:number){
  const {b,l,bevel,glow}=p;
  const left=x-w/2;
  bevel(left-9,9,w+18,104,0x2a4258,0x7f9aad);
  bevel(left-4,16,w+8,97,black,0x5b839d);
  for(const side of [-1,1]){
    const u=x+side*w/4;
    bevel(u-w/4,19,w/2,92,0x30425b,0x59778b);
    bevel(u-w/4+3,23,w/2-6,48,0x40576e,steel);
    p.ramp(u-w/4+6,29,w/2-12,25,0x0c192c,0x294561);
    b(u-w/4+6,56,w/2-12,2,steel);
    for(let i=0;i<4;i++)b(u-w/4+5,76+i*6,w/2-10,3,0x1f2b40);
    b(u+side*(w/4+4),21,2,75,color);
    glow(u+side*(w/4+4),50,10,44,color,.43);
    for(const y of [38,86])bevel(u+side*(w/4-1)-3,y,6,13,navy,steel);
    for(let i=0;i<3;i++)l(u-5+i,53,u+5+i,30,0x79a0b6,.35);
  }
  bevel(left+2,6,w-4,17,0x0b1727,color);
  p.text(label,x,11,color,1,2);
  b(left,109,w,2,color);glow(x,111,w,13,color,.5);
  for(let j=0;j<23;j++)b(left-j*.52,112+j,w+j,1,color,(23-j)*.007);
}

function monitor(p:Pixel,x:number,y:number,w:number,c:number){
  const {b,l,n,bevel}=p;
  bevel(x,y,w,25,0x071224,steel);
  b(x+2,y+3,w-4,18,c,.09);
  for(let j=0;j<3;j++)b(x+4,y+5+3*j,n(w/3)+6,1,c,.82);
  for(let i=0;i<6;i++){
    const u=x+w-6-3*i,h=n(10)+2;
    b(u,y+17-h,2,h,c,.27+i*.09);
  }
  l(x+4,y+18,x+w-4,y+18,c,.37);
  b(x+w-8,y+21,3,1,c);p.glow(x+w/2,y+10,w*.7,20,c,.19);
}

function cylinder(p:Pixel,x:number) {
  const {b,l,bevel,oval,ring,glow}=p;
  // Visible through the vessel: rear pipes, gauge divisions and a drain.
  const y=100;
  oval(x,y+10,28,7,black,.72);
  for(const dx of [-8,7]){
    bevel(x+dx-2,0,5,103,0x233f55,steel);b(x+dx,6,1,91,0x6cabb5);
    for(const v of [7,38,81])b(x+dx-3,v,7,2,0x10192b);
  }
  for(let j=0;j<5;j++)oval(x,y+6-j*2,22,7,[black,0x314959,0x0c223d,0x6a98a2,0x193d52][j]);
  oval(x,y-3,19,6,0x22536a);ring(x,y-3,17,5,ice);oval(x,y-3,7,3,navy);
  b(x-18,21,37,76,0x105578,.6);
  glow(x,61,20,48,cyan,.36);
  for(const side of [-1,1]){
    const u=x+side*18;
    b(u,21,1,76,ice);b(u-side*3,20,2,80,cyan,.77);
    b(u-side*5,21,1,79,0x131b35,.77);
    b(u-side*7,20,3,81,0xc5ffff,.29);
    b(u+side*2,26,1,66,0x577b9b);
    glow(u,58,9,54,cyan,.23);
  }
  for(let i=0;i<12;i++)b(x+5,33+i*5,i%3?2:5,1,ice,.71);
  for(const i of [0,1,2,6])l(x+7+i,29,x-12+i,58,0xb7fff6,.38);
  for(const i of [0,1,4])l(x+8+i,67,x-9+i,91,0xbdfff9,.32);
  b(x-15,31,1,37,white,.58);
  for(const v of [31,87])ring(x,v,17,5,ice,.52);
  for(let j=0;j<5;j++)oval(x,24-j*2,22,7,[ice,0x175678,0x0d2538,0x4a8599,0x0f1a2e][j]);
  oval(x,15,18,5,0x4c7182);oval(x,13,13,4,0x22364d);
  b(x-10,0,21,12,0x29435a);b(x-7,0,3,12,steel);
  bevel(x-8,21,17,8,navy,steel);b(x-4,25,9,2,ice);
  glow(x,30,25,22,cyan,.54);glow(x,98,29,19,cyan,.64);
  b(x-13,105,27,1,ice);b(x-7,107,14,1,cyan);
  const star=x-13;
  b(star-3,39,7,1,white);b(star,34,1,11,white);glow(star,39,7,11,ice,.75);
  for(let i=0;i<63;i++){
    const u=x-14+(x-240)*.0008*i;
    for(const dx of [0,4,24,28])b(u+dx,111+i,2,1,cyan,.18*(1-i/63));
  }
  for(let k=0;k<68;k++){
    const u=x+p.n(43)-22,v=112+p.n(45);
    b(u,v,2+p.n(4),1,cyan,.13*(157-v)/45);
  }
}

function stripe(p:Pixel,x:number,y:number,w:number,c:number) {
  p.b(x,y,w,6,black);
  for(let i=3;i<w-9;i+=11)for(let j=0;j<5;j++)p.l(x+i+j,y+1,x+i+j+4,y+4,c);
}

function sidePassage(p:Pixel,x:number,c:number,left:boolean) {
  const {b,bevel,l,glow}=p;
  bevel(x,118,63,103,navy,steel);bevel(x+4,122,55,95,0x081122,c);
  for(let j=0;j<8;j++)bevel(x+8,123+j*4,47,5,0x30435b,0x698792);
  stripe(p,x+7,153,49,c);b(x+7,159,49,2,c);
  p.text(left?"FILES":"SAMPLES",x+31,168,c);
  const k=left?-1:1;
  b(x+19,188,25,3,c);
  for(let i=0;i<3;i++)for(const dy of [-7,7])l(x+32+11*k,189+i,x+32+k,189+dy+i,c);
  glow(x+31,159,35,31,c,.39);b(x+7,211,49,3,c);
  for(let j=0;j<18;j++)b(x+6+j*.5,214+j,51-j,1,c,.19-j*.01);
}

export function chamber(p:Pixel){
  const {b,bevel,l,glow,oval}=p;
  tiles(p,cyan);
  // Chairman's glass partition. The small machine stays a silhouette until
  // the close-up. No face or occupied tube is painted on this background.
  bevel(1,4,89,105,0x385268,steel);
  p.ramp(6,8,79,93,0x163044,0x3f5052,7);
  for(let j=0;j<9;j++)b(9,18+j*4,73,2,0x253142);
  b(11,60,71,34,0x322633);b(10,60,71,3,0x965b3d);
  bevel(30,41,26,35,0x151427,0x563c42);
  oval(43,82,17,5,black);b(42,76,2,17,black);b(32,93,23,2,black);
  bevel(30,61,26,15,0x383243,steel);
  for(const x of [37,49])oval(x,68,4,4,black);
  b(6,8,79,93,0x136896,.29);
  for(const i of [0,1,4,5,29])l(48+i,11,9+i,99,ice,.22);
  b(62,9,4,93,0x0d2237);b(68,8,6,94,0x0a1625);
  bevel(22,12,44,14,navy,0x78bcce);p.text("CEO",44,16,ice,1,3);
  door(p,240,80,"EXIT",0xff6759);
  for(const x of [114,162,318,366])cylinder(p,x);
  bevel(391,1,89,111,0x1a2d43,steel);
  for(let j=0;j<4;j++)b(396,8+j*3,79,1,0x597791);
  for(const x of [401,457]){
    oval(x+5,31,8,8,black);for(let i=0;i<5;i++)b(x,25+i*3,10,1,steel);
  }
  p.text("B1",434,24,ice,2);
  monitor(p,397,44,75,cyan);
  for(let j=0;j<2;j++)monitor(p,396+j*39,72,38,j?0x8494ac:0x3cd8a7);
  sidePassage(p,5,amber,true);sidePassage(p,412,cyan,false);
  // One continuous guide track allows the restraints to line up with any party size.
  glow(180,122,57,39,cyan,.13);glow(320,122,61,42,cyan,.15);
  for(const y of [164,185]){
    b(81,y,318,4,black);b(81,y+1,318,1,0x647e91);
    for(let x=84;x<398;x+=12)b(x,y+2,4,1,0x3e8898);
  }
  for(let x=85;x<389;x+=17)b(x,171,2,12,0x172735,.41);
  glow(240,176,165,26,0x2ca0c0,.13);
  for(let x=116;x<390;x+=19)b(x,216,10,2,x<214?amber:x>265?cyan:0xc64f4c,.65);
}

function shelf(p:Pixel,x:number){
  const {b,bevel}=p;
  bevel(x,1,87,104,0x181829,steel);
  for(let i=0;i<3;i++){
    const y=30+i*32;
    for(const j of [0,1]){
      const u=x+4+40*j;
      bevel(u,y-20,38,22,p.pick([0xa8754a,0x876143,0x867168]),0xd2ae74);
      bevel(u-1,y-22,40,5,0xae8e60,white);
      b(u+8,y-13,22,9,0xe0c089);b(u+10,y-11,16,1,0x65443e);b(u+11,y-9,9,1,0x785047);
      b(u+27,y-8,2,3,0x9e292a);
    }
    bevel(x,y+2,87,6,0x543739,steel);
  }
}

export function evidence(p:Pixel){
  const {b,bevel,n,l,glow}=p;
  tiles(p,amber);
  for(const x of [0,88,272])shelf(p,x);
  door(p,224,76,"FILES",amber);
  for(const x of [4,410])for(let j=0;j<2;j++)cabinet(p,x+j*33,206,5,j*3);
  // A heavy cabinet lying across the remittance ledgers. Papers on the floor
  // have no readable names and make no claim about what the team recovers.
  p.shadow(87,83,111,40);
  for(let i=0;i<7;i++)sheet(p,96+n(57),107+n(11),i%2===0);
  for(let j=0;j<108;j++){
    const y=74+Math.floor(j*.123);
    b(88+j,y,1,35,0x303b4d);b(88+j,y,1,8,0x66748a);
    b(88+j,y+31,1,4,0x1a2134);b(88+j,y+9,1,1,black);
    if(j%22===0)b(88+j,y,2,33,black);
    if(j%22>7&&j%22<15){b(88+j,y+15,1,5,0xffcc7e);b(88+j,y+23,1,3,black);}
  }
  for(let i=0;i<4;i++)sheet(p,172+n(29),114+n(7));
  for(let j=0;j<31;j++)b(92,109+j,Math.max(0,102-j*2),1,black,.17*(1-j/31));
  bevel(361,4,119,90,0x343a4a,steel);monitor(p,383,9,75,amber);
  for(let j=0;j<4;j++)b(370,41+j*8,101,2,black);
  p.shadow(313,83,75,41);
  bevel(309,79,82,46,0x384656,steel);bevel(305,65,90,27,0x5f7283,0x8fa7af);
  bevel(315,71,70,14,black,steel);
  for(let x=318;x<383;x+=4)b(x,74,2,8,steel);
  for(let j=0;j<22;j++)b(335-j*.45,56+j,33,1,j%4===0?0xb0815f:0xe1c891);
  b(328,73,31,2,0x884538);
  stripe(p,313,94,74,amber);bevel(319,102,63,18,navy,black);
  for(let i=0;i<54;i++){
    const x=322+n(55),y=106+n(10);l(x,y,x+p.n(4),y+3,0xcaa579);
  }
  for(let i=0;i<71;i++){
    const x=300+n(102),y=123+n(24);l(x,y,x+n(4),y+n(3),i%2?0xbc947a:0xebcd96,.64);
  }
  folders(p,37,109,7);
  glow(135,110,77,49,amber,.43);glow(339,109,77,51,0xe86525,.29);
  p.text("B1",240,212,0x896844,2);
}

function track(p:Pixel,y:number) {
  const {b,bevel,oval}=p;
  bevel(-2,y-13,388,37,0x22314a,steel);
  for(let j=0;j<63;j++){
    const x=6*j;
    bevel(x,y-11,6,26,0x415e72,0xb8d2e0);
  }
  for(const v of [-14,14])bevel(0,y+v,382,6,0x1c2d3d,0x75b4ba);
  for(let i=0;i<7;i++){
    const x=22+i*54;
    oval(x,y+5,23,10,navy);oval(x,y+2,23,10,0x758695);
    oval(x,y,23,10,0xd7f7fa);oval(x,y,21,9,0x577285);
    oval(x,y-1,18,7,0x89a5b2);
    b(x-9,y,18,2,0xc6d5d5);b(x-5,y+12,10,3,white);
  }
}

export function samples(p:Pixel) {
  const {b,bevel,l,glow}=p;
  tiles(p,cyan);
  for(let x=0;x<390;x+=64) {
    bevel(x,-1,65,106,0x20384a,steel);
    for(const u of [x+9,x+40]){
      bevel(u,0,13,94,0x45596f,steel);
      b(u+4,0,2,92,0x97bac5);
    }
  }
  // Two banks of trays feeding a return pulley. Carried gear is a live prop.
  track(p,39);track(p,95);
  for(const x of [47,216,368]){
    bevel(x,1,10,121,0x2d485e,0x89b1c1);b(x+4,7,2,108,0x8ab3c6);
  }
  bevel(3,2,374,15,0x264c5c,0x8aaeb7);
  b(5,14,368,2,ice);glow(211,20,165,23,cyan,.47);
  for(const x of [112,253])monitor(p,x,53,48,cyan);
  bevel(389,-2,91,120,0x1a3343,steel);
  p.text("SAMPLES",434,9,ice,1,3);
  for(let j=0;j<9;j++)b(396,27+5*j,78,2,black);
  for(let j=0;j<4;j++)b(396,82+6*j,78,3,steel);
  for(let j=0;j<4;j++)cabinet(p,3+(j%2)*34,161+67*Math.floor(j/2),3,0);
  // Broken cage. The gap remains empty until something actually moves.
  p.shadow(405,128,69,72);bevel(402,125,74,74,navy,steel);
  b(406,130,65,64,black);
  for(let j=0;j<9;j++){
    const x=410+j*7;
    if(j===3||j===4||j===5){
      l(x,130,x+3,141,steel);l(x+1,130,x+4,141,steel);
      l(x,192,x-9,184,steel);l(x+1,192,x-8,184,steel);
    }else b(x,130,2,62,steel);
  }
  bevel(401,120,76,10,0x1c2c41,steel);stripe(p,405,121,70,gold);
  for(const x of [92,162,232,302]){
    for(let j=0;j<3;j++)for(const dy of [-6,6])l(x+j,212,x+10+j,212+dy,0x4b9aaf);
  }
  for(let i=0;i<230;i++){
    const x=p.n(361),y=122+p.n(38);
    b(x,y,1+p.n(9),1,ice,.15*(160-y)/38);
  }
  for(const x of [114,220,329])glow(x,122,61,54,cyan,.24);
  glow(433,158,65,64,0x285176,.31);
}
