import type { Room,Shot } from "./sequence";
import type { SpeakerPoint } from "./speakers";
import { lineup07, type Stage07, type Resident } from "./scene07";
import { drawPerson } from "./sprites";

type Brush=CanvasRenderingContext2D;
const ink="#101622", brass="#ffcb77",cold="#91e7ef";
function block(g:Brush,x:number,y:number,w:number,h:number,c:string){
  g.fillStyle=c;g.fillRect(Math.round(x),Math.round(y),w,h);
}
function light(g:Brush,x:number,y:number,r:number,color:string){
  const glow=g.createRadialGradient(x,y,0,x,y,r);
  glow.addColorStop(0,color);glow.addColorStop(1,"transparent");
  g.fillStyle=glow;g.fillRect(x-r,y-r,r*2,r*2);
}
function windowRain(g:Brush,t:number){
  for(let i=0;i<36;i++){
    const y=(t*.046+i*19)%65+17;
    block(g,115+i*41%112-y*.04,y,1,i%4+1,"#95c0e239");
  }
}
export function handset(g:Brush,x:number,y:number,t:number,talking:boolean):SpeakerPoint{
  const b=(dx:number,dy:number,w:number,h:number,c:string)=>block(g,x+dx,y+dy,w,h,c);
  light(g,x,y-7,18,talking?"#4adfed77":"#74e9ff34");
  b(-8,0,17,2,ink);b(-6,-16,12,17,ink);b(-5,-15,10,14,"#637584");
  b(-4,-14,8,12,"#13506b");b(-2,-13,4,1,"#a8fbff");b(-2,-4,4,1,"#f47e6b");
  for(let i=0;i<3;i++){
    const h=talking?2+Math.round(Math.sin(t/115+i)*1.6):1;
    b(-3+i*2,-8-h,1,2*h,"#a8fff6");
  }
  if(talking)for(const side of [-1,1]){
    b(side*7,-12,1,6,cold);
    b(side*9,-13,1,8,Math.sin(t/170)>.1?cold:"#57aab577");
  }
  return {x,y:y-17,source:"phone"};
}

