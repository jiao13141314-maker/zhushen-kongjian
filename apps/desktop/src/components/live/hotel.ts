import type { UiView } from "../../types";
import { cycleStart, type Shot } from "./sequence.ts";
import { drawPerson } from "./sprites.ts";

type Brush = CanvasRenderingContext2D;

// The camera may be several rounds behind the live view. In particular, never
// put the key in the player's hand while the check is still being made.
export function hotelAt(view:UiView,end:number) {
  if (view.world_id!=="零点退房") return;
  const facts=new Set<string>();
  let beat="", room="",legacy=false;
  for (let i=cycleStart(view.events);i<end && i<view.events.length;i++) {
    const e=view.events[i];
    if (e.visibility!=="public" || e.payload.content_hidden===true) continue;
    const p=e.payload;
    if (e.event_type==="WorldFactChanged" && p.scope==="discovered" && typeof p.clue_id==="string") {
      facts.add(p.clue_id);
    }
    if (e.event_type==="KeeperBeatPlayed" && typeof p.beat_id==="string") {
      beat=p.beat_id;
      room=typeof p.scene_id==="string" ? p.scene_id : "";
      legacy=beat.startsWith("旅_") && !p.chapter && !p.story_turn &&
        ["长明前台","送洗口","值夜柜","旋转门"].includes(room);
    }
  }
  return {facts,beat,room,legacy};
}
export type HotelFrame=NonNullable<ReturnType<typeof hotelAt>> & {speaker?:string; age:number};

// Speech bubble anchors in stage pixels (352 × 132). The receiver is the
// source of telephone voices. No speaker is inferred for unknown names.
const anchors:Record<string,Record<string,{x:number;y:number}>>={
  长明前台:{于灯:{x:65,y:54},孟冬:{x:266,y:64}},
  送洗口:{于灯:{x:51,y:62},孟冬:{x:305,y:62}},
  值夜柜:{于灯:{x:173,y:49},孟冬:{x:48,y:64}},
  旋转门:{于灯:{x:226,y:55},孟冬:{x:53,y:65},镜中的住客:{x:282,y:68},
    听筒里的你:{x:282,y:68},叫早总机:{x:282,y:68},电话:{x:282,y:68},代班的你:{x:101,y:55}},
};
export function hotelAnchor(room:string,speaker:string):{x:number;y:number}|undefined {
  if (!Object.prototype.hasOwnProperty.call(anchors,room) ||
      !Object.prototype.hasOwnProperty.call(anchors[room],speaker)) return;
  return anchors[room][speaker];
}

function onPhone(f:HotelFrame) {
  return ["旅_交班","旅_客人放行","旅_终长途电话","旅_尾声"].includes(f.beat);
}
function receiver(f:HotelFrame) {
  return ["镜中的住客","听筒里的你","叫早总机","电话"].includes(f.speaker??"");
}

// Match the actors and props actually painted below, not just the room map.
export function hotelSpeaker(room:string,frame:HotelFrame):{x:number;y:number}|undefined {
  const {speaker,beat}=frame;
  if (!speaker || !beat || frame.room!==room) return;
  const point=hotelAnchor(room,speaker);
  if (!point) return;
  switch(room) {
    case "长明前台": return speaker==="于灯" || beat==="旅_旧字" || beat==="旅_残字" ? point : undefined;
    case "送洗口": return (speaker==="于灯")===(beat==="旅_值夜人") ? point : undefined;
    case "值夜柜": return speaker==="孟冬" ? beat==="旅_母子" ? point : undefined :
      beat==="旅_钥匙" || beat==="旅_卡索" ? point : undefined;
    case "旋转门":
      if(receiver(frame))return onPhone(frame)?point:undefined;
      if(speaker==="代班的你")return beat==="旅_终一夜"?point:undefined;
      return point;
  }
}

const ink="#140f1c", brass="#d39647", gold="#ffda78", paper="#fff4d7";
function box(g:Brush,x:number,y:number,w:number,h:number,color:string) {
  g.fillStyle=color;
  g.fillRect(Math.round(x),Math.round(y),w,h);
}

