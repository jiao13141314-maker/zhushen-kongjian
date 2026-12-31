import { Pixel, black, gold, white, ice, navy, steel } from "./pixel";

export function plant(p:Pixel,x:number,y:number,tall=false) {
  const {oval,b,l,n,pick}=p;
  oval(x,y,16,4,black,.49);
  for(let i=0;i<12;i++){
    b(x-10+i/3,y-12+i,21-Math.round(i*2/3),1,0x732e30);
    b(x-8+i/3,y-12+i,6,1,0xb95639);
  }
  p.bevel(x-12,y-17,25,6,0xc16543,0xf9b658);oval(x,y-17,11,3,black);
  for(let i=0;i<14;i++){
    const u=x+n(26)-13,v=y-20-n(tall?28:14);
    l(x,y-16,u,v,0x306055);
    oval(u,v,5+n(4),4+n(4),0x102334);
    oval(u,v-1,5,5,pick([0x20453c,0x347451,0x356659]));
    b(u-3,v-5,4,2,pick([0x578b4d,0x64b474,0x8baf62]));l(u+1,v-3,u-2,v+2,0x42845a);
  }
}

export function sheet(p:Pixel,x:number,y:number,fresh=false) {
  const {b}=p;
  b(x+1,y+2,15,10,black,.74);b(x,y+1,15,10,0xb67b59);
  b(x,y,15,10,fresh?white:0xdfbc85);b(x+2,y+1,7,2,0xa64a37);
  for(let i=0;i<2;i++)b(x+2,y+5+i*2,11-i*4,1,0x906a58);
}

export function laptop(p:Pixel,x:number,y:number) {
  const {b,bevel}=p;
  b(x-14,y-6,31,10,black,.69);bevel(x-14,y-9,29,11,steel,0x90b9c1);
  for(let j=0;j<3;j++)for(let i=0;i<7;i++)b(x-10+i*3,y-6+j*2,2,1,black);
  bevel(x-14,y-27,29,20,navy,steel);b(x-12,y-25,25,15,0x17557c);
  b(x-12,y-25,25,2,0x63b7cb);
  for(let i=0;i<4;i++)b(x-10,y-21+2*i,4+p.n(13),1,i%2?0x69afd4:ice);
  p.glow(x,y-16,24,16,0x22e1ff,.23);
}

export function folders(p:Pixel,x:number,y:number,count:number) {
  const {bevel,b,n}=p;
  for(let i=0;i<count;i++){
    const h=10+n(6),u=x+i*5;
    bevel(u,y-h,6,h,p.pick([0x845759,0x426983,0x6f7970,0x8c704d,0x694457]),0x97a6ab);
    b(u+1,y-h+3,4,3,0xc8bd97);b(u+2,y-4,2,2,black);
  }
}

export function cabinet(p:Pixel,x:number,y:number,rows:number,open=0){
  const {bevel,b}=p, w=33,h=rows*17+12;
  p.shadow(x,y-h,w,h);
  bevel(x,y-h,w,h,navy,0x97a1aa);
  b(x+1,y-h+2,w-2,8,0x505d72);
  for(let j=0;j<rows;j++){
    const v=y-1-j*17;
    if(j<rows-open){
      bevel(x+1,v-17,w-2,17,0x36425a,steel);
      b(x+10,v-14,13,5,0x8a623f);b(x+11,v-13,11,3,0xd9b690);
      b(x+11,v-7,11,4,black);b(x+12,v-7,9,1,gold);
    }else{
      b(x+1,v-17,31,16,black);folders(p,x+2,v-1,6);
      b(x,v-1,33,1,steel);
    }
  }
}

export function blinds(p:Pixel,x:number,y:number,w:number) {
  p.bevel(x-4,y-3,w+8,66,0x5a3331,0xb58257);
  p.b(x,y,w,57,0xffec99);
  for(let j=0;j<11;j++){
    p.b(x,y+5*j,w,4,0x704539);p.b(x,y+5*j,w,1,0xbc7b44);
    p.b(x,y+5*j+4,w,1,j%2?white:0xffcd68);
  }
  for(const u of [x+5,x+w-7])p.b(u,y,2,58,0x482d2c);
  p.bevel(x-5,y+57,w+10,6,0x653637,0xd69554);
  p.glow(x+w/2,y+30,w*.88,52,0xffad41,.44);
}
