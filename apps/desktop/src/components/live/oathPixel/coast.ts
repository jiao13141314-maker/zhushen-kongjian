import {Pixel, black, navy, gold, ice, white, rust, steel, blend} from "./city/pixel"

const teal=0x37657c, dim=0x101427, mist=0x658393, iron=0x2a354a, blue=0x5bcbd1
const red=0xfc664e, cream=0xe4bb86, lamp=0xffab5c, wood=0x895044

function harbourSky(p:Pixel,night:boolean,horizon=72){
  const {b,n,l,glow}=p
  p.ramp(0,0,480,horizon,night?0x10132d:navy,night?0x654467:0x9b4d55,22)
  for(let i=0;i<72;i++) b(n(480),n(45),1,1,white,n(5)/7)
  p.oval(327,29,14,14,0xffcb8b);p.glow(327,29,50,41,red,.44)
  for(let i=0;i<35;i++){
    const x=n(480),y=n(44),w=10+n(70)
    b(x,y,w,1+n(3),navy,.45);b(x+7,y+2,w*.4,1,rust,.52)
  }
  for(let layer=0;layer<2;layer++){
    for(let x=-5;x<480;){
      const w=6+n(17), y=horizon-4-n(17)-n(19-layer*9), c=layer?0x171e34:0x393451
      b(x,y,w,horizon-y,c); b(x+1,y-2,w*.6,2,c)
      if(n(4)===1){b(x+2,y-8,1,9,c);b(x+2,y-8,1,1,red)}
      for(let i=2;i<w-2;i+=4)for(let j=y+2;j<horizon-2;j+=4){
        if(n(4)!==1)b(x+i,j,2,1,p.pick([0x6e7196,0x7692af,0xde8a68,cream]),.48+n(5)*.08)
      }
      x+=w+1
    }
  }
  for(let j=0;j<60;j++)b(n(480),horizon-2,1+n(4),1,p.pick([gold,white,red]))
  for(const x of [26,79,380,423]){
    const y=horizon-35-n(19)
    b(x-3,y,6,horizon-y,dim);l(x-2,y,x-2,horizon,steel)
    for(let i=0;i<6;i++)l(x-13+i,y+13,x-5+i,horizon,dim)
    b(x-29,y+8,80,4,dim);b(x-24,y+7,72,1,rust)
    l(x-23,y+8,x,y-7,dim);l(x,y-7,x+46,y+8,dim);b(x-1,y-7,2,9,dim)
    b(x+21,y+9,1,13,black);b(x+25,y+9,1,13,black);b(x+18,y+21,12,4,iron)
    b(x-1,y-8,2,2,red);glow(x,y-7,5,4,red,.8)
  }
}
function sea(p:Pixel,h=72){
  p.ramp(0,h,480,270-h,0x213455,0x071524)
  const palette=[0xb66861,0xf2b878,0x59bdc2,0x5490ad,0x7175a5,0xf87478]
  for(let x=4;x<480;x+=9+p.n(26)){
    const c=p.pick(palette),size=14+p.n(84)
    for(let y=1;y<size;y+=2+p.n(4))p.b(x+p.n(14)-7,h+y,p.n(14)+1,1,c,(1-y/size)*.79)
  }
  for(let i=0;i<670;i++)p.b(p.n(480),h+p.n(88),p.n(17)+1,1,p.pick([black,blue,teal,ice]),p.n(6)*.075)
}
function rail(p:Pixel,x:number,y:number,w:number,light=0xcc745a){
  p.b(x,y,w,2,black);p.b(x,y-1,w,1,light);p.b(x,y+7,w,2,iron)
  for(let i=x;i<x+w;i+=18){p.b(i,y,3,17,dim);p.b(i+1,y,1,15,steel);p.b(i-1,y+16,6,2,black)}
}
function stripe(p:Pixel,x:number,y:number,w:number){
  p.b(x,y,w,6,black)
  for(let i=x;i<x+w-8;i+=12)for(let j=0;j<5;j++)p.b(i+j,y+5-j,5,1,gold)
}
function cargo(p:Pixel,x:number,y:number,w:number,c:number){
  p.shadow(x,y,w,33);p.bevel(x,y,w,32,c,blend(c,white,.6))
  p.b(x+1,y+22,w-2,8,black,.25)
  for(let i=x+4;i<x+w-2;i+=6){p.b(i,y+3,2,25,dim,.58);p.b(i+2,y+3,1,25,white,.17)}
  p.b(x+3,y+6,18,9,0xd0c18e);p.text("A7",x+12,y+7,black)
  p.b(x+w-5,y+4,2,26,black);p.b(x+w-4,y+4,1,26,mist)
}
function deck(p:Pixel,y=124,grey=iron){
  p.b(0,y,480,270-y,dim)
  for(let j=y+1;j<270;j+=22){
    for(let x=j%4===1?-29:0;x<480;x+=58){
      const c=blend(grey,steel,p.n(16)/100)
      p.b(x,j,57,21,c);p.b(x,j,57,1,mist,.22)
      p.b(x+1,j+1,1,18,black,.23)
      p.b(x+3,j+3,2,1,steel);p.b(x+54,j+18,1,1,mist)
      for(let k=0;k<6;k++)p.b(x+p.n(48),j+p.n(18)+2,1+p.n(7),1,dim,.18)
    }
  }
  p.glow(240,y+42,162,86,0x828d99,.15)
  for(let i=0;i<58;i++)p.b(p.n(480),y+p.n(125),3+p.n(12),1,p.pick([0x638794,0x13192e]),.28)
}
function bollard(p:Pixel,x:number,y:number){
  p.oval(x+6,y+2,15,4,black,.72)
  p.bevel(x-12,y-5,25,8,iron,steel);p.b(x-6,y-17,12,14,black)
  p.b(x-4,y-17,4,14,teal);p.b(x-8,y-15,16,3,gold)
  p.oval(x,y-18,9,4,black);p.oval(x,y-19,8,3,0xac7658)
  p.b(x-5,y-21,7,1,white)
}
function buoy(p:Pixel,x:number,y:number){
  p.ring(x,y,13,13,black);for(let r=9;r<=12;r++)p.ring(x,y,r,r,red)
  p.ring(x,y,8,8,black)
  for(const a of [-1,1])for(const k of [-1,1])p.b(x+a*7-2,y+k*7-2,5,5,cream)
}
function beamLight(p:Pixel,x:number,y:number){
  p.bevel(x-3,y,6,52,iron,mist);p.bevel(x-18,y-5,36,14,black,mist)
  for(let i=0;i<5;i++)p.b(x-14+i*6,y-2,4,7,white)
  p.glow(x,y,45,30,lamp,.67)
}
function port(p:Pixel){
  harbourSky(p,true);sea(p);deck(p,119,0x3f4354)
  p.b(0,114,480,5,dim);stripe(p,0,117,480)
  p.l(17,112,161,112,0xb3bbb5);p.l(10,113,154,113,0x708391)
  for(let j=0;j<9;j++)p.b(0,99+j,126-j,1,0x2b3045)
  for(let x=0;x<108;x+=23){p.bevel(x,81,21,18,0x415763,steel);p.b(x+3,84,15,5,0xf2ba62)}
  p.b(35,72,51,9,dim);p.b(39,73,44,1,cream);p.b(50,46,2,30,mist)
  p.l(51,50,101,83,mist);p.l(51,56,11,74,mist)
  p.text("37",95,100,white)
  for(const x of [23,116,365,456])bollard(p,x,132)
  for(const x of [0,444]){p.bevel(x,103,34,119,iron,teal);stripe(p,x,166,34);buoy(p,x+16,148)}
  beamLight(p,43,72);beamLight(p,439,74)
  for(const x of [35,419])for(let k=0;k<4;k++)p.l(x,124+k,x+24,198+k,0x9f8261)
  cargo(p,-10,223,85,rust);cargo(p,388,222,110,teal)
  rail(p,77,245,308,mist);p.b(0,259,480,11,dim)
  p.b(217,218,46,14,dim);p.text("P-07",240,222,cream)
}
function ship(p:Pixel){
  harbourSky(p,true,63);sea(p,63)
  deck(p,130,0x394653)
  rail(p,0,113,480,cream)
  for(const x of [3,429]) {
    p.bevel(x,68,48,126,0x293849,mist)
    p.bevel(x+3,72,42,54,0x425763,0x85a2a5);p.b(x+7,77,34,11,black)
    for(let j=0;j<3;j++)p.b(x+8+j*11,78,10,8,teal)
    p.b(x+6,94,36,4,rust);buoy(p,x+23,117)
    p.bevel(x+3,138,42,39,iron,steel);for(let i=0;i<7;i++)p.b(x+8,141+4*i,32,2,dim)
    p.b(x+7,69,29,1,white);p.glow(x+21,81,26,12,blue,.4)
    p.b(x+24,23,2,48,mist);p.b(x+16,37,18,1,mist);p.b(x+23,21,4,3,red);p.glow(x+25,22,9,9,red,.85)
  }
  for(const x of [59,418]){bollard(p,x,151);bollard(p,x,224);for(let k=0;k<5;k++)p.ring(x,186,11+k,6+k/2,0xb4855d)}
  for(let i=0;i<3;i++)p.ring(240,181,108-i,39-i,0xabc9b8,.59)
  for(const x of [212,261])p.b(x,158,9,44,cream,.67)
  p.b(219,176,44,7,cream,.67)
  p.b(87,145,14,89,0xb9a288,.31);p.b(379,145,14,89,0xb9a288,.31)
  stripe(p,81,229,316);cargo(p,-12,239,86,teal);cargo(p,398,237,87,rust)
  p.b(74,239,324,1,mist);p.b(74,244,324,26,black,.67)
  p.text("BAY 3",240,249,mist)
}
function shore(p:Pixel){
  harbourSky(p,true,76);sea(p,76);deck(p,126,0x314245)
  for(const x of [0,356]){
    p.bevel(x,98,124,36,iron,mist);stripe(p,x,101,124)
    for(let j=0;j<3;j++)for(let i=0;i<6;i++){
      const left=x+20*i+(j&1)*9-7,y=104+j*9+p.n(2)
      p.oval(left+10,y+4,11,5,black);p.oval(left+10,y+3,10,4,p.pick([0x918471,0x6e6b59,0x7f7555]))
      p.b(left+4,y+1,11,1,cream,.63)
    }
  }
  for(const x of [25,452]){
    beamLight(p,x,47);p.bevel(x-21,135,43,52,iron,mist)
    p.bevel(x-16,140,33,23,black,steel);p.ring(x,152,8,7,0x39d798)
    p.l(x,152,x+6,149,ice);p.glow(x,153,16,12,0x63f9b2,.52)
    p.b(x-12,167,25,2,steel);p.b(x-7,171,16,2,red)
  }
  for(let i=0;i<15;i++){
    const x=p.n(480),y=127+p.n(149)
    p.oval(x,y,31+p.n(40),3+p.n(7),0x184361,.46);p.b(x-11,y,24,1,blue,.28)
  }
  for(let j=0;j<275;j++)p.b(p.n(480),210+p.n(60),p.n(14)+2,1,p.pick([teal,blue,black,0x2f6d7e]),.5)
  rail(p,77,238,349);cargo(p,6,194,56,0x646b46);cargo(p,423,195,70,0x816742)
  p.b(111,229,246,1,mist,.5);p.text("B 2",240,243,white)
}

