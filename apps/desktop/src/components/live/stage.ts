import type { Person, Pose, Room, Shot } from "./sequence";
import { drawEnemy, drawPerson } from "./sprites";
import { drawHotel, type HotelFrame } from "./hotel";
import { drawInn } from "./rainInn";
import { guestPosition, type Guest, type SpeakerPoint } from "./speakers";
import { lineup07, mall, type Stage07 } from "./scene07";
import { drawMall, mallSubject } from "./mallStage";
import type { CaptionMotion } from "./captions";
import { episodic } from "./choreography";
import { perform } from "./perform";

export const W = 352, H = 132;
const floor = 109;
const minmax = (x: number, low = 0, high = 1) => Math.max(low, Math.min(high, x));
const smooth = (p: number) => minmax(p) ** 2 * (3 - 2 * minmax(p));
const mix = (a: number, b: number, p: number) => a + (b - a) * p;
const destinations: Record<string, number> = {
  让话筒贴地:.18, 把敲声接上公频:.18, 给灯箱送电:.76, 对讲机前补录:.22,
  撤开热碗:.25, 喂一粒凉饭:.24, 拿封包对印:.25, 从齿轮下抽纸:.69, 绑在七号桩:.74, 把两联摊平:.28, 报齐渡船名单:.26,
  检查小艇: .28, 读值班日志: .28, 合上电闸: .80, 擦净透镜: .67, 点亮灯塔: .67,
  辨认粉笔字: .15, 取出铜片: .85, 问邻居: .17, 查看墙纸: .13, 读日记: .27,
  检查书柜: .78, 读祭文: .21, 封住仪式: .74,
  替她借口红: .28, 抢接回线: .16, 踩住保险: .23, 先拉六人: .23, 先提蓝棉袄: .23,
  扑住副索: .30, 撑开扁门: .84, 对照三粒红点: .78, 掀回车保险盖: .82, 手动锁死: .82, 强送空厢: .82,
  各接一包钱: .25, 照一照铜钱: .22, 替她糊手: .66, 翻看针线笸箩: .16, 接住小手: .34,
  抄下小字: .16, 撑开冠军席: .24, 断吊车留转播: .77, 断转播留吊车: .73,
  留一粒方糖:.27, 查旧胶水:.14, 绕开鸭翅:.32, 给鸭子试白联:.36, 给鸭子试黄联:.64,
  解下旧工牌:.32, 兜住回筒:.80, 推车查夜:.83, 查接班签字:.29, 拿工牌去勾:.76, 擦干钥匙:.26,
  卡住铃舌:.28, 照章歇业:.32, 主动歇业:.32, 照章放行:.32, 只交黄联:.32, 签名代班:.32, 交镀金店徽:.32,
  挤住门缝:.56, 抽掉挡杆:.65, 取下挡杆:.65, 接过工牌:.72, 塞住验票口:.64,
  递来筷子:.70, 挂断长途:.79, 贴出黄联:.32, 在工单签字:.32,
  翻过请假条:.39, 录下第三下:.17, 监听领读:.18, 比对咳声:.26, 核对代课证:.23,
  托住原卷:.80, 留住第十遍:.82, 撑开折椅:.24, 按下快门:.81, 保留请假条:.28,
  试一次读档:.15, 读浮动编号:.15, 顶锅:.13, 清空最后一格:.31, 捞出整册:.24,
  核对十七号:.19, 注销临时登记:.84, 按册写回:.84, 稍后退出:.83, 写好明日招牌:.14,
  试一条戏:.77, 看场记板倒影:.25, 松开云台:.18, 继续跟拍男主:.18,
  接好两段废片:.77, 拓回原签字:.18, 放回次序:.17, 翻开末页:.21, 放映结尾:.88,
  摸线路灯箱:.17, 卸下止滑齿:.33, 接担架:.73, 带人带纸一起抬:.24, 收好白棚名单:.16,
  把空车命令倒回去:.65, 让全城听:.22, 逐个念指印:.32, 辨认拦车器:.75, 翻开回程牌:.16,
  接回另一边:.33, 把第二批接上车:.33, 替司机按住话筒:.18, 翻下救援牌:.15,
  从钉帽找蓝销:.88, 给两节车标方向:.84, 握住手轮:.19, 依灯分车:.82, 给第九站剪票:.23,
};
const backwards = new Set(["守望屋/滩头", "灯室/守望屋", "潮下岩窟/灯室", "门厅/街道", "书房/门厅", "地窖/书房"]);

