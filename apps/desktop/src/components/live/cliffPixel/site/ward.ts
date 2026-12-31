import { Site, ink, shade, mint, mist, steel, brass, bone, red, paper, door, sign, book } from "./paint";

function bed(p:Site,x:number,y:number,index:number) {
  const {b,bevel,l,n,oval}=p;
  const left=index<4,u=x-49,head=left?u+5:u+67,foot=left?x+46:x-47;
  p.shadow(u,y-12,99,39);
  for(const dx of [-44,44]){
    bevel(x+dx,y+14,4,15,steel,mist);oval(x+dx+1,y+29,4,3,ink);b(x+dx,y+28,3,2,steel);
  }
  bevel(u,y-16,100,39,0x789a94,bone);
  bevel(u+2,y-16,95,34,0xb5cac0,0xe1f1dc);
  bevel(head,y-13,27,27,0xb6c9bf,0xf7fff1,0x678889);
  b(head+2,y-11,23,21,0xdce6d5);oval(head+11,y,8,6,0xabc4b9);
  for(let i=0;i<4;i++)l(head+7+i*4,y+9,head+5+i*5,y+12,0x8aaca2);
  const a=left?u+34:u+3;
  p.ramp(a,y-16,62,34,0xd5e7db,0x9cb7b2);
  for(let j=0;j<14;j++){
    const dx=a+n(58);
    l(dx,y-14,dx+3,y-3+n(19),j%2?0xf2f4d5:steel,.19);
  }
  b(a+(left?0:55),y-16,7,34,0xe7f3e1);
  for(const v of [-11,10])b(a,y+v,62,1,0x729899,.52);
  b(u+2,y+17,95,3,0x627d80);
  for(const k of [-49,47]){
    bevel(x+k,y-22,4,46,steel,0xd5e3d5);
    b(x+k+1,y-18,1,36,0x98b9bc);
  }
  b(u,y+20,99,3,0x3d5355);b(u,y+20,99,1,0xc2d7c9);
  for(const k of [0,21,41,62,83])b(u+8+k,y+12,2,9,0x52777d);
  bevel(u+3,y+10,93,4,0x72948c,0xe2f4da,0x456566);
  // Only the number and three strokes appear on the blank admission card.
  const tag=left?u+7:u+65;
  bevel(tag,y-29,28,14,0x316464,0x8eb1a4);
  b(tag+1,y-28,26,12,0xe1ebcf);p.text(String(index),tag+6,y-25,0x193741);
  for(let i=0;i<3;i++)b(tag+11,y-26+i*3,12,1,0x748882);
  b(foot,y-12,2,21,0xb5d0c9);
}

export function ward(p:Site){
  const {b,bevel,l,glow,oval}=p;
  p.floor(80,0x688785,34,17,true);p.wall(80,0xc4cec2,0x568b7a);
  for(let j=0;j<2;j++){
    const x=134+j*207;
    b(x,87,2,163,0xa2b2a0,.52);b(x+4,87,1,163,0x1f4d52,.68);
  }
  for(let j=0;j<3;j++)p.spill(197+43*j,85,39,134,p.day?0xe7ecd3:0xadcfc7,p.day?.4:.12,-.23);
  door(p,143,84,53,true);
  bevel(125,6,36,14,0x144d53,0xadc8b5);p.text("501",143,10,bone,1,3);
  p.window(188,12,122,54,1);
  // Closed accordion pleats. Only the distant courtyard light is in the gap.
  for(let i=0;i<2;i++){
    const x=i?252:185;
    for(let j=0;j<60;j++){
      const dx=j%12;
      const c=[0x264d52,0x316666,0x408378,0x61988b,0x7db1a0,0x528a82][Math.floor(dx/2)];
      b(x+j,10,1,50+Math.round(Math.cos(j*.53)*2),c);
    }
  }
  b(249,34,1,32,ink);
  if(!p.out){b(247,31,4,4,0xf3edb5);glow(249,33,9,11,0xf5bf6e,.5);}
  bevel(177,5,143,5,0x254549,mist);
  b(183,68,132,2,0x8aaea1);b(183,70,132,2,0x29464b);
  b(276,56,10,11,0x9ce3d5,.4);b(277,61,9,6,0x6d9fac);
  for(const x of [276,286])b(x,56,1,12,bone);
  b(276,56,11,1,bone);b(277,61,8,1,0xe0eee8);
  // IV at the window. The date and the moving drop belong to the close-up.
  oval(338,100,14,4,ink,.57);b(337,19,3,79,steel);b(337,19,1,79,bone);
  b(327,18,23,2,shade);b(328,17,20,1,mist);
  for(const i of [-1,1])l(338,92,338+i*10,100,steel);
  bevel(331,23,15,22,0x9cbec2,bone,0x3b6772);b(333,35,11,8,0x4d91a2);
  b(334,26,8,6,0xe1ddaf);b(335,28,6,1,red);b(337,44,3,5,mist);
  l(339,49,350,82,mist);l(350,82,365,88,mist);
  for(let i=0;i<6;i++)bed(p,i<3?65:415,98+(i%3)*60,i+1);
  for(const x of [12,370]){
    bevel(x,23,94,23,0x587571,0xcadbc6);
    for(let i=0;i<3;i++) {
      bevel(x+7+i*29,28,20,12,0x9cae99,0xd0d7c4);
      oval(x+13+i*29,34,3,3,i===1?0x8d3937:0x355355);
      b(x+18+i*29,32,4,5,0x42615e);
    }
  }
  p.tube(60,8,76);p.tube(420,8,76);
  if(!p.out)glow(224,106,192,148,0x95faca,p.day?.19:.13);
}

