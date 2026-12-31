import { half, type Set3D } from "../kit";
import { arc, brass, chair, deck, ink, iron, lens, line, mural, notebook, papers, tau, V, walnut, wash, type Brush } from "./finish";
import { vista } from "./river";

function pinboard(s:Set3D, x:number, z:number) {
  const {b,rand}=s;
  b(x,2.06,z,2.62,1.51,.09,0x55362d);
  b(x,2.06,z+.057,2.49,1.37,.035,0xa77649);
  for(let i=0;i<8;i++){
    const u=x-1+(i%4)*.6+rand()*.11, v=1.72+Math.floor(i/4)*.58+rand()*.08;
    const tilt=rand()*.37-.2;
    b(u,v,z+.09+i*.004,.41,.5,.015,i%3?0xd9c8a6:0xe9b65c,0,0,tilt);
    if(i%3===1)b(u,v+.02,z+.135,.32,.32,.014,0x3a4850,0,0,tilt);
    else for(let j=0;j<3;j++)b(u,v-.07*j,z+.136,.29,.023,.01,0x927257,0,0,tilt);
    b(u,v+.19,z+.14,.067,.057,.027,0xc44135);
  }
}

function officeLight(g:Brush) {
  // Broken morning light from the two windows on the north wall.
  g.save();
  g.transform(1,0,-.56,1,-2.61,-4.85);
  for(let i=0;i<21;i++) {
    for(const dx of [0,3.18]){
      g.fillStyle = "rgba(255,214,142,"+(.52-i*.021)+")";
      g.fillRect(dx,i*.364,3.08,.18);
    }
  }
  g.restore();
}