export function shownRoom(s: Shot, progress: number) {
  return s.from && progress < .5 ? s.from : s.room;
}

function home(room: Room, index: number) {
  if(room.world===mall)return lineup07(room,index);
  const n = room.people.length;
  // The front desk, the porter and the suitcase occupy the whole left bay.
  if(room.id==="夜班前台" && n<=4)return 228+(index-(n-1)/2)*(n===4?34:49);
  if(room.id==="行李房" && n===2)return index===0?99:218;
  const center = room.enemies.length ? .38 : .5;
  const span = Math.min(room.enemies.length ? .56 : .78, .18 * (n - 1));
  return W * (center + (n <= 1 ? 0 : span * (index / (n - 1) - .5)));
}

function subject(s:Shot) {
  if(s.room.world===mall)return mallSubject(s.room.id,s.label);
  switch (s.room.id) {
    case "夜班前台": return /门|雨衣|窗/.test(s.label)?308:/箱/.test(s.label)?139:58;
    case "行李房": return /窗口|帘|收发/.test(s.label)?283:140;
    case "布草间": return /床/.test(s.label)?35:/窗/.test(s.label)?140:271;
    case "十七号柜": return 283;
    case "廊下公话": return /玻璃|雨衣|影子/.test(s.label)?295:89;
    case "发车雨棚": return /行李|推车/.test(s.label)?38:283;
    case "末班车": return /车门|车头/.test(s.label)?310:104;
    case "卸货栈桥": return 53;
    case "旧报务室": return /电缆/.test(s.label)?279:57;
    case "空灯室": return /披|旗/.test(s.label)?287:226;
    case "朝南客厅": return /话机|门外/.test(s.label)?58:259;
    case "北楼梯": return /奶油|钥匙|木板/.test(s.label)?260:58;
    case "夹层小院": return /弹簧|试试它/.test(s.label)?58:240;
    case "防盗门": return 264;
    case "验气台": case "双角拳台": case "岸吊驾驶室": return /蓝/.test(s.label)?276:76;
    case "屋顶邮局": return /车|箱盖|纸鸭/.test(s.label)?242:74;
    case "午市站": return 263;
    case "白杨站": case "学堂站": if(/听筒|老师|管/.test(s.label))return 308;break;
    case "天台晾场": return /扶|门铃/.test(s.label)?283:178;
    case "日出街": return /许姨/.test(s.label)?308:74;
  }
}
function destination(s: Shot, index: number, origin: number, focus?:number,local?:Stage07) {
  if(focus!==undefined){
    const dir=origin>focus?1:-1;
    const offsets=[16*dir,-16*dir,34*dir,-34*dir,49*dir,-49*dir];
    if(local)offsets.push(9*dir,-9*dir,8*dir,-8*dir,6*dir,-6*dir);
    for(const offset of offsets) {
      const x=focus+offset;
      if(local?.cast.some(c=>Math.abs(c.x-x)<(c.name.length>=3?37:31)))continue;
      if(x>=22 && x<=330 && s.room.people.every((_,i)=>i===index || Math.abs(home(s.room,i)-x)>=(local?30:33)))return x;
    }
    return origin;
  }
  const target = destinations[s.label] ?? (s.pose === "hit" ? .73 : origin > W / 2 ? .26 : .74);
  const direction = target < .5 ? -1 : 1;
  const goals = [target, target + direction * .095, target - direction * .095, .1, .9];
  for (const goal of goals) {
    const x = minmax(goal, .085, .915) * W;
    if (Math.abs(x - origin) > 21 && s.room.people.every((_, i) => i === index || Math.abs(home(s.room, i) - x) >= 35)) return x;
  }
  return origin + (origin > W / 2 ? -13 : 13);
}

interface Figure {
  c: Person;
  x: number;
  y: number;
  dir: number;
  pose: Pose;
  active: boolean;
}

