import {Set3D,half} from "./kit";
type Gate=(s:Set3D,x:number,z:number,sign:string,open?:boolean,width?:number)=>void;
type Pipes=(s:Set3D,x:number,z:number,w:number,n?:number,y?:number)=>void;
type Wet=(s:Set3D,x:number,z:number,w:number,d:number,key?:string)=>void;
type Store=(s:Set3D,x:number,z:number,tone?:number)=>void;
const grey=0x546375,iron=0x19222e,white=0xc6bfa7,orange=0xde8332;
function van(s:Set3D,x:number,z:number,yaw:number){
 const {b,drum,glow}=s;
 s.track("van",x,0,z,()=>{
   b(0,.53,0,2.8,.4,5.52,iron);
   b(0,1.65,-.95,2.86,2.29,3.84,white);
   b(0,1.44,1.85,2.69,1.97,1.89,0xd8d6c8);
   b(0,1.83,2.78,2.43,.99,.26,0x192b38,0,-.25);
   b(0,1.353,2.99,2.74,.31,.52,white);
   b(0,.89,3.16,1.39,.53,.23,0x303944);
   b(0,.53,3.19,2.71,.24,.38,iron);
   for(const a of [-1,1]){
     b(a*1.33,1.91,1.94,.14,.85,1.41,0x203946);
     b(a*1.48,1.55,-.96,.033,.28,3.81,orange);
     b(a*1.51,1.79,2.44,.39,.32,.18,grey);
     for(const j of [-2.18,2.06]){
       drum(a*1.36,.49,j,1.11,.38,iron,0,half);
       drum(a*1.56,.49,j,.54,.1,grey,0,half)
     }
     b(a*1.08,.995,3.12,.41,.34,.23,0xe9d181);
     s.surface(a*1.08,.995,3.25,.4,.24,0xfff0ad);glow(a*1.08,.99,3.32,2.81,0xffd375,.5,.76,false);
     glow(a*1.08,.1,5.68,2.46,0xeca74f,.41,2.3)
   }
   s.ao(0,0,4.6,7.9)
 },yaw).rotation.y=yaw;
}
function post(s:Set3D,x:number,z:number,txt:string){
 const {b,sign}=s;
 b(x,2,z,1.16,4,1.2,0x4c5359);
 b(x,1.42,z,1.18,.91,1.22,0x904127);
 for(let i=0;i<3;i++)b(x,.25+i*.32,z+.63,1.18,.09,.12,0xd79f52);
 sign(txt,x,2.45,z+.65,1.04,.71,"#702719","#eedec7")
}
export function vehicle(s:Set3D,door:Gate,pipes:Pipes,wet:Wet){
 const {b,sign,glow}=s;
 s.tiles(27,20,0x424855,2.27);s.wall(0x30384b,0x172333,-6);s.center=[0,0];
 s.tone=.83;s.zoom=17.78;s.height=15.6;
 pipes(s,0,-5.5,23,2,3.28);
 if(s.room==="地下车库"){
   s.yaw=.29;
   post(s,-7.21,-2.45,"B1");post(s,6,-3.48,"B1");post(s,8.38,3.88,"13");
   for(let i=-3;i<=3;i++){
     b(3.74*i,.012,-1.31,.11,.02,6.88,0xd2a75b);
     b(3.74*i+1.87,.011,-4.81,3.7,.02,.09,0xd2a75b);
     for(const a of [-1,1])b(3.74*i+1.86+a*.77,.11,-4.14,.78,.23,.21,0x171b24);
   }
   for(let i=-3;i<=3;i++)b(3.7*i,.033,3.68,1.66,.04,.18,0xc2a15b);
   door(s,5.24,-5.52,"东门 →",true,4.36);
   sign("B1   /   卸货区",-2.65,2.4,-5.29,3.17,.76,"#992b1b","#ffddb1");
   van(s,-2.83,-2.13,-.32);
   wet(s,1.04,.5,7.22,3.55);
   s.light(-4.25,3.49,2.36,0xffc374,10,6.2);s.light(3.16,2.7,-.71,0x54d8ef,11,7);
 }else{
   s.yaw=-.155;s.height=14;
   for(const a of [-1,1]){
     b(a*3.87,2.11,-1,.91,4.22,2.03,0x13617a);b(a*3.87,1.09,-1,.94,.42,2.05,0x85c5ba);
     b(a*3.87,1.67,.08,.54,.62,.3,0x172938);
     s.drum(a*3.87,1.79,.28,.24,.2,0xdf3834,half);
     b(a*4.78,.16,.52,.23,.29,9.68,grey);
     for(let j=0;j<12;j++)b(a*5.65,.026,-3.6+j*.75,1.41,.025,.27,0x263347);
     s.track("brush",a*2.54,0,.14,()=>{
       s.drum(0,1.8,0,.19,3.65,grey);
       for(let i=0;i<15;i++){
         const color=[0x1679b3,0x164e9e,0x93dcdb,0x34457b][Math.floor(i/3)%4];
         for(let n=0;n<5;n++)b(0,.24+.21*i,0,1.6+s.rand()*.43,.19,.41,color,n*.63+i*.35);
       }
     },a)
   }
   b(0,4.08,-1,8.83,.91,2.05,0x13617a);
   sign("自动洗车    禁止下车",0,4.09,.065,6.11,.68,"#0d415c","#b8ffe9");
   s.track("arm",-4.2,.99,1.35,()=>{
     b(3.98,0,0,7.95,.23,.23,0xffebc5);
     for(let j=0;j<7;j++)b(.62+j*1.16,0,0,.53,.25,.25,0xbf3238);
   });
   for(let j=0;j<17;j++)b(j*.47-3.82,1.66,-3.54,.44,3.29,.13,j%2?0x174754:0x236075);
   wet(s,.11,.56,7.97,4.36);
   glow(-1,.095,1.29,5.69,0x24bbf1,.19);
   s.light(-3.43,2.97,1.25,0x49c5fb,19,6.2);
   s.light(3.67,3.46,2.69,0xff6e42,11.3,7.8);
 }
}
export function finale(s:Set3D,door:Gate,wet:Wet,kiosk:Store){
 const {b,glow,sign}=s;
 if(s.room==="卸货坡道"){
   s.tiles(26,19,0x515668,2.18);s.wall(0x303c4c,0x25324d,-4.73,4.27);s.yaw=.175;s.zoom=17.2;
   for(const a of [-1,1]){
     b(a*5.8,.87,0,1.22,1.74,14,0x424856);
     b(a*5.8,1.75,0,1.26,.16,14,0xb09265);
     for(let i=0;i<13;i++)b(a*5.8,1.85,i-5,.86,.079,.48,iron,-.35);
     post(s,4.73*a,-3.44,"出口");
     b(a*3.77,.01,1.34,.083,.013,8.16,orange)
   }
   s.surface(0,1.57,-4.45,8.6,3,0xfcd79d);
   s.track("exit",0,0,-3.38,()=>{
    for(let j=0;j<15;j++)b(0,.124+.23*j,0,8.8,.222,.34,j%2?grey:0x6b707f);
    b(0,.13,0,8.83,.2,.39,iron);
   });
   b(0,3.91,-3.39,9,.91,.88,0x182336);sign("东 门    ↑    限高 3 米",0,3.94,-2.89,5.66,.72,"#174842","#c6ffdd");
   for(let i=0;i<27;i++)b(-3.7+i*.28,.033,1.03,.154,.064,.91,iron);
   wet(s,.13,2.59,9.3,6.2);
   b(0,.086,-.76,9.11,.16,.66,0x2b3544);
   for(let i=-6;i<=6;i++)b(i*.67,.17,-.76,.33,.07,.67,0xdfb338);
   s.track("rubber",-.49,.278,-.85,()=>b(0,0,0,2.28,.101,2.9,0x161f27));
   glow(0,.11,-2.87,9.5,0xffcc70,.56,.71);s.light(.11,1.46,-2.61,0xffbe69,24,9.3);
   s.light(2.77,2.4,2.91,0x4ca9df,9.77,7.55);
 }else{
   s.tiles(27,20,0xa38269,1.28);s.wall(0x8d6250,0x423135,-5.72);
   s.tone=1.17;s.yaw=-.135;s.height=13.1;s.zoom=15.83;
   door(s,-3.88,-5.25,"东 门",false,4.3);kiosk(s,3.56,-2.55,0xa12822);
   for(let j=0;j<4;j++)s.drum(3.43,1.32+j*.19,-2.32,1.24,.165,0xd3a366);
   sign("早  点",3.56,2.86,-1.84,2.74,.72,"#841d1b","#ffdfa6");
   for(let i=0;i<5;i++){
      const x=-3+i*2;b(x,.26,3.72,.67,.5,.68,0xa03528);
      b(x,.51,3.72,.72,.11,.76,0xe25836);
   }
   for(const x of [-6.69,6.52]){s.plant(x,-1.63,1.47);s.plant(x,1.53,1.15)}
   glow(-2,.05,-2,8.7,0xffb369,.23);s.light(.36,3,.21,0xffcd93,12.5,9.11);
   s.light(4.13,3.62,1.42,0xff8c3a,14.41,8);
 }
}