// One canvas unit is one logical pixel. The scenery never depends on who
// the investigation will eventually identify or which route a player prefers.
export function fixtures(g:Brush,room:Room,state:Stage07,s:Shot,t:number,age:number,movingPhone=false):SpeakerPoint|undefined{
  const b=(x:number,y:number,w:number,h:number,c:string)=>block(g,x,y,w,h,c);
  const operating=!s.from&&s.pose!=="watch"&&s.pose!=="arrive"&&!s.speech;
  if(room.id==="保安岗"){
    windowRain(g,t);
    g.save();g.translate(0,4);
    // Takeaway meals, chopsticks, a lit turnstile, and the phone on the sill.
    for(let i=0;i<2;i++){
      b(42+i*2,76-i*5,17,5,ink);b(43+i*2,76-i*5,15,4,"#bd8762");
      b(42+i*2,75-i*5,17,2,"#ffebc7");b(52+i*2,75-i*5,2,4,"#a64433");
      for(let j=0;j<4;j++)b(47+i*6+Math.sin(t/440+i+j*.8),67-j*2,1,2,"#fff9cb72");
    }
    b(45,68,16,1,brass);b(46,69,15,1,"#8a4934");
    g.restore();
    b(162,82,3,2,Math.sin(t/600)>0?"#6cfaa6":"#29895e");
    if(state.phone && !movingPhone){
      const point=handset(g,73,85,t,state.night?.source==="phone");
      if(state.night?.source==="phone")return point;
    }
  }
  if(room.id==="监控室"){
    const scanning=operating&&/监控|回放|倒放|录像|快进|屏/.test(s.label);
    const focus=179;
    for(let i=0;i<6;i++){
      b(63+i*36,18,2,1,Math.sin(t/630+i)>.5?"#ff775f":"#813235");
      b(60+i*36,16+Math.floor((t/(scanning?47:136)+i*13)%16),32,1,"#a2fafa26");
    }
    if(scanning){
      light(g,focus,52,46,"#5af4ff49");
      for(const x of [149,180])for(const y of [38,56]){
        b(x,y,5,1,cold);b(x+(x>150?4:0),y+(y===38?0:-3),1,4,cold);
      }
      b(150,54,Math.floor(t/63)%34,1,brass);
    }
  }
  if(room.id==="员工通道"){
    const lit=Math.sin(t/1260)>.96;
    b(0,0,352,132,lit?"#090d1c55":"#1426240d");
    if(!lit)light(g,230,31,33,"#95ffc42a");
    b(66,71,2,2,"#edb76a");b(125,71,2,2,"#edb76a");
    const lift=state.night?.lift;
    if(lift){
      const gap=lift==="open"?16:lift==="closed"?1:3;
      b(99-gap,48,2*gap,64,"#091019");
      b(98-gap,48,1,64,"#415048");b(99+gap,48,1,64,"#57605a");
      if(lift==="open"){
        b(85,49,28,49,"#19282d");b(85,51,28,2,"#948461");b(87,56,24,40,"#243135");
        b(85,80,28,2,"#10191f");b(85,82,28,1,"#506068");b(83,107,32,3,"#9e916a");
      }else if(lift==="hand"){
        const y=71+Math.round(Math.sin(t/330));
        b(87,y-3,14,6,ink);b(88,y-2,12,4,"#bb8464");b(89,y-2,8,3,"#ffe0bc");
        b(95,y-3,5,6,"#408b7e");b(95,y-3,1,6,"#c8e0b1");
        for(let j=0;j<3;j++)b(83+Math.abs(j-1),y-3+j*2,5,1,"#ffd5a7");
        b(88,y-5,2,3,"#ffe3be");
      }
      if(lift==="knock" || state.night?.source==="lift"){
        for(const side of [-1,1]){
          b(99+side*7,53,1,5,brass);
          if(Math.sin(t/125)>0)b(99+side*10,51,1,9,"#ffe7b3");
        }
      }
      if(state.night?.source==="lift")return {x:99,y:54,source:"lift"};
    }
    if(operating&&/电梯|货梯|按键/.test(s.label))light(g,126,72,12,"#ffb3439c");
  }
  if(room.id==="中庭"){
    // The desk phone is visible before it rings. Keep the handset separate
    // from the guard until he actually comes down from the control room.
    const ringing=state.night?.deskCall || state.night?.source==="phone";
    b(33,87,47,17,ink);b(35,88,43,15,"#485468");b(34,89,45,2,"#a89579");
    b(37,92,39,9,"#364357");b(37,99,39,1,"#232c40");b(31,85,51,3,ink);
    b(32,85,49,1,"#b4bfc6");b(47,79,17,6,ink);b(48,79,15,5,"#396873");
    b(46,76,19,3,ink);b(47,77,17,1,"#90b7be");b(46,78,4,3,ink);b(61,78,4,3,ink);
    b(52,81,7,2,ringing?"#abfff1":"#152f45");
    if(ringing){
      light(g,55,80,16,"#74e6ef62");
      for(const side of [-1,1]){
        b(55+side*12,75,1,6,cold);
        if(Math.sin(t/120)>0)b(55+side*14,74,1,8,cold);
      }
    }
    // Backlit children's clothing ad, switched off only on the public branch.
    b(47,32,31,36,ink);b(48,33,29,34,"#47617c");b(49,34,27,32,"#0c1726");
    if(!state.night?.adOff){
      light(g,62,50,36,"#ffba7759");
      b(49,34,27,32,"#ffd697");b(50,35,25,30,"#ef966e");
      b(51,38,23,19,"#ffcd8b");b(57,42,11,13,"#2b727a");b(54,43,17,5,"#429598");
      b(60,42,5,2,"#ffdc9a");b(58,49,9,2,"#ffda8e");b(58,53,9,1,"#a6e1ce");
      b(54,60,11,2,"#ffe2ad");b(66,60,5,2,"#ffe2ad");
      for(let j=0;j<5;j++)b(53+j*2,109+j*2,19-j*3,1,"#ffbd8161");
    }else b(72,66,2,1,"#ab4931");
    // Guide light on the handrail. Reflections follow the same phase.
    const p=(t/5300)%1;
    b(115+p*113,101-p*65,3,1,"#b4faf9b3");
    for(let i=0;i<15;i++)b(117+i*5,108+Math.sin(i*23+t/915)*4,5,1,"#63cbe839");
    if(state.night?.source==="phone")return {x:55,y:75,source:"phone"};
  }
  if(room.id==="卸货口"){
    const night=state.night;
    const lift=night?.shutter==="opening"?Math.min(1,age/1600):night?.shutter==="open"?1:0;
    if(lift<1){
      const h=Math.ceil((1-lift)*64);
      b(123,46,145,h,"#303e52");
      for(let j=0;j<h-2;j+=4){b(123,46+j,145,1,"#414e63");b(123,47+j,145,1,"#1b2435");}
      b(123,45+h,145,2,ink);b(186,43+h,18,2,"#96a2aa");
    }
    if(night?.outage)b(0,0,352,132,"#071124a8");
    if(lift>0)light(g,185,80,78,"#ffdeb940");
    if(night?.street){
      // Street-side coda. The public scene ID remains the loading bay.
      b(0,0,352,78,"#9493b7");b(0,32,352,50,"#ecb0ae");b(0,58,352,25,"#f9cdac");
      for(let i=0;i<24;i++){
        const x=i*16,y=32+i*27%35;
        b(x,y,17,84-y,"#535775");b(x+1,y+1,6,82-y,"#6f6982");
        for(let j=y+4;j<78;j+=6)b(x+10,j,3,3,j%3?"#454f6a":"#f6c98a");
      }
      b(0,80,352,52,"#383e56");b(0,85,352,2,"#e5b494");
      for(let k=0;k<11;k++)b(k*35,94,22,1,"#b69d8f");
      b(0,105,352,27,"#525368");b(0,105,352,2,"#89818d");
      for(let k=0;k<7;k++)b(10+k*51,107,1,25,"#44485b");
      light(g,174,58,96,"#ffa56c59");
    }
    for(let i=0;i<20;i++)b(132+i*43%93,94-(t/107+i*17)%40,1,1,"#fff0c555");
  }
  if(state.night?.source==="phone")return handset(g,72,92,t,true);
  if(state.night?.source==="radio"){
    const x=room.people.some(p=>p.name===state.target)?
      lineup07(room,room.people.findIndex(p=>p.name===state.target)):lineup07(room,0)||106;
    const rx=x-16;
    light(g,rx,83,17,"#b59afd70");b(rx-4,76,9,16,ink);b(rx-3,71,2,6,ink);
    b(rx-3,77,7,13,"#34445e");b(rx-2,79,5,3,"#c0eebf");
    for(let j=0;j<3;j++)b(rx-2,84+j*2,5,1,ink);
    b(rx-7,78,1,6,"#c4c0fe");if(Math.sin(t/120)>0)b(rx-9,76,1,10,"#afa0ff");
    return {x:rx,y:71,source:"radio"};
  }
  if(state.night?.source==="recording"){
    const x=184,y=51;
    light(g,x,y,38,"#9397f555");b(x-16,y-11,32,21,ink);b(x-15,y-10,30,19,"#1e4959");
    b(x-4,y-8,8,7,"#94c6bc");b(x-3,y-1,6,2,"#669398");b(x-9,y+1,18,7,"#7bb9bb");
    b(x-12,y-8,2,2,"#ff6657");b(x-15,y-10+Math.floor(t/55)%19,30,1,"#abfff6a1");
    b(x-15,y+10,30,1,"#c8bcfa");
    return {x,y:y-10,source:"recording"};
  }
}

