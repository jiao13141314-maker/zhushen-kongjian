import { Pixel, black, navy, steel, white, ice, gold } from "./pixel";
import { plant } from "./props";

function house(p:Pixel) {
  const {b,bevel}=p;
  p.ramp(0,0,480,270,0x181930,0x0b1025);
  for(let j=0;j<12;j++){
    const x=j*40;
    bevel(x,-4,41,96,0x252640,0x474e66);
    p.frame(x+4,2,33,54,0x494454);p.frame(x+4,61,33,24,0x434154);
    b(x+5,3,31,1,black);
  }
  bevel(-2,55,484,6,0x322436,0x574350);
  bevel(-2,87,484,9,0x291f31,0x785644);
  for(let x=0;x<480;x+=40)for(let y=96;y<270;y+=20){
    bevel(x,y,41,21,p.pick([0x20263e,0x262c47,0x1d253c]),0x343c56,0x10172b);
    for(let i=0;i<4;i++)b(x+2+p.n(26),y+3+p.n(15),6+p.n(7),1,steel,.13);
  }
}

function nightWindow(p:Pixel,x:number,y:number,w:number) {
  const {b,l,n,bevel}=p;
  bevel(x,y,w,75,0x0e1224,steel);
  p.ramp(x+4,y+4,w-8,67,0x162240,0x406482);
  p.dust(x+6,y+6,w-16,43,27,ice,.54);
  p.oval(x+w*.31,y+21,8,8,0xade1ff);
  p.glow(x+w*.31,y+21,24,24,0x5894ce,.6);
  for(let u=x+4;u<x+w-4;u++){
    const v=45+Math.round(6*Math.sin(u*.14)-Math.cos(u*.23)*4)-n(4);
    b(u,y+v,1,71-v,0x0b1a2c);
  }
  for(let u=x+13;u<x+w-17;u+=21)l(u,y+54,u+12,y+24,0x6f9db3,.38);
  bevel(x-3,y+71,w+6,7,0x363452,0x8496ae);
  b(x+4,y+32,w-8,3,navy);b(x+4,y+33,w-8,1,0x486682);
  bevel(x+w/2-2,y+2,5,70,navy,steel);
  // The catch visibly spans the two leaves on the inside.
  bevel(x+w/2-9,y+48,19,7,0x785741,white);
  b(x+w/2-6,y+50,14,2,0xd2ad73);
  for(const side of [-1,1])for(let i=0;i<94;i++){
    const u=side<0?x-5:x+w+5;
    const a=Math.floor(17-11*Math.sin(i/41));
    b(u+(side<0?0:-a),y+i,a,1,0x4c304a);
    for(let j=0;j<3;j++)b(u-side*(j*3+3),y+i,2,1,j%2?0x623952:0x271e36);
    b(u-side*a,y+i,1,1,0x837298);
  }
}

function eye(p:Pixel,x:number,y:number){
  p.bevel(x-5,y-4,11,9,0x404a61,0x78879c);
  p.oval(x,y,3,3,black);p.oval(x,y,2,2,0x133655);
  p.b(x-1,y-1,1,1,0xc0dbef);
}

