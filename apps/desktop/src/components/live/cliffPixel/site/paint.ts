// Shared integer raster operations only. Scene composition, lighting and maps
// live here. The palette and the three exposures do not depend on game state.
import { Pixel, blend } from "../../oathPixel/city/pixel";

export type Exposure="night"|"dawn"|"dark";
export const ink=0x09131c, shade=0x172937, steel=0x587783, brass=0xb59c70,
  bone=0xd8dfca, mist=0xa4ccd0, mint=0xbcffe3, red=0xad383a;
export { blend };

export class Site extends Pixel {
  constructor(name:string,readonly time:Exposure) {super(name);}
  get day(){return this.time==="dawn"}
  get out(){return this.time==="dark"}

  // Wide falloff from an actual source. A narrow bright core leaves hard edges.
  tube=(x:number,y:number,w:number,active=true)=>{
    const {b,bevel,glow}=this;
    bevel(x-w/2-4,y-2,w+8,8,0x637878,0x9aa49b);
    b(x-w/2,y,w,4,active&&!this.out?0xafffe2:0x465853);
    if(!active||this.out)return;
    b(x-w/2+1,y+1,w-2,2,0xf7fff0);
    glow(x,y+3,w,29,0x92ffdb,.66);
    for(let j=0;j<132;j++)b(x-w/2-j*.44,y+6+j,w+j*.88,1,0xb1f4cb,.20*(1-j/132));
    glow(x,114,w,36,0x8af5d4,.21);
  };
  floor=(y:number,color=0x4d6b6b,w=30,h=16,checker=false)=>{
    const {b,n,dust}=this;
    this.ramp(0,y,480,270-y,color,blend(color,ink,.51));
    for(let j=0;y+j*h<270;j++)for(let i=0;i*w<480;i++){
      const x=i*w,v=y+j*h;
      const k=checker&&(i+j)%2===0?.43:.06;
      b(x,v,w,h,ink,k+n(7)*.012);
      b(x,v,w,1,ink,.52);b(x,v+1,w,1,mist,.21);b(x,v,1,h,ink,.41);
      if(n(4)===0)b(x+2+n(w/3),v+3+n(h-4),n(w/2),1,bone,.11);
    }
    dust(0,y,480,270-y,1573,ink,.14);
    for(let j=0;j<17;j++)b(0,y+j,480,1,ink,.35*(1-j/17));
  };
  wall=(y=106,upper=0x9ba99e,lower=0x35736b)=>{
    const {b,n,dust}=this;
    this.ramp(0,0,480,y,blend(upper,ink,.43),upper,8);
    b(0,y-45,480,45,lower);b(0,y-46,480,2,0x14363b);
    b(0,y-44,480,1,mist,.53);
    for(let i=0;i<155;i++){
      const x=n(480),v=n(y-4);
      b(x,v,2+n(4),2,ink,.09);b(x,v+2,1,n(8),ink,.09);
    }
    dust(0,0,480,y,1270,ink,.13);
    this.bevel(-1,y-7,482,8,0x203738,0x728479);
  };
  window=(x:number,y:number,w:number,h:number,panes=2)=>{
    const {b,n,bevel,l}=this;
    bevel(x-3,y-3,w+6,h+6,0x4a686e,mist);
    this.ramp(x,y,w,h,this.day?0x869ea4:0x0b182c,this.day?0xe3debf:0x295065);
    for(let j=0;j<w;){
      const a=5+n(13),v=y+h-n(Math.floor(h*.59))-4;
      b(x+j,v,Math.min(w-j,a),y+h-v,this.day?0x788a88:0x112338);
      for(let k=v+3;k<y+h;k+=4)for(let i=j+2;i<Math.min(w,j+a)-1;i+=4)
        if(n(8)===0)b(x+i,k,2,1,this.day?0xbdcac1:0x38566c);
      j+=a;
    }
    for(let j=0;j<panes;j++){
      const u=x+j*w/panes;
      for(const i of [0,1,2,3,7])l(u+w/panes-9+i,y+2,u+4+i,y+h-2,0xc4eefa,.12);
      if(j>0)bevel(u-2,y-1,5,h+2,0x29414e,steel);
    }
    b(x,y+h*.57,w,2,shade);b(x,y+h*.57,w,1,steel);
    bevel(x-5,y+h,w+10,5,steel,bone);
    if(this.day)this.glow(x+w*.5,y+h*.5,w,h,0xddf9f2,.41);
  };
  spill=(x:number,y:number,w:number,d:number,c:number,a:number,skew=0)=>{
    const {b,n}=this;
    if(this.out)return;
    for(let j=0;j<d;j++){
      const k=a*(1-j/d),u=x-w/2+j*skew;
      b(u,y+j,w,1,c,k);
      if(n(4)===0)b(u+n(w/3),y+j,w*.64,1,c,k*.55);
    }
  };
  finish(){
    const data=this.image.data;
    // Corners underexpose in the old ward. On a blackout frame the geometry
    // remains barely legible under the director's phone-light overlay.
    for(let y=0;y<270;y++)for(let x=0;x<480;x++){
      const i=(y*480+x)*4;
      const f=Math.max(0,Math.abs(x-235)/245-.44),v=Math.max(0,Math.abs(y-100)/170-.45);
      const shade=Math.round((f*f*.77+v*v*.85)*18)/18;
      if(this.out){
        const l=(data[i]*.25+data[i+1]*.6+data[i+2]*.15)*(1-shade);
        data[i]=2+l*.064;data[i+1]=4+l*.099;data[i+2]=9+l*.139;
      }else{
        const k=1-shade*(this.day?.58:1);
        data[i]=data[i]*k*(this.day?.87:.94)+(this.day?28:1);
        data[i+1]=data[i+1]*k*(this.day?.86:1)+(this.day?25:1);
        data[i+2]=data[i+2]*k*(this.day?.86:.99)+(this.day?22:4);
      }
    }
  }
}