export function office(s:Set3D) {
  lens(s,16.7,12.6,.116,1.06,-.42);
  const {b,drum,along,glow,sign}=s;
  deck(s,-4.96,"oak",0x866048,g=>{
    g.fillStyle="#382933"; g.fillRect(-3.1,-3.55,6.42,5.05);
    for(let j=0;j<5;j++){
      g.strokeStyle=["#b78656","#544652","#9a5040","#8f6249","#aa7851"][j];
      g.lineWidth=j===1?.13:.03;
      g.strokeRect(-3.06+.062*j,-3.51+.062*j,6.34-j*.124,4.97-j*.124);
    }
    for(let j=0;j<8;j++)for(let i=0;i<10;i++) {
      const x=-2.54+i*.59,z=-2.98+j*.55;
      line(g,"#bb79495d",.032,x-.255,z,x,z+.23,x+.255,z,x,z-.23,x-.255,z);
      g.fillStyle="#ce884532";g.fillRect(x-.05,z-.05,.1,.1);
    }
    officeLight(g);
  });
  b(0,2.15,-5.05,22,4.34,.27,0x46504b);
  for(const y of [.24,1.05,3.83])b(0,y,-4.82,22,.13,.17,0x412d27);
  for(let i=0;i<51;i++)b(-10+i*.4,.64,-4.875,.385,.72,.14,0x674438);
  for(const i of [-1,1]){
    b(i*8.15,1.4,-.3,.23,2.8,9.55,0x394940);
    b(i*8.15,2.81,-.3,.3,.13,9.55,walnut);
    b(i*8,.16,0,.15,.3,10,walnut);
  }
  // Hall door, peephole and bell.
  const door=-5.18;
  b(door,1.49,-4.72,2.12,3.11,.23,0x35231e);
  b(door,1.44,-4.59,1.84,2.89,.08,0x94593a);
  for(const y of [.75,2.11]) {
    b(door,y,-4.54,1.52,1.13,.04,0x613624);
    b(door,y,-4.497,1.36,.98,.065,0x7d482d);
  }
  drum(door,1.64,-4.491,.13,.12,brass,half);
  drum(door,1.64,-4.414,.065,.055,iron,half);
  drum(door+.73,1.05,-4.407,.18,.26,brass,half);
  b(door+.68,1.05,-4.27,.28,.07,.08,brass);
  b(door+1.2,1.37,-4.69,.2,.35,.21,0xe0d6bc);
  b(door+1.2,1.38,-4.575,.09,.1,.025,0x903822);
  sign("DECREPIT DREAM",door,2.32,-4.441,1.44,.34,"#292723","#ebc183",0);
  s.surface(door,.057,-4.505,1.8,.052,0xffd591);
  glow(door,.035,-4.1,2.15,0xffbe66,.36,.5);
  // Closed slats with only narrow strips of sunlight between them.
  b(.46,2.42,-4.76,6.7,2.61,.25,0x242b2b);
  s.surface(.46,2.41,-4.62,6.37,2.27,0xffdc91);
  for(let k=0;k<14;k++){
    b(.46,1.36+k*.162,-4.495,6.42,.134,.092,0x977052,0,.28);
    b(.46,1.41+k*.162,-4.437,6.42,.015,.015,0xf9bd76);
  }
  for(const x of [-2.64,-2.28,.46,3.2,3.59])b(x,2.42,-4.392,x===.46?.122:.042,2.36,.04,walnut);
  b(.46,1.16,-4.59,6.7,.15,.62,0x7b4e36);
  b(.46,3.68,-4.53,6.77,.23,.45,walnut);
  glow(.4,2.3,-4.18,7.2,0xffb76d,.32,.57,false);
  pinboard(s,5.65,-4.74);
  const z=-2.45,x=.42;
  chair(s,x+.12,z-1.05,-.23,0x251f21,1.47);
  s.ao(x,z,5.8,2.37);
  b(x,.46,z,4.36,.86,1.18,0x623528);
  b(x,.94,z,4.68,.15,1.44,0xb37748);
  b(x,.83,z+.61,4.48,.052,.082,brass);
  for(const side of [-1,1])for(let j=0;j<3;j++){
    b(x+side*1.64,.21+.214*j,z+.6,.8,.195,.055,0x7c4b31);
    b(x+side*1.64,.24+.214*j,z+.65,.26,.034,.055,brass);
  }
  b(x,1.026,z,1.91,.018,.93,0x284740);
  papers(s,x-.17,1.05,z+.08,3,-.24);
  papers(s,x+1.48,1.04,z+.1,8,.11);
  b(x+.57,1.049,z+.12,.64,.017,.28,0xf8df9b,.07);
  b(x+.54,1.065,z+.16,.43,.009,.024,0x44716d,.07);
  b(x+.75,1.066,z+.035,.16,.009,.07,0xb63c31,.07);
  b(x+1.54,1.172,z+.12,.34,.13,.19,0x25272c);
  // Ashtray, cigar, coffee, and a green glass banker's lamp.
  drum(-.81,1.05,z+.29,.38,.075,brass);
  drum(-.81,1.09,z+.29,.29,.024,0x38292b);
  b(-.94,1.135,z+.28,.39,.062,.06,0xa35a31,.3);
  drum(1.5,1.18,z-.38,.2,.32,0xeaddbd);
  drum(1.5,1.344,z-.38,.15,.013,0x28150e);
  drum(-1.28,1.067,z-.21,.43,.093,brass);
  drum(-1.28,1.386,z-.21,.04,.6,brass);
  b(-1.28,1.73,z-.21,.82,.23,.32,0x187660);
  b(-1.28,1.82,z-.21,.77,.095,.24,0x328e6d);
  s.surface(-1.28,1.622,z-.042,.78,.055,0xffffc8);
  glow(-1.28,1.55,z,1.55,0xffce69,.42,.63,false);
  s.light(-1.27,1.5,z+.045,0xffc374,1.65,2);
  // Worn two-seat sofa and front legs, kept against the side wall.
  s.ao(6.76,-.5,2.57,4.16);
  b(6.81,.32,-.5,1.62,.53,3.73,0x392126);
  for(let i=0;i<3;i++){
    const u=-1.6+i*1.1;
    b(6.59,.62,u,1.17,.27,1.08,0x7f3c30);
    b(7.23,1,u,.39,.95,1.08,0x69302a,0,0,-.13);
    for(const k of [-.21,.21])b(7.01,1.12,u+k,.045,.06,.06,0x351e1b);
  }
  for(const u of [-2.28,1.28])b(6.8,.68,u,1.55,.72,.35,0x633024);
  s.plant(6.8,2.47,1.21);
  s.plant(-3.46,-3.9,1.12);
  for(let j=0;j<2;j++) {
    const u=-7.22+j*1.02;
    b(u,1.03,-3.63,.99,2.06,1.13,0x35403e);
    for(let i=0;i<4;i++){
      b(u,.32+i*.48,-3.043,.89,.45,.046,0x687064);
      b(u,.36+i*.48,-3.01,.32,.12,.036,0xe4cf9e);
      b(u,.24+i*.48,-2.98,.28,.037,.091,iron);
    }
  }
  b(-6.66,.43,-.63,1.67,.86,1.29,0x593528);
  b(-6.66,.9,-.63,1.92,.096,1.47,0xac7653);
  notebook(s,-6.35,.96,-.74,.34);
  papers(s,-7.19,.976,-.49,6,-.16);
  chair(s,-6.49,.72,Math.PI-.55,0x304543);
  // Freestanding fan.
  const fx=4.7;
  drum(fx,.08,-3.4,.64,.14,iron);drum(fx,.73,-3.4,.069,1.31,iron);
  for(let i=0;i<16;i++){
    const a=i*tau/16;
    const ring=(t:number)=>V(fx+Math.cos(t)*.51,1.68+Math.sin(t)*.51,-3.35);
    along(ring(a),ring(a+tau/16),.043,alloyFan);
    along(ring(a),V(fx,1.68,-3.24),.019,alloyFan);
    if(i%4===0)b(fx+Math.cos(a)*.25,1.68+Math.sin(a)*.25,-3.37,.4,.23,.049,0x477e71,0,0,a+.32);
  }
  drum(fx,1.68,-3.24,.24,.18,iron,half);
  s.light(.57,3.46,-3.36,0xffc47a,13,8.8);
  glow(-1.52,.045,-.48,8.15,0xffc273,.13,1.3);
}
const alloyFan=0xb4aa90;