export function entry(p:Pixel) {
  const {b,l,bevel,oval}=p;
  house(p);
  nightWindow(p,9,3,67);
  // Pool of moonlight leading from the window to the entrance.
  for(let i=0;i<147;i++){
    for(let j=0;j<2;j++)b(17+j*29+i*.72,96+i,26,1,0x66c6f6,.25*(1-i/148));
  }
  b(160,102,160,168,0x381d36);
  for(let j=0;j<3;j++)p.frame(164+4*j,106+4*j,152-8*j,182,0xa06750,.62);
  for(let j=0;j<8;j++)for(let i=0;i<6;i++){
    const x=190+i*20,y=128+j*19;
    l(x-10,y,x,y-9,0x653047,.66);l(x,y-9,x+10,y,0x653047,.66);
    l(x+10,y,x,y+9,0x653047,.66);l(x,y+9,x-10,y,0x653047,.66);
    b(x-1,y,3,2,0x8c4845);
  }
  // Inset steel door, undamaged bolt, two banks of optical sensors.
  bevel(156,-3,169,108,0x31425b,steel);
  bevel(162,2,157,102,navy,0x658197);
  bevel(178,6,125,95,0x293953,0x91afc4);
  for(const x of [182,244]){
    bevel(x,10,55,86,0x19263e,steel);
    p.frame(x+4,15,47,76,0x3b4e69);
    for(const y of [21,51,84])for(const dx of [9,45])oval(x+dx,y,1,1,0x8394a1);
    bevel(x+15,28,25,47,0x2b3a4d,0x536681);
  }
  for(const x of [170,310])for(let j=0;j<6;j++)eye(p,x,13+j*15);
  for(const x of [186,287])for(const y of [20,79])bevel(x,y,8,11,steel,0x8799b4);
  p.ring(211,53,14,14,steel);p.ring(211,53,13,13,0x788594);
  oval(211,53,4,4,steel);
  for(let i=0;i<6;i++)l(211,53,211+Math.cos(i*1.047)*13,53+Math.sin(i*1.047)*13,0x9aaab0);
  bevel(230,55,23,8,steel,0xc2ced1);b(247,57,3,4,black);
  bevel(326,48,14,21,navy,steel);bevel(329,52,8,12,0x6f7388,0x94959c);
  b(182,98,117,2,0x100c1b);
  for(let j=0;j<32;j++)b(207+p.n(64),100+p.n(6),p.n(8)+2,1,0x571f35,.69);
  // Sign-in book by the left jamb, with the entry itself unreadable at this scale.
  p.shadow(88,91,65,32);bevel(87,90,66,31,0x40283a,0x724955);
  for(const x of [91,142])bevel(x,105,6,21,0x392536,0x835145);
  bevel(84,84,72,23,0x70423e,0xa97a58);
  for(const x of [98,117]){
    bevel(x,87,20,16,0xc4a77f,0xd7b893);
    for(let i=0;i<5;i++)b(x+3,89+i*2,12,1,0x655451);
  }
  l(141,100,146,89,black);b(141,100,2,2,gold);
  // Flight of stairs rises out of frame on the right.
  b(348,0,132,115,black);
  for(let i=0;i<12;i++){
    const x=375-i*2,y=7+i*9;
    bevel(x,y,79+i*3,10,0x312338,0x735047);
    b(x+2,y+2,74+i*3,3,0x684544);b(x+23,y+1,33+i*2,8,0x512037);
    b(x+23,y+1,33+i*2,2,0x914952);
  }
  for(const side of [0,1]){
    for(let i=0;i<6;i++)bevel((side?453+i*2:369-i*4),i*18,5,26,0x362635,0x775149);
    for(let i=0;i<6;i++)l((side?452:373)+i,0,(side?465:349)+i,100,i===2?0xa06b49:0x64393b);
    bevel(side?460:344,90,13,31,0x532e34,0xa76e46);
    oval(side?466:350,89,7,6,0x957151);
  }
  plant(p,57,132,true);plant(p,438,221,true);
  for(let y=0;y<36;y++)b(0,234+y,480,1,black,y*.019);
}