// Nine-pixel hand-lettered enamel signs. No OS font rasterisation.
const glyph:Record<string,number[]>={
  "护":[0x84,0x80,0x17f,0x91,0x91,0xff,0x90,0x90,0x120],
  "士":[16,16,16,511,16,16,16,16,254],
  "站":[132,68,31,484,164,191,181,213,287],
  "档":[136,170,159,488,143,201,335,137,143],
  "案":[16,511,273,254,40,198,511,84,403],
  "室":[16,511,257,254,68,250,16,124,511],
  "诊":[132,74,17,194,68,73,82,68,152],
  "急":[64,124,8,254,2,126,2,254,347],
  "保":[95,145,287,68,95,68,78,85,68],
  "安":[16,511,257,32,511,68,120,12,243],
  "值":[68,159,260,95,81,95,81,95,127],
  "班":[496,71,85,341,341,325,85,71,497],
  "停":[68,159,273,95,96,127,81,72,88],
  "尸":[254,130,254,128,128,128,128,128,256],
  "间":[128,95,257,381,325,381,325,381,259],
  "楼":[149,138,191,462,149,191,150,140,179],
  "梯":[145,138,191,457,159,205,351,170,201],
  "四":[0,511,297,297,297,329,391,257,511],
  "层":[254,130,254,128,190,128,255,146,189],
  "号":[124,68,124,0,511,64,126,2,14],
};
export function sign(p:Site,x:number,y:number,label:string,c=0x145450,fg=bone) {
  const w=label.length*12+8;
  p.bevel(x-w/2,y,w,17,c,0x9bb3ae);
  for(let i=0;i<label.length;i++){
    const rows=glyph[label[i]];
    if(!rows)continue;
    for(let v=0;v<9;v++)for(let u=0;u<9;u++)
      if(rows[v]&(256>>u))p.b(x-w/2+5+i*12+u,y+4+v,1,1,fg);
  }
}

export function paper(p:Site,x:number,y:number,w=18,h=11,c=bone){
  p.b(x+1,y+2,w,h,ink,.65);p.b(x,y,w,h,c);
  p.b(x+2,y+1,w*.45,2,0x687876);
  for(let i=5;i<h-1;i+=3)p.b(x+2,y+i,w-4-(i%4),1,0x637473);
}

export function book(p:Site,x:number,y:number,w=20){
  p.bevel(x-w-3,y-10,w*2+7,22,0x583b36,brass);
  for(const u of [x-w-1,x+1]){
    paper(p,u,y-8,w,17);p.b(u,y-7,1,15,0xc8ad82);
    p.b(u+3,y-7,w-6,2,0x8c4c41);
  }
  p.b(x,y-7,1,16,0x907353);
}

export function door(p:Site,x:number,y:number,w:number,ajar=false,label="") {
  const {b,bevel}=p;
  bevel(x-w/2-4,y-84,w+8,85,0x344c50,mist);
  b(x-w/2,y-81,w,81,ink);
  const a=x-w/2,r=w-(ajar?10:1);
  bevel(a,y-80,r,80,0x396869,0x94b4a8);
  bevel(a+6,y-73,r-12,31,0x173446,0x71847b);
  p.ramp(a+9,y-70,r-18,25,0x243d4a,0x496069,5);
  b(a+8,y-68,2,20,mist,.48);
  if(label)sign(p,x,y-40,label);
  b(a+r-7,y-24,4,9,0x254041);b(a+r-14,y-22,11,3,mist);
  if(!p.out)b(a+1,y-2,r-2,1,0x91bcac);
}

export function seats(p:Site,x:number,y:number,count:number,c=0x286169) {
  const {b,bevel}=p;
  p.shadow(x,y-12,count*34,13);b(x,y-10,count*34,3,ink);
  for(let i=0;i<count;i++){
    const u=x+i*34;
    for(const k of [3,27])bevel(u+k,y-15,4,16,steel,mist);
    bevel(u,y-39,33,21,c,mist);bevel(u,y-18,33,12,c,0x75a297);
    for(let r=0;r<3;r++)for(let k=0;k<7;k++)b(u+5+k*4,y-34+4*r,2,1,ink,.54);
    b(u+2,y-10,29,1,0x7ba998);
  }
}