function police(p:Pixel){
  const {b,bevel,frame,glow}=p
  p.b(0,0,480,124,0x314355)
  for(let j=0;j<11;j++)for(let x=(j&1)*14-29;x<480;x+=32){
    b(x,10*j+1,31,9,p.pick([0xbcd0b0,0xb1c8b4,0xb1c8b4]),.21)
    b(x,10*j+2,31,1,white,.12)
  }
  p.ramp(0,87,480,32,0x394049,0x222639)
  deck(p,119,0x3d3d50)
  p.b(0,114,480,5,black)
  for(let i=0;i<2;i++){
    const x=17+i*353
    bevel(x,12,94,73,0x131833,teal)
    p.ramp(x+4,16,86,66,navy,0x426484)
    for(let k=0;k<45;k++) {const x1=x+4+p.n(82),y=16+p.n(59);p.l(x1,y,x1-3,y+5,ice,.37)}
    for(let j=0;j<4;j++)b(x+5+j*21,14,3,69,iron)
    for(let j=0;j<8;j++)b(x+3,17+j*6,87,3,0x384355)
    glow(x+25,68,36,21,i?red:blue,.7)
    for(let j=0;j<3;j++){
      bevel(x+1,89+10*j,88,11,teal,mist);b(x+40,92+10*j,11,3,black)
    }
  }
  bevel(137,9,209,68,0x293146,wood)
  p.text("STANFORD",241,23,0xc7d7c0,2);p.text("P O L I C E",241,44,gold)
  for(const x of [156,319]){
    for(let y=0;y<25;y++)b(x+Math.max(0,y-14),24+y,26-2*Math.max(0,y-14),1,y<3?white:gold)
    p.oval(x+13,34,8,7,teal);p.oval(x+13,34,4,4,cream)
  }
  b(162,61,157,1,0x688695);b(35,4,410,2,black)
  for(const x of [107,361]){bevel(x,9,13,84,iron,steel);b(x+4,17,7,60,cream);glow(x+8,53,22,50,lamp,.35)}
  p.shadow(130,102,226,23)
  bevel(129,95,226,31,wood,gold)
  for(let j=0;j<7;j++)bevel(134+j*31,100,28,22,0x653741,wood)
  bevel(124,79,236,23,0xb4744e,cream)
  b(129,84,228,14,wood)
  bevel(215,80,71,17,0x283743,teal)
  for(const x of [169,240,327]){
    b(x,81,14,10,cream);b(x-1,80,14,10,white)
    for(let j=0;j<3;j++)b(x+1,81+j*2,10-p.n(6),1,wood)
  }
  bevel(184,61,29,27,iron,mist);b(188,64,20,17,teal);frame(189,65,17,15,blue)
  for(let i=0;i<5;i++)b(191,67+i*2,5+p.n(9),1,ice)
  glow(197,71,23,20,ice,.38)
  bevel(288,72,29,20,dim,steel);b(292,77,20,3,black);p.oval(302,71,13,3,black)
  for(let i=0;i<3;i++)for(let j=0;j<3;j++)b(295+5*i,81+3*j,3,2,steel)
  for(let x=1;x<460;x+=432){bevel(x,130,46,66,iron,mist);for(let j=0;j<4;j++){bevel(x+3,132+j*15,39,15,teal,mist);b(x+19,137+j*15,11,4,dim)}}
  for(let i=0;i<10;i++){const x=p.n(467),y=241+p.n(20);b(x,y,18,11,cream);b(x+1,y+2,14,1,wood)}
  p.glow(240,149,174,71,lamp,.12)
}
function highway(p:Pixel){
  harbourSky(p,false,76)
  for(let x=0;x<490;x+=6){p.oval(x,83,7,7+p.n(12),0x172236)}
  p.b(0,85,480,185,0x272f43);p.ramp(0,97,480,145,0x30374b,0x151f32)
  p.dust(0,109,480,155,2200,0x7c89a1,.23)
  for(let i=0;i<200;i++){const x=p.n(462),y=122+p.n(125);p.b(x,y,p.n(16)+2,1,p.pick([black,cream,teal,navy]),.24)}
  for(let y=0;y<148;y++) {
    const x=180-y*2
    if(y%27<18){p.b(x-2,109+y,6,1,cream,.42);p.b(479-x,109+y,6,1,cream,.42)}
    if(y%32<18){p.b(237,109+y,5,1,cream,.47)}
  }
  for(const x of [19,442]){
    p.bevel(x,20,18,97,iron,mist);p.bevel(x-9,98,35,23,iron,steel)
  }
  p.bevel(14,26,451,10,iron,mist);p.bevel(141,4,197,38,0x28615f,black)
  p.frame(143,6,193,34,cream);p.text("M 1   NORTH",237,11,white,2)
  for(const x of [171,239,306]){
    p.b(x-1,29,3,8,ice);p.l(x,28,x-5,33,ice);p.l(x,28,x+5,33,ice)
  }
  p.b(60,54,360,8,0x273049);p.b(60,54,360,1,cream)
  for(const x of [77,183,289,395]){
    p.bevel(x-19,58,38,49,0x5a5860,steel)
    p.bevel(x-14,61,28,18,dim,mist);p.b(x-11,65,21,4,cream);p.b(x-12,71,24,2,wood)
    p.bevel(x-22,92,44,21,teal,cream);stripe(p,x-20,102,37)
    p.oval(x,51,4,4,red);p.glow(x,51,12,13,red,.7)
    p.b(x-9,115,15,78,red,.06)
  }
  p.b(0,243,480,2,gold,.6);p.b(0,245,480,25,black,.42)
  rail(p,0,248,480,steel)
}
export function drawCoast(g:CanvasRenderingContext2D,room:string){
  const f=({"港口码头":port,"运输船":ship,"岸防阵地":shore,"斯坦福德警局":police,"出城公路":highway} as Record<string,(p:Pixel)=>void>)[room]
  if(!f)return false
  const p=new Pixel(room);f(p);g.putImageData(p.image,0,0);return true
}