export function bedroom(p:Pixel) {
  const {b,bevel,oval,ring,l}=p;
  house(p);
  nightWindow(p,19,3,107);
  for(let k=0;k<140;k++){
    for(let j=0;j<2;j++)b(26+j*48+k*.52,96+k,44,1,0x66b6ed,.23*(1-k/140));
  }
  b(111,93,253,126,0x31253e);
  for(let j=0;j<4;j++)p.frame(113+j*4,95+j*4,249-j*8,122-j*8,j%2?0x604354:0x82614a);
  for(let i=0;i<37;i++)for(const y of [90,219])b(115+i*7,y,3,4,0x644456);
  for(let i=0;i<30;i++){
    const u=121+i*8;
    b(u,103,4,3,0xb48560,.59);b(u,206,4,3,0xb48560,.59);
  }
  for(const side of [-1,1])for(const d of [-1,1]){
    const x=237+side*104,y=155+d*41;
    l(x,y,x-26*side,y,0xa37060);l(x,y,x,y-26*d,0xa37060);
    for(let i=0;i<3;i++)l(x-4*side,y-d*(13+i),x-side*(13+i),y-4*d,0x84504f);
  }
  for(const r of [30,34,59])p.ring(237,158,r,Math.round(r*.46),0x534156);
  p.dust(128,110,218,97,1125,steel,.083);
  p.shadow(150,53,180,74);
  bevel(149,19,182,95,0x3e2435,0xb48260);
  bevel(153,22,174,36,0x573046,0x855052);
  for(let j=0;j<2;j++)for(let i=0;i<10;i++){
    const x=160+i*16+j*8,y=30+j*13;
    b(x,y,2,2,black);l(x-6,y-5,x,y,0x78444e);l(x,y,x+6,y-5,0x78444e);
  }
  bevel(150,49,180,74,0x423450,steel);
  bevel(153,47,174,70,0x8994aa,0xb3c2ce);
  for(const x of [161,246]){
    bevel(x,45,70,27,0x737d99,0xced6d7);
    b(x+4,47,62,18,0xb3b7c5);b(x+2,53,4,6,0x9198ae);
    for(let j=0;j<7;j++)l(x+6+j*8,66,x+3+j*8,62-p.n(4),0x9198ae);
  }
  // The bedspread stays unoccupied. The scene controls the reveal.
  p.ramp(151,69,178,49,0x674258,0x322139,7);
  for(let i=0;i<36;i++){
    const x=153+i*5;
    b(x,75,3,41,p.n(2)?0x905566:0x34243d,.27);
    b(x,109,4,2,0xa67255);
  }
  for(let j=0;j<6;j++){
    const y=78+j*6;
    l(166,y,180+j*9,y+6,0xd3967d,.22);l(312,y,298-j*9,y+6,0xd3967d,.23);
  }
  b(151,67,178,11,0x6f7896);b(151,67,178,3,0xc1c3cb);
  for(const x of [150,320])bevel(x,99,11,27,0x3e2432,gold);
  bevel(147,112,186,14,0x442536,0x956247);
  for(const x of [99,337]){
    bevel(x,82,44,37,0x3a2436,0xb27853);bevel(x-2,77,48,19,0x694043,0xa67354);
    b(x+13,104,17,3,0x976d4b);
  }
  oval(121,87,10,4,black);b(119,57,4,30,0x835742);
  for(let i=0;i<18;i++)b(111-i/3,46+i,20+2*i/3,1,i%6?0x726078:0x61536c);
  b(105,63,32,2,0x372335);
  // Turntable, stylus and sleeve.
  bevel(335,72,46,22,0x25263e,steel);oval(353,82,13,9,black);
  ring(353,82,10,6,0x38415f);oval(353,82,4,3,gold);
  l(374,76,361,84,0xc2c4ac);b(372,74,5,4,steel);
  bevel(346,51,26,21,0x714048,gold);ring(359,61,8,8,0xae744f);
  bevel(392,1,81,121,0x422839,0x694541);
  for(const x of [396,433]) {
    bevel(x,5,37,110,0x39243b,0x86534d);p.frame(x+4,10,29,98,0x67414a);
  }
  for(const x of [427,438])b(x,54,2,17,0xae7754);
  plant(p,438,171,true);
  for(const x of [2,405]){
    bevel(x,207,72,41,0x38223a,0x785052);
    bevel(x+2,195,68,34,0x502239,0x864e57);
    bevel(x+2,220,68,21,0x45293e,0x744050);
    for(const u of [x+4,x+58])bevel(u,201,10,35,0x542940,0x72435a);
    for(let j=0;j<4;j++)b(x+17+j*12,205,2,2,0x22182c);
    b(x+35,221,1,19,black);b(x+5,245,61,4,black,.58);
  }
  p.glow(79,65,84,80,0x4e8cde,.26);
  b(0,0,480,19,black,.56);b(0,0,480,4,0x39405a);
}