function gleam(g:Brush,x:number,y:number,t:number) {
  const r=2+Math.round(Math.sin(t*.005));
  box(g,x-r,y,r*2+1,1,gold);
  box(g,x,y-r,1,2*r+1,paper);
}

function ticket(g:Brush,x:number,y:number,yellow:boolean,stamped=false) {
  box(g,x-5,y-6,11,14,ink);
  box(g,x-4,y-5,9,12,yellow?"#ffcf4f":paper);
  box(g,x-3,y-4,7,2,yellow?"#b85e22":"#9e7663");
  for (let i=0;i<3;i++) box(g,x-3,y-1+2*i,6-i,1,"#6536368f");
  if (stamped) {
    box(g,x,y+1,5,5,"#bc3227");
    box(g,x+1,y+2,3,2,"#f5955d");
  }
}

function badge(g:Brush,x:number,y:number) {
  box(g,x-7,y-5,15,11,ink);box(g,x-6,y-4,13,9,"#b4bfc4");
  box(g,x-5,y-3,11,7,"#e5d6af");box(g,x-2,y-7,5,3,"#754634");
  box(g,x-1,y-6,3,1,brass);box(g,x-4,y-2,4,4,"#545565");
  box(g,x-3,y-1,2,2,"#edb37e");box(g,x-4,y+1,4,2,"#8c4841");
  box(g,x+1,y-2,4,1,"#653c34");box(g,x+1,y,3,1,"#7e5d45");
  box(g,x+1,y+2,4,1,"#956d47");
}

function key(g:Brush,x:number,y:number,t:number,broken=false) {
  box(g,x-4,y-5,9,9,ink); box(g,x-1,y+3,4,14,ink);
  box(g,x-3,y-4,7,7,gold); box(g,x-1,y-2,3,3,"#683f27");
  box(g,x,y+3,2,broken?7:13,brass); box(g,x,y+3,1,broken?7:12,gold);
  if(!broken) for(const n of [11,14]) box(g,x+2,y+n,3,2,gold);
  gleam(g,x-2,y-4,t);
}

function duck(g:Brush,x:number,y:number,t:number,moving:boolean) {
  const foot=moving?Math.round(Math.sin(t/87)*2):0;
  g.save();
  g.translate(Math.round(x),Math.round(y)-(foot>0?1:0));
  box(g,-7,0,14,7,ink); box(g,0,-6,8,9,ink); box(g,-8,-2,3,5,ink);
  box(g,-6,1,12,4,"#ec8e21"); box(g,-7,-1,2,4,gold);
  box(g,-5,0,11,4,"#ffd242"); box(g,1,-5,6,7,gold);
  box(g,1,-5,5,1,paper); box(g,5,-3,1,2,ink); box(g,7,-1,3,2,"#fa723b");
  box(g,-5,1,5,2,paper); box(g,-4,6,2,2,ink); box(g,3,6,2,2,ink);
  box(g,-5+foot,7,4,1,"#ff9a48"); box(g,2-foot,7,4,1,"#ff9a48");
  box(g,-4,-5,1,5,brass); box(g,-5,-5,3,2,brass); box(g,-4,-5,1,1,paper);
  g.restore();
}

function attendant(g:Brush,room:string,name:"于灯"|"孟冬",t:number,f:HotelFrame,desk=false) {
  const anchor=hotelAnchor(room,name);
  if(!anchor)return;
  const mother=name==="孟冬", talking=f.speaker===name;
  const x=anchor.x, y=anchor.y+(mother?40:41);
  g.save();
  g.translate(x,y);
  if (desk) { g.beginPath();g.rect(-24,-60,48,46);g.clip(); }
  drawPerson(g,{id:name,name,alive:true,order:6},talking?"talk":"watch",x>175?-1:1,t,0,mother?5:8);
  const bob=Math.sin(t/230+6)>.45?-1:0;
  if (!mother) {
    box(g,-9,-41+bob,18,7,ink);box(g,-8,-40+bob,16,5,"#713438");
    box(g,-8,-37+bob,16,1,gold);box(g,-10,-35+bob,20,2,ink);
    box(g,-1,-40+bob,3,3,gold);box(g,-7,-22+bob,13,3,"#b23f36");
  } else {
    box(g,-5,-19+bob,10,9,"#c2bdaf");
    box(g,-5,-19+bob,1,9,"#e3e0d6");box(g,4,-19+bob,1,9,"#8c8d8a");
    box(g,0,-17+bob,4,2,"#eee3c9");box(g,-4,-13+bob,6,2,"#8a8981");
  }
  g.restore();
}

