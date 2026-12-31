import type { Room } from "./sequence";
import type { Stage07 } from "./scene07";
import type { puppet } from "./puppet";
import { thread } from "./puppet";
import { type Run, ease, spot } from "./choreography";

type G=CanvasRenderingContext2D;
const ink="#0b1324", gold="#f4be68", paper="#ffe9bc", steel="#94b9c8", skin="#edb17c", lake="#438e94";
export function box(g:G,x:number,y:number,w:number,h:number,c:string){
  g.fillStyle=c;g.fillRect(Math.round(x),Math.round(y),Math.round(w),Math.round(h));
}
export function glow(g:G,x:number,y:number,r:number,col:string){
  const a=g.createRadialGradient(x,y,0,x,y,r);a.addColorStop(0,col);a.addColorStop(1,"transparent");
  g.fillStyle=a;g.fillRect(x-r,y-r,2*r,2*r);
}
function line(g:G,x:number,y:number,X:number,Y:number,w:number,c:string){
  thread(g,spot(x,y),spot(X,Y),w,c);
}
function beam(g:G,x:number,y:number,X:number,Y:number,r:number,color:string){
  const d=Math.max(1,Math.hypot(X-x,Y-y)), nx=-(Y-y)/d*r,ny=(X-x)/d*r;
  const a=g.createLinearGradient(x,y,X,Y);a.addColorStop(0,color);a.addColorStop(1,"#fdf6c326");
  g.fillStyle=a;g.beginPath();g.moveTo(x,y);g.lineTo(X-nx,Y-ny);g.lineTo(X+nx,Y+ny);
  g.closePath();g.fill();glow(g,X,Y,r*1.6,"#fff4c594");
}
function sheet(g:G,x:number,y:number,m:number){
  box(g,x-10,y-3,22,8,ink);box(g,x-9,y-3,20,6,"#8c5741");
  for(const side of [-1,1]){
    const w=side>0?9:Math.max(1,Math.round(m*8));
    const left=x+(side>0?1:-w);
    box(g,left,y-5,w,7,paper);for(let i=0;i<3;i++)box(g,left+1,y-4+i*2,Math.max(1,w-2-i),1,i===0?"#895445":"#768089");
  }
  box(g,x,y-6,1,10,"#6c4850");
}
function keyRing(g:G,x:number,y:number,t:number){
  box(g,x-3,y-2,6,5,ink);box(g,x-2,y-2,4,5,gold);box(g,x-1,y-1,2,3,ink);
  for(let i=0;i<3;i++){
    const dx=x+(i-1)*3+Math.round(Math.sin(t/192+i)*1.3);
    line(g,x,y+2,dx,y+7+i,1,i===1?steel:gold);box(g,dx,y+6+i,2,1,paper);
  }
}
function radio(g:G,x:number,y:number,on:boolean){
  box(g,x-4,y-7,9,14,ink);box(g,x-3,y-12,2,6,ink);box(g,x-3,y-6,7,12,"#435a6a");
  box(g,x-2,y-5,5,3,on?"#abf8c6":"#283042");
  for(let k=0;k<3;k++)box(g,x-2,y+k*2,5,1,ink);
  if(on){glow(g,x,y-4,10,"#8de2af55");box(g,x+2,y-7,1,1,"#ff594b");}
}
function badge(g:G,x:number,y:number,broken=false){
  box(g,x-5,y-7,11,14,ink);box(g,x-4,y-6,9,12,paper);box(g,x-4,y-6,9,2,lake);
  box(g,x-2,y-3,5,5,"#6489b0");box(g,x-1,y-2,3,3,skin);box(g,x-2,y+1,5,2,ink);
  if(broken){line(g,x+3,y-5,x-1,y,1,ink);line(g,x-1,y,x+3,y+5,1,ink);}
}
function palm(g:G,x:number,y:number,fold:boolean,fabric=false){
  const c=fabric?"#ab7253":skin;
  box(g,x-5,y-3,10,7,ink);box(g,x-4,y-3,9,6,c);box(g,x-3,y+3,6,3,c);
  for(let i=0;i<4;i++){
    const l=[4,6,5,fold?1:4][i];box(g,x-4+i*2,y-3-l,2,l,c);box(g,x-4+i*2,y-3-l,1,l,"#633c39");
  }
  line(g,x-3,y+1,x-7,y-3,2,c);
}
function covered(g:G,x:number,y:number,c:string,raised=0){
  const w=43;
  box(g,x-23,y-2,51,3,"#070f1bb3");box(g,x-22,y-8,w,8,ink);
  box(g,x-12,y-11,22,4,ink);box(g,x-20,y-8,w-5,7,c);
  box(g,x-13,y-10,18,5,c);box(g,x-14,y-10,17,1,paper);
  box(g,x-21,y-8,9,3,"#59443d");box(g,x+16,y-4,9,3,ink);
  for(let j=0;j<4;j++)line(g,x-9+j*6,y-8,x-13+j*6,y-3,1,"#51403497");
  if(raised){
    line(g,x+3,y-6,x+15,y-5-raised,6,c);line(g,x+3,y-8,x+15,y-7-raised,1,paper);
  }
}