export function garage(p:Pixel){
  const {b,bevel,l,n}=p;
  p.ramp(0,0,480,270,0x101833,0x2d2e3d);
  for(let y=103;y<270;y+=40)for(let x=0;x<480;x+=60){
    p.frame(x,y,60,40,0x15182a,.63);b(x+1,y+1,58,1,steel,.27);
  }
  p.dust(0,113,480,157,2024,black,.43);
  for(const x of [98,374])b(x,114,3,124,0xb08345);
  for(const x of [108,347])for(let j=0;j<12;j++)l(x+j,220,x+j+13,230,0xa9743a,.67);
  for(let j=0;j<44;j++){
    const x=132+n(34),y=182+n(12);
    b(x,y,3+n(8),1+n(3),black,.31);
    if(j%6===0)b(x,y,4,1,0x35516b);
  }
  for(const y of [145,191])for(let j=0;j<6;j++)b(0,y+4*j,480,2,black,.17);
  // The clinic is across the back lane, beyond the iron gates.
  p.ramp(127,0,234,103,0x151834,0x475572);
  for(let x=131;x<358;x+=33){
    const y=15+n(18);
    bevel(x,y,34,51,0x242c46,steel);
    for(let j=0;j<3;j++)for(let i=0;i<3;i++)b(x+4+j*10,y+4+10*i,6,6,pickPane());
  }
  function pickPane(){return p.pick([0x15263c,0x405984,0x985c57,0xe0b678]);}
  bevel(259,9,79,60,0x34506a,0x92aabc);
  bevel(262,13,72,18,0x164350,ice);p.text("CLINIC",306,18,ice);
  b(271,16,4,12,white);b(267,20,12,4,white);
  p.glow(273,22,20,23,0x0effcf,.54);
  for(const x of [269,298])bevel(x,34,27,35,0x78b6c1,ice);
  b(130,68,228,4,steel);b(154,83,197,2,0x617189);
  for(const x of [141,296]){
    for(let j=0;j<7;j++){
      const u=x+j*8;
      b(u,37,3,74,black);b(u,37,1,74,steel);
      for(let k=0;k<5;k++)b(u+1-k/2,32+k,k+1,1,black);
    }
    for(const y of [41,87,104])bevel(x,y,53,4,navy,steel);
  }
  for(const x of [0,347]){
    b(x,0,133,111,0x303046);
    for(let j=0;j<14;j++)for(let i=0;i<7;i++)
      b(x+i*19,j*8,18,7,n(2)?0x483444:0x402e42);
  }
  for(const x of [127,340])bevel(x,-2,14,117,0x39435c,steel);
  bevel(0,-2,480,12,navy,steel);
  bevel(12,16,105,66,0x4a3f4c,steel);
  for(let x=17;x<113;x+=6)for(let y=20;y<78;y+=6)b(x,y,1,1,black);
  for(let j=0;j<7;j++){
    const x=22+j*13,y=28+n(9);
    b(x,y,3,23,0x79949e);b(x-2,y,7,5,0x91a3a6);b(x,y,3,3,black);
    b(x-1,y+14,5,12,j%2?0x9f363f:0xc27639);
  }
  bevel(5,73,114,45,0x43283b,steel);bevel(2,70,121,11,0x95634c,0xc99c60);
  for(let i=0;i<3;i++){bevel(8,82+i*11,61,12,0x87303a,0xc5593b);b(22,86+i*11,35,2,steel);}
  for(let i=0;i<5;i++)bevel(78+7*i,55,7,18,i%2?steel:0xb24637,0xae9662);
  bevel(369,23,66,90,0x253145,steel);bevel(374,28,56,82,0x363e52,steel);
  for(let j=0;j<4;j++)b(383,41+j*4,38,2,black);
  b(381,79,12,3,0xb8a178);
  for(const x of [31,442]){
    for(let i=0;i<4;i++){
      const y=179-i*11;
      bevel(x-23,y,47,12,0x19192b,steel);
      for(let j=0;j<8;j++)l(x-21+j*6,y+3,x-18+j*6,y+8,black);
    }
    p.oval(x,146,23,9,0x35405a);p.oval(x,146,13,6,black);
  }
  for(let x=0;x<480;x+=8)bevel(x,242,9,17,navy,steel);
  for(const y of [241,250,258])b(0,y,480,1,black);
  p.glow(246,102,113,69,0x6fbfeb,.31);
}