// Segmental sandstone arches with individual keystones.
function arcade(s:Set3D,x:number,z:number,r:number,base:number){
  const {b}=s;
  b(x,base*.5,z,2*r,base,.16,0x253641);
  s.drum(x,base,z,2*r,.17,0x253641,half);
  for(let i=0;i<13;i++){
    const a=(i+.5)*Math.PI/13;
    b(x+(r+.085)*Math.cos(a),base+(r+.085)*Math.sin(a),z+.16,
      i===6?.4:.28,(r+.105)*.234,.36,i===6?0xffdda0:i%2?0xdeab78:0xecbf87,0,0,a);
  }
  for(const side of [-1,1]){
    const u=x+side*(r+.085);
    b(u,base/2,z+.13,.27,base,.33,0xd8a978);
    b(u,.19,z+.14,.44,.36,.5,0xbd8059);
    b(u,base-.04,z+.14,.46,.18,.48,0xffdda0);
  }
  for(let j=-1;j<=1;j++)b(x+j*r*.56,base/2,z+.124,.043,base,.079,brass);
  b(x,base,z+.136,2*r,.09,.07,brass);
  for(let i=1;i<6;i++){
    const a=i*Math.PI/6;
    s.along(V(x,base,z+.112),V(x+r*Math.cos(a),base+r*Math.sin(a),z+.112),.048,brass);
  }
}

function floweringTree(s:Set3D,x:number,z:number){
  const {along,gem,rand}=s;
  s.ao(x,z,4.3,2.95);
  along(V(x,0,z),V(x-.17,2.28,z),.33,0x584337);
  for(let i=0;i<6;i++){
    const a=i*tau/6,u=x+Math.cos(a)*.87,v=z+Math.sin(a)*.83;
    along(V(x-.15,1.09+rand()*.42,z),V(u,2.29,v),.15,0x624335);
    for(let j=0;j<6;j++)gem(u+rand()-.5,2.21+rand()*1.12,v+rand()-.4,
      .9+rand()*.93,.62+rand()*.55,.96+rand()*.51,
      [0x514572,0x7863a0,0x966ecd,0xb499e3,0xc6acf4,0xa795e7][j],a);
  }
}

