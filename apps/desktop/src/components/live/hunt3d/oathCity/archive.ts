import { half, salt, type Set3D } from "../kit";
import { alloy, arc, brass, deck, iron, lens, line, mural, papers, tau, wash, type Brush } from "./finish";
import { glass, vista } from "./river";

// A painted emblem, visible from the room. Its interpretation stays in the script.
function emblem(g:Brush) {
  const rand=salt("vine");
  g.fillStyle="#17142b";
  g.fillRect(0,0,320,380);
  wash(g,160,167,204,222,"#db9258");
  for(const r of [120,126])arc(g,160,160,r,3,"#edbf72");
  for(let i=0;i<36;i++){
    const a=i*tau/36;
    const point=(r:number)=>[160+r*Math.cos(a),160+r*Math.sin(a)];
    line(g,"#f9d79591",2,...point(83),...point(i%3?104:113));
  }
  g.beginPath();
  g.moveTo(160,66);
  g.bezierCurveTo(139,120,105,134,105,168);
  g.bezierCurveTo(105,242,215,242,215,168);
  g.bezierCurveTo(215,134,181,120,160,66);
  const red=g.createLinearGradient(110,96,208,230);
  red.addColorStop(0,"#ff7754");red.addColorStop(.47,"#cf1423");red.addColorStop(1,"#530a23");
  g.fillStyle=red;g.fill();g.strokeStyle="#ffc376";g.lineWidth=4;g.stroke();
  line(g,"#ffbd88",6,140,130,126,153,125,173);
  g.fillStyle="#382024";
  g.beginPath();g.moveTo(0,380);g.quadraticCurveTo(160,164,320,380);g.fill();
  for(const side of [-1,1]){
    for(let j=0;j<3;j++){
      let x=160,y=274+j*34;
      for(let i=1;i<=60;i++){
        const a=i*.066;
        const u=160+side*(i*2.38+13*Math.sin(a*5)),v=284+j*34-i*1.88+21*Math.cos(a*4);
        line(g,j===0?"#9ca849":"#758238",6,x,y,u,v);
        if(i%6===0) {
          g.beginPath();g.ellipse(u,v-7,7,18,side*(.33+rand()),0,tau);
          g.fillStyle=rand()<.4?"#485223":"#a5ad59";g.fill();
        }
        x=u;y=v;
      }
    }
  }
  for(let i=0;i<1700;i++){
    g.fillStyle=i%2?"#ffc16623":"#17122f26";
    g.fillRect(rand()*320,rand()*380,2,4+rand()*5);
  }
}

function cabinet(s:Set3D,x:number,z:number,rows:number,open:boolean) {
  const {b,rand}=s;
  const h=rows*.555+.135;
  b(x,h/2,z,1.37,h,.83,0x182533);
  b(x,h,z,1.405,.062,.912,0x475265);
  b(x,.095,z,1.32,.19,.93,iron);
  for(const dx of [-.664,.664])b(x+dx,h/2,z+.407,.056,h,.119,0x465465);
  const covers=[0x95674b,0x737368,0xa0876a,0x3a5967,0x704e48,0x4f606e];
  for(let j=0;j<rows;j++){
    const y=.404+j*.555;
    if(open && j>0) {
      b(x,y-.257,z+.476,1.31,.054,.234,0x626c76);
      const count=rand()<.24?6:8;
      for(let n=0;n<count;n++) {
        const u=x-.535+n*.151, w=z+.434+rand()*.051;
        const a=.39+rand()*.096;
        b(u,y-.23+a/2,w,.143,a,.173,covers[Math.floor(rand()*covers.length)]);
        b(u,y+.067,w+.089,.091,.125,.012,0xbcb498);
        b(u,y-.091,w+.091,.056,.04,.016,iron);
      }
    }else{
      b(x,y,z+.44,1.264,.51,.078,0x394756);
      b(x,y+.076,z+.488,.426,.137,.029,brass);
      b(x,y+.076,z+.507,.369,.09,.012,0xdfd2ae);
      b(x,y-.09,z+.545,.386,.057,.136,iron);
      b(x,y-.056,z+.596,.414,.03,.043,alloy);
    }
  }
}

