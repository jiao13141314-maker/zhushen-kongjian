import type { CaptionMotion } from "./captions";
import type { Resident, Stage07 } from "./scene07";
import type { JointPose, Point } from "./puppet";
import type { Room, Shot, Person, Pose } from "./sequence";

export type Prop = "phone"|"keys"|"tap"|"look"|"glove"|"picture"|"glass"|"radio"|"camera"|"hold"
  |"pulse"|"film"|"cord"|"coin"|"listen"|"turn"|"brake"|"tag"|"torch"|"heave"|"carry"|"lever"
  |"sweep"|"hook"|"bar"|"write"|"sideways"|"wave"|"desk"|"send"|"book"|"point"|"lift"
  |"knot"|"board"|"lamp"|"bell"|"coat"|"ring"|"paddle"|"crate"|"strap";
export type Mark = Point & {kind:Prop; face?:number};
export type Figure={c:Person; x:number; y:number; dir:number; pose:Pose; active:boolean; rig:JointPose};
export type Run = ReturnType<typeof blocking>;
const stop=(p:number)=>Math.max(0,Math.min(p,1));
export const ease=(p:number)=>stop(p)**2*(3-2*stop(p));
const mix=(a:number,b:number,p:number)=>a+(b-a)*p;
const between=(x:number,a:number,b:number)=>ease((x-a)/(b-a));
const span=(x:number,a:number,b:number,c:number,d:number)=>between(x,a,b)*(1-between(x,c,d));
const face=(d:number)=>d<0?-1:1;
const distance=(a:number,b:number)=>Math.abs(a-b);
export const spot=(x:number,y:number):Point=>({x:Math.round(x),y:Math.round(y)});
const mark=(kind:Prop,x:number,y:number,dir?:number):Mark=>({kind,x,y,face:dir});
export const episodic=(id?:string)=>id==="偷天换日"||id==="请再上来一位"||id==="末班渡船";

// All coordinates are in the 352 x 132 set. A mark is the thing a hand
// must actually reach, not a preferred x for the centre of a sprite.
export function objective(room:string,label:string,x:number,cast:Resident[]):Mark|undefined {
  const k=cast.find(c=>c.name==="小康")?.x??289;
  const h=cast.find(c=>c.name==="韩队长")?.x??47;
  if(/仰头|仰脸/.test(label))return mark("look",room==="中庭"?222:room==="员工通道"?99:196,38);
  if(/回头/.test(label)&&!label.includes("没回头"))return mark("turn",room==="员工通道"?245:307,87);
  if(/指认|补报|先报门|谁也不报/.test(label)&&!label.includes("暂不"))
    return mark("radio",room==="员工通道"?244:label.includes("墙边")?260:146,93);
  switch(room) {
    case "保安岗":
      if(label.includes("电话录音"))return mark("tap",108,84,1);
      if(label.includes("打电话"))return mark("phone",106,81,1);
      if(label.includes("钥匙"))return mark("keys",k+16,91,-1);
      break;
    case "中庭":
      if(label.includes("入口"))return mark("sweep",116,105);
      if(label.includes("皮手套"))return mark("glove",268,94);
      if(label.includes("照片"))return mark("picture",273,88);
      if(label.includes("倒影"))return mark("glass",74,77);
      if(label.includes("对讲机"))return mark("radio",232,42);
      if(label.includes("拍照"))return mark("camera",231,38);
      if(label.includes("呼吸"))return mark("pulse",k-8,99,1);
      if(label.includes("小康"))return mark("hold",k-9,90,1);
      if(label.includes("开门"))return mark("phone",56,78);
      break;
    case "修鞋摊背后":return mark("cord",95,89);
    case "监控室":
      if(label.includes("求助电话"))return mark("cord",111,88);
      if(label.includes("保密"))return mark("wave",h,79);
      return mark("film",158,86);
    case "员工通道":
      if(label.includes("洗手池"))return mark("carry",308,102);
      if(label.includes("门缝伸出来"))return mark("coin",100,82);
      if(label.includes("贴着门"))return mark("listen",100,79);
      if(label.includes("倒影"))return mark("glass",120,76);
      if(label.includes("刹车"))return mark("brake",221,105,-1);
      if(label.includes("交给"))return mark("send",h+11,88,-1);
      if(label.includes("工牌"))return mark("tag",103,84);
      if(label.includes("证明身份"))return mark("wave",98,74);
      if(label.includes("左腕"))return mark("torch",225,90);
      if(label.includes("先照清"))return mark("torch",95,63,-1);
      if(label.includes("托门"))return mark("heave",112,85,-1);
      if(label.includes("抱离"))return mark("carry",113,92,-1);
      if(label.includes("推到"))return mark("hold",218,90,1);
      break;
    case "卸货口":
      if(label.includes("配电箱"))return mark("lever",82,79);
      if(label.includes("毡布"))return mark("sweep",136,90);
      if(label.includes("后视镜"))return mark("glass",59,74);
      if(label.includes("报姓名"))return mark("wave",205,43);
      if(label.includes("车灯"))return mark("lamp",60,85);
      if(label.includes("右手"))return mark("sweep",146,101);
      if(label.includes("伸钩"))return mark("hook",256,102,1);
      if(label.includes("水印"))return mark("sweep",203,107);
      if(label.includes("撬开"))return mark("bar",299,90);
      if(label.includes("断电"))return mark("radio",x+12,107);
      if(label.includes("听完"))return mark("radio",x+14,81);
      if(label.includes("簿子"))return mark("book",186,91);
      if(label.includes("侧着身"))return mark("sideways",220,86);
      if(label.includes("交班"))return mark("desk",239,91);
      break;
  }
  return additionalMark(room,label,x);
}

