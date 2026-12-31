import { half, salt, type Set3D } from "../kit";
import { alloy, arc, deck, ink, iron, lens, line, tau, V, wash, type Brush } from "./finish";
import { vista } from "./river";

function landing(g:Brush, roof:boolean) {
  const rand=salt("pad");
  const r=roof?3.13:3.48;
  const edge=roof?"#ffcd66":"#f3c77b";
  g.fillStyle=roof?"#273242":"#51494a";
  g.fillRect(-5.66,-3.51,11.32,8);
  for(let i=-5;i<=5;i++)line(g,"#121f3066",.024,i,-3.51,i,4.48);
  for(let j=-3;j<=4;j++)line(g,"#15223666",.024,-5.66,j,5.66,j);
  for(const x of [-5.6,5.6]){
    for(let i=0;i<17;i++) {
      const z=i*.48-3.49;
      line(g,edge,.108,x,z,x*.929,z+.29);
    }
  }
  g.save();
  g.translate(0,.35);
  g.rotate(roof?.09:-.17);
  arc(g,0,0,r,.165,edge);
  arc(g,0,0,r-.19,.031,edge);
  for(let j=0;j<12;j++){
    g.rotate(tau/12);
    g.fillStyle="#ebe6d9";
    g.fillRect(-.046,r-.61,.092,.27);
  }
  const stripe=roof?"#d2e6de":"#ebdfce";
  for(const x of [-.93,.93])line(g,stripe,.49,x,-1.86,x,1.86);
  line(g,stripe,.45,-.92,0,.92,0);
  g.restore();
  for(let i=0;i<3300;i++){
    const x=rand()*11.2-5.6,z=rand()*7.95-3.5;
    g.fillStyle=i%2?"#1015223f":"#0e12162e";
    g.fillRect(x,z,rand()*.12,.018+rand()*.03);
  }
  ink(g,roof?"42":"R  06",4.24,3.24,roof?1.01:.67,edge);
  for(let z=-3;z<=4;z+=.67){
    line(g,"#1b2433",.11,-4.85,z,-4.85,z+.21);
    line(g,"#95a4a8",.025,-4.85,z,-4.85,z+.21);
  }
  if(roof){
    wash(g,0,-3.47,8,2.42,"#278acc45");
    wash(g,5.65,1,3,2.8,"#d4424340");
  }else{
    wash(g,-5,-3,6,4,"#ff88335d");
    wash(g,5,-2,3,3,"#f89c524d");
  }
}

function beacon(s:Set3D,x:number,z:number,y:number,red:boolean){
  const color=red?0xff3523:0x32ffcc;
  s.drum(x,y+.055,z,.26,.11,iron);
  s.drum(x,y+.17,z,.16,.16,color);
  s.surface(x,y+.19,z+.09,.112,.142,red?0xff8270:0x98fff0);
  s.glow(x,y+.19,z+.14,red?1.43:1.13,color,.86,1,false);
  s.glow(x,.043,z,1.76,color,.3,1.37);
}

function wind(s:Set3D,x:number,z:number) {
  const {b,drum}=s;
  b(x,.19,z,.6,.38,.62,0x505364);
  drum(x,1.54,z,.091,3.06,alloy);
  drum(x,3.12,z,.148,.21,0xf5d7bc);
  for(let j=0;j<6;j++){
    const r=.53-j*.049;
    drum(x+.17+j*.235,2.94-.033*j-.007*j*j,z,r,.245,
      j%2===0?0xe55025:0xffeada,0,half-.12-j*.035);
  }
}

function freight(s:Set3D,x:number,z:number,w:number,h:number,c:number) {
  const {b}=s;
  s.ao(x,z,w+1.1,2.3);
  b(x,h/2+.13,z,w,h,1.43,c);
  b(x,.084,z,w+.11,.166,1.54,0x976942);
  for(const dx of [-.39,.39]){
    b(x+w*dx,h/2+.12,z,.092,h+.061,1.49,0x282c33);
    b(x+w*dx,.09,z,.15,.14,1.56,0x64492f);
  }
  for(let i=1;i<4;i++)b(x,h*i/4+.13,z+.718,w,.023,.017,0x472e26);
  b(x+.12,h*.63,z+.749,.38,.28,.012,0xfef0b6);
  b(x+.12,h*.63,z+.763,.284,.05,.008,iron);
}

