import type { Guest, SpeakerPoint } from "./speakers";
import type { Shot } from "./sequence";
import { drawPerson } from "./sprites";

type Ink=CanvasRenderingContext2D;
type Box=(x:number,y:number,w:number,h:number,c:string)=>void;
const edge="#110f1d", gold="#fbd380";

function shower(b:Box,x:number,y:number,w:number,h:number,t:number) {
  for(let i=0;i<Math.ceil(w*h/192);i++){
    const j=Math.floor((i*59+t*(.075+(i%3)*.018))%(h-6));
    const a=x+(i*71+w-Math.floor(j*.19))%w;
    b(a,y+j,1,3,i%3?"#a6dbfa57":"#98c9e683");
    b(a-1,y+j+3,1,2,"#bce2fd40");
  }
}

function caseOnBelt(b:Box,x:number,y:number){
  b(x-18,y,36,2,"#0f141bcc"); b(x-5,y-21,10,4,edge); b(x-3,y-20,6,3,"#5d6574");
  b(x-15,y-18,30,19,edge); b(x-14,y-17,28,16,"#21395e"); b(x-13,y-16,25,14,"#1d659d");
  b(x-13,y-16,24,3,"#51a3cd"); b(x-12,y-16,14,1,"#9cd3e4"); b(x-14,y-12,28,1,edge);
  for(const i of [-10,7]){
    b(x+i,y-17,3,16,"#563431");b(x+i,y-16,2,13,"#935639");b(x+i,y-13,2,3,gold);
    b(x+i,y,3,2,edge);
  }
  b(x-2,y-13,4,3,"#e5c584");b(x+3,y-10,5,6,"#eacc9b");b(x+3,y-8,4,1,"#ad674e");
}

function telephone(b:Box,t:number,speaking:boolean,lift:number) {
  b(72,73,33,2,"#0e111ccc");b(76,65,26,9,edge);b(79,59,20,7,edge);
  b(77,66,24,6,"#8e2225");b(80,60,18,9,"#ce392a");b(78,65,21,2,"#f34d32");
  b(80,61,15,1,"#ff9972"); b(84,63,10,7,edge);b(85,62,8,9,edge);b(85,64,8,5,"#e8ab71");
  b(86,63,6,7,"#e8ab71");b(87,65,4,3,"#5e3433");
  for(const x of [86,89,91])for(const y of [64,68])b(x,y,1,1,edge);
  const y=54-lift;
  for(let i=0;i<71-y;i++)b(103+(i%3===1?2:1),y+i,2,1,edge);
  b(78,y-1,22,5,edge);b(75,y+1,28,5,edge);b(76,y+2,26,2,"#9d1d27");
  b(79,y,20,3,"#e7422e");b(80,y,15,1,"#ff9670");b(81,y+4,16,2,edge);
  for(const x of [74,97]){b(x,y+3,7,5,edge);b(x+1,y+3,5,3,"#b82b22");}
  if(speaking)for(let i=0;i<3;i++){
    const h=3+Math.round(2*Math.sin(t/137+i));
    b(110+i*3,y+5-h,2,h*2,"#ddc4ff");
  }
}