function additionalMark(room:string,label:string,x:number):Mark|undefined {
  switch(room){
    case "台口":case "道具间":case "放映间":case "舞台":
      if(/回放|录像|放映|胶片|投影/.test(label))return mark("film",100,87);
      if(/绳|索|带子/.test(label))return mark("knot",233,85);
      if(/钉|栓|销|螺/.test(label))return mark("bar",114,97);
      if(/锣|铃/.test(label))return mark("bell",64,77);
      if(/唐梨|扶|抬/.test(label))return mark("carry",119,98);
      return mark("crate",115,87);
    case "南岸码头":case "北岸码头":case "江心趸船":case "下游老渡口":
      if(/灯|信号/.test(label))return mark("lamp",87,85);
      if(/铃|喇叭|钟/.test(label))return mark("bell",87,77);
      if(/缆|绳/.test(label))return mark("knot",225,95);
      if(/船票|记录|手表|记号/.test(label))return mark("write",x+12,90);
      if(/救生|衣/.test(label))return mark("coat",260,89);
      if(/人|陈松|伤员|担架/.test(label))return mark("carry",181,97);
      return mark("board",211,99);
  }
}

// Assign seats near the objects, rather than making the giver speak from
// across the stage. The same order is used for both halves of a cut.
function layout(room:Room,state:Stage07){
  const id=room.id;
  const set=state.cast.map(c=>({...c}));
  const slots:Record<string,Record<string,number>>={
    保安岗:{韩队长:38,小康:93}, 中庭:{韩队长:26,小康:301}, 监控室:{韩队长:45,小康:309},
    员工通道:{韩队长:73,小康:322,赵霞:31,小满:31}, 卸货口:{韩队长:31,小康:325,赵霞:70,小满:70}
  };
  const named=slots[id];
  if(named){
    for(const person of set){
      const x=named[person.name];
      if(x!=null)person.x=x;
    }
  }
  const count=room.people.length, guardPost=id==="保安岗";
  const center=guardPost?213:id==="员工通道"?195:176;
  const spacing=count<=2?56:count<=3?45:count<=4?41:35;
  const occupied=set.map(c=>c.x);
  const positions=room.people.map((_,i)=>{
    const origin=center+(i-(count-1)/2)*spacing;
    const x=nearest(origin,occupied);
    occupied.push(x);return x;
  });
  return {set,positions};
}