export function showSet(g:G,room:Room,s:Stage07,r:Run,t:number) {
  const words=r.prose;
  const at=(id:RegExp)=>s.revealed?.some(key=>id.test(key))??false;
  const b=(x:number,y:number,w:number,h:number,color:string)=>box(g,x,y,w,h,color);
  const active=r.subject?.kind, hand=r.target?.grip??0;
  if(room.id==="保安岗"){
    // Taped recorder and the house line have separate indicator lights.
    b(99,80,18,6,ink);b(100,81,16,4,"#506174");b(101,82,6,2,"#102739");
    b(102,82,3,1,active==="tap"?"#61f0cd":"#73b5c0");
    b(111,82,2,2,active==="tap"?"#ff5543":"#bd6650");
    if(/录音|回放|一条没少|进度条/.test(words)||active==="tap") {
      glow(g,111,83,19,"#83ecda52");
      for(let j=0;j<10;j++){
        const h=1+2*Math.sin(t/167+7*j)+2;
        b(99+2*j,78-h,1,h,"#80ece9");
      }
    }
    if(/交班簿|圆珠笔/.test(words))sheet(g,114,89,r.play);
    if(/钥匙/.test(words))keyRing(g,106,89,t);
    if(/发值班证|照片背后/.test(words))badge(g,111,88);
  }
  if(room.id==="中庭"){
    b(254,88,35,15,ink);b(255,89,33,13,"#70422d");b(252,87,40,3,"#c28551");
    b(258,92,26,7,"#45292b");b(259,92,24,5,"#986044");b(269,94,5,1,gold);
    if(at(/^B0[3-9]|^B1/)){
      if(active!=="picture"||hand<.4)b(268,85,10,2,paper);
      b(261,99,18,3,"#955136");b(261,94,3,14,"#804633");b(259,94,14,2,"#c68958");
      if(active!=="glove"||hand<.4)palm(g,269,96,false,true);
    }
    if(at(/^B06/) && !/脖子上|踮起脚/.test(words)){
      g.save();g.translate(284,105);g.scale(.82,.45);badge(g,0,0,true);g.restore();
    }
    if(active==="sweep" || /湿伞|伞布|感应器/.test(words)){
      b(110,101,2,8,ink);b(110,102,2,2,"#f58562");
      for(let j=0;j<5;j++)b(105+j*3,103-Math.sin(t/390)*j*.36,4,3,"#3a6176");
      b(117,105,10,1,steel);
    }
    if(/灰围裙的男人|二楼那人穿着保安服|也有个小康|楼上那人等/.test(words)){
      const x=216+Math.round(Math.sin(t/760));
      b(x-7,25,15,11,"#111928");b(x-8,34,17,8,"#273c53");
      b(x-4,30,11,5,"#bd825c");b(x-1,31,2,1,ink);b(x+4,31,1,1,ink);
      b(x-10,25,21,3,"#101826");b(x-17,39,35,2,"#657081");
      if(/灰围裙/.test(words))b(x-5,34,10,6,"#887262");
    }
    if(at(/^B10a|^B11a/)&&/空领子|贴在|眉毛|广告上/.test(words)){
      b(56,39,14,15,"#97675a");b(57,40,12,13,"#edc095");
      b(59,44,3,1,ink);b(65,44,3,1,ink);b(60,48,7,1,ink);
    }
  }
  if(room.id==="监控室"){
    b(144,84,31,5,ink);b(145,84,29,2,"#8296a0");
    for(let j=0;j<9;j++)b(146+3*j,85,2,1,j===4?gold:ink);
    if(/监控|录像|回放|第四次|屏幕|倒下|仰头|最后那几秒|巡更簿/.test(words) || active==="film"){
      const progress=active==="film"?(r.target?.working??0):r.play;
      b(137,21,69,38,ink);b(139,23,65,34,"#254651");
      for(let j=0;j<3;j++)b(146+j*19,25,2,21,"#4e6c74");
      b(139,45,65,10,"#345460");
      const x=148+Math.floor(progress*38);
      g.save();g.translate(x,47);
      if(/倒在|倒下|折了下去/.test(words))g.rotate(-ease((progress-.51)*3)*1.46);
      b(-3,-16,7,7,"#83b8b5");b(-4,-10,9,7,"#659b9e");b(-3,-4,2,5,ink);b(1,-4,2,5,ink);
      g.restore();
      b(141,25,2,2,"#ec7b63");b(142,53,progress*57+1,1,"#90e8d4");
      b(139,23+(t/100)%32,65,1,"#99ffff59");
    }
  }

  if(room.id==="员工通道"){
    if(at(/^D0[2-9]|^D1/) || /推床|床边/.test(words)){
      for(const x of [220,256]){
        b(x,92,3,12,steel);b(x-1,102,6,6,ink);b(x,103,4,3,"#5a767b");
      }
      b(213,91,56,3,ink);b(214,91,54,1,"#a0ced2");b(220,96,38,1,"#638d94");
      covered(g,238,91,"#8ca59c");b(223,87,6,4,lake);b(224,90,4,4,skin);
    }
    if(r.subject?.kind==="brake" && hand>.55)b(217,102,7,1,"#ed9d56");
    if(/两只右手|攥紧|落进了底下/.test(words)) {
      for(const y of [74,82]){b(86,y,15,3,skin);b(85,y-2,7,3,"#ffd499");b(99,y-1,3,4,lake);}
      b(89,67+13*r.play,3,3,paper);
    }
    if((active==="torch" && r.subject && r.subject.x<110) || /伸出左手|攥住韩队长|门里那只手/.test(words)){
      b(88,69,13,4,skin);b(90,68,4,2,"#ffd499");b(96,69,5,4,lake);b(97,69,1,4,paper);
    }
    if(/系灰围裙的男人|片湿漉漉的布/.test(words)){
      g.save();g.globalAlpha=ease(r.play*2)*.89;
      b(119,65,18,15,"#161a20");b(122,71,12,11,"#9d8677");b(125,74,8,2,"#15111a");
      b(117,80,24,25,"#172130");b(120,82,18,21,"#706960");
      b(120,98,18,4,"#483536");b(122,104,5,4,ink);b(131,104,6,4,ink);
      g.restore();
    }
    if(/兜帽|钢丝|绞进|半个身子/.test(words)){
      b(88,65,13,32,"#13212c");b(94,76,13,6,"#cea277");b(95,82,14,15,lake);
      line(g,100,83,91,64,1,paper);b(105,87,5,2,paper);
    }
  }
  if(room.id==="卸货口"){
    if(s.night?.street){
      b(222,91,38,4,ink);b(223,90,36,3,"#b67747");b(226,94,3,15,"#623737");b(253,94,3,15,"#623737");
      b(248,84,7,6,"#d3e1d3");b(247,84,9,2,paper);
      for(let j=0;j<3;j++)b(249+Math.sin(t/481+j)*2,81-j*3,2,2,"#efeccc77");
      return;
    }
    b(74,69,16,19,ink);b(75,70,14,17,"#455966");b(78,73,8,8,"#1d2b3d");
    b(81,s.night?.outage?80:74,4,5,gold);b(77,84,2,1,s.night?.outage?"#d15549":"#a6ec78");
    b(290,58,28,45,"#101725");b(291,59,26,43,"#3f5265");b(293,61,22,39,"#243343");
    b(293,61,2,39,"#677383");b(296,83,3,6,"#bc9252");
    if(at(/^E0[2-9]|^E1[01]/)&&!s.night?.exited) {
      covered(g,153,104,"#b07a2c");covered(g,242,104,"#c59337",
        active==="hook"?12*hand*(r.target?.working??0):/墙边.*雨衣|挑开/.test(words)?9*r.play:0);
      for(let j=0;j<12;j++){b(127+j*12,64,2,44,"#0e1824");b(127+j*12,64,1,43,"#5f6970");}
      b(124,65,141,3,"#243040");b(124,66,141,1,"#73848c");
      if(!at(/^E0[3-9]|^E1/) && !/扯开/.test(words)){
        const w=90*(1-hand*(r.target?.working??0));b(153,65,w,30,"#535449");b(153,66,w,2,"#848266");
        for(let j=0;j<w;j+=11)b(153+j,68,2,25,"#383b3e");
      }
    }
    if(/车灯|货车大灯/.test(words)||active==="lamp"){
      beam(g,65,89,152,98,19,"#fff8b679");glow(g,65,89,19,"#fff7accc");
    }
    if(/窗口.*人|白手套|仰头望去/.test(words)){
      b(183,20,30,19,ink);b(184,21,28,16,"#6d6c58");b(192,23,11,9,"#282433");
      b(192,27,10,6,"#d1a578");b(189,32,16,5,"#2e475c");b(206,27,3,7,paper);
    }
    if(/书包|水里那个|挥了挥手|爷爷，快过来/.test(words)||active==="sideways"){
      const x=217;
      b(x-6,82,13,12,ink);b(x-5,87,11,7,skin);b(x-2,88,1,2,ink);b(x+3,88,1,2,ink);
      b(x-8,95,16,12,"#923829");b(x-5,94,11,10,"#cf724e");b(x-6,103,12,4,"#283248");
      b(x-2,94,4,5,paper);line(g,x+5,96,x+11+3*Math.sin(t/170),87,3,skin);
      b(x-23,110,49,2,"#9eabc473");b(x-12,113,32,1,"#99aada8a");
      if(/灰围裙/.test(words)){b(x-9,111,18,9,"#656269");b(x-6,119,12,5,"#2b344078");}
    }
  }
}