function place(s: Shot, room: Room, c: Person, i: number, p: number,local?:Stage07): Figure {
  const origin = home(room, i);
  const active = s.actors.includes(c.id);
  const base: Figure = {
    c, x: origin, y: floor - (i % 2) * 2, dir: room.enemies.length || origin < W / 2 ? 1 : -1,
    pose: "watch", active,
  };
  if (!active) return base;
  if(local && s.pose==="turn"){
    const turning=smooth((p-.16)/.23)*(1-smooth((p-.77)/.23));
    return {...base,pose:"turn",dir:turning>.5?-base.dir:base.dir,x:origin-base.dir*Math.round(turning*3)};
  }
  if (s.from || s.pose === "arrive") {
    if(!s.from && room.id==="夜班前台"){
      const offset=20*(1-smooth(p/.84));
      return {...base,x:origin+offset,dir:-1,pose:offset<.1?"watch":"walk"};
    }
    const exiting = s.from && p < .5;
    const dir = s.from && backwards.has(s.from.id + "/" + s.room.id) ? -1 : 1;
    const phase = s.from ? (p < .5 ? p : p - .5) * 2 : p;
    // Keep the party in formation all the way through the doorway.
    const edge = dir === 1 ? W - home(room, 0) : home(room, room.people.length - 1);
    const distance = s.from ? edge + 14 : Math.min(52, home(room, 0) - 16);
    const delta = smooth(phase);
    const x = origin + dir * distance * (exiting ? delta : delta - 1);
    return { ...base, x, dir, pose: "walk" };
  }
  if (!["search", "read", "use", "loot", "hit"].includes(s.pose)) return { ...base, pose: s.pose };
  const focus=subject(s);
  const goal = destination(s, i, origin,focus,local);
  const weight = smooth(p / .32) * (1 - smooth((p - .77) / .23));
  const dir = Math.sign(goal - origin) || 1;
  return {
    ...base, x: mix(origin, goal, weight), y: base.y + Math.round(3 * weight),
    dir: p >= .77 ? -dir : p < .32 ? dir : focus!==undefined ? Math.sign(focus-goal) :
      destinations[s.label] == null ? dir : destinations[s.label] < .5 ? -1 : 1,
    pose: weight > .995 ? s.pose : "walk",
  };
}

// Drifting dust, cold sea spray and falling snow are drawn on their own layer.
// The backdrop stays still, so moving the actors never moves the scenery.
function atmosphere(g: CanvasRenderingContext2D, scene: string, t: number, snow: boolean) {
  const rain = /^(飘雨街|轨道机位|脱钩台|断口车门|倒行月台|断桥站|验气台|浮筒坡道)$/.test(scene);
  const outside = scene === "滩头" || scene === "街道" || rain;
  if (rain) {
    g.fillStyle="#adcffa63";
    for (let i=0;i<92;i++) {
      const y=(t*.075+(i*41))%(floor+2);
      const x=(i*123+W-Math.floor(y/4))%W;
      g.fillRect(x,Math.floor(y),1,3+i%5);
    }
  }
  if (scene==="回收井") {
    for (let i=0;i<21;i++) {
      const h=(t*.018+i*14)%53;
      g.fillStyle=i%3===0?"#ffea9dbb":"#fc7127a4";
      g.fillRect(Math.round(57+i%6*3+Math.sin(i+h*.12)*7),Math.round(96-h),1,2);
    }
  }
  for (let i = 0; i < (snow ? 88 : 32); i++) {
    const f = i * 71;
    const x = ((i * 83.73 + Math.sin((t + f) / 1800) * 7 + W) % W) | 0;
    const y = ((f * 1.27 + t * (snow ? .017 : .003) * (i % 3 + 1)) % (floor + 4)) | 0;
    g.fillStyle = snow ? "#d1ecffad" : outside ? "#bbe9ff8a" : "#ffdd997a";
    g.fillRect(x, y, 1, snow || outside ? 2 : 1);
  }
  if (scene === "滩头" || scene === "潮下岩窟" || scene==="高架瞭台" || scene==="卸货栈桥") {
    g.fillStyle = "#80d2ffa6";
    for (let i = 0; i < 14; i++) {
      const x = Math.floor(W / 2 + Math.sin(i * 14) * 52 + Math.cos(t / 825 + i) * 5);
      g.fillRect(x, 94 + i % 11, Math.floor(3 + 3 * Math.sin(i + t / 360)), 1);
    }
  }
}