function nearest(ideal:number,busy:number[]){
  for(const min of [34,30,27,23,18]){
    for(let n=0;n<=352;n+=1)for(const sign of [1,-1]){
      const x=Math.round(ideal+n*sign);
      if(x>=19&&x<=333&&busy.every(v=>distance(x,v)>=min))return x;
    }
  }
  return Math.max(18,Math.min(334,Math.round(ideal)));
}

function crossing(start:number,end:number,p:number,dir:number,lag=0){
  const r=stop((p-lag)/(1-lag)), u=ease(r);
  const stride=Math.min(1,distance(start,end)/19)*span(r,0,.2,.76,1);
  return {x:mix(start,end,u),rig:{dir,distance:distance(start,end)*u,stride}};
}

const stationary=new Set<Prop>(["radio","wave","look","turn","camera","sideways","write"]);
function act(from:number,y:number,mark:Mark,p:number,t:number,label:string,busy:number[]){
  const {x,y:ty,kind}=mark;
  let dir=mark.face??face(x-from);
  const stay=stationary.has(kind);
  const reachX=kind==="hook"?42:kind==="listen"?10:kind==="bar"?25:kind==="brake"?-5:kind==="torch"?22:16;
  let end=x-dir*reachX;
  if(!mark.face && !stay && busy.some(v=>distance(end,v)<24) &&
    busy.every(v=>distance(x+dir*reachX,v)>25)){
    dir*=-1;end=x-dir*reachX;
  }
  if(stay)end=from;
  if(kind==="sideways")end=from+(from<215?63:-63);
  const approach=between(p,.01,.33), retreat=between(p,.76,.996);
  const step=distance(end,from);
  const weight=approach*(1-retreat), grip=span(p,.245,.403,.68,.826);
  const move=face(end-from), back=retreat>.012;
  const walk=Math.min(1,step/20)*Math.max(span(p,.01,.105,.25,.33),span(p,.762,.84,.923,1));
  const working=between(p,.41,.665);
  const xx=mix(from,end,weight);
  const focus=kind==="sideways"?face(x-xx):p<.255&&step>24?move:back&&step>24?-move:dir;
  const rig:JointPose={dir:focus,distance:step*(back?retreat:approach),stride:walk,
    reach:grip, lower:0, lean:0, weight:0, nod:0};
  const timbre=Math.sin(t/170);
  const palm=(tx:number,yy:number,both=false)=>{
    rig.palm=spot(tx,yy);
    if(both)rig.free=spot(tx-dir*4,yy+2);
  };
  const lookDown=stop((ty-y+26)/23);
  rig.nod=grip*(ty<67?-.37:lookDown*.36);
  rig.lean=(stay?1:3.3)*grip;
  rig.lower=stop((ty-y+19)/14)*grip*7;
  palm(x,ty);
  switch(kind) {
    case "look":
      rig.nod=-grip*.58;rig.lean=-1.7*grip;rig.palm=undefined;rig.weight=-1*grip;break;
    case "turn":
      rig.gaze=p>.2&&p<.82?dir:-dir;rig.dir=grip>.55?dir:-dir;rig.palm=undefined;
      rig.weight=-1.8*grip;rig.nod=-.16*grip;break;
    case "sideways":
      rig.gaze=face(x-xx);rig.palm=undefined;rig.stride=walk*.6;rig.lean=-2*grip;break;
    case "phone":case "keys":case "glove":case "picture":case "tag":case "book":case "coat":
      palm(x-dir*5*working,mix(ty,y-24,working),kind!=="keys");rig.lower=(rig.lower??0)*(1-working);
      rig.lean=grip*(4-working*3);rig.nod=grip*.19;break;
    case "tap":case "film":case "lever":case "desk":case "bell":case "lamp":case "write":
      palm(x,ty+(kind==="lever"?-7*working:kind==="bell"?5*Math.sin(working*Math.PI):2*timbre));
      rig.free=spot(x-dir*6,ty+3);rig.lean=grip*4;
      if(kind==="film")rig.nod=mix(.24,-.33,working)*grip;break;
    case "camera":case "radio":
      if(label.includes("断电")){rig.lower=grip*7;rig.lean=grip*6;palm(from+dir*15,y-3);break;}
      palm(from+dir*(kind==="camera"?14:11),y-(kind==="camera"?29:24),kind==="camera");
      rig.nod=kind==="camera"?-.38*grip:grip*.045;rig.lower=0;
      if(kind==="radio" && /指认|报门|报墙/.test(label))rig.free=spot(from+dir*13,y-18);break;
    case "wave":
      rig.speech=grip;palm(from+dir*13,y-20+timbre*2);rig.lean=grip*2;break;
    case "glass":case "listen":
      rig.lean=grip*4;rig.nod=.14*grip;rig.weight=grip*1.8;rig.free=spot(x-dir*4,ty+9);break;
    case "torch":
      rig.palm=spot(x-dir*9,ty<75?y-27:y-21);
      rig.free=spot(x-dir*5,ty);rig.nod=ty<75?-.26*grip:.31*grip;rig.lean=grip*4;break;
    case "hook":case "bar":
      palm(end+dir*(14-working*2),y-13+(kind==="bar"?1:-1)*(6*working+1.5*timbre),true);
      rig.lower=(4+(kind==="bar"?3:-3)*working)*grip;
      rig.lean=grip*(kind==="bar"?3+working*3:4-working*6);rig.nod=.24*grip;break;
    case "brake":
      rig.lower=4*grip;rig.lean=grip*3;rig.palm=undefined;rig.weight=grip*3;break;
    case "pulse":case "carry":case "sweep":case "heave":case "lift":case "board":
      {const raising=kind==="carry"||kind==="heave"||kind==="lift";
        const targetY=ty-(raising?7*working:0);
        rig.lower=grip*(raising?6.8-4*working:7)+.35*grip*timbre;
        rig.nod=grip*(raising?.26-.33*working:.49);rig.lean=grip*(raising?6-3*working:6);
        rig.weight=grip*(raising?1-working:1.5);
        palm(x+(kind==="sweep"?3*timbre:0),targetY,raising||kind==="pulse");
      }break;
    default:
      palm(x-dir*3*working,ty-2*working,true);rig.lean=(4-working*2)*grip;
  }
  return {rig,x:Math.round(xx),end,weight,grip,working};
}