export function heldProp(g:G,r:Run,pose:ReturnType<typeof puppet>,dir:number,t:number,label:string){
  if(!r.target || !r.subject || r.target.grip<.12)return;
  const {x,y}=pose.hand, tip=r.subject,k=tip.kind,q=r.target.working,f=dir;
  const b=(dx:number,dy:number,w:number,h:number,c:string)=>box(g,x+dx,y+dy,w,h,c);
  g.save();g.globalAlpha=ease((r.target.grip-.1)/.4);
  switch(k){
    case "camera":
      b(-5,-9,11,12,ink);b(-4,-8,9,10,"#4282a2");b(-3,-7,7,6,"#b6ddf2");b(-3,0,3,1,paper);
      if(q>.36&&q<.73)glow(g,x,y-7,23,"#d6faffdb");break;
    case "phone":
      b(-10,-3,20,3,ink);b(-10,-4,5,6,"#4a5f73");b(6,-4,5,6,"#4a5f73");
      line(g,x-6,y+1,x-11,y+7,1,"#364f5e");break;
    case "radio":case "send":
      radio(g,x+f*2,y-1,!/自己断电/.test(label)||q<.9);break;
    case "torch":{
      const bx=x+f*7,by=y+(tip.y<77?-3:1);
      beam(g,bx,by,tip.x,tip.y<77?70:tip.y,7+q*4,"#fff3bfa9");
      line(g,x-2*f,y+1,bx,by,4,ink);line(g,x-2*f,y+1,bx,by,2,steel);
      box(g,bx-1,by-2,3,4,paper);break;
    }
    case "glove":palm(g,x,y-4,false,true);break;
    case "coin":b(-2,-4,5,4,ink);b(-1,-4,3,3,paper);break;
    case "picture":case "tag":badge(g,x,y-4);break;
    case "keys":keyRing(g,x,y,t);break;
    case "desk":case "book":case "write":sheet(g,x,y,k==="book"?1-q:q);break;
    case "film":case "tap":case "lever":case "lamp":
      glow(g,x,y,12,k==="lever"?"#f6c27276":"#69e2f457");break;
    case "cord":
      line(g,x,y,x+dir*9,y+7,2,ink);b(dir*9,y>90?3:5,4,3,steel);break;
    case "bar":case "hook":{
      const tx=tip.x,ty=tip.y-(k==="hook"?12*q:5);
      line(g,x-dir*5,y-1,tx,ty,3,ink);line(g,x-dir*5,y-1,tx,ty,1,steel);
      line(g,tx,ty,tx,ty-5,2,steel);
      line(g,tx,ty-5,tx-3*dir,ty-5,1,paper);break;
    }
    case "strap":case "knot":case "ring":
      line(g,x,y,tip.x,tip.y,3,ink);line(g,x,y,tip.x,tip.y,2,gold);break;
  }
  g.restore();
}

