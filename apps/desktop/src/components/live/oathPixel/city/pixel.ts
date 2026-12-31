// Integer raster tools for the city maps. Colours are 0xRRGGBB. No browser
// fonts, filters or fractional edges, even on high-DPI displays.
export const W=480, H=270, black=0x0c1022, navy=0x172039, gold=0xe0a252,
  white=0xffedb6, ice=0x90f5ed, rust=0xb24b39, steel=0x596782;
const glyphs:Record<string,string>={
  A:"0E11111F111111",B:"1E11111E11111E",C:"0F10101010100F",D:"1E11111111111E",
  E:"1F10101E10101F",F:"1F10101E101010",G:"0F10101311110F",H:"1111111F111111",
  I:"0E04040404040E",J:"0702020212120C",K:"11121418141211",L:"1010101010101F",
  M:"111B1515111111",N:"11191915131311",O:"0E11111111110E",P:"1E11111E101010",
  Q:"0E11111115120D",R:"1E11111E141211",S:"0F10100E01011E",T:"1F040404040404",
  U:"1111111111110E",V:"11111111110A04",W:"11111115151B11",X:"11110A040A1111",
  Y:"11110A04040404",Z:"1F01020408101F","-":"0000001F000000",".":"00000000000606",
  0:"0E11131519110E",1:"040C040404040E",2:"0E11010204081F",3:"1E01010E01011E",
  4:"02060A121F0202",5:"1F101E0101110E",6:"0E10101E11110E",7:"1F010204080808",
  8:"0E11110E11110E",9:"0E11110F01010E"
};

export function blend(a:number,b:number,k:number) {
  const channel=(s:number)=>Math.round(((a>>s)&255)*(1-k)+((b>>s)&255)*k);
  return channel(16)<<16|channel(8)<<8|channel(0);
}

export class Pixel {
  readonly image=new ImageData(W,H);
  private seed=5219;
  constructor(name:string){
    for(const ch of name)this.seed=Math.imul(this.seed,233)+ch.charCodeAt(0);
  }
  n=(max:number)=>{
    this.seed=(Math.imul(this.seed,1664525)+1013904223)>>>0;
    return Math.floor(this.seed*max/4294967296);
  };
  pick=(colors:number[])=>colors[this.n(colors.length)];
  // Opaque slab or a colour glaze over the existing pixels.
  b=(x:number,y:number,w:number,h:number,c:number,a=1)=>{
    x=Math.round(x);y=Math.round(y);
    const right=Math.min(W,x+Math.round(w)), bottom=Math.min(H,y+Math.round(h));
    const data=this.image.data,r=c>>16,g=(c>>8)&255,t=c&255;
    const left=Math.max(0,x);
    for(let j=Math.max(y,0);j<bottom;j++){
      let i=4*(j*W+left);
      for(let u=left;u<right;u++,i+=4){
        if(a===1){data[i]=r;data[i+1]=g;data[i+2]=t;}
        else {
          data[i]+=(r-data[i])*a;data[i+1]+=(g-data[i+1])*a;data[i+2]+=(t-data[i+2])*a;
        }
        data[i+3]=255;
      }
    }
  };
  l=(x:number,y:number,u:number,v:number,c:number,a=1)=>{
    const count=Math.ceil(Math.max(Math.abs(x-u),Math.abs(y-v)))||1;
    for(let i=0;i<=count;i++)this.b(x+(u-x)*i/count,y+(v-y)*i/count,1,1,c,a);
  };
  frame=(x:number,y:number,w:number,h:number,c:number,a=1)=>{
    this.b(x,y,w,1,c,a);this.b(x,y+h-1,w,1,c,a);
    this.b(x,y+1,1,h-2,c,a);this.b(x+w-1,y+1,1,h-2,c,a);
  };
  bevel=(x:number,y:number,w:number,h:number,c:number,top:number,edge=black)=>{
    this.b(x,y,w,h,edge);
    this.b(x+1,y+1,w-2,h-2,c);
    this.b(x+1,y+1,w-2,1,top);
    this.b(x+1,y+1,1,h-2,top,.51);
  };
  oval=(x:number,y:number,rx:number,ry:number,c:number,a=1)=>{
    for(let i=-ry;i<=ry;i++){
      const d=Math.round(rx*Math.sqrt(1-i*i/((ry+.25)**2)));
      this.b(x-d,y+i,2*d+1,1,c,a);
    }
  };
  ring=(x:number,y:number,rx:number,ry:number,c:number,a=1)=>{
    const n=Math.ceil(Math.max(rx,ry)*7);
    for(let j=0;j<n;j++)this.b(x+rx*Math.cos(j*2*Math.PI/n),y+ry*Math.sin(j*2*Math.PI/n),1,1,c,a);
  };
  glow=(x:number,y:number,rx:number,ry:number,c:number,a=.45)=>{
    for(let j=1;j<=11;j++)this.oval(x,y,Math.round(rx*j/11),Math.round(ry*j/11),c,a*(12-j)/61);
  };
  ramp=(x:number,y:number,w:number,h:number,c:number,t:number,steps=16)=>{
    for(let j=0;j<h;j++){
      const f=j/(h-1)*steps, k=Math.floor(f);
      this.b(x,y+j,w,1,blend(c,t,k/steps));
      if(k===steps)continue;
      const v=blend(c,t,(k+1)/steps);
      for(let i=0;i<w;i++)if(((i%2)*2+(j%2)*3)%4+.5<4*(f-k))this.b(x+i,y+j,1,1,v);
    }
  };
  text=(label:string,x:number,y:number,c:number,scale=1,gap=1)=>{
    const step=5*scale+gap;
    x-=Math.floor((label.length*step-gap)/2);
    for(const ch of label){
      const data=glyphs[ch];
      if(data) for(let row=0;row<7;row++){
        const mask=parseInt(data.slice(row*2,row*2+2),16);
        for(let bit=0;bit<5;bit++)if(mask&(16>>bit))this.b(x+bit*scale,y+row*scale,scale,scale,c);
      }
      x+=step;
    }
  };
  dust=(x:number,y:number,w:number,h:number,n:number,c:number,a=.2)=>{
    for(let i=0;i<n;i++)this.b(x+this.n(w),y+this.n(h),1+this.n(3),1,c,a);
  };
  // Ground shadow for fixed props only.
  shadow=(x:number,y:number,w:number,h:number)=>{
    this.b(x+3,y+4,w,h,black,.37);this.b(x+1,y+2,w,h,black,.45);
  };
}
