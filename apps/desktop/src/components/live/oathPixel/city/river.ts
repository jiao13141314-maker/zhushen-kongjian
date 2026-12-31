import { Pixel, W, black, white, ice, blend } from "./pixel";

type Light="dusk"|"night"|"day";
function skyline(p:Pixel,mode:Light,bank:number) {
  const {b,n,pick,l,glow}=p,day=mode==="day", sunset=mode==="dusk";
  const sky=day?[0x578fc0,0xffe5b2]:sunset?[0x633562,0xff9b62]:[0x0e1235,0x6c3766];
  p.ramp(0,0,W,bank,sky[0],sky[1],12);
  if(sunset||day){
    const x=sunset?313:105,y=sunset?33:15;
    glow(x,y,87,40,0xffb75c,.91);
    p.oval(x,y,12,12,0xffe49b);
    for(let j=0;j<23;j++){
      const u=n(W),v=n(42),c=day?0xffefca:0xf88985;
      for(let i=0;i<6;i++)b(u+n(37)-13,v+n(4),12+n(36),1+n(2),c,.39);
      b(u,v+4,41,1,white,.56);
    }
  }else{
    p.dust(0,0,W,31,98,0xadceff,.49);
    glow(327,51,90,32,0xf93d91,.35);
    for(let j=0;j<7;j++){
      const x=n(W),y=n(27);
      b(x-1,y,3,1,ice,.66);b(x,y-1,1,3,white,.74);
    }
  }
  for(let j=0;j<2;j++)for(let x=0;x<W;){
    const y=bank-9-n(17)-j*7,w=5+n(13);
    const tint=day?[0x9ab7c0,0x638aa1]:sunset?[0xbb656f,0x75405e]:[0x46355e,0x292948];
    b(x,y,w,bank-y,tint[j]);b(x+2,y-3,3+n(3),3,tint[j]);
    for(let r=y+2;r<bank;r+=3)b(x+n(w),r,2,1,day?white:0xf3908b,.5);
    x+=w-1;
  }
  const tower=(x:number,w:number,h:number,accent:number,style:number)=>{
    const y=bank-h,c=day?pick([0x366088,0x497b92,0x556382]):
      sunset?pick([0x33223e,0x412745,0x4c2744]):pick([0x0a122a,0x161733,0x11182f]);
    const t=day?0xc8e4e1:sunset?0xf98464:0x49729c, face=blend(c,t,.32);
    const side=Math.floor(w/3);
    b(x,y,w,h,c);b(x,y,side,h,face);
    b(x+side,y,1,h,black,.7);b(x,y,w,1,t);
    if(style===1||style===3){
      b(x+2,y-4,w-4,4,c);b(x+3,y-4,w-6,1,accent);
      l(x+4,y-5,x+4,y-11,face);b(x+4,y-12,1,1,0xff9174);
      if(!day)glow(x+4,y-12,5,5,0xf41b48,.58);
    }
    for(let j=2;j<h-1;j+=3){
      if(style===2||style===3)b(x+1,y+j,w-2,1,face);
      const lit=n(4);
      for(let i=1;i<w-2;i+=3){
        if(n(7)>2+lit)continue;
        const lamp=day?pick([0xeff2ee,0x91d6ec,0xeacc92]):pick([0xfcae58,white,0xf97e53,ice,accent]);
        b(x+i,y+j,style===3?1:2,1,lamp,n(3)===0?.36:.86);
      }
    }
    if(style===0||style===3)for(let i=2;i<w-1;i+=4)b(x+i,y+1,1,h-2,t,.36);
    if(h>33){
      const u=x+(style%2?w-2:0);
      b(u,y,1,h-4,accent);b(x,y,w,1,accent);
      glow(u,y,9,7,accent,.51);glow(u,y+h*.45,5,15,accent,.21);
    }
  };
  for(let x=-2;x<W;){
    const w=8+n(11),h=10+n(21);
    tower(x,w,h,day?0xe6d4a6:sunset?0xdf8690:0x5b9ec4,n(4));x+=w+n(4);
  }
  for(const [x,w,h,col,i] of [
    [-2,25,48,0x34acbc,0],[29,14,58,0xbb86e9,1],[47,21,43,0xffae50,2],
    [76,12,36,0x568acf,1],[114,17,52,0x54e5fe,3],[137,22,58,0xf47882,1],
    [161,14,46,0x77d8ea,0],[180,17,29,0x72adc4,3],[222,18,41,0xc470dd,0],
    [248,26,33,0x6bbef3,1],[271,10,37,0x5497f5,2],[332,15,44,0xf78960,3],
    [358,24,59,0x56ccd2,2],[393,12,41,0x60adca,1],[407,18,53,0xe48095,3],
    [438,15,46,0xfcb367,1],[456,26,58,0x757fef,0]
  ])tower(x,w,h,day?0xd1e3db:sunset?0xf7a678:col,i);
}