function shaft(g:CanvasRenderingContext2D,room:string,t:number,s:Shot,p:number){
  if(!/^(屋顶邮局|煤渣站|午市站|断桥站|玻璃站|倒挂站|学堂站|白杨站|城根站|天台晾场|第九站|日出街)$/.test(room))return;
  const block=(x:number,y:number,w:number,h:number,c:string)=>{g.fillStyle=c;g.fillRect(x,y,w,h);};
  const ink="#161827";
  if(room==="屋顶邮局"||room==="日出街"){
    block(59,72,30,31,ink);block(61,74,26,28,"#1c594c");block(64,79,20,5,ink);
    block(64,78,20,2,"#bf904b");block(57,70,34,4,ink);block(58,71,32,2,"#409575");
    block(68,88,12,7,"#f7d3a0");
    for(let i=0;i<6;i++)block(68+i,88+Math.floor(i*.65),12-2*i,1,"#88724b");
  }
  if(room==="屋顶邮局"){
    // Only the action currently on screen moves the cart.
    const d=s.room.id===room && /邮车|推车/.test(s.label)?Math.round(12*smooth(p/.75)):0;
    const x=225+d;
    for(const i of [6,29]){
      block(x+i-4,96,9,9,ink);block(x+i-3,97,7,7,"#96634a");
      block(x+i-1,99,3,3,ink);block(x+i+Math.round(2*Math.cos(d/3)),100+Math.round(2*Math.sin(d/3)),1,1,"#ffc87a");
    }
    block(x-3,90,43,7,ink);block(x-1,91,40,3,"#b67542");
    block(x,75,35,15,ink);block(x+2,76,31,13,"#32665d");
    block(x-2,74,39,4,ink);block(x-1,74,37,2,"#71a098");
    for(const i of [5,26]){block(x+i,75,3,15,"#aa7743");block(x+i,79,3,3,"#ffdb88");}
    block(x+12,79,11,8,"#f3dea9");block(x+14,81,7,1,ink);block(x+14,83,4,1,ink);
    block(x+35,82,4,10,ink);block(x+37,81,8,3,ink);
    if(s.room.id===room && /纸鸭/.test(s.label)){
      const y=77+Math.round((t%900)/60);
      block(x-2,y,2,3,"#b7e3f2");block(x-2,y,1,1,"#fff");
    }
  }
  if(room==="午市站"){
    for(let i=0;i<3;i++){
      const x=237+i*24;
      block(x,76,23,18,ink);block(x+1,79,21,14,"#874e2d");
      for(let j=0;j<6;j++){
        block(x+4+j*3,74+j%2*2,6,6,i===0?"#c77939":i===1?"#6c9945":"#9b3a32");
        block(x+5+j*3,73+j%2*2,3,1,"#8dba55");
      }
      block(x+1,80,21,2,"#d99a5c");block(x+1,85,21,2,ink);
    }
  }
  if(room==="第九站"){
    block(107,5,79,55,ink);block(109,7,75,51,"#354251");
    for(let i=0;i<10;i++){
      block(113+i*7,8,3,50,"#21232b");
      block(112+i*7,8,1,50,"#5f5546");
    }
    block(135,7,28,12,"#fff1bf");block(109,9,75,3,"#4a4547");block(110,57,74,3,"#806549");
  }
  if(room==="天台晾场"){
    for(let i=0;i<352;i++)block(i,20+Math.round(Math.sin(i/112)*11),1,1,ink);
    for(const x of [118,178,224]){
      const y=21+Math.round(Math.sin(x/112)*11);
      block(x,y,32,27,x===118?"#915557":"#9c9281");block(x+5,y,3,26,"#56505e66");
      block(x+2,y-2,3,5,"#de9e5e");block(x+26,y-2,3,5,"#de9e5e");
    }
  }
  if(!/^(屋顶邮局|天台晾场|断桥站)$/.test(room)){
    const x=room==="第九站"?148:182;
    const hue=g.createLinearGradient(0,0,0,115);
    hue.addColorStop(0,"#fbd19656");hue.addColorStop(1,"#ffebb415");
    g.fillStyle=hue;
    for(let y=0;y<110;y++){
      const w=12+Math.floor(y*.32),dx=Math.floor(y*.12);
      g.fillRect(x-w+dx,y,w*2,1);
    }
    for(let i=0;i<17;i++){
      const y=Math.floor((i*17+t*.009)%100);
      block(x+Math.floor(14*Math.sin(t/1304+i)+y*.12),y,1,1,"#fee2a4bd");
    }
  }
}