function cup(g:Brush,x:number,y:number,drop:number,placed:boolean) {
  box(g,x-6,y,12,8,ink); box(g,x+6,y+1,3,5,paper); box(g,x+6,y+2,2,3,ink);
  box(g,x-5,y,10,7,"#ddc6ad"); box(g,x-5,y,10,1,paper);box(g,x-5,y+1,7,5,paper);
  box(g,x-8,y+7,16,1,"#ffe9b8");
  if(drop<1){
    const sx=x+(placed?-4:10), sy=y+(placed?-4+drop*5:4);
    box(g,sx-1,sy-1,5,5,"#4b353c");box(g,sx,sy,3,3,"#ffffff");
    box(g,sx+2,sy,1,3,"#c0ddf8");
  }
  if(drop>=1 && drop<1.55) {
    box(g,x-4,y-3,2,2,paper);
    box(g,x+1,y-4,1,2,paper);
  }
}

function counter(g:Brush,f:HotelFrame,s:Shot,p:number,t:number) {
  const second=f.beat==="旅_早一分钟";
  const lifted=f.facts.has("揭了告示");
  const a=(second ? Math.min(1,Math.max(0,(f.age-900)/2900)) : 0)*Math.PI*2;
  for(let i=0;i<16;i++)box(g,206+i*Math.sin(a),35-i*Math.cos(a),1,1,"#a13322");
  if (f.beat) {
    attendant(g,"长明前台","于灯",t,f,true);
    box(g,67,76,6,3,ink);box(g,68,76,4,2,gold);
  }
  if (f.beat==="旅_旧字"||f.beat==="旅_残字") {
    attendant(g,"长明前台","孟冬",t,f);
    duck(g,284,97,t,false);
  }
  box(g,26,84,23,18,ink);box(g,27,85,21,16,lifted?"#bc8146":paper);
  for(let i=0;i<4;i++)box(g,30,87+i*3,i===3?9:14,1,i===0?"#ad3329":"#764632");
  if (!lifted) {
    for(let i=0;i<5;i++)box(g,43+i,85,5-i,5-i,"#c79b68");
    box(g,44,85,4,1,"#624136");
  } else if (!f.facts.has("铜牌拓本")) {
    for(let i=0;i<15;i++)box(g,27,85+i,11+i%5,1,i%3?"#704432":"#815237");
  }
  cup(g,91,73,second?Math.max(0,(f.age-3800)/280):lifted?2:0,f.facts.has("方糖搁好") || (s.label==="留一粒方糖" && p>.43));
  if (!f.beat) return;
  g.save();g.globalAlpha=.73;
  g.beginPath();g.rect(296,43,24,36);g.clip();
  g.translate(307,85);drawPerson(g,{id:"mirror",name:"",alive:true,order:2},"watch",-1,t+800,0,8);
  g.restore();
  cup(g,307,79,second?Math.max(0,(f.age-600)/280):lifted?2:0,true);
  if(second && f.age>4000) gleam(g,298,50,t);
}

