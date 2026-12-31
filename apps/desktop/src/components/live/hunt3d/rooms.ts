import {Set3D,half} from './kit';
import {Vector3} from 'three';
import {workRooms,otherRooms} from './annex';
const V=(x:number,y:number,z:number)=>new Vector3(x,y,z);
const steel=0x606b76, gold=0xd79d55,ink=0x141c2a;
function storefront(s:Set3D,x:number,z:number,w:number,text:string,color:string){
 const {b,sign,glow,surface}=s;
 b(x,1.6,z,w,3.2,.4,ink);
 for(let i=-1;i<=1;i++){
   b(x+i*w*.305,1.48,z+.24,w*.29,2.57,.15,i===0?0x173144:0x294158);
   b(x+i*w*.305,1.48,z+.34,.048,2.53,.12,0x9b7755);
   b(x+i*w*.305,.42,z+.4,w*.285,.25,.11,0x604a46);
   b(x+i*w*.305-.36,1.4,z+.38,.035,2,.03,0x477888,0,0,-.25);
 }
 b(x,3,z+.32,w,.96,.52,0x192336);
 b(x,3,z+.6,w*.96,.82,.09,0x2b2026);sign(text,x,3,z+.66,w*.925,.76,color,"#ffe5ac");
 for(let i=0;i<6;i++)b(x-w*.43+i*.172*w,2.46,z+.55,w*.14,.08,.13,gold);
 surface(x,2.46,z+.64,w*.92,.034,0xffbd54);
 glow(x,2.46,z+.71,w*1.12,0xff9247,.22,.32,false);
 glow(x,.04,z+1.2,w,0xfca54a,.14,.63);
}
export function caseSign(s:Set3D,x:number,z:number,w:number,label:string,y=2.44){
  const {b,sign,glow}=s;
  b(x,y,z,w+.12,.8,.27,0x161e28);
  sign(label,x,y,z+.15,w,.66,"#143b36","#87f8ca");
  glow(x,y,z+.22,w*1.4,0x46ffd0,.13,.4,false);
}
export function kiosk(s:Set3D,x:number,z:number,accent=0xa34832){
 const {b}=s;s.ao(x,z,4.7,1.9);
 b(x,.54,z,3.6,1.08,1.04,accent);b(x,1.13,z,3.8,.15,1.15,0xdbcaa4);
 b(x,.27,z+.53,3.56,.13,.07,0x7b392e);
 b(x+.8,1.4,z,.82,.55,.48,0x1e262e);
 b(x+.8,1.62,z,.89,.54,.12,steel,.22);
 b(x-.84,1.28,z+.06,1,.13,.52,0xe4b584,.14);
 b(x-.64,1.39,z+.06,.67,.08,.35,0xdcd7c9,-.28);
 for(const a of [-1.6,1.6])b(x+a,1.65,z,.08,3.3,.08,0xddb278);
 for(let i=-5;i<=5;i++)b(x+i*.34,3.35,z,.34,.16,1.41,i%2!==0?accent:0xe3d2ae,0,.15);
}
function escalator(s:Set3D){
 const {b,drum,along,glow,sign,surface}=s;
 s.tiles(28,20,0x6d7178,1.31,0x2d3744);s.wall(0x634b47,0x24252e,-6.44,4.8);
 s.zoom=16.1;s.center=[-.55,.2];s.height=14;s.yaw=.205;
 // Down escalator at the near comb plate; the second lane is shuttered.
 for(let lane=0;lane<2;lane++){
   const x=-1.58-lane*3.29;
   b(x,.76,-4,2.92,1.46,6.9,ink,0,.386);
   b(x,.16,-.68,2.92,.36,1.25,0x303849);
   s.ao(x,0,4.22,1.82);
   for(const side of [-1,1]){
     const rail=x+side*1.41;
     along(V(rail,.45,-.21),V(rail,3.42,-7.2),.34,0x273747);
     b(rail,2.05,-3.53,.19,.96,7.36,0x6c8b92,0,.41);
     along(V(rail,1.1,-.13),V(rail,4.08,-7.09),.19,0x161b2a);
     along(V(rail,.85,-.13),V(rail,3.8,-7.09),.046,0xc49f68);
     b(rail,.52,.04,.29,1.02,.72,0x435462);
     b(rail,1.07,.08,.3,.13,.76,0x1f222b);
     b(rail,.8,.41,.23,.36,.08,0x899595);
     b(rail,.6,.47,.13,.06,.04,0xffb244);
   }
   for(let i=0;i<18;i++) {
     const z=-.21-i*.416;
     b(x,i*.178+.06,z,2.62,.18,.424,i%2?0x435263:0x56626c);
     b(x,.154+i*.178,z+.18,2.58,.022,.048,0xffb744);
     b(x,.125+i*.178,z+.21,2.58,.03,.012,0x252e37);
     for(let j=-3;j<=3;j++)b(x+j*.29,.151+i*.178,z,.018,.012,.37,0x313b44);
   }
   b(x,.05,.35,2.92,.1,.65,0x34424f);
   for(let j=-19;j<=19;j++)b(x+j*.065,.1,.4,.036,.013,.36,0xeeb854);
   if(lane===0){
     s.track("tread",x,0,0,()=>{
       for(let i=0;i<17;i++){b(0,.172+i*.178,-.04-i*.416,2.5,.014,.036,0xf5bb67)}
     });
     b(-.14,.87,.49,.34,.33,.15,0xfcd378);
     drum(-.14,.88,.595,.22,.11,0xf12e28,half);
     glow(-.14,.88,.74,1.1,0xff1a16,.32,1,false);
     sign("急停",-.15,.52,.51,.6,.28,"#8c1b1c","#ffe4b9");
   }else{
     b(x,.64,.43,2.77,.2,.1,0xe7a637);
     sign("检  修  中",x,.8,.52,1.65,.5,"#532b1f","#ffb75d");
   }
 }
 for(const x of [-8.9,.56,8.48]){
   b(x,2.22,-5.68,.84,4.44,.98,0x886e59);
   for(let i=0;i<6;i++)b(x-.34+i*.14,2.1,-5.16,.04,3.7,.08,0x452f30);
   for(const y of [.31,3.96])b(x,y,-5.68,.98,.21,1.06,gold);
 }
 storefront(s,4.42,-5.67,6.7,"玉 华  ·  百 货","#70282c");
 b(1.92,1.43,-2.83,3.04,2.86,.2,0xb68651,.04);
 b(1.92,1.43,-2.69,2.79,2.65,.11,0x0f2030,.04);
 surface(1.92,1.43,-2.58,2.67,2.5,0x204052,1,0,.04);
 for(const x of [.97,1.22,2.64])b(x,1.42,-2.51,.044,2.34,.01,0x3c6372,0,0,-.245);
 sign("冬季 · 新品",1.9,2.54,-2.47,2.68,.45,"#202b3e","#f6d394");
 s.plant(5.23,-2.3);s.bin(4.57,-2.08);
 kiosk(s,8.04,-1.1);
 for(let i=0;i<3;i++)b(-1.2,.008,1+i*.21,7,.012,.049,0xc7b28c);
 for(const x of [-7.18,-6.98,5.28,5.48])b(x,.006,.2,.087,.015,13.4,0xa5855d);
 s.sign("← 出 口",3.9,.025,2.26,2.35,.76,"#425353","#c4dcc0",-half);
 s.plant(-6.4,2.46,1.39);s.plant(-7.87,2.53,1.05);
 s.track("fence",-5.15,0,4.6,()=>{
    for(let i=0;i<4;i++){drum(i*1.8,.42,0,.135,.84,gold);drum(i*1.8,.07,0,.55,.14,0x482d2c);
      if(i<3)b(i*1.8+.9,.86,0,1.79,.08,.08,0x9f2427)}
 });
 s.light(1.71,3.2,-1.65,0xffa04d,13,7.9);
 s.light(-3,3.2,1.6,0x85cdff,10,9);s.glow(-2,.05,3.31,7.5,0x63acec,.103);
 s.glow(3,.025,-1.4,4.32,0xff8032,.25,1.27);
}
function shoes(s:Set3D){
 const {b,drum,glow,sign}=s;
 s.tiles(28,19,0x696076,1.07,0x2c3346);s.wall(0x573441,0x2c2438);
 s.center=[-.23,-.03];s.zoom=16.56;s.height=13.6;s.yaw=-.14;
 const rack=(x:number,z:number,w:number,levels=3)=>{
   s.ao(x,z,w+1,1.95);
   b(x,.35*levels,z-.35,w,.7*levels,.13,0x482838);
   for(let l=0;l<levels;l++){
     const y=.23+l*.66;b(x,y,z,w,.136,.92,0xb77854);
     for(let i=0;i<Math.floor(w/1.04);i++){
       const u=x-w*.5+.46+i*1.07;
       const tone=[0xd0483d,0x5ba4aa,0xebe1c3,0x4d3035,0xd8985d][(i+l)%5];
       b(u,y+.14,z,.76,.12,.35,0xf7c999,-.33);
       b(u,y+.3,z,.7,.19,.365,tone,-.33);
       b(u-.18,y+.44,z-.05,.35,.19,.35,tone,-.33);
     }
   }
   for(const q of [-1,1])b(x+q*w*.5,.34*levels,z,.07,.68*levels+.26,.9,steel);
 };
 for(const x of [-6.15,6.15]){
   rack(x,-4,4,4);sign("童 鞋",x,3.11,-3.88,3.9,.72,"#692b38","#ffdab1");
   s.plant(x,-1.85);
 }
 b(0,1.82,-4.46,7.35,3.68,.44,0x101c2b);
 for(let i=-3;i<=3;i++){
   b(i,1.77,-4.03,.963,3.45,.13,i%2?0x2b4c5e:0x203349);
   b(i,1.74,-3.93,.021,3.04,.033,0x739199,0,0,-.25);
 }
 b(0,.17,-2.22,7.47,.34,.5,0x7395a2);
 for(const x of [-3.7,3.7])b(x,1.82,-2.22,.24,3.8,.51,gold);
 b(0,3.42,-2.22,7.68,.73,.52,0x802b37);
 sign("百 步  ·  鞋 业",0,3.43,-1.938,7.4,.63,"#852e31","#ffd8a9");
 s.surface(0,1.69,-2.15,7.2,2.76,0x6bacbb,.25);
 for(const x of [-3.1,-2.89,1.64,1.86,2.51]){
   b(x,1.65,-2.106,.042,2.67,.028,0x79a4b5,0,0,-.334);
 }
 s.track("shade",0,3,-1.94,()=>{
   b(0,-1.4,0,7.18,2.83,.15,0x874331);for(let i=0;i<12;i++)b(0,-.15-i*.222,.1,7.15,.042,.1,0xc87b54);
 });
 s.track("rail",3.88,0,.5,()=>rack(0,0,2.84,2));
 s.track("bench",-2.9,0,.7,()=>{
   b(0,.59,0,2.37,.3,.83,0xc47444);b(0,.31,0,2.05,.52,.68,0x553640)
 });
 rack(-6.45,2.2,3.51,2);kiosk(s,7.58,2.32,0x427c74);
 for(let i=0;i<6;i++)drum(-6.72+i*.55,.1,3.18,.31,.2,0x814f4f);
 glow(0,.04,-1.1,6.8,0x38bdd7,.23,.58);
 s.light(.3,2.6,-1.87,0x72dffe,11.85,6);
 s.light(-4.35,3.55,1.15,0xff9d46,13,7);
}
export function buildRoom(room:string){
 const s=new Set3D(room);
 if(room==="中庭扶梯")escalator(s);
 else if(room==="鞋店橱窗")shoes(s);
 else if(!workRooms(s))otherRooms(s);
 return s.bake();
}