export function fireCase(p:Site,x:number,y:number) {
  const {b,l,bevel}=p;
  bevel(x-22,y-29,45,59,0x752e32,0xd48463);
  bevel(x-18,y-24,37,43,0x271f2a,0xbe5544);
  for(let i=0;i<3;i++)l(x-12+i,y+13,x+4+i,y-15,0xc08442);
  for(let j=0;j<9;j++)b(x-4,y-18+j,17-j*.39,1,j<2?0xe2ddbf:0x789398);
  b(x-8,y+23,17,2,bone);
  for(const k of [-1,1]){
    l(x+3,y-1,x+k*15,y-11,0x8caeab);l(x+k*7,y-5,x+k*14,y+8,steel);
  }
}

function chartCart(p:Site,x:number,y:number){
  const {b,bevel,oval}=p;
  p.shadow(x-26,y-22,53,22);
  for(const u of [x-20,x+20]){
    b(u,y-46,3,45,steel);oval(u+1,y,4,3,ink);
  }
  bevel(x-24,y-42,49,32,0x416863,mist);
  for(let j=0;j<3;j++){
    bevel(x-21,y-39+j*9,43,9,0x819995,0xb5c9b6);b(x-6,y-36+j*9,13,2,0x3f5455);
  }
  bevel(x-28,y-50,57,10,0x69938d,mist);
  b(x-28,y-53,57,2,steel);b(x-11,y-48,27,5,0xc8c5a3);
}

function deskLamp(p:Site,x:number,y:number) {
  const {b,l,oval,glow}=p;
  oval(x-5,y,11,3,shade);l(x-6,y-1,x-13,y-21,ink);l(x-13,y-21,x+2,y-29,ink);
  l(x-4,y-1,x-11,y-21,steel);l(x-11,y-21,x+4,y-29,mist);
  for(let i=0;i<10;i++)b(x+2-i,y-31+i,7+2*i,1,i<3?0x163f3b:0x397f62);
  b(x-8,y-21,26,2,p.out?steel:0xffeca8);
  if(!p.out){
    for(let i=0;i<22;i++)b(x-9-i*.58,y-19+i,26+i*1.4,1,0xffd67d,.26);
    glow(x+5,y-18,41,34,0xffbd46,.77);glow(x+9,y+1,49,14,0xffa43b,.68);
  }
}