function wheel(p:Pixel,x:number,y:number,day:boolean){
  const {b,l,ring,glow}=p,shaft=day?white:0xffbc90;
  for(let i=0;i<16;i++){
    const a=i*Math.PI/8,u=x+Math.cos(a)*18,v=y+Math.sin(a)*18;
    if(i%2===0)l(x,y,u,v,shaft,.5);
    b(u-1,v-1,3,3,0x552345);b(u-1,v-1,3,2,i%2?shaft:ice);
    glow(u,v,4,4,shaft,.33);
  }
  ring(x,y,15,15,shaft,.68);ring(x,y,17,17,day?white:0xfef3db);
  for(const k of [-1,1]){
    l(x,y,x+8*k,y+21,shaft);l(x+k,y,x+9*k,y+21,shaft);
  }
  b(x-1,y-1,3,3,white);
}

// Story Bridge, seen obliquely. Small pools of violet light on the piers
// and broken amber reflections along the deck separate it from the far bank.
function bridge(p:Pixel,x:number,y:number,day:boolean) {
  const {l,b,glow}=p;
  const top=day?0x9da6aa:0xd696d9, edge=day?0x395673:0x432d55;
  b(x-117,y-1,234,4,black);
  b(x-117,y,234,1,day?0x747673:0xfeb064);
  for(let i=-114;i<=114;i+=6)b(x+i,y-2,2,1,white);
  const height=(i:number)=>Math.round(5+14*Math.max(0,1-Math.abs(Math.abs(i)-8)/6));
  for(let i=-18;i<18;i++){
    const u=x+i*6,v=y-height(i),w=y-height(i+1);
    b(u,v,1,y-v,edge);l(u,v,u+6,w,edge);l(u,v+1,u+6,w+1,top);
    if(i%2)l(u,v+2,u+6,y-2,top,.74);
    else l(u+6,w+2,u,y-2,top,.74);
  }
  for(const sign of [-1,1]){
    const u=x+sign*48;
    b(u-4,y+2,9,19,edge);b(u-6,y+2,13,3,black);b(u-3,y+5,2,12,top,.58);
    glow(u,y-14,13,12,0xb067e3,.5);
    b(u-1,y-19,3,2,white);
    glow(u,y,18,4,0xfd8831,.52);
  }
}

export function river(p:Pixel,mode:Light,bank=73,bridgeX=202,wheelX=306) {
  const {n,b,pick,glow}=p,day=mode==="day",dusk=mode==="dusk";
  skyline(p,mode,bank);
  wheel(p,wheelX,bank-20,day);
  p.ramp(0,bank,W,68,day?0x518fa7:dusk?0x8c455e:0x173055,day?0xa3d8ca:0x101a38);
  b(0,bank-3,W,3,day?0x3e6470:0x121932);
  for(let x=0;x<W;x+=2+n(6)){
    const c=day?pick([0x85ccc9,0xfff6c9]):pick([0xff8761,0x41c6fb,0xffc05c,white,0xed537b]);
    b(x,bank-2,1+n(3),1,c);glow(x,bank,7,4,c,.33);
    for(let j=0;j<26;j++){
      const h=n(41);
      b(x+n(9)-5,bank+h,1+n(7),1,c,(41-h)*.013);
    }
  }
  if(bridgeX>-115)bridge(p,bridgeX,bank+12,day);
}