function cart(s:Set3D,x:number,z:number) {
  const { b,drum }=s;
  s.ao(x,z,2.49,1.74);
  for(const dx of [-.69,.69])for(const dz of [-.31,.31]){
    drum(x+dx,.126,z+dz,.174,.084,iron,half);
    b(x+dx,.669,z+dz,.057,1,.057,alloy);
  }
  for(const y of [.25,1.07])b(x,y,z,1.56,.094,.782,0x485564);
  b(x,.56,z,1.176,.51,.645,0x87684e);
  b(x,.78,z,1.243,.11,.697,0xb78d65);
  b(x,.562,z+.328,.33,.104,.042,iron);
  papers(s,x-.331,1.129,z,9,.07);
  papers(s,x+.283,1.129,z,3,-.34);
}

export function archive(s:Set3D) {
  lens(s,17.65,11.55,.103,.49,-.35);
  const {b,glow}=s;
  vista(s,"night",-2.3);
  deck(s,-4.68,"carpet",0x2e3c51,g=>{
    g.save();
    g.transform(1,0,.51,1,0,0);
    for(let j=0;j<4;j++){
      const x=-7.12+j*1.896;
      const blue=g.createLinearGradient(x,-3.91,x,4.37);
      blue.addColorStop(0,"#91dfff55");blue.addColorStop(1,"#4a96e200");
      g.fillStyle=blue;g.fillRect(x,-4,1.736,8.44);
      line(g,"#91dbff13",.08,x+.05,-4,x+.05,2.88);
    }
    g.restore();
    wash(g,-6,1.22,2.54,4.75,"#0a132686");
    wash(g,6.64,0,3.15,6.8,"#020310b2");
    wash(g,2.94,-3.74,1.22,2.04,"#ffb65869");
  });
  glass(s,-4.63,-9.58,-1.38,4,.43);
  b(5.65,2.42,-4.41,14.24,4.84,.34,0x233340);
  b(5.65,.13,-4.149,14.24,.26,.16,iron);
  for(const x of [-1.39,1.48,4.42])b(x,2.15,-4.17,.105,4.3,.17,alloy);
  // Right-hand passage. A sliver of light underneath an inward-opening door.
  const door=2.94;
  b(door,1.53,-4.09,2.284,3.1,.23,iron);
  b(door,1.44,-3.948,1.99,2.82,.097,0x48505a);
  mural(s,door,1.65,-3.886,1.712,2.114,[172,212],g=>{
    g.fillStyle="#434554";g.fillRect(0,0,172,212);
    wash(g,115,42,156,198,"#ffe7a5bc");
    for(let j=0;j<212;j+=8)line(g,"#fff2c33a",1,0,j,172,j);
    for(let i=0;i<4900;i++){
      g.fillStyle=i%2?"#fff5c717":"#1f30451a";
      g.fillRect(s.rand()*172,s.rand()*212,1,1);
    }
  });
  for(const y of [.43,2.37])b(door-.98,y,-3.885,.092,.218,.12,brass);
  b(door+.799,1.08,-3.837,.13,.359,.112,iron);
  b(door+.697,1.18,-3.743,.308,.076,.1,brass);
  s.sign("78    /    档案室",door,1.868,-3.856,1.497,.374,"#1d293a","#e2d6b5",0);
  s.surface(door,.046,-3.88,1.969,.062,0xffdda3);
  glow(door,.041,-3.81,2.85,0xfcb55a,.35,.54);
  for(const [w,h,d,c] of [[2.08,2.511,.234,0x442928],[1.981,2.401,.268,brass],[1.838,2.26,.296,0x322023]])
    b(.026,2.01,-4.16,w,h,d,c);
  mural(s,.026,2.01,-3.995,1.726,2.091,[320,380],emblem);
  for(let j=0;j<4;j++)cabinet(s,5.32+j*1.408,-3.535,6,j%3!==0);
  for(const side of [-1,1]){
    for(let j=0;j<2;j++){
      cabinet(s,side*(5.987+1.411*j),-1.91,4,j===1);
      cabinet(s,side*(5.987+1.411*j),.87,3,j===0);
      cabinet(s,side*(5.987+1.411*j),3.57,2,false);
    }
    for(let j=0;j<2;j++){
      const x=side*(6.64+.792*j);
      b(x,2.59,-1.911,.635,.462,.717,0x786452);
      b(x,2.815,-1.911,.699,.08,.749,0xb39671);
      b(x,2.639,-1.549,.238,.058,.017,iron);
    }
  }
  cart(s,-3.146,-2.594);
  s.light(-3.882,2.71,-3.6,0x71bcff,14,8.21);
  s.light(3.19,1.99,-3.78,0xffbd63,3.14,4.52);
}