export function college(s:Set3D) {
  lens(s,17.55,11.35,-.137,1.55,-.22);
  const {b,drum,rand}=s;
  vista(s,"morning",-4);
  deck(s,-4.37,"stone",0xc3ad8a,g=>{
    for(const z of [-1.92,3.6])for(const offset of [0,.13])
      line(g,"#956c52",.052,-11,z+offset,11,z+offset);
    wash(g,-6,-1,5,3,"#483d5986");
    wash(g,6,2,3,2.6,"#34354686");
    for(let i=0;i<250;i++){
      g.fillStyle=i%3?"#9167bb":"#795291";
      g.fillRect(-7+rand()*5-.8, -3+rand()*6,.07,.035);
    }
  });
  b(4.7,2.16,-4.41,12.75,4.32,.38,0xb98057);
  for(let i=1;i<7;i++)b(4.7,.61*i,-4.198,12.6,.026,.052,0x996445);
  for(let i=0;i<4;i++)arcade(s,-.15+2.94*i,-4.078,1.14,1.93);
  b(4.76,3.68,-4.12,12.93,.26,.54,0xf2c893);
  b(4.76,4.28,-4.16,12.93,.19,.61,0x785048);
  b(1.34,.129,-3.48,6.15,.245,1.06,0xd5b790);
  b(1.34,.296,-3.73,5.95,.14,.6,0xf1d1a8);
  b(1.33,2.82,-3.72,4.65,.64,.24,0x553e2f);
  s.sign("RIVER  LIBRARY",1.33,2.82,-3.583,4.49,.52,"#194545","#fbdaa0",-.07);
  for(let j=0;j<2;j++){
    const u=4.34+j*2.96;
    b(u,1.91,-3.57,.82,2.38,.105,0x18505b);
    b(u,2.97,-3.56,1.04,.072,.15,brass);
    s.sign("U",u,2.16,-3.506,.59,.72,"#194751","#f7db9c",0);
    for(let i=-2;i<=2;i++)b(u+.14*i,1.09+Math.abs(i)*.08,-3.504,.136,.32,.013,brass);
  }
  for(let i=0;i<4;i++){
    b(-2.17-i*1.78,.54,-3.83,.26,1.05,.32,0x9a795f);
    b(-2.17-i*1.78,1.07,-3.83,.36,.089,.4,0xead2ae);
  }
  b(-5,.88,-3.82,5.7,.1,.14,0x704c3f);
  for(const x of [-6.82,6.56]){
    const z=x<0?-.73:1.31;
    b(x,.23,z,2.15,.46,2.05,0x9c7155);
    b(x,.47,z,2.22,.095,2.15,0xe0b280);
    b(x,.528,z,1.94,.033,1.9,0x424f36);
    for(let i=0;i<15;i++)s.gem(x+rand()*1.7-.85,.67+rand()*.16,z+rand()*1.63-.8,.72,.55,.65,
      [0x37694b,0x598751,0x81a556][i%3]);
    if(x<0)floweringTree(s,x-.37,z-.25);
  }
  for(const x of [-3.8,5.27]){
    const z=x<0?-2.69:-2.58;
    for(const u of [-.82,.82])b(x+u,.28,z,.17,.55,.63,iron);
    for(let i=0;i<4;i++)b(x,.54,z-.29+i*.18,2.37,.092,.15,0x95512f);
    for(let i=0;i<3;i++)b(x,.84+i*.16,z-.34,2.37,.131,.079,0xa46237);
    for(const u of [-.82,.82])b(x+u,.72,z-.386,.065,1,.074,iron);
  }
  b(6.55,1.57,-.34,1.33,1.35,.12,iron);
  for (const x of [6.05,7.05])drum(x,.51,-.34,.064,1.02,iron);
  s.sign("河 畔 大 学",6.55,1.82,-.263,1.2,.5,"#13473d","#fff7d6",0);
  for(let k=0;k<4;k++)b(6.52,1.42-k*.1,-.26,.97-k*.137,.022,.02,0xf3d695);
  s.light(-3.1,4.8,-2.4,0xffe3aa,14,9);
  s.glow(-3,.042,1.7,9.6,0xffdb8a,.18,.66);
}

function riverPlan(g:Brush) {
  g.fillStyle="#103949";g.fillRect(0,0,900,366);
  for(let i=-25;i<50;i++) {
    line(g,"#bdd3b94a",i%6===0?3:1,i*23-110,0,i*23+180,370);
    line(g,"#7cc9d95b",i%6===0?3:1,i*25,0,i*25-472,370);
  }
  for(const [stroke,width] of [["#acd6c9",45],["#3697a7",39]] as const) {
    g.beginPath();g.moveTo(-10,301);
    g.bezierCurveTo(170,300,210,30,375,146);
    g.bezierCurveTo(578,292,595,295,696,171);
    g.bezierCurveTo(788,68,806,297,930,203);
    g.lineWidth=width;g.strokeStyle=stroke;g.stroke();
  }
  for(const [x,y] of [[164,240],[372,146],[690,179],[818,208]]) {
    line(g,"#edc67b",8,x-25,y-31,x+25,y+31);
    arc(g,x,y,42,2,"#e3bc70");
  }
  ink(g,"BRISBANE",192,80,41,"#f4e5bd");
  ink(g,"RIVER CITY     /     PLAN  04",733,324,17,"#d4efd9");
}

