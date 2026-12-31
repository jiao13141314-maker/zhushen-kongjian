import {Set3D,half} from "./kit";
import {caseSign,kiosk} from "./rooms";
import {vehicle,finale} from "./outside";
const gr=0x71828a,cream=0xf0c991,amber=0xe6ad43,iron=0x303444,red=0x9d3324;
function door(s:Set3D,x:number,z:number,sign:string,open=false,width=3.35){
 const {b}=s;
 b(x,1.63,z,width+.34,3.26,.51,iron);
 b(x,1.51,z+.23,width,3,.21,open?0x070e1b:0x314c51);
 for(const dx of [-1,1]){
   b(x+dx*width*.5,1.5,z+.37,.14,3.05,.16,gr);
   if(!open){
     b(x+dx*.45,1.99,z+.45,.61,.71,.086,0x172836);
     b(x+dx*.16,1.02,z+.42,.075,.42,.16,cream);
   }
 }
 if(!open)b(x,1.4,z+.34,.056,2.8,.1,iron);
 caseSign(s,x,z+.52,width*.78,sign,3.07)
}
function pipes(s:Set3D,x:number,z:number,w:number,n=3,y=2.88){
 const {b,drum}=s;
 for(let i=0;i<n;i++){
   drum(x,y-i*.29,z,.184,w,i===0?red:gr,0,half);
   for(let j=x-w/2+.36;j<x+w/2;j+=1.44)b(j,y-i*.29,z,.132,.246,.264,0x4e5464);
 }
}
function wash(s:Set3D,x:number,z:number,w:number,d:number,key="water"){
 // Opaque patches on the floor, with thin contours to make a break in the water legible.
 const {b,rand}=s;
 s.track(key,x,.029,z,()=>{
   s.surface(0,.001,0,w,d,0x287c9f,.39,-half);b(0,.005,0,w*.99,.008,d*.95,0x345667);
   for(let i=0;i<120;i++){
     const a=(rand()-.5)*w,u=(rand()-.5)*d;
     b(a,.013,u,.08+rand()*.52,.007,.025+rand()*.04,
       [0x4289a3,0x31506c,0x5f919d,0x387f8c,0x52778b][i%5],.056)
   }
   for(let j=0;j<22;j++)for(const side of [-1,1]){
     b((j+.5-11)*w/22,.008,d*(.46+.036*rand())*side,w/21,.012,.09+rand()*.22,0x357894)
   }
   s.glow(.5,.04,0,w*.75,0x4dc3e5,.23,.48)
 });
}
function diner(s:Set3D){
 const {b,drum,sign,glow}=s;s.tiles(27,19,0x705c55,1.1);
 s.wall(0x64504a,0x644637,-5.4);s.center=[0,.12];s.zoom=17.11;s.yaw=.12;
 for(let i=-2;i<=2;i++) {
   const x=i*4.75;
   const color=i%2?0x33746e:0xae3e29;
   b(x,1.91,-4.96,4.46,2.98,.45,0x402c2b);
   b(x,1.63,-4.66,4,1.85,.2,0x5d5854);
   for(let j=0;j<12;j++)b(x,1+j*.129,-4.51,3.97,.036,.05,0x37333c);
   b(x,3.06,-4.64,4.54,.87,.73,color);
   sign(["豆 花","砂锅  ⑥","刘记 · 拉面","煎 饼 铺","日 用"][i+2],x,3.06,-4.22,4.32,.71,i%2?"#1b4c49":"#831a0f","#ffdea0");
   b(x,.51,-4.33,4.4,1.02,.94,color);
   b(x,1.1,-4.29,4.59,.16,1.16,0xc9ac88);
   for(let j=0;j<3;j++)drum(x-.62+j*.56,1.29,-4.3,.36,.22,0xb4b3ae);
   glow(x,2.62,-4.17,4.37,0xff991f,.21,.41,false);
 }
 const table=(x:number,z:number,top:boolean)=>{
   b(x,1.09,z,2.88,.14,1.4,0xbb7751);b(x,1,z,2.86,.06,1.38,iron);
   for(const a of [-1,1])for(const u of [-1,1]){
     b(x+a*1.12,.51,z+u*.52,.09,1,.09,gr);
     if(top)b(x+a*1.03,1.96,z+u*.36,.095,.9,.09,0x343745)
   }
   if(top)for(const a of [-1,1]){
     b(x+a*.78,1.36,z,.75,.19,.86,0xa44432);b(x+a*.48,1.94,z,.09,.99,.53,iron);
   }else {
     drum(x-.48,1.24,z,.52,.184,0xf2ede1);drum(x+.18,1.26,z+.23,.42,.195,0xc55736)
   }
 };
 for(let i=-1;i<=1;i++)for(const a of [-1,1])table((i===0?6.91:6.13)*a,2.65*i,i!==-1);
 s.track("table",-.62,0,-.62,()=>table(0,0,false));
 s.track("scrub",3.47,0,-.81,()=>{
   b(0,.67,0,1.29,1.05,1.7,0x3385a1);b(0,1.19,.08,1.23,.26,1.26,0x92d7d0);
   b(0,.19,.91,2.02,.15,.33,0x18222e);b(0,1.41,-.87,1.1,.6,.09,0x2c3d42,0,-.26);
   for(const dx of [-.59,.59])drum(dx,.3,0,.54,.24,iron,0,half)
 });
 wash(s,-.56,.15,7.4,3.96);
 s.light(-2,3.3,1,0xff943c,12,8);s.light(3.34,2,-2.7,0x46d4ed,11,8);
}
function stair(s:Set3D){
 const {b,sign,glow}=s;
 s.tiles(25,19,0x57605c,1.4);s.wall(0x384644,0x282e32,-5.6);s.height=17.5;
 b(0,.84,-5.21,24,1.68,.33,0x335552);
 for(const side of [-1,1]){
   const dx=side*4.36;
   for(let j=0;j<8;j++){
     b(dx,j*.225,-.66-j*.532,4.32,.27,.55,0x758082);
     b(dx,j*.225+.129,-.44-j*.532,4.29,.034,.071,cream);
     for(const end of [-1,1])b(dx+2.1*end,j*.225+.56,-.54-j*.53,.075,1.1,.075,0x224443);
   }
   for(const end of [-1,1])b(dx+end*2.1,1.95,-2.41,.15,.17,4.64,0xd29655,0,.403);
   door(s,dx,-5.14,side<0?"← 监控室":"机房 →",true,3.97);
 }
 b(0,1.66,-3,3.98,3.32,3.8,0x344542);b(0,3.36,-3,4.02,.23,3.8,0x4f625b);
 sign("4F",0,2.64,-1.04,2.16,1.08,"#253b41","#c9f0de");
 s.track("door",-.76,0,.06,()=>{
   b(0,1.28,0,2.07,2.56,.17,0x8d412d);b(0,1.2,.15,1.75,.148,.13,0xcbae6b);
   b(0,1.91,.12,.59,.66,.04,0x262d34);
 });
 b(.58,.036,.86,3,.06,1.67,0x1a252a);
 for(let j=0;j<10;j++)b(.58,.072,.187+j*.15,2.78,.023,.048,0x303637);
 glow(0,.08,1.34,5,0x47e2d7,.21);
 s.stripe(0,3.4,11.82);pipes(s,8,-2,4.5,2);
 s.light(0,3.89,1.72,0x80ffda,10,8)
}
function watch(s:Set3D){
 const {b,sign,glow}=s;s.tiles(24,17,0x33455b,1.11);s.wall(0x25364a,0x171d27);
 s.zoom=14.35;s.yaw=-.18;s.height=12.2;s.center=[0,-.25];
 for(let i=0;i<6;i++){
   const x=(i%3-1)*2.73,y=1.39+1.54*Math.floor(i/3),z=-3.52;
   b(x,y,z,2.72,1.54,.67,0x101627);
   s.track("monitor",x,y,z+.36,()=>{
     const bg=i===1?0x346d67:0x174756;
     s.surface(0,0,0,2.55,1.4,bg);
     for(let n=-2;n<3;n++)b(n*.44,-.07,.02,.008,1.2,.012,0x33747e);
     for(let n=-3;n<4;n++)b(0,n*.183,.02,2.46,.017,.02,0x245868);
     for(let f=-1;f<=1;f++)b(f*.6,.1,.037,.22,.42,.031,0x749b9c);
     sign(["北梯","机房","泵房","货梯","连廊","鞋店"][i],-.83,.45,.07,.76,.34,"#0e302f","#8cffdd");
     s.surface(1.04,.55,.053,.089,.077,i===4?0xe34d2f:0x71e7c7)
   });
 }
 b(0,.44,-2.31,8.68,.9,1.75,0x1f2631);
 b(0,1.04,-2.31,8.91,.26,1.76,0x46525c,0,.11);
 for(let i=-5;i<=5;i++){
   b(i*.65,1.19,-2.38,.48,.06,.56,0x172633,0,.11);
   for(let a=-1;a<=1;a++)b(i*.65+a*.13,1.25,-2.39,.074,.08,.068,[0xe76248,0x7bbb64,0xe9ad4c][a+1])
 }
 for(const a of [-1,1]){
   const x=a*5.28;b(x,1.46,-3.21,1.87,2.92,1.16,0x202b38);
   for(let i=0;i<10;i++){b(x,.24+i*.27,-2.6,1.61,.17,.18,0x364451);
    s.surface(x-.45,.25+i*.27,-2.47,.24,.04,i%3?0x50dea6:0xf6995e)}
   s.plant(x,2.47,.83);s.bin(x,.67);
 }
 glow(0,2.01,-3.03,9.01,0x46e3fa,.19,.43,false);
 s.light(-2,2.74,-1.33,0x3fdaff,14,7.56);
 s.light(4.3,2.3,.24,0xf36b44,7,7)
}
function pump(s:Set3D){
 const {b,drum,sign}=s;
 s.tiles(26,19,0x4b4d4b,1.64);s.wall(0x46555b);
 s.zoom=15.4;s.yaw=.1;s.center=[0,-.46];
 door(s,2,-4.89,"卷帘机房",true,5.4);
 s.track("gate",2,0,-2.42,()=>{
   for(let i=0;i<14;i++){b(0,.14+i*.246,0,5.48,.227,.235,i%2?0x785949:0x5c5554)}
   b(0,.05,0,5.65,.155,.42,0x302d34);
   for(let i=-5;i<6;i++)b(i*.462,.24,.145,.238,.26,.06,amber,0,0,-.42);
 });
 for(const i of [-.87,4.86])b(i,1.78,-2.42,.31,3.56,.47,gr);
 for(const x of [-5.65,-3.41]){
   b(x,1.53,-3.41,2.06,3.06,1.37,0x52616c);
   b(x,1.44,-2.68,1.75,2.55,.06,0x374859);
   for(let j=0;j<3;j++)b(x-.42+.42*j,2.31,-2.59,.31,.31,.19,j===1?red:amber);
   sign(x<-5?"高压危险":"总 闸",x,1.78,-2.61,1.33,.53,"#72221b","#ffd592");
   b(x,1.13,-2.53,.85,.16,.33,red)
 }
 pipes(s,-4.4,-4.28,7,3,3.48);
 s.track("wheel",1.24,1.07,-2.85,()=>{
   drum(0,0,0,.23,.71,amber,half);
   for(let j=0;j<10;j++)b(.54*Math.cos(.628*j),.54*Math.sin(.628*j),.32,.14,.39,.13,red,0,0,.628*j);
   for(let j=0;j<3;j++)b(0,0,.3,.079,1.01,.1,red,0,0,1.047*j);
 });
 for(let j=-7;j<=7;j++)b(-.28+j*.19,.045,.93,.131,.062,1.18,0x1e323b);
 wash(s,-.17,1.17,4.3,1.76);
 s.stripe(1.6,-.91,6.97);s.light(2.98,2.12,-1.49,0xf25227,12,7.1);
 s.light(-3.6,2,.22,0xa2dfe9,7,4.55);
}
function bridge(s:Set3D){
 const {b,glow,surface}=s;
 s.yaw=-.149;s.height=20.4;s.zoom=17.7;s.center=[.12,.14];s.tone=.8;
 // Storeys are at their true elevation. A fall disappears behind the rim of the next balcony.
 b(0,-10,-4,30,.5,44,0x132137);
 for(let level=1;level<=3;level++){
   const y=-level*3.4;
   b(0,y,-8.4,30,.61,3.5,0x293949);b(0,y+.47,-6.7,30,.45,.08,0xa1765b);
   for(let j=-7;j<=7;j++)b(j*1.8,y+1.03,-6.62,.055,1.74,.05,gr);
   b(0,y+1.45,-6.66,30,.081,.083,0xd19e46);
   for(let side=-1;side<=1;side+=2){
     b(side*9,y,-1,5,.44,14,0x233449);b(side*6.52,y+1,-1,.13,1,14,0x646266);
   }
   for(let j=-8;j<=8;j++)b(j*1.18,y-.48,-6.66,.7,.07,.1,0xf2aa67);
 }
 for(const side of [-1,1]){
   b(8.74*side,-.18,0,5.5,.35,8.2,0x62737b);
   for(let i=0;i<5;i++)b(6.84*side,-.019,i*1.44-2.88,1.32,.013,1.42,0x817b6d);
   for(let i=0;i<8;i++){
     const x=(i-3.5)*1.52;
     if(i===3||i===4){
       s.track("cracked",x,-.06,side*1.07,()=>{
         surface(0,.06,0,1.42,2.07,0x52a7b9,.54,-half);
         b(-.45,.075,0,.037,.014,1.89,0x8ddae7,.26);
         b(.19,.075,-.24,.027,.014,.63,0x8ddae7,-.62);
       },i*side);
     }else surface(x,0,side*1.07,1.44,2.09,0x468495,.65,-half);
     b(x-.761,-.105,side*1.07,.111,.24,2.24,gr);
     b(x,-.12,side*2.16,1.54,.25,.17,0x386371);
     b(x-.73,.52,side*2.18,.085,1.08,.11,0x8a9eaf);
   }
   b(0,1.13,2.15*side,12.28,.092,.112,0xd1ab77);
   b(0,.68,2.15*side,12.28,.06,.076,gr);
   b(5.9*side,1.23,-2.87,.61,2.57,.75,0x304d67);
   glow(5.9*side,2.29,-2.57,2.46,0x71dcce,.43,.77,false);
   s.sign("4F",5.9*side,1.83,-2.45,.85,.76,"#173456","#cee4cb");
 }
 b(0,-.13,0,12.24,.21,.11,gr);
 s.track("basket",0,-.7,-.33,()=>{
   b(0,0,0,3.28,.19,1.55,0x8b654f);b(0,.37,.68,3.33,.66,.14,0xea9f34);
   for(const side of [-1,1])b(side*1.59,2.65,-.56,.04,5.42,.04,gr);
 });
 s.light(0,2,.08,0x60ccff,11,7.4);s.light(-4,-1,-1,0x53a7ff,12.4,9.5);
}
function beds(s:Set3D){
 const {b,sign,glow}=s;s.tiles(25,18,0x644d55,1.94);s.wall(0x513541);
 s.center=[-.4,-.37];s.zoom=16.22;s.yaw=-.27;
 for(let i=-3;i<=3;i++){
   const x=i*2.94;
   b(x,2,-4.97,2.88,4,.32,0x653147);
   for(let j=0;j<6;j++)b(x-.94+j*.33,1.52,-4.75,.17,3,.16,j%2?0x9c4450:0x7b3841);
   b(x,2.49,-4.55,2.89,.11,.22,0xde9c54)
 }
 sign("婚 庆 床 品    ·    清 仓",0,3.19,-4.57,6.58,.94,"#8e212f","#ffd9a5");
 const bed=(x:number,z:number,col:number)=>{
   b(x,.32,z,2.72,.63,3.44,0x4c3142);b(x,.82,z,2.89,.41,3.57,0xdbc0ac);
   b(x,1.11,z+.52,2.94,.25,2.72,col);b(x,1.19,z-.47,2.94,.23,.25,cream);
   b(x,1,z-1.81,2.86,1.58,.15,0x633a31);
   for(const j of [-1,1]){b(x+j*.67,1.12,z-1.24,1.19,.28,.81,0xf7dcbf,-.08*j);
     b(x+j*1.43,.95,z+.55,.18,.51,2.56,col)}
 };
 bed(-5.91,-2.14,0xa83034);bed(5.73,-1.85,0x3b606d);bed(6.16,3.25,0xb05e54);
 s.track("bed",-4.12,0,2.16,()=>bed(0,0,0x993643));
 s.track("standing",-.24,0,-2.82,()=>{
   b(0,1.63,0,2.64,3.17,.18,0x9b642d);b(0,1.64,.13,2.33,2.85,.12,0x244150);
   for(const a of [-1.16,1.16])b(a,.16,0,.19,.28,1.27,0x54343b);
   b(0,1.51,.213,.061,2.61,.05,0x517b89,0,0,-.29)
 });
 s.track("sheet",-.24,3.3,-2.45,()=>{
   for(let i=-5;i<=5;i++)b(i*.26,-1.54,Math.abs(i%2)*.072,.29,3.1-s.rand()*.32,.13,i%2?0xe8e2cc:0xd2cbbb)
 });
 s.light(-2.8,3.42,-2,0xff983c,17,7);glow(2,.024,0,5,0xff964d,.23);
}
function stores(s:Set3D){
 const {b,drum,sign}=s;s.tiles(23,18,0x595b62,1.12);s.wall(0x394250);
 s.yaw=.18;s.zoom=17.2;s.center=[-.34,-.13];
 door(s,1,-4.76,"B1 · 货 梯",true,4.1);
 for(const a of [-1,1]){
  for(let i=0;i<3;i++){
    const z=-3.4+i*3.51,x=6.31*a;
    const group=()=>{
     for(const dx of [-1.42,1.42])for(const dz of [-1.53,1.53])b(dx,1.36,dz,.125,2.72,.125,0x474f66);
     for(let l=0;l<2;l++){
       b(0,.22+l*1.36,0,2.99,.17,3.19,0xb45a2b);
       for(let k=0;k<4;k++){
         const u=(k%2-.5)*1.36,v=(Math.floor(k/2)-.5)*1.29;
         const h=.54+.71*s.rand(),y=.296+l*1.36+h*.5;
         b(u,y,v,1.18,h,1.19,[0xab774f,0xd1a775,0x90593a,0x916955][(l+k+i)%4]);
         b(u,y,v,.14,h+.024,1.21,0xc6a97e);
       }
     }
    };
    if(i===1&&a===1)s.track("hinge",x,0,z,group);
    else s.track("shelves",x,0,z,group)
  }
 }
 s.track("cage",-1.7,0,-.09,()=>{
   b(0,.41,0,2.46,.25,1.37,gr);b(0,1.28,-.67,2.44,1.76,.08,0x325768);
   for(const x of [-1,1])for(const z of [-.54,.54])drum(x,.19,z,.41,.16,iron,half);
   for(let i=-5;i<=5;i++)b(i*.221,1.36,.63,.047,1.86,.06,gr);
   for(let i=0;i<4;i++)b(0,.54+i*.56,.62,2.4,.064,.08,gr);
   b(-.53,.95,0,1.15,.85,1.14,0xaf7449);
 });
 s.stripe(1,-3.31,4.4);
 sign("退 货 区",-.55,.032,2.92,3.13,.72,"#334250","#e2c499",-half);
 s.light(-.75,3.18,-1.29,0xf5ad5f,12.13,8.66)
}
function lift(s:Set3D){
 const {b,sign,surface}=s;s.zoom=12.51;s.height=14;s.tone=.6;s.yaw=.095;
 s.tiles(16,14,0x333742,1.2,0x161c25);s.wall(0x525969,0x20232d,-3.98,4.21);
 b(0,.033,.02,9.87,.048,7.35,gr);
 for(let i=-8;i<=8;i++)b(0,.069,i*.44,9.78,.014,.042,0x505966);
 for(const side of [-1,1]){
   b(5.32*side,1.46,-.32,.88,3.13,7.96,0x273040);
   b(4.9*side,1.16,-.24,.26,.17,7.54,amber);
   b(side*3.55,1.97,-3.65,.22,3.96,.26,0x272937);
   for(let i=0;i<9;i++)b(side*(4.86-i*.115),.85,3.6,.089,1.7,.149,gr,0,0,i%2?.23:-.23)
 }
 for(let i=-4;i<=4;i++){
   b(i*.748,1.96,-3.51,.715,3.81,.16,i%3===0?0x466076:0x41536a);
   b(i*.748-.07,1.99,-3.41,.056,3.47,.01,0x799fb5,0,0,-.119);
 }
 b(-4.11,1.81,-3.46,.89,2.08,.25,iron);sign("↓ 1",-4.12,2.46,-3.24,.73,.49,"#36171c","#ff6841");
 for(let j=0;j<5;j++)s.drum(-4.11,2.07-j*.25,-3.25,.18,.13,j===2?red:cream,half);
 surface(0,3.35,-3.37,6.74,.11,0xff5f3a);s.glow(0,3.3,-3.2,8,0xff4d26,.47,.31,false);
 s.track("empty_shoes",.67,.2,-1.55,()=>{
   for(const x of [-.24,.24]){b(x,0,0,.38,.272,.81,0xece3cb,-.15);b(x,.13,-.16,.34,.14,.39,0xffffe6)}
 });
 s.light(-3,3,-.73,0xff3641,14,8);s.light(3,2.8,-1.4,0x92d9fa,14,6.95);
}
export function workRooms(s:Set3D){
  switch(s.room){
    case "美食街":diner(s);break;
    case "消防楼梯":stair(s);break;
    case "监控室":watch(s);break;
    case "卷帘机房":pump(s);break;
    case "玻璃连廊":bridge(s);break;
    case "床品区":beds(s);break;
    case "仓库":stores(s);break;
    case "货梯":lift(s);break;
    default:return false
  }
  return true
}
export function otherRooms(s:Set3D){
 if(s.room==="地下车库"||s.room==="洗车房")vehicle(s,door,pipes,wash);
 else finale(s,door,wash,kiosk);
}