function laundry(g:Brush,f:HotelFrame,s:Shot,p:number,t:number) {
  if(f.beat!=="旅_值夜人") attendant(g,"送洗口","孟冬",t,f);
  else attendant(g,"送洗口","于灯",t,f);
  const yellow=f.facts.has("黄联出门");
  const white=f.facts.has("白联回店");
  const trying=s.label==="给鸭子试黄联"||s.label==="给鸭子试白联";
  const right=yellow||s.label==="给鸭子试黄联";
  const back=f.beat==="旅_回店"||f.beat==="旅_上街"||f.beat==="旅_值夜人";
  const a=trying ? Math.max(0,Math.min(1,(p-.26)/.60)) : (white||yellow?1:0);
  const x=171+(right?1:-1)*a*(right?64:43);
  box(g,108,66,141,5,ink);box(g,109,66,139,1,brass);
  for(let i=0;i<17;i++)box(g,110+8*i+(trying?(right?1:-1)*Math.floor(t/75)%6:0),68,4,1,"#737d80");
  if(f.beat==="旅_分线"){
    const press=trying?Math.max(0,1-Math.abs(p-.42)*10):0;
    const y=36+Math.round(11*press);
    box(g,169,22,5,y-20,"#4b3631");box(g,170,22,2,y-20,brass);
    box(g,165,y,13,5,ink);box(g,166,y,11,4,brass);
    box(g,167,y,2,3,gold);box(g,163,y+4,17,2,"#e4a457");
  }
  if(f.beat==="旅_铁皮鸭" || f.beat==="旅_分线" || trying || back) {
    if(!back && !white && !yellow) {ticket(g,115,54,false);ticket(g,227,54,true);}
    if(!back || white) {
      g.save();
      if((trying||white) && !right){g.translate(Math.round(x)*2,0);g.scale(-1,1);}
      duck(g,x,58,t,!back && (f.facts.has("鸭子上弦")||s.label==="绕开鸭翅"&&p>.35));
      g.restore();
    }
    if(trying&&a>.2 || white || yellow)ticket(g,x+(right?14:-14),55,right,back);
    if(back && white && !f.facts.has("旧工牌"))badge(g,145,55);
    if(back && yellow && !f.facts.has("铜钥匙回店"))key(g,267,49,t);
  } else duck(g,283,97,t,false);
}

function duty(g:Brush,f:HotelFrame,t:number) {
  // Cover the decorative wall key with the actual duty roster. The occupied
  // hook is drawn only after the public event records a successful recovery.
  box(g,108,33,24,34,"#361b16"); box(g,110,35,20,30,"#b4885c");
  box(g,111,36,18,28,paper);box(g,114,34,12,4,"#694632");
  for(let i=0;i<7;i++){
    box(g,113,40+3*i,9,1,"#8c6650");box(g,124,40+3*i,3,1,"#9e6055");
  }
  if(f.facts.has("于灯代填"))box(g,113,60,14,2,"#cb4942");
  if(f.facts.has("旧工牌"))badge(g,146,51);
  if(f.facts.has("总钥匙在手")||f.facts.has("铜钥匙回店")) key(g,95,47,t);
  if(f.facts.has("钥匙卡在门外")) {
    box(g,259,56,9,1,"#ddac7d");box(g,270,57,7,1,"#ddac7d");
  }
  if(f.beat==="旅_母子") {
    attendant(g,"值夜柜","孟冬",t,f);
    const y=32+Math.round(Math.min(1,f.age/1250)**2*22);
    box(g,173,y,24,18,"#412c22");box(g,174,y+1,22,16,paper);box(g,175,y+2,20,12,"#867256");
    for(const [x,h] of [[178,1],[187,3]]) {
      box(g,x,y+h+3,6,5,"#34272a");box(g,x+1,y+h+5,4,4,"#e6bc8c");
      box(g,x-1,y+h+9,8,4-h,"#51403f");
    }
  }
  if(f.beat==="旅_钥匙"||f.beat==="旅_卡索") attendant(g,"值夜柜","于灯",t,f,true);
}