function drawGuest(g:CanvasRenderingContext2D,guest:Guest,x:number,y:number,t:number,talking:boolean):SpeakerPoint {
  const {source,style,name}=guest;
  g.save();
  g.translate(x,y);
  const block=(left:number,top:number,w:number,h:number,c:string)=>{
    g.fillStyle=c;g.fillRect(left,top,w,h);
  };
  const ink="#131824",trim="#895d40",gold="#f9d484";
  let top=39;
  if(source==="quilt"){
    const sway=Math.round(Math.sin(t/820)*2);
    block(-25,-48,51,1,"#231922");
    for(let i=0;i<34;i++){
      const q=-16+Math.round(i*sway/34);
      block(q,-47+i,30,1,ink);block(q+1,-47+i,28,1,"#835856");
      block(q+3,-47+i,24,1,i%6===0?"#c8937c":"#a86f66");
      for(const dx of [7,15,23])block(q+dx,-47+i,1,1,"#78474c");
      if(i%6===3)for(const dx of [4,11,19])block(q+dx,-47+i,2,1,"#e2b196");
    }
    for(const dx of [-13,9])block(dx,-50,3,6,"#d7b97c");
    top=50;
  }else if(source==="pipe"){
    // A speaking tube, with the bubble anchored at its flared mouth.
    block(-5,-31,10,35,ink);block(-3,-27,6,30,"#964e31");block(-2,-27,2,30,gold);
    for(const y of [-19,-6]){block(-7,y,14,5,ink);block(-5,y+1,10,2,"#c9935f");}
    block(-11,-38,22,13,ink);block(-8,-41,16,19,ink);
    block(-10,-36,20,9,trim);block(-7,-40,14,16,"#dd985a");
    block(-7,-39,14,2,gold);block(-6,-36,12,9,ink);
    if(talking)for(let i=0;i<3;i++){
      const h=1+Math.round(1.4*Math.sin(t/127+i));
      block(-4+i*3,-32-h,2,h*2+1,gold);
    }
    top=41;
  }else if(source==="npc"){
    drawPerson(g,{id:name,name,alive:true,order:style},talking?"talk":"watch",x<W/2?1:-1,t,0,style);
    const bob=Math.sin(t/230+style)>.45?-1:0;
    if(style===19||style===16)top=42;
    if(style===8 || style===7){
      block(-9,-40+bob,18,6,ink);block(-8,-39+bob,16,5,style===8?trim:"#3a6578");
      block(-12,-35+bob,24,2,ink);block(-8,-36+bob,16,1,gold);
      top=41;
    } else if(style===10){
      block(-9,-30+bob,18,1,ink);block(-8,-29+bob,6,2,"#b5cfda");block(2,-29+bob,6,2,"#b5cfda");
      block(-6,-20+bob,11,3,"#434761");
    } else if(style===11){
      block(-6,-21+bob,12,3,"#c69e66");block(1,-19+bob,3,7,"#d8b174");
    }
  }else{
    block(-16,-2,32,4,"#07101bbb");block(-11,-21,22,21,ink);
    block(-10,-20,20,17,"#6d4233");block(-8,-18,16,13,"#35242b");
    block(-14,-22,28,3,ink);block(-13,-22,26,1,gold);
    if(source==="phone"){
      block(-12,-27,24,5,ink);block(-9,-31,18,4,ink);
      block(-10,-30,20,1,"#616577");block(-2,-29,5,5,trim);block(-1,-28,3,3,gold);
      block(-12,-38,24,4,ink);block(-10,-38,19,1,"#9a94a6");
      for(const a of [-14,8]){block(a,-36,6,5,ink);block(a,-32,6,1,gold);}
      for(let i=0;i<10;i++)block(12+(i%2),-31+i,2,1,ink);
    }else{
      block(-12,-37,24,15,ink);block(-10,-35,20,12,trim);
      block(-9,-34,12,9,"#33262b");
      for(let i=0;i<4;i++)block(-8+i*3,-33,1,7,"#a88d77");
      block(5,-34,3,2,gold);block(5,-30,3,4,ink);
      for(let i=0;i<11;i++)block(6+Math.floor(i/2),-37-i,1,1,"#b6c3cf");
      top=47;
    }
    if(talking)for(let i=0;i<3;i++){
      const h=2+Math.round(2*Math.sin(t/108+i));
      block(-5+i*4,-13-h,2,h*2+1,"#89f1e8");
    }
  }
  g.restore();
  return {x,y:y-top,source};
}