// Detail is cut in only on the actual sentence disclosing it. It never
// consults a role's notes, the final world state, or an unplayed beat.
export function evidenceText(s:string) {
  if(/小指.{0,8}(短了|缺了|只剩)|断处的皮/.test(s))return "short";
  if(/小指.{0,8}蓝漆|五根手指，一根不少/.test(s))return "blue";
  if(/旧疤|月牙.{0,3}疤/.test(s) && !/没疤|没有疤|哪只/.test(s))return "scar";
  if(/缝死|小指.{1,8}折了两道/.test(s))return "stitches";
  if(/照片碎了|证件照碎|照片平平整整/.test(s))return s.includes("碎")?"shattered":"intact";
}

export function detail(g:G,r:Run,t:number) {
  const item=evidenceText(r.prose);
  if(!item)return;
  g.save();
  const u=ease(r.play*4);
  g.globalAlpha=u; g.translate(299+Math.round((1-u)*5),38);
  box(g,-34,-27,69,55,"#071120db");
  box(g,-32,-25,65,51,"#998869");box(g,-31,-24,63,49,"#101b24");
  glow(g,0,2,33,"#b0bd964d");
  if(item==="shattered"||item==="intact"){
    g.save();g.scale(2.5,2.6);badge(g,0,0,item==="shattered");g.restore();
    if(item==="shattered"){
      line(g,-9,-4,2,-2,1,ink);line(g,0,1,10,-1,1,ink);
      line(g,0,1,-9,7,1,paper);
    }
  }else if(item==="scar"){
    box(g,-30,-8,33,19,"#347670");box(g,-10,-8,5,19,paper);box(g,-3,-7,27,16,"#e4a575");
    box(g,16,-10,14,19,"#efb783");line(g,19,-7,12,-15,6,"#ffcb96");
    for(let j=0;j<11;j++){
      const v=j*Math.PI/10;
      box(g,8-4*Math.sin(v),1+Math.cos(v)*5,2,2,"#954739");
    }
  }else{
    g.translate(0,5);g.scale(2.2,2.25);palm(g,0,0,item!=="blue",item==="stitches");
    if(item==="blue")box(g,3,-7,1,2,"#265da1");
    if(item==="stitches")for(let j=0;j<3;j++)box(g,j+2,-3+j,1,1,paper);
  }
  // Edge of the light, outside the object itself.
  box(g,-29,-21,6,1,gold);box(g,-29,-21,1,7,gold);box(g,24,21,6,1,gold);
  box(g,29,15,1,6,gold);box(g,-25,20,9,1,"#e4c471"+(t%1500<600?"bb":"66"));
  g.restore();
}