export function rhino(s:Set3D) {
  lens(s,18.26,11.85,-.106,.82,-.3);
  const {b,drum,along,glow}=s;
  vista(s,"dusk",.5);
  deck(s,-4.64,"concrete",0x595357,g=>landing(g,false));
  // Small contractor's yard, a half-open metal shed and strapped formwork.
  b(-5.82,1.52,-4.78,6.55,3.18,.51,0x2a3444);
  for(let i=0;i<42;i++)b(-9+i*.155,1.52,-4.49,.056,3,.13,0x4e5761);
  b(-5.82,3.16,-4.57,6.79,.16,1.13,0x773f36);
  b(-5.25,1.31,-4.33,3.73,2.5,.14,0x161c26);
  for(let i=0;i<8;i++)b(-5.25,2.44-i*.14,-4.23,3.66,.123,.09,0x757b78);
  for(let i=0;i<3;i++)b(-5.94+i*.79,.62,-4.19,.683,1.02,.69,0x875c3f);
  b(-5.22,2.81,-4.01,4.26,.73,.15,0xf5ad47);
  s.sign("RHINO   /   犀牛建材",-5.22,2.82,-3.913,4.08,.584,"#342727","#ffd478",-.06);
  s.surface(-5.24,1.38,-4.13,3.61,.072,0xffcf67);
  glow(-5.28,1.42,-3.94,5,0xff883a,.37,.41,false);
  for(const x of [-2.12,.48,3.08,5.68,8.28]){
    b(x,.63,-4.36,.066,1.26,.07,iron);
    if(x<8) for(const y of [.22,.77,1.21])b(x+1.3,y,-4.37,2.61,.038,.041,alloy);
  }
  wind(s,2.94,-3.95);
  for(let j=0;j<4;j++){
    b(6.92,.22+j*.43,-3.3,2.91,.406,1.51,0x983c29);
    for(let k=-4;k<=4;k++)b(6.92+k*.286,.22+j*.43,-2.53,.08,.404,.057,0xbe4b2e);
  }
  s.sign("R  ·  16",6.94,1.175,-2.47,1.29,.46,"#732923","#f8c998",0);
  freight(s,-6.85,-1.85,2.1,1.22,0xb87f43);
  freight(s,-7.08,.01,2.24,.71,0x8c674a);
  freight(s,6.93,2.67,1.91,.91,0xcc985e);
  // Bundled hollow pipes.
  for(let row=0;row<3;row++)for(let j=0;j<3-row;j++){
    const x=6.23+row*.26+j*.524;
    drum(x,.29+row*.456,-.42,.52,3.26,0x7d7775,half);
    drum(x,.29+row*.456,1.222,.394,.034,0x161c23,half);
  }
  for(const x of [-7.92,7.96]){
    drum(x,1.73,-2.13,.12,3.46,iron);
    b(x,3.48,-2.13,1.2,.44,.31,iron,0,-.57);
    for(let j=-2;j<=2;j++)s.surface(x+j*.219,3.415,-1.986,.18,.31,0xffe9c3,1,.52);
    glow(x,3.34,-1.81,3.28,0xffcd92,.65,.62,false);
    along(V(x-.51,.04,-2.15),V(x,.95,-2.13),.059,alloy);
  }
  for(const x of [-5.41,5.41])for(const z of [-3.38,4.14])beacon(s,x,z,0,false);
  s.light(-4.82,3.1,-3.29,0xff8932,15,8.5);
  s.light(6.37,3.63,-1.52,0xffcb94,12,8);
}

function chiller(s:Set3D,x:number,z:number) {
  const {b}=s;
  s.ao(x,z,2.6,3.82);
  b(x,.61,z,1.76,1.22,2.79,0x425267);
  b(x,1.246,z,1.82,.078,2.88,0x778899);
  for(const d of [-.675,.675]){
    s.drum(x,1.313,z+d,1.21,.071,iron);
    for(let i=0;i<6;i++) {
      const a=tau*i/6;
      b(x+.277*Math.sin(a),1.355,z+d+.277*Math.cos(a),.175,.046,.56,0x425468,a+.26);
    }
    s.drum(x,1.39,z+d,.269,.1,0x8795a3);
    for(let i=-5;i<=5;i++)b(x+i*.097,1.46,z+d,.027,.018,Math.sqrt(1.32-.036*i*i),0x677d8a);
  }
  for(let i=0;i<9;i++)b(x,.2+.097*i,z+1.405,1.48,.048,.037,0x192a36);
  b(x+.62,1.085,z+1.43,.27,.073,.063,0x5de1d1);
}