// Keep the old shoreline art. The pulse is a reflection under water, never
// the overhead beam of the previous lighthouse story.
function harbor(g:CanvasRenderingContext2D,room:string,t:number,s:Shot,p:number) {
  const block=(x:number,y:number,w:number,h:number,c:string)=>{g.fillStyle=c;g.fillRect(x,y,w,h);};
  const working=!s.from && s.room.id===room && p>.27 && p<.78 && !s.speech;
  if(room==="卸货栈桥"){
    const dusk=g.createLinearGradient(0,0,0,91);
    dusk.addColorStop(0,"#6a38652b");dusk.addColorStop(.74,"#f8966b51");dusk.addColorStop(1,"#ffa87c00");
    g.fillStyle=dusk;g.fillRect(0,0,352,91);
    for(let i=0;i<10;i++){
      const a=Math.sin(t/550-i*.24);
      block(122+6*i,82+Math.floor(a*2),6+i%3,1,a>.15?"#b1ffefa6":"#71a5aa37");
    }
    const x=161+Math.round(Math.sin(t/5400)*2), y=75+Math.round(.6*Math.sin(t/1040));
    for(let j=0;j<4;j++)block(x+j*2,y+j,35-j*3,1,j===3?"#853e31":"#101c2c");
    block(x+6,y-5,22,5,"#202a3e");block(x+7,y-4,20,3,"#956a51");
    block(x+10,y-8,9,3,"#222d42");block(x+10,y-7,8,1,"#ebcc96");
    block(x+23,y-9,3,5,"#283545");block(x+23,y-8,3,1,"#ce7457");
    for(let j=0;j<5;j++)block(x+8+4*j,y-4,2,2,"#ffd784");
    block(x+14,y-13,1,5,"#17222c");block(x+14,y-13,2,1,"#ffb684");
    for(let j=0;j<6;j++){
      block(x+5+Math.round(4*Math.sin(j+t/534)),y+4+j*2,19-j*2,1,"#a4dbfa66");
      block(x+8+Math.round(4*Math.cos(j+t/442)),y+5+j*2,3,1,"#f9c58485");
    }
    block(0,102,352,22,"#0b101cee");
    for(let j=0;j<12;j++){
      const dx=j*32;
      block(dx,103,31,19,j%2?"#503d36":"#453539");
      block(dx,103,31,1,"#96745a");block(dx,118,31,4,"#211f27");
      for(let k=0;k<6;k++){
        block(dx+((k*16+j*3)%18),105+2*k,5+k,1,k%2?"#382d2d":"#77615a66");
      }
      block(dx+2,105,2,2,"#231f24");block(dx+27,105,2,2,"#191c23");
    }
  }else if(room==="空灯室"){
    const x=229;
    block(x-9,69,18,18,"#191924");block(x-15,68,30,3,"#645249");block(x-15,67,30,1,"#c69455");
    block(x-6,60,12,8,"#392d26");block(x-5,61,10,1,"#db9850");block(x-5,63,10,2,"#815538");
    block(285,38,5,3,"#d9a26d");
    for(let j=0;j<24;j++)block(283-Math.floor(j/4),41+j,9+2*Math.floor(j/4),1,j%3?"#9c2b32":"#852135");
    if(working && /红玻璃|三角|雨披/.test(s.label)){
      for(let i=0;i<15;i++)block(x-i,43+i,2*i+1,1,i===14?"#fcb896":"#ec4e48");
    }
  }
}