function witness(g:Brush,c:Resident,t:number,talking:boolean,look:number){
  const dir=look<c.x?-1:1;
  const bob=Math.sin(t/230+c.style)>.45?-1:0;
  g.save();g.translate(c.x,c.y);
  drawPerson(g,{id:c.name,name:c.name,order:c.style,alive:true},talking?"talk":"watch",dir,t,0,c.style);
  g.scale(dir,1);g.translate(0,bob);
  const b=(x:number,y:number,w:number,h:number,color:string)=>block(g,x,y,w,h,color);
  let height=37;
  if(c.costume==="chief"||c.costume==="guard"){
    const senior=c.costume==="chief";
    height=41;
    b(-9,-41,17,7,ink);b(-11,-39,21,5,ink);
    b(-9,-39,18,4,"#345471");b(-8,-40,15,1,"#537391");
    b(-9,-35,18,1,senior?brass:cold);b(2,-34,11,2,ink);
    b(3,-39,3,3,senior?brass:"#aac2cb");b(4,-36,1,1,"#fef5cb");
    b(-5,-20,10,1,"#8ba4b5");b(-4,-17,5,2,senior?brass:cold);
    b(-9,-23,3,8,ink);b(-9,-20,3,1,"#4d6c86");b(-9,-26,1,4,ink);
    b(-8,-18,1,1,"#aef36d");
    if(senior)b(-6,-22,3,2,"#d19b6c");
  }else if(c.costume==="repair"){
    b(-5,-19,2,6,ink);b(5,-19,1,6,ink);
    b(-4,-16,10,9,"#572e25");b(-3,-16,8,7,"#a25a36");b(-2,-13,6,3,"#713522");
    b(-3,-13,1,2,brass);b(2,-15,1,4,"#c9cecc");
    b(-9,-31,16,1,ink);b(-5,-30,6,2,"#a7d6d2");b(3,-30,4,2,"#a7d6d2");
    b(0,-24,3,1,"#ad8c75");
  }else if(c.costume==="cleaner"){
    // Identical workwear, different hair. Neither the costume nor its
    // animation distinguishes a day worker from a night worker.
    b(-7,-19,14,2,"#ecf1bc");b(-7,-12,14,2,"#bad1a4");
    b(-3,-16,4,3,"#f8efc6");b(-3,-16,4,1,"#688187");
    b(-14,-33,6,7,ink);b(-13,-32,4,5,c.style===31?"#593c48":"#263249");
    if(c.style===31){b(-7,-32,2,2,"#dfc8ac");b(-4,-26,3,1,"#d9a171");}
    else {b(-14,-30,4,10,ink);b(-13,-30,2,9,"#443548");b(-13,-31,4,2,brass);}
  }
  g.restore();
  return {x:c.x,y:c.y-height+bob,source:"npc" as const};
}