function castCue(room:Room,locals:Resident[],m:CaptionMotion|undefined,t:number,next:number,current:Stage07){
  const prose=m && !m.speaker?m.text:"";
  const play=Math.min(1,(m?.elapsed??0)/Math.min(2800,Math.max(900,(m?.duration??1000)*.75)));
  const pulse=span(play,.02,.36,.78,1), into=between(play,0,.78);
  const people:Record<string,JointPose>={};
  for(const c of locals)people[c.name]={dir:face(next-c.x)};
  const chief=locals.find(c=>c.name==="韩队长"),guard=locals.find(c=>c.name==="小康");
  const assign=(c:Resident,where:number,progress:number)=>{
    const path=crossing(c.x,where,progress,face(where-c.x));
    c.x=Math.round(path.x);Object.assign(people[c.name],path.rig);
  };
  const touch=(c:Resident,x:number,y:number,w:number,both=false)=>{
    const rig=people[c.name];rig.dir=face(x-c.x);rig.palm=spot(x,y);rig.reach=w;
    if(both)rig.free=spot(x-4*rig.dir,y+1);
    rig.lean=4*w;rig.lower=6*w*stop((y-89)/12);rig.nod=w*(y<79?-.25:.18);
  };
  let phone:Point|undefined;
  if(room.id==="保安岗"){
    if(guard && /手机从.*窗.*递|手机递进|手机推到/.test(prose)){
      // Hand, phone and the lip of the counter share a path until release.
      const give=between(play,.14,.81);
      guard.x=Math.round(123-30*into);
      Object.assign(people[guard.name],{distance:30*into,stride:span(play,0,.22,.54,.8)});
      phone=spot(mix(guard.x-19,73,give),88-3*give-4*Math.sin(Math.PI*give));
      touch(guard,phone.x+3,phone.y-2,1-between(play,.82,1));
      if(chief){
        const take=span(play,.1,.69,.8,1);assign(chief,54,take);
        touch(chief,69,83,span(play,.35,.64,.89,1));
      }
    }else if(chief && /抬头看钟|看了一眼墙上/.test(prose)){
      Object.assign(people[chief.name],{dir:1,nod:-.48*pulse,lean:-2*pulse});
    }else if(chief && /免提|耳朵凑|拖|听筒|回放|捂/.test(prose)){
      assign(chief,54,span(play,0,.3,.76,1));
      touch(chief,70,/耳朵凑/.test(prose)?84:80,pulse);
      if(/耳朵凑/.test(prose))Object.assign(people[chief.name],{nod:.45*pulse,lean:7*pulse,lower:4*pulse});
      if(guard && /捂/.test(prose))touch(guard,76,80,pulse,true);
    }else if(guard && /值班证|交班簿|刷开|钥匙/.test(prose)){
      touch(guard,109,90,pulse,true);
    }
  }
  if(room.id==="中庭" && guard){
    const r=people[guard.name];
    if(/踮起脚|凹下去|咳得|吊绳断/.test(prose)){
      const fall=/吊绳断|咳得/.test(prose);
      const lift=fall?1-pulse:1;
      touch(guard,guard.x-4,86+5*(1-lift),.88,true);
      Object.assign(r,{nod:fall?.54*pulse:-.38*pulse,lower:fall?8*pulse:-2*pulse,
        lean:fall?6*pulse:-pulse*3,weight:t%257<85?.6:-.6});
    }else if(/小康.*(?:往后缩|往后退)/.test(prose))Object.assign(r,{dir:-1,weight:-4*pulse,lean:-3*pulse});
    else if(/小康.*(?:指|拽住|扶|捂住)/.test(prose))touch(guard,guard.x-14,/捂住/.test(prose)?77:84,pulse,true);
    else if(/小康.*捡起伞/.test(prose))touch(guard,guard.x-14,101,pulse,true);
  }
  if(room.id==="监控室" && chief && /拍了|按住|敲|鼠标|拉回|推.*内线/.test(prose)){
    touch(chief,chief.x+15,85+Math.sin(t/97)*2,pulse);
  }
  if(room.id==="员工通道" && chief){
    if(/扛着|托着|撑着|门缝|帽绳|钢丝|救出|两手|手伸|检修开关/.test(prose)){
      assign(chief,81,pulse);touch(chief,96,82-Math.sin(Math.PI*play)*3,pulse,true);
      Object.assign(people[chief.name],{lean:pulse*5,lower:pulse*3.4});
    }
  }
  if(room.id==="卸货口" && chief && /试锁|捡起|探了进去|抬了抬卷帘门/.test(prose)){
    const at=span(play,0,.43,.71,1);
    assign(chief,112,at);touch(chief,128,89-6*pulse,span(play,.32,.5,.67,.85),true);
  }
  for(const c of locals){
    const r=people[c.name];
    if(current.talking===c.name && !current.night?.source){
      r.speech=.91;r.dir=face(next-c.x);r.lean=.8+Math.sin(t/330)*.6;r.nod=.04;
    }else if(!r.reach && !r.stride && !r.lean){
      r.nod=next && next!==176?Math.sin(t/630+c.style)*.055:0;
      if(/仰起脸|楼上|抬头|天花板|栏杆/.test(prose) && !prose.includes("不敢"))r.nod=-.25*pulse;
    }
  }
  return {people,phone,prose,play};
}