export function hall(s:Set3D) {
  lens(s,17.44,13.3,.074,1.13,-.55);
  const {b,drum,rand}=s;
  deck(s,-5.19,"slate",0xbcb4aa,g=>{
    for(const x of [-5.64,5.64])line(g,"#786349",.105,x,-5,x,8);
    for(const r of [2.42,2.52,2.9])arc(g,0,1.3,r,.042,"#927049");
    for(let i=0;i<32;i++){
      const a=i*tau/32,r=i%4===0?1.16:2.16;
      line(g,"#927049",.043,r*Math.cos(a),1.3+r*Math.sin(a),2.42*Math.cos(a),1.3+2.42*Math.sin(a));
    }
    wash(g,0,-1,5,3.4,"#47c8cb42");
  });
  b(0,2.42,-5.24,23,4.85,.3,0x956949);
  b(0,1.96,-5,8.35,3.77,.28,brass);
  mural(s,0,1.98,-4.838,8.14,3.45,[900,366],riverPlan);
  for(const x of [-8.1,-4.52,4.52,8.1]) {
    b(x,2.27,-4.78,.64,4.54,.64,0xdab889);
    for(let i=-2;i<=2;i++)b(x+i*.106,2.31,-4.418,.052,3.86,.093,0xfad69d);
    for(const y of [.25,4.26])b(x,y,-4.74,.93,.42,.9,0x825435);
    s.glow(x,.056,-4,2.9,0xffcd7b,.42,.85);
  }
  for(const x of [-6.31,6.31]) {
    b(x,1.99,-4.97,2.59,3.33,.31,0x224547);
    for(let i=-3;i<=3;i++)b(x+.34*i,1.83,-4.75,.05,2.93,.095,brass);
    drum(x,2.28,-4.64,1.72,.17,brass,half);
    mural(s,x,2.28,-4.537,1.53,1.53,[256,256],g=>{
      g.fillStyle="#103744";g.fillRect(0,0,256,256);
      arc(g,128,128,111,7,"#ffd798");
      for(let j=0;j<12;j++)line(g,"#ffd798",6,128+82*Math.cos(j*tau/12),128+82*Math.sin(j*tau/12),128+104*Math.cos(j*tau/12),128+104*Math.sin(j*tau/12));
      if(x<0)line(g,"#fffad0",8,81,93,128,128,196,103);
      else ink(g,"B",128,134,104,"#fdd78f","Georgia,serif");
    });
    b(x,.5,-.5,1.4,.98,2.37,0x355361);
    b(x,1.05,-.5,1.58,.16,2.5,brass);
    for(let j=0;j<3;j++){
      b(x,1.154,-1.26+j*.73,1.23,.08,.61,0xe7d4ae);
      b(x,1.199,-1.26+j*.73,.93,.018,.4,0x477581);
    }
    s.plant(x,2.28,1.27);
    s.ao(x,-.49,2.44,3.28);
  }
  // A physical scale model lit from below, not a flat wall map.
  s.ao(0,-3.14,9.44,3.1);
  b(0,.49,-3.21,7.87,.98,1.94,0x244450);
  b(0,1,-3.21,8.03,.13,2.06,brass);
  b(0,1.098,-3.21,7.95,.083,2,0x55bfc7);
  for(let i=-11;i<=11;i++) {
    const x=i*.335;
    const curve=Math.sin(i*.48)*.278;
    for(const side of [-1,1]){
      const depth=.81-curve*side;
      const z=-3.21+side*(1-depth*.5);
      b(x,1.155,z,.338,.063,depth,0xd0c19d);
      const h=.12+rand()*.25+(side===-1&&Math.abs(i)<6?rand()*.93:0);
      b(x,1.19+h/2,z,.224,h,.278,0xe7d6b2);
      if(h>.6)b(x,1.205+h,z,.16,.076,.17,0xffffe4);
    }
    if(i%7===0)b(x,1.3,-3.21+curve,.125,.08,.65,0xb36343);
  }
  s.sign("城市规划展厅",0,.64,-2.215,3.4,.52,"#173340","#fee1a1",0);
  s.surface(0,.948,-2.226,7.8,.057,0x9ffff3);
  s.glow(0,.06,-1.75,8.1,0x61dfe6,.22,.35);
  s.light(.57,3,-2.1,0xa6faff,9,7);
}
