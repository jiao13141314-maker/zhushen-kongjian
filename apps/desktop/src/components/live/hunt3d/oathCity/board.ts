import { type Set3D } from "../kit";
import { arc, brass, chair, deck, iron, lens, line, mural, notebook, papers, tau, V, walnut, wash, type Brush } from "./finish";
import { glass, vista } from "./river";

function rug(g:Brush) {
  g.save();
  g.translate(-.16,-.19);
  const pile=g.createLinearGradient(0,-2,0,5);
  pile.addColorStop(0,"#243045");pile.addColorStop(1,"#162339");
  g.fillStyle=pile;g.fillRect(-5.41,-4.17,10.82,9.1);
  for(let j=0;j<4;j++){
    g.strokeStyle=["#965939","#be8f58","#392e35","#74553c"][j];
    g.lineWidth=[.106,.04,.06,.029][j];
    g.strokeRect(-5.35+j*.108,-3.946+j*.108,10.7-j*.216,8.81-j*.216);
  }
  for(let i=-11;i<12;i++)for(let j=-8;j<10;j++){
    const x=i*.416,y=j*.43;
    line(g,"#86b7cf0d",.036,x-.208,y,x,y-.214,x+.208,y,x,y+.214,x-.208,y);
  }
  for(const side of [-1,1])for(let i=0;i<26;i++) {
    const x=side*4.814,y=-3.37+i*.292;
    line(g,"#c995536e",.026,x-.088,y,x,y-.145,x+.088,y,x,y+.145,x-.088,y);
  }
  g.restore();
  for(let i=-4;i<=4;i++){
    g.save();g.translate(i*2.02,-3.92);g.rotate(i*.068);
    const t=g.createLinearGradient(0,0,0,6.36);
    t.addColorStop(0,"#89cfff5a");t.addColorStop(1,"#337cb600");
    g.fillStyle=t;g.fillRect(-.91,0,1.85,6.36);
    g.restore();
  }
  wash(g,-6.51,-2.16,2.27,5.61,"#ffb75140");
  wash(g,6.51,-1.98,2.7,5.36,"#ffb75140");
}

function table(s:Set3D,x:number,z:number) {
  const {b,drum,along}=s;
  s.ao(x,z,9.381,2.782);
  for(const sign of [-1,1]){
    const u=x+sign*2.41;
    b(u,.413,z,1.436,.816,1.085,walnut);
    b(u,.121,z,1.498,.08,1.131,brass);
    b(u,.044,z,1.59,.091,1.239,iron);
    for(let j=-5;j<=5;j++)b(u+j*.126,.476,z+.557,.046,.593,.055,0x492221);
  }
  // A single satin timber tabletop with rounded ends and brass edging.
  for(const [y,h,d,c] of [[.883,.158,1.79,0x56292a],[.978,.045,1.815,brass],[1.034,.082,1.84,0x91573e]]){
    b(x,y,z,6.6,h,d,c);
    for(const end of [-1,1])drum(x+end*3.301,y,z,d,h,c);
  }
  b(x,1.085,z,6.401,.021,.38,0x321e21);
  for(const sign of [-1,1])b(x,1.099,z+sign*.183,6.44,.015,.019,brass);
  for(let j=-2;j<=2;j++){
    const u=x+j*1.47;
    chair(s,u,z-1.367,-.074*j,0x211e26,j===0?1.785:1.46);
    b(u,1.089,z-.531,.976,.024,.59,0x3a2323);
    drum(u,1.122,z-.074,.189,.067,iron);
    along(V(u,1.141,z-.074),V(u,1.402,z-.158),.028,0x28242c);
    b(u,1.411,z-.179,.071,.067,.152,iron,0,.56);
    if(j!==0){
      drum(u+.339,1.242,z-.571,.116,.291,0x738da0);
      drum(u+.339,1.404,z-.571,.075,.061,brass);
      if(j===1||j===-2)papers(s,u-.122,1.115,z-.52,2,.19);
    }
  }
  notebook(s,x,1.118,z-.53,.041);
  papers(s,x+2.12,1.089,z+.453,3,-.27);
  for(const u of [-2.972,-1.46,0,1.46,2.972]){
    b(x+u,1.087,z+.49,.923,.018,.47,0x4e2b28);
    b(x+u,1.106,z+.628,.44,.014,.036,brass,.037);
  }
}