function apartment(g:CanvasRenderingContext2D,room:string,t:number,speaking:boolean):SpeakerPoint|undefined {
  const block=(x:number,y:number,w:number,h:number,c:string)=>{g.fillStyle=c;g.fillRect(x,y,w,h);};
  const dark="#18171e";
  if(room==="夹层小院"){
    for(let i=0;i<126;i++)block(109+i,28+Math.round(Math.sin(i/40)*7),1,1,dark);
    for(const x of [130,165,191]){
      const y=29+Math.round(Math.sin((x-109)/40)*7);
      block(x,y,19,21,x===165?"#6e4537":"#838d88");block(x+4,y,3,21,"#20243442");
    }
  }
  if(room==="防盗门"){
    block(224,12,76,91,dark);block(226,15,72,88,"#445956");block(229,20,66,82,"#21313a");
    for(let i=0;i<9;i++){
      block(232+7*i,20,3,81,"#586464");block(232+7*i,20,1,81,"#86857c");
    }
    for(const y of [23,51,77,98])block(228,y,67,3,"#364c4b");
    block(281,64,9,13,dark);block(274,67,16,3,"#bf9361");
  }
  if(room==="朝南客厅"){
    block(248,50,25,15,dark);block(249,51,23,13,"#8e4b34");
    for(let i=0;i<6;i++)block(251+i*2,53,1,9,"#332225");
    block(265,53,5,3,"#e7b16c");block(266,58,3,3,dark);
  }
  if(!["朝南客厅","北楼梯","夹层小院","防盗门"].includes(room))return;
  const x=room==="防盗门"?202:58,y=54;
  block(x-11,y-1,21,30,dark);block(x-10,y,19,28,"#897b63");
  block(x-9,y,17,26,"#c6bda2");block(x-6,y+2,12,21,"#e8dbb5");
  for(let i=0;i<4;i++)block(x,y+4+i*2,5,1,"#54473e");
  block(x+1,y+19,4,2,speaking?"#ff7a45":"#754035");
  block(x-10,y+2,7,21,dark);block(x-9,y+3,4,19,"#51403a");
  for(const j of [2,19]){block(x-10,y+j,9,5,dark);block(x-9,y+j+1,7,2,"#645045");}
  for(let i=0;i<14;i++)block(x-7+(i%2),y+24+i,2,1,dark);
  block(x-6,y+37,10,1,dark);block(x+3,y+27,1,11,dark);
  if(speaking){
    for(let i=0;i<3;i++){
      const h=2+Math.round(Math.sin(t/111+i)*2);
      block(x+13+i*3,y+9-h,2,h*2+1,"#dac6ff");
    }
  }
  return {x,y:y-1,source:"intercom"};
}

// The diver can speak up the blue tube while still below the surface.
// Do not draw him on the platform before he has actually surfaced.
function airPipes(g:CanvasRenderingContext2D,room:string,t:number,talking:boolean):SpeakerPoint|undefined {
  if(room!=="验气台" && room!=="双角拳台" && room!=="岸吊驾驶室")return;
  const block=(x:number,y:number,w:number,h:number,c:string)=>{g.fillStyle=c;g.fillRect(x,y,w,h);};
  const edge="#0b1824";
  for(const x of [76,276]){
    const blue=x>176;
    block(x-6,73,12,32,edge);block(x-5,75,10,27,blue?"#225277":"#9c322d");
    block(x-4,74,2,28,blue?"#77b6d4":"#e47860");
    for(const y of [88,100]){
      block(x-7,y,14,4,edge);block(x-6,y,12,2,"#a4875d");
    }
    block(x-9,68,18,11,edge);block(x-7,66,14,15,edge);
    block(x-8,69,16,9,"#785741");block(x-6,67,12,13,"#cd9f65");
    block(x-6,70,12,7,edge);block(x-4,69,8,9,edge);
    if(blue && talking)for(let i=0;i<3;i++){
      const h=2+Math.round(Math.sin(t/135+i));
      block(x-4+3*i,73-h,2,h*2,"#a3d6ff");
    }
  }
  return {x:276,y:66,source:"pipe"};
}