export function corridor(p:Site){
  const {b,l,bevel}=p;
  p.floor(106,0x778a84,28,15,true);p.wall(106);
  for(let j=0;j<6;j++)b(j*80,108,80,162,0x050c1d,.058*j);
  for(let i=0;i<2;i++)b(0,131+i*85,480,2,0x8a9d92,.56);
  door(p,48,108,56,true);bevel(33,9,30,12,0x1e4946,bone);p.text("501",48,12,bone);
  bevel(89,12,88,99,0x31585d,steel);b(94,19,78,68,0x1b313d);
  for(let j=0;j<3;j++){
    b(95,21+j*12,76,3,steel);for(let i=0;i<9;i++)b(97+8*i,25+j*12,6,7,0x496361);
  }
  sign(p,133,11,"护士站");
  bevel(81,83,102,31,0x244743,mist);bevel(78,75,109,13,0x81a59b,bone);
  book(p,144,81,12);deskLamp(p,106,81);
  bevel(194,7,86,103,0x323d48,0x82988e);
  for(let i=0;i<2;i++)p.ramp(201+i*37,20,36,89,0x637885,0x253b49);
  bevel(222,10,30,9,ink,steel);
  for(const y of [32,56,82])paper(p,231,y,17,20,0xb4ae90);
  for(const [y,dy] of [[32,-10],[54,13],[86,-12]]){
    for(let j=0;j<9;j++)l(192,y+j,282,y+j+dy,j===0?0xe2b481:j===8?0x452b29:0x966246);
    for(const i of [195,202,271,278]){const v=y+4+dy*(i-192)/90;b(i,v,2,2,ink);b(i,v,1,1,whiteTip);}
  }
  bevel(284,55,24,21,0x9ba79b,mist);
  for(let i=0;i<3;i++){b(287+7*i,58,5,14,shade);b(287+7*i,66,5,6,bone);}
  p.window(316,17,90,81,2);p.spill(361,107,88,118,p.day?bone:0x5398bc,p.day?.52:.22,-.41);
  fireCase(p,445,58);chartCart(p,43,166);
  for(let j=0;j<8;j++)bevel(408+j*2,119+11*j,82-j*2,12,0x273843,steel);
  b(405,111,4,101,shade);sign(p,440,100,"楼梯");
  p.tube(54,1,77);p.tube(122,1,40);p.tube(360,2,74);
  if(!p.out)p.glow(83,173,134,75,mint,.18);
}
const whiteTip=0xddece0;

export function station(p:Site) {
  const {b,bevel,oval,l}=p;
  p.floor(108,0x415d62,32,16,true);p.wall(106,0x758682,0x28625f);
  for(let x=0;x<480;x+=79){
    bevel(x,-3,79,94,0x425f60,mist);
    for(let j=0;j<3;j++){
      const y=12+j*25;
      b(x+4,y,71,23,shade);
      for(let k=0;k<10;k++){
        const u=x+6+7*k,h=13+p.n(8);
        b(u,y+22-h,5,h,p.pick([0x527e79,0x718a80,0x9a896a,0x41696e]));
        b(u,y+25-h,5,4,0xc4bea5);b(u+2,y+19,2,2,shade);
      }
    }
  }
  sign(p,230,4,"护士站");
  bevel(87,78,300,52,0x27534f,0x8faba2);
  for(let j=0;j<3;j++)bevel(125+j*83,108,82,20,0x426964,0x819e8d);
  bevel(78,84,318,28,0x719890,0xc8dbc7);
  bevel(287,112,79,17,0x557c71,ink);b(308,118,24,3,shade);
  for(let j=0;j<3;j++)paper(p,303+j*3,87-j*2);
  bevel(340,63,35,24,0x132834,0x5b7674);b(343,66,29,17,ink);
  book(p,220,98,22);
  for(let j=0;j<6;j++)b(241,90+3*j,2,2,0x896e53);
  l(254,92,263,105,ink);deskLamp(p,128,89);
  p.tube(62,4,88);p.tube(407,4,70,false);
  chartCart(p,37,196);
  for(let i=0;i<6;i++)oval(435+p.n(28)-14,191+p.n(12),10+p.n(12),2,0x628e98,.37);
  for(let i=0;i<3;i++)l(418+i,98,436+i,181,brass);
  for(let j=0;j<24;j++)l(436,180,417+p.n(39),185+p.n(9),j%3?steel:mist);
  for(let j=0;j<22;j++)b(185+p.n(115),134+p.n(29),9+p.n(15),1,mint,.09);
}