export function drawMall(g:Brush,room:Room,state:Stage07,s:Shot,t:number,age:number):SpeakerPoint|undefined{
  const transmission=fixtures(g,room,state,s,t,age);
  const to=room.people.findIndex(p=>p.name===state.target);
  const look=to<0?state.cast.find(c=>c.name===state.target)?.x??176:lineup07(room,to);
  const voice=transmission??state.cast.find(c=>c.name===state.talking);
  let point=transmission;
  for(const c of state.cast){
    const speaking=c.name===state.talking && !transmission;
    if(c.costume==="guard" && state.night?.guard){
      const falling=state.night.guard==="down" && state.night.falling;
      const p=falling?Math.min(1,age/920):1;
      g.save();g.translate(c.x,c.y);
      drawPerson(g,{id:c.name,name:c.name,alive:true,order:c.style},"down",1,p*920,p,c.style);
      if(p>.5){block(g,-24,-4,11,5,ink);block(g,-23,-3,10,3,"#45698a");}
      g.restore();
      if(speaking)point={x:c.x-17,y:c.y-20,source:"npc"};
      continue;
    }
    const top=witness(g,c,t,speaking,speaking?look:voice?.x??176);
    if(speaking)point=top;
  }
  return point;
}

export function mallSubject(room:string,label:string){
  switch(room){
    case "保安岗":return /门|闸|刷卡/.test(label)?164:/钥匙|盒饭|筷子/.test(label)?53:73;
    case "中庭":return /扶梯|电梯/.test(label)?113:/修鞋|摊/.test(label)?268:64;
    case "监控室":return /门/.test(label)?310:/登记|值班|记录|本子/.test(label)?50:149;
    case "员工通道":return /车|水桶|保洁/.test(label)?217:/门|出口/.test(label)?309:125;
    case "卸货口":return /车|货|箱/.test(label)?66:219;
  }
}