export function tower(s:Set3D) {
  lens(s,18.34,10.47,.11,.65,-.59);
  const {b,along,drum}=s;
  vista(s,"night",-.18);
  deck(s,-3.85,"concrete",0x353f51,g=>landing(g,true),16.51,5.05);
  b(0,.123,-3.8,16.48,.246,.2,iron);
  s.surface(0,.156,-3.68,16.48,.048,0x6cd7ff);
  for(const i of [-1,1]){
    const x=i*6.83;
    chiller(s,x,-.52);
    for(let j=0;j<3;j++){
      const u=x+i*(-.62+.3*j);
      drum(u,.21,2.18,.215,2.23,0x52637a,half);
      for(const z of [1.38,2.04,3.12])drum(u,.21,z,.265,.095,iron,half);
    }
    for(const z of [-3.12,3.62]){
      b(i*6.04,.113,z,1.09,.23,.77,0x263849);
      beacon(s,i*6.04,z,.23,true);
    }
    for(let j=0;j<5;j++){
      const z=-3.6+j*2.1;
      b(i*8.22,.48,z,.069,.96,.06,alloy);
      if(j<4)for(const y of [.47,.95])b(i*8.22,y,z+1.05,.057,.055,2.1,alloy);
    }
    for(let j=0;j<3;j++){
      const u=i*(2.78+.65*j);
      b(u,.093,4.72,.5,.18,.64,0x202630);
      b(u,.201,4.72,.42,.042,.47,0xb48450);
      for(const sign of [-1,1])b(u+.115*sign,.316,4.72,.059,.23,.059,alloy);
      b(u,.44,4.72,.284,.068,.064,alloy);
    }
    for(let j=0;j<5;j++)b(i*5.18,.014,-2.56+1.28*j,.25,.022,.1,0x76dcec);
    s.glow(x,.052,.5,5.6,0x45aeff,.165,1.3);
  }
  // Brace the mast on one side only, keeping the launch / descent edge low.
  const x=-7.36;
  for(let j=0;j<3;j++) {
    drum(x+j*.27,1.62,1.49,.054,3.24,0xa3acb3);
    if(j<2)for(let k=0;k<7;k++)
      along(V(x+j*.27,k*.44,1.49),V(x+(j+1)*.27,k*.44+.44,1.49),.044,0x8695a5);
  }
  for(let i=0;i<2;i++)b(x+.27,2.32+.91*i,1.49,.94,.096,.32,alloy);
  beacon(s,x+.27,1.49,3.3,true);
  for(const u of [-4.32,4.32])beacon(s,u,-3.67,.22,true);
  for(const u of [-2.6,0,2.6])beacon(s,u,-3.67,.22,false);
  b(0,.048,5.05,16.5,.095,.22,iron);
  s.surface(0,.104,5.05,16.4,.078,0x58cced,1,-half);
  // The parapet stops here. The vertical glazing continues below the anchors.
  for(let j=-7;j<=7;j++) {
    const u=j*1.096;
    b(u,-2.09,5.014,1.093,4.12,.14,j%3===0?0x1a3851:0x145076);
    b(u-.532,-2.09,5.107,.049,4.12,.085,iron);
    b(u+.214,-2.09,5.095,.114,4.12,.021,0x547e96,0,0,-.121);
    b(u,-1.464,5.105,1.096,.083,.075,0x242c3c);
  }
  for(const i of [-1,1]) {
    for(let j=0;j<4;j++) {
      const u=i*(9.28+s.rand()*.49),z=-1.74+2.16*j;
      b(u,-3.57,z,1.94,.18,2.18,iron);
      for(let n=0;n<8;n++) b(u+s.rand()*1.61-.81,-3.46,z+s.rand()*1.86-.93,
        .057,.048,.138,n%3?0xffbc70:0x8ecdff);
    }
  }
  s.light(3.8,3.6,-2.35,0x53a9ff,16,9.3);
  s.light(-4.39,2.76,1.38,0xff5967,8,7.4);
}
