import {Blocking,bro,liu,kName as son,han,ease,hit} from "./blocking";
import type {Point} from "./kit";
import {egress} from "./drive";
const pi=Math.PI;
function crowd(b:Blocking,points:Point[],x=0,z=0,pose="idle"){
 b.players.forEach((name,i)=>{
    const [tx,tz]=points[i]??[0,0];
    b.set(name,tx,tz,pose,Math.atan2(x-tx,z-tz))
 })
}
function diner(b:Blocking){
 const {u,one,part,body,focus:f,other:o,play,ghost,rope,impact,set,cam}=b;
 const table=part("table")!,water=part("water")!,scrub=part("scrub")!;
 const k=ease(u,.07,.76);
 const fall=one("sink","table","cloth","chain","hold","scrub","fold","haul","drown");
 const target=one("sink","table","cloth","chain","heel","lasso","wrist","drown")?f:o;
 const man=one("table","chain","cloth","sink","heel","lasso","wrist","drown")?
   (b.players.find(p=>p!==target)??""):f;
 const victimX=-.12, victimZ=1.2;
 set(han,4.23,-1.95,"fear",-1.29);set(son,-3.68,-.57,"fear",1.13);set(liu,-2.34,-1.99,"fear",.38);
 crowd(b,[[-3.71,2.41],[3.89,2.24],[-2.31,3.35],[1.76,3.52],[.08,4.3],[-4.65,-2.24]]);
 if(one("diner","tray","establish")){
    water.scale.x=one("tray")?.11+.89*k:Math.max(.27,k);
    set(han,2.42,-1.3+1.52*k,one("tray")?"stumble":"shove",-1.21);
    if(one("tray"))ghost(bro,1.28,.31,"crawl",-.85).y=-.37;
    set(son,-1.7-1.52*k,1.05,"run",-1.31);
    set(liu,-2.33-1.52*k,1.94,"stumble",-1.32);return
 }
 if(one("hose","hose_grip")){
   const v=b.players.includes(f)?f:(b.players[0]??"");
   if(one("hose_grip")){
     scrub.position.set(.68,scrub.position.y,.47);scrub.rotation.y=-1.4;
     const q=body(v,1.97-.62*k,1.63-.43*k,"fall",-.29,k*.71);
     const c=ghost(bro,.86,.71,"creep",.14);
     c.y=-1.34+.58*k;
     rope([.66,1.2,.6],[q.x,q.y+1.41-.57*k,q.z],0x66797a,.105);
     rope(c.key+"@r",v+"@r",0x748785,.073);
     if(o)set(o,-1.8,1.74,"rise",1.1);
     impact(hit(u,.51,.33));cam(1.02,.65,11.93,-.081,-1.1);
   }else{
     const pipe=ghost(bro,2.45,.32,"crawl",.6,.51);
     pipe.y=-.91+.34*hit(u,.31,.53);
     rope([3.11,.75,.24],[2.03,.48,.27],0x6d8b88,.12);
     for(let i=0;i<4;i++){
       const x=2.34+i*.15,h=.51+.28*ease(u,.18+i*.1,.47+i*.1);
       rope([x,.43,.25],[x+.14,h,.14],0xd0c6ac,.054)
     }
     if(o)body(o,-.16,1.2,"drag",-.47,.92).y=-.39;
     cam(1.53,.28,11.56,-.2,-2.6);
   }
   return
 }
 if(fall){
    const yd=one("drown")?k:one("sink")?.35*k:one("haul")?.35*(1-k):.35;
    const lying=one("sink")?"fall":one("haul")?"rise":one("table","cloth","chain")?"crawl":"drag";
    const t=body(target,victimX-(one("haul")?1.7*k:0),victimZ+(one("haul")?k*.74:0),lying,
      -.44,one("drown")?.9:u);
    t.y=-yd;t.tilt=one("drown")?.62*k:0;
    if(one("table"))rope(target+"@r",[-1.73,.63,-.07],0x825334,.08);
    if(one("cloth")){rope(target+"@r",[.6,.11,.05],0xffead2,.19);water.scale.z=1-.6*k}
    if(one("chain")){body(son,-1.43,1.46,"pull",1.73);rope(son+"@r",target+"@r",0x844c34,.105)}
    if(one("hold","haul","drown")){
       const m=body(man,-1.53-k*(one("haul")?1.66:0),1.97,"pull",1.99);
       if(one("hold","haul"))rope(m.name+"@r",target+"@l",0x483437,.078)
    }
    if(one("scrub")){
      body(f,2.98-1.77*k,.27,"shove",pi*.77);
      scrub.position.x=3.36-k*2.77;scrub.position.z=.41;scrub.rotation.y=-1.4;
      water.scale.x=1-k*.62;water.position.x=-.56-1.84*k
    }
    if(one("fold")){
      body(f,-2.68,.11,"strike",1.46);
      table.rotation.x=1.47*k;table.position.z+=.96*k;impact(hit(u,.61,.35))
    }
    if(one("drown")){play.red=.6*k;table.rotation.z=-.39*k}
    if(one("haul"))water.scale.x=.5;
 }else if(one("heel","lasso","wrist")){
   const p=body(f,.63,1.01,"stumble",-.63,k);
   p.tilt=.34*k;
   const d=ghost(bro,.62,-.32+.73*k,"creep",.13);d.y=-.94;
   rope(d.key+"@r",[.63,.12,1.01],one("lasso")?0x964c23:0x859fa4,.086);
   cam(.12,.32,13.83-.94*k,-.18,1.7);play.red=hit(u,.1,.72)*.35;
   return
 }else if(one("part")){
   body(son,-1.62,1.19,"fall",1.83);
   body(o,.08,.81,"drag",-.16).y=-.4;
 }
 cam(-.38,.31,15.83-Math.max(0,1.6*k),-.04,.53);
}
function stairs(b:Blocking){
 const {one,part,clock,body,u,players,focus:f,set,impact}=b;
 const gate=part("door")!;const k=ease(u,.04,.81);
 gate.position.x=-1.89;
 gate.rotation.y=one("wedge")?-.92+k*.84:one("mat")?-1.31:-.28;
 const cap=set(han,2.79,-1.7,"point",2.99);if(cap)cap.y=.67;
 set(son,.94,1.29,one("mat")?"kneel":"brace",-.45,1);
 set(liu,1.97,1.7,"stumble",-.79);
 if(one("pin","wedged")){
   body(f,-.77,.51,one("pin")?"brace":"duck",2.26);
   gate.rotation.y=-.44+k*.47;impact(hit(u,.55,.26))
 }
 if(one("stairs")){
   const x=1+3.42*ease(u,0,.44);const z=1.24-4.09*k;
   const p=body(son,x,z,"run",pi-.46);p.y=Math.max(0,-z*.415);
   body(liu,x-.3,z+.48,"hang",pi-.71).y=p.y+.84+.05*Math.sin(clock*.011)
 }
 for(const id of players){
   const p=b.get(id);if(!p)continue;
   if(p.z<1)p.z+=.4
 }
 b.cam(.51,.21,16.56)
}
function watch(b:Blocking){
 const {body,focus:f,u,play,one,ghost,part,impact}=b;
 const dark=one("dark","black_hand");
 crowd(b,[[-3.71,1.89],[2.31,1.66],[-1.42,2.4],[.28,3.04],[3.81,2.89],[-4.46,3.35]],0,-2.3);
 const k=ease(u,.15,.68);
 for(const box of b.s.things)if(box.kind==="monitor"){
    box.group.visible=!dark||one("dark")&&u<.42
 }
 let x=one("reverse","cell")?-1.84:one("speaker","cctv")?.51:1.57;
 if(f)body(f,x,-.84,one("cctv","watch","rewind")?"point":one("black_hand")?"stumble":"reach",pi);
 if(dark){
   play.light=one("dark")?1-.66*ease(u,.3,.51):.34;
   if(one("black_hand")){
     const d=ghost("黑影",x,-2.97+1.57*k,"pounce",0);d.y=.49;
     body(f,x+.31,-.73+1.32*k,"fall",pi-.37);impact(hit(u,.53,.27),.23)
   }
 }
 if(one("rewind","cctv","watch")){
   const at=part("monitor");if(at)at.scale.set(1.01,1.02,1);
   b.copy(han,-2.76,.01,"kneel",-.61).visible=false
 }
 b.cam(.06,-.88,13.9-1.74*k,.05,-1.6)
}
function pump(b:Blocking){
 const {part,body,one,u,cam,focus:f,other:o,play,impact}=b;
 const gate=part("gate")!,wheel=part("wheel")!,water=part("water")!;
 const k=ease(u,.14,.82);
 const n=one("pump","drain")?2.3:one("closing")?2.31-1.29*k:one("crush")?1-k:
    one("neck")?.81+k*1.14:one("wheel")?1.1-k*.38:1.05;
 gate.position.y=n;
 water.scale.x=one("drain")?1-.96*k:1;
 if(one("wheel","crush","neck")){
    wheel.rotation.z=k*4;
    const p=body(f,1.31,-1.44,one("wheel")?"crouch":one("neck")?"rise":"drag",pi,u);
    p.z+=one("neck")?1.42*k:-.45*k;
    if(o)body(o,2.61,-1.41,"lift",pi);
    if(one("crush"))impact(hit(u,.6,.35),.3)
 }else if(one("blackout")){
   body(f,-3.17,-1.77,"reach",pi-.28);play.light=1-.61*k
 }else if(one("duck","bar")){
   body(f,1.32,-2.64+2.78*k,"crawl",.13);
   if(one("bar"))b.rope(f+"@r",[4.67,.7,-2.36],0xd0a054,.082)
 }else if(f)body(f,-.45,.23,"point",2.86);
 cam(.32,-.65,14.33,0,-1.2);
}
function bridge(b:Blocking){
 const {one,u,focus:f,other:o,body,cam,part,ghost,rope,impact,players,set}=b;
 const k=ease(u,.11,.76);
 const early=one("meet","track","dry_bridge","floor_mat","fracture","establish");
 const resolved=one("ghost_pass","cart_mirror","fall","rescue","empty");
 const hanging=!early&&!resolved;
 const hole=one("edge_hang")?ease(u,.15,.62):early?0:1;
 for(const el of b.s.things){
   if(el.kind!=="cracked"||(el.data??0)<0)continue;
   el.group.position.y=el.base.y-4.2*hole;
   el.group.rotation.z=(el.data===3?-1:1)*hole*1.95;
 }
 part("basket")!.visible=one("basket","net");
 crowd(b,[[-3.79,-.85],[2.54,1.04],[3.57,-.68],[-5.26,1],[5.2,.63],[-5.54,-.73]]);
 set(han,5.51,-.79,"fear",-1.31);
 set(son,-1.53,-.23,early?"run":one("empty")?"down":"crawl",1.64);
 if(early){
   set(son,-2.95+1.43*k,.14,"run",1.76);
   const p=set(liu,-3.2+1.43*k,.04,"hang",1.53);
   if(p)p.y=.77;
   if(one("track"))ghost(bro,-4+2.1*k,.27,"crawl",1.54).y=-.67;
   if(one("dry_bridge"))ghost(bro,-6.19,.43,"creep",1.35).y=-.35;
   cam(-.1,0,18.2,0,.62);return
 }
 if(hanging){
   const drop=one("drop")?ease(u,.18,.85):0,up=one("bridge_pull","net")?ease(u,.4,.91):0;
   const p=body(liu,-.63+hole*.09-.61*up,.72*(1+up),up>.69?"rise":drop>.4?"fall":"hang",-1.38);
   p.y=(-1.59+up*1.59)*hole-7.71*drop;
   if(drop<.13)rope(son+"@r",liu+"@r",0x703823,.087);
   if(one("drop","edge_hang"))impact(hit(u,.14,.35));
 }
 const id=players.find(p=>p===f);
 if(id){
    if(one("rail","leap","legs")){
      const q=body(id,one("legs")?-2.57:-1.18,one("rail")?1.74:-1.12,one("leap")?"reach":"pull",one("rail")?2.65:.63);
      if(one("leap"))q.y=hit(u,.07,.71)*.59;
    }else if(one("frame","pole","back","rescue")){
      body(id,-2.02,1.29,"pull",2.05);
      if(one("pole","frame"))rope(f+"@r",one("pole")?liu+"@r":[1.76,.09,.34],0xe8d9ac,one("pole")?.047:.17);
      if(o&&players.includes(o))body(o,-1.52,-1.07,"brace",.16)
    }else if(one("fall")){
      const falling=body(id,-.35,.89,"fall",2.76);falling.y=-6.1*k;
    }
 }
 if(one("under"))ghost("赤脚",-1.41,.02,"pounce",1.26).y=-.41;
 if(one("ghost_pass"))ghost(bro,-1.55+6.24*k,-.03,"crawl",1.43);
 if(one("cart_mirror"))b.copy(han,-4.1+6.61*k,.08,"reach",.6);
 if(one("empty","rescue","fall","ghost_pass","cart_mirror"))set(liu,-2.89,.89,"kneel",1.02,1);
 cam(-.31,-.08,one("ghost_pass","cart_mirror")?17.41:14.63,.065,1.3)
}
export function middle(b:Blocking){
 switch(b.s.room){
 case "美食街":diner(b);break;
 case "消防楼梯":stairs(b);break;
 case "监控室":watch(b);break;
 case "卷帘机房":pump(b);break;
 case "玻璃连廊":bridge(b);break;
 default:return false
 }
 return true
}
function room(b:Blocking){
 const {one,body,u,set,part,focus:f,cam,copy,impact,players}=b;
 const k=ease(u,.04,.78);
 const panel=part("standing")!,sheet=part("sheet")!;
 panel.visible=true;sheet.visible=false;
 crowd(b,[[1.27,1.96],[-1.68,1.87],[2.82,3.1],[.07,3.65],[-1.83,3.76],[4.4,2.41]]);
 set(son,-1.71,-.25,"fear",1.16);set(liu,-3.07,-.86,"kneel",1.57,1);
 set(han,1.54,-1.46,"reach",-2.32);
 const talking=one("price","worry","locker","hook","shield","keys","substitute","sheet","smash");
 if(talking){
   copy(han,-.28,-2.06,one("price")?"point":one("locker")?"reach":"creep",-.07);
   if(one("price"))b.rope("#"+han+"@r",[-1.03,1.36,-1.12],0x88b49d,.078);
   if(one("worry"))body(han,1.77,-1.17,"stumble",-2.06)
 }else if(one("run_beds")){
   body(son,-2.82+k*1.76,-.23+k*.78,"run",1.16);
   set(liu,-3.66,-.26,"fall",.72)
 }
 if(one("push_bed")){part("bed")!.position.x+=1.56*k;body(han,-1.34+k*1.39,1.01,"stumble",-.84)}
 if(one("smash","sheet","shield")){
    if(one("shield")){
      body(f,-.72,-.42,"brace",1.92);body(son,-2.26,.32,"stumble",1.67)
    }else{
      body(f,-.72,-.89,one("sheet")?"lift":"strike",2.92);
      if(one("sheet")){sheet.visible=true;sheet.scale.y=Math.max(.002,k);b.play.bodies.delete("#"+han)}
      else{panel.rotation.z=-.24*k;impact(hit(u,.35,.27));if(k>.71)b.play.bodies.delete("#"+han)}
    }
 }else if(one("keys","hook")){
   body(han,.33,-.23,one("keys")?"reach":"point",-1.22);
   body(son,-1.61,-.05,"reach",1.48);
 }else if(one("substitute"))body(han,.59,-1.31,"kneel",-2.64);
 const hasFocus=players.includes(f);
 cam(.04,-.32,hasFocus?14.66:14.98,.12,-1.3);
}
function store(b:Blocking){
 const {one,body,u,focus:f,other:o,part,cam,rope,impact,ghost,set,players}=b;
 const cage=part("cage")!,hinge=part("hinge")!;
 const k=ease(u,.05,.86);
 const after=one("lever","recover_bar","trap","rack_crush","cart_clear","shove");
 const enter=one("cart");
 const show=one("shelf","chain_pull","kick");
 cage.position.x=after?-.49+1.36*k:enter?-4+2.61*k:show?-.97+.42*k:-1.41;
 cage.position.z=after?.45:.11;cage.rotation.y=after&&one("lever","recover_bar")?k*1.37:-.15;
 crowd(b,[[-2.4,2.75],[.76,2.78],[-3.72,-1.86],[3.06,2.94],[-.46,3.97],[-2.96,-3.38]]);
 set(han,2.04,-3.88,"crouch",.45);set(liu,3.6,-1.7,"fear",-.47);
 set(son,2.54,-.16,"stumble",-1.44);
 if(one("pin_out"))hinge.rotation.y=k*1.4;
 if(one("bait","trap","rolling","mirror_cart")){
   const g=ghost("手",-1.11,.54,"reach",.1,.81);g.y=-.46;
   if(players.includes(f))body(f,-.61,2.41,"reach",pi-.14);
   if(one("trap"))rope(g.key+"@r",f+"@r",0x43565d,.112)
 }
 if(one("shelf")){const n=body(son,3.93,-.16,"climb",1.67);n.y=k*1.42}
 if(one("chain_pull")){
   body(han,1.19,-3.02,"pull",.18);body(son,2.18,-.28-1.61*k,"stumble",3.2);
   rope(han+"@r",son+"@r",0xc8b284,.092)
 }
 if(one("kick"))body(son,1.54,-2.9,"strike",3.34);
 if(after&&players.includes(f)){
   const x=cage.position.x;
   body(f,x+.61,1.91,one("rack_crush")?"fall":one("lever")?"strike":"shove",pi+.18);
   if(one("lever","recover_bar"))rope(f+"@r",[x+.99,.32,.86],0xafb9a3,.069);
   if(one("rack_crush")){cage.position.x=1.21+k*2.14;body(f,2.77+k*1.6,.39,"fall",-1.63);impact(hit(u,.53,.31))}
   if(one("shove")&&o===son)body(son,2.87,-.48-1.44*k,"run",2.7);
 }
 cam(.01,.07,16.03-.94*k,-.14,.76)
}
function elevator(b:Blocking){
 const {one,body,u,focus:f,other:o,part,cam,ghost,impact,set,rope,play,players}=b;
 const k=ease(u,.12,.74);
 crowd(b,[[-2.74,1.34],[2.8,1.12],[-1.62,2.42],[1.24,2.75],[.11,1.34],[3.78,-.33]]);
 set(son,-2.53,-1.11,"fear",1.43);set(liu,2.68,-1.17,"fear",-1.32);set(han,1.82,.08,"fear",-2.39);
 const attacking=one("sell","trade","handprint","weight","snare","lace","double","steel","jolt","yank","dent","felt","brake_lift","kick_shoe","brace","bar_pry","consume");
 const victim=typeof b.h?.captive==="string"?b.h.captive:one("sell","yank","dent","felt","bar_pry")?o:one("brake_lift","kick_shoe","brace")?b.other:f;
 const shoes=part("empty_shoes")!;
 if(!one("pair","crash","stop_lift","establish")){
   const shade=ghost(bro,.04,-2.9,"creep",.09);
   if(one("twins")){shade.action="kneel";shade.u=1;shade.y=.11}
   if(attacking||one("consume"))shade.action="reach";
   if(one("retreat"))shade.y=-k*2.2;
 }
 if(one("kick_shoe")){shoes.position.x+=1.97*k;shoes.rotation.y=k*2.7}
 if(one("brake_lift"))body(f,-3.74,-2.61,"reach",pi);
 if(one("brace"))body(f,-1.22,1.13,"kneel",.25);
 if(attacking&&victim){
   const actor=body(victim,-.22,-1.59,"hang",pi);
   actor.y=.38+.17*Math.sin(b.clock*.005);
   if(one("sell"))body(han,-.24,-.47,"shove",pi);
   if(one("consume")){actor.z-=2.18*k;impact(hit(u,.31,.41))}
   if(one("snare","weight","bar_pry","yank","lace","kick_shoe","brake_lift")){
      const x=shoes.position.x;
      if(one("lace"))actor.y+=.47*k;
      rope([x,.3,shoes.position.z],[-.21,actor.y+.18,-1.67],0xffefbc,.055);
      rope([-.21,actor.y+.18,-1.67],[-.21,.48,-3.16],0xffefbc,.045);
   }
   if(one("steel")){actor.action="reach";actor.z-=.57*k;rope(actor.key+"@r",[.05,1.36,-3.29],0xb8cdda,.09);}
   if(one("double")){
      const twin=b.copy(victim,-.04,-2.99,"kneel",.05,k);
      twin.scale=.95;actor.y=.24*(1-k);actor.action="kneel";actor.u=ease(u,.39,.91);
   }
   if(one("jolt")){actor.y+=hit(u,.15,.64)*.47;actor.z+=.71*k;impact(hit(u,.31,.39),.31)}
 }
 if(one("yank","felt","dent","bar_pry")&&players.includes(f)&&f!==victim){
   body(f,-1.41,-1.39,one("dent")?"strike":one("yank")?"pull":"lift",2.31);
   if(one("bar_pry","dent"))rope(f+"@r",[-.79,1.53,-2.29],0xadb9c9,.076);
   if(one("felt"))rope(f+"@l",[.32,1.61,-2.26],0x544337,.34)
 }
 if(one("retreat"))body(f,-.53,-1+k,"fall",.49);
 if(one("one_shoe")){body(liu,-.87,-1.66,"kneel",2.66);shoes.position.x=-.78;}
 if(one("lace","steel","double")){cam(-.12,-1,10.86,.11,-3.77);return}
 if(one("crash","stop_lift")){
   for(const [i,p] of [...play.bodies.values()].entries()){
     p.action=one("crash")?"fall":"stumble";p.u=ease(u,.28+i*.014,.77);p.y=hit(u,.17,.49)*.31;
   }
   impact(hit(u,.38,.4),.33)
 }
 cam(.03,-.18,12.89,.07,-1.36);
 if(one("weight","crash","stop_lift","snare","brace")){play.aim[0]+=.074*Math.sin(u*55);play.light=.89+.13*Math.sin(u*74)}
}
export function late(b:Blocking){
 switch(b.s.room){
   case "床品区":return room(b);
   case "仓库":return store(b);
   case "货梯":return elevator(b);
   default:return egress(b)
 }
}