// No animation memory is shared between panes. Reconstruct this pose from
// the public shot and current subtitle. Seeking or pausing is deterministic.
export function blocking(room:Room,state:Stage07,s:Shot,p:number,t:number,m?:CaptionMotion){
  const {set,positions}=layout(room,state), active=room.people.findIndex(c=>s.actors.includes(c.id));
  const moving=!!s.from || s.pose==="arrive" || s.pose==="walk";
  const hands=active!==-1&&!moving&&!s.speech&&!!s.actionEndKey;
  const subject=hands?objective(room.id,s.label,positions[active],set):undefined;
  const target=subject?act(positions[active],111,subject,p,t,s.label,set.map(c=>c.x)):undefined;
  const speaker=state.talking&&!state.night?.source?set.find(c=>c.name===state.talking):undefined;
  const listener=room.people.findIndex(c=>c.id===s.listener||c.name===state.target);
  const directed=listener>=0?positions[listener]:set.find(c=>c.name===state.target)?.x;
  const now=target?.x??(active>=0?positions[active]:undefined);
  const next=directed??now??(room.id==="保安岗"?73:176);
  const scene=castCue(room,set,m,t,next,state);
  const attention=speaker?.x??now??(room.id==="保安岗"?73:room.id==="员工通道"?99:room.id==="卸货口"?185:176);
  const busy=target?[target.end]:[];
  if(target && subject){
    // Reserve a sight line to the evidence. An onlooker must not stand
    // between the audience and the wrist, door or handset under examination.
    const reserved=room.people.length+set.length<=8 && !stationary.has(subject.kind);
    if(reserved)busy.push(subject.x);
    for(const c of set) {
      const fixed=state.night?.guard && c.name==="小康" ||
        c.name==="小康" && subject.kind==="hold" ||
        c.name==="韩队长" && (subject.kind==="send" || room.id==="员工通道" && subject.x<120);
      const aim=fixed?c.x:nearest(c.x,busy);
      const w=span(p,0,.26,.76,1);
      const r=scene.people[c.name];
      if(aim!==c.x&&!fixed){
        r.dir=face(target.end-aim);r.distance=distance(aim,c.x)*w;
        r.stride=Math.min(1,distance(aim,c.x)/18)*4*w*(1-w);
      }
      c.x=Math.round(mix(c.x,aim,w));busy.push(aim);
    }
  }
  const figures:Figure[]=[];
  for(const [i,c] of room.people.entries()){
    if(state.night?.street&&!c.alive)continue;
    const performing=s.actors.includes(c.id), origin=positions[i];
    let x=origin,y=109-(i%2)*2;
    const look=performing&&s.speech?directed??positions.find((_,j)=>j!==i)??set[0]?.x??176:attention;
    let rig:JointPose={dir:face(look-origin),weight:Math.sin(t/890+c.order)*.44};
    let pose:Pose="watch";
    if(performing && moving){
      const depart=!!s.from&&p<.5;
      const u=!s.from?p:p<.5?p*2:(p-.5)*2;
      const stride=s.from?Math.max(...positions.map(x=>depart?377-x:x+25)):Math.min(43,origin-18);
      const path=crossing(depart?origin:origin-stride,depart?origin+stride:origin,u,1,(i%3)*.031);
      x=path.x;rig=path.rig;pose="walk";
    }else if(performing && target){
      x=target.x;rig=target.rig;y=111;pose=s.pose;
    }else if(performing && s.speech){
      rig.speech=1;rig.nod=Math.sin(t/237+i)*.08;rig.lean=1.2+Math.sin(t/294)*.75;pose="talk";
    }else if(target){
      const aim=nearest(origin,busy);busy.push(aim);
      const w=span(p,0,.28,.75,1);
      rig.distance=distance(aim,origin)*w;
      rig.stride=Math.min(1,distance(aim,origin)/18)*4*w*(1-w);
      x=mix(origin,aim,w);rig.dir=face(target.x-x);
      rig.nod=target.grip*((subject?.y??83)>95?.23:(subject?.y??83)<70?-.18:.05);
    }else if(performing)pose=s.pose;
    else if(m?.speaker || s.speech)rig.nod=.06+.035*Math.sin(t/286+c.order);
    else if(room.id==="保安岗" && scene.prose)rig.nod=.11;
    figures.push({c,x:Math.round(x),y,dir:rig.dir,pose,active:performing,rig});
  }
  return {figures,cast:set,subject,target,...scene};
}