function stand(g:Brush,x:number,y:number,w:number,h:number) {
  box(g,x-1,y+1,w+2,h+1,ink);
  box(g,x,y,w,h,"#331d24");box(g,x+2,y+2,w-4,h-4,"#674039");
  box(g,x+3,y+3,w-6,h-6,"#42232a");
  for(const a of [x+1,x+w-3]){
    box(g,a,y+1,2,h-1,"#80442a");box(g,a,y+2,1,h-2,"#b77945");
    box(g,a-1,y+2,4,1,brass);box(g,a-1,y+h-2,4,2,"#844426");
  }
  box(g,x-2,y-1,w+4,3,"#45232a");box(g,x-2,y-1,w+4,1,brass);
  box(g,x+2,y,w-4,1,"#8e5235");box(g,x-1,y+h,w+2,2,"#17111b");
}
function telephone(g:Brush,y:number,t:number,ring:boolean) {
  stand(g,269,88,27,16);
  // A loop of coiled cord stays attached as the receiver rises and falls.
  for(let i=0;i<90-y;i++)box(g,294+Math.sin(i*1.8),y+4+i,2,1,"#171424");
  box(g,273,83,19,4,ink);box(g,274,80,17,5,ink);box(g,276,77,13,4,ink);
  box(g,275,80,15,2,"#46404d");box(g,275,82,3,3,"#312d3c");
  box(g,274,85,17,1,"#71606a");
  for(let i=0;i<9;i++) {
    const a=Math.PI*2*i/9;
    box(g,282+Math.sin(a)*3,82+Math.cos(a)*3,1,1,gold);
  }
  box(g,281,81,3,3,brass);box(g,282,82,1,1,ink);
  box(g,272,y,21,4,ink);box(g,274,y,17,1,"#90808a");
  box(g,275,y+1,15,1,"#464256");
  for(const x of [269,289]){
    box(g,x+1,y+1,5,4,ink);box(g,x,y+3,7,3,ink);
    box(g,x+1,y+3,4,1,"#67616f");box(g,x+1,y+5,5,1,"#ad7545");
  }
  if(ring)gleam(g,299,68,t);
}
function doorway(g:Brush,f:HotelFrame,s:Shot,p:number,t:number) {
  const filed=f.facts.has("递单结束"), inside=!f.facts.has("房账结清");
  const black="#151521", easing=Math.min(1,Math.max(0,(p-.32)/.39));
  const filing=/^(签名代班|交镀金店徽|照章歇业|主动歇业|照章放行|只交黄联)$/.test(s.label);
  const both=/歇业|店徽/.test(s.label);
  const white=s.label==="签名代班";
  const broken=f.facts.has("假钥匙断在锁里");
  if(f.beat==="旅_终一夜"){
    g.save();g.translate(101,94);
    drawPerson(g,{id:"clerk",name:"代班的你",alive:true,order:2},f.speaker==="代班的你"?"talk":"watch",1,t,p,8);
    g.restore();
  }
  stand(g,84,79,36,23);
  box(g,94,71,14,7,ink);box(g,96,69,10,5,brass);
  box(g,99,66,4,3,"#a06a3d");box(g,99,66,4,1,gold);
  box(g,95,71,12,5,"#d38c37");box(g,97,70,3,5,gold);
  box(g,96,72,2,2,paper);box(g,102,70,3,6,"#9e5928");
  box(g,93,75,16,2,"#623323");box(g,92,76,18,1,gold);
  box(g,90,86,23,5,"#9e5c36");box(g,91,87,21,3,black);
  if(s.label==="卡住铃舌" && p>.3)box(g,101,65,8,2,"#b2c5d1");
  if(!filed||filing){
    if(!filing||white||both)ticket(g,85+(filing?12*easing:0),56+(filing?26*easing:0),false);
    if(!filing||!white||both)ticket(g,116-(filing?11*easing:0),56+(filing?26*easing:0),true);
    if(both) key(g,101,51+easing*19,t,broken&&p>.5);
  }
  if(f.speaker==="于灯"||f.beat==="旅_铃舌")attendant(g,"旋转门","于灯",t,f);
  if(f.speaker==="孟冬"||f.beat==="旅_铃舌")attendant(g,"旋转门","孟冬",t,f);
  if (onPhone(f)||s.label==="挂断长途"){
    const y=receiver(f)?68:s.label==="挂断长途"?69+7*easing:f.beat==="旅_终长途电话"?68:75;
    telephone(g,y,t,receiver(f));
  }
  if (filed && inside && !broken) {
    const x=176+Math.round(38*Math.sin(t/740));
    box(g,x,39,2,60,"#ffdd88aa");box(g,x+2,44,5,50,"#fffec32c");
  }
  if (broken)key(g,179,78,t,true);
  if (f.beat==="旅_终早点两份" || f.beat==="旅_终十八厘米") duck(g,275,97,t,true);
}

export function drawHotel(g:Brush,room:string,f:HotelFrame,s:Shot,p:number,t:number) {
  switch(room) {
    case "长明前台": counter(g,f,s,p,t); break;
    case "送洗口": laundry(g,f,s,p,t); break;
    case "值夜柜": duty(g,f,t); break;
    case "旋转门": doorway(g,f,s,p,t); break;
  }
}