// Drawn in the same 352 x 132 space as the party. Sounds attached to a
// prop never summon a second person. The finger only follows a visible cue.
export function drawInn(g:Ink,room:string,shot:Shot,p:number,t:number,guest:Guest|undefined,
  speaker:string|undefined,caption:string,age:number):SpeakerPoint|undefined {
  const b:Box=(x,y,w,h,c)=>{g.fillStyle=c;g.fillRect(x,y,w,h);};
  const active=guest && guest.name===speaker;
  const touching=shot.room.id===room && !shot.from && p>.30 && p<.78 && !shot.speech;
  const action=touching?shot.label:"";
  const source=guest?.source;
  if(guest && source==="window"){
    const x=room==="夜班前台"?308:296;
    g.save();g.translate(x,91);g.scale(.86,.86);g.globalAlpha=.82;
    drawPerson(g,{id:guest.name,name:guest.name,alive:true,order:16},active?"talk":"watch",-1,t,0,16);
    g.restore();
    b(x-12,54,25,38,"#336b941d");
    for(let i=0;i<14;i++)b(x+7-i,57+2*i,2,2,"#d8e9ea2a");
  }
  if(room==="夜班前台"){
    shower(b,271,9,81,102,t);
    const tray=/箱底/.test(action)||/茶盘里浮起/.test(caption);
    if(/洇开|箱底|茶盘/.test(caption+action)){
      const pulse=Math.min(16,Math.floor(age/120));
      b(136-pulse,112,2*pulse+14,2,"#426480b8");b(136-pulse,112,12,1,"#8cb3c591");
      b(150-pulse,115,8+Math.floor(pulse/2),1,"#a8d9dc84");
      b(126,104+Math.floor(t/86)%9,1,2,"#aad9f1");
    }
    caseOnBelt(b,141,tray?99:107);
    if(tray){
      b(123,102,38,3,"#673922");b(124,102,36,1,"#9cbeb9");b(124,104,36,1,"#c18b57");
      if(/茶盘里浮起/.test(caption)){b(131,101,3,1,"#464b1f");b(145,101,3,1,"#584427");}
    }
    for(let i=0;i<3;i++){
      const dy=(Math.floor(t/140)+4*i)%13;
      b(52+i*2+Math.round(Math.sin(dy*.56)),64-dy,1,3,"#ffefce5e");
    }
    if(source==="window")return {x:308,y:56,source};
  }else if(room==="行李房"){
    const moving=/箱|行李|传送|蓝/.test(action);
    const shift=moving?Math.round(12*Math.sin((p-.3)*Math.PI/.48)):0;
    for(let i=0;i<18;i++)b(73+i*14+shift,85,3,1,"#bed3e054");
    caseOnBelt(b,142+shift,82);
    if(/珠扣弹|弹出.{0,4}珠扣/.test(caption)){
      const u=Math.min(1,age/1540);
      const distance=Math.min(1,u/.7);
      const bounce=u>.7?Math.sin((u-.7)/.3*Math.PI)*9:0;
      const x=Math.round(277-90*u);
      const y=Math.round(70+43*distance-32*Math.sin(Math.PI*distance)-bounce);
      b(x-3,114,7,1,"#110e19a8");
      b(x-2,y-2,5,5,edge);b(x-2,y-1,5,3,"#c69058");b(x-1,y-2,3,4,"#ffeec7");
      b(x,y,1,1,"#a26538");b(x-1,y-2,1,1,"#fff");
    }
    if(/扣子|小兜/.test(action)){
      for(let i=0;i<4;i++){
        b(125+i*4,75+i%2*2,5,12,edge);
        b(126+i*4,76+i%2*2,3,9,"#b88f61");
      }
      b(124,81,23,13,edge);b(125,82,21,11,"#826c4a");b(125,84,21,2,"#c6a25e");
      b(128,92,16,3,"#533929");b(128,93,15,1,"#c6a25e");
      b(133,82,10,1,edge);b(144,82,2,7,"#eea15b");
      if(/扣子/.test(action)){
        const y=72+Math.min(9,Math.round((p-.30)*36));
        b(135,y-1,5,5,edge);b(136,y,3,3,"#f7e3b7");b(137,y+1,1,1,"#8a5537");
      }
    }
    if(source==="curtain" || /帘|窗口/.test(action)){
      const gap=3+Math.round(1.5*Math.sin(t/380));
      b(282,33,gap,39,"#140f1dbb");
      b(282+gap,38,1,31,"#eed7b194");
      b(281,58,1,11,"#ffb767b3");
      if(source==="curtain")return {x:283,y:57,source};
    }
  }else if(room==="布草间"){
    shower(b,111,8,72,52,t);
    if(/雨衣客|穿雨衣的客人/.test(caption)){
      b(147,39,9,6,"#967531");b(145,41,13,8,"#c2a336");
      b(144,48,16,11,"#94782d");b(149,48,6,11,"#574c33");b(145,45,13,2,"#ecd284");
    }
    if(/针|剪|缝|线|布/.test(action)){
      const h=Math.round(2*Math.sin(t/64));
      b(270,51,1,11+h,"#fff6bc");b(264,63+h,15,1,"#d8ba89");
    }
  }else if(room==="十七号柜"){
    const glow=Math.round(2+Math.sin(t/480));
    b(283,29,glow,68,active?"#ffe2a399":"#ffbe6740");
    if(/手指|指尖|手背|手心|手掌|只手|半截手|手伸|手从/.test(caption)){
      const x=283+Math.round(1.3*Math.sin(t/480));
      b(x-4,68,8,11,"#381f28");b(x-4,69,6,9,"#ae7666");
      for(let i=0;i<4;i++){
        b(x-8+(i%3),68+i*3,8,3,"#48242e");b(x-7+(i%3),68+i*3,7,2,"#f3b88e");
      }
    }
    if(source==="cabinet")return {x:284,y:63,source};
  }else if(room==="廊下公话"){
    shower(b,145,16,181,75,t);
    const lift=/接听|话筒|听筒|电话|公话/.test(action)?5:0;
    telephone(b,t,!!active&&source==="phone",lift);
    if(source==="phone")return {x:89,y:53-lift,source};
    if(source==="window")return {x:296,y:56,source};
  }else if(room==="发车雨棚"){
    shower(b,0,32,352,76,t);
    // The service hatch stands on the other side of the coach.
    b(307,44,45,60,edge);b(308,46,44,56,"#54342d");b(310,48,39,33,"#231a22");
    for(let i=0;i<7;i++){
      const extra=i===3&&active&&source==="cabinet"?4:0;
      b(311+i*5+extra,49,5,29,"#803a35");b(312+i*5+extra,49,2,27,"#a6513d");
    }
    b(305,80,47,3,"#b0704d");b(305,82,47,1,edge);
    b(300,85,6,3,Math.sin(t/760)>.3?"#ffde91b3":"#ffd4725c");
    for(let i=0;i<7;i++)b(299+(3*i)%8,107+i*2,7+i%4,1,"#ffde8033");
    if(source==="cabinet")return {x:327,y:67,source};
  }else if(room==="末班车"){
    for(const x of [25,90,166,227,293])shower(b,x,38,34,36,t);
    if(source==="cabinet"){
      b(298,41,23,33,"#884c3280");b(309,41,1,33,"#ffdd8bcb");b(305,61,3,2,gold);
      return {x:309,y:57,source};
    }
  }
}