export function paint(g: CanvasRenderingContext2D, s: Shot, p: number, t: number, snow: boolean,
  hotel?:HotelFrame, guest?:Guest, speaker?:string,innCaption?:string,innAge=0,local?:Stage07,motion?:CaptionMotion) {
  const room = shownRoom(s, p);
  g.clearRect(0, 0, W, H);
  g.imageSmoothingEnabled = false;
  atmosphere(g, room.id, t, snow);
  if(local && episodic(room.world))return perform(g,room,s,p,t,innAge,local,motion);
  shaft(g,room.id,t,s,p);
  harbor(g,room.id,t,s,p);
  const intercom=apartment(g,room.id,t,guest?.source==="intercom" && guest.name===speaker);
  const pipes=airPipes(g,room.id,t,guest?.source==="pipe" && guest.name===speaker);
  if(hotel) drawHotel(g,room.id,hotel,s,p,t);
  const figures = room.people.map((c, i) => place(s, room, c, i, p,local))
    .filter(f=>!local?.night?.street || f.c.alive);
  const actor = figures.find(f => f.active);
  let guestPoint:SpeakerPoint|undefined;
  let mouth=innCaption===undefined?undefined:drawInn(g,room.id,s,p,t,guest,speaker,innCaption,innAge);
  if(local)mouth=drawMall(g,room,local,s,t,innAge);
  if(guest?.source==="intercom")mouth=intercom;
  if(guest?.source==="pipe")mouth=pipes;
  if(guest && !mouth && !local){
    const spot=guestPosition(guest,room.people.map((_,i)=>home(room,i)),room.enemies.length>0);
    const talking=guest.name===speaker;
    const atDesk=room.id==="夜班前台" && guest.name==="于灯";
    if(atDesk){g.save();g.beginPath();g.rect(0,0,W,72);g.clip();}
    const anchor=drawGuest(g,guest,atDesk?84:spot.x,atDesk?85:spot.y,t,talking);
    if(guest.source==="npc")guestPoint=anchor;
    if(atDesk)g.restore();
    if(guest.attendant){
      const other=guestPosition(guest.attendant,room.people.map((_,i)=>home(room,i)),room.enemies.length>0);
      guestPoint=drawGuest(g,guest.attendant,other.x,other.y,t,false);
    }
    if(talking)mouth=anchor;
  }
  for (const [i, foe] of room.enemies.entries()) {
    const struck = s.pose === "hit" && s.enemy === foe.id && s.success;
    if (struck && s.defeated && p > .67) continue;
    const hit = struck && p > .43 && p < .68;
    const retaliation = s.pose === "hurt" ? Math.sin(Math.PI * p) * 28 : 0;
    drawEnemy(g, foe.name, Math.round(W * .853 - retaliation + (hit ? 5 : 0) + (i % 2) * 28),
      floor - Math.floor(i / 2) * 18, t, !!hit);
  }
  const talking=s.speech && s.pose==="talk" ? actor : undefined;
  const listener=talking && figures.find(f=>f.c.id===s.listener);
  figures.sort((a, b) => Number(a.active) - Number(b.active) || a.y - b.y);
  for (const f of figures) {
    const x = Math.round(f.x);
    g.save();
    g.translate(x, f.y);
    if (f.active && !s.from && s.pose !== "arrive") {
      const color = s.pose === "hurt" || s.pose === "down" ? "#ff9273" : "#ffd685";
      g.fillStyle = color;
      const offset = -48 + Math.round(Math.sin(t / 165));
      if(!s.speech)for (let j = 0; j < 4; j++) g.fillRect(j - 3, offset + j, 7 - 2 * j, 1);
      g.fillRect(-13, 1, 26, 1);
    }
    const peer=talking===f ? listener : talking;
    const focus=speaker ? mouth : peer??local?.cast.find(c=>c.name===local.target)??guestPoint;
    const dir=focus && (f.pose==="watch" || f.pose==="talk") ? Math.sign(focus.x-x)||f.dir:f.dir;
    drawPerson(g, f.c, f.pose, dir, t, p,undefined,f.active?s.label:undefined);
    if(local && f.c.alive && f.pose!=="down"){
      // Temporary guards retain their individual coats and share a pass.
      const top=f.pose==="read"||f.pose==="use"||f.pose==="search"?-13:-16;
      g.fillStyle="#142439";g.fillRect(-dir*5-1,top-1,5,6);
      g.fillStyle="#faf2c8";g.fillRect(-dir*5,top,3,4);
      g.fillStyle="#33888f";g.fillRect(-dir*5,top,3,1);
    }
    g.restore();
  }
  return { figures, actor, mouth,guestPoint };
}