// Blank projection screen with a subtle centre mark. The live action can
// overlay a call or turn it off without a person baked into the backdrop.
function screen(s:Set3D) {
  const {b}=s;
  const x=6.57,z=-2.66,a=-.389;
  for(const sign of [-1,1]){
    const u=x+sign*1.113*Math.cos(a),v=z-sign*1.113*Math.sin(a);
    b(u,.463,v,.084,.926,.087,iron);
    b(u,.082,v,.417,.159,.814,iron,a);
  }
  b(x,1.994,z,3.586,2.302,.192,0x10141e,a);
  for(const y of [.829,3.165])b(x,y,z,3.726,.091,.334,brass,a);
  mural(s,x+.115*Math.sin(a),1.994,z+.115*Math.cos(a),3.435,2.162,[520,326],g=>{
    g.fillStyle="#1c2b42";g.fillRect(0,0,520,326);
    wash(g,260,163,342,221,"#44688c");
    for(let i=0;i<520;i+=7)line(g,"#aad6ff09",1,i,0,i,326);
    for(let i=0;i<3;i++){
      const t=i*tau/3;
      arc(g,260+28*Math.sin(t),163+28*Math.cos(t),37,4,"#aacee3a8");
    }
    for(const dx of [-1,1])for(const dy of [-1,1])
      line(g,"#86acce",2,260+dx*196,163+dy*141,260+dx*234,163+dy*141,260+dx*234,163+dy*112);
  },0,a);
  const u=5.876;
  b(u,.44,-.667,.643,.856,.562,0x362532);
  b(u,.886,-.667,.815,.068,.617,brass);
  b(u,1.073,-.667,.703,.27,.523,0x92a0a4,a);
  for(let j=-3;j<=3;j++)b(u+.07*j+.09,1.067,-.412+.029*j,.027,.165,.073,iron,a);
}

export function board(s:Set3D) {
  lens(s,18.46,10.26,-.068,.79,-.43);
  const {b,glow}=s;
  vista(s,"night",.35);
  deck(s,-4.974,"slate",0x513c39,rug);
  glass(s,-4.96,-9.12,9.12,9,1.065);
  for(const side of [-1,1]){
    const x=side*8.442;
    b(x,2.103,.02,.41,4.209,8.24,0x3e2430);
    for(let i=0;i<34;i++)b(x-side*.226,2.105,-3.959+i*.238,.097,4.232,.13,0x865036);
    for(const y of [.186,2.474,3.867])b(x-side*.31,y,.023,.137,.091,8.22,brass);
    s.plant(side*6.65,2.389,1.364);
    glow(side*6.76,.035,.981,3.71,0xe9964d,.21,1.14);
    s.light(side*6.94,2.352,-1.584,0xffba61,11,6.274);
  }
  const door=-6.39;
  b(door,2.37,-3.38,4.573,4.773,.352,0x331e26);
  for(let j=-1;j<=1;j+=2){
    const u=door+j*.691;
    b(u,1.568,-3.159,1.335,3.164,.123,0x754136);
    b(u,1.568,-3.081,1.174,2.993,.059,brass);
    b(u,1.568,-3.041,1.126,2.94,.055,0x4d2830);
    b(door+j*.164,1.358,-2.931,.066,1.122,.167,brass);
    const x=door+j*1.804;
    b(x,1.98,-3.023,.279,1.54,.281,brass);
    s.surface(x,2.021,-2.877,.16,1.263,0xffebbd);
    glow(x,2.03,-2.819,.901,0xffbd69,.57,2.65,false);
  }
  s.sign("董 事 会 议 厅",door,2.486,-2.989,1.878,.42,"#231f25","#ffdfa3",0);
  s.surface(door,.055,-3.052,2.779,.054,0xffda97);
  table(s,.667,-2.751);
  screen(s);
}
